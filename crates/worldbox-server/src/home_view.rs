//! Being at home as the page and an AI see it: what's in the safe and the chest of a character's own
//! houses, and what there is to do in the house they're in. Shared with the game's server-free mode
//! (local.rs), like `shop_view`.
//!
//! What's put away is kept with the character it's put away by (`sheet["home"]`), and only ever
//! shown as theirs.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::at_home::{self, Kept};
use worldbox_core::village::{bar, car_lot, land, music, walls};
use worldbox_core::{CustomItem, ItemRarity, Unit, World};

use super::bank_view;

/// How they're written down with the character, and read back.
pub fn save(all: &[Kept]) -> Value {
    json!(all
        .iter()
        .filter(|k| !k.is_empty())
        .map(|k| json!({ "lot": k.lot, "coins": k.coins, "gems": k.gems, "things": k.things.iter().map(written).collect::<Vec<_>>() }))
        .collect::<Vec<_>>())
}

fn written(it: &CustomItem) -> Value {
    json!({
        "id": it.id, "name": it.name, "category": it.category, "description": it.description, "qty": it.qty, "art": it.art, "hold": it.hold_style,
        "frames": it.anim_frames, "fps": it.anim_fps, "motion": it.anim_motion, "rarity": it.rarity.as_str(),
    })
}

pub fn load(v: &Value) -> Vec<Kept> {
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0).max(0);
    let list = |v: &Value, k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    v.as_array()
        .into_iter()
        .flatten()
        .map(|k| Kept {
            lot: n(k, "lot").min(u16::MAX as i64) as u16,
            coins: n(k, "coins"),
            gems: n(k, "gems"),
            things: list(k, "things").iter().enumerate().filter_map(|(i, v)| read(i, v)).collect(),
        })
        .filter(|k| !k.is_empty())
        .collect()
}

fn read(i: usize, v: &Value) -> Option<CustomItem> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
    let art = s("art");
    if s("name").is_empty() || worldbox_core::validate_creation_art(&art, false).is_err() {
        return None;
    }
    let id = if n("id") > 0 { n("id") as u32 } else { i as u32 + 1 };
    let name = s("name");
    let category = s("category");
    let hold_style = s("hold");
    let rarity = ItemRarity::from_str_loose(&s("rarity")).unwrap_or(ItemRarity::Common);
    let abilities = worldbox_core::combat::assign_weapon_abilities(&name, &category, &hold_style, rarity, id as u64);
    Some(CustomItem {
        id,
        name,
        category,
        description: s("description"),
        qty: n("qty").clamp(1, 64) as u16,
        art,
        hold_style,
        anim_frames: v.get("frames").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect(),
        anim_fps: n("fps").min(8) as u8,
        anim_motion: Some(s("motion")).filter(|m| !m.is_empty()).unwrap_or_else(|| "none".to_string()),
        rarity,
        abilities,
    })
}

/// How a character stands at home: the house they're in, if somebody had it built, and what there is
/// to do in it; and what's put away in each of their own.
pub fn view(world: &World, u: &Unit, who: &str, kept: &[Kept], now: i64) -> Value {
    let here = at_home::house_in(world, u);
    let own: Vec<Value> = at_home::houses(world, who, now)
        .map(|h| {
            let none = Kept::default();
            let (p, k) = (h.at(), at_home::kept_at(kept, h.plot).unwrap_or(&none));
            json!({
                "code": h.plot, "name": h.home.as_ref().map(|o| &o.name), "address": p.address(), "area": p.area(), "inside": here.as_ref().is_some_and(|o| o.0.code == h.plot), "up": h.up,
                "coins": k.coins, "gems": k.gems, "slots": at_home::plan_at(world, h.plot).map_or(0, |p| p.keeps), "used": k.things.len(),
                "locked": h.locked, "garage": at_home::plan_at(world, h.plot).map_or(0, |p| p.garage.len()), "cars": h.cars().into_iter().map(|i| car_lot::STOCK[i].name).collect::<Vec<_>>(),
                "walls": walls::on_the_walls(h).into_iter().map(|(p, it)| json!({ "peg": p.no, "room": p.room, "name": it.name, "description": it.description, "rarity": it.rarity.as_str(), "rarity_label": it.rarity.label(), "icon": super::icons::icon_data_url(&it.art) })).collect::<Vec<_>>(),
                "rooms": h.home.as_ref().map_or(Vec::new(), |o| walls::rooms(o.plan as usize)), "pegs": h.home.as_ref().map_or(0, |o| walls::pegs(o.plan as usize).len()),
                "things": k.things.iter().map(|it| json!({ "id": it.id, "name": it.name, "qty": it.qty, "description": it.description, "rarity": it.rarity.as_str(), "rarity_label": it.rarity.label(), "icon": super::icons::icon_data_url(&it.art) })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "here": here.map(|(p, name)| json!({
            "name": name, "lot": p.code, "yours": own.iter().any(|o| o["code"] == json!(p.code)),
            "to_do": at_home::to_do_here(world, u).iter().map(|w| json!({ "with": w.with, "label": w.label })).collect::<Vec<_>>(),
        })),
        "carrying": if own.is_empty() { json!([]) } else {
            json!(u.custom_items.iter().map(|it| json!({
                "id": it.id, "name": it.name, "qty": it.qty, "description": it.description, "rarity": it.rarity.as_str(), "rarity_label": it.rarity.label(), "icon": super::icons::icon_data_url(&it.art),
                "in_use": u.held_item_id == Some(it.id) || u.worn.contains(&it.id),
            })).collect::<Vec<_>>())
        },
        "houses": own,
    })
}

/// Something to do at home.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "put" or "take" (coins or gems, in or out of the safe), "store" or "fetch" (things, in or out
    /// of the chest), "hang" or "unhang" (things, up on a wall or down off it), "use" (the furniture),
    /// or "lock" or "unlock" (the front door).
    pub what: String,
    /// Which house, in words or as "#" and its lot's code; nothing for the one they're in, or their
    /// best. [`Ask::at`] makes it out.
    pub house: String,
    pub lot: Option<u16>,
    /// The thing to put away or get out, or the furniture to use.
    pub item: String,
    /// How many of it; 0 for all there are.
    pub qty: u16,
    /// How many coins or gems; `None` for all.
    pub amount: Option<i64>,
    pub gems: bool,
    /// What to cook, or to play on the piano.
    pub food: String,
    /// Where on the walls: "over the fireplace", "in the bedroom".
    pub place: String,
}

impl Ask {
    /// One out of what the page or an AI sends: `item` and `quantity`, or `amount` and `currency`,
    /// and `house` if they have several.
    pub fn from(what: &str, v: &Value) -> Result<Self, String> {
        let text = |keys: &[&str]| -> String {
            keys.iter().filter_map(|k| v.get(*k)).find(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.chars().take(120).collect())).unwrap_or_default().trim().to_string()
        };
        // ("500", "1,000 coins", "10k", or "all")
        let count = |said: &str| -> Result<Option<i64>, String> {
            let line = bar::plain(&said.replace([',', '_'], ""));
            match line.as_str() {
                "" | "all" | "everything" | "all of it" | "all of them" => Ok(None),
                _ if said.trim_start().starts_with('-') || said.contains('.') => Err("Say how many, in whole numbers.".to_string()),
                _ => bank_view::number(&line.split(' ').collect::<Vec<_>>()).map(|n| Some(n.0)).ok_or_else(|| "Say how many, in whole numbers.".to_string()),
            }
        };
        let mut ask = Ask { what: what.to_string(), house: text(&["house", "lot", "at"]), item: text(&["item", "thing", "furniture"]), food: text(&["food", "tune", "song"]), place: text(&["place", "wall", "room"]), ..Default::default() };
        match what {
            "put" | "take" => {
                let amount = text(&["amount", "coins", "quantity"]);
                ask.amount = count(&amount)?;
                let said = bar::plain(&format!("{} {amount} {}", text(&["currency"]), ask.item));
                ask.gems = v.get("gems").and_then(Value::as_bool).unwrap_or_else(|| said.split(' ').any(|w| matches!(w, "gem" | "gems")));
            }
            "store" | "fetch" => {
                ask.qty = match count(&text(&["quantity", "qty", "amount"]))? {
                    Some(n) if n <= 0 => return Err("Say how many.".to_string()),
                    n => n.unwrap_or(0).min(u16::MAX as i64) as u16,
                };
                if ask.item.is_empty() {
                    return Err(if what == "store" { "Say what to put in the chest." } else { "Say what to take out of the chest." }.to_string());
                }
            }
            "hang" | "unhang" => {
                if ask.item.is_empty() {
                    return Err(if what == "hang" { "Say what to hang up." } else { "Say what to take down." }.to_string());
                }
            }
            "use" => {
                if at_home::use_of(&ask.item).is_none() && at_home::use_in(&ask.item).is_none() {
                    return Err(format!("There's no doing anything with '{}' at home. There's {}.", ask.item, at_home::USES.iter().map(|u| u.with).filter(|w| *w != "chest").collect::<Vec<_>>().join(", ")));
                }
            }
            "lock" | "unlock" => {}
            other => return Err(format!("'{other}' isn't something to do at home.")),
        }
        Ok(ask)
    }

    /// Whether it's only the turn of a key, which they needn't be there for.
    pub fn is_key(&self) -> bool {
        matches!(self.what.as_str(), "lock" | "unlock")
    }

    /// The same with which house it is made out: one of their own, or for the furniture, whichever
    /// one they're in.
    pub fn at(mut self, world: &World, unit_id: u32, who: &str, now: i64) -> Result<Self, String> {
        let inside = world.units.iter().find(|u| u.id == unit_id).is_some_and(|u| at_home::house_in(world, u).is_some());
        if self.what == "use" && inside && self.house.is_empty() {
            return Ok(self);
        }
        self.lot = Some(at_home::which(world, unit_id, who, &self.house, now)?);
        Ok(self)
    }
}

/// Does it, with `coins` and `gems` in their pocket: what left it of each, and what happened.
#[allow(clippy::too_many_arguments)]
pub fn act(world: &mut World, unit_id: u32, who: &str, kept: &mut Vec<Kept>, ask: &Ask, coins: i64, gems: i64, now: i64) -> Result<land::Deal, String> {
    let just = |text: String| land::Deal { text, ..Default::default() };
    if ask.what == "use" {
        return at_home::make_use(world, unit_id, who, ask.lot, &ask.item, &ask.food, now).map(just);
    }
    let lot = match ask.lot {
        Some(lot) => lot,
        None => at_home::which(world, unit_id, who, &ask.house, now)?,
    };
    match ask.what.as_str() {
        "lock" | "unlock" => at_home::lock(world, unit_id, who, lot, ask.what == "lock", now).map(just),
        "put" | "take" => {
            let (left, text) = at_home::safe(world, unit_id, who, kept, lot, ask.what == "put", ask.amount, ask.gems, if ask.gems { gems } else { coins }, now)?;
            Ok(if ask.gems { land::Deal { coins: 0, gems: left, text } } else { land::Deal { coins: left, gems: 0, text } })
        }
        "hang" => walls::hang(world, unit_id, who, lot, &ask.item, &ask.place, now).map(just),
        "unhang" => walls::take_down(world, unit_id, who, lot, &ask.item, now).map(just),
        "store" => at_home::store(world, unit_id, who, kept, lot, &ask.item, ask.qty, now).map(just),
        "fetch" => at_home::take(world, unit_id, who, kept, lot, &ask.item, ask.qty, now).map(just),
        other => Err(format!("'{other}' isn't something to do at home.")),
    }
}

/// What a line typed to a character wants at home.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The board: "chest", "safe", "walls" or "do" (what there is to do in the house).
    Board(&'static str),
    Do(Ask),
}

impl Heard {
    pub fn tab(&self) -> Option<&'static str> {
        match self {
            Heard::Board(tab) => Some(tab),
            Heard::Do(_) => None,
        }
    }
}

pub fn board_line(tab: &str) -> &'static str {
    match tab {
        "safe" => "Here's what's in the safe. Put in or take out as much as you like.",
        "chest" => "Here's what's put away in the chest, and what I'm carrying.",
        "walls" => "Here's what's up on the walls, and what I've got to hang there.",
        _ => "Here's what there is to do at home.",
    }
}

/// Makes out what a line typed to a character wants of their own house ("put 500 coins in the safe",
/// "store the shotgun in the chest", "what's in my safe?", "go to bed"), if anything. `inside` is for
/// somebody in a house that's been built, and `owns` for somebody with one of their own: nobody
/// else is taken to mean one. As with the bar, this is how the game itself follows such a line when
/// there's no AI playing the character.
pub fn hear(said: &str, inside: bool, owns: bool) -> Option<Heard> {
    let bare = {
        // "1,000" is one number
        let c: Vec<char> = said.chars().collect();
        (0..c.len()).filter(|&i| !(c[i] == ',' && i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(char::is_ascii_digit))).map(|i| c[i]).collect::<String>()
    };
    let line = format!(" {} ", bar::plain(&bare));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    let words: Vec<&str> = line.split_whitespace().collect();
    if let Some(ask) = key(&line, &words).filter(|_| owns) {
        return Some(Heard::Do(ask));
    }
    if let Some(heard) = on_the_wall(&line, &words).filter(|_| owns) {
        return Some(heard);
    }
    // (A car goes in the garage, which is for `car_view`.)
    if car_lot::asks_for(said) && !has(&["chest", "trunk", "safe"]) && has(&["park", "garage", "drive", "driveway", "car", "truck", "jeep", "pickup", "van", "roadster", "sedan", "vehicle"]) {
        return None;
    }
    if !inside && !owns || words.len() > 24 || has(&["dont", "do not", "never", "bank", "vault", "auction", "bid", "build", "buy", "sell", "purchase", "how do i", "how to", "say", "tell"]) {
        return None;
    }
    // ("Be safe" is no safe, and a chest plate's no chest.)
    let of = |thing: &str| ["the", "my", "your", "our", "in", "a", "that", "home"].iter().any(|w| line.contains(&format!(" {w} {thing} "))) || words.len() <= 3 && has(&[thing]) && has(&["open", "check", "show"]);
    let safe = of("safe") && !has(&["is it safe", "in safe hands", "a safe place", "a safe distance", "a safe bet", "a safe trip"]);
    let chest = of("chest") && !has(&["chest plate", "chest piece"]) || of("trunk") || of("storage") || of("storage chest");
    let at_home = has(&["at home", "at my house", "in my house", "at the house", "in the house", "at my place", "from home", "from my house", "from the house", "home", "my house", "your house"]);
    let into = has(&["put", "store", "stash", "stow", "keep", "leave", "lock", "hide", "deposit", "place", "drop", "move", "save", "stick"]);
    let out = has(&["take", "get", "fetch", "grab", "withdraw", "pull", "bring", "remove", "collect"]) && has(&["out", "from", "off"]) || has(&["withdraw", "empty"]);
    let asking = has(&["what", "whats", "how much", "how many", "show", "see", "look in", "look inside", "check", "open", "list"]);

    if owns && (safe || chest) && (asking || !into && !out) {
        // (Going up to it, or something else about it altogether, is no asking to see in it.)
        return (asking || words.len() <= 4 && !has(&["go", "walk", "where"])).then_some(Heard::Board(if safe { "safe" } else { "chest" }));
    }
    let mind = |ask: Ask| Some(Heard::Do(Ask { house: String::new(), ..ask }));
    let everything = has(&["everything", "all my things", "all your things", "all my stuff", "all your stuff", "all of it", "the lot"]);
    let coin = has(&["coin", "coins", "gold", "money", "cash"]);
    let gem = has(&["gem", "gems"]);
    let number = bank_view::number(&words);
    // Money, in the safe
    if owns && safe && (into || out) {
        let what = if into && !(out && has(&["out of the safe", "from the safe", "from my safe", "out of my safe"])) { "put" } else { "take" };
        if coin && gem {
            // (One at a time.)
            return Some(Heard::Board("safe"));
        }
        let of_money = coin || gem || everything || number.as_ref().is_some_and(|(_, next)| next.is_empty() || ["in", "into", "from", "out", "of", "back", "please"].contains(&next.as_str()));
        if of_money {
            if what == "put" && everything && !coin && !gem {
                return Some(Heard::Board("safe"));
            }
            let all = has(&["all", "everything", "half"]) || number.is_none();
            if has(&["half", "some", "a few"]) {
                return Some(Heard::Board("safe"));
            }
            return mind(Ask { what: what.to_string(), amount: number.map(|n| n.0).filter(|_| !(all && !words.iter().any(|w| w.starts_with(|c: char| c.is_ascii_digit())))), gems: gem, ..Default::default() });
        }
    }
    // Things, in the chest. (What isn't money doesn't go in the safe, so that's where it goes.)
    let named_store = words.first() == Some(&"store") || line.contains(" please store ") || line.contains(" you store ") || line.contains(" and store ");
    if owns && (into || out || named_store) && (chest || safe || (into || out) && at_home && !has(&["go", "drive", "walk"]) || named_store && words.len() <= 10) && !coin && !gem {
        let what = if out && !named_store && !(into && !has(&["out"])) { "fetch" } else { "store" };
        let (item, qty) = thing_in(&words)?;
        if item.is_empty() {
            return Some(Heard::Board("chest"));
        }
        return mind(Ask { what: what.to_string(), item, qty, ..Default::default() });
    }
    // The furniture: in the house they're in, or if it's their own they say
    let own = owns && (at_home || has(&["my bed", "my own bed", "my kitchen", "my piano", "my bath", "my pool", "my tv", "my fire"]));
    if (inside || own) && words.len() <= 14 && !asking && !has(&["who", "why", "when", "where", "how", "did", "was", "were", "are you", "bar", "shop", "store", "park", "hotel", "church", "library", "menu", "map", "sign"]) {
        let u = at_home::use_in(&line)?;
        // ("Go to the fridge" is only going there.)
        let only_named = !has(&["bed", "sleep", "nap"]) && has(&["go to", "walk to", "walk over to", "go over to", "stand by", "stand next to"]) && words.len() <= 7;
        if only_named {
            return None;
        }
        let food = match u.with {
            "stove" => cooked(&words),
            "piano" => music::song_in(&line).map_or(String::new(), |s| s.title.to_string()),
            _ => String::new(),
        };
        return mind(Ask { what: "use".to_string(), item: u.with.to_string(), food, ..Default::default() });
    }
    if inside && words.len() <= 8 && has(&["what can i do here", "what can we do here", "what is there to do", "whats there to do", "what can you do here"]) {
        return Some(Heard::Board("do"));
    }
    None
}

/// Whether a line's to hang something up at home or take it down again: "hang the shotgun over the
/// fireplace", "mount my axe on the wall", "put my hats up in the bedroom", "take the banjo down".
fn on_the_wall(line: &str, words: &[&str]) -> Option<Heard> {
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    if words.len() > 24 || has(&["dont", "do not", "never", "how do i", "how to", "why", "who", "auction", "say", "tell", "hang out", "hang on", "hang around", "hang tight", "hang in there", "hang up on", "hang back", "horse", "mount up", "down to", "road", "street"]) {
        return None;
    }
    let wall = has(&["wall", "walls"]);
    let place = |rest: &[&str]| -> String { rest.iter().copied().take_while(|w| !["please", "and", "then", "so", "now"].contains(w)).collect::<Vec<_>>().join(" ") };
    const SMALL: [&str; 12] = ["the", "my", "your", "our", "a", "an", "some", "of", "up", "that", "this", "me"];
    let thing = |rest: &[&str], stop: &[&str]| -> String { rest.iter().copied().take_while(|w| !stop.contains(w)).filter(|w| !SMALL.contains(w)).collect::<Vec<_>>().join(" ") };
    let named = |item: String| if matches!(item.as_str(), "it" | "them" | "something" | "things" | "stuff" | "one") { String::new() } else { item };
    // (What's up there, for a look at it.)
    if wall && has(&["what", "whats", "show", "see", "list"]) && !has(&["hang", "mount", "put"]) {
        return has(&["my", "your", "our", "home", "house", "hanging", "hung", "up"]).then_some(Heard::Board("walls"));
    }
    let down = has(&["take", "get", "pull", "bring", "lift", "grab", "remove"]) && (has(&["down"]) && !has(&["sit", "lie", "lay", "go"]) || wall && has(&["off", "from"])) || has(&["unhang", "unmount", "take down"]);
    if down {
        let at = words.iter().position(|w| ["take", "get", "pull", "bring", "lift", "grab", "remove", "unhang", "unmount"].contains(w))? + 1;
        let rest: Vec<&str> = words[at..].iter().copied().filter(|w| *w != "down").collect();
        let item = match thing(&rest, &["off", "from", "in", "please", "and", "then", "at", "on"]).as_str() {
            "everything" | "all" | "all things" | "it all" => "everything".to_string(),
            s => named(s.to_string()),
        };
        if item.is_empty() {
            return wall.then_some(Heard::Board("walls"));
        }
        return Some(Heard::Do(Ask { what: "unhang".to_string(), item, ..Default::default() }));
    }
    let hangs = has(&["hang", "mount", "nail"]);
    let puts = has(&["put", "place", "display", "stick", "show off"]) && (wall || has(&["over the fireplace", "above the fireplace", "over the fire", "above the fire", "over the bed", "above the bed", "over the mantel", "above the mantel"]));
    if !(hangs || puts) {
        return None;
    }
    let at = words.iter().position(|w| ["hang", "mount", "nail", "put", "place", "display", "stick", "off"].contains(w))? + 1;
    let rest = &words[at..];
    const ENDS: [&str; 16] = ["on", "over", "above", "in", "by", "beside", "at", "to", "onto", "near", "next", "from", "inside", "behind", "please", "and"];
    let item = named(match thing(rest, &ENDS).as_str() {
        "everything" | "all" | "all things" | "it all" => "everything".to_string(),
        s => s.to_string(),
    });
    let place = rest.iter().position(|w| ENDS[..14].contains(w)).map_or(String::new(), |i| place(&rest[i..]));
    if item.is_empty() {
        return Some(Heard::Board("walls"));
    }
    Some(Heard::Do(Ask { what: "hang".to_string(), item, place, ..Default::default() }))
}

/// Whether a line's to lock a house of theirs, or unlock it: "lock my house", "unlock the front door",
/// "lock up".
fn key(line: &str, words: &[&str]) -> Option<Ask> {
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    let what = if has(&["unlock"]) { "unlock" } else if has(&["lock"]) { "lock" } else { return None };
    if words.len() > 12 || has(&["dont", "do not", "never", "how do i", "how to", "safe", "chest", "is", "was", "did", "why", "car", "gems", "coins"]) {
        return None;
    }
    let at = words.iter().position(|w| *w == what)? + 1;
    let rest: Vec<&str> = words[at..].iter().copied().take_while(|w| !["please", "so", "and", "now", "then", "behind", "for"].contains(w)).collect();
    let house = rest.join(" ");
    let door = rest.is_empty() || rest == ["up"] || has(&["door", "doors", "house", "home", "place", "cabin", "cottage", "farmhouse", "manor", "mansion", "gate", "lot"]);
    door.then(|| Ask { what: what.to_string(), house: house.trim_start_matches("the door of ").trim_start_matches("the door to ").trim_start_matches("the door at ").to_string(), ..Default::default() })
}

/// What's to be put away or got out, out of a line's words, and how many (0 for all there are).
pub fn thing_in(words: &[&str]) -> Option<(String, u16)> {
    const VERBS: [&str; 22] = ["put", "store", "stash", "stow", "keep", "leave", "lock", "hide", "deposit", "place", "drop", "move", "save", "stick", "take", "get", "fetch", "grab", "withdraw", "pull", "bring", "remove"];
    const ENDS: [&str; 14] = ["in", "into", "inside", "at", "out", "from", "away", "to", "and", "then", "please", "back", "for", "with"];
    const SMALL: [&str; 9] = ["the", "my", "your", "our", "some", "of", "up", "that", "this"];
    let from = words.iter().rposition(|w| VERBS.contains(w) && !matches!(*w, "store")).or_else(|| words.iter().position(|w| VERBS.contains(w)))? + 1;
    let mut rest: Vec<&str> = words[from..].iter().copied().skip_while(|w| ["out", "away"].contains(w)).take_while(|w| !ENDS.contains(w)).filter(|w| !SMALL.contains(w)).collect();
    if rest.is_empty() {
        return Some((String::new(), 0));
    }
    if ["everything", "all", "all things", "all stuff", "things", "stuff", "lot", "it all"].contains(&rest.join(" ").as_str()) {
        return Some(("everything".to_string(), 0));
    }
    let mut qty = 0;
    if rest[0] == "all" {
        rest.remove(0);
    } else if matches!(rest[0], "a" | "an") {
        qty = 1;
        rest.remove(0);
    } else if let Some((n, next)) = bank_view::number(&rest[..rest.len().min(4)]).filter(|(_, next)| !next.is_empty()) {
        if let Some(i) = rest.iter().position(|w| *w == next).filter(|&i| i > 0 && i <= 3) {
            qty = n.clamp(1, u16::MAX as i64) as u16;
            rest.drain(..i);
        }
    }
    let item = rest.join(" ");
    Some((if matches!(item.as_str(), "it" | "them" | "something" | "one") { String::new() } else { item }, qty))
}

/// What's to be cooked, if they say ("cook the ham for dinner").
fn cooked(words: &[&str]) -> String {
    let Some(at) = words.iter().position(|w| matches!(*w, "cook" | "fry" | "make" | "roast" | "bake")) else { return String::new() };
    let said: Vec<&str> = words[at + 1..]
        .iter()
        .copied()
        .take_while(|w| !["for", "at", "in", "on", "and", "then", "please", "with"].contains(w))
        .filter(|w| !["the", "a", "an", "my", "your", "some", "me", "us", "up", "hot", "meal", "dinner", "lunch", "breakfast", "supper", "food", "something", "good", "nice"].contains(w))
        .collect();
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let money = |what: &str, amount: Option<i64>, gems: bool| Some(Heard::Do(Ask { what: what.into(), amount, gems, ..Default::default() }));
        let thing = |what: &str, item: &str, qty: u16| Some(Heard::Do(Ask { what: what.into(), item: item.into(), qty, ..Default::default() }));
        let with = |item: &str, food: &str| Some(Heard::Do(Ask { what: "use".into(), item: item.into(), food: food.into(), ..Default::default() }));
        let key = |what: &str, house: &str| Some(Heard::Do(Ask { what: what.into(), house: house.into(), ..Default::default() }));
        let wall = |what: &str, item: &str, place: &str| Some(Heard::Do(Ask { what: what.into(), item: item.into(), place: place.into(), ..Default::default() }));
        for (said, want) in [
            ("put 500 coins in the safe", money("put", Some(500), false)),
            ("Put 1,500 coins in my safe please", money("put", Some(1500), false)),
            ("stash 10k in the safe", money("put", Some(10_000), false)),
            ("lock 20 gems in your safe", money("put", Some(20), true)),
            ("put all my gems in the safe", money("put", None, true)),
            ("go home and put all your coins in the safe", money("put", None, false)),
            ("take 50 coins out of the safe", money("take", Some(50), false)),
            ("get my gems from the safe", money("take", None, true)),
            ("take everything out of the safe", money("take", None, false)),
            ("what's in my safe?", Some(Heard::Board("safe"))),
            ("open the safe", Some(Heard::Board("safe"))),
            ("show me what's in the chest", Some(Heard::Board("chest"))),
            ("open my storage", Some(Heard::Board("chest"))),
            ("put the shotgun in the chest", thing("store", "shotgun", 0)),
            ("store 3 apples in my chest", thing("store", "apples", 3)),
            ("put an apple in the chest", thing("store", "apple", 1)),
            ("put everything in the chest", thing("store", "everything", 0)),
            ("store my shotgun", thing("store", "shotgun", 0)),
            ("leave the brass lantern at home", thing("store", "brass lantern", 0)),
            ("take the shotgun out of the chest", thing("fetch", "shotgun", 0)),
            ("get 2 hams from the chest", thing("fetch", "hams", 2)),
            ("take everything out of my chest", thing("fetch", "everything", 0)),
            ("go to bed", with("bed", "")),
            ("Get some sleep", with("bed", "")),
            ("cook the ham for dinner", with("stove", "ham")),
            ("cook dinner", with("stove", "")),
            ("play the piano", with("piano", "")),
            ("watch some tv", with("television", "")),
            ("have a bath", with("bath", "")),
            ("lock my house", key("lock", "my house")),
            ("Lock the door please", key("lock", "the door")),
            ("lock up", key("lock", "up")),
            ("unlock the front door", key("unlock", "the front door")),
            ("unlock the door of my cabin", key("unlock", "my cabin")),
            ("hang the shotgun over the fireplace", wall("hang", "shotgun", "over the fireplace")),
            ("Hang my cowboy hat on the wall in the bedroom", wall("hang", "cowboy hat", "on the wall in the bedroom")),
            ("mount my axe on the wall", wall("hang", "axe", "on the wall")),
            ("hang up all my weapons", wall("hang", "all weapons", "")),
            ("go home and hang up the guitar", wall("hang", "guitar", "")),
            ("put the vest on the wall", wall("hang", "vest", "on the wall")),
            ("put my rifle above the fireplace", wall("hang", "rifle", "above the fireplace")),
            ("take the shotgun down", wall("unhang", "shotgun", "")),
            ("take the hat off the wall", wall("unhang", "hat", "")),
            ("take down everything", wall("unhang", "everything", "")),
            ("what's on my walls?", Some(Heard::Board("walls"))),
            ("hang something on the wall", Some(Heard::Board("walls"))),
            ("play ode to joy on the piano", with("piano", "Ode to Joy")),
        ] {
            assert_eq!(hear(said, true, true), want, "{said}");
        }
        for said in [
            "be safe", "go to the bank", "put 50 coins in the bank", "go to the general store", "buy a chest plate", "how are you?", "is it safe there", "go to my house", "auction my house", "take off your hat", "say good night, go to sleep",
            "bet 50 on red", "go to the fridge", "drive to the store", "put your helmet on", "take the car home", "park the car at home", "put the truck in the garage", "is the door locked", "hang out at the park", "hang on", "take off your coat", "sit down", "take the mountain road down to the coast",
        ] {
            assert_eq!(hear(said, true, true), None, "{said}");
        }
        // Only somebody at home, or who says it's their home they mean
        assert_eq!(hear("play the piano", false, true), None);
        assert_eq!(hear("go home and go to bed", false, true), with("bed", ""));
        assert_eq!(hear("go to bed", true, false), with("bed", ""));
        assert_eq!(hear("put 5 coins in the safe", true, false), None);
        assert_eq!(hear("put 5 coins in the safe", false, false), None);
    }

    #[test]
    fn asks_come_out_of_what_is_sent() {
        let a = Ask::from("put", &json!({ "amount": "1,200", "currency": "gems", "lot": "#5" })).unwrap();
        assert_eq!((a.amount, a.gems, a.house.as_str()), (Some(1200), true, "#5"));
        assert_eq!(Ask::from("take", &json!({ "amount": "all" })).unwrap().amount, None);
        assert_eq!(Ask::from("put", &json!({ "amount": 40 })).unwrap(), Ask { what: "put".into(), amount: Some(40), ..Default::default() });
        for bad in [json!({ "amount": -5 }), json!({ "amount": 1.5 }), json!({ "amount": "lots" })] {
            assert!(Ask::from("put", &bad).is_err(), "{bad}");
        }
        let a = Ask::from("store", &json!({ "item": 7, "qty": 2 })).unwrap();
        assert_eq!((a.item.as_str(), a.qty), ("7", 2));
        assert!(Ask::from("store", &json!({})).is_err() && Ask::from("burn", &json!({})).is_err());
        assert!(Ask::from("use", &json!({ "item": "bed" })).is_ok() && Ask::from("use", &json!({ "item": "rocket" })).is_err());
    }

    #[test]
    fn what_is_put_away_is_read_back_as_it_was() {
        let it = CustomItem {
            id: 3, name: "Moon Kite".into(), category: "tool".into(), description: "Made by hand".into(), qty: 2, art: "6x6|#ff0000,#00ff00|1....1/.1..1./..22../..22../.1..1./1....1".into(), hold_style: "tool".into(),
            anim_frames: vec!["6x6|#ff0000,#00ff00|1....1/.1..1./..22../..22../.1..1./1....1".into()], anim_fps: 4, anim_motion: "bob".into(), rarity: ItemRarity::Epic, abilities: Vec::new(),
        };
        let all = vec![Kept { lot: 9, coins: 70_000, gems: 12, things: vec![it] }, Kept { lot: 4, coins: 1, ..Default::default() }];
        assert_eq!(load(&save(&all)), all);
        assert!(load(&Value::Null).is_empty() && load(&save(&[Kept { lot: 1, ..Default::default() }])).is_empty());
    }
}
