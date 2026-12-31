//! Pioneer Bank: Banker Bill stands behind the counter, in front of the great vault, and looks
//! after people's coins. An account there earns interest every town hour, and those who ask can
//! borrow: a little at first, and more once they've paid back on time.
//!
//! An [`Account`] is kept with its owner's coins (the caller's business, as at the bar and the gun
//! shop), and brought up to date whenever it's looked at ([`Account::settle`]), so nothing has to
//! run while nobody's banking.

use super::bar::{self, Order, ROOM};
use crate::daytime;
use crate::world::{Unit, World};

/// The bank's name in the town plan.
pub const BANK: &str = "Pioneer Bank";
/// Who runs it.
pub const KEEPER: &str = "Banker Bill";

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (23, 9, 32);
/// The brass posts along it, in tiles from the left.
pub const POSTS: [f32; 6] = [23.5, 29.5, 35.5, 44.5, 50.5, 54.5];
/// The floor between the vault and the counter, in tiles: Bill's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (24.2, 5.6, 53.9, 8.92);
pub(super) const AT_COUNTER: f32 = 8.9;
const AT_VAULT: f32 = 5.7;
/// Anything in the bank nearer the back wall than this (as a room position) is behind the counter.
pub const COUNTER_BACK: f32 = 9.1 / ROOM.1;
/// Where customers stand.
const IN_FRONT: f32 = 11.6;
/// The middle of the counter, as a room position: where to look to see the bank.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 10.5 / ROOM.1);
/// The accounts board standing on the counter, in pixels of the room's picture: left, top, width
/// and height.
pub const ACCOUNTS_BOARD: (isize, isize, isize, isize) = (616, 118, 48, 33);

/// Whether this room position is on the accounts board (give or take a fingertip).
pub fn on_accounts_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * 1280.0, room_y * 800.0);
    let (x, y, w, h) = ACCOUNTS_BOARD;
    px >= x as f32 - 5.0 && px <= (x + w) as f32 + 5.0 && py >= y as f32 - 5.0 && py <= (y + h) as f32 + 5.0
}

/// Whether it's on the great vault door, behind the counter.
pub fn on_vault(room_x: f32, room_y: f32) -> bool {
    ((room_x * 1280.0 - 640.0).powi(2) + (room_y * 800.0 - 42.0).powi(2)).sqrt() < 40.0
}

// ── Accounts ────────────────────────────────────────────────────────────────────────────────

/// Money in an account is counted in ten-thousandths of a coin, so interest on a few coins adds up.
pub const COIN: i64 = 10_000;
/// What savings earn and loans cost, in percent a town day.
pub const SAVINGS_PCT: i64 = 3;
pub const LOAN_PCT: i64 = 5;
/// Interest is paid on savings up to this many coins...
pub const EARNS_UP_TO: i64 = 500;
/// ...and for no longer than this, in town hours, between one visit and the next.
pub const EARNS_FOR_HOURS: i64 = 7 * 24;
/// Real seconds in a town hour and a town day.
pub const HOUR_SECS: i64 = 60 * daytime::MS_PER_MINUTE / 1000;
pub const DAY_SECS: i64 = 24 * HOUR_SECS;
/// How long a loan's for, and the most town hours' interest that's ever charged on one.
pub const LOAN_DAYS: i64 = 7;
const CHARGED_HOURS: i64 = 10 * 24;
/// What anybody can borrow, and how it grows with each loan paid back on time.
pub const FIRST_LOAN: i64 = 50;
pub const MOST_LENT: i64 = 250;
/// Lines kept in the passbook.
const BOOK: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// When, in unix seconds.
    pub at: i64,
    pub what: String,
    /// How it changed the savings, or what's owed for a line about the loan.
    pub change: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub open: bool,
    pub savings: i64,
    /// When interest was last paid.
    pub paid_at: i64,
    /// What's owed, interest and all; what was lent; and when the interest was last added.
    pub owed: i64,
    pub lent: i64,
    pub charged_at: i64,
    pub charged_hours: i64,
    pub due: i64,
    /// Loans paid back on time since the last one that wasn't.
    pub trusted: i64,
    pub late: bool,
    pub book: Vec<Entry>,
}

impl Account {
    fn note(&mut self, at: i64, what: &str, change: i64) {
        match self.book.last_mut() {
            Some(last) if what == INTEREST && last.what == INTEREST => {
                last.at = at;
                last.change += change;
            }
            _ => self.book.push(Entry { at, what: what.to_string(), change }),
        }
        if self.book.len() > BOOK {
            self.book.remove(0);
        }
    }

    /// Brings it up to date: interest paid and charged, and a loan that's overdue taken out of
    /// the savings as far as they'll go.
    pub fn settle(&mut self, now: i64) {
        let hours = (now - self.paid_at) / HOUR_SECS;
        if self.open && hours > 0 {
            let earned = self.savings.min(EARNS_UP_TO * COIN) * SAVINGS_PCT * hours.min(EARNS_FOR_HOURS) / 2400;
            self.paid_at += hours * HOUR_SECS;
            if earned > 0 {
                self.savings += earned;
                self.note(now, INTEREST, earned);
            }
        }
        if self.owed == 0 {
            return;
        }
        let hours = (now - self.charged_at) / HOUR_SECS;
        if hours > 0 {
            let charged = hours.min(CHARGED_HOURS - self.charged_hours).max(0);
            self.owed += self.lent.min(self.owed) * LOAN_PCT * charged / 2400;
            self.charged_hours += charged;
            self.charged_at += hours * HOUR_SECS;
        }
        if now >= self.due {
            self.late = true;
            let taken = self.owed.min(self.savings);
            if taken > 0 {
                self.savings -= taken;
                self.owed -= taken;
                self.note(now, "Overdue loan, taken from savings", -taken);
                self.paid_off();
            }
        }
    }

    /// Clears a loan that's been paid back.
    fn paid_off(&mut self) {
        if self.owed == 0 {
            self.trusted = if self.late { 0 } else { self.trusted + 1 };
            (self.lent, self.late, self.due) = (0, false, 0);
        }
    }

    /// The same, as it'll be once it's brought up to date.
    pub fn settled(&self, now: i64) -> Account {
        let mut a = self.clone();
        a.settle(now);
        a
    }

    /// Pays a bill of this many coins out of the savings (brought up to date), if they'll cover it.
    pub fn pay_bill(&mut self, coins: i64, what: &str, now: i64) -> bool {
        self.settle(now);
        if coins <= 0 || !self.open || self.savings < coins * COIN {
            return coins <= 0;
        }
        self.savings -= coins * COIN;
        self.note(now, what, -coins * COIN);
        true
    }

    /// The most they can borrow at once.
    pub fn limit(&self) -> i64 {
        (FIRST_LOAN * (1 + self.trusted)).min(MOST_LENT)
    }

    fn start(&mut self, now: i64) -> bool {
        if self.open {
            return false;
        }
        (self.open, self.paid_at) = (true, now);
        self.note(now, "Account opened", 0);
        true
    }
}

const INTEREST: &str = "Interest";

/// "12 coins", "1 coin" or "12.35 coins".
pub fn coins(money: i64) -> String {
    if money < 0 {
        return format!("-{}", coins(-money));
    }
    let pennies = money / (COIN / 100);
    match (pennies / 100, pennies % 100) {
        (1, 0) => "1 coin".to_string(),
        (n, 0) => format!("{} coins", n),
        (n, p) => format!("{}.{:02} coins", n, p),
    }
}

/// How long until a loan's due: "5 town days", "9 town hours", or "now".
pub fn due_in(due: i64, now: i64) -> String {
    let hours = (due - now + HOUR_SECS - 1).max(0) / HOUR_SECS;
    match hours {
        0 => "now".to_string(),
        1 => "in 1 town hour".to_string(),
        2..=47 => format!("in {} town hours", hours),
        _ => format!("in {} town days", hours / 24),
    }
}

// ── Bill ────────────────────────────────────────────────────────────────────────────────────

pub fn bank_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, BANK)
}

pub fn in_bank(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == bank_at(world)
}

/// Whether this is Bill, in his own bank.
pub fn keeps_bank(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_bank(world, u)
}

fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Bill behind the counter if he's anywhere else, and heading nowhere else.
pub fn mind_the_bank(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (36.9 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the bank";
    }
}

/// The nearest place along the counter where nothing standing on it (scales, posts, board, lamp) hides him.
fn in_view(x: f32) -> f32 {
    const HIDDEN: [(f32, f32); 6] = [(25.1, 28.0), (28.8, 30.2), (34.8, 36.2), (37.7, 42.3), (43.8, 45.2), (49.8, 53.0)];
    let near = |(lo, hi): (f32, f32)| if x - lo < hi - x { lo } else { hi };
    HIDDEN.into_iter().find(|&(lo, hi)| x > lo && x < hi).map_or(x, near).clamp(BEHIND.0, BEHIND.2)
}

/// How far along the counter (in tiles) each customer standing at it is.
pub fn at_the_counter(world: &World) -> Vec<f32> {
    world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.name != KEEPER && in_bank(world, u))
        .map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1))
        .filter(|&(x, y)| y < IN_FRONT + 3.0 && x > BEHIND.0 && x < BEHIND.2)
        .map(|(x, _)| x)
        .collect()
}

const SERVE: &str = "Serving a customer at the bank";

/// Where Bill goes next, and what for, in tiles.
fn next_job(rng: &mut crate::rng::Rng, guests: &[f32]) -> (f32, f32, &'static str) {
    let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
    if !guests.is_empty() && rng.chance(0.5) {
        let x = guests[rng.range_usize(guests.len())];
        return (in_view(x + rng.next_f32() - 0.5), AT_COUNTER, "Explaining compound interest");
    }
    match rng.range_usize(10) {
        0..=2 => (38.4 + rng.next_f32() * 3.2, AT_VAULT, "Checking the vault's locked, again"),
        3 => (in_view(26.6), AT_COUNTER, "Weighing gold on the bank's scales"),
        4 => (33.6, AT_COUNTER, "Balancing the bank's books"),
        5 => (in_view(46.6), AT_COUNTER, "Stacking coins at the bank"),
        6 => (if rng.chance(0.5) { 25.0 } else { 53.4 }, AT_VAULT + 0.3, "Filing at the bank"),
        7 => (in_view(anywhere), 7.0 + rng.next_f32(), "Walking the length of the bank's counter"),
        _ => (in_view(anywhere), AT_COUNTER, "Minding the bank"),
    }
}

/// One tick of Bill about his work.
pub(crate) fn step_keeper(u: &mut Unit, rng: &mut crate::rng::Rng, guests: &[f32]) {
    mind_the_bank(u);
    if bar::done_there(u, rng, u.home_activity == SERVE) {
        bar::next_errand(u, rng, BEHIND, "Minding the bank", |rng| next_job(rng, guests));
    }
}

// ── What customers do ───────────────────────────────────────────────────────────────────────

/// Goes to the bank if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, BANK, now)?;
    let places = at_the_counter(world);
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [36.9, 43.0, 33.0, 47.0, 27.5, 49.0, 25.0]
                .into_iter()
                .find(|x| !places.iter().any(|p| (p - x).abs() < 1.6))
                .unwrap_or(36.9);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "At the bank's counter";
        }
    }
    Ok(text)
}

/// Out of the bank, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, BANK, now)
}

/// Bill comes over, and says something fitting (never how much: he's a banker).
fn serve(world: &mut World, unit_id: u32, lines: &[&str]) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return };
    let (x, to) = (in_view(world.units[ui].home_target_x * ROOM.0) / ROOM.0, world.units[ui].name.clone());
    let Some(bi) = world.units.iter().position(|u| keeps_bank(world, u)) else { return };
    let b = &mut world.units[bi];
    (b.home_target_x, b.home_target_y, b.home_activity) = (x, AT_COUNTER / ROOM.1, SERVE);
    let line = bar::picked(world, lines).to_string();
    let _ = world.push_chat_message(bi, Some(&to), &line);
}

/// Checks they can bank here at all, before anything's changed.
fn customer(world: &World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if bank_at(world).is_none() {
        return Err("There's no bank in this world.".to_string());
    }
    Ok(world.units[ui].name.clone())
}

/// Opens an account, which is free.
pub fn open(world: &mut World, unit_id: u32, account: &mut Account, now: i64) -> Result<Order, String> {
    let name = customer(world, unit_id, now)?;
    if account.open {
        return Err(format!("{} already has an account at the bank.", name));
    }
    go(world, unit_id, now)?;
    account.start(now);
    serve(world, unit_id, &["Welcome to Pioneer Bank. Sign here, here, and here.", "A new account! I'll get the good pen.", "Trusted since 1889. You won't regret it. Much."]);
    Ok(Order { cost: 0, text: format!("{} opened an account at Pioneer Bank. Savings earn {}% a town day.", name, SAVINGS_PCT) })
}

/// Puts coins from their pocket (they have `gold`) in the bank; all of them if `amount` is `None`.
/// Opens an account if they haven't one.
pub fn deposit(world: &mut World, unit_id: u32, account: &mut Account, amount: Option<i64>, gold: i64, now: i64) -> Result<Order, String> {
    let name = customer(world, unit_id, now)?;
    let n = amount.unwrap_or(gold);
    if gold <= 0 {
        return Err(format!("{} has no coins to put in.", name));
    }
    if n <= 0 {
        return Err("Say how many coins to put in.".to_string());
    }
    if n > gold {
        return Err(format!("{} only has {}.", name, coins(gold * COIN)));
    }
    go(world, unit_id, now)?;
    let new = account.start(now);
    account.settle(now);
    account.savings += n * COIN;
    account.note(now, "Paid in", n * COIN);
    // (There may be an overdue loan waiting for it.)
    let owed = account.owed;
    account.settle(now);
    serve(world, unit_id, &["Into the vault it goes. I'll check the lock.", "Very wise. Compound interest is a beautiful thing.", "I'll write that down twice."]);
    let mut text = format!("{} {}put {} in the bank. Savings: {}.", name, if new { "opened an account and " } else { "" }, coins(n * COIN), coins(account.savings));
    if account.owed < owed {
        text += &format!(" Bill took {} of it for the overdue loan.", coins(owed - account.owed));
    }
    Ok(Order { cost: n, text })
}

/// Takes coins out of their savings; every whole one if `amount` is `None`.
pub fn withdraw(world: &mut World, unit_id: u32, account: &mut Account, amount: Option<i64>, now: i64) -> Result<Order, String> {
    let name = customer(world, unit_id, now)?;
    if !account.open {
        return Err(format!("{} doesn't have an account at the bank yet.", name));
    }
    let has = account.settled(now).savings / COIN;
    let n = amount.unwrap_or(has);
    if has <= 0 {
        return Err(format!("{} has no whole coins in the bank to take out.", name));
    }
    if n <= 0 {
        return Err("Say how many coins to take out.".to_string());
    }
    if n > has {
        return Err(format!("{} only has {} in the bank.", name, coins(account.settled(now).savings)));
    }
    go(world, unit_id, now)?;
    account.settle(now);
    account.savings -= n * COIN;
    account.note(now, "Taken out", -n * COIN);
    serve(world, unit_id, &["Counted twice. Do count it again outside.", "Leaving us? The coins, I mean.", "There you are. The vault feels lighter already."]);
    Ok(Order { cost: -n, text: format!("{} took {} out of the bank. Savings: {}.", name, coins(n * COIN), coins(account.savings)) })
}

/// Lends them coins, one loan at a time.
pub fn borrow(world: &mut World, unit_id: u32, account: &mut Account, amount: Option<i64>, now: i64) -> Result<Order, String> {
    let name = customer(world, unit_id, now)?;
    let up_to_date = account.settled(now);
    if up_to_date.owed > 0 {
        return Err(format!("{} still owes the bank {}. Pay that back first.", name, coins(up_to_date.owed)));
    }
    let limit = up_to_date.limit();
    let n = match amount {
        Some(n) if n > 0 => n,
        _ => return Err(format!("Say how much to borrow: Bill will lend {} up to {} coins.", name, limit)),
    };
    if n > limit {
        let more = if limit < MOST_LENT { " Paying loans back on time gets you more." } else { "" };
        return Err(format!("Bill won't lend {} more than {} coins.{}", name, limit, more));
    }
    go(world, unit_id, now)?;
    account.start(now);
    account.settle(now);
    // The first day's interest is on it from the start.
    account.lent = n * COIN;
    account.owed = account.lent + account.lent * LOAN_PCT / 100;
    (account.charged_hours, account.charged_at) = (24, now + DAY_SECS);
    (account.due, account.late) = (now + LOAN_DAYS * DAY_SECS, false);
    account.note(now, "Borrowed", account.lent);
    serve(world, unit_id, &["Approved. Don't make me regret the word.", "I read your papers twice. Then once more. Fine.", "Seven days. I'll be counting them. I count everything."]);
    Ok(Order {
        cost: -n,
        text: format!("{} borrowed {} from the bank. {} to pay back, due in {} town days; {}% is added each day.", name, coins(n * COIN), coins(account.owed), LOAN_DAYS, LOAN_PCT),
    })
}

/// Pays back a loan from their pocket (they have `gold`); as much as they can if `amount` is
/// `None`. Change from the last coin goes in their savings.
pub fn repay(world: &mut World, unit_id: u32, account: &mut Account, amount: Option<i64>, gold: i64, now: i64) -> Result<Order, String> {
    let name = customer(world, unit_id, now)?;
    let up_to_date = account.settled(now);
    if up_to_date.owed == 0 {
        // An overdue one may have just come out of the savings.
        *account = up_to_date;
        return Err(format!("{} doesn't owe the bank anything.", name));
    }
    let all = (up_to_date.owed + COIN - 1) / COIN;
    let n = amount.unwrap_or(all.min(gold)).min(all);
    if gold <= 0 {
        return Err(format!("{} has no coins to pay with. Take some out of savings first, if there are any.", name));
    }
    if n <= 0 {
        return Err("Say how many coins to pay back.".to_string());
    }
    if n > gold {
        return Err(format!("{} only has {}, and owes {}.", name, coins(gold * COIN), coins(up_to_date.owed)));
    }
    go(world, unit_id, now)?;
    account.settle(now);
    let paid = (n * COIN).min(account.owed);
    account.owed -= paid;
    account.savings += n * COIN - paid;
    account.note(now, "Paid off the loan", -paid);
    if account.owed > 0 {
        if let Some(e) = account.book.last_mut() {
            e.what = "Paid back".to_string();
        }
        serve(world, unit_id, &["Every bit helps. I've written it down.", "Much obliged. And the rest?", "Noted, to the penny."]);
        return Ok(Order { cost: n, text: format!("{} paid back {}. Still owed: {}, due {}.", name, coins(n * COIN), coins(account.owed), due_in(account.due, now)) });
    }
    let late = account.late;
    account.paid_off();
    serve(world, unit_id, &["Paid in full. I may frame this.", "A pleasure. I mean that. I'm quite moved.", "Settled. I always believed in you. Mostly."]);
    let after = if late { "It was late, though, so he'll start small next time.".to_string() } else { format!("Bill will lend up to {} coins next time.", account.limit()) };
    Ok(Order { cost: n, text: format!("{} paid off the loan with {}. {}", name, coins(n * COIN), after) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let bi = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, bi).unwrap();
        let bill = sched
            .register_character(&mut world, "bill".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![])
            .unwrap()
            .unit_id;
        sched.set_routine("bill", residents::routine(bi)).unwrap();
        residents::move_in(&mut world, bill, bi);
        let guest = sched
            .register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![])
            .unwrap()
            .unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, bill, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn bill_is_always_behind_the_counter() {
        let (mut world, mut sched, bill, guest) = town();
        let (sx, sy) = bank_at(&world).unwrap();
        let plane = world.interior_plane(sx, sy).unwrap();
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "no floor at {},{}", x, y);
            }
        }
        for x in [36.9, 43.0, 33.0, 47.0, 27.5, 49.0, 25.0] {
            assert!(plane.is_ground_norm(x / ROOM.0, IN_FRONT / ROOM.1), "nowhere to stand at {}", x);
        }
        let mut account = Account::default();
        let mut seen = std::collections::HashSet::new();
        let (mut still, mut was) = (0, (0.0, 0.0));
        for minute in (0..1440u16).step_by(4) {
            sched.step(&mut world, NOW + minute as i64, minute);
            if minute == 720 {
                let why = deposit(&mut world, guest, &mut account, Some(20), 50, NOW + 720).unwrap_err();
                assert_eq!(crate::village::travel::wanted_at(&why), Some(BANK), "they've to go there first");
                world.enter_home(guest, sx, sy);
                deposit(&mut world, guest, &mut account, Some(20), 50, NOW + 720).unwrap();
            }
            for t in 0..20 {
                world.tick();
                let u = unit(&world, bill);
                let at = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
                assert!(keeps_bank(&world, u) && behind(u.home_room_x, u.home_room_y), "Bill's at {:?}", at);
                let step = ((at.0 - was.0).powi(2) + (at.1 - was.1).powi(2)).sqrt();
                assert!((minute == 0 && t == 0) || step < 1.0, "he went {} tiles in a tick", step);
                still += (step < 0.001) as usize;
                assert!(step >= 0.001 || at.1 < AT_COUNTER - 1.2 || (in_view(at.0) - at.0).abs() < 0.03, "he can't be seen at {:?}", at);
                was = at;
                seen.insert(at.0 as usize);
            }
        }
        assert!(seen.len() > 15, "he gets about: {:?}", seen);
        assert!((1500..6000).contains(&still), "and stops to do things: {} of 7200", still);
        let u = world.units.iter_mut().find(|u| u.id == bill).unwrap();
        (u.home_room_x, u.home_room_y, u.home_target_x, u.home_target_y) = (0.5, 0.5, 0.5, 0.5);
        sched.step(&mut world, NOW, 180);
        assert!(behind(unit(&world, bill).home_room_x, unit(&world, bill).home_room_y));
    }

    #[test]
    fn savings_grow() {
        let (mut world, _, _, guest) = town();
        let mut a = Account::default();
        assert!(withdraw(&mut world, guest, &mut a, None, NOW).is_err(), "no account");
        assert_eq!(open(&mut world, guest, &mut a, NOW).unwrap().cost, 0);
        assert!(open(&mut world, guest, &mut a, NOW).is_err(), "one's enough");
        assert!(deposit(&mut world, guest, &mut a, Some(101), 100, NOW).is_err());
        assert!(deposit(&mut world, guest, &mut a, Some(0), 100, NOW).is_err());
        assert!(deposit(&mut world, guest, &mut a, Some(-5), 100, NOW).is_err());
        assert!(deposit(&mut world, guest, &mut a, None, 0, NOW).is_err());
        assert_eq!(deposit(&mut world, guest, &mut a, None, 100, NOW).unwrap().cost, 100);
        assert_eq!(a.savings, 100 * COIN);
        // Three coins a town day, a bit every hour
        assert_eq!(a.settled(NOW + HOUR_SECS - 1).savings, 100 * COIN);
        assert_eq!(a.settled(NOW + HOUR_SECS).savings, 100 * COIN + 1250);
        assert_eq!(coins(a.settled(NOW + DAY_SECS).savings), "103 coins");
        // However often it's looked at
        let mut b = a.clone();
        for h in 1..=24 {
            b.settle(NOW + h * HOUR_SECS + 7);
        }
        assert!((b.savings - a.settled(NOW + DAY_SECS).savings).abs() < COIN / 10, "{}", coins(b.savings));
        assert_eq!(b.book.len(), 3, "the interest is one line: {:?}", b.book);
        // Not for ever, and not on a fortune
        assert_eq!(coins(a.settled(NOW + 1000 * DAY_SECS).savings), "121 coins");
        let rich = Account { savings: 100_000 * COIN, ..a.clone() };
        assert_eq!(rich.settled(NOW + DAY_SECS).savings, 100_015 * COIN);
        let later = NOW + DAY_SECS;
        assert!(withdraw(&mut world, guest, &mut a, Some(104), later).is_err());
        assert_eq!(a.savings, 100 * COIN, "nothing's changed by being refused");
        assert_eq!(withdraw(&mut world, guest, &mut a, Some(3), later).unwrap().cost, -3);
        assert_eq!(withdraw(&mut world, guest, &mut a, None, later).unwrap().cost, -100);
        assert_eq!(a.savings, 0);
        assert!(withdraw(&mut world, guest, &mut a, None, later).is_err());
    }

    #[test]
    fn loans_are_paid_back_or_taken_out_of_savings() {
        let (mut world, _, _, guest) = town();
        let mut a = Account::default();
        assert!(borrow(&mut world, guest, &mut a, None, NOW).unwrap_err().contains("up to 50 coins"));
        assert!(borrow(&mut world, guest, &mut a, Some(51), NOW).is_err());
        assert!(!a.open);
        assert_eq!(borrow(&mut world, guest, &mut a, Some(40), NOW).unwrap().cost, -40);
        assert_eq!((a.open, a.owed), (true, 42 * COIN));
        assert!(borrow(&mut world, guest, &mut a, Some(5), NOW).is_err(), "one at a time");
        assert_eq!(a.settled(NOW + DAY_SECS).owed, 42 * COIN, "the first day's is in it already");
        assert_eq!(a.settled(NOW + 3 * DAY_SECS).owed, 46 * COIN);
        assert_eq!(repay(&mut world, guest, &mut a, Some(10), 30, NOW).unwrap().cost, 10);
        assert_eq!(a.owed, 32 * COIN);
        assert!(repay(&mut world, guest, &mut a, Some(31), 30, NOW).is_err());
        assert_eq!(repay(&mut world, guest, &mut a, None, 90, NOW + 100).unwrap().cost, 32);
        assert_eq!((a.owed, a.limit()), (0, 100));
        assert!(repay(&mut world, guest, &mut a, None, 90, NOW + 100).is_err());

        // One that isn't paid: it comes out of the savings, then out of whatever's put in
        borrow(&mut world, guest, &mut a, Some(100), NOW).unwrap();
        deposit(&mut world, guest, &mut a, Some(30), 100, NOW).unwrap();
        let late = a.settled(NOW + 30 * DAY_SECS);
        assert_eq!(late.savings, 0);
        assert!(late.late && late.owed < 150 * COIN, "never more than half as much again: {}", coins(late.owed));
        let mut a = late;
        let then = NOW + 30 * DAY_SECS;
        let got = deposit(&mut world, guest, &mut a, Some(20), 200, then).unwrap();
        assert!(got.text.contains("for the overdue loan") && a.savings == 0, "{}", got.text);
        let got = repay(&mut world, guest, &mut a, None, 180, then).unwrap();
        assert!(got.text.contains("late") && a.limit() == FIRST_LOAN, "{}", got.text);
        // A part of a coin over goes in the savings
        assert!(a.owed == 0 && a.savings < COIN);
        assert!(a.book.len() <= BOOK);
    }
}
