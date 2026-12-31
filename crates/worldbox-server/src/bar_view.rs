//! The Loggers Bar as the page and an AI see it: the menu, how a character stands with it, and
//! the things that can be done there by name. Shared with the game's server-free mode (local.rs),
//! which keeps the coins in the browser instead.

use serde_json::{json, Value};
use worldbox_core::village::bar;
use worldbox_core::{daytime, format_hhmm, Unit, World};

/// Everything Larry sells, in menu order, with a picture each.
pub fn menu() -> Vec<Value> {
    bar::MENU
        .iter()
        .enumerate()
        .map(|(i, d)| {
            json!({ "name": d.name, "kind": d.kind, "price": d.price, "note": d.note,
                "icon": super::icons::icon_data_url(bar::drink_art(i)) })
        })
        .collect()
}

/// How a character stands with the bar right now (`now` in Unix seconds).
pub fn view(world: &World, u: &Unit, now: i64) -> Value {
    json!({
        "in_town": bar::bar_at(world).is_some(),
        "in_bar": bar::in_bar(world, u),
        "stool": u.seat.map(|s| s + 1),
        "stools_free": bar::stools_taken(world).iter().filter(|t| !**t).count(),
        "drinks": u.drinks,
        "state": bar::state(u),
        "passed_out": u.out_until != 0,
        "wakes_in_secs": if u.out_until != 0 { json!((u.out_until - now).max(0)) } else { Value::Null },
        "wakes_at": if u.out_until != 0 { json!(format_hhmm(daytime::minute_of_day(u.out_until * 1000))) } else { Value::Null },
        "carrying": bar::carried(u).iter().map(|&(i, n)| json!({ "name": bar::MENU[i].name, "qty": n })).collect::<Vec<_>>(),
        "drink_at": u.drink_at,
        "out_until": u.out_until,
        "last_drink": u.last_drink,
    })
}

/// Something to do at the bar.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "sit", "stand", "buy" (into the inventory), "drink" (one from there) or
    /// "order" (bought and drunk there and then).
    pub what: String,
    pub drink: String,
    pub qty: u16,
    /// Counted from 1, as people would.
    pub stool: Option<usize>,
}

impl Ask {
    /// What can be done with one drink from the menu board: "buy" it, or "drink" one they have.
    pub fn one(what: &str, drink: &str) -> Result<Self, String> {
        match what {
            "buy" | "drink" => Ok(Ask { what: what.to_string(), drink: drink.to_string(), qty: 1, stool: None }),
            other => Err(format!("'{}' isn't something to do with a drink.", other)),
        }
    }
}

/// Does it, with `gold` coins to spend. Returns what it cost and what happened.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    let free = |text: String| (0, text);
    match ask.what.as_str() {
        "go" => bar::go(world, unit_id, now).map(free),
        "sit" => match ask.stool {
            Some(0) => Err("The stools are numbered from 1.".to_string()),
            s => bar::sit(world, unit_id, s.map(|s| s - 1), now).map(free),
        },
        "leave" => bar::leave(world, unit_id, now).map(free),
        "stand" => bar::stand(world, unit_id, now).map(free),
        "drink" => bar::drink_carried(world, unit_id, &ask.drink, now).map(free),
        "order" | "buy" => bar::order(world, unit_id, &ask.drink, ask.qty, ask.what == "buy", gold, now).map(|o| (o.cost, o.text)),
        other => Err(format!("'{}' isn't something to do at the bar.", other)),
    }
}

/// What a line typed to a character wants of the bar.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Menu,
    /// How they are, after all that.
    HowDrunk,
    Do(Ask),
}

/// Makes out what a line typed to a character wants of the bar ("have a Quarry Stout", "get two
/// lagers to go", "show me the menu"), if anything. This is how the game itself follows such a
/// line when there's no AI playing the character to do it.
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never", "stop drinking", "no more", "not drink"]) {
        return None;
    }
    let ask = |what: &str| Ask { what: what.to_string(), qty: 1, ..Default::default() };
    let drinks_named = has(&["drinks", "beers", "wines", "cocktails", "spirits", "beer", "whiskeys"]);
    if has(&["menu", "drinks list", "drink list", "on tap"])
        || (has(&["what", "which", "whats"]) && (drinks_named || has(&["larry sell", "larry have", "larry selling", "to drink"])))
    {
        return Some(Heard::Menu);
    }
    if has(&["how drunk", "are you drunk", "how many drinks", "are you sober", "are you tipsy"]) {
        return Some(Heard::HowDrunk);
    }
    if has(&["get up", "stand up", "off the stool", "off your stool", "off that stool"]) {
        return Some(Heard::Do(ask("stand")));
    }
    if has(&["leave the bar", "leave the loggers bar", "leave the pub", "out of the bar", "exit the bar"]) {
        return Some(Heard::Do(ask("leave")));
    }

    let to_go = has(&["to take away", "takeaway", "take away", "takeout", "take out", "for the road", "for later", "in your pack", "in your inventory", "in the inventory", "to take with you", "to take with"])
        || line.match_indices(" to go ").any(|(i, _)| !line[i + 7..].starts_with("to ") && !line[i + 7..].starts_with("in "));
    let words: Vec<&str> = line.split_whitespace().collect();
    let count = words.iter().find_map(|w| {
        const NUMBERS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
        w.parse::<u16>().ok().or_else(|| NUMBERS.iter().position(|n| n == w).map(|n| n as u16 + 1)).or((*w == "couple").then_some(2))
    });
    let wants = has(&[
        "drink", "have", "order", "buy", "get", "grab", "want", "fetch", "pour", "take", "try", "down", "sip", "chug", "ask for", "pick up", "id like", "treat yourself",
    ]);
    let named = bar::named_in(said);
    let another = has(&["another", "one more"]);
    let the_same = has(&["have another", "get another", "drink another", "order another", "another one", "another round", "same again", "have one more", "get one more", "refill"])
        || matches!(line.trim(), "another" | "another please" | "one more" | "one more please");
    const SORTS: [&str; 17] = [
        "beer", "beers", "pint", "pints", "ale", "ales", "cider", "ciders", "wine", "bubbly", "champagne", "whiskey", "whisky", "cocktail", "cocktails", "shot", "shots",
    ];
    let sort = words.iter().find(|w| SORTS.contains(w)).copied();
    let a_drink = has(&["a drink", "drinks", "some drinks", "another drink", "booze", "something to drink", "drink something", "drink anything", "drink up", "a drinks"])
        || line.trim() == "drink" || line.trim().ends_with(" drink");
    let drink = match (named, sort) {
        (Some(d), _) if wants || another || to_go || words.len() <= 4 => Some(bar::MENU[d].name.to_string()),
        (_, Some(s)) if wants || another || to_go || words.len() <= 3 => Some(s.to_string()),
        _ if a_drink && (wants || to_go) => Some("drink".to_string()),
        _ if the_same && words.len() <= 6 => Some("another".to_string()),
        _ => None,
    };
    if let Some(drink) = drink {
        // "Get a stout" puts one in the inventory; "have a stout" gets it down them.
        let noun_after = ["a", "another", "the", "some", "to", "that", "more", "one", "two", "three", "me", "you"];
        let to_drink = has(&["have", "try", "down", "sip", "chug", "treat yourself"])
            || words.iter().enumerate().any(|(i, w)| *w == "drink" && (i == 0 || !noun_after.contains(&words[i - 1])));
        let to_buy = has(&["order", "buy", "get", "grab", "fetch", "pick up"]);
        let own = has(&[
            "from your pack", "in your pack", "from the pack", "from your inventory", "in your inventory", "from the inventory", "youre carrying", "you bought", "from your bag",
        ]);
        let what = if to_drink && own {
            "drink"
        } else if to_go || (to_buy && !to_drink) {
            "buy"
        } else {
            "order"
        };
        return Some(Heard::Do(Ask { drink, qty: count.unwrap_or(1).max(1), ..ask(what) }));
    }

    if has(&["drink it", "drink that", "drink this", "drink them", "drink one", "drink yours"]) {
        return Some(Heard::Do(ask("drink")));
    }

    let stool = has(&["stool", "bar stool", "barstool"]);
    if (has(&["sit", "seat", "take", "sit down"]) && (stool || has(&["bar", "counter"]))) || line.trim() == "sit down" {
        return Some(Heard::Do(Ask { stool: if stool { count.map(|n| n as usize) } else { None }, ..ask("sit") }));
    }
    if has(&["to the bar", "to the loggers bar", "to loggers bar", "to the pub", "into the bar", "in the bar", "visit the bar", "to larrys", "to larrys bar"]) && words.len() <= 8 {
        return Some(Heard::Do(ask("go")));
    }
    None
}

/// What came of a line typed to a character with no AI.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub cost: i64,
    pub text: String,
}

/// Does what a line asks of the bar, if it's about the bar at all, and says what came of it.
pub fn answer(world: &mut World, unit_id: u32, said: &str, gold: i64, now: i64) -> Option<Answer> {
    let heard = hear(said)?;
    let u = world.units.iter().find(|u| u.id == unit_id)?;
    bar::bar_at(world)?;
    let (name, last) = (u.name.clone(), u.last_drink);
    let say = |text: String| Some(Answer { cost: 0, text });
    let mut ask = match heard {
        Heard::Menu => return say("Here's Larry's menu. Click a drink to buy it: it goes in the inventory, to drink whenever you like.".to_string()),
        Heard::HowDrunk => {
            return say(match bar::cant_move(u, now) {
                Some(out) => out,
                None if u.drinks == 0 => format!("{} is sober.", name),
                None => format!("{} is {}, {} drink{} in.", name, bar::state(u), u.drinks, if u.drinks == 1 { "" } else { "s" }),
            })
        }
        Heard::Do(ask) => ask,
    };
    if ask.drink == "another" {
        ask.drink = if last > 0 { bar::MENU[(last as usize - 1).min(bar::MENU.len() - 1)].name } else { "drink" }.to_string();
    }
    // What they've already got comes first, unless they're sent to the bar for it.
    let line = format!(" {} ", bar::plain(said));
    let from_pack = ask.what == "order" && !line.contains(" bar ") && !line.contains(" larry ") && bar::carrying(u, &ask.drink).is_some();
    if from_pack {
        ask.what = "drink".to_string();
    }
    let times = if matches!(ask.what.as_str(), "order" | "drink") { ask.qty.min(bar::LIMIT as u16 + 1) } else { 1 };
    let (mut cost, mut had, mut text) = (0, 0, String::new());
    while had < times {
        match act(world, unit_id, &ask, gold - cost, now) {
            Ok((c, t)) => {
                cost += c;
                had += 1;
                text = t;
                // The same again, if any would do
                if let Some(d) = world.units.iter().find(|u| u.id == unit_id).filter(|u| u.last_drink > 0) {
                    ask.drink = bar::MENU[d.last_drink as usize - 1].name.to_string();
                }
            }
            Err(e) if had == 0 => return say(e),
            // The pack's empty: the rest come from Larry
            Err(_) if from_pack && ask.what == "drink" => {
                ask.what = "order".to_string();
                continue;
            }
            // They've had some; say why there weren't more, unless it's that they're on the floor
            Err(e) => {
                if !world.units.iter().any(|u| u.id == unit_id && u.is_out()) {
                    text = format!("{} {}", text, e);
                }
                break;
            }
        }
    }
    if had > 1 {
        let after = text.split_once(". ").map_or("", |(_, after)| after);
        let paid = if cost > 0 { format!(" for {} coins", cost) } else { String::new() };
        text = format!("{} drank {} of {}{}. {}", name, had, ask.drink, paid, after);
    }
    Some(Answer { cost, text })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let order = |what: &str, drink: &str, qty: u16| Some(Heard::Do(Ask { what: what.into(), drink: drink.into(), qty, stool: None }));
        for (said, want) in [
            ("Have a Quarry Stout", order("order", "Quarry Stout", 1)),
            ("quarry stout please", order("order", "Quarry Stout", 1)),
            ("drink a beer", order("order", "beer", 1)),
            ("go to the bar and have a beer", order("order", "beer", 1)),
            ("go have a drink", order("order", "drink", 1)),
            ("get three lagers", order("buy", "Loggers Lager", 3)),
            ("Buy 2 Loggers Lagers to go!", order("buy", "Loggers Lager", 2)),
            ("get a stout for the road", order("buy", "Quarry Stout", 1)),
            ("buy a stout and drink it", order("order", "Quarry Stout", 1)),
            ("get yourself a drink", order("buy", "drink", 1)),
            ("go to the bar and drink a stout", order("order", "Quarry Stout", 1)),
            ("drink it", order("drink", "", 1)),
            ("drink the stout in your inventory", order("drink", "Quarry Stout", 1)),
            ("I want you to go to the bar and order a martini", order("buy", "Midnight Martini", 1)),
            ("try Larry's mystery jug", order("order", "Larry's Mystery Jug", 1)),
            ("have another", order("order", "another", 1)),
            ("another beer", order("order", "beer", 1)),
            ("drink the stout from your pack", order("drink", "Quarry Stout", 1)),
            ("get an old fashioned", order("buy", "Lucky Bend Old Fashioned", 1)),
            ("Show me the menu", Some(Heard::Menu)),
            ("can I see the menu?", Some(Heard::Menu)),
            ("what drinks does Larry have?", Some(Heard::Menu)),
            ("What's on tap?", Some(Heard::Menu)),
            ("how drunk are you?", Some(Heard::HowDrunk)),
            ("get up", order("stand", "", 1)),
            ("sit at the bar", order("sit", "", 1)),
            ("go to the bar", order("go", "", 1)),
            ("leave the bar", order("leave", "", 1)),
            ("sit on stool 3", Some(Heard::Do(Ask { what: "sit".into(), drink: "".into(), qty: 1, stool: Some(3) }))),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "walk to the coffee shop", "say hi to Larry", "go chop some wood", "don't drink any more beer", "go to the quarry", "go to river bend",
            "how are you?", "go to the redwood grove", "meet me at the orchard", "go to town hall", "take a walk by the coast", "get some wood",
            "pick up the axe", "go to the sawmill", "say hi again", "say it one more time", "give them another hug", "find the barn", "have a look at the crater", "go to Hop Fields",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
    }

    #[test]
    fn a_character_with_no_ai_can_still_get_a_round_in() {
        const NOW: i64 = 1_700_000_000;
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let id = world.spawn_unit(worldbox_core::Race::Human, 100.5, 70.5, worldbox_core::Traits(worldbox_core::Traits::IMMORTAL)).unwrap();
        world.units.iter_mut().find(|u| u.id == id).unwrap().name = "Guest".into();
        let mut gold = 100;
        let mut tell = |world: &mut World, said: &str| {
            let a = answer(world, id, said, gold, NOW);
            gold -= a.as_ref().map_or(0, |a| a.cost);
            (a.map(|a| a.text), gold)
        };
        assert_eq!(tell(&mut world, "go chop some wood"), (None, 100));
        let (text, left) = tell(&mut world, "have a stout");
        assert!(text.unwrap().starts_with("Guest drank one Quarry Stout for 5 coins."));
        assert_eq!(left, 95);
        let at = |world: &World| world.units.iter().find(|u| u.id == id).map(|u| (bar::in_bar(world, u), u.seat.is_some(), u.drinks)).unwrap();
        assert_eq!(at(&world), (true, true, 1));
        assert_eq!(tell(&mut world, "drink two more beers").1, 95 - 2 * bar::MENU[world.units.iter().find(|u| u.id == id).unwrap().last_drink as usize - 1].price);
        let (text, _) = tell(&mut world, "how drunk are you?");
        assert_eq!(text.as_deref(), Some("Guest is tipsy drunk, 3 drinks in."));
        let before = tell(&mut world, "show me the menu").1;
        assert_eq!(tell(&mut world, "get 2 lagers").1, before - 6);
        tell(&mut world, "leave the bar");
        assert_eq!(at(&world), (false, false, 3));
        // Out in the street it's the ones in the pack that go down
        assert_eq!(tell(&mut world, "drink a lager").1, before - 6);
        assert_eq!(at(&world), (false, false, 4));
        // ... and in the bar too, if there's one in the pack already
        tell(&mut world, "go to the bar");
        let before = tell(&mut world, "get 1 lager").1;
        assert_eq!(tell(&mut world, "drink a lager").1, before);
        assert_eq!(at(&world), (true, true, 5));
        tell(&mut world, "leave the bar");
        assert!(tell(&mut world, "have a Nephilim Negroni").0.unwrap().contains("13 coins"));
        let (text, _) = tell(&mut world, "drink nine lagers");
        assert!(text.unwrap().contains("passed out"));
        assert!(tell(&mut world, "have a beer").0.unwrap().contains("can't do anything"));
    }
}
