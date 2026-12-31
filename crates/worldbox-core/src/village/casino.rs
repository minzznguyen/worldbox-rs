//! Gambling at Lucky Bend: slots, roulette, blackjack, craps, the prize wheel and three card poker,
//! for coins or gems, in the town's three casinos ([`HOUSES`]). Everything's dealt, spun and rolled
//! fairly, by the rules the real games go by, and as in the real ones every bet pays a little less
//! than its chances are worth: however well somebody plays, the house comes out ahead in the end.
//! (The tests at the bottom work each one out exactly.)
//!
//! What's between a player and the tables, a hand they're in the middle of above all, is a [`Table`],
//! kept with their coins (the caller's business, as a bank account is).

use super::bar::{self, ROOM};
use crate::rng::Rng;
use crate::world::{Unit, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    Slots,
    Roulette,
    Blackjack,
    Craps,
    Wheel,
    Poker,
}

impl Game {
    pub const ALL: [Game; 6] = [Game::Slots, Game::Roulette, Game::Blackjack, Game::Craps, Game::Wheel, Game::Poker];

    pub fn key(self) -> &'static str {
        match self {
            Game::Slots => "slots",
            Game::Roulette => "roulette",
            Game::Blackjack => "blackjack",
            Game::Craps => "craps",
            Game::Wheel => "wheel",
            Game::Poker => "poker",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Game::Slots => "Slots",
            Game::Roulette => "Roulette",
            Game::Blackjack => "Blackjack",
            Game::Craps => "Craps",
            Game::Wheel => "Prize wheel",
            Game::Poker => "Three card poker",
        }
    }

    pub fn from_key(key: &str) -> Option<Game> {
        Game::ALL.into_iter().find(|g| g.key() == key)
    }

    /// What the house keeps of each coin bet, on average, in percent. (Where there's more than one
    /// bet, or a choice to make, the least it ever is: the best bet, played perfectly.)
    pub fn house_edge(self) -> f64 {
        match self {
            Game::Slots => 9.07,
            Game::Roulette => 5.26,
            Game::Blackjack => 2.66,
            Game::Craps => 1.36,
            Game::Wheel => 11.1,
            Game::Poker => 3.37,
        }
    }

    fn doing(self) -> &'static str {
        match self {
            Game::Slots => "Playing the slots",
            Game::Roulette => "Watching the roulette wheel",
            Game::Blackjack => "Playing blackjack",
            Game::Craps => "Rolling the dice",
            Game::Wheel => "Watching the prize wheel go round",
            Game::Poker => "Playing three card poker",
        }
    }
}

// ── The casinos ─────────────────────────────────────────────────────────────────────────────

/// A casino: what's played in it and where to stand to play it, in tiles of the room. (Any bet's taken
/// that they have the coins or gems for.)
pub struct House {
    pub name: &'static str,
    pub games: &'static [(Game, (f32, f32))],
}

pub const HOUSES: [House; 3] = [
    House {
        name: "Golden Bear Casino",
        games: &[
            (Game::Slots, (9.5, 38.5)),
            (Game::Roulette, (10.5, 10.5)),
            (Game::Blackjack, (7.5, 19.5)),
            (Game::Craps, (50.5, 10.5)),
            (Game::Wheel, (75.5, 45.5)),
        ],
    },
    House { name: "High Roller Poker Club", games: &[(Game::Poker, (59.5, 13.5))] },
    House {
        name: "Lucky Otter Riverboat",
        games: &[(Game::Slots, (11.5, 40.5)), (Game::Roulette, (15.5, 33.5)), (Game::Blackjack, (10.5, 47.5))],
    },
];

/// The cashier's cage in the Golden Bear, where gems are sold for coins (and never the other way round).
pub const CAGE: (f32, f32) = (63.5, 33.5);
/// What one's sold for.
pub const GEM_FETCHES: i64 = 9;
/// The most anybody can hold: as many as the page can count exactly, and few enough that the
/// biggest win there is can still be reckoned up.
const MOST_HELD: i64 = 9_007_199_254_740_991;

/// The tables, in tiles of each room: left, top, width and height (the machines are asked after
/// where they're drawn).
const TABLES: [(usize, Game, [isize; 4]); 16] = [
    (0, Game::Roulette, [6, 6, 8, 3]),
    (0, Game::Roulette, [22, 6, 8, 3]),
    (0, Game::Blackjack, [5, 16, 5, 3]),
    (0, Game::Blackjack, [18, 16, 5, 3]),
    (0, Game::Blackjack, [31, 16, 5, 3]),
    (0, Game::Craps, [46, 6, 9, 4]),
    (0, Game::Craps, [65, 6, 9, 4]),
    (0, Game::Wheel, [73, 40, 5, 5]),
    (1, Game::Poker, [6, 6, 8, 5]),
    (1, Game::Poker, [24, 6, 8, 5]),
    (1, Game::Poker, [6, 15, 8, 5]),
    (1, Game::Poker, [24, 15, 8, 5]),
    (1, Game::Poker, [55, 8, 8, 5]),
    (2, Game::Roulette, [11, 30, 8, 3]),
    (2, Game::Blackjack, [8, 44, 5, 3]),
    (2, Game::Blackjack, [19, 44, 5, 3]),
];
const CAGE_COUNTER: [isize; 4] = [52, 30, 24, 3];

/// What there is to use at a room position in a casino: a game, or the cage (`None` inside).
pub fn game_at(house: &str, room_x: f32, room_y: f32) -> Option<Option<Game>> {
    let hi = HOUSES.iter().position(|h| h.name == house)?;
    let (x, y) = ((room_x * ROOM.0).floor() as isize, (room_y * ROOM.1).floor() as isize);
    let on = |[l, t, w, h]: [isize; 4]| x >= l && x < l + w && y >= t && y < t + h;
    if let Some(t) = TABLES.iter().find(|t| t.0 == hi && on(t.2)) {
        return Some(Some(t.1));
    }
    if hi == 0 && on(CAGE_COUNTER) {
        return Some(None);
    }
    crate::village_interiors::casino_slots(house).into_iter().any(|(sx, sy)| on([sx, sy - 1, 2, 3])).then_some(Some(Game::Slots))
}

/// The casino somebody's in.
pub fn casino_of(world: &World, u: &Unit) -> Option<&'static House> {
    u.inside_home?;
    HOUSES.iter().find(|h| bar::place_of(world, h.name) == u.inside_home)
}

/// Where to look to see what they're playing, if they're in a casino: where they're off to.
pub fn in_view(world: &World, u: &Unit) -> Option<(f32, f32)> {
    casino_of(world, u).map(|_| (u.home_target_x, u.home_target_y))
}

/// The casino for a game: the one they're in if it's played there, or the first that has it.
pub fn house_for(world: &World, u: &Unit, game: Game) -> &'static House {
    let has = |h: &House| h.games.iter().any(|g| g.0 == game);
    casino_of(world, u).filter(|h| has(h)).unwrap_or_else(|| first_house(game))
}

/// Goes into a casino, if they aren't in it already.
pub fn go(world: &mut World, unit_id: u32, house: &'static House, now: i64) -> Result<String, String> {
    bar::go_to(world, unit_id, house.name, now)
}

/// Into the casino and up to a table (or whatever's at `spot`).
fn go_up_to(world: &mut World, unit_id: u32, house: &'static House, spot: (f32, f32), doing: &'static str, now: i64) -> Result<(), String> {
    go(world, unit_id, house, now)?;
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        (u.home_target_x, u.home_target_y, u.home_activity) = (spot.0 / ROOM.0, spot.1 / ROOM.1, doing);
    }
    Ok(())
}

// ── Cards ───────────────────────────────────────────────────────────────────────────────────

/// A card: 0 to 51, thirteen of each suit from the two up to the ace.
pub type Card = u8;

pub fn rank(c: Card) -> usize {
    c as usize % 13
}

/// "10♥", "A♠".
pub fn card_name(c: Card) -> String {
    const RANKS: [&str; 13] = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"];
    format!("{}{}", RANKS[rank(c)], ["♠", "♥", "♦", "♣"][(c / 13) as usize % 4])
}

fn hand_name(cards: &[Card]) -> String {
    cards.iter().map(|&c| card_name(c)).collect::<Vec<_>>().join(" ")
}

/// What a blackjack hand comes to, and whether an ace in it is counting as eleven.
pub fn total(cards: &[Card]) -> (u32, bool) {
    let mut sum = 0;
    let mut aces = false;
    for &c in cards {
        sum += match rank(c) {
            12 => {
                aces = true;
                1
            }
            r => (r as u32 + 2).min(10),
        };
    }
    if aces && sum + 10 <= 21 { (sum + 10, true) } else { (sum, false) }
}

fn is_blackjack(cards: &[Card]) -> bool {
    cards.len() == 2 && total(cards).0 == 21
}

/// The dealer draws to 16, and to a 17 with an ace counting as eleven in it.
fn dealer_draws(cards: &[Card]) -> bool {
    let (t, soft) = total(cards);
    t < 17 || (t == 17 && soft)
}

/// How good a hand of three cards is: more is better. The class goes by thousands of 13s.
const CLASS: u32 = 13 * 13 * 13;
pub fn three_card_score(cards: [Card; 3]) -> u32 {
    let mut r = cards.map(|c| rank(c) as u32);
    r.sort_unstable_by(|a, b| b.cmp(a));
    let flush = cards.iter().all(|c| c / 13 == cards[0] / 13);
    let low = r == [12, 1, 0]; // A 2 3
    let straight = low || (r[0] == r[1] + 1 && r[1] == r[2] + 1);
    let high = if low { [1, 0, 0] } else { r };
    let (class, k) = if straight {
        (if flush { 5 } else { 3 }, high)
    } else if r[0] == r[2] {
        (4, r)
    } else if flush {
        (2, r)
    } else if r[0] == r[1] {
        (1, [r[0], r[1], r[2]])
    } else if r[1] == r[2] {
        (1, [r[1], r[2], r[0]])
    } else {
        (0, r)
    };
    class * CLASS + k[0] * 169 + k[1] * 13 + k[2]
}

/// The dealer needs a queen or better to play.
fn dealer_plays(score: u32) -> bool {
    score >= 10 * 169
}

fn three_card_class(cards: [Card; 3]) -> &'static str {
    ["nothing much", "a pair", "a flush", "a straight", "three of a kind", "a straight flush"][(three_card_score(cards) / CLASS) as usize]
}

/// What's paid on the ante for a hand that's played, whatever the dealer has.
fn ante_bonus(cards: [Card; 3]) -> i64 {
    [0, 0, 0, 1, 4, 5][(three_card_score(cards) / CLASS) as usize]
}

/// What comes back from an ante of one and a play of one (a tie gives both back).
fn poker_pays(yours: [Card; 3], dealers: [Card; 3]) -> i64 {
    let (y, d) = (three_card_score(yours), three_card_score(dealers));
    ante_bonus(yours) + if !dealer_plays(d) { 3 } else if y > d { 4 } else if y == d { 2 } else { 0 }
}

// ── The rest of the games ───────────────────────────────────────────────────────────────────

/// What's on a reel: a name, how many of its 32 stops it has, and what three in a row pay.
pub const REEL: [(&str, usize, i64); 7] =
    [("bear", 1, 1000), ("seven", 2, 150), ("bell", 4, 40), ("clover", 6, 25), ("plum", 8, 10), ("cherry", 5, 20), ("blank", 6, 0)];
const STOPS: usize = 32;
const CHERRY: usize = 5;
/// What one cherry on the first reel pays, and one on each of the first two.
pub const CHERRIES: (i64, i64) = (2, 5);

fn spin_reel(rng: &mut Rng) -> usize {
    let mut at = rng.range_usize(STOPS);
    REEL.iter()
        .position(|s| {
            let here = at < s.1;
            at = at.saturating_sub(s.1);
            here
        })
        .unwrap_or(REEL.len() - 1)
}

/// What a coin in the slot gives back.
pub fn slots_pay(reels: [usize; 3]) -> i64 {
    if reels[0] == reels[1] && reels[1] == reels[2] {
        return REEL[reels[0]].2;
    }
    match reels {
        [CHERRY, CHERRY, _] => CHERRIES.1,
        [CHERRY, _, _] => CHERRIES.0,
        _ => 0,
    }
}

/// The double nought is pocket 37.
const POCKETS: usize = 38;
const RED: [usize; 18] = [1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36];

pub fn pocket_name(n: usize) -> String {
    match n {
        37 => "00".to_string(),
        0 => "0".to_string(),
        n => format!("{} {}", n, if RED.contains(&n) { "red" } else { "black" }),
    }
}

/// What a coin on this gives back if the ball lands there, counting the coin; `None` if it isn't a
/// bet.
pub fn roulette_pays(on: &str, pocket: usize) -> Option<i64> {
    let n = (1..=36).contains(&pocket).then_some(pocket);
    let is = |f: &dyn Fn(usize) -> bool, pays: i64| Some(if n.is_some_and(f) { pays } else { 0 });
    match on {
        "red" => is(&|n| RED.contains(&n), 2),
        "black" => is(&|n| !RED.contains(&n), 2),
        "odd" => is(&|n| n % 2 == 1, 2),
        "even" => is(&|n| n % 2 == 0, 2),
        "low" => is(&|n| n <= 18, 2),
        "high" => is(&|n| n > 18, 2),
        "first dozen" => is(&|n| n <= 12, 3),
        "second dozen" => is(&|n| (13..=24).contains(&n), 3),
        "third dozen" => is(&|n| n > 24, 3),
        "00" => Some(if pocket == 37 { 36 } else { 0 }),
        _ if on.len() <= 2 && on.chars().all(|c| c.is_ascii_digit()) => match on.parse::<usize>() {
            Ok(want) if want <= 36 => Some(if pocket == want { 36 } else { 0 }),
            _ => None,
        },
        _ => None,
    }
}

pub const CRAPS_BETS: [&str; 4] = ["pass", "don't pass", "field", "any seven"];

/// What a coin on this gives back once these throws have been made, counting the coin; `None` if
/// there's more throwing to do yet.
fn craps_pays(on: &str, sums: &[usize]) -> Option<i64> {
    let first = *sums.first()?;
    match on {
        "field" => return Some(match first { 2 | 12 => 3, 3 | 4 | 9 | 10 | 11 => 2, _ => 0 }),
        "any seven" => return Some(if first == 7 { 5 } else { 0 }),
        _ => {}
    }
    let shooter = match first {
        7 | 11 => true,
        2 | 3 | 12 => false,
        point => sums[1..].iter().find(|&&s| s == point || s == 7).map(|&s| s == point)?,
    };
    Some(match on {
        "pass" => shooter as i64 * 2,
        // (A twelve first throw is nobody's: that's where the house has them.)
        _ if first == 12 => 1,
        _ => !shooter as i64 * 2,
    })
}

/// The prize wheel: what can be bet on, how many of its 54 places it has, and what it pays to one.
pub const WHEEL: [(&str, usize, i64); 7] = [("1", 24, 1), ("2", 15, 2), ("5", 7, 5), ("10", 4, 10), ("20", 2, 20), ("bear", 1, 40), ("star", 1, 40)];
const PLACES: usize = 54;

fn spin_wheel(rng: &mut Rng) -> usize {
    let mut at = rng.range_usize(PLACES);
    WHEEL
        .iter()
        .position(|w| {
            let here = at < w.1;
            at = at.saturating_sub(w.1);
            here
        })
        .unwrap_or(0)
}

// ── Playing ─────────────────────────────────────────────────────────────────────────────────

/// A hand that's been dealt and is waiting on its player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hand {
    pub game: Game,
    pub gems: bool,
    pub bet: i64,
    pub yours: Vec<Card>,
    /// What's face up of the dealer's. (The rest is dealt when it's turned over, so there's nothing
    /// here to peek at.)
    pub dealers: Vec<Card>,
}

/// How something played came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub game: Game,
    pub on: String,
    pub gems: bool,
    /// All that was bet on it, and all that came back.
    pub bet: i64,
    pub back: i64,
    /// What came up: reels, the pocket, the throws (two dice each), the wheel's place, or their cards.
    pub shown: Vec<u8>,
    /// The dealer's cards.
    pub dealers: Vec<Card>,
    pub text: String,
}

/// Bet and won, all told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    pub bet: i64,
    pub back: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    pub hand: Option<Hand>,
    pub last: Option<Round>,
    pub coins: Tally,
    pub gems: Tally,
    /// How many rounds have been finished.
    pub rounds: i64,
}

impl Table {
    fn finish(&mut self, r: Round) {
        let t = if r.gems { &mut self.gems } else { &mut self.coins };
        t.bet = t.bet.saturating_add(r.bet);
        t.back = t.back.saturating_add(r.back);
        self.rounds += 1;
        self.last = Some(r);
    }
}

/// What's in somebody's pocket.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purse {
    pub coins: i64,
    pub gems: i64,
}

impl Purse {
    fn of(&mut self, gems: bool) -> &mut i64 {
        if gems { &mut self.gems } else { &mut self.coins }
    }
}

/// "1 coin", "12 gems".
pub fn money(n: i64, gems: bool) -> String {
    format!("{} {}{}", n, if gems { "gem" } else { "coin" }, if n == 1 { "" } else { "s" })
}

/// What a bet's called in a sentence.
fn bet_on(game: Game, on: &str) -> String {
    match (game, on) {
        (Game::Wheel, "bear" | "star") => format!("on the {}", on),
        (Game::Craps, "pass" | "don't pass") => format!("on the {} line", on),
        (Game::Craps, "field") => "on the field".to_string(),
        (Game::Roulette, "first dozen" | "second dozen" | "third dozen") => format!("on the {}", on),
        _ => format!("on {}", on),
    }
}

/// Checks a bet can be made at all, before anybody goes anywhere or anything's taken.
#[allow(clippy::too_many_arguments)]
pub fn check(house: &House, name: &str, table: &Table, purse: &Purse, game: Game, on: &str, bet: i64, gems: bool) -> Result<(), String> {
    if let (Some(h), Game::Blackjack | Game::Poker) = (&table.hand, game) {
        return Err(format!("{} is in the middle of a hand of {}. Finish that first.", name, h.game.name().to_lowercase()));
    }
    match game {
        Game::Roulette if roulette_pays(on, 0).is_none() => return Err("Say what to bet on: red, black, odd, even, low, high, a dozen, or a number from 0 to 36 (or 00).".to_string()),
        Game::Craps if !CRAPS_BETS.contains(&on) => return Err("Say what to bet on: pass, don't pass, field or any seven.".to_string()),
        Game::Wheel if !WHEEL.iter().any(|w| w.0 == on) => return Err("Say what to bet on: 1, 2, 5, 10, 20, the bear or the star.".to_string()),
        _ => {}
    }
    check_bet(house, name, &mut purse.clone(), bet, gems)
}

/// The casino somebody'd go to for a game from anywhere else.
pub fn first_house(game: Game) -> &'static House {
    HOUSES.iter().find(|h| h.games.iter().any(|g| g.0 == game)).unwrap_or(&HOUSES[0])
}

/// Checks there's enough for a bet, and that the house takes one that size.
fn check_bet(house: &House, name: &str, purse: &mut Purse, bet: i64, gems: bool) -> Result<(), String> {
    if bet < 1 {
        return Err(format!("The {} takes bets of {} or more.", house.name, money(1, gems)));
    }
    let has = *purse.of(gems);
    if bet > has {
        return Err(format!("{} only has {}.", name, money(has, gems)));
    }
    Ok(())
}

fn won(back: i64, bet: i64, gems: bool) -> String {
    match back {
        0 => "The house keeps it.".to_string(),
        b if b == bet => format!("The {} came back.", money(bet, gems)),
        b if b < bet => format!("Only {} came back.", money(b, gems)),
        b => format!("That's {} back, {} up!", money(b, gems), money(b - bet, gems)),
    }
}

/// Bets on something, taking it out of `purse` and putting in whatever's won. A round of blackjack or
/// poker is only dealt here: [`decide`] sees it through. Returns what happened.
#[allow(clippy::too_many_arguments)]
pub fn play(world: &mut World, unit_id: u32, table: &mut Table, purse: &mut Purse, game: Game, on: &str, bet: i64, gems: bool, rng: &mut Rng, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    let house = house_for(world, &world.units[ui], game);
    check(house, &name, table, purse, game, on, bet, gems)?;
    let spot = house.games.iter().find(|g| g.0 == game).map_or((40.0, 40.0), |g| g.1);
    go_up_to(world, unit_id, house, spot, game.doing(), now)?;
    *purse.of(gems) -= bet;
    let put = |where_: String| format!("{} put {} {}.", name, money(bet, gems), where_);
    let (shown, back, text) = match game {
        Game::Slots => {
            let reels = [spin_reel(rng), spin_reel(rng), spin_reel(rng)];
            let back = slots_pay(reels) * bet;
            let line = reels.map(|r| REEL[r].0).join(", ");
            let cheer = if reels == [0, 0, 0] { " Three Golden Bears! JACKPOT!" } else { "" };
            (reels.map(|r| r as u8).to_vec(), back, format!("{} {}.{} {}", put("in a slot machine".to_string()), upper(&line), cheer, won(back, bet, gems)))
        }
        Game::Roulette => {
            let pocket = rng.range_usize(POCKETS);
            let back = roulette_pays(on, pocket).unwrap_or(0) * bet;
            (vec![pocket as u8], back, format!("{} The ball landed on {}. {}", put(bet_on(game, on)), pocket_name(pocket), won(back, bet, gems)))
        }
        Game::Craps => {
            let (mut dice, mut sums) = (Vec::new(), Vec::new());
            let pays = loop {
                let (a, b) = (rng.range_usize(6) + 1, rng.range_usize(6) + 1);
                dice.extend([a as u8, b as u8]);
                sums.push(a + b);
                if let Some(p) = craps_pays(on, &sums) {
                    break p;
                }
            };
            let back = pays * bet;
            let threw = sums.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
            (dice, back, format!("{} The dice came up {}. {}", put(bet_on(game, on)), threw, won(back, bet, gems)))
        }
        Game::Wheel => {
            let at = spin_wheel(rng);
            let back = if WHEEL[at].0 == on { (WHEEL[at].2 + 1) * bet } else { 0 };
            let came = match WHEEL[at].0 { s @ ("bear" | "star") => format!("the {}", s), s => s.to_string() };
            (vec![at as u8], back, format!("{} The wheel stopped on {}. {}", put(bet_on(game, on)), came, won(back, bet, gems)))
        }
        Game::Blackjack => {
            let card = |rng: &mut Rng| rng.range_usize(52) as Card;
            let yours = vec![card(rng), card(rng)];
            let up = card(rng);
            // With an ace or a ten up, the dealer looks at once for a blackjack.
            let worth = total(&[up]).0;
            let hole = (worth >= 10).then(|| card(rng)).filter(|&h| is_blackjack(&[up, h]));
            let hand = Hand { game, gems, bet, yours, dealers: vec![up] };
            if hole.is_none() && !is_blackjack(&hand.yours) {
                let text = format!("{} was dealt {} ({}), and the dealer shows {}. Hit, stand or double?", name, hand_name(&hand.yours), total(&hand.yours).0, card_name(up));
                table.hand = Some(hand);
                return Ok(text);
            }
            let both = is_blackjack(&hand.yours) && hole.is_some();
            let back = if both { bet } else if hole.is_some() { 0 } else { bet + bet * 6 / 5 };
            let dealers: Vec<Card> = [Some(up), hole].into_iter().flatten().collect();
            let what = if both { "They both had blackjack." } else if hole.is_some() { "The dealer had blackjack." } else { "Blackjack!" };
            let text = format!("{} was dealt {}, against {}. {} {}", name, hand_name(&hand.yours), hand_name(&dealers), what, won(back, bet, gems));
            return Ok(settle(world, ui, table, purse, hand, bet, back, dealers, text));
        }
        Game::Poker => {
            let yours = deal(&[], 3, rng);
            let text = format!("{} put up {} and was dealt {} ({}). Play it for another {}, or fold?", name, money(bet, gems), hand_name(&yours), three_card_class([yours[0], yours[1], yours[2]]), money(bet, gems));
            table.hand = Some(Hand { game, gems, bet, yours, dealers: Vec::new() });
            return Ok(text);
        }
    };
    let hand = Hand { game, gems, bet, yours: shown, dealers: Vec::new() };
    let text = settle(world, ui, table, purse, hand, bet, back, Vec::new(), text);
    if let Some(r) = table.last.as_mut() {
        r.on = on.to_string();
    }
    Ok(text)
}

fn upper(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Cards off the top of a fresh deck without those already out.
fn deal(out: &[Card], n: usize, rng: &mut Rng) -> Vec<Card> {
    let mut left: Vec<Card> = (0..52).filter(|c| !out.contains(c)).collect();
    (0..n).map(|_| left.swap_remove(rng.range_usize(left.len()))).collect()
}

/// Pays what's won, and writes it down.
#[allow(clippy::too_many_arguments)]
fn settle(world: &mut World, ui: usize, table: &mut Table, purse: &mut Purse, hand: Hand, bet: i64, back: i64, dealers: Vec<Card>, text: String) -> String {
    let held = purse.of(hand.gems);
    *held = held.saturating_add(back).min(MOST_HELD);
    if back >= bet * 20 {
        let name = world.units[ui].name.clone();
        world.push_event(format!("* {} won {} at {}!", name, money(back - bet, hand.gems), match hand.game { Game::Wheel => "the prize wheel".to_string(), g => g.name().to_lowercase() }));
    }
    // (A bet on something else in the middle of a hand leaves the hand as it was.)
    if table.hand.as_ref().is_some_and(|h| h.game == hand.game) {
        table.hand = None;
    }
    table.finish(Round { game: hand.game, on: String::new(), gems: hand.gems, bet, back, shown: hand.yours, dealers, text: text.clone() });
    text
}

/// What to do with the hand they've been dealt: "hit", "stand" or "double" at blackjack; "play" (for
/// as much again) or "fold" at poker.
pub fn decide(world: &mut World, unit_id: u32, table: &mut Table, purse: &mut Purse, what: &str, rng: &mut Rng, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    let Some(mut hand) = table.hand.clone() else {
        return Err(format!("{} hasn't been dealt a hand.", name));
    };
    let allowed: &[&str] = if hand.game == Game::Poker { &["play", "fold"] } else { &["hit", "stand", "double"] };
    if !allowed.contains(&what) {
        return Err(format!("That hand of {} is waiting: {}?", hand.game.name().to_lowercase(), allowed.join(" or ")));
    }
    if what == "double" && hand.yours.len() > 2 {
        return Err("It's too late to double: that's only for the first two cards.".to_string());
    }
    let more = matches!(what, "double" | "play");
    if more && *purse.of(hand.gems) < hand.bet {
        return Err(format!("That takes another {}, and {} only has {}.", money(hand.bet, hand.gems), name, money(*purse.of(hand.gems), hand.gems)));
    }
    let house = house_for(world, &world.units[ui], hand.game);
    let spot = house.games.iter().find(|g| g.0 == hand.game).map_or((40.0, 40.0), |g| g.1);
    go_up_to(world, unit_id, house, spot, hand.game.doing(), now)?;
    let mut bet = hand.bet;
    if more {
        *purse.of(hand.gems) -= hand.bet;
        bet *= 2;
    }
    let gems = hand.gems;
    if hand.game == Game::Poker {
        if what == "fold" {
            let text = format!("{} folded {}. {}", name, hand_name(&hand.yours), won(0, bet, gems));
            return Ok(settle(world, ui, table, purse, hand, bet, 0, Vec::new(), text));
        }
        let dealers = deal(&hand.yours, 3, rng);
        let (y, d) = ([hand.yours[0], hand.yours[1], hand.yours[2]], [dealers[0], dealers[1], dealers[2]]);
        let back = poker_pays(y, d) * hand.bet;
        let has = if dealer_plays(three_card_score(d)) { three_card_class(d) } else { "not even a queen" };
        let text = format!("{} played {} ({}) against {} ({}). {}", name, hand_name(&y), three_card_class(y), hand_name(&d), has, won(back, bet, gems));
        return Ok(settle(world, ui, table, purse, hand, bet, back, dealers, text));
    }
    let card = |rng: &mut Rng| rng.range_usize(52) as Card;
    if what != "stand" {
        hand.yours.push(card(rng));
    }
    let (yours, _) = total(&hand.yours);
    if what == "hit" && yours < 21 {
        let text = format!("{} drew {}, making {}. The dealer shows {}. Hit or stand?", name, card_name(*hand.yours.last().unwrap()), yours, card_name(hand.dealers[0]));
        table.hand = Some(hand);
        return Ok(text);
    }
    if yours > 21 {
        let text = format!("{} drew {} and went bust with {}. {}", name, card_name(*hand.yours.last().unwrap()), yours, won(0, bet, gems));
        let dealers = hand.dealers.clone();
        return Ok(settle(world, ui, table, purse, hand, bet, 0, dealers, text));
    }
    let mut dealers = hand.dealers.clone();
    // (They've looked already: the card that's face down isn't one that makes a blackjack.)
    let hole = loop {
        let c = card(rng);
        if !is_blackjack(&[dealers[0], c]) {
            break c;
        }
    };
    dealers.push(hole);
    while dealer_draws(&dealers) {
        dealers.push(card(rng));
    }
    let (theirs, _) = total(&dealers);
    let back = if theirs > 21 || yours > theirs { bet * 2 } else if yours == theirs { bet } else { 0 };
    let had = if theirs > 21 { format!("went bust with {}", theirs) } else { format!("had {}", theirs) };
    let text = format!("{} had {} ({}), and the dealer {} ({}). {}", name, yours, hand_name(&hand.yours), had, hand_name(&dealers), won(back, bet, gems));
    Ok(settle(world, ui, table, purse, hand, bet, back, dealers, text))
}

/// Sells `n` gems at the cage.
pub fn sell_gems(world: &mut World, unit_id: u32, purse: &mut Purse, n: i64, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if n < 1 {
        return Err("Say how many gems.".to_string());
    }
    let coins = n.saturating_mul(GEM_FETCHES);
    if n > purse.gems {
        return Err(format!("{} only has {}.", name, money(purse.gems, true)));
    }
    go_up_to(world, unit_id, &HOUSES[0], CAGE, "At the cashier's window", now)?;
    purse.coins = purse.coins.saturating_add(coins).min(MOST_HELD);
    purse.gems -= n;
    Ok(format!("{} sold {} for {}.", name, money(n, true), money(coins, false)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::{casino_town, Spot};
    use std::collections::HashMap;

    /// The most that can be expected back, on average, from a coin.
    fn near(got: f64, edge: f64, what: &str) {
        assert!(got < 0.0, "{what}: the house must have the best of it, not {got}");
        assert!((-got * 100.0 - edge).abs() < 0.05, "{what}: said to be {edge}%, and it's {}", -got * 100.0);
    }

    #[test]
    fn the_house_has_the_edge_on_slots() {
        assert_eq!(REEL.iter().map(|s| s.1).sum::<usize>(), STOPS);
        let mut back = 0;
        for (a, x) in REEL.iter().enumerate() {
            for (b, y) in REEL.iter().enumerate() {
                for (c, z) in REEL.iter().enumerate() {
                    back += (x.1 * y.1 * z.1) as i64 * slots_pay([a, b, c]);
                }
            }
        }
        near(back as f64 / (STOPS as f64).powi(3) - 1.0, Game::Slots.house_edge(), "slots");
    }

    #[test]
    fn the_house_has_the_edge_on_every_roulette_bet() {
        let mut bets: Vec<String> = (0..=36).map(|n| n.to_string()).collect();
        bets.extend(["00", "red", "black", "odd", "even", "low", "high", "first dozen", "second dozen", "third dozen"].map(String::from));
        for on in bets {
            let back: i64 = (0..POCKETS).map(|p| roulette_pays(&on, p).unwrap()).sum();
            near(back as f64 / POCKETS as f64 - 1.0, Game::Roulette.house_edge(), &on);
        }
        for on in ["37", "purple", "", "007", "-1"] {
            assert!(roulette_pays(on, 0).is_none(), "{on}");
        }
    }

    #[test]
    fn the_house_has_the_edge_on_every_craps_bet() {
        let chance = |s: usize| (6 - s.abs_diff(7)) as f64 / 36.0;
        let mut best = f64::MIN;
        for on in CRAPS_BETS {
            let mut back = 0.0;
            for first in 2..=12 {
                back += chance(first) * match craps_pays(on, &[first]) {
                    Some(p) => p as f64,
                    // It's between the point and a seven now
                    None => {
                        let (p, seven) = (chance(first), chance(7));
                        assert!(craps_pays(on, &[first, 2, 12]).is_none(), "{on}: nothing else ends it");
                        (p * craps_pays(on, &[first, first]).unwrap() as f64 + seven * craps_pays(on, &[first, 7]).unwrap() as f64) / (p + seven)
                    }
                };
            }
            assert!(back < 0.99, "{on} gives back {back}");
            best = best.max(back - 1.0);
        }
        near(best, Game::Craps.house_edge(), "the best craps bet");
    }

    #[test]
    fn the_house_has_the_edge_on_every_place_on_the_wheel() {
        assert_eq!(WHEEL.iter().map(|w| w.1).sum::<usize>(), PLACES);
        let edges: Vec<f64> = WHEEL.iter().map(|w| (w.1 as i64 * (w.2 + 1)) as f64 / PLACES as f64 - 1.0).collect();
        assert!(edges.iter().all(|&e| e < -0.1), "{edges:?}");
        near(edges.iter().copied().fold(f64::MIN, f64::max), Game::Wheel.house_edge(), "the best place on the wheel");
    }

    /// Blackjack played perfectly, worked out by trying everything that can be drawn.
    #[test]
    fn the_house_has_the_edge_on_blackjack_however_its_played() {
        type Ends = [f64; 27];
        // One card of each worth, and how many of the thirteen it stands for
        const WORTHS: [(Card, f64); 10] = [(0, 1.0), (1, 1.0), (2, 1.0), (3, 1.0), (4, 1.0), (5, 1.0), (6, 1.0), (7, 1.0), (8, 4.0), (12, 1.0)];
        fn with(cards: &[Card], c: Card) -> Vec<Card> {
            let mut v = cards.to_vec();
            v.push(c);
            v
        }
        /// How often the dealer ends up on each total.
        fn dealer(cards: &[Card], seen: &mut HashMap<(u32, bool), Ends>) -> Ends {
            let key = total(cards);
            if !dealer_draws(cards) {
                let mut e = [0.0; 27];
                e[key.0 as usize] = 1.0;
                return e;
            }
            if let (Some(e), true) = (seen.get(&key), cards.len() > 1) {
                return *e;
            }
            let (mut e, mut all) = ([0.0; 27], 0.0);
            for (c, n) in WORTHS {
                let next = with(cards, c);
                if is_blackjack(&next) {
                    continue; // looked for already
                }
                all += n;
                for (sum, p) in e.iter_mut().zip(dealer(&next, seen)) {
                    *sum += p * n;
                }
            }
            e.iter_mut().for_each(|p| *p /= all);
            if cards.len() > 1 {
                seen.insert(key, e);
            }
            e
        }
        fn stand(t: u32, ends: &Ends) -> f64 {
            if t > 21 {
                return -1.0;
            }
            ends.iter().enumerate().map(|(d, p)| if d > 21 || (d as u32) < t { *p } else if d as u32 == t { 0.0 } else { -p }).sum()
        }
        fn best(cards: &[Card], ends: &Ends, seen: &mut HashMap<(u32, bool), f64>) -> f64 {
            let key = total(cards);
            if key.0 >= 21 {
                return stand(key.0, ends);
            }
            if let Some(v) = seen.get(&key) {
                return *v;
            }
            let hit = WORTHS.iter().map(|&(c, n)| n / 13.0 * best(&with(cards, c), ends, seen)).sum::<f64>();
            let v = hit.max(stand(key.0, ends));
            seen.insert(key, v);
            v
        }
        let mut dealers = HashMap::new();
        let mut comes_to = 0.0;
        for (up, pu) in WORTHS {
            let ends = dealer(&[up], &mut dealers);
            let natural = WORTHS.iter().filter(|w| is_blackjack(&[up, w.0])).map(|w| w.1 / 13.0).sum::<f64>();
            let mut seen = HashMap::new();
            for (a, pa) in WORTHS {
                for (b, pb) in WORTHS {
                    let p = pu * pa * pb / 2197.0;
                    let two = [a, b];
                    if is_blackjack(&two) {
                        comes_to += p * (1.0 - natural) * 1.2;
                        continue;
                    }
                    let double = 2.0 * WORTHS.iter().map(|&(c, n)| n / 13.0 * stand(total(&with(&two, c)).0, &ends)).sum::<f64>();
                    comes_to += p * ((1.0 - natural) * double.max(best(&two, &ends, &mut seen)) - natural);
                }
            }
        }
        near(comes_to, Game::Blackjack.house_edge(), "blackjack");
    }

    /// Every hand there is at three card poker, against every hand the dealer could have, folding
    /// just the ones that lose less that way.
    #[test]
    fn the_house_has_the_edge_on_poker_however_its_played() {
        let mut hands: Vec<(u64, [Card; 3])> = Vec::new();
        for a in 0..52u8 {
            for b in a + 1..52 {
                for c in b + 1..52 {
                    hands.push((1 << a | 1 << b | 1 << c, [a, b, c]));
                }
            }
        }
        assert_eq!(hands.len(), 22100);
        let scored: Vec<(u64, u32)> = hands.iter().map(|&(m, h)| (m, three_card_score(h))).collect();
        // Hands that are the same but for which suits they're in play the same, so do one of each.
        let mut kinds: HashMap<Vec<(usize, u8)>, (i64, [Card; 3])> = HashMap::new();
        for &(_, h) in &hands {
            let mut cards = h.to_vec();
            cards.sort_unstable_by_key(|&c| (rank(c), h.iter().filter(|&&o| o / 13 == c / 13).count(), c / 13));
            let mut suits: Vec<u8> = Vec::new();
            let key = cards
                .iter()
                .map(|&c| {
                    let s = c / 13;
                    let k = suits.iter().position(|&x| x == s).unwrap_or_else(|| {
                        suits.push(s);
                        suits.len() - 1
                    });
                    (rank(c), k as u8)
                })
                .collect();
            kinds.entry(key).or_insert((0, h)).0 += 1;
        }
        let (mut comes_to, mut folded) = (0i64, 0i64);
        for (n, h) in kinds.values() {
            let mine = 1u64 << h[0] | 1 << h[1] | 1 << h[2];
            let y = three_card_score(*h);
            let mut played = 0i64;
            for &(m, d) in &scored {
                if m & mine == 0 {
                    played += if !dealer_plays(d) { 1 } else if y > d { 2 } else if y == d { 0 } else { -2 };
                }
            }
            played += ante_bonus(*h) * 18424;
            if played < -18424 {
                folded += n;
            }
            comes_to += n * played.max(-18424);
        }
        near(comes_to as f64 / (22100.0 * 18424.0), Game::Poker.house_edge(), "poker");
        assert!((0.32..0.33).contains(&(folded as f64 / 22100.0)), "about a third of hands aren't worth playing");
        assert_eq!(poker_pays([12, 11, 10], [0, 14, 29]), 8, "a straight flush, and the dealer with nothing");
        assert!(three_card_score([12, 13, 27]) < three_card_score([0, 14, 28]) && three_card_class([12, 13, 14]) == "a straight");
    }

    fn lucky_bend() -> (World, u32) {
        let mut world = World::generate_area(7, Spot::from_slug(casino_town::CASINO_AREA_SLUG).unwrap());
        let id = world.spawn_unit(crate::world::Race::Human, 113.5, 78.5, crate::world::Traits(crate::world::Traits::IMMORTAL)).unwrap();
        world.units.iter_mut().find(|u| u.id == id).unwrap().name = "Rowan".into();
        (world, id)
    }

    #[test]
    fn everybody_can_get_to_every_table() {
        for h in &HOUSES {
            let plane = crate::village_interiors::village_interior_plane(h.name).unwrap();
            let mut spots: Vec<(f32, f32)> = h.games.iter().map(|g| g.1).collect();
            if h.name == HOUSES[0].name {
                spots.push(CAGE);
            }
            for (x, y) in spots {
                let (rx, ry) = (x / ROOM.0, y / ROOM.1);
                assert!(plane.is_ground_norm(rx, ry), "{}: something's in the way at {x}, {y}", h.name);
                assert_eq!(plane.nearest_walkable_norm(rx, ry), Some((rx, ry)), "{}: no way to {x}, {y}", h.name);
            }
            for &(game, _) in h.games {
                assert!((0..80).any(|x| (0..50).any(|y| game_at(h.name, (x as f32 + 0.5) / 80.0, (y as f32 + 0.5) / 50.0) == Some(Some(game)))), "{}: {:?} can be clicked", h.name, game);
            }
        }
        for (hi, game, [x, y, w, h]) in TABLES {
            let plane = crate::village_interiors::village_interior_plane(HOUSES[hi].name).unwrap();
            assert!(!plane.is_ground((x + w / 2) as usize, (y + h - 1) as usize), "{game:?} at {x}, {y} isn't where it's drawn");
        }
    }

    #[test]
    fn bets_are_taken_and_paid() {
        let (mut world, id) = lucky_bend();
        let (mut table, mut purse, mut rng) = (Table::default(), Purse { coins: 100_000, gems: 0 }, Rng::new(5));
        let now = 1_700_000_000;
        let mut go = |world: &mut World, table: &mut Table, purse: &mut Purse, game, on: &str, bet, gems| play(world, id, table, purse, game, on, bet, gems, &mut rng, now);
        // Refused, with nothing taken
        for (game, on, bet, gems) in [(Game::Slots, "", 0, false), (Game::Slots, "", 100_001, false), (Game::Slots, "", -5, false), (Game::Slots, "", 1, true), (Game::Roulette, "blue", 5, false), (Game::Craps, "", 5, false), (Game::Wheel, "3", 5, false)] {
            assert!(go(&mut world, &mut table, &mut purse, game, on, bet, gems).is_err(), "{game:?} {on} {bet}");
        }
        assert_eq!((purse, &table), (Purse { coins: 100_000, gems: 0 }, &Table::default()));
        for (game, on) in [(Game::Slots, ""), (Game::Roulette, "red"), (Game::Craps, "pass"), (Game::Wheel, "2")] {
            for _ in 0..200 {
                let had = purse.coins;
                go(&mut world, &mut table, &mut purse, game, on, 10, false).unwrap();
                let r = table.last.clone().unwrap();
                assert_eq!((r.game, r.on.as_str(), r.bet, purse.coins), (game, on, 10, had - 10 + r.back));
            }
        }
        assert_eq!((table.rounds, table.coins.bet), (800, 8000));
        assert_eq!(purse.coins, 100_000 - table.coins.bet + table.coins.back);
        let u = world.units.iter().find(|u| u.id == id).unwrap();
        assert_eq!(casino_of(&world, u).unwrap().name, "Golden Bear Casino");
    }

    #[test]
    fn they_can_bet_all_they_have() {
        let (mut world, id) = lucky_bend();
        let mut rng = Rng::new(9);
        // However much it is: a purse as full as it gets still adds up.
        for held in [1, 250_000, MOST_HELD] {
            for (game, on) in [(Game::Slots, ""), (Game::Roulette, "17"), (Game::Wheel, "bear"), (Game::Craps, "any seven"), (Game::Blackjack, ""), (Game::Poker, "")] {
                for _ in 0..200 {
                    let (mut table, mut purse) = (Table::default(), Purse { coins: held, gems: 0 });
                    play(&mut world, id, &mut table, &mut purse, game, on, held, false, &mut rng, 0).unwrap();
                    if let Some(h) = table.hand.clone() {
                        decide(&mut world, id, &mut table, &mut purse, if h.game == Game::Poker { "fold" } else { "stand" }, &mut rng, 0).unwrap();
                    }
                    let r = table.last.unwrap();
                    assert!(r.back >= 0 && purse.coins == r.back.min(MOST_HELD), "{game:?} {held} {r:?}");
                }
            }
        }
        let mut purse = Purse { coins: 0, gems: 10_000 };
        assert!(sell_gems(&mut world, id, &mut purse, i64::MAX, 0).is_err() && sell_gems(&mut world, id, &mut purse, i64::MIN, 0).is_err());
        sell_gems(&mut world, id, &mut purse, 10_000, 0).unwrap();
        assert_eq!(purse, Purse { coins: 90_000, gems: 0 });
    }

    #[test]
    fn hands_are_played_out() {
        let (mut world, id) = lucky_bend();
        let (mut table, mut purse, mut rng) = (Table::default(), Purse { coins: 0, gems: 5000 }, Rng::new(11));
        let now = 1_700_000_000;
        assert!(decide(&mut world, id, &mut table, &mut purse, "hit", &mut rng, now).is_err(), "nothing dealt");
        let mut ways = HashMap::new();
        for i in 0..600 {
            let game = if i % 2 == 0 { Game::Blackjack } else { Game::Poker };
            let had = purse.gems;
            play(&mut world, id, &mut table, &mut purse, game, "", 5, true, &mut rng, now).unwrap();
            let mut bet = 5;
            while let Some(h) = table.hand.clone() {
                assert_eq!(h.dealers.len(), (game == Game::Blackjack) as usize, "only what's face up");
                let what = match game {
                    Game::Poker => if i % 6 == 1 { "fold" } else { "play" },
                    _ if h.yours.len() == 2 && i % 10 == 0 => "double",
                    _ => if total(&h.yours).0 < 17 { "hit" } else { "stand" },
                };
                assert!(play(&mut world, id, &mut table, &mut purse, game, "", 5, true, &mut rng, now).is_err(), "one hand at a time");
                assert!(decide(&mut world, id, &mut table, &mut purse, "dance", &mut rng, now).is_err());
                decide(&mut world, id, &mut table, &mut purse, what, &mut rng, now).unwrap();
                bet += if matches!(what, "play" | "double") { 5 } else { 0 };
                *ways.entry(what).or_insert(0) += 1;
            }
            let r = table.last.clone().unwrap();
            assert_eq!((r.game, r.bet, purse.gems), (game, bet, had - bet + r.back), "{}", r.text);
            if game == Game::Blackjack && r.back == 10 && bet == 5 {
                let (y, d) = (total(&r.shown).0, total(&r.dealers).0);
                assert!(y <= 21 && (d > 21 || y > d), "{}", r.text);
            }
        }
        assert_eq!(ways.len(), 5, "{ways:?}");
        // Not enough left to double, and the hand's still there
        purse.gems = 5;
        while table.hand.is_none() {
            purse.gems = 5;
            play(&mut world, id, &mut table, &mut purse, Game::Blackjack, "", 5, true, &mut rng, now).unwrap();
        }
        purse.gems = 0;
        assert!(decide(&mut world, id, &mut table, &mut purse, "double", &mut rng, now).unwrap_err().contains("another 5 gems"));
        assert!(table.hand.is_some());
    }

    #[test]
    fn a_bet_on_something_else_leaves_the_hand_alone() {
        let (mut world, me) = lucky_bend();
        let (mut table, mut purse, mut rng) = (Table::default(), Purse { coins: 100, gems: 0 }, Rng::new(3));
        play(&mut world, me, &mut table, &mut purse, Game::Poker, "", 5, false, &mut rng, 0).unwrap();
        let hand = table.hand.clone();
        assert!(hand.is_some());
        play(&mut world, me, &mut table, &mut purse, Game::Slots, "", 1, false, &mut rng, 0).unwrap();
        assert_eq!(table.hand, hand);
        decide(&mut world, me, &mut table, &mut purse, "fold", &mut rng, 0).unwrap();
        assert_eq!((table.hand, table.rounds), (None, 2));
    }

    #[test]
    fn they_come_with_everything_they_have() {
        use crate::village::gun_shop;
        let mut town = World::generate_for_world_id("norcal-town", 7);
        let id = town.spawn_unit(crate::world::Race::Human, 100.5, 70.5, crate::world::Traits(crate::world::Traits::IMMORTAL)).unwrap();
        let ui = town.units.iter().position(|u| u.id == id).unwrap();
        town.units[ui].name = "Rowan".into();
        for i in 0..6 {
            let it = gun_shop::pack(&mut town, ui, i).unwrap();
            if !gun_shop::wear(&mut town.units[ui], it) {
                town.units[ui].held_item_id = Some(it);
            }
        }
        bar::pack(&mut town, ui, 2, 3).unwrap();
        town.units[ui].drinks = 2;
        let names = |u: &Unit| (u.custom_items.iter().map(|c| (c.name.clone(), c.qty)).collect::<Vec<_>>(), gun_shop::owned(u), bar::carried(u), u.drinks, gun_shop::attack_of(u).to_bits());
        let had = names(&town.units[ui]);
        let (mut bend, other) = lucky_bend();
        let left = town.units.len();
        let there = bend.bring_in(town.take_out(id).unwrap(), 113, 78).unwrap();
        assert!(there != other && town.units.len() == left - 1 && town.take_out(id).is_none());
        let u = bend.units.iter().find(|u| u.id == there).unwrap().clone();
        assert_eq!(names(&u), had);
        assert!(u.held_item_id.is_some_and(|h| u.custom_items.iter().any(|c| c.id == h)));
        // Something picked up there isn't taken for something brought
        let ui = bend.units.iter().position(|u| u.id == there).unwrap();
        gun_shop::pack(&mut bend, ui, 7).unwrap();
        let mut ids: Vec<u32> = bend.units[ui].custom_items.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), bend.units[ui].custom_items.len());
        go(&mut bend, there, &HOUSES[0], 1_700_000_000).unwrap();
    }

    #[test]
    fn the_cage_buys_gems_and_never_sells_them() {
        let (mut world, id) = lucky_bend();
        let mut purse = Purse { coins: 100, gems: 6 };
        let now = 1_700_000_000;
        for n in [7, 0, -1, i64::MIN] {
            assert!(sell_gems(&mut world, id, &mut purse, n, now).is_err(), "{n}");
        }
        sell_gems(&mut world, id, &mut purse, 6, now).unwrap();
        assert_eq!(purse, Purse { coins: 154, gems: 0 });
        assert!(sell_gems(&mut world, id, &mut purse, 1, now).is_err());
    }
}
