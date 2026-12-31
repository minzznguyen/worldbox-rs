//! The pet shop as the page and an AI see it: which animals Critter Kit has homes to find for and
//! what they cost in gems, which pets a character has and the one that's out with them, and the
//! things that can be done with them by name. Shared with the game's server-free mode (local.rs),
//! like `car_view`, which it's the twin of.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::land::Deal;
use worldbox_core::village::{bar, car_lot, grocer, pets};
use worldbox_core::{Unit, World};

/// What's said when the price board goes up.
pub const BOARD_LINE: &str = "Here's who Kit's finding homes for. Click one to take it home: it's paid for in gems, and it goes wherever I go.";

/// Every animal there is, in the order it's on the price board, with a picture each.
pub fn stock() -> Vec<Value> {
    pets::STOCK
        .iter()
        .map(|b| {
            let p = b.frame(0);
            json!({ "name": b.name, "kind": b.kind, "price": b.price, "gives": pets::gives(b), "note": b.note, "icon": super::icons::pixels_data_url(b.name, p.width, p.height, &p.pixels) })
        })
        .collect()
}

/// Which pets a character has, and the one that's out with them if one is.
pub fn view(world: &World, u: &Unit) -> Value {
    let out = (u.pet_out as usize).checked_sub(1).filter(|&i| i < u.pets.len());
    let at = pets::kept_at(world, u);
    json!({
        "in_town": pets::shop_at(world).is_some(),
        "in_shop": pets::in_shop(world, u),
        "owned": u.pets.iter().enumerate().map(|(i, p)| json!({
            "name": p.name, "breed": p.breed().name, "gives": pets::gives(p.breed()), "out": out == Some(i),
            "at": if out == Some(i) { format!("with {}", u.name) } else { at.clone() },
        })).collect::<Vec<_>>(),
        "with": out.map(|i| u.pets[i].name.clone()),
        "most": pets::MOST,
    })
}

/// Something to do at the pet shop, or with a pet.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "buy", "rehome" (give it back to Kit), "bring" (along), "send_back" (to where
    /// it stays), "rename" or "fuss" (make a fuss of it).
    pub what: String,
    /// Which animal, or which of theirs: what it's called or what it is, or nothing for whichever there is.
    pub item: String,
    /// What to call it.
    pub called: String,
}

impl Ask {
    pub fn one(what: &str, item: &str, called: &str) -> Result<Self, String> {
        let cut = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
        match what {
            "buy" if item.trim().is_empty() => Err("Say which animal.".to_string()),
            "rename" if called.trim().is_empty() => Err("Say what to call it.".to_string()),
            "go" | "leave" | "buy" | "rehome" | "bring" | "send_back" | "rename" | "fuss" => Ok(Ask { what: what.to_string(), item: cut(item, 80), called: cut(called, 60) }),
            other => Err(format!("'{}' isn't something to do with a pet.", other)),
        }
    }

    pub fn from(what: &str, v: &Value) -> Result<Self, String> {
        let s = |keys: &[&str]| keys.iter().find_map(|k| v.get(*k).and_then(Value::as_str)).unwrap_or("").to_string();
        Self::one(what, &s(&["pet", "item", "animal", "breed"]), &s(&["called", "name", "new_name"]))
    }

    /// Whether it's done at the shop, and so in town.
    pub fn needs_shop(&self) -> bool {
        matches!(self.what.as_str(), "go" | "buy" | "rehome")
    }
}

/// Does it, with `gems` to spend: what it cost and what happened.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gems: i64, now: i64) -> Result<Deal, String> {
    let free = |text: String| Deal { coins: 0, gems: 0, text };
    match ask.what.as_str() {
        "go" => pets::go(world, unit_id, now).map(free),
        "leave" => pets::leave(world, unit_id, now).map(free),
        "buy" => pets::buy(world, unit_id, &ask.item, &ask.called, gems, now),
        "rehome" => pets::rehome(world, unit_id, &ask.item, now),
        "bring" => pets::bring(world, unit_id, &ask.item, now).map(free),
        "send_back" => pets::send_back(world, unit_id, &ask.item, now).map(free),
        "rename" => pets::rename(world, unit_id, &ask.item, &ask.called, now).map(free),
        "fuss" => pets::fuss(world, unit_id, &ask.item, now).map(free),
        other => Err(format!("'{}' isn't something to do with a pet.", other)),
    }
}

/// What a line typed to a character wants with pets.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Board,
    /// What one costs (its place in the stock).
    Price(usize),
    /// Which ones they have, and where.
    Theirs,
    Do(Ask),
}

/// The names somebody's pets go by.
pub fn names(u: &Unit) -> Vec<String> {
    u.pets.iter().map(|p| p.name.clone()).collect()
}

/// A name at the front of some words as they were typed, up to wherever it stops.
fn name_from(words: &[&str]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for w in words {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        if bare.is_empty() || matches!(bare.to_lowercase().as_str(), "please" | "and" | "then" | "now" | "from" | "for") {
            break;
        }
        out.push(bare);
        if out.len() == 3 || w.ends_with(['.', ',', '!', '?', ';']) {
            break;
        }
    }
    out.join(" ")
}

/// Makes out what a line typed to a character wants with pets ("buy a fox called Maple", "bring the
/// dog", "pet the cat", "show me the pets"), if anything. `mine` is what their own are called. As
/// with the bar, this is how the game itself follows such a line when there's no AI playing the
/// character to do it.
pub fn hear(said: &str, mine: &[String]) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never", "how do i", "how to", "auction", "bid", "say", "tell"]) {
        return None;
    }
    let count = line.split_whitespace().count();
    if count > 18 {
        return None;
    }
    let shop = pets::means_shop(&line);
    let breed = pets::breed_in(said);
    let theirs = mine.iter().filter(|n| [format!(" {} ", bar::plain(n)), format!(" {}s ", bar::plain(n))].iter().any(|n| line.contains(n))).max_by_key(|n| n.len()).cloned();
    let noun = has(&["pet", "pets", "animal", "animals"]);
    // ("The Golden Bear" is a car, and a drink called after a dog's a drink.)
    let not_one = theirs.is_none() && !noun && !shop && breed.is_some() && (car_lot::named_in(said).is_some() || bar::named_in(said).is_some() || grocer::named_in(said).is_some());
    if not_one {
        return None;
    }
    let known = theirs.is_some() || breed.is_some();
    let ask = |what: &str, item: String, called: String| Some(Heard::Do(Ask { what: what.to_string(), item, called }));
    let which = || theirs.clone().or(breed.as_ref().map(|b| pets::STOCK[b.0].name.to_string())).unwrap_or_default();

    // Calling one something, with the letters as they were typed
    let typed: Vec<&str> = said.split_whitespace().collect();
    let low: Vec<String> = typed.iter().map(|w| bar::plain(w)).collect();
    let at = |any: &[&str]| low.iter().position(|w| any.contains(&w.as_str()));
    let buys = has(&["buy", "purchase", "adopt", "order", "id like", "sell me", "take home"]) || has(&["get", "want", "get me"]) && !has(&["get the", "get my", "get your", "get rid", "want you", "want my", "want your", "get out"]) && theirs.is_none();
    if (known || has(&["pet", "pets", "it", "him", "her", "animal"]) && !mine.is_empty()) && !buys {
        if let Some(i) = at(&["rename"]) {
            if let Some(to) = low.iter().rposition(|w| w == "to" || w == "as").filter(|t| *t > i) {
                return ask("rename", which(), name_from(&typed[to + 1..]));
            }
        }
        if let (Some(i), Some(to)) = (at(&["name"]), low.iter().rposition(|w| w == "to")) {
            if has(&["change", "switch"]) && to > i {
                return ask("rename", which(), name_from(&typed[to + 1..]));
            }
        }
        if let Some(i) = at(&["name", "call", "rename"]) {
            // "name my dog Rex": past whose it is, and what it is
            let mut j = i + 1;
            while low.get(j).is_some_and(|w| matches!(w.as_str(), "the" | "my" | "your" | "our" | "new" | "little")) {
                j += 1;
            }
            let words = theirs.as_ref().filter(|n| low[j.min(low.len())..].join(" ").starts_with(&bar::plain(n))).map(|n| n.split_whitespace().count());
            let of_breed = breed.as_ref().filter(|b| low[j.min(low.len())..].join(" ").starts_with(&b.1)).map(|b| b.1.split_whitespace().count());
            let past = words.or(of_breed).or_else(|| low.get(j).filter(|w| matches!(w.as_str(), "it" | "him" | "her" | "pet" | "animal") && !mine.is_empty()).map(|_| 1));
            if let Some(n) = past {
                let rest = &typed[(j + n).min(typed.len())..];
                let first = low.get(j + n).map(String::as_str).unwrap_or("");
                if !rest.is_empty() && !matches!(first, "over" | "back" | "here" | "in" | "a" | "an" | "to" | "please" | "and" | "off" | "home" | "along") {
                    return ask("rename", which(), name_from(rest));
                }
            }
        }
    }

    if has(&["how much", "price of", "cost", "costs", "how many gems"]) {
        if let Some((i, _)) = &breed {
            return Some(Heard::Price(*i));
        }
    }
    let yours = has(&["your", "my", "you have", "you got", "you own", "do i have", "have i got", "i have", "i own", "do i own"]);
    if noun && yours && has(&["what", "which", "whats", "where", "wheres", "list", "show me", "how many", "how are"]) || (known || noun && yours) && has(&["where is", "wheres", "where are", "how is", "hows"]) && !shop {
        return if mine.is_empty() && !noun { None } else { Some(Heard::Theirs) };
    }
    let lists = has(&["menu", "price", "prices", "price list", "price board", "catalog", "catalogue", "stock", "for sale", "list", "browse", "how much", "available"]);
    let asks = has(&["what", "whats", "which"]) && has(&["sell", "have", "sells", "selling", "has", "got", "are there", "can i", "could i", "do they", "does", "buy", "get"]);
    let looks = has(&["show me", "let me see", "see", "look at", "pull up", "open"]);
    let named_many = has(&["pets", "animals"]);
    if (shop || named_many) && !yours && !known && (lists || asks || looks && (named_many || has(&["board", "sells", "has"]))) && !has(&["go to", "walk to", "drive to"]) {
        return Some(Heard::Board);
    }
    if has(&["what", "whats", "who", "why", "where", "when", "how"]) {
        return None;
    }

    if buys && (known || noun) && theirs.is_none() {
        let called = match at(&["called", "named"]) {
            Some(i) => name_from(&typed[i + 1..]),
            None => match low.iter().rposition(|w| w == "name" || w == "call") {
                Some(i) if low.get(i + 1).is_some_and(|w| matches!(w.as_str(), "it" | "him" | "her" | "them")) => name_from(&typed[i + 2..]),
                _ => String::new(),
            },
        };
        // (Just "a pet", with no saying which: the board, to pick one off.)
        return match &breed {
            Some((i, _)) => ask("buy", pets::STOCK[*i].name.to_string(), called),
            None => Some(Heard::Board),
        };
    }
    let one = known || has(&["my pet", "your pet", "the pet", "our pet"]);
    if one && has(&["sell", "give back", "rehome", "return", "get rid of", "find a new home for", "give up"]) || one && has(&["give"]) && has(&["back to kit", "back to the pet shop", "back to the pet store", "to kit"]) {
        return ask("rehome", which(), String::new());
    }
    // Making a fuss of one: "pet" is a thing to do when it comes before whoever it's done to
    let petted = low.iter().enumerate().any(|(i, w)| w == "pet" && (i == 0 || matches!(low[i - 1].as_str(), "and" | "to" | "please" | "go" | "can" | "you" | "then" | "just"))) && low.last().is_some_and(|w| w != "pet");
    let fusses = petted || has(&["pat", "stroke", "scratch", "cuddle", "hug", "snuggle", "tickle", "play with", "make a fuss of", "fuss", "feed", "kiss", "boop", "praise", "brush"]);
    if fusses && (one || !mine.is_empty() && (noun || has(&["him", "her", "it"]))) {
        return ask("fuss", which(), String::new());
    }
    if one {
        let home = has(&["home", "at home", "behind", "back home", "back to the shop", "back to the pet shop", "back to the pet store", "at the shop", "at the pet shop", "at the pet store", "at the house", "at my house", "back to the house", "back to my house", "away", "here", "stay"]);
        if home && has(&["leave", "send", "drop off", "drop", "put", "take", "tell", "have"]) && !has(&["bring", "over here"]) {
            return ask("send_back", which(), String::new());
        }
        let fetches = has(&["bring", "take", "walk", "fetch", "call", "whistle for", "come with", "get my", "get the", "get your", "let out", "summon", "go get"]);
        // ("Take the cat to the lighthouse" is a trip, which it comes along on anyway.)
        let trip = [" to the ", " to "].iter().any(|w| line.contains(w)) && !has(&["to me", "to you", "to heel", "come with"]);
        if fetches && !trip {
            return ask("bring", which(), String::new());
        }
    }
    if shop && count <= 9 {
        if has(&["leave", "get out of", "walk out of", "out of"]) {
            return ask("leave", String::new(), String::new());
        }
        if has(&["go", "visit", "head", "walk", "see", "back", "over to", "take me", "drive"]) && !has(&["drive"]) {
            return ask("go", String::new(), String::new());
        }
    }
    None
}

/// Does what a line asks with pets, if it's about them at all: what it cost and what came of it.
pub fn answer(world: &mut World, unit_id: u32, said: &str, gems: i64, now: i64) -> Option<Deal> {
    let u = world.units.iter().find(|u| u.id == unit_id)?;
    let heard = hear(said, &names(u))?;
    let free = |text: String| Deal { coins: 0, gems: 0, text };
    Some(match heard {
        Heard::Board => free(BOARD_LINE.to_string()),
        Heard::Price(i) => {
            let b = &pets::STOCK[i];
            free(format!("Kit wants {} gem{} for the {}. {}", b.price, if b.price == 1 { "" } else { "s" }, b.name, b.note))
        }
        Heard::Theirs => {
            let at = pets::kept_at(world, u);
            let out = pets::with(u).map(|p| p.name.clone());
            let all: Vec<String> = u.pets.iter().map(|p| format!("{} ({})", p.full(), if out.as_ref() == Some(&p.name) { "right here".to_string() } else { format!("at {at}") })).collect();
            free(if all.is_empty() { format!("{} doesn't have a pet yet. {} finds homes for them at {} on First Street.", u.name, pets::KEEPER, pets::SHOP) } else { format!("{} has: {}.", u.name, all.join(", ")) })
        }
        Heard::Do(ask) => act(world, unit_id, &ask, gems, now).unwrap_or_else(free),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let on = |what: &str, item: &str, called: &str| Some(Heard::Do(Ask { what: what.into(), item: item.into(), called: called.into() }));
        let mine = ["Biscuit".to_string(), "Sir Hoots".to_string()];
        for (said, want) in [
            ("buy a fox", on("buy", "Red Fox", "")),
            ("Buy a fox called Maple Syrup please", on("buy", "Red Fox", "Maple Syrup")),
            ("go to the pet store and adopt a kitten and name her McFluff", on("buy", "Ginger Tabby", "McFluff")),
            ("I want a dragon", on("buy", "Redwood Dragonling", "")),
            ("get a pet raccoon", on("buy", "Masked Raccoon", "")),
            ("buy a pet", Some(Heard::Board)),
            ("show me the pets", Some(Heard::Board)),
            ("what pets can I buy?", Some(Heard::Board)),
            ("what does the pet store sell?", Some(Heard::Board)),
            ("show me the pet shop menu", Some(Heard::Board)),
            ("how much is the owl?", Some(Heard::Price(8))),
            ("what pets do I have?", Some(Heard::Theirs)),
            ("where's Biscuit?", Some(Heard::Theirs)),
            ("show me my pets", Some(Heard::Theirs)),
            ("bring the dog", on("bring", "Porch Hound", "")),
            ("take Biscuit with you", on("bring", "Biscuit", "")),
            ("walk the dog", on("bring", "Porch Hound", "")),
            ("call Biscuit over", on("bring", "Biscuit", "")),
            ("bring your pet", on("bring", "", "")),
            ("leave Biscuit at home", on("send_back", "Biscuit", "")),
            ("send the owl home", on("send_back", "Barn Owl", "")),
            ("pet the cat", on("fuss", "Ginger Tabby", "")),
            ("pet Biscuit", on("fuss", "Biscuit", "")),
            ("give Sir Hoots a hug", on("fuss", "Sir Hoots", "")),
            ("scratch your pet behind the ears", on("fuss", "", "")),
            ("rename Biscuit to Gravy Boat", on("rename", "Biscuit", "Gravy Boat")),
            ("name my dog Rex", on("rename", "Porch Hound", "Rex")),
            ("call the raccoon Bandit!", on("rename", "Masked Raccoon", "Bandit")),
            ("change Biscuit's name to Crumb", on("rename", "Biscuit", "Crumb")),
            ("give Biscuit back to Kit", on("rehome", "Biscuit", "")),
            ("sell the goat", on("rehome", "Pygmy Goat", "")),
            ("go to the pet store", on("go", "", "")),
            ("visit the Muddy Paw", on("go", "", "")),
        ] {
            assert_eq!(hear(said, &mine), want, "{}", said);
        }
        for said in [
            "go to Bear Meadow", "buy the Golden Bear Roadster", "buy a hot dog", "buy a beer", "show me the cars", "go to the bank", "call it a day", "say hi to the dog", "take a seat",
            "drive to the lighthouse", "buy a shotgun", "show me the menu", "get some wood", "how are you?", "don't buy a cat", "put my dog tag up for auction", "take Biscuit to the lighthouse", "buy a latte", "rent a locker",
        ] {
            assert_eq!(hear(said, &mine), None, "{}", said);
        }
        assert!(stock().iter().all(|c| c["icon"].as_str().unwrap().starts_with("data:image/png;base64,")));
    }

    #[test]
    fn nothing_else_the_game_sells_is_taken_for_a_pet() {
        let all = bar::MENU.iter().map(|d| d.name).chain(grocer::STOCK.iter().map(|f| f.name)).chain(car_lot::STOCK.iter().map(|c| c.name)).chain(worldbox_core::village::gun_shop::STOCK.iter().map(|g| g.name));
        for name in all {
            assert_eq!(hear(&format!("buy a {name}"), &[]), None, "{name}");
        }
    }
}
