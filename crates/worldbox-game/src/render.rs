use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{BuildingKind, TileKind, Traits, WORLD_H, WORLD_W};

use crate::chat::ChatRes;
use crate::SandboxRes;

pub const PX_PER_TILE: usize = 3;
pub const TEX_W: usize = WORLD_W * PX_PER_TILE; // 480
pub const TEX_H: usize = WORLD_H * PX_PER_TILE; // 300
pub const WORLD_SPRITE_W: f32 = 960.0;
pub const WORLD_SPRITE_H: f32 = 600.0;

#[derive(Resource)]
pub struct WorldCanvasRes {
    pub image_handle: Handle<Image>,
}

pub fn setup_world_canvas(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        Camera2d,
        OrthographicProjection {
            scale: 0.92,
            ..OrthographicProjection::default_2d()
        },
    ));

    let mut image = Image::new_fill(
        Extent3d {
            width: TEX_W as u32,
            height: TEX_H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[22, 75, 128, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);

    commands.spawn((
        Sprite {
            image: handle.clone(),
            custom_size: Some(Vec2::new(WORLD_SPRITE_W, WORLD_SPRITE_H)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    commands.insert_resource(WorldCanvasRes {
        image_handle: handle,
    });
}

/// Renders terrain, animated water shimmer, forests, kingdom borders, buildings, fire,
/// units with trait indicators, blast shockwaves, and cursor brush ring directly into GPU pixels.
pub fn update_world_texture(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    chat: Res<ChatRes>,
    canvas: Res<WorldCanvasRes>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(img) = images.get_mut(&canvas.image_handle) else {
        return;
    };
    let data = &mut img.data;
    let world = &sandbox.world;
    let anim_tick = (time.elapsed_secs() * 5.0) as usize;

    // Lookup table for kingdom colors (fast O(1) per tile)
    let mut k_colors: Vec<[u8; 3]> = vec![[0, 0, 0]; 32];
    for k in &world.kingdoms {
        if k.alive && (k.id as usize) < k_colors.len() {
            k_colors[k.id as usize] = k.color;
        }
    }

    // 1. Render base terrain, foliage details, territory borders, buildings, and fire
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            let tile = world.tiles[idx];
            let building = world.buildings[idx];
            let owner = world.owner[idx];
            let fire = world.fire[idx];

            // Deterministic subtle grain per tile
            let grain = ((x.wrapping_mul(37) ^ y.wrapping_mul(73)) & 7) as i16 - 3;

            let mut base = match tile {
                TileKind::DeepOcean => {
                    let shimmer = if ((x + y + anim_tick) % 19) == 0 { 10 } else { 0 };
                    [20 + shimmer, 68 + shimmer, 118 + shimmer]
                }
                TileKind::ShallowWater => {
                    let shimmer = if ((x * 2 + y + anim_tick) % 13) == 0 { 14 } else { 0 };
                    [44 + shimmer, 128 + shimmer, 184 + shimmer]
                }
                TileKind::Sand => [
                    clamp_u8(232 + grain * 2),
                    clamp_u8(208 + grain * 2),
                    clamp_u8(136 + grain),
                ],
                TileKind::Plains => [
                    clamp_u8(94 + grain * 2),
                    clamp_u8(168 + grain * 2),
                    clamp_u8(68 + grain),
                ],
                TileKind::Forest => [
                    clamp_u8(54 + grain),
                    clamp_u8(126 + grain * 2),
                    clamp_u8(52 + grain),
                ],
                TileKind::Hills => [
                    clamp_u8(134 + grain * 2),
                    clamp_u8(128 + grain * 2),
                    clamp_u8(116 + grain * 2),
                ],
                TileKind::Mountain => [
                    clamp_u8(108 + grain * 2),
                    clamp_u8(102 + grain * 2),
                    clamp_u8(98 + grain * 2),
                ],
                TileKind::Lava => {
                    let pulse = ((x + y + anim_tick * 2) % 4) as u8 * 18;
                    [255, 86 + pulse, 18]
                }
                TileKind::Scorched => [
                    clamp_u8(56 + grain),
                    clamp_u8(50 + grain),
                    clamp_u8(46 + grain),
                ],
                TileKind::Farmland => [
                    clamp_u8(196 + grain),
                    clamp_u8(164 + grain),
                    clamp_u8(72 + grain),
                ],
                // 10 Minecraft-inspired elements
                TileKind::CoalOre => [
                    clamp_u8(116 + grain * 2),
                    clamp_u8(116 + grain * 2),
                    clamp_u8(120 + grain * 2),
                ],
                TileKind::IronOre => [
                    clamp_u8(124 + grain * 2),
                    clamp_u8(120 + grain * 2),
                    clamp_u8(118 + grain * 2),
                ],
                TileKind::DiamondOre => [
                    clamp_u8(98 + grain * 2),
                    clamp_u8(108 + grain * 2),
                    clamp_u8(122 + grain * 2),
                ],
                TileKind::RedstoneOre => [
                    clamp_u8(112 + grain * 2),
                    clamp_u8(102 + grain * 2),
                    clamp_u8(106 + grain * 2),
                ],
                TileKind::Obsidian => [
                    clamp_u8(34 + grain),
                    clamp_u8(22 + grain),
                    clamp_u8(54 + grain * 2),
                ],
                TileKind::TNT => [210, 48, 36],
                TileKind::Ice => {
                    let glint = if ((x + y + anim_tick) % 17) == 0 { 16 } else { 0 };
                    [
                        clamp_u8(152 + glint + grain),
                        clamp_u8(214 + glint + grain),
                        clamp_u8(246 + grain),
                    ]
                }
                TileKind::Clay => [
                    clamp_u8(154 + grain * 2),
                    clamp_u8(164 + grain * 2),
                    clamp_u8(178 + grain * 2),
                ],
                TileKind::Netherrack => [
                    clamp_u8(124 + grain * 3),
                    clamp_u8(46 + grain * 2),
                    clamp_u8(46 + grain * 2),
                ],
                TileKind::Glowstone => {
                    let pulse = (((x + y + anim_tick) % 4) as i16) * 8;
                    [
                        clamp_u8(242 + pulse / 2),
                        clamp_u8(194 + pulse),
                        clamp_u8(88 + pulse),
                    ]
                }
            };

            // Kingdom territory tint & edge border
            let mut is_border = false;
            let mut border_col = [255u8; 3];
            if sandbox.show_borders && owner != 0 && (owner as usize) < k_colors.len() {
                let kc = k_colors[owner as usize];
                border_col = kc;
                base = blend_rgb(base, kc, 0.22);
                let left_diff = x == 0 || world.owner[idx - 1] != owner;
                let right_diff = x + 1 >= WORLD_W || world.owner[idx + 1] != owner;
                let up_diff = y == 0 || world.owner[idx - WORLD_W] != owner;
                let down_diff = y + 1 >= WORLD_H || world.owner[idx + WORLD_W] != owner;
                is_border = left_diff || right_diff || up_diff || down_diff;
            }

            // Fill 3x3 pixel block
            let px0 = x * PX_PER_TILE;
            let py0 = y * PX_PER_TILE;
            for sy in 0..PX_PER_TILE {
                for sx in 0..PX_PER_TILE {
                    let mut col = base;

                    // Crisp micro-tile details
                    match tile {
                        TileKind::Forest => {
                            if sx == 1 && sy == 0 {
                                col = [74, 162, 66]; // sunlit canopy crown
                            } else if sx == 1 && sy == 2 {
                                col = [86, 56, 34]; // tree trunk
                            } else if (sx == 0 || sx == 2) && sy == 1 {
                                col = [34, 96, 38]; // tree foliage
                            }
                        }
                        TileKind::Mountain => {
                            if sy == 0 && sx == 1 {
                                col = [240, 246, 252]; // snow peak
                            } else if sy == 1 && (sx == 0 || sx == 2) {
                                col = [146, 138, 130];
                            }
                        }
                        TileKind::Farmland => {
                            if sy == 1 {
                                col = [156, 124, 52]; // crop furrow
                            }
                        }
                        TileKind::CoalOre => {
                            if (sx == 1 && sy == 1) || (sx == 0 && sy == 2) || (sx == 2 && sy == 0) {
                                col = [28, 28, 32]; // black coal flecks
                            }
                        }
                        TileKind::IronOre => {
                            if (sx == 1 && sy == 1) || (sx == 2 && sy == 0) || (sx == 0 && sy == 2) {
                                col = [218, 184, 152]; // raw iron ore specks
                            }
                        }
                        TileKind::DiamondOre => {
                            if (sx == 1 && sy == 1) || (sx == 2 && sy == 0) {
                                let sparkle = if (x + y + anim_tick) % 5 == 0 { 255 } else { 236 };
                                col = [66, sparkle, 248]; // bright cyan diamond crystals
                            }
                        }
                        TileKind::RedstoneOre => {
                            if (sx == 1 && sy == 1) || (sx == 0 && sy == 0) || (sx == 2 && sy == 2) {
                                let glow = if (x + y + anim_tick) % 3 == 0 { 255 } else { 215 };
                                col = [glow, 32, 42]; // pulsing redstone dust
                            }
                        }
                        TileKind::Obsidian => {
                            if sx == 1 && sy == 0 {
                                col = [74, 42, 114]; // volcanic purple sheen
                            } else if sx == 2 && sy == 2 {
                                col = [18, 12, 28];
                            }
                        }
                        TileKind::TNT => {
                            if sy == 1 {
                                col = if sx == 1 { [56, 22, 22] } else { [242, 238, 230] };
                            } else if sx == 1 {
                                col = [176, 36, 28];
                            }
                        }
                        TileKind::Ice => {
                            if (sx == 0 && sy == 0) || (sx == 1 && sy == 1) {
                                col = [212, 242, 255]; // frosted sheen
                            }
                        }
                        TileKind::Netherrack => {
                            if (sx == 0 && sy == 1) || (sx == 2 && sy == 0) {
                                col = [86, 28, 28];
                            }
                        }
                        TileKind::Glowstone => {
                            if sx == 1 && sy == 1 {
                                col = [255, 246, 176]; // luminous core
                            } else if sx == 0 && sy == 2 {
                                col = [184, 126, 44];
                            }
                        }
                        _ => {}
                    }

                    // Buildings
                    match building {
                        BuildingKind::TownHall => {
                            if sy == 0 {
                                col = if owner != 0 && (owner as usize) < k_colors.len() {
                                    k_colors[owner as usize]
                                } else {
                                    [240, 196, 56]
                                };
                            } else if sx == 1 && sy == 2 {
                                col = [78, 52, 32]; // castle gate
                            } else {
                                col = [228, 220, 206]; // stone keep
                            }
                        }
                        BuildingKind::House => {
                            if sy == 0 {
                                col = [184, 86, 54]; // terracotta roof
                            } else {
                                col = [212, 186, 146]; // timber wall
                            }
                        }
                        BuildingKind::Watchtower => {
                            col = if sy == 0 {
                                [238, 210, 92]
                            } else {
                                [168, 166, 162]
                            };
                        }
                        BuildingKind::OreDeposit => {
                            if (sx == 1 && sy == 1) || (sx == 2 && sy == 0) {
                                col = [245, 208, 76]; // gold ore glint
                            }
                        }
                        BuildingKind::Forge => {
                            if sx == 1 && sy == 1 {
                                col = [255, 142, 38]; // glowing Minecraft furnace!
                            } else if sy == 0 {
                                col = [92, 96, 108]; // slate roof
                            } else {
                                col = [132, 134, 140]; // cobblestone forge walls
                            }
                        }
                        BuildingKind::Barracks => {
                            if sy == 0 {
                                col = [208, 52, 52]; // crimson roof banner
                            } else if sx == 1 && sy == 1 {
                                col = [220, 228, 236]; // crossed steel blades
                            } else {
                                col = [138, 118, 98]; // timber/stone walls
                            }
                        }
                        BuildingKind::CannonTower => {
                            if sx == 1 && sy == 0 {
                                col = if (x + y + anim_tick) % 3 == 0 {
                                    [255, 68, 48] // redstone fuse spark
                                } else {
                                    [214, 52, 42]
                                };
                            } else if sy == 1 && (sx == 0 || sx == 2) {
                                col = [32, 34, 40]; // heavy cannon barrel
                            } else {
                                col = [62, 66, 76]; // blackstone turret
                            }
                        }
                        BuildingKind::WizardTower => {
                            if sx == 1 && sy == 0 {
                                col = if (x + y + anim_tick) % 2 == 0 {
                                    [96, 238, 255] // arcane cyan crystal
                                } else {
                                    [218, 92, 255] // arcane magenta crystal
                                };
                            } else if sx == 1 && sy == 1 {
                                col = [132, 82, 214];
                            } else {
                                col = [84, 52, 146]; // royal indigo spire
                            }
                        }
                        BuildingKind::Wall => {
                            if sy == 0 {
                                col = if sx == 1 { [94, 96, 104] } else { [204, 206, 212] }; // crenellation
                            } else if sy == 2 && owner != 0 && (owner as usize) < k_colors.len() {
                                col = blend_rgb([158, 162, 170], k_colors[owner as usize], 0.35);
                            } else {
                                col = [158, 162, 170]; // stone wall body
                            }
                        }
                        BuildingKind::ArcherTower => {
                            if sy == 0 {
                                col = [158, 108, 56]; // wooden parapet
                            } else if sx == 1 && sy == 1 {
                                col = [42, 38, 34]; // arrow slit
                            } else {
                                col = [178, 172, 158]; // sandstone bastion
                            }
                        }
                        BuildingKind::HealingShrine => {
                            if sx == 1 && sy == 1 {
                                col = if (x + y + anim_tick) % 2 == 0 {
                                    [72, 242, 178] // emerald-cyan healing beacon
                                } else {
                                    [128, 255, 212]
                                };
                            } else if sy == 0 {
                                col = [246, 212, 82]; // gold trim
                            } else {
                                col = [234, 238, 244]; // pale marble
                            }
                        }
                        BuildingKind::None => {}
                    }

                    // Crisp 1px faction territory outline
                    if is_border
                        && ((sx == 0 && (x == 0 || world.owner[idx - 1] != owner))
                            || (sx == 2 && (x + 1 >= WORLD_W || world.owner[idx + 1] != owner))
                            || (sy == 0 && (y == 0 || world.owner[idx - WORLD_W] != owner))
                            || (sy == 2 && (y + 1 >= WORLD_H || world.owner[idx + WORLD_W] != owner)))
                    {
                        col = blend_rgb(col, border_col, 0.78);
                    }

                    // Animated fire overlay
                    if fire > 0 {
                        let flicker = (x * 5 + y * 3 + anim_tick + sx + sy) % 3;
                        col = match flicker {
                            0 => [255, 236, 98],
                            1 => [255, 128, 28],
                            _ => [228, 56, 22],
                        };
                    }

                    put_px(data, px0 + sx, py0 + sy, col);
                }
            }
        }
    }

    // 2. Render living units (crisp pixel sprites + trait halos + combat flashes)
    for u in &world.units {
        let cx = (u.x * PX_PER_TILE as f32) as i32;
        let cy = (u.y * PX_PER_TILE as f32) as i32;
        let head_col = if u.attack_flash > 0 {
            [255, 255, 255]
        } else {
            u.race.color()
        };
        let tunic_col = if let Some(kid) = u.kingdom_id {
            if (kid as usize) < k_colors.len() {
                k_colors[kid as usize]
            } else {
                [210, 210, 210]
            }
        } else {
            [180, 174, 164]
        };

        // Dark 1px outline/shadow beneath feet
        put_px_i32(data, cx, cy + 2, [20, 20, 20]);
        // Tunic body
        put_px_i32(data, cx, cy + 1, tunic_col);
        put_px_i32(data, cx - 1, cy + 1, tunic_col);
        put_px_i32(data, cx + 1, cy + 1, tunic_col);
        // Head
        put_px_i32(data, cx, cy, head_col);

        // Minecraft item pixel indicators (Diamond/Iron weapon, Shield, Torch)
        if u.inventory.has_diamond_gear() {
            put_px_i32(data, cx + 1, cy, [74, 244, 248]); // cyan diamond glint
        } else if u.inventory.has_iron_gear() {
            put_px_i32(data, cx + 1, cy, [218, 226, 236]); // steel iron glint
        }
        if u.inventory.has_shield() {
            put_px_i32(data, cx - 1, cy, [186, 134, 72]); // oak & iron shield
        }
        if u.inventory.has_torch() {
            put_px_i32(data, cx + 1, cy - 1, [255, 214, 74]); // warm torch flame
        }

        // Trait crown indicator (Gold = Genius/Blessed, Violet = Cursed/Stupid)
        if u.traits.has(Traits::GENIUS) || u.traits.has(Traits::BLESSED) {
            put_px_i32(data, cx, cy - 1, [255, 234, 96]);
        } else if u.traits.has(Traits::CURSED) || u.traits.has(Traits::STUPID) {
            put_px_i32(data, cx, cy - 1, [196, 102, 245]);
        }

        // Tiny pixel speech indicator above actively chatting civilian
        if chat
            .active_bubble
            .as_ref()
            .map(|b| b.speaker_id == u.id)
            .unwrap_or(false)
        {
            for dx in -1..=1 {
                put_px_i32(data, cx + dx, cy - 3, [255, 255, 245]);
                put_px_i32(data, cx + dx, cy - 2, [255, 255, 245]);
            }
            put_px_i32(data, cx, cy - 1, [255, 255, 245]);
        }

        // Selected unit highlight ring
        if sandbox.selected_unit == Some(u.id) {
            for d in -2..=2 {
                put_px_i32(data, cx + d, cy - 2, [255, 255, 255]);
                put_px_i32(data, cx + d, cy + 3, [255, 255, 255]);
                put_px_i32(data, cx - 2, cy + d, [255, 255, 255]);
                put_px_i32(data, cx + 2, cy + d, [255, 255, 255]);
            }
        }
    }

    // 3. Render transient blast / spell shockwave rings
    for b in &world.blasts {
        let p = (b.age / b.duration).clamp(0.0, 1.0);
        let r_px = (b.max_radius * p * PX_PER_TILE as f32).max(2.0);
        let cx = b.x * PX_PER_TILE as f32;
        let cy = b.y * PX_PER_TILE as f32;
        let steps = (r_px * 6.5) as usize;
        for s in 0..steps.max(16) {
            let a = (s as f32 / steps.max(16) as f32) * std::f32::consts::TAU;
            let px = (cx + a.cos() * r_px) as i32;
            let py = (cy + a.sin() * r_px) as i32;
            put_px_i32(data, px, py, b.color);
            put_px_i32(data, px + 1, py, b.color);
        }
    }

    // 4. Render hover brush preview ring
    if let Some((hx, hy)) = sandbox.hover_tile {
        let r_px = (sandbox.brush_radius.max(1) * PX_PER_TILE as i32) as f32;
        let cx = (hx as f32 + 0.5) * PX_PER_TILE as f32;
        let cy = (hy as f32 + 0.5) * PX_PER_TILE as f32;
        let steps = (r_px * 5.0).max(20.0) as usize;
        for s in 0..steps {
            let a = (s as f32 / steps as f32) * std::f32::consts::TAU;
            let px = (cx + a.cos() * r_px) as i32;
            let py = (cy + a.sin() * r_px) as i32;
            put_px_i32(data, px, py, [255, 255, 255]);
        }
    }
}

#[inline]
fn put_px(data: &mut [u8], x: usize, y: usize, col: [u8; 3]) {
    let i = (y * TEX_W + x) * 4;
    if i + 3 < data.len() {
        data[i] = col[0];
        data[i + 1] = col[1];
        data[i + 2] = col[2];
        data[i + 3] = 255;
    }
}

#[inline]
fn put_px_i32(data: &mut [u8], x: i32, y: i32, col: [u8; 3]) {
    if x >= 0 && y >= 0 && (x as usize) < TEX_W && (y as usize) < TEX_H {
        put_px(data, x as usize, y as usize, col);
    }
}

#[inline]
fn clamp_u8(v: i16) -> u8 {
    v.clamp(0, 255) as u8
}

#[inline]
fn blend_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let inv = 1.0 - t;
    [
        (a[0] as f32 * inv + b[0] as f32 * t) as u8,
        (a[1] as f32 * inv + b[1] as f32 * t) as u8,
        (a[2] as f32 * inv + b[2] as f32 * t) as u8,
    ]
}
