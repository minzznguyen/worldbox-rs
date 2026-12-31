//! Hanging things up at home: anything somebody's carrying (weapons, armour and clothes,
//! instruments, whatever they've made) can go up on the walls of a house of theirs, and be taken
//! down again.
//!
//! What's hung is there for anybody in the house to look at, so unlike what's in the chest
//! ([`super::at_home`]) it's kept with the house itself ([`Holding::hung`]), each thing on its own
//! peg. The pegs ([`pegs`]) are along every stretch of bare wall in each of Walt's plans, clear of
//! the windows, the fireplace and the pictures that are there already.

use super::at_home::{self, everything, listed};
use super::bar::{self, plain, ROOM};
use super::land::{self, Change, Holding, PLANS};
use super::{auction, music, seats};
use crate::village_interiors::village_interior_plane;
use crate::world::{is_weapon_item, CustomItem, Unit, World};

/// Something on a wall, and which of the house's pegs it's on.
#[derive(Debug, Clone, PartialEq)]
pub struct Hung {
    pub peg: u8,
    pub item: CustomItem,
}

/// A stretch of bare wall.
#[derive(Debug, Clone, Copy)]
pub struct Wall {
    /// Which of [`PLANS`] it's in.
    plan: usize,
    /// Its top, and its ends, in the room's tiles. (They're all two tiles high.)
    top: f32,
    from: f32,
    to: f32,
    /// Where it is, as it's put on the list.
    pub room: &'static str,
    /// What else it's called.
    words: &'static [&'static str],
}

const FIRE: &[&str] = &["fire", "fireplace", "hearth", "mantel", "mantelpiece", "chimney", "living room", "sitting room", "lounge", "front room", "main room"];
const BED: &[&str] = &["bedroom", "bed", "bedside", "bedchamber"];
const COOK: &[&str] = &["kitchen", "stove", "sink", "fridge"];
const CAR: &[&str] = &["garage", "shed", "barn", "workshop", "coach house", "car", "cars", "bench", "workbench"];
const HALL: &[&str] = &["hall", "great hall", "stairs", "staircase", "entrance", "front door", "foyer"];
const WASH: &[&str] = &["bathroom", "bath", "wash room", "washroom", "tub"];

const fn wall(plan: usize, top: f32, from: f32, to: f32, room: &'static str, words: &'static [&'static str]) -> Wall {
    Wall { plan, top, from, to, room, words }
}

/// Every bare wall, the best place in each house first.
const WALLS: [Wall; 30] = [
    wall(0, 0.0, 21.0, 34.0, "By the fire", FIRE),
    wall(0, 0.0, 46.0, 61.5, "By the fire", FIRE),
    wall(0, 0.0, 1.5, 13.5, "Bedroom", BED),
    wall(0, 0.0, 68.5, 78.5, "Kitchen", COOK),
    wall(0, 26.0, 1.5, 20.5, "Wash room", WASH),
    wall(0, 26.0, 71.8, 78.5, "Shed", CAR),
    wall(1, 0.0, 32.0, 35.5, "By the fire", FIRE),
    wall(1, 0.0, 44.5, 47.5, "By the fire", FIRE),
    wall(1, 0.0, 25.0, 27.8, "By the fire", FIRE),
    wall(1, 0.0, 52.0, 54.8, "By the fire", FIRE),
    wall(1, 24.0, 1.5, 23.5, "Bedroom", BED),
    wall(1, 0.0, 56.2, 64.5, "Kitchen", COOK),
    wall(1, 0.0, 72.5, 78.5, "Kitchen", COOK),
    wall(1, 24.0, 56.5, 78.5, "Garage", CAR),
    wall(2, 0.0, 33.5, 46.5, "Kitchen", COOK),
    wall(2, 0.0, 24.0, 26.7, "Kitchen", &["kitchen", "fire", "fireplace", "hearth", "parlour", "parlor"]),
    wall(2, 0.0, 53.2, 56.0, "Kitchen", COOK),
    wall(2, 25.0, 1.5, 26.5, "Bedroom", BED),
    wall(2, 0.0, 57.2, 66.2, "Pantry", &["pantry", "larder", "store room"]),
    wall(2, 25.0, 53.5, 66.5, "Barn", CAR),
    wall(3, 0.0, 58.5, 78.5, "Kitchen", COOK),
    wall(3, 0.0, 19.7, 22.1, "Garage", CAR),
    wall(3, 26.0, 1.5, 21.5, "Bedroom", BED),
    wall(3, 26.0, 58.5, 78.5, "By the pool", &["pool", "poolside", "swimming pool"]),
    wall(4, 0.0, 24.2, 27.6, "Great hall", HALL),
    wall(4, 0.0, 46.0, 49.8, "Great hall", HALL),
    wall(4, 0.0, 1.5, 22.5, "Library", &["library", "books", "bookcase", "study"]),
    wall(4, 25.0, 1.5, 8.6, "Bedchamber", BED),
    wall(4, 25.0, 14.4, 22.5, "Bedchamber", BED),
    wall(4, 25.0, 57.5, 78.5, "Coach house", CAR),
];

/// How far apart things hang, in tiles.
pub const APART: f32 = 2.6;

/// Somewhere to hang something: the middle of it, as a room position, and what the place is called.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Peg {
    pub no: u8,
    pub at: (f32, f32),
    pub room: &'static str,
    wall: usize,
}

/// All the pegs in a house to this plan, by their number.
pub fn pegs(plan: usize) -> &'static [Peg] {
    use std::sync::OnceLock;
    static ALL: OnceLock<Vec<Vec<Peg>>> = OnceLock::new();
    ALL.get_or_init(|| {
        (0..PLANS.len())
            .map(|p| {
                let mut all: Vec<Peg> = Vec::new();
                for (wi, w) in WALLS.iter().enumerate().filter(|(_, w)| w.plan == p) {
                    let n = ((w.to - w.from) / APART).floor().max(1.0) as usize;
                    let start = (w.from + w.to) / 2.0 - APART * (n - 1) as f32 / 2.0;
                    for k in 0..n {
                        all.push(Peg { no: all.len() as u8, at: ((start + APART * k as f32) / ROOM.0, (w.top + 1.0) / ROOM.1), room: w.room, wall: wi });
                    }
                }
                all
            })
            .collect()
    })
    .get(plan)
    .map_or(&[], |v| v)
}

/// The pegs in the house on somebody's lot.
fn pegs_of(h: &Holding) -> &'static [Peg] {
    h.home.as_ref().map_or(&[], |o| pegs(o.plan as usize % PLANS.len()))
}

/// The names of the walls there are in a house to this plan, each once.
pub fn rooms(plan: usize) -> Vec<&'static str> {
    let mut all = Vec::new();
    for p in pegs(plan) {
        if !all.contains(&p.room) {
            all.push(p.room);
        }
    }
    all
}

/// What's hung up in the house at this tile, each with its peg.
pub fn hung_at(world: &World, at: (usize, usize)) -> Vec<(&'static Peg, &CustomItem)> {
    let Some(h) = land::house_at(world, at) else { return Vec::new() };
    on_the_walls(h)
}

/// The same for somebody's house, wherever it is.
pub fn on_the_walls(h: &Holding) -> Vec<(&'static Peg, &CustomItem)> {
    let all = pegs_of(h);
    h.hung.iter().filter_map(|t| Some((all.get(t.peg as usize)?, &t.item))).collect()
}

/// The thing that's hung at this spot in the room (a room position), give or take a fingertip.
pub fn hung_near(world: &World, at: (usize, usize), x: f32, y: f32) -> Option<(&'static Peg, &CustomItem)> {
    hung_at(world, at).into_iter().find(|(p, _)| ((p.at.0 - x) * ROOM.0).abs() < APART / 2.0 && ((p.at.1 - y) * ROOM.1).abs() < 1.3)
}

/// The sorts of thing there are to hang, for "hang up all my weapons".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Weapon,
    Clothes,
    Instrument,
    Other,
}

pub fn sort_of(it: &CustomItem) -> Sort {
    const WORN: [&str; 38] = [
        "hat", "cap", "helmet", "hood", "crown", "mask", "goggles", "glasses", "shirt", "jacket", "coat", "vest", "robe", "cloak", "cape", "dress", "skirt", "trousers", "pants", "jeans", "shorts", "boots", "shoes", "sandals", "gloves", "glove",
        "mittens", "scarf", "belt", "socks", "sweater", "hoodie", "uniform", "suit", "apron", "poncho", "armour", "armor",
    ];
    let cat = it.category.to_ascii_lowercase();
    if music::voice_of(&it.name).is_some() {
        Sort::Instrument
    } else if ["armor", "armour", "clothing", "clothes", "apparel", "outfit"].contains(&cat.as_str()) || matches!(it.hold_style.as_str(), "wear_hat" | "shield") {
        Sort::Clothes
    } else if is_weapon_item(&it.category, &it.hold_style, &it.name) {
        Sort::Weapon
    } else if plain(&it.name).split(' ').any(|w| WORN.contains(&w)) {
        Sort::Clothes
    } else {
        Sort::Other
    }
}

/// Which sort of thing some words mean all of, if they do ("all my weapons", "my clothes").
fn all_of(text: &str) -> Option<Option<Sort>> {
    if everything(text) {
        return Some(None);
    }
    let line = plain(text);
    let words: Vec<&str> = line.split(' ').filter(|w| !["all", "my", "your", "the", "of", "every", "some"].contains(w)).collect();
    match words.as_slice() {
        ["weapons" | "guns" | "arms"] => Some(Some(Sort::Weapon)),
        ["armour" | "armor" | "clothes" | "clothing" | "outfits" | "gear" | "hats"] => Some(Some(Sort::Clothes)),
        ["instruments"] | ["musical", "instruments"] => Some(Some(Sort::Instrument)),
        ["things" | "items" | "stuff"] => Some(None),
        _ => None,
    }
}

/// The walls some words mean, in this plan, best first: all of them if they don't say.
fn meant(plan: usize, place: &str) -> Vec<usize> {
    let line = format!(" {} ", plain(place));
    let named = |w: &Wall| w.words.iter().copied().chain([w.room]).map(plain).filter(|n| line.contains(&format!(" {n} "))).map(|n| n.len()).max();
    let here = || WALLS.iter().enumerate().filter(move |(_, w)| w.plan == plan);
    // (A farmhouse's hearth is in the parlour, with no room left round it: that's the kitchen's wall
    // next to it. Anywhere at all will do for "the wall".)
    let vague = line.split_whitespace().all(|w| ["the", "a", "on", "wall", "walls", "up", "my", "your", "house", "home", "in", "at", "of", "our", "somewhere", "anywhere", "inside", "room", "this", "that", "it"].contains(&w));
    if vague {
        return here().map(|w| w.0).collect();
    }
    let best = here().filter_map(|(_, w)| named(w)).max();
    here().filter(|(_, w)| best.is_some() && named(w) == best).map(|w| w.0).collect()
}

/// Has somebody walk over to stand under a peg.
fn over_to(world: &mut World, ui: usize, plan: usize, peg: &Peg, doing: &'static str) {
    let (x, y) = ((peg.at.0 * ROOM.0) as usize, (peg.at.1 * ROOM.1 + 1.6) as usize);
    let Some((fx, fy)) = village_interior_plane(PLANS[plan].name).and_then(|p| p.nearest_ground(x, y)) else { return };
    seats::get_down(world, ui);
    let u = &mut world.units[ui];
    (u.home_target_x, u.home_target_y, u.home_activity) = ((fx as f32 + 0.5) / ROOM.0, (fy as f32 + 0.5) / ROOM.1, doing);
}

/// What they're carrying that these words mean: one thing, or all of a sort that isn't in their hand
/// or on them.
fn to_hang(u: &Unit, text: &str) -> Result<Vec<u32>, String> {
    if let Some(sort) = all_of(text) {
        let ids: Vec<u32> = u.custom_items.iter().filter(|it| sort.is_none_or(|s| sort_of(it) == s) && (sort.is_some() || u.held_item_id != Some(it.id) && !u.worn.contains(&it.id))).map(|it| it.id).collect();
        return if ids.is_empty() { Err(format!("{} isn't carrying anything like that to hang up.", u.name)) } else { Ok(ids) };
    }
    let at = auction::carrying(u, text).ok_or_else(|| format!("{} doesn't have '{}' in the inventory.", u.name, text.trim()))?;
    Ok(vec![u.custom_items[at].id])
}

/// Hangs something they're carrying on a wall of the house on `lot`, which is theirs: `place` is
/// where in the house, if they say ("over the fireplace"). One of it, if they've several.
pub fn hang(world: &mut World, unit_id: u32, who: &str, lot: u16, text: &str, place: &str, now: i64) -> Result<String, String> {
    // (What they don't have isn't worth going home for.)
    let ui = bar::awake(world, unit_id, now)?;
    if text.trim().is_empty() {
        return Err("Say what to hang up.".to_string());
    }
    let ids = to_hang(&world.units[ui], text)?;
    let h = world.land.holding(lot).filter(|h| h.owner == who && !who.is_empty()).ok_or_else(|| format!("That isn't {}'s house.", world.units[ui].name))?;
    let (house, plan) = h.home.as_ref().map(|o| (o.name.clone(), o.plan as usize % PLANS.len())).ok_or_else(|| format!("There's no house at {} yet.", h.at().address()))?;
    if h.up {
        return Err(format!("{house} is up for auction, so nothing more can be put up in it. Take it down first."));
    }
    let walls = meant(plan, place);
    if walls.is_empty() {
        return Err(format!("There's no wall for it there. At {house} things can go up in these places: {}.", rooms(plan).join(", ").to_lowercase()));
    }
    let ui = at_home::at_home(world, unit_id, who, lot, now)?;
    let name = world.units[ui].name.clone();
    let (mut done, mut last) = (Vec::new(), None);
    for id in ids {
        let taken: Vec<u8> = world.land.holding(lot).map_or(Vec::new(), |h| h.hung.iter().map(|t| t.peg).collect());
        // (Out from the end by whatever the wall's named for: the first wall, nearest its middle.)
        let free = walls.iter().find_map(|&w| {
            let on: Vec<&Peg> = pegs(plan).iter().filter(|p| p.wall == w).collect();
            let mid = on.iter().map(|p| p.at.0).sum::<f32>() / on.len().max(1) as f32;
            on.into_iter().filter(|p| !taken.contains(&p.no)).min_by(|a, b| (a.at.0 - mid).abs().total_cmp(&(b.at.0 - mid).abs()))
        });
        let (Some(peg), Some(at)) = (free, world.units[ui].custom_items.iter().position(|it| it.id == id)) else { break };
        let item = auction::take_from(&mut world.units[ui], at, 1);
        done.push(item.name.clone());
        world.land.change(lot, Change::Hung(peg.no, Some(Box::new(item))));
        last = Some(peg);
    }
    let Some(peg) = last else {
        return Err(if place.trim().is_empty() { format!("There's no room left on the walls at {house}.") } else { format!("There's no room left on that wall at {house}. Try somewhere else in the house.") });
    };
    over_to(world, ui, plan, peg, "Hanging something on the wall");
    Ok(format!("{name} hung {} on the wall at {house} ({}).", listed(&done), peg.room.to_lowercase()))
}

/// Takes something down off a wall of the house on `lot`, back into their inventory: by its name, by
/// "#" and its peg, or all of a sort.
pub fn take_down(world: &mut World, unit_id: u32, who: &str, lot: u16, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if text.trim().is_empty() {
        return Err("Say what to take down.".to_string());
    }
    let h = world.land.holding(lot).filter(|h| h.owner == who && !who.is_empty()).ok_or_else(|| format!("That isn't {name}'s house."))?;
    let (house, plan) = h.home.as_ref().map_or((String::new(), 0), |o| (o.name.clone(), o.plan as usize % PLANS.len()));
    if h.hung.is_empty() {
        return Err(format!("There's nothing on the walls at {house}."));
    }
    let which: Vec<u8> = if let Some(n) = text.trim().strip_prefix('#').and_then(|n| n.trim().parse::<u8>().ok()) {
        h.hung.iter().filter(|t| t.peg == n).map(|t| t.peg).collect()
    } else if let Some(sort) = all_of(text) {
        h.hung.iter().filter(|t| sort.is_none_or(|s| sort_of(&t.item) == s)).map(|t| t.peg).collect()
    } else {
        auction::best(h.hung.iter().map(|t| t.item.name.as_str()), text).map(|i| h.hung[i].peg).into_iter().collect()
    };
    if which.is_empty() {
        return Err(format!("There's no '{}' on the walls at {house}.", text.trim()));
    }
    let ui = at_home::at_home(world, unit_id, who, lot, now)?;
    let (mut done, mut stuck, mut last) = (Vec::new(), false, None);
    for no in which {
        let Some(item) = world.land.holding(lot).and_then(|h| h.hung.iter().find(|t| t.peg == no)).map(|t| t.item.clone()) else { continue };
        let what = item.name.clone();
        if !auction::receive(world, ui, item) {
            stuck = true;
            break;
        }
        world.land.change(lot, Change::Hung(no, None));
        done.push(what);
        last = pegs(plan).get(no as usize);
    }
    let Some(peg) = last else { return Err(format!("{name} has no room in the inventory for that.")) };
    over_to(world, ui, plan, peg, "Taking something down off the wall");
    Ok(format!("{name} took {} down off the wall.{}", listed(&done), if stuck { " There's no room in the inventory for the rest." } else { "" }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::gun_shop;
    use crate::village::land::Home;
    use crate::village::Spot;
    use crate::village_interiors::render_village_interior;
    use crate::world::Race;
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    fn home(plan: usize) -> (World, u32, u16) {
        let mut w = World::generate_for_world_id("norcal-town__oak-savanna", 7);
        land::put_on_the_map(&mut w, Spot::from_slug("oak-savanna").unwrap());
        let p = land::plots_in(w.land.spot().unwrap()).find(|p| p.large).unwrap();
        let h = Home { plan: plan as u8, wall: 0, roof: 0, name: "The Den".into(), ready: NOW - 1 };
        w.land.held.push(Holding { plot: p.code, owner: "A".into(), owner_name: "Ann".into(), home: Some(h), up: false, locked: false, garage: 0, hung: Vec::new() });
        w.land.changed();
        land::step(&mut w, NOW);
        let id = AgentScheduler::new().register_character(&mut w, "ann".into(), "p".into(), "Ann".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        (w.units[ui].own_mind, w.units[ui].who) = (true, "A".into());
        w.enter_home(id, p.x, p.y);
        (w, id, p.code)
    }

    /// The pegs keep off each other, the edges and everything that's on the walls already: the wall
    /// behind each is much the same all along.
    #[test]
    fn pegs_are_on_bare_wall() {
        for (i, plan) in PLANS.iter().enumerate() {
            let all = pegs(i);
            assert!(all.len() >= 12, "{} has only {} pegs", plan.name, all.len());
            let (w, _, px, _) = render_village_interior(plan.name).unwrap();
            for p in all {
                let (cx, cy) = ((p.at.0 * 1280.0) as usize, (p.at.1 * 800.0) as usize);
                assert!(cx > 24 && cx < 1256, "{} peg {}", plan.name, p.no);
                for o in all.iter().filter(|o| o.no != p.no && o.at.1 == p.at.1) {
                    assert!((o.at.0 - p.at.0).abs() * ROOM.0 > 2.4, "{}: pegs {} and {}", plan.name, p.no, o.no);
                }
                // (Straight along the top of the wall, there's nothing but wall.)
                let row = (cy - 9) * w;
                let base = px[row + cx];
                for x in cx - 15..cx + 15 {
                    let c = px[row + x];
                    let off = (0..3).map(|k| (c[k] as i32 - base[k] as i32).abs()).max().unwrap();
                    assert!(off < 40, "{} peg {} ({}) is over something at {x}", plan.name, p.no, p.room);
                }
            }
        }
    }

    #[test]
    fn things_go_up_and_come_down() {
        let (mut w, id, lot) = home(0);
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        let gun = gun_shop::STOCK.iter().position(|g| g.slot == gun_shop::Slot::Hand).unwrap();
        let hat = gun_shop::STOCK.iter().position(|g| g.slot == gun_shop::Slot::Head).unwrap();
        gun_shop::pack(&mut w, ui, gun).unwrap();
        gun_shop::pack(&mut w, ui, hat).unwrap();
        let (gun, hat) = (gun_shop::STOCK[gun].name, gun_shop::STOCK[hat].name);
        w.units[ui].worn[0] = w.units[ui].custom_items[1].id;
        let rev = w.land.edits();
        let told = hang(&mut w, id, "A", lot, gun, "over the fireplace", NOW).unwrap();
        assert!(told.contains("by the fire") && w.land.edits() != rev, "{told}");
        assert!(hang(&mut w, id, "A", lot, gun, "", NOW).unwrap_err().contains("doesn't have"));
        assert!(hang(&mut w, id, "A", lot, hat, "on the roof", NOW).unwrap_err().contains("bedroom"));
        // (It's off their head and on the wall.)
        hang(&mut w, id, "A", lot, "my hats", "in the bedroom", NOW).unwrap();
        assert!(w.units[ui].worn == [0; 3] && w.units[ui].custom_items.is_empty());
        let here = w.units[ui].inside_home.unwrap();
        let up = hung_at(&w, here);
        assert_eq!(up.iter().map(|(p, _)| p.room).collect::<Vec<_>>(), ["By the fire", "Bedroom"]);
        assert_eq!(hung_near(&w, here, up[0].0.at.0, up[0].0.at.1).unwrap().1.name, up[0].1.name);
        // Out in an area, the town has to hear of it, and what it says next doesn't undo it.
        let mut town = land::Land::default();
        town.held.push(Holding { hung: Vec::new(), ..w.land.held[0].clone() });
        w.land.take_from(&town);
        assert_eq!(w.land.held[0].hung.len(), 2);
        town.hear_news(&w.land.tell());
        assert_eq!(town.held[0].hung, w.land.held[0].hung);
        // It's kept, and nobody can sell the house or put another up in its place meanwhile.
        let again = World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap();
        assert_eq!(again.land.held[0].hung, w.land.held[0].hung);
        assert!(at_home::must_be_empty(&w, &[], lot).unwrap_err().contains("2 things on the walls"));
        // Only its owner takes them down, and only when they're there.
        assert!(take_down(&mut w, id, "B", lot, "everything", NOW).is_err());
        assert!(take_down(&mut w, id, "A", lot, "banjo", NOW).unwrap_err().contains("no 'banjo'"));
        take_down(&mut w, id, "A", lot, gun, NOW).unwrap();
        w.exit_home(id);
        assert!(take_down(&mut w, id, "A", lot, "everything", NOW).is_err());
        assert_eq!((w.units[ui].custom_items.len(), w.land.held[0].hung.len()), (1, 1));
    }

    #[test]
    fn walls_fill_up_and_nothing_is_lost() {
        let (mut w, id, lot) = home(1);
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        let all = pegs(1).len();
        for n in 0..all + 2 {
            gun_shop::pack(&mut w, ui, 0).unwrap();
            let r = hang(&mut w, id, "A", lot, gun_shop::STOCK[0].name, "", NOW);
            assert_eq!(r.is_ok(), n < all, "{r:?}");
        }
        assert_eq!(w.land.held[0].hung.len(), all);
        assert_eq!(w.units[ui].custom_items[0].qty, 2);
        // One big enough to stand in front of every one of them.
        for p in pegs(1) {
            over_to(&mut w, ui, 1, p, "");
            let u = &w.units[ui];
            assert!(((u.home_target_x - p.at.0) * ROOM.0).abs() < 8.0 && ((u.home_target_y - p.at.1) * ROOM.1).abs() < 9.0, "peg {}", p.no);
        }
    }
}
