use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{AttackAnimKind, BuildingKind, TileKind, WORLD_H, WORLD_W};

use crate::pixel_art::{self, is_animated_tile};
use crate::SandboxRes;

pub const PX_PER_TILE: usize = pixel_art::PX_PER_TILE; // 16x16 per tile (2560x1600 total)
pub const WORLD_SPRITE_W: f32 = 1600.0;
pub const WORLD_SPRITE_H: f32 = 1000.0;

const CHUNK_COLS: usize = 8;
const CHUNK_ROWS: usize = 4;
const CHUNK_TILES_W: usize = WORLD_W / CHUNK_COLS; // 20 tiles
const CHUNK_TILES_H: usize = WORLD_H / CHUNK_ROWS; // 25 tiles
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
        }
    }
}

#[derive(Resource)]
pub struct WorldCanvasRes {
    pub chunks: Vec<Handle<Image>>,
    pub tile_cache: Vec<TileSig>,
    pub last_anim_tick: usize,
    pub last_seed: u64,
    pub last_show_borders: bool,
    pub last_theme_plains: [u8; 3],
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
    x: usize,
    y: usize,
    idx: usize,
) -> TileSig {
    let tile = world.tiles[idx];
    let building = world.buildings[idx];
    let owner = world.owner[idx];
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
    TileSig {
        tile,
        building,
        damaged,
        owner,
        on_fire: fire > 0,
        border_mask,
        wall_mask,
    }
}

/// Incrementally updates only dirty or animated 16x16 tiles across the 32 terrain chunks.
pub fn update_world_texture(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut canvas: ResMut<WorldCanvasRes>,
    mut images: ResMut<Assets<Image>>,
) {
    let world = &sandbox.world;
    let anim_tick = (time.elapsed_secs() * 5.0) as usize;
    let anim_changed = anim_tick != canvas.last_anim_tick;

    let full_redraw = canvas.force_full_redraw
        || canvas.last_seed != world.seed
        || canvas.last_show_borders != sandbox.show_borders
        || canvas.last_theme_plains != sandbox.theme.plains;

    let mut k_colors: Vec<[u8; 3]> = vec![[220, 220, 220]; 32];
    for k in &world.kingdoms {
        if k.alive && (k.id as usize) < k_colors.len() {
            k_colors[k.id as usize] = k.color;
        }
    }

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
                        if anim_changed && is_animated_tile(tile, building, fire) {
                            any_dirty = true;
                            break 'scan;
                        }
                        let sig = compute_tile_sig(world, sandbox.show_borders, x, y, idx);
                        if sig != canvas.tile_cache[idx] {
                            any_dirty = true;
                            break 'scan;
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
                    let sig = compute_tile_sig(world, sandbox.show_borders, x, y, idx);
                    let fire = world.fire[idx];

                    if full_redraw
                        || sig != canvas.tile_cache[idx]
                        || (anim_changed && is_animated_tile(sig.tile, sig.building, fire))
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
    canvas.force_full_redraw = false;
}

/// Renders war attack animations, blast rings, selected unit ring, and hover brush ring via GPU Gizmos.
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

    // 3. Selected unit highlight ring (uses indoor cutaway position when inside an open home)
    if let Some(uid) = sandbox.selected_unit {
        if let Some(u) = world.units.iter().find(|u| u.id == uid) {
            if let Some((hx, hy)) = u.inside_home {
                if crate::buildings::is_home_open(&sandbox, hx, hy) {
                    let bkind = world.buildings[hy * WORLD_W + hx];
                    let pos = crate::buildings::indoor_unit_world_pos(
                        hx,
                        hy,
                        bkind,
                        u.home_room_x,
                        u.home_room_y,
                    );
                    draw_gizmo_ring(&mut gizmos, pos, 7.5, 20, Color::srgb(1.0, 0.88, 0.18));
                }
            } else {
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

    // 3b. Undertale selection frame around inspected open Home cutaway
    if let Some((hx, hy)) = sandbox.selected_home {
        let bkind = world.buildings[hy * WORLD_W + hx];
        if bkind.is_enterable() {
            let center = crate::buildings::building_world_center(hx, hy, bkind);
            let sz = crate::buildings::open_home_world_size(bkind);
            let half = sz * 0.5;
            let corners = [
                center + Vec2::new(-half.x, -half.y),
                center + Vec2::new(half.x, -half.y),
                center + Vec2::new(half.x, half.y),
                center + Vec2::new(-half.x, half.y),
                center + Vec2::new(-half.x, -half.y),
            ];
            gizmos.linestrip_2d(corners, Color::WHITE);
            let inner = half - Vec2::splat(1.2);
            let inner_corners = [
                center + Vec2::new(-inner.x, -inner.y),
                center + Vec2::new(inner.x, -inner.y),
                center + Vec2::new(inner.x, inner.y),
                center + Vec2::new(-inner.x, inner.y),
                center + Vec2::new(-inner.x, -inner.y),
            ];
            gizmos.linestrip_2d(inner_corners, Color::srgb(1.0, 0.88, 0.18));
        }
    }

    // 4. Hover brush preview ring
    if let Some((hx, hy)) = sandbox.hover_tile {
        let r_world = (sandbox.brush_radius.max(1) as f32) * tile_world;
        draw_gizmo_ring(
            &mut gizmos,
            tile_to_world(hx as f32 + 0.5, hy as f32 + 0.5),
            r_world,
            36,
            Color::srgba(1.0, 1.0, 1.0, 0.85),
        );
    }
}
