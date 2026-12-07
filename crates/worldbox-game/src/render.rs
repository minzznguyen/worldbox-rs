use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{AttackAnim, AttackAnimKind, BuildingKind, TileKind, Traits, WORLD_H, WORLD_W};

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

            let th = &sandbox.theme;
            let mut base = match tile {
                TileKind::DeepOcean => {
                    let shimmer = if ((x + y + anim_tick) % 19) == 0 { 10 } else { 0 };
                    [
                        th.deep_water[0].saturating_add(shimmer),
                        th.deep_water[1].saturating_add(shimmer),
                        th.deep_water[2].saturating_add(shimmer),
                    ]
                }
                TileKind::ShallowWater => {
                    let shimmer = if ((x * 2 + y + anim_tick) % 13) == 0 { 14 } else { 0 };
                    [
                        th.shallow_water[0].saturating_add(shimmer),
                        th.shallow_water[1].saturating_add(shimmer),
                        th.shallow_water[2].saturating_add(shimmer),
                    ]
                }
                TileKind::Sand => [
                    clamp_u8(th.sand[0] as i16 + grain * 2),
                    clamp_u8(th.sand[1] as i16 + grain * 2),
                    clamp_u8(th.sand[2] as i16 + grain),
                ],
                TileKind::Plains => [
                    clamp_u8(th.plains[0] as i16 + grain * 2),
                    clamp_u8(th.plains[1] as i16 + grain * 2),
                    clamp_u8(th.plains[2] as i16 + grain),
                ],
                TileKind::Forest => [
                    clamp_u8(th.forest[0] as i16 + grain),
                    clamp_u8(th.forest[1] as i16 + grain * 2),
                    clamp_u8(th.forest[2] as i16 + grain),
                ],
                TileKind::Hills => [
                    clamp_u8(th.hills[0] as i16 + grain * 2),
                    clamp_u8(th.hills[1] as i16 + grain * 2),
                    clamp_u8(th.hills[2] as i16 + grain * 2),
                ],
                TileKind::Mountain => [
                    clamp_u8(th.mountain[0] as i16 + grain * 2),
                    clamp_u8(th.mountain[1] as i16 + grain * 2),
                    clamp_u8(th.mountain[2] as i16 + grain * 2),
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
                                col = blend_rgb(th.forest, th.accent, 0.25); // sunlit canopy crown
                            } else if sx == 1 && sy == 2 {
                                col = [
                                    (th.hills[0] as u16 * 2 / 3) as u8,
                                    (th.hills[1] as u16 / 2) as u8,
                                    (th.hills[2] as u16 / 3) as u8,
                                ]; // tree trunk
                            } else if (sx == 0 || sx == 2) && sy == 1 {
                                col = [
                                    th.forest[0].saturating_sub(18),
                                    th.forest[1].saturating_sub(24),
                                    th.forest[2].saturating_sub(14),
                                ]; // deep foliage
                            }
                        }
                        TileKind::Mountain => {
                            if sy == 0 && sx == 1 {
                                col = th.accent; // theme snow/ember/crystal peak
                            } else if sy == 1 && (sx == 0 || sx == 2) {
                                col = blend_rgb(th.mountain, th.accent, 0.22);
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
                                col = [236, 192, 146]; // bright raw iron ore specks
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
                            let damaged = world.building_hp[idx] < BuildingKind::Wall.max_hp() / 2;
                            if sy == 0 {
                                col = if sx == 1 { [78, 82, 92] } else { [226, 228, 236] }; // bright stone battlements
                            } else if damaged && ((sx == 1 && sy == 1) || (sx == 2 && sy == 2)) {
                                col = [56, 50, 46]; // siege/dismantle crack
                            } else if sy == 1 && sx == 1 {
                                col = [126, 130, 140]; // stone masonry mortar
                            } else if sy == 2 && owner != 0 && (owner as usize) < k_colors.len() {
                                col = blend_rgb([168, 172, 180], k_colors[owner as usize], 0.50);
                            } else {
                                col = [184, 188, 196]; // crisp light-stone wall body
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
                        BuildingKind::RangersHideout => {
                            if sy == 0 {
                                col = [46, 148, 66]; // forest canopy roof
                            } else if sx == 1 && sy == 1 {
                                col = [94, 242, 124]; // emerald vine crystal
                            } else {
                                col = [102, 72, 42]; // dark oak base
                            }
                        }
                        BuildingKind::MusketeerGarrison => {
                            if sx == 1 && sy == 0 {
                                col = [242, 206, 86]; // gold trim crest
                            } else if sy == 0 {
                                col = [52, 82, 152]; // navy roof
                            } else if sx == 1 && sy == 1 {
                                col = [34, 34, 42]; // rifle slit
                            } else {
                                col = [198, 186, 158]; // sandstone walls
                            }
                        }
                        BuildingKind::HolyOrder => {
                            if sx == 1 && (sy == 0 || sy == 1) {
                                col = [255, 218, 72]; // golden paladin cross
                            } else {
                                col = [242, 242, 248]; // radiant white citadel
                            }
                        }
                        BuildingKind::BarbarianHall => {
                            if sy == 0 {
                                col = if sx == 0 || sx == 2 {
                                    [238, 228, 202] // horned roof tips
                                } else {
                                    [158, 56, 44] // crimson ridge
                                };
                            } else {
                                col = [132, 92, 54]; // Nordic timber hall
                            }
                        }
                        BuildingKind::ArcaneWizard => {
                            if sx == 1 && sy == 0 {
                                col = if (x + y + anim_tick) % 2 == 0 {
                                    [226, 98, 255] // violet orb
                                } else {
                                    [255, 226, 255] // white flash core
                                };
                            } else {
                                col = [58, 34, 108]; // obsidian-indigo spire
                            }
                        }
                        BuildingKind::SorcererMage => {
                            if sx == 1 && sy == 0 {
                                col = if (x + y + anim_tick) % 2 == 0 {
                                    [255, 168, 46] // amber hex flame
                                } else {
                                    [255, 226, 112]
                                };
                            } else if sy == 0 {
                                col = [132, 46, 108]; // fiery purple roof
                            } else {
                                col = [76, 62, 82]; // dark stone
                            }
                        }
                        BuildingKind::BigBertha => {
                            if sx == 1 && sy == 0 {
                                col = [238, 78, 42]; // giant mortar mouth
                            } else if sy == 2 && (sx == 0 || sx == 2) {
                                col = [224, 182, 72]; // brass rivets
                            } else {
                                col = [48, 50, 58]; // iron-blackened bunker
                            }
                        }
                        BuildingKind::TeslaTower => {
                            if sx == 1 && (sy == 0 || sy == 1) {
                                col = if (x + y + anim_tick) % 2 == 0 {
                                    [138, 246, 255] // crackling cyan coil
                                } else {
                                    [255, 255, 255] // electric white arc
                                };
                            } else {
                                col = [124, 138, 158]; // steel pylon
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
    let elapsed = time.elapsed_secs();
    for u in &world.units {
        let base_cx = (u.x * PX_PER_TILE as f32) as i32;
        let base_cy = (u.y * PX_PER_TILE as f32) as i32;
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

        // Ground shadow stays anchored beneath feet
        put_px_i32(data, base_cx, base_cy + 2, [20, 20, 20]);

        let (cx, cy) = if world.dance_party_mode {
            let phase = elapsed * 9.0 + (u.id as f32) * 1.13;
            let hop = if (phase * 2.0).sin() > 0.2 { -1 } else { 0 };
            let sway = (phase.sin() * 0.85).round() as i32;
            (base_cx + sway, base_cy + hop)
        } else {
            (base_cx, base_cy)
        };

        // Tunic body
        put_px_i32(data, cx, cy + 1, tunic_col);
        put_px_i32(data, cx - 1, cy + 1, tunic_col);
        put_px_i32(data, cx + 1, cy + 1, tunic_col);
        // Head
        put_px_i32(data, cx, cy, head_col);

        if world.dance_party_mode {
            // 4-beat party dance arms & occasional colorful music beat sparkle
            let beat = ((elapsed * 6.0 + (u.id as f32) * 0.7) as usize) % 4;
            match beat {
                0 => {
                    // Left arm up, right arm out
                    put_px_i32(data, cx - 2, cy, head_col);
                    put_px_i32(data, cx + 2, cy + 1, head_col);
                }
                1 => {
                    // Both arms raised high!
                    put_px_i32(data, cx - 2, cy - 1, head_col);
                    put_px_i32(data, cx + 2, cy - 1, head_col);
                }
                2 => {
                    // Right arm up, left arm out
                    put_px_i32(data, cx + 2, cy, head_col);
                    put_px_i32(data, cx - 2, cy + 1, head_col);
                }
                _ => {
                    // Disco groove wide arms + tiny beat sparkle above head
                    put_px_i32(data, cx - 2, cy, head_col);
                    put_px_i32(data, cx + 2, cy, head_col);
                    let note_col = match u.id % 3 {
                        0 => [255, 224, 76],
                        1 => [102, 236, 255],
                        _ => [255, 118, 214],
                    };
                    put_px_i32(data, cx + 1, cy - 2, note_col);
                }
            }
        }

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

    // 2b. Render live war attack animations (slashes, arrows, tracers, cannonballs, rays, lightning, axes)
    draw_attack_anims(data, &world.attack_anims, anim_tick);

    // 2c. Render majestic flying dragons (animated wing flaps, hover bobbing in place & ground shadow)
    draw_dragons(data, &world.dragons, time.elapsed_secs());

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

fn draw_attack_anims(data: &mut [u8], anims: &[AttackAnim], anim_tick: usize) {
    let scale = PX_PER_TILE as f32;
    for a in anims {
        let p = (a.age / a.duration.max(0.01)).clamp(0.0, 1.0);
        let fx = a.from_x * scale;
        let fy = a.from_y * scale;
        let tx = a.to_x * scale;
        let ty = a.to_y * scale;
        let dx = tx - fx;
        let dy = ty - fy;
        let dist = (dx * dx + dy * dy).sqrt().max(0.1);
        let nx = dx / dist;
        let ny = dy / dist;

        match a.kind {
            AttackAnimKind::SwordSlash => {
                // Dynamic sweeping arc across the clash midpoint
                let mx = fx + dx * 0.65;
                let my = fy + dy * 0.65;
                let base_ang = dy.atan2(dx);
                let sweep = -1.15 + p * 2.3;
                for off in [-0.45f32, 0.0, 0.45] {
                    let ang = base_ang + sweep + off;
                    for r in [2.0f32, 3.6, 5.0] {
                        let px = (mx + ang.cos() * r) as i32;
                        let py = (my + ang.sin() * r) as i32;
                        put_px_i32(data, px, py, a.color);
                    }
                }
                put_px_i32(data, mx as i32, my as i32, [255, 255, 255]);
            }
            AttackAnimKind::Arrow => {
                let arc_y = -(p * std::f32::consts::PI).sin() * 5.0;
                let hx = fx + dx * p;
                let hy = fy + dy * p + arc_y;
                put_px_i32(data, hx as i32, hy as i32, [255, 255, 255]);
                put_px_i32(data, (hx - nx * 1.4) as i32, (hy - ny * 1.4) as i32, a.color);
                put_px_i32(data, (hx - nx * 2.8) as i32, (hy - ny * 2.8) as i32, [156, 108, 62]);
            }
            AttackAnimKind::SniperTracer => {
                let start_t = (p * 0.65).clamp(0.0, 0.9);
                let sx = fx + dx * start_t;
                let sy = fy + dy * start_t;
                draw_line_px(data, sx, sy, tx, ty, a.color);
                put_px_i32(data, fx as i32, fy as i32, [255, 255, 255]);
                put_px_i32(data, fx as i32 + 1, fy as i32, [255, 224, 112]);
                put_px_i32(data, tx as i32, ty as i32, [255, 255, 255]);
            }
            AttackAnimKind::Cannonball => {
                let arc_y = -(p * std::f32::consts::PI).sin() * 14.0;
                let bx = fx + dx * p;
                let by = fy + dy * p + arc_y;
                // Smoke trail pixel behind projectile
                let prev_p = (p - 0.12).max(0.0);
                let trail_arc = -(prev_p * std::f32::consts::PI).sin() * 14.0;
                put_px_i32(
                    data,
                    (fx + dx * prev_p) as i32,
                    (fy + dy * prev_p + trail_arc) as i32,
                    a.color,
                );
                // 2x2 dark iron cannonball
                let ix = bx as i32;
                let iy = by as i32;
                put_px_i32(data, ix, iy, [34, 34, 40]);
                put_px_i32(data, ix + 1, iy, [58, 58, 66]);
                put_px_i32(data, ix, iy + 1, [34, 34, 40]);
                put_px_i32(data, ix + 1, iy + 1, a.color);
            }
            AttackAnimKind::ArcaneBeam => {
                draw_line_px(data, fx, fy, tx, ty, a.color);
                let pulse_t = ((anim_tick as f32 * 0.35 + p) % 1.0).clamp(0.0, 1.0);
                let px = (fx + dx * pulse_t) as i32;
                let py = (fy + dy * pulse_t) as i32;
                put_px_i32(data, px, py, [255, 255, 255]);
                put_px_i32(data, tx as i32, ty as i32, [255, 255, 255]);
            }
            AttackAnimKind::ChainLightning => {
                // 4-segment jagged electric zigzag alternating every frame
                let perp_x = -ny;
                let perp_y = nx;
                let mut prev_x = fx;
                let mut prev_y = fy;
                for seg in 1..=4 {
                    let t = seg as f32 / 4.0;
                    let jitter = if seg == 4 {
                        0.0
                    } else {
                        let sign = if (seg + anim_tick) % 2 == 0 { 1.0 } else { -1.0 };
                        sign * 3.5
                    };
                    let cx = fx + dx * t + perp_x * jitter;
                    let cy = fy + dy * t + perp_y * jitter;
                    draw_line_px(data, prev_x, prev_y, cx, cy, a.color);
                    put_px_i32(data, cx as i32, cy as i32, [255, 255, 255]);
                    prev_x = cx;
                    prev_y = cy;
                }
            }
            AttackAnimKind::ThrowingAxe => {
                let arc_y = -(p * std::f32::consts::PI).sin() * 7.0;
                let ax = (fx + dx * p) as i32;
                let ay = (fy + dy * p + arc_y) as i32;
                if (anim_tick + (p * 10.0) as usize) % 2 == 0 {
                    put_px_i32(data, ax, ay, [232, 238, 246]);
                    put_px_i32(data, ax + 1, ay + 1, a.color);
                } else {
                    put_px_i32(data, ax + 1, ay, [232, 238, 246]);
                    put_px_i32(data, ax, ay + 1, a.color);
                }
            }
        }
    }
}

fn draw_line_px(data: &mut [u8], x0: f32, y0: f32, x1: f32, y1: f32, col: [u8; 3]) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
    for s in 0..=steps.min(240) {
        let t = s as f32 / steps as f32;
        let px = (x0 + dx * t) as i32;
        let py = (y0 + dy * t) as i32;
        put_px_i32(data, px, py, col);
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

fn darken_px_i32(data: &mut [u8], x: i32, y: i32, factor: f32) {
    if x < 0 || y < 0 || x >= TEX_W as i32 || y >= TEX_H as i32 {
        return;
    }
    let off = ((y as usize) * TEX_W + (x as usize)) * 4;
    if off + 3 < data.len() {
        data[off] = ((data[off] as f32) * factor) as u8;
        data[off + 1] = ((data[off + 1] as f32) * factor) as u8;
        data[off + 2] = ((data[off + 2] as f32) * factor) as u8;
    }
}

fn draw_dragons(data: &mut [u8], dragons: &[worldbox_core::Dragon], elapsed: f32) {
    for d in dragons {
        let base_cx = (d.x * PX_PER_TILE as f32) as i32;
        let base_cy = (d.y * PX_PER_TILE as f32) as i32;
        let dir: i32 = if d.facing_right { 1 } else { -1 };

        // Continuous 60fps flying-in-place wing flap & gentle vertical hover bobbing
        let flap_sin = (elapsed * 8.5 + d.id as f32 * 1.7).sin();
        let bob_y = ((elapsed * 5.2 + d.id as f32).sin() * 1.6).round() as i32;
        let tail_wag = ((elapsed * 6.5 + d.id as f32).sin() * 1.2).round() as i32;

        // 1. Soft aerial ground shadow below the dragon (widens/narrows as wings flap)
        let shadow_y = base_cy + 7;
        let shadow_rx = if flap_sin.abs() < 0.45 { 4 } else { 3 };
        for sy in -1..=1 {
            for sx in -shadow_rx..=shadow_rx {
                if sx * sx + sy * sy * 4 <= shadow_rx * shadow_rx {
                    darken_px_i32(data, base_cx + sx, shadow_y + sy, 0.52);
                }
            }
        }

        // Elevated dragon center (bobs smoothly while flying in place or soaring)
        let cx = base_cx;
        let cy = base_cy - 3 + bob_y;

        // Vibrant crimson-ruby scales + golden horns/belly + glowing amber eye
        let scale_main = [224, 42, 36];
        let scale_dark = [148, 20, 26];
        let wing_mem = [184, 34, 38];
        let wing_tip = [246, 128, 44];
        let gold_trim = [252, 208, 76];
        let eye_glow = [255, 248, 156];

        let put_rel = |buf: &mut [u8], rx: i32, ry: i32, col: [u8; 3]| {
            put_px_i32(buf, cx + rx * dir, cy + ry, col);
        };

        // 2. Animated flapping wings (3 distinct vertical positions: high-up, mid-spread, low-down)
        if flap_sin > 0.35 {
            // Wings UP high
            for &(rx, ry, c) in &[
                (-1, -2, scale_dark),
                (0, -2, scale_dark),
                (-2, -3, wing_mem),
                (-1, -3, wing_mem),
                (0, -3, wing_mem),
                (1, -3, scale_dark),
                (-3, -4, wing_tip),
                (-2, -4, wing_mem),
                (-1, -4, wing_mem),
                (0, -4, wing_tip),
                (-3, -5, gold_trim),
                (-1, -5, wing_tip),
            ] {
                put_rel(data, rx, ry, c);
            }
        } else if flap_sin < -0.35 {
            // Wings DOWN low
            for &(rx, ry, c) in &[
                (-1, 2, scale_dark),
                (0, 2, scale_dark),
                (-2, 3, wing_mem),
                (-1, 3, wing_mem),
                (0, 3, wing_mem),
                (1, 2, scale_dark),
                (-3, 4, wing_tip),
                (-2, 4, wing_mem),
                (-1, 4, wing_mem),
                (0, 4, wing_tip),
            ] {
                put_rel(data, rx, ry, c);
            }
        } else {
            // Wings MID-SPREAD wide
            for &(rx, ry, c) in &[
                (-2, -2, wing_tip),
                (-1, -2, wing_mem),
                (0, -2, wing_mem),
                (1, -2, wing_tip),
                (-3, -1, wing_mem),
                (-2, -1, wing_mem),
                (1, -1, wing_mem),
                (-2, 2, wing_tip),
                (-1, 2, wing_mem),
                (0, 2, wing_mem),
            ] {
                put_rel(data, rx, ry, c);
            }
        }

        // 3. Swaying barbed tail
        put_rel(data, -3, 0, scale_dark);
        put_rel(data, -4, tail_wag, scale_main);
        put_rel(data, -5, tail_wag, gold_trim);

        // 4. Muscular torso & golden underbelly
        put_rel(data, -2, 0, scale_main);
        put_rel(data, -1, 0, scale_main);
        put_rel(data, 0, 0, scale_main);
        put_rel(data, 1, 0, scale_main);
        put_rel(data, -1, -1, scale_dark);
        put_rel(data, 0, -1, scale_dark);
        put_rel(data, -1, 1, gold_trim);
        put_rel(data, 0, 1, gold_trim);
        put_rel(data, 1, 1, gold_trim);

        // 5. Neck, horned head, glowing eye & snout
        put_rel(data, 2, -1, scale_main);
        put_rel(data, 2, 0, scale_main);
        put_rel(data, 3, -1, scale_main);
        put_rel(data, 3, 0, scale_dark);
        put_rel(data, 4, -1, scale_main);
        put_rel(data, 4, 0, gold_trim); // fiery jaw/snout
        put_rel(data, 3, -2, gold_trim); // dragon horn
        put_rel(data, 2, -2, gold_trim); // back horn
        put_rel(data, 3, -1, eye_glow); // glowing yellow eye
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
