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
#[allow(dead_code)] // until there are quests that ask for them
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

/// Every character's quests, in the order the notebook lists them. None come with the game.
pub const QUESTS: &[QuestDef] = &[];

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

pub fn gold_of(rec: &CharacterRecord) -> i64 {
    int(&sheet_of(rec).0, "gold")
}

/// Takes coins off the character's sheet (the caller has checked there are enough, and saves it).
pub fn spend(rec: &mut CharacterRecord, coins: i64) {
    let (mut sheet, _) = sheet_of(rec);
    sheet["gold"] = json!((int(&sheet, "gold") - coins).max(0));
    if !rec.appearance.is_object() {
        rec.appearance = json!({});
    }
    rec.appearance["sheet"] = sheet;
}

/// Awards XP and coins on a character's sheet after winning a battle.
pub fn reward_battle_win(rec: &mut CharacterRecord, xp: i64, coins: i64) {
    let (mut sheet, _) = sheet_of(rec);
    sheet["experience"] = json!(int(&sheet, "experience").saturating_add(xp.max(0)));
    sheet["gold"] = json!(int(&sheet, "gold").saturating_add(coins.max(0)));
    if !rec.appearance.is_object() {
        rec.appearance = json!({});
    }
    rec.appearance["sheet"] = sheet;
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
    advance(QUESTS, sheet, unit, ai, places)
}

fn advance(quests: &'static [QuestDef], sheet: &mut Value, unit: Option<&Unit>, ai: bool, places: &[Place]) -> Vec<&'static QuestDef> {
    let mut finished = Vec::new();
    if !sheet.is_object() {
        return finished;
    }
    // Rewards can finish a level quest, so go round until nothing more finishes.
    loop {
        let done = done_ids(sheet);
        let next = quests.iter().find(|q| {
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
/// Returns the currently held custom weapon (if any) so the Notebook's `Weapon` gear slot
/// reflects AI-crafted weapons alongside the `Hand` slot.
fn held_custom_weapon(u: &Unit) -> Option<&worldbox_core::CustomItem> {
    let hid = u.held_item_id?;
    u.custom_items
        .iter()
        .find(|c| c.id == hid && worldbox_core::is_weapon_item(&c.category, &c.hold_style, &c.name))
}

/// The six worn/held slots, in the notebook's order, each with the game's picture.
fn gear_slots(u: &Unit) -> Vec<Value> {
    let inv = &u.inventory;
    let custom_weapon = held_custom_weapon(u);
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
        None if slot == "weapon" => match custom_weapon {
            Some(c) => json!({
                "slot": slot,
                "name": c.name,
                "qty": c.qty,
                "icon": crate::icons::icon_data_url(&c.art),
                "description": c.description,
                "category": c.category,
                "rarity": c.rarity.as_str(),
                "rarity_label": c.rarity.label(),
                "aura_color": c.rarity.aura_hex(),
                "from_held": true,
            }),
            None => json!({ "slot": slot }),
        },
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
        let weapon_name = slot(u.inventory.weapon)
            .or_else(|| held_custom_weapon(u).map(|c| c.name.clone()));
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
                "weapon": weapon_name,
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
    fn drinks_are_paid_for_off_the_sheet() {
        let mut rec: CharacterRecord = serde_json::from_value(json!({
            "id": Uuid::nil(), "world_id": "norcal-town", "user_id": "player-1", "name": "Guest", "race": "Human",
            "bio": "", "personality": "", "appearance": {"hat": "red"}, "home_x": 1, "home_y": 1,
            "created_at": "2026-01-01T00:00:00Z"
        }))
        .unwrap();
        assert_eq!(gold_of(&rec), 100);
        spend(&mut rec, 27);
        assert_eq!((gold_of(&rec), rec.appearance["hat"].as_str()), (73, Some("red")));
        spend(&mut rec, 500);
        assert_eq!(gold_of(&rec), 0, "never below nothing");
    }

    #[test]
    fn a_new_character_has_no_quests() {
        let mut sh = new_sheet(Uuid::nil(), Race::Human);
        assert!(advance_quests(&mut sh, None, true, &[]).is_empty());
        assert!(quests_view(&sh, None, true, &[]).is_empty());
    }

    #[test]
    fn quests_pay_once_and_can_chain() {
        static SOME: [QuestDef; 2] = [
            QuestDef { id: "wake-up", title: "Wake up", detail: "Connect an AI so your character can start doing things.", goal: Goal::ConnectAi, xp: 25, coins: 10, gems: 0 },
            QuestDef { id: "rising", title: "Rising star", detail: "Reach level 3.", goal: Goal::Level(3), xp: 0, coins: 100, gems: 5 },
        ];
        let mut sh = new_sheet(Uuid::nil(), Race::Human);
        assert!(advance(&SOME, &mut sh, None, false, &[]).is_empty());
        let got: Vec<_> = advance(&SOME, &mut sh, None, true, &[]).iter().map(|q| q.id).collect();
        assert_eq!(got, vec!["wake-up"]);
        assert_eq!(sh["experience"], json!(25));
        assert_eq!(sh["gold"], json!(110));
        // Again: nothing new, nothing paid twice.
        assert!(advance(&SOME, &mut sh, None, true, &[]).is_empty());
        assert_eq!(sh["experience"], json!(25));
        // Enough experience for level 3 finishes "Rising star" too.
        sh["experience"] = json!(300);
        let got: Vec<_> = advance(&SOME, &mut sh, None, true, &[]).iter().map(|q| q.id).collect();
        assert_eq!(got, vec!["rising"]);
        assert_eq!(sh["gems"], json!(5));
    }

    #[test]
    fn held_custom_weapon_populates_weapon_gear_slot() {
        let mut world = worldbox_core::World::generate_for_world_id("classic-village", 42);
        let ui = world.units.len();
        let uid = world
            .spawn_unit(Race::Human, 120.0, 75.0, worldbox_core::Traits::default())
            .expect("unit should spawn");
        world.units[ui].name = "BladeTester".into();
        assert_eq!(world.units[ui].id, uid);
        let art = "16x16|#1a1c24,#d9dde6,#e04848,#f2c94c|\
0*13 1*2 0/0*12 1 2 1 0/0*11 1 2 2 1/0*10 1 2 2 1 0/0*9 1 2 2 1 0*2/0*8 1 2 2 1 0*3/\
0*7 1 2 2 1 0*4/0*6 1 2 2 1 0*5/0*5 1 2 2 1 0*6/0*3 1*2 1 2 1 0*7/0*3 1 4 4 1 1 0*7/\
0*3 1 1 4 4 1 0*7/0*2 1 3 1 1*2 0*8/0 1 3 1 0*11/0 1 4 1 0*11/0 1*2 0*12";
        let item_id = world
            .give_custom_item_with_rarity(
                ui,
                "Ruby Greatsword".into(),
                "weapon".into(),
                "A blazing ruby blade".into(),
                1,
                art.into(),
                "sword".into(),
                true,
                Vec::new(),
                0,
                "none".into(),
                Some(worldbox_core::ItemRarity::Epic),
            )
            .expect("custom weapon should craft");
        assert_eq!(world.units[ui].held_item_id, Some(item_id));

        let rec = CharacterRecord {
            id: Uuid::new_v4(),
            world_id: "classic-village".into(),
            user_id: "u1".into(),
            unit_id: Some(uid as i32),
            name: "BladeTester".into(),
            race: "Human".into(),
            bio: String::new(),
            personality: String::new(),
            appearance: json!({ "sheet": new_sheet(Uuid::nil(), Race::Human) }),
            home_x: 120,
            home_y: 75,
            created_at: chrono::Utc::now(),
        };
        let view = sheet_view(&rec, Some(&world.units[ui]), true, &[]);
        assert_eq!(view["inventory"]["equipped"]["weapon"], json!("Epic Ruby Greatsword"));
        let weapon_slot = &view["inventory"]["gear"][0];
        assert_eq!(weapon_slot["slot"], json!("weapon"));
        assert_eq!(weapon_slot["name"], json!("Epic Ruby Greatsword"));
        assert_eq!(weapon_slot["rarity"], json!("epic"));
        assert_eq!(weapon_slot["aura_color"], json!("#ba55ff"));
    }
}
