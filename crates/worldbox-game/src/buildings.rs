use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{BuildingKind, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

#[derive(Resource)]
pub struct BuildingSpriteBank {
    pub house_ext: Handle<Image>,
    pub house_ext_lit: Handle<Image>,
    pub house_int: Handle<Image>,
    pub hall_ext: Handle<Image>,
    pub hall_ext_lit: Handle<Image>,
    pub hall_int: Handle<Image>,
    pub forge: Handle<Image>,
    pub watchtower: Handle<Image>,
    pub barracks: Handle<Image>,
    pub archer_tower: Handle<Image>,
    pub healing_shrine: Handle<Image>,
    pub cannon_tower: Handle<Image>,
    pub wizard_tower: Handle<Image>,
    pub holy_order: Handle<Image>,
    pub barbarian_hall: Handle<Image>,
    pub rangers_hideout: Handle<Image>,
    pub musketeer: Handle<Image>,
    pub arcane_wizard: Handle<Image>,
    pub sorcerer_mage: Handle<Image>,
    pub big_bertha: Handle<Image>,
    pub tesla_tower: Handle<Image>,
    pub occupied_heart: Handle<Image>,
}

pub struct BuildingVisual {
    pub kind: BuildingKind,
    pub main_sprite: Entity,
    pub badge_sprite: Entity,
}

#[derive(Resource, Default)]
pub struct BuildingVisualPool {
    pub map: HashMap<(usize, usize), BuildingVisual>,
}

#[inline]
pub fn tile_to_world_pos(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

/// World-unit dimensions (~10x–16x the area of a 9.5x12.6 person sprite).
#[inline]
pub fn building_world_size(kind: BuildingKind) -> Vec2 {
    let (tw, th) = kind.visual_tile_size();
    Vec2::new(
        tw * (WORLD_SPRITE_W / WORLD_W as f32),
        th * (WORLD_SPRITE_H / WORLD_H as f32),
    )
}

/// World-unit dimensions for an open cutaway interior room.
#[inline]
pub fn open_home_world_size(kind: BuildingKind) -> Vec2 {
    let (tw, th) = kind.open_home_tile_size();
    Vec2::new(
        tw * (WORLD_SPRITE_W / WORLD_W as f32),
        th * (WORLD_SPRITE_H / WORLD_H as f32),
    )
}

/// Anchor the building's front doorstep near `(gx + 0.5, gy + 0.5)` while rising upward.
#[inline]
pub fn building_world_center(gx: usize, gy: usize, kind: BuildingKind) -> Vec2 {
    let base = tile_to_world_pos(gx as f32 + 0.5, gy as f32 + 0.5);
    let size = building_world_size(kind);
    base + Vec2::new(0.0, size.y * 0.24)
}

/// True when the roof of the enterable home at `(hx, hy)` should render cutaway-open.
#[inline]
pub fn is_home_open(sandbox: &SandboxRes, hx: usize, hy: usize) -> bool {
    if sandbox.peek_all_homes || sandbox.selected_home == Some((hx, hy)) {
        return true;
    }
    if let Some(uid) = sandbox.selected_unit {
        if let Some(u) = sandbox.world.units.iter().find(|u| u.id == uid) {
            return u.inside_home == Some((hx, hy));
        }
    }
    false
}

/// Maps normalized room coordinates `(room_x, room_y)` into world space inside an open cutaway home.
#[inline]
pub fn indoor_unit_world_pos(
    hx: usize,
    hy: usize,
    kind: BuildingKind,
    room_x: f32,
    room_y: f32,
) -> Vec2 {
    let center = building_world_center(hx, hy, kind);
    let open_sz = open_home_world_size(kind);
    Vec2::new(
        center.x + (room_x - 0.5) * open_sz.x,
        center.y + (0.5 - room_y) * open_sz.y + 2.0,
    )
}

/// World center and sprite dimensions for a custom structure (expands slightly when cutaway interior is open).
#[inline]
pub fn custom_structure_world_bounds(
    cs: &worldbox_core::CustomStructure,
    is_open: bool,
) -> (Vec2, Vec2) {
    let base_dim = match cs.footprint {
        1 => 18.0,
        2 => 34.0,
        3 => 54.0,
        _ => 72.0,
    };
    let base = tile_to_world_pos(cs.x as f32 + 0.5, cs.y as f32 + 0.5);
    let center = base + Vec2::new(0.0, base_dim * 0.28);
    let dim = if is_open { base_dim * 1.28 } else { base_dim };
    (center, Vec2::splat(dim))
}

/// Maps normalized room coordinates `(room_x, room_y)` into world space for either a custom house or built-in home.
#[inline]
pub fn indoor_unit_world_pos_for_world(
    world: &worldbox_core::World,
    hx: usize,
    hy: usize,
    room_x: f32,
    room_y: f32,
) -> Vec2 {
    if let Some(cs) = world.custom_house_at(hx, hy) {
        let (center, open_sz) = custom_structure_world_bounds(cs, true);
        return Vec2::new(
            center.x + (room_x - 0.5) * open_sz.x * 0.78,
            center.y + (0.5 - room_y) * open_sz.y * 0.72,
        );
    }
    let bkind = world.buildings[hy * WORLD_W + hx];
    indoor_unit_world_pos(hx, hy, bkind, room_x, room_y)
}

fn make_rgba_image(
    images: &mut Assets<Image>,
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>,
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
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

#[inline]
fn px(buf: &mut [[u8; 4]], w: usize, h: usize, x: i32, y: i32, c: [u8; 4]) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        buf[(y as usize) * w + (x as usize)] = c;
    }
}

fn rect(buf: &mut [[u8; 4]], w: usize, h: usize, x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
    for y in y0..(y0 + rh) {
        for x in x0..(x0 + rw) {
            px(buf, w, h, x, y, c);
        }
    }
}

fn hline(buf: &mut [[u8; 4]], w: usize, h: usize, x0: i32, x1: i32, y: i32, c: [u8; 4]) {
    for x in x0..=x1 {
        px(buf, w, h, x, y, c);
    }
}

fn vline(buf: &mut [[u8; 4]], w: usize, h: usize, x: i32, y0: i32, y1: i32, c: [u8; 4]) {
    for y in y0..=y1 {
        px(buf, w, h, x, y, c);
    }
}

/// Applies Undertale's signature pure black `[0, 0, 0, 255]` 1px crisp pixel outline.
fn outline_black(buf: &mut [[u8; 4]], w: usize, h: usize) {
    let orig = buf.to_vec();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let idx = (y as usize) * w + (x as usize);
            if orig[idx][3] > 0 {
                continue;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < w
                    && (ny as usize) < h
                    && orig[(ny as usize) * w + (nx as usize)][3] > 0
                {
                    buf[idx] = [0, 0, 0, 255];
                    break;
                }
            }
        }
    }
}

fn draw_brick_lines(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    x0: i32,
    y0: i32,
    rw: i32,
    rh: i32,
    seam: [u8; 4],
) {
    for y in (y0..y0 + rh).step_by(4) {
        hline(buf, w, h, x0, x0 + rw - 1, y, seam);
        let shift = ((y - y0) / 4) % 2 * 4;
        for x in ((x0 + shift)..(x0 + rw)).step_by(8) {
            vline(buf, w, h, x, y, (y + 3).min(y0 + rh - 1), seam);
        }
    }
}

/// Toriel's Home / Snowdin Undertale Cottage exterior (48x48 px)
fn build_house_exterior(lit: bool) -> Vec<[u8; 4]> {
    let (w, h) = (48usize, 48usize);
    let mut b = vec![[0u8; 4]; w * h];

    let blk = [0, 0, 0, 255];
    let wall = [242, 232, 246, 255];
    let wall_sh = [208, 192, 218, 255];
    let timber = [68, 42, 56, 255];
    let roof = [148, 56, 98, 255];
    let roof_hi = [184, 78, 126, 255];
    let roof_dk = [96, 32, 66, 255];
    let chimney = [132, 114, 152, 255];
    let door_col = [92, 54, 34, 255];
    let win_col = if lit {
        [255, 232, 108, 255]
    } else {
        [108, 134, 178, 255]
    };

    // Soft ground shadow
    rect(&mut b, w, h, 4, 43, 40, 3, [14, 12, 18, 130]);

    // Stone chimney & smoke if lit
    rect(&mut b, w, h, 34, 5, 5, 13, chimney);
    rect(&mut b, w, h, 33, 4, 7, 2, [168, 148, 188, 255]);
    if lit {
        rect(&mut b, w, h, 35, 1, 3, 2, [238, 238, 246, 210]);
        rect(&mut b, w, h, 37, 0, 2, 1, [255, 255, 255, 170]);
    }

    // Main cream/lavender Ruins cottage walls
    rect(&mut b, w, h, 6, 22, 36, 22, wall);
    rect(&mut b, w, h, 6, 22, 3, 22, wall_sh);
    rect(&mut b, w, h, 39, 22, 3, 22, wall_sh);
    // Stone plinth foundation
    rect(&mut b, w, h, 5, 40, 38, 4, [126, 112, 146, 255]);
    draw_brick_lines(&mut b, w, h, 6, 40, 36, 4, [82, 70, 98, 255]);

    // Half-timber vertical beams
    rect(&mut b, w, h, 6, 22, 2, 18, timber);
    rect(&mut b, w, h, 40, 22, 2, 18, timber);
    rect(&mut b, w, h, 17, 22, 2, 18, timber);
    rect(&mut b, w, h, 29, 22, 2, 18, timber);
    rect(&mut b, w, h, 6, 30, 36, 2, timber);

    // Pitched triangular plum roof
    for dy in 0..16 {
        let inset = (15 - dy).max(0);
        let x0 = 3 + inset;
        let x1 = 44 - inset;
        let col = if dy < 3 {
            roof_hi
        } else if dy % 4 == 3 {
            roof_dk
        } else {
            roof
        };
        hline(&mut b, w, h, x0, x1, 7 + dy, col);
        px(&mut b, w, h, x0, 7 + dy, blk);
        px(&mut b, w, h, x1, 7 + dy, blk);
    }
    hline(&mut b, w, h, 3, 44, 22, blk);
    hline(&mut b, w, h, 4, 43, 21, roof_dk);

    // Attic gable window
    rect(&mut b, w, h, 21, 13, 6, 5, blk);
    rect(&mut b, w, h, 22, 14, 4, 3, win_col);
    vline(&mut b, w, h, 24, 14, 16, timber);

    // Arched oak front door + welcome mat
    rect(&mut b, w, h, 20, 30, 8, 14, blk);
    rect(&mut b, w, h, 21, 31, 6, 13, door_col);
    rect(&mut b, w, h, 22, 32, 4, 11, [118, 72, 46, 255]);
    px(&mut b, w, h, 25, 37, [255, 224, 88, 255]); // brass doorknob
    // Crimson/gold welcome mat
    rect(&mut b, w, h, 19, 44, 10, 2, [196, 54, 72, 255]);
    hline(&mut b, w, h, 20, 27, 45, [248, 212, 82, 255]);

    // Left & right shuttered Undertale windows + flower boxes
    for wx in [9, 33] {
        rect(&mut b, w, h, wx, 24, 6, 6, blk);
        rect(&mut b, w, h, wx + 1, 25, 4, 4, win_col);
        hline(&mut b, w, h, wx + 1, wx + 4, 27, timber);
        vline(&mut b, w, h, wx + 2, 25, 28, timber);
        // Flower box with Undertale golden flowers!
        rect(&mut b, w, h, wx - 1, 31, 8, 3, timber);
        rect(&mut b, w, h, wx, 30, 6, 2, [58, 152, 68, 255]);
        px(&mut b, w, h, wx + 1, 30, [255, 228, 56, 255]);
        px(&mut b, w, h, wx + 4, 30, [255, 228, 56, 255]);
    }

    outline_black(&mut b, w, h);
    b
}

/// Cutaway Undertale Cozy Home Interior (64x64 px): fireplace, bed, bookshelf, pie table, rug, flower
fn build_house_interior() -> Vec<[u8; 4]> {
    let (w, h) = (64usize, 64usize);
    let mut b = vec![[0u8; 4]; w * h];

    let blk = [0, 0, 0, 255];
    let cut_wall = [104, 62, 114, 255];
    let back_wall = [212, 188, 220, 255];
    let wood_floor = [164, 112, 68, 255];
    let plank_dark = [128, 84, 48, 255];

    // Cutaway outer thick frame
    rect(&mut b, w, h, 2, 2, 60, 58, blk);
    rect(&mut b, w, h, 4, 4, 56, 54, cut_wall);

    // Interior back wall
    rect(&mut b, w, h, 6, 6, 52, 12, back_wall);
    rect(&mut b, w, h, 6, 17, 52, 2, [132, 92, 142, 255]); // wainscot trim

    // Warm wooden plank floor
    rect(&mut b, w, h, 6, 19, 52, 37, wood_floor);
    for y in (22..56).step_by(4) {
        hline(&mut b, w, h, 6, 57, y, plank_dark);
    }

    // Center Undertale Ruins-crimson/gold woven rug
    rect(&mut b, w, h, 18, 28, 28, 18, blk);
    rect(&mut b, w, h, 19, 29, 26, 16, [156, 42, 68, 255]);
    rect(&mut b, w, h, 21, 31, 22, 12, [196, 68, 88, 255]);
    hline(&mut b, w, h, 21, 42, 32, [246, 210, 92, 255]);
    hline(&mut b, w, h, 21, 42, 41, [246, 210, 92, 255]);

    // Top-center warm stone fireplace (matches HOME_SPOTS[0] around 0.50, 0.28)
    rect(&mut b, w, h, 26, 4, 12, 15, blk);
    rect(&mut b, w, h, 27, 5, 10, 13, [146, 136, 164, 255]);
    rect(&mut b, w, h, 28, 11, 8, 7, [24, 16, 20, 255]); // hearth
    rect(&mut b, w, h, 29, 13, 6, 5, [255, 138, 36, 255]); // fire glow
    rect(&mut b, w, h, 31, 14, 2, 4, [255, 232, 96, 255]);

    // Top-left twin cozy bed (matches HOME_SPOTS[1] around 0.22, 0.36)
    rect(&mut b, w, h, 8, 12, 13, 15, blk);
    rect(&mut b, w, h, 9, 13, 11, 13, [138, 86, 48, 255]); // headboard
    rect(&mut b, w, h, 10, 15, 9, 3, [248, 246, 252, 255]); // fluffy pillow
    rect(&mut b, w, h, 10, 18, 9, 8, [168, 82, 156, 255]); // purple quilt
    hline(&mut b, w, h, 10, 18, 19, [244, 214, 104, 255]);

    // Top-right tall colorful bookshelf (matches HOME_SPOTS[2] around 0.78, 0.32)
    rect(&mut b, w, h, 43, 6, 13, 14, blk);
    rect(&mut b, w, h, 44, 7, 11, 12, [124, 78, 42, 255]);
    rect(&mut b, w, h, 45, 8, 9, 4, [52, 34, 22, 255]);
    rect(&mut b, w, h, 45, 14, 9, 4, [52, 34, 22, 255]);
    // Book spines
    for (bx, col) in [
        (45, [224, 68, 68, 255]),
        (47, [82, 178, 238, 255]),
        (49, [244, 206, 72, 255]),
        (51, [92, 212, 112, 255]),
    ] {
        rect(&mut b, w, h, bx, 8, 2, 4, col);
        rect(&mut b, w, h, bx, 14, 2, 4, col);
    }

    // Center oak dining table with Butterscotch-Cinnamon Pie (matches HOME_SPOTS[3] around 0.52, 0.56)
    rect(&mut b, w, h, 27, 32, 10, 7, blk);
    rect(&mut b, w, h, 28, 33, 8, 5, [156, 98, 52, 255]);
    // Golden pie dish
    rect(&mut b, w, h, 30, 34, 4, 3, [246, 242, 232, 255]);
    rect(&mut b, w, h, 31, 34, 2, 2, [224, 152, 62, 255]);

    // Bottom-left potted Undertale Golden Flower (matches HOME_SPOTS[4] around 0.22, 0.68)
    rect(&mut b, w, h, 10, 41, 6, 7, blk);
    rect(&mut b, w, h, 11, 45, 4, 2, [192, 92, 54, 255]); // pot
    rect(&mut b, w, h, 12, 42, 2, 3, [64, 174, 68, 255]); // stem
    rect(&mut b, w, h, 11, 40, 4, 3, [255, 228, 52, 255]); // petals

    // Bottom-right stool & journal
    rect(&mut b, w, h, 47, 41, 6, 6, blk);
    rect(&mut b, w, h, 48, 42, 4, 4, [168, 108, 62, 255]);

    // Bottom-center cutaway front doorway & welcome mat
    rect(&mut b, w, h, 25, 55, 14, 6, wood_floor);
    rect(&mut b, w, h, 26, 54, 12, 3, [196, 54, 72, 255]);
    hline(&mut b, w, h, 27, 36, 55, [248, 212, 82, 255]);
    vline(&mut b, w, h, 25, 55, 59, blk);
    vline(&mut b, w, h, 38, 55, 59, blk);

    b
}

/// Grand Undertale Castle Keep / Town Hall exterior (56x56 px)
fn build_hall_exterior(lit: bool) -> Vec<[u8; 4]> {
    let (w, h) = (56usize, 56usize);
    let mut b = vec![[0u8; 4]; w * h];

    let blk = [0, 0, 0, 255];
    let stone = [184, 168, 206, 255];
    let stone_dk = [132, 116, 156, 255];
    let stone_hi = [224, 212, 242, 255];
    let roof = [136, 48, 112, 255];
    let roof_hi = [178, 74, 146, 255];
    let win = if lit {
        [255, 232, 108, 255]
    } else {
        [118, 148, 198, 255]
    };

    rect(&mut b, w, h, 4, 51, 48, 3, [12, 12, 18, 130]);

    // Left & right battlements
    rect(&mut b, w, h, 5, 16, 12, 36, stone_dk);
    rect(&mut b, w, h, 39, 16, 12, 36, stone_dk);
    rect(&mut b, w, h, 4, 12, 14, 6, stone_hi);
    rect(&mut b, w, h, 38, 12, 14, 6, stone_hi);
    draw_brick_lines(&mut b, w, h, 5, 18, 12, 34, [96, 82, 118, 255]);
    draw_brick_lines(&mut b, w, h, 39, 18, 12, 34, [96, 82, 118, 255]);

    // Central keep body
    rect(&mut b, w, h, 14, 20, 28, 32, stone);
    draw_brick_lines(&mut b, w, h, 14, 20, 28, 32, stone_dk);

    // Stepped royal roof + banner spire
    for dy in 0..14 {
        let ins = (13 - dy).max(0);
        hline(&mut b, w, h, 13 + ins, 42 - ins, 7 + dy, if dy < 4 { roof_hi } else { roof });
    }
    rect(&mut b, w, h, 27, 1, 2, 7, [246, 222, 118, 255]);
    rect(&mut b, w, h, 29, 2, 7, 4, [218, 58, 86, 255]);

    // Glowing tall stained glass windows + golden crest
    for wx in [18, 33] {
        rect(&mut b, w, h, wx, 25, 5, 8, blk);
        rect(&mut b, w, h, wx + 1, 26, 3, 6, win);
    }
    rect(&mut b, w, h, 26, 25, 4, 4, [255, 224, 84, 255]);

    // Grand arched double doors + steps
    rect(&mut b, w, h, 22, 37, 12, 15, blk);
    rect(&mut b, w, h, 23, 38, 10, 14, [104, 58, 36, 255]);
    vline(&mut b, w, h, 28, 38, 51, blk);
    rect(&mut b, w, h, 20, 52, 16, 2, [212, 62, 86, 255]);

    outline_black(&mut b, w, h);
    b
}

/// Grand Undertale Castle Hall Cutaway Interior (64x64 px)
fn build_hall_interior() -> Vec<[u8; 4]> {
    let (w, h) = (64usize, 64usize);
    let mut b = vec![[0u8; 4]; w * h];

    let blk = [0, 0, 0, 255];
    let frame = [92, 68, 124, 255];
    rect(&mut b, w, h, 2, 2, 60, 58, blk);
    rect(&mut b, w, h, 4, 4, 56, 54, frame);
    rect(&mut b, w, h, 6, 6, 52, 12, [196, 178, 224, 255]);

    // Royal checkered Undertale castle floor
    for y in 18..56 {
        for x in 6..58 {
            let even = ((x - 6) / 4 + (y - 18) / 4) % 2 == 0;
            let col = if even {
                [214, 198, 228, 255]
            } else {
                [168, 152, 188, 255]
            };
            px(&mut b, w, h, x, y, col);
        }
    }

    // Center royal crimson/gold carpet
    rect(&mut b, w, h, 22, 20, 20, 36, [152, 34, 62, 255]);
    rect(&mut b, w, h, 24, 20, 16, 36, [188, 52, 78, 255]);
    vline(&mut b, w, h, 24, 20, 55, [248, 212, 82, 255]);
    vline(&mut b, w, h, 39, 20, 55, [248, 212, 82, 255]);

    // Grand central hearth (matches HOME_SPOTS[0])
    rect(&mut b, w, h, 26, 4, 12, 15, blk);
    rect(&mut b, w, h, 27, 5, 10, 13, [142, 132, 164, 255]);
    rect(&mut b, w, h, 29, 12, 6, 6, [255, 148, 42, 255]);

    // Royal quarters bed (top-left) & archive bookshelf (top-right)
    rect(&mut b, w, h, 8, 12, 13, 14, blk);
    rect(&mut b, w, h, 9, 14, 11, 11, [202, 54, 82, 255]);
    rect(&mut b, w, h, 10, 14, 9, 3, [250, 248, 255, 255]);

    rect(&mut b, w, h, 43, 6, 13, 14, blk);
    rect(&mut b, w, h, 44, 7, 11, 12, [122, 76, 42, 255]);
    rect(&mut b, w, h, 45, 9, 9, 3, [244, 206, 72, 255]);
    rect(&mut b, w, h, 45, 14, 9, 3, [82, 178, 238, 255]);

    // Banquet table center (matches HOME_SPOTS[3])
    rect(&mut b, w, h, 26, 31, 12, 8, blk);
    rect(&mut b, w, h, 27, 32, 10, 6, [156, 98, 52, 255]);
    rect(&mut b, w, h, 30, 34, 4, 2, [255, 224, 92, 255]);

    // Golden flower pedestal (bottom-left)
    rect(&mut b, w, h, 10, 40, 6, 7, blk);
    rect(&mut b, w, h, 11, 44, 4, 2, [212, 162, 64, 255]);
    rect(&mut b, w, h, 11, 40, 4, 3, [255, 230, 58, 255]);

    // Open double gateway (bottom-center)
    rect(&mut b, w, h, 24, 55, 16, 6, [188, 52, 78, 255]);
    vline(&mut b, w, h, 24, 55, 59, blk);
    vline(&mut b, w, h, 39, 55, 59, blk);

    b
}

/// Generates distinct 44x48 Undertale-outlined sprites for all non-home buildings.
fn build_specialty_building(kind: BuildingKind) -> Vec<[u8; 4]> {
    let (w, h) = (44usize, 48usize);
    let mut b = vec![[0u8; 4]; w * h];

    let blk = [0, 0, 0, 255];
    let stone = [164, 168, 184, 255];
    let stone_dk = [108, 112, 128, 255];
    let wood = [156, 102, 54, 255];
    let wood_dk = [96, 60, 30, 255];

    rect(&mut b, w, h, 5, 43, 34, 3, [12, 12, 16, 130]);

    match kind {
        BuildingKind::Forge => {
            rect(&mut b, w, h, 6, 18, 30, 26, stone_dk);
            rect(&mut b, w, h, 8, 20, 26, 22, stone);
            draw_brick_lines(&mut b, w, h, 8, 20, 26, 22, stone_dk);
            // Pitched dark iron roof + smokestack
            rect(&mut b, w, h, 9, 4, 7, 13, [44, 44, 52, 255]);
            rect(&mut b, w, h, 4, 13, 34, 7, [68, 66, 76, 255]);
            // Roaring magma furnace hearth
            rect(&mut b, w, h, 14, 28, 12, 16, blk);
            rect(&mut b, w, h, 16, 31, 8, 12, [255, 128, 28, 255]);
            rect(&mut b, w, h, 18, 34, 4, 8, [255, 228, 84, 255]);
            // Heavy anvil outside
            rect(&mut b, w, h, 31, 36, 9, 3, [206, 214, 226, 255]);
            rect(&mut b, w, h, 34, 39, 3, 5, [112, 118, 132, 255]);
        }
        BuildingKind::Watchtower | BuildingKind::ArcherTower | BuildingKind::RangersHideout | BuildingKind::MusketeerGarrison => {
            let is_forest = kind == BuildingKind::RangersHideout;
            let is_musk = kind == BuildingKind::MusketeerGarrison;
            let tower_col = if is_forest {
                wood
            } else if is_musk {
                [214, 208, 198, 255]
            } else {
                stone
            };
            rect(&mut b, w, h, 12, 14, 20, 30, tower_col);
            draw_brick_lines(&mut b, w, h, 12, 14, 20, 30, stone_dk);
            let top_col = if is_forest {
                [52, 168, 72, 255]
            } else if is_musk {
                [172, 46, 52, 255]
            } else {
                [188, 134, 72, 255]
            };
            rect(&mut b, w, h, 8, 7, 28, 8, top_col);
            for mx in (8..36).step_by(5) {
                rect(&mut b, w, h, mx, 4, 3, 4, top_col);
            }
            if is_musk {
                rect(&mut b, w, h, 30, 10, 12, 3, [46, 48, 56, 255]); // rifle barrel
            }
            rect(&mut b, w, h, 19, 20, 6, 8, blk); // arrow slit
            rect(&mut b, w, h, 18, 34, 8, 10, wood_dk); // door
        }
        BuildingKind::Barracks | BuildingKind::HolyOrder | BuildingKind::BarbarianHall => {
            let is_holy = kind == BuildingKind::HolyOrder;
            let is_barb = kind == BuildingKind::BarbarianHall;
            let wall_c = if is_holy {
                [234, 238, 248, 255]
            } else if is_barb {
                [142, 88, 52, 255]
            } else {
                stone
            };
            let roof_c = if is_holy {
                [246, 204, 68, 255]
            } else if is_barb {
                [112, 42, 34, 255]
            } else {
                [186, 52, 48, 255]
            };
            rect(&mut b, w, h, 7, 18, 30, 26, wall_c);
            rect(&mut b, w, h, 4, 11, 36, 9, roof_c);
            rect(&mut b, w, h, 9, 6, 26, 6, roof_c);
            if is_barb {
                // Giant ivory horns!
                rect(&mut b, w, h, 4, 2, 4, 10, [246, 240, 224, 255]);
                rect(&mut b, w, h, 36, 2, 4, 10, [246, 240, 224, 255]);
            } else if is_holy {
                rect(&mut b, w, h, 20, 0, 4, 10, [255, 236, 112, 255]);
                rect(&mut b, w, h, 17, 2, 10, 3, [255, 236, 112, 255]);
            } else {
                // Sword plaque
                rect(&mut b, w, h, 20, 12, 4, 6, [238, 244, 252, 255]);
            }
            rect(&mut b, w, h, 17, 30, 10, 14, blk);
            rect(&mut b, w, h, 18, 31, 8, 13, wood_dk);
        }
        BuildingKind::HealingShrine => {
            rect(&mut b, w, h, 8, 28, 28, 16, [232, 236, 246, 255]);
            rect(&mut b, w, h, 13, 14, 18, 16, [244, 246, 252, 255]);
            rect(&mut b, w, h, 10, 10, 24, 5, [248, 212, 72, 255]); // gold pediment
            rect(&mut b, w, h, 19, 17, 6, 14, [72, 244, 178, 255]);
            rect(&mut b, w, h, 15, 21, 14, 6, [72, 244, 178, 255]);
        }
        BuildingKind::CannonTower | BuildingKind::BigBertha | BuildingKind::TeslaTower => {
            let is_tesla = kind == BuildingKind::TeslaTower;
            rect(&mut b, w, h, 8, 20, 28, 24, [78, 82, 96, 255]);
            draw_brick_lines(&mut b, w, h, 8, 20, 28, 24, [52, 54, 66, 255]);
            if is_tesla {
                rect(&mut b, w, h, 17, 8, 10, 14, [152, 168, 192, 255]);
                rect(&mut b, w, h, 13, 3, 18, 6, [118, 244, 255, 255]);
            } else {
                rect(&mut b, w, h, 15, 5, 14, 16, [36, 38, 46, 255]); // cannon mortar bore
                rect(&mut b, w, h, 17, 5, 10, 4, [248, 106, 42, 255]);
            }
            rect(&mut b, w, h, 12, 34, 4, 4, [242, 194, 68, 255]);
            rect(&mut b, w, h, 28, 34, 4, 4, [242, 194, 68, 255]);
        }
        _ => {
            // WizardTower / ArcaneWizard / SorcererMage
            let spire = if kind == BuildingKind::SorcererMage {
                [142, 48, 118, 255]
            } else {
                [98, 56, 174, 255]
            };
            rect(&mut b, w, h, 13, 18, 18, 26, spire);
            for dy in 0..14 {
                let ins = (13 - dy) / 2;
                hline(&mut b, w, h, 11 + ins, 32 - ins, 6 + dy, [68, 38, 132, 255]);
            }
            // Glowing crystal orb
            let orb = if kind == BuildingKind::SorcererMage {
                [255, 174, 52, 255]
            } else {
                [124, 244, 255, 255]
            };
            rect(&mut b, w, h, 19, 1, 6, 6, orb);
            rect(&mut b, w, h, 19, 24, 6, 6, orb);
            rect(&mut b, w, h, 18, 35, 8, 9, wood_dk);
        }
    }

    outline_black(&mut b, w, h);
    b
}

/// Iconic Undertale bright-red Soul heart (11x10 px) shown above closed occupied homes.
fn build_undertale_heart() -> Vec<[u8; 4]> {
    let (w, h) = (11usize, 10usize);
    let mut b = vec![[0u8; 4]; w * h];
    let red = [255, 24, 34, 255];
    let hi = [255, 138, 146, 255];
    rect(&mut b, w, h, 2, 2, 3, 3, red);
    rect(&mut b, w, h, 6, 2, 3, 3, red);
    rect(&mut b, w, h, 1, 3, 9, 3, red);
    rect(&mut b, w, h, 2, 6, 7, 1, red);
    rect(&mut b, w, h, 3, 7, 5, 1, red);
    rect(&mut b, w, h, 4, 8, 3, 1, red);
    px(&mut b, w, h, 5, 9, red);
    px(&mut b, w, h, 2, 3, hi);
    outline_black(&mut b, w, h);
    b
}

pub fn setup_building_sprites(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let bank = BuildingSpriteBank {
        house_ext: make_rgba_image(&mut images, 48, 48, build_house_exterior(false)),
        house_ext_lit: make_rgba_image(&mut images, 48, 48, build_house_exterior(true)),
        house_int: make_rgba_image(&mut images, 64, 64, build_house_interior()),
        hall_ext: make_rgba_image(&mut images, 56, 56, build_hall_exterior(false)),
        hall_ext_lit: make_rgba_image(&mut images, 56, 56, build_hall_exterior(true)),
        hall_int: make_rgba_image(&mut images, 64, 64, build_hall_interior()),
        forge: make_rgba_image(&mut images, 44, 48, build_specialty_building(BuildingKind::Forge)),
        watchtower: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::Watchtower),
        ),
        barracks: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::Barracks),
        ),
        archer_tower: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::ArcherTower),
        ),
        healing_shrine: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::HealingShrine),
        ),
        cannon_tower: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::CannonTower),
        ),
        wizard_tower: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::WizardTower),
        ),
        holy_order: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::HolyOrder),
        ),
        barbarian_hall: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::BarbarianHall),
        ),
        rangers_hideout: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::RangersHideout),
        ),
        musketeer: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::MusketeerGarrison),
        ),
        arcane_wizard: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::ArcaneWizard),
        ),
        sorcerer_mage: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::SorcererMage),
        ),
        big_bertha: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::BigBertha),
        ),
        tesla_tower: make_rgba_image(
            &mut images,
            44,
            48,
            build_specialty_building(BuildingKind::TeslaTower),
        ),
        occupied_heart: make_rgba_image(&mut images, 11, 10, build_undertale_heart()),
    };

    commands.insert_resource(bank);
    commands.insert_resource(BuildingVisualPool::default());
}

fn sprite_for_building(
    bank: &BuildingSpriteBank,
    kind: BuildingKind,
    occupied: bool,
    open: bool,
) -> Handle<Image> {
    match kind {
        BuildingKind::House => {
            if open {
                bank.house_int.clone()
            } else if occupied {
                bank.house_ext_lit.clone()
            } else {
                bank.house_ext.clone()
            }
        }
        BuildingKind::TownHall => {
            if open {
                bank.hall_int.clone()
            } else if occupied {
                bank.hall_ext_lit.clone()
            } else {
                bank.hall_ext.clone()
            }
        }
        BuildingKind::Forge => bank.forge.clone(),
        BuildingKind::Watchtower => bank.watchtower.clone(),
        BuildingKind::Barracks => bank.barracks.clone(),
        BuildingKind::ArcherTower => bank.archer_tower.clone(),
        BuildingKind::HealingShrine => bank.healing_shrine.clone(),
        BuildingKind::CannonTower => bank.cannon_tower.clone(),
        BuildingKind::WizardTower => bank.wizard_tower.clone(),
        BuildingKind::HolyOrder => bank.holy_order.clone(),
        BuildingKind::BarbarianHall => bank.barbarian_hall.clone(),
        BuildingKind::RangersHideout => bank.rangers_hideout.clone(),
        BuildingKind::MusketeerGarrison => bank.musketeer.clone(),
        BuildingKind::ArcaneWizard => bank.arcane_wizard.clone(),
        BuildingKind::SorcererMage => bank.sorcerer_mage.clone(),
        BuildingKind::BigBertha => bank.big_bertha.clone(),
        BuildingKind::TeslaTower => bank.tesla_tower.clone(),
        BuildingKind::None | BuildingKind::Wall | BuildingKind::OreDeposit => bank.house_ext.clone(),
    }
}

pub fn sync_building_sprites(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<BuildingSpriteBank>,
    mut pool: ResMut<BuildingVisualPool>,
    mut commands: Commands,
    mut tf_q: Query<&mut Transform>,
    mut sp_q: Query<&mut Sprite>,
    mut vis_q: Query<&mut Visibility>,
) {
    let world = &sandbox.world;
    let bob = (time.elapsed_secs() * 4.5).sin() * 1.4;

    let mut occupied_homes: HashSet<(usize, usize)> = HashSet::new();
    for u in &world.units {
        if let Some(h) = u.inside_home {
            occupied_homes.insert(h);
        }
    }

    let mut active_tiles: HashMap<(usize, usize), BuildingKind> = HashMap::new();
    for (idx, &b) in world.buildings.iter().enumerate() {
        if b.is_large_building() {
            active_tiles.insert((idx % WORLD_W, idx / WORLD_W), b);
        }
    }

    let stale: Vec<(usize, usize)> = pool
        .map
        .keys()
        .copied()
        .filter(|pos| !active_tiles.contains_key(pos))
        .collect();
    for pos in stale {
        if let Some(vis) = pool.map.remove(&pos) {
            commands.entity(vis.main_sprite).despawn_recursive();
            commands.entity(vis.badge_sprite).despawn_recursive();
        }
    }

    for (&(gx, gy), &kind) in &active_tiles {
        let occupied = occupied_homes.contains(&(gx, gy));
        let open = kind.is_enterable() && is_home_open(&sandbox, gx, gy);
        let center = building_world_center(gx, gy, kind);
        let size = if open {
            open_home_world_size(kind)
        } else {
            building_world_size(kind)
        };
        let y_sort = gy as f32 / WORLD_H as f32;
        let z = if open {
            1.85 + y_sort * 0.10
        } else {
            1.25 + y_sort * 0.45
        };
        let img = sprite_for_building(&bank, kind, occupied, open);
        let show_heart = kind.is_enterable() && occupied && !open;

        if let Some(vis) = pool.map.get_mut(&(gx, gy)) {
            vis.kind = kind;
            if let Ok(mut tf) = tf_q.get_mut(vis.main_sprite) {
                tf.translation = Vec3::new(center.x, center.y, z);
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.main_sprite) {
                sp.image = img;
                sp.custom_size = Some(size);
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.badge_sprite) {
                tf.translation = Vec3::new(center.x, center.y + size.y * 0.52 + bob, z + 0.05);
            }
            if let Ok(mut v) = vis_q.get_mut(vis.badge_sprite) {
                *v = if show_heart {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
        } else {
            let main_e = commands
                .spawn((
                    Sprite {
                        image: img,
                        custom_size: Some(size),
                        ..default()
                    },
                    Transform::from_xyz(center.x, center.y, z),
                ))
                .id();
            let badge_e = commands
                .spawn((
                    Sprite {
                        image: bank.occupied_heart.clone(),
                        custom_size: Some(Vec2::new(7.5, 7.0)),
                        ..default()
                    },
                    Transform::from_xyz(center.x, center.y + size.y * 0.52 + bob, z + 0.05),
                    if show_heart {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    },
                ))
                .id();
            pool.map.insert(
                (gx, gy),
                BuildingVisual {
                    kind,
                    main_sprite: main_e,
                    badge_sprite: badge_e,
                },
            );
        }
    }
}

#[derive(Resource, Default)]
pub struct CustomStructurePool {
    /// custom_structure.id -> (art_expr, interior_expr, root_entity, sprite_entity, x, y, footprint, frame_count)
    pub map: HashMap<u32, (String, String, Entity, Entity, usize, usize, u8, usize)>,
    /// art_expr -> cached crisp nearest-neighbor Bevy texture
    pub image_cache: HashMap<String, Handle<Image>>,
}

/// Decodes a compact math-expression pixel-art string into a crisp nearest-neighbor Bevy `Image`.
pub fn pixel_art_to_image(
    images: &mut Assets<Image>,
    expr: &str,
    max_dim: usize,
) -> Option<Handle<Image>> {
    let art = worldbox_core::parse_pixel_art(expr, max_dim).ok()?;
    Some(make_rgba_image(images, art.width, art.height, art.pixels))
}

/// Renders all AI-created custom structures, houses (exterior + clickable cutaway interior), statues, pets, and mascots
/// directly on the map, driving multi-frame keyframe playback and 60 FPS procedural `anim_motion`.
pub fn sync_custom_structures(
    time: Res<Time>,
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut pool: ResMut<CustomStructurePool>,
    mut sp_q: Query<&mut Sprite>,
    mut tf_q: Query<&mut Transform>,
) {
    let world = &sandbox.world;
    let elapsed = time.elapsed_secs();
    let alive_ids: HashSet<u32> = world.custom_structures.iter().map(|s| s.id).collect();

    // Despawn removed structures or structures whose base art/interior/position/frame count changed
    let mut to_remove = Vec::new();
    for (&id, (cached_art, cached_int, entity, _, cx, cy, cfp, cf_len)) in &pool.map {
        let still_same = world.custom_structures.iter().any(|s| {
            s.id == id
                && s.art == *cached_art
                && s.interior_art == *cached_int
                && s.x == *cx
                && s.y == *cy
                && s.footprint == *cfp
                && s.anim_frames.len() == *cf_len
        });
        if !alive_ids.contains(&id) || !still_same {
            commands.entity(*entity).despawn_recursive();
            to_remove.push(id);
        }
    }
    for id in to_remove {
        pool.map.remove(&id);
    }

    for cs in &world.custom_structures {
        let is_open = !cs.interior_art.is_empty() && is_home_open(&sandbox, cs.x, cs.y);
        let (center, target_size) = custom_structure_world_bounds(cs, is_open);
        let target_z = if is_open {
            2.55
        } else {
            1.65 + (cs.y as f32 / WORLD_H as f32) * 0.5
        };

        let total_frames = 1 + cs.anim_frames.len();
        let frame_expr: &str = if is_open {
            &cs.interior_art
        } else if total_frames > 1 && cs.anim_fps > 0 {
            let frame_idx = ((elapsed * cs.anim_fps as f32) as usize) % total_frames;
            if frame_idx == 0 {
                &cs.art
            } else {
                &cs.anim_frames[frame_idx - 1]
            }
        } else {
            &cs.art
        };

        let img = if let Some(h) = pool.image_cache.get(frame_expr) {
            h.clone()
        } else if let Some(h) =
            pixel_art_to_image(&mut images, frame_expr, worldbox_core::MAX_STRUCT_ART_DIM)
        {
            pool.image_cache.insert(frame_expr.to_string(), h.clone());
            h
        } else {
            continue;
        };

        if let Some(&(_, _, root_e, sprite_e, _, _, _, _)) = pool.map.get(&cs.id) {
            if let Ok(mut sp) = sp_q.get_mut(sprite_e) {
                sp.image = img;
                sp.custom_size = Some(target_size);
            }
            if let Ok(mut rtf) = tf_q.get_mut(root_e) {
                rtf.translation.z = target_z;
            }
            if let Ok(mut tf) = tf_q.get_mut(sprite_e) {
                if is_open {
                    tf.translation = Vec3::ZERO;
                    tf.rotation = Quat::IDENTITY;
                    tf.scale = Vec3::ONE;
                } else {
                    let phase = elapsed + cs.id as f32 * 0.9;
                    match cs.anim_motion.as_str() {
                        "bob" => {
                            tf.translation = Vec3::new(0.0, (phase * 3.2).sin() * 1.6, 0.0);
                            tf.rotation = Quat::IDENTITY;
                            tf.scale = Vec3::ONE;
                        }
                        "hop" => {
                            let hop = (phase * 5.2).sin().abs();
                            tf.translation = Vec3::new(0.0, hop * 3.0, 0.0);
                            tf.rotation = Quat::IDENTITY;
                            tf.scale = Vec3::new(1.0 + (0.4 - hop) * 0.14, 1.0 + (hop - 0.4) * 0.14, 1.0);
                        }
                        "flicker" => {
                            let s = 1.0 + (phase * 13.0).sin() * 0.08;
                            tf.translation = Vec3::ZERO;
                            tf.rotation = Quat::IDENTITY;
                            tf.scale = Vec3::new(1.0, s, 1.0);
                        }
                        "sway" => {
                            tf.translation = Vec3::ZERO;
                            tf.rotation = Quat::from_rotation_z((phase * 2.8).sin() * 0.14);
                            tf.scale = Vec3::ONE;
                        }
                        "spin" => {
                            tf.translation = Vec3::ZERO;
                            tf.rotation = Quat::from_rotation_z(phase * 1.8);
                            tf.scale = Vec3::ONE;
                        }
                        _ => {
                            tf.translation = Vec3::ZERO;
                            tf.rotation = Quat::IDENTITY;
                            tf.scale = Vec3::ONE;
                        }
                    }
                }
            }
            continue;
        }

        let mut sprite_e = Entity::PLACEHOLDER;

        let root = commands
            .spawn((
                Transform::from_xyz(center.x, center.y, target_z),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                sprite_e = parent
                    .spawn((
                        Sprite {
                            image: img,
                            custom_size: Some(target_size),
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ))
                    .id();
                if !cs.name.is_empty() {
                    let char_count = cs.name.chars().count().clamp(2, 22) as f32;
                    let pill_w = (char_count * 3.8 + 8.0).max(24.0);
                    let label_y = target_size.y * 0.5 + 6.5;
                    parent.spawn((
                        Sprite {
                            color: Color::srgba(0.11, 0.12, 0.15, 0.80),
                            custom_size: Some(Vec2::new(pill_w, 8.5)),
                            ..default()
                        },
                        Transform::from_xyz(0.0, label_y, 0.05),
                    ));
                    parent.spawn((
                        Text2d::new(cs.name.clone()),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.99, 0.90, 0.65)),
                        Transform::from_xyz(0.0, label_y + 0.2, 0.06).with_scale(Vec3::splat(0.42)),
                    ));
                }
            })
            .id();

        pool.map.insert(
            cs.id,
            (
                cs.art.clone(),
                cs.interior_art.clone(),
                root,
                sprite_e,
                cs.x,
                cs.y,
                cs.footprint,
                cs.anim_frames.len(),
            ),
        );
    }
}

#[derive(Resource, Default)]
pub struct WorldItemPool {
    /// world_item.id -> (root_entity, sprite_entity)
    pub map: HashMap<u32, (Entity, Entity)>,
    /// art_expr -> cached crisp nearest-neighbor Bevy texture
    pub image_cache: HashMap<String, Handle<Image>>,
}

/// Renders all dropped/placed items both outdoors on the ground AND inside open cutaway houses,
/// with full 60 FPS multi-frame keyframe and procedural `anim_motion` playback.
pub fn sync_world_items(
    time: Res<Time>,
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut pool: ResMut<WorldItemPool>,
    mut sp_q: Query<&mut Sprite>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
) {
    let world = &sandbox.world;
    let elapsed = time.elapsed_secs();
    let alive_ids: HashSet<u32> = world.world_items.iter().map(|w| w.id).collect();

    let mut to_remove = Vec::new();
    for (&id, &(root_e, _)) in &pool.map {
        if !alive_ids.contains(&id) {
            commands.entity(root_e).despawn_recursive();
            to_remove.push(id);
        }
    }
    for id in to_remove {
        pool.map.remove(&id);
    }

    for wi in &world.world_items {
        let (pos, z, size, visible) = if let Some((hx, hy, rx, ry)) = wi.inside_home {
            let open = is_home_open(&sandbox, hx, hy);
            let p = indoor_unit_world_pos_for_world(world, hx, hy, rx, ry);
            (p, 2.62, Vec2::splat(10.5), open)
        } else {
            let p = tile_to_world_pos(wi.x, wi.y);
            let wz = 1.85 + (wi.y / WORLD_H as f32) * 0.45;
            (p, wz, Vec2::splat(12.0), true)
        };

        let total_frames = 1 + wi.item.anim_frames.len();
        let frame_expr: &str = if total_frames > 1 && wi.item.anim_fps > 0 {
            let fi = ((elapsed * wi.item.anim_fps as f32) as usize) % total_frames;
            if fi == 0 {
                &wi.item.art
            } else {
                &wi.item.anim_frames[fi - 1]
            }
        } else {
            &wi.item.art
        };

        let img = if let Some(h) = pool.image_cache.get(frame_expr) {
            h.clone()
        } else if let Some(h) =
            pixel_art_to_image(&mut images, frame_expr, worldbox_core::MAX_ITEM_ART_DIM)
        {
            pool.image_cache.insert(frame_expr.to_string(), h.clone());
            h
        } else {
            continue;
        };

        let phase = elapsed + wi.id as f32 * 0.7;
        let (off_y, rot_z, scale) = match wi.item.anim_motion.as_str() {
            "bob" => ((phase * 3.4).sin() * 1.1, 0.0, Vec3::ONE),
            "hop" => {
                let h = (phase * 5.0).sin().abs();
                (h * 2.0, 0.0, Vec3::new(1.0 + (0.4 - h) * 0.12, 1.0 + (h - 0.4) * 0.12, 1.0))
            }
            "flicker" => (0.0, 0.0, Vec3::new(1.0, 1.0 + (phase * 13.0).sin() * 0.10, 1.0)),
            "sway" => (0.0, (phase * 2.8).sin() * 0.14, Vec3::ONE),
            "spin" => (0.0, phase * 1.8, Vec3::ONE),
            _ => (0.0, 0.0, Vec3::ONE),
        };

        if let Some(&(root_e, sprite_e)) = pool.map.get(&wi.id) {
            if let Ok(mut vis) = vis_q.get_mut(root_e) {
                *vis = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut rtf) = tf_q.get_mut(root_e) {
                rtf.translation = Vec3::new(pos.x, pos.y, z);
            }
            if let Ok(mut sp) = sp_q.get_mut(sprite_e) {
                sp.image = img;
                sp.custom_size = Some(size);
            }
            if let Ok(mut stf) = tf_q.get_mut(sprite_e) {
                stf.translation = Vec3::new(0.0, off_y, 0.0);
                stf.rotation = Quat::from_rotation_z(rot_z);
                stf.scale = scale;
            }
            continue;
        }

        let mut sprite_e = Entity::PLACEHOLDER;
        let root_e = commands
            .spawn((
                Transform::from_xyz(pos.x, pos.y, z),
                if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
            ))
            .with_children(|parent| {
                sprite_e = parent
                    .spawn((
                        Sprite {
                            image: img,
                            custom_size: Some(size),
                            ..default()
                        },
                        Transform::from_xyz(0.0, off_y, 0.0)
                            .with_rotation(Quat::from_rotation_z(rot_z))
                            .with_scale(scale),
                    ))
                    .id();
            })
            .id();
        pool.map.insert(wi.id, (root_e, sprite_e));
    }
}
