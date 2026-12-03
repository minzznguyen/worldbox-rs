use std::collections::HashMap;

use bevy::prelude::*;
use worldbox_core::{WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
const _wbChatResults = [];
let _wbChatInFlight = false;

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
"#)]
extern "C" {
    fn wb_chat_in_flight() -> bool;
    fn wb_request_chat(speaker_id: u32, speaker_name: &str, listener_name: &str, payload_json: &str);
    fn wb_pop_chat() -> String;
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
    pub log: Vec<ChatLine>,
    pub active_bubble: Option<ActiveBubble>,
    pub last_quote_by_unit: HashMap<u32, String>,
}

impl Default for ChatRes {
    fn default() -> Self {
        Self {
            // Trigger first LLM civilian chat shortly after launch so players see it quickly
            timer: 1.0,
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
            BackgroundColor(Color::srgba(0.98, 0.97, 0.93, 0.95)),
            BorderColor(Color::srgb(0.22, 0.26, 0.34)),
            BorderRadius::all(Val::Px(8.0)),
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
                TextColor(Color::srgb(0.08, 0.09, 0.12)),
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

    // 2. Count down active floating speech bubble
    if let Some(bubble) = &mut chat.active_bubble {
        bubble.remaining -= dt;
        if bubble.remaining <= 0.0 {
            chat.active_bubble = None;
        }
    }

    // 3. Schedule next civilian chat request when not paused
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

    let wx = (unit.x / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W;
    let wy = (0.5 - unit.y / WORLD_H as f32) * WORLD_SPRITE_H;

    let Ok(vp) = camera.world_to_viewport(cam_tf, Vec3::new(wx, wy, 0.0)) else {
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

    **text = format!("{}: \"{}\"", bubble.speaker, bubble.text);
    node.left = Val::Px((vp.x - 90.0).clamp(12.0, (window.width() - 270.0).max(12.0)));
    node.top = Val::Px((vp.y - 44.0).clamp(62.0, (window.height() - 165.0).max(62.0)));
    *vis = Visibility::Visible;
}
