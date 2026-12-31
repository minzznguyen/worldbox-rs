use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::buildings::{
    active_expanded_home, custom_structure_world_bounds, expanded_room_size, is_home_open,
    TreeSway, INTERIOR_LIGHT_Z,
};
use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::sprites::UnitVisualPool;
use crate::SandboxRes;

#[derive(Resource)]
pub struct AmbientSpriteBank {
    pub bird_frames: [Handle<Image>; 2],
    pub butterfly_frames: [[Handle<Image>; 2]; 3],
    pub smoke_puff: Handle<Image>,
    pub warm_glow: Handle<Image>,
    pub neon_glow: Handle<Image>,
    pub billboard_glint: Handle<Image>,
    /// 4-frame waving big American flag matching Elementary School's flagpole (9x8 px)
    pub us_flag_frames: [Handle<Image>; 4],
}

#[derive(Component)]
pub struct CloudShadow {
    pub vx: f32,
    pub vy: f32,
    pub base_alpha: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct AmbientBird {
    pub center: Vec2,
    pub rx: f32,
    pub ry: f32,
    pub speed: f32,
    pub phase: f32,
    pub shadow_entity: Entity,
}

#[derive(Component)]
pub struct BirdShadow;

#[derive(Component)]
pub struct AmbientButterfly {
    pub anchor_offset: Vec2,
    pub color_idx: usize,
    pub speed: f32,
    pub phase: f32,
    pub radius: f32,
}

#[derive(Component)]
pub struct DustPuff {
    pub age: f32,
    pub max_age: f32,
    pub vx: f32,
    pub vy: f32,
}

#[derive(Resource, Default)]
pub struct DustTracker {
    pub pool: Vec<Entity>,
    pub cursor: usize,
    pub unit_step_timers: HashMap<u32, f32>,
}

/// Converts a 48x48 exterior pixel coordinate `(px, py)` (top-left origin) into normalized
/// sprite-center offsets `(-0.5..+0.5, +0.5..-0.5)` matching Bevy's Y-up sprite space.
#[inline]
fn px_to_off(px: f32, py: f32) -> (f32, f32) {
    (px / 48.0 - 0.5, 0.5 - py / 48.0)
}

#[derive(Clone, Copy)]
enum BuildingFxKind {
    ChimneySmoke {
        off_x: f32,
        off_y: f32,
        idx: u8,
    },
    WarmGlow {
        off_x: f32,
        off_y: f32,
        base_w: f32,
        base_h: f32,
        phase: f32,
    },
    NeonGlow {
        off_x: f32,
        off_y: f32,
        base_w: f32,
        base_h: f32,
    },
    /// Subtle, occasional diagonal specular sheen sweeping across a shop billboard sign.
    BillboardGlimmer {
        off_x: f32,
        off_y: f32,
        span_frac: f32,
        height_frac: f32,
        phase: f32,
    },
    /// Big waving American flag mounted directly on Elementary School's flagpole (pixels x=1..=9, y=2..=7).
    BigAmericanFlag,
}

struct BuildingFxEntry {
    entity: Entity,
    kind: BuildingFxKind,
}

#[derive(Resource, Default)]
pub struct BuildingAmbiencePool {
    map: HashMap<u32, Vec<BuildingFxEntry>>,
}

fn make_rgba_image(
    images: &mut Assets<Image>,
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>,
    linear: bool,
) -> Handle<Image> {
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in pixels {
        raw.extend_from_slice(&p);
    }
    let mut img = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = if linear {
        ImageSampler::linear()
    } else {
        ImageSampler::nearest()
    };
    images.add(img)
}

fn build_cloud_shadow_tex(images: &mut Assets<Image>, variant: usize) -> Handle<Image> {
    let (w, h) = (72usize, 40usize);
    let mut px = vec![[0u8; 4]; w * h];
    let lobes: &[(f32, f32, f32, f32)] = match variant % 3 {
        0 => &[
            (24.0, 21.0, 17.0, 11.0),
            (38.0, 18.0, 20.0, 13.0),
            (51.0, 22.0, 15.0, 10.0),
            (34.0, 25.0, 19.0, 9.0),
        ],
        1 => &[
            (20.0, 22.0, 15.0, 10.0),
            (34.0, 16.0, 18.0, 12.0),
            (48.0, 20.0, 17.0, 11.0),
            (56.0, 24.0, 11.0, 8.0),
        ],
        _ => &[
            (26.0, 19.0, 18.0, 12.0),
            (42.0, 21.0, 21.0, 12.0),
            (32.0, 25.0, 16.0, 9.0),
        ],
    };
    for y in 0..h {
        for x in 0..w {
            let mut strength = 0.0f32;
            for &(cx, cy, rx, ry) in lobes {
                let dx = (x as f32 - cx) / rx;
                let dy = (y as f32 - cy) / ry;
                let d2 = dx * dx + dy * dy;
                if d2 < 1.0 {
                    let s = (1.0 - d2) * (1.0 - d2);
                    strength = strength.max(s);
                }
            }
            if strength > 0.01 {
                let a = (strength * 34.0).clamp(0.0, 34.0) as u8;
                px[y * w + x] = [16, 26, 44, a];
            }
        }
    }
    make_rgba_image(images, w, h, px, true)
}

fn build_bird_frames(images: &mut Assets<Image>) -> [Handle<Image>; 2] {
    let (w, h) = (9usize, 5usize);
    let dark = [38, 44, 54, 245];
    let wing = [66, 76, 90, 240];
    let belly = [218, 214, 202, 235];

    let mut f0 = vec![[0u8; 4]; w * h];
    for &(x, y, c) in &[
        (0, 0, wing),
        (1, 0, dark),
        (2, 1, dark),
        (3, 2, dark),
        (4, 2, dark),
        (4, 3, belly),
        (5, 2, dark),
        (6, 1, dark),
        (7, 0, dark),
        (8, 0, wing),
    ] {
        f0[y * w + x] = c;
    }

    let mut f1 = vec![[0u8; 4]; w * h];
    for &(x, y, c) in &[
        (0, 3, wing),
        (1, 2, dark),
        (2, 2, dark),
        (3, 1, dark),
        (4, 1, dark),
        (4, 2, belly),
        (5, 1, dark),
        (6, 2, dark),
        (7, 2, dark),
        (8, 3, wing),
    ] {
        f1[y * w + x] = c;
    }

    [
        make_rgba_image(images, w, h, f0, false),
        make_rgba_image(images, w, h, f1, false),
    ]
}

fn build_soft_disc(
    images: &mut Assets<Image>,
    size: usize,
    rgb: [u8; 3],
    max_alpha: u8,
    linear: bool,
) -> Handle<Image> {
    let mut px = vec![[0u8; 4]; size * size];
    let c = (size as f32 - 1.0) * 0.5;
    let r = (size as f32) * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - c) / r;
            let dy = (y as f32 - c) / r;
            let d2 = dx * dx + dy * dy;
            if d2 < 1.0 {
                let falloff = (1.0 - d2).powf(1.6);
                px[y * size + x] = [rgb[0], rgb[1], rgb[2], (falloff * max_alpha as f32) as u8];
            }
        }
    }
    make_rgba_image(images, size, size, px, linear)
}

/// Subtle tilted diagonal specular sheen bar for shop billboards (clean, refined hint of light).
fn build_billboard_glint_tex(images: &mut Assets<Image>) -> Handle<Image> {
    let (w, h) = (12usize, 12usize);
    let mut px = vec![[0u8; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 - 0.5;
            let ny = (y as f32 + 0.5) / h as f32 - 0.5;
            // Thin diagonal band sloped gently right-to-left
            let dist_band = (nx + ny * 0.55).abs();
            let vertical_fade = (1.0 - (ny * 2.0).abs()).clamp(0.0, 1.0);
            if dist_band < 0.24 {
                let s = (1.0 - dist_band / 0.24).powf(1.7) * vertical_fade.powf(0.5);
                let a = (s * 185.0) as u8;
                px[y * w + x] = [255, 250, 228, a];
            }
        }
    }
    make_rgba_image(images, w, h, px, true)
}

fn build_butterfly_frames(
    images: &mut Assets<Image>,
    main: [u8; 3],
    hi: [u8; 3],
) -> [Handle<Image>; 2] {
    let (w, h) = (5usize, 4usize);
    let body = [42, 34, 30, 255];
    let m = [main[0], main[1], main[2], 245];
    let l = [hi[0], hi[1], hi[2], 245];

    let mut open = vec![[0u8; 4]; w * h];
    for &(x, y, c) in &[
        (0, 0, l), (1, 0, m), (3, 0, m), (4, 0, l),
        (0, 1, m), (1, 1, m), (2, 1, body), (3, 1, m), (4, 1, m),
        (1, 2, m), (2, 2, body), (3, 2, m),
    ] {
        open[y * w + x] = c;
    }

    let mut closed = vec![[0u8; 4]; w * h];
    for &(x, y, c) in &[
        (1, 0, l), (3, 0, l),
        (1, 1, m), (2, 1, body), (3, 1, m),
        (2, 2, body),
    ] {
        closed[y * w + x] = c;
    }

    [
        make_rgba_image(images, w, h, open, false),
        make_rgba_image(images, w, h, closed, false),
    ]
}

/// 4-frame rippling American flag matching Elementary School's exact pixel dimensions (9x6 flag
/// inside a 9x8 canvas so the fly end ripples cleanly up/down 1px with realistic fabric shading).
fn build_big_american_flag_frames(images: &mut Assets<Image>) -> [Handle<Image>; 4] {
    let (w, h) = (9usize, 8usize);
    let red = [168, 67, 47, 255];
    let red_hi = [194, 84, 62, 255];
    let red_sh = [138, 52, 36, 255];
    let white = [242, 239, 228, 255];
    let white_sh = [212, 208, 194, 255];
    let blue = [45, 79, 154, 255];
    let blue_hi = [62, 98, 178, 255];

    let mut frames = Vec::with_capacity(4);
    for frame in 0..4usize {
        let mut px = vec![[0u8; 4]; w * h];
        let phase = frame as f32 * std::f32::consts::FRAC_PI_2;
        for col in 0..w {
            // Left edge (col=0) is pinned to the flagpole; wave amplitude increases toward the fly end
            let amp = (col as f32 / (w - 1) as f32).powf(0.85);
            let wave = (col as f32 * 0.72 - phase).sin();
            let dy: isize = if amp < 0.25 {
                0
            } else if wave > 0.42 {
                -1
            } else if wave < -0.42 {
                1
            } else {
                0
            };
            let crest = wave > 0.25 && col >= 2;
            let trough = wave < -0.25 && col >= 2;

            for row in 0..6usize {
                let dst_y = (row as isize + 1 + dy).clamp(0, (h - 1) as isize) as usize;
                let color = if col < 4 && row < 3 {
                    if crest { blue_hi } else { blue }
                } else if row % 2 == 0 {
                    if crest {
                        red_hi
                    } else if trough {
                        red_sh
                    } else {
                        red
                    }
                } else if trough {
                    white_sh
                } else {
                    white
                };
                px[dst_y * w + col] = color;
            }
        }
        frames.push(make_rgba_image(images, w, h, px, false));
    }
    [
        frames[0].clone(),
        frames[1].clone(),
        frames[2].clone(),
        frames[3].clone(),
    ]
}

pub fn setup_ambient_world(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut dust: ResMut<DustTracker>,
) {
    let cloud_shadows = vec![
        build_cloud_shadow_tex(&mut images, 0),
        build_cloud_shadow_tex(&mut images, 1),
        build_cloud_shadow_tex(&mut images, 2),
    ];
    let bird_frames = build_bird_frames(&mut images);
    let bird_shadow = build_soft_disc(&mut images, 8, [18, 28, 36], 56, true);
    let butterfly_frames = [
        build_butterfly_frames(&mut images, [242, 148, 36], [255, 214, 96]),
        build_butterfly_frames(&mut images, [110, 198, 248], [202, 238, 255]),
        build_butterfly_frames(&mut images, [246, 224, 92], [255, 248, 186]),
    ];
    let smoke_puff = build_soft_disc(&mut images, 10, [238, 236, 232], 140, true);
    let warm_glow = build_soft_disc(&mut images, 20, [255, 208, 104], 88, true);
    let neon_glow = build_soft_disc(&mut images, 20, [255, 118, 72], 102, true);
    let billboard_glint = build_billboard_glint_tex(&mut images);
    let us_flag_frames = build_big_american_flag_frames(&mut images);
    let dust_puff = build_soft_disc(&mut images, 6, [212, 196, 158], 130, true);

    // 1. Slow-drifting soft cloud shadows gliding across the 2400x1500 valley
    let cloud_specs: &[(f32, f32, f32, f32, f32, f32, usize)] = &[
        (-930.0, 435.0, 390.0, 195.0, 14.5, -2.8, 0),
        (-240.0, 165.0, 325.0, 160.0, 11.8, -2.3, 1),
        (420.0, 480.0, 420.0, 210.0, 16.0, -3.2, 2),
        (-630.0, -270.0, 350.0, 175.0, 13.0, -2.5, 1),
        (180.0, -390.0, 400.0, 200.0, 14.8, -2.9, 0),
        (840.0, -60.0, 315.0, 155.0, 12.2, -2.2, 2),
    ];
    for (i, &(x, y, cw, ch, vx, vy, variant)) in cloud_specs.iter().enumerate() {
        commands.spawn((
            Sprite {
                image: cloud_shadows[variant].clone(),
                custom_size: Some(Vec2::new(cw, ch)),
                color: Color::srgba(1.0, 1.0, 1.0, 0.85),
                ..default()
            },
            Transform::from_xyz(x, y, 3.15),
            CloudShadow {
                vx,
                vy,
                base_alpha: 0.85,
                phase: i as f32 * 1.15,
            },
        ));
    }

    // 2. Ambient birds soaring across the redwood treeline
    let bird_specs: &[(f32, f32, f32, f32, f32, f32)] = &[
        (-420.0, 315.0, 360.0, 142.0, 0.24, 0.2),
        (-382.0, 336.0, 348.0, 135.0, 0.24, 0.35),
        (435.0, 270.0, 390.0, 165.0, -0.21, 1.8),
        (-270.0, -345.0, 420.0, 142.0, 0.22, 3.1),
        (390.0, -315.0, 330.0, 157.0, -0.26, 4.4),
        (60.0, 435.0, 510.0, 112.0, 0.19, 5.2),
    ];
    for &(cx, cy, rx, ry, speed, phase) in bird_specs {
        let shadow_entity = commands
            .spawn((
                Sprite {
                    image: bird_shadow.clone(),
                    custom_size: Some(Vec2::new(7.5, 4.2)),
                    ..default()
                },
                Transform::from_xyz(cx + 12.0, cy - 26.0, 1.52),
                BirdShadow,
            ))
            .id();
        commands.spawn((
            Sprite {
                image: bird_frames[0].clone(),
                custom_size: Some(Vec2::new(10.5, 5.8)),
                ..default()
            },
            Transform::from_xyz(cx, cy, 3.65),
            AmbientBird {
                center: Vec2::new(cx, cy),
                rx,
                ry,
                speed,
                phase,
                shadow_entity,
            },
        ));
    }

    // 3. Tasteful sparse butterflies (3 total: 1 near Town Park, 1 west meadow, 1 east meadow)
    let bfly_specs: &[(f32, f32, usize, f32, f32, f32)] = &[
        (8.0, -10.0, 0, 1.15, 0.4, 22.0),
        (-155.0, 95.0, 1, 1.05, 2.2, 28.0),
        (165.0, -85.0, 2, 1.10, 4.3, 28.0),
    ];
    for &(ox, oy, cidx, speed, phase, radius) in bfly_specs {
        commands.spawn((
            Sprite {
                image: butterfly_frames[cidx][0].clone(),
                custom_size: Some(Vec2::new(5.5, 4.4)),
                ..default()
            },
            Transform::from_xyz(ox, oy, 2.95),
            AmbientButterfly {
                anchor_offset: Vec2::new(ox, oy),
                color_idx: cidx,
                speed,
                phase,
                radius,
            },
        ));
    }

    // 4. Pre-allocated recycled pool of 24 tiny footstep dust puffs
    dust.pool.clear();
    for _ in 0..24 {
        let e = commands
            .spawn((
                Sprite {
                    image: dust_puff.clone(),
                    custom_size: Some(Vec2::splat(4.0)),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 1.94),
                Visibility::Hidden,
                DustPuff {
                    age: 1.0,
                    max_age: 0.45,
                    vx: 0.0,
                    vy: 0.0,
                },
            ))
            .id();
        dust.pool.push(e);
    }

    commands.insert_resource(AmbientSpriteBank {
        bird_frames,
        butterfly_frames,
        smoke_puff,
        warm_glow,
        neon_glow,
        billboard_glint,
        us_flag_frames,
    });
}

/// Gently sways every coast redwood canopy in a rippling valley breeze (bottom-anchored so trunks stay planted).
pub fn animate_tree_sway(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut trees: Query<(&TreeSway, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let hide = active_expanded_home(&sandbox).is_some();
    for (sway, mut tf, mut vis) in &mut trees {
        vis.set_if_neq(if hide { Visibility::Hidden } else { Visibility::Inherited });
        if hide {
            continue;
        }
        let gust = (t * 1.15 + sway.base_x * 0.011 + sway.base_y * 0.007).sin() * 0.65
            + (t * 2.35 + sway.phase).sin() * 0.35;
        let angle = gust * 0.026;
        tf.rotation = Quat::from_rotation_z(angle);
        tf.translation.x = sway.base_x - angle * 18.0;
    }
}

/// Drives drifting cloud shadows, gliding birds, fluttering butterflies, and walking dust puffs at 60 FPS.
#[allow(clippy::too_many_arguments)]
pub fn animate_world_ambience(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<AmbientSpriteBank>,
    unit_pool: Res<UnitVisualPool>,
    mut dust: ResMut<DustTracker>,
    mut cloud_q: Query<
        (&CloudShadow, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<AmbientBird>,
            Without<AmbientButterfly>,
            Without<DustPuff>,
        ),
    >,
    mut bird_q: Query<
        (&AmbientBird, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CloudShadow>,
            Without<AmbientButterfly>,
            Without<DustPuff>,
        ),
    >,
    mut bfly_q: Query<
        (
            &AmbientButterfly,
            &mut Transform,
            &mut Sprite,
            &mut Visibility,
        ),
        (
            Without<CloudShadow>,
            Without<AmbientBird>,
            Without<DustPuff>,
        ),
    >,
    mut dust_q: Query<
        (&mut DustPuff, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CloudShadow>,
            Without<AmbientBird>,
            Without<AmbientButterfly>,
            Without<BirdShadow>,
        ),
    >,
    mut shadow_tf_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<BirdShadow>,
            Without<CloudShadow>,
            Without<AmbientBird>,
            Without<AmbientButterfly>,
            Without<DustPuff>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.1);
    let t = time.elapsed_secs();
    let hide = active_expanded_home(&sandbox).is_some();
    // The birds and the butterflies go home for the night, and nothing throws a shadow.
    let dark = crate::night::darkness_now();
    let gone = hide || dark > 0.55;
    let half_w = WORLD_SPRITE_W * 0.5 + 220.0;
    let half_h = WORLD_SPRITE_H * 0.5 + 140.0;

    // 1. Drifting cloud shadows
    for (cloud, mut tf, mut sp, mut vis) in &mut cloud_q {
        *vis = if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if hide {
            continue;
        }
        tf.translation.x += cloud.vx * dt;
        tf.translation.y += cloud.vy * dt;
        if tf.translation.x > half_w {
            tf.translation.x = -half_w;
        }
        if tf.translation.y < -half_h {
            tf.translation.y = half_h;
        }
        let breathe = 0.85 + 0.15 * (t * 0.4 + cloud.phase).sin();
        sp.color = Color::srgba(1.0, 1.0, 1.0, cloud.base_alpha * breathe * (1.0 - dark));
    }

    // 2. Gliding & flapping birds
    for (bird, mut tf, mut sp, mut vis) in &mut bird_q {
        *vis = if gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if let Ok((mut stf, mut svis)) = shadow_tf_q.get_mut(bird.shadow_entity) {
            *svis = *vis;
            if !gone {
                let ang = t * bird.speed + bird.phase;
                let x = bird.center.x + ang.cos() * bird.rx;
                let y = bird.center.y + (ang * 1.15).sin() * bird.ry;
                let vx = -ang.sin() * bird.rx * bird.speed;
                tf.translation.x = x;
                tf.translation.y = y;
                sp.flip_x = vx < 0.0;

                let flap_cycle = (t * 0.6 + bird.phase) % 2.4;
                let frame = if flap_cycle < 0.9 {
                    ((t * 8.5 + bird.phase) as usize) % 2
                } else {
                    1
                };
                sp.image = bank.bird_frames[frame].clone();

                stf.translation.x = x + 14.0;
                stf.translation.y = y - 28.0;
            }
        }
    }

    // 3. Sparse butterflies near Town Park & meadows
    let park_center = sandbox
        .world
        .custom_structures
        .iter()
        .find(|cs| cs.name.eq_ignore_ascii_case("Town Park"))
        .map(|cs| custom_structure_world_bounds(cs, false).0)
        .unwrap_or(Vec2::new(0.0, -35.0));

    for (bfly, mut tf, mut sp, mut vis) in &mut bfly_q {
        *vis = if gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if gone {
            continue;
        }
        let a = t * bfly.speed + bfly.phase;
        let x = park_center.x + bfly.anchor_offset.x + a.sin() * bfly.radius;
        let y = park_center.y
            + bfly.anchor_offset.y
            + (a * 2.0).sin() * (bfly.radius * 0.45)
            + (t * 4.5 + bfly.phase).sin() * 1.8;
        let vx = a.cos() * bfly.radius * bfly.speed;
        tf.translation.x = x;
        tf.translation.y = y;
        sp.flip_x = vx < 0.0;
        let fi = ((t * 11.0 + bfly.phase * 3.0) as usize) % 2;
        sp.image = bank.butterfly_frames[bfly.color_idx % 3][fi].clone();
    }

    // 4. Tiny footstep dust puffs behind walking characters
    if !hide && !dust.pool.is_empty() {
        for u in &sandbox.world.units {
            if u.inside_home.is_some() {
                continue;
            }
            let Some(uvis) = unit_pool.map.get(&u.id) else {
                continue;
            };
            if uvis.move_hold <= 0.05 {
                continue;
            }
            let timer = dust.unit_step_timers.entry(u.id).or_insert(0.0);
            *timer -= dt;
            if *timer <= 0.0 {
                *timer = 0.24;
                let idx = dust.cursor % dust.pool.len();
                dust.cursor = dust.cursor.wrapping_add(1);
                let puff_e = dust.pool[idx];
                if let Ok((mut dp, mut tf, mut sp, mut vis)) = dust_q.get_mut(puff_e) {
                    dp.age = 0.0;
                    dp.max_age = 0.42;
                    let dir = if uvis.facing_left { 1.0 } else { -1.0 };
                    dp.vx = dir * 4.5;
                    dp.vy = 5.5;
                    tf.translation.x = uvis.vis_wx + dir * 2.0;
                    tf.translation.y = uvis.vis_wy - 5.2;
                    tf.scale = Vec3::splat(0.75);
                    sp.color = Color::srgba(1.0, 1.0, 1.0, 0.72);
                    *vis = Visibility::Inherited;
                }
            }
        }
    }

    for (mut dp, mut tf, mut sp, mut vis) in &mut dust_q {
        if hide || dp.age >= dp.max_age {
            *vis = Visibility::Hidden;
            continue;
        }
        dp.age += dt;
        let p = (dp.age / dp.max_age).clamp(0.0, 1.0);
        tf.translation.x += dp.vx * dt;
        tf.translation.y += dp.vy * dt;
        tf.scale = Vec3::splat(0.75 + p * 0.85);
        sp.color = Color::srgba(1.0, 1.0, 1.0, (1.0 - p) * 0.68);
        if p >= 1.0 {
            *vis = Visibility::Hidden;
        }
    }
}

fn effects_for_building(name: &str, has_interior: bool) -> Vec<BuildingFxKind> {
    let low = name.to_ascii_lowercase();
    if low.contains("redwood coffee") || low.contains("cafe") {
        // Stovepipe at px (38.5, 0.0); COFFEE sign at px (9..39, 12..19)
        let (sx, sy) = px_to_off(38.5, 0.0);
        let (gx, gy) = px_to_off(24.0, 15.5);
        let (w1x, w1y) = px_to_off(12.5, 34.0);
        let (w2x, w2y) = px_to_off(35.5, 34.0);
        vec![
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 0 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 1 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 2 },
            BuildingFxKind::BillboardGlimmer {
                off_x: gx,
                off_y: gy,
                span_frac: 26.0 / 48.0,
                height_frac: 7.0 / 48.0,
                phase: 0.4,
            },
            BuildingFxKind::WarmGlow { off_x: w1x, off_y: w1y, base_w: 11.0, base_h: 8.5, phase: 0.4 },
            BuildingFxKind::WarmGlow { off_x: w2x, off_y: w2y, base_w: 11.0, base_h: 8.5, phase: 1.7 },
        ]
    } else if low.contains("loggers bar") || low.contains("bar") || low.contains("tavern") {
        // Stovepipe at px (39.5, 0.0); neon BAR sign at px (11..37, 18..29)
        let (sx, sy) = px_to_off(39.5, 0.0);
        let (nx, ny) = px_to_off(24.0, 23.5);
        vec![
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 0 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 1 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 2 },
            BuildingFxKind::NeonGlow { off_x: nx, off_y: ny, base_w: 20.0, base_h: 10.0 },
            BuildingFxKind::BillboardGlimmer {
                off_x: nx,
                off_y: ny,
                span_frac: 22.0 / 48.0,
                height_frac: 9.0 / 48.0,
                phase: 1.3,
            },
        ]
    } else if low.contains("general store") {
        // GENERAL STORE board at px (8..40, 9..22)
        let (gx, gy) = px_to_off(24.0, 15.5);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 28.0 / 48.0,
            height_frac: 11.0 / 48.0,
            phase: 2.1,
        }]
    } else if low.contains("antique shop") {
        // ANTIQUES board at px (8..40, 10..18)
        let (gx, gy) = px_to_off(24.0, 14.0);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 26.0 / 48.0,
            height_frac: 7.0 / 48.0,
            phase: 3.4,
        }]
    } else if low.contains("car dealership") || low.contains("dealership") {
        // AUTO SALES billboard at px (3..45, 11..19) — clean subtle glimmer, no overlapping sprites
        let (gx, gy) = px_to_off(24.0, 15.0);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 36.0 / 48.0,
            height_frac: 7.5 / 48.0,
            phase: 4.2,
        }]
    } else if low.contains("library") {
        // LIBRARY frieze board at px (2..30, 23..29)
        let (gx, gy) = px_to_off(16.0, 26.0);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 23.0 / 48.0,
            height_frac: 6.0 / 48.0,
            phase: 5.0,
        }]
    } else if low.contains("water tower") {
        // REDWOOD painted tank face at px (8..40, 9..16)
        let (gx, gy) = px_to_off(24.0, 12.5);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 26.0 / 48.0,
            height_frac: 7.0 / 48.0,
            phase: 0.9,
        }]
    } else if low.contains("school") {
        // Big waving American flag on the left flagpole + subtle SCHOOL sign glimmer
        let (gx, gy) = px_to_off(24.0, 11.5);
        vec![
            BuildingFxKind::BigAmericanFlag,
            BuildingFxKind::BillboardGlimmer {
                off_x: gx,
                off_y: gy,
                span_frac: 22.0 / 48.0,
                height_frac: 5.5 / 48.0,
                phase: 2.8,
            },
        ]
    } else if low.contains("baseball") {
        // Scoreboard HOME / GUEST subtle glimmer at px (11..37, 2..13)
        let (gx, gy) = px_to_off(24.0, 7.5);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 22.0 / 48.0,
            height_frac: 10.0 / 48.0,
            phase: 3.9,
        }]
    } else if low.contains("victorian inn") {
        // No chimney — subtle INN sign glimmer at px (2..15, 34..40) + gentle parlor window warmth
        let (gx, gy) = px_to_off(8.5, 37.0);
        let (wx, wy) = px_to_off(34.0, 36.0);
        vec![
            BuildingFxKind::BillboardGlimmer {
                off_x: gx,
                off_y: gy,
                span_frac: 11.0 / 48.0,
                height_frac: 5.5 / 48.0,
                phase: 1.8,
            },
            BuildingFxKind::WarmGlow { off_x: wx, off_y: wy, base_w: 11.0, base_h: 8.0, phase: 0.8 },
        ]
    } else if low.contains("town park") {
        // Gazebo (no fountain) — subtle warm lantern glow inside the gazebo
        let (lx, ly) = px_to_off(24.0, 27.0);
        vec![BuildingFxKind::WarmGlow {
            off_x: lx,
            off_y: ly,
            base_w: 14.0,
            base_h: 10.0,
            phase: 1.4,
        }]
    } else if low.contains("craftsman") {
        // Brick chimney on the RIGHT side at px (35..40, 4..16) -> top at (37.5, 3.5)
        let (sx, sy) = px_to_off(37.5, 3.5);
        vec![
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 0 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 1 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 2 },
        ]
    } else if low.contains("yellow cottage") || low.contains("cottage") {
        // Brick chimney on the LEFT side at px (11..16, 4..14) -> top at (13.5, 3.5)
        let (sx, sy) = px_to_off(13.5, 3.5);
        vec![
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 0 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 1 },
            BuildingFxKind::ChimneySmoke { off_x: sx, off_y: sy, idx: 2 },
        ]
    } else if low.contains("town hall") {
        // TOWN HALL board at px (4..44, 19..26) + subtle window glow
        let (gx, gy) = px_to_off(24.0, 22.5);
        let (w1x, w1y) = px_to_off(8.5, 35.5);
        let (w2x, w2y) = px_to_off(39.5, 35.5);
        vec![
            BuildingFxKind::BillboardGlimmer {
                off_x: gx,
                off_y: gy,
                span_frac: 34.0 / 48.0,
                height_frac: 6.5 / 48.0,
                phase: 1.1,
            },
            BuildingFxKind::WarmGlow { off_x: w1x, off_y: w1y, base_w: 8.5, base_h: 10.0, phase: 0.6 },
            BuildingFxKind::WarmGlow { off_x: w2x, off_y: w2y, base_w: 8.5, base_h: 10.0, phase: 2.2 },
        ]
    } else if low.contains("bank") {
        // Gilt BANK frieze at px (4..44, 14..25) + the two tall lit windows
        let (gx, gy) = px_to_off(24.0, 19.5);
        let (w1x, w1y) = px_to_off(11.5, 35.5);
        let (w2x, w2y) = px_to_off(36.5, 35.5);
        vec![
            BuildingFxKind::BillboardGlimmer {
                off_x: gx,
                off_y: gy,
                span_frac: 34.0 / 48.0,
                height_frac: 9.0 / 48.0,
                phase: 0.8,
            },
            BuildingFxKind::WarmGlow { off_x: w1x, off_y: w1y, base_w: 6.0, base_h: 9.0, phase: 0.3 },
            BuildingFxKind::WarmGlow { off_x: w2x, off_y: w2y, base_w: 6.0, base_h: 9.0, phase: 1.9 },
        ]
    } else if low.contains("gun shop") {
        // GUNS sign at px (7..41, 10..22)
        let (gx, gy) = px_to_off(24.0, 16.0);
        vec![BuildingFxKind::BillboardGlimmer {
            off_x: gx,
            off_y: gy,
            span_frac: 28.0 / 48.0,
            height_frac: 9.0 / 48.0,
            phase: 2.6,
        }]
    } else if low.contains("mansion") {
        // Two stone chimneys at px (9.5, 1.0) and (38.5, 1.0)
        let (s1x, s1y) = px_to_off(9.5, 1.0);
        let (s2x, s2y) = px_to_off(38.5, 1.0);
        let (wx, wy) = px_to_off(24.0, 25.0);
        vec![
            BuildingFxKind::ChimneySmoke { off_x: s1x, off_y: s1y, idx: 0 },
            BuildingFxKind::ChimneySmoke { off_x: s1x, off_y: s1y, idx: 1 },
            BuildingFxKind::ChimneySmoke { off_x: s2x, off_y: s2y, idx: 2 },
            BuildingFxKind::WarmGlow { off_x: wx, off_y: wy, base_w: 11.0, base_h: 8.0, phase: 0.9 },
        ]
    } else if low.contains("ranch") || low.contains("trailer") || low.contains("church") {
        // No chimney on Ranch House (TV antenna), Old Trailer, or Community Church
        Vec::new()
    } else if has_interior {
        let (wx, wy) = px_to_off(24.0, 32.0);
        vec![BuildingFxKind::WarmGlow {
            off_x: wx,
            off_y: wy,
            base_w: 12.0,
            base_h: 9.0,
            phase: 0.6,
        }]
    } else {
        Vec::new()
    }
}

/// Gives Classic Village buildings accurate 60 FPS animations:
/// - Pixel-aligned chimney smoke ONLY on buildings with real chimneys/stovepipes
/// - Big waving American flag on Elementary School's flagpole
/// - Subtle, periodic diagonal billboard glimmer across shop signs
/// - Gentle window/neon warmth
pub fn sync_building_ambience(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<AmbientSpriteBank>,
    mut pool: ResMut<BuildingAmbiencePool>,
    mut commands: Commands,
    mut tf_q: Query<&mut Transform>,
    mut sp_q: Query<&mut Sprite>,
    mut vis_q: Query<&mut Visibility>,
) {
    let world = &sandbox.world;
    let t = time.elapsed_secs();
    let expanded = active_expanded_home(&sandbox).is_some();

    let alive: HashSet<u32> = world.custom_structures.iter().map(|s| s.id).collect();
    let stale: Vec<u32> = pool
        .map
        .keys()
        .copied()
        .filter(|id| !alive.contains(id))
        .collect();
    for id in stale {
        if let Some(entries) = pool.map.remove(&id) {
            for entry in entries {
                commands.entity(entry.entity).despawn_recursive();
            }
        }
    }

    for cs in &world.custom_structures {
        let is_open = !cs.interior_art.is_empty() && is_home_open(&sandbox, cs.x, cs.y);
        let (center, size) = custom_structure_world_bounds(cs, false);
        // (Just in front of the building itself, and behind whoever's in front of that.)
        let z_base = crate::buildings::building_depth(cs) + 0.0002;

        let entries = pool.map.entry(cs.id).or_insert_with(|| {
            // Nobody keeps a lamp lit or a fire going in the places that are abandoned, and the others
            // with a scene of their own have their lights in it.
            let own = crate::buildings::has_a_scene(&cs.creator);
            let specs = if own { Vec::new() } else { effects_for_building(cs.rooms(), !cs.interior_art.is_empty()) };
            specs
                .into_iter()
                .map(|kind| {
                    let (img, sz) = match kind {
                        BuildingFxKind::ChimneySmoke { .. } => {
                            (bank.smoke_puff.clone(), Vec2::splat(5.5))
                        }
                        BuildingFxKind::WarmGlow { base_w, base_h, .. } => {
                            (bank.warm_glow.clone(), Vec2::new(base_w, base_h))
                        }
                        BuildingFxKind::NeonGlow { base_w, base_h, .. } => {
                            (bank.neon_glow.clone(), Vec2::new(base_w, base_h))
                        }
                        BuildingFxKind::BillboardGlimmer { height_frac, .. } => {
                            let h = (height_frac * size.y).max(4.5);
                            (bank.billboard_glint.clone(), Vec2::new(h * 1.15, h))
                        }
                        BuildingFxKind::BigAmericanFlag => {
                            // Exact 9x8 pixel canvas scaled identically to Elementary School's 48x48 sprite
                            (
                                bank.us_flag_frames[0].clone(),
                                Vec2::new(size.x * (9.0 / 48.0), size.y * (8.0 / 48.0)),
                            )
                        }
                    };
                    let entity = commands
                        .spawn((
                            Sprite {
                                image: img,
                                custom_size: Some(sz),
                                ..default()
                            },
                            Transform::from_xyz(center.x, center.y, z_base),
                        ))
                        .id();
                    BuildingFxEntry { entity, kind }
                })
                .collect()
        });

        let show = !expanded && !is_open;
        let id_phase = cs.id as f32 * 0.73;

        for entry in entries.iter() {
            if let Ok(mut vis) = vis_q.get_mut(entry.entity) {
                *vis = if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if !show {
                continue;
            }
            match entry.kind {
                BuildingFxKind::ChimneySmoke { off_x, off_y, idx } => {
                    let cycle = ((t * 0.34 + id_phase + idx as f32 * 0.333) % 1.0 + 1.0) % 1.0;
                    let origin_x = center.x + off_x * size.x;
                    let origin_y = center.y + off_y * size.y;
                    let drift_x = cycle * 9.5 + (cycle * std::f32::consts::TAU + id_phase).sin() * 1.6;
                    let rise_y = cycle * 15.5;
                    let alpha = if cycle < 0.16 {
                        (cycle / 0.16) * 0.56
                    } else {
                        ((1.0 - cycle) / 0.84) * 0.56
                    };
                    if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                        tf.translation =
                            Vec3::new(origin_x + drift_x, origin_y + rise_y, z_base + 0.0008);
                        tf.scale = Vec3::splat(0.50 + cycle * 1.05);
                    }
                    if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                        sp.color = Color::srgba(1.0, 1.0, 1.0, alpha);
                    }
                }
                BuildingFxKind::WarmGlow {
                    off_x,
                    off_y,
                    phase,
                    ..
                } => {
                    let pulse = 0.55
                        + 0.25 * (t * 2.4 + id_phase + phase).sin()
                        + 0.08 * (t * 6.5 + phase).sin();
                    if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                        tf.translation = Vec3::new(
                            center.x + off_x * size.x,
                            center.y + off_y * size.y,
                            z_base + 0.0002,
                        );
                        tf.scale = Vec3::splat(0.94 + pulse * 0.10);
                    }
                    if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                        sp.color = Color::srgba(1.0, 0.94, 0.72, 0.28 * pulse);
                    }
                }
                BuildingFxKind::NeonGlow { off_x, off_y, .. } => {
                    let pulse = 0.68
                        + 0.22 * (t * 4.0 + id_phase).sin()
                        + 0.08 * (t * 16.0).sin();
                    if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                        tf.translation = Vec3::new(
                            center.x + off_x * size.x,
                            center.y + off_y * size.y,
                            z_base + 0.0003,
                        );
                        tf.scale = Vec3::splat(0.96 + pulse * 0.10);
                    }
                    if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                        sp.color = Color::srgba(1.0, 0.62, 0.35, 0.42 * pulse);
                    }
                }
                BuildingFxKind::BillboardGlimmer {
                    off_x,
                    off_y,
                    span_frac,
                    height_frac,
                    phase,
                } => {
                    // Subtle periodic sheen: idle ~85% of the time, sweeps smoothly across sign for ~0.9s
                    let period = 6.8f32;
                    let sweep_dur = 0.92f32;
                    let local_t = ((t + phase * 1.35) % period + period) % period;
                    if local_t >= sweep_dur {
                        if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                            sp.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
                        }
                    } else {
                        let p = local_t / sweep_dur; // 0..1 left-to-right sweep
                        let bell = (p * std::f32::consts::PI).sin(); // smooth fade in & out
                        let half_span = span_frac * size.x * 0.44;
                        let sweep_x = center.x + off_x * size.x + (p * 2.0 - 1.0) * half_span;
                        let sweep_y = center.y + off_y * size.y;
                        let h = (height_frac * size.y).max(4.5);
                        if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                            tf.translation = Vec3::new(sweep_x, sweep_y, z_base + 0.0005);
                        }
                        if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                            sp.custom_size = Some(Vec2::new(h * 1.15, h));
                            // Just a hint of sunlight / sign glimmer!
                            sp.color = Color::srgba(1.0, 0.98, 0.88, 0.32 * bell);
                        }
                    }
                }
                BuildingFxKind::BigAmericanFlag => {
                    // Center of pixels x=1..=9 (5.5), y=1..=8 (5.0) on Elementary School's 48x48 sprite
                    let (fx, fy) = px_to_off(5.5, 5.0);
                    let fi = ((t * 5.2) as usize) % 4;
                    if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                        tf.translation = Vec3::new(
                            center.x + fx * size.x,
                            center.y + fy * size.y,
                            z_base + 0.0006,
                        );
                    }
                    if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                        sp.image = bank.us_flag_frames[fi].clone();
                        sp.custom_size =
                            Some(Vec2::new(size.x * (9.0 / 48.0), size.y * (8.0 / 48.0)));
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum IndoorFxKind {
    HearthGlow {
        tx: f32,
        ty: f32,
        tw: f32,
        th: f32,
        phase: f32,
    },
    NeonPulse {
        tx: f32,
        ty: f32,
        tw: f32,
        th: f32,
        phase: f32,
    },
    SunMote {
        tx: f32,
        ty: f32,
        drift_x: f32,
        drift_y: f32,
        size_tiles: f32,
        speed: f32,
        phase: f32,
    },
}

struct IndoorFxEntry {
    entity: Entity,
    kind: IndoorFxKind,
}

#[derive(Resource, Default)]
pub struct IndoorAmbiencePool {
    active_key: Option<(usize, usize, String)>,
    entries: Vec<IndoorFxEntry>,
}

fn indoor_effects_for_room(name: &str) -> Vec<IndoorFxKind> {
    let low = name.to_ascii_lowercase();
    let mote = |tx, ty, drift_x, drift_y, size_tiles, speed, phase| IndoorFxKind::SunMote {
        tx,
        ty,
        drift_x,
        drift_y,
        size_tiles,
        speed,
        phase,
    };
    if low.contains("craftsman") {
        vec![
            IndoorFxKind::HearthGlow { tx: 40.0, ty: 3.0, tw: 12.0, th: 7.0, phase: 0.2 },
            mote(7.5, 4.5, 1.4, 0.7, 0.9, 0.55, 0.4),
            mote(68.5, 4.5, -1.2, 0.8, 0.9, 0.48, 2.1),
        ]
    } else if low.contains("victorian inn") {
        vec![
            IndoorFxKind::HearthGlow { tx: 40.0, ty: 3.0, tw: 13.0, th: 7.5, phase: 1.1 },
            mote(8.5, 4.5, 1.3, 0.7, 0.9, 0.45, 1.3),
            mote(68.5, 4.5, -1.2, 0.7, 0.9, 0.52, 3.2),
        ]
    } else if low.contains("yellow cottage") || low.contains("cottage") {
        vec![
            IndoorFxKind::HearthGlow { tx: 40.0, ty: 3.0, tw: 12.0, th: 7.0, phase: 0.7 },
            mote(8.5, 4.5, 1.4, 0.8, 0.9, 0.56, 0.8),
            mote(66.0, 5.0, -1.5, 0.9, 1.0, 0.49, 2.9),
        ]
    } else if low.contains("loggers bar") || low.contains("bar") {
        vec![
            IndoorFxKind::NeonPulse { tx: 19.0, ty: 1.5, tw: 10.0, th: 4.0, phase: 0.3 },
            IndoorFxKind::HearthGlow { tx: 41.0, ty: 27.0, tw: 12.0, th: 7.0, phase: 1.6 },
        ]
    } else if low.contains("redwood coffee") || low.contains("cafe") {
        vec![
            IndoorFxKind::HearthGlow { tx: 17.0, ty: 27.0, tw: 12.0, th: 7.0, phase: 0.5 },
            mote(33.0, 4.5, 1.3, 0.7, 0.9, 0.50, 0.7),
            mote(47.0, 4.5, -1.1, 0.8, 0.9, 0.46, 2.4),
            mote(54.0, 29.0, 1.2, 0.7, 0.85, 0.52, 3.8),
        ]
    } else if low.contains("church") {
        vec![
            mote(25.0, 5.0, 1.6, 0.9, 1.0, 0.38, 0.2),
            mote(33.0, 5.5, -1.4, 1.0, 0.95, 0.42, 1.5),
            mote(48.0, 5.0, 1.2, 1.0, 1.0, 0.34, 2.8),
            mote(55.0, 5.5, -1.5, 0.8, 0.95, 0.40, 4.1),
        ]
    } else if low.contains("library") {
        vec![
            mote(32.5, 5.0, 1.4, 0.8, 0.95, 0.40, 0.4),
            mote(47.5, 5.0, -1.2, 0.8, 0.95, 0.46, 1.9),
            mote(66.0, 5.5, 1.4, 0.9, 1.0, 0.38, 3.5),
        ]
    } else if low.contains("school") {
        vec![
            mote(5.5, 5.0, 1.5, 0.8, 0.9, 0.50, 0.6),
            mote(70.5, 5.0, -1.4, 0.8, 0.9, 0.48, 3.7),
        ]
    } else if low.contains("antique shop") {
        vec![
            mote(7.5, 5.0, 1.2, 0.8, 0.9, 0.36, 0.9),
            mote(66.5, 5.0, -1.2, 0.8, 0.9, 0.38, 4.0),
        ]
    } else if low.contains("town park") {
        vec![
            mote(66.0, 6.0, 1.8, 1.0, 1.0, 0.42, 0.6),
            mote(40.0, 10.0, -1.6, 0.9, 0.95, 0.36, 2.4),
        ]
    } else if low.contains("town hall") {
        vec![
            mote(9.0, 5.0, 1.4, 0.8, 0.95, 0.40, 0.5),
            mote(33.5, 5.0, -1.2, 0.8, 0.95, 0.38, 1.8),
            mote(65.0, 5.0, 1.3, 0.8, 0.95, 0.42, 3.1),
        ]
    } else if low.contains("bank") {
        vec![
            IndoorFxKind::HearthGlow { tx: 17.0, ty: 27.0, tw: 12.0, th: 7.0, phase: 0.5 },
            mote(33.0, 5.0, 1.2, 0.7, 0.85, 0.40, 1.1),
            mote(47.0, 5.0, -1.1, 0.7, 0.85, 0.36, 2.7),
        ]
    } else if low.contains("gun shop") {
        vec![
            IndoorFxKind::HearthGlow { tx: 17.0, ty: 27.0, tw: 12.0, th: 7.0, phase: 0.9 },
            mote(33.0, 5.0, 1.2, 0.7, 0.85, 0.38, 1.4),
        ]
    } else if low.contains("mansion") {
        vec![
            IndoorFxKind::HearthGlow { tx: 17.0, ty: 27.0, tw: 12.0, th: 7.0, phase: 0.4 },
            mote(32.5, 5.0, 1.5, 0.9, 1.0, 0.40, 0.7),
            mote(47.5, 5.0, -1.4, 0.9, 1.0, 0.44, 2.6),
            mote(66.5, 5.0, -1.2, 0.8, 0.9, 0.38, 3.9),
        ]
    } else {
        Vec::new()
    }
}

/// Subtle 60 FPS ambient lighting & sunlit dust motes inside expanded `80x50`-tile rooms.
#[allow(clippy::too_many_arguments)]
pub fn sync_indoor_ambience(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<AmbientSpriteBank>,
    mut pool: ResMut<IndoorAmbiencePool>,
    mut commands: Commands,
    mut tf_q: Query<&mut Transform>,
    mut sp_q: Query<&mut Sprite>,
    mut vis_q: Query<&mut Visibility>,
) {
    let Some((hx, hy)) = active_expanded_home(&sandbox) else {
        for entry in &pool.entries {
            if let Ok(mut vis) = vis_q.get_mut(entry.entity) {
                *vis = Visibility::Hidden;
            }
        }
        return;
    };

    let room_name = sandbox
        .world
        .custom_house_at(hx, hy)
        .map(|cs| cs.name.clone())
        .unwrap_or_default();
    let key = (hx, hy, room_name.clone());

    if pool.active_key.as_ref() != Some(&key) {
        for entry in pool.entries.drain(..) {
            commands.entity(entry.entity).despawn_recursive();
        }
        let specs = indoor_effects_for_room(&room_name);
        for kind in specs {
            let img = match kind {
                IndoorFxKind::NeonPulse { .. } => bank.neon_glow.clone(),
                IndoorFxKind::HearthGlow { .. } | IndoorFxKind::SunMote { .. } => {
                    bank.warm_glow.clone()
                }
            };
            let entity = commands
                .spawn((
                    Sprite {
                        image: img,
                        custom_size: Some(Vec2::splat(12.0)),
                        color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, INTERIOR_LIGHT_Z),
                    Visibility::Inherited,
                ))
                .id();
            pool.entries.push(IndoorFxEntry { entity, kind });
        }
        pool.active_key = Some(key);
    }

    if pool.entries.is_empty() {
        return;
    }

    let t = time.elapsed_secs();
    let room_size = expanded_room_size(&sandbox.world, hx, hy);
    let to_world = |tx: f32, ty: f32| -> (f32, f32) {
        (
            (tx / 80.0 - 0.5) * room_size.x,
            (0.5 - ty / 50.0) * room_size.y,
        )
    };

    for entry in &pool.entries {
        if let Ok(mut vis) = vis_q.get_mut(entry.entity) {
            *vis = Visibility::Inherited;
        }
        match entry.kind {
            IndoorFxKind::HearthGlow { tx, ty, tw, th, phase } => {
                let (wx, wy) = to_world(tx, ty);
                let pulse = 0.68
                    + 0.20 * (t * 2.8 + phase).sin()
                    + 0.12 * (t * 7.6 + phase * 1.7).sin();
                if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                    tf.translation = Vec3::new(wx, wy, INTERIOR_LIGHT_Z);
                    tf.scale = Vec3::splat(0.95 + pulse * 0.08);
                }
                if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                    sp.custom_size = Some(Vec2::new(
                        (tw / 80.0) * room_size.x,
                        (th / 50.0) * room_size.y,
                    ));
                    sp.color = Color::srgba(1.0, 0.84, 0.52, 0.28 * pulse);
                }
            }
            IndoorFxKind::NeonPulse { tx, ty, tw, th, phase } => {
                let (wx, wy) = to_world(tx, ty);
                let pulse = 0.70
                    + 0.22 * (t * 4.2 + phase).sin()
                    + 0.08 * (t * 15.0 + phase).sin();
                if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                    tf.translation = Vec3::new(wx, wy, INTERIOR_LIGHT_Z);
                    tf.scale = Vec3::splat(0.96 + pulse * 0.09);
                }
                if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                    sp.custom_size = Some(Vec2::new(
                        (tw / 80.0) * room_size.x,
                        (th / 50.0) * room_size.y,
                    ));
                    sp.color = Color::srgba(1.0, 0.58, 0.36, 0.36 * pulse);
                }
            }
            IndoorFxKind::SunMote { tx, ty, drift_x, drift_y, size_tiles, speed, phase } => {
                let mx = tx + (t * speed + phase).sin() * drift_x;
                let my = ty + (t * speed * 0.78 + phase * 1.4).cos() * drift_y;
                let (wx, wy) = to_world(mx, my);
                let twinkle = (0.5 + 0.5 * (t * 1.35 + phase * 2.1).sin()).powf(1.2);
                if let Ok(mut tf) = tf_q.get_mut(entry.entity) {
                    tf.translation = Vec3::new(wx, wy, INTERIOR_LIGHT_Z);
                    tf.scale = Vec3::splat(0.8 + twinkle * 0.35);
                }
                if let Ok(mut sp) = sp_q.get_mut(entry.entity) {
                    sp.custom_size = Some(Vec2::splat((size_tiles / 80.0) * room_size.x));
                    sp.color = Color::srgba(1.0, 0.96, 0.78, 0.34 * twinkle);
                }
            }
        }
    }
}
