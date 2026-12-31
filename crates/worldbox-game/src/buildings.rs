use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::village::solid::{self, Stand};
use worldbox_core::village::{casino_town, coast, ghost_town, logging_town, ski_resort, summer_camp};
use worldbox_core::{BuildingKind, WORLD_H, WORLD_W};

use crate::render::{depth, NAME_LIFT, THIN, WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

/// Does whoever put a building up have a scene of their own, with its own lights and smoke? Such
/// buildings stand among the things in it, so they are sorted with them.
pub fn has_a_scene(creator: &str) -> bool {
    [logging_town::COMPANY, ghost_town::TOWNSFOLK, casino_town::OWNER, ski_resort::COMPANY, coast::KEEPERS, summer_camp::CAMP_NAME].contains(&creator)
}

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
    // (Not just for having somebody picked who's in there: once their building's been left on
    // screen, it's its outside that's looked at.)
    sandbox.peek_all_homes || sandbox.selected_home == Some((hx, hy))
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
    let base_dim = worldbox_core::village::solid::picture_size(cs.footprint).0 * 10.0;
    let base = tile_to_world_pos(cs.x as f32 + 0.5, cs.y as f32 + 0.5);
    let center = base + Vec2::new(0.0, base_dim * 0.28);
    let dim = if is_open { base_dim * 1.28 } else { base_dim };
    (center, Vec2::splat(dim))
}

/// Full-map expanded interior plane dimensions (`80x50` tiles at `10.0 wu/tile` = literally half
/// the `1600x1000` outdoor world at exact 1:1 pixel density with `1280x800` px textures!).
pub const INTERIOR_ROOM_W: f32 = 800.0;
pub const INTERIOR_ROOM_H: f32 = 500.0;
pub const INTERIOR_SQUARE_DIM: f32 = 520.0;
pub const INTERIOR_BACKDROP_Z: f32 = 18.0;
pub const INTERIOR_ROOM_Z: f32 = 19.0;
/// The glow of a fire or a sign, which falls on whatever's in the room.
pub const INTERIOR_LIGHT_Z: f32 = 21.65;

/// How far forward something in the room that's open is drawn, by how far down the room (of its 50
/// rows) it stands: what's nearer is in front, as it is out of doors (`render::depth`). Anybody in a
/// row is behind all that stands from the next row on.
pub fn room_depth(row: f32) -> f32 {
    21.0 + (row.floor() + 0.1 + row.fract() * 0.5) / 50.0 * 0.6
}

/// The padlock by the name of a house, shown while the house at this tile is locked.
#[derive(Component)]
pub struct Padlock((usize, usize));

fn padlock(parent: &mut ChildBuilder, at: (usize, usize), where_: Vec3) {
    let dark = Color::srgb(0.09, 0.08, 0.07);
    parent.spawn((Padlock(at), Transform::from_translation(where_), Visibility::Hidden)).with_children(|p| {
        for (k, (y, w, h, col)) in [(2.0, 5.2, 5.6, dark), (2.0, 3.8, 4.2, Color::srgb(0.78, 0.81, 0.86)), (1.6, 1.8, 3.0, dark), (-1.6, 7.6, 6.0, dark), (-1.6, 6.2, 4.6, Color::srgb(0.95, 0.74, 0.22)), (-1.7, 1.2, 2.2, dark)].into_iter().enumerate() {
            p.spawn((Sprite { color: col, custom_size: Some(Vec2::new(w, h)), ..default() }, Transform::from_xyz(0.0, y, 0.001 * k as f32)));
        }
    });
}

/// Shows the padlocks of the houses that are locked just now.
pub fn show_padlocks(sandbox: Res<SandboxRes>, mut locks: Query<(&Padlock, &mut Visibility)>) {
    for (lock, mut seen) in &mut locks {
        let shut = worldbox_core::village::land::house_at(&sandbox.world, lock.0).is_some_and(|h| h.locked);
        seen.set_if_neq(if shut { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Returns `Some((hx, hy))` when the user is currently viewing a building in full-map Expanded Interior Mode.
#[inline]
pub fn active_expanded_home(sandbox: &SandboxRes) -> Option<(usize, usize)> {
    let (hx, hy) = sandbox.selected_home?;
    if sandbox.world.custom_house_at(hx, hy).is_some() {
        return Some((hx, hy));
    }
    if hx < WORLD_W && hy < WORLD_H && sandbox.world.buildings[hy * WORLD_W + hx].is_enterable() {
        return Some((hx, hy));
    }
    None
}

/// Dimensions of the expanded interior plane room centered at `(0, 0)`:
/// `800x500` widescreen (`80x50` tiles) for Classic Village buildings, `520x520` square for AI custom houses.
#[inline]
pub fn expanded_room_size(world: &worldbox_core::World, hx: usize, hy: usize) -> Vec2 {
    if let Some(cs) = world.custom_house_at(hx, hy) {
        if cs.has_detailed_rooms()
            && worldbox_core::village_interior_plane(cs.rooms()).is_some()
        {
            return Vec2::new(INTERIOR_ROOM_W, INTERIOR_ROOM_H);
        }
    }
    Vec2::splat(INTERIOR_SQUARE_DIM)
}

/// Maps normalized room coordinates `(room_x, room_y)` into world space, automatically using the
/// full-map `(0, 0)` expanded interior plane whenever that building is open in Expanded Interior Mode.
#[inline]
pub fn indoor_unit_world_pos_for_sandbox(
    sandbox: &SandboxRes,
    hx: usize,
    hy: usize,
    room_x: f32,
    room_y: f32,
) -> Vec2 {
    if active_expanded_home(sandbox) == Some((hx, hy)) {
        let sz = expanded_room_size(&sandbox.world, hx, hy);
        return Vec2::new((room_x - 0.5) * sz.x, (0.5 - room_y) * sz.y);
    }
    indoor_unit_world_pos_for_world(&sandbox.world, hx, hy, room_x, room_y)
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
        let z = if open { 1.85 + gy as f32 / WORLD_H as f32 * 0.10 } else { depth(gy as f32 + 0.4) };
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
                tf.translation = Vec3::new(center.x, center.y + size.y * 0.52 + bob, z + 0.0005);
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
                    Transform::from_xyz(center.x, center.y + size.y * 0.52 + bob, z + 0.0005),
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

/// How far forward a building's drawn: it stands on its own front step.
pub fn building_depth(cs: &worldbox_core::CustomStructure) -> f32 {
    depth(cs.y as f32 + 1.0)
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
            // In front of whoever and whatever is north of it, and behind what's south.
            building_depth(cs)
        };

        let total_frames = 1 + cs.anim_frames.len();
        let frame_expr: &str = if is_open {
            &cs.interior_art
        } else if total_frames > 1 && cs.anim_fps > 0 {
            let frame_idx =
                ((elapsed * cs.anim_fps as f32) as usize + cs.id as usize) % total_frames;
            if frame_idx == 0 {
                &cs.art
            } else {
                &cs.anim_frames[frame_idx - 1]
            }
        } else {
            &cs.art
        };

        let is_school_ext = !is_open && cs.name.eq_ignore_ascii_case("Elementary School");
        let cache_key: std::borrow::Cow<'_, str> = if is_school_ext {
            std::borrow::Cow::Owned(format!("__school_noflag:{}", frame_expr))
        } else {
            std::borrow::Cow::Borrowed(frame_expr)
        };
        let img = if let Some(h) = pool.image_cache.get(cache_key.as_ref()) {
            h.clone()
        } else if let Ok(mut parsed) =
            worldbox_core::parse_pixel_art(frame_expr, worldbox_core::MAX_STRUCT_ART_DIM)
        {
            if is_school_ext && parsed.width == 48 && parsed.height == 48 {
                // Leave pole (x=0) & finial (0,0) intact; clear static flag (x=1..=9, y=2..=7)
                // so ambient.rs drives the live waving big American flag with zero ghosting!
                for fy in 2..=7usize {
                    for fx in 1..=9usize {
                        parsed.pixels[fy * 48 + fx] = [0, 0, 0, 0];
                    }
                }
            }
            let h = make_rgba_image(&mut images, parsed.width, parsed.height, parsed.pixels);
            pool.image_cache.insert(cache_key.into_owned(), h.clone());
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
                    // Over the giants' heads as well.
                    let lift = NAME_LIFT;
                    parent.spawn((
                        Sprite {
                            color: Color::srgba(0.11, 0.12, 0.15, 0.80),
                            custom_size: Some(Vec2::new(pill_w, 8.5)),
                            ..default()
                        },
                        Transform::from_xyz(0.0, label_y, lift),
                    ));
                    parent.spawn((
                        Text2d::new(cs.name.clone()),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.99, 0.90, 0.65)),
                        Transform::from_xyz(0.0, label_y + 0.2, lift + 0.01).with_scale(Vec3::splat(0.42)),
                    ));
                    if worldbox_core::village::land::plan_of(cs).is_some() {
                        padlock(parent, (cs.x, cs.y), Vec3::new(-pill_w * 0.5 - 5.0, label_y, lift));
                    }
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

/// A room's picture, and all that stands in it cut out to go over whoever's behind it.
pub struct RoomPictures {
    room: Handle<Image>,
    /// Each cut-out's picture, its size, and where its middle goes.
    fronts: Vec<(Handle<Image>, Vec2, Vec3)>,
}

impl RoomPictures {
    fn draw(name: &str, images: &mut Assets<Image>) -> Option<Self> {
        let (w, h, pixels, cut) = worldbox_core::village_room_and_fronts(name)?;
        let k = Vec2::new(INTERIOR_ROOM_W / w as f32, INTERIOR_ROOM_H / h as f32);
        let fronts = cut
            .into_iter()
            .map(|f| {
                let size = Vec2::new(f.size.0 as f32, f.size.1 as f32) * k;
                let (left, top) = (f.at.0 as f32 * k.x - INTERIOR_ROOM_W / 2.0, INTERIOR_ROOM_H / 2.0 - f.at.1 as f32 * k.y);
                // Just behind whatever's put down on it.
                let at = Vec3::new(left + size.x / 2.0, top - size.y / 2.0, room_depth(f.row as f32) - 0.0008);
                (make_rgba_image(images, f.size.0, f.size.1, f.px), size, at)
            })
            .collect();
        Some(Self { room: make_rgba_image(images, w, h, pixels), fronts })
    }
}

#[derive(Resource, Default)]
pub struct ExpandedInteriorRes {
    /// The room whose cut-outs are up, and those.
    fronts_of: Option<String>,
    fronts: Vec<Entity>,
    pub backdrop_entity: Option<Entity>,
    pub room_entity: Option<Entity>,
    pub village_cache: HashMap<String, RoomPictures>,
    pub village_cache_order: std::collections::VecDeque<String>,
    pub custom_cache: HashMap<String, Handle<Image>>,
}

/// Renders the full-map Expanded Interior Plane (`800x500` wu / `1280x800` px `80x50`-tile floorplan
/// for Classic Village buildings, `520x520` square for AI custom houses) centered at `(0, 0)`
/// whenever the player clicks/enters any building.
pub fn sync_expanded_interior(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    bank: Res<BuildingSpriteBank>,
    mut images: ResMut<Assets<Image>>,
    mut res: ResMut<ExpandedInteriorRes>,
    mut sp_q: Query<&mut Sprite>,
    mut vis_q: Query<&mut Visibility>,
) {
    let active = active_expanded_home(&sandbox);
    let detailed = active.and_then(|(x, y)| sandbox.world.custom_house_at(x, y)).filter(|cs| cs.has_detailed_rooms()).map(|cs| cs.rooms().trim().to_ascii_lowercase());
    if res.fronts_of != detailed {
        for e in std::mem::take(&mut res.fronts) {
            commands.entity(e).despawn_recursive();
        }
        res.fronts_of = None;
    }

    // Lazily spawn the backdrop + room floor entities once
    if res.backdrop_entity.is_none() {
        let bg = commands
            .spawn((
                Sprite {
                    color: Color::srgb(0.055, 0.045, 0.068),
                    custom_size: Some(Vec2::new(3600.0, 2400.0)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, INTERIOR_BACKDROP_Z),
                Visibility::Hidden,
            ))
            .id();
        let room = commands
            .spawn((
                Sprite {
                    image: bank.house_int.clone(),
                    custom_size: Some(Vec2::new(INTERIOR_ROOM_W, INTERIOR_ROOM_H)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, INTERIOR_ROOM_Z),
                Visibility::Hidden,
            ))
            .id();
        res.backdrop_entity = Some(bg);
        res.room_entity = Some(room);
    }

    let (Some(bg_e), Some(room_e)) = (res.backdrop_entity, res.room_entity) else {
        return;
    };

    let Some((hx, hy)) = active else {
        if let Ok(mut v) = vis_q.get_mut(bg_e) {
            *v = Visibility::Hidden;
        }
        if let Ok(mut v) = vis_q.get_mut(room_e) {
            *v = Visibility::Hidden;
        }
        return;
    };

    let room_size = expanded_room_size(&sandbox.world, hx, hy);
    let room_img: Handle<Image> = if let Some(cs) = sandbox.world.custom_house_at(hx, hy) {
        if cs.has_detailed_rooms() {
            let key = cs.rooms().trim().to_ascii_lowercase();
            if res.village_cache_order.back() != Some(&key) {
                res.village_cache_order.retain(|k| k != &key);
                res.village_cache_order.push_back(key.clone());
            }
            if !res.village_cache.contains_key(&key) {
                if let Some(drawn) = RoomPictures::draw(cs.rooms(), &mut images) {
                    res.village_cache.insert(key.clone(), drawn);
                }
                // Keep at most 4 high-res rooms resident in WASM VRAM
                while res.village_cache_order.len() > 4 {
                    let oldest = res.village_cache_order.pop_front().and_then(|k| res.village_cache.remove(&k));
                    for h in oldest.iter().flat_map(|o| o.fronts.iter().map(|f| &f.0).chain([&o.room])) {
                        images.remove(h);
                    }
                }
            }
            let put_up = res.fronts_of.as_ref() == Some(&key);
            match res.village_cache.get(&key) {
                Some(pictures) => {
                    let room = pictures.room.clone();
                    if !put_up {
                        let up = pictures
                            .fronts
                            .iter()
                            .map(|(image, size, at)| commands.spawn((Sprite { image: image.clone(), custom_size: Some(*size), ..default() }, Transform::from_translation(*at))).id())
                            .collect();
                        res.fronts = up;
                        res.fronts_of = Some(key);
                    }
                    room
                }
                None => bank.house_int.clone(),
            }
        } else if let Some(h) = res.custom_cache.get(&cs.interior_art) {
            h.clone()
        } else if let Some(h) = pixel_art_to_image(
            &mut images,
            &cs.interior_art,
            worldbox_core::MAX_STRUCT_ART_DIM,
        ) {
            res.custom_cache.insert(cs.interior_art.clone(), h.clone());
            h
        } else {
            bank.house_int.clone()
        }
    } else {
        let bkind = sandbox.world.buildings[hy * WORLD_W + hx];
        if bkind == BuildingKind::TownHall {
            bank.hall_int.clone()
        } else {
            bank.house_int.clone()
        }
    };

    if let Ok(mut sp) = sp_q.get_mut(room_e) {
        sp.image = room_img;
        sp.custom_size = Some(room_size);
    }
    if let Ok(mut v) = vis_q.get_mut(bg_e) {
        *v = Visibility::Visible;
    }
    if let Ok(mut v) = vis_q.get_mut(room_e) {
        *v = Visibility::Visible;
    }
}

#[derive(Resource, Default)]
pub struct WorldItemPool {
    /// world_item.id -> (root_entity, sprite_entity, aura_entity, optional_weapon_label_entity)
    pub map: HashMap<u32, (Entity, Entity, Entity, Option<Entity>)>,
    /// art_expr -> cached crisp nearest-neighbor Bevy texture
    pub image_cache: HashMap<String, Handle<Image>>,
    /// Lazily created soft radial rarity aura halo texture
    pub aura_tex: Option<Handle<Image>>,
}

/// Renders all dropped/placed items both outdoors on the ground AND inside open cutaway / expanded houses,
/// with full 60 FPS multi-frame keyframe and procedural `anim_motion` playback, rarity aura halo, and
/// floating rarity-colored name labels for weapons.
#[allow(clippy::too_many_arguments)]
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
    let expanded_home = active_expanded_home(&sandbox);
    let alive_ids: HashSet<u32> = world.world_items.iter().map(|w| w.id).collect();
    let aura_tex = pool
        .aura_tex
        .get_or_insert_with(|| crate::sprites::build_rarity_aura_texture(&mut images))
        .clone();

    let mut to_remove = Vec::new();
    for (&id, &(root_e, _, _, _)) in &pool.map {
        if !alive_ids.contains(&id) {
            commands.entity(root_e).despawn_recursive();
            to_remove.push(id);
        }
    }
    for id in to_remove {
        pool.map.remove(&id);
    }

    for wi in &world.world_items {
        // As big as it is in somebody's hand.
        let out = Vec2::splat(crate::sprites::AVATAR_TALL * worldbox_core::village::scale::carried(&wi.item.hold_style));
        let indoors = out * crate::sprites::INDOORS_SCALE;
        let (pos, z, size, visible) = if let Some((hx, hy, rx, ry)) = wi.inside_home {
            if let Some((ehx, ehy)) = expanded_home {
                if (hx, hy) == (ehx, ehy) {
                    let p = indoor_unit_world_pos_for_sandbox(&sandbox, hx, hy, rx, ry);
                    // (On the floor, or on whatever it's been put on.)
                    (p, room_depth((ry * 50.0).floor()) - 0.0005, indoors, true)
                } else {
                    (Vec2::ZERO, 2.62, indoors, false)
                }
            } else {
                let open = is_home_open(&sandbox, hx, hy);
                let p = indoor_unit_world_pos_for_world(world, hx, hy, rx, ry);
                (p, 2.62, indoors, open)
            }
        } else if expanded_home.is_some() {
            (Vec2::ZERO, 1.85, out, false)
        } else {
            let p = tile_to_world_pos(wi.x, wi.y);
            let wz = depth(wi.y + 0.4);
            (p, wz, out, true)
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

        let (aura_speed, base_alpha, amp_alpha, size_mul) = match wi.item.rarity {
            worldbox_core::ItemRarity::Common => (2.4, 0.36, 0.10, 2.05),
            worldbox_core::ItemRarity::Uncommon => (3.0, 0.42, 0.12, 2.15),
            worldbox_core::ItemRarity::Epic => (4.2, 0.50, 0.16, 2.30),
            worldbox_core::ItemRarity::Legendary => (5.6, 0.60, 0.20, 2.50),
        };
        let pulse = (elapsed * aura_speed + wi.id as f32 * 0.9).sin() * 0.5 + 0.5;
        let aura_alpha = (base_alpha + pulse * amp_alpha).clamp(0.18, 0.92);
        let aura_size = size * (size_mul + pulse * 0.15);
        let aura_color = crate::sprites::rarity_aura_color(wi.item.rarity, aura_alpha);
        let is_weapon = worldbox_core::is_weapon_item(
            &wi.item.category,
            &wi.item.hold_style,
            &wi.item.name,
        );

        if let Some(&(root_e, sprite_e, aura_e, label_opt)) = pool.map.get(&wi.id) {
            if let Ok(mut vis) = vis_q.get_mut(root_e) {
                *vis = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut rtf) = tf_q.get_mut(root_e) {
                rtf.translation = Vec3::new(pos.x, pos.y, z);
                rtf.scale.z = THIN;
            }
            if let Ok(mut sp) = sp_q.get_mut(aura_e) {
                sp.color = aura_color;
                sp.custom_size = Some(aura_size);
            }
            if let Ok(mut atf) = tf_q.get_mut(aura_e) {
                atf.translation = Vec3::new(0.0, off_y, -0.02);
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
            if let Some(label_e) = label_opt {
                if let Ok(mut ltf) = tf_q.get_mut(label_e) {
                    ltf.translation = Vec3::new(0.0, size.y * 0.62 + off_y, 0.05);
                }
            }
            continue;
        }

        let mut sprite_e = Entity::PLACEHOLDER;
        let mut aura_e = Entity::PLACEHOLDER;
        let mut label_e = None;
        let root_e = commands
            .spawn((
                Transform::from_xyz(pos.x, pos.y, z).with_scale(Vec3::new(1.0, 1.0, THIN)),
                if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
            ))
            .with_children(|parent| {
                aura_e = parent
                    .spawn((
                        Sprite {
                            image: aura_tex.clone(),
                            color: aura_color,
                            custom_size: Some(aura_size),
                            ..default()
                        },
                        Transform::from_xyz(0.0, off_y, -0.02),
                    ))
                    .id();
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
                if is_weapon {
                    let text_col = crate::sprites::rarity_aura_color(wi.item.rarity, 1.0);
                    label_e = Some(
                        parent
                            .spawn((
                                Text2d::new(wi.item.name.clone()),
                                TextFont {
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(text_col),
                                Transform::from_xyz(0.0, size.y * 0.62 + off_y, 0.05)
                                    .with_scale(Vec3::splat(0.36)),
                            ))
                            .id(),
                    );
                }
            })
            .id();
        pool.map.insert(wi.id, (root_e, sprite_e, aura_e, label_e));
    }
}

/// Pool of ephemeral on-the-spot interaction VFX sprites (`WorldFx`), synced at 60 FPS.
#[derive(Resource, Default)]
pub struct WorldFxPool {
    /// fx.id -> (root_entity, sprite_entity, first_seen_elapsed_secs)
    pub map: HashMap<u32, (Entity, Entity, f32)>,
    /// art_expr -> cached crisp nearest-neighbor Bevy texture
    pub image_cache: HashMap<String, Handle<Image>>,
}

/// Renders all active ephemeral on-the-spot interaction VFX (`between`, `above_me`, `above_target`,
/// `throw_to_target`, `on_me`, `on_target`) both outdoors and inside Expanded Interior Mode at 60 FPS.
pub fn sync_world_fx(
    time: Res<Time>,
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut pool: ResMut<WorldFxPool>,
    mut sp_q: Query<&mut Sprite>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
) {
    let world = &sandbox.world;
    let elapsed = time.elapsed_secs();
    let expanded_home = active_expanded_home(&sandbox);
    let alive_ids: HashSet<u32> = world.world_fx.iter().map(|f| f.id).collect();

    let mut to_remove = Vec::new();
    for (&id, &(root_e, _, _)) in &pool.map {
        if !alive_ids.contains(&id) {
            commands.entity(root_e).despawn_recursive();
            to_remove.push(id);
        }
    }
    for id in to_remove {
        pool.map.remove(&id);
    }

    for fx in &world.world_fx {
        let first_seen = pool
            .map
            .get(&fx.id)
            .map(|&(_, _, t0)| t0)
            .unwrap_or(elapsed);
        let duration_secs = (fx.total_ticks.max(1) as f32 / 20.0).max(0.25);
        let local_age = (elapsed - first_seen).max(0.0);
        let server_progress =
            1.0 - (fx.remaining_ticks as f32 / fx.total_ticks.max(1) as f32).clamp(0.0, 1.0);
        // Smooth 60 FPS progress blending local elapsed age with authoritative server progress
        let progress = (local_age / duration_secs).max(server_progress).clamp(0.0, 1.0);

        let (ax, ay) = world
            .units
            .iter()
            .find(|u| u.id == fx.actor_id && u.inside_home == fx.inside_home)
            .map(|u| {
                if fx.inside_home.is_some() {
                    (u.home_room_x, u.home_room_y)
                } else {
                    (u.x, u.y)
                }
            })
            .unwrap_or((fx.x, fx.y));
        let (tx, ty) = fx
            .target_id
            .and_then(|tid| {
                world
                    .units
                    .iter()
                    .find(|u| u.id == tid && u.inside_home == fx.inside_home)
                    .map(|u| {
                        if fx.inside_home.is_some() {
                            (u.home_room_x, u.home_room_y)
                        } else {
                            (u.x, u.y)
                        }
                    })
            })
            .unwrap_or((fx.to_x, fx.to_y));

        let (base_pos, z, base_size, visible, lift_scale) = if let Some((hx, hy)) = fx.inside_home
        {
            let is_expanded = expanded_home == Some((hx, hy));
            let is_open = !is_expanded && expanded_home.is_none() && is_home_open(&sandbox, hx, hy);
            if is_expanded {
                let p_a = indoor_unit_world_pos_for_sandbox(&sandbox, hx, hy, ax, ay);
                let p_t = indoor_unit_world_pos_for_sandbox(&sandbox, hx, hy, tx, ty);
                let (p, extra_y) = match fx.placement.as_str() {
                    "between" => ((p_a + p_t) * 0.5, 8.0),
                    "above_me" => (p_a, 17.0),
                    "above_target" => (p_t, 17.0),
                    "on_me" => (p_a, 6.0),
                    "on_target" => (p_t, 6.0),
                    "throw_to_target" => {
                        let arc = (progress * std::f32::consts::PI).sin() * 20.0;
                        (p_a.lerp(p_t, progress), 6.0 + arc)
                    }
                    _ => ((p_a + p_t) * 0.5, 8.0),
                };
                (p + Vec2::new(0.0, extra_y), 21.8, Vec2::splat(16.0), true, 1.15)
            } else if is_open {
                let p_a = indoor_unit_world_pos_for_world(world, hx, hy, ax, ay);
                let p_t = indoor_unit_world_pos_for_world(world, hx, hy, tx, ty);
                let p = match fx.placement.as_str() {
                    "above_me" | "on_me" => p_a + Vec2::new(0.0, 9.0),
                    "above_target" | "on_target" => p_t + Vec2::new(0.0, 9.0),
                    "throw_to_target" => {
                        let arc = (progress * std::f32::consts::PI).sin() * 14.0;
                        p_a.lerp(p_t, progress) + Vec2::new(0.0, 6.0 + arc)
                    }
                    _ => (p_a + p_t) * 0.5 + Vec2::new(0.0, 7.0),
                };
                (p, 3.2, Vec2::splat(13.0), true, 1.0)
            } else {
                (Vec2::ZERO, 3.2, Vec2::splat(13.0), false, 1.0)
            }
        } else if expanded_home.is_some() {
            (Vec2::ZERO, 4.2, Vec2::splat(14.0), false, 1.0)
        } else {
            let p_a = tile_to_world_pos(ax, ay);
            let p_t = tile_to_world_pos(tx, ty);
            let (p, extra_y) = match fx.placement.as_str() {
                "between" => ((p_a + p_t) * 0.5, 8.0),
                "above_me" => (p_a, 15.0),
                "above_target" => (p_t, 15.0),
                "on_me" => (p_a, 6.0),
                "on_target" => (p_t, 6.0),
                "throw_to_target" => {
                    let arc = (progress * std::f32::consts::PI).sin() * 18.0;
                    (p_a.lerp(p_t, progress), 6.5 + arc)
                }
                _ => ((p_a + p_t) * 0.5, 8.0),
            };
            (p + Vec2::new(0.0, extra_y), 4.2, Vec2::splat(14.5), true, 1.0)
        };

        let total_frames = 1 + fx.anim_frames.len();
        let frame_expr: &str = if total_frames > 1 && fx.anim_fps > 0 {
            let fi = ((elapsed * fx.anim_fps as f32) as usize) % total_frames;
            if fi == 0 {
                &fx.art
            } else {
                &fx.anim_frames[fi - 1]
            }
        } else {
            &fx.art
        };

        let img = if let Some(h) = pool.image_cache.get(frame_expr) {
            h.clone()
        } else if let Some(h) =
            pixel_art_to_image(&mut images, frame_expr, worldbox_core::MAX_VFX_ART_DIM)
        {
            pool.image_cache.insert(frame_expr.to_string(), h.clone());
            h
        } else {
            continue;
        };

        let phase = elapsed + fx.id as f32 * 0.6;
        let (off_x, off_y, rot_z, scale) = match fx.motion.as_str() {
            "burst" => {
                // Elastic pop-in + gentle shimmer + crisp tail settle
                let pop = if progress < 0.2 {
                    0.55 + (progress / 0.2) * 0.7
                } else {
                    1.0 + (phase * 7.5).sin() * 0.12
                };
                let fade_s = if progress > 0.85 {
                    ((1.0 - progress) / 0.15).clamp(0.25, 1.0)
                } else {
                    1.0
                };
                (0.0, (phase * 6.0).sin() * 0.9 * lift_scale, (phase * 3.0).sin() * 0.12, Vec3::splat(pop * fade_s))
            }
            "float_up" => {
                let drift_x = (phase * 3.4).sin() * 2.2 * lift_scale;
                let drift_y = progress * 12.0 * lift_scale;
                let s = if progress > 0.8 {
                    ((1.0 - progress) / 0.2).clamp(0.3, 1.0)
                } else {
                    1.0
                };
                (drift_x, drift_y, (phase * 2.4).sin() * 0.10, Vec3::splat(s))
            }
            "bob" => (0.0, (phase * 4.5).sin() * 2.0 * lift_scale, 0.0, Vec3::ONE),
            "flicker" => (
                0.0,
                0.0,
                0.0,
                Vec3::new(1.0, 1.0 + (phase * 14.0).sin() * 0.14, 1.0),
            ),
            "sway" => (0.0, 0.0, (phase * 3.6).sin() * 0.22, Vec3::ONE),
            "spin" => (0.0, 0.0, phase * 5.2, Vec3::ONE),
            _ => (0.0, 0.0, 0.0, Vec3::ONE),
        };

        if let Some(&(root_e, sprite_e, _)) = pool.map.get(&fx.id) {
            if let Ok(mut vis) = vis_q.get_mut(root_e) {
                *vis = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut rtf) = tf_q.get_mut(root_e) {
                rtf.translation = Vec3::new(base_pos.x, base_pos.y, z);
            }
            if let Ok(mut sp) = sp_q.get_mut(sprite_e) {
                sp.image = img;
                sp.custom_size = Some(base_size);
            }
            if let Ok(mut stf) = tf_q.get_mut(sprite_e) {
                stf.translation = Vec3::new(off_x, off_y, 0.0);
                stf.rotation = Quat::from_rotation_z(rot_z);
                stf.scale = scale;
            }
            continue;
        }

        let mut sprite_e = Entity::PLACEHOLDER;
        let root_e = commands
            .spawn((
                Transform::from_xyz(base_pos.x, base_pos.y, z),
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
                            custom_size: Some(base_size),
                            ..default()
                        },
                        Transform::from_xyz(off_x, off_y, 0.0)
                            .with_rotation(Quat::from_rotation_z(rot_z))
                            .with_scale(scale),
                    ))
                    .id();
            })
            .id();
        pool.map.insert(fx.id, (root_e, sprite_e, elapsed));
    }
}

/// Towering Northern California coast redwoods (3 shared variants -> 21x56 world units), and firs
/// under snow for the ski resort's mountain. Each kind is one picture with all its trees side by
/// side, and where each of them is in it, so a whole forest is drawn in one go.
#[derive(Resource)]
pub struct TreeSpriteBank {
    pub redwoods: (Handle<Image>, Vec<Rect>),
    pub firs: (Handle<Image>, Vec<Rect>),
}

#[derive(Component)]
pub struct TreeSway {
    pub base_x: f32,
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Resource, Default)]
pub struct TreeVisualPool {
    pub map: HashMap<(usize, usize), Entity>,
    pub last_terrain_revision: u64,
    /// How the trees shown stand.
    pub stand: Stand,
}

/// Sets pictures side by side in one, a little apart, and says where each of them is.
fn side_by_side(images: &mut Assets<Image>, pictures: &[(usize, usize, Vec<u8>)]) -> (Handle<Image>, Vec<Rect>) {
    let (w, h) = (pictures.iter().map(|p| p.0 + 2).sum::<usize>(), pictures.iter().map(|p| p.1).max().unwrap_or(1));
    let (mut raw, mut at, mut x) = (vec![0u8; w * h * 4], Vec::new(), 0);
    for (pw, ph, pixels) in pictures {
        for (row, line) in pixels.chunks_exact(pw * 4).enumerate() {
            let i = (row * w + x) * 4;
            raw[i..i + pw * 4].copy_from_slice(line);
        }
        at.push(Rect::new(x as f32, 0.0, (x + pw) as f32, *ph as f32));
        x += pw + 2;
    }
    (crate::nephilim::image_of(images, w, h, raw), at)
}

pub fn setup_tree_sprites(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let redwoods: Vec<_> = (0..worldbox_core::redwood::REDWOOD_VARIANTS)
        .map(|v| {
            let (w, h, px) = worldbox_core::redwood::redwood_rgba(v);
            (w, h, px.into_iter().flatten().collect())
        })
        .collect();
    let firs: Vec<_> = (0..crate::ski::FIRS)
        .map(|v| {
            let s = crate::ski::draw_fir(v);
            (s.w, s.h, s.finish())
        })
        .collect();
    let (redwoods, firs) = (side_by_side(&mut images, &redwoods), side_by_side(&mut images, &firs));
    commands.insert_resource(TreeSpriteBank { redwoods, firs });
}

/// Renders towering coast redwoods (21x56 world units) across `TileKind::Forest` tiles
/// with Y-sorted depth so humans walk naturally in front of and behind canopies.
pub fn sync_tree_sprites(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    bank: Res<TreeSpriteBank>,
    mut pool: ResMut<TreeVisualPool>,
) {
    let world = &sandbox.world;
    let stand = solid::stand(world);
    if !pool.map.is_empty() && pool.last_terrain_revision == sandbox.terrain_revision && pool.stand == stand {
        return;
    }
    pool.last_terrain_revision = sandbox.terrain_revision;
    if pool.stand != stand {
        pool.stand = stand;
        for (_, e) in pool.map.drain() {
            commands.entity(e).despawn_recursive();
        }
    }

    // Collect strictly non-overlapping tree anchor tiles (well clear of the town & buildings)
    let desired: HashSet<(usize, usize)> = world.tree_anchor_positions().into_iter().collect();

    // Despawn chopped / removed trees
    let mut to_remove = Vec::new();
    for (&pos, &e) in &pool.map {
        if !desired.contains(&pos) {
            commands.entity(e).despawn_recursive();
            to_remove.push(pos);
        }
    }
    for pos in to_remove {
        pool.map.remove(&pos);
    }

    // Spawn new coast redwoods (~4.4x human height)
    const TREE_W: f32 = 21.0;
    const TREE_H: f32 = 56.0;
    for (gx, gy) in desired {
        if pool.map.contains_key(&(gx, gy)) {
            continue;
        }
        let grown = solid::tree(world, stand, (gx, gy));
        let size = grown.size;
        let ((picture, at), mut which) = (&bank.redwoods, worldbox_core::redwood::redwood_variant_for_tile(gx, gy));
        let (mut picture, mut at, mut tree_w, mut tree_h) = (picture, at, TREE_W, TREE_H);
        if stand == Stand::Firs {
            (picture, at) = (&bank.firs.0, &bank.firs.1);
            which = grown.salt as usize >> 5;
            (tree_w, tree_h) = crate::ski::FIR_SIZE;
        }
        let center = tile_to_world_pos(grown.x, grown.y) + Vec2::new(0.0, tree_h * size * 0.43);
        let z = depth(grown.y);
        let phase = ((grown.salt & 0xFFFF) as f32 / 65535.0) * std::f32::consts::TAU;
        let e = commands
            .spawn((
                Sprite {
                    image: picture.clone(),
                    rect: Some(at[which % at.len()]),
                    custom_size: Some(Vec2::new(tree_w, tree_h) * size),
                    ..default()
                },
                Transform::from_xyz(center.x, center.y, z),
                TreeSway {
                    base_x: center.x,
                    base_y: center.y,
                    phase,
                },
            ))
            .id();
        pool.map.insert((gx, gy), e);
    }
}

/// Standing town decor sprite bank (street lamps, benches, planters, barrels, shrubs, mailboxes,
/// welcome sign, boulders, picnic tables, woodpiles, flagpoles, scarecrow).
#[derive(Resource)]
pub struct DecorSpriteBank {
    pub sprites: HashMap<worldbox_core::TileKind, Vec<(Handle<Image>, Vec2, f32)>>,
}

#[derive(Resource, Default)]
pub struct DecorVisualPool {
    pub map: HashMap<(usize, usize), Entity>,
    pub last_terrain_revision: u64,
    pub last_indoor: bool,
}

pub fn setup_decor_sprites(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use worldbox_core::village::decor::{decor_sprite, decor_variants, DECOR_UNITS_PER_PX};
    use worldbox_core::village::scale;
    use worldbox_core::TileKind;

    let mut sprites: HashMap<TileKind, Vec<(Handle<Image>, Vec2, f32)>> = HashMap::new();
    for kind in TileKind::DECOR {
        if !kind.is_sprite_decor() {
            continue;
        }
        let n = decor_variants(kind);
        let mut variants = Vec::with_capacity(n);
        for v in 0..n {
            if let Some(ds) = decor_sprite(kind, v) {
                let handle = make_rgba_image(&mut images, ds.w, ds.h, ds.px);
                let k = DECOR_UNITS_PER_PX * scale::decor(kind);
                let size = Vec2::new(ds.w as f32 * k, ds.h as f32 * k);
                // Offset center upward so the bottom standing pixel rests cleanly on the tile center
                let y_off = (ds.h as f32 * 0.5 - ds.foot as f32) * k - 2.0;
                variants.push((handle, size, y_off));
            }
        }
        if !variants.is_empty() {
            sprites.insert(kind, variants);
        }
    }
    commands.insert_resource(DecorSpriteBank { sprites });
}

/// Spawns Y-sorted standing town decor sprites and hides them cleanly whenever the user enters
/// an expanded building interior.
pub fn sync_decor_sprites(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    bank: Res<DecorSpriteBank>,
    mut pool: ResMut<DecorVisualPool>,
    mut vis_q: Query<&mut Visibility>,
) {
    let is_indoor = active_expanded_home(&sandbox).is_some();
    let terrain_changed = pool.map.is_empty() || pool.last_terrain_revision != sandbox.terrain_revision;

    if !terrain_changed && is_indoor == pool.last_indoor {
        return;
    }

    if terrain_changed {
        pool.last_terrain_revision = sandbox.terrain_revision;
        let world = &sandbox.world;
        let mut desired: HashMap<(usize, usize), worldbox_core::TileKind> = HashMap::new();
        for gy in 0..WORLD_H {
            for gx in 0..WORLD_W {
                let t = world.tiles[gy * WORLD_W + gx];
                if t.is_sprite_decor() {
                    desired.insert((gx, gy), t);
                }
            }
        }

        let mut to_remove = Vec::new();
        for (&pos, &e) in &pool.map {
            if !desired.contains_key(&pos) {
                commands.entity(e).despawn_recursive();
                to_remove.push(pos);
            }
        }
        for pos in to_remove {
            pool.map.remove(&pos);
        }

        for ((gx, gy), kind) in desired {
            if pool.map.contains_key(&(gx, gy)) {
                continue;
            }
            let Some(variants) = bank.sprites.get(&kind) else {
                continue;
            };
            let v = worldbox_core::village::decor::decor_variant_for_tile(kind, gx, gy)
                % variants.len();
            let (ref handle, size, y_off) = variants[v];
            let base = tile_to_world_pos(gx as f32 + 0.5, gy as f32 + 0.5);
            let z = depth(gy as f32 + 0.5);
            let e = commands
                .spawn((
                    Sprite {
                        image: handle.clone(),
                        custom_size: Some(size),
                        ..default()
                    },
                    Transform::from_xyz(base.x, base.y + y_off, z),
                    if is_indoor {
                        Visibility::Hidden
                    } else {
                        Visibility::Visible
                    },
                ))
                .id();
            pool.map.insert((gx, gy), e);
        }
    }

    if is_indoor != pool.last_indoor {
        pool.last_indoor = is_indoor;
        let target_vis = if is_indoor {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        for &e in pool.map.values() {
            if let Ok(mut vis) = vis_q.get_mut(e) {
                *vis = target_vis;
            }
        }
    }
}
