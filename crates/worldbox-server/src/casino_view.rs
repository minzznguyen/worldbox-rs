//! Lucky Bend's casinos as the page and an AI see them: the games and what they pay, how a character
//! stands with the tables, how that's kept on their sheet, and the things that can be done there by
//! name. Shared with the game's server-free mode (local.rs), like `bank_view`.

use serde_json::{json, Value};
use worldbox_core::rng::Rng;
use worldbox_core::village::bar;
use worldbox_core::village::casino::{self, Game, Hand, Purse, Round, Table, Tally, HOUSES};
use worldbox_core::{Unit, World};

use super::{auction_view, bank_view, bar_view, grocer_view, land_view, pet_view, shop_view, storage_view};

fn cards(v: &Value) -> Vec<u8> {
    v.as_array().into_iter().flatten().filter_map(|c| c.as_u64().filter(|&c| c < 52).map(|c| c as u8)).collect()
}

/// How they stand with the tables, as it's kept with the character.
pub fn load(v: &Value) -> Table {
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0).max(0);
    let game = |v: &Value| v.get("game").and_then(Value::as_str).and_then(Game::from_key);
    let gems = |v: &Value| v.get("gems").and_then(Value::as_bool).unwrap_or(false);
    let list = |v: &Value, k: &str| cards(v.get(k).unwrap_or(&Value::Null));
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let tally = |k: &str| v.get(k).map(|t| Tally { bet: n(t, "bet"), back: n(t, "back") }).unwrap_or_default();
    let hand = v.get("hand").and_then(|h| {
        let hand = Hand { game: game(h)?, gems: gems(h), bet: n(h, "bet"), yours: list(h, "yours"), dealers: list(h, "dealers") };
        // (Only a hand that could be played on with.)
        let whole = match hand.game {
            Game::Blackjack => hand.yours.len() >= 2 && hand.dealers.len() == 1,
            Game::Poker => hand.yours.len() == 3 && hand.dealers.is_empty(),
            _ => false,
        };
        (whole && hand.bet > 0).then_some(hand)
    });
    let last = v.get("last").and_then(|r| {
        Some(Round { game: game(r)?, on: s(r, "on"), gems: gems(r), bet: n(r, "bet"), back: n(r, "back"), shown: list(r, "shown"), dealers: list(r, "dealers"), text: s(r, "text") })
    });
    Table { hand, last, coins: tally("coins"), gems: tally("gems"), rounds: n(v, "rounds") }
}

fn hand_json(h: &Hand) -> Value {
    json!({ "game": h.game.key(), "gems": h.gems, "bet": h.bet, "yours": h.yours, "dealers": h.dealers })
}

fn round_json(r: &Round) -> Value {
    json!({ "game": r.game.key(), "on": r.on, "gems": r.gems, "bet": r.bet, "back": r.back, "shown": r.shown, "dealers": r.dealers, "text": r.text })
}

pub fn save(t: &Table) -> Value {
    let tally = |t: &Tally| json!({ "bet": t.bet, "back": t.back });
    json!({
        "hand": t.hand.as_ref().map(hand_json), "last": t.last.as_ref().map(round_json),
        "coins": tally(&t.coins), "gems": tally(&t.gems), "rounds": t.rounds,
    })
}

/// How a character stands with the casinos.
pub fn view(world: &World, u: &Unit, t: &Table) -> Value {
    let mut hand = t.hand.as_ref().map(hand_json);
    if let (Some(v), Some(h)) = (hand.as_mut(), &t.hand) {
        if h.game == Game::Blackjack {
            v["total"] = json!(casino::total(&h.yours).0);
            v["can_double"] = json!(h.yours.len() == 2);
        }
    }
    json!({
        "in_casino": casino::casino_of(world, u).map(|h| h.name),
        "hand": hand,
        "last": t.last.as_ref().map(round_json),
        "rounds": t.rounds,
        // Won all told, less what was bet (less than nothing if they're down).
        "up": { "coins": t.coins.back - t.coins.bet, "gems": t.gems.back - t.gems.bet },
    })
}

/// The casinos, the games in them, what they pay and how much of it the house keeps.
pub fn games() -> Value {
    json!({
        "town": worldbox_core::village::casino_town::TOWN_NAME,
        "houses": HOUSES.iter().map(|h| json!({
            "name": h.name, "games": h.games.iter().map(|g| g.0.key()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "games": Game::ALL.iter().map(|g| json!({ "key": g.key(), "name": g.name(), "edge": g.house_edge(), "house": casino::first_house(*g).name })).collect::<Vec<_>>(),
        "reel": casino::REEL.iter().map(|r| json!({ "name": r.0, "pays": r.2 })).collect::<Vec<_>>(),
        "cherries": [casino::CHERRIES.0, casino::CHERRIES.1],
        "wheel": casino::WHEEL.iter().map(|w| json!({ "name": w.0, "places": w.1, "pays": w.2 })).collect::<Vec<_>>(),
        "craps": casino::CRAPS_BETS,
        "gem_fetches": casino::GEM_FETCHES,
    })
}

/// Something to do at the casinos.
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    Bet { game: Game, on: String, amount: i64, gems: bool },
    /// "hit", "stand", "double", "play" or "fold", for the hand they've been dealt.
    Decide(String),
    /// Sells so many gems.
    Sell(i64),
    /// Sells every gem they have.
    SellAll,
    /// (Which can't be done, and they're told so.)
    BuyGems,
    Go(usize),
    /// Back to the town they came from.
    Home,
}

const NOT_FOR_SALE: &str = "Gems can't be bought. The cashier at the Golden Bear only takes them, for coins.";

/// What a bet's called in `casino`, from what somebody might call it.
pub fn bet_named(game: Game, text: &str) -> Option<String> {
    let t = bar::plain(text);
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let one = |s: &str| Some(s.to_string());
    match game {
        Game::Roulette => match t.strip_prefix("number ").unwrap_or(t) {
            "red" | "reds" => one("red"),
            "black" | "blacks" => one("black"),
            "odd" | "odds" => one("odd"),
            "even" | "evens" => one("even"),
            "low" | "1 to 18" | "1 18" => one("low"),
            "high" | "19 to 36" | "19 36" => one("high"),
            "first dozen" | "1st dozen" | "first 12" | "1st 12" | "1 to 12" | "1 12" => one("first dozen"),
            "second dozen" | "2nd dozen" | "second 12" | "2nd 12" | "13 to 24" | "13 24" | "middle dozen" => one("second dozen"),
            "third dozen" | "3rd dozen" | "third 12" | "3rd 12" | "25 to 36" | "25 36" | "last dozen" => one("third dozen"),
            "00" | "double zero" | "double nought" => one("00"),
            "zero" | "nought" => one("0"),
            n => n.parse::<usize>().ok().filter(|&n| n <= 36).map(|n| n.to_string()),
        },
        Game::Craps => match t {
            "pass" | "pass line" => one("pass"),
            "dont pass" | "dont pass line" | "dontpass" | "dontpass line" => one("don't pass"),
            "field" => one("field"),
            "any seven" | "any 7" | "seven" | "7" => one("any seven"),
            _ => None,
        },
        Game::Wheel => match t {
            "bear" | "golden bear" => one("bear"),
            "star" => one("star"),
            n => casino::WHEEL.iter().find(|w| w.0 == n).map(|w| w.0.to_string()),
        },
        _ => one(""),
    }
}

impl Ask {
    /// What's asked by the page or an AI. `amount` is a whole number (or "all", for gems to sell).
    pub fn one(what: &str, game: &str, on: &str, amount: &Value, gems: bool) -> Result<Self, String> {
        let n = match amount {
            Value::Number(n) => n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e9).map(|f| f as i64)),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        }
        .filter(|&n| n > 0);
        match what {
            "bet" => {
                let g = Game::from_key(&bar::plain(game)).or_else(|| game_in(&format!(" {} ", bar::plain(game)))).ok_or("Say which game: slots, roulette, blackjack, craps, wheel or poker.")?;
                let on = match bet_named(g, on) {
                    Some(on) => on,
                    // (`play` says what the bets are.)
                    None => bar::plain(on),
                };
                Ok(Ask::Bet { game: g, on, amount: n.ok_or("Say how much to bet, as a whole number.")?, gems })
            }
            "hit" | "stand" | "double" | "play" | "fold" => Ok(Ask::Decide(what.to_string())),
            "buy_gems" => Err(NOT_FOR_SALE.to_string()),
            "sell_gems" if amount.as_str().is_some_and(|s| s.trim().eq_ignore_ascii_case("all")) => Ok(Ask::SellAll),
            "sell_gems" => Ok(Ask::Sell(n.ok_or("Say how many gems to sell.")?)),
            "go" => Ok(Ask::Go(house_in(&format!(" {} ", bar::plain(game))).unwrap_or(0))),
            "home" => Ok(Ask::Home),
            other => Err(format!("'{}' isn't something to do at the casino.", other)),
        }
    }

    /// Why it can't be done, if that's plain before they set out for the casino.
    pub fn check(&self, name: &str, t: &Table, purse: &Purse) -> Result<(), String> {
        match self {
            Ask::Bet { game, on, amount, gems } => casino::check(casino::first_house(*game), name, t, purse, *game, on, *amount, *gems),
            Ask::Decide(_) if t.hand.is_none() => Err(format!("{} hasn't been dealt a hand.", name)),
            Ask::BuyGems => Err(NOT_FOR_SALE.to_string()),
            Ask::Sell(n) if *n > purse.gems => Err(format!("{} only has {}.", name, casino::money(purse.gems, true))),
            Ask::SellAll if purse.gems == 0 => Err(format!("{} has no gems to sell.", name)),
            _ => Ok(()),
        }
    }
}

/// Does it (they're in Lucky Bend already), with chance going by `seed`. Returns what happened.
pub fn act(world: &mut World, unit_id: u32, t: &mut Table, purse: &mut Purse, ask: &Ask, seed: u64, now: i64) -> Result<String, String> {
    let mut rng = Rng::new(seed);
    match ask {
        Ask::Bet { game, on, amount, gems } => casino::play(world, unit_id, t, purse, *game, on, *amount, *gems, &mut rng, now),
        Ask::Decide(what) => casino::decide(world, unit_id, t, purse, what, &mut rng, now),
        Ask::Sell(n) => casino::sell_gems(world, unit_id, purse, *n, now),
        Ask::SellAll => casino::sell_gems(world, unit_id, purse, purse.gems, now),
        Ask::BuyGems => Err(NOT_FOR_SALE.to_string()),
        Ask::Go(house) => casino::go(world, unit_id, &HOUSES[(*house).min(HOUSES.len() - 1)], now),
        Ask::Home => Err("They're in town already.".to_string()),
    }
}

/// What a line typed to a character wants of the casinos.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// Their board, open at a game if it's about one.
    Board(Option<Game>),
    Do(Ask),
}

fn has(line: &str, any: &[&str]) -> bool {
    any.iter().any(|w| line.contains(&format!(" {} ", w)))
}

fn game_in(line: &str) -> Option<Game> {
    [
        (Game::Slots, &["slots", "slot", "slot machine", "slot machines", "one armed bandit", "one armed bandits", "fruit machine"][..]),
        (Game::Roulette, &["roulette"]),
        (Game::Blackjack, &["blackjack", "black jack", "twenty one"]),
        (Game::Craps, &["craps", "dice", "craps table"]),
        (Game::Wheel, &["prize wheel", "wheel of fortune", "big wheel", "wheel"]),
        (Game::Poker, &["poker", "three card poker", "3 card poker"]),
    ]
    .into_iter()
    .find(|(_, names)| has(line, names))
    .map(|g| g.0)
}

fn house_in(line: &str) -> Option<usize> {
    const NAMES: [&[&str]; 3] = [
        &["casino", "casinos", "golden bear", "lucky bend", "river bend"],
        &["poker club", "high roller", "high roller poker club", "high rollers"],
        &["riverboat", "lucky otter", "river boat"],
    ];
    (1..3).chain([0]).find(|&i| has(line, NAMES[i]))
}

/// Makes out what a line typed to a character wants of the casinos ("bet 10 coins on red", "play the
/// slots with 5 gems", "hit me", "go back to town"), if anything. As with the bank, this is how the
/// game itself follows such a line when there's no AI playing the character.
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(&said.replace(',', ""))).replace(" dont pass ", " dontpass ");
    let has = |any: &[&str]| has(&line, any);
    if has(&["dont", "do not", "never", "stop gambling", "no gambling", "quit gambling", "i bet you", "bet you"]) {
        return None;
    }
    // (That's Banker Bill's business.)
    if has(&["bank", "deposit", "withdraw", "borrow", "loan", "vault", "banker"]) {
        return None;
    }
    let go = |ask: Ask| Some(Heard::Do(ask));
    let hand = |what: &str| go(Ask::Decide(what.to_string()));
    match line.trim().trim_end_matches(" please") {
        "hit" | "hit me" | "hit it" | "hit again" | "hit me again" | "another card" | "one more card" | "take a card" | "take another card" | "draw a card" => return hand("hit"),
        "stand" | "stay" | "stick" | "stand pat" | "stick with that" => return hand("stand"),
        "double" | "double down" | "double it" | "double my bet" => return hand("double"),
        "fold" | "fold it" | "fold the hand" | "fold your hand" | "i fold" => return hand("fold"),
        "play it" | "play the hand" | "play your hand" | "play on" | "call" | "call it" | "ill play" | "play" => return hand("play"),
        _ => {}
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let found = bank_view::number(&words);
    let house = house_in(&line);
    let wants_to_go = has(&["go", "walk", "head", "visit", "take", "travel", "get", "lets", "come", "back", "leave", "return", "run", "trip"]);

    // There and back
    if has(&["leave the casino", "leave lucky bend", "leave the casinos", "leave river bend", "out of the casino", "back to town", "back to norcal", "back to norcal town", "home from the casino", "return to town", "go to town", "go home", "go back home", "come home", "head home"]) {
        return go(Ask::Home);
    }

    // The cage
    if has(&["gem", "gems"]) && !has(&["bet", "wager", "gamble", "stake", "play", "on"]) {
        let of_gems = found.as_ref().filter(|(_, next)| next.starts_with("gem") || next.is_empty()).map(|f| f.0);
        let selling = has(&["sell", "cash in", "gems for coins", "gems into coins", "gems to coins", "cash out"]);
        if selling && has(&["all", "every", "my gems", "your gems"]) && found.is_none() {
            return go(Ask::SellAll);
        }
        if selling {
            return Some(of_gems.filter(|&n| n > 0).map_or(Heard::Board(None), |n| Heard::Do(Ask::Sell(n))));
        }
        if has(&["buy", "purchase", "swap", "change", "exchange", "trade", "get", "turn", "spend"]) {
            return go(Ask::BuyGems);
        }
    }

    // A bet: how much, on what, and at which game
    let betting = has(&["bet", "wager", "gamble", "stake", "risk"]);
    let putting = has(&["put", "place", "lay"]);
    let playing = has(&["play", "spin", "roll", "try", "deal", "have a go", "throw", "shoot"]);
    let gems = has(&["gem", "gems"]);
    let named = game_in(&line);
    // What comes after the last "on" (without any "at roulette" or "for 10 coins" after that).
    let target = line.rfind(" on ").map(|i| {
        let rest = &line[i + 4..];
        let end = [" at ", " in ", " for ", " with ", " please ", " playing "].iter().filter_map(|w| format!(" {}", rest).find(w).map(|e| e.saturating_sub(1))).min().unwrap_or(rest.len());
        rest[..end.min(rest.len())].trim().trim_end_matches(" line").to_string()
    });
    let hits = |g: Game| target.as_deref().and_then(|t| bet_named(g, t)).filter(|on| !on.is_empty());
    let game = named.or_else(|| {
        if hits(Game::Craps).is_some_and(|on| on != "any seven") || target.as_deref() == Some("any seven") {
            return Some(Game::Craps);
        }
        if hits(Game::Roulette).is_some() {
            return Some(Game::Roulette);
        }
        hits(Game::Wheel).map(|_| Game::Wheel)
    });
    let stake = found.filter(|(n, next)| {
        *n > 0 && (next.is_empty() || ["coin", "coins", "gem", "gems", "gold", "bucks", "on", "in", "at", "with", "please", "of"].contains(&next.as_str()))
    });
    // ("Put 5 on red" is a bet; "put 5 on the table" isn't.)
    let bet_on_something = (betting || putting) && stake.is_some() && target.is_some() && game.is_some();
    let coins_in = putting && stake.is_some() && named == Some(Game::Slots);
    if let (Some(g), true) = (game, betting || bet_on_something || coins_in || (playing && named.is_some())) {
        let on = match g {
            Game::Slots | Game::Blackjack | Game::Poker => Some(String::new()),
            _ => hits(g),
        };
        return Some(match (stake, on) {
            (Some((n, _)), Some(on)) => Heard::Do(Ask::Bet { game: g, on, amount: n, gems }),
            _ => Heard::Board(Some(g)),
        });
    }

    let asking = has(&["show", "show me", "what", "whats", "which", "see", "games", "game", "odds", "how do", "how does", "rules", "open", "board", "play"]);
    if house.is_some() && asking && !has(&["go to", "head to", "walk to", "take me to", "see the"]) {
        return Some(Heard::Board(None));
    }
    if named.is_some() && named != Some(Game::Wheel) && (asking || (wants_to_go && house.is_none())) && !has(&["say", "tell"]) && words.len() <= 10 {
        return Some(Heard::Board(named));
    }
    if words.len() <= 9 && !has(&["say", "tell", "ask"]) {
        if let (Some(h), true) = (house, wants_to_go) {
            return go(Ask::Go(h));
        }
        if has(&["go gambling", "go gamble", "go and gamble"]) {
            return go(Ask::Go(0));
        }
    }
    if words.len() <= 8 && (has(&["gambling", "gamble"]) || (betting && (stake.is_some() || has(&["coins", "gems", "something"])) && !has(&["say", "tell"]))) {
        return Some(Heard::Board(None));
    }
    None
}

/// What to say when the board's being put up.
pub fn board_line(game: Option<Game>) -> String {
    match game {
        Some(g) => format!("Here's {} at the {}. Pick a bet and how much to put on it.", g.name().to_lowercase(), casino::first_house(g).name),
        None => "Here are the games at Lucky Bend. Pick one, and how much to put on it.".to_string(),
    }
}

/// Where a character has to be for what a line typed to them asks: `Some(true)` for Lucky Bend,
/// `Some(false)` for the town, `None` if it's all the same.
#[allow(dead_code)] // the server asks its parts
pub fn wants(said: &str) -> Option<bool> {
    match hear(said) {
        Some(Heard::Do(Ask::Home)) => return Some(false),
        Some(Heard::Do(Ask::BuyGems)) => return None,
        Some(Heard::Do(_)) => return Some(true),
        Some(_) => return None,
        None => {}
    }
    in_town_only(said).then_some(false)
}

/// Whether a line asks for something only the town has: Larry, Harry or Bill.
pub fn in_town_only(said: &str) -> bool {
    if let Some(l) = storage_view::hear(said, true) {
        return matches!(l, storage_view::Heard::Do(_));
    }
    if let Some(p) = pet_view::hear(said, &[]) {
        return matches!(p, pet_view::Heard::Do(a) if a.needs_shop());
    }
    if let Some(l) = land_view::hear(said, &[]) {
        return matches!(l, land_view::Heard::Do(a) if a.needs_shop());
    }
    if let Some(a) = auction_view::hear(said) {
        return matches!(a, auction_view::Heard::Do(_)) && !a.shows();
    }
    if let Some(g) = grocer_view::hear(said) {
        return matches!(g, grocer_view::Heard::Do(a) if a.needs_shop());
    }
    if let Some(b) = bank_view::hear(said) {
        return matches!(b, bank_view::Heard::Do(_));
    }
    if let Some(s) = shop_view::hear(said) {
        return matches!(s, shop_view::Heard::Do(a) if needs_shop(&a.what));
    }
    matches!(bar_view::hear(said), Some(bar_view::Heard::Do(a)) if needs_bar(&a.what))
}

/// Which things done at the bar and the gun shop have to be done there.
pub fn needs_bar(what: &str) -> bool {
    matches!(what, "go" | "sit" | "order" | "buy")
}

pub fn needs_shop(what: &str) -> bool {
    matches!(what, "go" | "buy" | "sell")
}

/// The casino a place name means (its number in `HOUSES`), if it's one of Lucky Bend's.
#[allow(dead_code)] // the server's AI tools
pub fn casino_named(place: &str) -> Option<usize> {
    house_in(&format!(" {} ", bar::plain(&place.replace('_', " "))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let bet = |game, on: &str, amount, gems| Some(Heard::Do(Ask::Bet { game, on: on.into(), amount, gems }));
        let hand = |w: &str| Some(Heard::Do(Ask::Decide(w.into())));
        let on = |a| Some(Heard::Do(a));
        let board = |g| Some(Heard::Board(g));
        for (said, want) in [
            ("bet 10 coins on red", bet(Game::Roulette, "red", 10, false)),
            ("put 5 gems on 17", bet(Game::Roulette, "17", 5, true)),
            ("put ten coins on number 7", bet(Game::Roulette, "7", 10, false)),
            ("bet 5,000 coins on red", bet(Game::Roulette, "red", 5000, false)),
            ("bet 10k on black", bet(Game::Roulette, "black", 10_000, false)),
            ("bet five thousand coins on the slots", bet(Game::Slots, "", 5000, false)),
            ("play blackjack for a thousand coins", bet(Game::Blackjack, "", 1000, false)),
            ("buy 2 thousand gems", on(Ask::BuyGems)),
            ("bet 20 on black at roulette", bet(Game::Roulette, "black", 20, false)),
            ("bet 3 coins on the first dozen", bet(Game::Roulette, "first dozen", 3, false)),
            ("play roulette, 5 coins on 00", bet(Game::Roulette, "00", 5, false)),
            ("play the slots with 10 coins", bet(Game::Slots, "", 10, false)),
            ("put 5 coins in a slot machine", bet(Game::Slots, "", 5, false)),
            ("bet 5 gems on the slots", bet(Game::Slots, "", 5, true)),
            ("play blackjack for 15 coins", bet(Game::Blackjack, "", 15, false)),
            ("bet 20 on blackjack", bet(Game::Blackjack, "", 20, false)),
            ("play 25 coins of poker", bet(Game::Poker, "", 25, false)),
            ("bet 10 on the pass line", bet(Game::Craps, "pass", 10, false)),
            ("bet 10 coins on don't pass", bet(Game::Craps, "don't pass", 10, false)),
            ("roll the dice, 5 coins on the field", bet(Game::Craps, "field", 5, false)),
            ("spin the wheel with 5 coins on the bear", bet(Game::Wheel, "bear", 5, false)),
            ("bet 2 coins on 20 on the prize wheel", board(Some(Game::Wheel))),
            ("play roulette", board(Some(Game::Roulette))),
            ("play some blackjack", board(Some(Game::Blackjack))),
            ("how do you play craps?", board(Some(Game::Craps))),
            ("show me the casino games", board(None)),
            ("what can I play at the casino?", board(None)),
            ("gamble some coins", board(None)),
            ("hit me", hand("hit")),
            ("Stand.", hand("stand")),
            ("double down", hand("double")),
            ("fold", hand("fold")),
            ("play it", hand("play")),
            ("go to the casino", on(Ask::Go(0))),
            ("take a trip to Lucky Bend", on(Ask::Go(0))),
            ("go to the poker club", on(Ask::Go(1))),
            ("let's go to the riverboat", on(Ask::Go(2))),
            ("go back to town", on(Ask::Home)),
            ("leave the casino", on(Ask::Home)),
            ("buy 5 gems", on(Ask::BuyGems)),
            ("swap 50 coins for gems", on(Ask::BuyGems)),
            ("sell 3 gems", on(Ask::Sell(3))),
            ("sell all my gems", on(Ask::SellAll)),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "don't gamble", "never bet on red", "I bet you're tired", "how are you?", "hit the road", "stand up", "have 2 beers", "buy a shotgun", "sell everything",
            "put 20 coins in the bank", "withdraw 50 coins for the casino", "say hi to Larry", "put your hat on", "play a song", "go to the bar", "steer with the wheel",
            "walk to the coffee shop", "take a shot", "take out your gun", "double check the door", "put 5 on the table", "are you in the game?", "go chop some wood",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
        for (said, want) in [("have a stout", Some(false)), ("deposit 10 coins", Some(false)), ("show me the menu", None), ("put on your vest", None), ("bet 5 on red", Some(true)), ("go home", Some(false)), ("hello", None)] {
            assert_eq!(wants(said), want, "{}", said);
        }
    }

    #[test]
    fn a_table_is_kept_as_it_was() {
        let mut t = Table { rounds: 3, coins: Tally { bet: 30, back: 12 }, ..Default::default() };
        t.last = Some(Round { game: Game::Roulette, on: "red".into(), gems: false, bet: 10, back: 0, shown: vec![37], dealers: vec![], text: "Lost.".into() });
        t.hand = Some(Hand { game: Game::Blackjack, gems: true, bet: 4, yours: vec![0, 51], dealers: vec![12] });
        assert_eq!(load(&save(&t)), t);
        assert_eq!(load(&Value::Null), Table::default());
        // Nothing that couldn't be played on with
        for hand in [json!({ "game": "blackjack", "bet": 5, "yours": [1], "dealers": [] }), json!({ "game": "poker", "bet": 5, "yours": [1, 2, 99] }), json!({ "game": "chess" })] {
            assert_eq!(load(&json!({ "hand": hand })).hand, None);
        }
    }

    #[test]
    fn asking_is_checked() {
        for (what, game, on, amount) in [("bet", "chess", "", json!(5)), ("bet", "slots", "", json!(0)), ("bet", "slots", "", json!(-5)), ("bet", "slots", "", json!(1.5)), ("bet", "slots", "", Value::Null), ("buy_gems", "", "", json!("all")), ("buy_gems", "", "", json!(5)), ("cheat", "", "", json!(1))] {
            assert!(Ask::one(what, game, on, &amount, false).is_err(), "{what} {game} {amount}");
        }
        assert_eq!(Ask::one("bet", "Roulette", "RED", &json!("5"), true), Ok(Ask::Bet { game: Game::Roulette, on: "red".into(), amount: 5, gems: true }));
        assert_eq!(Ask::one("bet", "prize wheel", "Star", &json!(5), false), Ok(Ask::Bet { game: Game::Wheel, on: "star".into(), amount: 5, gems: false }));
        assert_eq!(Ask::one("go", "poker club", "", &Value::Null, false), Ok(Ask::Go(1)));
        assert_eq!(Ask::one("sell_gems", "", "", &json!("all"), false), Ok(Ask::SellAll));
        let purse = Purse { coins: 9, gems: 0 };
        for ask in [Ask::Bet { game: Game::Slots, on: String::new(), amount: 10, gems: false }, Ask::Bet { game: Game::Roulette, on: "purple".into(), amount: 1, gems: false }, Ask::Decide("hit".into()), Ask::BuyGems, Ask::Sell(1), Ask::Sell(i64::MAX), Ask::SellAll] {
            assert!(ask.check("Rowan", &Table::default(), &purse).is_err(), "{ask:?}");
        }
        assert!(Ask::Bet { game: Game::Slots, on: String::new(), amount: 9, gems: false }.check("Rowan", &Table::default(), &purse).is_ok());
    }
}
