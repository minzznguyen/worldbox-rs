//! Music as it's seen and heard: notes drifting up from whoever's playing, and the page told who can
//! be heard from here, how loudly and what they're playing, for `web/music.js` to sound.
//!
//! You hear what's played in the room that's on the screen, or out of doors, what's near the middle
//! of it. What's playing is the world's business ([`music`]).

use bevy::prelude::*;
use serde_json::{json, Value};
use worldbox_core::village::music;

use crate::buildings::active_expanded_home;
use crate::render::THIN;
use crate::sprites::{make_rgba_image, UnitVisualPool, INDOORS_SCALE};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_music(what) {
  if (typeof window !== 'undefined') { window.__wbMusicNow = what; if (typeof window.__wbMusic === 'function') window.__wbMusic(what); }
}
"#)]
extern "C" {
    /// Who can be heard playing what.
    fn wb_music(what: &str);
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_music(_what: &str) {}

/// How far off music carries out of doors, in tiles.
const CARRIES: f32 = 46.0;
const MOST_NOTES: usize = 40;

struct Note {
    e: Entity,
    at: Vec2,
    lean: f32,
    z: f32,
    age: f32,
    size: f32,
    room: Option<(usize, usize)>,
}

#[derive(Resource, Default)]
pub struct Music {
    notes: Vec<Note>,
    pictures: Vec<Handle<Image>>,
    /// Seconds to the next note, and how many there have been.
    next: f32,
    count: usize,
    told: String,
    ask_in: f32,
}

/// A quaver, a pair of them and a crotchet, white with a dark edge to be coloured in.
fn pictures(images: &mut Assets<Image>) -> Vec<Handle<Image>> {
    [
        ["...##....", "...###...", "...#.##..", "...#..#..", "...#..#..", ".###.....", "####.....", "####.....", ".##......"],
        ["..######.", "..######.", "..#....#.", "..#....#.", "..#....#.", ".##...##.", "###..###.", "###..###.", ".#....#.."],
        ["....#....", "....#....", "....#....", "....#....", "....#....", "..###....", ".####....", ".####....", "..##....."],
    ]
    .iter()
    .map(|rows| {
        let on = |x: i32, y: i32| (0..9).contains(&x) && (0..9).contains(&y) && rows[y as usize].as_bytes()[x as usize] == b'#';
        let px = (0..121)
            .map(|i| {
                let (x, y) = (i % 11 - 1, i / 11 - 1);
                let edge = (-1..=1).any(|dy| (-1..=1).any(|dx| on(x + dx, y + dy)));
                if on(x, y) { [255; 4] } else if edge { [38, 24, 30, 230] } else { [0; 4] }
            })
            .collect();
        make_rgba_image(images, 11, 11, px)
    })
    .collect()
}

/// How loud somebody `far` tiles off is, out of doors.
fn loudness(far: f32) -> f32 {
    let k = (1.0 - far / CARRIES).clamp(0.0, 1.0);
    (k * k * 10.0).round() / 10.0
}

/// Who can be heard, for the page.
fn heard(sandbox: &SandboxRes, middle: Vec2, played: &str) -> Value {
    let world = &sandbox.world;
    let open = active_expanded_home(sandbox);
    let all: Vec<Value> = world
        .units
        .iter()
        .filter_map(|u| {
            let p = u.playing.as_ref()?;
            let vol = match (open, u.inside_home) {
                (Some(a), Some(b)) if a == b => 1.0,
                (None, None) => {
                    let me = world.units.iter().find(|m| m.own_mind && !played.is_empty() && m.name.eq_ignore_ascii_case(played) && m.inside_home.is_none());
                    let at = me.map_or(middle, |m| Vec2::new(m.x, m.y));
                    loudness(at.distance(Vec2::new(u.x, u.y)))
                }
                _ => 0.0,
            };
            let mine = u.own_mind && !played.is_empty() && u.name.eq_ignore_ascii_case(played);
            (vol > 0.0).then(|| json!({ "id": u.id, "voice": music::VOICES.get(p.voice as usize).unwrap_or(&"guitar"), "title": p.title, "notes": p.notes, "since": p.since, "until": p.until, "vol": vol, "mine": mine }))
        })
        .collect();
    json!(all)
}

pub fn sync_music(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    people: Res<UnitVisualPool>,
    mut images: ResMut<Assets<Image>>,
    mut all: ResMut<Music>,
    cameras: Query<&Transform, With<Camera2d>>,
    mut tf_q: Query<&mut Transform, Without<Camera2d>>,
    vis_q: Query<&Visibility>,
    mut sp_q: Query<&mut Sprite>,
) {
    let all = &mut *all;
    let dt = time.delta_secs().min(0.1);
    if all.pictures.is_empty() {
        all.pictures = pictures(&mut images);
    }
    let open = active_expanded_home(&sandbox);

    // (A few times a second is often enough to look who's about.)
    all.ask_in -= dt;
    if all.ask_in <= 0.0 {
        all.ask_in = 0.2;
        let middle = cameras.iter().next().map_or(Vec2::ZERO, |c| {
            let (w, h) = (crate::render::WORLD_SPRITE_W, crate::render::WORLD_SPRITE_H);
            Vec2::new((c.translation.x / w + 0.5) * worldbox_core::WORLD_W as f32, (0.5 - c.translation.y / h) * worldbox_core::WORLD_H as f32)
        });
        let now = if sandbox.world.units.iter().any(|u| u.playing.is_some()) { heard(&sandbox, middle, &crate::barroom::wb_played_name()).to_string() } else { "[]".to_string() };
        if now != all.told && !(all.told.is_empty() && now == "[]") {
            wb_music(&now);
            all.told = now;
        }
    }

    all.next -= dt;
    if all.next <= 0.0 {
        all.next = 0.42;
        for u in sandbox.world.units.iter().filter(|u| u.playing.is_some()) {
            let Some(them) = people.map.get(&u.id).filter(|v| v.name == u.name) else { continue };
            let seen = vis_q.get(them.root).is_ok_and(|v| *v != Visibility::Hidden) && if u.inside_home.is_some() { open == u.inside_home } else { open.is_none() };
            let Ok(at) = tf_q.get(them.root).map(|t| t.translation) else { continue };
            if !seen || all.notes.len() >= MOST_NOTES {
                continue;
            }
            all.count += 1;
            let n = all.count;
            let grown = if u.inside_home.is_some() { INDOORS_SCALE } else { 1.0 };
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let from = at.truncate() + Vec2::new(side * (3.2 + (n % 3) as f32), 5.0) * grown;
            let size = 4.6 * grown;
            let sprite = Sprite { image: all.pictures[n % 3].clone(), custom_size: Some(Vec2::splat(size)), color: Color::NONE, ..default() };
            let z = at.z + 0.1 * THIN;
            let e = commands.spawn((sprite, Transform::from_translation(from.extend(z)))).id();
            all.notes.push(Note { e, at: from, lean: side * (1.6 + (n % 4) as f32 * 0.5) * grown, z, age: n as f32 % 7.0 * 0.01, size, room: u.inside_home });
        }
    }

    const LASTS: f32 = 1.9;
    all.notes.retain_mut(|n| {
        n.age += dt;
        let k = n.age / LASTS;
        if k >= 1.0 || n.room != open {
            commands.entity(n.e).despawn_recursive();
            return false;
        }
        n.at += Vec2::new(n.lean + (n.age * 5.0).sin() * n.size * 0.5, n.size * 1.5) * dt;
        if let Ok(mut tf) = tf_q.get_mut(n.e) {
            tf.translation = n.at.extend(n.z);
            tf.rotation = Quat::from_rotation_z((n.age * 4.0).sin() * 0.18);
        }
        if let Ok(mut sp) = sp_q.get_mut(n.e) {
            sp.color = Color::srgba(1.0, 0.93, 0.62, (1.0 - k * k) * (n.age / 0.15).min(1.0));
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_carries_so_far_and_fades() {
        assert_eq!((loudness(0.0), loudness(CARRIES), loudness(500.0)), (1.0, 0.0, 0.0));
        assert!(loudness(10.0) > loudness(25.0) && loudness(25.0) > 0.0);
    }
}
