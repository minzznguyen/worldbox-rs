//! Stowaway Storage as the page and an AI see it: the lockers there are to rent, and what's in a
//! character's own. Shared with the game's server-free mode (local.rs), like `shop_view`.
//!
//! What's in a locker is only ever shown to whoever rents it.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::storage::{self, SIZES};
use worldbox_core::village::{bank, bar, land};
use worldbox_core::{CustomItem, Unit, World};

use super::{bank_view, home_view};

pub const BOARD_LINE: &str = "Here are the lockers at Stowaway Storage, and what they cost a month.";

/// How a character stands at the storage place (`town` is the world it's in): what there is to rent,
/// what they've got, and what's in it.
pub fn view(town: &World, u: &Unit, who: &str, now: i64) -> Value {
    let show = |it: &CustomItem| json!({ "id": it.id, "name": it.name, "qty": it.qty, "description": it.description, "rarity": it.rarity.as_str(), "rarity_label": it.rarity.label(), "icon": super::icons::icon_data_url(&it.art) });
    let own = storage::locker_of(town, who);
    json!({
        "in_shop": storage::in_shop(town, u),
        "keeper": storage::KEEPER,
        "month_days": storage::MONTH_DAYS,
        "month_secs": storage::MONTH_SECS,
        "free": (storage::LOCKERS as usize - 1).saturating_sub(town.storage.lockers.len()),
        "sizes": SIZES.iter().map(|s| json!({ "name": s.name, "holds": s.holds, "rent": s.rent, "note": s.note })).collect::<Vec<_>>(),
        "locker": own.map(|l| {
            let months = l.months_paid(now);
            json!({
                "no": l.no, "size": l.size().name, "holds": l.size().holds, "rent": l.size().rent, "used": l.things.len(), "until": l.until,
                "left": storage::town_time(l.until - now), "months_paid": months, "can_pay": (storage::MOST_MONTHS - months).max(0),
                "things": l.things.iter().map(show).collect::<Vec<_>>(),
            })
        }),
        // (Moving to another size: what it'd cost now, for what's paid already.)
        "moves": own.map(|l| SIZES.iter().map(|s| (s.rent - l.size().rent).max(0) * l.months_paid(now).max(1)).collect::<Vec<_>>()),
        "carrying": own.map(|_| u.custom_items.iter().map(|it| {
            let mut v = show(it);
            v["in_use"] = json!(u.held_item_id == Some(it.id) || u.worn.contains(&it.id));
            v
        }).collect::<Vec<_>>()),
    })
}

/// Something to do at the storage place.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "rent" (or move to another size), "pay" (months ahead), "store", "fetch" or
    /// "give_up".
    pub what: String,
    /// Which size to rent, by its name.
    pub size: String,
    /// The thing to put in or take out.
    pub item: String,
    /// How many of it (0 for all), or how many months.
    pub qty: u16,
}

impl Ask {
    /// One out of what the page or an AI sends: `size`, `item` and `quantity`, or `months`.
    pub fn from(what: &str, v: &Value) -> Result<Self, String> {
        let text = |keys: &[&str]| -> String {
            keys.iter().filter_map(|k| v.get(*k)).find(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.chars().take(120).collect())).unwrap_or_default().trim().to_string()
        };
        let count = |said: &str, none: u16| -> Result<u16, String> {
            let line = bar::plain(&said.replace([',', '_'], ""));
            match line.as_str() {
                "" => Ok(none),
                "all" | "everything" => Ok(0),
                _ if said.starts_with('-') || said.contains('.') => Err("Say how many, in whole numbers.".to_string()),
                _ => bank_view::number(&line.split(' ').collect::<Vec<_>>()).filter(|n| n.0 > 0).map(|n| n.0.min(u16::MAX as i64) as u16).ok_or_else(|| "Say how many, in whole numbers.".to_string()),
            }
        };
        let mut ask = Ask { what: what.to_string(), item: text(&["item", "thing"]), size: text(&["size", "locker"]), ..Default::default() };
        match what {
            "go" | "leave" | "give_up" => {}
            "rent" => {
                if storage::size_in(&ask.size).is_none() {
                    return Err("Say which size: small, medium or large.".to_string());
                }
            }
            "pay" => {
                ask.qty = count(&text(&["months", "quantity", "amount"]), 1)?;
                if ask.qty == 0 {
                    return Err("Say how many months to pay for.".to_string());
                }
            }
            "store" | "fetch" => {
                ask.qty = count(&text(&["quantity", "qty", "amount"]), 0)?;
                if ask.item.is_empty() {
                    return Err(if what == "store" { "Say what to put in the locker." } else { "Say what to take out of the locker." }.to_string());
                }
            }
            other => return Err(format!("'{other}' isn't something to do at {}.", storage::SHOP)),
        }
        Ok(ask)
    }
}

/// Does it, with `gold` in their pocket: what it cost, and what happened.
pub fn act(world: &mut World, unit_id: u32, who: &str, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    let deal = match ask.what.as_str() {
        "go" => storage::go(world, unit_id, now).map(just),
        "leave" => storage::leave(world, unit_id, now).map(just),
        "rent" => storage::rent(world, unit_id, who, storage::size_in(&ask.size).unwrap_or(usize::MAX), gold, now),
        "pay" => storage::pay_ahead(world, unit_id, who, ask.qty as i64, gold, now),
        "give_up" => storage::give_up(world, unit_id, who, now),
        "store" | "fetch" if is_money(&ask.item) => Err(format!("Lou's lockers are for things, not money. {} looks after coins, at the bank.", bank::KEEPER)),
        "store" => storage::store(world, unit_id, who, &ask.item, ask.qty, now),
        "fetch" => storage::take(world, unit_id, who, &ask.item, ask.qty, now),
        other => Err(format!("'{other}' isn't something to do at {}.", storage::SHOP)),
    }?;
    Ok((deal.coins, deal.text))
}

fn just(text: String) -> land::Deal {
    land::Deal { text, ..Default::default() }
}

fn is_money(item: &str) -> bool {
    bar::plain(item).split(' ').any(|w| matches!(w, "coin" | "coins" | "gem" | "gems" | "money" | "cash"))
}

/// What a line typed to a character wants of the storage place.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Board,
    Do(Ask),
}

/// Makes out what a line typed to a character wants of the storage place ("rent a small locker", "put
/// the shotgun in my locker", "pay 3 months on my locker"), if anything. `owns` is for somebody with
/// a house, whose "storage" is the chest in it. As with the bar, this is how the game itself follows
/// such a line when there's no AI playing the character.
pub fn hear(said: &str, owns: bool) -> Option<Heard> {
    // (The storage place isn't to place anything.)
    let line = format!(" {} ", bar::plain(said)).replace(" storage place ", " storage facility ");
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() > 24 || has(&["dont", "do not", "never", "auction", "bid", "build", "sell", "how do i", "how to", "say", "tell"]) {
        return None;
    }
    let paying = has(&["pay", "paid", "due", "owe", "owed"]);
    let there = has(&["storage unit", "storage units", "storage facility", "storage place", "storage locker", "storage lockers", "storage company", "storage space", "public storage", "stowaway storage", "stowaway", "the storage", "self storage"]);
    let about = there || has(&["locker", "lockers", "locker lou"]) || paying && has(&["rent"]) && words.len() <= 8 || !owns && has(&["storage"]);
    if !about || owns && !has(&["locker", "lockers"]) && has(&["chest", "storage chest", "at home", "my house"]) {
        return None;
    }
    let ask = |what: &str| Ask { what: what.to_string(), ..Default::default() };
    let asking = has(&["what", "whats", "which", "how much", "how many", "how long", "when", "whens", "show", "see", "look", "look in", "look inside", "check", "open", "list", "is", "are"]);
    if asking {
        return Some(Heard::Board);
    }
    if has(&["give up", "giving up", "cancel", "close", "stop renting", "stop paying", "get rid of", "hand back", "give back", "quit", "end"]) {
        return Some(Heard::Do(ask("give_up")));
    }
    if has(&["pay", "prepay", "extend", "renew"]) {
        let months = bank_view::number(&words).filter(|(_, next)| matches!(next.as_str(), "month" | "months" | "more" | "extra")).map_or(1, |n| n.0);
        return Some(Heard::Do(Ask { qty: months.clamp(1, 1000) as u16, ..ask("pay") }));
    }
    let into = has(&["put", "store", "stash", "stow", "keep", "leave", "lock", "hide", "deposit", "place", "drop", "move", "stick"]);
    let out = has(&["take", "get", "fetch", "grab", "pull", "bring", "remove", "collect"]) && has(&["out", "from", "off"]) || has(&["withdraw", "empty"]);
    let size = storage::size_in(&line).map(|s| SIZES[s].name.to_string());
    let renting = has(&["rent", "renting", "hire", "lease", "upgrade", "downgrade", "switch", "change", "swap", "buy", "want", "need", "id like"]) || has(&["get", "move"]) && !out && (size.is_some() || has(&["get a locker", "get me a locker", "get a storage unit", "bigger", "smaller"]));
    if renting && !out && !has(&["put", "store", "stash", "stow"]) {
        return Some(size.map_or(Heard::Board, |size| Heard::Do(Ask { size, ..ask("rent") })));
    }
    if out || into {
        let what = if out && !(into && !has(&["out", "from"])) { "fetch" } else { "store" };
        if has(&["empty"]) {
            return Some(Heard::Do(Ask { item: "everything".to_string(), ..ask("fetch") }));
        }
        let (item, qty) = home_view::thing_in(&words)?;
        if item.is_empty() || matches!(item.as_str(), "locker" | "storage" | "storage unit") {
            return Some(Heard::Board);
        }
        return Some(Heard::Do(Ask { item, qty, ..ask(what) }));
    }
    if words.len() <= 10 && (has(&["go", "walk", "head", "visit", "run"]) && (there || has(&["the lockers", "my locker", "your locker", "lou", "storage"]))) {
        return Some(Heard::Do(ask("go")));
    }
    (words.len() <= 3).then_some(Heard::Board)
}

/// Does what a line asks of the storage place, if it's about that at all: what it cost and what came
/// of it.
pub fn answer(world: &mut World, unit_id: u32, who: &str, said: &str, owns: bool, gold: i64, now: i64) -> Option<(i64, String)> {
    let heard = hear(said, owns)?;
    world.units.iter().find(|u| u.id == unit_id)?;
    Some(match heard {
        Heard::Board => (0, BOARD_LINE.to_string()),
        Heard::Do(ask) => act(world, unit_id, who, &ask, gold, now).unwrap_or_else(|why| (0, why)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let act = |what: &str| Some(Heard::Do(Ask { what: what.into(), ..Default::default() }));
        let rent = |size: &str| Some(Heard::Do(Ask { what: "rent".into(), size: size.into(), ..Default::default() }));
        let pay = |qty: u16| Some(Heard::Do(Ask { what: "pay".into(), qty, ..Default::default() }));
        let thing = |what: &str, item: &str, qty: u16| Some(Heard::Do(Ask { what: what.into(), item: item.into(), qty, ..Default::default() }));
        for (said, want) in [
            ("rent a small locker", rent("Small")),
            ("Can you rent me a big storage unit please", rent("Large")),
            ("I want a medium locker", rent("Medium")),
            ("get a large locker at the storage place", rent("Large")),
            ("upgrade my locker to a large one", rent("Large")),
            ("rent a locker", Some(Heard::Board)),
            ("rent a storage unit", Some(Heard::Board)),
            ("get a bigger locker", Some(Heard::Board)),
            ("how much is a locker?", Some(Heard::Board)),
            ("what's in my locker", Some(Heard::Board)),
            ("open my locker", Some(Heard::Board)),
            ("when is my locker rent due", Some(Heard::Board)),
            ("lockers", Some(Heard::Board)),
            ("pay my locker rent", pay(1)),
            ("pay the rent", pay(1)),
            ("pay 3 months on my locker", pay(3)),
            ("pay for two more months on my storage unit", pay(2)),
            ("put everything in the storage place", thing("store", "everything", 0)),
            ("put the shotgun in my locker", thing("store", "shotgun", 0)),
            ("store 3 apples in the locker", thing("store", "apples", 3)),
            ("go to the storage place and put everything in my locker", thing("store", "everything", 0)),
            ("leave the lantern at the storage facility", thing("store", "lantern", 0)),
            ("take the shotgun out of my locker", thing("fetch", "shotgun", 0)),
            ("get 2 hams from my storage unit", thing("fetch", "hams", 2)),
            ("get everything out of my locker", thing("fetch", "everything", 0)),
            ("empty my locker", thing("fetch", "everything", 0)),
            ("give up my locker", act("give_up")),
            ("cancel my storage unit", act("give_up")),
            ("go to the storage facility", act("go")),
        ] {
            assert_eq!(hear(said, true), want, "{said}");
        }
        // Somebody with a house keeps things in the chest there; somebody without hasn't anywhere else.
        assert_eq!(hear("open my storage", true), None);
        assert_eq!(hear("open my storage", false), Some(Heard::Board));
        for said in [
            "put the shotgun in the chest", "store my shotgun", "go to the bank", "lock my house", "buy a car", "rent", "how are you?", "auction the things in my locker", "put 50 coins in the bank", "pay back my loan",
            "take off your hat", "go to the general store", "go to bed",
        ] {
            assert_eq!(hear(said, true), None, "{said}");
        }
    }

    #[test]
    fn asks_come_out_of_what_is_sent() {
        let ask = |what: &str, v: Value| Ask::from(what, &v);
        assert_eq!(ask("rent", json!({ "size": "large" })).unwrap().size, "large");
        assert!(ask("rent", json!({ "size": "roomy" })).is_err());
        assert_eq!(ask("pay", json!({ "months": "3" })).unwrap().qty, 3);
        assert_eq!(ask("pay", json!({})).unwrap().qty, 1);
        assert!(ask("pay", json!({ "months": -2 })).is_err());
        assert_eq!(ask("store", json!({ "item": 12, "quantity": 4 })).unwrap(), Ask { what: "store".into(), item: "12".into(), qty: 4, ..Default::default() });
        assert_eq!(ask("fetch", json!({ "item": "ham", "quantity": "all" })).unwrap().qty, 0);
        assert!(ask("store", json!({})).is_err());
        assert!(ask("steal", json!({})).is_err());
    }
}
