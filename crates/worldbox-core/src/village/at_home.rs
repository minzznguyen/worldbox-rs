//! Being at home, in a house somebody's had built ([`super::land`]): things to do with what's in it
//! (sleep in the bed, cook on the stove, play the piano), a chest to keep things in, and a safe for
//! coins and gems. Anybody in the house can use the furniture; the chest and the safe are its
//! owner's and nobody else's.
//!
//! What's put away ([`Kept`]) goes by the lot the house is on, so it's still there when the house is
//! rebuilt. It isn't kept with the world, where everybody watching could see it, but with its owner
//! (on their character's sheet), and is the caller's to load and save. A house can't be auctioned
//! with anything in it: see [`must_be_empty`].

use super::bar::{self, plain, ROOM};
use super::land::{self, Holding, HousePlan, Plot};
use super::{auction, grocer, seats, travel};
use crate::village_interiors::{village_interior_things, RoomThing};
use crate::world::{CustomItem, Unit, World};

const MAX_STACK: u16 = 64;

/// What somebody has put away in the house on one of their lots.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    /// The lot's code ([`Plot::code`]).
    pub lot: u16,
    /// In the safe.
    pub coins: i64,
    pub gems: i64,
    /// In the chest. Their ids are only for telling them apart in there.
    pub things: Vec<CustomItem>,
}

impl Kept {
    pub fn is_empty(&self) -> bool {
        self.coins == 0 && self.gems == 0 && self.things.is_empty()
    }
}

/// What's kept at this lot, if there's anything.
pub fn kept_at(all: &[Kept], lot: u16) -> Option<&Kept> {
    all.iter().find(|k| k.lot == lot)
}

/// Something there is to do in a house.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Use {
    /// What it's done with ([`RoomThing::what`]).
    pub with: &'static str,
    /// What a button for it says.
    pub label: &'static str,
    /// What they're doing while they're at it.
    pub doing: &'static str,
    /// What came of it, after their name.
    said: &'static str,
    /// Ways of asking for it. (`with` itself is always one.)
    asked: &'static [&'static str],
}

const fn to_do(with: &'static str, label: &'static str, doing: &'static str, said: &'static str, asked: &'static [&'static str]) -> Use {
    Use { with, label, doing, said, asked }
}

/// Everything there is to do, in the order it's offered.
pub const USES: [Use; 17] = [
    to_do("bed", "Go to bed", "Sleeping soundly", "got into bed and is sleeping soundly.", &["go to bed", "get in bed", "get into bed", "go to sleep", "sleep", "take a nap", "have a nap", "nap", "lie down", "lie in bed", "get some sleep", "get some rest", "to bed"]),
    to_do("stove", "Cook a meal", "Cooking a hot meal", "", &["cook", "make dinner", "make lunch", "make breakfast", "make supper", "make a meal", "fry", "kitchen", "cook dinner", "make some food"]),
    to_do("fridge", "Look in the fridge", "Looking in the fridge", "looked in the fridge, shut it, and looked again in case something had changed.", &["icebox", "refrigerator"]),
    to_do("fire", "Sit by the fire", "Warming up by the hearth", "is warming up by the fire.", &["fireplace", "hearth", "warm up", "get warm", "light the fire"]),
    to_do("bath", "Have a bath", "Having a long bath", "had a long hot bath and came out pink.", &["take a bath", "have a bath", "bathtub", "tub", "bathe"]),
    to_do("sink", "Wash your hands", "Washing up", "washed up, behind the ears and everything.", &["wash my hands", "wash your hands", "wash up", "wash your face", "brush your teeth", "wash my face", "brush my teeth"]),
    to_do("television", "Watch TV", "Watching a good show", "put the TV on. There's nothing on, and it's very good.", &["watch tv", "tv", "telly", "watch television", "watch a show", "watch a movie"]),
    to_do("gramophone", "Play a record", "Playing music on the gramophone", "put a record on and turned it up.", &["play a record", "put a record on", "put on a record", "play music", "play some music", "listen to music", "put some music on", "record player"]),
    to_do("piano", "Play the piano", "Making music at the piano", "played the piano, nearly all of it with the right notes.", &["play the piano", "play piano", "play a tune", "play a song"]),
    to_do("books", "Read a book", "Reading a book", "took down a book and is reading it.", &["read a book", "read", "bookshelf", "bookcase", "read something"]),
    to_do("easel", "Paint a picture", "Painting a picture", "is painting. It's a portrait, or possibly a horse.", &["paint", "paint a picture", "do some painting"]),
    to_do("pool", "Go for a swim", "Doing lengths of the pool", "swam a few lengths and dripped all the way back.", &["swim", "go swimming", "go for a swim", "take a swim", "take a dip"]),
    to_do("tools", "Mend something", "Mending something in the workshop", "mended something that wasn't broken. It is now.", &["tool chest", "fix something", "mend something", "tinker", "do some repairs"]),
    to_do("globe", "Spin the globe", "Studying the globe", "spun the globe and put a finger down in the middle of the sea.", &["spin the globe"]),
    to_do("dressing table", "Do your hair", "Looking in the mirror", "sat down at the mirror and saw to their hair.", &["do your hair", "do my hair", "mirror", "comb your hair", "brush your hair"]),
    to_do("wardrobe", "Look for something to wear", "Looking through the wardrobe", "went through the wardrobe and came out in the same thing.", &["closet", "look in the wardrobe"]),
    to_do("chest", "Look in the chest", "Sorting through the chest", "", &[]),
];

pub fn use_of(what: &str) -> Option<&'static Use> {
    USES.iter().find(|u| u.with == what)
}

/// What some words ask to do at home, if they do.
pub fn use_in(text: &str) -> Option<&'static Use> {
    let line = format!(" {} ", plain(text));
    let has = |w: &str| line.contains(&format!(" {w} "));
    // (The longest way of putting it that's in there: "play the piano" isn't "play".)
    USES.iter()
        .filter(|u| u.with != "chest")
        .filter_map(|u| u.asked.iter().copied().chain([u.with, u.label]).filter(|a| has(&plain(a))).map(str::len).max().map(|n| (n, u)))
        .max_by_key(|u| u.0)
        .map(|u| u.1)
}

// ── Whose house it is, and who's in it ──────────────────────────────────────────────────────

/// The house that somebody had built that this person's in: its lot, and what it's called.
pub fn house_in(world: &World, u: &Unit) -> Option<(&'static Plot, String)> {
    let (x, y) = u.inside_home?;
    let cs = world.custom_house_at(x, y)?;
    Some((land::lot_of(world, cs)?, cs.name.clone()))
}

/// What there is to use in the house that's here, if somebody had it built.
pub fn things_at(world: &World, at: (usize, usize)) -> &'static [RoomThing] {
    world.custom_house_at(at.0, at.1).filter(|cs| cs.has_detailed_rooms()).and_then(land::plan_of).map_or(&[], |p| village_interior_things(p.name))
}

/// What's at this spot in the room (a room position), give or take a fingertip: things stand up a
/// bit above the floor they're on.
pub fn thing_near(world: &World, at: (usize, usize), x: f32, y: f32) -> Option<&'static RoomThing> {
    let (px, py) = (0.3 / ROOM.0, 0.3 / ROOM.1);
    things_at(world, at)
        .iter()
        .filter(|t| x >= t.rect.0 - px && x <= t.rect.2 + px && y >= t.rect.1 - 1.0 / ROOM.1 && y <= t.rect.3 + py)
        .min_by(|a, b| {
            let off = |t: &RoomThing| ((t.rect.0 + t.rect.2) / 2.0 - x).abs() * ROOM.0 + ((t.rect.1 + t.rect.3) / 2.0 - y).abs() * ROOM.1;
            off(a).total_cmp(&off(b))
        })
}

/// What somebody who's stood in front of something in a house is doing with it.
pub fn doing(world: &World, u: &Unit) -> Option<&'static str> {
    let at = u.inside_home?;
    let near = |t: &&RoomThing| (t.floor.0 - u.home_room_x).abs() * ROOM.0 < 0.9 && (t.floor.1 - u.home_room_y).abs() * ROOM.1 < 0.9;
    if u.seat.is_some() {
        let on = seats::seat_of(world, u).filter(|_| seats::settled(world, u) && !things_at(world, at).is_empty())?.what;
        return use_of(if on == "piano stool" { "piano" } else { on }).map(|u| u.doing);
    }
    things_at(world, at).iter().find(near).and_then(|t| use_of(t.what)).filter(|t| t.with != "bed").map(|t| t.doing)
}

/// Whether somebody's in bed.
pub fn asleep(world: &World, u: &Unit) -> bool {
    u.seat.is_some() && u.inside_home.is_some() && seats::seat_of(world, u).is_some_and(|s| s.what == "bed") && seats::settled(world, u)
}

/// Their finished houses.
pub fn houses<'a>(world: &'a World, who: &'a str, now: i64) -> impl Iterator<Item = &'a Holding> + 'a {
    world.land.held.iter().filter(move |h| !who.is_empty() && h.owner == who && h.home.as_ref().is_some_and(|o| now >= o.ready))
}

/// Which house of theirs these words mean: if they don't say, the one they're in, or else the best
/// of those they have.
pub fn which(world: &World, unit_id: u32, who: &str, text: &str, now: i64) -> Result<u16, String> {
    let name = world.units.iter().find(|u| u.id == unit_id).map_or("They", |u| u.name.as_str());
    let here = world.units.iter().find(|u| u.id == unit_id).and_then(|u| house_in(world, u)).map(|h| h.0.code);
    let mine: Vec<&Holding> = houses(world, who, now).collect();
    if mine.is_empty() {
        return Err(format!("{name} doesn't have a house yet. Foreman Walt at the Construction Company sells land and builds houses on it, for gems."));
    }
    if !loose(text) {
        let h = land::choose_own(world, who, text)?;
        return mine.iter().find(|m| m.plot == h.plot).map(|m| m.plot).ok_or_else(|| format!("There's no house at {} yet.", h.at().address()));
    }
    let best = mine.iter().find(|h| Some(h.plot) == here).or_else(|| mine.iter().max_by_key(|h| h.worth()));
    Ok(best.map_or(0, |h| h.plot))
}

/// Whether these words don't say which house at all.
fn loose(text: &str) -> bool {
    !text.trim().starts_with('#') && plain(text).split(' ').all(|w| ["", "my", "your", "the", "own", "house", "home", "place", "at", "in", "our", "door", "doors", "front", "up", "garage", "driveway", "it"].contains(&w))
}

pub fn plan_at(world: &World, lot: u16) -> Option<&'static HousePlan> {
    world.land.holding(lot)?.home.as_ref().map(|h| h.plan())
}

/// Checks that somebody's in the house on this lot of theirs, and up to doing something; where they
/// are in the list of units.
pub(super) fn at_home(world: &World, unit_id: u32, who: &str, lot: u16, now: i64) -> Result<usize, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let h = world.land.holding(lot).filter(|h| !who.is_empty() && h.owner == who).ok_or_else(|| format!("That isn't {}'s house.", world.units[ui].name))?;
    let home = h.home.as_ref().ok_or_else(|| format!("There's no house at {} yet.", h.at().address()))?;
    if now < home.ready {
        return Err(format!("{} isn't finished yet. It takes about a minute to go up.", home.name));
    }
    let p = h.at();
    if world.land.spot() != Some(p.spot) || world.units[ui].inside_home != Some((p.x, p.y)) {
        return Err(travel::not_there(&home.name));
    }
    Ok(ui)
}

/// Has them walk over to something in the house, and get on with it.
fn over_to(world: &mut World, ui: usize, what: &str) {
    let Some(at) = world.units[ui].inside_home else { return };
    let from = (world.units[ui].home_room_x, world.units[ui].home_room_y);
    let far = |t: &RoomThing| ((t.floor.0 - from.0) * ROOM.0).hypot((t.floor.1 - from.1) * ROOM.1);
    let Some(t) = things_at(world, at).iter().filter(|t| t.what == what).min_by(|a, b| far(a).total_cmp(&far(b))) else { return };
    let doing = match what {
        "safe" => "Turning the dial on the safe",
        w => use_of(w).map_or("Pottering about", |u| u.doing),
    };
    seats::get_down(world, ui);
    let u = &mut world.units[ui];
    (u.home_target_x, u.home_target_y, u.home_activity) = (t.floor.0, t.floor.1, doing);
}

// ── The front door ──────────────────────────────────────────────────────────────────────────

/// Locks the house on `lot` to everybody else, or unlocks it. (The key's in their pocket: they don't
/// have to be there.)
pub fn lock(world: &mut World, unit_id: u32, who: &str, lot: u16, shut: bool, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    let h = world.land.holding(lot).filter(|h| !who.is_empty() && h.owner == who).ok_or_else(|| format!("That isn't {name}'s house."))?;
    let house = h.home.as_ref().map(|o| o.name.clone()).ok_or_else(|| format!("There's no house at {} yet.", h.at().address()))?;
    if h.locked == shut {
        return Err(format!("{house} is {} already.", if shut { "locked" } else { "unlocked" }));
    }
    world.land.change(lot, land::Change::Locked(shut));
    let p = world.land.holding(lot).map(|h| h.at());
    let inside = p.filter(|p| world.land.spot() == Some(p.spot)).map_or(0, |p| world.units.iter().filter(|u| u.id != unit_id && u.hp > 0.0 && u.inside_home == Some((p.x, p.y))).count());
    Ok(match (shut, inside) {
        (false, _) => format!("{name} unlocked {house}. Anybody can go in."),
        (true, 0) => format!("{name} locked {house}. Nobody else can get in."),
        (true, _) => format!("{name} locked {house}. Nobody else can get in, and whoever's in there now can still get out."),
    })
}

// ── The safe and the chest ──────────────────────────────────────────────────────────────────

fn drawer(all: &mut Vec<Kept>, lot: u16) -> &mut Kept {
    let i = all.iter().position(|k| k.lot == lot).unwrap_or_else(|| {
        all.push(Kept { lot, ..Default::default() });
        all.len() - 1
    });
    &mut all[i]
}

/// Puts coins or gems in the safe of the house on `lot` (all of what's in their `purse`, if they
/// don't say how many), or takes them out (all there are). What left the purse, and what happened.
#[allow(clippy::too_many_arguments)]
pub fn safe(world: &mut World, unit_id: u32, who: &str, kept: &mut Vec<Kept>, lot: u16, into: bool, amount: Option<i64>, gems: bool, purse: i64, now: i64) -> Result<(i64, String), String> {
    let ui = at_home(world, unit_id, who, lot, now)?;
    let name = world.units[ui].name.clone();
    if into && land::up_for_auction(world, lot) {
        return Err("The house is up for auction, so nothing more can be put away in it. Take it down first.".to_string());
    }
    let k = drawer(kept, lot);
    let held = if gems { &mut k.gems } else { &mut k.coins };
    let what = if gems { "gems" } else { "coins" };
    let from = if into { purse } else { *held };
    let n = amount.unwrap_or(from);
    let why = if n <= 0 && from > 0 {
        format!("Say how many {what}.")
    } else if from <= 0 {
        if into { format!("{name} has no {what} to put away.") } else { format!("There are no {what} in the safe.") }
    } else if n > from {
        if into { format!("{name} only has {}.", auction::sum(from, gems)) } else { format!("There's only {} in the safe.", auction::sum(from, gems)) }
    } else {
        String::new()
    };
    if !why.is_empty() {
        kept.retain(|k| !k.is_empty());
        return Err(why);
    }
    *held = if into { held.saturating_add(n) } else { *held - n };
    let left = *held;
    kept.retain(|k| !k.is_empty());
    over_to(world, ui, "safe");
    let there = if left == 0 { format!("no {what}") } else { auction::sum(left, gems) };
    let text = if into { format!("{name} put {} in the safe and spun the dial.", auction::sum(n, gems)) } else { format!("{name} took {} out of the safe.", auction::sum(n, gems)) };
    Ok((if into { n } else { -n }, format!("{text} There {} {there} in it now.", if left == 1 { "is" } else { "are" })))
}

/// Whether some words mean everything there is.
pub(super) fn everything(text: &str) -> bool {
    ["all", "everything", "all of it", "the lot", "all my things", "all your things", "all my stuff", "all your stuff", "all of them"].contains(&plain(text).as_str())
}

/// Puts one lot of something in with the rest, if there's room.
fn stow(things: &mut Vec<CustomItem>, slots: usize, mut item: CustomItem) -> Result<(), CustomItem> {
    let same = |a: &CustomItem| a.name.eq_ignore_ascii_case(&item.name) && a.rarity == item.rarity && a.art == item.art;
    if let Some(has) = things.iter_mut().find(|a| same(a) && a.qty.saturating_add(item.qty) <= MAX_STACK) {
        has.qty += item.qty;
        return Ok(());
    }
    if things.len() >= slots {
        return Err(item);
    }
    item.id = things.iter().map(|a| a.id).max().unwrap_or(0) + 1;
    things.push(item);
    Ok(())
}

/// The first of what they're carrying that isn't in their hand or on them.
fn spare(u: &Unit) -> Option<usize> {
    u.custom_items.iter().position(|it| u.held_item_id != Some(it.id) && !u.worn.contains(&it.id))
}

/// Which of what they're carrying some words mean to put away (`None` for everything they aren't
/// holding or wearing), if they've got it, and `qty` of it.
pub(super) fn to_put(u: &Unit, text: &str, qty: u16) -> Result<Option<usize>, String> {
    if everything(text) {
        return if spare(u).is_none() { Err(format!("{} has nothing to put away.", u.name)) } else { Ok(None) };
    }
    let at = auction::carrying(u, text).ok_or_else(|| format!("{} doesn't have '{}' in the inventory.", u.name, text.trim()))?;
    let has = u.custom_items[at].qty.max(1);
    if qty > has {
        return Err(format!("{} only has {has} of the {}.", u.name, u.custom_items[at].name));
    }
    Ok(Some(at))
}

/// Puts it in with `things`, where there's room for `slots` different ones: what went in, and whether
/// there was something there wasn't room for.
pub(super) fn put_away(world: &mut World, ui: usize, things: &mut Vec<CustomItem>, slots: usize, at: Option<usize>, qty: u16) -> (Vec<String>, bool) {
    let mut done = Vec::new();
    while let Some(i) = at.or_else(|| spare(&world.units[ui])) {
        let item = auction::take_from(&mut world.units[ui], i, if at.is_some() { qty } else { 0 });
        let what = of(&item.name, item.qty);
        if let Err(back) = stow(things, slots, item) {
            auction::receive(world, ui, back);
            return (done, true);
        }
        done.push(what);
        if at.is_some() {
            break;
        }
    }
    (done, false)
}

/// Which of the things put away `at` somewhere ("in the chest at The Den") some words mean to get out
/// (`None` for everything), if it's there, and `qty` of it.
pub(super) fn to_get(things: &[CustomItem], at: &str, text: &str, qty: u16) -> Result<Option<usize>, String> {
    if things.is_empty() {
        return Err(format!("There's nothing {at}."));
    }
    if everything(text) {
        return Ok(None);
    }
    let i = match text.trim().trim_start_matches('#').parse::<u32>() {
        Ok(id) => things.iter().position(|it| it.id == id),
        Err(_) => auction::best(things.iter().map(|it| it.name.as_str()), text),
    };
    let i = i.ok_or_else(|| format!("There's no '{}' {at}.", text.trim()))?;
    if qty > things[i].qty {
        return Err(format!("There {} only {} of the {} in there.", if things[i].qty == 1 { "is" } else { "are" }, things[i].qty, things[i].name));
    }
    Ok(Some(i))
}

/// Gets it out, into their inventory: what came out, and whether there was something they'd no room for.
pub(super) fn get_out(world: &mut World, ui: usize, things: &mut Vec<CustomItem>, at: Option<usize>, qty: u16) -> (Vec<String>, bool) {
    let (mut done, mut stuck) = (Vec::new(), false);
    let mut next = at.unwrap_or(0);
    while next < things.len() {
        let mut item = things[next].clone();
        let all = at.is_none() || qty == 0 || qty >= item.qty;
        if !all {
            item.qty = qty;
        }
        let (what, took) = (of(&item.name, item.qty), item.qty);
        if auction::receive(world, ui, item) {
            done.push(what);
            if all {
                things.remove(next);
            } else {
                things[next].qty -= took;
            }
        } else {
            stuck = true;
            next += 1;
        }
        if at.is_some() {
            break;
        }
    }
    (done, stuck)
}

/// "the Moon Kite", or "4 things".
pub(super) fn listed(done: &[String]) -> String {
    if done.len() == 1 { format!("the {}", done[0]) } else { format!("{} things", done.len()) }
}

/// "3 x Orchard Apple"
pub(super) fn of(name: &str, qty: u16) -> String {
    if qty > 1 { format!("{qty} x {name}") } else { name.to_string() }
}

/// Puts something they're carrying in the chest of the house on `lot`: `qty` of it, or 0 for all.
/// ("Everything" is all but what they're holding and wearing.)
#[allow(clippy::too_many_arguments)]
pub fn store(world: &mut World, unit_id: u32, who: &str, kept: &mut Vec<Kept>, lot: u16, text: &str, qty: u16, now: i64) -> Result<String, String> {
    // (What they don't have isn't worth going home for.)
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if text.trim().is_empty() {
        return Err("Say what to put in the chest.".to_string());
    }
    let slots = plan_at(world, lot).map_or(0, |p| p.keeps);
    let house = world.land.holding(lot).and_then(|h| h.home.as_ref()).map_or(String::new(), |h| h.name.clone());
    if land::up_for_auction(world, lot) {
        return Err(format!("{house} is up for auction, so nothing more can be put away in it. Take it down first."));
    }
    let full = format!("The chest at {house} is full: it holds {slots} different things.");
    let at = to_put(&world.units[ui], text, qty)?;
    let ui = at_home(world, unit_id, who, lot, now)?;
    let k = drawer(kept, lot);
    let (done, stuck) = put_away(world, ui, &mut k.things, slots, at, qty);
    let n = k.things.len();
    kept.retain(|k| !k.is_empty());
    if done.is_empty() {
        return Err(full);
    }
    over_to(world, ui, "chest");
    let more = if stuck { format!(" {full}") } else { format!(" {n} of its {slots} places {} taken.", if n == 1 { "is" } else { "are" }) };
    Ok(format!("{name} put {} in the chest.{more}", listed(&done)))
}

/// Takes something out of the chest: `qty` of it, or 0 for all there is.
#[allow(clippy::too_many_arguments)]
pub fn take(world: &mut World, unit_id: u32, who: &str, kept: &mut Vec<Kept>, lot: u16, text: &str, qty: u16, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if text.trim().is_empty() {
        return Err("Say what to take out of the chest.".to_string());
    }
    let house = world.land.holding(lot).and_then(|h| h.home.as_ref()).map_or(String::new(), |h| h.name.clone());
    let there = format!("in the chest at {house}");
    let at = to_get(kept_at(kept, lot).map_or(&[], |k| &k.things), &there, text, qty)?;
    let ui = at_home(world, unit_id, who, lot, now)?;
    let (done, stuck) = get_out(world, ui, &mut drawer(kept, lot).things, at, qty);
    kept.retain(|k| !k.is_empty());
    if done.is_empty() {
        return Err(format!("{name} has no room in the inventory for that."));
    }
    over_to(world, ui, "chest");
    Ok(format!("{name} took {} out of the chest.{}", listed(&done), if stuck { " There's no room in the inventory for the rest." } else { "" }))
}

/// Whether a house can be put up for auction: only with nothing left in it.
pub fn must_be_empty(world: &World, kept: &[Kept], lot: u16) -> Result<(), String> {
    let mut left = Vec::new();
    if let Some(k) = kept_at(kept, lot) {
        if k.coins > 0 {
            left.push(auction::sum(k.coins, false));
        }
        if k.gems > 0 {
            left.push(auction::sum(k.gems, true));
        }
        if !k.things.is_empty() {
            left.push(format!("{} thing{} in the chest", k.things.len(), if k.things.len() == 1 { "" } else { "s" }));
        }
    }
    let hung = world.land.holding(lot).map_or(0, |h| h.hung.len());
    if hung > 0 {
        left.push(format!("{hung} thing{} on the walls", if hung == 1 { "" } else { "s" }));
    }
    if left.is_empty() {
        return Ok(());
    }
    let what = world.land.holding(lot).map(Holding::what).unwrap_or_default();
    Err(format!("There's still something in {what}: {}. Take it out first, or it'd go with the house.", left.join(", ")))
}

// ── The furniture ───────────────────────────────────────────────────────────────────────────

/// Does something with what's in a house: the one they're in, whoever's it is, or else the one on
/// `lot` (theirs), which they've to go to first. `food` is what to cook.
pub fn make_use(world: &mut World, unit_id: u32, who: &str, lot: Option<u16>, what: &str, food: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let thing = use_of(what).or_else(|| use_in(what)).ok_or_else(|| format!("There's no doing anything with '{}' at home.", what.trim()))?;
    let name = world.units[ui].name.clone();
    if let Some(lot) = lot.filter(|&l| house_in(world, &world.units[ui]).is_none_or(|h| h.0.code != l)) {
        // (Not worth going home for, if it isn't there.)
        if plan_at(world, lot).is_some_and(|p| !village_interior_things(p.name).iter().any(|t| t.what == thing.with)) {
            return Err(nothing_like_it(world, lot, thing));
        }
        at_home(world, unit_id, who, lot, now)?;
    }
    let Some((plot, house)) = house_in(world, &world.units[ui]) else { return Err(format!("{name} isn't in a house.")) };
    let at = (plot.x, plot.y);
    if !things_at(world, at).iter().any(|t| t.what == thing.with) {
        return Err(nothing_like_it(world, plot.code, thing));
    }
    match thing.with {
        "bed" => {
            seats::take_any(world, unit_id, "bed").map_err(|_| format!("There's somebody in every bed at {house}."))?;
            let u = &mut world.units[ui];
            u.home_activity = thing.doing;
            let (hurt, tight) = (u.hp < u.max_hp, u.drinks > 0);
            u.hp = u.hp.max(u.max_hp);
            (u.drinks, u.last_drink) = (0, 0);
            let good = match (hurt, tight) {
                (true, true) => " All their health's back, and so is their head.",
                (true, false) => " All their health's back.",
                (false, true) => " Their head's clear again.",
                _ => "",
            };
            return Ok(format!("{name} {}{good}", thing.said));
        }
        "stove" => {
            let Some(idx) = grocer::carrying(&world.units[ui], food) else {
                return Err(if food.trim().is_empty() { format!("{name} isn't carrying anything to cook. Gwen sells groceries at the General Store.") } else { format!("{name} isn't carrying any {} to cook. Gwen sells groceries at the General Store.", food.trim()) });
            };
            let (cooked, heals) = (grocer::STOCK[idx].name, grocer::STOCK[idx].heals);
            if grocer::STOCK[idx].smoked {
                return Err("Those aren't for cooking.".to_string());
            }
            // (What it does cold, and then the same again.)
            let was = world.units[ui].hp;
            grocer::eat(world, unit_id, cooked, now)?;
            let u = &mut world.units[ui];
            u.hp = (u.hp + heals as f32).min(u.max_hp.max(u.hp));
            let gained = (u.hp - was).round() as i32;
            over_to(world, ui, "stove");
            let good = if gained > 0 { format!("{gained} health back: it does twice as much good hot.") } else { "There was no need, but it was delicious.".to_string() };
            let done = if grocer::STOCK[idx].drunk { "warmed up the" } else { "made a hot meal of the" };
            return Ok(format!("{name} {done} {cooked}. {good}"));
        }
        "bath" => {
            let u = &mut world.units[ui];
            u.hp = (u.hp + 10.0).min(u.max_hp.max(u.hp));
        }
        "piano" => {
            // (There's a stool to it, if nobody's on it.)
            // And it can be heard: `food` is the tune, if they say.
            return super::music::play(world, unit_id, "piano", food, "", now);
        }
        _ => {}
    }
    over_to(world, ui, thing.with);
    Ok(format!("{name} {}", if thing.said.is_empty() { "had a look in the chest. It's locked." } else { thing.said }))
}

fn nothing_like_it(world: &World, lot: u16, thing: &Use) -> String {
    let house = world.land.holding(lot).and_then(|h| h.home.as_ref()).map_or("this house".to_string(), |h| h.name.clone());
    format!("There's no {} at {house}.", match thing.with {
        "books" => "bookcase",
        "tools" => "workbench",
        w => w,
    })
}

/// What there is to do in the house somebody's in, each once.
pub fn to_do_here(world: &World, u: &Unit) -> Vec<&'static Use> {
    let Some(at) = u.inside_home else { return Vec::new() };
    let here = things_at(world, at);
    USES.iter().filter(|w| w.with != "chest" && here.iter().any(|t| t.what == w.with)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::car_lot;
    use crate::village::land::{Home, PLANS};
    use crate::village::Spot;
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    /// Oak Savanna, with a house to each plan on its lots as far as they'll go, all Ann's.
    fn homes(plan: usize) -> (World, AgentScheduler, u32, u32, u16) {
        let mut w = World::generate_for_world_id("norcal-town__oak-savanna", 7);
        land::put_on_the_map(&mut w, Spot::from_slug("oak-savanna").unwrap());
        let p = land::plots_in(w.land.spot().unwrap()).find(|p| p.large).unwrap();
        w.land.held.push(Holding { plot: p.code, owner: "A".into(), owner_name: "Ann".into(), home: Some(Home { plan: plan as u8, wall: 0, roof: 0, name: "The Den".into(), ready: NOW - 1 }), up: false, locked: false, garage: 0, hung: Vec::new() });
        w.land.changed();
        land::step(&mut w, NOW);
        let mut sched = AgentScheduler::new();
        let [ann, bob] = ["Ann", "Bob"].map(|n| {
            let id = sched.register_character(&mut w, n.to_lowercase(), "p".into(), n.into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
            let u = w.units.iter_mut().find(|u| u.id == id).unwrap();
            (u.traits, u.who) = (Traits(Traits::IMMORTAL), n[..1].to_string());
            id
        });
        (w, sched, ann, bob, p.code)
    }

    fn unit(w: &World, id: u32) -> &Unit {
        w.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn every_house_has_a_safe_a_chest_and_a_bed_that_can_be_got_to() {
        for (i, plan) in PLANS.iter().enumerate() {
            let things = village_interior_things(plan.name);
            for what in ["safe", "chest", "bed", "stove", "bath", "sink", "fridge", "wardrobe"] {
                assert!(things.iter().any(|t| t.what == what), "no {what} in the {}", plan.name);
            }
            for t in things {
                assert!(["safe", "garage"].contains(&t.what) || use_of(t.what).is_some(), "nothing to do with the {}", t.what);
                // In front of it, or near enough
                let (x, y) = ((t.rect.0 + t.rect.2) / 2.0, t.rect.3);
                let gap = ((t.floor.0 - x) * ROOM.0).hypot((t.floor.1 - y) * ROOM.1);
                assert!(gap < 4.0, "the {} in the {} is {gap} from the floor", t.what, plan.name);
            }
            let (mut w, mut sched, ann, _, lot) = homes(i);
            let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
            assert!(w.enter_home(ann, at.0, at.1));
            w.units.iter_mut().for_each(|u| u.own_mind = true);
            for u in to_do_here(&w, unit(&w, ann)) {
                if u.with == "stove" {
                    continue;
                }
                let said = make_use(&mut w, ann, "A", None, u.with, "", NOW).unwrap_or_else(|e| panic!("{}: {e}", u.with));
                assert!(said.starts_with("Ann ") && said.ends_with('.'), "{said}");
                for n in 0..1500 {
                    sched.step(&mut w, NOW + n / 10, 600);
                    w.tick();
                }
                assert_eq!(doing(&w, unit(&w, ann)), Some(u.doing), "{} in the {}", u.with, plan.name);
                assert_eq!(asleep(&w, unit(&w, ann)), u.with == "bed");
            }
        }
        assert!(village_interior_things("Loggers Bar").is_empty());
    }

    #[test]
    fn money_goes_in_the_safe_and_comes_out_again() {
        let (mut w, _, ann, bob, lot) = homes(0);
        let mut kept = Vec::new();
        // Not from outside
        let why = safe(&mut w, ann, "A", &mut kept, lot, true, Some(50), false, 80, NOW).unwrap_err();
        assert_eq!(travel::wanted_at(&why), Some("The Den"));
        let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
        w.enter_home(ann, at.0, at.1);
        w.enter_home(bob, at.0, at.1);
        assert!(safe(&mut w, ann, "A", &mut kept, lot, true, Some(90), false, 80, NOW).unwrap_err().contains("only has 80 coins"));
        assert!(safe(&mut w, ann, "A", &mut kept, lot, true, Some(0), false, 80, NOW).is_err());
        assert!(safe(&mut w, ann, "A", &mut kept, lot, false, None, false, 80, NOW).unwrap_err().contains("no coins in the safe"));
        assert!(kept.is_empty());
        assert_eq!(safe(&mut w, ann, "A", &mut kept, lot, true, Some(50), false, 80, NOW).unwrap().0, 50);
        assert_eq!(safe(&mut w, ann, "A", &mut kept, lot, true, None, true, 7, NOW).unwrap().0, 7);
        assert_eq!((kept[0].coins, kept[0].gems), (50, 7));
        // Nobody else's to open
        assert!(safe(&mut w, bob, "B", &mut Vec::new(), lot, false, None, false, 0, NOW).unwrap_err().contains("isn't Bob's"));
        assert!(must_be_empty(&w, &kept, lot).unwrap_err().contains("50 coins, 7 gems"));
        assert_eq!(safe(&mut w, ann, "A", &mut kept, lot, false, Some(20), false, 30, NOW).unwrap().0, -20);
        assert!(safe(&mut w, ann, "A", &mut kept, lot, false, Some(31), false, 30, NOW).unwrap_err().contains("only 30 coins"));
        safe(&mut w, ann, "A", &mut kept, lot, false, None, false, 0, NOW).unwrap();
        safe(&mut w, ann, "A", &mut kept, lot, false, None, true, 0, NOW).unwrap();
        assert!(kept.is_empty() && must_be_empty(&w, &kept, lot).is_ok());
    }

    #[test]
    fn things_go_in_the_chest_and_come_out_as_they_were() {
        let (mut w, _, ann, _, lot) = homes(0);
        let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
        let ui = w.units.iter().position(|u| u.id == ann).unwrap();
        let mut kept = Vec::new();
        assert!(store(&mut w, ann, "A", &mut kept, lot, "ham", 1, NOW).unwrap_err().contains("doesn't have"), "and no going home for it");
        grocer::pack(&mut w, ui, 14, 5).unwrap();
        w.give_custom_item(ui, "Moon Kite".into(), "tool".into(), "Made by hand".into(), 1, "6x6|#ff0000,#00ff00|1....1/.1..1./..22../..22../.1..1./1....1".into(), "tool".into(), true, vec![], 0, "none".into()).unwrap();
        let kite = unit(&w, ann).custom_items.iter().find(|i| i.name.contains("Moon Kite")).unwrap().clone();
        assert!(travel::wanted_at(&store(&mut w, ann, "A", &mut kept, lot, "ham", 2, NOW).unwrap_err()).is_some());
        w.enter_home(ann, at.0, at.1);
        store(&mut w, ann, "A", &mut kept, lot, "ham", 2, NOW).unwrap();
        store(&mut w, ann, "A", &mut kept, lot, "ham", 1, NOW).unwrap();
        assert_eq!((kept[0].things.len(), kept[0].things[0].qty), (1, 3), "all in one pile");
        assert!(store(&mut w, ann, "A", &mut kept, lot, "ham", 9, NOW).unwrap_err().contains("only has 2"));
        // Everything, but for what's in hand
        assert_eq!(unit(&w, ann).held_item_id, Some(kite.id));
        store(&mut w, ann, "A", &mut kept, lot, "everything", 0, NOW).unwrap();
        assert_eq!(unit(&w, ann).custom_items.len(), 1);
        store(&mut w, ann, "A", &mut kept, lot, "the moon kite", 0, NOW).unwrap();
        assert_eq!((unit(&w, ann).held_item_id, unit(&w, ann).custom_items.len()), (None, 0));
        assert!(must_be_empty(&w, &kept, lot).unwrap_err().contains("2 things in the chest"));
        take(&mut w, ann, "A", &mut kept, lot, "kite", 0, NOW).unwrap();
        let back = &unit(&w, ann).custom_items[0];
        assert_eq!((&back.name, &back.art, back.rarity, &back.description), (&kite.name, &kite.art, kite.rarity, &kite.description));
        assert!(take(&mut w, ann, "A", &mut kept, lot, "ham", 6, NOW).unwrap_err().contains("only 5"));
        take(&mut w, ann, "A", &mut kept, lot, "ham", 2, NOW).unwrap();
        take(&mut w, ann, "A", &mut kept, lot, "everything", 0, NOW).unwrap();
        assert!(kept.is_empty());
        assert_eq!(unit(&w, ann).custom_items.iter().map(|i| i.qty).sum::<u16>(), 6);
        // Only so much fits, and nothing's lost when it doesn't
        let slots = PLANS[0].keeps;
        kept.push(Kept { lot, coins: 0, gems: 0, things: (0..slots).map(|i| CustomItem { id: i as u32, name: format!("Thing {i}"), ..kite.clone() }).collect() });
        assert!(store(&mut w, ann, "A", &mut kept, lot, "ham", 0, NOW).unwrap_err().contains("is full"));
        assert_eq!(unit(&w, ann).custom_items.iter().map(|i| i.qty).sum::<u16>(), 6);
        take(&mut w, ann, "A", &mut kept, lot, "everything", 0, NOW).unwrap();
        assert_eq!((unit(&w, ann).custom_items.len(), kept[0].things.len()), (crate::world::MAX_CUSTOM_ITEMS_PER_UNIT, slots + 2 - crate::world::MAX_CUSTOM_ITEMS_PER_UNIT));
        assert!(take(&mut w, ann, "A", &mut kept, lot, "everything", 0, NOW).unwrap_err().contains("no room"));
    }

    #[test]
    fn a_locked_house_is_only_its_owners() {
        let (mut w, mut sched, ann, bob, lot) = homes(1);
        let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
        assert!(w.enter_home(bob, at.0, at.1));
        assert!(lock(&mut w, bob, "B", lot, true, NOW).unwrap_err().contains("isn't Bob's house"));
        assert!(lock(&mut w, ann, "A", lot, false, NOW).unwrap_err().contains("unlocked already"));
        // From anywhere; whoever's in there can still get out, and then they can't get back in
        assert!(lock(&mut w, ann, "A", lot, true, NOW).unwrap().contains("can still get out"));
        assert!(lock(&mut w, ann, "A", lot, true, NOW).unwrap_err().contains("locked already"));
        assert!(w.exit_home(bob));
        assert!(!w.enter_home(bob, at.0, at.1) && unit(&w, bob).inside_home.is_none());
        assert!(seats::take_any(&mut w, bob, "").is_err() || unit(&w, bob).inside_home != Some(at));
        assert!(land::locked_out(&w, "B", "The Den").unwrap().contains("Only Ann"));
        assert_eq!((land::locked_out(&w, "A", "The Den"), land::locked_out(&w, "B", "Somewhere Else")), (None, None));
        // Nobody wanders in either, however long they're about
        for u in w.units.iter_mut().filter(|u| u.id == bob) {
            (u.x, u.y, u.own_mind) = (at.0 as f32, at.1 as f32 + 1.0, false);
        }
        for n in 0..4000 {
            sched.step(&mut w, NOW + n / 10, 600);
            w.tick();
            assert_ne!(unit(&w, bob).inside_home, Some(at));
        }
        assert!(w.enter_home(ann, at.0, at.1), "its owner has the key");
        // The town's told of it, once, and it keeps
        let mut town = World::generate_for_world_id("norcal-town", 7);
        town.land.take_from(&w.land);
        town.land.held[0].locked = false;
        let (rev, news) = (town.land.rev, w.land.tell());
        assert!(!w.land.has_news() && news.len() == 1);
        town.land.hear_news(&news);
        assert!(town.land.held[0].locked && town.land.rev != rev);
        let back = World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap();
        assert!(back.land == w.land && back.land.held[0].locked);
        assert_eq!(unit(&back, ann).who, "A");
        // Sold, there's a new key
        town.land.hand_over(lot, "B", "Bob");
        assert!(!town.land.held[0].locked);
        town.land.hear_news(&news);
        assert!(!town.land.held[0].locked, "what the last owner did doesn't count any more");
    }

    #[test]
    fn cars_are_kept_in_the_garage() {
        let (mut w, _, ann, bob, lot) = homes(2);
        let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
        let holds = PLANS[2].garage.len();
        assert_eq!(holds, 2);
        for u in w.units.iter_mut() {
            u.cars = 0b1111;
        }
        let drive = |w: &mut World, id: u32, car: usize| {
            w.exit_home(id);
            w.units.iter_mut().find(|u| u.id == id).unwrap().driving = car as u8 + 1;
            assert!(w.enter_home(id, at.0, at.1));
        };
        let (den, shop) = ((Spot::from_slug("oak-savanna").unwrap(), "The Den".to_string()), (Spot::TOWN, car_lot::SHOP.to_string()));
        // Driven home, a car goes in; somebody else's doesn't
        drive(&mut w, ann, 0);
        assert_eq!((w.land.held[0].cars(), car_lot::driving(unit(&w, ann))), (vec![0], None));
        assert!(land::about_the_car(&w, unit(&w, ann)).contains("in the garage"));
        assert_eq!((car_lot::kept_at(&w, unit(&w, ann), 0), car_lot::kept_at(&w, unit(&w, ann), 1)), (den, shop.clone()));
        drive(&mut w, bob, 1);
        assert_eq!((w.land.held[0].cars(), car_lot::kept_at(&w, unit(&w, bob), 0)), (vec![0], shop));
        assert!(car_lot::to_garage(&w, unit(&w, ann), "A", car_lot::STOCK[0].name, "", NOW).unwrap_err().contains("already"));
        assert_eq!(car_lot::to_garage(&w, unit(&w, ann), "A", "", "the den", NOW).unwrap().0, (1..4).max_by_key(|&i| car_lot::STOCK[i].price).unwrap());
        assert!(car_lot::to_garage(&w, unit(&w, bob), "B", "", "the den", NOW).is_err());
        // It holds what it holds
        drive(&mut w, ann, 2);
        assert!(!w.land.held[0].has_room());
        assert!(car_lot::to_garage(&w, unit(&w, ann), "A", "", "", NOW).unwrap_err().contains("full"));
        drive(&mut w, ann, 3);
        assert_eq!((w.land.held[0].cars(), car_lot::driving(unit(&w, ann))), (vec![0, 2], Some(3)));
        // Taking one out makes room for the one they came in
        assert_eq!(car_lot::take_out(&mut w, ann, car_lot::STOCK[2].name, NOW), Ok(2));
        assert_eq!((w.land.held[0].cars(), car_lot::driving(unit(&w, ann))), (vec![0, 3], Some(2)));
        // It keeps, and the next to own the house doesn't get the cars
        let back = World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap();
        assert_eq!(back.land.held[0].cars(), vec![0, 3]);
        w.exit_home(ann);
        assert!(car_lot::take_out(&mut w, ann, car_lot::STOCK[0].name, NOW).is_err(), "not from outside");
        w.land.hand_over(lot, "B", "Bob");
        assert!(w.land.held[0].cars().is_empty() && car_lot::owned(unit(&w, ann)).len() == 4);
        assert_eq!(car_lot::kept_at(&w, unit(&w, ann), 0).1, car_lot::SHOP);
    }

    #[test]
    fn every_house_has_a_garage_somebody_can_walk_round() {
        for p in &PLANS {
            let plane = crate::village_interior_plane(p.name).unwrap();
            let bays = village_interior_things(p.name).iter().filter(|t| t.what == "garage").count();
            assert_eq!(bays, p.garage.len(), "{}", p.name);
            for (i, &(x, y)) in p.garage.iter().enumerate() {
                let mid = x + car_lot::BAY.0 / 2.0;
                assert!(!plane.is_ground(mid as usize, y as usize + 2), "{} has no bay {i}", p.name);
                assert!(plane.is_ground(mid as usize, (y + car_lot::BAY.1).ceil() as usize - 1), "no walking past bay {i} in the {}", p.name);
            }
        }
    }

    #[test]
    fn a_night_in_bed_and_a_hot_meal_do_you_good() {
        let (mut w, _, ann, bob, lot) = homes(1);
        let at = land::plot(lot).map(|p| (p.x, p.y)).unwrap();
        let ui = w.units.iter().position(|u| u.id == ann).unwrap();
        (w.units[ui].hp, w.units[ui].drinks) = (1.0, 4);
        assert_eq!(travel::wanted_at(&make_use(&mut w, ann, "A", Some(lot), "sleep in my bed", "", NOW).unwrap_err()), Some("The Den"));
        assert!(make_use(&mut w, ann, "A", Some(lot), "piano", "", NOW).unwrap_err().contains("no piano at The Den"));
        w.enter_home(ann, at.0, at.1);
        w.enter_home(bob, at.0, at.1);
        assert!(make_use(&mut w, ann, "A", None, "cook dinner", "", NOW).unwrap_err().contains("isn't carrying anything to cook"));
        grocer::pack(&mut w, ui, 14, 1).unwrap();
        let heals = grocer::STOCK[14].heals as f32;
        make_use(&mut w, ann, "A", None, "cook dinner", "", NOW).unwrap();
        assert_eq!((unit(&w, ann).hp, unit(&w, ann).custom_items.len()), ((1.0 + heals * 2.0).min(unit(&w, ann).max_hp), 0));
        make_use(&mut w, ann, "A", None, "go to bed", "", NOW).unwrap();
        assert_eq!((unit(&w, ann).hp, unit(&w, ann).drinks), (unit(&w, ann).max_hp, 0));
        // A guest can have the other side of the bed; and sitting down is never on one
        make_use(&mut w, bob, "B", None, "take a nap", "", NOW).unwrap();
        assert!(unit(&w, ann).seat != unit(&w, bob).seat);
        seats::take_any(&mut w, bob, "").unwrap();
        assert_ne!(seats::seat_of(&w, unit(&w, bob)).unwrap().what, "bed");
        for (said, want) in [("play the piano", "piano"), ("sleep in my bed", "bed"), ("put a record on", "gramophone"), ("warm up by the fire", "fire"), ("Watch some TV", "television"), ("have a bath", "bath")] {
            assert_eq!(use_in(said).map(|u| u.with), Some(want), "{said}");
        }
        assert_eq!(use_in("say hello"), None);
    }
}
