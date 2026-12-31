//! Insides of the deserted town at Granite Falls (village/ghost_town.rs). Everything's where it was
//! the night they went: supper on the tables, a film on the screen, sums on the board. Then the roofs
//! came in, and the Nephilim with them.

use super::canvas::{shade, tile_hash, HiResRoom, RoomPalette};
use super::furniture::*;
use super::pieces::{self, Art, Desk, Goods, Laid, Quilt};
use super::rooms_ruins::{bones, breach, claws, eyes_in_the_dark, fallen_boards, floor_hole, gloom, left_to_rot, limb, nest, pool, sleeper, stroke};
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [24, 17, 16, 255];
const VOID: Rgba = [9, 7, 9, 255];
const EYE: Rgba = [255, 204, 64, 255];
const SKIN: Rgba = [140, 124, 106, 255];
const RED: Rgba = [168, 60, 46, 255];
const DEEP_RED: Rgba = [112, 38, 36, 255];
const TEAL: Rgba = [95, 138, 134, 255];
const CREAM: Rgba = [220, 211, 180, 255];
const STONE: Rgba = [146, 150, 154, 255];
const OAK: Rgba = [150, 104, 62, 255];
const WALNUT: Rgba = [104, 66, 42, 255];
const CHALK: Rgba = [214, 218, 206, 255];

fn begin(render_pixels: bool, plaster: Rgba, dado: Rgba, floor: super::canvas::FloorStyle) -> (HiResRoom, RoomPalette) {
    let mut r = HiResRoom::new(render_pixels);
    let pal = pieces::walls(plaster, dado, WALNUT, DEEP_RED);
    r.build_shell(&pal, floor);
    (r, pal)
}

/// Plaster, brick and roofing come down in a heap. Nobody walks through the middle of it.
fn cave_in(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize, salt: usize) {
    r.mark_tiles(tx + 1, ty + 1, tw - 2, th - 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = ((tx * 16 + tw * 8) as f32, (ty * 16 + th * 8) as f32);
    let (rx, ry) = (tw as f32 * 8.0, th as f32 * 8.0);
    pool(r, cx, cy + 6.0, rx * 1.04, ry, [44, 38, 38, 255]);
    pool(r, cx, cy, rx * 0.92, ry * 0.86, [112, 104, 96, 255]);
    let mut bits: Vec<(f32, f32, usize)> = (0..(tw * th) as usize)
        .map(|k| {
            let h = tile_hash(k + salt, salt * 5 + k * 3);
            let (a, d) = ((h % 628) as f32 / 100.0, ((h / 628 % 100) as f32 / 100.0).sqrt());
            (cx + a.cos() * d * rx * 0.86, cy + a.sin() * d * ry * 0.8 - (1.0 - d) * 12.0, h / 7)
        })
        .collect();
    bits.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y, h) in bits {
        let (w, t) = (11.0 + (h % 12) as f32, 7.0 + (h / 12 % 7) as f32);
        let col = [[134, 84, 66, 255], [152, 146, 138, 255], [116, 70, 56, 255], [178, 170, 156, 255], [96, 92, 92, 255]][h % 5];
        r.round_rect_px((x - w / 2.0) as isize - 2, (y - t) as isize - 2, w as isize + 4, t as isize + 6, 2, OUT);
        r.rect_px((x - w / 2.0) as isize, (y - t) as isize, w as isize, t as isize, col);
        r.rect_px((x - w / 2.0) as isize, y as isize, w as isize, 3, shade(col, -34));
        r.hline_px((x - w / 2.0) as isize, (x + w / 2.0) as isize - 1, (y - t) as isize, shade(col, 26));
    }
}

/// A chair on its side.
fn tipped_chair(r: &mut HiResRoom, x: f32, y: f32, seat: Rgba) {
    r.stood_on(x - 16.0, x + 16.0, y + 9.0, 16.0);
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(x + 3.0, y + 8.0, 17.0, 7.0, [30, 24, 22, 255]);
    for (a, b) in [((-14.0, -8.0), (-15.0, 4.0)), ((10.0, -9.0), (16.0, 3.0)), ((-2.0, 6.0), (15.0, 9.0))] {
        limb(r, &[(x + a.0, y + a.1), (x + b.0, y + b.1)], 1.6, 1.4, shade(seat, -30));
    }
    r.round_rect_px(x as isize - 13, y as isize - 7, 22, 14, 3, OUT);
    r.round_rect_px(x as isize - 11, y as isize - 5, 18, 10, 2, seat);
}

/// Papers all over the floor.
fn papers(r: &mut HiResRoom, x0: isize, y0: isize, w: isize, h: isize, n: usize, salt: usize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for k in 0..n {
            let g = tile_hash(k + salt, k * 11 + salt);
            let (x, y) = (x0 + (g % w as usize) as isize, y0 + (g / w as usize % h as usize) as isize);
            r.rect_px(x + 1, y + 2, 13, 10, [30, 24, 22, 255]);
            r.rect_px(x, y, 13, 10, shade([184, 176, 152, 255], (g % 30) as i16 - 18));
            r.hline_px(x + 2, x + 9, y + 3, [108, 98, 82, 255]);
            r.hline_px(x + 2, x + 7, y + 6, [108, 98, 82, 255]);
        }
    });
}

/// One of the Nephilim sat on the floor with its back to something, knees up, seen from the front:
/// it takes six tiles by six, its feet at `(cx, y)`. It's awake.
fn sitting(r: &mut HiResRoom, cx: isize, y: isize) {
    r.mark_tiles((cx - 44) / 16, (y - 60) / 16, 6, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (cx as f32, y as f32);
    r.ellipse_px(x + 3.0, y - 4.0, 58.0, 18.0, [18, 14, 14, 255]);
    // Shoulders and chest, the head sunk between them.
    limb(r, &[(x - 30.0, y - 74.0), (x + 30.0, y - 74.0)], 17.0, 17.0, SKIN);
    limb(r, &[(x, y - 66.0), (x, y - 26.0)], 29.0, 26.0, SKIN);
    r.ellipse_px(x - 10.0, y - 68.0, 11.0, 7.0, shade(SKIN, 12));
    r.ellipse_px(x + 11.0, y - 68.0, 11.0, 7.0, shade(SKIN, 4));
    stroke(r, &[(x + 16.0, y - 80.0), (x + 4.0, y - 54.0), (x + 12.0, y - 42.0)], 1.8, 1.0, [92, 66, 58, 255]);
    for k in 0..13 {
        let a = std::f32::consts::PI * (0.95 + k as f32 * 0.09);
        stroke(r, &[(x, y - 100.0), (x + a.cos() * 24.0, y - 96.0 + a.sin() * 20.0), (x + a.cos() * 30.0, y - 74.0 + (k % 3) as f32 * 4.0)], 5.0, 1.4, [46, 40, 42, 255]);
    }
    r.ellipse_px(x, y - 98.0, 18.0, 20.0, OUT);
    r.ellipse_px(x, y - 98.0, 16.0, 18.0, shade(SKIN, -14));
    r.ellipse_px(x - 2.0, y - 101.0, 13.0, 14.0, SKIN);
    stroke(r, &[(x - 11.0, y - 104.0), (x, y - 102.0), (x + 11.0, y - 104.0)], 2.6, 2.6, shade(SKIN, -36));
    for ex in [x - 7.0, x + 6.0] {
        r.ellipse_px(ex, y - 98.0, 4.4, 3.4, OUT);
        r.ellipse_px(ex, y - 98.0, 3.0, 2.2, EYE);
        r.ellipse_px(ex, y - 98.0, 1.1, 1.8, [120, 30, 20, 255]);
    }
    stroke(r, &[(x, y - 97.0), (x + 1.0, y - 91.0)], 2.2, 3.2, shade(SKIN, 10));
    for k in 0..7 {
        let bx = x - 10.0 + k as f32 * 3.4;
        stroke(r, &[(bx, y - 86.0), (bx + (k as f32 - 3.0) * 0.8, y - 70.0 - (k % 2) as f32 * 4.0)], 3.2, 1.0, if k % 3 == 1 { [104, 98, 96, 255] } else { [46, 40, 42, 255] });
    }
    // Hide, the knees up in front, arms round them, and those feet.
    limb(r, &[(x - 24.0, y - 18.0), (x + 24.0, y - 18.0)], 13.0, 13.0, [112, 74, 44, 255]);
    for s in [-1.0f32, 1.0] {
        limb(r, &[(x + s * 22.0, y - 14.0), (x + s * 27.0, y - 48.0)], 12.0, 11.0, SKIN);
        limb(r, &[(x + s * 27.0, y - 48.0), (x + s * 21.0, y - 6.0)], 10.0, 7.0, shade(SKIN, 4));
        limb(r, &[(x + s * 20.0, y - 4.0), (x + s * 34.0, y + 1.0)], 6.5, 5.0, shade(SKIN, -8));
        limb(r, &[(x + s * 45.0, y - 70.0), (x + s * 49.0, y - 42.0), (x + s * 18.0, y - 42.0)], 9.0, 6.5, SKIN);
        stroke(r, &[(x + s * 34.0, y - 47.0), (x + s * 34.0, y - 36.0)], 3.6, 3.6, OUT);
        stroke(r, &[(x + s * 34.0, y - 46.0), (x + s * 34.0, y - 37.0)], 2.2, 2.2, [186, 134, 54, 255]);
    }
}

// ---------------------------------------------------------------------------
// Main Street
// ---------------------------------------------------------------------------

pub(super) const SHERIFF_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.46, "Reading the last thing written in the duty log"),
    (0.40, 0.22, "Going down the notices on the board"),
    (0.72, 0.52, "Putting a hand through the bent bars"),
    (0.24, 0.84, "Trying the dead radio"),
    (0.66, 0.84, "Counting the empty hooks in the gun rack"),
];

pub(super) fn build_sheriff(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [148, 156, 146, 255], [92, 100, 92, 255], pieces::boards(OAK));
    // The office, and three cells down the right.
    r.draw_h_partition(1, 47, 27, &pal);
    r.carve_h_doorway(20, 27, 6, pieces::boards(OAK), &pal);
    pieces::desk(&mut r, 6, 11, 8, WALNUT, [70, 74, 66, 255], Desk::Typewriter);
    pieces::desk(&mut r, 24, 11, 8, WALNUT, [70, 74, 66, 255], Desk::Lamp);
    pieces::shelf(&mut r, 3, 3, 7, WALNUT, Goods::Files, 3);
    pieces::shelf(&mut r, 39, 3, 7, WALNUT, Goods::Files, 9);
    pieces::flag(&mut r, 12, 3, [60, 92, 120, 255], CREAM);
    pieces::desk(&mut r, 8, 33, 9, OAK, [96, 60, 46, 255], Desk::Computer);
    locker_bank(&mut r, 28, 30, 9, [92, 104, 100, 255]);
    pieces::bars(&mut r, 49, 15, 30, (11, 7), STONE);
    bed_single(&mut r, 73, 4, [104, 110, 112, 255], [74, 80, 84, 255]);
    toilet(&mut r, 51, 4);
    pieces::bars(&mut r, 49, 29, 30, (4, 5), STONE);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // The board: faces, every one of them missing.
        r.rect_px(260, 1, 330, 30, OUT);
        r.rect_px(263, 3, 324, 26, [132, 96, 62, 255]);
        for k in 0..12isize {
            let x = 268 + k * 27;
            r.rect_px(x, 5 + (k % 3), 21, 22, [186, 178, 152, 255]);
            r.ellipse_px(x as f32 + 10.0, 13.0 + (k % 3) as f32, 5.0, 5.5, [112, 92, 76, 255]);
            r.hline_px(x + 3, x + 17, 22 + (k % 3), RED);
            r.hline_px(x + 3, x + 13, 24 + (k % 3), OUT);
        }
        // The cell door's bars, pulled wide.
        for (x, dx) in [(958.0f32, -46.0f32), (1000.0, -26.0), (1048.0, 34.0), (1080.0, 48.0)] {
            stroke(&mut r, &[(x, 236.0), (x + dx, 268.0), (x + dx * 0.6, 304.0)], 4.6, 4.6, OUT);
            stroke(&mut r, &[(x, 236.0), (x + dx, 268.0), (x + dx * 0.6, 304.0)], 3.0, 3.0, STONE);
        }
        // Days scratched up on the wall of the cell. They stop.
        for k in 0..23isize {
            r.vline_px(1010 + k * 5 + k / 5 * 5, 8, 22, [54, 48, 46, 255]);
        }
    }
    papers(&mut r, 70, 230, 600, 170, 46, 5);
    breach(&mut r, 58, 6);
    sleeper(&mut r, 960, 596, true, true);
    floor_hole(&mut r, 40, 17, 6, 6, &[(34, 40)]);
    cave_in(&mut r, 2, 41, 12, 7, 7);
    tipped_chair(&mut r, 420.0, 330.0, WALNUT);
    claws(&mut r, 520, 520, 76);
    claws(&mut r, 1180, 360, 70);
    bones(&mut r, 860, 170);
    bones(&mut r, 520, 660);
    fallen_boards(&mut r, 300, 640, 8);
    gloom(&mut r);
    r
}

pub(super) const MERCANTILE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.36, "Reading the prices, which stopped going up"),
    (0.48, 0.50, "Finding one tin of peaches"),
    (0.82, 0.30, "Listening to the stockroom"),
    (0.20, 0.86, "Stepping round the sleeper"),
    (0.76, 0.84, "Ringing up nothing on the till"),
];

pub(super) fn build_mercantile(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [170, 158, 128, 255], [104, 84, 60, 255], pieces::boards(OAK));
    r.draw_v_partition(56, 2, 27, &pal);
    r.draw_h_partition(56, 79, 27, &pal);
    r.carve_v_doorway(56, 13, 5, pieces::boards(OAK), &pal);
    r.carve_h_doorway(66, 27, 6, pieces::boards(OAK), &pal);
    for (k, (x, w)) in [(3isize, 12isize), (17, 12), (31, 12), (45, 9)].into_iter().enumerate() {
        pieces::shelf(&mut r, x, 3, w, WALNUT, [Goods::Tins, Goods::Jars, Goods::Boots, Goods::Cloth][k], k * 7 + 1);
    }
    pieces::sacks(&mut r, 6, 13, 4, [150, 132, 98, 255]);
    grocery_aisle_rack(&mut r, 20, 12, 13, 5);
    grocery_aisle_rack(&mut r, 38, 12, 12, 6);
    grocery_aisle_rack(&mut r, 20, 20, 13, 7);
    for (x, y) in [(59, 4), (63, 4), (70, 4), (75, 5), (75, 20)] {
        crate_barrel_stack(&mut r, x, y);
    }
    pieces::sacks(&mut r, 59, 20, 3, [168, 146, 108, 255]);
    service_counter_h(&mut r, 56, 36, 18, [150, 110, 70, 255], [92, 60, 38, 255], pal.trim);
    cash_register(&mut r, 62, 36);
    pieces::barrel(&mut r, 74, 43, Some([120, 60, 50, 255]));
    pieces::barrel(&mut r, 52, 43, None);
    left_to_rot(&mut r, 0.0);
    super::rooms_ruins::swept_bare(&mut r, 20, 12, 13);
    super::rooms_ruins::swept_bare(&mut r, 38, 12, 12);
    pieces::sign(&mut r, 1040, 440, "BACK IN 5 MINUTES", 2, [150, 140, 116, 255], WALNUT, DEEP_RED);
    breach(&mut r, 27, 6);
    if r.render_pixels {
        for k in 0..70usize {
            let h = tile_hash(k + 31, k * 5);
            let (x, y) = (60 + (h % 780) as isize, 420 + (h / 780 % 300) as isize);
            r.ellipse_px(x as f32, y as f32 + 3.0, 6.0, 4.0, OUT);
            r.rect_px(x - 5, y - 6, 10, 9, OUT);
            r.rect_px(x - 4, y - 5, 8, 7, [[120, 66, 48, 255], TEAL, [122, 110, 78, 255]][h % 3]);
            r.hline_px(x - 4, x + 3, y - 5, [150, 152, 148, 255]);
        }
    }
    nest(&mut r, 270.0, 560.0, 190.0, 96.0);
    sleeper(&mut r, 270, 556, false, false);
    sitting(&mut r, 1070, 380);
    cave_in(&mut r, 36, 22, 13, 8, 3);
    claws(&mut r, 560, 520, 80);
    claws(&mut r, 150, 380, 60);
    bones(&mut r, 560, 650);
    bones(&mut r, 700, 330);
    fallen_boards(&mut r, 760, 600, 12);
    gloom(&mut r);
    r
}

pub(super) const CINEMA_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.34, "Watching the screen, where nothing is on"),
    (0.50, 0.40, "Standing in the light from the roof"),
    (0.80, 0.34, "Finding a coat on the back of a seat"),
    (0.20, 0.88, "Lifting the lid of the popcorn machine"),
    (0.80, 0.88, "Taking a ticket off the roll"),
];

pub(super) fn build_cinema(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [112, 48, 50, 255], [74, 32, 36, 255], pieces::carpet([116, 44, 46, 255], [146, 98, 52, 255]));
    r.draw_h_partition(1, 79, 38, &pal);
    for x in [16, 37, 58] {
        r.carve_h_doorway(x, 38, 6, pieces::carpet([116, 44, 46, 255], [146, 98, 52, 255]), &pal);
    }
    // The stage under the screen, and the rows.
    music_stage(&mut r, 22, 3, 36, 6);
    for y in [15isize, 20, 25, 30] {
        for (x, n) in [(4isize, 13isize), (24, 13), (43, 13), (63, 13)] {
            // (Some rows were thrown.)
            if (x, y) == (24, 25) || (x, y) == (43, 25) || (x, y) == (24, 30) || (x, y) == (43, 30) || (x, y) == (63, 20) {
                continue;
            }
            r.mark_tiles(x, y, n, 2, CellState::Occupied);
            seats_along(&mut r, "theater seat", x, y * 16 + 14, n);
            if r.render_pixels {
                for k in 0..n * 16 / 24 {
                    let sx = x * 16 + 4 + k * 24;
                    r.round_rect_px(sx, y * 16, 22, 30, 5, OUT);
                    r.round_rect_px(sx + 2, y * 16 + 2, 18, 14, 4, [148, 46, 46, 255]);
                    r.round_rect_px(sx + 2, y * 16 + 15, 18, 12, 3, [116, 34, 38, 255]);
                    r.hline_px(sx + 4, sx + 17, y * 16 + 3, [184, 74, 66, 255]);
                }
            }
        }
    }
    glass_display_case(&mut r, 8, 43, 12, [196, 160, 84, 255]);
    service_counter_h(&mut r, 62, 43, 10, [150, 60, 50, 255], [96, 36, 36, 255], pal.trim);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // The screen, torn corner to corner.
        r.rect_px(300, 0, 680, 40, OUT);
        r.rect_px(306, 1, 668, 36, [178, 178, 166, 255]);
        for x in 306..974isize {
            let tear = 6 + (x - 306) * 26 / 668 + (tile_hash((x / 4) as usize, 3) % 5) as isize;
            r.vline_px(x, tear, tear + 5 + (x / 90) % 4, VOID);
        }
        for (x, s) in [(262isize, 1isize), (984, -1)] {
            for k in 0..5isize {
                let cx = x + s * k * 7;
                r.rect_px(cx, 0, 8, 96 - k * 9, OUT);
                r.rect_px(cx + 1, 0, 6, 94 - k * 9, if k % 2 == 0 { [132, 38, 40, 255] } else { [98, 28, 34, 255] });
            }
        }
        // Daylight through the roof, straight down the middle aisle.
        for y in 40..520isize {
            let half = 40 + y / 4;
            r.tint_rect_px(640 - half, y, half * 2, 1, [206, 214, 190, 26]);
            r.tint_rect_px(640 - half / 2, y, half, 1, [220, 226, 200, 22]);
        }
    }
    // Two of them have the best seats in the house.
    nest(&mut r, 640.0, 450.0, 200.0, 92.0);
    sleeper(&mut r, 640, 446, false, true);
    sitting(&mut r, 1110, 392);
    floor_hole(&mut r, 46, 11, 7, 4, &[(40, 30)]);
    for (x, y) in [(330.0, 560.0), (900.0, 540.0), (760.0, 330.0)] {
        tipped_chair(&mut r, x, y, [148, 46, 46, 255]);
    }
    claws(&mut r, 430, 330, 70);
    bones(&mut r, 250, 210);
    bones(&mut r, 900, 660);
    // Popcorn, forty years old.
    if r.render_pixels {
        for k in 0..80usize {
            let h = tile_hash(k + 7, k * 17);
            r.ellipse_px(330.0 + (h % 230) as f32, 664.0 + (h / 230 % 70) as f32, 2.6, 2.2, [206, 196, 158, 255]);
        }
    }
    gloom(&mut r);
    r
}

pub(super) const DINER_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.42, "Taking a stool at the counter"),
    (0.52, 0.26, "Reading the specials"),
    (0.86, 0.24, "Opening the cold store, and closing it"),
    (0.20, 0.88, "Sliding into a booth"),
    (0.72, 0.88, "Picking a song on the dead jukebox"),
];

pub(super) fn build_diner(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [130, 164, 158, 255], [156, 62, 50, 255], pieces::tiles([196, 192, 178, 255], [96, 58, 54, 255]));
    r.draw_v_partition(60, 2, 24, &pal);
    r.draw_h_partition(60, 79, 24, &pal);
    r.carve_v_doorway(60, 13, 5, pieces::tiles([196, 192, 178, 255], [96, 58, 54, 255]), &pal);
    pieces::kitchen(&mut r, 62, 3, 11, [124, 134, 134, 255], [176, 176, 168, 255]);
    pieces::icebox(&mut r, 75, 3, [186, 188, 182, 255]);
    prep_island(&mut r, 65, 14, 8);
    // The counter and its stools.
    espresso_station(&mut r, 6, 4);
    pastry_case(&mut r, 14, 4, 9);
    kitchen_sink(&mut r, 44, 4);
    fridge(&mut r, 50, 4);
    service_counter_h(&mut r, 5, 12, 42, [186, 190, 188, 255], RED, STONE);
    cash_register(&mut r, 41, 12);
    for x in (7..46isize).step_by(5) {
        if x != 22 && x != 27 {
            bar_stool(&mut r, x, 15, RED);
        }
    }
    for x in [4isize, 16, 48, 60, 70] {
        diner_booth(&mut r, x, 36, RED, [150, 110, 80, 255]);
    }
    pieces::jukebox(&mut r, 74, 27);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // The board over the grill. Somebody's chalked the last special out.
        r.rect_px(420, 1, 220, 30, OUT);
        r.rect_px(423, 3, 214, 26, [38, 44, 42, 255]);
        pieces::words(&mut r, 530, 6, "TODAY", 2, CHALK);
        r.rect_px(470, 21, 120, 5, [96, 100, 94, 255]);
        // Plates on the counter, knives and forks still by them.
        for k in 0..7isize {
            let x = 110 + k * 78;
            r.ellipse_px(x as f32, 203.0, 11.0, 5.5, OUT);
            r.ellipse_px(x as f32, 202.0, 9.5, 4.2, [204, 200, 186, 255]);
            r.ellipse_px(x as f32, 202.0, 5.0, 2.2, [104, 88, 62, 255]);
        }
    }
    breach(&mut r, 41, 7);
    cave_in(&mut r, 20, 17, 13, 9, 11);
    sleeper(&mut r, 750, 470, true, false);
    sitting(&mut r, 1040, 550);
    nest(&mut r, 1060.0, 330.0, 80.0, 34.0);
    claws(&mut r, 620, 560, 80);
    claws(&mut r, 870, 330, 76);
    bones(&mut r, 1080, 306);
    bones(&mut r, 420, 660);
    bones(&mut r, 90, 330);
    tipped_chair(&mut r, 560.0, 300.0, RED);
    fallen_boards(&mut r, 330, 480, 4);
    gloom(&mut r);
    r
}

pub(super) const COURTHOUSE_SPOTS: [(f32, f32, &str); 5] = [
    (0.50, 0.32, "Standing before the bench"),
    (0.20, 0.52, "Sitting where the jury sat"),
    (0.84, 0.40, "Reading the list of the missing"),
    (0.20, 0.88, "Looking up at the stopped clock"),
    (0.80, 0.88, "Tracing the granite, where fingers dug in"),
];

pub(super) fn build_courthouse(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [168, 166, 156, 255], [96, 70, 48, 255], pieces::slabs([150, 152, 150, 255]));
    r.draw_h_partition(1, 79, 38, &pal);
    r.carve_h_doorway(12, 38, 6, pieces::slabs([150, 152, 150, 255]), &pal);
    r.carve_h_doorway(36, 38, 8, pieces::slabs([150, 152, 150, 255]), &pal);
    r.carve_h_doorway(64, 38, 6, pieces::slabs([150, 152, 150, 255]), &pal);
    // The judge's bench, up on its step, and the flags.
    ornate_rug(&mut r, 28, 9, 24, 12, DEEP_RED, [150, 116, 60, 255], [128, 48, 44, 255], CREAM);
    service_counter_h(&mut r, 30, 6, 20, [128, 82, 50, 255], [92, 56, 36, 255], pal.trim);
    pieces::flag(&mut r, 26, 3, [60, 92, 120, 255], CREAM);
    pieces::flag(&mut r, 52, 3, [150, 60, 50, 255], CREAM);
    // The jury's two rows and the public's.
    for y in [8isize, 13] {
        pieces::pew(&mut r, 4, y, 13);
    }
    for (x, y) in [(20isize, 24isize), (44, 24), (20, 29), (44, 34)] {
        pieces::pew(&mut r, x, y, 15);
    }
    pieces::shelf(&mut r, 62, 3, 14, WALNUT, Goods::Books, 13);
    pieces::desk(&mut r, 64, 11, 9, WALNUT, DEEP_RED, Desk::Typewriter);
    for x in [5isize, 24, 53, 72] {
        pieces::column(&mut r, x, 42, STONE, CREAM);
    }
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // Four hundred and twelve names, in small chalk.
        r.rect_px(1000, 420, 210, 130, OUT);
        r.rect_px(1004, 424, 202, 122, [40, 46, 44, 255]);
        pieces::words(&mut r, 1105, 430, "MISSING", 3, CHALK);
        for row in 0..12isize {
            for col in 0..4isize {
                let long = 22 + (tile_hash(row as usize, col as usize) % 18) as isize;
                r.rect_px(1012 + col * 48, 452 + row * 8, long, 2, [156, 162, 152, 255]);
            }
        }
    }
    r.mark_tiles(62, 27, 14, 7, CellState::Occupied);
    breach(&mut r, 19, 6);
    // The clock came down through the ceiling and stands on its edge in the floor.
    r.mark_tiles(35, 14, 9, 7, CellState::Occupied);
    if r.render_pixels {
        let (x, y) = (636.0f32, 276.0f32);
        pool(&mut r, x, y + 56.0, 92.0, 20.0, [86, 82, 78, 255]);
        r.ellipse_px(x, y, 68.0, 68.0, OUT);
        r.ellipse_px(x, y, 65.0, 65.0, [148, 112, 58, 255]);
        r.ellipse_px(x, y, 57.0, 57.0, OUT);
        r.ellipse_px(x, y, 55.0, 55.0, [204, 196, 168, 255]);
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            stroke(&mut r, &[(x + a.cos() * 45.0, y + a.sin() * 45.0), (x + a.cos() * 51.0, y + a.sin() * 51.0)], 2.2, 2.2, OUT);
        }
        stroke(&mut r, &[(x, y), (x + 28.0, y + 3.0)], 3.4, 2.0, OUT);
        stroke(&mut r, &[(x, y), (x + 36.0, y - 21.0)], 2.4, 1.4, DEEP_RED);
        r.ellipse_px(x, y, 5.0, 5.0, OUT);
        for (a, b, c) in [((-50.0, -20.0), (-14.0, 8.0), (-22.0, 50.0)), ((-14.0, 8.0), (20.0, 30.0), (30.0, 48.0))] {
            stroke(&mut r, &[(x + a.0, y + a.1), (x + b.0, y + b.1), (x + c.0, y + c.1)], 1.4, 1.0, [60, 50, 44, 255]);
        }
        for k in 0..58isize {
            // Sunk in to the slabs at its foot.
            let w = 60 - (k - 29) * (k - 29) / 20;
            if k > 44 {
                r.hline_px(x as isize - w, x as isize + w, y as isize + k + 4, [104, 102, 98, 255]);
            }
        }
    }
    // The one on the jury's floor isn't asleep.
    sleeper(&mut r, 190, 410, false, true);
    floor_hole(&mut r, 45, 41, 7, 5, &[(40, 38)]);
    claws(&mut r, 880, 330, 80);
    claws(&mut r, 420, 180, 60);
    bones(&mut r, 560, 670);
    bones(&mut r, 900, 120);
    papers(&mut r, 860, 250, 330, 120, 26, 9);
    fallen_boards(&mut r, 160, 640, 13);
    gloom(&mut r);
    r
}

pub(super) const MOTEL_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.44, "Checking under a bed, and wishing they hadn't"),
    (0.50, 0.44, "Turning on a tap that only coughs"),
    (0.84, 0.44, "Reading a postcard nobody sent"),
    (0.18, 0.84, "Looking for a name in the guest book"),
    (0.74, 0.84, "Taking the key to Number 7"),
];

pub(super) fn build_motel(render_pixels: bool) -> HiResRoom {
    let floor = || pieces::carpet([112, 96, 74, 255], [140, 118, 84, 255]);
    let (mut r, pal) = begin(render_pixels, [160, 168, 146, 255], [106, 118, 102, 255], floor());
    r.draw_h_partition(1, 79, 26, &pal);
    r.draw_v_partition(26, 2, 26, &pal);
    r.draw_v_partition(53, 2, 26, &pal);
    for x in [11isize, 37, 64] {
        r.carve_h_doorway(x, 26, 6, floor(), &pal);
    }
    pieces::bed(&mut r, 3, 5, WALNUT, Quilt::Stripes([160, 96, 62, 255], CREAM), None);
    tv_console(&mut r, 17, 3);
    nightstand(&mut r, 9, 4);
    pieces::bed(&mut r, 30, 5, WALNUT, Quilt::Stripes([96, 122, 118, 255], CREAM), None);
    bathtub(&mut r, 45, 4);
    vanity_sink(&mut r, 40, 3);
    pieces::bed(&mut r, 72, 5, WALNUT, Quilt::Patchwork, None);
    wardrobe(&mut r, 56, 3);
    armchair(&mut r, 57, 14, [140, 86, 60, 255], [170, 110, 78, 255], [98, 58, 42, 255]);
    service_counter_h(&mut r, 6, 34, 15, [142, 102, 64, 255], TEAL, pal.trim);
    potted_plant(&mut r, 3, 30, true);
    pieces::shelf(&mut r, 27, 28, 9, WALNUT, Goods::Boxes, 21);
    left_to_rot(&mut r, 0.0);
    for (x, s) in [(192isize, "5"), (640, "6"), (1120, "7")] {
        pieces::sign(&mut r, x, 434, s, 2, CREAM, WALNUT, DEEP_RED);
    }
    if r.render_pixels {
        pieces::picture(&mut r, 170, 4, 44, 26, WALNUT, Art::Hills);
        pieces::picture(&mut r, 1000, 6, 44, 24, WALNUT, Art::Redwoods);
        // Under the first bed.
        eyes_in_the_dark(&mut r, 66, 170);
    }
    // They've knocked two of the rooms into one.
    breach(&mut r, 36, 4);
    r.mark_tiles(53, 8, 1, 9, CellState::Ground);
    if r.render_pixels {
        for y in 128..280isize {
            let bite = (tile_hash((y / 6) as usize, 4) % 9) as isize;
            r.rect_px(848 - bite, y, 16 + bite * 2, 1, [78, 68, 56, 255]);
        }
    }
    sleeper(&mut r, 1010, 344, false, false);
    nest(&mut r, 800.0, 590.0, 200.0, 92.0);
    sleeper(&mut r, 800, 586, true, true);
    cave_in(&mut r, 28, 13, 12, 8, 17);
    floor_hole(&mut r, 14, 15, 7, 5, &[(38, 38)]);
    claws(&mut r, 480, 480, 76);
    claws(&mut r, 1180, 480, 70);
    bones(&mut r, 420, 650);
    bones(&mut r, 1080, 620);
    tipped_chair(&mut r, 330.0, 560.0, TEAL);
    fallen_boards(&mut r, 90, 640, 6);
    gloom(&mut r);
    r
}

pub(super) const GAS_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.34, "Looking over a car nobody came back for"),
    (0.50, 0.44, "Kicking an empty oil can"),
    (0.80, 0.30, "Reading an old road map"),
    (0.20, 0.86, "Peering down the inspection pit"),
    (0.80, 0.84, "Trying the pay phone"),
];

pub(super) fn build_gas(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [172, 168, 152, 255], [150, 62, 50, 255], pieces::slabs([128, 126, 120, 255]));
    r.draw_v_partition(52, 2, 48, &pal);
    r.carve_v_doorway(52, 14, 6, pieces::slabs([128, 126, 120, 255]), &pal);
    r.carve_v_doorway(52, 34, 6, pieces::slabs([128, 126, 120, 255]), &pal);
    pieces::car(&mut r, 6, 12, [122, 78, 56, 255], false);
    pieces::car(&mut r, 32, 32, [92, 112, 116, 255], true);
    pieces::tool_chest(&mut r, 24, 4, RED);
    pieces::tyres(&mut r, 32, 5, 4);
    pieces::tyres(&mut r, 45, 5, 3);
    pieces::barrel(&mut r, 3, 5, None);
    pieces::barrel(&mut r, 6, 4, None);
    pieces::shelf(&mut r, 56, 3, 9, [130, 134, 130, 255], Goods::Tins, 31);
    pieces::shelf(&mut r, 68, 3, 9, [130, 134, 130, 255], Goods::Bottles, 37);
    service_counter_h(&mut r, 60, 13, 14, [146, 146, 138, 255], RED, STONE);
    cash_register(&mut r, 66, 13);
    pieces::icebox(&mut r, 74, 26, [168, 62, 50, 255]);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        pieces::tool_wall(&mut r, 130, 2, 220, 28);
        // Oil, black and still.
        pool(&mut r, 420.0, 330.0, 120.0, 40.0, [30, 28, 32, 255]);
        pool(&mut r, 410.0, 326.0, 60.0, 16.0, [54, 52, 66, 255]);
        pool(&mut r, 1100.0, 480.0, 90.0, 30.0, [34, 32, 34, 255]);
    }
    breach(&mut r, 36, 7);
    // The inspection pit, and who lives in it.
    floor_hole(&mut r, 8, 29, 6, 14, &[(26, 60), (44, 150)]);
    sleeper(&mut r, 1040, 590, false, true);
    cave_in(&mut r, 60, 22, 11, 7, 23);
    sitting(&mut r, 330, 660);
    claws(&mut r, 640, 480, 80);
    claws(&mut r, 180, 300, 60);
    bones(&mut r, 560, 690);
    bones(&mut r, 870, 330);
    bones(&mut r, 640, 180);
    tipped_chair(&mut r, 900.0, 430.0, RED);
    fallen_boards(&mut r, 480, 420, 27);
    gloom(&mut r);
    r
}

// ---------------------------------------------------------------------------
// Quarry Street
// ---------------------------------------------------------------------------

pub(super) const NINE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.36, "Looking at the family, in their frame"),
    (0.50, 0.44, "Sitting down to a supper gone to dust"),
    (0.82, 0.38, "Winding a music box one turn"),
    (0.20, 0.86, "Keeping very still by the sofa"),
    (0.80, 0.86, "Closing a suitcase that was never taken"),
];

pub(super) fn build_nine(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [176, 156, 122, 255], [120, 92, 66, 255], pieces::boards(OAK));
    r.draw_h_partition(1, 79, 26, &pal);
    r.draw_v_partition(28, 2, 26, &pal);
    r.draw_v_partition(56, 2, 26, &pal);
    for x in [10isize, 39, 66] {
        r.carve_h_doorway(x, 26, 6, pieces::boards(OAK), &pal);
    }
    // Kitchen, dining room, a child's room; the parlour runs along the front.
    pieces::kitchen(&mut r, 3, 3, 12, [148, 160, 140, 255], [176, 160, 130, 255]);
    pieces::icebox(&mut r, 23, 3, CREAM);
    ornate_rug(&mut r, 33, 8, 19, 13, [92, 62, 74, 255], [168, 130, 72, 255], [120, 78, 84, 255], CREAM);
    pieces::table(&mut r, 36, 12, 12, WALNUT, [122, 62, 52, 255], Laid::Dinner);
    grandfather_clock(&mut r, 30, 3);
    pieces::shelf(&mut r, 44, 3, 10, WALNUT, Goods::Vases, 41);
    bed_single(&mut r, 74, 4, [176, 112, 120, 255], [134, 78, 90, 255]);
    pieces::toy_corner(&mut r, 59, 5);
    pieces::shelf(&mut r, 64, 3, 7, WALNUT, Goods::Toys, 43);
    sofa_h(&mut r, 4, 31, 10, [104, 122, 92, 255], [130, 148, 114, 255], [72, 88, 66, 255], [178, 140, 84, 255]);
    pieces::gramophone(&mut r, 72, 30);
    bookshelf(&mut r, 58, 29, 8);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        for (k, x) in [90isize, 150, 210].into_iter().enumerate() {
            pieces::picture(&mut r, x, 420, 40, 30, WALNUT, Art::Person([[146, 96, 70, 255], [96, 120, 118, 255], [170, 130, 80, 255]][k]));
        }
        // Heights pencilled up the door frame, a year at a time.
        for k in 0..7isize {
            r.hline_px(880, 892, 130 - k * 11, [64, 52, 46, 255]);
        }
    }
    breach(&mut r, 62, 5);
    // It came in through the front, and hasn't gone.
    nest(&mut r, 640.0, 590.0, 190.0, 90.0);
    sleeper(&mut r, 640, 560, true, true);
    cave_in(&mut r, 62, 14, 13, 8, 29);
    floor_hole(&mut r, 8, 15, 7, 5, &[(40, 40)]);
    claws(&mut r, 420, 470, 80);
    claws(&mut r, 960, 500, 74);
    bones(&mut r, 1080, 620);
    bones(&mut r, 180, 640);
    tipped_chair(&mut r, 560.0, 330.0, [122, 62, 52, 255]);
    fallen_boards(&mut r, 1000, 560, 9);
    fallen_boards(&mut r, 330, 640, 16);
    gloom(&mut r);
    r
}

pub(super) const TWELVE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.34, "Reading a diary to its last page"),
    (0.50, 0.40, "Testing the boards nailed over the window"),
    (0.82, 0.38, "Counting tins, stacked for a siege"),
    (0.20, 0.86, "Looking at the marks round the lock"),
    (0.78, 0.86, "Blowing the dust off a radio"),
];

pub(super) fn build_twelve(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [150, 134, 128, 255], [94, 76, 74, 255], pieces::boards(WALNUT));
    r.draw_v_partition(34, 2, 30, &pal);
    r.carve_v_doorway(34, 19, 6, pieces::boards(WALNUT), &pal);
    r.draw_h_partition(34, 79, 30, &pal);
    r.carve_h_doorway(54, 30, 7, pieces::boards(WALNUT), &pal);
    // Whoever lived here saw it coming: everything's against the doors.
    pieces::bed(&mut r, 4, 5, WALNUT, Quilt::Patchwork, None);
    wardrobe(&mut r, 14, 3);
    pieces::desk(&mut r, 21, 6, 8, OAK, [88, 66, 60, 255], Desk::Lamp);
    for (x, s) in [(37isize, 51usize), (50, 53), (63, 57)] {
        pieces::shelf(&mut r, x, 3, 11, OAK, Goods::Tins, s);
    }
    for (x, y) in [(74, 10), (74, 15), (70, 10), (37, 24)] {
        crate_barrel_stack(&mut r, x, y);
    }
    pieces::table(&mut r, 48, 13, 9, OAK, [96, 72, 60, 255], Laid::Papers);
    armchair(&mut r, 62, 36, [104, 70, 74, 255], [134, 92, 94, 255], [72, 46, 52, 255]);
    tv_console(&mut r, 70, 33);
    crate_barrel_stack(&mut r, 28, 44);
    crate_barrel_stack(&mut r, 49, 44);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // The window, boarded from the inside.
        r.rect_px(200, 0, 96, 31, OUT);
        r.rect_px(204, 2, 88, 27, VOID);
        eyes_in_the_dark(&mut r, 238, 13);
        for (a, b) in [((196.0, 6.0), (302.0, 14.0)), ((194.0, 20.0), (300.0, 9.0)), ((198.0, 27.0), (304.0, 22.0))] {
            stroke(&mut r, &[a, b], 5.0, 5.0, OUT);
            stroke(&mut r, &[a, b], 3.4, 3.4, [128, 96, 62, 255]);
        }
        // What they wrote on the wall, over and over.
        for x in [650isize, 790] {
            pieces::words(&mut r, x, 484, "DONT LOOK UP", 2, [140, 30, 26, 255]);
        }
    }
    // They needn't have minded the doors: it came through the roof.
    breach(&mut r, 58, 6);
    cave_in(&mut r, 57, 19, 14, 9, 33);
    sleeper(&mut r, 260, 600, false, true);
    floor_hole(&mut r, 19, 16, 8, 6, &[(48, 44)]);
    claws(&mut r, 640, 380, 80);
    claws(&mut r, 420, 200, 70);
    claws(&mut r, 140, 330, 70);
    bones(&mut r, 640, 660);
    bones(&mut r, 1090, 640);
    papers(&mut r, 330, 100, 170, 160, 18, 13);
    tipped_chair(&mut r, 860.0, 330.0, [96, 72, 60, 255]);
    fallen_boards(&mut r, 880, 600, 7);
    gloom(&mut r);
    r
}

pub(super) const CHURCH_SPOTS: [(f32, f32, &str); 5] = [
    (0.50, 0.38, "Standing in the coloured light"),
    (0.20, 0.30, "Lighting a stub of candle"),
    (0.80, 0.30, "Pressing one key of the organ"),
    (0.20, 0.88, "Reading the last hymn up on the board"),
    (0.80, 0.88, "Ringing the fallen bell, very softly"),
];

pub(super) fn build_church(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = begin(render_pixels, [184, 176, 154, 255], [108, 76, 50, 255], pieces::boards(OAK));
    runner_carpet(&mut r, 37, 9, 6, 38, DEEP_RED, [150, 116, 60, 255]);
    church_altar(&mut r, 33, 5, 14);
    pipe_organ(&mut r, 62, 0, 13);
    pieces::statue(&mut r, 12, 6, STONE, "HOPE");
    for (x, y) in [(6isize, 14isize), (6, 20), (6, 38), (48, 20), (57, 14), (48, 38), (20, 26)] {
        pieces::pew(&mut r, x, y, 14);
    }
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        pieces::stained_glass(&mut r, 640, 1, 60, 30, 5);
        pieces::stained_glass(&mut r, 330, 2, 34, 28, 9);
        // What's left of the colours, thrown down the aisle.
        for (k, c) in [[214, 84, 60, 40], [232, 190, 80, 40], [90, 170, 160, 40], [214, 84, 60, 34], [120, 130, 200, 38]].into_iter().enumerate() {
            let k = k as isize;
            for y in 0..46isize {
                r.tint_rect_px(566 + k * 34 - y / 3 + (k % 2) * 6, 170 + y + (k * 37) % 60, 30, 1, c);
            }
        }
        // The hymn board.
        r.rect_px(120, 1, 70, 30, OUT);
        r.rect_px(123, 3, 64, 26, WALNUT);
        pieces::words(&mut r, 155, 7, "412", 3, CREAM);
    }
    breach(&mut r, 50, 8);
    // The steeple's point, come down through the roof and into the floor.
    r.mark_tiles(56, 24, 10, 6, CellState::Occupied);
    if r.render_pixels {
        let (x, y) = (970.0f32, 420.0f32);
        pool(&mut r, x, y + 44.0, 104.0, 30.0, [70, 58, 50, 255]);
        for k in 0..190isize {
            let half = 6 + (190 - k) * 46 / 190;
            let (cx, yy) = (x as isize + (190 - k) / 5, y as isize - 140 + k);
            // (Torn off short at the top.)
            if k < 6 + (tile_hash(3, 7) % 8) as isize {
                for x in (cx - half..cx + half).filter(|&x| (tile_hash((x / 9) as usize, 5) % 14) as isize <= k) {
                    r.vline_px(x, yy - 2, yy, OUT);
                }
                continue;
            }
            r.hline_px(cx - half - 3, cx + half + 3, yy, OUT);
            let c = if k % 9 == 0 { [40, 58, 60, 255] } else { [66, 94, 94, 255] };
            r.hline_px(cx - half, cx + half, yy, shade(c, -16));
            r.hline_px(cx - half, cx + half / 4, yy, c);
            r.hline_px(cx - half, cx - half + 4, yy, shade(c, 26));
        }
        for k in 0..9 {
            let bx = x - 60.0 + k as f32 * 15.0;
            stroke(&mut r, &[(bx, y + 54.0), (bx - 8.0 + (k % 3) as f32 * 9.0, y + 30.0)], 4.0, 1.6, OUT);
            stroke(&mut r, &[(bx, y + 54.0), (bx - 8.0 + (k % 3) as f32 * 9.0, y + 31.0)], 2.4, 0.8, [146, 116, 78, 255]);
        }
    }
    // The bell.
    r.mark_tiles(68, 40, 6, 5, CellState::Occupied);
    if r.render_pixels {
        r.ellipse_px(1142.0, 712.0, 54.0, 14.0, [26, 20, 18, 255]);
        limb(&mut r, &[(1110.0, 688.0), (1160.0, 676.0)], 34.0, 22.0, [168, 126, 58, 255]);
        r.ellipse_px(1104.0, 690.0, 14.0, 36.0, OUT);
        r.ellipse_px(1104.0, 690.0, 11.0, 32.0, [44, 34, 26, 255]);
        stroke(&mut r, &[(1104.0, 690.0), (1092.0, 706.0)], 4.0, 6.0, [84, 78, 74, 255]);
    }
    // One in the aisle, one in the front pews.
    sleeper(&mut r, 640, 560, false, false);
    sitting(&mut r, 400, 330);
    nest(&mut r, 250.0, 510.0, 180.0, 60.0);
    claws(&mut r, 800, 480, 80);
    claws(&mut r, 1130, 330, 76);
    bones(&mut r, 220, 490);
    bones(&mut r, 480, 690);
    bones(&mut r, 760, 210);
    fallen_boards(&mut r, 860, 640, 18);
    gloom(&mut r);
    r
}

pub(super) const SCHOOL_SPOTS: [(f32, f32, &str); 5] = [
    (0.24, 0.28, "Finishing the sum on the board"),
    (0.50, 0.46, "Fitting into a very small desk"),
    (0.82, 0.32, "Turning the globe to find here"),
    (0.20, 0.88, "Reading the names over the coat hooks"),
    (0.80, 0.88, "Not waking the pupil at the back"),
];

pub(super) fn build_school(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = begin(render_pixels, [172, 172, 140, 255], [104, 116, 92, 255], pieces::boards(OAK));
    r.draw_v_partition(55, 2, 34, &pal);
    r.carve_v_doorway(55, 22, 6, pieces::boards(OAK), &pal);
    r.draw_h_partition(1, 79, 36, &pal);
    r.carve_h_doorway(20, 36, 7, pieces::boards(OAK), &pal);
    r.carve_h_doorway(63, 36, 7, pieces::boards(OAK), &pal);
    pieces::desk(&mut r, 24, 5, 9, WALNUT, [96, 70, 50, 255], Desk::Lamp);
    pieces::pupils(&mut r, 4, 13, 4, 3, [176, 110, 60, 255]);
    pieces::pupils(&mut r, 32, 13, 4, 2, [176, 110, 60, 255]);
    pieces::globe(&mut r, 58, 5);
    pieces::shelf(&mut r, 63, 3, 13, WALNUT, Goods::Books, 61);
    pieces::toy_corner(&mut r, 69, 12);
    locker_bank(&mut r, 4, 39, 12, TEAL);
    locker_bank(&mut r, 46, 39, 12, TEAL);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        r.rect_px(240, 0, 480, 31, OUT);
        r.rect_px(244, 2, 472, 26, [44, 62, 52, 255]);
        r.rect_px(244, 27, 472, 3, [134, 98, 62, 255]);
        pieces::words(&mut r, 330, 6, "6 X 7", 3, CHALK);
        r.rect_px(382, 10, 14, 3, CHALK);
        r.rect_px(382, 16, 14, 3, CHALK);
        // And under it, in a hand far too big to hold chalk: a tall man over small houses.
        stroke(&mut r, &[(560.0, 4.0), (560.0, 18.0), (552.0, 27.0)], 1.6, 1.4, CHALK);
        stroke(&mut r, &[(560.0, 18.0), (568.0, 27.0)], 1.4, 1.4, CHALK);
        stroke(&mut r, &[(546.0, 14.0), (560.0, 9.0), (574.0, 14.0)], 1.4, 1.4, CHALK);
        for k in 0..5isize {
            let x = 590 + k * 22;
            r.rect_px(x, 21, 9, 6, CHALK);
            r.rect_px(x + 2, 18, 5, 3, CHALK);
        }
        // Coat hooks, and the coats still on them.
        for k in 0..9isize {
            let x = 470 + k * 30;
            let c = [[150, 62, 52, 255], [92, 118, 128, 255], [168, 140, 76, 255], [104, 112, 78, 255]][(k % 4) as usize];
            if k != 4 && k != 7 {
                r.rect_px(x, 592, 18, 30, OUT);
                r.rect_px(x + 2, 594, 14, 26, shade(c, -30));
                r.vline_px(x + 9, 596, 618, OUT);
            }
        }
    }
    breach(&mut r, 45, 6);
    sleeper(&mut r, 730, 470, true, true);
    sitting(&mut r, 1190, 500);
    cave_in(&mut r, 56, 26, 11, 7, 37);
    floor_hole(&mut r, 34, 41, 8, 4, &[(48, 28)]);
    claws(&mut r, 560, 420, 60);
    claws(&mut r, 1010, 300, 74);
    bones(&mut r, 300, 680);
    bones(&mut r, 960, 690);
    papers(&mut r, 70, 440, 480, 110, 34, 17);
    papers(&mut r, 920, 150, 240, 160, 16, 21);
    tipped_chair(&mut r, 420.0, 520.0, [176, 110, 60, 255]);
    fallen_boards(&mut r, 1070, 640, 5);
    gloom(&mut r);
    r
}
