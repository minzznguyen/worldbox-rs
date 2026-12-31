//! The Gun Shop as the page and an AI see it: what Harry sells, what a character has of it and is
//! using, and the things that can be done there by name. Shared with the game's server-free mode
//! (local.rs), like `bar_view`, which it's the twin of.

use serde_json::{json, Value};
use worldbox_core::village::{bar, gun_shop};
use worldbox_core::{Unit, World};

fn does(g: &gun_shop::Gear) -> String {
    if g.slot == gun_shop::Slot::Hand { format!("+{} attack", g.attack) } else { format!("+{}% defence", g.guard) }
}

fn slot_name(g: &gun_shop::Gear) -> &'static str {
    match g.slot {
        gun_shop::Slot::Hand => "hand",
        gun_shop::Slot::Body => "body",
        gun_shop::Slot::Head => "head",
        gun_shop::Slot::Shield => "shield",
    }
}

/// Everything Harry sells, in the order it's on the price board, with a picture each.
pub fn stock() -> Vec<Value> {
    gun_shop::STOCK
        .iter()
        .enumerate()
        .map(|(i, g)| {
            json!({ "name": g.name, "kind": g.kind, "price": g.price, "sells_for": gun_shop::gives(g), "note": g.note, "does": does(g), "slot": slot_name(g),
                "rarity": g.rarity.as_str(), "rarity_label": g.rarity.label(),
                "icon": super::icons::icon_data_url(gun_shop::gear_art(i)) })
        })
        .collect()
}

/// What a character has from the shop, and what it's doing for them.
pub fn view(world: &World, u: &Unit) -> Value {
    json!({
        "in_town": gun_shop::shop_at(world).is_some(),
        "in_shop": gun_shop::in_shop(world, u),
        "owned": gun_shop::owned(u).into_iter().map(|(i, on)| {
            let g = &gun_shop::STOCK[i];
            json!({ "name": g.name, "slot": slot_name(g), "on": on, "does": does(g), "sells_for": gun_shop::gives(g) })
        }).collect::<Vec<_>>(),
        "weapon_attack": gun_shop::attack_of(u),
        "armour_pct": (gun_shop::guard_of(u) * 100.0).round(),
    })
}

/// Something to do at the shop, or with what's been bought there.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "buy" (into the inventory), "equip" (hold it or put it on), "unequip" or "sell".
    pub what: String,
    pub item: String,
    /// Bought to be used at once.
    pub and_use: bool,
}

impl Ask {
    /// What can be done with one thing from the price board or the inventory.
    pub fn one(what: &str, item: &str) -> Result<Self, String> {
        match what {
            "buy" | "sell" | "equip" | "unequip" if !item.trim().is_empty() => Ok(Ask { what: what.to_string(), item: item.to_string(), and_use: false }),
            "buy" | "sell" | "equip" | "unequip" => Err("Say which weapon or piece of armour.".to_string()),
            other => Err(format!("'{}' isn't something to do with a weapon or armour.", other)),
        }
    }
}

/// Does it, with `gold` coins to spend. Returns what it cost (less than nothing if they were paid
/// for something) and what happened.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    let free = |text: String| (0, text);
    match ask.what.as_str() {
        "go" => gun_shop::go(world, unit_id, now).map(free),
        "leave" => gun_shop::leave(world, unit_id, now).map(free),
        "equip" => gun_shop::put_on(world, unit_id, &ask.item, now).map(free),
        "unequip" => gun_shop::take_off(world, unit_id, &ask.item, now).map(free),
        "sell" => gun_shop::sell(world, unit_id, &ask.item, now).map(|got| (got.cost, got.text)),
        "buy" => {
            let had: Vec<usize> = owned(world, unit_id);
            let got = gun_shop::buy(world, unit_id, &ask.item, gold, now)?;
            if ask.and_use {
                if let Some(new) = owned(world, unit_id).into_iter().find(|i| !had.contains(i)) {
                    if let Ok(on) = gun_shop::put_on(world, unit_id, gun_shop::STOCK[new].name, now) {
                        let bought = got.text.split_once(". ").map_or(got.text.as_str(), |(b, _)| b).to_string();
                        return Ok((got.cost, format!("{}. {}", bought, on)));
                    }
                }
            }
            Ok((got.cost, got.text))
        }
        other => Err(format!("'{}' isn't something to do at the gun shop.", other)),
    }
}

fn owned(world: &World, unit_id: u32) -> Vec<usize> {
    world.units.iter().find(|u| u.id == unit_id).map(|u| gun_shop::owned(u).into_iter().map(|o| o.0).collect()).unwrap_or_default()
}

/// What a line typed to a character wants of the shop.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Stock,
    /// What one thing costs (its place in the stock).
    Price(usize),
    Do(Ask),
}

/// Makes out what a line typed to a character wants of the shop ("buy a shotgun", "put your
/// helmet on", "show me Harry's guns"), if anything. As with the bar, this is how the game itself
/// follows such a line when there's no AI playing the character to do it.
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never", "take a bow"]) {
        return None;
    }
    let words = line.split_whitespace().count();
    let shop = has(&["gun shop", "gun store", "harry", "harrys", "hillbilly harrys", "price board", "armoury"]);
    let named = gun_shop::named_in(said);
    let thing = gun_shop::asks_for(said);
    let yours = has(&["your", "youre", "yourself", "carrying", "inventory", "pack"]);
    let ask = |what: &str, item: String| Some(Heard::Do(Ask { what: what.to_string(), item, and_use: false }));

    if has(&["what can you sell", "what can i sell", "what could you sell"]) {
        return Some(Heard::Stock);
    }
    if has(&["how much", "price of", "cost", "costs", "how many coins"]) {
        if let Some(i) = named {
            return Some(Heard::Price(i));
        }
    }
    // Selling theirs, and not "sell me a rifle" or "what does Harry sell?"
    if has(&["sell", "pawn", "trade in", "sell back"]) && !has(&["sell me", "what", "whats", "which", "does", "buy", "how much"])
        && (thing || has(&["everything"])) && words <= 14
    {
        return ask("sell", named.map_or_else(|| bar::plain(said), |i| gun_shop::STOCK[i].name.to_string()));
    }
    let many = has(&["guns", "weapons", "armour", "armor", "rifles", "shotguns", "handguns", "pistols", "shields", "helmets"]);
    if (shop || many) && !yours
        && (has(&["menu", "price", "prices", "price list", "price board", "catalog", "catalogue", "stock", "for sale", "list", "browse", "how much"])
            || (has(&["show me", "let me see", "see", "look at"]) && (many || has(&["sells", "has", "selling"])))
            || (has(&["what", "whats", "which"]) && (many || has(&["sell", "have", "selling", "sells", "has", "got"]))))
    {
        return Some(Heard::Stock);
    }
    if has(&["leave the gun shop", "leave the gun store", "out of the gun shop", "exit the gun shop", "leave harrys"]) {
        return ask("leave", String::new());
    }
    if thing && words <= 14 {
        let item = match named {
            Some(i) => gun_shop::STOCK[i].name.to_string(),
            None => bar::plain(said),
        };
        let away = has(&["take off", "put away", "put down", "holster", "unequip", "remove", "lower"])
            || (has(&["put", "take"]) && (line.ends_with(" away ") || line.ends_with(" off ")));
        let buy = has(&["buy", "purchase", "order", "want", "id like", "sell me"]) || (has(&["get", "grab", "pick up", "fetch"]) && !yours);
        let on = has(&["hold", "equip", "wield", "draw", "wear", "put on", "pull out", "take out", "get out", "use", "ready"])
            || (has(&["put", "get", "pull", "take"]) && (line.ends_with(" on ") || line.ends_with(" out ")))
            || (has(&["get", "grab", "fetch"]) && yours);
        if away && !buy {
            return ask("unequip", item);
        }
        if buy {
            return Some(Heard::Do(Ask { what: "buy".to_string(), item, and_use: on || has(&["put it on", "try it on"]) }));
        }
        if on {
            return ask("equip", item);
        }
        if named.is_some() && words <= 4 {
            return ask("buy", item);
        }
    }
    if has(&["to the gun shop", "to gun shop", "to the gun store", "into the gun shop", "in the gun shop", "visit the gun shop", "visit harry", "to harrys", "to see harry", "to hillbilly harrys"]) && words <= 8 {
        return ask("go", String::new());
    }
    None
}

/// Does what a line asks of the shop, if it's about the shop at all: what it cost and what came
/// of it.
pub fn answer(world: &mut World, unit_id: u32, said: &str, gold: i64, now: i64) -> Option<(i64, String)> {
    let heard = hear(said)?;
    gun_shop::shop_at(world)?;
    world.units.iter().find(|u| u.id == unit_id)?;
    Some(match heard {
        Heard::Stock => (0, "Here's what Harry sells. Click something to buy it: it goes in the inventory, to hold or put on whenever you like.".to_string()),
        Heard::Price(i) => {
            let g = &gun_shop::STOCK[i];
            (0, format!("Harry wants {} coins for the {} ({}), and gives {} for one.", g.price, g.name, does(g), gun_shop::gives(g)))
        }
        Heard::Do(ask) => act(world, unit_id, &ask, gold, now).unwrap_or_else(|why| (0, why)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let on = |what: &str, item: &str| Some(Heard::Do(Ask { what: what.into(), item: item.into(), and_use: false }));
        for (said, want) in [
            ("buy a shotgun", on("buy", "Sawmill Shotgun")),
            ("go to the gun shop and buy the pump shotgun", on("buy", "Quarry Pump Shotgun")),
            ("get me a Nephilim Slayer", on("buy", "Nephilim Slayer")),
            ("riot shield please", on("buy", "Riot Shield")),
            ("buy a gun", on("buy", "buy a gun")),
            ("get some armor", on("buy", "get some armor")),
            ("wear your bulletproof vest", on("equip", "Bulletproof Vest")),
            ("hold the revolver", on("equip", "Six-Shot Revolver")),
            ("get your rifle out", on("equip", "Ranch Hand Rifle")),
            ("put your steel helmet on", on("equip", "Steel Helmet")),
            ("put the gun away", on("unequip", "put the gun away")),
            ("take off your helmet", on("unequip", "take off your helmet")),
            ("holster your pistol", on("unequip", "Deputy's Pistol")),
            ("buy a hard hat and put it on", Some(Heard::Do(Ask { what: "buy".into(), item: "Quarry Hard Hat".into(), and_use: true }))),
            ("sell the shotgun", on("sell", "Sawmill Shotgun")),
            ("go to the gun shop and sell your helmet to Harry", on("sell", "go to the gun shop and sell your helmet to harry")),
            ("I want to sell my guns", on("sell", "i want to sell my guns")),
            ("sell all your weapons", on("sell", "sell all your weapons")),
            ("sell everything", on("sell", "sell everything")),
            ("sell me a shotgun", on("buy", "Sawmill Shotgun")),
            ("how much can I sell the crossbow for?", Some(Heard::Price(13))),
            ("what can I sell?", Some(Heard::Stock)),
            ("go to the gun shop", on("go", "")),
            ("leave the gun shop", on("leave", "")),
            ("show me the guns", Some(Heard::Stock)),
            ("what does Harry sell?", Some(Heard::Stock)),
            ("What weapons does Harry have?", Some(Heard::Stock)),
            ("show me the gun shop menu", Some(Heard::Stock)),
            ("what armour is for sale", Some(Heard::Stock)),
            ("how much is the crossbow?", Some(Heard::Price(13))),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "walk to the coffee shop", "say hi to Harry", "have a beer", "show me the menu", "buy a stout", "go to the quarry", "take a bow",
            "don't buy a gun", "get some wood", "pick up the axe", "how are you?", "go to the bar", "take a shot", "drink it", "get up", "what's on tap?", "don't sell your gun", "sell some wood",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
        // And what's the shop's isn't the bar's, or the other way about.
        for said in ["buy a shotgun", "show me the guns", "go to the gun shop", "wear your vest"] {
            assert_eq!(super::super::bar_view::hear(said), None, "{}", said);
        }
    }

    #[test]
    fn a_character_with_no_ai_can_still_arm_themselves() {
        const NOW: i64 = 1_700_000_000;
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let id = world.spawn_unit(worldbox_core::Race::Human, 100.5, 70.5, worldbox_core::Traits(worldbox_core::Traits::IMMORTAL)).unwrap();
        world.units.iter_mut().find(|u| u.id == id).unwrap().name = "Guest".into();
        let mut gold = 100;
        let mut tell = |world: &mut World, said: &str| {
            let (cost, text) = answer(world, id, said, gold, NOW).unwrap();
            gold -= cost;
            (text, gold)
        };
        let on = |world: &World| -> Vec<String> {
            let v = view(world, world.units.iter().find(|u| u.id == id).unwrap());
            v["owned"].as_array().unwrap().iter().filter(|o| o["on"] == json!(true)).map(|o| o["name"].as_str().unwrap().to_string()).collect()
        };
        let (text, left) = tell(&mut world, "buy a shotgun");
        assert_eq!(left, 60, "{text}");
        assert!(on(&world).is_empty(), "it's theirs to pick up when they like");
        assert!(tell(&mut world, "hold the shotgun").0.contains("+17 attack"));
        assert_eq!(on(&world), ["Sawmill Shotgun"]);
        let (text, left) = tell(&mut world, "buy a hard hat and wear it");
        assert_eq!((left, on(&world).len()), (48, 2), "{text}");
        assert!(text.contains("bought a Quarry Hard Hat for 12 coins") && text.contains("5% defence"), "{text}");
        assert_eq!(tell(&mut world, "buy a shotgun").1, 48, "one's enough");
        assert_eq!(tell(&mut world, "buy the Nephilim Slayer").1, 48, "can't afford it");
        tell(&mut world, "put the gun away");
        assert_eq!(on(&world), ["Quarry Hard Hat"]);
        tell(&mut world, "buy some armour");
        assert!(tell(&mut world, "put your armour on").0.contains("put on the armour"));
        let (text, left) = tell(&mut world, "sell the shotgun");
        assert!(text.contains("sold the Sawmill Shotgun to Harry for 20 coins"), "{text}");
        assert!(tell(&mut world, "sell your hard hat").1 == left + 6 && on(&world).iter().all(|n| n != "Quarry Hard Hat"));
        assert_eq!(answer(&mut world, id, "show me the guns", 0, NOW).unwrap().0, 0);
        assert!(answer(&mut world, id, "how are you?", 0, NOW).is_none());
    }
}
