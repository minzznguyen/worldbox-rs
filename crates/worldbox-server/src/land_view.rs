//! The Construction Company as the page and an AI see it: the land for sale and the houses Walt
//! builds, what a character owns, and the things that can be done there by name. Shared with the
//! game's server-free mode (local.rs), like `shop_view`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::travel::Go;
use worldbox_core::village::{auction, bar, land, travel, ways, Spot};
use worldbox_core::{parse_pixel_art, Unit, World, MAX_STRUCT_ART_DIM};

const BOARD_LINE: &str = "Here's Walt's board: the land for sale and the houses he builds on it, all for gems.";

fn picture(art: &str) -> String {
    parse_pixel_art(art, MAX_STRUCT_ART_DIM).map(|p| super::icons::pixels_data_url(art, p.width, p.height, &p.pixels)).unwrap_or_default()
}

/// The house on a lot, if there's one.
pub fn picture_on(world: &World, code: u16) -> Option<String> {
    world.land.holding(code)?.home.as_ref().map(|h| picture(&h.art()))
}

/// What a house of Walt's looks like in these colours, as the page shows it.
pub fn house_picture(plan: usize, wall: usize, roof: usize) -> String {
    let h = land::Home { plan: (plan % land::PLANS.len()) as u8, wall: (wall % land::WALLS.len()) as u8, roof: (roof % land::ROOFS.len()) as u8, name: String::new(), ready: 0 };
    picture(&h.art())
}

fn lot(world: &World, p: &land::Plot, who: Option<&str>) -> Value {
    let h = world.land.holding(p.code);
    let yours = h.is_some_and(|h| !h.owner.is_empty() && who == Some(h.owner.as_str()));
    let (w, d) = p.size();
    let (x0, y0, x1, y1) = p.rect();
    json!({
        "code": p.code, "n": p.n, "address": p.address(), "area": p.area(), "slug": p.spot.slug(), "col": p.spot.col, "row": p.spot.row, "at": [p.x, p.y], "rect": [x0, y0, x1, y1],
        "far": from_town(p.spot, Some((p.x, p.y + 1))),
        "large": p.large, "size": format!("{w} by {d}"), "gems": p.gems(),
        "state": match h { _ if yours => "yours", Some(h) if h.up => "auction", Some(_) => "sold", None => "sale" },
        "owner": h.map(|h| &h.owner_name), "house": h.and_then(|h| h.home.as_ref()).map(|h| &h.name),
    })
}

/// How long it is from the middle of town to a place (and to a tile in it), going by the ways there
/// are: "about 3 minutes". The same however they go, since walking and driving take as long.
fn from_town(spot: Spot, to: Option<(usize, usize)>) -> String {
    travel::about_long(travel::how_long(Spot::TOWN, travel::middle(Spot::TOWN), spot, to))
}

/// An area on the board's map: what's there, how far out it is, and what's next to it.
fn area(s: Spot) -> Value {
    json!({
        "col": s.col, "row": s.row, "slug": s.slug(), "name": s.name(), "town": s.is_town(),
        "about": if s.is_town() { "the town itself, with its shops, its roads and its people".to_string() } else { ways::about(s) },
        "far": if s.is_town() { Value::Null } else { json!(from_town(s, None)) },
        "next": ways::ways_from(s).into_iter().map(|(edge, _, to, road)| json!({ "way": edge.word(), "name": if to.is_town() { "Town" } else { to.name() }, "col": to.col, "row": to.row, "road": road })).collect::<Vec<_>>(),
    })
}

/// All the land there is and who has it, as `who` ([`auction::tag`], or nobody) sees it, and the
/// houses that can go on it.
pub fn board(world: &World, who: Option<&str>) -> Value {
    json!({
        "open": land::shop_at(world).is_some(),
        "keeper": land::KEEPER,
        "fee_percent": auction::FEE_PERCENT,
        "build_secs": land::BUILD_SECS,
        // The country as the board's map has it, row by row.
        "areas": (0..ways::GRID_SIZE).flat_map(|row| (0..ways::GRID_SIZE).map(move |col| Spot::new(col, row))).map(area).collect::<Vec<_>>(),
        "lots": land::plots().iter().filter(|p| !world.land.shut.contains(&p.code)).map(|p| lot(world, p, who)).collect::<Vec<_>>(),
        "plans": land::PLANS.iter().enumerate().map(|(i, p)| json!({ "id": i, "name": p.name, "price": p.price, "large": p.large, "note": p.note, "keeps": p.keeps, "garage": p.garage.len(), "picture": house_picture(i, 0, 0) })).collect::<Vec<_>>(),
        "walls": land::WALLS.iter().map(|(name, c)| json!({ "name": name, "colour": c[0] })).collect::<Vec<_>>(),
        "roofs": land::ROOFS.iter().map(|(name, c)| json!({ "name": name, "colour": c[0] })).collect::<Vec<_>>(),
    })
}

/// The same for an AI: just what's for sale, in few words.
pub fn for_sale(world: &World) -> Value {
    let mut areas: Vec<(Spot, Vec<String>)> = Vec::new();
    for p in land::plots().iter().filter(|p| world.land.for_sale(p.code)) {
        let said = format!("{} ({}, {} gems)", p.address(), if p.large { "large" } else { "small" }, p.gems());
        match areas.iter_mut().find(|a| a.0 == p.spot) {
            Some(a) => a.1.push(said),
            None => areas.push((p.spot, vec![said])),
        }
    }
    json!({
        "land_for_sale": areas.into_iter().flat_map(|a| a.1).collect::<Vec<_>>(),
        "houses_walt_builds": land::PLANS.iter().map(|p| json!({ "plan": p.name, "gems": p.price, "cars_it_holds": p.garage.len(), "needs_a_large_lot": p.large, "about": p.note })).collect::<Vec<_>>(),
        "wall_colours": land::WALLS.iter().map(|w| w.0).collect::<Vec<_>>(),
        "roof_colours": land::ROOFS.iter().map(|w| w.0).collect::<Vec<_>>(),
        "note": "Land and houses both cost gems, never coins. Everything on this list is open ground with nothing on it. A house takes about a minute to go up. Land and houses are sold at the Auction House, for gems, which keeps 15%.",
    })
}

/// How a character stands with the company: what they own.
pub fn view(world: &World, u: &Unit, who: &str, now: i64) -> Value {
    json!({
        "in_town": land::shop_at(world).is_some(),
        "in_shop": land::in_shop(world, u),
        "owned": world.land.held.iter().filter(|h| !who.is_empty() && h.owner == who).map(|h| {
            let p = h.at();
            json!({
                "code": h.plot, "address": p.address(), "area": p.area(), "slug": p.spot.slug(), "at": [p.x, p.y], "large": p.large, "what": h.what(), "up": h.up, "locked": h.locked, "worth": h.worth(),
                "house": h.home.as_ref().map(|o| json!({
                    "name": o.name, "plan": o.plan, "plan_name": o.plan().name, "wall": o.wall, "roof": o.roof, "price": o.plan().price,
                    "ready": o.ready, "building": now < o.ready, "picture": picture(&o.art()),
                })),
                "deed": picture(&h.deed().art),
            })
        }).collect::<Vec<_>>(),
    })
}

/// Something to do at the Construction Company, or with land of theirs.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "buy" (land), "build" (a house on it) or "visit" (go to land of theirs, or to
    /// anybody's house).
    pub what: String,
    /// Which lot, in words ("Lot 2, Oak Savanna", or a house's name) or as "#" and its code.
    pub lot: String,
    /// The house to build: which plan, the colours, and what it's to be called.
    pub plan: Option<usize>,
    pub wall: Option<usize>,
    pub roof: Option<usize>,
    pub name: String,
}

impl Ask {
    /// One out of what the page or an AI sends: `lot`, and for a house `plan`, `walls`, `roof` and
    /// `name`.
    pub fn from(what: &str, v: &Value) -> Result<Self, String> {
        let text = |keys: &[&str]| -> String {
            keys.iter().filter_map(|k| v.get(*k)).find(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.chars().take(120).collect())).unwrap_or_default().trim().to_string()
        };
        let mut ask = Ask { what: what.to_string(), lot: text(&["lot", "land", "where", "item"]), ..Default::default() };
        // (A bare number's a lot's number, and not much to go on.)
        if ask.lot.parse::<u16>().is_ok() {
            ask.lot = format!("lot {}", ask.lot);
        }
        match what {
            "go" | "leave" | "visit" => {}
            "buy" => {
                let area = text(&["area", "place"]);
                if !area.is_empty() && land::area_in(&ask.lot).is_none() {
                    ask.lot = format!("{} in {area}", if ask.lot.is_empty() { "a lot" } else { &ask.lot });
                }
            }
            "build" => {
                let pick = |keys: &[&str], n: usize, of: fn(&str) -> Option<usize>, kind: &str, all: String| -> Result<Option<usize>, String> {
                    let said = text(keys);
                    if said.is_empty() {
                        return Ok(None);
                    }
                    said.parse::<usize>().ok().filter(|i| *i < n).or_else(|| of(&said)).map(Some).ok_or_else(|| format!("Walt has no {kind} called '{said}'. There's {all}."))
                };
                ask.plan = pick(&["plan", "house", "kind"], land::PLANS.len(), land::plan_in, "house", list(land::PLANS.iter().map(|p| p.name)))?;
                if ask.plan.is_none() {
                    return Err(format!("Say which house: {}.", list(land::PLANS.iter().map(|p| p.name))));
                }
                ask.wall = pick(&["walls", "wall", "wall_colour", "wall_color", "colour", "color"], land::WALLS.len(), land::wall_in, "wall colour", list(land::WALLS.iter().map(|p| p.0)))?;
                ask.roof = pick(&["roof", "roof_colour", "roof_color"], land::ROOFS.len(), land::roof_in, "roof", list(land::ROOFS.iter().map(|p| p.0)))?;
                ask.name = text(&["called", "house_name", "name"]);
            }
            other => return Err(format!("'{other}' isn't something to do at the Construction Company.")),
        }
        Ok(ask)
    }

    /// Whether it's done at the company, and so in town.
    pub fn needs_shop(&self) -> bool {
        matches!(self.what.as_str(), "go" | "buy" | "build")
    }
}

fn list(names: impl Iterator<Item = &'static str>) -> String {
    let all: Vec<&str> = names.collect();
    match all.as_slice() {
        [most @ .., last] if !most.is_empty() => format!("{} and {last}", most.join(", ")),
        _ => all.join(""),
    }
}

/// Does it, with `gems` to spend: what it cost, and what happened. (Going to
/// see a house is for whoever does the travelling.)
pub fn act(world: &mut World, unit_id: u32, who: &str, ask: &Ask, gems: i64, now: i64) -> Result<land::Deal, String> {
    let just = |text: String| land::Deal { text, ..Default::default() };
    match ask.what.as_str() {
        "go" => land::go(world, unit_id, now).map(just),
        "leave" => land::leave(world, unit_id, now).map(just),
        "buy" => land::buy(world, unit_id, who, &ask.lot, gems, now),
        "build" => match ask.plan {
            Some(plan) => land::build(world, unit_id, who, &ask.lot, &land::Wanted { plan, wall: ask.wall, roof: ask.roof, name: ask.name.clone() }, gems, now),
            None => Err(format!("Say which house: {}.", list(land::PLANS.iter().map(|p| p.name)))),
        },
        other => Err(format!("'{other}' isn't something to do at the Construction Company.")),
    }
}

/// Where the land or the house somebody wants to go to is: which lot, and the house's name if it's
/// finished. (Their own, or anybody's house by its name.)
pub fn find(world: &World, who: &str, text: &str, now: i64) -> Result<(&'static land::Plot, Option<String>), String> {
    let line = format!(" {} ", bar::plain(text));
    let named = world.land.held.iter().find(|h| h.home.as_ref().is_some_and(|o| line.contains(&format!(" {} ", bar::plain(&o.name)))));
    let h = match named {
        Some(h) => h,
        // (Just "my house" is the one they've put the most into.)
        None => {
            let mine = world.land.held.iter().filter(|h| !who.is_empty() && h.owner == who);
            let loose = !text.trim().starts_with('#') && line.split_whitespace().all(|w| matches!(w, "my" | "your" | "the" | "own" | "house" | "home" | "place" | "land" | "lot" | "property" | "new"));
            match mine.max_by_key(|h| (h.home.as_ref().is_some_and(|o| now >= o.ready), h.worth())) {
                Some(h) if loose => h,
                _ => land::choose_own(world, who, text)?,
            }
        }
    };
    let p = land::plot(h.plot).ok_or_else(|| "That lot isn't on the map.".to_string())?;
    Ok((p, h.home.as_ref().filter(|o| now >= o.ready).map(|o| o.name.clone())))
}

/// The house somebody means to drive to, if it's one that's been built: their own ("my house", or
/// just "home", or "the garage"), or anybody's by its name.
pub fn house_meant(world: &World, who: &str, text: &str, now: i64) -> Option<Go> {
    let line = format!(" {} ", bar::plain(text)).replace(" garage ", " house ").replace(" driveway ", " house ");
    // ("Drive to the Larches" may come without its "the".)
    let named = houses(world).into_iter().find(|h| {
        let h = bar::plain(h);
        line.contains(&format!(" {} ", h.strip_prefix("the ").unwrap_or(&h)))
    });
    let own = ["my", "your", "our", "own"].iter().any(|w| line.contains(&format!(" {w} "))) || matches!(line.trim(), "home" | "house" | "the house");
    if named.is_none() && !own {
        return None;
    }
    let (p, house) = find(world, who, named.as_deref().unwrap_or(line.trim()), now).ok()?;
    house.map(|h| Go::House(p.spot, h))
}

/// The names of the houses that people have built, finished ones: for telling when one's meant.
pub fn houses(world: &World) -> Vec<String> {
    world.land.held.iter().filter_map(|h| h.home.as_ref()).map(|h| h.name.clone()).collect()
}

/// What a line typed to a character wants of the Construction Company.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The board: what's for sale, or the houses there are.
    Board { build: bool },
    Do(Ask),
}

impl Heard {
    pub fn shows(&self) -> bool {
        matches!(self, Heard::Board { .. })
    }
}

/// Makes out what a line typed to a character wants with land and houses ("buy a lot in Oak
/// Savanna", "build a log cabin on it called The Den", "go to my house", "what land is for sale?"),
/// if anything. `houses` is the names of those there are. As with the bar, this is how the game
/// itself follows such a line when there's no AI playing the character to do it.
pub fn hear(said: &str, houses: &[String]) -> Option<Heard> {
    // ("A lot of ammo" is no land.)
    let line = format!(" {} ", bar::plain(said)).replace(" a lot of ", " much ").replace(" lots of ", " much ");
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    if has(&["dont", "do not", "never", "auction", "auctions", "auctioned", "auctioning", "bid", "car", "cars", "how do i", "how to"]) {
        return None;
    }
    let words = line.split_whitespace().count();
    let shop = has(&["construction company", "construction", "walt", "walts", "foreman", "builder", "builders", "land office"]);
    let ground = has(&["land", "lot", "lots", "plot", "plots", "acre", "acres", "property", "properties", "real estate", "parcel"]);
    let plan = land::plan_in(&line);
    let house = plan.is_some() || has(&["house", "houses", "home", "homes"]);
    let asking = has(&["what", "whats", "which", "where", "how much", "how many", "any", "is", "are", "is there", "are there", "show", "see", "look at", "browse", "list", "open", "pull up", "do", "does", "can i"]);
    let place = |what: &str, lot: String| Some(Heard::Do(Ask { what: what.to_string(), lot, ..Default::default() }));

    // Off to somebody's house, or to land of their own
    const GO: [&str; 21] = [
        "go to", "go into", "go in", "go see", "go inside", "go back to", "go over to", "walk to", "walk over to", "walk into", "head to", "head over to", "head back to", "travel to", "run to", "visit", "take me to", "return to", "come to", "enter", "going to",
    ];
    if let Some(at) = GO.iter().filter_map(|g| line.find(&format!(" {g} ")).map(|i| i + g.len() + 2)).max() {
        let rest = format!(" {} ", &line[at.min(line.len())..].trim());
        if let Some(h) = houses.iter().find(|h| rest.contains(&format!(" {} ", bar::plain(h)))) {
            return place("visit", h.clone());
        }
        let mine = ["my", "your", "our"].iter().any(|w| rest.starts_with(&format!(" {w} "))) && ["house", "land", "lot", "property", "cabin", "cottage", "farmhouse", "manor", "place", "plot"].iter().any(|w| rest.contains(&format!(" {w} ")));
        if mine && words <= 14 && !has(&["buy", "build"]) {
            let which = if land::area_in(&rest).is_some() || rest.contains(" lot ") { rest.trim().trim_start_matches("my ").trim_start_matches("your ").to_string() } else { "my house".to_string() };
            return place("visit", which);
        }
    }
    // Building
    let verb = has(&["build", "built", "building", "construct", "put up"]);
    if verb && house && !has(&["who", "when", "did", "was"]) && words <= 40 {
        let Some(plan) = plan else { return Some(Heard::Board { build: true }) };
        if asking && !has(&["can you", "could you", "i want", "please"]) && has(&["what", "whats", "which", "how much"]) {
            return Some(Heard::Board { build: true });
        }
        let (body, name) = name_in(said);
        let body = format!(" {} ", bar::plain(&body));
        let (wall, roof) = colours_in(&body, plan);
        return Some(Heard::Do(Ask { what: "build".into(), lot: lot_in(&body), plan: Some(plan), wall, roof, name }));
    }
    if words <= 9 && has(&["see walt", "visit walt", "to walts", "talk to walt", "find walt", "see the foreman", "see the builder", "to the builder", "to the builders", "to the land office"]) {
        return place("go", String::new());
    }
    // What there is
    if (ground || shop || house && has(&["for sale", "plans"])) && (asking && !has(&["buy me", "please buy"]) || words <= 3 && !has(&["buy", "purchase", "get", "claim", "sell"]) || has(&["for sale"])) && !has(&["go to"]) && !(has(&["your", "my"]) && !shop) {
        let build = house && !ground;
        return Some(Heard::Board { build });
    }
    // Buying
    if (ground || house && has(&["for gems"])) && has(&["buy", "purchase", "get", "claim", "pick up", "grab"]) && words <= 24 {
        return place("buy", lot_in(&line));
    }
    if has(&["leave the construction company", "out of the construction company"]) {
        return place("leave", String::new());
    }
    None
}

/// The words in a line that say which lot: its number, its size, its area.
fn lot_in(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let n = words.iter().position(|w| matches!(*w, "lot" | "plot")).and_then(|i| words.get(i + 1)).and_then(|n| n.parse::<u8>().ok().or_else(|| ["one", "two", "three", "four"].iter().position(|o| o == n).map(|n| n as u8 + 1)));
    let mut out = Vec::new();
    if words.iter().any(|w| matches!(*w, "large" | "big" | "biggest" | "largest")) {
        out.push("a large lot".to_string());
    } else if words.iter().any(|w| matches!(*w, "small" | "little" | "smallest")) {
        out.push("a small lot".to_string());
    }
    if let Some(n) = n {
        out.push(format!("lot {n}"));
    }
    if let Some(s) = land::area_in(line) {
        out.push(if s.is_town() { "edge of town".to_string() } else { s.name().to_string() });
    }
    if !out.is_empty() {
        return out.join(" ");
    }
    // (Somewhere there's no knowing about comes back as they said it, to be told so.)
    let from = words.iter().position(|w| matches!(*w, "in" | "at" | "near" | "by")).map_or(words.len(), |i| i + 1);
    words[from..].iter().take_while(|w| !matches!(**w, "for" | "with" | "and" | "then" | "please" | "called" | "named")).copied().collect::<Vec<_>>().join(" ")
}

/// What it's to be called, as they typed it, and the line without that.
fn name_in(said: &str) -> (String, String) {
    let low = said.to_ascii_lowercase();
    for w in [" called ", " named ", " name it ", " call it ", " and call it ", " and name it "] {
        if let Some(i) = low.find(w) {
            let rest = &said[i + w.len()..];
            let lower = rest.to_ascii_lowercase();
            let end = [" on lot", " on my", " on the", " on it", " in ", " with ", " for ", ",", ".", ";", "!"].iter().filter_map(|e| lower.find(e)).min().unwrap_or(rest.len());
            let name = rest[..end].trim().trim_matches(|c: char| matches!(c, '"' | '\'' | '“' | '”' | '‘' | '’')).to_string();
            return (format!("{} {}", &said[..i], &rest[end..]), name);
        }
    }
    (said.to_string(), String::new())
}

/// The colours a line says: "with white walls and a navy roof", "a red farmhouse", "painted blue".
fn colours_in(line: &str, plan: usize) -> (Option<usize>, Option<usize>) {
    let words: Vec<&str> = line.split_whitespace().collect();
    let before = |at: usize, n: usize| words[at.saturating_sub(n)..at].iter().rev().take_while(|w| !matches!(**w, "a" | "an" | "and" | "with" | "walls" | "roof" | "the")).copied().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" ");
    let at = |any: &[&str]| words.iter().position(|w| any.contains(w));
    let roof = at(&["roof", "roofs", "roofed"]).and_then(|i| land::roof_in(&before(i, 2)));
    let wall = at(&["walls", "wall", "walled"]).and_then(|i| land::wall_in(&before(i, 2)));
    let wall = wall.or_else(|| at(&["painted", "paint"]).and_then(|i| land::wall_in(&words[i + 1..].iter().filter(|w| **w != "it").take(2).copied().collect::<Vec<_>>().join(" "))));
    let first = bar::plain(land::PLANS[plan].name);
    let kinds: Vec<&str> = first.split(' ').chain(["cabin", "cottage", "farmhouse", "manor", "mansion", "house"]).collect();
    let wall = wall.or_else(|| at(&kinds).and_then(|i| land::wall_in(&before(i, 2))));
    (wall, roof)
}

/// Does what a line asks of the company, if it's about that at all: what it came to.
pub fn answer(world: &mut World, unit_id: u32, who: &str, said: &str, gems: i64, now: i64) -> Option<land::Deal> {
    let heard = hear(said, &houses(world))?;
    world.units.iter().find(|u| u.id == unit_id)?;
    let just = |text: String| land::Deal { text, ..Default::default() };
    Some(match heard {
        Heard::Board { .. } => just(BOARD_LINE.to_string()),
        Heard::Do(ask) => act(world, unit_id, who, &ask, gems, now).unwrap_or_else(just),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let houses = vec!["Rowan's Cabin".to_string(), "The Larches".to_string()];
        let to = |what: &str, lot: &str| Some(Heard::Do(Ask { what: what.into(), lot: lot.into(), ..Default::default() }));
        let build = |plan: usize, lot: &str, wall: Option<usize>, roof: Option<usize>, name: &str| Some(Heard::Do(Ask { what: "build".into(), lot: lot.into(), plan: Some(plan), wall, roof, name: name.into() }));
        for (said, want) in [
            ("buy land in oak savanna", to("buy", "Oak Savanna")),
            ("Buy lot 2 in Oak Savanna please", to("buy", "lot 2 Oak Savanna")),
            ("can you buy a large lot in bear meadow for me", to("buy", "a large lot Bear Meadow")),
            ("buy some land", to("buy", "")),
            ("buy a plot at the edge of town", to("buy", "edge of town")),
            ("buy land in the crater", to("buy", "the crater")),
            ("build a log cabin", build(0, "", None, None, "")),
            ("build a cottage on lot 2 in oak savanna with red walls and a navy roof called The Den", build(1, "lot 2 Oak Savanna", Some(2), Some(4), "The Den")),
            ("build a blue farmhouse in cattle ranch named \"Rowan's Rest\"", build(2, "Cattle Ranch", Some(4), None, "Rowan's Rest")),
            ("have Walt build me a stone manor with a slate roof", build(4, "", None, Some(0), "")),
            ("build a house", Some(Heard::Board { build: true })),
            ("what houses can walt build", Some(Heard::Board { build: true })),
            ("what land is for sale?", Some(Heard::Board { build: false })),
            ("show me the land for sale", Some(Heard::Board { build: false })),
            ("open the construction company", Some(Heard::Board { build: false })),
            ("go to my house", to("visit", "my house")),
            ("walk to your land", to("visit", "my house")),
            ("go to your lot in cattle ranch", to("visit", "lot in cattle ranch")),
            ("go to rowan's cabin", to("visit", "Rowan's Cabin")),
            ("go see walt", to("go", "")),
        ] {
            assert_eq!(hear(said, &houses), want, "{said}");
        }
        for said in [
            "go home", "buy a lager", "buy a car", "go to the bank", "auction my house for 2 hours", "bid 50 on lot 4", "how are you?", "build a snowman", "go to the construction company", "drive to the lighthouse", "drive to the larches", "drive to my house",
            "don't buy that lot", "sit down", "show me your cars", "what time is it", "go to the gun shop and buy a lot of ammo", "is there a map?",
        ] {
            assert_eq!(hear(said, &houses), None, "{said}");
        }
    }

    #[test]
    fn asks_come_out_of_what_is_sent() {
        let a = Ask::from("build", &json!({ "lot": "#9", "plan": 1, "walls": "Sky Blue", "roof": 4, "name": " The Den " })).unwrap();
        assert_eq!((a.lot.as_str(), a.plan, a.wall, a.roof, a.name.as_str()), ("#9", Some(1), Some(4), Some(4), "The Den"));
        assert_eq!(Ask::from("buy", &json!({ "lot": 2, "area": "Oak Savanna" })).unwrap().lot, "lot 2 in Oak Savanna");
        assert!(Ask::from("build", &json!({ "plan": "igloo" })).unwrap_err().contains("Log Cabin"));
        assert!(Ask::from("build", &json!({})).is_err() && Ask::from("dig", &json!({})).is_err());
        assert!(house_picture(1, 2, 3).starts_with("data:image/png"));
    }

    #[test]
    fn the_map_has_every_area_and_where_its_lots_lie() {
        let world = World::generate_for_world_id("norcal-town", 7);
        let got = board(&world, None);
        let areas = got["areas"].as_array().unwrap();
        assert_eq!(areas.len() as i32, ways::GRID_SIZE * ways::GRID_SIZE);
        for a in areas {
            assert!(!a["about"].as_str().unwrap().is_empty() && a["town"] == json!(a["far"].is_null()), "{a}");
            // (There's a way on from everywhere, and it's to the area that's really next to it.)
            let n = |v: &Value, k: &str| v[k].as_i64().unwrap();
            let next = a["next"].as_array().unwrap();
            assert!(!next.is_empty() && next.iter().all(|o| (n(o, "col") - n(a, "col")).abs() + (n(o, "row") - n(a, "row")).abs() == 1), "{a}");
        }
        for l in got["lots"].as_array().unwrap() {
            let r: Vec<i64> = l["rect"].as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).collect();
            let (x, y) = (l["at"][0].as_i64().unwrap(), l["at"][1].as_i64().unwrap());
            assert!(r[0] >= 0 && r[1] >= 0 && r[2] < worldbox_core::WORLD_W as i64 && r[3] < worldbox_core::WORLD_H as i64 && (r[0]..=r[2]).contains(&x) && (r[1]..=r[3]).contains(&y), "{l}");
            assert!(l["far"].as_str().unwrap().starts_with("about "));
        }
        assert!(got["plans"].as_array().unwrap().iter().all(|p| p["keeps"].as_u64().unwrap() >= 24));
    }
}
