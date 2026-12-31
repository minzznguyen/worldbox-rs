use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{AttackAnimKind, BuildingKind, TileKind, WORLD_H, WORLD_W};

use crate::pixel_art::{self, is_animated_tile};
use crate::SandboxRes;

pub const PX_PER_TILE: usize = pixel_art::PX_PER_TILE; // 16x16 per tile (3840x2400 total)
pub const WORLD_SPRITE_W: f32 = WORLD_W as f32 * 10.0; // 2400.0
pub const WORLD_SPRITE_H: f32 = WORLD_H as f32 * 10.0; // 1500.0

const CHUNK_TILES_W: usize = 20;
const CHUNK_TILES_H: usize = 25;
const CHUNK_COLS: usize = WORLD_W / CHUNK_TILES_W; // 12
const CHUNK_ROWS: usize = WORLD_H / CHUNK_TILES_H; // 6
const _: () = assert!(CHUNK_COLS * CHUNK_TILES_W == WORLD_W);
const _: () = assert!(CHUNK_ROWS * CHUNK_TILES_H == WORLD_H);
const CHUNK_PX_W: usize = CHUNK_TILES_W * PX_PER_TILE; // 320 px
const CHUNK_PX_H: usize = CHUNK_TILES_H * PX_PER_TILE; // 400 px
const CHUNK_WORLD_W: f32 = WORLD_SPRITE_W / CHUNK_COLS as f32; // 200.0
const CHUNK_WORLD_H: f32 = WORLD_SPRITE_H / CHUNK_ROWS as f32; // 250.0

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TileSig {
    pub tile: TileKind,
    pub building: BuildingKind,
    pub damaged: bool,
    pub owner: u32,
    pub on_fire: bool,
    pub border_mask: u8,
    pub wall_mask: u8,
    /// Road markings, path edge mask, or decor neighbour mask.
    pub road_mask: u8,
}

impl TileSig {
    fn empty() -> Self {
        Self {
            tile: TileKind::DeepOcean,
            building: BuildingKind::None,
            damaged: false,
            owner: 0,
            on_fire: false,
            border_mask: 0,
            wall_mask: 0,
            road_mask: 0,
        }
    }
}

/// Lane markings for a road tile:
/// bits 0-3 = double yellow centre line on this tile's bottom / top / right / left edge;
/// bits 4-7 = shoulder + white edge line on the top / bottom / left / right (no road beyond).
fn road_mask_at(world: &worldbox_core::World, x: usize, y: usize) -> u8 {
    let road = |dx: isize, dy: isize| -> bool {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        nx >= 0
            && ny >= 0
            && (nx as usize) < WORLD_W
            && (ny as usize) < WORLD_H
            && world.tiles[ny as usize * WORLD_W + nx as usize].is_road()
    };
    let mut m = 0u8;
    let run_h = |oy: isize| (road(-1, 0) && road(-1, oy)) || (road(1, 0) && road(1, oy));
    if road(0, 1) && !road(0, -1) && !road(0, 2) && run_h(1) {
        m |= 1;
    }
    if road(0, -1) && !road(0, 1) && !road(0, -2) && run_h(-1) {
        m |= 2;
    }
    let run_v = |ox: isize| (road(0, -1) && road(ox, -1)) || (road(0, 1) && road(ox, 1));
    if road(1, 0) && !road(-1, 0) && !road(2, 0) && run_v(1) {
        m |= 4;
    }
    if road(-1, 0) && !road(1, 0) && !road(-2, 0) && run_v(-1) {
        m |= 8;
    }
    // (Where there's a sidewalk it has a kerb of its own, and the asphalt runs up to that.)
    let verge = |dx: isize, dy: isize| {
        let (nx, ny) = (x as isize + dx, y as isize + dy);
        let kerb = nx >= 0 && ny >= 0 && (nx as usize) < WORLD_W && (ny as usize) < WORLD_H && {
            let t = world.tiles[ny as usize * WORLD_W + nx as usize];
            // (Nor does it stop short where it turns to dirt.)
            t == TileKind::Sidewalk || t == TileKind::Path && dy == 0 || t.is_sprite_decor() && stands_on(world, nx as usize, ny as usize) == ON_SIDEWALK
        };
        !road(dx, dy) && !kerb
    };
    if verge(0, -1) {
        m |= 16;
    }
    if verge(0, 1) {
        m |= 32;
    }
    if verge(-1, 0) {
        m |= 64;
    }
    if verge(1, 0) {
        m |= 128;
    }
    m
}

/// Which way the traffic goes over a zebra crossing: 1 for left and right, 0 for up and down.
fn crossing_mask_at(world: &worldbox_core::World, x: usize, y: usize) -> u8 {
    let road = |nx: usize| nx < WORLD_W && world.tiles[y * WORLD_W + nx].is_road();
    (road(x.wrapping_sub(1)) && road(x + 1)) as u8
}

/// Which sides of a dirt path meet other ground (not dirt path or road):
/// bits 0-3 = top / bottom / left / right; bits 4-7 = the four outer corners.
fn path_edge_mask_at(world: &worldbox_core::World, x: usize, y: usize) -> u8 {
    let joined = |dx: isize, dy: isize| -> bool {
        let (nx, ny) = (x as isize + dx, y as isize + dy);
        nx >= 0 && ny >= 0 && (nx as usize) < WORLD_W && (ny as usize) < WORLD_H && {
            let t = world.tiles[ny as usize * WORLD_W + nx as usize];
            t.is_paved() || t.is_sprite_decor() && stands_on(world, nx as usize, ny as usize) != 0
        }
    };
    let mut m = 0u8;
    if !joined(0, -1) {
        m |= 1;
    }
    if !joined(0, 1) {
        m |= 2;
    }
    if !joined(-1, 0) {
        m |= 4;
    }
    if !joined(1, 0) {
        m |= 8;
    }
    if !joined(-1, -1) {
        m |= 16;
    }
    if !joined(1, -1) {
        m |= 32;
    }
    if !joined(-1, 1) {
        m |= 64;
    }
    if !joined(1, 1) {
        m |= 128;
    }
    m
}

/// How a sidewalk meets what's round it. Bits 0-3: asphalt above / below / to the left / to the right
/// (where the kerb goes). Bits 4-7: open ground there.
fn kerb_mask_at(world: &worldbox_core::World, x: usize, y: usize) -> u8 {
    let mut m = 0u8;
    for (i, (dx, dy)) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)].into_iter().enumerate() {
        let (nx, ny) = (x as isize + dx, y as isize + dy);
        if nx < 0 || ny < 0 || nx as usize >= WORLD_W || ny as usize >= WORLD_H {
            continue;
        }
        let (nx, ny) = (nx as usize, ny as usize);
        let t = world.tiles[ny * WORLD_W + nx];
        if t.is_road() {
            m |= 1 << i;
        } else if !t.is_paved() && !(t.is_sprite_decor() && stands_on(world, nx, ny) == ON_SIDEWALK) {
            m |= 16 << i;
        }
    }
    m
}

/// What a standing piece of decor has under it, going by what's round it (see `stands_on`).
/// (The lowest four bits are for the kerb, as in `kerb_mask_at`.)
pub const ON_SIDEWALK: u8 = 16;
pub const ON_DIRT: u8 = 32;

/// The ground a lamp, a bench or the like was put down on: the sidewalk or the path if it's in the
/// line of one, or else grass (0).
fn stands_on(world: &worldbox_core::World, x: usize, y: usize) -> u8 {
    // (What's next to it that way, past anything else that's standing there.)
    let past = |dx: isize, dy: isize| {
        (1..=4)
            .map_while(|n| {
                let (nx, ny) = (x as isize + dx * n, y as isize + dy * n);
                (nx >= 0 && ny >= 0 && (nx as usize) < WORLD_W && (ny as usize) < WORLD_H).then(|| world.tiles[ny as usize * WORLD_W + nx as usize])
            })
            .find(|t| !t.is_sprite_decor())
    };
    let (up, down, left, right) = (past(0, -1), past(0, 1), past(-1, 0), past(1, 0));
    for (kind, on) in [(TileKind::Sidewalk, ON_SIDEWALK), (TileKind::Path, ON_DIRT)] {
        let kind = Some(kind);
        let round = [up, down, left, right].iter().filter(|t| **t == kind).count();
        if left == kind && right == kind || up == kind && down == kind || round >= 2 && ![up, down, left, right].contains(&Some(TileKind::Plains)) {
            return on;
        }
    }
    0
}

/// Which sides of a tile meet another tile of the same kind (for edging flower beds and
/// joining picket fences): bit 0 = top, 1 = bottom, 2 = left, 3 = right.
fn same_kind_mask_at(world: &worldbox_core::World, x: usize, y: usize, kind: TileKind) -> u8 {
    let same = |dx: isize, dy: isize| -> bool {
        let (nx, ny) = (x as isize + dx, y as isize + dy);
        nx >= 0
            && ny >= 0
            && (nx as usize) < WORLD_W
            && (ny as usize) < WORLD_H
            && world.tiles[ny as usize * WORLD_W + nx as usize] == kind
    };
    let mut m = 0u8;
    if same(0, -1) {
        m |= 1;
    }
    if same(0, 1) {
        m |= 2;
    }
    if same(-1, 0) {
        m |= 4;
    }
    if same(1, 0) {
        m |= 8;
    }
    m
}

#[derive(Resource)]
pub struct WorldCanvasRes {
    pub chunks: Vec<Handle<Image>>,
    pub tile_cache: Vec<TileSig>,
    pub last_anim_tick: usize,
    pub last_seed: u64,
    pub last_show_borders: bool,
    pub last_theme_plains: [u8; 3],
    pub last_terrain_revision: u64,
    pub has_animated_tiles: bool,
    pub force_full_redraw: bool,
}

pub fn setup_world_canvas(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        Camera2d,
        OrthographicProjection {
            scale: 0.58,
            ..OrthographicProjection::default_2d()
        },
    ));

    let mut chunks = Vec::with_capacity(CHUNK_COLS * CHUNK_ROWS);
    for cy in 0..CHUNK_ROWS {
        for cx in 0..CHUNK_COLS {
            let mut image = Image::new_fill(
                Extent3d {
                    width: CHUNK_PX_W as u32,
                    height: CHUNK_PX_H as u32,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                &[20, 68, 118, 255],
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            );
            image.sampler = ImageSampler::nearest();
            let handle = images.add(image);

            let wx = -WORLD_SPRITE_W * 0.5 + (cx as f32 + 0.5) * CHUNK_WORLD_W;
            let wy = WORLD_SPRITE_H * 0.5 - (cy as f32 + 0.5) * CHUNK_WORLD_H;
            commands.spawn((
                Sprite {
                    image: handle.clone(),
                    custom_size: Some(Vec2::new(CHUNK_WORLD_W, CHUNK_WORLD_H)),
                    ..default()
                },
                Transform::from_xyz(wx, wy, 0.0),
            ));
            chunks.push(handle);
        }
    }

    commands.insert_resource(WorldCanvasRes {
        chunks,
        tile_cache: vec![TileSig::empty(); WORLD_W * WORLD_H],
        last_anim_tick: usize::MAX,
        last_seed: u64::MAX,
        last_show_borders: true,
        last_theme_plains: [0, 0, 0],
        last_terrain_revision: 0,
        has_animated_tiles: true,
        force_full_redraw: true,
    });
}

#[inline]
fn tile_to_world(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

#[inline]
fn rgb_color(c: [u8; 3]) -> Color {
    Color::srgb(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0)
}

fn draw_gizmo_ring(gizmos: &mut Gizmos, center: Vec2, radius: f32, segments: usize, color: Color) {
    let segs = segments.max(12);
    let mut pts = Vec::with_capacity(segs + 1);
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
        pts.push(center + Vec2::new(a.cos() * radius, a.sin() * radius));
    }
    gizmos.linestrip_2d(pts, color);
}

#[inline]
fn compute_tile_sig(
    world: &worldbox_core::World,
    show_borders: bool,
    enclosed_kingdoms: &[bool],
    x: usize,
    y: usize,
    idx: usize,
) -> TileSig {
    let tile = world.tiles[idx];
    let building = world.buildings[idx];
    let raw_owner = world.owner[idx];
    let is_enclosed = raw_owner != 0
        && enclosed_kingdoms
            .get(raw_owner as usize)
            .copied()
            .unwrap_or(false);
    let owner = if is_enclosed { raw_owner } else { 0 };
    let fire = world.fire[idx];
    let damaged = building != BuildingKind::None
        && building.max_hp() > 0
        && world.building_hp[idx] < building.max_hp() / 2;
    let border_mask = if show_borders && owner != 0 {
        let mut m = 0u8;
        if x == 0 || world.owner[idx - 1] != owner {
            m |= 1;
        }
        if x + 1 >= WORLD_W || world.owner[idx + 1] != owner {
            m |= 2;
        }
        if y == 0 || world.owner[idx - WORLD_W] != owner {
            m |= 4;
        }
        if y + 1 >= WORLD_H || world.owner[idx + WORLD_W] != owner {
            m |= 8;
        }
        m
    } else {
        0
    };
    let wall_mask = if building == BuildingKind::Wall {
        let mut m = 0u8;
        if x > 0 && world.buildings[idx - 1] == BuildingKind::Wall {
            m |= 1;
        }
        if x + 1 < WORLD_W && world.buildings[idx + 1] == BuildingKind::Wall {
            m |= 2;
        }
        if y > 0 && world.buildings[idx - WORLD_W] == BuildingKind::Wall {
            m |= 4;
        }
        if y + 1 < WORLD_H && world.buildings[idx + WORLD_W] == BuildingKind::Wall {
            m |= 8;
        }
        m
    } else {
        0
    };
    let road_mask = match tile {
        TileKind::Road => road_mask_at(world, x, y),
        TileKind::Crosswalk => crossing_mask_at(world, x, y),
        TileKind::Path => path_edge_mask_at(world, x, y),
        TileKind::Sidewalk => kerb_mask_at(world, x, y),
        t if t.is_sprite_decor() => match stands_on(world, x, y) {
            ON_SIDEWALK => ON_SIDEWALK | (kerb_mask_at(world, x, y) & 15),
            other => other,
        },
        TileKind::FlowerBed | TileKind::PicketFence | TileKind::Hedge => same_kind_mask_at(world, x, y, tile),
        _ => 0,
    };
    TileSig {
        tile,
        building,
        damaged,
        owner,
        on_fire: fire > 0,
        border_mask,
        wall_mask,
        road_mask,
    }
}

/// Incrementally updates only dirty or animated 16x16 tiles across the 32 terrain chunks.
pub fn update_world_texture(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut canvas: ResMut<WorldCanvasRes>,
    mut images: ResMut<Assets<Image>>,
    coast: Res<crate::coast::CoastScene>,
    camp: Res<crate::summer_camp::SummerScene>,
) {
    let world = &sandbox.world;
    // The sea along the coast and the summer camp's lake are drawn over the map's own water, so
    // that needn't move.
    let covered = crate::coast::sea_is_ours(&coast) || crate::summer_camp::lake_is_ours(&camp);
    let still = |tile: TileKind, fire: u8| {
        fire == 0 && covered && matches!(tile, TileKind::DeepOcean | TileKind::ShallowWater)
    };
    let anim_tick = (time.elapsed_secs() * 5.0) as usize;
    let anim_changed = anim_tick != canvas.last_anim_tick;

    let full_redraw = canvas.force_full_redraw
        || canvas.last_seed != world.seed
        || canvas.last_show_borders != sandbox.show_borders
        || canvas.last_theme_plains != sandbox.theme.plains;
    let terrain_changed = full_redraw || canvas.last_terrain_revision != sandbox.terrain_revision;

    if !terrain_changed && (!anim_changed || !canvas.has_animated_tiles) {
        return;
    }

    let enclosed_kingdoms = world.enclosed_kingdoms();

    let mut k_colors: Vec<[u8; 3]> = vec![[220, 220, 220]; 32];
    for k in &world.kingdoms {
        if k.alive && (k.id as usize) < k_colors.len() {
            k_colors[k.id as usize] = k.color;
        }
    }

    let mut saw_animated_tile = false;
    for cy in 0..CHUNK_ROWS {
        for cx in 0..CHUNK_COLS {
            let chunk_idx = cy * CHUNK_COLS + cx;
            let tx0 = cx * CHUNK_TILES_W;
            let ty0 = cy * CHUNK_TILES_H;

            let mut any_dirty = full_redraw;
            if !any_dirty {
                'scan: for ly in 0..CHUNK_TILES_H {
                    let y = ty0 + ly;
                    for lx in 0..CHUNK_TILES_W {
                        let x = tx0 + lx;
                        let idx = y * WORLD_W + x;
                        let tile = world.tiles[idx];
                        let building = world.buildings[idx];
                        let fire = world.fire[idx];
                        if is_animated_tile(tile, building, fire) && !still(tile, fire) {
                            saw_animated_tile = true;
                            if anim_changed {
                                any_dirty = true;
                                break 'scan;
                            }
                        }
                        if terrain_changed {
                            let sig = compute_tile_sig(
                                world,
                                sandbox.show_borders,
                                &enclosed_kingdoms,
                                x,
                                y,
                                idx,
                            );
                            if sig != canvas.tile_cache[idx] {
                                any_dirty = true;
                                break 'scan;
                            }
                        }
                    }
                }
            }

            if !any_dirty {
                continue;
            }

            let Some(img) = images.get_mut(&canvas.chunks[chunk_idx]) else {
                continue;
            };
            let buf = &mut img.data;

            for ly in 0..CHUNK_TILES_H {
                let y = ty0 + ly;
                for lx in 0..CHUNK_TILES_W {
                    let x = tx0 + lx;
                    let idx = y * WORLD_W + x;
                    let sig = compute_tile_sig(
                        world,
                        sandbox.show_borders,
                        &enclosed_kingdoms,
                        x,
                        y,
                        idx,
                    );
                    let fire = world.fire[idx];
                    let animated = is_animated_tile(sig.tile, sig.building, fire) && !still(sig.tile, fire);
                    if animated {
                        saw_animated_tile = true;
                    }

                    if full_redraw
                        || sig != canvas.tile_cache[idx]
                        || (anim_changed && animated)
                    {
                        canvas.tile_cache[idx] = sig;
                        let border_col =
                            k_colors.get(sig.owner as usize).copied().unwrap_or([220, 220, 220]);
                        pixel_art::draw_tile_16x16(
                            buf,
                            CHUNK_PX_W,
                            lx * PX_PER_TILE,
                            ly * PX_PER_TILE,
                            sig.tile,
                            sig.building,
                            sig.damaged,
                            sig.owner,
                            border_col,
                            sig.border_mask,
                            sig.wall_mask,
                            sig.road_mask,
                            fire,
                            x,
                            y,
                            anim_tick,
                            &sandbox.theme,
                        );
                    }
                }
            }
        }
    }

    canvas.last_anim_tick = anim_tick;
    canvas.last_seed = world.seed;
    canvas.last_show_borders = sandbox.show_borders;
    canvas.last_theme_plains = sandbox.theme.plains;
    canvas.last_terrain_revision = sandbox.terrain_revision;
    if terrain_changed {
        canvas.has_animated_tiles = saw_animated_tile;
    }
    canvas.force_full_redraw = false;
}

/// Renders war attack animations, blast rings and the selected unit ring via GPU Gizmos.
pub fn draw_effects_and_gizmos(time: Res<Time>, sandbox: Res<SandboxRes>, mut gizmos: Gizmos) {
    let world = &sandbox.world;
    let anim_tick = (time.elapsed_secs() * 5.0) as usize;
    let tile_world = WORLD_SPRITE_W / WORLD_W as f32; // 10.0 world units per tile

    // 1. Live war attack animations
    for a in &world.attack_anims {
        let p = (a.age / a.duration.max(0.01)).clamp(0.0, 1.0);
        let from = tile_to_world(a.from_x, a.from_y);
        let to = tile_to_world(a.to_x, a.to_y);
        let d = to - from;
        let dist = d.length().max(0.1);
        let dir = d / dist;
        let perp = Vec2::new(-dir.y, dir.x);
        let col = rgb_color(a.color);

        match a.kind {
            AttackAnimKind::SwordSlash => {
                let mid = from + d * 0.65;
                let base_ang = d.y.atan2(d.x);
                let sweep = -1.15 + p * 2.3;
                let mut pts = Vec::with_capacity(7);
                for k in -3..=3 {
                    let ang = base_ang + sweep + (k as f32) * 0.24;
                    pts.push(mid + Vec2::new(ang.cos(), ang.sin()) * 9.5);
                }
                gizmos.linestrip_2d(pts, col);
                gizmos.line_2d(mid, mid + Vec2::new(base_ang.cos(), base_ang.sin()) * 11.0, Color::WHITE);
            }
            AttackAnimKind::Arrow => {
                let arc_y = (p * std::f32::consts::PI).sin() * 14.0;
                let head = from + d * p + Vec2::new(0.0, arc_y);
                let tail = head - dir * 7.5;
                gizmos.line_2d(tail, head, col);
                gizmos.line_2d(head - dir * 2.0, head, Color::WHITE);
            }
            AttackAnimKind::SniperTracer => {
                let start = from + d * (p * 0.65).clamp(0.0, 0.9);
                gizmos.line_2d(start, to, col);
                draw_gizmo_ring(&mut gizmos, from, 2.5, 10, Color::srgb(1.0, 0.9, 0.45));
                draw_gizmo_ring(&mut gizmos, to, 3.0, 10, Color::WHITE);
            }
            AttackAnimKind::Cannonball => {
                let arc_y = (p * std::f32::consts::PI).sin() * 34.0;
                let cur = from + d * p + Vec2::new(0.0, arc_y);
                let prev_p = (p - 0.14).max(0.0);
                let prev = from + d * prev_p + Vec2::new(0.0, (prev_p * std::f32::consts::PI).sin() * 34.0);
                gizmos.line_2d(prev, cur, col);
                draw_gizmo_ring(&mut gizmos, cur, 3.8, 12, Color::srgb(0.2, 0.2, 0.24));
                draw_gizmo_ring(&mut gizmos, cur, 2.0, 10, col);
            }
            AttackAnimKind::ArcaneBeam => {
                gizmos.line_2d(from, to, col);
                let pulse_t = ((anim_tick as f32 * 0.35 + p) % 1.0).clamp(0.0, 1.0);
                let pulse = from + d * pulse_t;
                draw_gizmo_ring(&mut gizmos, pulse, 3.2, 10, Color::WHITE);
            }
            AttackAnimKind::ChainLightning => {
                let mut pts = Vec::with_capacity(5);
                pts.push(from);
                for seg in 1..=3 {
                    let t = seg as f32 / 4.0;
                    let sign = if (seg + anim_tick) % 2 == 0 { 1.0 } else { -1.0 };
                    pts.push(from + d * t + perp * (sign * 8.5));
                }
                pts.push(to);
                gizmos.linestrip_2d(pts, col);
            }
            AttackAnimKind::ThrowingAxe => {
                let arc_y = (p * std::f32::consts::PI).sin() * 18.0;
                let cur = from + d * p + Vec2::new(0.0, arc_y);
                let ang = p * 12.0;
                let a = Vec2::new(ang.cos(), ang.sin()) * 4.5;
                let b = Vec2::new(-ang.sin(), ang.cos()) * 4.5;
                gizmos.line_2d(cur - a, cur + a, Color::WHITE);
                gizmos.line_2d(cur - b, cur + b, col);
            }
            AttackAnimKind::DragonFire => {
                let reach = (0.35 + p * 0.75).min(1.0);
                let tip = from + d * reach;
                let tip_d = tip - from;
                let flame_w = 16.0 * (0.45 + 0.55 * reach);
                // Outer crimson flame rays
                for &k in &[-1.0f32, -0.55, 0.55, 1.0] {
                    let wobble = ((anim_tick as f32 * 1.7 + k * 3.1).sin()) * 2.4;
                    gizmos.line_2d(
                        from + perp * (k * 2.0),
                        tip + perp * (k * flame_w + wobble),
                        Color::srgb(0.95, 0.22, 0.12),
                    );
                }
                // Mid blazing orange jets
                for &k in &[-0.65f32, -0.25, 0.25, 0.65] {
                    gizmos.line_2d(
                        from,
                        tip + perp * (k * flame_w * 0.62),
                        Color::srgb(1.0, 0.56, 0.14),
                    );
                }
                // Hot golden-white core beam
                gizmos.line_2d(from, from + tip_d * 0.85, Color::srgb(1.0, 0.94, 0.62));
                // Expanding flame rings along cone
                for &(t, rad, r_col) in &[
                    (0.40f32, 4.5f32, Color::srgb(1.0, 0.85, 0.32)),
                    (0.72f32, 7.5f32, Color::srgb(1.0, 0.48, 0.12)),
                    (1.00f32, 10.5f32, Color::srgb(0.94, 0.24, 0.10)),
                ] {
                    draw_gizmo_ring(&mut gizmos, from + tip_d * t, rad * reach, 12, r_col);
                }
            }
        }
    }

    // 2. Blast & spell shockwave rings
    for b in &world.blasts {
        let p = (b.age / b.duration.max(0.01)).clamp(0.0, 1.0);
        let r_world = (b.max_radius * p * tile_world).max(4.0);
        draw_gizmo_ring(
            &mut gizmos,
            tile_to_world(b.x, b.y),
            r_world,
            24,
            rgb_color(b.color),
        );
    }

    // 2b. Where somebody's been sent by a click: a ring that closes on the spot and is gone.
    if let Some((at, since)) = sandbox.sent_to {
        let t = (time.elapsed_secs() - since) / 0.5;
        if (0.0..1.0).contains(&t) {
            let ring = Color::srgba(1.0, 0.96, 0.86, 1.0 - t * t);
            draw_gizmo_ring(&mut gizmos, at, 6.0 - 4.5 * t, 20, ring);
            draw_gizmo_ring(&mut gizmos, at, 5.5 - 4.5 * t, 20, ring);
        }
    }

    // 3. Selected unit highlight ring (uses indoor expanded/cutaway position when inside an open home)
    let expanded_home = crate::buildings::active_expanded_home(&sandbox);
    if let Some(uid) = sandbox.selected_unit {
        if let Some(u) = world.units.iter().find(|u| u.id == uid) {
            if let Some((hx, hy)) = u.inside_home {
                if crate::buildings::is_home_open(&sandbox, hx, hy) {
                    let pos = crate::buildings::indoor_unit_world_pos_for_sandbox(
                        &sandbox,
                        hx,
                        hy,
                        u.home_room_x,
                        u.home_room_y,
                    );
                    let ring_r = if expanded_home == Some((hx, hy)) { 9.0 } else { 7.5 };
                    draw_gizmo_ring(&mut gizmos, pos, ring_r, 24, Color::srgb(1.0, 0.88, 0.18));
                }
            } else if expanded_home.is_none() && worldbox_core::village::car_lot::at_the_wheel(u).is_none() {
                draw_gizmo_ring(
                    &mut gizmos,
                    tile_to_world(u.x, u.y) + Vec2::new(0.0, 2.0),
                    7.5,
                    20,
                    Color::srgb(1.0, 0.88, 0.18),
                );
            }
        }
    }

    // 3b. Crisp gilded frame around the full-map Expanded Interior room
    if let Some((hx, hy)) = expanded_home {
        let sz = crate::buildings::expanded_room_size(world, hx, hy);
        let half = sz * 0.5;
        let corners = [
            Vec2::new(-half.x, -half.y),
            Vec2::new(half.x, -half.y),
            Vec2::new(half.x, half.y),
            Vec2::new(-half.x, half.y),
            Vec2::new(-half.x, -half.y),
        ];
        gizmos.linestrip_2d(corners, Color::srgb(0.95, 0.84, 0.48));
    }

    // 3c. Selected dragon ring
    if let Some(did) = sandbox.selected_dragon {
        if let Some(d) = world.dragons.iter().find(|d| d.id == did) {
            draw_gizmo_ring(
                &mut gizmos,
                tile_to_world(d.x, d.visual_y()),
                22.0,
                28,
                Color::srgb(1.0, 0.78, 0.16),
            );
        }
    }

    // 3d. Overhead HP bar for damaged or selected dragons
    for d in &world.dragons {
        let is_selected = sandbox.selected_dragon == Some(d.id);
        if d.hp < d.max_hp || is_selected {
            let bar_w = 28.0f32;
            let frac = (d.hp / d.max_hp.max(1.0)).clamp(0.0, 1.0);
            let center = tile_to_world(d.x, d.visual_y()) + Vec2::new(0.0, 22.0);
            let left = center - Vec2::new(bar_w * 0.5, 0.0);
            let right = center + Vec2::new(bar_w * 0.5, 0.0);
            for dy in [-1.0f32, 0.0, 1.0] {
                let off = Vec2::new(0.0, dy);
                gizmos.line_2d(left + off, right + off, Color::srgb(0.08, 0.06, 0.1));
            }
            if frac > 0.0 {
                let fill_col = if frac > 0.6 {
                    Color::srgb(0.28, 0.92, 0.42)
                } else if frac > 0.3 {
                    Color::srgb(1.0, 0.76, 0.22)
                } else {
                    Color::srgb(0.96, 0.24, 0.22)
                };
                let fill_end = left + Vec2::new(bar_w * frac, 0.0);
                for dy in [-0.6f32, 0.0, 0.6] {
                    let off = Vec2::new(0.0, dy);
                    gizmos.line_2d(left + off, fill_end + off, fill_col);
                }
            }
        }
    }

    // No ring round the pointer: the god powers that used the brush are hidden in this town.
}

/// How far forward something out of doors is drawn, by how far down the map it meets the ground (in
/// tiles): what's nearer is in front, whatever it is, a person, a tree, a lamp post or a building.
pub fn depth(y: f32) -> f32 {
    2.0 + y / WORLD_H as f32 * 0.5
}

/// Somebody's made up of a good many pictures laid one on another. This presses them together, so
/// that they're all behind whatever that person's behind.
pub const THIN: f32 = 0.01;

/// How far up a name goes: over anything that might be standing in front of it.
pub const NAME_LIFT: f32 = 0.46;

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{decor, land, solid};

    /// The town as the game draws it from above (but for the light, and whatever moves).
    fn picture(world: &worldbox_core::World) -> (usize, usize, Vec<u8>) {
        let (w, h) = (WORLD_W * 16, WORLD_H * 16);
        let mut buf = vec![255u8; w * h * 4];
        let th = crate::WorldTheme::classic();
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let s = compute_tile_sig(world, false, &[], x, y, y * WORLD_W + x);
                crate::pixel_art::draw_tile_16x16(&mut buf, w, x * 16, y * 16, s.tile, s.building, false, 0, [0; 3], 0, 0, s.road_mask, 0, x, y, 0, &th);
            }
        }
        // What stands on it, from the back forward: (its foot's row, left, top, size on the map, picture).
        type Piece = (f32, f32, f32, f32, f32, usize, usize, Vec<[u8; 4]>);
        let mut all: Vec<Piece> = Vec::new();
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let t = world.tile(x, y);
                if let Some(s) = decor::decor_sprite(t, decor::decor_variant_for_tile(t, x, y)) {
                    // (A tile's ten units across.)
                    let k = decor::DECOR_UNITS_PER_PX * worldbox_core::village::scale::decor(t) * 1.6;
                    let (dw, dh) = (s.w as f32 * k, s.h as f32 * k);
                    let (cx, foot) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 11.2 + s.foot as f32 * k);
                    all.push((y as f32 + 0.5, cx - dw / 2.0, foot - dh, dw, dh, s.w, s.h, s.px));
                }
            }
        }
        let homes: Vec<(usize, usize, u8, String)> = world.custom_structures.iter().map(|c| (c.x, c.y, c.footprint, c.art.clone())).collect();
        for (x, y, fp, art) in homes {
            let art = worldbox_core::pixel_art::parse_pixel_art(&art, worldbox_core::pixel_art::MAX_STRUCT_ART_DIM).unwrap();
            let (dim, below) = solid::picture_size(fp);
            let (l, t) = ((x as f32 + 0.5 - dim / 2.0) * 16.0, (y as f32 + 0.5 + below - dim) * 16.0);
            all.push((y as f32 + 1.0, l, t, dim * 16.0, dim * 16.0, art.width, art.height, art.pixels.clone()));
        }
        for t in solid::trees(world) {
            let (tw, th, px) = worldbox_core::redwood::redwood_rgba(worldbox_core::redwood::redwood_variant_for_tile(t.tile.0, t.tile.1));
            let px: Vec<[u8; 4]> = px.into_iter().collect();
            all.push((t.y, t.x * 16.0 - 16.8, t.y * 16.0 - 83.3, 33.6, 89.6, tw, th, px));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, l, t, dw, dh, sw, sh, px) in all {
            for y in t.max(0.0) as usize..((t + dh).min(h as f32) as usize) {
                for x in l.max(0.0) as usize..((l + dw).min(w as f32) as usize) {
                    let (sx, sy) = (((x as f32 + 0.5 - l) / dw * sw as f32) as usize, ((y as f32 + 0.5 - t) / dh * sh as f32) as usize);
                    if sx < sw && sy < sh {
                        let p = px[sy * sw + sx];
                        for c in 0..3 {
                            let at = &mut buf[(y * w + x) * 4 + c];
                            *at = ((*at as u32 * (255 - p[3] as u32) + p[c] as u32 * p[3] as u32) / 255) as u8;
                        }
                    }
                }
            }
        }
        // Lots for sale and people's own, outlined.
        for p in land::plots_in(worldbox_core::village::ways::Spot::TOWN) {
            let (x0, y0, x1, y1) = p.rect();
            for x in x0 * 16..(x1 + 1) * 16 {
                for y in y0 * 16..(y1 + 1) * 16 {
                    if x == x0 * 16 || y == y0 * 16 || x + 1 == (x1 + 1) * 16 || y + 1 == (y1 + 1) * 16 {
                        buf[(y * w + x) * 4] = 255;
                    }
                }
            }
        }
        (w, h, buf)
    }

    /// Everything that's put down is a sensible size beside a person: how many of them tall it is.
    #[test]
    fn things_are_in_scale_with_the_people() {
        use worldbox_core::village::{casino_town::CasinoThing, coast::CoastThing, ghost_town::Lying, logging_town::CampThing, scale::{self, Scaled, PERSON}, ski_resort::ResortThing, summer_camp::Left};
        // How much of a picture's height has anything drawn on it.
        fn tall(w: usize, h: usize, px: impl Fn(usize) -> u8) -> f32 {
            let rows: Vec<usize> = (0..h).filter(|y| (0..w).any(|x| px(y * w + x) > 200)).collect();
            (rows[rows.len() - 1] + 1 - rows[0]) as f32
        }
        let sheet = |s: crate::nephilim::Sheet, per_px: f32| {
            let (w, h, px) = (s.w, s.h, s.finish());
            tall(w as usize, h as usize, |i| px[i * 4 + 3]) * per_px / PERSON
        };
        let coast = |t: CoastThing| (format!("{t:?}"), sheet(crate::coast_life::draw_thing(t), t.per_px()));
        let left = |t: Left| (format!("{t:?}"), sheet(crate::camp_left::draw_left(t), t.per_px()));
        let ghost = |t: Lying| (format!("{t:?}"), sheet(crate::ghost::draw_thing(t), t.per_px()));
        let casino = |t: CasinoThing| (format!("{t:?}"), sheet(crate::casino::draw_thing(t, 0), t.per_px()));
        let camp = |t: CampThing| (format!("{t:?}"), sheet(crate::camp::draw_thing(t, 0), t.per_px()));
        let ski = |t: ResortThing| (format!("{t:?}"), sheet(crate::ski::draw_thing(t), t.per_px()));
        let town = |t: TileKind| {
            let s = decor::decor_sprite(t, 0).unwrap();
            (format!("{t:?}"), tall(s.w, s.h, |i| s.px[i][3]) * decor::DECOR_UNITS_PER_PX * scale::decor(t) / PERSON)
        };
        for ((what, persons), at_least, at_most) in [
            // Up to the knee
            (coast(CoastThing::SandCastle), 0.2, 0.7),
            (left(Left::Teddy), 0.2, 0.6),
            (left(Left::Float), 0.15, 0.5),
            // Sat on, and leant on
            (town(TileKind::Bench), 0.4, 0.7),
            (town(TileKind::PicnicTable), 0.4, 0.7),
            (coast(CoastThing::Bench), 0.4, 0.8),
            (left(Left::LogSeat(0)), 0.4, 0.8),
            (left(Left::Picnic(0)), 0.5, 1.2),
            (ghost(Lying::Bench), 0.4, 0.8),
            (town(TileKind::Hydrant), 0.3, 0.6),
            (town(TileKind::Barrel), 0.4, 0.7),
            (town(TileKind::TrashCan), 0.45, 0.7),
            (town(TileKind::Mailbox), 0.5, 0.8),
            (ghost(Lying::Railing), 0.5, 1.1),
            (ghost(Lying::Hydrant), 0.3, 0.6),
            // Cars: about up to the eyes, and a van or a bus over the head
            (ghost(Lying::Sedan(0)), 1.0, 1.7),
            (casino(CasinoThing::Car(0)), 1.0, 1.8),
            (casino(CasinoThing::Limo), 1.0, 1.8),
            (coast(CoastThing::Camper), 1.6, 2.6),
            (left(Left::Bus), 2.2, 3.6),
            (ghost(Lying::SchoolBus), 2.0, 3.2),
            (ski(ResortThing::Snowcat), 1.8, 3.2),
            (ski(ResortThing::FallenCabin), 1.2, 2.4),
            (camp(CampThing::Locomotive), 2.4, 4.0),
            // Gone into, or under
            (ghost(Lying::PhoneBooth), 1.4, 2.0),
            (left(Left::Tent(0)), 1.4, 2.6),
            (left(Left::Privy(0)), 1.8, 3.0),
            (town(TileKind::MarketStall), 1.2, 2.2),
            (coast(CoastThing::BaitShack), 2.4, 4.0),
            // Looked up at
            (town(TileKind::LampPost), 1.6, 2.6),
            (town(TileKind::Swings), 1.1, 2.2),
            (left(Left::Swings), 1.8, 3.0),
            (town(TileKind::StreetClock), 1.9, 3.2),
            (town(TileKind::WelcomeSign), 1.3, 2.4),
            (left(Left::Arch), 3.4, 5.2),
            (casino(CasinoThing::Palm), 4.0, 6.5),
            (coast(CoastThing::Lighthouse), 9.0, 14.0),
        ] {
            assert!((at_least..=at_most).contains(&persons), "{what} is {persons:.2} people tall, and should be from {at_least} to {at_most}");
        }
    }

    #[test]
    #[ignore]
    fn preview_scale() {
        // ART_OUT=<dir> cargo test -p worldbox-game preview_scale -- --ignored
        let dir = std::env::var("ART_OUT").unwrap_or_else(|_| ".".into());
        let save = |name: String, w: usize, h: usize, px: &[[u8; 4]]| std::fs::write(format!("{dir}/{}-{w}x{h}.rgba", name.replace('/', "_")), px.concat()).unwrap();
        let mut seen = std::collections::HashSet::new();
        for spot in worldbox_core::village::ways::Spot::all() {
            let id = spot.slug().map_or("norcal-town".to_string(), |s| format!("norcal-town__{s}"));
            let world = worldbox_core::World::generate_for_world_id(&id, 7);
            for c in world.custom_structures.iter().filter(|c| seen.insert(c.name.clone())) {
                let art = worldbox_core::pixel_art::parse_pixel_art(&c.art, worldbox_core::pixel_art::MAX_STRUCT_ART_DIM).unwrap();
                save(format!("bld-{}-{}-{}", spot.slug().unwrap_or("town"), c.name, c.footprint), art.width, art.height, &art.pixels);
            }
        }
        for kind in worldbox_core::TileKind::DECOR {
            for v in 0..decor::decor_variants(kind) {
                let s = decor::decor_sprite(kind, v).unwrap();
                save(format!("decor-{kind:?}-{v}"), s.w, s.h, &s.px);
            }
        }
        let (w, h, px) = worldbox_core::redwood::redwood_rgba(0);
        save("tree".into(), w, h, &px);
    }

    #[test]
    #[ignore]
    fn preview_town() {
        // WB_ART_DIR=<dir> [WB_SNAPSHOT=<file>] cargo test -p worldbox-game preview_town -- --ignored
        let world = match std::env::var("WB_SNAPSHOT") {
            Ok(file) => worldbox_core::World::from_snapshot_b64(std::fs::read_to_string(file).unwrap().trim()).unwrap(),
            Err(_) => worldbox_core::World::generate_for_world_id("norcal-town", 224223),
        };
        let (w, h, buf) = picture(&world);
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        out.extend(buf.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(format!("{}/town.ppm", std::env::var("WB_ART_DIR").unwrap_or_else(|_| ".".into())), out).unwrap();
    }
}
