//! The Car Dealership: Dave stands behind the counter in the showroom and sells cars for coins.
//! A car that's been bought is kept at the dealership, in the customers' bays, until its owner
//! takes it out; it's back there whenever they aren't driving it, unless they've driven it home to a
//! house of their own with room in the garage ([`super::land::Holding::garage`]).
//!
//! Which cars somebody has, and the one they're out in, are kept on the [`Unit`] (so they're saved
//! with the world and everyone watching sees them); the coins are the caller's business, as at the
//! bar ([`super::bar`]).

use super::bar::{self, plain, Order, ROOM};
use super::car_art::Shape;
use super::land::{self, Change, Holding};
use super::{travel, Spot};
use crate::world::{Unit, World};

/// The dealership's name in the town plan.
pub const SHOP: &str = "Car Dealership";
/// Who sells the cars.
pub const KEEPER: &str = "Dave";

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (33, 14, 14);
/// The floor between the prize cabinet and the counter, in tiles: Dave's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (33.6, 9.0, 46.4, 13.92);
pub(super) const AT_COUNTER: f32 = 13.9;
/// Where customers stand to be served.
const IN_FRONT: f32 = 16.7;
/// The till, in tiles from the left.
pub const TILL: isize = 43;
/// The price board standing on the counter, in pixels of the room's picture: left, top, width and
/// height.
pub const PRICE_BOARD: (isize, isize, isize, isize) = (556, 197, 52, 35);
/// The middle of the counter, as a room position: where to look to see the showroom.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 14.5 / ROOM.1);

/// The cars on show, by what they are and where (in tiles, ten by five).
pub const ON_SHOW: [(usize, isize, isize); 4] = [(10, 20, 6), (3, 50, 6), (6, 20, 17), (11, 50, 17)];
/// The bays where customers' cars are kept: the left of each and the top, in tiles, and how big.
pub const BAYS: [(f32, f32); 12] = [
    (1.6, 30.2), (12.4, 30.2), (23.2, 30.2),
    (1.6, 35.0), (12.4, 35.0), (23.2, 35.0),
    (1.6, 39.8), (12.4, 39.8), (23.2, 39.8),
    (1.6, 44.6), (12.4, 44.6), (23.2, 44.6),
];
pub const BAY: (f32, f32) = (10.2, 4.4);
/// How long a car is in the room's picture, in pixels: about three people long.
pub const IN_THE_ROOM: usize = 104;

fn on(rect: (f32, f32, f32, f32), room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    px >= rect.0 && px <= rect.0 + rect.2 && py >= rect.1 && py <= rect.1 + rect.3
}

/// Whether this room position is on the price board (give or take a fingertip).
pub fn on_price_board(room_x: f32, room_y: f32) -> bool {
    let (x, y, w, h) = PRICE_BOARD;
    on((x as f32 - 5.0, y as f32 - 5.0, w as f32 + 10.0, h as f32 + 10.0), room_x, room_y)
}

/// Or on one of the cars in the showroom.
pub fn on_a_car(room_x: f32, room_y: f32) -> bool {
    ON_SHOW.iter().any(|&(_, x, y)| on((x as f32 * 16.0 + 16.0, y as f32 * 16.0, 128.0, 90.0), room_x, room_y))
}

#[derive(Debug, Clone, Copy)]
pub struct Ride {
    pub name: &'static str,
    /// The part of the price list it's under.
    pub kind: &'static str,
    /// In coins.
    pub price: i64,
    /// Whether it goes off the road as readily as on it.
    pub rough: bool,
    pub note: &'static str,
    pub shape: Shape,
    /// The paint, and the second colour (a roof, a stripe, panels).
    pub paint: [u8; 3],
    pub trim: [u8; 3],
}

#[allow(clippy::too_many_arguments)]
const fn ride(kind: &'static str, shape: Shape, name: &'static str, price: i64, rough: bool, paint: [u8; 3], trim: [u8; 3], note: &'static str) -> Ride {
    Ride { name, kind, price, rough, note, shape, paint, trim }
}

const CHEAP: &str = "Runabouts";
const WORK: &str = "Trucks and vans";
const FANCY: &str = "Something special";

pub const STOCK: [Ride; 12] = [
    ride(CHEAP, Shape::Beater, "Rusty Beater", 75, false, [150, 96, 62], [96, 128, 132], "Two hundred thousand miles of pure potential."),
    ride(CHEAP, Shape::Cart, "Golf Cart", 120, false, [238, 240, 232], [70, 150, 92], "Street legal, says Dave. Says only Dave."),
    ride(CHEAP, Shape::Hatch, "Lemon Hatchback", 250, false, [246, 206, 62], [40, 42, 50], "It's the colour that's called Lemon. Mostly."),
    ride(CHEAP, Shape::Sedan, "Highway Sedan", 700, false, [58, 104, 176], [214, 222, 232], "One careful owner, and Dave's cousin."),
    ride(WORK, Shape::Pickup, "Timber Pickup", 900, true, [188, 52, 44], [240, 232, 214], "Hauls wood, hay, and friends who are moving."),
    ride(WORK, Shape::Wagon, "Coast Wagon", 1_200, false, [92, 158, 160], [168, 112, 62], "Real wood on the sides. Do not park near beavers."),
    ride(WORK, Shape::Van, "Camper Van", 1_800, false, [240, 148, 72], [250, 242, 222], "Sleeps four, or one with a surfboard."),
    ride(WORK, Shape::Jeep, "Backwoods 4x4", 3_200, true, [92, 116, 66], [44, 46, 44], "Roads are just a suggestion."),
    ride(WORK, Shape::Rig, "Logging Big Rig", 5_500, false, [44, 92, 82], [214, 176, 72], "Comes with the logs. Nobody's asked whose."),
    ride(FANCY, Shape::Convertible, "Vineyard Convertible", 4_000, false, [122, 28, 58], [236, 214, 178], "Pairs well with sunsets and a headscarf."),
    ride(FANCY, Shape::Muscle, "Redwood Muscle", 8_000, false, [176, 44, 32], [250, 244, 230], "You'll hear it a town before you see it."),
    ride(FANCY, Shape::Roadster, "Golden Bear Roadster", 25_000, false, [232, 178, 50], [40, 30, 34], "The cup holders are also gold. Dave cried a little."),
];

// ── Whose is whose ──────────────────────────────────────────────────────────────────────────

pub fn has(u: &Unit, i: usize) -> bool {
    u.cars >> i & 1 == 1
}

/// The cars somebody has, by their place in [`STOCK`].
pub fn owned(u: &Unit) -> Vec<usize> {
    (0..STOCK.len()).filter(|&i| has(u, i)).collect()
}

/// The car they've got out, if they have one out (it's parked at the door while they're indoors).
pub fn driving(u: &Unit) -> Option<usize> {
    (u.driving as usize).checked_sub(1).filter(|&i| i < STOCK.len() && has(u, i))
}

/// Whether they're on the road in it this minute.
pub fn at_the_wheel(u: &Unit) -> Option<usize> {
    driving(u).filter(|_| u.inside_home.is_none() && !u.is_out())
}

/// The cars in the customers' bays: whose, and which (as many as there are bays for).
pub fn in_the_bays(world: &World) -> Vec<(String, usize)> {
    let mut all: Vec<(String, usize)> = Vec::new();
    for u in world.units.iter().filter(|u| u.cars != 0 && u.hp > 0.0) {
        let out = driving(u);
        all.extend(owned(u).into_iter().filter(|&i| Some(i) != out && world.land.garage_of(u, i).is_none()).map(|i| (u.name.clone(), i)));
    }
    all.sort();
    all.truncate(BAYS.len());
    all
}

// ── Asking for one ──────────────────────────────────────────────────────────────────────────

/// What people call them for short, the longer ones first.
const CALLED: [(&str, &str); 38] = [
    ("rusty beater", "Rusty Beater"), ("beater", "Rusty Beater"), ("rust bucket", "Rusty Beater"), ("golf cart", "Golf Cart"), ("golf buggy", "Golf Cart"),
    ("buggy", "Golf Cart"), ("hatchback", "Lemon Hatchback"), ("lemon", "Lemon Hatchback"), ("sedan", "Highway Sedan"),
    ("pickup truck", "Timber Pickup"), ("pick up truck", "Timber Pickup"), ("pickup", "Timber Pickup"), ("station wagon", "Coast Wagon"),
    ("wagon", "Coast Wagon"), ("woodie", "Coast Wagon"), ("woody", "Coast Wagon"), ("camper van", "Camper Van"), ("campervan", "Camper Van"),
    ("camper", "Camper Van"), ("van", "Camper Van"), ("4x4", "Backwoods 4x4"), ("four by four", "Backwoods 4x4"), ("jeep", "Backwoods 4x4"),
    ("off roader", "Backwoods 4x4"), ("offroader", "Backwoods 4x4"), ("suv", "Backwoods 4x4"), ("big rig", "Logging Big Rig"),
    ("logging truck", "Logging Big Rig"), ("semi truck", "Logging Big Rig"), ("semi", "Logging Big Rig"), ("rig", "Logging Big Rig"),
    ("convertible", "Vineyard Convertible"), ("muscle car", "Redwood Muscle"), ("muscle", "Redwood Muscle"), ("roadster", "Golden Bear Roadster"),
    ("sports car", "Golden Bear Roadster"), ("gold car", "Golden Bear Roadster"), ("golden car", "Golden Bear Roadster"),
];

/// Any old one will do.
const ANY: [&str; 10] = ["car", "cars", "vehicle", "vehicles", "ride", "wheels", "automobile", "motor", "truck", "trucks"];

/// The first of these words or phrases in a line of plain words, with where it is.
fn first<'a>(line: &str, words: impl Iterator<Item = &'a str>) -> Option<(usize, &'a str)> {
    words.filter_map(|w| line.find(&format!(" {w} ")).map(|at| (at, w))).min_by_key(|&(at, w)| (at, std::cmp::Reverse(w.len())))
}

/// The car that's named somewhere in what's said, in full or for short.
pub fn named_in(said: &str) -> Option<usize> {
    named_words(&format!(" {} ", plain(said))).map(|n| n.0)
}

/// The car a line of plain words names (with a space at each end), and the words that do.
fn named_words(line: &str) -> Option<(usize, String)> {
    for (i, r) in STOCK.iter().enumerate() {
        let name = plain(r.name);
        if line.contains(&format!(" {name} ")) {
            return Some((i, name));
        }
    }
    CALLED.iter().find(|(called, _)| line.contains(&format!(" {called} "))).and_then(|(called, name)| Some((STOCK.iter().position(|r| r.name == *name)?, called.to_string())))
}

/// Whether a line's about a car at all, by name or not.
pub fn asks_for(said: &str) -> bool {
    let line = format!(" {} ", plain(said)).replace(" car dealership ", " ").replace(" car shop ", " ").replace(" car lot ", " ");
    named_words(&line).is_some() || first(&line, ANY.into_iter().filter(|w| *w != "ride")).is_some()
}

/// The words for a car taken out of a line, with "the", "my" or "in" before them: "drive the truck
/// to the lighthouse" is "drive to the lighthouse". Which car it was, if it's one in particular.
pub fn without_car(said: &str) -> (String, Option<usize>, bool) {
    let mut line = format!(" {} ", plain(said));
    let named = named_words(&line);
    let word = named.as_ref().map(|n| n.1.clone()).or_else(|| first(&line, ANY.into_iter()).filter(|(at, w)| *w != "ride" || line[..*at].ends_with(" your") || line[..*at].ends_with(" my")).map(|f| f.1.to_string()));
    let Some(word) = word else { return (line.trim().to_string(), None, false) };
    let at = line.find(&format!(" {word} ")).unwrap_or(0);
    let mut from = at;
    // (What came before it goes with it.)
    loop {
        let before = line[..from].trim_end().to_string();
        let last = before.rsplit(' ').next().unwrap_or("");
        if !last.is_empty() && ["the", "my", "your", "a", "an", "our", "in", "by", "using", "with", "new", "of", "one", "his", "her", "their"].contains(&last) {
            from = before.len() - last.len() - 1;
        } else {
            break;
        }
    }
    line.replace_range(from..at + 1 + word.len(), "");
    (line.trim().to_string(), named.map(|n| n.0), true)
}

/// A car by its name, or by enough of it to be the only one meant.
fn find(text: &str) -> Option<usize> {
    // ("Car" isn't enough of "golf cart".)
    let want = format!(" {} ", plain(text));
    if want.trim().is_empty() {
        return None;
    }
    named_in(text).or_else(|| {
        let mut like = (0..STOCK.len()).filter(|&i| format!(" {} ", plain(STOCK[i].name)).contains(&want));
        match (like.next(), like.next()) {
            (Some(i), None) => Some(i),
            _ => None,
        }
    })
}

/// "Truck" could be either of these.
fn is_truck(i: usize) -> bool {
    matches!(STOCK[i].shape, Shape::Pickup | Shape::Rig | Shape::Jeep)
}

fn wants_truck(text: &str) -> bool {
    let line = format!(" {} ", plain(text));
    [" truck ", " trucks "].iter().any(|w| line.contains(w))
}

/// Which of theirs is meant: the one named, or the one they have out, or the best they've got.
/// (Of those, one that's in the garage of the house they're in comes first.)
fn theirs(world: &World, u: &Unit, text: &str) -> Result<usize, String> {
    let mine = owned(u);
    if mine.is_empty() {
        return Err(format!("{} doesn't have a car. Dave sells them at the Car Dealership.", u.name));
    }
    if let Some(i) = find(text) {
        return mine.contains(&i).then_some(i).ok_or_else(|| format!("{} doesn't have {}. Dave sells them at the Car Dealership.", u.name, a(STOCK[i].name)));
    }
    let truck = wants_truck(text);
    if let Some(i) = driving(u).filter(|&i| !truck || is_truck(i)) {
        return Ok(i);
    }
    let here = |i: usize| garage(world, u, i).is_some_and(|g| in_garage(world, u, g));
    mine.into_iter().filter(|&i| !truck || is_truck(i)).max_by_key(|&i| (here(i), STOCK[i].price)).ok_or_else(|| format!("{} doesn't have a truck. Dave sells them at the Car Dealership.", u.name))
}

/// Where the dealership is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Dave, in his own showroom.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

// ── Dave ────────────────────────────────────────────────────────────────────────────────────

/// Whether a room position is behind the counter.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Dave behind the counter if he's anywhere else, and heading nowhere else.
pub fn mind_the_lot(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (40.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Selling cars";
    }
}

/// The nearest place along the counter where nothing standing on it (price board, till) hides him.
fn in_view(x: f32) -> f32 {
    x.clamp(38.8, 46.1)
}

/// How far along the counter (in tiles) each customer standing at it is.
fn at_the_counter(world: &World) -> Vec<f32> {
    world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.name != KEEPER && in_shop(world, u))
        .map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1))
        .filter(|&(x, y)| y > COUNTER_TILES.1 as f32 && y < IN_FRONT + 3.0 && x > BEHIND.0 && x < BEHIND.2)
        .map(|(x, _)| x)
        .collect()
}

const SERVE: &str = "Closing a sale";

/// One tick of Dave about his work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let guests = at_the_counter(world);
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_lot(u);
    if !bar::done_there(u, rng, u.home_activity == SERVE) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Selling cars", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=4 if !guests.is_empty() => (in_view(guests[rng.range_usize(guests.len())]), AT_COUNTER, "Talking somebody into the bigger engine"),
            0..=1 => (anywhere, BEHIND.1 + 0.2, "Polishing the best-seller cups"),
            2 => (42.0, AT_COUNTER, "Counting the day's takings"),
            3..=4 => (in_view(anywhere), 11.0 + rng.next_f32(), "Practising his handshake"),
            5 => (anywhere, 12.0, "On the phone about a canoe"),
            _ => (in_view(anywhere), AT_COUNTER, "Waving at everyone who walks past"),
        }
    });
}

fn dave_says(world: &mut World, to: &str, line: String) {
    if let Some(di) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let d = &mut world.units[di];
        (d.home_target_x, d.home_target_y, d.home_activity) = (40.0 / ROOM.0, AT_COUNTER / ROOM.1, SERVE);
        let _ = world.push_chat_message(di, Some(to), &line);
    }
}

// ── What customers do ───────────────────────────────────────────────────────────────────────

/// Goes to the dealership if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let places = at_the_counter(world);
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [40.5, 38.0, 43.0, 36.0, 45.0].into_iter().find(|x| !places.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(40.5);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Hearing about the car of their dreams";
        }
    }
    Ok(text)
}

pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now)
}

/// Buys a car from Dave with the customer's `gold`: it goes in the customers' bays, to take out
/// when they like. They go to the dealership first if they aren't in it. `text` is its name, or
/// just "a car", when it's the best one they can afford and don't have.
pub fn buy(world: &mut World, unit_id: u32, text: &str, gold: i64, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Car Dealership in this world.".to_string());
    }
    let u = &world.units[ui];
    let name = u.name.clone();
    let idx = match find(text) {
        Some(i) => i,
        None if asks_for(text) => {
            let truck = wants_truck(text);
            let new: Vec<usize> = (0..STOCK.len()).filter(|&i| !has(u, i) && (!truck || is_truck(i))).collect();
            let within = |i: &&usize| STOCK[**i].price <= gold;
            match (new.iter().filter(within).max_by_key(|&&i| STOCK[i].price), new.iter().min_by_key(|&&i| STOCK[i].price)) {
                (Some(&i), _) | (None, Some(&i)) => i,
                (None, None) => return Err(format!("{name} has one of everything Dave sells.")),
            }
        }
        None if text.trim().is_empty() => return Err("Say which car: Dave has a price board.".to_string()),
        None => return Err(format!("Dave doesn't sell '{}'. Pick a car off his price board by its name.", text.trim())),
    };
    let r = STOCK[idx];
    if has(u, idx) {
        return Err(format!("{} already has {}.", name, a(r.name)));
    }
    if r.price > gold {
        return Err(format!("The {} costs {} coins, and {} has {}.", r.name, r.price, name, gold));
    }
    go(world, unit_id, now)?;
    // (Whatever they came in goes in its bay.)
    world.units[ui].driving = 0;
    world.units[ui].cars |= 1 << idx;
    let patter = ["Pleasure doing business! Tell your friends.", "She's all yours. No refunds!", "You just made me FIVE-time best seller.", "I knew it the minute you walked in. That's your car."];
    let line = format!("{}, {} coins. {}", r.name, r.price, bar::picked(world, &patter));
    dave_says(world, &name, line);
    Ok(Order { cost: r.price, text: format!("{} bought {} for {} coins. It's kept at the Car Dealership, ready to drive.", name, a(r.name), r.price) })
}

/// What Dave gives for a car: half its price.
pub fn gives(r: &Ride) -> i64 {
    (r.price + 1) / 2
}

/// Sells one of their cars back to Dave. The order's cost is what they pay, so it's below nothing.
pub fn sell(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Car Dealership in this world.".to_string());
    }
    let u = &world.units[ui];
    let (name, idx) = (u.name.clone(), theirs(world, u, text)?);
    // (If it could be any of several, they had better say.)
    if find(text).is_none() && owned(u).len() > 1 {
        let all: Vec<&str> = owned(u).into_iter().map(|i| STOCK[i].name).collect();
        return Err(format!("{} has {} cars ({}). Say which to sell.", name, all.len(), all.join(", ")));
    }
    go(world, unit_id, now)?;
    world.units[ui].driving = 0;
    world.units[ui].cars &= !(1 << idx);
    if let Some(lot) = world.land.garage_of(&world.units[ui], idx).map(|h| h.plot) {
        world.land.change(lot, Change::Car(idx, false));
    }
    let (r, paid) = (STOCK[idx], gives(&STOCK[idx]));
    let patter = ["I'm robbing myself here.", "I'll find her a good home. For double.", "Shake on it!", "Come back when you're ready to upgrade."];
    let line = format!("{} coins for the {}. {}", paid, r.name, bar::picked(world, &patter));
    dave_says(world, &name, line);
    Ok(Order { cost: -paid, text: format!("{} sold the {} back to Dave for {} coins.", name, r.name, paid) })
}

/// Whether somebody could get in one of their cars just now, and which it'd be (`text` as for
/// [`sell`]): they need to have one, and to be sober.
pub fn could_drive(world: &World, u: &Unit, text: &str) -> Result<usize, String> {
    let i = theirs(world, u, text)?;
    if u.drinks >= bar::TIPSY {
        return Err(format!("{} is {} and isn't getting behind a wheel. Walk, or sleep it off.", u.name, bar::state(u)));
    }
    Ok(i)
}

/// The house of theirs that a car's in the garage of, if it's in one.
fn garage<'a>(world: &'a World, u: &Unit, i: usize) -> Option<&'a Holding> {
    world.land.garage_of(u, i).filter(|h| h.home.is_some())
}

/// Whether they're in that house.
fn in_garage(world: &World, u: &Unit, h: &Holding) -> bool {
    let p = h.at();
    world.land.spot() == Some(p.spot) && u.inside_home == Some((p.x, p.y))
}

/// Where a car of theirs is kept: which part of the map, and the building.
pub fn kept_at(world: &World, u: &Unit, i: usize) -> (Spot, String) {
    match garage(world, u, i) {
        Some(h) => (h.at().spot, h.home.as_ref().map_or(String::new(), |o| o.name.clone())),
        None => (Spot::TOWN, SHOP.to_string()),
    }
}

/// Which car's to go in the garage of which house of theirs, and where that is (`car` and `house` in
/// their words), if there's room for it: the one they're in, if they don't say, or the best that
/// isn't there already.
pub fn to_garage(world: &World, u: &Unit, who: &str, car: &str, house: &str, now: i64) -> Result<(usize, Spot, String), String> {
    let code = super::at_home::which(world, u.id, who, house, now)?;
    let h = world.land.holding(code).ok_or("There's no such house.")?;
    let (name, holds) = h.home.as_ref().map(|o| (o.name.clone(), o.plan().garage.len())).unwrap_or_default();
    let other = owned(u).into_iter().filter(|&i| !h.keeps_car(i)).max_by_key(|&i| STOCK[i].price);
    let i = match (find(car).is_none() && !wants_truck(car), driving(u).or(other)) {
        (true, Some(i)) => could_drive(world, u, STOCK[i].name)?,
        _ => could_drive(world, u, car)?,
    };
    if h.keeps_car(i) {
        return Err(format!("The {} is in the garage at {name} already.", STOCK[i].name));
    }
    if !h.has_room() {
        let has: Vec<&str> = h.cars().into_iter().map(|i| STOCK[i].name).collect();
        return Err(format!("The garage at {name} holds {holds}, and it's full: the {}.", has.join(", the ")));
    }
    Ok((i, h.at().spot, name))
}

/// Gets in one of their cars, where it's kept (or swaps, if they're in another): the driving off is
/// the scheduler's (`AgentScheduler::walk`).
pub fn take_out(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<usize, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let i = could_drive(world, &world.units[ui], text)?;
    if driving(&world.units[ui]) == Some(i) {
        return Ok(i);
    }
    if let Some(h) = garage(world, &world.units[ui], i) {
        if !in_garage(world, &world.units[ui], h) {
            return Err(travel::not_there(&kept_at(world, &world.units[ui], i).1));
        }
        let lot = h.plot;
        world.land.change(lot, Change::Car(i, false));
        land::pull_in(world, ui);
        world.units[ui].driving = i as u8 + 1;
        return Ok(i);
    }
    if shop_at(world).is_none() {
        return Err(format!("The {} is at the Car Dealership in town.", STOCK[i].name));
    }
    bar::go_to(world, unit_id, SHOP, now)?;
    world.units[ui].driving = i as u8 + 1;
    Ok(i)
}

/// Out of the car: it goes in the garage, if they're at home and there's room, or else back to the
/// dealership. What it was, if they had one out, and where it is now.
pub fn put_away(world: &mut World, unit_id: u32) -> Option<(usize, String)> {
    let ui = world.units.iter().position(|u| u.id == unit_id)?;
    let i = land::pull_in(world, ui).or_else(|| put_back(&mut world.units[ui]))?;
    let at = kept_at(world, &world.units[ui], i).1;
    Some((i, if at == SHOP { format!("at the {SHOP}") } else { format!("in the garage at {at}") }))
}

/// Out of the car, and it goes back to the dealership. What it was, if they had one out.
pub fn put_back(u: &mut Unit) -> Option<usize> {
    let was = driving(u);
    u.driving = 0;
    was
}

pub fn a(name: &str) -> String {
    format!("{} {}", if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" }, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    /// The town with Dave moved in, and a customer standing on the square.
    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let di = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, di).unwrap();
        let dave = sched
            .register_character(&mut world, "dave".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![])
            .unwrap()
            .unit_id;
        sched.set_routine("dave", residents::routine(di)).unwrap();
        residents::move_in(&mut world, dave, di);
        let guest = sched.register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, dave, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn dave_is_always_behind_the_counter() {
        let (mut world, mut sched, dave, guest) = town();
        let (sx, sy) = shop_at(&world).unwrap();
        let plane = world.interior_plane(sx, sy).unwrap();
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "{x} {y}");
            }
        }
        for x in [36.0, 38.0, 40.5, 43.0, 45.0] {
            assert!(plane.is_ground_norm(x / ROOM.0, IN_FRONT / ROOM.1), "{x}");
        }
        go(&mut world, guest, NOW).unwrap();
        let mut been = std::collections::BTreeSet::new();
        for i in 0..6000 {
            sched.step(&mut world, NOW + i / 10, 600);
            world.tick();
            let u = unit(&world, dave);
            assert!(in_shop(&world, u) && behind(u.home_room_x, u.home_room_y), "{} {}", u.home_room_x, u.home_room_y);
            been.insert(u.home_activity);
        }
        assert!(been.len() >= 4, "{been:?}");
    }

    #[test]
    fn cars_are_bought_kept_at_the_shop_and_sold() {
        let (mut world, _, _, guest) = town();
        assert!(buy(&mut world, guest, "a car", 20, NOW).unwrap_err().contains("costs 75 coins"));
        let got = buy(&mut world, guest, "the pickup truck", 1_000, NOW).unwrap();
        assert_eq!((got.cost, owned(unit(&world, guest))), (900, vec![4]), "{}", got.text);
        assert!(got.text.contains("kept at the Car Dealership"));
        assert!(in_shop(&world, unit(&world, guest)));
        assert_eq!(in_the_bays(&world), [("Guest".to_string(), 4)]);
        assert!(buy(&mut world, guest, "pickup", 9_000, NOW).unwrap_err().contains("already has a Timber Pickup"));
        // The best that can be had for the money
        assert_eq!(buy(&mut world, guest, "a car", 800, NOW).unwrap().cost, 700);
        // Out in it, it isn't in its bay
        assert_eq!(take_out(&mut world, guest, "truck", NOW), Ok(4));
        assert_eq!(driving(unit(&world, guest)), Some(4));
        assert_eq!(in_the_bays(&world), [("Guest".to_string(), 3)]);
        assert!(sell(&mut world, guest, "my car", NOW).unwrap_err().contains("Say which"));
        let sold = sell(&mut world, guest, "the pickup", NOW).unwrap();
        assert_eq!((sold.cost, owned(unit(&world, guest)), driving(unit(&world, guest))), (-450, vec![3], None));
        assert_eq!(sell(&mut world, guest, "car", NOW).unwrap().cost, -350);
        assert!(take_out(&mut world, guest, "", NOW).unwrap_err().contains("doesn't have a car"));
        // Kept with the world
        world.units.iter_mut().find(|u| u.id == guest).unwrap().cars = 0b1001;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().driving = 4;
        let back = World::from_snapshot_bytes(&world.to_snapshot_bytes()).unwrap();
        assert_eq!((unit(&back, guest).cars, driving(unit(&back, guest))), (0b1001, Some(3)));
    }

    #[test]
    fn nobody_drives_drunk() {
        let (mut world, _, _, guest) = town();
        buy(&mut world, guest, "golf cart", 500, NOW).unwrap();
        world.units.iter_mut().find(|u| u.id == guest).unwrap().drinks = bar::TIPSY;
        assert!(take_out(&mut world, guest, "", NOW).unwrap_err().contains("isn't getting behind a wheel"));
    }

    #[test]
    fn the_words_for_a_car_come_out_of_a_line() {
        for (said, rest, which, any) in [
            ("drive the truck to the lighthouse", "drive to the lighthouse", None, true),
            ("take my Timber Pickup to Frost Hollow", "take to frost hollow", Some(4), true),
            ("go to Dry Gulch in the 4x4", "go to dry gulch", Some(7), true),
            ("go to the beach by car", "go to the beach", None, true),
            ("drive to the pier", "drive to the pier", None, false),
            ("ride to the pier", "ride to the pier", None, false),
        ] {
            assert_eq!(without_car(said), (rest.to_string(), which, any), "{said}");
        }
        assert!(asks_for("buy a car") && asks_for("get me the roadster") && !asks_for("go to the car dealership") && !asks_for("buy a trucker cap"));
        for r in &STOCK {
            assert_eq!(named_in(r.name).map(|i| STOCK[i].name), Some(r.name));
            assert!(r.note.len() < 60 && gives(r) * 2 <= r.price + 1);
        }
        for (called, name) in CALLED {
            assert_eq!(named_in(called).map(|i| STOCK[i].name), Some(name), "{called}");
        }
    }
}
