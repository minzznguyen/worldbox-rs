//! Playing with no game server (the GitHub Pages site): the page runs the town here in the
//! browser instead of watching one a server runs. This does the server's share of the work:
//! builds the world for the world id the page is on (same seed as the server would use, so the
//! same town), moves the 15 residents in and runs their days and World Chat lines, places the
//! player's characters, and hands the page what its character sheet, quest marker, portrait and
//! map pictures need. Nothing here runs while a server is connected (authoritative mode).

use std::collections::HashMap;

use bevy::prelude::*;
use serde_json::{json, Value};
use worldbox_core::village::residents::{self, TownTalk, RESIDENTS, RESIDENT_USER_ID};
use worldbox_core::{AgentScheduler, Race, TileKind, Unit, World, WORLD_H, WORLD_W};

use crate::chat::ChatRes;
use crate::SandboxRes;

#[path = "../../worldbox-server/src/icons.rs"]
#[allow(dead_code)]
mod icons;
#[path = "../../worldbox-server/src/selfie.rs"]
#[allow(dead_code)]
mod selfie;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_local_pop_world() {
  const q = window.__wbLocalWorldQueue;
  if (Array.isArray(q) && q.length > 0) { const id = String(q[q.length - 1] || ''); q.length = 0; return id; }
  return '';
}
export function wb_local_pop_cmd() {
  const q = window.__wbLocalCmds;
  if (Array.isArray(q) && q.length > 0) return String(q.shift() || '');
  return '';
}
export function wb_local_publish(state) {
  try { window.__wbLocalState = JSON.parse(state); } catch (e) {}
  if (typeof window.__wbOnLocalState === 'function') { try { window.__wbOnLocalState(); } catch (e) {} }
}
export function wb_local_put(kind, key, value) {
  window[kind] = window[kind] || {};
  window[kind][key] = value;
}
export function wb_local_now_ms() { return Date.now(); }
"#)]
extern "C" {
    fn wb_local_pop_world() -> String;
    fn wb_local_pop_cmd() -> String;
    fn wb_local_publish(state: &str);
    fn wb_local_put(kind: &str, key: &str, value: &str);
    fn wb_local_now_ms() -> f64;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_local_pop_world() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_pop_cmd() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_publish(_state: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_put(_kind: &str, _key: &str, _value: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_now_ms() -> f64 {
    0.0
}

/// How often the residents' days are stepped (the server's step), and how many steps between
/// lines of town talk (the server's `TOWN_TALK_EVERY`).
const STEP_SECS: f32 = 0.1;
const TALK_EVERY: u64 = 100;

#[derive(Resource)]
pub struct LocalTown {
    world_id: String,
    sched: AgentScheduler,
    talk: TownTalk,
    accum: f32,
    steps: u64,
    publish_in: f32,
    /// Player character id -> its unit.
    players: HashMap<String, u32>,
}

impl Default for LocalTown {
    fn default() -> Self {
        Self {
            world_id: String::new(),
            sched: AgentScheduler::new(),
            talk: TownTalk::new(1),
            accum: 0.0,
            steps: 0,
            publish_in: 0.0,
            players: HashMap::new(),
        }
    }
}

/// The server's seed for a world id (`db::deterministic_seed`), so a world looks the same here.
pub fn seed_for(world_id: &str) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for b in world_id.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    ((h % 900_000) + 1000).max(1)
}

fn parse_race(raw: &str) -> Race {
    match raw.trim().to_ascii_lowercase().as_str() {
        "elf" => Race::Elf,
        "dwarf" => Race::Dwarf,
        "orc" => Race::Orc,
        _ => Race::Human,
    }
}

/// Moves the residents into a freshly built town (the server's `seed_town_residents`).
fn seed_residents(world: &mut World, sched: &mut AgentScheduler) {
    for (i, r) in RESIDENTS.iter().enumerate() {
        let Some(home) = residents::home_step(world, i) else { continue };
        let key = format!("resident-{}", i);
        let made = sched
            .register_character(
                world,
                key.clone(),
                RESIDENT_USER_ID.to_string(),
                r.name.to_string(),
                Race::Human,
                r.bio.to_string(),
                Some(home),
                vec![],
            )
            .map(|a| a.unit_id);
        if let Ok(unit_id) = made {
            let _ = sched.set_routine(&key, residents::routine(i));
            residents::move_in(world, unit_id, i);
        }
    }
}

/// Everyone who isn't inside goes in (the server's `ensure_all_units_inside_building`):
/// residents to their own place, anyone else to the nearest building with an inside.
fn keep_everyone_inside(world: &mut World) {
    let outside: Vec<(u32, String, f32, f32)> = world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.inside_home.is_none())
        .map(|u| (u.id, u.name.clone(), u.x, u.y))
        .collect();
    for (uid, name, ux, uy) in outside {
        if let Some(ri) = residents::resident_index(&name) {
            if residents::steer(world, uid, ri).is_some() {
                continue;
            }
        }
        let target = world
            .custom_structures
            .iter()
            .filter(|cs| world.interior_plane(cs.x, cs.y).is_some())
            .min_by(|a, b| {
                let da = (a.x as f32 + 0.5 - ux).powi(2) + (a.y as f32 + 0.5 - uy).powi(2);
                let db = (b.x as f32 + 0.5 - ux).powi(2) + (b.y as f32 + 0.5 - uy).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|cs| (cs.x, cs.y));
        if let Some((hx, hy)) = target {
            let quiet = world.events.len();
            world.enter_home(uid, hx, hy);
            world.events.truncate(quiet);
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.home_timer = u16::MAX;
            }
        }
    }
}

/// Builds the world for `world_id` and makes it the one on screen.
fn switch_world(sandbox: &mut SandboxRes, chat: &mut ChatRes, town: &mut LocalTown, world_id: &str) {
    let seed = seed_for(world_id);
    let mut world = World::generate_for_world_id(world_id, seed);
    let mut sched = AgentScheduler::new();
    seed_residents(&mut world, &mut sched);
    keep_everyone_inside(&mut world);
    sandbox.world = world;
    sandbox.mark_terrain_dirty();
    sandbox.selected_unit = None;
    sandbox.selected_dragon = None;
    sandbox.selected_kingdom = None;
    sandbox.selected_tile = None;
    sandbox.selected_home = None;
    sandbox.pending_camera_focus = true;
    chat.log.clear();
    chat.active_bubble = None;
    *town = LocalTown {
        world_id: world_id.to_string(),
        sched,
        talk: TownTalk::new(seed),
        ..Default::default()
    };
}

fn spawn_player(world: &mut World, town: &mut LocalTown, id: &str, name: &str, race: &str, bio: &str, n: usize) {
    if town.players.contains_key(id) {
        return;
    }
    // The same spot the server would pick: round the square, one after another.
    let angle = n as f32 * 2.399;
    let (cx, cy) = (WORLD_W as f32 / 2.0, WORLD_H as f32 / 2.0 + 1.0);
    let home = ((cx + 7.0 * angle.cos()).round().max(1.0) as usize, (cy + 5.0 * angle.sin()).round().max(1.0) as usize);
    let made = town
        .sched
        .register_character(
            world,
            id.to_string(),
            format!("player-{}", id),
            name.to_string(),
            parse_race(race),
            bio.to_string(),
            Some(home),
            vec![],
        )
        .map(|a| a.unit_id);
    if let Ok(unit_id) = made {
        town.players.insert(id.to_string(), unit_id);
        keep_everyone_inside(world);
    }
}

fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", worldbox_core::b64_encode(png))
}

/// Takes the page's requests: which world to show, characters to place, pictures to draw.
pub fn local_commands(mut sandbox: ResMut<SandboxRes>, mut chat: ResMut<ChatRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() {
        return;
    }
    let want = wb_local_pop_world();
    if !want.is_empty() && want != town.world_id {
        switch_world(&mut sandbox, &mut chat, &mut town, &want);
        town.publish_in = 0.0;
    }
    // A few requests a frame; map pictures of other worlds are slow, so at most one of those.
    let mut maps_left = 1;
    for _ in 0..8 {
        let raw = wb_local_pop_cmd();
        if raw.is_empty() {
            break;
        }
        let Ok(cmd) = serde_json::from_str::<Value>(&raw) else { continue };
        let s = |k: &str| cmd.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        match s("op").as_str() {
            "spawn" => {
                if s("world") != town.world_id {
                    continue;
                }
                let n = cmd.get("n").and_then(Value::as_u64).unwrap_or(0) as usize;
                let world = &mut sandbox.world;
                spawn_player(world, &mut town, &s("id"), &s("name"), &s("race"), &s("bio"), n);
                town.publish_in = 0.0;
            }
            "portrait" => {
                let url = match selfie::render_portrait_png(&sandbox.world, &s("name")) {
                    Ok(Some(png)) => data_url(&png),
                    _ => String::new(),
                };
                wb_local_put("__wbLocalPortraits", &s("id"), &url);
            }
            "map" => {
                let id = s("world");
                let png = if id == town.world_id {
                    selfie::render_world_map_png(&sandbox.world)
                } else {
                    if maps_left == 0 {
                        wb_local_put("__wbLocalMapsBusy", &id, "1");
                        continue;
                    }
                    maps_left -= 1;
                    selfie::render_world_map_png(&World::generate_for_world_id(&id, seed_for(&id)))
                };
                wb_local_put("__wbLocalMaps", &id, &png.map(|p| data_url(&p)).unwrap_or_default());
            }
            _ => {}
        }
    }
}

/// Runs the residents' days (and their World Chat lines) alongside the world's own ticks.
pub fn local_step(time: Res<Time>, mut sandbox: ResMut<SandboxRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() || town.world_id.is_empty() {
        return;
    }
    town.accum += time.delta_secs().min(0.5);
    let mut n = 0;
    while town.accum >= STEP_SECS && n < 5 {
        town.accum -= STEP_SECS;
        n += 1;
        let now = (wb_local_now_ms() / 1000.0) as i64;
        let minute = ((now.rem_euclid(86_400)) / 60) as u16;
        let LocalTown { sched, talk, steps, .. } = &mut *town;
        let world = &mut sandbox.world;
        sched.step(world, now, minute);
        *steps += 1;
        if *steps % TALK_EVERY == 0 {
            residents::town_talk(world, sched, talk);
        }
        keep_everyone_inside(world);
    }
    if n == 5 {
        town.accum = 0.0;
    }
}

/// The buildings, for visit quests: (name, x0, y0, x1, y1).
fn places_in(world: &World) -> Vec<(String, usize, usize, usize, usize)> {
    world
        .custom_structures
        .iter()
        .filter_map(|cs| {
            worldbox_core::custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
                .map(|(x0, y0, x1, y1)| (cs.name.clone(), x0, y0, x1, y1))
        })
        .collect()
}

/// Where the gathering quests point from this character: the nearest trees and rocks.
fn gathering_targets(world: &World, u: &Unit) -> Value {
    let (ux, uy) = (u.x.max(0.0) as i64, u.y.max(0.0) as i64);
    let nearest = |want: &dyn Fn(TileKind) -> bool| -> Option<(usize, usize)> {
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
    let spot = |name: &str, p: Option<(usize, usize)>| {
        p.map(|(x, y)| json!({ "name": name, "x": x as f64 + 0.5, "y": y as f64 + 1.0, "top": y as f64 - 1.0 }))
            .unwrap_or(Value::Null)
    };
    json!({
        "wood": spot("Trees", nearest(&|t| t == TileKind::Forest)),
        "stone": spot("Rocks", nearest(&|t| matches!(t, TileKind::Hills | TileKind::Mountain))),
    })
}

/// What the character sheet shows about a character in the world (the server's `sheet_view`
/// stats and inventory parts).
fn unit_view(world: &World, u: &Unit, race: Race) -> Value {
    use icons::{icon_data_url, item_kind_art, BOAT, STONE, WOOD};
    let inv = &u.inventory;
    let custom_weapon = u.held_item_id.and_then(|hid| {
        u.custom_items
            .iter()
            .find(|c| c.id == hid && worldbox_core::is_weapon_item(&c.category, &c.hold_style, &c.name))
    });
    let gear: Vec<Value> = [
        ("weapon", inv.weapon),
        ("tool", inv.tool),
        ("armor", inv.armor),
        ("offhand", inv.offhand),
        ("utility", inv.utility),
        ("consumable", inv.consumable),
    ]
    .into_iter()
    .map(|(slot, k)| match k {
        Some(k) => json!({ "slot": slot, "name": k.name(), "icon": icon_data_url(item_kind_art(k)) }),
        None if slot == "weapon" => match custom_weapon {
            Some(c) => json!({
                "slot": slot,
                "name": c.name,
                "qty": c.qty,
                "icon": icon_data_url(&c.art),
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
    .collect();
    let mut pack = Vec::new();
    if u.wood > 0 {
        pack.push(json!({ "name": "Wood", "qty": u.wood, "icon": icon_data_url(WOOD), "description": "Logs for building." }));
    }
    if u.stone > 0 {
        pack.push(json!({ "name": "Stone", "qty": u.stone, "icon": icon_data_url(STONE), "description": "Stone for building." }));
    }
    if u.has_boat {
        pack.push(json!({ "name": "Boat", "qty": 1, "icon": icon_data_url(BOAT), "description": "Lets you cross water." }));
    }
    for c in &u.custom_items {
        pack.push(json!({
            "name": c.name, "qty": c.qty, "icon": icon_data_url(&c.art), "description": c.description,
            "category": c.category, "rarity": c.rarity.as_str(), "rarity_label": c.rarity.label(),
            "aura_color": c.rarity.aura_hex(), "held": u.held_item_id == Some(c.id),
        }));
    }
    let slot = |k: Option<worldbox_core::ItemKind>| k.map(|k| k.name().to_string());
    let weapon_name = slot(inv.weapon).or_else(|| custom_weapon.map(|c| c.name.clone()));
    let items: Vec<Value> = u
        .custom_items
        .iter()
        .map(|c| json!({ "name": c.name, "qty": c.qty, "category": c.category, "rarity": c.rarity.as_str(),
            "rarity_label": c.rarity.label(), "aura_color": c.rarity.aura_hex() }))
        .collect();
    json!({
        "stats": {
            "hp": u.hp.round(), "max_hp": u.max_hp.round(),
            "attack": (race.base_atk() as f64 * 10.0).round() / 10.0,
            "defence_pct": ((1.0 - u.damage_multiplier() as f64) * 100.0).round(),
            "speed": (u.move_speed() as f64 * 100.0).round() / 100.0,
            "kills": u.kills, "age": u.age_years(), "traits": u.traits.summary(),
            "x": u.x.round(), "y": u.y.round(),
        },
        "inventory": {
            "equipped": {
                "weapon": weapon_name, "tool": slot(inv.tool), "armor": slot(inv.armor),
                "offhand": slot(inv.offhand), "utility": slot(inv.utility), "consumable": slot(inv.consumable),
            },
            "wood": u.wood, "stone": u.stone, "boat": u.has_boat, "items": items, "gear": gear, "pack": pack,
        },
        "x": u.x, "y": u.y, "wood": u.wood, "stone": u.stone, "kills": u.kills,
        "targets": gathering_targets(world, u),
    })
}

/// Tells the page, twice a second, how the player characters are doing and which are placed.
pub fn local_publish(time: Res<Time>, sandbox: Res<SandboxRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() || town.world_id.is_empty() {
        return;
    }
    town.publish_in -= time.delta_secs();
    if town.publish_in > 0.0 {
        return;
    }
    town.publish_in = 0.5;
    let world = &sandbox.world;
    let mut players = serde_json::Map::new();
    for (id, uid) in &town.players {
        let Some(u) = world.units.iter().find(|u| u.id == *uid && u.hp > 0.0) else { continue };
        let race = town.sched.characters.get(id).map(|c| c.race).unwrap_or(Race::Human);
        players.insert(id.clone(), unit_view(world, u, race));
    }
    let places: Vec<Value> = places_in(world)
        .into_iter()
        .map(|(n, x0, y0, x1, y1)| json!([n, x0, y0, x1, y1]))
        .collect();
    let names: Vec<&str> = world.units.iter().filter(|u| u.hp > 0.0).map(|u| u.name.as_str()).collect();
    let state = json!({
        "world": town.world_id,
        "names": names,
        "seed": world.seed,
        "places": places,
        "players": players,
    });
    wb_local_publish(&state.to_string());
}
