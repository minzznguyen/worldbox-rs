use worldbox_core::{BuildingKind, TileKind};

use crate::WorldTheme;

pub const PX_PER_TILE: usize = 16;

#[inline]
pub fn clamp_u8(v: i16) -> u8 {
    v.clamp(0, 255) as u8
}

#[inline]
pub fn blend_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let inv = 1.0 - t;
    [
        (a[0] as f32 * inv + b[0] as f32 * t) as u8,
        (a[1] as f32 * inv + b[1] as f32 * t) as u8,
        (a[2] as f32 * inv + b[2] as f32 * t) as u8,
    ]
}

#[inline]
pub fn shade(c: [u8; 3], delta: i16) -> [u8; 3] {
    [
        clamp_u8(c[0] as i16 + delta),
        clamp_u8(c[1] as i16 + delta),
        clamp_u8(c[2] as i16 + delta),
    ]
}

/// Returns true if this tile changes appearance across 5 Hz animation frames.
#[inline]
pub fn is_animated_tile(tile: TileKind, building: BuildingKind, fire: u8) -> bool {
    if fire > 0 {
        return true;
    }
    if matches!(
        tile,
        TileKind::DeepOcean
            | TileKind::ShallowWater
            | TileKind::Lava
            | TileKind::Ice
            | TileKind::DiamondOre
            | TileKind::RedstoneOre
            | TileKind::Glowstone
            | TileKind::TNT
    ) {
        return true;
    }
    matches!(
        building,
        BuildingKind::TownHall
            | BuildingKind::Forge
            | BuildingKind::HealingShrine
            | BuildingKind::WizardTower
            | BuildingKind::ArcaneWizard
            | BuildingKind::SorcererMage
            | BuildingKind::TeslaTower
            | BuildingKind::OreDeposit
    )
}

#[inline]
fn set(px: &mut [[u8; 3]; 256], sx: usize, sy: usize, c: [u8; 3]) {
    if sx < 16 && sy < 16 {
        px[sy * 16 + sx] = c;
    }
}

#[inline]
fn rect(px: &mut [[u8; 3]; 256], x0: usize, y0: usize, w: usize, h: usize, c: [u8; 3]) {
    let x1 = (x0 + w).min(16);
    let y1 = (y0 + h).min(16);
    for y in y0..y1 {
        for x in x0..x1 {
            px[y * 16 + x] = c;
        }
    }
}

#[inline]
fn hash2(x: usize, y: usize) -> usize {
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_tile_16x16(
    buf: &mut [u8],
    buf_w: usize,
    px0: usize,
    py0: usize,
    tile: TileKind,
    building: BuildingKind,
    damaged: bool,
    owner: u32,
    border_col: [u8; 3],
    border_mask: u8,
    wall_mask: u8,
    road_mask: u8,
    fire: u8,
    x: usize,
    y: usize,
    anim_tick: usize,
    th: &WorldTheme,
) {
    let mut px = [[0u8; 3]; 256];
    let h = hash2(x, y);

    // 1. Base 16x16 terrain fill + micro-texture
    let base_tile = match tile {
        TileKind::Scarecrow => TileKind::Farmland,
        t if t.is_sprite_decor() => match road_mask & 0xF0 {
            crate::render::ON_SIDEWALK => TileKind::Sidewalk,
            crate::render::ON_DIRT => TileKind::Path,
            _ => TileKind::Plains,
        },
        t if t.is_decor() => TileKind::Plains,
        TileKind::Crosswalk => TileKind::Road,
        t => t,
    };
    draw_terrain_16x16(&mut px, base_tile, x, y, h, anim_tick, th);
    match tile {
        TileKind::Road => draw_road_markings(&mut px, road_mask, x, y, th),
        TileKind::Crosswalk => draw_crossing(&mut px, road_mask, x, y),
        TileKind::Path => draw_path_edges(&mut px, road_mask, x, y, th),
        TileKind::Sidewalk => draw_kerb(&mut px, road_mask),
        t if t.is_sprite_decor() && base_tile == TileKind::Sidewalk => {
            draw_kerb(&mut px, road_mask & 15);
            if t == TileKind::StreetTree {
                // The square of earth it grows in
                rect(&mut px, 3, 4, 10, 10, [120, 114, 104]);
                rect(&mut px, 4, 5, 8, 8, [104, 78, 54]);
                rect(&mut px, 5, 6, 3, 2, [88, 64, 44]);
            }
        }
        TileKind::FlowerBed | TileKind::PicketFence | TileKind::Wildflowers | TileKind::Hedge => {
            draw_flat_decor(&mut px, tile, road_mask, x, y, th);
        }
        _ => {}
    }

    // 2. Kingdom territory tint overlay (before building so roofs/stone stay crisp)
    if owner != 0 {
        for c in &mut px {
            *c = blend_rgb(*c, border_col, 0.17);
        }
    }

    // 3. Detailed 16x16 building artwork
    if building != BuildingKind::None {
        draw_building_16x16(
            &mut px,
            building,
            damaged,
            owner != 0,
            border_col,
            wall_mask,
            x,
            y,
            anim_tick,
        );
    }

    // 4. Crisp 2px territory border outline along borders
    if border_mask != 0 {
        let edge_col = if border_mask != 0 { border_col } else { [255, 255, 255] };
        if (border_mask & 1) != 0 {
            for sy in 0..16 {
                px[sy * 16] = blend_rgb(px[sy * 16], edge_col, 0.85);
                px[sy * 16 + 1] = blend_rgb(px[sy * 16 + 1], edge_col, 0.50);
            }
        }
        if (border_mask & 2) != 0 {
            for sy in 0..16 {
                px[sy * 16 + 15] = blend_rgb(px[sy * 16 + 15], edge_col, 0.85);
                px[sy * 16 + 14] = blend_rgb(px[sy * 16 + 14], edge_col, 0.50);
            }
        }
        if (border_mask & 4) != 0 {
            for sx in 0..16 {
                px[sx] = blend_rgb(px[sx], edge_col, 0.85);
                px[16 + sx] = blend_rgb(px[16 + sx], edge_col, 0.50);
            }
        }
        if (border_mask & 8) != 0 {
            for sx in 0..16 {
                px[15 * 16 + sx] = blend_rgb(px[15 * 16 + sx], edge_col, 0.85);
                px[14 * 16 + sx] = blend_rgb(px[14 * 16 + sx], edge_col, 0.50);
            }
        }
    }

    // 5. Flickering 16x16 fire tongues overlay
    if fire > 0 {
        for sy in 0..16 {
            for sx in 0..16 {
                let wave = ((sx + anim_tick * 2 + x) % 5) as i32;
                let height_thresh = 4 + (sx as i32 * 3 + y as i32 + wave) % 7;
                if sy as i32 >= 16 - height_thresh {
                    let core = sy >= 11 && sx >= 4 && sx <= 11;
                    let col = if core && (sx + sy + anim_tick) % 2 == 0 {
                        [255, 244, 118]
                    } else if (sx + sy + anim_tick) % 3 == 0 {
                        [255, 134, 28]
                    } else {
                        [232, 54, 20]
                    };
                    px[sy * 16 + sx] = blend_rgb(px[sy * 16 + sx], col, 0.85);
                }
            }
        }
    }

    // Blit 16x16 block into chunk RGBA buffer
    for sy in 0..16 {
        let row_off = ((py0 + sy) * buf_w + px0) * 4;
        for sx in 0..16 {
            let c = px[sy * 16 + sx];
            let off = row_off + sx * 4;
            buf[off] = c[0];
            buf[off + 1] = c[1];
            buf[off + 2] = c[2];
            buf[off + 3] = 255;
        }
    }
}

fn draw_terrain_16x16(
    px: &mut [[u8; 3]; 256],
    tile: TileKind,
    x: usize,
    y: usize,
    h: usize,
    anim_tick: usize,
    th: &WorldTheme,
) {
    let base_grain = (h & 7) as i16 - 3;
    let fill_textured = |px: &mut [[u8; 3]; 256], base: [u8; 3], amp: i16| {
        for sy in 0..16 {
            for sx in 0..16 {
                let sub = ((hash2(x * 16 + sx, y * 16 + sy) & 7) as i16 - 3) * amp + base_grain;
                px[sy * 16 + sx] = shade(base, sub);
            }
        }
    };

    match tile {
        TileKind::DeepOcean => {
            fill_textured(px, th.deep_water, 2);
            let wx = (x * 5 + anim_tick) % 14;
            let wy = (h >> 3) % 11 + 2;
            let crest = shade(th.deep_water, 26);
            set(px, wx, wy, crest);
            set(px, (wx + 1).min(15), wy, crest);
            set(px, (wx + 2).min(15), wy, shade(th.deep_water, 14));
        }
        TileKind::ShallowWater => {
            fill_textured(px, th.shallow_water, 2);
            let wx = (x * 7 + y * 3 + anim_tick * 2) % 13;
            let wy1 = 4 + ((h >> 2) % 4);
            let wy2 = 11 + ((h >> 5) % 3);
            let foam = blend_rgb(th.shallow_water, [235, 248, 255], 0.45);
            for dx in 0..3 {
                set(px, (wx + dx) % 16, wy1, foam);
                set(px, (wx + 6 + dx) % 16, wy2, shade(th.shallow_water, 22));
            }
        }
        TileKind::Sand => {
            fill_textured(px, th.sand, 3);
            // Warm pebble & shell speckles
            for i in 0..4usize {
                let sx = (h.wrapping_shr((i * 4) as u32) + i * 3) % 14 + 1;
                let sy = (h.wrapping_shr((i * 4 + 2) as u32) + i * 5) % 14 + 1;
                set(px, sx, sy, shade(th.sand, -18));
                if i == 0 && (h & 31) == 0 {
                    set(px, sx + 1, sy, [248, 240, 224]); // seashell
                }
            }
        }
        TileKind::Plains => {
            // Coastal grass, turning golden in broad dry summer patches (Northern California)
            let grass = blend_rgb(
                th.plains,
                worldbox_core::norcal::GOLDEN_GRASS,
                worldbox_core::norcal::meadow_gold(x, y),
            );
            fill_textured(px, grass, 2);
            // Crisp grass tufts
            for i in 0..4usize {
                let sx = (h.wrapping_shr((i * 3) as u32) + i * 4) % 13 + 1;
                let sy = (h.wrapping_shr((i * 5 + 1) as u32) + i * 3) % 13 + 2;
                set(px, sx, sy, shade(grass, 18));
                set(px, sx, sy - 1, shade(grass, 10));
                set(px, sx + 1, sy, shade(grass, -14));
            }
            // Occasional tiny wildflower
            if h % 7 == 0 {
                let fx = (h >> 4) % 12 + 2;
                let fy = (h >> 8) % 12 + 2;
                let flower = match h % 3 {
                    0 => [252, 228, 92],
                    1 => [248, 248, 255],
                    _ => [246, 134, 174],
                };
                set(px, fx, fy, flower);
                set(px, fx + 1, fy, flower);
                set(px, fx, fy + 1, shade(grass, -18));
            }
        }
        TileKind::Forest => {
            // Redwood forest floor: rust-brown needle litter (duff) with sword ferns and sorrel
            // (the towering redwoods themselves are Y-sorted sprites)
            let duff = blend_rgb(blend_rgb(th.plains, th.forest, 0.5), [112, 78, 52], 0.42);
            fill_textured(px, duff, 3);
            let needles = shade(duff, -16);
            for i in 0..5usize {
                let nx = (h.wrapping_shr((i * 3) as u32) + i * 5) % 14 + 1;
                let ny = (h.wrapping_shr((i * 4 + 1) as u32) + i * 7) % 14 + 1;
                set(px, nx, ny, needles);
                set(px, nx + 1, ny, shade(duff, 12));
            }
            let fern_dark = [50, 98, 48];
            let fern = [74, 130, 60];
            let fern_hi = [104, 158, 76];
            // One or two sword-fern clumps: fronds fanning out from a base
            for k in 0..(1 + (h >> 6) % 2) {
                let bx = ((h >> (k * 5 + 2)) % 9) + 3;
                let by = ((h >> (k * 5 + 7)) % 7) + 7;
                for (dx, dy, c) in [
                    (0isize, 0isize, fern_dark),
                    (-1, -1, fern),
                    (-2, -2, fern),
                    (-3, -2, fern_hi),
                    (1, -1, fern),
                    (2, -2, fern),
                    (3, -2, fern_hi),
                    (0, -1, fern),
                    (0, -2, fern),
                    (0, -3, fern_hi),
                    (-1, 0, fern_dark),
                    (1, 0, fern_dark),
                ] {
                    let sx = bx as isize + dx;
                    let sy = by as isize + dy;
                    if (0..16).contains(&sx) && (0..16).contains(&sy) {
                        set(px, sx as usize, sy as usize, c);
                    }
                }
            }
            // Redwood sorrel: little clover-green dots
            if h % 3 == 0 {
                let fx = (h.wrapping_add(5) % 12) as usize + 2;
                let fy = (h.wrapping_add(9) % 12) as usize + 2;
                set(px, fx, fy, fern_hi);
                set(px, fx + 1, fy, fern);
            }
        }
        TileKind::Road => {
            // Asphalt: dark grey with fine aggregate and the odd patched seam
            fill_textured(px, [74, 74, 78], 2);
            if h % 4 == 0 {
                let sx = (h >> 4) % 10 + 2;
                let sy = (h >> 8) % 12 + 2;
                rect(px, sx, sy, 3, 1, [62, 62, 66]);
            }
        }
        TileKind::Sidewalk => {
            // Concrete, poured in slabs a tile across, with the odd crack and stain
            fill_textured(px, CONCRETE, 1);
            if h % 3 == 0 {
                for p in px.iter_mut() {
                    *p = shade(*p, -5);
                }
            }
            for s in 0..16 {
                set(px, s, 0, shade(CONCRETE, 12));
                set(px, 0, s, shade(CONCRETE, 10));
                set(px, s, 15, shade(CONCRETE, -34));
                set(px, 15, s, shade(CONCRETE, -30));
            }
            if h % 9 == 0 {
                let (mut cx, mut cy) = ((h >> 4) % 8 + 3, 1);
                while cy < 14 {
                    set(px, cx, cy, shade(CONCRETE, -26));
                    cy += 1;
                    cx = (cx + (hash2(x + cy, y) & 1)).min(14);
                }
            }
        }
        TileKind::Path => {
            // Packed-dirt footpath: warm tan earth with darker grit and pale pebbles
            fill_textured(px, PATH_DIRT, 2);
            for i in 0..6usize {
                let sx = (h.wrapping_shr((i * 4) as u32) + i * 5) % 14 + 1;
                let sy = (h.wrapping_shr((i * 3 + 2) as u32) + i * 7) % 14 + 1;
                let c = match i % 3 {
                    0 => shade(PATH_DIRT, -26),
                    1 => shade(PATH_DIRT, 24),
                    _ => shade(PATH_DIRT, -14),
                };
                set(px, sx, sy, c);
                if i == 1 {
                    set(px, sx + 1, sy, shade(PATH_DIRT, 14));
                    set(px, sx, sy + 1, shade(PATH_DIRT, -20));
                }
            }
        }
        TileKind::Hills => {
            fill_textured(px, th.hills, 3);
            let hi = shade(th.hills, 22);
            let lo = shade(th.hills, -24);
            // Layered rocky ridge + crevices
            rect(px, 2, 5, 5, 2, hi);
            rect(px, 2, 7, 6, 1, lo);
            rect(px, 8, 9, 6, 2, hi);
            rect(px, 8, 11, 6, 1, lo);
            rect(px, 4, 12, 4, 1, hi);
        }
        TileKind::Mountain => {
            fill_textured(px, th.mountain, 3);
            let dark_face = shade(th.mountain, -26);
            let lit_face = shade(th.mountain, 14);
            let cap = th.accent;
            // Tall dramatic mountain silhouette
            for sy in 1..15 {
                let half_w = (sy / 2 + 1).min(7);
                let cx = 8usize;
                for sx in (cx.saturating_sub(half_w))..=(cx + half_w).min(15) {
                    let col = if sy <= 4 {
                        cap
                    } else if sy == 5 && (sx + sy) % 2 == 0 {
                        blend_rgb(lit_face, cap, 0.5)
                    } else if sx <= cx {
                        lit_face
                    } else {
                        dark_face
                    };
                    set(px, sx, sy, col);
                }
            }
            // Secondary right ridge
            for sy in 7..15 {
                let w = ((sy - 6) / 2).min(4);
                for sx in 11..=(11 + w).min(15) {
                    set(px, sx, sy, if sx <= 12 { lit_face } else { dark_face });
                }
            }
            set(px, 12, 7, cap);
            set(px, 13, 8, cap);
        }
        TileKind::Lava => {
            fill_textured(px, [242, 76, 16], 4);
            let pulse = ((x + y + anim_tick) % 3) as usize;
            let bright = [255, 214, 58];
            let crust = [96, 22, 12];
            for sy in 0..16 {
                for sx in 0..16 {
                    let v = (sx * 3 + sy * 5 + anim_tick + h) % 11;
                    if v <= pulse + 1 {
                        set(px, sx, sy, bright);
                    } else if v >= 9 {
                        set(px, sx, sy, crust);
                    }
                }
            }
        }
        TileKind::Scorched => {
            fill_textured(px, [54, 48, 44], 3);
            for i in 0..4usize {
                let sx = (h.wrapping_shr((i * 3) as u32) + i * 4) % 13 + 1;
                let sy = (h.wrapping_shr((i * 4 + 1) as u32) + i * 3) % 13 + 1;
                set(px, sx, sy, [30, 26, 24]);
                set(px, sx + 1, sy + 1, [74, 58, 48]);
            }
        }
        TileKind::Farmland => {
            fill_textured(px, [132, 92, 50], 2);
            // Dark soil furrows + lush wheat stalks
            for row in [2usize, 6, 10, 14] {
                rect(px, 1, row, 14, 1, [94, 62, 32]);
                for sx in (2..15).step_by(2) {
                    let tip = if (sx + x) % 4 == 0 {
                        [244, 214, 86]
                    } else {
                        [164, 198, 74]
                    };
                    set(px, sx, row - 1, tip);
                    if row >= 2 {
                        set(px, sx, row - 2, [224, 188, 68]);
                    }
                }
            }
        }
        // 10 Minecraft-inspired elements in crisp 16x16 pixel art
        TileKind::CoalOre => {
            draw_ore_block(px, th.hills, [24, 24, 28], [48, 48, 56], h, false, anim_tick);
        }
        TileKind::IronOre => {
            draw_ore_block(px, th.hills, [224, 174, 128], [248, 216, 178], h, false, anim_tick);
        }
        TileKind::DiamondOre => {
            draw_ore_block(px, [104, 112, 124], [52, 224, 246], [174, 252, 255], h, true, anim_tick);
        }
        TileKind::RedstoneOre => {
            draw_ore_block(px, [110, 102, 106], [218, 28, 38], [255, 116, 116], h, true, anim_tick);
        }
        TileKind::Obsidian => {
            fill_textured(px, [28, 18, 46], 2);
            rect(px, 2, 2, 4, 2, [68, 42, 108]);
            rect(px, 9, 6, 4, 3, [54, 32, 88]);
            rect(px, 3, 10, 5, 2, [14, 8, 26]);
            set(px, 4, 2, [122, 82, 186]);
            set(px, 10, 7, [102, 66, 162]);
        }
        TileKind::TNT => {
            fill_textured(px, [208, 46, 36], 2);
            // Top & bottom red wood slats + vertical plank seams
            for sx in [3usize, 7, 11, 15] {
                rect(px, sx, 0, 1, 16, [156, 30, 24]);
            }
            // Iconic white TNT band across center
            rect(px, 0, 5, 16, 6, [242, 238, 228]);
            // Pixel letters "TNT"
            // T
            rect(px, 2, 6, 3, 1, [26, 26, 30]);
            rect(px, 3, 7, 1, 3, [26, 26, 30]);
            // N
            rect(px, 6, 6, 1, 4, [26, 26, 30]);
            set(px, 7, 7, [26, 26, 30]);
            set(px, 8, 8, [26, 26, 30]);
            rect(px, 9, 6, 1, 4, [26, 26, 30]);
            // T
            rect(px, 11, 6, 3, 1, [26, 26, 30]);
            rect(px, 12, 7, 1, 3, [26, 26, 30]);
            // Sparking fuse on top
            set(px, 8, 2, [190, 180, 160]);
            set(px, 8, 1, if anim_tick % 2 == 0 { [255, 236, 94] } else { [255, 124, 36] });
        }
        TileKind::Ice => {
            fill_textured(px, [156, 218, 248], 2);
            // Diagonal crystalline specular streaks
            for k in 0..8 {
                set(px, 2 + k, 10 - k, [232, 248, 255]);
                set(px, 3 + k, 10 - k, [202, 238, 255]);
            }
            if (x + y + anim_tick) % 5 == 0 {
                set(px, 11, 4, [255, 255, 255]);
                set(px, 12, 4, [255, 255, 255]);
            }
        }
        TileKind::Clay => {
            fill_textured(px, [152, 162, 178], 2);
            rect(px, 2, 3, 5, 3, [168, 178, 194]);
            rect(px, 9, 9, 5, 3, [136, 146, 162]);
            rect(px, 3, 11, 4, 2, [164, 174, 190]);
        }
        TileKind::Netherrack => {
            fill_textured(px, [122, 44, 46], 3);
            rect(px, 2, 3, 4, 2, [84, 24, 28]);
            rect(px, 9, 5, 5, 2, [148, 56, 54]);
            rect(px, 4, 10, 6, 2, [76, 22, 24]);
            set(px, 11, 12, [168, 68, 58]);
        }
        TileKind::Glowstone => {
            let pulse = ((x + y + anim_tick) % 3) as i16 * 12;
            fill_textured(px, shade([214, 152, 58], pulse / 2), 3);
            // Golden crystalline clusters
            for &(cx, cy) in &[(3usize, 3usize), (10, 4), (5, 10), (11, 11)] {
                rect(px, cx, cy, 3, 3, shade([252, 212, 92], pulse));
                set(px, cx + 1, cy + 1, [255, 250, 194]);
            }
        }
        // The crater in Dry Gulch: the game paints the crater picture over these (nephilim.rs);
        // this is the plain ground under it.
        TileKind::CraterRim => fill_textured(px, [150, 128, 98], 3),
        TileKind::CraterFloor => {
            fill_textured(px, [96, 80, 66], 3);
            if h % 3 == 0 {
                rect(px, (h >> 4) % 10, (h >> 8) % 12, 4, 1, [58, 46, 40]);
            }
        }
        TileKind::Abyss => fill_textured(px, [12, 8, 12], 1),
        TileKind::Snow => {
            fill_textured(px, [232, 241, 250], 2);
            if h % 4 == 0 {
                rect(px, (h >> 4) % 11, (h >> 8) % 14, 4, 1, [208, 222, 240]);
            }
        }
        _ => {}
    }
}

/// Paints lane markings onto an asphalt road tile (see `render::road_mask_at` for the bits):
/// double yellow centre line between two lanes, white edge line, gravel shoulder at the verge,
/// and rounded outer corners blended into matching meadow grass so bends and cul-de-sacs look organic.
fn draw_road_markings(px: &mut [[u8; 3]; 256], mask: u8, x: usize, y: usize, th: &WorldTheme) {
    let gravel = [132, 124, 106];
    let white = [226, 226, 216];
    let yellow = [236, 190, 62];
    let grass = blend_rgb(
        th.plains,
        worldbox_core::norcal::GOLDEN_GRASS,
        worldbox_core::norcal::meadow_gold(x, y),
    );

    let top_edge = mask & 16 != 0;
    let bot_edge = mask & 32 != 0;
    let left_edge = mask & 64 != 0;
    let right_edge = mask & 128 != 0;

    // Subtle worn asphalt wheel tracks along two-lane stretches
    if (mask & 1 != 0) || (mask & 2 != 0) {
        for s in 0..16 {
            for &ry in &[5usize, 6, 10, 11] {
                let c = px[ry * 16 + s];
                set(px, s, ry, shade(c, -5));
            }
        }
    } else if (mask & 4 != 0) || (mask & 8 != 0) {
        for s in 0..16 {
            for &rx in &[5usize, 6, 10, 11] {
                let c = px[s * 16 + rx];
                set(px, rx, s, shade(c, -5));
            }
        }
    }

    // Shoulders + crisp white edge lines
    if top_edge {
        for s in 0..16 {
            let g = shade(gravel, ((hash2(x * 16 + s, y) & 3) as i16) * 5 - 8);
            set(px, s, 0, blend_rgb(g, grass, 0.35));
            set(px, s, 1, g);
            set(px, s, 2, white);
        }
    }
    if bot_edge {
        for s in 0..16 {
            let g = shade(gravel, ((hash2(x * 16 + s, y + 1) & 3) as i16) * 5 - 8);
            set(px, s, 15, blend_rgb(g, grass, 0.35));
            set(px, s, 14, g);
            set(px, s, 13, white);
        }
    }
    if left_edge {
        for s in 0..16 {
            let g = shade(gravel, ((hash2(x, y * 16 + s) & 3) as i16) * 5 - 8);
            set(px, 0, s, blend_rgb(g, grass, 0.35));
            set(px, 1, s, g);
            set(px, 2, s, white);
        }
    }
    if right_edge {
        for s in 0..16 {
            let g = shade(gravel, ((hash2(x + 1, y * 16 + s) & 3) as i16) * 5 - 8);
            set(px, 15, s, blend_rgb(g, grass, 0.35));
            set(px, 14, s, g);
            set(px, 13, s, white);
        }
    }

    // Double yellow centre line: one stripe on each lane's tile, 2px of asphalt between them
    if mask & 1 != 0 {
        for s in 0..16 {
            set(px, s, 14, yellow);
        }
    }
    if mask & 2 != 0 {
        for s in 0..16 {
            set(px, s, 1, yellow);
        }
    }
    if mask & 4 != 0 {
        for s in 0..16 {
            set(px, 14, s, yellow);
        }
    }
    if mask & 8 != 0 {
        for s in 0..16 {
            set(px, 1, s, yellow);
        }
    }

    // Round every outer corner (2 perpendicular non-road edges) into feathered gravel & grass
    // so bends, perimeter curves, and road ends never look like jagged 90-degree blocks!
    let round_corner = |px: &mut [[u8; 3]; 256], cx: usize, cy: usize, sx_flip: bool, sy_flip: bool| {
        for dy in 0..6usize {
            for dx in 0..6usize {
                let d2 = (5 - dx) * (5 - dx) + (5 - dy) * (5 - dy);
                let tx = if sx_flip { cx - dx } else { cx + dx };
                let ty = if sy_flip { cy - dy } else { cy + dy };
                if d2 > 22 {
                    let n = ((hash2(x * 16 + tx, y * 16 + ty) & 3) as i16 - 1) * 4;
                    set(px, tx, ty, shade(grass, n));
                } else if d2 > 14 {
                    let g = shade(gravel, ((hash2(x * 16 + tx, y * 16 + ty) & 3) as i16) * 5 - 8);
                    set(px, tx, ty, g);
                } else if d2 > 9 {
                    set(px, tx, ty, white);
                }
            }
        }
    };
    if top_edge && left_edge {
        round_corner(px, 0, 0, false, false);
    }
    if top_edge && right_edge {
        round_corner(px, 15, 0, true, false);
    }
    if bot_edge && left_edge {
        round_corner(px, 0, 15, false, true);
    }
    if bot_edge && right_edge {
        round_corner(px, 15, 15, true, true);
    }
}

const PATH_DIRT: [u8; 3] = [184, 160, 118];
const CONCRETE: [u8; 3] = [193, 188, 177];

/// The stripes of a zebra crossing, along the way the traffic goes (see `render::crossing_mask_at`).
fn draw_crossing(px: &mut [[u8; 3]; 256], mask: u8, x: usize, y: usize) {
    let across = mask == 1;
    for s in 0..16usize {
        for d in 1..15usize {
            if s % 5 > 2 || s == 15 {
                continue;
            }
            let (sx, sy) = if across { (d, s) } else { (s, d) };
            if hash2(x * 16 + sx, y * 16 + sy) % 13 != 0 {
                set(px, sx, sy, shade([222, 221, 212], (hash2(sx + x, sy + y) & 3) as i16 * 3 - 6));
            }
        }
    }
}

/// The edges of a sidewalk (see `render::kerb_mask_at` for the bits): a kerbstone and the gutter
/// below it along the street, and grass creeping up to it everywhere else.
fn draw_kerb(px: &mut [[u8; 3]; 256], mask: u8) {
    let at = |side: usize, s: usize, d: usize| match side {
        0 => (s, d),
        1 => (s, 15 - d),
        2 => (d, s),
        _ => (15 - d, s),
    };
    for side in 0..4 {
        for s in 0..16 {
            if mask & (1 << side) != 0 {
                let joint = s % 8 == 7;
                for (d, c) in [(0, [98, 96, 92]), (1, [226, 222, 211]), (2, [214, 209, 197]), (3, [160, 154, 143])] {
                    let (sx, sy) = at(side, s, d);
                    set(px, sx, sy, if joint && d > 0 { shade(c, -24) } else { c });
                }
            } else if mask & (16 << side) != 0 {
                let (sx, sy) = at(side, s, 0);
                set(px, sx, sy, [112, 118, 84]);
            }
        }
    }
}

/// Paints the flat town decor into its grass (the standing decor is drawn as sprites):
/// flower beds and picket fences use `mask` (see `render::same_kind_mask_at`: bit 0 = joins the
/// tile above, 1 = below, 2 = left, 3 = right) to edge the bed and run the fence on.
fn draw_flat_decor(
    px: &mut [[u8; 3]; 256],
    tile: TileKind,
    mask: u8,
    x: usize,
    y: usize,
    th: &WorldTheme,
) {
    let grass = blend_rgb(
        th.plains,
        worldbox_core::norcal::GOLDEN_GRASS,
        worldbox_core::norcal::meadow_gold(x, y),
    );
    match tile {
        TileKind::FlowerBed => {
            // Dark loam planted in rows of tulips, each row one colour, edged in stone
            let loam = [98, 68, 46];
            for sy in 0..16 {
                for sx in 0..16 {
                    let k = hash2(x * 16 + sx, y * 16 + sy);
                    px[sy * 16 + sx] = shade(loam, (k & 7) as i16 - 3);
                }
            }
            const BLOOMS: [([u8; 3], [u8; 3]); 5] = [
                ([214, 52, 60], [246, 110, 110]),
                ([244, 192, 52], [255, 230, 120]),
                ([236, 112, 164], [252, 172, 206]),
                ([142, 88, 204], [188, 150, 240]),
                ([246, 244, 232], [255, 255, 255]),
            ];
            let leaf = [62, 128, 56];
            let leaf_dark = [40, 94, 42];
            for (k, &(cx, cy)) in [(1usize, 1usize), (9, 2), (4, 9), (11, 8)].iter().enumerate() {
                let row = y * 2 + k / 2;
                let (bloom, hi) = BLOOMS[(row * 3 + x / 7) % BLOOMS.len()];
                rect(px, cx, cy + 2, 5, 1, leaf);
                rect(px, cx, cy + 3, 5, 1, leaf_dark);
                set(px, cx + 2, cy + 1, leaf);
                for bx in [cx, cx + 3] {
                    set(px, bx, cy, hi);
                    set(px, bx + 1, cy, bloom);
                    set(px, bx, cy + 1, bloom);
                    set(px, bx + 1, cy + 1, shade(bloom, -34));
                }
            }
            let stone = [168, 160, 146];
            let stone_dark = [118, 110, 98];
            let edges: [(u8, fn(usize) -> (usize, usize), fn(usize) -> (usize, usize)); 4] = [
                (1, |s| (s, 0), |s| (s, 1)),
                (2, |s| (s, 15), |s| (s, 14)),
                (4, |s| (0, s), |s| (1, s)),
                (8, |s| (15, s), |s| (14, s)),
            ];
            for (bit, outer, inner) in edges {
                if mask & bit != 0 {
                    continue;
                }
                for s in 0..16 {
                    let (ox, oy) = outer(s);
                    let (ix, iy) = inner(s);
                    let joint = (s + x + y) % 4 == 0;
                    set(px, ox, oy, if joint { stone_dark } else { stone });
                    set(px, ix, iy, stone_dark);
                }
            }
        }
        TileKind::Hedge => {
            // Clipped box: a lit top, a face in shade towards us, and its shadow on the grass
            let (n, s, w, e) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0);
            let (x0, x1) = (if w { 0 } else { 2 }, if e { 15 } else { 13 });
            let (y0, y1) = (if n { 0 } else { 1 }, if s { 15 } else { 13 });
            let (outline, face, top, lit) = ([26, 54, 30], [42, 88, 42], [64, 122, 54], [92, 154, 70]);
            for sy in y0..=y1 {
                for sx in x0..=x1 {
                    let k = hash2(x * 16 + sx, y * 16 + sy);
                    let front = !s && sy + 5 > y1;
                    let base = if front { face } else { top };
                    let c = match k % 7 {
                        0 | 1 => shade(base, -12),
                        2 if !front => lit,
                        3 => shade(base, 8),
                        _ => base,
                    };
                    set(px, sx, sy, c);
                }
            }
            for sx in x0..=x1 {
                if !n {
                    set(px, sx, y0, outline);
                    set(px, sx, y0 + 1, lit);
                }
                if !s {
                    set(px, sx, y1, outline);
                    set(px, sx, y1 + 1, shade(grass, -38));
                }
            }
            for sy in y0..=y1 {
                if !w {
                    set(px, x0, sy, outline);
                }
                if !e {
                    set(px, x1, sy, outline);
                    set(px, x1 + 1, sy, shade(grass, -30));
                }
            }
        }
        TileKind::Wildflowers => {
            // California poppies, lupine spikes and the odd buttercup in the grass
            let poppy = [242, 128, 34];
            let poppy_hi = [255, 188, 76];
            let lupine = [124, 94, 204];
            let lupine_hi = [176, 150, 236];
            let butter = [246, 220, 84];
            let stem = shade(grass, -26);
            for i in 0..11usize {
                let k = hash2(x * 31 + i * 17, y * 29 + i * 13);
                let sx = 1 + k % 13;
                let sy = 2 + (k >> 5) % 12;
                match (k >> 11) % 5 {
                    0 | 1 => {
                        set(px, sx, sy, poppy);
                        set(px, sx + 1, sy, poppy_hi);
                        set(px, sx, sy + 1, poppy);
                        set(px, sx + 1, sy + 1, stem);
                    }
                    2 | 3 => {
                        set(px, sx, sy.saturating_sub(2), lupine_hi);
                        set(px, sx, sy.saturating_sub(1), lupine);
                        set(px, sx, sy, lupine);
                        set(px, sx, sy + 1, stem);
                    }
                    _ => {
                        set(px, sx, sy, butter);
                        set(px, sx, sy + 1, stem);
                    }
                }
            }
        }
        TileKind::PicketFence => {
            let white = [244, 242, 232];
            let shade_w = [198, 194, 182];
            let dark = [72, 66, 58];
            let shadow = shade(grass, -34);
            let (n, s, w, e) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0);
            let across = w || e || !(n || s);
            if across {
                let x0 = if w { 0 } else { 5 };
                let x1 = if e { 15 } else { 10 };
                for sx in x0..=x1 {
                    set(px, sx, 15, shadow);
                    set(px, sx, 7, shade_w);
                    set(px, sx, 11, shade_w);
                }
                for &p in &[1usize, 5, 9, 13] {
                    if p + 1 < x0 || p > x1 {
                        continue;
                    }
                    set(px, p, 3, dark);
                    set(px, p, 4, white);
                    set(px, p + 1, 4, dark);
                    for sy in 5..15 {
                        set(px, p, sy, white);
                        set(px, p + 1, sy, shade_w);
                    }
                }
            }
            if n || s {
                let y0 = if n { 0 } else { 5 };
                let y1 = if s { 15 } else { 12 };
                for sy in y0..=y1 {
                    set(px, 6, sy, dark);
                    set(px, 7, sy, white);
                    set(px, 8, sy, shade_w);
                    set(px, 9, sy, dark);
                    set(px, 10, sy, shadow);
                }
                for &p in &[2usize, 6, 10, 14] {
                    if p < y0 + 1 || p + 1 > y1 {
                        continue;
                    }
                    for sx in 6..=9 {
                        set(px, sx, p - 1, dark);
                        set(px, sx, p, white);
                        set(px, sx, p + 1, shade_w);
                    }
                    set(px, 5, p, dark);
                    set(px, 5, p + 1, dark);
                    set(px, 10, p, dark);
                    set(px, 10, p + 1, dark);
                    set(px, 11, p + 1, shadow);
                }
            }
        }
        _ => {}
    }
}

/// Finishes the edges of a dirt path where it meets other ground (see
/// `render::path_edge_mask_at` for the bits): the grass creeps in through a ragged fringe of
/// tufts, with a darker band where it meets the dirt.
fn draw_path_edges(px: &mut [[u8; 3]; 256], mask: u8, x: usize, y: usize, th: &WorldTheme) {
    if mask == 0 {
        return;
    }
    let edges: [(u8, fn(usize, usize) -> (usize, usize)); 4] = [
        (1, |s, d| (s, d)),
        (2, |s, d| (s, 15 - d)),
        (4, |s, d| (d, s)),
        (8, |s, d| (15 - d, s)),
    ];
    let grass = blend_rgb(
        th.plains,
        worldbox_core::norcal::GOLDEN_GRASS,
        worldbox_core::norcal::meadow_gold(x, y),
    );
    for (bit, at) in edges {
        if mask & bit == 0 {
            continue;
        }
        for s in 0..16 {
            let k = hash2(x * 16 + s * 3 + bit as usize, y * 16 + s * 7);
            let depth = 1 + k % 3;
            for d in 0..depth {
                let (gx, gy) = at(s, d);
                let tone = if d + 1 == depth && k & 8 != 0 {
                    14
                } else {
                    ((k >> 4) & 3) as i16 * 4 - 6
                };
                set(px, gx, gy, shade(grass, tone));
            }
            let (ex, ey) = at(s, depth);
            set(px, ex, ey, shade(PATH_DIRT, -22));
        }
    }
    for (bit, cx, cy) in [(16u8, 0usize, 0usize), (32, 15, 0), (64, 0, 15), (128, 15, 15)] {
        if mask & bit != 0 {
            set(px, cx, cy, grass);
        }
    }
}

fn draw_ore_block(
    px: &mut [[u8; 3]; 256],
    stone_base: [u8; 3],
    ore_main: [u8; 3],
    ore_hi: [u8; 3],
    h: usize,
    sparkle: bool,
    anim_tick: usize,
) {
    for sy in 0..16 {
        for sx in 0..16 {
            let n = ((hash2(sx + h, sy + h) & 7) as i16 - 3) * 3;
            px[sy * 16 + sx] = shade(stone_base, n);
        }
    }
    // Stone border bevel
    for i in 0..16 {
        px[i] = shade(px[i], 10);
        px[15 * 16 + i] = shade(px[15 * 16 + i], -16);
    }
    let clusters = [
        (3usize, 3usize, 3usize, 2usize),
        (10, 2, 3, 3),
        (2, 10, 4, 3),
        (9, 9, 3, 3),
    ];
    for (idx, &(cx, cy, w, hh)) in clusters.iter().enumerate() {
        rect(px, cx, cy, w, hh, ore_main);
        let gleam = if sparkle && ((idx + anim_tick) % 3 == 0) {
            [255, 255, 255]
        } else {
            ore_hi
        };
        set(px, cx, cy, gleam);
        if w > 2 {
            set(px, cx + 1, cy, gleam);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_building_16x16(
    px: &mut [[u8; 3]; 256],
    building: BuildingKind,
    damaged: bool,
    has_owner: bool,
    k_col: [u8; 3],
    wall_mask: u8,
    _x: usize,
    _y: usize,
    _anim_tick: usize,
) {
    let stone = [166, 170, 178];
    let stone_dark = [112, 116, 124];
    let stone_hi = [212, 216, 224];
    let outline = [32, 32, 38];

    match building {
        BuildingKind::None => {}
        BuildingKind::Wall => {
            // Auto-tiling 16x16 stone battlement wall connecting seamlessly across neighbors!
            let conn_l = (wall_mask & 1) != 0;
            let conn_r = (wall_mask & 2) != 0;
            let conn_u = (wall_mask & 4) != 0;
            let conn_d = (wall_mask & 8) != 0;

            let x0 = if conn_l { 0 } else { 3 };
            let x1 = if conn_r { 16 } else { 13 };
            let y0 = if conn_u { 0 } else { 3 };
            let y1 = if conn_d { 16 } else { 13 };

            // Drop shadow under wall
            rect(px, x0, y1.min(15), x1 - x0, 1, [28, 30, 34]);
            // Outer dark outline + masonry stone core
            rect(px, x0, y0, x1 - x0, y1 - y0, stone);
            for sx in x0..x1 {
                set(px, sx, y0, stone_hi);
                set(px, sx, y1 - 1, outline);
            }
            if !conn_l {
                for sy in y0..y1 {
                    set(px, x0, sy, outline);
                }
            }
            if !conn_r {
                for sy in y0..y1 {
                    set(px, x1 - 1, sy, outline);
                }
            }

            // Crenellated merlons along top parapet
            for sx in (x0..x1).step_by(3) {
                rect(px, sx, y0, 2.min(x1 - sx), 2, stone_hi);
                if sx + 2 < x1 {
                    set(px, sx + 2, y0, stone_dark);
                }
            }

            // Mortar brick seams + kingdom banner stripe
            for sy in (y0 + 3)..y1.saturating_sub(1) {
                for sx in x0..x1 {
                    if sy == y0 + 5 && has_owner {
                        set(px, sx, sy, blend_rgb(stone, k_col, 0.60));
                    } else if (sy - y0) % 3 == 0 || ((sx + (sy / 3) * 2) % 4 == 0) {
                        set(px, sx, sy, stone_dark);
                    }
                }
            }

            if damaged {
                // Visible siege cracks
                for k in 0..7 {
                    set(px, (4 + k).min(15), (4 + k).min(15), [44, 38, 34]);
                    set(px, (11usize.saturating_sub(k)).min(15), (5 + k).min(15), [44, 38, 34]);
                }
            }
        }
        BuildingKind::OreDeposit => {
            // Rocky metallic boulder jutting from terrain with gleaming ore seams
            rect(px, 3, 5, 10, 9, stone_dark);
            rect(px, 4, 4, 8, 9, stone);
            rect(px, 5, 3, 6, 2, stone_hi);
            rect(px, 5, 6, 2, 2, [248, 206, 72]);
            rect(px, 9, 8, 2, 2, [248, 206, 72]);
            rect(px, 6, 11, 3, 1, [224, 162, 64]);
        }
        _ => {
            // Crisp Undertale cobblestone doorstep & ground foundation pad under 10x GPU buildings.
            rect(px, 2, 3, 12, 11, [118, 108, 134]);
            rect(px, 3, 4, 10, 9, [154, 144, 172]);
            for sy in (5..13).step_by(3) {
                rect(px, 3, sy, 10, 1, [96, 88, 112]);
            }
            rect(px, 5, 12, 6, 3, [198, 166, 128]);
            if damaged {
                rect(px, 4, 5, 8, 2, [44, 34, 38]);
            }
        }
    }
}
