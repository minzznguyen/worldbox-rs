//! Player characters: the ones made with the page's "New character" button. Each belongs to its
//! own `player-…` user (so it gets its own token for an AI to connect with later), stands still
//! until an AI gives it something to do, and carries a character sheet: gold, gems, experience
//! and six attributes, kept in its record (`appearance.sheet`) so it is saved with it, and the
//! quests it has finished (each pays experience, coins and gems once).

use serde_json::{json, Value};
use uuid::Uuid;
use worldbox_core::{Race, Unit};

use crate::db::CharacterRecord;
use crate::sim::parse_race;

/// Every player character's user id starts with this.
pub const PLAYER_USER_PREFIX: &str = "player-";

pub fn is_player(user_id: &str) -> bool {
    user_id.starts_with(PLAYER_USER_PREFIX)
}

pub const ATTRIBUTES: [&str; 6] = [
    "strength",
    "agility",
    "endurance",
    "intelligence",
    "charisma",
    "luck",
];

/// Each race's lean, added to a base of 10 (same order as `ATTRIBUTES`).
fn race_lean(race: Race) -> [i64; 6] {
    match race {
        Race::Human => [0, 0, 0, 1, 2, 1],
        Race::Elf => [-1, 3, -1, 2, 1, 0],
        Race::Dwarf => [2, -1, 3, 0, -1, 0],
        Race::Orc => [4, 0, 2, -2, -2, 0],
    }
}

/// A new character's sheet: 100 gold, no gems, no experience, and attributes of 10 plus their
/// race's lean plus a small roll (0-3) that comes from their id, so it never changes.
pub fn new_sheet(id: Uuid, race: Race) -> Value {
    let bytes = id.as_bytes();
    let lean = race_lean(race);
    let mut attrs = serde_json::Map::new();
    for (i, name) in ATTRIBUTES.iter().enumerate() {
        let roll = (bytes[i] % 4) as i64;
        attrs.insert(name.to_string(), json!((10 + lean[i] + roll).clamp(3, 20)));
    }
    json!({
        "gold": 100,
        "gems": 0,
        "experience": 0,
        "attributes": attrs,
    })
}

/// Level from experience: level n needs n x 100 more to reach the next.
/// Returns (level, experience into this level, experience this level needs).
pub fn level_for(xp: i64) -> (i64, i64, i64) {
    let mut level = 1;
    let mut left = xp.max(0);
    while left >= level * 100 {
        left -= level * 100;
        level += 1;
    }
    (level, left, level * 100)
}

/// The sheet a record carries, made now (and returned for saving) if it has none yet.
pub fn sheet_of(rec: &CharacterRecord) -> (Value, bool) {
    match rec.appearance.get("sheet") {
        Some(s) if s.is_object() => (s.clone(), false),
        _ => (new_sheet(rec.id, parse_race(&rec.race)), true),
    }
}

/// What a quest asks for.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// Have an AI give the character something to do.
    ConnectAi,
    Wood(i64),
    Stone(i64),
    /// Stand at (or in) the building with this name.
    Visit(&'static str),
    Kills(i64),
    Level(i64),
}

pub struct QuestDef {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub goal: Goal,
    pub xp: i64,
    pub coins: i64,
    pub gems: i64,
}

/// Every character's quests, in the order the notebook lists them.
pub const QUESTS: [QuestDef; 9] = [
    QuestDef { id: "wake-up", title: "Wake up", detail: "Connect an AI so your character can start doing things.", goal: Goal::ConnectAi, xp: 25, coins: 10, gems: 0 },
    QuestDef { id: "coffee-run", title: "Coffee run", detail: "Stop in at Redwood Coffee.", goal: Goal::Visit("Redwood Coffee"), xp: 40, coins: 10, gems: 1 },
    QuestDef { id: "supplies", title: "Stock up", detail: "Visit the General Store.", goal: Goal::Visit("General Store"), xp: 40, coins: 10, gems: 0 },
    QuestDef { id: "town-hall", title: "Meet the mayor", detail: "Pay a visit to the Town Hall.", goal: Goal::Visit("Town Hall"), xp: 50, coins: 15, gems: 1 },
    QuestDef { id: "bank", title: "Open an account", detail: "Stop by the Pioneer Bank and say hello to Banker Bill.", goal: Goal::Visit("Pioneer Bank"), xp: 40, coins: 20, gems: 0 },
    QuestDef { id: "woodcutter", title: "Woodcutter", detail: "Gather 10 wood.", goal: Goal::Wood(10), xp: 60, coins: 25, gems: 0 },
    QuestDef { id: "stonemason", title: "Stonemason", detail: "Gather 10 stone.", goal: Goal::Stone(10), xp: 60, coins: 25, gems: 0 },
    QuestDef { id: "first-fight", title: "Stand your ground", detail: "Win your first fight.", goal: Goal::Kills(1), xp: 100, coins: 40, gems: 2 },
    QuestDef { id: "rising", title: "Rising star", detail: "Reach level 3.", goal: Goal::Level(3), xp: 0, coins: 100, gems: 5 },
];

/// A building's spot in the world, for visit quests: (name, x0, y0, x1, y1) in tiles.
pub type Place = (String, usize, usize, usize, usize);

/// The buildings in a world, for visit quests.
pub fn places_in(world: &worldbox_core::World) -> Vec<Place> {
    world
        .custom_structures
        .iter()
        .filter_map(|cs| {
            worldbox_core::custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
                .map(|(x0, y0, x1, y1)| (cs.name.clone(), x0, y0, x1, y1))
        })
        .collect()
}

fn int(sheet: &Value, key: &str) -> i64 {
    sheet.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn done_ids(sheet: &Value) -> Vec<String> {
    sheet
        .get("quests_done")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

/// How far along a quest is: (so far, needed).
fn progress(q: &QuestDef, sheet: &Value, unit: Option<&Unit>, ai: bool, places: &[Place]) -> (i64, i64) {
    match q.goal {
        Goal::ConnectAi => (ai as i64, 1),
        Goal::Wood(n) => (unit.map_or(0, |u| u.wood as i64).min(n), n),
        Goal::Stone(n) => (unit.map_or(0, |u| u.stone as i64).min(n), n),
        Goal::Kills(n) => (unit.map_or(0, |u| u.kills as i64).min(n), n),
        Goal::Level(n) => (level_for(int(sheet, "experience")).0.min(n), n),
        Goal::Visit(name) => {
            let there = unit.map_or(false, |u| {
                let (x, y) = (u.x.max(0.0) as usize, u.y.max(0.0) as usize);
                places.iter().any(|(n, x0, y0, x1, y1)| {
                    n.eq_ignore_ascii_case(name)
                        && x + 2 >= *x0
                        && x <= x1 + 2
                        && y + 2 >= *y0
                        && y <= y1 + 2
                })
            });
            (there as i64, 1)
        }
    }
}

/// Where in the world a quest points, for the marker the game draws while it's tracked:
/// quest id -> {"name", "x", "y", "top"} in tiles. Visits point at the front of the building;
/// wood at the nearest forest, stone at the nearest hills or mountain, both from the character.
pub fn quest_targets(world: &worldbox_core::World, unit: Option<&Unit>, places: &[Place]) -> serde_json::Map<String, Value> {
    use worldbox_core::{TileKind, WORLD_H, WORLD_W};
    let mut out = serde_json::Map::new();
    let nearest = |want: &dyn Fn(TileKind) -> bool| -> Option<(usize, usize)> {
        let u = unit?;
        let (ux, uy) = (u.x.max(0.0) as i64, u.y.max(0.0) as i64);
        let mut best: Option<(i64, usize, usize)> = None;
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                if want(world.tile(x, y)) {
                    let d = (x as i64 - ux).pow(2) + (y as i64 - uy).pow(2);
                    if best.map_or(true, |b| d < b.0) {
                        best = Some((d, x, y));
                    }
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
    };
    for q in QUESTS.iter() {
        let spot = match q.goal {
            Goal::Visit(name) => places
                .iter()
                .find(|(n, ..)| n.eq_ignore_ascii_case(name))
                .map(|(n, x0, y0, x1, y1)| (n.clone(), (x0 + x1) as f64 / 2.0 + 0.5, *y1 as f64 + 1.0, *y0 as f64)),
            Goal::Wood(_) => nearest(&|t| t == TileKind::Forest)
                .map(|(x, y)| ("Trees".to_string(), x as f64 + 0.5, y as f64 + 1.0, y as f64 - 1.0)),
            Goal::Stone(_) => nearest(&|t| matches!(t, TileKind::Hills | TileKind::Mountain))
                .map(|(x, y)| ("Rocks".to_string(), x as f64 + 0.5, y as f64 + 1.0, y as f64 - 1.0)),
            _ => None,
        };
        // x, y: the spot on the ground (a building's front); top: where its roof or sign is.
        if let Some((name, x, y, top)) = spot {
            out.insert(q.id.to_string(), json!({ "name": name, "x": x, "y": y, "top": top }));
        }
    }
    out
}

/// The quest the player is tracking, if it's a real one and not yet done.
pub fn active_quest(sheet: &Value) -> Option<&'static QuestDef> {
    let id = sheet.get("active_quest")?.as_str()?;
    let done = sheet.get("quests_done").and_then(|d| d.get(id)).is_some();
    if done {
        return None;
    }
    QUESTS.iter().find(|q| q.id == id)
}

/// What the character's AI is told about the quest its player picked.
pub fn active_quest_brief(rec: &CharacterRecord) -> Value {
    let (sheet, _) = sheet_of(rec);
    match active_quest(&sheet) {
        Some(q) => {
            let place = match q.goal {
                Goal::Visit(name) => Some(name),
                _ => None,
            };
            json!({ "title": q.title, "goal": q.detail, "place": place,
                "note": "Your player picked this quest and is following it on screen. Work towards it when you have nothing else to do." })
        }
        None => Value::Null,
    }
}

/// Marks every quest the character has now finished as done and pays its reward into the sheet.
/// Returns the quests finished just now (the sheet needs saving if there are any).
pub fn advance_quests(sheet: &mut Value, unit: Option<&Unit>, ai: bool, places: &[Place]) -> Vec<&'static QuestDef> {
    let mut finished = Vec::new();
    if !sheet.is_object() {
        return finished;
    }
    // Rewards can finish a level quest, so go round until nothing more finishes.
    loop {
        let done = done_ids(sheet);
        let next = QUESTS.iter().find(|q| {
            !done.iter().any(|d| d == q.id) && {
                let (have, need) = progress(q, sheet, unit, ai, places);
                have >= need
            }
        });
        let Some(q) = next else { break };
        sheet["experience"] = json!(int(sheet, "experience") + q.xp);
        sheet["gold"] = json!(int(sheet, "gold") + q.coins);
        sheet["gems"] = json!(int(sheet, "gems") + q.gems);
        if !sheet.get("quests_done").map_or(false, Value::is_object) {
            sheet["quests_done"] = json!({});
        }
        sheet["quests_done"][q.id] = json!(chrono::Utc::now().to_rfc3339());
        finished.push(q);
    }
    finished
}

fn quests_view(sheet: &Value, unit: Option<&Unit>, ai: bool, places: &[Place]) -> Vec<Value> {
    let done = sheet.get("quests_done").cloned().unwrap_or(json!({}));
    QUESTS
        .iter()
        .map(|q| {
            let when = done.get(q.id).cloned();
            let (have, need) = if when.is_some() {
                let n = progress(q, sheet, unit, ai, places).1;
                (n, n)
            } else {
                progress(q, sheet, unit, ai, places)
            };
            json!({
                "id": q.id,
                "title": q.title,
                "detail": q.detail,
                "have": have,
                "need": need,
                "done": when.is_some(),
                "done_at": when,
                "reward": { "xp": q.xp, "coins": q.coins, "gems": q.gems },
            })
        })
        .collect()
}

/// Everything the character sheet page shows: the saved sheet plus how the character is doing in
/// the world right now (health, attack, defence, speed, what they carry).
/// The six worn/held slots, in the notebook's order, each with the game's picture.
fn gear_slots(u: &Unit) -> Vec<Value> {
    let inv = &u.inventory;
    [
        ("weapon", inv.weapon),
        ("tool", inv.tool),
        ("armor", inv.armor),
        ("offhand", inv.offhand),
        ("utility", inv.utility),
        ("consumable", inv.consumable),
    ]
    .into_iter()
    .map(|(slot, k)| match k {
        Some(k) => json!({
            "slot": slot,
            "name": k.name(),
            "icon": crate::icons::icon_data_url(crate::icons::item_kind_art(k)),
        }),
        None => json!({ "slot": slot }),
    })
    .collect()
}

/// Everything carried, one entry per slot, in the same order as the game's inventory grid:
/// wood, stone, boat, then made items.
fn pack_slots(u: &Unit) -> Vec<Value> {
    use crate::icons::{icon_data_url, BOAT, STONE, WOOD};
    let mut out = Vec::new();
    if u.wood > 0 {
        out.push(json!({ "name": "Wood", "qty": u.wood, "icon": icon_data_url(WOOD),
            "description": "Logs for building." }));
    }
    if u.stone > 0 {
        out.push(json!({ "name": "Stone", "qty": u.stone, "icon": icon_data_url(STONE),
            "description": "Stone for building." }));
    }
    if u.has_boat {
        out.push(json!({ "name": "Boat", "qty": 1, "icon": icon_data_url(BOAT),
            "description": "Lets you cross water." }));
    }
    for c in &u.custom_items {
        out.push(json!({
            "name": c.name,
            "qty": c.qty,
            "icon": icon_data_url(&c.art),
            "description": c.description,
            "category": c.category,
            "rarity": c.rarity.as_str(),
            "rarity_label": c.rarity.label(),
            "aura_color": c.rarity.aura_hex(),
            "held": u.held_item_id == Some(c.id),
        }));
    }
    out
}

pub fn sheet_view(rec: &CharacterRecord, unit: Option<&Unit>, ai_connected: bool, places: &[Place]) -> Value {
    let (sheet, _) = sheet_of(rec);
    let xp = sheet.get("experience").and_then(Value::as_i64).unwrap_or(0);
    let (level, into, need) = level_for(xp);
    let race = parse_race(&rec.race);

    let stats = unit.map(|u| {
        json!({
            "hp": u.hp.round(),
            "max_hp": u.max_hp.round(),
            "attack": (race.base_atk() as f64 * 10.0).round() / 10.0,
            "defence_pct": ((1.0 - u.damage_multiplier() as f64) * 100.0).round(),
            "speed": (u.move_speed() as f64 * 100.0).round() / 100.0,
            "kills": u.kills,
            "age": u.age_years(),
            "traits": u.traits.summary(),
            "x": u.x.round(),
            "y": u.y.round(),
        })
    });

    let inventory = unit.map(|u| {
        let slot = |k: Option<worldbox_core::ItemKind>| k.map(|k| k.name().to_string());
        let custom: Vec<Value> = u
            .custom_items
            .iter()
            .map(|c| {
                json!({
                    "name": c.name,
                    "qty": c.qty,
                    "category": c.category,
                    "rarity": c.rarity.as_str(),
                    "rarity_label": c.rarity.label(),
                    "aura_color": c.rarity.aura_hex(),
                })
            })
            .collect();
        json!({
            "equipped": {
                "weapon": slot(u.inventory.weapon),
                "tool": slot(u.inventory.tool),
                "armor": slot(u.inventory.armor),
                "offhand": slot(u.inventory.offhand),
                "utility": slot(u.inventory.utility),
                "consumable": slot(u.inventory.consumable),
            },
            "wood": u.wood,
            "stone": u.stone,
            "boat": u.has_boat,
            "items": custom,
            "gear": gear_slots(u),
            "pack": pack_slots(u),
        })
    });

    json!({
        "id": rec.id,
        "name": rec.name,
        "race": race.name(),
        "bio": rec.bio,
        "personality": rec.personality,
        "created_at": rec.created_at,
        "gold": sheet.get("gold").cloned().unwrap_or(json!(0)),
        "gems": sheet.get("gems").cloned().unwrap_or(json!(0)),
        "experience": xp,
        "level": level,
        "level_progress": into,
        "level_needs": need,
        "attributes": sheet.get("attributes").cloned().unwrap_or(json!({})),
        "stats": stats,
        "inventory": inventory,
        "quests": quests_view(&sheet, unit, ai_connected, places),
        "active_quest": active_quest(&sheet).map(|q| q.id),
        "portrait_at": rec.appearance.get("portrait_at").cloned().unwrap_or(Value::Null),
        "in_world": unit.is_some(),
        "ai_connected": ai_connected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_climb_by_a_hundred_more_each_time() {
        assert_eq!(level_for(0), (1, 0, 100));
        assert_eq!(level_for(99), (1, 99, 100));
        assert_eq!(level_for(100), (2, 0, 200));
        assert_eq!(level_for(299), (2, 199, 200));
        assert_eq!(level_for(300), (3, 0, 300));
    }

    #[test]
    fn a_new_sheet_is_steady_and_in_range() {
        let id = Uuid::new_v4();
        for race in [Race::Human, Race::Elf, Race::Dwarf, Race::Orc] {
            let a = new_sheet(id, race);
            assert_eq!(a, new_sheet(id, race), "same id, same sheet");
            assert_eq!(a["gold"], 100);
            assert_eq!(a["gems"], 0);
            assert_eq!(a["experience"], 0);
            for name in ATTRIBUTES {
                let v = a["attributes"][name].as_i64().unwrap();
                assert!((3..=20).contains(&v), "{name} = {v}");
            }
        }
    }

    #[test]
    fn quests_pay_once_and_can_chain() {
        let mut sh = new_sheet(Uuid::nil(), Race::Human);
        assert!(advance_quests(&mut sh, None, false, &[]).is_empty());
        let got: Vec<_> = advance_quests(&mut sh, None, true, &[]).iter().map(|q| q.id).collect();
        assert_eq!(got, vec!["wake-up"]);
        assert_eq!(sh["experience"], json!(25));
        assert_eq!(sh["gold"], json!(110));
        // Again: nothing new, nothing paid twice.
        assert!(advance_quests(&mut sh, None, true, &[]).is_empty());
        assert_eq!(sh["experience"], json!(25));
        // Enough experience for level 3 finishes "Rising star" too.
        sh["experience"] = json!(300);
        let got: Vec<_> = advance_quests(&mut sh, None, true, &[]).iter().map(|q| q.id).collect();
        assert_eq!(got, vec!["rising"]);
        assert_eq!(sh["gems"], json!(5));
    }
}
