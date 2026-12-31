//! What there is of the main quest to be seen in the Nephilim Forest, by whoever's got far enough
//! with it to be looking (`window.__wbQuestStep`): Sawdust's tracks, and what's at the end of them.
//! Nothing here points the way or can be clicked: the character's told what to do in words.

use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::image::ImageSampler;
use worldbox_core::village::quest::{self, Trail};
use worldbox_core::village::{travel, Spot};
use worldbox_core::{WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_quest_step() {
  const n = (typeof window !== 'undefined') ? window.__wbQuestStep : null;
  return typeof n === 'number' ? n : -1;
}
export function wb_pop_face() {
  const q = (typeof window !== 'undefined') && window.__wbFaceAsk;
  return Array.isArray(q) && q.length ? String(q.shift() || '') : '';
}
export function wb_put_face(name, url) {
  if (typeof window !== 'undefined' && typeof window.__wbFaceGot === 'function') window.__wbFaceGot(name, url);
}
export function wb_pop_sprite() {
  const q = (typeof window !== 'undefined') && window.__wbSpriteAsk;
  return Array.isArray(q) && q.length ? String(q.shift() || '') : '';
}
export function wb_put_sprite(name, url) {
  if (typeof window !== 'undefined' && typeof window.__wbSpriteGot === 'function') window.__wbSpriteGot(name, url);
}
"#)]
extern "C" {
    /// How many steps of the main quest whoever's being played has done, or -1.
    fn wb_quest_step() -> i32;
    /// Somebody the page wants a picture of, to go beside what they say.
    fn wb_pop_face() -> String;
    fn wb_put_face(name: &str, url: &str);
    /// Somebody the page wants a transparent full-body battlefield sprite of.
    fn wb_pop_sprite() -> String;
    fn wb_put_sprite(name: &str, url: &str);
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_quest_step() -> i32 {
    -1
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_face() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_put_face(_name: &str, _url: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_sprite() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_put_sprite(_name: &str, _url: &str) {}

/// Something of the main quest's lying on the ground, or a print on the way to it.
#[derive(Component)]
pub struct QuestSign;

/// Which part of the forest there are signs of the quest in, and for somebody how far along.
type Shown = Option<(&'static str, i32)>;

/// Out of doors, what lies flat on the ground is drawn under everybody's feet.
const ON_THE_GROUND: f32 = 1.2;
/// How far apart a dog's prints are, and a giant's, along the way they went.
const PAWS: f32 = 8.0;
const STRIDE: f32 = 64.0;

/// The way from one tile to another by the trails, as points every `every` units with which way
/// they're heading there.
fn along(world: &worldbox_core::World, trail: &Trail, every: f32) -> Vec<(Vec2, Vec2)> {
    let mut way = vec![trail.from];
    way.extend(travel::path(world, trail.from, trail.to));
    // (Eased round the corners, as a dog would go.)
    let raw: Vec<Vec2> = way.iter().map(|&(x, y)| tile_to_world(x as f32 + 0.5, y as f32 + 0.5)).collect();
    let points: Vec<Vec2> = (0..raw.len())
        .map(|i| {
            let near = &raw[i.saturating_sub(3)..(i + 4).min(raw.len())];
            near.iter().sum::<Vec2>() / near.len() as f32
        })
        .collect();
    let mut out = Vec::new();
    let mut left = every;
    for w in points.windows(2) {
        let (mut at, len) = (0.0, w[0].distance(w[1]));
        while len - at >= left {
            at += left;
            left = every;
            out.push((w[0].lerp(w[1], at / len), (w[1] - w[0]) / len));
        }
        left -= len - at;
    }
    out
}

/// Lays out what there is of the quest to be seen in this part of the forest: Sawdust's prints, the
/// ones beside them, and what's at the end of them. Only whoever's looking for him sees any of it.
pub fn sync_quest_signs(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    signs: Query<Entity, With<QuestSign>>,
    mut shown: Local<Shown>,
    mut art_of: Local<Vec<Handle<Image>>>,
) {
    let who = wb_pop_face();
    if !who.is_empty() {
        if let Ok(Some(png)) = crate::local::selfie::render_portrait_png(&sandbox.world, &who) {
            wb_put_face(&who, &crate::local::data_url(&png));
        }
    }
    let who_sprite = wb_pop_sprite();
    if !who_sprite.is_empty() {
        if let Ok(Some(png)) = crate::local::selfie::render_fighter_sprite_png(&sandbox.world, &who_sprite) {
            wb_put_sprite(&who_sprite, &crate::local::data_url(&png));
        }
    }
    let step = wb_quest_step();
    // (The name of the world changes before the world does: it's the forest when it looks like it.)
    let woods = crate::nephilim::in_deep_woods().filter(|_| step >= 0 && worldbox_core::village::deep_woods::is_deep_woods(&sandbox.world));
    let now = woods.map(|w| (w, step));
    if *shown == now {
        return;
    }
    *shown = now;
    for e in &signs {
        commands.entity(e).despawn();
    }
    let Some((slug, step)) = now else { return };
    if art_of.is_empty() {
        let earth = [('O', [38, 28, 18, 150]), ('o', [38, 28, 18, 95])];
        art_of.push(art(&mut images, &[".O.O.", "O.O.O", ".OOO.", "OOOOO", ".O.O."], &earth));
        art_of.push(art(
            &mut images,
            &["..O.O.O.O...", ".OO.O.O.OO..", ".oOOOOOOOOo.", ".OOOOOOOOOO.", ".OOOOOOOOOo.", "..OOOOOOOO..", "..oOOOOOO...", "...OOOOOO...", "...OOOOOo...", "...OOOOO....", "..OOOOOO....", "..OOOOOOo...", "..OOOOOO....", "...oOOo....."],
            &earth,
        ));
    }
    for trail in quest::trails(Spot::from_slug(slug).unwrap_or(Spot::TOWN), step as usize) {
        let mut print = |at: Vec2, to: Vec2, side: f32, size: Vec2, which: usize| {
            let across = Vec2::new(-to.y, to.x) * side;
            commands.spawn((
                QuestSign,
                Sprite { image: art_of[which].clone(), custom_size: Some(size), ..default() },
                Transform::from_translation((at + across).extend(ON_THE_GROUND)).with_rotation(Quat::from_rotation_z(to.y.atan2(to.x) - std::f32::consts::FRAC_PI_2)),
            ));
        };
        for (i, (at, to)) in along(&sandbox.world, &trail, PAWS).into_iter().enumerate() {
            print(at, to, if i % 2 == 0 { 1.3 } else { -1.3 }, Vec2::splat(2.6), 0);
        }
        // (Something else came as far as the stones, and went on with him.)
        if trail.lies.is_none() || step >= 3 {
            for (i, (at, to)) in along(&sandbox.world, &trail, STRIDE).into_iter().enumerate() {
                print(at, to, if i % 2 == 0 { 7.0 } else { -7.0 }, Vec2::new(17.0, 20.0), 1);
            }
        }
        if let Some(Ok(p)) = trail.lies.map(|a| worldbox_core::parse_pixel_art(a, worldbox_core::MAX_STRUCT_ART_DIM)) {
            let at = tile_to_world(trail.to.0 as f32 + 0.5, trail.to.1 as f32 + 0.5);
            let size = Vec2::new(p.width as f32, p.height as f32) * worldbox_core::village::scale::KEEPSAKE;
            let image = crate::sprites::make_rgba_image(&mut images, p.width, p.height, p.pixels.clone());
            commands.spawn((QuestSign, Sprite { image, custom_size: Some(size), ..default() }, Transform::from_translation(at.extend(ON_THE_GROUND + 0.02))));
        }
    }
}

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
