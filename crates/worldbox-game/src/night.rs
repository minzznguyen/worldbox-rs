//! Night and day. The hour is the town clock's (`worldbox_core::daytime`), the same in every world.
//! After sunset a dark veil comes down over everything outdoors, with pools of light left in it
//! where something is lit: street lamps, the fronts of houses people live in, the casino strip, the
//! crater, and the few lights that still burn in the abandoned places. Lit windows and signs shine
//! through it. Indoors it never gets dark.

use std::collections::HashMap;

use bevy::image::ImageSampler;
use bevy::prelude::*;
use worldbox_core::daytime;
use worldbox_core::village::casino_town::{self, CasinoThing};
use worldbox_core::village::coast::{coast_props, CoastThing};
use worldbox_core::village::crater::{CRATER_X, CRATER_Y};
use worldbox_core::village::ghost_town::{is_ghost_town, LIT_LAMP};
use worldbox_core::village::summer_camp::{left_behind, Left};
use worldbox_core::{TileKind, World, WORLD_H, WORLD_W};

use crate::buildings::{active_expanded_home, custom_structure_world_bounds, has_a_scene, CustomStructurePool};
use crate::nephilim::{hash, image_of, tile_to_world};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_town_ms() {
  return typeof window.__wbNowMs === 'function' ? window.__wbNowMs() : Date.now();
}
"#)]
extern "C" {
    fn wb_town_ms() -> f64;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_town_ms() -> f64 {
    // Noon.
    720_000.0
}

/// The real time the town clock is read from (the page sets it right by the server's).
pub fn town_ms() -> i64 {
    wb_town_ms() as i64
}

/// How dark it is out just now, 0 to 1.
pub fn darkness_now() -> f32 {
    daytime::darkness(daytime::minute_exact(town_ms()))
}

/// Above everything outdoors (the birds are at 3.65), below the rooms (18).
const VEIL_Z: f32 = 8.0;
/// For what shines in the dark.
pub const SHINING_Z: f32 = 8.3;
/// Veil dots to a tile.
const DOTS: usize = 2;
/// How much of the ground the veil hides where nothing is lit.
const DEEP: f32 = 0.86;
const NIGHT: [f32; 3] = [7.0, 12.0, 40.0];

const LAMP: [f32; 3] = [255.0, 188.0, 92.0];
const WINDOW: [f32; 3] = [255.0, 170.0, 80.0];
const EMBER: [f32; 3] = [255.0, 104.0, 40.0];

/// A pool of light: where (tiles), how far it reaches (tiles), how bright (0 to 1), its colour.
struct Light {
    x: f32,
    y: f32,
    reach: f32,
    bright: f32,
    color: [f32; 3],
}

/// Everything that's lit after dark in this world.
fn lights(world: &World, coast: Option<usize>, camp: bool) -> Vec<Light> {
    let mut all = Vec::new();
    let mut add = |x: f32, y: f32, reach: f32, bright: f32, color: [f32; 3]| all.push(Light { x, y, reach, bright, color });
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            if world.tile(x, y) == TileKind::LampPost {
                add(x as f32 + 0.5, y as f32 + 0.2, 6.5, 0.95, LAMP);
            }
            if world.buildings[y * WORLD_W + x].is_enterable() {
                add(x as f32 + 0.5, y as f32 + 1.0, 5.0, 0.7, WINDOW);
            }
        }
    }
    let strip = [[255.0, 96.0, 190.0], [255.0, 196.0, 84.0], [96.0, 214.0, 255.0], [255.0, 92.0, 92.0]];
    for (i, cs) in world.custom_structures.iter().enumerate() {
        let (x, y, wide) = (cs.x as f32 + 0.5, cs.y as f32, cs.footprint as f32);
        if cs.creator == casino_town::OWNER {
            add(x, y, wide * 3.4, 0.9, strip[i % 4]);
        } else if !has_a_scene(&cs.creator) && !cs.interior_art.is_empty() {
            add(x, y + 0.6, 2.5 + wide * 1.5, 0.72, WINDOW);
        }
    }
    if world.custom_structures.iter().any(|cs| cs.creator == casino_town::OWNER) {
        for p in &casino_town::PROPS {
            match p.thing {
                CasinoThing::WelcomeSign => add(p.x, p.y - 3.0, 9.0, 0.9, strip[1]),
                CasinoThing::Lights => add(p.x, p.y - 1.5, 6.0, 0.85, LAMP),
                CasinoThing::Fountain => add(p.x, p.y - 1.0, 6.0, 0.8, strip[2]),
                _ => {}
            }
        }
    }
    if world.tile(CRATER_X as usize, CRATER_Y as usize) == TileKind::Abyss {
        add(CRATER_X, CRATER_Y, 26.0, 0.8, EMBER);
    }
    if is_ghost_town(world) {
        // One lamp in the whole town still comes on.
        add(LIT_LAMP.0 + 0.8, LIT_LAMP.1 - 2.2, 8.0, 0.9, LAMP);
    }
    if camp {
        for p in left_behind(world) {
            match p.what {
                Left::Lamp => add(p.x, p.y, 5.5, 0.85, LAMP),
                Left::Fort => add(p.x, p.y, 4.5, 0.7, LAMP),
                Left::FireRing if p.x < 150.0 => add(p.x, p.y - 0.6, 4.0, 0.55, EMBER),
                _ => {}
            }
        }
    }
    if let Some(part) = coast {
        for p in coast_props(part, world) {
            match p.thing {
                CoastThing::Lamp => add(p.x, p.y, 5.5, 0.9, LAMP),
                CoastThing::BaitShack => add(p.x, p.y, 4.5, 0.6, WINDOW),
                CoastThing::Lighthouse => add(p.x, p.y - 7.0, 11.0, 0.7, [255.0, 238.0, 190.0]),
                _ => {}
            }
        }
    }
    all
}

/// The veil: dark blue, thinner and warmer the nearer a light.
fn weave(lights: &[Light]) -> Vec<u8> {
    let (w, h) = (WORLD_W * DOTS, WORLD_H * DOTS);
    // How much dark is left, and the light's colour, weighed by how much falls there.
    let mut dark = vec![1.0f32; w * h];
    let mut warm = vec![[0.0f32; 4]; w * h];
    for l in lights {
        let (cx, cy, r) = (l.x * DOTS as f32, l.y * DOTS as f32, l.reach * DOTS as f32);
        // Seen from above and to the south, so a pool of light is wider than it's deep.
        let deep = r * 0.8;
        for py in ((cy - deep).max(0.0) as usize)..((cy + deep).clamp(0.0, h as f32) as usize) {
            for px in ((cx - r).max(0.0) as usize)..((cx + r).clamp(0.0, w as f32) as usize) {
                let d = ((px as f32 + 0.5 - cx) / r).hypot((py as f32 + 0.5 - cy) / deep);
                if d >= 1.0 {
                    continue;
                }
                let k = l.bright * (1.0 - d * d).powi(2);
                let i = py * w + px;
                dark[i] *= 1.0 - k;
                for c in 0..3 {
                    warm[i][c] += l.color[c] * k;
                }
                warm[i][3] += k;
            }
        }
    }
    let mut raw = Vec::with_capacity(w * h * 4);
    for (d, c) in dark.iter().zip(&warm) {
        let lit = 1.0 - d;
        let alpha = DEEP * d + 0.15 * lit;
        // What tints the ground there: the light's share of what's left of the veil.
        let share = 0.15 * lit / alpha;
        for k in 0..3 {
            let light = if c[3] > 0.0 { c[k] / c[3] } else { 0.0 };
            raw.push((NIGHT[k] + (light - NIGHT[k]) * share) as u8);
        }
        raw.push((alpha * 255.0) as u8);
    }
    raw
}

/// Only what shines in a building's picture: windows with a light on, and lit signs.
fn shine(art: &str, neon: bool) -> Option<(usize, usize, Vec<u8>)> {
    let art = worldbox_core::parse_pixel_art(art, worldbox_core::MAX_STRUCT_ART_DIM).ok()?;
    let mut any = false;
    let raw = art
        .pixels
        .iter()
        .flat_map(|&[r, g, b, a]| {
            let (hi, lo) = (r.max(g).max(b) as i32, r.min(g).min(b) as i32);
            let lamplight = r >= 236 && g >= 176 && (r as i32 - b as i32) >= 60;
            let bright = neon && hi >= 225 && hi - lo >= 90;
            let on = a > 128 && (lamplight || bright);
            any |= on;
            if on { [r, g, b, 255] } else { [0, 0, 0, 0] }
        })
        .collect();
    any.then_some((art.width, art.height, raw))
}

const FIREFLIES: i32 = 70;

#[derive(Component)]
pub struct Firefly {
    /// Its place in the world, in tiles, and its own beat.
    home: Vec2,
    own: f32,
}

#[derive(Resource, Default)]
pub struct NightSky {
    veil: Option<Entity>,
    low_sun: Option<Entity>,
    flies: Vec<Entity>,
    /// What the veil was woven for.
    woven: (String, u64, u64, usize, Option<usize>, bool),
    ready: bool,
    /// Structure -> what shines on it, and where the structure was and how wide (the next world's
    /// may well have the same numbers).
    shining: HashMap<u32, (Entity, usize, usize, u8)>,
    pictures: HashMap<String, Option<Handle<Image>>>,
}

pub fn setup_night(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut sky: ResMut<NightSky>) {
    let size = Vec2::new(WORLD_W as f32, WORLD_H as f32) * 10.0;
    let sheet = |z: f32| (Sprite { custom_size: Some(size), color: Color::NONE, ..default() }, Transform::from_xyz(0.0, 0.0, z), Visibility::Hidden);
    sky.low_sun = Some(commands.spawn(sheet(VEIL_Z - 0.1)).id());
    sky.veil = Some(commands.spawn(sheet(VEIL_Z)).id());
    let glow = (0..81)
        .flat_map(|i| {
            let d = ((i % 9) as f32 - 4.0).hypot((i / 9) as f32 - 4.0) / 4.5;
            let a = if d < 0.3 { 1.0 } else { (1.0 - d).max(0.0) * 0.5 };
            [226, 250, 130, (a * 255.0) as u8]
        })
        .collect();
    let glow = image_of(&mut images, 9, 9, glow);
    for n in 0..FIREFLIES {
        let fly = Firefly { home: Vec2::ZERO, own: hash(n, 3, 901) };
        let sprite = Sprite { image: glow.clone(), custom_size: Some(Vec2::splat(7.0)), ..default() };
        sky.flies.push(commands.spawn((sprite, Transform::from_xyz(0.0, 0.0, SHINING_Z), Visibility::Hidden, fly)).id());
    }
}

/// Where the fireflies are: over grass by the trees, and nowhere in the snow or on the sand.
fn settle(world: &World, n: i32) -> Vec2 {
    let near_trees = |x: i32, y: i32| {
        (-4..=4).any(|d| {
            let (x, y) = ((x + d).clamp(0, WORLD_W as i32 - 1) as usize, (y + d / 2).clamp(0, WORLD_H as i32 - 1) as usize);
            world.tile(x, y) == TileKind::Forest
        })
    };
    (0..30)
        .map(|k| Vec2::new(4.0 + hash(n, k, 902) * (WORLD_W as f32 - 8.0), 4.0 + hash(n, k, 903) * (WORLD_H as f32 - 8.0)))
        .find(|p| world.tile(p.x as usize, p.y as usize) == TileKind::Plains && near_trees(p.x as i32, p.y as i32))
        .unwrap_or(Vec2::splat(-1.0))
}

/// Brings the night on and takes it off again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn fall_of_night(
    time: Res<Time>,
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    coast: Res<crate::coast::CoastScene>,
    camp: Res<crate::summer_camp::SummerScene>,
    ski: Res<crate::ski::SkiScene>,
    houses: Res<CustomStructurePool>,
    mut images: ResMut<Assets<Image>>,
    mut sky: ResMut<NightSky>,
    mut sheets: Query<(&mut Sprite, &mut Visibility), Without<Firefly>>,
    mut flies: Query<(&mut Firefly, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let sky = &mut *sky;
    let world = &sandbox.world;
    let minute = daytime::minute_exact(town_ms());
    let inside = active_expanded_home(&sandbox).is_some();
    let dark = if inside { 0.0 } else { daytime::darkness(minute) };
    let sun = if inside { 0.0 } else { daytime::low_sun(minute) };
    let show = |v: &mut Mut<Visibility>, on: bool| {
        v.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden });
    };

    let here = (crate::input::wb_current_world_id(), world.seed, sandbox.terrain_revision, world.custom_structures.len(), coast.showing, camp.showing());
    // Woven once for each world, as soon as it's wanted (and again if it's built on).
    if dark > 0.0 && (!sky.ready || sky.woven != here) {
        let moved = !sky.ready || sky.woven.0 != here.0 || sky.woven.1 != here.1;
        let raw = weave(&lights(world, coast.showing, camp.showing()));
        let veil = image_of(&mut images, WORLD_W * DOTS, WORLD_H * DOTS, raw);
        if let Some(img) = images.get_mut(&veil) {
            img.sampler = ImageSampler::linear();
        }
        if let Some((mut s, _)) = sky.veil.and_then(|e| sheets.get_mut(e).ok()) {
            s.image = veil;
        }
        if moved {
            for (n, &e) in sky.flies.iter().enumerate() {
                if let Ok((mut f, ..)) = flies.get_mut(e) {
                    f.home = if ski.is_showing() { Vec2::splat(-1.0) } else { settle(world, n as i32) };
                }
            }
        }
        sky.woven = here;
        sky.ready = true;
    }
    if let Some((mut s, mut v)) = sky.veil.and_then(|e| sheets.get_mut(e).ok()) {
        show(&mut v, dark > 0.0);
        s.color = Color::srgba(1.0, 1.0, 1.0, dark);
    }
    if let Some((mut s, mut v)) = sky.low_sun.and_then(|e| sheets.get_mut(e).ok()) {
        show(&mut v, sun > 0.0);
        // Pink in the morning, orange in the evening.
        let (r, g, b) = if minute < 720.0 { (0.62, 0.36, 0.40) } else { (0.66, 0.30, 0.10) };
        s.color = Color::srgba(r, g, b, sun * 0.17);
    }

    // Windows and signs. They come on one house after another.
    let lit = |cs: &worldbox_core::CustomStructure| cs.creator == casino_town::OWNER || !has_a_scene(&cs.creator);
    sky.shining.retain(|id, (e, x, y, wide)| {
        let same = |cs: &worldbox_core::CustomStructure| cs.id == *id && (cs.x, cs.y, cs.footprint) == (*x, *y, *wide) && lit(cs);
        let stays = houses.map.contains_key(id) && world.custom_structures.iter().any(same);
        if !stays {
            commands.entity(*e).despawn();
        }
        stays
    });
    let t = time.elapsed_secs();
    for cs in &world.custom_structures {
        let neon = cs.creator == casino_town::OWNER;
        if !lit(cs) {
            continue;
        }
        let on = ((dark - hash(cs.id as i32, 1, 904) * 0.5) * 4.0).clamp(0.0, 1.0);
        let known = sky.shining.get(&cs.id).map(|s| s.0);
        if on == 0.0 {
            if let Some((_, mut v)) = known.and_then(|e| sheets.get_mut(e).ok()) {
                show(&mut v, false);
            }
            continue;
        }
        // The same picture the house itself is showing.
        let k = if cs.anim_fps > 0 { ((t * cs.anim_fps as f32) as usize + cs.id as usize) % (1 + cs.anim_frames.len()) } else { 0 };
        let art = if k == 0 { &cs.art } else { &cs.anim_frames[k - 1] };
        if !sky.pictures.contains_key(art) {
            let picture = shine(art, neon || cs.rooms().contains("Bar")).map(|(w, h, raw)| image_of(&mut images, w, h, raw));
            sky.pictures.insert(art.clone(), picture);
        }
        let picture = sky.pictures[art].clone();
        let (center, size) = custom_structure_world_bounds(cs, false);
        match known.map(|e| sheets.get_mut(e)) {
            Some(Ok((mut s, mut v))) => {
                show(&mut v, picture.is_some());
                if let Some(p) = picture {
                    s.image = p;
                }
                s.color = Color::srgba(1.0, 1.0, 1.0, on * 0.92);
            }
            Some(Err(_)) => {}
            None => {
                let sprite = Sprite { image: picture.unwrap_or_default(), custom_size: Some(size), color: Color::NONE, ..default() };
                let e = commands.spawn((sprite, Transform::from_xyz(center.x, center.y, SHINING_Z - 0.1), Visibility::Hidden)).id();
                sky.shining.insert(cs.id, (e, cs.x, cs.y, cs.footprint));
            }
        }
    }

    for (f, mut tf, mut s, mut v) in &mut flies {
        let glow = ((t * 0.9 + f.own * 40.0).sin() * 1.6 - 0.5).clamp(0.0, 1.0) * ((dark - 0.5) * 2.0).max(0.0);
        let on = glow > 0.01 && f.home.x > 0.0;
        show(&mut v, on);
        if on {
            let (a, b) = (t * 0.23 + f.own * 50.0, t * 0.17 + f.own * 90.0);
            let at = tile_to_world(f.home.x + a.sin() * 2.2, f.home.y + b.sin() * 1.3 - 0.8);
            tf.translation.x = at.x;
            tf.translation.y = at.y;
            s.color = Color::srgba(1.0, 1.0, 1.0, glow);
        }
    }
}
