//! The Car Dealership as the page and an AI see it: what Dave sells, which cars a character has and
//! the one they're out in, and the things that can be done with them by name. Shared with the
//! game's server-free mode (local.rs), like `shop_view`, which it's the twin of.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::car_art::{picture, View};
use worldbox_core::village::{bar, car_lot};
use worldbox_core::{Unit, World};

/// Where one goes, in a few words. (They all go at walking pace.)
fn does(r: &car_lot::Ride) -> &'static str {
    if r.rough { "Goes off the road too" } else { "Keeps to the road" }
}

/// Everything Dave sells, in the order it's on the price board, with a picture each.
pub fn stock() -> Vec<Value> {
    car_lot::STOCK
        .iter()
        .map(|r| {
            let p = picture(r, View::Side, 84, None);
            json!({ "name": r.name, "kind": r.kind, "price": r.price, "sells_for": car_lot::gives(r), "note": r.note, "does": does(r), "off_road": r.rough,
                "icon": super::icons::pixels_data_url(r.name, p.width, p.height, &p.pixels) })
        })
        .collect()
}

/// Which cars a character has, and the one they're out in if they are.
pub fn view(world: &World, u: &Unit) -> Value {
    let out = car_lot::driving(u);
    json!({
        "in_town": car_lot::shop_at(world).is_some(),
        "in_shop": car_lot::in_shop(world, u),
        "owned": car_lot::owned(u).into_iter().map(|i| {
            let r = &car_lot::STOCK[i];
            let home = world.land.garage_of(u, i);
            json!({ "name": r.name, "does": does(r), "sells_for": car_lot::gives(r), "out": out == Some(i), "at": car_lot::kept_at(world, u, i).1, "lot": home.map(|h| h.plot) })
        }).collect::<Vec<_>>(),
        "driving": out.map(|i| car_lot::STOCK[i].name),
    })
}

/// Something to do at the dealership, or with a car.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "buy", "sell", "park" (in the garage they're at, or back at the dealership; or
    /// in the garage of the house `to` names) or "drive".
    pub what: String,
    /// Which car: its name, or nothing for whichever there is.
    pub item: String,
    /// Where to drive to: theirs to say. (Nothing just gets the car out.) Or where to park.
    pub to: String,
}

impl Ask {
    pub fn one(what: &str, item: &str, to: &str) -> Result<Self, String> {
        match what {
            "buy" | "sell" if item.trim().is_empty() => Err("Say which car.".to_string()),
            "buy" | "sell" | "drive" | "park" => Ok(Ask { what: what.to_string(), item: item.to_string(), to: to.to_string() }),
            other => Err(format!("'{}' isn't something to do with a car.", other)),
        }
    }

    /// Whether it's to be put away in a garage of theirs, and not at the dealership.
    pub fn at_home(&self) -> bool {
        let to = format!(" {} ", bar::plain(&self.to));
        self.what == "park" && !to.trim().is_empty() && !["dealership", "car shop", "car lot", "dave", "daves"].iter().any(|w| to.contains(&format!(" {w} ")))
    }

    /// Whether it's done at the dealership, and so in town.
    pub fn needs_shop(&self) -> bool {
        matches!(self.what.as_str(), "go" | "buy" | "sell")
    }
}

/// Does it, with `gold` coins to spend. Returns what it cost (less than nothing if they were paid
/// for something) and what happened. (Driving off is `WorldManager::drive`'s.)
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    match ask.what.as_str() {
        "go" => car_lot::go(world, unit_id, now).map(|t| (0, t)),
        "leave" => car_lot::leave(world, unit_id, now).map(|t| (0, t)),
        "buy" => car_lot::buy(world, unit_id, &ask.item, gold, now).map(|got| (got.cost, got.text)),
        "sell" => car_lot::sell(world, unit_id, &ask.item, now).map(|got| (got.cost, got.text)),
        "park" => {
            let u = world.units.iter().find(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
            let (name, afoot) = (u.name.clone(), u.inside_home.is_none() && !u.own_mind);
            let (car, at) = car_lot::put_away(world, unit_id).ok_or_else(|| format!("{name} isn't out in a car."))?;
            if afoot && car_lot::shop_at(world).is_some() {
                car_lot::go(world, unit_id, now)?;
            }
            Ok((0, format!("{name} parked. The {} is {at}.", car_lot::STOCK[car].name)))
        }
        other => Err(format!("'{}' isn't something to do at the dealership.", other)),
    }
}

/// What a line typed to a character wants with cars.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Stock,
    /// What one costs (its place in the stock).
    Price(usize),
    /// Which ones they have.
    Theirs,
    Do(Ask),
}

/// Makes out what a line typed to a character wants with cars ("buy a pickup", "drive the truck to
/// the lighthouse", "show me the cars"), if anything. As with the bar, this is how the game itself
/// follows such a line when there's no AI playing the character to do it.
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never", "crazy", "nuts", "mad", "cable car", "how do i", "how to"]) {
        return None;
    }
    let words = line.split_whitespace().count();
    let shop = has(&["car dealership", "dealership", "car shop", "car lot", "car store", "dave", "daves"]);
    // (The car shop's no car.)
    let said = &["car dealership", "car shop", "car lot", "car store"].iter().fold(bar::plain(said), |s, w| s.replace(w, "dealership"));
    let (rest, named, any) = car_lot::without_car(said);
    let thing = car_lot::asks_for(said);
    let item = || named.map_or_else(String::new, |i| car_lot::STOCK[i].name.to_string());
    let ask = |what: &str, item: String, to: &str| Some(Heard::Do(Ask { what: what.to_string(), item, to: to.to_string() }));

    if has(&["how much", "price of", "cost", "costs", "how many coins"]) {
        if let Some(i) = named {
            return Some(Heard::Price(i));
        }
    }
    let many = has(&["cars", "trucks", "vehicles"]);
    if (thing && has(&["what car", "which car", "what cars", "which cars"]) && has(&["you have", "you got", "you own", "yours", "your"])) || has(&["show me your cars", "list your cars"]) {
        return Some(Heard::Theirs);
    }
    if has(&["sell", "trade in", "sell back"]) && !has(&["sell me", "what", "whats", "which", "does", "buy", "how much"]) && thing && words <= 14 {
        return ask("sell", if named.is_some() { item() } else { "car".to_string() }, "");
    }
    if (shop || many) && !has(&["your"])
        && (has(&["menu", "price", "prices", "price list", "price board", "catalog", "catalogue", "stock", "for sale", "list", "browse", "how much"])
            || (has(&["show me", "let me see", "see", "look at"]) && (many || has(&["sells", "has", "selling"])))
            || (has(&["what", "whats", "which"]) && (many || has(&["sell", "have", "selling", "sells", "has", "got"]))))
        && !has(&["go to", "drive to", "walk to"])
    {
        return Some(Heard::Stock);
    }
    if words > 16 {
        return None;
    }
    if thing && (has(&["buy", "purchase", "order", "id like", "sell me"]) || (has(&["get", "want"]) && !has(&["get in", "get into", "get out", "get off", "get your", "get the", "want you", "take", "drive"]))) {
        return ask("buy", if named.is_some() { item() } else { bar::plain(said) }, "");
    }
    // In a garage of their own: "park the truck at my house", "keep the car in the garage"
    let garage = has(&["garage", "driveway", "my house", "your house", "our house", "my place", "at home", "the house", "my cabin", "my cottage", "my farmhouse", "my manor", "the cabin", "the cottage", "the farmhouse", "the manor"]);
    if any && garage && has(&["park", "put", "keep", "store", "leave", "stash", "lock"]) && !has(&["out of", "from"]) {
        let to = [" in ", " at ", " inside ", " into "].iter().filter_map(|w| line.rfind(w).map(|i| i + w.len())).max().map_or("my house", |at| line[at..].trim());
        return ask("park", item(), if matches!(to, "home" | "garage" | "the garage" | "the house" | "the driveway") { "my house" } else { to });
    }
    if any && has(&["park", "put", "leave", "get out", "return", "take", "bring", "drop"])
        && (has(&["park", "get out of", "get out", "drop off"]) || has(&["back to the dealership", "back to the car dealership", "back to the shop", "back to the car shop", "back to dave", "back to daves", "away"]) || line.ends_with(" back "))
        && !has(&["drive"])
    {
        return ask("park", item(), "");
    }

    // Driving somewhere: "drive to", or going somewhere with a car in it
    let rest = format!(" {rest} ");
    let in_rest = |any: &[&str]| any.iter().any(|w| rest.contains(&format!(" {} ", w)));
    let drives = in_rest(&["drive", "driving", "drive over", "ride", "road trip"]);
    let gets_in = any && in_rest(&["get in", "get into", "get", "hop in", "jump in", "climb in", "use", "start", "take out", "take", "bring", "hop", "jump", "climb"]);
    let goes = any && in_rest(&["go", "take", "head", "travel", "visit", "get", "return", "come"]);
    if !(drives || gets_in || goes) || shop && !drives && !any || has(&["what", "who", "why", "where"]) {
        return if shop && has(&["go", "visit", "head", "walk", "see", "back"]) && words <= 9 { ask("go", String::new(), "") } else { None };
    }
    let mut to = String::new();
    let place = [" to ", " into ", " visit ", " up to ", " for "].iter().filter_map(|w| rest.find(w).map(|i| i + w.len())).filter(|&i| i < rest.len()).min();
    if let Some(at) = place {
        let after = &rest[at..];
        let end = [" and ", " then ", " please ", " now ", " in ", " with ", " so ", " for ", " to ", " again "].iter().filter_map(|w| after.find(w)).min().unwrap_or(after.len());
        to = after[..end].trim().trim_start_matches("the ").to_string();
    } else if let Some(way) = ["north", "south", "east", "west", "home"].iter().find(|w| in_rest(&[w])) {
        to = way.to_string();
    } else if in_rest(&["back"]) && !in_rest(&["get back"]) {
        to = "home".to_string();
    }
    if matches!(to.as_str(), "a drive" | "a ride" | "a spin" | "drive" | "ride" | "spin" | "a road trip" | "fun" | "a bit" | "a while") {
        to.clear();
    }
    ask("drive", if named.is_some() { item() } else if has(&["truck"]) { "truck".to_string() } else { String::new() }, &to)
}

/// Whether a line says to go on foot, and so not in whatever they're driving.
pub fn on_foot(said: &str) -> bool {
    let line = format!(" {} ", bar::plain(said));
    [" walk ", " hike ", " run ", " jog ", " on foot ", " wander "].iter().any(|w| line.contains(w))
}

/// Does what a line asks at the dealership, if it's about cars at all: what it cost and what came
/// of it. (All but the driving.)
pub fn answer(world: &mut World, unit_id: u32, said: &str, gold: i64, now: i64) -> Option<(i64, String)> {
    let heard = hear(said)?;
    let u = world.units.iter().find(|u| u.id == unit_id)?;
    Some(match heard {
        Heard::Stock => (0, "Here's what Dave sells. Click a car to buy it: it's kept at the dealership, or in the garage of a house of ours if I drive it there.".to_string()),
        Heard::Price(i) => {
            let r = &car_lot::STOCK[i];
            (0, format!("Dave wants {} coins for the {}, and gives {} for one. {}.", r.price, r.name, car_lot::gives(r), does(r)))
        }
        Heard::Theirs => {
            let mine: Vec<&str> = car_lot::owned(u).into_iter().map(|i| car_lot::STOCK[i].name).collect();
            let mine: Vec<String> = mine.into_iter().zip(car_lot::owned(u)).map(|(n, i)| format!("{n} ({})", if car_lot::driving(u) == Some(i) { "out".to_string() } else { format!("at {}", car_lot::kept_at(world, u, i).1) })).collect();
            (0, if mine.is_empty() { format!("{} doesn't have a car yet. Dave sells them at the Car Dealership.", u.name) } else { format!("{} has: {}.", u.name, mine.join(", ")) })
        }
        Heard::Do(ask) if ask.what == "drive" => return None,
        Heard::Do(ask) => act(world, unit_id, &ask, gold, now).unwrap_or_else(|why| (0, why)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let on = |what: &str, item: &str, to: &str| Some(Heard::Do(Ask { what: what.into(), item: item.into(), to: to.into() }));
        for (said, want) in [
            ("buy a pickup truck", on("buy", "Timber Pickup", "")),
            ("go to the car dealership and buy the Golden Bear Roadster", on("buy", "Golden Bear Roadster", "")),
            ("buy a car", on("buy", "buy a car", "")),
            ("I want a jeep", on("buy", "Backwoods 4x4", "")),
            ("sell the golf cart", on("sell", "Golf Cart", "")),
            ("sell your car", on("sell", "car", "")),
            ("show me the cars", Some(Heard::Stock)),
            ("what cars does Dave have?", Some(Heard::Stock)),
            ("what does Dave sell?", Some(Heard::Stock)),
            ("show me the car shop menu", Some(Heard::Stock)),
            ("how much is the camper van?", Some(Heard::Price(6))),
            ("what cars do you have?", Some(Heard::Theirs)),
            ("drive to the lighthouse", on("drive", "", "lighthouse")),
            ("drive the truck to Frost Hollow", on("drive", "truck", "frost hollow")),
            ("take the car to the beach", on("drive", "", "beach")),
            ("go to Dry Gulch in the 4x4", on("drive", "Backwoods 4x4", "dry gulch")),
            ("drive north", on("drive", "", "north")),
            ("drive home", on("drive", "", "home")),
            ("Go for a drive", on("drive", "", "")),
            ("drive around", on("drive", "", "")),
            ("take the roadster for a spin", on("drive", "Golden Bear Roadster", "")),
            ("get in the car", on("drive", "", "")),
            ("drive your sedan", on("drive", "Highway Sedan", "")),
            ("take the car out", on("drive", "", "")),
            ("drive to the bank", on("drive", "", "bank")),
            ("park the car", on("park", "", "")),
            ("take the car back to the dealership", on("park", "", "")),
            ("get out of the car", on("park", "", "")),
            ("put the car back", on("park", "", "")),
            ("park the car at my house", on("park", "", "my house")),
            ("Put the pickup in the garage", on("park", "Timber Pickup", "my house")),
            ("store my jeep in my garage", on("park", "Backwoods 4x4", "my garage")),
            ("keep the car at home", on("park", "", "my house")),
            ("park the roadster at Raven Hall's garage", on("park", "Golden Bear Roadster", "raven halls garage")),
            ("take the pickup out of the garage", on("drive", "Timber Pickup", "")),
            ("drive to my house", on("drive", "", "my house")),
            ("go to the car shop", on("go", "", "")),
            ("go see Dave", on("go", "", "")),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "walk to the coffee shop", "say hi to Dave", "have a beer", "show me the menu", "buy a stout", "go to the quarry", "take a bow", "buy a shotgun", "go to Vineyards",
            "don't buy a car", "get some wood", "how are you?", "go to the bar", "you drive me crazy", "take out a loan of 50", "get your rifle out", "go home", "go for a walk", "take a seat", "what's on tap?",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
        // And what's Dave's isn't Harry's or Larry's.
        for said in ["buy a pickup truck", "show me the cars", "drive to the lighthouse", "park the car", "sell your car", "take the car out"] {
            assert_eq!(super::super::shop_view::hear(said), None, "{}", said);
            assert_eq!(super::super::bar_view::hear(said), None, "{}", said);
        }
        assert!(on_foot("walk to the pier") && !on_foot("go to the pier"));
        assert!(stock().iter().all(|c| c["icon"].as_str().unwrap().starts_with("data:image/png;base64,")));
    }
}
