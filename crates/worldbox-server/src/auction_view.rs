//! The Auction House as the page and an AI see it: what's up, what's a character's own and what
//! they're winning, and the things that can be done there by name. Shared with the game's
//! server-free mode (local.rs), like `shop_view`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::{auction, bar, land};
use worldbox_core::{Unit, World};

const BOARD_LINE: &str = "Here's what's up at the Auction House. Bid on something, or put something of mine up for as long as you like.";

/// What the bidding starts at if nobody says, on something nobody knows the worth of.
const START: i64 = 10;

/// What's up at the Auction House and how it's going, as `who` ([`auction::tag`], or nobody) sees it,
/// soonest to end first.
pub fn board(world: &World, who: Option<&str>, now: i64) -> Value {
    let house = &world.auction;
    let me = |tag: &str| !tag.is_empty() && who == Some(tag);
    let mut lots: Vec<&auction::Lot> = house.lots.iter().filter(|l| l.ends > now).collect();
    lots.sort_by_key(|l| (l.ends, l.id));
    json!({
        "open": auction::shop_at(world).is_some(),
        "keeper": auction::KEEPER,
        "fee_percent": auction::FEE_PERCENT,
        "least_start": auction::MIN_START,
        "least_secs": auction::MIN_SECS,
        "most_secs": auction::MAX_SECS,
        "now": now,
        "lots": lots.iter().map(|l| json!({
            "id": l.id, "name": l.item.name, "what": l.what(), "qty": l.item.qty, "category": l.item.category, "description": l.item.description,
            "rarity": l.item.rarity.as_str(), "rarity_label": l.item.rarity.label(), "icon": super::icons::icon_data_url(&l.item.art),
            "seller": l.seller_name, "yours": me(&l.seller), "start": l.start, "top": l.top, "gems": l.gems, "bids": l.bids, "bidder": l.bidder_name, "winning": l.bids > 0 && me(&l.bidder),
            "next": l.next_bid(), "ends": l.ends, "left": auction::how_long(l.ends - now), "worth": auction::lot_worth(world, l),
            "land": l.plot, "house": l.plot.and_then(|p| super::land_view::picture_on(world, p)),
        })).collect::<Vec<_>>(),
        "sold": house.sales.iter().rev().take(10).map(|s| json!({ "what": s.what, "price": s.price, "gems": s.gems, "seller": s.seller_name, "buyer": s.buyer_name })).collect::<Vec<_>>(),
    })
}

/// What's put before the words that say which land of theirs is to go up, so that it isn't looked for
/// in their inventory.
const LAND: &str = "land:";

/// The land and houses of theirs that could go up.
fn own_land<'a>(world: &'a World, who: &'a str) -> impl Iterator<Item = Value> + 'a {
    world.land.held.iter().filter(move |h| !who.is_empty() && h.owner == who && !h.up).map(|h| {
        json!({ "id": format!("{LAND}#{}", h.plot), "name": h.what(), "qty": 1, "rarity": "common", "icon": super::icons::icon_data_url(&h.deed().art), "worth": h.worth(), "gems": true, "land": h.plot, "house": super::land_view::picture_on(world, h.plot) })
    })
}

/// Which land of theirs somebody means to put up, if it's land and nothing they're carrying.
fn land_meant(world: &World, unit_id: u32, who: &str, item: &str) -> Option<String> {
    if let Some(said) = item.strip_prefix(LAND) {
        return Some(said.trim().to_string());
    }
    let u = world.units.iter().find(|u| u.id == unit_id)?;
    let land = !item.trim().is_empty() && auction::carrying(u, item).is_none() && (is_land(item) || land::choose_own(world, who, item).is_ok());
    land.then(|| item.to_string())
}

/// Whether these words are about land or a house.
fn is_land(item: &str) -> bool {
    let line = format!(" {} ", bar::plain(item));
    land::plan_in(&line).is_some() || ["land", "lot", "plot", "house", "home", "property", "deed"].iter().any(|w| line.contains(&format!(" {w} ")))
}

/// How a character stands there: what they could put up, what they have up, and what they've bid on.
pub fn view(world: &World, u: &Unit, who: &str, now: i64) -> Value {
    let lots = || world.auction.lots.iter().filter(|l| l.ends > now);
    json!({
        "in_town": auction::shop_at(world).is_some(),
        "in_shop": auction::in_shop(world, u),
        "to_sell": u.custom_items.iter().map(|it| json!({
            "id": it.id, "name": it.name, "qty": it.qty, "rarity": it.rarity.as_str(), "icon": super::icons::icon_data_url(&it.art), "worth": auction::worth(it).map(|w| w / it.qty.max(1) as i64),
        })).chain(own_land(world, who)).collect::<Vec<_>>(),
        "selling": lots().filter(|l| l.seller == who).map(|l| json!({ "id": l.id, "what": l.what(), "start": l.start, "top": l.top, "gems": l.gems, "bids": l.bids, "ends": l.ends, "left": auction::how_long(l.ends - now) })).collect::<Vec<_>>(),
        "winning": lots().filter(|l| l.bids > 0 && l.bidder == who).map(|l| json!({ "id": l.id, "what": l.what(), "bid": l.top, "gems": l.gems, "ends": l.ends, "left": auction::how_long(l.ends - now) })).collect::<Vec<_>>(),
    })
}

/// Something to do at the Auction House.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "list" (put something of theirs up), "bid" or "cancel" (take it down again).
    pub what: String,
    /// The thing's name (or its number in their inventory), or the lot's.
    pub item: String,
    /// How many of it to put up; 0 for all of them.
    pub qty: u16,
    /// What the bidding starts at (0 if they didn't say), and how long it's up, in seconds (the same).
    pub start: i64,
    pub secs: i64,
    /// What to bid, if not the least that'll do.
    pub amount: Option<i64>,
    /// Whether they said it's in gems (or in coins), if they said: it can only be what the thing's
    /// bought with.
    pub gems: Option<bool>,
}

fn whole(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e15).map(|f| f as i64)).or_else(|| {
        let s = v.as_str()?.replace([',', '_'], "");
        s.split_whitespace().next()?.parse().ok()
    })
}

impl Ask {
    /// One out of what the page or an AI sends: `item`, `quantity`, `start`, `currency` ("coins", or
    /// "gems" for land), `secs` or `duration` ("2 hours", "3 days"), and `amount` for a bid.
    pub fn from(what: &str, v: &Value) -> Result<Self, String> {
        let text = |keys: &[&str]| keys.iter().filter_map(|k| v.get(*k)).find(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.chars().take(120).collect())).unwrap_or_default();
        let n = |keys: &[&str]| keys.iter().filter_map(|k| v.get(*k)).find_map(whole);
        let mut item = text(&["item", "lot", "name"]);
        let land = text(&["land", "house"]);
        if what == "list" && !land.is_empty() {
            item = format!("{LAND}{land}");
        }
        let said = bar::plain(&text(&["currency", "in", "sell_for"]));
        let gems = v.get("gems").and_then(Value::as_bool).or_else(|| said.split(' ').find_map(money_word));
        let mut ask = Ask { what: what.to_string(), item, gems, ..Default::default() };
        match what {
            "go" | "leave" | "cancel" => {}
            "bid" => {
                ask.amount = n(&["amount", "bid", "coins"]);
                if ask.amount.is_some_and(|a| a <= 0) {
                    return Err("Say how much to bid.".to_string());
                }
            }
            "list" => {
                ask.qty = n(&["quantity", "qty"]).unwrap_or(1).clamp(0, u16::MAX as i64) as u16;
                if text(&["quantity", "qty"]).trim().eq_ignore_ascii_case("all") {
                    ask.qty = 0;
                }
                ask.start = n(&["start", "starting_bid", "price", "amount"]).unwrap_or(0);
                let said = text(&["duration", "for", "how_long"]);
                ask.secs = n(&["secs", "duration_secs"])
                    .or_else(|| n(&["minutes", "duration_minutes"]).map(|m| m.saturating_mul(60)))
                    .or_else(|| n(&["hours", "duration_hours"]).map(|m| m.saturating_mul(3600)))
                    .or_else(|| n(&["days", "duration_days"]).map(|m| m.saturating_mul(86_400)))
                    .or_else(|| time_in(&said).map(|t| t.0))
                    .unwrap_or(0);
                if ask.start < 0 {
                    return Err("Say what the bidding starts at.".to_string());
                }
            }
            other => return Err(format!("'{}' isn't something to do at the Auction House.", other)),
        }
        Ok(ask)
    }
}

/// Whether a word's for gems (`true`), or for coins (`false`).
fn money_word(w: &str) -> Option<bool> {
    match w {
        "gem" | "gems" => Some(true),
        "coin" | "coins" | "gold" => Some(false),
        _ => None,
    }
}

fn just(text: String) -> land::Deal {
    land::Deal { text, ..Default::default() }
}

/// Which land of theirs this puts up for auction, if it's land (and not something they're carrying).
pub fn puts_up_land(world: &World, unit_id: u32, who: &str, ask: &Ask) -> Option<u16> {
    if ask.what != "list" {
        return None;
    }
    let which = land_meant(world, unit_id, who, &ask.item)?;
    land::choose_own(world, who, &which).ok().map(|h| h.plot)
}

/// What they're told if they'd put something up for the kind of money it isn't bought with: land and
/// houses only go for gems, and everything else for coins.
pub fn wrong_money(world: &World, unit_id: u32, who: &str, ask: &Ask) -> Option<String> {
    let gems = ask.gems.filter(|_| ask.what == "list")?;
    match (land_meant(world, unit_id, who, &ask.item).is_some(), gems) {
        (true, false) => Some("Land and houses are bought with gems, so they can only be auctioned for gems.".to_string()),
        (false, true) => Some("That was bought with coins, so it can only be auctioned for coins. Only land and houses go for gems.".to_string()),
        _ => None,
    }
}

/// Does it, with `purse` (coins and gems) to spend: what it cost of each, and what happened.
pub fn act(world: &mut World, unit_id: u32, who: &str, ask: &Ask, purse: (i64, i64), now: i64) -> Result<land::Deal, String> {
    match ask.what.as_str() {
        "go" => auction::go(world, unit_id, now).map(just),
        "leave" => auction::leave(world, unit_id, now).map(just),
        "bid" => {
            // (Ten coins aren't ten gems.)
            if let (Some(gems), Some(lot)) = (ask.gems, auction::find(world, &ask.item, |l| l.seller != who).map(|i| &world.auction.lots[i])) {
                if lot.gems != gems {
                    return Err(format!("The bidding on the {} is in {}, not {}.", lot.what(), if lot.gems { "gems" } else { "coins" }, if gems { "gems" } else { "coins" }));
                }
            }
            auction::bid(world, unit_id, who, &ask.item, ask.amount, purse, now)
        }
        "cancel" => auction::cancel(world, unit_id, who, &ask.item, now).map(just),
        "list" => {
            if ask.secs == 0 {
                return Err("Say how long it's to be up for: anything from 1 minute to 7 days.".to_string());
            }
            if let Some(why) = wrong_money(world, unit_id, who, ask) {
                return Err(why);
            }
            let mut start = ask.start;
            if let Some(which) = land_meant(world, unit_id, who, &ask.item) {
                let own = land::choose_own(world, who, &which)?;
                if start == 0 {
                    start = (own.worth() / 2).max(auction::MIN_START);
                }
                return auction::list_land(world, unit_id, who, &which, start, ask.secs, now).map(just);
            }
            if start == 0 {
                // (Half of what it'd be in a shop.)
                let it = world.units.iter().find(|u| u.id == unit_id).and_then(|u| auction::carrying(u, &ask.item).map(|i| u.custom_items[i].clone()));
                start = it
                    .and_then(|mut it| {
                        it.qty = if ask.qty == 0 { it.qty } else { ask.qty };
                        auction::worth(&it)
                    })
                    .map_or(START, |w| (w / 2).max(auction::MIN_START));
            }
            auction::list(world, unit_id, who, &ask.item, ask.qty, start, ask.secs, now).map(just)
        }
        other => Err(format!("'{}' isn't something to do at the Auction House.", other)),
    }
}

/// What a line typed to a character wants of the Auction House.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Board,
    Do(Ask),
}

impl Heard {
    /// Whether the board goes up on the screen: they asked for it, or there's still something to say.
    pub fn shows(&self) -> bool {
        match self {
            Heard::Board => true,
            Heard::Do(a) => a.what == "list" && (a.secs == 0 || a.item.is_empty()),
        }
    }
}

fn number(w: &str) -> Option<i64> {
    const ONES: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    const TENS: [(&str, i64); 9] = [("fifteen", 15), ("twenty", 20), ("thirty", 30), ("forty", 40), ("fifty", 50), ("sixty", 60), ("ninety", 90), ("hundred", 100), ("thousand", 1000)];
    w.parse().ok().or_else(|| ONES.iter().position(|o| *o == w).map(|n| n as i64)).or_else(|| TENS.iter().find(|t| t.0 == w).map(|t| t.1))
}

fn unit_secs(w: &str) -> Option<i64> {
    Some(match w {
        "second" | "seconds" | "sec" | "secs" => 1,
        "minute" | "minutes" | "min" | "mins" => 60,
        "hour" | "hours" | "hr" | "hrs" => 3600,
        "day" | "days" => 86_400,
        "week" | "weeks" => 604_800,
        _ => return None,
    })
}

/// How long a line says, in seconds ("2 hours", "an hour and 30 minutes", "half a day"), and the
/// line without that.
pub fn time_in(said: &str) -> Option<(i64, String)> {
    let line = bar::plain(said);
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut gone = vec![false; words.len()];
    let mut secs = 0i64;
    let mut i = 0;
    while i < words.len() {
        // "2 hours", "an hour", "half an hour", "a half hour", "2h"
        let w = words[i];
        let next = |k: usize| words.get(i + k).copied().unwrap_or("");
        let short = w.find(|c: char| !c.is_ascii_digit()).filter(|&at| at > 0).and_then(|at| {
            let each = match &w[at..] { "m" | "min" | "mins" => 60, "h" | "hr" | "hrs" => 3600, "d" => 86_400, _ => return None };
            w[..at].parse::<i64>().ok().map(|n| n.saturating_mul(each))
        });
        let found = if let Some(s) = short {
            Some((s, 1))
        } else if w == "half" && matches!(next(1), "a" | "an") {
            unit_secs(next(2)).map(|u| (u / 2, 3))
        } else if w == "half" || w == "a" && next(1) == "half" {
            let k = if w == "half" { 1 } else { 2 };
            unit_secs(next(k)).map(|u| (u / 2, k + 1))
        } else if let (true, Some(u)) = (matches!(w, "a" | "an"), unit_secs(next(1))) {
            Some((u, 2))
        } else if let (true, Some(u)) = (w == "a" && next(1) == "couple", unit_secs(if next(2) == "of" { next(3) } else { next(2) })) {
            Some((u * 2, if next(2) == "of" { 4 } else { 3 }))
        } else if let (Some(n), Some(u)) = (number(w), unit_secs(next(1))) {
            Some((n.saturating_mul(u), 2))
        } else {
            None
        };
        if let Some((mut s, mut k)) = found {
            // ("an hour and a half")
            if (next(k), next(k + 1), next(k + 2)) == ("and", "a", "half") && unit_secs(next(k + 3)).is_none() {
                s += unit_secs(next(k - 1)).unwrap_or(0) / 2;
                k += 3;
            }
            secs = secs.saturating_add(s);
            for g in gone.iter_mut().skip(i).take(k) {
                *g = true;
            }
            // ("for", or the "and" between two of them)
            if i > 0 && matches!(words[i - 1], "for" | "and" | "lasting" | "over" | "in") {
                gone[i - 1] = true;
            }
            i += k;
        } else {
            i += 1;
        }
    }
    let rest: Vec<&str> = words.iter().zip(&gone).filter(|(_, g)| !**g).map(|(w, _)| *w).collect();
    (secs > 0).then(|| (secs, rest.join(" ")))
}

/// Takes a number of coins or gems out of some words: one with "coins" after it, or after one of
/// `after`. And whether they said it was gems, if they said.
fn price_in(words: &mut Vec<String>, after: &[&str]) -> (Option<i64>, Option<bool>) {
    // ("Sell my lot for gems")
    let gems = words.iter().find_map(|w| money_word(w));
    let n = coins_in(words, after);
    if n.is_none() {
        words.retain(|w| money_word(w).is_none());
    }
    (n, gems)
}

fn coins_in(words: &mut Vec<String>, after: &[&str]) -> Option<i64> {
    let is_coin = |w: &String| money_word(w).is_some();
    let at = (0..words.len())
        .find(|&i| number(&words[i]).is_some() && words.get(i + 1).is_some_and(is_coin))
        .or_else(|| (1..words.len()).find(|&i| number(&words[i]).is_some() && after.contains(&words[i - 1].as_str())))?;
    let n = number(&words[at]);
    let to = if words.get(at + 1).is_some_and(is_coin) { at + 2 } else { at + 1 };
    // (A mark's left where it was, so what comes before isn't run into what comes after.)
    words.splice(at..to, ["at".to_string()]);
    n
}

/// The words that say which thing, out of those left: up to the first that's about something else.
fn thing_in(words: &[String]) -> String {
    const ENDS: [&str; 19] = ["up", "for", "at", "starting", "start", "starts", "on", "in", "with", "from", "beginning", "to", "until", "please", "and", "by", "then", "into", "auction"];
    const SMALL: [&str; 9] = ["the", "a", "an", "your", "my", "some", "that", "this", "off"];
    let from = words.iter().position(|w| !SMALL.contains(&w.as_str()) && w != "up").unwrap_or(words.len());
    let said: Vec<&str> = words[from..].iter().map(String::as_str).take_while(|w| !ENDS.contains(w)).filter(|w| !SMALL.contains(w)).collect();
    said.join(" ")
}

/// Makes out what a line typed to a character wants of the Auction House ("auction your lantern for
/// 2 hours starting at 30 coins", "bid 50 on the music box", "what's up for auction?"), if anything.
/// As with the bar, this is how the game itself follows such a line when there's no AI playing the
/// character to do it.
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said).replace("auction house", "auctionhouse").replace("auctions house", "auctionhouse"));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never"]) {
        return None;
    }
    let words = line.split_whitespace().count();
    let about = has(&["auction", "auctions", "auctionhouse", "auctioned", "auctioning", "auctioneer", "abe", "abes"]);
    let asking = has(&["what", "whats", "which", "who", "whos", "how", "hows", "any", "is", "are", "show", "show me", "see", "look at", "browse", "open", "when"]);
    let split = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let ask = |what: &str| Ask { what: what.to_string(), ..Default::default() };

    // Bidding
    if has(&["bid", "outbid", "bids", "bidding"]) && !(has(&["starting", "start", "auction off", "put"]) && about) {
        if asking || has(&["bids"]) {
            return Some(Heard::Board);
        }
        if words > 18 || !has(&["bid", "outbid"]) {
            return None;
        }
        let mut w = split(&line);
        let lot = w.iter().position(|x| x == "lot").and_then(|i| w.get(i + 1).and_then(|n| number(n)).map(|n| (i, n)));
        if let Some((i, _)) = lot {
            w.drain(i..i + 2);
        }
        let (amount, gems) = price_in(&mut w, &["bid", "to", "at", "of"]);
        let item = match lot {
            Some((_, n)) => n.to_string(),
            None => {
                let at = w.iter().rposition(|x| x == "on").or_else(|| w.iter().rposition(|x| x == "for")).or_else(|| w.iter().rposition(|x| x == "outbid"));
                at.map(|i| thing_in(&w[i + 1..])).unwrap_or_default()
            }
        };
        let item = if matches!(item.as_str(), "it" | "them" | "one") { String::new() } else { item };
        return Some(Heard::Do(Ask { item, amount, gems, ..ask("bid") }));
    }

    let (secs, rest) = time_in(&line).unwrap_or((0, line.trim().to_string()));
    // ("Sell my house for 500 coins": that's done here, and nowhere else.)
    let mine = [" my ", " your ", " our "].iter().find_map(|w| line.find(w).map(|i| &line[i + w.len() - 1..]));
    let home = has(&["sell", "selling"]) && !has(&["sell me"]) && mine.is_some_and(|l| is_land(&l.split_whitespace().take(3).collect::<Vec<_>>().join(" "))) && !asking;
    let starts_with_list = rest.trim_start_matches("please ").trim_start_matches("can you ").starts_with("list ") && secs > 0;
    if !about && !starts_with_list && !home {
        return None;
    }
    // Taking something back down
    if has(&["cancel", "take down", "pull", "withdraw", "stop"]) || has(&["take"]) && has(&["down", "off", "out", "back"]) {
        const NOT_IT: [&str; 21] = ["cancel", "take", "down", "pull", "withdraw", "stop", "off", "out", "back", "of", "from", "auction", "auctions", "auctionhouse", "lot", "please", "it", "for", "on", "at", "auctioning"];
        let item: Vec<String> = split(&rest).into_iter().filter(|w| !NOT_IT.contains(&w.as_str())).collect();
        return Some(Heard::Do(Ask { item: item.into_iter().filter(|w| !["the", "your", "my", "a", "an", "can", "you"].contains(&w.as_str())).collect::<Vec<_>>().join(" "), ..ask("cancel") }));
    }
    // Putting something up
    if !asking && words <= 30 {
        let mut w = split(&rest);
        let verb = w
            .iter()
            .position(|x| matches!(x.as_str(), "put" | "list" | "sell" | "auction" | "auctioning"))
            .filter(|&i| !(w[i] == "auction" && i > 0 && matches!(w[i - 1].as_str(), "the" | "an" | "to" | "at" | "for")));
        if let Some(v) = verb {
            w.drain(..=v);
            let (start, gems) = price_in(&mut w, &["at", "for", "from", "of", "start", "bid"]);
            let start = start.unwrap_or(0);
            // ("3 apples", "all the apples")
            let from = w.iter().position(|x| !["off", "up", "the", "your", "my"].contains(&x.as_str())).unwrap_or(0);
            let mut qty = 1;
            if let Some(first) = w.get(from).cloned() {
                if let Some(n) = number(&first) {
                    qty = n.clamp(1, u16::MAX as i64) as u16;
                    w.remove(from);
                } else if first == "all" {
                    qty = 0;
                    w.remove(from);
                }
            }
            let mut item = thing_in(&w);
            // ("lot 2 in Oak Savanna")
            if let Some(spot) = land::area_in(&rest).filter(|_| is_land(&item)) {
                item = format!("{item} in {}", if spot.is_town() { "town" } else { spot.name() });
            }
            let item = if matches!(item.as_str(), "it" | "something" | "things" | "something of yours") { String::new() } else { item };
            return Some(Heard::Do(Ask { item, qty, start, secs, gems, ..ask("list") }));
        }
    }
    if has(&["leave the auctionhouse", "leave the auction", "out of the auctionhouse"]) {
        return Some(Heard::Do(ask("leave")));
    }
    if asking || words <= 2 {
        // (Whether Abe's well is another matter.)
        return has(&["auction", "auctions", "auctionhouse", "auctioned"]).then_some(Heard::Board);
    }
    if words <= 8 && has(&["go to an auction", "go to the auction", "see abe", "visit abe", "to abes"]) {
        return Some(Heard::Do(ask("go")));
    }
    None
}

/// Does what a line asks of the Auction House, if it's about that at all: what it cost and what
/// came of it.
pub fn answer(world: &mut World, unit_id: u32, who: &str, said: &str, purse: (i64, i64), now: i64) -> Option<land::Deal> {
    let heard = hear(said)?;
    world.units.iter().find(|u| u.id == unit_id)?;
    Some(match heard {
        Heard::Board => just(BOARD_LINE.to_string()),
        Heard::Do(a) if a.what == "list" && a.item.is_empty() => just("What should I put up? Pick something of mine, what the bidding starts at, and how long it's up.".to_string()),
        Heard::Do(ask) => act(world, unit_id, who, &ask, purse, now).unwrap_or_else(just),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let priced = |item: &str, qty: u16, start: i64, secs: i64, gems: Option<bool>| Some(Heard::Do(Ask { what: "list".into(), item: item.into(), qty, start, secs, amount: None, gems }));
        let list = |item: &str, qty: u16, start: i64, secs: i64| priced(item, qty, start, secs, None);
        let coins = |item: &str, qty: u16, start: i64, secs: i64| priced(item, qty, start, secs, Some(false));
        let gems = |item: &str, start: i64, secs: i64| priced(item, 1, start, secs, Some(true));
        let offer = |item: &str, amount: Option<i64>, gems: Option<bool>| Some(Heard::Do(Ask { what: "bid".into(), item: item.into(), amount, gems, ..Default::default() }));
        let bid = |item: &str, amount: Option<i64>| offer(item, amount, None);
        let other = |what: &str, item: &str| Some(Heard::Do(Ask { what: what.into(), item: item.into(), ..Default::default() }));
        for (said, want) in [
            ("auction your lantern for 2 hours starting at 30 coins", coins("lantern", 1, 30, 7200)),
            ("Auction off the brass lantern for a day", list("brass lantern", 1, 0, 86_400)),
            ("put the music box up for auction for 30 minutes at 50", list("music box", 1, 50, 1800)),
            ("put your hunting vest up for auction", list("hunting vest", 1, 0, 0)),
            ("go to the auction house and put up 3 apples for an hour and a half starting at 5 coins", coins("apples", 3, 5, 5400)),
            ("sell the shotgun at the auction house for 100 coins for 3 days", coins("shotgun", 1, 100, 259_200)),
            ("list the revolver for 40 coins for 45 minutes", coins("revolver", 1, 40, 2700)),
            ("auction all the apples for half an hour", list("apples", 0, 0, 1800)),
            ("auction something", list("", 1, 0, 0)),
            ("bid 50 on the music box", bid("music box", Some(50))),
            ("bid on the lantern", bid("lantern", None)),
            ("bid 1200 coins on lot 4", offer("4", Some(1200), Some(false))),
            ("raise your bid on the globe to 80", bid("globe", Some(80))),
            ("go to the auction house and bid thirty for the clock", bid("clock", Some(30))),
            ("cancel the auction of the lantern", other("cancel", "lantern")),
            ("take the lantern down from the auction", other("cancel", "lantern")),
            ("what's up for auction?", Some(Heard::Board)),
            ("show me the auctions", Some(Heard::Board)),
            ("open the auction house", Some(Heard::Board)),
            ("how are the bids going", Some(Heard::Board)),
            ("auctions", Some(Heard::Board)),
            ("auction my house for 2 hours starting at 500 coins", coins("house", 1, 500, 7200)),
            ("put lot 2 in oak savanna up for auction for a day", list("lot 2 in Oak Savanna", 1, 0, 86_400)),
            ("sell my land for 300 coins", coins("land", 1, 300, 0)),
            ("sell your log cabin", list("log cabin", 1, 0, 0)),
            ("auction my land for 6 gems for a day", gems("land", 6, 86_400)),
            ("put lot 2 in oak savanna up for auction for 2 hours starting at 10 gems", gems("lot 2 in Oak Savanna", 10, 7200)),
            ("sell my lot for gems", gems("lot", 0, 0)),
            ("bid 12 gems on lot 4", offer("4", Some(12), Some(true))),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "sell the shotgun", "go to the bank", "buy an apple", "how are you?", "say hi to Abe", "list your cars", "take your hat off", "put 50 coins in the bank", "bet 50 on red", "wait for 2 hours",
            "don't bid on that", "walk to the auction house", "put your helmet on",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
        assert_eq!(time_in("1 hour 30 minutes").map(|t| t.0), Some(5400));
        assert_eq!(time_in("2h").map(|t| t.0), Some(7200));
        assert_eq!(time_in("a couple of days").map(|t| t.0), Some(172_800));
        assert_eq!(time_in("a while"), None);
    }

    #[test]
    fn asks_come_out_of_what_is_sent() {
        let a = Ask::from("list", &json!({ "item": 12, "quantity": 3, "start": "40", "duration": "2 hours" })).unwrap();
        assert_eq!((a.item.as_str(), a.qty, a.start, a.secs), ("12", 3, 40, 7200));
        let a = Ask::from("list", &json!({ "item": "lantern", "starting_bid": 5, "duration_minutes": 90 })).unwrap();
        assert_eq!((a.qty, a.start, a.secs), (1, 5, 5400));
        assert_eq!(Ask::from("bid", &json!({ "item": "4", "amount": 9 })).unwrap().amount, Some(9));
        assert!(Ask::from("bid", &json!({ "item": "4", "amount": -9 })).is_err());
        assert!(Ask::from("steal", &json!({})).is_err());
        let a = Ask::from("list", &json!({ "land": "#7", "start": 4, "currency": "gems", "secs": 60 })).unwrap();
        assert_eq!((a.item.as_str(), a.gems), ("land:#7", Some(true)));
        assert_eq!(Ask::from("bid", &json!({ "item": "4", "amount": 9, "currency": "coins" })).unwrap().gems, Some(false));
    }
}
