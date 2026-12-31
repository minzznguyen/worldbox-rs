use std::collections::HashMap;

use bevy::prelude::*;
use worldbox_core::{ChatMessage, Unit, World, WorldGenConfig, WorldLayout, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::{SandboxRes, WorldTheme};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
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
export function wb_world_chat(messages) {
  if (typeof window === 'undefined') return;
  window.__wbWorldChat = messages;
  if (typeof window.__wbWorldChatNew === 'function') window.__wbWorldChatNew();
}
export function wb_pop_pinch_zoom() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbPinchQueue) || window.__wbPinchQueue.length === 0) {
    return "";
  }
  return String(window.__wbPinchQueue.shift() || "");
}
"#)]
extern "C" {
    fn wb_pop_world_theme() -> String;
    pub fn wb_open_world_creator();
    /// Gives the page what's in the World Chat (JSON).
    pub fn wb_world_chat(messages: &str);
    pub fn wb_pop_pinch_zoom() -> String;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_world_theme() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_world_creator() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_world_chat(_messages: &str) {}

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
    sandbox.mark_terrain_dirty();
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

#[allow(dead_code)]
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
    /// Whether it's a conversation of whoever's being played.
    pub own: bool,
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

/// How long a speech bubble stays up (8 seconds at 1x), and how long it gets, at the least, before
/// whoever's answered it has theirs.
const BUBBLE_TICKS: u64 = 160;
const FIRST_SAY: u64 = 70;

/// Whether something that's been said is one end of a conversation of somebody's.
fn concerns(m: &ChatMessage, who: Option<&Unit>) -> bool {
    who.is_some_and(|u| m.speaker_id == u.id || m.target_name.eq_ignore_ascii_case(&u.name))
}

/// Which of what's been said is over somebody's head just now. Things said one straight after the
/// other take turns, so a question and its answer can both be read. What `played` says and is told
/// comes before anything that's said by other people, and with a room on the screen only what's
/// said in it counts.
fn on_show<'a>(world: &'a World, played: Option<&Unit>, room: Option<(usize, usize)>) -> Option<&'a ChatMessage> {
    let now = world.tick_count;
    let showing = |wanted: &dyn Fn(&ChatMessage) -> bool| {
        let heard = |m: &ChatMessage| room.is_none() || world.units.iter().any(|u| u.id == m.speaker_id && u.inside_home == room);
        let (mut free, mut up) = (0, None);
        for m in world.chat_messages.iter().filter(|m| wanted(m) && heard(m)) {
            let from = m.created_tick.max(free);
            if from > now {
                break;
            }
            free = from + FIRST_SAY;
            up = (now < from + BUBBLE_TICKS).then_some(m);
        }
        up
    };
    showing(&|m| concerns(m, played)).or_else(|| showing(&|_| true))
}

/// Syncs the floating speech bubble and chat cache deterministically from the authoritative
/// cloud-persisted `sandbox.world.chat_messages` (100% AI-agent driven, consistent across reloads).
/// With the chat folded away, only the conversations of whoever's being played are shown.
pub fn drive_civilian_chat(
    _time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut chat: ResMut<ChatRes>,
) {
    let world = &sandbox.world;
    let played = sandbox.strangers.played(world);
    let room = crate::buildings::active_expanded_home(&sandbox);
    chat.active_bubble = on_show(world, played, room).filter(|m| sandbox.show_chat || concerns(m, played)).map(|m| {
        let speaker = sandbox.strangers.name(&m.speaker_name);
        ActiveBubble {
            speaker_id: m.speaker_id,
            speaker: if m.target_name.is_empty() { speaker.to_string() } else { format!("{speaker} -> {}", sandbox.strangers.name(&m.target_name)) },
            text: m.text.clone(),
            own: concerns(m, played),
        }
    });
}

/// Projects the active speaking civilian's world position into viewport coordinates
/// so the floating speech bubble stays anchored right above their head during pan & zoom.
pub fn position_floating_bubble(
    sandbox: Res<SandboxRes>,
    chat: Res<ChatRes>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut node_q: Query<(&mut Node, &mut Visibility, &ComputedNode), With<FloatingBubbleNode>>,
    mut text_q: Query<&mut Text, With<FloatingBubbleText>>,
) {
    let (Ok((mut node, mut vis, drawn)), Ok(mut text)) = (node_q.get_single_mut(), text_q.get_single_mut())
    else {
        return;
    };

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

    if let Some(home) = crate::buildings::active_expanded_home(&sandbox) {
        if unit.inside_home != Some(home) {
            *vis = Visibility::Hidden;
            return;
        }
    }

    let (Ok(window), Ok((camera, cam_tf))) = (windows.get_single(), camera_q.get_single()) else {
        *vis = Visibility::Hidden;
        return;
    };

    let world_anchor = if let Some((hx, hy)) = unit.inside_home {
        if crate::buildings::is_home_open(&sandbox, hx, hy) {
            crate::buildings::indoor_unit_world_pos_for_sandbox(
                &sandbox,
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

    let Ok(mut vp) = camera.world_to_viewport(cam_tf, Vec3::new(world_anchor.x, world_anchor.y, 0.0))
    else {
        *vis = Visibility::Hidden;
        return;
    };

    // (Whoever's being played hears what's said to them, though whoever says it's off the edge.)
    if bubble.own {
        vp.x = vp.x.clamp(10.0, (window.width() - 10.0).max(10.0));
        vp.y = vp.y.clamp(64.0, (window.height() - 120.0).max(64.0));
    }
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
    // Above their name, however many lines it runs to, so it never hides whoever's talking.
    let tall = drawn.size().y * drawn.inverse_scale_factor();
    let top_px = (vp.y - 42.0 - tall).clamp(62.0, (window.height() - 165.0).max(62.0));
    // (Clear of the page's chat window, in the corner. On a phone that's the whole width.)
    let min_left = if sandbox.show_chat && window.width() >= 640.0 && top_px < 510.0 {
        424.0
    } else {
        12.0
    };
    let inspector_open = sandbox.show_inspector
        && (sandbox.selected_unit.is_some()
            || sandbox.selected_home.is_some()
            || sandbox.selected_kingdom.is_some()
            || sandbox.selected_tile.is_some());
    // (On a phone the inspector's along the bottom.)
    let right_margin = if inspector_open && top_px < 460.0 && window.width() >= 640.0 {
        565.0
    } else {
        270.0
    };
    let max_left = (window.width() - right_margin).max(min_left);
    node.left = Val::Px((vp.x - 90.0).clamp(min_left, max_left));
    node.top = Val::Px(top_px);
    *vis = Visibility::Visible;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_and_its_answer_both_get_read() {
        let mut w = World::generate_for_world_id("norcal-town", 1);
        w.chat_messages.clear();
        let ids: Vec<u32> = (0..3).map(|i| w.spawn_unit(worldbox_core::Race::Human, 120.0 + i as f32, 60.0, Default::default()).unwrap()).collect();
        for (id, name) in ids.iter().zip(["Ann", "Lou", "Alex"]) {
            let u = w.units.iter_mut().find(|u| u.id == *id).unwrap();
            (u.name, u.own_mind, u.inside_home) = (name.into(), name == "Ann", Some(if name == "Alex" { (9, 9) } else { (5, 5) }));
        }
        let at = |w: &World, i: usize| w.units.iter().position(|u| u.id == ids[i]).unwrap();
        w.tick_count = 1000;
        let (ann, lou, alex) = (at(&w, 0), at(&w, 1), at(&w, 2));
        w.push_chat_message(ann, Some("Lou"), "Hello?").unwrap();
        w.push_chat_message(lou, Some("Ann"), "Hello!").unwrap();
        w.tick_count = 1030;
        // (Somebody across town doesn't talk over them.)
        w.push_chat_message(alex, None, "Sorry, I was on mute.").unwrap();
        let me = w.units[ann].clone();
        let up = |w: &mut World, tick: u64, me: Option<&Unit>, room| {
            w.tick_count = tick;
            on_show(w, me, room).map(|m| m.text.clone()).unwrap_or_default()
        };
        for room in [None, Some((5, 5))] {
            assert_eq!(up(&mut w, 1030, Some(&me), room), "Hello?");
            assert_eq!(up(&mut w, 1071, Some(&me), room), "Hello!");
            assert_eq!(up(&mut w, 1229, Some(&me), room), "Hello!");
        }
        assert_eq!(up(&mut w, 1231, Some(&me), Some((5, 5))), "");
        // With nobody being played, everybody has their turn.
        assert_eq!(up(&mut w, 1141, None, None), "Sorry, I was on mute.");
        assert_eq!(up(&mut w, 1141, None, Some((5, 5))), "Hello!");
    }
}
