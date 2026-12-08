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
    fire: u8,
    x: usize,
    y: usize,
    anim_tick: usize,
    th: &WorldTheme,
) {
    let mut px = [[0u8; 3]; 256];
    let h = hash2(x, y);

    // 1. Base 16x16 terrain fill + micro-texture
    draw_terrain_16x16(&mut px, tile, x, y, h, anim_tick, th);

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
            fill_textured(px, th.plains, 2);
            // Crisp grass tufts
            for i in 0..4usize {
                let sx = (h.wrapping_shr((i * 3) as u32) + i * 4) % 13 + 1;
                let sy = (h.wrapping_shr((i * 5 + 1) as u32) + i * 3) % 13 + 2;
                set(px, sx, sy, shade(th.plains, 18));
                set(px, sx, sy - 1, shade(th.plains, 10));
                set(px, sx + 1, sy, shade(th.plains, -14));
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
                set(px, fx, fy + 1, shade(th.plains, -18));
            }
        }
        TileKind::Forest => {
            fill_textured(px, th.plains, 2);
            let crown = blend_rgb(th.forest, th.accent, 0.24);
            let mid = th.forest;
            let deep = shade(th.forest, -24);
            let trunk = [
                (th.hills[0] as u16 * 2 / 3) as u8,
                (th.hills[1] as u16 / 2) as u8,
                (th.hills[2] as u16 / 3) as u8,
            ];
            let trunk_dark = shade(trunk, -18);

            // Back-left tree
            rect(px, 2, 1, 5, 4, mid);
            rect(px, 1, 2, 7, 3, mid);
            rect(px, 2, 1, 4, 2, crown);
            rect(px, 2, 5, 5, 1, deep);
            rect(px, 4, 6, 2, 3, trunk);
            set(px, 5, 7, trunk_dark);

            // Foreground-right tree
            rect(px, 8, 5, 6, 5, mid);
            rect(px, 7, 7, 8, 3, mid);
            rect(px, 9, 5, 4, 2, crown);
            rect(px, 8, 10, 6, 1, deep);
            rect(px, 10, 11, 2, 4, trunk);
            set(px, 11, 12, trunk_dark);
            rect(px, 9, 14, 4, 1, shade(th.plains, -26)); // tree ground shadow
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
    x: usize,
    y: usize,
    anim_tick: usize,
) {
    let faction_roof = if has_owner { k_col } else { [176, 86, 56] };
    let roof_dark = shade(faction_roof, -32);
    let roof_hi = shade(faction_roof, 24);
    let stone = [166, 170, 178];
    let stone_dark = [112, 116, 124];
    let stone_hi = [212, 216, 224];
    let wood = [152, 102, 54];
    let wood_dark = [102, 66, 32];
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
        BuildingKind::TownHall => {
            // Grand castle keep with stepped roof, fluttering faction banner, arched gate, lit windows
            rect(px, 2, 5, 12, 10, stone);
            rect(px, 2, 14, 12, 1, outline);
            rect(px, 2, 5, 1, 10, stone_dark);
            rect(px, 13, 5, 1, 10, stone_dark);
            // Left & right battlements
            rect(px, 1, 3, 4, 4, stone_hi);
            rect(px, 11, 3, 4, 4, stone_hi);
            rect(px, 1, 7, 4, 8, stone_dark);
            rect(px, 11, 7, 4, 8, stone_dark);
            // Central keep roof
            rect(px, 4, 3, 8, 3, faction_roof);
            rect(px, 5, 2, 6, 1, roof_hi);
            // Banner mast & animated flag
            rect(px, 7, 0, 1, 3, [238, 224, 160]);
            let flutter = anim_tick % 2;
            rect(px, 8, 0 + flutter, 3, 2, faction_roof);
            // Warm lit windows
            rect(px, 4, 8, 2, 2, [255, 226, 104]);
            rect(px, 10, 8, 2, 2, [255, 226, 104]);
            // Arched oak gate
            rect(px, 6, 10, 4, 5, wood_dark);
            rect(px, 7, 11, 2, 4, wood);
        }
        BuildingKind::House => {
            // Cozy timber-and-stone cottage with pitched roof, chimney, door, lit window
            rect(px, 3, 8, 10, 7, [226, 216, 198]);
            rect(px, 3, 14, 10, 1, outline);
            rect(px, 3, 8, 1, 7, wood_dark);
            rect(px, 12, 8, 1, 7, wood_dark);
            // Pitched roof
            rect(px, 2, 6, 12, 2, faction_roof);
            rect(px, 4, 4, 8, 2, roof_hi);
            rect(px, 6, 3, 4, 1, roof_dark);
            // Chimney
            rect(px, 10, 2, 2, 3, stone_dark);
            // Door & warm window
            rect(px, 5, 11, 2, 4, wood);
            rect(px, 9, 10, 2, 2, [255, 224, 102]);
        }
        BuildingKind::Forge => {
            // Heavy stone smithy with roaring furnace glow + iron anvil outside
            rect(px, 2, 6, 11, 9, stone_dark);
            rect(px, 3, 7, 9, 7, stone);
            rect(px, 1, 4, 13, 3, [64, 58, 62]);
            rect(px, 3, 2, 3, 3, [44, 42, 48]); // smokestack
            let smoke = anim_tick % 2;
            set(px, 4 + smoke, 0, [186, 186, 194]);
            // Glowing magma hearth
            let ember = if anim_tick % 2 == 0 { [255, 174, 42] } else { [255, 112, 24] };
            rect(px, 5, 10, 4, 4, [28, 18, 18]);
            rect(px, 6, 11, 2, 3, ember);
            // Iron anvil at bottom right
            rect(px, 11, 12, 3, 1, [206, 214, 226]);
            rect(px, 12, 13, 1, 2, [118, 124, 136]);
        }
        BuildingKind::OreDeposit => {
            // Rocky metallic boulder jutting from terrain with gleaming ore seams
            rect(px, 3, 5, 10, 9, stone_dark);
            rect(px, 4, 4, 8, 9, stone);
            rect(px, 5, 3, 6, 2, stone_hi);
            let glint = if anim_tick % 3 == 0 { [255, 248, 152] } else { [248, 206, 72] };
            rect(px, 5, 6, 2, 2, glint);
            rect(px, 9, 8, 2, 2, glint);
            rect(px, 6, 11, 3, 1, [224, 162, 64]);
        }
        BuildingKind::Watchtower => {
            rect(px, 5, 4, 6, 11, wood_dark);
            rect(px, 6, 5, 4, 9, wood);
            rect(px, 3, 2, 10, 3, stone_hi);
            rect(px, 4, 3, 8, 1, faction_roof);
            rect(px, 7, 11, 2, 4, [42, 32, 24]);
        }
        BuildingKind::Barracks => {
            rect(px, 2, 6, 12, 9, stone_dark);
            rect(px, 3, 7, 10, 7, [146, 148, 156]);
            rect(px, 1, 4, 14, 3, [176, 52, 44]); // crimson war roof
            rect(px, 3, 2, 10, 2, [208, 72, 58]);
            rect(px, 6, 10, 4, 5, [48, 34, 28]);
            // Crossed steel swords emblem
            set(px, 6, 5, [236, 242, 250]);
            set(px, 9, 5, [236, 242, 250]);
            set(px, 7, 6, [236, 242, 250]);
            set(px, 8, 6, [236, 242, 250]);
        }
        BuildingKind::ArcherTower => {
            rect(px, 5, 5, 6, 10, [176, 168, 150]);
            rect(px, 4, 3, 8, 3, wood);
            rect(px, 3, 2, 10, 2, [196, 144, 84]); // timber parapet
            rect(px, 7, 7, 2, 3, [34, 30, 28]); // arrow slit
            rect(px, 7, 12, 2, 3, wood_dark);
        }
        BuildingKind::WizardTower => {
            rect(px, 5, 6, 6, 9, [84, 54, 144]);
            rect(px, 6, 7, 4, 7, [118, 78, 192]);
            rect(px, 4, 4, 8, 2, [68, 42, 122]);
            rect(px, 6, 2, 4, 2, [54, 34, 98]);
            let orb = if (x + y + anim_tick) % 2 == 0 { [96, 240, 255] } else { [226, 96, 255] };
            rect(px, 7, 0, 2, 2, orb);
            rect(px, 7, 10, 2, 2, orb);
        }
        BuildingKind::CannonTower => {
            rect(px, 3, 7, 10, 8, [72, 74, 84]);
            rect(px, 4, 6, 8, 8, [96, 98, 108]);
            rect(px, 6, 3, 4, 4, [38, 40, 46]); // heavy cannon barrel
            rect(px, 7, 2, 2, 2, [242, 124, 48]);
            rect(px, 4, 12, 2, 2, [224, 178, 64]); // brass studs
            rect(px, 10, 12, 2, 2, [224, 178, 64]);
        }
        BuildingKind::HealingShrine => {
            rect(px, 3, 9, 10, 6, [226, 232, 240]); // white marble base
            rect(px, 5, 4, 6, 6, [240, 244, 250]);
            rect(px, 4, 3, 8, 2, [246, 212, 82]); // gold trim
            let aura = if (x + y + anim_tick) % 2 == 0 { [72, 244, 178] } else { [138, 255, 220] };
            rect(px, 7, 5, 2, 4, aura);
            rect(px, 6, 6, 4, 2, aura);
        }
        BuildingKind::RangersHideout => {
            rect(px, 3, 7, 10, 8, [106, 72, 42]);
            rect(px, 2, 3, 12, 5, [44, 144, 64]); // lush forest canopy roof
            rect(px, 4, 1, 8, 3, [68, 174, 84]);
            rect(px, 7, 9, 2, 3, [94, 244, 124]); // emerald crystal
            rect(px, 6, 12, 4, 3, wood_dark);
        }
        BuildingKind::MusketeerGarrison => {
            rect(px, 3, 6, 10, 9, [202, 198, 188]);
            rect(px, 2, 3, 12, 4, [154, 44, 44]); // crimson bastion roof
            rect(px, 4, 2, 8, 2, [236, 192, 72]); // brass crest
            rect(px, 11, 4, 4, 1, [48, 52, 60]); // long rifle barrel
            rect(px, 7, 10, 2, 5, wood_dark);
        }
        BuildingKind::HolyOrder => {
            rect(px, 3, 6, 10, 9, [232, 236, 244]);
            rect(px, 4, 3, 8, 4, [246, 206, 78]); // golden sanctuary roof
            rect(px, 7, 0, 2, 4, [255, 236, 118]); // cross spire
            rect(px, 6, 1, 4, 1, [255, 236, 118]);
            rect(px, 6, 10, 4, 5, [82, 124, 184]); // stained glass door
        }
        BuildingKind::BarbarianHall => {
            rect(px, 2, 6, 12, 9, [132, 82, 48]);
            rect(px, 1, 4, 14, 3, [96, 44, 34]);
            // Twin ivory horns
            rect(px, 1, 1, 2, 3, [246, 240, 224]);
            rect(px, 13, 1, 2, 3, [246, 240, 224]);
            rect(px, 6, 9, 4, 6, [224, 68, 52]); // war banner
        }
        BuildingKind::ArcaneWizard => {
            rect(px, 5, 6, 6, 9, [58, 34, 108]);
            rect(px, 4, 4, 8, 3, [92, 54, 168]);
            let crystal = if (x + y + anim_tick) % 2 == 0 { [238, 118, 255] } else { [255, 228, 255] };
            rect(px, 7, 0, 2, 4, crystal);
            set(px, 6, 2, crystal);
            set(px, 9, 2, crystal);
            rect(px, 7, 10, 2, 3, [156, 232, 255]);
        }
        BuildingKind::SorcererMage => {
            rect(px, 4, 6, 8, 9, [78, 62, 86]);
            rect(px, 3, 3, 10, 4, [136, 46, 112]);
            let flame = if (x + y + anim_tick) % 2 == 0 { [255, 168, 46] } else { [255, 228, 112] };
            rect(px, 7, 0, 2, 3, flame);
            rect(px, 6, 10, 4, 3, flame);
        }
        BuildingKind::BigBertha => {
            rect(px, 2, 7, 12, 8, [52, 54, 64]);
            rect(px, 3, 5, 10, 4, [72, 74, 86]);
            rect(px, 5, 1, 6, 5, [32, 34, 40]); // giant mortar barrel
            rect(px, 6, 1, 4, 2, [244, 84, 44]); // hot mortar bore
            rect(px, 3, 12, 2, 2, [232, 188, 72]);
            rect(px, 11, 12, 2, 2, [232, 188, 72]);
        }
        BuildingKind::TeslaTower => {
            rect(px, 5, 6, 6, 9, [104, 118, 138]);
            rect(px, 4, 4, 8, 3, [142, 158, 180]);
            let coil = if (x + y + anim_tick) % 2 == 0 { [124, 244, 255] } else { [255, 255, 255] };
            rect(px, 6, 0, 4, 4, coil);
            set(px, 4, 1, coil);
            set(px, 11, 1, coil);
        }
    }
}
