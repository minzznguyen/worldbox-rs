//! The General Store's groceries, and Redwood Coffee's menu, as the page and an AI see them: what
//! Gwen and Linda sell, what a character
//! is carrying of it, and the things that can be done with it by name. Shared with the game's
//! server-free mode (local.rs), like `shop_view`, which it's the twin of.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::{bar, cafe, grocer, music, smokes};
use worldbox_core::{Unit, World};

use super::music_view;

/// Said when her price list's put up on the screen.
pub const LIST_LINE: &str = "Here's what Gwen sells. Click something to buy it: it goes in the inventory, to have whenever you like.";

/// And when Linda's menu is.
const MENU_LINE: &str = "Here's Linda's menu. Click something to buy it: it goes in the inventory, to have whenever you like.";

/// Everything Gwen and Linda sell, in the order it's on their lists, with a picture each.
pub fn stock() -> Vec<Value> {
    grocer::STOCK
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({ "name": f.name, "kind": f.kind, "price": f.price, "note": f.note, "heals": f.heals, "drunk": f.drunk, "smoked": f.smoked, "comes": f.comes, "cafe": grocer::from_the_cafe(i),
                "icon": super::icons::icon_data_url(grocer::food_art(i)) })
        })
        .chain(music_view::stock())
        .collect()
}

/// What a character's carrying from the store, and how much good it'd do them.
pub fn view(world: &World, u: &Unit) -> Value {
    json!({
        "in_town": grocer::shop_at(world).is_some(),
        "in_shop": grocer::in_shop(world, u),
        "in_cafe": cafe::in_shop(world, u),
        "carrying": grocer::carried(u).iter().map(|&(i, n)| json!({ "name": grocer::STOCK[i].name, "qty": n, "heals": grocer::STOCK[i].heals, "drunk": grocer::STOCK[i].drunk, "smoked": grocer::STOCK[i].smoked })).collect::<Vec<_>>(),
        "smoke_until": u.smoke_until,
        "music": music_view::view(world, u),
        "health": u.hp.max(0.0).round(),
        "full_health": u.max_hp.round(),
    })
}

/// Something to do at the store, or with what was bought there.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "buy" (into the inventory), "eat" (one from there), "smoke" (a cigarette from
    /// there), "buy_and_smoke" or "put_out" (the one that's lit). Or with an instrument: "play" (the
    /// tune that `item` names, or `notes`), "jam" (a few notes, by hand) or "stop".
    pub what: String,
    pub item: String,
    pub qty: u16,
    /// The instrument, if they say which.
    pub on: String,
    pub notes: String,
}

impl Ask {
    pub fn one(what: &str, item: &str, qty: u16) -> Result<Self, String> {
        match what {
            "buy" if item.trim().is_empty() => Err("Say what to buy.".to_string()),
            "smoke" | "put_out" | "buy_and_smoke" => Ok(Ask { what: what.to_string(), item: smokes::NAME.to_string(), qty: qty.max(1), ..Default::default() }),
            "buy" | "eat" | "play" | "jam" | "stop" => Ok(Ask { what: what.to_string(), item: item.to_string(), qty: qty.max(1), ..Default::default() }),
            other => Err(format!("'{}' isn't something to do with groceries.", other)),
        }
    }

    /// The same, with what it's played on and the notes, for the ones that have them.
    pub fn with(what: &str, item: &str, qty: u16, on: &str, notes: &str) -> Result<Self, String> {
        Ok(Ask { on: on.to_string(), notes: notes.to_string(), ..Ask::one(what, item, qty)? })
    }

    /// Whether it's done at the store, and so in town.
    pub fn needs_shop(&self) -> bool {
        matches!(self.what.as_str(), "go" | "buy" | "buy_and_smoke")
    }
}

/// Does it, with `gold` coins to spend. Returns what it cost and what happened.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    match ask.what.as_str() {
        "go" if cafe::meant(&ask.item) => cafe::go(world, unit_id, now).map(|t| (0, t)),
        "go" => grocer::go(world, unit_id, now).map(|t| (0, t)),
        "leave" => grocer::leave(world, unit_id, now).map(|t| (0, t)),
        "play" => music::play(world, unit_id, &ask.on, &ask.item, &ask.notes, now).map(|t| (0, t)),
        "jam" => music::jam(world, unit_id, &ask.on, &ask.notes, now).map(|t| (0, t)),
        "stop" => music::stop(world, unit_id, now).map(|t| (0, t)),
        "buy" if music::named_in(&ask.item).is_some() => music::buy(world, unit_id, &ask.item, gold, now).map(|got| (got.cost, got.text)),
        "buy" => grocer::buy(world, unit_id, &ask.item, ask.qty, gold, now).map(|got| (got.cost, got.text)),
        "buy_and_smoke" => {
            let got = grocer::buy(world, unit_id, smokes::NAME, ask.qty, gold, now)?;
            // (If they've one lit already, the pack's for later.)
            let text = match smokes::smoke(world, unit_id, now) {
                Ok(lit) => format!("{} {}", got.text, lit),
                Err(_) => got.text,
            };
            Ok((got.cost, text))
        }
        "smoke" => smokes::smoke(world, unit_id, now).map(|t| (0, t)),
        "put_out" => smokes::put_out(world, unit_id, now).map(|t| (0, t)),
        "eat" if smokes::named_in(&ask.item) => smokes::smoke(world, unit_id, now).map(|t| (0, t)),
        "eat" => {
            let mut text = grocer::eat(world, unit_id, &ask.item, now)?;
            for _ in 1..ask.qty.min(12) {
                match grocer::eat(world, unit_id, &ask.item, now) {
                    Ok(t) => text = t,
                    Err(_) => break,
                }
            }
            Ok((0, text))
        }
        other => Err(format!("'{}' isn't something to do at the General Store.", other)),
    }
}

/// What a line typed to a character wants of the store.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Stock,
    /// Linda's menu.
    Menu,
    /// What one thing costs (its place in the stock).
    Price(usize),
    Do(Ask),
}

impl Heard {
    /// Which list the page puts up for it, if any: Gwen's (`true`) or Linda's ("cafe").
    pub fn shows(&self) -> Value {
        match self {
            Heard::Stock => json!(true),
            Heard::Menu => json!("cafe"),
            _ => json!(false),
        }
    }
}

/// How many of something a line asks for, if it says.
pub fn count_in(line: &str) -> Option<u16> {
    const NUMBERS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let words: Vec<&str> = line.split_whitespace().collect();
    words.iter().enumerate().find_map(|(i, w)| {
        let n = w.parse::<u16>().ok().or_else(|| NUMBERS.iter().position(|n| n == w).map(|n| n as u16 + 1));
        n.map(|n| if words.get(i + 1) == Some(&"dozen") { n.saturating_mul(12) } else { n }).or((*w == "couple").then_some(2)).or((*w == "dozen").then_some(12))
    })
}

/// Makes out what a line typed to a character wants of the store ("buy three apples", "eat the
/// pie", "what does Gwen sell?"), if anything. As with the bar, this is how the game itself follows
/// such a line when there's no AI playing the character to do it.
pub fn hear(said: &str) -> Option<Heard> {
    hear_at(said, false)
}

/// The same for somebody who may be at the café, where "the menu" is Linda's.
pub fn hear_at(said: &str, in_cafe: bool) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    let words = line.split_whitespace().count();
    let cafe = in_cafe || cafe::meant(said);
    if let Some(ask) = hear_smokes(said) {
        return ask.map(Heard::Do);
    }
    let elsewhere = has(&["bar", "bars", "larry", "larrys", "loggers", "beer", "general store", "gwen", "gwens", "grocer", "groceries"]);
    let not = has(&["dont", "do not", "never", "auction", "bid"]);
    if (cafe || has(&["coffee", "coffees", "lunch", "breakfast"])) && !elsewhere && !not && words <= 12 && has(&["menu", "chalkboard", "specials", "what coffee", "which coffee", "what coffees", "which coffees"]) {
        return Some(Heard::Menu);
    }
    if not || has(&["menu"]) {
        return None;
    }
    let shop = has(&["general store", "grocer", "grocers", "grocery store", "mart", "supermarket", "gwen", "gwens"]);
    let named = grocer::named_here(said, in_cafe);
    // (Larry's drinks are Larry's.)
    let thing = grocer::asks_here(said, in_cafe) && (named.is_some() || bar::named_in(said).is_none());
    let to_eat = has(&["something to eat", "anything to eat", "some lunch", "some dinner", "some breakfast", "a bite", "a bite to eat"]) || cafe::meant(said) && has(&["something", "anything"]);
    let item = || match named {
        Some(i) => grocer::STOCK[i].name.to_string(),
        None if thing => bar::plain(said),
        None => String::new(),
    };
    let ask = |what: &str, item: String| Some(Heard::Do(Ask { what: what.to_string(), item, qty: count_in(&line).unwrap_or(1).max(1), ..Default::default() }));

    if has(&["how much", "price of", "cost", "costs", "how many coins"]) {
        if let Some(i) = named {
            return Some(Heard::Price(i));
        }
    }
    let many = has(&["groceries", "food", "snacks", "fruit", "vegetables", "foods"]);
    let yours = has(&["your", "youre", "carrying", "inventory", "pack", "you have", "you got"]);
    let lists = has(&["price", "prices", "price list", "for sale", "list", "browse", "sell", "sells", "selling", "serve", "serves", "make", "makes"]);
    if cafe && !elsewhere && named.is_none() && !yours && (lists && words <= 12 || has(&["what", "whats"]) && has(&["have", "has", "got", "get", "there"]) && words <= 9) {
        return Some(Heard::Menu);
    }
    if (shop || many) && !yours
        && (has(&["price", "prices", "price list", "price board", "stock", "for sale", "list", "browse", "how much"])
            || has(&["show me", "let me see", "look at"]) && words <= 9
            || has(&["what", "whats", "which"]) && (many || has(&["sell", "have", "selling", "sells", "has", "got"])))
    {
        return Some(Heard::Stock);
    }
    if words > 14 || has(&["what", "whats", "who", "why", "where", "how", "sell", "get to"]) {
        return None;
    }
    let buys = has(&["buy", "purchase", "order", "get", "grab", "fetch", "pick up", "want", "id like", "sell me"]);
    let drunk = named.is_some_and(|i| grocer::STOCK[i].drunk) && has(&["drink", "sip"]);
    let eats = has(&["eat", "munch", "munch on", "nibble", "snack on", "try", "taste", "finish"]) || drunk || has(&["have"]) && (thing || to_eat);
    // ("I'll have a latte": that's how it's done at a café.)
    let orders = in_cafe && (thing || to_eat) && !yours && has(&["have", "ill have", "ill take", "take"]);
    if (thing || to_eat) && (buys || orders) && !(eats && yours) {
        let item = match (thing, cafe) {
            (true, _) => item(),
            (false, true) => "food from the cafe".to_string(),
            (false, false) => "food".to_string(),
        };
        return ask("buy", item);
    }
    if eats && (thing || to_eat || drunk || has(&["eat it", "eat that", "eat one", "eat something", "eat up", "eat another", "eat more"]) || line.trim() == "eat") {
        return ask("eat", item());
    }
    if named.is_some() && words <= 4 && (has(&["please"]) || count_in(&line).is_some()) {
        return ask("buy", item());
    }
    if has(&["leave the general store", "leave the store", "leave the grocery store", "leave the mart", "out of the store"]) {
        return ask("leave", String::new());
    }
    // (By any other name the café's on the map, and `travel` sees to it.)
    if words <= 9 && has(&["linda", "lindas"]) && has(&["go", "visit", "head to", "walk to", "see", "back to", "over to"]) && !has(&["say", "tell", "ask"]) {
        return ask("go", "cafe".to_string());
    }
    if words <= 9 && (shop && has(&["go", "go to", "visit", "head to", "walk to", "see", "back to", "over to"]) || has(&["go shopping", "go grocery shopping", "do the shopping", "do some shopping"])) {
        return ask("go", String::new());
    }
    None
}

/// The same for cigarettes, when a line's about smoking them: `Some(None)` if it's nothing that's to be
/// done, and `None` if it isn't about smoking at all (buying some is like buying anything).
fn hear_smokes(said: &str) -> Option<Option<Ask>> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    let words = line.split_whitespace().count();
    let lights = has(&["light up", "spark up", "light one up"]) && words <= 4;
    let verb = has(&["smoke", "smoking"]);
    let named = smokes::named_in(said);
    let out = matches!(line.trim(), "put it out" | "stub it out" | "put that out");
    if !(lights || verb || named || out) {
        return None;
    }
    let do_it = |what: &str| Ask::one(what, "", count_in(&line).filter(|_| what == "buy_and_smoke").unwrap_or(1)).ok();
    let buys = has(&["buy", "purchase", "get", "grab", "fetch", "pick up", "want"]);
    if has(&["dont", "do not", "never", "auction", "bid", "store", "stash", "locker", "chest"]) && !has(&["general store", "from the store", "at the store", "to the store"]) {
        return Some(None);
    }
    if words <= 9 && (has(&["put out", "put it out", "put that out", "stub out", "stub it out", "stop smoking", "quit smoking"]) || line.starts_with(" put ") && has(&["out"])) {
        return Some(do_it("put_out"));
    }
    if words > 16 || has(&["what", "whats", "who", "why", "where", "how", "is", "are", "sell", "say", "tell", "ask", "show"]) {
        return if named && !verb { None } else { Some(None) };
    }
    let then = has(&["and smoke", "then smoke", "to smoke", "and light", "then light", "and have"]);
    if buys && then {
        return Some(do_it("buy_and_smoke"));
    }
    if buys {
        // ("Get some smokes", which is Gwen's business.)
        return if named { None } else { Some(None) };
    }
    if lights || line.starts_with(" smoke ") || has(&["have", "take", "light", "puff", "try", "start smoking", "go smoke", "go and smoke", "go for", "please smoke", "can you smoke", "could you smoke", "another"]) && (named || verb) {
        return Some(do_it("smoke"));
    }
    None
}

/// Does what a line asks of the store, if it's about the store at all: what it cost and what came
/// of it.
pub fn answer(world: &mut World, unit_id: u32, said: &str, gold: i64, now: i64) -> Option<(i64, String)> {
    let in_cafe = cafe::in_shop(world, world.units.iter().find(|u| u.id == unit_id)?);
    let heard = hear_at(said, in_cafe)?;
    Some(match heard {
        Heard::Stock => (0, LIST_LINE.to_string()),
        Heard::Menu => (0, MENU_LINE.to_string()),
        Heard::Price(i) => {
            let f = &grocer::STOCK[i];
            if f.smoked {
                return Some((0, format!("Gwen wants {} coins for a pack of {} {}. Each one smoked costs {} health.", f.price, f.comes, f.name, worldbox_core::village::smokes::COSTS)));
            }
            (0, format!("{} wants {} coin{} for the {}. It puts back {} health.", grocer::seller(i).0, f.price, if f.price == 1 { "" } else { "s" }, f.name, f.heals))
        }
        Heard::Do(ask) => act(world, unit_id, &ask, gold, now).unwrap_or_else(|why| (0, why)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let on = |what: &str, item: &str, qty: u16| Some(Heard::Do(Ask { what: what.into(), item: item.into(), qty, ..Default::default() }));
        for (said, want) in [
            ("buy an apple", on("buy", "Orchard Apple", 1)),
            ("Go to the store and buy three apples", on("buy", "Orchard Apple", 3)),
            ("get me 2 loaves of sourdough bread", on("buy", "Sourdough Loaf", 2)),
            ("buy a dozen eggs", on("buy", "Boiled Eggs", 12)),
            ("pick up some milk", on("buy", "Bottle of Milk", 1)),
            ("get something to eat", on("buy", "food", 1)),
            ("buy some fruit", on("buy", "buy some fruit", 1)),
            ("buy some groceries", on("buy", "buy some groceries", 1)),
            ("two croissants please", on("buy", "Butter Croissant", 2)),
            ("eat the pie", on("eat", "Blackberry Pie", 1)),
            ("have a doughnut", on("eat", "Pink Doughnut", 1)),
            ("eat your sandwich", on("eat", "Crab Sandwich", 1)),
            ("drink the lemonade", on("eat", "Fresh Lemonade", 1)),
            ("eat something", on("eat", "", 1)),
            ("have a snack", on("eat", "have a snack", 1)),
            ("what does Gwen sell?", Some(Heard::Stock)),
            ("show me the groceries", Some(Heard::Stock)),
            ("what food is there?", Some(Heard::Stock)),
            ("what's for sale at the general store", Some(Heard::Stock)),
            ("how much is the ham?", Some(Heard::Price(14))),
            ("go to the mart", on("go", "", 1)),
            ("go see Gwen", on("go", "", 1)),
            ("go grocery shopping", on("go", "", 1)),
            // At Redwood Coffee
            ("buy a latte", on("buy", "Velvet Latte", 1)),
            ("get me two coffees", on("buy", "Drip Coffee", 2)),
            ("go to the coffee shop and buy a mocha", on("buy", "Redwood Mocha", 1)),
            ("go to the cafe and get a croissant", on("buy", "Almond Croissant", 1)),
            ("get some lunch at the cafe", on("buy", "get some lunch at the cafe", 1)),
            ("drink your coffee", on("eat", "Drip Coffee", 1)),
            ("get something at the cafe", on("buy", "food from the cafe", 1)),
            ("show me the cafe menu", Some(Heard::Menu)),
            ("can I see the menu at Redwood Coffee?", Some(Heard::Menu)),
            ("show me the coffee menu", Some(Heard::Menu)),
            ("what does Linda sell?", Some(Heard::Menu)),
            ("what do they have at the cafe", Some(Heard::Menu)),
            ("how much is a burrito?", Some(Heard::Price(41))),
            ("go see Linda", on("go", "cafe", 1)),
            // From behind the counter
            ("buy cigarettes", on("buy", smokes::NAME, 1)),
            ("buy some ciggaretes from the general store", on("buy", smokes::NAME, 1)),
            ("buy two packs of smokes", on("buy", smokes::NAME, 2)),
            ("go to the general store and get a pack of cigs", on("buy", smokes::NAME, 1)),
            ("buy ciggaretes from the general store and smoke them", on("buy_and_smoke", smokes::NAME, 1)),
            ("smoke a cigarette", on("smoke", smokes::NAME, 1)),
            ("smoke", on("smoke", smokes::NAME, 1)),
            ("have a smoke", on("smoke", smokes::NAME, 1)),
            ("light up", on("smoke", smokes::NAME, 1)),
            ("light a cigarette", on("smoke", smokes::NAME, 1)),
            ("smoke one", on("smoke", smokes::NAME, 1)),
            ("have another cigarette", on("smoke", smokes::NAME, 1)),
            ("put out your cigarette", on("put_out", smokes::NAME, 1)),
            ("put it out", on("put_out", smokes::NAME, 1)),
            ("stop smoking", on("put_out", smokes::NAME, 1)),
            ("how much are cigarettes?", Some(Heard::Price(24))),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "don't smoke", "is that smoke over there?", "do you smoke", "light up the fireplace in the house", "auction your cigarettes for an hour", "have a beer", "buy a stout", "show me the menu", "buy a shotgun", "go to the bank", "walk to the coffee shop", "say hi to Gwen", "how are you?", "go to the quarry", "don't eat that",
            "go to the cafe", "say hi to Linda", "show me the bar menu", "go to redwood coffee and sit down", "get some wood", "buy a car", "put 50 coins in the bank", "get your rifle out", "have a seat", "go to Hop Fields", "auction the pie for an hour", "how are you doing", "get to the orchard",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
        // In the café, it's Linda who's being asked.
        for (said, want) in [
            ("show me the menu", Some(Heard::Menu)),
            ("I'll have a latte", on("buy", "Velvet Latte", 1)),
            ("buy a croissant", on("buy", "Almond Croissant", 1)),
            ("order something to eat", on("buy", "food from the cafe", 1)),
            ("what do they sell?", Some(Heard::Menu)),
            ("drink your latte", on("eat", "Velvet Latte", 1)),
            ("buy an apple", on("buy", "Orchard Apple", 1)),
            ("show me the bar menu", None),
            ("get something out of your locker", None),
            ("say something nice", None),
            ("have a seat", None),
            ("have a beer", None),
        ] {
            assert_eq!(hear_at(said, true), want, "{}", said);
        }
        assert!(stock().iter().all(|c| c["icon"].as_str().unwrap().starts_with("data:image/png;base64,")));
    }
}
