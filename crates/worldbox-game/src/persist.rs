use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use worldbox_core::{
    ActionTarget, AgentAction, AgentActionKind, OfflineAdhocSpec, OfflineAgentSpec, Race,
    RoutineBlock, World, WorldGenConfig, WorldLayout, WORLD_H, WORLD_W,
};

use crate::chat::ChatRes;
use crate::{SandboxRes, WorldTheme};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_pop_restore_payload() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbRestoreQueue) && window.__wbRestoreQueue.length > 0) {
    return String(window.__wbRestoreQueue.shift() || '');
  }
  return '';
}

export function wb_pop_agent_sync_payload() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbAgentSyncQueue) && window.__wbAgentSyncQueue.length > 0) {
    return String(window.__wbAgentSyncQueue.shift() || '');
  }
  return '';
}

export function wb_take_flush_request() {
  if (typeof window !== 'undefined' && window.__wbFlushSnapshotRequested) {
    window.__wbFlushSnapshotRequested = false;
    return true;
  }
  return false;
}

export function wb_push_snapshot(stateB64, themeLine, tickCount, force) {
  if (typeof window !== 'undefined' && typeof window.__wbOnWorldSnapshot === 'function') {
    window.__wbOnWorldSnapshot(stateB64, themeLine, Math.floor(tickCount), !!force);
  }
}

export function wb_pop_focus_unit() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbFocusUnitQueue) && window.__wbFocusUnitQueue.length > 0) {
    return String(window.__wbFocusUnitQueue.shift() || '');
  }
  return '';
}

export function wb_is_authoritative_mode() {
  return typeof window !== 'undefined' && !!window.__wbAuthoritativeMode;
}

export function wb_pop_auth_frame() {
  if (typeof window !== 'undefined' && typeof window.__wbLatestAuthFrame === 'string' && window.__wbLatestAuthFrame.length > 0) {
    const frame = window.__wbLatestAuthFrame;
    window.__wbLatestAuthFrame = '';
    return frame;
  }
  return '';
}

export function wb_pop_unit_deltas() {
  if (typeof window !== 'undefined') {
    if (Array.isArray(window.__wbUnitDeltaQueue) && window.__wbUnitDeltaQueue.length > 0) {
      const frames = window.__wbUnitDeltaQueue.splice(0, window.__wbUnitDeltaQueue.length);
      window.__wbLatestUnitDeltas = '';
      return frames.join('\n---\n');
    }
    if (typeof window.__wbLatestUnitDeltas === 'string' && window.__wbLatestUnitDeltas.length > 0) {
      const frame = window.__wbLatestUnitDeltas;
      window.__wbLatestUnitDeltas = '';
      return frame;
    }
  }
  return '';
}

export function wb_send_auth_speed(speed) {
  if (typeof window !== 'undefined' && typeof window.__wbSendAuthSpeed === 'function') {
    window.__wbSendAuthSpeed(speed);
  }
}

export function wb_send_auth_equip(unitId, itemName) {
  if (typeof window !== 'undefined' && typeof window.__wbSendAuthEquip === 'function') {
    window.__wbSendAuthEquip(unitId, itemName);
  }
}
"#)]
extern "C" {
    fn wb_pop_restore_payload() -> String;
    fn wb_pop_agent_sync_payload() -> String;
    fn wb_take_flush_request() -> bool;
    fn wb_push_snapshot(state_b64: &str, theme_line: &str, tick_count: f64, force: bool);
    fn wb_pop_focus_unit() -> String;
    fn wb_is_authoritative_mode() -> bool;
    fn wb_pop_auth_frame() -> String;
    fn wb_pop_unit_deltas() -> String;
    fn wb_send_auth_speed(speed: u32);
    fn wb_send_auth_equip(unit_id: u32, item_name: &str);
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_restore_payload() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_agent_sync_payload() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_take_flush_request() -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_push_snapshot(_state_b64: &str, _theme_line: &str, _tick_count: f64, _force: bool) {}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_focus_unit() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_is_authoritative_mode() -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_auth_frame() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_unit_deltas() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_send_auth_speed(_speed: u32) {}

#[cfg(not(target_arch = "wasm32"))]
fn wb_send_auth_equip(_unit_id: u32, _item_name: &str) {}

pub fn is_authoritative_mode() -> bool {
    wb_is_authoritative_mode()
}

pub fn send_auth_equip(unit_id: u32, item_name: &str) {
    wb_send_auth_equip(unit_id, item_name);
}

#[derive(Clone, Copy, Debug)]
pub struct UnitPosSample {
    pub tick: u64,
    pub x: f32,
    pub y: f32,
    pub inside_home: Option<(usize, usize)>,
    pub home_room_x: f32,
    pub home_room_y: f32,
}

#[derive(Resource)]
pub struct PersistRes {
    pub save_timer: f32,
    pub last_saved_tick: u64,
    pub last_saved_speed: u32,
    pub force_next_save: bool,
    pub known_agents: Vec<OfflineAgentSpec>,
    pub respawn_timer: f32,
    pub auth_world_seed: u64,
    /// Ordered per-unit server position timeline for constant-velocity jitter-buffer playback
    pub unit_samples: HashMap<u32, VecDeque<UnitPosSample>>,
    pub latest_auth_tick: u64,
    pub playout_tick: f64,
    pub playout_initialized: bool,
}

impl Default for PersistRes {
    fn default() -> Self {
        Self {
            save_timer: 2.0,
            last_saved_tick: 0,
            last_saved_speed: 1,
            force_next_save: false,
            known_agents: Vec::new(),
            respawn_timer: 2.0,
            auth_world_seed: 0,
            unit_samples: HashMap::new(),
            latest_auth_tick: 0,
            playout_tick: 0.0,
            playout_initialized: false,
        }
    }
}

impl PersistRes {
    pub fn push_unit_sample(&mut self, unit_id: u32, sample: UnitPosSample) {
        let q = self.unit_samples.entry(unit_id).or_default();
        if let Some(back) = q.back() {
            if back.inside_home != sample.inside_home || sample.tick < back.tick {
                q.clear();
            } else if back.tick == sample.tick {
                if let Some(last) = q.back_mut() {
                    *last = sample;
                }
                return;
            }
        }
        q.push_back(sample);
        while q.len() > 16 {
            q.pop_front();
        }
    }
}

fn upsert_known_agents(known: &mut Vec<OfflineAgentSpec>, incoming: &[OfflineAgentSpec]) {
    for spec in incoming {
        if let Some(existing) = known
            .iter_mut()
            .find(|a| a.name.eq_ignore_ascii_case(&spec.name))
        {
            *existing = spec.clone();
        } else {
            known.push(spec.clone());
        }
    }
}

fn parse_hex_rgb(s: &str, fallback: [u8; 3]) -> [u8; 3] {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return fallback;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok();
    let g = u8::from_str_radix(&hex[2..4], 16).ok();
    let b = u8::from_str_radix(&hex[4..6], 16).ok();
    match (r, g, b) {
        (Some(r), Some(g), Some(b)) => [r, g, b],
        _ => fallback,
    }
}

pub fn parse_theme_line(raw: &str) -> Option<WorldTheme> {
    let parts: Vec<&str> = raw.split('\t').collect();
    if parts.len() < 18 {
        return None;
    }
    let def = WorldTheme::classic();
    let theme_name = parts[0].trim();
    let clean_name = if theme_name.is_empty() {
        "Custom".to_string()
    } else {
        theme_name.to_string()
    };
    let config = WorldGenConfig {
        theme_name: clean_name,
        layout: WorldLayout::from_key(parts[1]),
        water_level: parts[2].parse().unwrap_or(def.config.water_level),
        forest_density: parts[3].parse().unwrap_or(def.config.forest_density),
        mountain_scale: parts[4].parse().unwrap_or(def.config.mountain_scale),
        lava_chance: parts[5].parse().unwrap_or(0.0),
        ice_chance: parts[6].parse().unwrap_or(0.0),
        glowstone_chance: parts[7].parse().unwrap_or(0.0),
        netherrack_chance: parts[8].parse().unwrap_or(0.0),
    };
    Some(WorldTheme {
        config,
        deep_water: parse_hex_rgb(parts[9], def.deep_water),
        shallow_water: parse_hex_rgb(parts[10], def.shallow_water),
        sand: parse_hex_rgb(parts[11], def.sand),
        plains: parse_hex_rgb(parts[12], def.plains),
        forest: parse_hex_rgb(parts[13], def.forest),
        hills: parse_hex_rgb(parts[14], def.hills),
        mountain: parse_hex_rgb(parts[15], def.mountain),
        accent: parse_hex_rgb(parts[16], def.accent),
        bg_clear: parse_hex_rgb(parts[17], def.bg_clear),
    })
}

fn parse_race(raw: &str) -> Race {
    match raw.trim().to_ascii_lowercase().as_str() {
        "elf" => Race::Elf,
        "dwarf" => Race::Dwarf,
        "orc" => Race::Orc,
        _ => Race::Human,
    }
}

fn parse_agents_and_adhoc<'a, I: Iterator<Item = &'a str>>(
    lines: I,
) -> (Vec<OfflineAgentSpec>, Vec<OfflineAdhocSpec>) {
    let mut agents = Vec::new();
    let mut adhoc = Vec::new();

    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        match cols[0] {
            "A" if cols.len() >= 5 => {
                let name = cols[1].trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let race = parse_race(cols[2]);
                let home_x = cols[3]
                    .parse::<usize>()
                    .unwrap_or(WORLD_W / 2)
                    .clamp(1, WORLD_W - 2);
                let home_y = cols[4]
                    .parse::<usize>()
                    .unwrap_or(WORLD_H / 2)
                    .clamp(1, WORLD_H - 2);
                let mut routine = Vec::new();
                if let Some(rspec) = cols.get(5) {
                    for (idx, item) in rspec.split(';').enumerate() {
                        let f: Vec<&str> = item.split(',').collect();
                        if f.len() >= 3 {
                            let start_minute = f[0].parse::<u16>().unwrap_or(0).min(1439);
                            let end_minute = f[1].parse::<u16>().unwrap_or(1440).clamp(1, 1440);
                            if end_minute > start_minute {
                                if let Ok(kind) = AgentActionKind::parse(f[2]) {
                                    let poi = f
                                        .get(3)
                                        .map(|s| s.trim())
                                        .filter(|s| !s.is_empty())
                                        .map(|s| ActionTarget::Poi(s.to_string()));
                                    routine.push(RoutineBlock {
                                        id: format!("r-{}", idx),
                                        start_minute,
                                        end_minute,
                                        action: AgentAction {
                                            kind,
                                            target: poi,
                                            message: None,
                                            topic: None,
                                        },
                                        priority: 0,
                                    });
                                }
                            }
                        }
                    }
                }
                agents.push(OfflineAgentSpec {
                    name,
                    race,
                    home_x,
                    home_y,
                    routine,
                });
            }
            "H" if cols.len() >= 3 => {
                let character_name = cols[1].trim().to_string();
                if character_name.is_empty() {
                    continue;
                }
                if let Ok(kind) = AgentActionKind::parse(cols[2]) {
                    let target = cols
                        .get(3)
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .map(|s| {
                            if let Some((xs, ys)) = s.split_once(',') {
                                if let (Ok(x), Ok(y)) = (xs.trim().parse::<usize>(), ys.trim().parse::<usize>()) {
                                    return ActionTarget::Coords(
                                        x.min(WORLD_W - 1),
                                        y.min(WORLD_H - 1),
                                    );
                                }
                            }
                            ActionTarget::Poi(s.to_string())
                        });
                    let message = cols
                        .get(4)
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string());
                    adhoc.push(OfflineAdhocSpec {
                        character_name,
                        action: AgentAction {
                            kind,
                            target,
                            message,
                            topic: None,
                        },
                    });
                }
            }
            _ => {}
        }
    }

    (agents, adhoc)
}

/// Restores a persistent world snapshot from JS/Supabase and runs O(1) Routine math catch-up
/// plus real array/physics ticks ONLY for due Ad-hoc events.
pub fn poll_world_restore(
    mut sandbox: ResMut<SandboxRes>,
    mut chat: ResMut<ChatRes>,
    mut clear_color: ResMut<ClearColor>,
    mut persist: ResMut<PersistRes>,
) {
    let raw = wb_pop_restore_payload();
    if raw.is_empty() || wb_is_authoritative_mode() {
        return;
    }

    let mut lines = raw.lines();
    let state_b64 = lines.next().unwrap_or("").trim();
    let theme_line = lines.next().unwrap_or("").trim();
    let time_line = lines.next().unwrap_or("0\t0");
    let mut tparts = time_line.split('\t');
    let elapsed_secs: u64 = tparts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minute_of_day: u16 = tparts.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let (agents, due_adhoc) = parse_agents_and_adhoc(lines);
    persist.known_agents = agents.clone();
    persist.respawn_timer = 2.0;

    let mut restored_from_snapshot = false;
    if !state_b64.is_empty() {
        if let Ok((world, saved_speed)) = World::from_snapshot_b64_with_speed(state_b64) {
            sandbox.world = world;
            sandbox.mark_terrain_dirty();
            sandbox.sim_speed = saved_speed;
            persist.last_saved_speed = saved_speed;
            persist.force_next_save = true;
            restored_from_snapshot = true;
        }
    }

    if !theme_line.is_empty() {
        if let Some(theme) = parse_theme_line(theme_line) {
            clear_color.0 = Color::srgb(
                theme.bg_clear[0] as f32 / 255.0,
                theme.bg_clear[1] as f32 / 255.0,
                theme.bg_clear[2] as f32 / 255.0,
            );
            sandbox.theme = theme;
            sandbox.theme_line = theme_line.to_string();
        }
    }

    if restored_from_snapshot || !agents.is_empty() || !due_adhoc.is_empty() {
        let sim_speed = sandbox.sim_speed;
        let report = sandbox.world.fast_forward_offline(
            if restored_from_snapshot {
                elapsed_secs
            } else {
                0
            },
            sim_speed,
            minute_of_day,
            &agents,
            &due_adhoc,
        );
        sandbox.mark_terrain_dirty();
        if restored_from_snapshot {
            sandbox.selected_unit = None;
            sandbox.selected_dragon = None;
            sandbox.selected_kingdom = None;
            sandbox.selected_tile = None;
            sandbox.selected_home = None;
            chat.log.clear();
            chat.active_bubble = None;
        }

        // Fit the entire world map when multiple agents inhabit the world so everyone is visible together
        if agents.len() >= 2 {
            sandbox.pending_camera_focus = false;
            sandbox.pending_camera_cmd = Some(crate::CameraCommand::FitWorld);
        } else if restored_from_snapshot {
            sandbox.pending_camera_focus = true;
        }

        // Immediately push updated snapshot back to JS/Supabase after catch-up or initial agent spawn
        if !restored_from_snapshot || report.effective_elapsed_secs > 0 || report.adhoc_executed > 0
        {
            let b64 = sandbox.world.to_snapshot_b64_with_speed(sandbox.sim_speed);
            wb_push_snapshot(
                &b64,
                &sandbox.theme_line,
                sandbox.world.tick_count as f64,
                !restored_from_snapshot,
            );
            persist.last_saved_tick = sandbox.world.tick_count;
            persist.last_saved_speed = sandbox.sim_speed;
            persist.save_timer = 5.0;
        }
    }
}

/// Applies live authoritative `world_state` snapshots streamed from the Render simulation server.
/// The browser acts strictly as a read-only camera while connected, so reloading never alters state.
pub fn poll_authoritative_frame(
    mut sandbox: ResMut<SandboxRes>,
    mut clear_color: ResMut<ClearColor>,
    mut persist: ResMut<PersistRes>,
) {
    let raw = wb_pop_auth_frame();
    if !raw.is_empty() {
        let mut lines = raw.lines();
        let state_b64 = lines.next().unwrap_or("").trim();
        let theme_line = lines.next().unwrap_or("").trim();

        if !state_b64.is_empty() {
            if let Ok((mut world, server_speed)) = World::from_snapshot_b64_with_speed(state_b64) {
                let new_seed = world.seed;
                let unit_count = world.units.len();
                let snap_tick = world.tick_count;
                let seed_changed = persist.auth_world_seed != new_seed;
                if seed_changed {
                    persist.unit_samples.clear();
                    persist.latest_auth_tick = snap_tick;
                    persist.playout_initialized = false;
                } else {
                    persist.latest_auth_tick = persist.latest_auth_tick.max(snap_tick);
                    // Preserve client-known indoor positions if this full frame didn't change the world seed
                    if sandbox.world.seed == new_seed {
                        for incoming in &mut world.units {
                            if let Some(prev) = sandbox.world.units.iter().find(|u| u.id == incoming.id) {
                                if prev.inside_home.is_some() && incoming.inside_home == prev.inside_home {
                                    incoming.home_room_x = prev.home_room_x;
                                    incoming.home_room_y = prev.home_room_y;
                                }
                            }
                        }
                    }
                }
                for u in &world.units {
                    persist.push_unit_sample(
                        u.id,
                        UnitPosSample {
                            tick: snap_tick,
                            x: u.x,
                            y: u.y,
                            inside_home: u.inside_home,
                            home_room_x: u.home_room_x,
                            home_room_y: u.home_room_y,
                        },
                    );
                }
                world.knows_what(&sandbox.world);
                sandbox.world = world;
                sandbox.mark_terrain_dirty();
                sandbox.sim_speed = server_speed;
                persist.last_saved_speed = server_speed;
                persist.last_saved_tick = sandbox.world.tick_count;

                if seed_changed {
                    persist.auth_world_seed = new_seed;
                    sandbox.selected_unit = None;
                    sandbox.selected_dragon = None;
                    sandbox.selected_kingdom = None;
                    sandbox.selected_tile = None;
                    sandbox.selected_home = None;
                    if unit_count >= 2 {
                        sandbox.pending_camera_focus = false;
                        sandbox.pending_camera_cmd = Some(crate::CameraCommand::FitWorld);
                    } else {
                        sandbox.pending_camera_focus = true;
                    }
                }
            }
        }

        if !theme_line.is_empty() && theme_line != sandbox.theme_line {
            if let Some(theme) = parse_theme_line(theme_line) {
                clear_color.0 = Color::srgb(
                    theme.bg_clear[0] as f32 / 255.0,
                    theme.bg_clear[1] as f32 / 255.0,
                    theme.bg_clear[2] as f32 / 255.0,
                );
                sandbox.theme = theme;
                sandbox.theme_line = theme_line.to_string();
                sandbox.mark_terrain_dirty();
            }
        }
    }

    let delta_raw = wb_pop_unit_deltas();
    if !delta_raw.is_empty() {
        for frame in delta_raw.split("\n---\n") {
            if frame.trim().is_empty() {
                continue;
            }
            let mut lines = frame.lines();
            let mut frame_tick = sandbox.world.tick_count;
            if let Some(header) = lines.next() {
                let mut hp = header.split('\t');
                if let Some(tick) = hp.next().and_then(|s| s.parse::<u64>().ok()) {
                    if tick < sandbox.world.tick_count {
                        continue;
                    }
                    frame_tick = tick;
                    if tick >= sandbox.world.tick_count {
                        sandbox.world.tick_count = tick;
                        persist.last_saved_tick = tick;
                    }
                    persist.latest_auth_tick = persist.latest_auth_tick.max(tick);
                }
                if let Some(spd) = hp.next().and_then(|s| s.parse::<u32>().ok()) {
                    sandbox.sim_speed = spd;
                    persist.last_saved_speed = spd;
                }
            }
            for line in lines {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() < 12 {
                    continue;
                }
                let Ok(uid) = cols[0].parse::<u32>() else {
                    continue;
                };
                if let Some(u) = sandbox.world.units.iter_mut().find(|u| u.id == uid) {
                    if let Ok(x) = cols[1].parse::<f32>() {
                        u.x = x;
                    }
                    if let Ok(y) = cols[2].parse::<f32>() {
                        u.y = y;
                    }
                    if let Ok(hp) = cols[3].parse::<f32>() {
                        u.hp = hp;
                    }
                    if let Ok(wood) = cols[4].parse::<u8>() {
                        u.wood = wood;
                    }
                    if let Ok(stone) = cols[5].parse::<u8>() {
                        u.stone = stone;
                    }
                    u.has_boat = cols[6] == "1";
                    if let Ok(af) = cols[7].parse::<u8>() {
                        u.attack_flash = af;
                    }
                    let hx = cols[8].parse::<i32>().unwrap_or(-1);
                    let hy = cols[9].parse::<i32>().unwrap_or(-1);
                    u.inside_home = if hx >= 0 && hy >= 0 {
                        Some((hx as usize, hy as usize))
                    } else {
                        None
                    };
                    if let Ok(rx) = cols[10].parse::<f32>() {
                        u.home_room_x = rx;
                    }
                    if let Ok(ry) = cols[11].parse::<f32>() {
                        u.home_room_y = ry;
                    }
                    let sample = UnitPosSample {
                        tick: frame_tick,
                        x: u.x,
                        y: u.y,
                        inside_home: u.inside_home,
                        home_room_x: u.home_room_x,
                        home_room_y: u.home_room_y,
                    };
                    persist.push_unit_sample(uid, sample);
                }
            }
        }
    }
}

/// Injects newly joined personal AI agents or newly due Ad-hoc events while the game is open,
/// auto-respawns any persistent AI character that died live, and handles Locate-on-Map requests.
pub fn poll_live_agent_sync(
    time: Res<Time>,
    mut sandbox: ResMut<SandboxRes>,
    mut persist: ResMut<PersistRes>,
) {
    let focus_name = wb_pop_focus_unit();
    if let Some(name) = focus_name.strip_suffix("@lock") {
        if sandbox.lock.as_ref().map_or(true, |l| l.name != name) {
            sandbox.lock = Some(crate::input::Lock::on(name));
        }
    } else if focus_name == "@unlock" {
        sandbox.lock = None;
    } else if !focus_name.is_empty() {
        sandbox.pending_focus_unit = Some(focus_name);
    }

    if wb_is_authoritative_mode() {
        return;
    }

    let raw = wb_pop_agent_sync_payload();
    if !raw.is_empty() {
        let mut lines = raw.lines();
        let minute_of_day: u16 = lines
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        let (agents, due_adhoc) = parse_agents_and_adhoc(lines);
        if !agents.is_empty() {
            upsert_known_agents(&mut persist.known_agents, &agents);
        }
        if !agents.is_empty() || !due_adhoc.is_empty() {
            let sim_speed = sandbox.sim_speed;
            let report = sandbox.world.fast_forward_offline(
                0,
                sim_speed,
                minute_of_day,
                &agents,
                &due_adhoc,
            );
            if report.adhoc_executed > 0 || report.agents_synced > 0 {
                sandbox.mark_terrain_dirty();
                persist.force_next_save = true;
            }
        }
    }

    // Live auto-respawn + live routine evaluation
    if !persist.known_agents.is_empty() {
        persist.respawn_timer -= time.delta_secs().min(0.25);
        if persist.respawn_timer <= 0.0 {
            persist.respawn_timer = 2.0;
            let mut any_respawned = false;
            for spec in &persist.known_agents {
                if sandbox.world.ensure_agent_alive(spec) {
                    any_respawned = true;
                }
            }
            sandbox.world.step_live_routines(&persist.known_agents);
            if any_respawned {
                persist.force_next_save = true;
            }
        }
    }
}

/// Periodically exports compact RLE world snapshots (~6-18 KB) + user's sim_speed to JS -> localStorage + Supabase
/// when running in fallback local mode. In authoritative server mode, only forwards speed changes to the server.
pub fn drive_world_autosave(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut persist: ResMut<PersistRes>,
) {
    if wb_is_authoritative_mode() {
        if sandbox.sim_speed != persist.last_saved_speed {
            persist.last_saved_speed = sandbox.sim_speed;
            wb_send_auth_speed(sandbox.sim_speed);
        }
        return;
    }

    let dt = time.delta_secs().min(0.25);
    persist.save_timer -= dt;

    let explicit_flush = wb_take_flush_request();
    let tick_changed = sandbox.world.tick_count != persist.last_saved_tick;
    let speed_changed = sandbox.sim_speed != persist.last_saved_speed;

    if explicit_flush
        || speed_changed
        || persist.force_next_save
        || (persist.save_timer <= 0.0 && tick_changed)
    {
        let force = persist.force_next_save || speed_changed;
        persist.force_next_save = false;
        persist.save_timer = 5.0;
        persist.last_saved_tick = sandbox.world.tick_count;
        persist.last_saved_speed = sandbox.sim_speed;
        let b64 = sandbox.world.to_snapshot_b64_with_speed(sandbox.sim_speed);
        wb_push_snapshot(
            &b64,
            &sandbox.theme_line,
            sandbox.world.tick_count as f64,
            force,
        );
    }
}
