//! Inside the keeper's house by the light on North Ridge (village/coast.rs): a kitchen with the sea
//! in its window, the foot of the tower with its stair and clockwork, and a watch room with the
//! coast laid out on the chart table. The keepers have gone home, but it has been kept.

use super::canvas::{shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use super::rooms_ruins::{limb, stroke};
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [30, 28, 38, 255];
const NAVY: Rgba = [44, 68, 104, 255];
const NAVY_LT: Rgba = [78, 108, 148, 255];
const NAVY_DK: Rgba = [28, 44, 72, 255];
const WHITE: Rgba = [244, 242, 232, 255];
const RED: Rgba = [192, 62, 54, 255];
const YELLOW: Rgba = [236, 188, 70, 255];
const BRASS: Rgba = [206, 158, 72, 255];
const BRASS_LT: Rgba = [246, 214, 130, 255];
const BRASS_DK: Rgba = [138, 98, 44, 255];
const GLASS: Rgba = [150, 206, 204, 255];
const GLASS_LT: Rgba = [222, 248, 240, 255];
const GLASS_DK: Rgba = [84, 148, 156, 255];
const IRON: Rgba = [84, 90, 104, 255];
const PINE: Rgba = [150, 108, 70, 255];
const PAPER: Rgba = [236, 224, 188, 255];

/// A window on the sea: sky, the line of it, and swell coming in. Light falls in on the floor.
fn sea_window(r: &mut HiResRoom, tx: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let (x0, w) = (tx * 16, tw * 16);
    r.rect_px(x0, 1, w, 30, OUT);
    for x in 2..w - 2 {
        for y in 3..28isize {
            let swell = ((x as f32 * 0.16 + y as f32 * 1.9).sin() > 0.72) as i16;
            let col = match y {
                3..=8 => [170, 206, 224, 255],
                9..=14 => [206, 226, 228, 255],
                15 => [96, 146, 170, 255],
                _ => shade([64, 124, 152, 255], swell * 34 - (y as i16 - 15)),
            };
            r.set_px(x0 + x, y, col);
        }
    }
    // A sail a long way out.
    let sx = x0 + w * 5 / 8;
    for k in 0..6isize {
        r.hline_px(sx - k / 2, sx, 9 + k, WHITE);
    }
    r.hline_px(sx - 4, sx + 2, 15, OUT);
    for x in (0..w).step_by((w / (tw / 3).max(1)) as usize) {
        r.rect_px(x0 + x, 1, 4, 30, WHITE);
        r.vline_px(x0 + x + 3, 2, 29, shade(WHITE, -46));
    }
    r.rect_px(x0, 12, w, 2, WHITE);
    r.rect_px(x0 - 3, 27, w + 6, 5, OUT);
    r.rect_px(x0 - 2, 28, w + 4, 3, WHITE);
    for dy in 0..92isize {
        r.tint_rect_px(x0 + dy / 3, 33 + dy, w, 1, [232, 246, 250, ((92 - dy) * 52 / 92) as u8]);
    }
}

/// The foot of the iron stair up the tower, seen from over it: wedges winding up out of the dark.
pub(super) fn spiral_stair(r: &mut HiResRoom, cx: f32, cy: f32, rad: f32) {
    let t = (rad / 16.0).ceil() as isize;
    r.mark_tiles(cx as isize / 16 - t + 1, cy as isize / 16 - t + 1, t * 2 - 1, t * 2 - 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(cx + 5.0, cy + 8.0, rad + 6.0, rad + 5.0, [70, 74, 86, 255]);
    r.ellipse_px(cx, cy, rad + 4.0, rad + 4.0, OUT);
    const STEPS: f32 = 18.0;
    for y in -(rad as isize)..=rad as isize {
        for x in -(rad as isize)..=rad as isize {
            let d = ((x * x + y * y) as f32).sqrt();
            if d > rad {
                continue;
            }
            // Winding up anticlockwise from the bottom.
            let a = ((x as f32).atan2(y as f32) / std::f32::consts::TAU).rem_euclid(1.0) * STEPS;
            let (k, f) = (a.floor(), a.fract());
            let across = f * d * std::f32::consts::TAU / STEPS;
            let col = if d > rad - 4.0 {
                BRASS
            } else if across < 1.8 {
                OUT
            } else if across < 4.4 {
                shade(IRON, (k * 5.0) as i16 + 20)
            } else if (x * 2 + y).rem_euclid(9) < 2 && (x - y * 2).rem_euclid(9) < 2 {
                // Pierced, like all iron treads.
                shade(IRON, (k * 5.0) as i16 - 70)
            } else {
                shade(IRON, (k * 5.6) as i16 - 46)
            };
            r.set_px(cx as isize + x, cy as isize + y, col);
        }
    }
    r.ellipse_px(cx, cy, 14.0, 14.0, OUT);
    r.ellipse_px(cx, cy, 12.0, 12.0, BRASS);
    r.ellipse_px(cx - 3.0, cy - 4.0, 6.0, 5.0, BRASS_LT);
}

pub(super) fn gear(r: &mut HiResRoom, cx: f32, cy: f32, rad: f32) {
    for k in 0..(rad * 0.9) as usize {
        let a = k as f32 / (rad * 0.9).floor() * std::f32::consts::TAU;
        r.ellipse_px(cx + a.cos() * rad, cy + a.sin() * rad, 2.6, 2.6, OUT);
        r.ellipse_px(cx + a.cos() * rad, cy + a.sin() * rad, 1.6, 1.6, BRASS_LT);
    }
    r.ellipse_px(cx, cy, rad, rad, OUT);
    r.ellipse_px(cx, cy, rad - 1.5, rad - 1.5, BRASS);
    r.ellipse_px(cx, cy, rad * 0.62, rad * 0.62, BRASS_DK);
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU + rad;
        stroke(r, &[(cx, cy), (cx + a.cos() * rad * 0.66, cy + a.sin() * rad * 0.66)], 1.8, 1.8, BRASS);
    }
    r.ellipse_px(cx, cy, 3.0, 3.0, OUT);
}

/// The clockwork that turns the light, in its glass-fronted case, the weights on their chains.
pub(super) fn clockwork(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 46);
    r.tint_rect_px(x + 6, y + 78, 80, 9, [12, 12, 20, 70]);
    r.round_rect_px(x, y, 80, 80, 4, OUT);
    r.rect_px(x + 3, y + 3, 74, 74, [116, 70, 48, 255]);
    r.rect_px(x + 3, y + 3, 74, 3, [160, 104, 70, 255]);
    r.rect_px(x + 7, y + 9, 66, 52, OUT);
    r.rect_px(x + 9, y + 11, 62, 48, [52, 46, 52, 255]);
    for (dx, dy, rad) in [(24.0f32, 28.0f32, 13.0f32), (46.0, 24.0, 9.0), (54.0, 42.0, 11.0), (35.0, 45.0, 7.0)] {
        gear(r, x as f32 + dx, y as f32 + dy, rad);
    }
    for k in 0..12isize {
        r.rect_px(x + 66, y + 12 + k * 3, 2, 2, BRASS_LT);
    }
    r.rect_px(x + 62, y + 46, 9, 13, OUT);
    r.rect_px(x + 63, y + 47, 7, 11, IRON);
    for k in 0..9isize {
        r.set_px(x + 12 + k, y + 24 - k, WHITE);
        r.set_px(x + 13 + k, y + 24 - k, WHITE);
    }
    // The crank to wind it by.
    r.rect_px(x + 34, y + 65, 12, 8, OUT);
    r.rect_px(x + 36, y + 66, 8, 5, BRASS);
    limb(r, &[((x + 44) as f32, (y + 69) as f32), ((x + 60) as f32, (y + 72) as f32)], 2.0, 2.0, BRASS);
}

/// The first lens, taken down when a lighter one went up: a beehive of glass rings in brass.
fn great_lens(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, foot) = (tx * 16 + 48, ty * 16 + 42);
    r.ellipse_px(cx as f32 + 7.0, foot as f32 + 2.0, 50.0, 14.0, [58, 56, 62, 255]);
    // What light there is in the room, gathered and thrown on the floor.
    for k in 0..52isize {
        r.tint_rect_px(cx - 60 - k, foot + 6 + k / 2, 120 + k * 2, 1, [220, 250, 236, (46 - k * 46 / 52) as u8]);
    }
    r.ellipse_px(cx as f32, foot as f32 - 4.0, 46.0, 13.0, OUT);
    r.ellipse_px(cx as f32, foot as f32 - 6.0, 44.0, 11.0, BRASS_DK);
    r.ellipse_px(cx as f32, foot as f32 - 9.0, 40.0, 9.0, BRASS);
    let (top, bot) = (foot - 116, foot - 12);
    let mid = (top + bot) / 2;
    let half = |y: isize| {
        let v = (y - mid) as f32 / 60.0;
        (40.0 * (1.0 - v * v * 0.72).max(0.0).sqrt()) as isize
    };
    for y in top..=bot {
        let h = half(y);
        r.hline_px(cx - h - 2, cx + h + 2, y, OUT);
        for x in -h..=h {
            let across = x as f32 / h.max(1) as f32;
            let ring = (y - top) % 9;
            let lit = 1.0 - (across + 0.35).abs();
            let col = if ring == 0 {
                BRASS_DK
            } else if ring < 3 {
                if lit > 0.5 { [250, 255, 250, 255] } else { GLASS_LT }
            } else if ring < 6 {
                if lit > 0.62 { GLASS_LT } else { GLASS }
            } else {
                GLASS_DK
            };
            r.set_px(cx + x, y, col);
        }
    }
    // The bull's-eye.
    for (k, c) in [(23.0f32, OUT), (21.0, GLASS_LT), (18.0, GLASS_DK), (15.5, GLASS), (12.0, GLASS_LT), (8.0, GLASS), (5.0, [255, 255, 250, 255])] {
        r.ellipse_px(cx as f32, mid as f32, k * 0.92, k, c);
    }
    for f in [-1.0f32, -0.52, 0.52, 1.0] {
        for y in top..=bot {
            let x = cx + (half(y) as f32 * f) as isize;
            r.rect_px(x - 1, y, 3, 1, BRASS);
            r.set_px(x + 2, y, BRASS_DK);
        }
    }
    r.rect_px(cx - 17, top - 7, 34, 8, OUT);
    r.rect_px(cx - 15, top - 5, 30, 4, BRASS);
    r.hline_px(cx - 14, cx + 6, top - 5, BRASS_LT);
}

/// The whole coast on a table, with a pair of brass dividers walking down it.
pub(super) fn chart_table(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 12, 5, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 6, y + 74, 190, 10, [12, 12, 20, 76]);
    for lx in [x + 6, x + 176] {
        r.rect_px(lx, y + 58, 11, 22, OUT);
        r.rect_px(lx + 2, y + 58, 7, 20, shade(PINE, -34));
    }
    r.round_rect_px(x, y, 192, 66, 4, OUT);
    r.rect_px(x + 2, y + 2, 188, 54, PINE);
    r.hline_px(x + 3, x + 188, y + 2, shade(PINE, 30));
    r.rect_px(x + 2, y + 57, 188, 7, shade(PINE, -30));
    r.rect_px(x + 12, y + 6, 164, 46, OUT);
    r.rect_px(x + 13, y + 7, 162, 44, PAPER);
    let mut last = 0isize;
    for k in 0..162isize {
        let u = k as f32 / 162.0;
        let shore = 26.0 + (u * 9.0).sin() * 4.0 + (u * 23.0).sin() * 2.4 + if u < 0.12 { (0.12 - u) * 60.0 } else { 0.0 };
        let s = (shore as isize).clamp(8, 40);
        r.vline_px(x + 13 + k, y + 7 + s, y + 50, [152, 194, 206, 255]);
        r.vline_px(x + 13 + k, y + 7 + s + 4, y + 50, [128, 176, 196, 255]);
        r.vline_px(x + 13 + k, y + 7 + s.min(last), y + 7 + s.max(last), [96, 74, 60, 255]);
        last = s;
        if k % 11 < 5 {
            r.set_px(x + 13 + k, y + 44 - (u * 5.0) as isize, RED);
        }
    }
    // The compass rose.
    let (cx, cy) = ((x + 150) as f32, (y + 42) as f32);
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        let long = if k % 2 == 0 { 8.0 } else { 4.6 };
        stroke(r, &[(cx, cy), (cx + a.cos() * long, cy + a.sin() * long)], 1.4, 0.6, if k == 6 { RED } else { NAVY });
    }
    stroke(r, &[((x + 62) as f32, (y + 10) as f32), ((x + 52) as f32, (y + 36) as f32)], 2.2, 1.0, OUT);
    stroke(r, &[((x + 62) as f32, (y + 10) as f32), ((x + 74) as f32, (y + 34) as f32)], 2.2, 1.0, OUT);
    stroke(r, &[((x + 62) as f32, (y + 10) as f32), ((x + 52) as f32, (y + 36) as f32)], 1.2, 0.6, BRASS_LT);
    stroke(r, &[((x + 62) as f32, (y + 10) as f32), ((x + 74) as f32, (y + 34) as f32)], 1.2, 0.6, BRASS);
    // A lamp to read it by, lit.
    let (lx, ly) = ((x + 180) as f32, (y + 16) as f32);
    for k in (0..6).rev() {
        let rad = 14.0 + k as f32 * 11.0;
        for dy in -(rad as isize)..rad as isize {
            let half = (rad * rad - (dy * dy) as f32).max(0.0).sqrt() as isize;
            r.tint_rect_px(lx as isize - half, ly as isize + dy, half * 2, 1, [255, 214, 130, 13]);
        }
    }
    r.ellipse_px(lx, ly + 7.0, 8.0, 5.0, OUT);
    r.ellipse_px(lx, ly + 6.0, 6.0, 3.6, BRASS);
    r.round_rect_px(lx as isize - 6, ly as isize - 14, 12, 20, 5, OUT);
    r.round_rect_px(lx as isize - 4, ly as isize - 12, 8, 16, 3, [255, 236, 170, 255]);
}

/// Signal flags on a line, each its own pattern.
fn flags(r: &mut HiResRoom, x0: isize, y: isize, n: isize) {
    if !r.render_pixels {
        return;
    }
    r.hline_px(x0 - 6, x0 + n * 22, y, OUT);
    for k in 0..n {
        let (x, sway) = (x0 + k * 22, (k % 3) - 1);
        let (a, b) = [(RED, WHITE), (NAVY, WHITE), (YELLOW, NAVY), (WHITE, RED), (YELLOW, RED), (NAVY, YELLOW)][(k % 6) as usize];
        r.rect_px(x, y + 1, 18, 15, OUT);
        for dy in 0..13isize {
            for dx in 0..16isize {
                let on = match k % 5 {
                    0 => (dx - 8).abs() < 2 || (dy - 6).abs() < 2,
                    1 => (3..13).contains(&dx) && (3..10).contains(&dy),
                    2 => dx > 7,
                    3 => dx * 13 > dy * 16,
                    _ => (dx / 4 + dy / 4) % 2 == 0,
                };
                r.set_px(x + 1 + dx, y + 2 + dy + (dx / 8) * sway.max(0), if on { b } else { a });
            }
        }
    }
}

/// Oilskins on a peg, the sou'wester over them.
fn oilskin(r: &mut HiResRoom, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    let (fx, fy) = (x as f32, y as f32);
    limb(r, &[(fx - 7.0, fy + 12.0), (fx - 10.0, fy + 32.0)], 4.0, 4.0, YELLOW);
    limb(r, &[(fx + 7.0, fy + 12.0), (fx + 10.0, fy + 32.0)], 4.0, 4.0, YELLOW);
    limb(r, &[(fx, fy + 12.0), (fx, fy + 36.0)], 8.0, 11.0, YELLOW);
    r.vline_px(x, y + 10, y + 46, shade(YELLOW, -60));
    for k in 0..3isize {
        r.rect_px(x + 2, y + 16 + k * 9, 2, 3, OUT);
    }
    r.ellipse_px(fx, fy + 2.0, 12.0, 6.0, OUT);
    r.ellipse_px(fx, fy + 1.0, 10.0, 4.4, YELLOW);
    r.ellipse_px(fx, fy - 2.0, 6.0, 4.4, shade(YELLOW, 16));
}

fn lifebuoy(r: &mut HiResRoom, cx: f32, cy: f32) {
    if !r.render_pixels {
        return;
    }
    for a in 0..80 {
        let t = a as f32 / 80.0 * std::f32::consts::TAU;
        r.ellipse_px(cx + t.cos() * 10.0, cy + t.sin() * 10.0, 5.6, 5.6, OUT);
    }
    for a in 0..80 {
        let t = a as f32 / 80.0 * std::f32::consts::TAU;
        r.ellipse_px(cx + t.cos() * 10.0, cy + t.sin() * 10.0, 4.0, 4.0, if a / 10 % 2 == 0 { RED } else { WHITE });
    }
}

/// Rope, coiled down flat the way it should be.
fn coil(r: &mut HiResRoom, cx: f32, cy: f32) {
    r.mark_tiles(cx as isize / 16 - 1, cy as isize / 16 - 1, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(cx + 3.0, cy + 4.0, 30.0, 19.0, [64, 58, 58, 255]);
    r.ellipse_px(cx, cy, 30.0, 19.0, OUT);
    for k in 0..6 {
        let s = 28.0 - k as f32 * 4.4;
        r.ellipse_px(cx, cy, s, s * 0.62, if k % 2 == 0 { [204, 174, 120, 255] } else { [150, 120, 80, 255] });
    }
    r.ellipse_px(cx, cy, 3.0, 2.0, OUT);
}

/// Somebody's whole life at sea, in a box at the foot of the bed.
pub(super) fn sea_chest(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 4, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 4, y + 30, 62, 7, [12, 12, 20, 70]);
    r.round_rect_px(x, y, 64, 34, 4, OUT);
    r.rect_px(x + 2, y + 2, 60, 13, NAVY_LT);
    r.rect_px(x + 2, y + 17, 60, 15, NAVY);
    for bx in [x + 8, x + 50] {
        r.rect_px(bx, y + 2, 6, 30, BRASS);
        r.vline_px(bx + 5, y + 2, y + 31, BRASS_DK);
    }
    r.ellipse_px((x + 32) as f32, (y + 24) as f32, 5.0, 5.0, WHITE);
    r.ellipse_px((x + 32) as f32, (y + 24) as f32, 3.0, 3.0, NAVY);
    r.rect_px(x + 27, y + 13, 10, 6, BRASS);
}

/// A ship in a bottle.
pub(super) fn bottled_ship(r: &mut HiResRoom, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    r.round_rect_px(x, y, 38, 17, 7, OUT);
    r.round_rect_px(x + 2, y + 2, 34, 13, 5, [178, 216, 222, 255]);
    r.rect_px(x + 38, y + 5, 9, 7, OUT);
    r.rect_px(x + 38, y + 6, 6, 5, [178, 216, 222, 255]);
    r.rect_px(x + 43, y + 6, 4, 5, PINE);
    r.rect_px(x + 5, y + 11, 28, 4, NAVY_LT);
    r.rect_px(x + 11, y + 9, 16, 3, [110, 64, 44, 255]);
    for k in [14isize, 19, 24] {
        r.rect_px(x + k - 2, y + 4, 4, 5, WHITE);
        r.vline_px(x + k, y + 3, y + 9, OUT);
    }
}

pub(super) const KEEPERS_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.30, "Putting the kettle on in the keeper's kitchen"),
    (0.50, 0.34, "Watching the boats go by from the parlour"),
    (0.80, 0.40, "Winding the clockwork that turns the light"),
    (0.24, 0.72, "Reading sixty years of the keeper's log"),
    (0.75, 0.86, "Following the whole coast along the chart"),
];

pub(super) fn build_keepers_house(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: OUT,
        wall_top: [96, 112, 130, 255],
        plaster: [226, 226, 216, 255],
        plaster_hi: [246, 246, 238, 255],
        wainscot_top: [120, 152, 176, 255],
        wainscot_mid: [84, 116, 146, 255],
        wainscot_dk: [54, 78, 108, 255],
        trim: BRASS,
        mat_main: NAVY,
        mat_trim: WHITE,
    };
    let deck = FloorStyle::DeckPlanks { a: [196, 158, 112, 255], b: [182, 144, 100, 255], seam: [124, 92, 62, 255] };
    let boards = FloorStyle::Hardwood { a: [178, 136, 94, 255], b: [162, 122, 82, 255], grain: [122, 88, 58, 255] };
    let tile = FloorStyle::CheckeredTile { a: [240, 240, 232, 255], b: [150, 176, 192, 255], grout: [104, 122, 138, 255] };
    let stone = FloorStyle::StoneTile { base: [146, 148, 154, 255], hi: [172, 174, 180, 255], lo: [116, 118, 126, 255], grout: [88, 90, 100, 255] };

    r.build_shell(&pal, deck);
    r.fill_floor(1, 2, 24, 22, tile);
    r.fill_floor(55, 2, 24, 22, stone);
    r.fill_floor(1, 26, 39, 22, boards);
    // The door mat again, over the boards.
    for (d, c) in [(0isize, OUT), (2, NAVY), (5, WHITE), (6, NAVY), (8, NAVY_LT), (9, NAVY)] {
        r.rect_px(596 + d, 738 + d, 88 - d * 2, 28 - d * 2, c);
    }

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 44, &pal);
    r.carve_v_doorway(25, 13, 5, deck, &pal);
    r.carve_v_doorway(54, 13, 5, stone, &pal);
    r.carve_h_doorway(11, 24, 5, boards, &pal);
    r.carve_h_doorway(31, 24, 5, deck, &pal);
    r.carve_h_doorway(43, 24, 5, deck, &pal);
    r.carve_h_doorway(70, 24, 5, stone, &pal);
    r.carve_v_doorway(40, 34, 5, boards, &pal);

    // The kitchen, the sea over the sink.
    sea_window(&mut r, 8, 9);
    kitchen_stove(&mut r, 3, 4);
    kitchen_sink(&mut r, 10, 4);
    fridge(&mut r, 20, 4);
    banquet_table(&mut r, 6, 13, 10, 4, PINE, [226, 232, 230, 255], true);
    potted_plant(&mut r, 22, 20, false);

    // The parlour.
    sea_window(&mut r, 28, 7);
    fireplace_hearth(&mut r, 38, 0, 6);
    ornate_rug(&mut r, 31, 9, 19, 10, NAVY, BRASS, NAVY_LT, WHITE);
    sofa_h(&mut r, 36, 11, 8, [78, 104, 128, 255], [112, 140, 164, 255], [50, 70, 94, 255], RED);
    armchair(&mut r, 29, 13, RED, shade(RED, 28), shade(RED, -44));
    armchair(&mut r, 49, 13, RED, shade(RED, 28), shade(RED, -44));
    wall_painting(&mut r, 46, 0, 5, 1);
    bottled_ship(&mut r, 640 - 24, 14);
    // The brass telescope in the window.
    r.mark_tiles(29, 5, 3, 3, CellState::Occupied);
    if r.render_pixels {
        for (dx, dy) in [(-18.0f32, 42.0f32), (17.0, 44.0), (1.0, 52.0)] {
            stroke(&mut r, &[(486.0, 78.0), (486.0 + dx, 78.0 + dy)], 3.2, 2.4, OUT);
            stroke(&mut r, &[(486.0, 78.0), (486.0 + dx, 78.0 + dy)], 1.6, 1.2, PINE);
        }
        limb(&mut r, &[(468.0, 94.0), (512.0, 56.0)], 5.0, 8.0, BRASS);
    }

    // The foot of the tower.
    spiral_stair(&mut r, 1172.0, 128.0, 74.0);
    clockwork(&mut r, 57, 5);
    crate_barrel_stack(&mut r, 56, 20);
    if r.render_pixels {
        // Cans of oil from before the electric came, still polished.
        for (k, x) in [1012isize, 1034, 1056].into_iter().enumerate() {
            let y = 62 + (k as isize % 2) * 3;
            r.round_rect_px(x, y, 18, 26, 4, OUT);
            r.round_rect_px(x + 2, y + 2, 14, 22, 3, BRASS);
            r.vline_px(x + 5, y + 5, y + 20, BRASS_LT);
            r.rect_px(x + 6, y - 5, 6, 7, OUT);
            r.rect_px(x + 7, y - 4, 4, 5, BRASS_DK);
        }
    }
    r.mark_tiles(63, 4, 5, 2, CellState::Occupied);

    // Where the keeper slept, and wrote it all down.
    bed_king(&mut r, 8, 29, [70, 104, 140, 255], [222, 206, 160, 255]);
    nightstand(&mut r, 6, 29);
    sea_chest(&mut r, 10, 38);
    bookshelf(&mut r, 20, 28, 9);
    office_desk(&mut r, 24, 38, false);
    if r.render_pixels {
        // The log, open at the last page.
        let (x, y) = (24 * 16 + 22, 38 * 16 + 8);
        r.rect_px(x, y, 34, 20, OUT);
        r.rect_px(x + 1, y + 1, 15, 17, WHITE);
        r.rect_px(x + 18, y + 1, 15, 17, WHITE);
        for k in 0..5isize {
            r.hline_px(x + 3, x + 13 - (k % 2) * 3, y + 4 + k * 3, NAVY_LT);
            if k < 2 {
                r.hline_px(x + 20, x + 29 - k * 4, y + 4 + k * 3, NAVY_LT);
            }
        }
    }
    grandfather_clock(&mut r, 35, 28);
    wardrobe(&mut r, 3, 42);
    potted_plant(&mut r, 36, 44, true);

    // The watch room.
    chart_table(&mut r, 48, 33);
    great_lens(&mut r, 66, 37);
    flags(&mut r, 790, 388, 13);
    for x in [1204isize, 1236] {
        oilskin(&mut r, x, 392);
    }
    lifebuoy(&mut r, 1096.0, 402.0);
    coil(&mut r, 1214.0, 688.0);
    coil(&mut r, 1190.0, 736.0);
    crate_barrel_stack(&mut r, 43, 43);
    bookshelf(&mut r, 57, 43, 8);
    if r.render_pixels {
        // Boots by the door, sand still in them.
        for x in [1190isize, 1206, 1230, 1246] {
            r.round_rect_px(x, 440, 13, 22, 4, OUT);
            r.rect_px(x + 2, 442, 8, 16, YELLOW);
            r.rect_px(x + 2, 455, 10, 5, shade(YELLOW, -50));
        }
        for k in 0..60usize {
            let h = tile_hash(k + 9, k * 5 + 2);
            r.set_px(1180 + (h % 90) as isize, 460 + (h / 97 % 12) as isize, [226, 202, 150, 255]);
        }
        let _ = NAVY_DK;
    }
    r
}
