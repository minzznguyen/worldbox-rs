//! Stowaway Storage: Lou behind the counter rents out lockers by the month, to keep things in. One
//! to a person, in three sizes, paid for a month at a time.
//!
//! A month is [`MONTH_DAYS`] days of the town's own ([`MONTH_SECS`] real seconds). When one's up the
//! next month's rent is taken by itself, out of the renter's pocket and then their savings at the
//! bank. If they haven't got it, the locker's cleared and what was in it goes up at the Auction
//! House ([`super::auction::clear_a_locker`]), where the rent comes out of what it makes.
//!
//! The lockers are kept with the world, but the coins are the caller's business as at the bar: when
//! rent's due ([`due`]) it's for whoever keeps the renter's coins to see to it ([`settle`]). The
//! months only go by while the world's running, so nobody loses their things to a game that was shut.

use super::bar::{self, ROOM};
use super::land::Deal;
use super::{at_home, auction, bank};
use crate::world::{CustomItem, Unit, World};

/// The place's name in the town plan.
pub const SHOP: &str = "Stowaway Storage";
/// Who minds it.
pub const KEEPER: &str = "Locker Lou";

/// How long a month is, in the town's own days and in seconds.
pub const MONTH_DAYS: i64 = 30;
pub const MONTH_SECS: i64 = MONTH_DAYS * bank::DAY_SECS;
/// The most months anybody can be paid up for, this one included.
pub const MOST_MONTHS: i64 = 12;
/// How long before the rent's due they're told, if it looks as though they won't have it.
const WARN_SECS: i64 = 3 * bank::DAY_SECS;
/// How long it's left for whoever keeps the renter's coins to pay it, before the locker's cleared
/// anyway. (There's nobody to ask if the renter's gone for good.)
const LATE_SECS: i64 = 900;
/// Longer than this between one look at the clock and the next, and the world was shut.
const SHUT_SECS: i64 = 300;
const LOOK_SECS: i64 = 30;

/// How many lockers there are, and the one that's never been for rent.
pub const LOCKERS: u8 = 60;
pub const NOT_THAT_ONE: u8 = 12;

pub struct Size {
    pub name: &'static str,
    /// How many different things it holds.
    pub holds: usize,
    /// What it costs a month, in coins.
    pub rent: i64,
    pub note: &'static str,
}

pub const SIZES: [Size; 3] = [
    Size { name: "Small", holds: 8, rent: 15, note: "A cubby with a door on it. Good for the odds and ends." },
    Size { name: "Medium", holds: 20, rent: 35, note: "A walk-in closet's worth, with a shelf round the back." },
    Size { name: "Large", holds: 50, rent: 80, note: "Room for everything you own and a chair to sit and look at it." },
];

/// A locker somebody has.
#[derive(Debug, Clone, PartialEq)]
pub struct Locker {
    /// The number on the door, from 1.
    pub no: u8,
    /// Whose it is ([`auction::tag`]).
    pub who: String,
    /// Which of [`SIZES`].
    pub size: u8,
    /// When what's been paid runs out, in Unix seconds.
    pub until: i64,
    /// Whether they've been told it's running out.
    pub told: bool,
    pub things: Vec<CustomItem>,
}

impl Locker {
    pub fn size(&self) -> &'static Size {
        &SIZES[self.size as usize % SIZES.len()]
    }

    /// How many months are paid for, this one included.
    pub fn months_paid(&self, now: i64) -> i64 {
        ((self.until - now + MONTH_SECS - 1) / MONTH_SECS).max(0)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub lockers: Vec<Locker>,
    /// What there is to tell people, and whom.
    pub notes: Vec<(String, String)>,
    /// When the clock was last looked at.
    pub seen: i64,
}

/// Which size some words mean: its name, or how many it holds.
pub fn size_in(text: &str) -> Option<usize> {
    let line = format!(" {} ", bar::plain(text));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    if has(&["small", "smallest", "little", "cheap", "cheapest", "tiny"]) {
        Some(0)
    } else if has(&["medium", "middle", "mid", "normal"]) {
        Some(1)
    } else if has(&["large", "largest", "big", "biggest", "huge", "best"]) {
        Some(2)
    } else {
        None
    }
}

/// "30 town days", "1 town day", "5 town hours".
pub fn town_time(secs: i64) -> String {
    let hours = (secs.max(0) + bank::HOUR_SECS - 1) / bank::HOUR_SECS;
    let some = |n: i64, what: &str| format!("{n} town {what}{}", if n == 1 { "" } else { "s" });
    if hours >= 24 { some((hours + 12) / 24, "day") } else { some(hours, "hour") }
}

// ── Lou ─────────────────────────────────────────────────────────────────────────────────────

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (30, 11, 20);
/// The floor between the key wall and the counter, in tiles: Lou's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (30.7, 7.0, 49.3, 10.92);
pub(super) const AT_COUNTER: f32 = 10.9;
/// Where people stand to do business.
const IN_FRONT: f32 = 13.7;
/// The board on the counter with the prices, in pixels of the room's picture: left, top, width and height.
pub const RENTS_BOARD: (isize, isize, isize, isize) = (690, 146, 60, 38);
/// The middle of the counter, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 13.0 / ROOM.1);
/// The rows of lockers: the left end, the top and how long each is, in tiles. They're three tall.
pub const ROWS: [(isize, isize, isize); 10] = [
    (2, 4, 20), (2, 13, 20), (2, 22, 20), (2, 31, 20), (2, 40, 20),
    (58, 4, 20), (58, 13, 20), (58, 22, 20), (58, 31, 20), (58, 40, 20),
];

/// Whether this room position is on the board (give or take a fingertip).
pub fn on_rents_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    let (x, y, w, h) = (RENTS_BOARD.0 as f32, RENTS_BOARD.1 as f32, RENTS_BOARD.2 as f32, RENTS_BOARD.3 as f32);
    px >= x - 5.0 && px <= x + w + 5.0 && py >= y - 5.0 && py <= y + h + 5.0
}

/// Or on the door of a locker.
pub fn on_a_locker(room_x: f32, room_y: f32) -> bool {
    let (tx, ty) = (room_x * ROOM.0, room_y * ROOM.1);
    ROWS.iter().any(|&(x, y, w)| tx >= x as f32 && tx <= (x + w) as f32 && ty >= y as f32 - 0.5 && ty <= y as f32 + 3.2)
}

pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Lou, in the storage place.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

/// Whether a room position is behind the counter.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Lou behind the counter if that isn't where Lou is, or is heading.
pub fn mind_the_lockers(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (40.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the lockers";
    }
}

/// The nearest place along the counter where nothing standing on it hides Lou.
fn in_view(x: f32) -> f32 {
    x.clamp(31.0, 42.6)
}

const SERVING: &str = "Finding the right key";

/// One tick of Lou at work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_lockers(u);
    if !bar::done_there(u, rng, u.home_activity == SERVING) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Minding the lockers", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=2 => (anywhere, BEHIND.1 + 0.2 + rng.next_f32() * 0.4, "Putting the keys in order"),
            3 => (32.0, AT_COUNTER, "Counting the rent"),
            4 => (47.0, AT_COUNTER, "Watching the security cameras"),
            5 => (anywhere, 8.6 + rng.next_f32(), "Trying to guess what's in number 12"),
            _ => (in_view(anywhere), AT_COUNTER, "Minding the lockers"),
        }
    });
}

fn lou_says(world: &mut World, to: &str, lines: &[&str]) {
    if let Some(li) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let l = &mut world.units[li];
        (l.home_target_x, l.home_target_y, l.home_activity) = (39.0 / ROOM.0, AT_COUNTER / ROOM.1, SERVING);
        let line = bar::picked(world, lines).to_string();
        let _ = world.push_chat_message(li, Some(to), &line);
    }
}

// ── What people do there ────────────────────────────────────────────────────────────────────

/// Goes to the storage place if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let taken: Vec<f32> = world.units.iter().filter(|u| u.id != unit_id && in_shop(world, u)).map(|u| u.home_target_x * ROOM.0).collect();
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && u.seat.is_none()) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [38.5, 41.5, 36.0, 44.0, 33.5, 46.5].into_iter().find(|x| !taken.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(38.5);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "At the storage counter";
        }
    }
    Ok(text)
}

/// Out of the storage place, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now)
}

/// Somebody's locker, if they have one.
pub fn locker_of<'a>(world: &'a World, who: &str) -> Option<&'a Locker> {
    world.storage.lockers.iter().find(|l| !who.is_empty() && l.who == who)
}

fn at(world: &World, who: &str) -> Option<usize> {
    world.storage.lockers.iter().position(|l| !who.is_empty() && l.who == who)
}

/// Checks they can do business here at all: their place in the list of units, and their name.
fn customer(world: &World, unit_id: u32, now: i64) -> Result<(usize, String), String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's nowhere to rent a locker in this world.".to_string());
    }
    Ok((ui, world.units[ui].name.clone()))
}

fn none_yet(name: &str) -> String {
    format!("{name} doesn't have a locker. Lou at {SHOP} rents them out by the month, from {} coins.", SIZES[0].rent)
}

/// Rents a locker of this size out of their `gold`, with the first month paid now.
pub fn rent(world: &mut World, unit_id: u32, who: &str, size: usize, gold: i64, now: i64) -> Result<Deal, String> {
    let (_, name) = customer(world, unit_id, now)?;
    if at(world, who).is_some() {
        return resize(world, unit_id, who, size, gold, now);
    }
    let s = SIZES.get(size).ok_or_else(|| "The lockers come in small, medium and large.".to_string())?;
    let no = (1..=LOCKERS).find(|n| *n != NOT_THAT_ONE && !world.storage.lockers.iter().any(|l| l.no == *n)).ok_or_else(|| "Every locker's taken just now.".to_string())?;
    if gold < s.rent {
        return Err(format!("A {} locker is {} a month, and {name} has {}.", s.name.to_lowercase(), auction::sum(s.rent, false), auction::sum(gold, false)));
    }
    go(world, unit_id, now)?;
    if world.storage.lockers.is_empty() {
        world.storage.seen = now;
    }
    world.storage.lockers.push(Locker { no, who: who.to_string(), size: size as u8, until: now + MONTH_SECS, told: false, things: Vec::new() });
    lou_says(world, &name, &["Here's your key. There's only the one, so don't put it in the locker.", "All yours. I don't ask what's in it, and I'd like to keep it that way.", "Rent's by the month. Miss it, and Abe gets the lot. Nothing personal."]);
    Ok(Deal {
        coins: s.rent,
        gems: 0,
        text: format!(
            "{name} rented locker {no}: {}, with room for {} different things. It's {} a month, taken out of {name}'s coins, or the bank, every {MONTH_DAYS} town days. If the rent can't be paid, what's in it goes up for auction.",
            s.name,
            s.holds,
            auction::sum(s.rent, false)
        ),
    })
}

/// Moves them into a locker of another size: a bigger one costs the difference for the months they've
/// paid, and a smaller one is less from the next month on.
pub fn resize(world: &mut World, unit_id: u32, who: &str, size: usize, gold: i64, now: i64) -> Result<Deal, String> {
    let (_, name) = customer(world, unit_id, now)?;
    let i = at(world, who).ok_or_else(|| none_yet(&name))?;
    let s = SIZES.get(size).ok_or_else(|| "The lockers come in small, medium and large.".to_string())?;
    let l = &world.storage.lockers[i];
    if l.size as usize == size {
        return Err(format!("{name} has a {} locker already: number {}.", s.name.to_lowercase(), l.no));
    }
    if l.things.len() > s.holds {
        return Err(format!("There are {} different things in locker {}, and a {} one only holds {}.", l.things.len(), l.no, s.name.to_lowercase(), s.holds));
    }
    let more = (s.rent - l.size().rent).max(0) * l.months_paid(now).max(1);
    if gold < more {
        return Err(format!("Moving to a {} locker costs {} for what's paid already, and {name} has {}.", s.name.to_lowercase(), auction::sum(more, false), auction::sum(gold, false)));
    }
    go(world, unit_id, now)?;
    let l = &mut world.storage.lockers[i];
    (l.size, l.told) = (size as u8, false);
    let no = l.no;
    lou_says(world, &name, &["I'll swap the door over. Same number, different amount of regret.", "Moved it all across for you. I didn't look. I looked a little."]);
    let paid = if more > 0 { format!(" It cost {} for the difference.", auction::sum(more, false)) } else { String::new() };
    Ok(Deal { coins: more, gems: 0, text: format!("{name}'s locker {no} is a {} one now, with room for {} different things, at {} a month.{paid}", s.name.to_lowercase(), s.holds, auction::sum(s.rent, false)) })
}

/// Pays for more months ahead.
pub fn pay_ahead(world: &mut World, unit_id: u32, who: &str, months: i64, gold: i64, now: i64) -> Result<Deal, String> {
    let (_, name) = customer(world, unit_id, now)?;
    let i = at(world, who).ok_or_else(|| none_yet(&name))?;
    let l = &world.storage.lockers[i];
    let room = MOST_MONTHS - l.months_paid(now);
    if months < 1 {
        return Err("Say how many months to pay for.".to_string());
    }
    if months > room {
        return Err(format!("Lou only takes {MOST_MONTHS} months ahead at most, and locker {} is paid for another {}.", l.no, town_time(l.until - now)));
    }
    let cost = l.size().rent * months;
    if gold < cost {
        return Err(format!("{} on locker {} is {}, and {name} has {}.", if months == 1 { "A month".to_string() } else { format!("{months} months") }, l.no, auction::sum(cost, false), auction::sum(gold, false)));
    }
    go(world, unit_id, now)?;
    let l = &mut world.storage.lockers[i];
    l.until = l.until.max(now) + months * MONTH_SECS;
    l.told = false;
    let (no, left) = (l.no, l.until - now);
    lou_says(world, &name, &["Paid ahead! I'll put a gold star on your door.", "Lovely. That's one less person for Abe."]);
    Ok(Deal { coins: cost, gems: 0, text: format!("{name} paid {} ahead on locker {no}. It's paid for another {} now.", auction::sum(cost, false), town_time(left)) })
}

/// Gives the locker up, once it's empty. (There's nothing back for what's left of the month.)
pub fn give_up(world: &mut World, unit_id: u32, who: &str, now: i64) -> Result<Deal, String> {
    let (_, name) = customer(world, unit_id, now)?;
    let i = at(world, who).ok_or_else(|| none_yet(&name))?;
    let l = &world.storage.lockers[i];
    if !l.things.is_empty() {
        let n = l.things.len();
        return Err(format!("There {} still {n} thing{} in locker {}. Take everything out first.", if n == 1 { "is" } else { "are" }, if n == 1 { "" } else { "s" }, l.no));
    }
    go(world, unit_id, now)?;
    let no = world.storage.lockers.remove(i).no;
    lou_says(world, &name, &["Sorry to see you go. The locker isn't.", "Key back, thank you. I'll give it a sweep."]);
    Ok(Deal { text: format!("{name} gave up locker {no}. There's no more rent to pay."), ..Default::default() })
}

/// Puts something they're carrying in their locker: `qty` of it, or 0 for all. ("Everything" is all but
/// what they're holding and wearing.)
pub fn store(world: &mut World, unit_id: u32, who: &str, text: &str, qty: u16, now: i64) -> Result<Deal, String> {
    let (ui, name) = customer(world, unit_id, now)?;
    let i = at(world, who).ok_or_else(|| none_yet(&name))?;
    if text.trim().is_empty() {
        return Err("Say what to put in the locker.".to_string());
    }
    let what = at_home::to_put(&world.units[ui], text, qty)?;
    go(world, unit_id, now)?;
    let (no, slots) = (world.storage.lockers[i].no, world.storage.lockers[i].size().holds);
    let mut things = std::mem::take(&mut world.storage.lockers[i].things);
    let (done, stuck) = at_home::put_away(world, ui, &mut things, slots, what, qty);
    let n = things.len();
    world.storage.lockers[i].things = things;
    let full = format!("Locker {no} is full: it holds {slots} different things. Lou has bigger ones.");
    if done.is_empty() {
        return Err(full);
    }
    to_the_lockers(world, ui, no, "Putting something in a locker");
    let more = if stuck { full } else { format!("{n} of its {slots} places {} taken.", if n == 1 { "is" } else { "are" }) };
    Ok(Deal { text: format!("{name} put {} in locker {no}. {more}", at_home::listed(&done)), ..Default::default() })
}

/// Takes something out of their locker: `qty` of it, or 0 for all there is.
pub fn take(world: &mut World, unit_id: u32, who: &str, text: &str, qty: u16, now: i64) -> Result<Deal, String> {
    let (ui, name) = customer(world, unit_id, now)?;
    let i = at(world, who).ok_or_else(|| none_yet(&name))?;
    if text.trim().is_empty() {
        return Err("Say what to take out of the locker.".to_string());
    }
    let no = world.storage.lockers[i].no;
    let what = at_home::to_get(&world.storage.lockers[i].things, &format!("in locker {no}"), text, qty)?;
    go(world, unit_id, now)?;
    let mut things = std::mem::take(&mut world.storage.lockers[i].things);
    let (done, stuck) = at_home::get_out(world, ui, &mut things, what, qty);
    world.storage.lockers[i].things = things;
    if done.is_empty() {
        return Err(format!("{name} has no room in the inventory for that."));
    }
    to_the_lockers(world, ui, no, "Getting something out of a locker");
    let more = if stuck { " There's no room in the inventory for the rest." } else { "" };
    Ok(Deal { text: format!("{name} took {} out of locker {no}.{more}", at_home::listed(&done)), ..Default::default() })
}

/// Where they stand to be at this locker, as a room position. There are six to a row.
pub fn locker_spot(no: u8) -> (f32, f32) {
    let i = (no.max(1) as usize - 1) % (ROWS.len() * 6);
    let (x, y, w) = ROWS[i / 6];
    ((x as f32 + (i % 6) as f32 * w as f32 / 6.0 + w as f32 / 12.0) / ROOM.0, (y as f32 + 4.2) / ROOM.1)
}

fn to_the_lockers(world: &mut World, ui: usize, no: u8, doing: &'static str) {
    super::seats::get_down(world, ui);
    let u = &mut world.units[ui];
    (u.home_target_x, u.home_target_y) = locker_spot(no);
    u.home_activity = doing;
}

// ── The rent ────────────────────────────────────────────────────────────────────────────────

/// Keeps the calendar: anybody who's about to run out is told, and a locker nobody's paid for in
/// all this time is cleared.
pub fn step(world: &mut World, now: i64) {
    let s = &mut world.storage;
    if s.lockers.is_empty() {
        return;
    }
    let gap = now - s.seen;
    if (0..LOOK_SECS).contains(&gap) {
        return;
    }
    if s.seen > 0 && !(0..=SHUT_SECS).contains(&gap) {
        // (It was shut, or somebody's put the clock back.)
        s.lockers.iter_mut().for_each(|l| l.until += gap);
    }
    s.seen = now;
    let mut words = Vec::new();
    for l in s.lockers.iter_mut().filter(|l| !l.told && l.until > now && l.until - now <= WARN_SECS) {
        l.told = true;
        words.push((l.who.clone(), format!("The next month's rent on locker {} is {}, due in {}. It comes out of your coins, or your savings at the bank. If it isn't there, {}.", l.no, auction::sum(l.size().rent, false), town_time(l.until - now), if l.things.is_empty() { "the locker goes back" } else { "what's in it goes up for auction" })));
    }
    s.notes.extend(words);
    while let Some(i) = world.storage.lockers.iter().position(|l| l.until + LATE_SECS <= now) {
        clear(world, i, now, "couldn't be paid");
    }
}

/// Whose rent has come due. It's for whoever keeps their coins to pay it, or not ([`settle`]).
pub fn due(world: &World, now: i64) -> Vec<String> {
    world.storage.lockers.iter().filter(|l| l.until <= now).map(|l| l.who.clone()).collect()
}

/// Whether there's rent to be paid for this person, or anything to tell them.
pub fn owes(world: &World, who: &str, now: i64) -> bool {
    locker_of(world, who).is_some_and(|l| l.until <= now) || world.storage.notes.iter().any(|n| n.0 == who)
}

/// Takes the rent that's due from somebody out of their `gold`, and what that won't cover out of their
/// savings; or, if they haven't got it, clears their locker. And hands over what there is to tell them.
/// (What left their pocket, and the notes.)
pub fn settle(world: &mut World, who: &str, gold: i64, account: &mut bank::Account, now: i64) -> (i64, Vec<String>) {
    let mut paid = 0;
    while let Some(i) = at(world, who).filter(|&i| world.storage.lockers[i].until <= now) {
        let (no, rent) = (world.storage.lockers[i].no, world.storage.lockers[i].size().rent);
        let pocket = (gold - paid).clamp(0, rent);
        if !account.pay_bill(rent - pocket, "Locker rent", now) {
            clear(world, i, now, "came due and there weren't the coins for it");
            break;
        }
        paid += pocket;
        let l = &mut world.storage.lockers[i];
        // (From when it's paid: nobody's charged for the time it took to find them.)
        (l.until, l.told) = (now + MONTH_SECS, false);
        let from = match (pocket, rent - pocket) {
            (_, 0) => "",
            (0, _) => " out of the bank",
            _ => ", some of it out of the bank",
        };
        world.storage.notes.push((who.to_string(), format!("The month's rent on locker {no} is paid: {}{from}. That's good for another {MONTH_DAYS} town days.", auction::sum(rent, false))));
    }
    let (theirs, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut world.storage.notes).into_iter().partition(|n| n.0 == who);
    world.storage.notes = rest;
    (paid, theirs.into_iter().map(|n| n.1).collect())
}

/// Takes a locker back, and has Abe sell what was in it.
fn clear(world: &mut World, i: usize, now: i64, why: &str) {
    let l = world.storage.lockers.remove(i);
    let n = l.things.len();
    let text = match n {
        0 => format!("The rent on locker {} {why}, so Lou's taken it back. There was nothing in it.", l.no),
        _ => format!(
            "The rent on locker {} {why}, so Lou's taken it back, and the {} in it {} up at the Auction House. You can bid on {} like anybody else. What's left of the price, after Abe's 15% and the {} you owed, comes to you.",
            l.no,
            if n == 1 { "thing".to_string() } else { format!("{n} things") },
            if n == 1 { "is" } else { "are" },
            if n == 1 { "it" } else { "them" },
            auction::sum(l.size().rent, false)
        ),
    };
    world.storage.notes.push((l.who.clone(), text));
    let extra = world.storage.notes.len().saturating_sub(200);
    world.storage.notes.drain(..extra);
    let owes = l.size().rent;
    auction::clear_a_locker(world, &l.who, l.things, owes, now);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Race;

    const NOW: i64 = 1_900_000_000;
    const ME: &str = "me";

    fn thing(name: &str, qty: u16) -> CustomItem {
        auction::blank(name, "tool", "A thing", "2x2|#ffffff|11|11".to_string(), "tool", qty)
    }

    /// A town with somebody in it who's at the counter, with a few things on them.
    fn at_the_counter() -> (World, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = shop_at(&world).unwrap();
        let id = world.spawn_unit(Race::Human, x as f32 + 0.5, y as f32 + 3.5, crate::world::Traits(0)).unwrap();
        let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
        (u.name, u.who, u.own_mind) = ("Rowan".to_string(), ME.to_string(), true);
        u.inside_home = Some((x, y));
        (u.home_room_x, u.home_room_y) = (0.5, 0.7);
        u.custom_items = vec![thing("Trail Knife", 1), thing("Orchard Apple", 5), thing("Odd Sock", 1)];
        u.custom_items.iter_mut().zip(1..).for_each(|(it, n)| it.id = n);
        (world, id)
    }

    fn carrying(world: &World, id: u32) -> Vec<(String, u16)> {
        world.units.iter().find(|u| u.id == id).unwrap().custom_items.iter().map(|i| (i.name.clone(), i.qty)).collect()
    }

    #[test]
    fn a_locker_is_rented_filled_and_given_up() {
        let (mut w, id) = at_the_counter();
        assert!(store(&mut w, id, ME, "apples", 0, NOW).unwrap_err().contains("doesn't have a locker"));
        assert!(rent(&mut w, id, ME, 0, 14, NOW).is_err());
        assert_eq!(rent(&mut w, id, ME, 0, 100, NOW).unwrap().coins, 15);
        assert_eq!((w.storage.lockers[0].no, w.storage.lockers[0].until), (1, NOW + MONTH_SECS));
        store(&mut w, id, ME, "apples", 2, NOW).unwrap();
        store(&mut w, id, ME, "everything", 0, NOW).unwrap();
        assert!(carrying(&w, id).is_empty(), "{:?}", carrying(&w, id));
        assert_eq!(w.storage.lockers[0].things.iter().map(|t| t.qty).sum::<u16>(), 7);
        assert!(give_up(&mut w, id, ME, NOW).is_err());
        take(&mut w, id, ME, "apple", 3, NOW).unwrap();
        assert_eq!(carrying(&w, id), [("Orchard Apple".to_string(), 3)]);
        take(&mut w, id, ME, "everything", 0, NOW).unwrap();
        assert_eq!(carrying(&w, id).iter().map(|t| t.1).sum::<u16>(), 7);
        assert_eq!(give_up(&mut w, id, ME, NOW).unwrap().coins, 0);
        assert!(w.storage.lockers.is_empty());
    }

    #[test]
    fn nobody_gets_into_anybody_elses() {
        let (mut w, id) = at_the_counter();
        rent(&mut w, id, ME, 0, 100, NOW).unwrap();
        store(&mut w, id, ME, "knife", 1, NOW).unwrap();
        assert!(take(&mut w, id, "them", "knife", 1, NOW).is_err());
        assert!(take(&mut w, id, "", "knife", 1, NOW).is_err());
        rent(&mut w, id, "them", 1, 100, NOW).unwrap();
        assert!(take(&mut w, id, "them", "knife", 1, NOW).is_err());
        assert_eq!(w.storage.lockers.iter().map(|l| l.no).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn it_holds_what_it_says_and_no_more() {
        let (mut w, id) = at_the_counter();
        rent(&mut w, id, ME, 0, 100, NOW).unwrap();
        w.storage.lockers[0].things = (0..8).map(|n| thing(&format!("Thing {n}"), 1)).collect();
        assert!(store(&mut w, id, ME, "knife", 1, NOW).unwrap_err().contains("full"));
        assert_eq!(carrying(&w, id).len(), 3);
        // Two months paid, so the difference is for two months.
        assert_eq!(pay_ahead(&mut w, id, ME, 1, 100, NOW).unwrap().coins, 15);
        assert_eq!(resize(&mut w, id, ME, 1, 100, NOW).unwrap().coins, 40);
        store(&mut w, id, ME, "knife", 1, NOW).unwrap();
        assert!(resize(&mut w, id, ME, 0, 100, NOW).is_err());
        assert!(pay_ahead(&mut w, id, ME, 11, 10_000, NOW).is_err());
        assert_eq!(pay_ahead(&mut w, id, ME, 10, 10_000, NOW).unwrap().coins, 350);
    }

    #[test]
    fn everyone_can_have_one_but_nobody_gets_number_twelve() {
        let (mut w, id) = at_the_counter();
        for n in 1..LOCKERS {
            rent(&mut w, id, &format!("p{n}"), 0, 100, NOW).unwrap();
        }
        assert!(w.storage.lockers.iter().all(|l| l.no != NOT_THAT_ONE));
        assert!(rent(&mut w, id, "late", 0, 100, NOW).unwrap_err().contains("taken"));
        let plane = w.interior_plane(shop_at(&w).unwrap().0, shop_at(&w).unwrap().1).unwrap();
        for no in 1..=LOCKERS {
            let (x, y) = locker_spot(no);
            assert!(plane.is_ground_norm(x, y), "{no}");
        }
    }

    /// Runs the clock on, a look every half a minute.
    fn run(w: &mut World, from: i64, to: i64) {
        (from..=to).step_by(30).for_each(|t| {
            step(w, t);
        });
    }

    #[test]
    fn the_rent_comes_out_of_the_pocket_and_then_the_bank() {
        let (mut w, id) = at_the_counter();
        rent(&mut w, id, ME, 1, 100, NOW).unwrap();
        store(&mut w, id, ME, "knife", 1, NOW).unwrap();
        let mut acct = bank::Account::default();
        let end = NOW + MONTH_SECS;
        run(&mut w, NOW, end - 1);
        // Told beforehand, and once.
        let (paid, notes) = settle(&mut w, ME, 1000, &mut acct, end - 1);
        assert_eq!((paid, notes.len()), (0, 1), "{notes:?}");
        assert!(notes[0].contains("due in 3 town days") && notes[0].contains("35 coins"), "{notes:?}");
        assert!(due(&w, end - 1).is_empty());
        assert_eq!(due(&w, end), [ME]);
        let (paid, notes) = settle(&mut w, ME, 1000, &mut acct, end);
        assert_eq!((paid, notes.len()), (35, 1), "{notes:?}");
        assert_eq!(w.storage.lockers[0].until, end + MONTH_SECS);
        assert!(!owes(&w, ME, end));
        // Ten in the pocket and the rest at the bank.
        acct = bank::Account { open: true, savings: 30 * bank::COIN, paid_at: end + MONTH_SECS, ..Default::default() };
        let (paid, notes) = settle(&mut w, ME, 10, &mut acct, end + MONTH_SECS);
        assert_eq!((paid, acct.savings), (10, 5 * bank::COIN));
        assert!(notes[0].contains("some of it out of the bank"), "{notes:?}");
        assert_eq!(w.storage.lockers[0].things.len(), 1);
    }

    #[test]
    fn if_it_cant_be_paid_its_all_auctioned() {
        let (mut w, id) = at_the_counter();
        w.auction.restock_at = i64::MAX;
        rent(&mut w, id, ME, 0, 100, NOW).unwrap();
        store(&mut w, id, ME, "everything", 0, NOW).unwrap();
        let end = NOW + MONTH_SECS;
        // Fourteen coins between them isn't fifteen, and nothing's taken towards it.
        let mut acct = bank::Account { open: true, savings: 4 * bank::COIN, paid_at: end, ..Default::default() };
        let (paid, notes) = settle(&mut w, ME, 10, &mut acct, end);
        assert_eq!((paid, acct.savings), (0, 4 * bank::COIN));
        assert!(notes[0].contains("3 things") && notes[0].contains("Auction House"), "{notes:?}");
        assert!(w.storage.lockers.is_empty() && due(&w, end).is_empty());
        let lots = &w.auction.lots;
        assert_eq!(lots.len(), 3);
        assert!(lots.iter().all(|l| l.seller_name == SHOP && l.seller.is_empty() && !l.gems && l.bids == 0));
        assert_eq!(lots.iter().map(|l| l.locker.as_ref().unwrap().owes).sum::<i64>(), 15);

        // Saved and opened again, it's all as it was.
        let again = World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap();
        assert_eq!((&again.auction, &again.storage), (&w.auction, &w.storage));

        // One's sold; the others go for less and less, and then come back to whoever had them.
        w.auction.lots.iter_mut().for_each(|l| l.plan.clear());
        let sock = w.auction.lots.iter_mut().find(|l| l.item.name == "Odd Sock").unwrap();
        (sock.top, sock.bids, sock.bidder, sock.bidder_name) = (100, 1, "them".to_string(), "Ann".to_string());
        let first = w.auction.lots.iter().find(|l| l.item.name == "Trail Knife").unwrap().start;
        for go in 1..=i64::from(auction::LOCKER_GOES) {
            auction::step(&mut w, end + go * auction::LOCKER_SECS);
            w.auction.lots.iter_mut().for_each(|l| l.plan.clear());
            if let Some(l) = w.auction.lots.iter().find(|l| l.item.name == "Trail Knife") {
                assert!(l.start <= first && l.bids == 0);
            }
        }
        assert!(w.auction.lots.is_empty());
        let mine: Vec<_> = w.auction.dues.iter().filter(|d| d.who == ME).collect();
        // (15 of the 100 to Abe, and the sock's five coins of the rent.)
        assert_eq!(mine.iter().map(|d| d.coins).sum::<i64>(), 80);
        assert_eq!(mine.iter().filter(|d| d.item.is_some()).count(), 2);
        assert_eq!(w.auction.dues.iter().filter(|d| d.who == "them" && d.item.is_some()).count(), 1);
    }

    #[test]
    fn months_only_go_by_while_the_worlds_open() {
        let (mut w, id) = at_the_counter();
        rent(&mut w, id, ME, 0, 100, NOW).unwrap();
        run(&mut w, NOW, NOW + 600);
        // Shut for a year.
        let back = NOW + 600 + 365 * 86_400;
        step(&mut w, back);
        assert_eq!(w.storage.lockers[0].until - back, MONTH_SECS - 600);
        assert!(due(&w, back).is_empty());
        // And if there's nobody to pay it, it isn't left for ever.
        store(&mut w, id, ME, "knife", 1, back).unwrap();
        let end = w.storage.lockers[0].until;
        run(&mut w, back, end + LATE_SECS + 30);
        assert!(w.storage.lockers.is_empty());
        assert_eq!(w.auction.lots.iter().filter(|l| l.locker.is_some()).count(), 1);
        assert!(owes(&w, ME, end));
    }

    #[test]
    fn a_town_from_before_there_was_one_gets_it() {
        let mut old = World::generate_for_world_id("norcal-town", 7);
        old.custom_structures.retain(|s| s.name != SHOP);
        super::super::add_storage(&mut old);
        assert_eq!(shop_at(&old), Some((165, 55)));
        let new = World::generate_for_world_id("norcal-town", 7);
        let differs: Vec<_> = (0..new.tiles.len()).filter(|&i| old.tiles[i] != new.tiles[i]).map(|i| (i % 240, i / 240, old.tiles[i], new.tiles[i])).collect();
        assert!(differs.len() < 12, "{differs:?}");
    }

    #[test]
    fn places_saved_with_tall_doors_get_new_ones() {
        for id in ["norcal-town", "norcal-town__frost-hollow", "norcal-town__granite-falls", "norcal-town__walnut-grove", "norcal-town__river-bend", "norcal-town__deer-creek", "norcal-town__north-ridge"] {
            let new = World::generate_for_world_id(id, 7);
            let mut old = World::generate_for_world_id(id, 7);
            // (Nothing that's drawn the same comes out any different, and nothing's missed.)
            super::super::hang_new_doors(&mut old);
            assert!(old.custom_structures == new.custom_structures, "{id}");
            old.custom_structures.iter_mut().for_each(|c| (c.art, c.anim_frames) = ("old".into(), Vec::new()));
            super::super::hang_new_doors(&mut old);
            assert!(old.custom_structures.iter().any(|c| c.art != "old"), "{id}");
            assert!(old.custom_structures.iter().zip(&new.custom_structures).all(|(o, n)| o.art == "old" || (&o.art, &o.anim_frames) == (&n.art, &n.anim_frames)), "{id}");
        }
    }
}
