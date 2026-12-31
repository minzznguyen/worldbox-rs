//! Getting about the map: which roads and trails lead from one place on the grid ([`super::ways`])
//! to another, where they come in and where you stop, what the places are called, and finding a way
//! across a world on foot. Nobody jumps the fences: the Nephilim Forest, Dry Gulch and Walnut Grove
//! are gone into by the one way in that each has.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use super::ways::{crossing, highway_row, links, Edge, Spot};
use super::solid::Cell;
use super::{bar, bank, car_lot, casino, casino_town, coast, crater, deep_woods, gun_shop, logging_town, ski_resort, summer_camp};
use crate::world::{TileKind, World, WORLD_H, WORLD_W};

/// Is this world open country, where people walk about out of doors? (In town, and on the strip at
/// Lucky Bend, everybody's kept inside the buildings.)
pub fn open_country(spot: Spot) -> bool {
    !spot.is_town() && spot.slug() != Some(casino_town::CASINO_AREA_SLUG)
}

/// The places gone through on the shortest way from one to another by road and trail, ending with
/// where you were going (empty if you're there).
pub fn route(from: Spot, to: Spot) -> Vec<Spot> {
    let links = links();
    let mut back: HashMap<Spot, Spot> = HashMap::from([(from, from)]);
    let mut queue = VecDeque::from([from]);
    while let Some(here) = queue.pop_front() {
        if here == to {
            break;
        }
        for l in links.iter().filter(|l| l.touches(here)) {
            let next = l.other(here);
            if !back.contains_key(&next) {
                back.insert(next, here);
                queue.push_back(next);
            }
        }
    }
    let mut way = Vec::new();
    let mut at = to;
    while at != from {
        way.push(at);
        match back.get(&at) {
            Some(&before) => at = before,
            None => return Vec::new(),
        }
    }
    way.reverse();
    way
}

/// Where somebody going from one place to another comes into it: the edge, and the tile just in
/// from it.
pub fn way_in(from: Spot, to: Spot) -> Option<(Edge, (usize, usize))> {
    let way = route(from, to);
    let before = if way.len() > 1 { way[way.len() - 2] } else { from };
    let link = links().into_iter().find(|l| l.touches(before) && l.touches(to) && before != to)?;
    let edge = link.edge_of(to);
    let (x, y) = crossing(edge, link.along);
    Some((edge, (x.clamp(3, WORLD_W - 4), y.clamp(3, WORLD_H - 4))))
}

/// Where the roads and trails of a place come together, which is where people walk in to.
pub fn middle(spot: Spot) -> (usize, usize) {
    let (x, y) = if let Some(which) = ski_resort::part_of(spot) {
        ski_resort::hub(which)
    } else if let Some(part) = coast::part_of(spot) {
        coast::hub(part)
    } else {
        match spot.slug() {
            Some(casino_town::CASINO_AREA_SLUG) => (113, 78),
            Some(summer_camp::CAMP_AREA_SLUG) => summer_camp::HUB,
            // By the edge of the crater, to look in.
            Some(crater::CRATER_AREA_SLUG) => (142, 98),
            Some(deep_woods::FIRST) => (62, highway_row() as isize),
            _ if spot.row == 0 && !deep_woods::in_forest(spot) => ((WORLD_W / 2) as isize, highway_row() as isize),
            _ => ((WORLD_W / 2) as isize, (WORLD_H / 2) as isize + 1),
        }
    };
    (x as usize, y as usize)
}

/// Where somebody leaves a place for the one next to it: the tile just short of the edge.
pub fn way_out(here: Spot, next: Spot) -> Option<(usize, usize)> {
    way_in(next, here).map(|w| w.1)
}

/// About how long it takes to get from where somebody is to another place on the map, and to `end`
/// in it (or where its roads meet), in seconds: by the ways there are, as they come.
pub fn how_long(here: Spot, at: (usize, usize), to: Spot, end: Option<(usize, usize)>) -> f32 {
    let far = |a: (usize, usize), b: (usize, usize)| {
        let (dx, dy) = (a.0.abs_diff(b.0) as f32, a.1.abs_diff(b.1) as f32);
        dx.max(dy) + 0.41 * dx.min(dy)
    };
    let (mut spot, mut tile, mut tiles) = (here, at, 0.0);
    for next in route(here, to) {
        tiles += way_out(spot, next).map_or(0.0, |out| far(tile, out));
        tile = way_in(spot, next).map_or(tile, |w| w.1);
        spot = next;
    }
    tiles += far(tile, end.unwrap_or_else(|| middle(to)));
    // (Round the trees and the buildings, it's a bit more than that.)
    tiles * 1.15 / (PACE * TICKS_A_SECOND)
}

/// "about 40 seconds", "about 3 minutes".
pub fn about_long(secs: f32) -> String {
    if secs < 50.0 {
        return format!("about {} seconds", ((secs / 5.0).ceil() as u32 * 5).max(5));
    }
    match (secs / 60.0).round() as u32 {
        0 | 1 => "about a minute".to_string(),
        n => format!("about {n} minutes"),
    }
}

/// What a shop's asked to do says when it's for somebody who isn't in it ([`wanted_at`]): people's
/// own characters are never put anywhere, so they've to go there first and then it's done.
pub fn not_there(place: &str) -> String {
    format!("\u{1}{place}\u{2}")
}

/// The building somebody has to go to first, if that's what an answer says.
pub fn wanted_at(said: &str) -> Option<&str> {
    said.split_once('\u{1}')?.1.split_once('\u{2}').map(|p| p.0)
}

/// The only place there is a way in from, for the places that have just the one.
pub fn only_way_in(spot: Spot) -> Option<&'static str> {
    if deep_woods::in_forest(spot) {
        return Some("East Highway");
    }
    match spot.slug() {
        Some(crater::CRATER_AREA_SLUG) => Some("Cattle Ranch"),
        Some(logging_town::LOGGING_AREA_SLUG) => Some("Oak Savanna"),
        _ => None,
    }
}

/// Somewhere in particular in one of the areas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The place as a whole.
    All,
    /// A building there, to go into.
    Inside(&'static str),
    /// Somewhere out of doors.
    At(usize, usize),
}

/// What people call the things to be found in the areas: (what it's called, the area, what it is).
const MARKS: [(&[&str], &str, Mark); 61] = [
    (&["nephilim forest", "nephilim woods", "deep woods"], "summit-pass", Mark::All),
    (&["crater", "giant crater"], "dry-gulch", Mark::All),
    (&["logging town", "logging camp", "abandoned logging town", "lumber town"], "walnut-grove", Mark::All),
    (&["deadfall sawmill", "sawmill", "saw mill"], "walnut-grove", Mark::Inside("Deadfall Sawmill")),
    (&["sawdust burner"], "walnut-grove", Mark::Inside("Sawdust Burner")),
    (&["company store"], "walnut-grove", Mark::Inside("Company Store")),
    (&["foremans office"], "walnut-grove", Mark::Inside("Foreman's Office")),
    (&["leaning water tower", "water tower"], "walnut-grove", Mark::Inside("Leaning Water Tower")),
    (&["bunkhouse no 1", "bunkhouse 1", "bunkhouse one", "bunkhouse"], "walnut-grove", Mark::Inside("Bunkhouse No. 1")),
    (&["bunkhouse no 2", "bunkhouse 2", "bunkhouse two"], "walnut-grove", Mark::Inside("Bunkhouse No. 2")),
    (&["cookhouse"], "walnut-grove", Mark::Inside("Cookhouse")),
    (&["engine shed"], "walnut-grove", Mark::Inside("Engine Shed")),
    (&["ghost town", "deserted town", "abandoned town", "granite falls town"], "granite-falls", Mark::All),
    (&["waterfall", "falls", "overlook"], "granite-falls", Mark::At(111, 49)),
    (&["sheriffs office", "sheriff", "jail"], "granite-falls", Mark::Inside("Sheriff's Office")),
    (&["falls mercantile", "mercantile"], "granite-falls", Mark::Inside("Falls Mercantile")),
    (&["bijou cinema", "bijou", "cinema", "movie theater", "picture house"], "granite-falls", Mark::Inside("Bijou Cinema")),
    (&["silver spoon diner", "silver spoon", "diner"], "granite-falls", Mark::Inside("Silver Spoon Diner")),
    (&["falls courthouse", "courthouse"], "granite-falls", Mark::Inside("Falls Courthouse")),
    (&["pine rest motel", "pine rest", "motel"], "granite-falls", Mark::Inside("Pine Rest Motel")),
    (&["last drop gas", "last drop", "gas station"], "granite-falls", Mark::Inside("Last Drop Gas")),
    (&["number 9 quarry street", "number 9", "number nine"], "granite-falls", Mark::Inside("Number 9 Quarry Street")),
    (&["number 12 quarry street", "number 12", "number twelve"], "granite-falls", Mark::Inside("Number 12 Quarry Street")),
    (&["church of the falls", "falls church"], "granite-falls", Mark::Inside("Church of the Falls")),
    (&["falls schoolhouse", "schoolhouse"], "granite-falls", Mark::Inside("Falls Schoolhouse")),
    (&["cold crown", "ski resort", "ski slopes", "ski mountain", "slopes"], "deer-creek", Mark::All),
    (&["cold crown lodge", "ski lodge"], "deer-creek", Mark::Inside("Cold Crown Lodge")),
    (&["frosted mug"], "deer-creek", Mark::Inside("Frosted Mug")),
    (&["ski rental shop", "ski rental", "ski rentals"], "deer-creek", Mark::Inside("Ski Rental Shop")),
    (&["gondola station", "gondola"], "deer-creek", Mark::Inside("Gondola Station")),
    (&["midway grill"], "willow-marsh", Mark::Inside("Midway Grill")),
    (&["buried chalet", "chalet"], "willow-marsh", Mark::Inside("Buried Chalet")),
    (&["summit hut", "summit"], "hop-fields", Mark::Inside("Summit Hut")),
    (&["ski patrol hut", "ski patrol"], "old-mine", Mark::Inside("Ski Patrol Hut")),
    (&["snowcat garage"], "old-mine", Mark::Inside("Snowcat Garage")),
    (&["cold crown mine"], "old-mine", Mark::Inside("Cold Crown Mine")),
    (&["camp frost hollow", "summer camp", "abandoned summer camp"], "frost-hollow", Mark::All),
    (&["mess hall"], "frost-hollow", Mark::Inside("Mess Hall")),
    (&["camp office"], "frost-hollow", Mark::Inside("Camp Office")),
    (&["camp canteen", "canteen"], "frost-hollow", Mark::Inside("Camp Canteen")),
    (&["infirmary"], "frost-hollow", Mark::Inside("Infirmary")),
    (&["craft hut"], "frost-hollow", Mark::Inside("Craft Hut")),
    (&["owl cabin"], "frost-hollow", Mark::Inside("Owl Cabin")),
    (&["fox cabin"], "frost-hollow", Mark::Inside("Fox Cabin")),
    (&["bear cabin"], "frost-hollow", Mark::Inside("Bear Cabin")),
    (&["otter cabin"], "frost-hollow", Mark::Inside("Otter Cabin")),
    (&["boathouse"], "frost-hollow", Mark::Inside("Boathouse")),
    (&["lighthouse"], "north-ridge", Mark::At(96, 101)),
    (&["lighthouse keepers house", "keepers house"], "north-ridge", Mark::Inside("Lighthouse Keeper's House")),
    (&["coast", "ocean", "pacific", "pacific ocean", "sea", "seaside"], "north-ridge", Mark::All),
    (&["beach"], "old-orchard", Mark::At(120, 80)),
    (&["pier"], "old-orchard", Mark::At(112, 101)),
    (&["royal flush hotel", "royal flush"], "river-bend", Mark::Inside("Royal Flush Hotel")),
    (&["i do chapel", "wedding chapel", "chapel"], "river-bend", Mark::Inside("I Do Chapel")),
    (&["starlight theater", "starlight theatre", "starlight"], "river-bend", Mark::Inside("Starlight Theater")),
    (&["all night buffet", "buffet"], "river-bend", Mark::Inside("All-Night Buffet")),
    (&["last chance pawn", "pawn shop", "pawnshop"], "river-bend", Mark::Inside("Last Chance Pawn")),
    (&["golden bear casino", "golden bear", "casino", "casinos", "lucky bend"], "river-bend", Mark::Inside("Golden Bear Casino")),
    (&["high roller poker club", "poker club", "high roller"], "river-bend", Mark::Inside("High Roller Poker Club")),
    (&["lucky otter riverboat", "riverboat", "lucky otter"], "river-bend", Mark::Inside("Lucky Otter Riverboat")),
    (&["mine"], "old-mine", Mark::Inside("Cold Crown Mine")),
];

/// The names of the places of interest in an area, as they're written.
pub fn sights(spot: Spot) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (_, slug, mark) in &MARKS {
        if Some(*slug) == spot.slug() {
            if let Mark::Inside(name) = mark {
                if !out.contains(name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

fn words_in(line: &str, words: &str) -> bool {
    format!(" {line} ").contains(&format!(" {words} "))
}

/// The area, and the thing in it, that some words name ("the old lighthouse", "Frost Hollow"):
/// the longest name in them, and of two as long the one that's `here`.
pub fn find(text: &str, here: Spot) -> Option<(Spot, Mark)> {
    let line = bar::plain(&text.replace(['_', '-'], " "));
    let mut best: Option<((usize, bool), (Spot, Mark))> = None;
    let mut meant = |name: &str, spot: Spot, mark: Mark| {
        let rank = (name.len(), spot == here);
        if words_in(&line, name) && best.as_ref().map_or(true, |b| rank > b.0) {
            best = Some((rank, (spot, mark)));
        }
    };
    for spot in Spot::areas() {
        meant(&bar::plain(spot.name()), spot, Mark::All);
    }
    for (names, slug, mark) in &MARKS {
        let Some(spot) = Spot::from_slug(slug) else { continue };
        for name in *names {
            meant(name, spot, *mark);
        }
    }
    best.map(|b| b.1)
}

/// Where somebody's been told to go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Go {
    To(Spot, Mark),
    /// A building in town, by its name.
    InTown(String),
    /// A house somebody's had built, by its name, and where that is.
    House(Spot, String),
    /// Out by the road or trail on that side.
    Way(Edge),
    /// Back to town.
    Home,
    /// Out of whatever building they're in.
    Outside,
    /// Off somewhere, without saying where: that's for them to pick.
    Explore,
    /// No further: they stay where they've got to.
    Stop,
}

/// Is a line typed to a character asking to be put somewhere all at once ("teleport to the beach",
/// "fast travel to Frost Hollow")? That's done by clicking the place on the map, and only there:
/// told anything else, they go on foot or in a car.
pub fn wants_fast_travel(said: &str) -> bool {
    let line = format!(" {} ", bar::plain(&said.replace('-', " ")));
    let has = |w: &&str| line.contains(&format!(" {w} "));
    let not = ["dont", "do not", "never", "stop", "cant", "cannot", "why", "without", "not", "did", "didnt", "no"];
    !not.iter().any(has) && ["teleport", "warp", "fast travel"].iter().any(has)
}

/// Which side a word means.
pub fn side(word: &str) -> Option<Edge> {
    match bar::plain(word).as_str() {
        "north" | "up" => Some(Edge::North),
        "south" | "down" => Some(Edge::South),
        "east" | "right" => Some(Edge::East),
        "west" | "left" => Some(Edge::West),
        _ => None,
    }
}

/// What a line typed to a character says about going somewhere, if that's what it's about ("go to
/// Frost Hollow", "walk to the lighthouse", "head north"). `town` is the names of the buildings in
/// town. The bar, the gun shop, the bank and the casinos are left to those who see to them.
pub fn hear(said: &str, here: Spot, town: &[String]) -> Option<Go> {
    let line = bar::plain(said);
    let has = |any: &[&str]| any.iter().any(|w| words_in(&line, w));
    if has(&["dont", "do not", "never", "cant", "bet", "wager", "gamble", "coins", "gems", "buy", "sell", "drink", "order", "how do i", "what", "where", "who", "why"]) {
        return None;
    }
    let bare = ["please", "now", "ok", "okay", "hey", "lets", "can you", "could you", "will you", "would you", "i want you to", "you should", "and", "then"];
    let mut plain = line.clone();
    loop {
        let before = plain.len();
        for w in bare {
            plain = plain.strip_prefix(&format!("{w} ")).unwrap_or(&plain).to_string();
            plain = plain.strip_suffix(&format!(" {w}")).unwrap_or(&plain).to_string();
        }
        if plain.len() == before {
            break;
        }
    }
    match plain.as_str() {
        "explore" | "look around" | "wander" | "wander around" | "wander off" | "go exploring" | "explore the area" | "go for a walk" | "take a walk" | "walk around" | "have a look around" | "roam around" => return Some(Go::Explore),
        "stop" | "stop walking" | "stop driving" | "stop moving" | "stop there" | "stop here" | "stay there" | "stay here" | "stay put" | "stay where you are" | "stand still" | "wait here" | "wait there" | "halt" | "pull over" => return Some(Go::Stop),
        "go outside" | "step outside" | "go out" | "come outside" | "walk outside" | "head outside" | "get outside" | "leave the building" => return Some(Go::Outside),
        "go home" | "come home" | "head home" | "go back" | "come back" | "go back home" => return Some(Go::Home),
        _ => {}
    }
    let going = ["go", "head", "walk", "travel", "run", "hike", "drive", "ride", "keep going", "move"];
    for verb in going {
        let rest = plain.strip_prefix(&format!("{verb} "));
        if let Some(edge) = rest.map(|r| r.trim_start_matches("to the ").trim_end_matches(" from here")).and_then(|r| {
            ["north", "south", "east", "west"].contains(&r).then(|| side(r)).flatten()
        }) {
            return Some(Go::Way(edge));
        }
    }

    // What comes after "go to", "take me to" and so on is where.
    let after = [
        "go to", "go over to", "go up to", "go down to", "go back to", "go out to", "go on to", "go into", "go in", "go up", "go see", "go visit", "going to", "head to", "head over to", "head back to", "head up to", "head down to",
        "head for", "head into", "walk to", "walk over to", "walk up to", "walk down to", "walk back to", "walk into", "run to", "run over to", "hike to", "hike up to", "travel to", "travel over to", "drive to", "ride to", "move to", "return to",
        "come to", "come back to", "get to", "get over to", "get back to", "take me to", "take us to", "take me up to", "take me back to", "take a trip to", "take the trip to", "take a walk to", "take a hike to", "make your way to", "set off for", "set out for", "trip to",
        "visit", "explore", "check out", "enter",
    ];
    let (at, len) = after
        .iter()
        .filter_map(|a| format!(" {plain} ").find(&format!(" {a} ")).map(|i| (i, a.len())))
        .min_by_key(|&(i, len)| (i, Reverse(len)))?;
    let rest = &format!(" {plain} ")[at + 1 + len..];
    let end = [" and ", " then ", " please ", " with ", " so ", " for ", " to ", " again ", " right "].iter().filter_map(|w| rest.find(w)).min().unwrap_or(rest.len());
    let place = rest[..end.min(rest.len())].trim();
    let place = place.strip_prefix("the ").unwrap_or(place);
    if ["town", "home", "norcal", "norcal town", "the town", "back home", "main town"].contains(&place) {
        return Some(Go::Home);
    }
    if place == "outside" {
        return Some(Go::Outside);
    }
    if place.len() < 3 {
        return None;
    }
    // A building in town, unless there's one of that name here.
    let there = find(place, here);
    if there.map_or(true, |t| t.0 != here) {
        if let Some(name) = town.iter().find(|n| words_in(&bar::plain(n), place) || words_in(place, &bar::plain(n))) {
            let seen_to = [bar::BAR, gun_shop::SHOP, bank::BANK].iter().any(|b| name.eq_ignore_ascii_case(b));
            return (!seen_to).then(|| Go::InTown(name.clone()));
        }
    }
    match there? {
        // (The casinos'.)
        (_, Mark::Inside(name)) if casino::HOUSES.iter().any(|h| h.name == name) => None,
        (spot, mark) => Some(Go::To(spot, mark)),
    }
}

fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [most @ .., last] => format!("{} and {}", most.join(", "), last),
    }
}

/// What's said as somebody sets out for a place (`what` is the thing in it they're after, if it's
/// that and not just the place): how they're going, by way of where, and how long it'll be.
pub fn setting_out(name: &str, from: Spot, to: Spot, what: &str, car: Option<&str>, secs: f32) -> String {
    let going = car.map_or("walking".to_string(), |c| format!("driving the {c}"));
    let place = |s: Spot| if s.is_town() { "town".to_string() } else { s.name().to_string() };
    let there = match (what.is_empty(), from == to) {
        (true, _) => place(to),
        (false, true) => what.to_string(),
        (false, false) => format!("{what} in {}", place(to)),
    };
    let way = route(from, to);
    let through: Vec<String> = way.iter().take(way.len().saturating_sub(1)).map(|s| place(*s)).collect();
    let by = match through.len() {
        0 => String::new(),
        1..=3 => format!(", by way of {}", listed(&through.iter().map(String::as_str).collect::<Vec<_>>())),
        n => format!(", by way of {}, {} and {} more", through[0], through[1], n - 2),
    };
    format!("{name} is {going} to {there}{by}: {}.", about_long(secs))
}

/// And once they're there.
pub fn arrived(name: &str, to: Spot, what: &str, car: Option<&str>) -> String {
    let there = if what.is_empty() { if to.is_town() { "town".to_string() } else { to.name().to_string() } } else { what.to_string() };
    let got = car.map_or("got".to_string(), |c| format!("drove the {c}"));
    let about = if to.is_town() || !what.is_empty() { String::new() } else { format!(" It's {}.", super::ways::about(to)) };
    format!("{name} {got} to {there}.{about}")
}

/// What a mark's called: "the Mess Hall", "the lighthouse", or nothing for the place as a whole.
pub fn called(to: Spot, mark: Mark) -> String {
    match mark {
        Mark::Inside(b) => the(b),
        Mark::At(..) => MARKS.iter().find(|m| Some(m.1) == to.slug() && m.2 == mark).map(|m| format!("the {}", m.0[0])).or_else(|| super::land::sign_at(to, mark)).unwrap_or_default(),
        Mark::All => String::new(),
    }
}

/// A building's name as it's said in a sentence.
pub fn the(place: &str) -> String {
    if place.starts_with("The ") || place.contains("'s ") || place == super::storage::SHOP || place == super::cafe::SHOP || place == super::pets::SHOP || place == super::hospital::SHOP {
        place.to_string()
    } else {
        format!("the {place}")
    }
}

/// What a tile is like underfoot: dearer the harder the going, or not to be walked on at all.
fn going(t: TileKind) -> Option<u32> {
    if !t.is_land_walkable() {
        return None;
    }
    Some(match t {
        t if t.is_paved() => 10,
        TileKind::Forest => 40,
        TileKind::Hills => 24,
        // (Round the flower beds, sooner than over them.)
        TileKind::FlowerBed => 60,
        _ => 15,
    })
}

/// The same by car: by the road if there's any way round by it, unless it's one that doesn't mind.
fn going_by_car(t: TileKind, rough: bool) -> Option<u32> {
    let on_foot = going(t)?;
    Some(match t {
        // (Up on the sidewalk only if it has to.)
        TileKind::Sidewalk => 22,
        t if t.is_paved() => 10,
        _ if rough => on_foot,
        TileKind::Forest => 160,
        TileKind::Hills => 90,
        _ => 40,
    })
}

/// How far people's own characters get in a tick, in tiles: about as fast as a brisk walk, and the
/// same by car as on foot.
pub const PACE: f32 = 0.17;
const TICKS_A_SECOND: f32 = 20.0;

/// How somebody's getting about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Foot,
    Car { rough: bool },
}

impl By {
    /// How this unit is, outdoors.
    pub fn of(u: &crate::world::Unit) -> By {
        car_lot::driving(u).map_or(By::Foot, |i| By::Car { rough: car_lot::STOCK[i].rough })
    }
}

/// How hard the going is on each tile, with whatever's standing there in the way.
fn ground(world: &World, by: By) -> Vec<Option<u32>> {
    let solid = world.solid();
    let mut cost: Vec<Option<u32>> = world
        .tiles
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let hard = match by {
                By::Foot => going(t),
                By::Car { rough } => going_by_car(t, rough),
            }?;
            match solid.cell(i % WORLD_W, i / WORLD_W) {
                Cell::Open => Some(hard),
                // (Not round the back of a building if there's another way.)
                Cell::Behind => Some(hard * 3),
                Cell::Solid => None,
            }
        })
        .collect();
    // A car's wider than a tile: it gives things room if there is any.
    if let By::Car { .. } = by {
        for y in 1..WORLD_H - 1 {
            for x in 1..WORLD_W - 1 {
                if let Some(c) = cost[y * WORLD_W + x].as_mut() {
                    if [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].iter().any(|&(x, y)| solid.on(x, y)) {
                        *c += 25;
                    }
                }
            }
        }
    }
    cost
}

/// The nearest tile somebody can stand on: out of the water, and with nothing standing on it already.
pub fn footing(world: &World, (x, y): (usize, usize)) -> (usize, usize) {
    let solid = world.solid();
    let far = |i: usize| (i % WORLD_W).abs_diff(x).pow(2) + (i / WORLD_W).abs_diff(y).pow(2);
    let free = |i: &usize| {
        let (x, y) = (i % WORLD_W, i / WORLD_W);
        world.tiles[*i].is_land_walkable() && solid.cell(x, y) == Cell::Open && (2..WORLD_W - 2).contains(&x) && (2..WORLD_H - 2).contains(&y)
    };
    (0..world.tiles.len()).filter(free).min_by_key(|&i| far(i)).map_or((x, y), |i| (i % WORLD_W, i / WORLD_W))
}

/// A way on foot from one tile to another, by the paths where there are any and round water, cliffs,
/// buildings, trees and anything else that's in the way; if there's no getting there, to the nearest there is to it. The tiles in order,
/// without the first.
pub fn path(world: &World, from: (usize, usize), to: (usize, usize)) -> Vec<(usize, usize)> {
    path_by(world, from, to, By::Foot)
}

/// The same, on foot or by car. A car's way is given by where it turns, not tile by tile.
pub fn path_by(world: &World, from: (usize, usize), to: (usize, usize), by: By) -> Vec<(usize, usize)> {
    let at = |x: usize, y: usize| y * WORLD_W + x;
    let cost = ground(world, by);
    let from = (from.0.clamp(1, WORLD_W - 2), from.1.clamp(1, WORLD_H - 2));
    let far = |x: usize, y: usize| x.abs_diff(to.0).pow(2) + y.abs_diff(to.1).pow(2);
    let mut best = vec![u32::MAX; WORLD_W * WORLD_H];
    let mut back = vec![usize::MAX; WORLD_W * WORLD_H];
    let mut heap = BinaryHeap::from([(Reverse(0u32), from)]);
    best[at(from.0, from.1)] = 0;
    let mut nearest = (far(from.0, from.1), from);
    while let Some((Reverse(d), (x, y))) = heap.pop() {
        if d > best[at(x, y)] {
            continue;
        }
        if far(x, y) < nearest.0 {
            nearest = (far(x, y), (x, y));
            if nearest.0 == 0 {
                break;
            }
        }
        for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, ny) = ((x as isize + dx) as usize, (y as isize + dy) as usize);
            if nx < 1 || ny < 1 || nx > WORLD_W - 2 || ny > WORLD_H - 2 {
                continue;
            }
            let Some(c) = cost[at(nx, ny)] else { continue };
            // (No cutting corners.)
            if dx != 0 && dy != 0 && (cost[at(nx, y)].is_none() || cost[at(x, ny)].is_none()) {
                continue;
            }
            let d = d + if dx != 0 && dy != 0 { c * 14 / 10 } else { c };
            if d < best[at(nx, ny)] {
                best[at(nx, ny)] = d;
                back[at(nx, ny)] = at(x, y);
                heap.push((Reverse(d), (nx, ny)));
            }
        }
    }
    let mut way = Vec::new();
    let mut i = at(nearest.1 .0, nearest.1 .1);
    while i != at(from.0, from.1) && i != usize::MAX {
        way.push((i % WORLD_W, i / WORLD_W));
        i = back[i];
    }
    way.reverse();
    if by == By::Foot {
        return way;
    }
    // As far in one go as it can without leaving the sort of ground it's on.
    const STRETCH: usize = 10;
    let mut turns = Vec::new();
    let (mut here, mut i) = (from, 0);
    while i < way.len() {
        let mut worst = 0;
        let mut on_to = i;
        for (j, &(x, y)) in way.iter().enumerate().skip(i).take(STRETCH) {
            worst = worst.max(cost[at(x, y)].unwrap_or(u32::MAX));
            if straight(here, (x, y)).all(|(x, y)| cost[at(x, y)].is_some_and(|c| c <= worst)) {
                on_to = j;
            }
        }
        here = way[on_to];
        turns.push(here);
        i = on_to + 1;
    }
    turns
}

/// The tiles gone over in a straight line from the middle of one to the middle of another, less the first.
fn straight(a: (usize, usize), b: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    let (dx, dy) = (b.0 as f32 - a.0 as f32, b.1 as f32 - a.1 as f32);
    let n = (dx.abs().max(dy.abs()) * 3.0).ceil().max(1.0) as usize;
    let first = a;
    (1..=n).map(move |k| {
        let t = k as f32 / n as f32;
        ((a.0 as f32 + 0.5 + dx * t) as usize, (a.1 as f32 + 0.5 + dy * t) as usize)
    }).filter(move |t| *t != first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(slug: &str) -> Spot {
        Spot::from_slug(slug).unwrap()
    }

    #[test]
    fn there_is_a_way_to_everywhere_and_only_by_the_ways_in() {
        for from in Spot::all() {
            for to in Spot::all() {
                let way = route(from, to);
                assert_eq!(way.last().copied().unwrap_or(from), to);
                let mut here = from;
                for &next in &way {
                    assert!(links().iter().any(|l| l.touches(here) && l.touches(next)), "{} to {}", here.name(), next.name());
                    if let (Some(gate), false) = (only_way_in(next), deep_woods::in_forest(here)) {
                        assert_eq!(here.name(), gate, "into {}", next.name());
                    }
                    here = next;
                }
            }
        }
        assert_eq!(way_in(Spot::TOWN, at("dry-gulch")).unwrap().0, Edge::West);
        assert_eq!(way_in(Spot::TOWN, at("walnut-grove")).unwrap().0, Edge::North);
        assert_eq!(way_in(Spot::TOWN, Spot::TOWN), None);
    }

    #[test]
    fn every_area_can_be_walked_into_and_its_buildings_got_to() {
        for spot in Spot::areas() {
            let world = World::generate_area(7, spot);
            let gap = |p: (usize, usize), q: (usize, usize)| p.0.abs_diff(q.0).max(p.1.abs_diff(q.1));
            for from in Spot::all().into_iter().filter(|s| links().iter().any(|l| l.touches(spot) && l.touches(*s)) && *s != spot) {
                let door = way_in(from, spot).unwrap().1;
                let way = path(&world, door, middle(spot));
                assert!(way.len() > 20 && gap(*way.last().unwrap(), middle(spot)) <= 3, "{} from {}: {:?}", spot.name(), from.name(), way.last());
            }
            let known = sights(spot);
            for s in &world.custom_structures {
                assert!(known.contains(&s.name.as_str()), "{} in {} has no name to be asked for by", s.name, spot.name());
                assert!(world.interior_plane(s.x, s.y).is_some(), "{}", s.name);
            }
            for name in known {
                assert!(world.custom_structures.iter().any(|s| s.name == name), "{name} isn't in {}", spot.name());
            }
            for (names, slug, mark) in &MARKS {
                if let (Mark::At(x, y), true) = (*mark, Some(*slug) == spot.slug()) {
                    let way = path(&world, middle(spot), (x, y));
                    assert!(gap(*way.last().unwrap(), (x, y)) <= 2, "{names:?}: {:?}", way.last());
                }
            }
        }
    }

    #[test]
    fn plain_words_say_where_to_go() {
        let town: Vec<String> = ["Loggers Bar", "Gun Shop", "Pioneer Bank", "Town Hall", "Village Library & Studio", "Redwood General Store", "Lurve Mansion"].map(String::from).to_vec();
        let hear = |s: &str| hear(s, Spot::TOWN, &town);
        let all = |slug: &str| Some(Go::To(at(slug), Mark::All));
        let inside = |slug: &str, b: &'static str| Some(Go::To(at(slug), Mark::Inside(b)));
        for (said, want) in [
            ("go to Frost Hollow", all("frost-hollow")),
            ("Can you go to the old mine please?", all("old-mine")),
            ("travel to Fern Canyon", all("fern-canyon")),
            ("take me to the crater", all("dry-gulch")),
            ("let's go explore the nephilim forest", all("summit-pass")),
            ("hike up to High Pass and look around", all("high-pass")),
            ("go to the ski resort", all("deer-creek")),
            ("walk to the lighthouse", Some(Go::To(at("north-ridge"), Mark::At(96, 101)))),
            ("visit the mess hall", inside("frost-hollow", "Mess Hall")),
            ("go to the sawmill", inside("walnut-grove", "Deadfall Sawmill")),
            ("go to the Royal Flush Hotel", inside("river-bend", "Royal Flush Hotel")),
            ("head north", Some(Go::Way(Edge::North))),
            ("go east please", Some(Go::Way(Edge::East))),
            ("go back to town", Some(Go::Home)),
            ("go home", Some(Go::Home)),
            ("go outside", Some(Go::Outside)),
            ("explore", Some(Go::Explore)),
            ("go to the library", Some(Go::InTown("Village Library & Studio".into()))),
            ("go to town hall", Some(Go::InTown("Town Hall".into()))),
            // Other people's business, or nobody's.
            ("go to the bar", None),
            ("go to the bank", None),
            ("go to the gun shop", None),
            ("go to the casino", None),
            ("go to the riverboat", None),
            ("don't go to Frost Hollow", None),
            ("bet 5 coins on the bear", None),
            ("what is at Frost Hollow?", None),
            ("tell me about the mine", None),
            ("go to bed", None),
            ("have a beer", None),
            ("hello there", None),
        ] {
            assert_eq!(hear(said), want, "{said}");
        }
    }

    #[test]
    fn trips_are_told_as_they_go() {
        let far = how_long(Spot::TOWN, (120, 76), at("dry-gulch"), None);
        assert!((60.0..1200.0).contains(&far), "{far}");
        let t = setting_out("Rowan", Spot::TOWN, at("dry-gulch"), "", None, far);
        assert!(t.starts_with("Rowan is walking to Dry Gulch, by way of ") && t.ends_with(" minutes."), "{t}");
        let hall = Mark::Inside("Mess Hall");
        let t = setting_out("Rowan", Spot::TOWN, at("frost-hollow"), &called(at("frost-hollow"), hall), Some("Golf Cart"), 200.0);
        assert!(t.starts_with("Rowan is driving the Golf Cart to the Mess Hall in Frost Hollow") && t.ends_with(": about 3 minutes."), "{t}");
        assert_eq!(setting_out("Rowan", Spot::TOWN, Spot::TOWN, "the Gun Shop", None, 12.0), "Rowan is walking to the Gun Shop: about 15 seconds.");
        assert_eq!(arrived("Rowan", at("south-woods"), "", None), "Rowan got to South Woods. It's open country, with nothing built on it yet.");
        assert_eq!(wanted_at(&format!("Oh. {}", not_there("Gun Shop"))), Some("Gun Shop"));
        assert_eq!(wanted_at("Oh."), None);
    }

    /// Asked to do something in a shop they aren't in, somebody's own character has to go there
    /// first: they aren't put in it, and nothing's changed hands.
    #[test]
    fn nothing_is_done_in_a_shop_till_they_are_in_it() {
        use super::super::{auction, grocer, storage};
        let now = 1_700_000_000;
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let id = world.spawn_unit(crate::Race::Human, 120.0, 76.0, crate::Traits(0)).unwrap();
        let ui = world.units.iter().position(|u| u.id == id).unwrap();
        world.units[ui].cars = 1;
        gun_shop::buy(&mut world, id, "Trail Knife", 500, now).unwrap();
        world.exit_home(id);
        world.units[ui].own_mind = true;
        auction::step(&mut world, now);
        let lot = world.auction.lots.first().map(|l| l.id.to_string()).unwrap_or_default();
        let (before, lots) = (format!("{:?}", world.units[ui]), world.auction.clone());
        let mut acct = bank::Account::default();
        let whys: Vec<(&str, String)> = vec![
            (gun_shop::SHOP, gun_shop::buy(&mut world, id, "Riot Shield", 5000, now).unwrap_err()),
            (gun_shop::SHOP, gun_shop::sell(&mut world, id, "Trail Knife", now).unwrap_err()),
            (grocer::SHOP, grocer::buy(&mut world, id, "Orchard Apple", 2, 500, now).unwrap_err()),
            (car_lot::SHOP, car_lot::buy(&mut world, id, car_lot::STOCK[3].name, 90_000, now).unwrap_err()),
            (car_lot::SHOP, car_lot::sell(&mut world, id, car_lot::STOCK[0].name, now).unwrap_err()),
            (car_lot::SHOP, car_lot::take_out(&mut world, id, car_lot::STOCK[0].name, now).unwrap_err()),
            (bar::BAR, bar::order(&mut world, id, "stout", 1, true, 500, now).unwrap_err()),
            (bar::BAR, bar::order(&mut world, id, "stout", 1, false, 500, now).unwrap_err()),
            (bar::BAR, bar::sit(&mut world, id, None, now).unwrap_err()),
            (bank::BANK, bank::open(&mut world, id, &mut acct, now).unwrap_err()),
            (auction::SHOP, auction::list(&mut world, id, "me", "Trail Knife", 1, 5, 600, now).unwrap_err()),
            (storage::SHOP, storage::rent(&mut world, id, "me", 0, 500, now).unwrap_err()),
        ];
        for (shop, why) in whys {
            assert_eq!(wanted_at(&why), Some(shop), "{why}");
        }
        if !lot.is_empty() {
            assert_eq!(wanted_at(&auction::bid(&mut world, id, "me", &lot, None, (100_000, 0), now).unwrap_err()), Some(auction::SHOP));
        }
        assert_eq!(format!("{:?}", world.units[ui]), before);
        assert_eq!(world.auction, lots);
        assert!(world.storage.lockers.is_empty());
        assert_eq!(acct, bank::Account::default());
    }

    #[test]
    fn asking_for_fast_travel_is_heard_for_what_it_is() {
        for (said, want) in [
            ("teleport to the beach", true),
            ("Teleport Rowan to the Gun Shop please", true),
            ("fast travel to Frost Hollow", true),
            ("fast-travel home", true),
            ("warp to the lighthouse", true),
            ("don't teleport to the beach", false),
            ("why did you teleport to the bar", false),
            ("go to the beach", false),
            ("travel to the beach, fast", false),
            ("walk to the bar without teleporting", false),
        ] {
            assert_eq!(wants_fast_travel(said), want, "{said}");
        }
        assert_eq!(hear("stop walking", Spot::TOWN, &[]), Some(Go::Stop));
        assert_eq!(hear("Stay here please", Spot::TOWN, &[]), Some(Go::Stop));
    }

    /// From anywhere people start, the way on to the next place can be walked to and driven to.
    #[test]
    fn every_way_out_can_be_walked_to() {
        let gap = |p: (usize, usize), q: (usize, usize)| p.0.abs_diff(q.0).max(p.1.abs_diff(q.1));
        for spot in Spot::all() {
            let world = if spot.is_town() { World::generate_for_world_id("norcal-town", 7) } else { World::generate_area(7, spot) };
            for next in Spot::all().into_iter().filter(|s| *s != spot && links().iter().any(|l| l.touches(spot) && l.touches(*s))) {
                let out = way_out(spot, next).unwrap();
                for by in [By::Foot, By::Car { rough: false }] {
                    let way = path_by(&world, footing(&world, middle(spot)), out, by);
                    assert!(gap(*way.last().unwrap(), out) <= 3, "{} to {} {by:?}: {:?}, not {out:?}", spot.name(), next.name(), way.last());
                }
            }
        }
        // And in town and at Lucky Bend, every building from the road in.
        for spot in [Spot::TOWN, at(casino_town::CASINO_AREA_SLUG)] {
            let world = if spot.is_town() { World::generate_for_world_id("norcal-town", 7) } else { World::generate_area(7, spot) };
            let door = way_in(if spot.is_town() { at("south-woods") } else { route(spot, Spot::TOWN)[0] }, spot).unwrap().1;
            for s in world.custom_structures.iter().filter(|s| world.interior_plane(s.x, s.y).is_some()) {
                let front = (s.x, (s.y + 1).min(WORLD_H - 2));
                let way = path(&world, footing(&world, door), front);
                assert!(gap(*way.last().unwrap(), front) <= 5, "{} in {}: {:?}, not {front:?}", s.name, spot.name(), way.last());
            }
        }
    }
}
