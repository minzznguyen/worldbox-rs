//! The Construction Company, and the insides of the five houses it builds (`village::land`). Those
//! are fitted out when they're finished; what else goes in them is up to whoever lives there.

use super::canvas::{shade, tile_hash, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::rooms_casino::{chandelier, glow};
use super::town_shops::shell;
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

const HAZARD: Rgba = [242, 188, 46, 255];
const TEAL: Rgba = [46, 142, 138, 255];

// The furniture there's something to do with, each as it's drawn anywhere else and noted down for
// `village::at_home`.

macro_rules! of_use {
    ($($name:ident($($arg:ident: $t:ty),*) from $from:path, $what:literal, $w:expr, $h:expr;)*) => {
        $(#[allow(clippy::too_many_arguments)]
        fn $name(r: &mut HiResRoom, tx: isize, ty: isize $(, $arg: $t)*) {
            r.thing($what, tx, ty, $w, $h);
            $from(r, tx, ty $(, $arg)*);
        })*
    };
}

of_use! {
    bed(wood: Rgba, quilt: Quilt, canopy: Option<Rgba>) from super::pieces::bed, "bed", 5, 5;
    icebox(col: Rgba) from super::pieces::icebox, "fridge", 2, 2;
    fridge() from super::furniture::fridge, "fridge", 2, 3;
    bathtub() from super::furniture::bathtub, "bath", 3, 2;
    vanity_sink() from super::furniture::vanity_sink, "sink", 2, 1;
    wardrobe() from super::furniture::wardrobe, "wardrobe", 3, 2;
    dressing_table() from super::rooms_casino::dressing_table, "dressing table", 3, 2;
    gramophone() from super::pieces::gramophone, "gramophone", 2, 2;
    tv_console() from super::furniture::tv_console, "television", 3, 1;
    art_easel(accent: Rgba) from super::furniture::art_easel, "easel", 2, 2;
    bookshelf(tw: isize) from super::furniture::bookshelf, "books", tw, 2;
    globe() from super::pieces::globe, "globe", 2, 2;
    tool_chest(col: Rgba) from super::pieces::tool_chest, "tools", 4, 2;
    pool(tw: isize, th: isize) from super::rooms_casino::pool, "pool", tw, th;
    piano() from super::rooms_camp::piano, "piano", 6, 3;
    safe() from super::rooms_casino::safe, "safe", 2, 2;
}

fn fireplace_hearth(r: &mut HiResRoom, tx: isize, ty_wall: isize, tw: isize) {
    r.thing("fire", tx, ty_wall + 1, tw, 3);
    super::furniture::fireplace_hearth(r, tx, ty_wall, tw);
}

/// (The stove's towards the right of it.)
fn kitchen(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, cupboards: Rgba, top: Rgba) {
    r.thing("stove", tx, ty, tw, 2);
    super::pieces::kitchen(r, tx, ty, tw, cupboards, top);
}

fn shelf(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, wood: Rgba, what: Goods, seed: usize) {
    if matches!(what, Goods::Books) {
        r.thing("books", tx, ty, tw, 2);
    }
    super::pieces::shelf(r, tx, ty, tw, wood, what, seed);
}

/// A big iron-bound chest, for whatever they'd like to keep at home. Three tiles by two.
fn storage_chest(r: &mut HiResRoom, tx: isize, ty: isize, wood: Rgba) {
    r.thing("chest", tx, ty, 3, 2);
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 6);
    let iron = [70, 74, 84, 255];
    r.tint_rect_px(x + 3, y + 36, 46, 6, [14, 8, 6, 90]);
    // The lid, and the front under it
    r.round_rect_px(x, y, 48, 38, 4, OUT);
    r.round_rect_px(x + 2, y + 2, 44, 16, 4, shade(wood, 14));
    r.hline_px(x + 5, x + 42, y + 3, shade(wood, 44));
    for k in 0..2isize {
        r.hline_px(x + 3, x + 44, y + 8 + k * 5, shade(wood, -10));
    }
    r.rect_px(x + 2, y + 18, 44, 2, OUT);
    r.rect_px(x + 2, y + 20, 44, 16, wood);
    r.hline_px(x + 3, x + 44, y + 27, shade(wood, -26));
    r.hline_px(x + 3, x + 44, y + 28, shade(wood, 12));
    // Its bands, and a brass lock
    for bx in [x + 7, x + 36] {
        r.rect_px(bx, y + 1, 5, 36, OUT);
        r.rect_px(bx + 1, y + 2, 3, 34, iron);
        for by in [y + 5, y + 13, y + 23, y + 32] {
            r.rect_px(bx + 2, by, 1, 1, STEEL);
        }
    }
    r.rect_px(x + 19, y + 14, 10, 12, OUT);
    r.rect_px(x + 20, y + 15, 8, 10, GOLD);
    r.rect_px(x + 23, y + 18, 2, 4, OUT);
}

/// The garage: a bay for each car (they're drawn by whoever's got the world, `cars.rs` in the game),
/// and the roll-up door they come in by, in the wall to one side.
fn garage(r: &mut HiResRoom, plan: &str) {
    use crate::village::car_lot::BAY;
    let bays = crate::village::land::PLANS.iter().find(|p| p.name == plan).map_or(&[][..], |p| p.garage);
    let yellow = [240, 196, 60, 255];
    for &(bx, by) in bays {
        let (x, y, w, h) = ((bx * 16.0) as isize, (by * 16.0) as isize, (BAY.0 * 16.0) as isize, (BAY.1 * 16.0) as isize);
        r.thing("garage", (x + 8) / 16, y / 16, 10, 4);
        r.mark_tiles((x + 8) / 16, y / 16 + 1, 10, 3, CellState::Occupied);
        // Which wall it's nearest is where it drives in
        let left = bx < 40.0;
        if !r.render_pixels {
            continue;
        }
        r.lying(|r| {
            r.rect_px(x, y, w, h, [112, 114, 120, 255]);
            r.ellipse_px((x + w / 2) as f32, (y + h - 16) as f32, 20.0, 6.0, [98, 99, 106, 255]);
            for (lx, ly, lw, lh) in [(x, y, w, 3), (x, y + h - 3, w, 3), (if left { x + w - 3 } else { x }, y, 3, h)] {
                r.rect_px(lx, ly, lw, lh, yellow);
            }
        });
        // The door, seen from the end: slats, and a striped post either side
        let wall = if left { 0 } else { 79 * 16 };
        r.rect_px(wall, y - 4, 16, h + 8, OUT);
        for k in 0..(h / 8) {
            r.rect_px(wall + 2, y + k * 8, 12, 7, [196, 202, 210, 255]);
            r.hline_px(wall + 2, wall + 13, y + k * 8 + 6, [150, 156, 166, 255]);
        }
        for py in [y - 4, y + h - 4] {
            for k in 0..4isize {
                r.rect_px(wall + k * 4, py, 4, 8, if k % 2 == 0 { DARK } else { HAZARD });
            }
        }
    }
}

/// A wash room in one corner: a tub, a basin and the necessary.
fn wash_room(r: &mut HiResRoom, tx: isize, ty: isize) {
    bathtub(r, tx, ty);
    vanity_sink(r, tx + 7, ty);
    toilet(r, tx + 12, ty);
}

// ---------------------------------------------------------------------------
// Construction Company
// ---------------------------------------------------------------------------

pub(super) const COMPANY_SPOTS: Spots = [
    (0.12, 0.38, "Choosing between eleven kinds of beige"),
    (0.50, 0.62, "Looking over the model of the valley"),
    (0.88, 0.38, "Testing a doorknob, thoroughly"),
    (0.12, 0.86, "Admiring the show home"),
    (0.88, 0.86, "Counting planks"),
];

/// Walt's counter: a till, a telephone, a hard hat, rolls of plans, and the board that says what's for sale.
fn plan_counter(r: &mut HiResRoom) {
    use crate::village::land::{COUNTER_TILES, LAND_BOARD};
    let (tx, ty, tw) = COUNTER_TILES;
    service_counter_h(r, tx, ty, tw, [206, 158, 98, 255], [70, 92, 110, 255], HAZARD);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    // Hazard stripes along the front
    for k in 0..40isize {
        r.rect_px(tx * 16 + 4 + k * 8, y0 + 24, 4, 5, if k % 2 == 0 { DARK } else { HAZARD });
    }
    cash_register(r, tx + 1, ty);
    // Rolls of plans, a blue one opened out
    for (k, x) in [0isize, 7, 14].into_iter().enumerate() {
        r.rect_px(33 * 16 + 14 + x, y0 - 8 + k as isize * 2, 5, 16 - k as isize * 2, OUT);
        r.rect_px(33 * 16 + 15 + x, y0 - 7 + k as isize * 2, 3, 14 - k as isize * 2, [WHITE, [120, 168, 210, 255], CREAM][k]);
    }
    let x = 36 * 16;
    r.rect_px(x, y0 - 1, 44, 12, OUT);
    r.rect_px(x + 1, y0, 42, 10, [70, 118, 176, 255]);
    r.stroke_rect_px(x + 6, y0 + 2, 14, 6, WHITE);
    r.vline_px(x + 13, y0 + 2, y0 + 7, WHITE);
    r.stroke_rect_px(x + 24, y0 + 3, 12, 5, WHITE);
    // A hard hat, and the telephone
    let x = 47 * 16;
    r.ellipse_px((x + 9) as f32, (y0 + 4) as f32, 11.0, 4.0, OUT);
    r.ellipse_px((x + 9) as f32, (y0 + 3) as f32, 10.0, 3.0, shade(HAZARD, -30));
    r.ellipse_px((x + 9) as f32, (y0 - 1) as f32, 7.6, 6.0, OUT);
    r.ellipse_px((x + 9) as f32, (y0 - 1) as f32, 6.6, 5.0, HAZARD);
    r.rect_px(x + 8, y0 - 6, 3, 8, shade(HAZARD, 40));
    let x = 48 * 16 + 12;
    r.rect_px(x, y0 - 1, 16, 9, OUT);
    r.rect_px(x + 1, y0, 14, 7, [150, 40, 40, 255]);
    r.rect_px(x - 1, y0 - 4, 18, 4, OUT);
    r.rect_px(x, y0 - 3, 16, 2, [186, 60, 56, 255]);
    // What's for sale, on a board
    let (x, y, w, h) = LAND_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 5, x + w - 9] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, GREEN);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [250, 244, 226, 255]);
    words(r, x + w / 2, y + 6, "LAND", 2, [40, 86, 48, 255]);
    for k in 0..3isize {
        let ly = y + 21 + k * 4;
        r.rect_px(x + 7, ly, [26, 20, 29][k as usize], 2, [130, 116, 92, 255]);
        r.rect_px(x + w - 15, ly, 8, 2, [90, 190, 214, 255]);
    }
}

/// The valley in small, on a table: hills, a river, the town, and a flag on every lot that's going.
fn model_valley(r: &mut HiResRoom) {
    let (tx, ty, tw, th) = crate::village::land::MODEL_TABLE;
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
    r.tint_rect_px(x + 4, y + h, w - 4, 5, [14, 8, 6, 90]);
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 2, y + 2, w - 4, h - 4, OAK);
    r.rect_px(x + 2, y + h - 18, w - 4, 16, shade(OAK, -30));
    let (gx, gy, gw, gh) = (x + 8, y + 8, w - 16, h - 32);
    r.rect_px(gx - 1, gy - 1, gw + 2, gh + 2, OUT);
    r.rect_px(gx, gy, gw, gh, [126, 176, 94, 255]);
    // The sea along the bottom, a winding river, and the forest
    r.rect_px(gx, gy + gh - 10, gw, 10, [84, 156, 196, 255]);
    r.rect_px(gx, gy + gh - 12, gw, 2, [226, 208, 156, 255]);
    for k in 0..gh - 10 {
        let bend = ((k as f32 * 0.16).sin() * 9.0) as isize;
        r.rect_px(gx + gw * 2 / 3 + bend, gy + k, 4, 1, [84, 156, 196, 255]);
    }
    for k in 0..70usize {
        let g = tile_hash(k, 31);
        let (px, py) = (gx + gw / 3 + (g % (gw as usize / 4)) as isize, gy + 3 + ((g >> 9) % 34) as isize);
        r.rect_px(px, py, 4, 5, [44, 92, 52, 255]);
        r.rect_px(px + 1, py - 2, 2, 3, [66, 124, 68, 255]);
    }
    // The town: one street of little houses, and a road across the top
    r.rect_px(gx, gy + 12, gw / 3, 3, [96, 96, 100, 255]);
    for k in 0..9isize {
        let (px, py) = (gx + 6 + k % 5 * 12, gy + 20 + k / 5 * 13);
        r.rect_px(px, py, 8, 7, OUT);
        r.rect_px(px + 1, py + 1, 6, 5, CREAM);
        r.rect_px(px, py - 2, 8, 4, [[176, 70, 58, 255], [93, 105, 121, 255], [134, 91, 54, 255]][k as usize % 3]);
    }
    // Snow on the hills, and the flags
    for (cx, cy, s) in [(gw - 30, 20, 15.0f32), (gw - 14, 30, 11.0)] {
        r.ellipse_px((gx + cx) as f32, (gy + cy) as f32, s, s * 0.6, [112, 128, 104, 255]);
        r.ellipse_px((gx + cx) as f32, (gy + cy - 3) as f32, s * 0.6, s * 0.32, WHITE);
    }
    for (k, (px, py)) in [(16isize, 52isize), (44, 60), (76, 56), (100, 64), (136, 20), (150, 58), (170, 50), (188, 62)].into_iter().enumerate() {
        r.vline_px(gx + px, gy + py - 9, gy + py, OUT);
        r.rect_px(gx + px + 1, gy + py - 9, 6, 4, if k % 3 == 1 { RED } else { HAZARD });
    }
    words(r, x + w / 2, y + h - 13, "THE VALLEY", 1, CREAM);
}

/// Planks stacked up on bearers.
fn planks(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, wood: Rgba) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16, tw * 16);
    r.tint_rect_px(x + 3, y + 30, w, 5, [14, 8, 6, 80]);
    for k in 0..4isize {
        let py = y + 24 - k * 8;
        r.rect_px(x + k * 2, py, w - k * 4, 8, OUT);
        r.rect_px(x + k * 2 + 1, py + 1, w - k * 4 - 2, 6, shade(wood, k as i16 * 7));
        r.hline_px(x + k * 2 + 4, x + w - k * 2 - 8, py + 4, shade(wood, -24));
        r.rect_px(x + w - k * 2 - 6, py + 1, 4, 6, shade(wood, 34));
    }
}

/// Swatches of paint up the wall.
fn swatches(r: &mut HiResRoom, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    let paint: Vec<Rgba> = crate::village::land::WALLS.iter().map(|w| w.1).chain(crate::village::land::ROOFS.iter().map(|r| [r.1[0], r.1[2]])).flat_map(|c| c.map(hex)).collect();
    r.rect_px(x - 3, y - 3, 12 * 15 + 5, 34, OUT);
    r.rect_px(x - 2, y - 2, 12 * 15 + 3, 32, WHITE);
    for (k, c) in paint.into_iter().enumerate() {
        r.rect_px(x + (k as isize / 2) * 15, y + (k as isize % 2) * 15, 13, 13, c);
    }
}

fn hex(s: &str) -> Rgba {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    [(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]
}

pub(super) fn build_company(render: bool) -> HiResRoom {
    let steel = [92, 120, 138, 255];
    let pal = walls([232, 224, 206, 255], steel, HAZARD, DARK);
    let ply = boards([204, 160, 104, 255]);
    let mut r = shell(render, &pal, ply);
    r.fill_floor(1, 2, 22, 23, tiles([236, 232, 222, 255], [206, 214, 218, 255])); // Fixtures and paint
    r.fill_floor(57, 2, 22, 23, slabs([150, 150, 148, 255])); // Tool store
    r.fill_floor(1, 27, 22, 22, carpet([124, 160, 150, 255], [236, 226, 198, 255])); // Show home
    r.fill_floor(57, 27, 22, 22, slabs([138, 134, 126, 255])); // Lumber
    for x in [23, 56] {
        r.draw_v_partition(x, 2, 49, &pal);
        r.carve_v_doorway(x, 15, 6, ply, &pal);
        r.carve_v_doorway(x, 36, 6, ply, &pal);
    }
    r.draw_h_partition(1, 23, 25, &pal);
    r.draw_h_partition(57, 79, 25, &pal);

    // The office: plans from end to end behind the counter
    sign(&mut r, 640, 6, "WALTS HOMES", 2, DARK, HAZARD, HAZARD);
    shelf(&mut r, 30, 4, 9, OAK, Goods::Files, 3);
    shelf(&mut r, 42, 4, 8, OAK, Goods::Files, 8);
    clock(&mut r, 52 * 16 + 8, 22, 12.0, HAZARD);
    if render {
        for (k, x) in [25isize, 28].into_iter().enumerate() {
            picture(&mut r, x * 16 + 6, 8, 40, 30, OAK, [Art::Hills, Art::Redwoods][k]);
        }
    }
    plan_counter(&mut r);
    model_valley(&mut r);
    for x in [37, 43] {
        hanging_lamp(&mut r, x * 16, 17 * 16, HAZARD);
    }
    sofa_h(&mut r, 26, 32, 6, steel, shade(steel, 26), shade(steel, -26), DARK);
    sofa_h(&mut r, 48, 32, 6, steel, shade(steel, 26), shade(steel, -26), DARK);
    round_table(&mut r, 27, 38, OAK, HAZARD, Laid::Papers);
    round_table(&mut r, 49, 38, OAK, HAZARD, Laid::Coffee);
    for x in [25, 53] {
        palm(&mut r, x, 46);
    }

    // Paint, tiles, taps and doorknobs
    sign(&mut r, 11 * 16, 4, "PAINT", 2, TEAL, HAZARD, WHITE);
    swatches(&mut r, 14 * 16 - 10, 8);
    shelf(&mut r, 2, 5, 19, WHITE, Goods::Paint, 5);
    glass_display_case(&mut r, 3, 12, 6, GOLD);
    glass_display_case(&mut r, 12, 12, 6, TEAL);
    vanity_sink(&mut r, 2, 18);
    bathtub(&mut r, 8, 18);
    toilet(&mut r, 17, 18);

    // Tools
    sign(&mut r, 68 * 16, 4, "TOOLS", 2, DARK, HAZARD, HAZARD);
    tool_wall(&mut r, 58 * 16, 4, 110, 34);
    tool_wall(&mut r, 72 * 16, 4, 100, 34);
    tool_chest(&mut r, 59, 6, RED);
    tool_chest(&mut r, 64, 6, BLUE);
    tool_chest(&mut r, 69, 6, HAZARD);
    shelf(&mut r, 62, 13, 12, STEEL, Goods::Tools, 6);
    sacks(&mut r, 59, 21, 3, [196, 192, 180, 255]);
    shelf(&mut r, 68, 21, 10, STEEL, Goods::Tins, 6);

    // A corner of a show home, with nobody allowed on the furniture
    sign(&mut r, 11 * 16, 25 * 16 + 8, "SHOW HOME", 1, TEAL, HAZARD, WHITE);
    fireplace_hearth(&mut r, 3, 25, 6);
    armchair(&mut r, 3, 33, TEAL, shade(TEAL, 28), shade(TEAL, -28));
    armchair(&mut r, 8, 33, TEAL, shade(TEAL, 28), shade(TEAL, -28));
    velvet_rope(&mut r, 2, 37, 10);
    kitchen(&mut r, 13, 29, 9, WHITE, OAK);
    bed(&mut r, 3, 41, OAK, Quilt::Stripes(TEAL, WHITE), None);
    nightstand(&mut r, 9, 42);
    palm(&mut r, 19, 45);

    // Lumber
    sign(&mut r, 68 * 16, 25 * 16 + 8, "LUMBER", 1, DARK, HAZARD, HAZARD);
    planks(&mut r, 59, 29, 8, [214, 170, 110, 255]);
    planks(&mut r, 69, 29, 9, [176, 118, 70, 255]);
    planks(&mut r, 65, 35, 12, [198, 150, 92, 255]);
    planks(&mut r, 61, 44, 9, [150, 96, 58, 255]);
    crate_barrel_stack(&mut r, 73, 41);
    crate_barrel_stack(&mut r, 75, 45);
    r
}

// ---------------------------------------------------------------------------
// Log Cabin
// ---------------------------------------------------------------------------

pub(super) const CABIN_SPOTS: Spots = [
    (0.14, 0.42, "Lying in, under the quilt"),
    (0.50, 0.44, "Watching the fire"),
    (0.86, 0.42, "Frying something in butter"),
    (0.14, 0.84, "Soaking in the tub"),
    (0.82, 0.72, "Polishing a hubcap"),
];

pub(super) fn build_cabin(render: bool) -> HiResRoom {
    let log = [176, 122, 74, 255];
    let rust = [178, 66, 44, 255];
    let pal = walls(log, [122, 78, 46, 255], [206, 154, 92, 255], rust);
    let pine = boards([190, 136, 82, 255]);
    let mut r = shell(render, &pal, pine);
    r.fill_floor(1, 28, 20, 21, slabs([152, 148, 140, 255])); // Wash room
    r.fill_floor(59, 28, 20, 21, slabs([134, 134, 136, 255])); // The shed, for the car
    r.draw_h_partition(1, 21, 26, &pal);
    r.draw_h_partition(59, 79, 26, &pal);
    r.draw_v_partition(21, 26, 49, &pal);
    r.draw_v_partition(58, 26, 49, &pal);
    r.carve_v_doorway(21, 36, 6, pine, &pal);
    r.carve_v_doorway(58, 36, 6, pine, &pal);
    if render {
        // Log walls all along the back
        for k in 0..3isize {
            r.hline_px(16, 1263, 8 + k * 9, shade(log, -26));
            r.hline_px(16, 1263, 9 + k * 9, shade(log, 16));
        }
    }

    // The hearth, a bear of a rug, and two chairs drawn up to it
    fireplace_hearth(&mut r, 35, 0, 10);
    moose(&mut r, 640, 2);
    round_rug(&mut r, 640, 260, 118.0, 66.0, &[rust, CREAM, [70, 98, 74, 255], CREAM]);
    glow(&mut r, 640, 150, 170, 110, [255, 178, 92, 255], 0.3);
    armchair(&mut r, 32, 12, rust, shade(rust, 26), shade(rust, -26));
    armchair(&mut r, 44, 12, [70, 98, 74, 255], [96, 126, 98, 255], [48, 70, 52, 255]);
    barrel(&mut r, 48, 4, None);
    shelf(&mut r, 28, 4, 6, WALNUT, Goods::Books, 2);

    // Bed one side
    window(&mut r, 14, 0, 6, OAK);
    bed(&mut r, 4, 5, WALNUT, Quilt::Patchwork, None);
    nightstand(&mut r, 2, 6);
    wardrobe(&mut r, 11, 5);
    storage_chest(&mut r, 16, 5, OAK);
    safe(&mut r, 21, 5);
    ornate_rug(&mut r, 3, 13, 11, 6, rust, CREAM, [70, 98, 74, 255], CREAM);
    shelf(&mut r, 2, 22, 9, WALNUT, Goods::Boots, 3);

    // Kitchen the other
    window(&mut r, 62, 0, 6, OAK);
    kitchen(&mut r, 56, 4, 14, [98, 122, 92, 255], OAK);
    icebox(&mut r, 73, 4, CREAM);
    table(&mut r, 60, 13, 10, OAK, rust, Laid::Dinner);
    hanging_lamp(&mut r, 65 * 16, 9 * 16, [226, 160, 70, 255]);
    shelf(&mut r, 68, 22, 10, WALNUT, Goods::Jars, 4);
    sacks(&mut r, 74, 14, 2, [206, 186, 140, 255]);

    // Wash room, and the shed: a car, and a bench for whittling
    wash_room(&mut r, 3, 30);
    shelf(&mut r, 3, 45, 8, OAK, Goods::Cloth, 5);
    palm(&mut r, 16, 45);
    tool_wall(&mut r, 62 * 16, 26 * 16 + 2, 150, 28);
    tool_chest(&mut r, 61, 30, RED);
    planks(&mut r, 68, 30, 8, log);
    round_table(&mut r, 60, 44, OAK, rust, Laid::Crafts);
    crate_barrel_stack(&mut r, 74, 46);
    garage(&mut r, "Log Cabin");
    palm(&mut r, 24, 45);
    palm(&mut r, 53, 45);
    r
}

// ---------------------------------------------------------------------------
// Garden Cottage
// ---------------------------------------------------------------------------

pub(super) const COTTAGE_SPOTS: Spots = [
    (0.13, 0.40, "Reading in the window seat"),
    (0.50, 0.46, "Pouring the tea"),
    (0.87, 0.42, "Taking a pie out of the oven"),
    (0.13, 0.84, "Plumping the pillows"),
    (0.80, 0.70, "Talking to the tomatoes"),
];

pub(super) fn build_cottage(render: bool) -> HiResRoom {
    let rose = [214, 122, 138, 255];
    let sage = [138, 172, 132, 255];
    let pal = walls([252, 240, 220, 255], sage, WHITE, rose);
    let floor = boards([214, 168, 112, 255]);
    let mut r = shell(render, &pal, floor);
    let bedroom = carpet([222, 190, 196, 255], [252, 244, 238, 255]);
    let tile = tiles([250, 248, 240, 255], [186, 210, 190, 255]);
    let sun = slabs([198, 168, 140, 255]);
    r.fill_floor(1, 2, 23, 22, carpet([176, 196, 168, 255], WHITE));
    r.fill_floor(56, 2, 23, 22, tile);
    r.fill_floor(1, 26, 23, 23, bedroom);
    r.fill_floor(56, 26, 23, 23, sun);
    r.draw_h_partition(1, 24, 24, &pal);
    r.draw_h_partition(56, 79, 24, &pal);
    r.draw_v_partition(24, 2, 49, &pal);
    r.draw_v_partition(55, 2, 49, &pal);
    for (x, y, f) in [(24, 13, floor), (55, 13, tile), (24, 35, bedroom), (55, 35, sun)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // The sitting room, through the front door: tea by the fire
    fireplace_hearth(&mut r, 36, 0, 8);
    picture(&mut r, 28 * 16, 8, 56, 32, GOLD, Art::Hills);
    picture(&mut r, 48 * 16, 8, 56, 32, GOLD, Art::Sea);
    ornate_rug(&mut r, 32, 11, 16, 12, rose, CREAM, sage, CREAM);
    sofa_h(&mut r, 36, 21, 8, rose, shade(rose, 26), shade(rose, -28), OAK);
    armchair(&mut r, 30, 12, sage, shade(sage, 24), shade(sage, -28));
    armchair(&mut r, 47, 12, sage, shade(sage, 24), shade(sage, -28));
    round_table(&mut r, 38, 13, OAK, rose, Laid::Coffee);
    grandfather_clock(&mut r, 26, 3);
    runner_carpet(&mut r, 38, 30, 4, 16, rose, CREAM);
    shelf(&mut r, 26, 32, 8, WHITE, Goods::Vases, 3);
    shelf(&mut r, 46, 32, 8, WHITE, Goods::Curios, 7);
    for (x, y) in [(27, 45), (52, 45)] {
        palm(&mut r, x, y);
    }

    // A window seat and a wall of books
    window(&mut r, 3, 0, 8, WHITE);
    window(&mut r, 14, 0, 7, WHITE);
    shelf(&mut r, 2, 4, 9, WHITE, Goods::Books, 2);
    sofa_h(&mut r, 13, 5, 8, sage, shade(sage, 26), shade(sage, -28), WHITE);
    round_rug(&mut r, 190, 230, 92.0, 48.0, &[WHITE, rose, WHITE, sage]);
    round_table(&mut r, 9, 13, OAK, rose, Laid::Papers);
    shelf(&mut r, 3, 20, 8, WHITE, Goods::Books, 9);
    globe(&mut r, 19, 19);

    // The kitchen
    window(&mut r, 65, 0, 7, WHITE);
    kitchen(&mut r, 57, 4, 15, sage, CREAM);
    icebox(&mut r, 74, 4, [250, 226, 176, 255]);
    table(&mut r, 62, 13, 12, OAK, rose, Laid::Dinner);
    hanging_lamp(&mut r, 68 * 16, 9 * 16, rose);
    shelf(&mut r, 68, 20, 10, WHITE, Goods::Jars, 6);

    // The bedroom, and a bath behind it
    bed(&mut r, 3, 29, OAK, Quilt::Hearts(rose), None);
    nightstand(&mut r, 9, 30);
    dressing_table(&mut r, 13, 29);
    wardrobe(&mut r, 19, 29);
    storage_chest(&mut r, 17, 43, [206, 160, 104, 255]);
    safe(&mut r, 21, 43);
    wash_room(&mut r, 3, 42);

    // The garage: more potting shed than garage
    flowerbed(&mut r, 58, 28, 8, 3, 3);
    flowerbed(&mut r, 69, 28, 8, 3, 8);
    produce(&mut r, 57, 43, 8, 5);
    shelf(&mut r, 69, 44, 8, OAK, Goods::Plants, 5);
    palm(&mut r, 66, 46);
    garage(&mut r, "Garden Cottage");
    r
}

// ---------------------------------------------------------------------------
// Farmhouse
// ---------------------------------------------------------------------------

pub(super) const FARMHOUSE_SPOTS: Spots = [
    (0.14, 0.42, "Falling asleep by the wireless"),
    (0.48, 0.42, "Setting the long table"),
    (0.87, 0.42, "Bottling the peaches"),
    (0.14, 0.84, "Counting sheep"),
    (0.78, 0.70, "Looking for the other boot"),
];

pub(super) fn build_farmhouse(render: bool) -> HiResRoom {
    let blue = [84, 122, 164, 255];
    let wheat = [232, 194, 112, 255];
    let pal = walls([246, 240, 224, 255], [240, 236, 226, 255], blue, blue);
    let floor = boards([176, 122, 72, 255]);
    let mut r = shell(render, &pal, floor);
    let parlour = carpet([110, 140, 170, 255], wheat);
    let tile = tiles([246, 242, 230, 255], [206, 186, 150, 255]);
    let bedroom = boards([206, 162, 108, 255]);
    let mud = slabs([150, 138, 122, 255]);
    r.fill_floor(1, 2, 22, 23, parlour);
    r.fill_floor(57, 2, 22, 23, tile);
    r.fill_floor(1, 27, 26, 22, bedroom);
    r.fill_floor(53, 27, 26, 22, mud);
    r.draw_h_partition(1, 27, 25, &pal);
    r.draw_h_partition(53, 79, 25, &pal);
    r.draw_v_partition(23, 2, 25, &pal);
    r.draw_v_partition(56, 2, 25, &pal);
    r.draw_v_partition(27, 25, 49, &pal);
    r.draw_v_partition(52, 25, 49, &pal);
    for (x, y, f) in [(23, 13, floor), (56, 13, tile), (27, 36, bedroom), (52, 36, mud)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // The big kitchen, with a table for the whole family and whoever's passing
    window(&mut r, 27, 0, 6, WHITE);
    window(&mut r, 47, 0, 6, WHITE);
    kitchen(&mut r, 32, 4, 14, WHITE, OAK);
    icebox(&mut r, 48, 4, blue);
    icebox(&mut r, 26, 4, WHITE);
    table(&mut r, 31, 13, 18, OAK, blue, Laid::Dinner);
    for x in [35, 40, 45] {
        hanging_lamp(&mut r, x * 16, 9 * 16, wheat);
    }
    round_rug(&mut r, 640, 440, 120.0, 60.0, &[blue, WHITE, wheat, WHITE]);
    shelf(&mut r, 29, 21, 7, WHITE, Goods::Bread, 4);
    shelf(&mut r, 44, 21, 7, WHITE, Goods::Jars, 5);
    palm(&mut r, 29, 45);
    palm(&mut r, 50, 45);

    // The parlour
    fireplace_hearth(&mut r, 8, 0, 8);
    picture(&mut r, 2 * 16 + 4, 6, 70, 34, OAK, Art::Hills);
    picture(&mut r, 18 * 16, 6, 56, 34, OAK, Art::Person(blue));
    sofa_h(&mut r, 8, 16, 8, blue, shade(blue, 26), shade(blue, -26), OAK);
    armchair(&mut r, 3, 10, wheat, shade(wheat, 18), shade(wheat, -40));
    armchair(&mut r, 18, 10, wheat, shade(wheat, 18), shade(wheat, -40));
    gramophone(&mut r, 2, 20);
    shelf(&mut r, 6, 22, 10, OAK, Goods::Trophies, 5);
    grandfather_clock(&mut r, 20, 20);

    // The pantry: a good summer's worth
    sign(&mut r, 68 * 16, 6, "PANTRY", 1, blue, WHITE, WHITE);
    shelf(&mut r, 58, 4, 9, OAK, Goods::Jars, 1);
    shelf(&mut r, 69, 4, 9, OAK, Goods::Tins, 2);
    produce(&mut r, 59, 12, 8, 4);
    sacks(&mut r, 71, 12, 3, [214, 196, 150, 255]);
    cask(&mut r, 74, 19);
    barrel(&mut r, 70, 20, Some([190, 60, 50, 255]));
    shelf(&mut r, 58, 21, 9, OAK, Goods::Bottles, 6);

    // Two beds in the bedroom, and somewhere to wash
    bed(&mut r, 3, 29, OAK, Quilt::Patchwork, None);
    bed(&mut r, 12, 29, OAK, Quilt::Stripes(blue, WHITE), None);
    nightstand(&mut r, 9, 30);
    wardrobe(&mut r, 19, 29);
    dressing_table(&mut r, 22, 29);
    wash_room(&mut r, 3, 42);
    storage_chest(&mut r, 13, 35, OAK);
    safe(&mut r, 2, 36);
    toy_corner(&mut r, 20, 44);

    // The barn: boots, tools, and room for the cars
    shelf(&mut r, 55, 29, 10, OAK, Goods::Boots, 2);
    tool_wall(&mut r, 67 * 16, 25 * 16 + 2, 170, 28);
    tool_chest(&mut r, 68, 30, RED);
    planks(&mut r, 69, 46, 8, OAK);
    sacks(&mut r, 56, 43, 3, [206, 180, 120, 255]);
    crate_barrel_stack(&mut r, 75, 30);
    palm(&mut r, 65, 46);
    garage(&mut r, "Farmhouse");
    r
}

// ---------------------------------------------------------------------------
// Modern House
// ---------------------------------------------------------------------------

pub(super) const MODERN_SPOTS: Spots = [
    (0.22, 0.42, "Standing back from the canvas"),
    (0.50, 0.60, "Lounging in the sunken lounge"),
    (0.86, 0.44, "Making one perfect coffee"),
    (0.14, 0.86, "Sleeping on a very low bed"),
    (0.70, 0.80, "Doing lengths"),
];

pub(super) fn build_modern(render: bool) -> HiResRoom {
    let slate = [74, 82, 96, 255];
    let coral = [232, 112, 88, 255];
    let pal = walls([240, 242, 244, 255], [206, 210, 216, 255], slate, slate);
    let pale = boards([222, 206, 182, 255]);
    let mut r = shell(render, &pal, pale);
    let studio = slabs([198, 200, 202, 255]);
    let dark = tiles([92, 98, 108, 255], [82, 88, 98, 255]);
    let deck_ = deck([176, 132, 92, 255]);
    r.fill_floor(1, 2, 21, 24, studio);
    r.fill_floor(58, 2, 21, 24, dark);
    r.fill_floor(1, 28, 21, 21, carpet([96, 106, 122, 255], [200, 206, 214, 255]));
    r.fill_floor(58, 28, 21, 21, deck_);
    r.draw_v_partition(22, 2, 49, &pal);
    r.draw_v_partition(57, 26, 49, &pal);
    r.draw_h_partition(1, 22, 26, &pal);
    r.draw_h_partition(58, 79, 26, &pal);
    for (x, y, f) in [(22, 14, studio), (22, 36, pale), (57, 36, deck_)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // Glass from wall to wall, and a lounge a step down from everything else
    for x in [25, 33, 41, 49] {
        window(&mut r, x, 0, 7, slate);
    }
    if render {
        r.lying(|r| {
            r.rect_px(26 * 16, 21 * 16, 28 * 16, 14 * 16, shade([222, 206, 182, 255], -60));
            r.rect_px(26 * 16 + 5, 21 * 16 + 5, 28 * 16 - 10, 14 * 16 - 10, [186, 192, 200, 255]);
            for k in 0..14isize {
                r.hline_px(26 * 16 + 6, 54 * 16 - 7, 21 * 16 + 14 + k * 15, [178, 184, 194, 255]);
            }
        });
    }
    round_rug(&mut r, 640, 452, 130.0, 62.0, &[coral, [244, 236, 224, 255], coral]);
    sofa_h(&mut r, 29, 23, 8, slate, shade(slate, 24), shade(slate, -22), STEEL);
    sofa_h(&mut r, 43, 23, 8, slate, shade(slate, 24), shade(slate, -22), STEEL);
    round_table(&mut r, 38, 27, WHITE, coral, Laid::Coffee);
    armchair(&mut r, 29, 30, coral, shade(coral, 22), shade(coral, -30));
    armchair(&mut r, 49, 30, coral, shade(coral, 22), shade(coral, -30));
    tv_console(&mut r, 38, 6);
    hanging_lamp(&mut r, 640, 17 * 16, coral);
    for (x, y) in [(24, 5), (53, 5), (25, 45), (53, 45)] {
        palm(&mut r, x, y);
    }

    // The garage, hung like a gallery: one good idea, several times
    for (k, x) in [3isize, 9, 15].into_iter().enumerate() {
        picture(&mut r, x * 16, 4, 66, 36, DARK, [Art::Blots(3), Art::Blots(8), Art::Blots(14)][k]);
    }
    art_easel(&mut r, 14, 7, coral);
    statue(&mut r, 18, 6, [236, 236, 232, 255], "BLOB");
    shelf(&mut r, 14, 23, 7, WHITE, Goods::Paint, 7);
    garage(&mut r, "Modern House");

    // A kitchen with nothing on the counters, open to the rest
    kitchen(&mut r, 60, 4, 14, slate, WHITE);
    fridge(&mut r, 75, 4);
    prep_island(&mut r, 62, 11, 12);
    for x in [63, 66, 69, 72] {
        bar_stool(&mut r, x, 14, coral);
        hanging_lamp(&mut r, x * 16 + 8, 8 * 16, WHITE);
    }
    table(&mut r, 62, 19, 12, WHITE, slate, Laid::Dinner);

    // A low bed, and a bath to look at
    bed(&mut r, 3, 30, DARK, Quilt::Stripes(slate, [222, 226, 230, 255]), None);
    nightstand(&mut r, 9, 31);
    wardrobe(&mut r, 14, 30);
    wardrobe(&mut r, 18, 30);
    storage_chest(&mut r, 4, 36, DARK);
    safe(&mut r, 19, 44);
    wash_room(&mut r, 3, 42);

    // The pool, under a glass roof
    pool(&mut r, 64, 30, 13, 15);
    palm(&mut r, 59, 45);
    palm(&mut r, 59, 30);
    glow(&mut r, 70 * 16, 37 * 16, 170, 150, [170, 230, 240, 255], 0.22);
    r
}

// ---------------------------------------------------------------------------
// Stone Manor
// ---------------------------------------------------------------------------

pub(super) const MANOR_SPOTS: Spots = [
    (0.13, 0.42, "Looking for a book about ladders"),
    (0.50, 0.60, "Making an entrance"),
    (0.87, 0.44, "Carving something enormous"),
    (0.13, 0.84, "Drawing the bed curtains"),
    (0.79, 0.84, "Tasting last year's cider"),
];

pub(super) fn build_manor(render: bool) -> HiResRoom {
    let wine = [120, 38, 58, 255];
    let green = [48, 84, 68, 255];
    let pal = walls([206, 196, 178, 255], [98, 62, 42, 255], GOLD, wine);
    let flags = tiles([188, 180, 166, 255], [160, 152, 140, 255]);
    let mut r = shell(render, &pal, flags);
    let library = boards([116, 70, 44, 255]);
    let dining = boards([138, 84, 50, 255]);
    let chamber = carpet([64, 78, 112, 255], GOLD);
    let cellar = slabs([122, 118, 114, 255]);
    r.fill_floor(1, 2, 22, 23, library);
    r.fill_floor(57, 2, 22, 23, dining);
    r.fill_floor(1, 27, 22, 22, chamber);
    r.fill_floor(57, 27, 22, 22, cellar);
    r.fill_floor(37, 14, 6, 35, carpet(wine, GOLD));
    r.draw_v_partition(23, 2, 49, &pal);
    r.draw_v_partition(56, 2, 49, &pal);
    r.draw_h_partition(1, 23, 25, &pal);
    r.draw_h_partition(57, 79, 25, &pal);
    for (x, y, f) in [(23, 14, library), (56, 14, dining), (23, 36, chamber), (56, 36, cellar)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // The great hall
    staircase(&mut r, 35, 2, 10, 11, [214, 206, 192, 255], wine);
    stained_glass(&mut r, 29 * 16 + 8, 2, 52, 42, 3);
    stained_glass(&mut r, 50 * 16 + 8, 2, 52, 42, 5);
    for (x, y) in [(27, 13), (51, 13), (27, 26), (51, 26), (27, 42), (51, 42)] {
        column(&mut r, x, y, [214, 206, 192, 255], GOLD);
    }
    knight(&mut r, 32, 6, wine);
    knight(&mut r, 46, 6, green);
    chandelier(&mut r, 39, 18);
    chandelier(&mut r, 39, 32);
    piano(&mut r, 28, 32);
    sofa_h(&mut r, 45, 32, 7, wine, shade(wine, 30), shade(wine, -24), GOLD);
    sofa_h(&mut r, 45, 19, 7, green, shade(green, 26), shade(green, -22), GOLD);
    armchair(&mut r, 28, 19, green, shade(green, 26), shade(green, -22));
    armchair(&mut r, 32, 19, green, shade(green, 26), shade(green, -22));
    for x in [25, 53] {
        palm(&mut r, x, 46);
    }

    // The library
    for (k, x) in [2isize, 9, 16].into_iter().enumerate() {
        bookshelf(&mut r, x, 3, 6);
        shelf(&mut r, x, 22, 6, WALNUT, Goods::Books, 3 + k);
    }
    desk(&mut r, 7, 9, 9, WALNUT, green, Desk::Lamp);
    globe(&mut r, 3, 10);
    ornate_rug(&mut r, 5, 13, 13, 6, green, CREAM, GOLD, CREAM);
    armchair(&mut r, 4, 15, wine, shade(wine, 30), shade(wine, -24));
    gramophone(&mut r, 18, 9);

    // The dining room
    fireplace_hearth(&mut r, 64, 0, 8);
    picture(&mut r, 58 * 16 + 6, 6, 76, 36, GOLD, Art::Person(wine));
    picture(&mut r, 74 * 16 - 6, 6, 76, 36, GOLD, Art::Person(green));
    table(&mut r, 59, 11, 17, WALNUT, wine, Laid::Dinner);
    chandelier(&mut r, 67, 9);
    shelf(&mut r, 60, 22, 15, WALNUT, Goods::Vases, 4);

    // The bedchamber
    bed(&mut r, 9, 28, WALNUT, Quilt::Stripes(wine, GOLD), Some(wine));
    nightstand(&mut r, 6, 30);
    nightstand(&mut r, 15, 30);
    wardrobe(&mut r, 2, 29);
    dressing_table(&mut r, 18, 29);
    storage_chest(&mut r, 10, 35, WALNUT);
    safe(&mut r, 20, 43);
    wash_room(&mut r, 3, 43);

    // The coach house, with the range and the cider along one side of it
    kitchen(&mut r, 57, 29, 8, WALNUT, [214, 206, 192, 255]);
    icebox(&mut r, 65, 29, CREAM);
    shelf(&mut r, 57, 45, 7, WALNUT, Goods::Bottles, 3);
    barrel(&mut r, 65, 46, None);
    garage(&mut r, "Stone Manor");
    r
}

#[cfg(test)]
mod tests {
    #[test]
    fn walts_board_is_on_his_counter() {
        use crate::village::land::{COUNTER_TILES, LAND_BOARD};
        let (tx, ty, tw) = COUNTER_TILES;
        assert!(LAND_BOARD.0 > tx * 16 && LAND_BOARD.0 + LAND_BOARD.2 < (tx + tw) * 16 && LAND_BOARD.1 + LAND_BOARD.3 >= ty * 16);
    }
}
