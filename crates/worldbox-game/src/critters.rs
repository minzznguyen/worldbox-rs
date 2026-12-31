//! Woodland critters native to the coast redwoods: black-tailed deer, western gray squirrels,
//! banana slugs, brush rabbits, California quail, raccoons, gray foxes and striped skunks.
//!
//! They are scenery, drawn by each viewer's page: scattered at random over the grass and the
//! forest floor (the same scatter for every viewer of a world, from its seed), they wander,
//! stop to graze, peck or sit up, and bolt when a person comes close. Squirrels dash for the
//! nearest redwood and go up it for a while. Slugs take no notice of anyone.

use std::collections::HashSet;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{BuildingKind, TileKind, WORLD_H, WORLD_W};

use crate::render::{depth, WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

/// Tells the page how many critters there are and where (tiles), for checking: window.__wbCritters.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_report_critters(s) { if (typeof window !== 'undefined') window.__wbCritters = String(s); }
"#)]
extern "C" {
    fn wb_report_critters(s: &str);
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_report_critters(_s: &str) {}

/// World units per art pixel. People are drawn at 0.8; critters a little finer, so a deer
/// stands a bit under a person's height and a squirrel or slug is small but still seen.
fn px(k: Kind) -> f32 {
    match k {
        Kind::Deer => 0.68,
        Kind::Fox => 0.6,
        Kind::Raccoon => 0.52,
        Kind::Skunk => 0.5,
        Kind::Rabbit => 0.48,
        Kind::Quail => 0.46,
        Kind::Squirrel => 0.44,
        Kind::Slug => 0.32,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Deer,
    Squirrel,
    Slug,
    Rabbit,
    Quail,
    Raccoon,
    Fox,
    Skunk,
}

const KINDS: [Kind; 8] = [
    Kind::Deer,
    Kind::Squirrel,
    Kind::Slug,
    Kind::Rabbit,
    Kind::Quail,
    Kind::Raccoon,
    Kind::Fox,
    Kind::Skunk,
];

/// How each kind lives.
struct Ways {
    /// Tiles a second, ambling and running.
    walk: f32,
    run: f32,
    /// How close (tiles) a person can come before it runs; 0 = never.
    shy: f32,
    /// How far (tiles) it wanders from where it is.
    roam: f32,
    /// Seconds it stays still between strolls (min, max).
    rest: (f32, f32),
    /// Lives under the trees rather than out on the grass.
    forest: bool,
    /// Moves in little hops.
    hops: bool,
}

fn ways(k: Kind) -> Ways {
    match k {
        Kind::Deer => Ways { walk: 0.55, run: 4.2, shy: 5.0, roam: 6.0, rest: (3.0, 9.0), forest: false, hops: false },
        Kind::Squirrel => Ways { walk: 1.6, run: 4.8, shy: 3.5, roam: 4.0, rest: (0.8, 3.5), forest: true, hops: true },
        Kind::Slug => Ways { walk: 0.06, run: 0.06, shy: 0.0, roam: 1.2, rest: (4.0, 12.0), forest: true, hops: false },
        Kind::Rabbit => Ways { walk: 0.9, run: 4.5, shy: 3.5, roam: 3.0, rest: (1.5, 6.0), forest: false, hops: true },
        Kind::Quail => Ways { walk: 0.8, run: 3.4, shy: 3.0, roam: 3.0, rest: (0.6, 2.5), forest: false, hops: false },
        Kind::Raccoon => Ways { walk: 0.6, run: 2.6, shy: 2.5, roam: 5.0, rest: (2.0, 7.0), forest: true, hops: false },
        Kind::Fox => Ways { walk: 0.9, run: 4.0, shy: 4.5, roam: 8.0, rest: (2.0, 6.0), forest: false, hops: false },
        Kind::Skunk => Ways { walk: 0.45, run: 1.4, shy: 2.0, roam: 4.0, rest: (2.0, 8.0), forest: true, hops: false },
    }
}

// ── The art: each kind faces right, as rows of letters, one colour per letter ('.' clear).
// Frames: standing, two walking steps, and its own idle pose (grazing, pecking, sitting up).

const OUT: [u8; 4] = [38, 24, 14, 255];

fn palette(k: Kind) -> Vec<(char, [u8; 4])> {
    let mut p = vec![('O', OUT), ('E', [16, 12, 10, 255]), ('W', [246, 242, 232, 255])];
    let more: &[(char, [u8; 4])] = match k {
        Kind::Deer => &[('B', [150, 110, 72, 255]), ('b', [118, 84, 54, 255]), ('L', [214, 190, 150, 255]), ('T', [44, 32, 24, 255]), ('N', [30, 22, 18, 255])],
        Kind::Squirrel => &[('B', [138, 141, 148, 255]), ('b', [104, 107, 114, 255]), ('L', [236, 233, 224, 255]), ('t', [170, 173, 180, 255])],
        Kind::Slug => &[('Y', [236, 204, 58, 255]), ('y', [196, 160, 30, 255]), ('S', [92, 76, 16, 255])],
        Kind::Rabbit => &[('B', [138, 108, 76, 255]), ('b', [106, 80, 54, 255]), ('L', [212, 194, 168, 255]), ('P', [226, 160, 150, 255])],
        Kind::Quail => &[('G', [118, 128, 146, 255]), ('g', [92, 100, 116, 255]), ('R', [150, 106, 66, 255]), ('C', [214, 196, 150, 255]), ('K', [24, 22, 26, 255])],
        Kind::Raccoon => &[('G', [140, 134, 128, 255]), ('g', [104, 98, 94, 255]), ('M', [32, 28, 28, 255]), ('L', [214, 208, 198, 255])],
        Kind::Fox => &[('G', [142, 142, 144, 255]), ('g', [110, 110, 114, 255]), ('R', [186, 112, 58, 255]), ('L', [238, 232, 220, 255]), ('K', [26, 24, 24, 255])],
        Kind::Skunk => &[('K', [28, 26, 30, 255]), ('k', [52, 50, 56, 255])],
    };
    p.extend_from_slice(more);
    p
}

/// (standing, step 1, step 2, idle pose) for a kind.
fn frames(k: Kind) -> [Vec<&'static str>; 4] {
    // Bodies above the legs, and leg rows for each pose, put together.
    fn with(body: &[&'static str], legs: &[&'static str]) -> Vec<&'static str> {
        body.iter().chain(legs.iter()).copied().collect()
    }
    match k {
        Kind::Deer => {
            let body = [
                "..............O...O.",
                ".............ObO.ObO",
                "..............ObOObO",
                "...............OBBO.",
                "..............OBBBEO",
                "..............OBBBBBO",
                "...............OWBBBN",
                "..............OBWOOO.",
                ".............OBBO....",
                ".OO.........OBBBO....",
                "OTTOOOOOOOOOBBBBO....",
                "OTBBBBBBBBBBBBBBO....",
                ".OBBBBBBBBBBBBBO.....",
                ".OBbLLLLLLLLLbBO.....",
            ];
            let stand = ["..ObO.......ObO......", "..ObO.......ObO......", "..ObO.......ObO......", "..OO........OO......."];
            let step1 = ["..ObO.......ObO......", ".ObO.O.....ObO.O.....", ".ObO..O....ObO..O....", ".OO....O...OO....O..."];
            let step2 = ["..ObO.......ObO......", "...ObO.......ObO.....", "...O.bO......O.bO....", "..OO..OO....OO..OO..."];
            let graze = vec![
                "......................",
                "......................",
                "......................",
                "......................",
                "......................",
                "......................",
                "......................",
                "......................",
                "......................",
                ".OO...................",
                "OTTOOOOOOOOOOO........",
                "OTBBBBBBBBBBBBBO......",
                ".OBBBBBBBBBBBBBBO.....",
                ".OBbLLLLLLLLLbBBBO....",
                "..ObO.......ObOOBBO.O.",
                "..ObO.......ObO.OBBOObO",
                "..ObO.......ObO.OBEBBO.",
                "..OO........OO...OBBN..",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), graze]
        }
        Kind::Squirrel => {
            let body = [
                "OOO......",
                "OttO...O.",
                "OtBtO.OBO",
                ".OtBOOBEBO",
                "..OtBBBBBO",
                "..OBBBBLO.",
            ];
            let stand = ["..ObO.ObO.", "..OO..OO.."];
            let step1 = [".ObO...ObO", ".OO.....OO"];
            let step2 = ["...ObOObO.", "...OO.OO.."];
            let sit = vec![
                ".OOO......",
                "OttOO..OO.",
                "OtBttO.OBO",
                "OtBBtOOBEB",
                ".OtBtOBBBO",
                "..OtOBBLO.",
                "...OBBLLO.",
                "...OBBLBO.",
                "...OObOOO.",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), sit]
        }
        Kind::Slug => {
            let a = vec![
                "............O.O",
                ".....OOOOOO.Y.Y",
                "...OOYYYYYYOYYO",
                ".OOYYSYYYSYYYYO",
                "OyyyyyyyyyyyyyO",
                ".OOOOOOOOOOOOO.",
            ];
            let b = vec![
                ".............O.O",
                "......OOOOOO.Y.Y",
                "...OOOYYYYYYOYYO",
                ".OOYYSYYYYSYYYYO",
                "OyyyyyyyyyyyyyyO",
                ".OOOOOOOOOOOOOO.",
            ];
            [a.clone(), b, a.clone(), a]
        }
        Kind::Rabbit => {
            let body = [
                ".....OO..",
                ".....OPO.",
                "....OBOO.",
                ".O.OBBEBO",
                "OLOBBBBBO",
                "OBBBBBBO.",
                ".OBBBLLO.",
            ];
            let stand = [".ObO.OO..", ".OO......"];
            let step1 = ["OObO..OO.", ".......OO"];
            let step2 = ["..OObOO..", "...OO...."];
            let sit = vec![
                "......OO.",
                "......OPO",
                ".....OBO.",
                ".....OBBO",
                "..O.OBBEB",
                ".OLOBBBBO",
                ".OBBBBBLO",
                ".OBBBBLLO",
                "..OOOOOO.",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), sit]
        }
        Kind::Quail => {
            let body = [
                "....OK.",
                "....KO.",
                "...OGGO",
                "...OGEGO",
                ".OOGGGGO",
                "OgGRGGGO",
                "OgRCRCGO",
                ".OCCCCO.",
            ];
            let stand = ["..O..O..", "..OO.OO."];
            let step1 = [".O....O.", ".OO...OO"];
            let step2 = ["...OO...", "...OOO.."];
            let peck = vec![
                "........",
                "........",
                "........",
                ".OO.....",
                "OgGOOOK.",
                "OgRGGGOK",
                "OgRCRGGGO",
                ".OCCCCOEGO",
                "..O..OOOO.",
                "..OO.OO...",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), peck]
        }
        Kind::Raccoon => {
            let body = [
                "........OO.O.",
                "........OGOGO",
                "OO.....OGGGGO",
                "OMgO..OMMEMMO",
                "OgMgOOGGLLLLO",
                ".OMgGGGGGLOO.",
                "..OGGGGGGGO..",
            ];
            let stand = ["..OgO..OgO...", "..OO...OO...."];
            let step1 = [".OgO.O.OgO.O.", ".OO..OO.OO.OO"];
            let step2 = ["..OgOO..OgOO.", "..OOO...OOO.."];
            let sit = vec![
                "......OO.O..",
                "......OGOGO.",
                "OO...OGGGGO.",
                "OMgO.OMEMMO.",
                "OgMgOGLLLLO.",
                ".OMgOGGGLO..",
                "..OMgGGGGO..",
                "...OGGGGGO..",
                "...OOgOgOO..",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), sit]
        }
        Kind::Fox => {
            let body = [
                "..........O.O.",
                "..........OGO.O",
                "..........OGGGO",
                "OO.......OGGEGGK",
                "OKGO....ORGLLOO.",
                ".OGGOOOOGGGLO...",
                "..OGGGGGGGGRO...",
                "...ORRRRRRRO....",
            ];
            let stand = ["....OgO..OgO...", "....OK...OK...."];
            let step1 = ["...OgO.O.OgO.O.", "...OK..KO.K..KO"];
            let step2 = ["....OgOO..OgOO.", "....OKK...OKK.."];
            let sit = vec![
                ".........O.O.",
                ".........OGOGO",
                ".........OGGGO",
                "........OGGEGGK",
                "........ORGLLO.",
                "OOO....ORGGLO..",
                "OKGGO..OGGGLO..",
                ".OOGGGOGGGLLO..",
                "...OGGGGGGLLO..",
                "....OOOOgOgOO..",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), sit]
        }
        Kind::Skunk => {
            let body = [
                "OOOO......",
                "OWWKO.....",
                "OKWWKO..O.",
                ".OKWKOOOKO",
                "..OKWWWKEKO",
                "..OKKWWKKKO",
                "..OKKKKKKO.",
            ];
            let stand = ["...OkO.OkO.", "...OO..OO.."];
            let step1 = ["..OkO.OkO.O", "..OO..OO..O"];
            let step2 = ["...OkOOkO..", "...OOOOO..."];
            let tail_up = vec![
                ".OOO.......",
                "OWWWO......",
                "OKWWKO.....",
                "OKWWKO.....",
                ".OKWKO..O..",
                ".OKWKOOOKO.",
                "..OKWWWKEKO",
                "..OKKWWKKKO",
                "..OKKKKKKO.",
                "...OkO.OkO.",
                "...OO..OO..",
            ];
            [with(&body, &stand), with(&body, &step1), with(&body, &step2), tail_up]
        }
    }
}

fn make_image(images: &mut Assets<Image>, rows: &[&str], colours: &[(char, [u8; 4])], scale: f32) -> (Handle<Image>, Vec2) {
    let h = rows.len().max(1);
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(1).max(1);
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
    (images.add(img), Vec2::new(w as f32, h as f32) * scale)
}

#[derive(Resource)]
pub struct CritterBank {
    /// Per kind: four frames, each with its drawn size.
    frames: Vec<[(Handle<Image>, Vec2); 4]>,
}

#[derive(Resource, Default)]
pub struct CritterPool {
    seed: u64,
    revision: u64,
    entities: Vec<Entity>,
}

#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Resting,
    Idling,
    Walking,
    Fleeing,
    /// Up a redwood (squirrels), out of sight for a while.
    UpTree,
}

#[derive(Component)]
pub struct Critter {
    kind: Kind,
    /// Where it is and where it's going, in tiles.
    pos: Vec2,
    goal: Vec2,
    doing: Doing,
    timer: f32,
    rng: u64,
    facing_left: bool,
    step: f32,
}

fn next(rng: &mut u64) -> u64 {
    // xorshift64*
    let mut x = *rng;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *rng = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn unit(rng: &mut u64) -> f32 {
    (next(rng) >> 40) as f32 / (1u64 << 24) as f32
}

fn tile_to_world(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

pub fn setup_critters(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let frames = KINDS
        .iter()
        .map(|&k| {
            let pal = palette(k);
            let f = frames(k);
            [
                make_image(&mut images, &f[0], &pal, px(k)),
                make_image(&mut images, &f[1], &pal, px(k)),
                make_image(&mut images, &f[2], &pal, px(k)),
                make_image(&mut images, &f[3], &pal, px(k)),
            ]
        })
        .collect();
    commands.insert_resource(CritterBank { frames });
    commands.insert_resource(CritterPool::default());
}

/// Ground a critter may stand on: grass, forest floor, hills, fields, and the grass under the
/// town's flower beds and the like. Not roads, water, buildings or anyone's lot.
fn ground_ok(world: &worldbox_core::World, blocked: &HashSet<(usize, usize)>, x: i64, y: i64) -> bool {
    if x < 1 || y < 1 || x >= WORLD_W as i64 - 1 || y >= WORLD_H as i64 - 1 {
        return false;
    }
    let (ux, uy) = (x as usize, y as usize);
    if blocked.contains(&(ux, uy)) || world.buildings[uy * WORLD_W + ux] != BuildingKind::None {
        return false;
    }
    let t = world.tile(ux, uy);
    matches!(t, TileKind::Plains | TileKind::Forest | TileKind::Hills | TileKind::Farmland)
        || (t.is_decor() && !t.is_sprite_decor())
}

/// Building lots, with a tile of room round them, that critters keep out of, and anything else that's
/// standing about, trees and all.
fn blocked_tiles(world: &worldbox_core::World) -> HashSet<(usize, usize)> {
    let solid = world.solid();
    let mut out: HashSet<(usize, usize)> =
        (0..WORLD_H).flat_map(|y| (0..WORLD_W).map(move |x| (x, y))).filter(|&(x, y)| solid.on(x, y)).collect();
    for cs in &world.custom_structures {
        if let Some((x0, y0, x1, y1)) = worldbox_core::custom_structure_tile_rect(cs.x, cs.y, cs.footprint) {
            for y in y0.saturating_sub(1)..=(y1 + 1).min(WORLD_H - 1) {
                for x in x0.saturating_sub(1)..=(x1 + 1).min(WORLD_W - 1) {
                    out.insert((x, y));
                }
            }
        }
    }
    out
}

fn near_forest(world: &worldbox_core::World, x: usize, y: usize, r: usize) -> bool {
    let (x0, y0) = (x.saturating_sub(r), y.saturating_sub(r));
    let (x1, y1) = ((x + r).min(WORLD_W - 1), (y + r).min(WORLD_H - 1));
    (y0..=y1).any(|yy| (x0..=x1).any(|xx| world.tile(xx, yy) == TileKind::Forest))
}

/// How many of each kind, and how many go about together.
fn census(kind: Kind) -> (usize, usize) {
    match kind {
        Kind::Deer => (4, 2),
        Kind::Squirrel => (9, 1),
        Kind::Slug => (6, 1),
        Kind::Rabbit => (6, 1),
        Kind::Quail => (3, 4),
        Kind::Raccoon => (3, 1),
        Kind::Fox => (2, 1),
        Kind::Skunk => (2, 1),
    }
}

/// Scatters a fresh set of critters whenever a new world shows (a new seed) or its land changes.
pub fn spawn_critters(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    bank: Res<CritterBank>,
    mut pool: ResMut<CritterPool>,
) {
    let world = &sandbox.world;
    if pool.seed == world.seed && pool.revision == sandbox.terrain_revision && !pool.entities.is_empty() {
        return;
    }
    if pool.seed == world.seed && !pool.entities.is_empty() {
        // Same world, the land changed a little: keep the critters that are here.
        pool.revision = sandbox.terrain_revision;
        return;
    }
    for e in pool.entities.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    pool.seed = world.seed;
    pool.revision = sandbox.terrain_revision;

    let blocked = blocked_tiles(world);
    let mut open = Vec::new();
    let mut woods = Vec::new();
    for y in 1..WORLD_H - 1 {
        for x in 1..WORLD_W - 1 {
            if !ground_ok(world, &blocked, x as i64, y as i64) {
                continue;
            }
            if world.tile(x, y) == TileKind::Forest {
                woods.push((x, y));
            } else if near_forest(world, x, y, 6) {
                open.push((x, y));
            }
        }
    }
    wb_report_critters(&format!("seed {} open {} woods {}", world.seed, open.len(), woods.len()));
    if open.is_empty() && woods.is_empty() {
        return;
    }
    // The middle of the town, if this world has one.
    let town = if world.custom_structures.is_empty() {
        None
    } else {
        let n = world.custom_structures.len() as f32;
        let sx: f32 = world.custom_structures.iter().map(|c| c.x as f32).sum();
        let sy: f32 = world.custom_structures.iter().map(|c| c.y as f32).sum();
        Some((sx / n, sy / n))
    };
    // The town has houses and roads in the way; the woods round it have room for more.
    let roomy = world.custom_structures.len() < 4;
    let mut rng = world.seed ^ 0x9E37_79B9_7F4A_7C15 ^ 0xC0FFEE;
    if rng == 0 {
        rng = 0x1234_5678;
    }
    for &kind in &KINDS {
        let w = ways(kind);
        let (mut groups, size) = census(kind);
        if roomy {
            groups = groups * 3 / 2 + 1;
        }
        let home = if (w.forest && !woods.is_empty()) || open.is_empty() { &woods } else { &open };
        let home_near: Vec<(usize, usize)> = match town {
            Some((cx, cy)) => home
                .iter()
                .copied()
                .filter(|&(x, y)| (x as f32 - cx).abs() < 45.0 && (y as f32 - cy).abs() < 30.0)
                .collect(),
            None => Vec::new(),
        };
        for g in 0..groups {
            // Every other group lives near the town, where people mostly look.
            let pick_from = if g % 2 == 0 && !home_near.is_empty() { &home_near } else { home };
            let (hx, hy) = pick_from[(next(&mut rng) as usize) % pick_from.len()];
            for m in 0..size {
                let (mut x, mut y) = (hx as f32 + 0.5, hy as f32 + 0.5);
                if m > 0 {
                    let (dx, dy) = (unit(&mut rng) * 3.0 - 1.5, unit(&mut rng) * 3.0 - 1.5);
                    if ground_ok(world, &blocked, (x + dx) as i64, (y + dy) as i64) {
                        x += dx;
                        y += dy;
                    }
                }
                let mut own = next(&mut rng) | 1;
                let timer = unit(&mut own) * w.rest.1;
                let (img, size_px) = bank.frames[kind as usize][0].clone();
                let at = tile_to_world(x, y);
                let e = commands
                    .spawn((
                        Sprite { image: img, custom_size: Some(size_px), ..default() },
                        Transform::from_xyz(at.x, at.y + size_px.y * 0.5, depth(y)),
                        Critter {
                            kind,
                            pos: Vec2::new(x, y),
                            goal: Vec2::new(x, y),
                            doing: Doing::Resting,
                            timer,
                            rng: own,
                            facing_left: unit(&mut own) < 0.5,
                            step: 0.0,
                        },
                    ))
                    .id();
                pool.entities.push(e);
            }
        }
    }
}

/// Picks somewhere to stroll to: ground it can stand on, a little way off, along a clear line.
fn pick_goal(world: &worldbox_core::World, blocked: &HashSet<(usize, usize)>, c: &mut Critter, roam: f32) -> Option<Vec2> {
    for _ in 0..8 {
        let ang = unit(&mut c.rng) * std::f32::consts::TAU;
        let d = 0.6 + unit(&mut c.rng) * roam;
        let g = c.pos + Vec2::new(ang.cos(), ang.sin() * 0.7) * d;
        if clear_line(world, blocked, c.pos, g) {
            return Some(g);
        }
    }
    None
}

fn clear_line(world: &worldbox_core::World, blocked: &HashSet<(usize, usize)>, a: Vec2, b: Vec2) -> bool {
    let n = ((b - a).length() * 2.0).ceil().max(1.0) as usize;
    (1..=n).all(|i| {
        let p = a + (b - a) * (i as f32 / n as f32);
        ground_ok(world, blocked, p.x as i64, p.y as i64)
    })
}

#[allow(clippy::type_complexity)]
pub fn animate_critters(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<CritterBank>,
    mut q: Query<(&mut Critter, &mut Transform, &mut Sprite, &mut Visibility)>,
    mut blocked_cache: Local<(u64, u64, HashSet<(usize, usize)>)>,
    mut report_timer: Local<f32>,
) {
    let dt = time.delta_secs().min(0.1);
    let world = &sandbox.world;
    if blocked_cache.0 != world.seed || blocked_cache.1 != sandbox.terrain_revision || blocked_cache.2.is_empty() {
        *blocked_cache = (world.seed, sandbox.terrain_revision, blocked_tiles(world));
    }
    let blocked = &blocked_cache.2;
    // People out of doors, whom critters keep clear of.
    let people: Vec<Vec2> = world
        .units
        .iter()
        .filter(|u| u.inside_home.is_none() && u.hp > 0.0)
        .map(|u| Vec2::new(u.x, u.y))
        .collect();

    *report_timer -= time.delta_secs();
    let reporting = *report_timer <= 0.0;
    if reporting {
        *report_timer = 2.0;
    }
    let mut report = String::new();
    let mut n = 0;
    for (mut c, mut tf, mut sprite, mut vis) in &mut q {
        n += 1;
        if reporting && n <= 60 {
            report.push_str(&format!("{:?}@{:.0},{:.0};", c.kind, c.pos.x, c.pos.y));
        }
        let w = ways(c.kind);
        c.timer -= dt;

        // Somebody close? Run the other way (squirrels make for the nearest redwood).
        if w.shy > 0.0 && c.doing != Doing::UpTree {
            let pos = c.pos;
            if let Some(p) = people.iter().filter(|p| p.distance(pos) < w.shy).min_by(|a, b| {
                a.distance(pos).partial_cmp(&b.distance(pos)).unwrap_or(std::cmp::Ordering::Equal)
            }) {
                if c.doing != Doing::Fleeing {
                    let away = (pos - *p).normalize_or(Vec2::X);
                    let mut goal = None;
                    if c.kind == Kind::Squirrel {
                        goal = nearest_tree(world, pos, 6);
                    }
                    if goal.is_none() {
                        for spread in [0.0f32, 0.6, -0.6, 1.2, -1.2] {
                            let dir = Vec2::from_angle(spread).rotate(away);
                            let g = pos + dir * (w.shy + 2.5);
                            if clear_line(world, blocked, pos, g) {
                                goal = Some(g);
                                break;
                            }
                        }
                    }
                    if let Some(g) = goal {
                        c.goal = g;
                        c.doing = Doing::Fleeing;
                        c.timer = 6.0;
                    }
                }
            }
        }

        match c.doing {
            Doing::Resting | Doing::Idling => {
                if c.timer <= 0.0 {
                    if c.doing == Doing::Resting && unit(&mut c.rng) < 0.45 {
                        c.doing = Doing::Idling;
                        c.timer = 1.5 + unit(&mut c.rng) * 3.0;
                    } else if let Some(g) = pick_goal(world, blocked, &mut c, w.roam) {
                        c.goal = g;
                        c.doing = Doing::Walking;
                        c.timer = 20.0;
                    } else {
                        c.doing = Doing::Resting;
                        c.timer = w.rest.0;
                    }
                }
            }
            Doing::Walking | Doing::Fleeing => {
                let speed = if c.doing == Doing::Fleeing { w.run } else { w.walk };
                let to = c.goal - c.pos;
                let d = to.length();
                let stepd = speed * dt;
                if d <= stepd || c.timer <= 0.0 {
                    if d <= stepd {
                        c.pos = c.goal;
                    }
                    let reached_tree = c.kind == Kind::Squirrel && c.doing == Doing::Fleeing && is_tree(world, c.pos);
                    if reached_tree {
                        c.doing = Doing::UpTree;
                        c.timer = 6.0 + unit(&mut c.rng) * 8.0;
                    } else {
                        c.doing = Doing::Resting;
                        c.timer = w.rest.0 + unit(&mut c.rng) * (w.rest.1 - w.rest.0);
                    }
                } else {
                    let dir = to / d;
                    let next_pos = c.pos + dir * stepd;
                    if ground_ok(world, blocked, next_pos.x as i64, next_pos.y as i64) || c.doing == Doing::Fleeing {
                        c.pos = next_pos;
                    } else {
                        c.doing = Doing::Resting;
                        c.timer = w.rest.0;
                    }
                    if dir.x.abs() > 0.05 {
                        c.facing_left = dir.x < 0.0;
                    }
                    c.step += dt * speed * if w.hops { 3.5 } else { 5.0 };
                }
            }
            Doing::UpTree => {
                if c.timer <= 0.0 {
                    // Back down the trunk.
                    c.pos.y += 0.6;
                    for _ in 0..8 {
                        if blocked.contains(&(c.pos.x as usize, c.pos.y as usize)) {
                            c.pos.y += 0.4;
                        }
                    }
                    c.doing = Doing::Resting;
                    c.timer = w.rest.0;
                }
            }
        }

        // Draw it.
        let frames = &bank.frames[c.kind as usize];
        let moving = matches!(c.doing, Doing::Walking | Doing::Fleeing);
        let frame = if moving {
            if (c.step as i64) % 2 == 0 { 1 } else { 2 }
        } else if c.doing == Doing::Idling {
            3
        } else {
            0
        };
        let (img, size) = &frames[frame];
        if sprite.image != *img {
            sprite.image = img.clone();
        }
        sprite.custom_size = Some(*size);
        sprite.flip_x = c.facing_left;
        let hop = if w.hops && moving { (c.step * std::f32::consts::PI).sin().abs() * 1.6 } else { 0.0 };
        let at = tile_to_world(c.pos.x, c.pos.y);
        tf.translation = Vec3::new(at.x, at.y + size.y * 0.5 + hop, depth(c.pos.y));
        *vis = if c.doing == Doing::UpTree { Visibility::Hidden } else { Visibility::Inherited };
    }
    if !report.is_empty() {
        wb_report_critters(&format!("{n} {report}"));
    }
}

fn is_tree(world: &worldbox_core::World, p: Vec2) -> bool {
    let (x, y) = (p.x.max(0.0) as usize, p.y.max(0.0) as usize);
    x < WORLD_W && y < WORLD_H && world.tile(x, y) == TileKind::Forest
}

fn nearest_tree(world: &worldbox_core::World, p: Vec2, r: i64) -> Option<Vec2> {
    let (px, py) = (p.x as i64, p.y as i64);
    let mut best: Option<(i64, Vec2)> = None;
    for y in (py - r).max(0)..=(py + r).min(WORLD_H as i64 - 1) {
        for x in (px - r).max(0)..=(px + r).min(WORLD_W as i64 - 1) {
            if world.tile(x as usize, y as usize) == TileKind::Forest {
                let d = (x - px).pow(2) + (y - py).pow(2);
                if best.map_or(true, |b| d < b.0) {
                    best = Some((d, Vec2::new(x as f32 + 0.5, y as f32 + 0.5)));
                }
            }
        }
    }
    best.map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_uses_only_its_colours() {
        for k in KINDS {
            let pal = palette(k);
            for f in frames(k) {
                assert!(!f.is_empty());
                for row in f {
                    for ch in row.chars() {
                        assert!(ch == '.' || pal.iter().any(|(c, _)| *c == ch), "{k:?}: '{ch}' has no colour");
                    }
                }
            }
        }
    }
}
