//! The quest the player is following, shown in the world: a gold pin bobbing over the place the
//! quest sends them to, a magnifying glass over their character's head (they're out looking),
//! and a soft ring on the ground at the spot. The page says what to show through
//! `window.__wbQuest = { who, tx, ty, top }` (the spot on the ground and the tile row of its
//! roof; missing when a quest has no place), and
//! asks the camera to go there by setting `window.__wbQuestFocus = true`.

use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::image::ImageSampler;
use worldbox_core::{WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::sprites::UnitVisualPool;
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_quest_target() {
  const q = (typeof window !== 'undefined') ? window.__wbQuest : null;
  if (!q || !q.who) return '';
  const n = (v) => (typeof v === 'number' && isFinite(v)) ? String(v) : '';
  return n(q.tx) + '|' + n(q.ty) + '|' + n(q.top) + '|' + String(q.who);
}
export function wb_take_quest_focus() {
  if (typeof window === 'undefined' || !window.__wbQuestFocus) return false;
  window.__wbQuestFocus = false;
  return true;
}
"#)]
extern "C" {
    fn wb_quest_target() -> String;
    fn wb_take_quest_focus() -> bool;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_quest_target() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_take_quest_focus() -> bool {
    false
}

#[derive(Component)]
pub struct QuestPin;

#[derive(Component)]
pub struct QuestSeeker;

#[derive(Resource, Default)]
pub struct QuestMarker {
    who: String,
    /// The spot on the ground, and where the pin floats (over the roof or sign).
    target: Option<Vec2>,
    pin_at: Option<Vec2>,
    poll: f32,
}

/// Above the world and its people, below a building's opened-up inside (z 18+).
const PIN_Z: f32 = 12.0;

fn tile_to_world(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

/// Pixel art from rows of letters, one colour per letter ('.' is clear).
fn art(images: &mut Assets<Image>, rows: &[&str], colours: &[(char, [u8; 4])]) -> Handle<Image> {
    let h = rows.len();
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let mut raw = Vec::with_capacity(w * h * 4);
    for r in rows {
        let cs: Vec<char> = r.chars().collect();
        for x in 0..w {
            let c = cs.get(x).copied().unwrap_or('.');
            let px = colours.iter().find(|(k, _)| *k == c).map(|(_, v)| *v).unwrap_or([0, 0, 0, 0]);
            raw.extend_from_slice(&px);
        }
    }
    let mut img = Image::new(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

const OUTLINE: [u8; 4] = [43, 26, 12, 255];

pub fn setup_quest_marker(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // A gold map pin with a "!" on it.
    let pin = art(
        &mut images,
        &[
            "...OOOOO...",
            "..OhhGGGO..",
            ".OhGGdGGGO.",
            "OhGGGdGGGGO",
            "OGGGGdGGGGO",
            "OGGGGdGGGsO",
            "OGGGGGGGGsO",
            "OGGGGdGGGsO",
            ".OGGGGGGsO.",
            "..OGGGGsO..",
            "...OGGsO...",
            "....OGO....",
            ".....O.....",
        ],
        &[('O', OUTLINE), ('G', [242, 201, 76, 255]), ('h', [255, 243, 176, 255]), ('s', [196, 140, 30, 255]), ('d', [90, 42, 10, 255])],
    );
    // A magnifying glass in a round cream badge with a little tail: they're out looking.
    let glass = art(
        &mut images,
        &[
            "....OOOOOOO....",
            "..OOcccccccOO..",
            ".OcccOOOOcccsO.",
            ".OccOLLLLOccsO.",
            "OccOLWWLLLOccsO",
            "OccOLWLLLLOccsO",
            "OccOLLLLLLOccsO",
            "OccOLLLLLLOccsO",
            "OcccOLLLLOccssO",
            ".OcccOOOOBBcsO.",
            ".OcccccccOBBsO.",
            "..OOssccssOBO..",
            "....OOOsOOOO...",
            "......OsO......",
            ".......O.......",
        ],
        &[('O', OUTLINE), ('c', [255, 246, 222, 255]), ('s', [214, 196, 160, 255]), ('L', [150, 210, 248, 255]),
          ('W', [255, 255, 255, 255]), ('B', [122, 75, 42, 255])],
    );
    commands.insert_resource(QuestMarker::default());
    commands.spawn((
        QuestPin,
        Sprite { image: pin, custom_size: Some(Vec2::new(11.0, 13.0) * 1.3), ..default() },
        Transform::from_xyz(0.0, 0.0, PIN_Z),
        Visibility::Hidden,
    ));
    commands.spawn((
        QuestSeeker,
        Sprite { image: glass, custom_size: Some(Vec2::new(15.0, 15.0)), ..default() },
        Transform::from_xyz(0.0, 0.0, PIN_Z),
        Visibility::Hidden,
    ));
}

#[allow(clippy::type_complexity)]
pub fn sync_quest_marker(
    time: Res<Time>,
    mut sandbox: ResMut<SandboxRes>,
    pool: Res<UnitVisualPool>,
    mut marker: ResMut<QuestMarker>,
    mut pin_q: Query<(&mut Transform, &mut Visibility), (With<QuestPin>, Without<QuestSeeker>)>,
    mut seek_q: Query<(&mut Transform, &mut Visibility), (With<QuestSeeker>, Without<QuestPin>)>,
    mut gizmos: Gizmos,
) {
    marker.poll -= time.delta_secs();
    if marker.poll <= 0.0 {
        marker.poll = 0.25;
        let raw = wb_quest_target();
        let mut parts = raw.splitn(4, '|');
        let tx = parts.next().and_then(|v| v.parse::<f32>().ok());
        let ty = parts.next().and_then(|v| v.parse::<f32>().ok());
        let top = parts.next().and_then(|v| v.parse::<f32>().ok());
        marker.who = parts.next().unwrap_or("").to_string();
        marker.target = match (tx, ty) {
            (Some(x), Some(y)) => Some(tile_to_world(x, y)),
            _ => None,
        };
        marker.pin_at = match (tx, top.or(ty)) {
            (Some(x), Some(y)) => Some(tile_to_world(x, y)),
            _ => None,
        };
    }
    let t = time.elapsed_secs();

    // Where the character is: their drawn spot, or over the building they're inside.
    let who = marker.who.clone();
    let seeker_at = if who.is_empty() {
        None
    } else {
        sandbox
            .world
            .units
            .iter()
            .find(|u| u.name.eq_ignore_ascii_case(&who))
            .map(|u| match u.inside_home {
                // Inside: over the building's roof.
                Some((hx, hy)) => tile_to_world(hx as f32 + 0.5, hy as f32) + Vec2::new(0.0, 22.0),
                None => pool
                    .map
                    .get(&u.id)
                    .map(|v| Vec2::new(v.vis_wx, v.vis_wy))
                    .unwrap_or_else(|| tile_to_world(u.x, u.y) + Vec2::new(0.0, 2.0)),
            })
    };

    if wb_take_quest_focus() {
        sandbox.pending_focus_tile = marker.target.or(seeker_at);
    }

    if let Ok((mut tf, mut vis)) = pin_q.get_single_mut() {
        match (marker.target, marker.pin_at) {
            (Some(p), Some(top)) => {
                let bob = (t * 3.2).sin() * 1.6;
                tf.translation = Vec3::new(top.x, top.y + 18.0 + bob, PIN_Z);
                *vis = Visibility::Visible;
                // A ring on the ground that breathes, so the spot reads from far out.
                let r = 9.0 + (t * 2.0).sin().abs() * 3.0;
                let col = Color::srgba(1.0, 0.82, 0.3, 0.85);
                let ground = p;
                gizmos.ellipse_2d(Isometry2d::from_translation(ground), Vec2::new(r, r * 0.55), col);
                gizmos.ellipse_2d(Isometry2d::from_translation(ground), Vec2::new(r * 0.6, r * 0.33), col.with_alpha(0.5));
            }
            _ => *vis = Visibility::Hidden,
        }
    }

    if let Ok((mut tf, mut vis)) = seek_q.get_single_mut() {
        match seeker_at {
            Some(p) => {
                let sway = (t * 2.4).sin() * 0.12;
                tf.translation = Vec3::new(p.x, p.y + 18.0 + (t * 4.0).sin().abs() * 1.5, PIN_Z);
                tf.rotation = Quat::from_rotation_z(sway);
                *vis = Visibility::Visible;
                // A faint dotted trail from the character towards the spot.
                if let Some(goal) = marker.target {
                    let d = goal - p;
                    let len = d.length();
                    if len > 24.0 {
                        let dir = d / len;
                        let step = 7.0;
                        let shift = (t * 10.0) % step;
                        let mut s = 10.0 + shift;
                        while s < (len - 12.0).min(220.0) {
                            let a = p + dir * s;
                            gizmos.line_2d(a, a + dir * 2.5, Color::srgba(1.0, 0.86, 0.4, 0.75));
                            s += step;
                        }
                    }
                }
            }
            None => *vis = Visibility::Hidden,
        }
    }
}
