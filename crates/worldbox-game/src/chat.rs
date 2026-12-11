use std::collections::HashMap;

use bevy::prelude::*;
use worldbox_core::{BuildingKind, World, WorldGenConfig, WorldLayout, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::{SandboxRes, WorldTheme};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
const _wbChatResults = [];
let _wbChatInFlight = false;
const _wbBuildResults = [];
let _wbBuildInFlight = false;

export function wb_chat_in_flight() {
  return _wbChatInFlight;
}

export function wb_request_chat(speakerId, speakerName, listenerName, payloadJson) {
  if (_wbChatInFlight) return;
  _wbChatInFlight = true;
  fetch('/api/chat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: payloadJson,
  })
    .then((r) => (r.ok ? r.text() : ''))
    .then((text) => {
      const clean = (text || '').trim();
      if (clean.length > 0) {
        _wbChatResults.push(`${speakerId}\t${speakerName}\t${listenerName}\t${clean}`);
      }
    })
    .catch(() => {})
    .finally(() => {
      _wbChatInFlight = false;
    });
}

export function wb_pop_chat() {
  return _wbChatResults.length > 0 ? _wbChatResults.shift() : '';
}

export function wb_build_in_flight() {
  return _wbBuildInFlight;
}

export function wb_request_build_decision(kingdomId, builderId, builderName, kingdomName, payloadJson) {
  if (_wbBuildInFlight) return;
  _wbBuildInFlight = true;
  fetch('/api/build_decision', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: payloadJson,
  })
    .then((r) => (r.ok ? r.text() : ''))
    .then((text) => {
      const clean = (text || '').trim();
      if (clean.length > 0) {
        const parts = clean.split('\t');
        const bKey = (parts[0] || '').trim();
        const reason = (parts[1] || '').trim();
        if (bKey.length > 0) {
          _wbBuildResults.push(`${kingdomId}\t${builderId}\t${builderName}\t${kingdomName}\t${bKey}\t${reason}`);
        }
      }
    })
    .catch(() => {})
    .finally(() => {
      _wbBuildInFlight = false;
    });
}

export function wb_pop_build_decision() {
  return _wbBuildResults.length > 0 ? _wbBuildResults.shift() : '';
}

export function wb_pop_world_theme() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbThemeQueue) && window.__wbThemeQueue.length > 0) {
    return String(window.__wbThemeQueue.shift() || '');
  }
  return '';
}

export function wb_open_world_creator() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenWorldCreator === 'function') {
    window.__wbOpenWorldCreator();
  }
}
export function wb_pop_pinch_zoom() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbPinchQueue) || window.__wbPinchQueue.length === 0) {
    return "";
  }
  return String(window.__wbPinchQueue.shift() || "");
}
"#)]
extern "C" {
    fn wb_chat_in_flight() -> bool;
    fn wb_request_chat(speaker_id: u32, speaker_name: &str, listener_name: &str, payload_json: &str);
    fn wb_pop_chat() -> String;
    fn wb_build_in_flight() -> bool;
    fn wb_request_build_decision(
        kingdom_id: u32,
        builder_id: u32,
        builder_name: &str,
        kingdom_name: &str,
        payload_json: &str,
    );
    fn wb_pop_build_decision() -> String;
    fn wb_pop_world_theme() -> String;
    pub fn wb_open_world_creator();
    pub fn wb_pop_pinch_zoom() -> String;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_chat_in_flight() -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_request_chat(_speaker_id: u32, _speaker_name: &str, _listener_name: &str, _payload_json: &str) {}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_chat() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_build_in_flight() -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_request_build_decision(
    _kingdom_id: u32,
    _builder_id: u32,
    _builder_name: &str,
    _kingdom_name: &str,
    _payload_json: &str,
) {
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_build_decision() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_world_theme() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_world_creator() {}

#[cfg(not(target_arch = "wasm32"))]
pub fn wb_pop_pinch_zoom() -> String {
    String::new()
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

/// Polls JS `window.__wbThemeQueue` when the user submits a custom world prompt in the World Creator modal.
pub fn poll_world_theme(
    mut sandbox: ResMut<SandboxRes>,
    mut chat: ResMut<ChatRes>,
    mut clear_color: ResMut<ClearColor>,
    mut persist: ResMut<crate::persist::PersistRes>,
) {
    let raw = wb_pop_world_theme();
    if raw.is_empty() {
        return;
    }
    let parts: Vec<&str> = raw.split('\t').collect();
    if parts.len() < 18 {
        return;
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
    let theme = WorldTheme {
        config: config.clone(),
        deep_water: parse_hex_rgb(parts[9], def.deep_water),
        shallow_water: parse_hex_rgb(parts[10], def.shallow_water),
        sand: parse_hex_rgb(parts[11], def.sand),
        plains: parse_hex_rgb(parts[12], def.plains),
        forest: parse_hex_rgb(parts[13], def.forest),
        hills: parse_hex_rgb(parts[14], def.hills),
        mountain: parse_hex_rgb(parts[15], def.mountain),
        accent: parse_hex_rgb(parts[16], def.accent),
        bg_clear: parse_hex_rgb(parts[17], def.bg_clear),
    };

    clear_color.0 = Color::srgb(
        theme.bg_clear[0] as f32 / 255.0,
        theme.bg_clear[1] as f32 / 255.0,
        theme.bg_clear[2] as f32 / 255.0,
    );
    sandbox.seed_counter = sandbox.seed_counter.wrapping_add(211);
    sandbox.world = World::generate_empty_with_config(sandbox.seed_counter, &config);
    sandbox.theme = theme;
    sandbox.theme_line = raw;
    sandbox.sim_speed = 1;
    sandbox.selected_unit = None;
    sandbox.selected_dragon = None;
    sandbox.selected_kingdom = None;
    sandbox.selected_tile = None;
    sandbox.selected_home = None;
    sandbox.pending_camera_focus = true;
    chat.log.clear();
    chat.active_bubble = None;
    chat.last_quote_by_unit.clear();
    chat.timer = 1.0;
    chat.build_timer = 2.2;
    persist.known_agents.clear();
    persist.force_next_save = true;
}

#[derive(Debug, Clone)]
pub struct ChatLine {
    pub speaker_id: u32,
    pub speaker: String,
    pub listener: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ActiveBubble {
    pub speaker_id: u32,
    pub speaker: String,
    pub text: String,
    pub remaining: f32,
}

#[derive(Resource)]
pub struct ChatRes {
    pub timer: f32,
    pub build_timer: f32,
    pub log: Vec<ChatLine>,
    pub active_bubble: Option<ActiveBubble>,
    pub last_quote_by_unit: HashMap<u32, String>,
}

impl Default for ChatRes {
    fn default() -> Self {
        Self {
            // Trigger first LLM civilian chat shortly after launch so players see it quickly
            timer: 1.0,
            build_timer: 2.2,
            log: Vec::new(),
            active_bubble: None,
            last_quote_by_unit: HashMap::new(),
        }
    }
}

#[derive(Component)]
pub struct FloatingBubbleNode;

#[derive(Component)]
pub struct FloatingBubbleText;

pub fn spawn_floating_bubble(mut commands: Commands) {
    commands
        .spawn((
            FloatingBubbleNode,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-999.0),
                top: Val::Px(-999.0),
                max_width: Val::Px(260.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.96)),
            BorderColor(Color::WHITE),
            BorderRadius::all(Val::Px(0.0)),
            Visibility::Hidden,
            ZIndex(15),
        ))
        .with_children(|b| {
            b.spawn((
                FloatingBubbleText,
                Text::new(""),
                TextFont {
                    font_size: 11.5,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Periodically picks two nearby civilians and asks our local Qwen2.5-0.5B server
/// for ONE short casual sentence, then displays it both in the chat feed and as a speech bubble.
pub fn drive_civilian_chat(
    time: Res<Time>,
    mut sandbox: ResMut<SandboxRes>,
    mut chat: ResMut<ChatRes>,
) {
    let dt = time.delta_secs().min(0.1);

    // 1. Poll any completed LLM reply from JS fetch bridge
    loop {
        let raw = wb_pop_chat();
        if raw.is_empty() {
            break;
        }
        let mut parts = raw.splitn(4, '\t');
        if let (Some(id_s), Some(speaker), Some(listener), Some(text)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        {
            if let Ok(speaker_id) = id_s.parse::<u32>() {
                chat.last_quote_by_unit
                    .insert(speaker_id, text.to_string());
                chat.log.push(ChatLine {
                    speaker_id,
                    speaker: speaker.to_string(),
                    listener: listener.to_string(),
                    text: text.to_string(),
                });
                if chat.log.len() > 5 {
                    chat.log.remove(0);
                }
                chat.active_bubble = Some(ActiveBubble {
                    speaker_id,
                    speaker: speaker.to_string(),
                    text: text.to_string(),
                    remaining: 5.2,
                });
            }
        }
    }

    // 1b. Poll any completed LLM building decision from JS fetch bridge
    loop {
        let raw = wb_pop_build_decision();
        if raw.is_empty() {
            break;
        }
        let mut parts = raw.splitn(6, '\t');
        if let (
            Some(kid_s),
            Some(bid_s),
            Some(builder_name),
            Some(kingdom_name),
            Some(bkey),
            Some(reason),
        ) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) {
            if let (Ok(kingdom_id), Ok(builder_id), Some(kind)) = (
                kid_s.parse::<u32>(),
                bid_s.parse::<u32>(),
                BuildingKind::from_llm_key(bkey),
            ) {
                let reason_clean = reason.trim().to_string();
                if sandbox
                    .world
                    .apply_build_decision(kingdom_id, kind, reason_clean.clone())
                {
                    let line = if reason_clean.is_empty() {
                        format!("Let's build a {} for {}!", kind.name(), kingdom_name)
                    } else {
                        format!("Let's build a {} - {}!", kind.name(), reason_clean)
                    };
                    chat.last_quote_by_unit.insert(builder_id, line.clone());
                    chat.log.push(ChatLine {
                        speaker_id: builder_id,
                        speaker: builder_name.to_string(),
                        listener: kingdom_name.to_string(),
                        text: line.clone(),
                    });
                    if chat.log.len() > 5 {
                        chat.log.remove(0);
                    }
                    chat.active_bubble = Some(ActiveBubble {
                        speaker_id: builder_id,
                        speaker: builder_name.to_string(),
                        text: line,
                        remaining: 4.5,
                    });
                }
            }
        }
    }

    // 2. Count down active floating speech bubble
    if let Some(bubble) = &mut chat.active_bubble {
        bubble.remaining -= dt;
        if bubble.remaining <= 0.0 {
            chat.active_bubble = None;
        }
    }

    // 3. Schedule next civilian chat & LLM building decision request when not paused
    if sandbox.sim_speed == 0 {
        return;
    }
    chat.timer -= dt;
    if chat.timer <= 0.0 && !wb_chat_in_flight() {
        chat.timer = 3.6;
        if let Some(pair) = sandbox.world.find_chat_pair() {
            let payload = format!(
                "{{\"speaker\":\"{}\",\"race\":\"{}\",\"traits\":\"{}\",\"listener\":\"{}\",\"kingdom\":\"{}\",\"topic\":\"{}\",\"war\":{},\"fire\":{},\"tech\":{}}}",
                escape_json(&pair.speaker_name),
                pair.speaker_race.name(),
                escape_json(&pair.speaker_traits),
                escape_json(&pair.listener_name),
                escape_json(&pair.kingdom_name),
                escape_json(pair.topic),
                pair.at_war,
                pair.nearby_fire,
                pair.tech_level
            );
            wb_request_chat(
                pair.speaker_id,
                &pair.speaker_name,
                &pair.listener_name,
                &payload,
            );
        }
    }

    chat.build_timer -= dt;
    if chat.build_timer <= 0.0 && !wb_build_in_flight() {
        chat.build_timer = 5.0;
        if let Some(req) = sandbox.world.find_build_decision_request() {
            let payload = format!(
                "{{\"kingdom\":\"{}\",\"race\":\"{}\",\"pop\":{},\"war\":{},\"tech\":{},\"wood\":{},\"stone\":{},\"iron\":{},\"gold\":{},\"diamond\":{},\"redstone\":{},\"glowstone\":{},\"atk\":{},\"def\":{}}}",
                escape_json(&req.kingdom_name),
                req.race.name(),
                req.pop,
                req.at_war,
                req.tech_level,
                req.wood,
                req.stone,
                req.iron,
                req.gold,
                req.diamond,
                req.redstone,
                req.glowstone,
                req.atk_buildings,
                req.def_buildings
            );
            wb_request_build_decision(
                req.kingdom_id,
                req.builder_id,
                &req.builder_name,
                &req.kingdom_name,
                &payload,
            );
        }
    }
}

/// Projects the active speaking civilian's world position into viewport coordinates
/// so the floating speech bubble stays anchored right above their head during pan & zoom.
pub fn position_floating_bubble(
    sandbox: Res<SandboxRes>,
    chat: Res<ChatRes>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut node_q: Query<(&mut Node, &mut Visibility), With<FloatingBubbleNode>>,
    mut text_q: Query<&mut Text, With<FloatingBubbleText>>,
) {
    let (Ok((mut node, mut vis)), Ok(mut text)) = (node_q.get_single_mut(), text_q.get_single_mut())
    else {
        return;
    };

    if !sandbox.show_chat {
        *vis = Visibility::Hidden;
        return;
    }

    let Some(bubble) = &chat.active_bubble else {
        *vis = Visibility::Hidden;
        return;
    };

    let Some(unit) = sandbox
        .world
        .units
        .iter()
        .find(|u| u.id == bubble.speaker_id)
    else {
        *vis = Visibility::Hidden;
        return;
    };

    let (Ok(window), Ok((camera, cam_tf))) = (windows.get_single(), camera_q.get_single()) else {
        *vis = Visibility::Hidden;
        return;
    };

    let world_anchor = if let Some((hx, hy)) = unit.inside_home {
        if crate::buildings::is_home_open(&sandbox, hx, hy) {
            crate::buildings::indoor_unit_world_pos_for_world(
                &sandbox.world,
                hx,
                hy,
                unit.home_room_x,
                unit.home_room_y,
            )
        } else if let Some(cs) = sandbox.world.custom_house_at(hx, hy) {
            let (center, sz) = crate::buildings::custom_structure_world_bounds(cs, false);
            center + Vec2::new(0.0, sz.y * 0.45)
        } else {
            let bkind = sandbox.world.buildings[hy * WORLD_W + hx];
            crate::buildings::building_world_center(hx, hy, bkind)
                + Vec2::new(0.0, crate::buildings::building_world_size(bkind).y * 0.45)
        }
    } else {
        Vec2::new(
            (unit.x / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
            (0.5 - unit.y / WORLD_H as f32) * WORLD_SPRITE_H,
        )
    };

    let Ok(vp) = camera.world_to_viewport(cam_tf, Vec3::new(world_anchor.x, world_anchor.y, 0.0))
    else {
        *vis = Visibility::Hidden;
        return;
    };

    // Hide if outside safe map viewport bounds
    if vp.x < 10.0
        || vp.x > window.width() - 10.0
        || vp.y < 64.0
        || vp.y > window.height() - 120.0
    {
        *vis = Visibility::Hidden;
        return;
    }

    **text = format!("* {}: \"{}\"", bubble.speaker, bubble.text);
    let top_px = (vp.y - 44.0).clamp(62.0, (window.height() - 165.0).max(62.0));
    let min_left = if sandbox.show_chat && top_px < 310.0 {
        360.0
    } else {
        12.0
    };
    let inspector_open = sandbox.show_inspector
        && (sandbox.selected_unit.is_some()
            || sandbox.selected_kingdom.is_some()
            || sandbox.selected_tile.is_some());
    let right_margin = if inspector_open && top_px < 460.0 {
        565.0
    } else {
        270.0
    };
    let max_left = (window.width() - right_margin).max(min_left);
    node.left = Val::Px((vp.x - 90.0).clamp(min_left, max_left));
    node.top = Val::Px(top_px);
    *vis = Visibility::Visible;
}
