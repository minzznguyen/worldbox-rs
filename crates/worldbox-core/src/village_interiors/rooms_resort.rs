//! Insides of Cold Crown, the abandoned ski resort (village/ski_resort.rs). Furnished as they were
//! on the last day of the season, then frozen: rimed, drifted with snow, hung with ice, and slept in
//! by the Nephilim, who have gone white with the cold.

use super::canvas::{blend, shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use super::rooms_ruins::{bones, claws, eyes_in_the_dark, fallen_boards, floor_hole, gloom, limb, nest, pool, rails_h, sleeper, stroke, swept_bare};
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [20, 20, 30, 255];
const VOID: Rgba = [8, 9, 16, 255];
const WHITE: Rgba = [240, 246, 254, 255];
const BLUE: Rgba = [164, 188, 224, 255];
const ICE: Rgba = [156, 210, 238, 255];
const DEEP: Rgba = [70, 118, 166, 255];
const RED: Rgba = [186, 50, 56, 255];
const YELLOW: Rgba = [226, 172, 60, 255];
const TEAL: Rgba = [52, 144, 150, 255];
const STEEL: Rgba = [120, 128, 146, 255];
const PINE: Rgba = [112, 76, 50, 255];
const CREAM: Rgba = [232, 220, 188, 255];
const SKIS: [Rgba; 6] = [RED, YELLOW, TEAL, [62, 104, 190, 255], [146, 84, 176, 255], [226, 112, 54, 255]];

fn pine() -> FloorStyle {
    FloorStyle::Hardwood { a: [168, 122, 80, 255], b: [150, 106, 68, 255], grain: [118, 82, 54, 255] }
}

fn slab() -> FloorStyle {
    FloorStyle::StoneTile { base: [134, 138, 148, 255], hi: [158, 162, 172, 255], lo: [104, 108, 120, 255], grout: [78, 82, 96, 255] }
}

fn start(render_pixels: bool, floor: FloorStyle) -> (HiResRoom, RoomPalette) {
    let pal = RoomPalette {
        outline: OUT,
        wall_top: [74, 58, 50, 255],
        plaster: [134, 98, 68, 255],
        plaster_hi: [160, 122, 86, 255],
        wainscot_top: [112, 80, 56, 255],
        wainscot_mid: [90, 62, 46, 255],
        wainscot_dk: [56, 40, 34, 255],
        trim: [176, 60, 56, 255],
        mat_main: [48, 78, 116, 255],
        mat_trim: [214, 206, 186, 255],
    };
    let mut r = HiResRoom::new(render_pixels);
    r.build_shell(&pal, floor);
    (r, pal)
}

pub(super) fn soft(x: usize, y: usize, cell: usize, salt: usize) -> f32 {
    let (cx, cy) = (x / cell, y / cell);
    let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
    let n = |a: usize, b: usize| (tile_hash(a + salt, b + salt * 3) & 255) as f32 / 255.0;
    let top = n(cx, cy) + (n(cx + 1, cy) - n(cx, cy)) * fx;
    let low = n(cx, cy + 1) + (n(cx + 1, cy + 1) - n(cx, cy + 1)) * fx;
    top + (low - top) * fy
}

/// A winter with the doors open: the colour gone cold, and rime creeping in from the walls.
fn frozen(r: &mut HiResRoom) {
    if !r.render_pixels {
        return;
    }
    let (w, h) = (super::INTERIOR_W, super::INTERIOR_H);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let c = r.px[i];
            let grey = c[0] as f32 * 0.35 + c[1] as f32 * 0.45 + c[2] as f32 * 0.2;
            let cold = [(grey * 0.86) as u8, (grey * 0.98) as u8, (grey * 1.2).min(255.0) as u8, 255];
            let mut out = blend(c, cold, 0.42);
            let dim = 0.72 + 0.16 * (soft(x, y, 64, 3) * 0.6 + soft(x, y, 22, 7) * 0.4);
            for k in 0..3 {
                out[k] = (out[k] as f32 * dim) as u8;
            }
            let edge = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / 16.0;
            let rime = soft(x, y, 38, 11) + 0.45 * soft(x, y, 9, 13) - 0.15 * edge;
            if rime > 0.56 {
                let deep = ((rime - 0.56) * 5.0).min(1.0);
                let speck = tile_hash(x / 2, y / 2) % 100 < 45 + (deep * 55.0) as usize;
                if speck {
                    out = blend(out, if deep > 0.7 { WHITE } else { BLUE }, 0.35 + 0.5 * deep);
                }
            }
            r.px[i] = out;
        }
    }
}

/// Snow blown in and lying. Walked through.
fn drift(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32) {
    pool(r, cx + 2.0, cy + 5.0, rx, ry, [132, 156, 198, 255]);
    pool(r, cx, cy, rx * 0.95, ry * 0.92, [214, 226, 244, 255]);
    pool(r, cx - rx * 0.08, cy - ry * 0.12, rx * 0.72, ry * 0.62, WHITE);
}

/// Melted and frozen again: a sheet of ice on the floor.
fn sheet_ice(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32) {
    pool(r, cx, cy, rx, ry, [120, 172, 206, 255]);
    pool(r, cx, cy, rx * 0.9, ry * 0.86, ICE);
    if r.render_pixels {
        for k in 0..5 {
            let x = cx + (k as f32 - 2.0) * rx * 0.3;
            stroke(r, &[(x, cy - ry * 0.3), (x + rx * 0.16, cy - ry * 0.02)], 1.4, 0.8, WHITE);
        }
    }
}

/// Ice hanging from the top of the back wall.
fn icicles(r: &mut HiResRoom, tx: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let mut x = tx * 16;
    while x < (tx + tw) * 16 {
        let h = tile_hash(x as usize, 41);
        let (wide, long) = (5 + (h % 5) as isize, 14 + (h / 7 % 40) as isize);
        for y in 0..long {
            let w = (wide * (long - y) / long).max(1);
            r.rect_px(x + (wide - w) / 2 - 1, y, w + 2, 1, [62, 92, 134, 255]);
            r.rect_px(x + (wide - w) / 2, y, w, 1, if w > 3 { ICE } else { WHITE });
        }
        x += wide + 3 + (h / 300 % 16) as isize;
    }
}

/// The back wall burst in, the mountain showing white behind it, and the snow it let in.
fn burst(r: &mut HiResRoom, tx: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let (x0, w) = (tx * 16, tw * 16);
    for x in 0..w {
        let bite = (tile_hash((x / 6) as usize, tx as usize) % 9) as isize;
        r.vline_px(x0 + x, bite, 31, OUT);
        r.vline_px(x0 + x, bite + 2, 31, [150, 186, 226, 255]);
        let ridge = 13 + ((x as f32 * 0.09 + tx as f32).sin() * 5.0 + (x as f32 * 0.31).sin() * 2.0) as isize;
        r.vline_px(x0 + x, ridge.max(bite + 2), 31, WHITE);
        if (x / 9) % 4 == 1 {
            r.vline_px(x0 + x, 22 - x % 9, 31, [58, 88, 98, 255]);
        }
    }
    for dy in 0..210isize {
        let fade = ((210 - dy) as u32 * 58 / 210) as u8;
        r.tint_rect_px(x0 + dy / 3 - dy / 14, 32 + dy, w + dy / 7, 1, [206, 226, 255, fade]);
    }
    drift(r, x0 as f32 + w as f32 * 0.5, 62.0, w as f32 * 0.62, 34.0);
}

/// One of them, asleep in the cold long enough to have gone the colour of it.
fn frosted(r: &mut HiResRoom, cx: isize, cy: isize, turned: bool, watching: bool) {
    let before = if r.render_pixels { r.px.clone() } else { Vec::new() };
    sleeper(r, cx, cy, turned, watching);
    if !r.render_pixels {
        return;
    }
    let w = super::INTERIOR_W;
    for (i, old) in before.iter().enumerate() {
        let c = r.px[i];
        if c == *old {
            continue;
        }
        let (red, blue) = (c[0] as f32, c[2] as f32);
        let grey = red * 0.3 + c[1] as f32 * 0.5 + blue * 0.2;
        let bright = c[0] > 200 && c[1] > 150;
        // Eyes and bronze keep their colour; hide does, mostly.
        if bright || grey < 27.0 || red - blue > 54.0 {
            continue;
        }
        r.px[i] = if (red - blue).abs() < 12.0 {
            [(132.0 + grey) as u8, (152.0 + grey * 0.9) as u8, (182.0 + grey * 0.6) as u8, 255]
        } else {
            [(grey * 0.88) as u8, (grey * 1.04) as u8, (grey * 1.34).min(255.0) as u8, 255]
        };
        if tile_hash(i % w / 3, i / w / 3) % 9 == 0 {
            r.px[i] = blend(r.px[i], WHITE, 0.5);
        }
    }
}

/// A ski lying or leaning from one place to another.
fn ski(r: &mut HiResRoom, a: (f32, f32), b: (f32, f32), col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let lift = |p: (f32, f32), d: f32| (p.0 + d, p.1 + d * 1.6);
    stroke(r, &[lift(a, 3.0), lift(b, 3.0)], 4.0, 3.0, [34, 36, 50, 255]);
    stroke(r, &[a, b], 4.6, 3.8, OUT);
    stroke(r, &[a, b], 3.2, 2.4, col);
    stroke(r, &[a, b], 0.9, 0.7, shade(col, 50));
    let m = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    stroke(r, &[m(0.4), m(0.54)], 4.2, 4.2, STEEL);
}

/// Pairs of skis stood up in a rack, some of them gone.
fn ski_rack(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16, tw * 16);
    r.rect_px(x0, y0 + 54, w, 12, OUT);
    r.rect_px(x0 + 2, y0 + 55, w - 4, 8, shade(PINE, -20));
    for (k, x) in (x0 + 8..x0 + w - 14).step_by(20).enumerate() {
        let h = tile_hash(k + tx as usize * 7, ty as usize + 5);
        if h % 5 == 0 {
            continue;
        }
        let (c, top) = (SKIS[h / 5 % 6], (y0 - 4 - (h / 40 % 9) as isize) as f32);
        let lean = if h % 7 == 1 { 9.0 } else { 0.0 };
        for d in [0.0f32, 8.0] {
            ski(r, (x as f32 + d, y0 as f32 + 58.0), (x as f32 + d + lean, top), c);
        }
    }
    for y in [y0 + 14, y0 + 40] {
        r.rect_px(x0, y, w, 8, OUT);
        r.rect_px(x0 + 1, y + 1, w - 2, 5, PINE);
        r.hline_px(x0 + 1, x0 + w - 2, y + 1, shade(PINE, 34));
    }
}

/// A snowcat from above, its blade at the right.
fn snowcat(r: &mut HiResRoom, tx: isize, ty: isize, body: Rgba) {
    r.mark_tiles(tx, ty, 15, 8, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 10, y + 12, 226, 124, [8, 10, 20, 110]);
    for ty in [y + 2, y + 92] {
        r.round_rect_px(x + 22, ty, 178, 34, 12, OUT);
        for k in 0..14isize {
            r.rect_px(x + 30 + k * 12, ty + 3, 6, 28, shade(STEEL, if k % 2 == 0 { -46 } else { -66 }));
        }
    }
    r.round_rect_px(x + 30, y + 20, 162, 88, 8, OUT);
    r.round_rect_px(x + 33, y + 23, 156, 82, 7, shade(body, -20));
    r.rect_px(x + 38, y + 27, 146, 8, shade(body, 22));
    r.round_rect_px(x + 104, y + 26, 74, 76, 6, OUT);
    r.round_rect_px(x + 107, y + 29, 68, 70, 5, body);
    r.rect_px(x + 154, y + 34, 16, 60, [70, 104, 140, 255]);
    r.rect_px(x + 157, y + 36, 4, 56, [140, 180, 210, 255]);
    for k in 0..5isize {
        r.rect_px(x + 42, y + 44 + k * 10, 50, 5, shade(body, -52));
    }
    r.rect_px(x + 200, y + 56, 14, 14, OUT);
    r.round_rect_px(x + 210, y - 2, 18, 132, 6, OUT);
    r.round_rect_px(x + 212, y, 13, 128, 5, YELLOW);
    r.vline_px(x + 214, y + 6, y + 120, shade(YELLOW, 40));
    r.round_rect_px(x + 2, y + 14, 22, 100, 5, OUT);
    r.round_rect_px(x + 4, y + 16, 17, 96, 4, shade(STEEL, -30));
    claws(r, x + 116, y + 34, 58);
}

/// A gondola cabin set down on the boards, from above and in front.
fn cabin(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba, eyes: bool) {
    r.mark_tiles(tx, ty, 5, 5, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16);
    r.ellipse_px(x as f32 + 40.0, y as f32 + 76.0, 46.0, 9.0, [30, 34, 50, 255]);
    r.round_rect_px(x, y - 4, 76, 82, 10, OUT);
    r.round_rect_px(x + 3, y - 1, 70, 76, 8, col);
    r.round_rect_px(x + 3, y - 1, 70, 20, 8, shade(col, 30));
    r.rect_px(x + 9, y + 23, 58, 28, OUT);
    r.rect_px(x + 11, y + 25, 54, 24, if eyes { VOID } else { [86, 124, 160, 255] });
    if eyes {
        eyes_in_the_dark(r, x + 26, y + 35);
    } else {
        stroke(r, &[(x as f32 + 16.0, y as f32 + 46.0), (x as f32 + 34.0, y as f32 + 27.0)], 1.8, 1.8, [184, 214, 234, 255]);
    }
    r.rect_px(x + 3, y + 58, 70, 5, CREAM);
    r.vline_px(x + 38, y + 22, y + 74, OUT);
    r.rect_px(x + 34, y - 12, 9, 12, OUT);
    r.rect_px(x + 36, y - 12, 5, 11, STEEL);
}

/// Ice grown up through the floor in blades.
fn crystals(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 4, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = ((tx * 16) as f32, (ty * 16) as f32);
    drift(r, x + 32.0, y + 40.0, 38.0, 13.0);
    for (dx, high, wide, lean) in [(10.0f32, 40.0f32, 7.0f32, -10.0f32), (52.0, 46.0, 7.5, 12.0), (24.0, 74.0, 10.0, -3.0), (40.0, 60.0, 8.5, 7.0), (18.0, 26.0, 6.0, -7.0)] {
        let (a, b) = ((x + dx, y + 42.0), (x + dx + lean, y + 44.0 - high));
        stroke(r, &[a, b], wide + 2.0, 2.0, [40, 78, 128, 255]);
        stroke(r, &[a, b], wide, 0.8, ICE);
        stroke(r, &[(a.0 + wide * 0.4, a.1), (b.0 + 0.8, b.1 + 6.0)], wide * 0.4, 0.5, DEEP);
        stroke(r, &[(a.0 - wide * 0.4, a.1), (b.0 - 0.4, b.1 + 4.0)], wide * 0.26, 0.6, WHITE);
    }
}

/// Writing on a board on the back wall.
fn board(r: &mut HiResRoom, cx: isize, s: &str, back: Rgba, ink: Rgba) {
    if !r.render_pixels {
        return;
    }
    let (dots, w) = crate::village::sign_dots(s);
    let (x0, wide) = (cx - w - 8, w * 2 + 16);
    r.rect_px(x0, 6, wide, 20, OUT);
    r.rect_px(x0 + 2, 8, wide - 4, 16, back);
    for (dx, dy) in dots {
        r.rect_px(cx - w + dx * 2, 11 + dy * 2, 2, 2, ink);
    }
}

// ---------------------------------------------------------------------------
// The ten
// ---------------------------------------------------------------------------

pub(super) const LODGE_SPOTS: [(f32, f32, &str); 5] = [
    (0.50, 0.24, "Warming their hands, and wondering who lit it"),
    (0.14, 0.40, "Ringing the bell at the front desk"),
    (0.86, 0.40, "Reading the last page of the guest book"),
    (0.22, 0.86, "Stepping round the antlers"),
    (0.78, 0.86, "Backing slowly towards the door"),
];

pub(super) fn build_lodge(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, pine());
    ornate_rug(&mut r, 24, 11, 32, 17, [122, 40, 44, 255], [214, 178, 104, 255], [54, 78, 112, 255], [226, 214, 184, 255]);
    let (hide, hi, dk) = ([150, 60, 54, 255], [182, 86, 74, 255], [102, 38, 40, 255]);
    sofa_h(&mut r, 21, 5, 8, hide, hi, dk, YELLOW);
    sofa_h(&mut r, 51, 5, 8, hide, hi, dk, TEAL);
    armchair(&mut r, 20, 10, hide, hi, dk);
    armchair(&mut r, 57, 10, hide, hi, dk);
    service_counter_h(&mut r, 3, 13, 13, [172, 122, 78, 255], [112, 74, 50, 255], YELLOW);
    bookshelf(&mut r, 3, 3, 8);
    grandfather_clock(&mut r, 13, 3);
    bookshelf(&mut r, 67, 3, 9);
    banquet_table(&mut r, 65, 13, 11, 3, PINE, CREAM, false);
    potted_plant(&mut r, 75, 43, true);
    crate_barrel_stack(&mut r, 3, 43);
    frozen(&mut r);
    // A fire still going, fed on skis.
    fireplace_hearth(&mut r, 35, 0, 10);
    if r.render_pixels {
        for dy in 0..150isize {
            r.tint_rect_px(560 - dy, 52 + dy, 160 + dy * 2, 1, [255, 164, 74, ((150 - dy) * 64 / 150) as u8]);
        }
    }
    r.lying(|r| {
        for (a, b, k) in [((566.0, 72.0), (640.0, 58.0), 0), ((716.0, 74.0), (642.0, 60.0), 2), ((590.0, 96.0), (668.0, 92.0), 1)] {
            ski(r, a, b, SKIS[k]);
        }
    });
    board(&mut r, 240, "FRONT DESK", [58, 82, 118, 255], CREAM);
    burst(&mut r, 60, 6);
    icicles(&mut r, 2, 7);
    icicles(&mut r, 21, 12);
    icicles(&mut r, 67, 11);
    drift(&mut r, 1190.0, 420.0, 90.0, 60.0);
    drift(&mut r, 90.0, 560.0, 84.0, 60.0);
    nest(&mut r, 640.0, 330.0, 210.0, 96.0);
    frosted(&mut r, 640, 326, false, false);
    frosted(&mut r, 1040, 560, true, true);
    // The antler chandelier, down.
    r.mark_tiles(15, 30, 8, 5, CellState::Occupied);
    if r.render_pixels {
        let (cx, cy) = (304.0f32, 520.0f32);
        r.ellipse_px(cx + 5.0, cy + 10.0, 66.0, 40.0, [40, 34, 44, 255]);
        for k in 0..9 {
            let a = k as f32 / 9.0 * std::f32::consts::TAU;
            let at = |d: f32, t: f32| (cx + (a + t).cos() * d, cy + (a + t).sin() * d * 0.66);
            limb(&mut r, &[at(12.0, 0.0), at(44.0, 0.12), at(72.0, -0.1)], 5.0, 1.8, [206, 190, 156, 255]);
            limb(&mut r, &[at(46.0, 0.12), at(58.0, 0.42)], 3.0, 1.2, [206, 190, 156, 255]);
        }
        limb(&mut r, &[(cx - 8.0, cy), (cx + 8.0, cy)], 11.0, 11.0, [96, 72, 54, 255]);
        stroke(&mut r, &[(cx, cy), (cx + 60.0, cy - 60.0), (cx + 52.0, cy - 118.0)], 2.4, 2.0, OUT);
    }
    claws(&mut r, 480, 560, 84);
    claws(&mut r, 1120, 250, 76);
    bones(&mut r, 700, 640);
    fallen_boards(&mut r, 960, 120, 4);
    gloom(&mut r);
    r
}

pub(super) const MUG_SPOTS: [(f32, f32, &str); 5] = [
    (0.30, 0.28, "Trying a tap that is frozen solid"),
    (0.62, 0.24, "Reading the bar tab nobody paid"),
    (0.86, 0.46, "Lining up a shot"),
    (0.20, 0.84, "Choosing the booth nearest the door"),
    (0.80, 0.86, "Not waking the regular"),
];

pub(super) fn build_mug(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, pine());
    service_counter_h(&mut r, 5, 10, 34, [148, 92, 56, 255], [92, 56, 40, 255], YELLOW);
    for x in [9, 17, 25, 33] {
        beer_tap_tower(&mut r, x, 9);
    }
    for x in [6, 10, 14, 22, 26, 34] {
        bar_stool(&mut r, x, 14, RED);
    }
    grocery_aisle_rack(&mut r, 4, 3, 16, 3);
    grocery_aisle_rack(&mut r, 24, 3, 14, 4);
    pool_table(&mut r, 58, 12);
    for y in [22, 30, 38] {
        diner_booth(&mut r, 3, y, RED, PINE);
    }
    for x in [54, 64, 72] {
        crate_barrel_stack(&mut r, x, 3);
    }
    frozen(&mut r);
    swept_bare(&mut r, 4, 3, 16);
    swept_bare(&mut r, 24, 3, 14);
    board(&mut r, 700, "HAPPY HOUR", [40, 44, 56, 255], YELLOW);
    icicles(&mut r, 2, 34);
    icicles(&mut r, 56, 22);
    burst(&mut r, 50, 5);
    // A barrel each, and the floor wet and then frozen.
    sheet_ice(&mut r, 560.0, 420.0, 150.0, 58.0);
    nest(&mut r, 960.0, 610.0, 210.0, 98.0);
    frosted(&mut r, 960, 606, true, false);
    frosted(&mut r, 440, 560, false, true);
    let barrels = [(612.0f32, 520.0f32), (730.0, 566.0), (1150.0, 480.0), (300.0, 660.0)];
    for (x, y) in barrels {
        r.stood_on(x - 18.0, x + 56.0, y + 24.0, 34.0);
    }
    if r.render_pixels {
        for (x, y) in barrels {
            limb(&mut r, &[(x, y), (x + 38.0, y + 8.0)], 19.0, 19.0, PINE);
            for t in [4.0f32, 32.0] {
                stroke(&mut r, &[(x + t, y - 18.0), (x + t + 2.0, y + 20.0)], 2.2, 2.2, STEEL);
            }
            r.ellipse_px(x + 48.0, y + 9.0, 10.0, 15.0, shade(PINE, 26));
            r.ellipse_px(x + 48.0, y + 9.0, 3.0, 3.0, VOID);
        }
        // Mugs everywhere, none of them the right size for the customers.
        for k in 0..26usize {
            let h = tile_hash(k + 60, k * 17);
            let (x, y) = (150 + (h % 1040) as isize, 290 + (h / 1040 % 400) as isize);
            r.round_rect_px(x, y, 12, 13, 2, OUT);
            r.rect_px(x + 2, y + 2, 8, 9, [214, 176, 92, 255]);
            r.rect_px(x + 2, y + 2, 8, 3, WHITE);
            r.stroke_rect_px(x + 11, y + 3, 5, 7, OUT);
        }
    }
    drift(&mut r, 1200.0, 330.0, 70.0, 80.0);
    claws(&mut r, 760, 350, 84);
    bones(&mut r, 640, 640);
    gloom(&mut r);
    r
}

pub(super) const RENTAL_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.26, "Looking for a pair in their size"),
    (0.80, 0.26, "Trying on somebody else's boots"),
    (0.50, 0.44, "Filling in a form about liability"),
    (0.20, 0.86, "Counting how many skis came back"),
    (0.80, 0.86, "Stepping over the snorer in the bindings"),
];

pub(super) fn build_rental(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, FloorStyle::Carpet { main: [74, 92, 122, 255], pattern: [62, 78, 106, 255], accent: [98, 116, 148, 255] });
    r.draw_v_partition(54, 2, 16, &pal);
    r.carve_v_doorway(54, 10, 5, slab(), &pal);
    ski_rack(&mut r, 3, 4, 17);
    ski_rack(&mut r, 24, 4, 14);
    service_counter_h(&mut r, 27, 16, 20, [188, 190, 196, 255], [70, 84, 112, 255], RED);
    cash_register(&mut r, 34, 15);
    grocery_aisle_rack(&mut r, 57, 3, 9, 12);
    grocery_aisle_rack(&mut r, 68, 3, 9, 13);
    locker_bank(&mut r, 66, 12, 11, [150, 70, 62, 255]);
    park_bench(&mut r, 57, 21, 8);
    park_bench(&mut r, 69, 21, 8);
    ski_rack(&mut r, 3, 22, 14);
    frozen(&mut r);
    board(&mut r, 336, "SKIS", RED, CREAM);
    board(&mut r, 1072, "BOOTS", RED, CREAM);
    burst(&mut r, 41, 8);
    icicles(&mut r, 2, 16);
    icicles(&mut r, 24, 14);
    icicles(&mut r, 57, 7);
    icicles(&mut r, 70, 8);
    drift(&mut r, 1200.0, 660.0, 80.0, 60.0);
    // The floor is ankle deep in what's left of the stock.
    for k in 0..30usize {
        let h = tile_hash(k + 31, k * 19 + 4);
        let (x, y) = (90.0 + (h % 1060) as f32, 420.0 + (h / 1060 % 270) as f32);
        if (560.0..740.0).contains(&x) && y > 600.0 {
            continue;
        }
        let a = (h / 7 % 628) as f32 / 100.0;
        ski(&mut r, (x, y), (x + a.cos() * 66.0, y + a.sin() * 40.0), SKIS[h / 90 % 6]);
    }
    nest(&mut r, 960.0, 580.0, 200.0, 96.0);
    for (a, b, c) in [((780.0, 520.0), (880.0, 470.0), 0), ((1130.0, 640.0), (1190.0, 560.0), 3), ((830.0, 670.0), (930.0, 690.0), 5)] {
        ski(&mut r, a, b, SKIS[c]);
    }
    frosted(&mut r, 960, 576, true, true);
    frosted(&mut r, 330, 560, false, false);
    claws(&mut r, 620, 380, 80);
    claws(&mut r, 840, 100, 60);
    bones(&mut r, 520, 650);
    gloom(&mut r);
    r
}

pub(super) const GONDOLA_SPOTS: [(f32, f32, &str); 5] = [
    (0.18, 0.30, "Trying to turn the great wheel by hand"),
    (0.82, 0.30, "Pressing the red button, and nothing happening"),
    (0.50, 0.28, "Waiting for a cabin with nobody in it"),
    (0.18, 0.86, "Holding their ticket out to no one"),
    (0.76, 0.86, "Looking up at the end of the snapped cable"),
];

pub(super) fn build_gondola(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, slab());
    office_desk(&mut r, 68, 4, true);
    locker_bank(&mut r, 58, 3, 8, [92, 112, 138, 255]);
    for x in [24, 32, 45, 53] {
        // Turnstiles.
        r.mark_tiles(x, 40, 2, 3, CellState::Occupied);
        if r.render_pixels {
            r.round_rect_px(x * 16, 640, 30, 44, 4, OUT);
            r.round_rect_px(x * 16 + 3, 643, 24, 38, 3, STEEL);
            r.rect_px(x * 16 + 6, 648, 18, 8, RED);
            stroke(&mut r, &[((x * 16 + 28) as f32, 664.0), ((x * 16 + 70) as f32, 668.0)], 2.6, 2.0, OUT);
        }
    }
    frozen(&mut r);
    if r.render_pixels {
        // Hazard paint along the edge of the platform.
        for x in (32..1248isize).step_by(4) {
            r.rect_px(x, 372, 4, 12, if (x / 4) % 6 < 3 { YELLOW } else { OUT });
        }
    }
    r.mark_tiles(10, 7, 12, 11, CellState::Occupied);
    if r.render_pixels {
        // The bullwheel, and the cable round it and out through the wall, as far as it goes.
        let (cx, cy) = (256.0f32, 200.0f32);
        // (The upper side's snapped, and lies where it whipped back to.)
        let whole = [(cx, cy + 88.0), (1250.0, cy + 63.0)];
        let snapped = [(cx, cy - 88.0), (404.0, cy - 86.0), (432.0, cy - 66.0), (424.0, cy - 30.0), (398.0, cy - 14.0), (392.0, cy + 14.0), (416.0, cy + 26.0)];
        for cable in [&whole[..], &snapped[..]] {
            stroke(&mut r, cable, 4.4, 4.4, OUT);
            stroke(&mut r, cable, 2.4, 2.4, STEEL);
        }
        for (dx, dy) in [(12.0f32, -5.0f32), (14.0, 3.0), (9.0, 9.0)] {
            stroke(&mut r, &[(416.0, cy + 26.0), (416.0 + dx, cy + 26.0 + dy)], 1.6, 0.8, OUT);
        }
        r.ellipse_px(cx + 6.0, cy + 12.0, 96.0, 92.0, [34, 38, 54, 255]);
        for (rad, c) in [(94.0f32, OUT), (90.0, YELLOW), (78.0, OUT), (75.0, [52, 58, 78, 255])] {
            r.ellipse_px(cx, cy, rad, rad * 0.96, c);
        }
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU + 0.2;
            let p = (cx + a.cos() * 82.0, cy + a.sin() * 78.0);
            stroke(&mut r, &[(cx, cy), p], 8.0, 6.0, OUT);
            stroke(&mut r, &[(cx, cy), p], 5.6, 4.0, YELLOW);
        }
        r.ellipse_px(cx, cy, 24.0, 24.0, OUT);
        r.ellipse_px(cx, cy, 21.0, 21.0, STEEL);
        r.ellipse_px(cx - 4.0, cy - 5.0, 9.0, 8.0, shade(STEEL, 40));
    }
    cabin(&mut r, 29, 6, RED, false);
    cabin(&mut r, 45, 6, RED, true);
    cabin(&mut r, 30, 16, TEAL, true);
    board(&mut r, 560, "TO THE SUMMIT", [58, 82, 118, 255], CREAM);
    burst(&mut r, 50, 6);
    icicles(&mut r, 2, 26);
    icicles(&mut r, 57, 21);
    floor_hole(&mut r, 62, 15, 9, 6, &[(48, 36), (96, 60)]);
    nest(&mut r, 260.0, 520.0, 200.0, 90.0);
    frosted(&mut r, 260, 516, false, false);
    frosted(&mut r, 1040, 560, true, true);
    drift(&mut r, 1190.0, 660.0, 80.0, 50.0);
    sheet_ice(&mut r, 660.0, 480.0, 130.0, 46.0);
    claws(&mut r, 820, 420, 84);
    bones(&mut r, 480, 560);
    bones(&mut r, 960, 660);
    gloom(&mut r);
    r
}

pub(super) const PATROL_SPOTS: [(f32, f32, &str); 5] = [
    (0.22, 0.28, "Tucking in a stretcher"),
    (0.50, 0.24, "Finding where they are on the wall map"),
    (0.84, 0.28, "Calling base, and getting breathing back"),
    (0.20, 0.86, "Checking the sleds for straps"),
    (0.78, 0.86, "Reading the last line of the log"),
];

pub(super) fn build_patrol(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, FloorStyle::CheckeredTile { a: [206, 210, 216, 255], b: [168, 178, 192, 255], grout: [120, 128, 144, 255] });
    r.draw_v_partition(27, 2, 15, &pal);
    r.draw_v_partition(54, 2, 15, &pal);
    r.carve_v_doorway(27, 10, 5, slab(), &pal);
    r.carve_v_doorway(54, 10, 5, slab(), &pal);
    for x in [3, 10, 17] {
        bed_single(&mut r, x, 4, [196, 60, 58, 255], [226, 226, 226, 255]);
    }
    office_desk(&mut r, 58, 4, true);
    office_desk(&mut r, 67, 4, true);
    locker_bank(&mut r, 57, 21, 12, RED);
    banquet_table(&mut r, 34, 13, 13, 3, PINE, CREAM, false);
    crate_barrel_stack(&mut r, 75, 42);
    frozen(&mut r);
    if r.render_pixels {
        // The mountain, painted on the wall, with a cross for everyone they went out after.
        r.rect_px(520, 2, 260, 34, OUT);
        r.rect_px(523, 5, 254, 28, [126, 164, 206, 255]);
        for x in 0..254isize {
            let d = ((x - 130).abs() as f32 * 0.2).min(((x - 56).abs() as f32) * 0.3 + 9.0).min((x - 206).abs() as f32 * 0.3 + 10.0);
            let top = (7.0 + d) as isize;
            if top < 33 {
                r.vline_px(523 + x, top, 32, WHITE);
            }
        }
        for (x, c) in [(570isize, TEAL), (640, RED), (662, [60, 100, 190, 255]), (724, TEAL)] {
            stroke(&mut r, &[(x as f32, 15.0), (x as f32 + 5.0, 22.0), (x as f32 - 3.0, 32.0)], 1.2, 1.2, c);
        }
        for (x, y) in [(590isize, 22isize), (632, 18), (650, 26), (676, 16), (700, 26), (734, 24), (612, 28), (560, 26)] {
            for d in -3..=3 {
                r.set_px(x + d, y + d, [150, 24, 30, 255]);
                r.set_px(x + d, y - d, [150, 24, 30, 255]);
            }
        }
    }
    burst(&mut r, 14, 6);
    icicles(&mut r, 2, 11);
    icicles(&mut r, 56, 22);
    // Rescue sleds.
    for (tx, ty) in [(4isize, 35isize), (4, 40)] {
        r.mark_tiles(tx, ty, 8, 3, CellState::Occupied);
        if r.render_pixels {
            let (x, y) = (tx * 16, ty * 16);
            r.round_rect_px(x, y, 126, 42, 14, OUT);
            r.round_rect_px(x + 3, y + 3, 120, 36, 12, [226, 112, 54, 255]);
            r.round_rect_px(x + 12, y + 9, 98, 24, 8, [168, 76, 40, 255]);
            for k in [30isize, 58, 86] {
                r.rect_px(x + k, y + 3, 6, 36, OUT);
            }
            r.rect_px(x + 104, y + 12, 14, 18, CREAM);
            r.rect_px(x + 109, y + 14, 4, 14, RED);
            r.rect_px(x + 105, y + 19, 12, 4, RED);
        }
    }
    drift(&mut r, 640.0, 330.0, 120.0, 40.0);
    nest(&mut r, 960.0, 580.0, 200.0, 96.0);
    frosted(&mut r, 960, 576, false, true);
    frosted(&mut r, 400, 500, true, false);
    floor_hole(&mut r, 44, 26, 7, 5, &[(42, 32)]);
    claws(&mut r, 1010, 180, 80);
    claws(&mut r, 300, 210, 70);
    bones(&mut r, 420, 640);
    bones(&mut r, 1090, 440);
    gloom(&mut r);
    r
}

pub(super) const GARAGE_SPOTS: [(f32, f32, &str); 5] = [
    (0.12, 0.26, "Looking for the keys"),
    (0.50, 0.40, "Kicking a frozen track"),
    (0.88, 0.26, "Reading what is scratched on the lockers"),
    (0.24, 0.86, "Following the oil to where it stops"),
    (0.80, 0.86, "Keeping something heavy between them and it"),
];

pub(super) fn build_garage(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, slab());
    locker_bank(&mut r, 65, 3, 12, [150, 70, 62, 255]);
    office_desk(&mut r, 3, 4, false);
    for (x, y) in [(12, 3), (15, 4), (75, 24), (72, 26)] {
        crate_barrel_stack(&mut r, x, y);
    }
    frozen(&mut r);
    if r.render_pixels {
        for y in [152isize, 300] {
            for x in (320..1000isize).step_by(30) {
                r.rect_px(x, y, 18, 4, shade(YELLOW, -30));
            }
        }
        pool(&mut r, 560.0, 420.0, 190.0, 34.0, [34, 36, 50, 255]);
        pool(&mut r, 340.0, 640.0, 130.0, 30.0, [34, 36, 50, 255]);
    }
    snowcat(&mut r, 20, 8, RED);
    snowcat(&mut r, 42, 8, YELLOW);
    // The third is in pieces, all over the floor.
    if r.render_pixels {
        for k in 0..22usize {
            let h = tile_hash(k + 11, k * 23);
            let (x, y) = (620.0 + (h % 260) as f32, 450.0 + (h / 260 % 210) as f32);
            let a = (h / 9 % 628) as f32 / 100.0;
            limb(&mut r, &[(x, y), (x + a.cos() * 22.0, y + a.sin() * 14.0)], 5.0, 5.0, if k % 3 == 0 { RED } else { shade(STEEL, -34) });
        }
        for (x, y) in [(640.0f32, 470.0f32), (850.0, 640.0)] {
            r.ellipse_px(x, y, 20.0, 17.0, OUT);
            r.ellipse_px(x, y, 17.0, 14.0, STEEL);
            r.ellipse_px(x, y, 7.0, 6.0, VOID);
        }
    }
    burst(&mut r, 34, 10);
    icicles(&mut r, 2, 31);
    icicles(&mut r, 46, 32);
    nest(&mut r, 300.0, 520.0, 200.0, 96.0);
    frosted(&mut r, 300, 516, true, false);
    frosted(&mut r, 1040, 590, false, true);
    crystals(&mut r, 72, 14);
    drift(&mut r, 1190.0, 520.0, 80.0, 60.0);
    claws(&mut r, 1170, 100, 60);
    claws(&mut r, 520, 540, 90);
    bones(&mut r, 480, 660);
    bones(&mut r, 130, 280);
    gloom(&mut r);
    r
}

pub(super) const MINE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.24, "Putting an ear to the rock"),
    (0.80, 0.24, "Holding a lamp up to the ice"),
    (0.50, 0.50, "Counting the ways out"),
    (0.20, 0.82, "Reading the shift board"),
    (0.80, 0.82, "Going no deeper than this"),
];

/// Where the diggings are open: the shaft in, a gallery across, four rooms off it.
fn dug(x: f32, y: f32) -> bool {
    let rag = |a: f32, s: f32| (a * 0.9 + s).sin() * 0.5 + (a * 2.3 + s * 2.0).sin() * 0.35;
    let room = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
        dx * dx + dy * dy < 1.0 + 0.1 * rag(dy.atan2(dx) * 4.0, cx)
    };
    room(17.0, 13.0, 14.0, 9.5)
        || room(62.0, 13.0, 15.0, 9.5)
        || room(17.0, 38.0, 14.5, 9.0)
        || room(63.0, 38.0, 14.5, 9.0)
        || room(40.0, 25.0, 13.0, 9.0)
        || (y - 25.0 - rag(x, 1.0)).abs() < 4.4 && (5.0..75.0).contains(&x)
        || (x - 40.0 - rag(y, 4.0)).abs() < 4.6 && y > 24.0
        || ((x - 17.0).abs() < 4.6 || (x - 62.0).abs() < 4.6) && (12.0..39.0).contains(&y)
}

pub(super) fn build_mine(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, FloorStyle::InfieldDirt { base: [106, 100, 104, 255], pebble: [138, 132, 138, 255] });
    frozen(&mut r);
    for ty in 0..48isize {
        for tx in 0..80isize {
            if !dug(tx as f32 + 0.5, ty as f32 + 0.5) {
                r.set_tile(tx, ty, CellState::Occupied);
            }
        }
    }
    if r.render_pixels {
        for y in 0..768isize {
            for x in 0..1280isize {
                let (u, v) = (x as f32 / 16.0, y as f32 / 16.0);
                if dug(u, v) {
                    // Dark along the foot of the walls.
                    if !dug(u, v - 1.0) || !dug(u - 0.6, v) {
                        r.px[y as usize * super::INTERIOR_W + x as usize] = blend(r.px[y as usize * super::INTERIOR_W + x as usize], VOID, 0.45);
                    }
                    continue;
                }
                let (ux, uy) = (x as usize, y as usize);
                let lump = soft(ux, uy, 30, 5) * 0.6 + soft(ux, uy, 11, 9) * 0.4;
                // A face of rock where the wall stands over the floor, the dark top of it elsewhere.
                let face = dug(u, v + 2.4);
                let seam = (soft(ux + 400, uy + 90, 44, 15) - 0.5).abs() < 0.022;
                let c = if !face && !dug(u, v - 0.35) && !dug(u + 0.35, v) && !dug(u - 0.35, v) {
                    shade([34, 34, 48, 255], (lump * 26.0) as i16 - 13)
                } else if seam {
                    ICE
                } else if face {
                    shade([86, 84, 102, 255], (lump * 70.0) as i16 - 35)
                } else {
                    OUT
                };
                r.set_px(x, y, c);
            }
        }
    }
    rails_h(&mut r, 6, 74, 24);
    // Timbering, and lamps long out.
    let timbers = [(200isize, 96isize, 150isize), (920, 96, 150), (560, 292, 160), (200, 512, 150), (930, 512, 150)];
    for (x, y, w) in timbers {
        for px in [x, x + w - 14] {
            r.stood_on(px as f32, px as f32 + 16.0, y as f32 + 92.0, 14.0);
        }
    }
    if r.render_pixels {
        for (x, y, w) in timbers {
            for px in [x, x + w - 14] {
                r.rect_px(px, y, 16, 92, OUT);
                r.rect_px(px + 2, y, 12, 90, PINE);
                r.vline_px(px + 4, y, y + 88, shade(PINE, 26));
            }
            r.hanging(|r| {
                r.rect_px(x - 12, y - 8, w + 24, 18, OUT);
                r.rect_px(x - 10, y - 6, w + 20, 14, PINE);
                r.hline_px(x - 10, x + w + 8, y - 5, shade(PINE, 30));
                r.rect_px(x + w / 2 - 5, y + 10, 10, 14, OUT);
                r.rect_px(x + w / 2 - 3, y + 13, 6, 8, [84, 96, 120, 255]);
            });
        }
    }
    // A cart, off its rails, and one still on them.
    for (tx, ty) in [(28isize, 21isize), (49, 26)] {
        r.mark_tiles(tx, ty, 5, 3, CellState::Occupied);
        if r.render_pixels {
            let (x, y) = (tx * 16, ty * 16);
            r.round_rect_px(x, y - 6, 80, 56, 6, OUT);
            r.round_rect_px(x + 3, y - 3, 74, 50, 5, [124, 80, 56, 255]);
            r.round_rect_px(x + 9, y + 3, 62, 36, 4, [44, 42, 56, 255]);
            for k in 0..12usize {
                let h = tile_hash(k + tx as usize, k * 7);
                r.ellipse_px((x + 16) as f32 + (h % 48) as f32, (y + 10) as f32 + (h / 48 % 22) as f32, 8.0, 6.0, if k % 4 == 0 { ICE } else { [92, 92, 112, 255] });
            }
        }
    }
    for (x, y) in [(6, 9), (70, 9), (24, 5), (54, 5), (5, 40), (72, 41)] {
        crystals(&mut r, x, y);
    }
    sheet_ice(&mut r, 990.0, 640.0, 130.0, 44.0);
    frosted(&mut r, 270, 230, false, false);
    frosted(&mut r, 1000, 236, true, true);
    frosted(&mut r, 270, 600, true, true);
    floor_hole(&mut r, 62, 34, 9, 4, &[(46, 26), (94, 34)]);
    claws(&mut r, 620, 480, 80);
    claws(&mut r, 760, 350, 60);
    bones(&mut r, 470, 440);
    bones(&mut r, 900, 640);
    gloom(&mut r);
    r
}

pub(super) const GRILL_SPOTS: [(f32, f32, &str); 5] = [
    (0.24, 0.26, "Scraping ice off the griddle"),
    (0.74, 0.24, "Reading a menu with bites out of it"),
    (0.50, 0.44, "Sliding a tray along the rail"),
    (0.20, 0.86, "Sitting down, very quietly"),
    (0.76, 0.86, "Seeing who else is having lunch"),
];

pub(super) fn build_grill(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, FloorStyle::CheckeredTile { a: [214, 204, 188, 255], b: [176, 66, 60, 255], grout: [120, 100, 96, 255] });
    r.draw_h_partition(1, 79, 15, &pal);
    r.carve_h_doorway(9, 15, 6, slab(), &pal);
    r.carve_h_doorway(37, 15, 6, slab(), &pal);
    r.carve_h_doorway(65, 15, 6, slab(), &pal);
    for x in [3, 9, 15] {
        kitchen_stove(&mut r, x, 3);
    }
    kitchen_sink(&mut r, 22, 3);
    fridge(&mut r, 29, 3);
    fridge(&mut r, 33, 3);
    prep_island(&mut r, 20, 9, 14);
    grocery_aisle_rack(&mut r, 54, 3, 11, 21);
    grocery_aisle_rack(&mut r, 67, 3, 10, 22);
    service_counter_h(&mut r, 16, 19, 18, [188, 190, 196, 255], [160, 56, 54, 255], YELLOW);
    service_counter_h(&mut r, 46, 19, 18, [188, 190, 196, 255], [160, 56, 54, 255], YELLOW);
    banquet_table(&mut r, 5, 28, 14, 4, PINE, CREAM, false);
    banquet_table(&mut r, 5, 40, 14, 3, PINE, CREAM, false);
    banquet_table(&mut r, 60, 27, 15, 3, PINE, CREAM, false);
    frozen(&mut r);
    swept_bare(&mut r, 54, 3, 11);
    swept_bare(&mut r, 67, 3, 10);
    board(&mut r, 960, "SOUP OF THE DAY", [40, 44, 56, 255], CREAM);
    burst(&mut r, 42, 8);
    icicles(&mut r, 2, 38);
    for (x, y) in [(110, 462), (200, 464), (1000, 444), (1100, 446), (130, 646)] {
        bones(&mut r, x, y);
    }
    if r.render_pixels {
        for k in 0..34usize {
            let h = tile_hash(k + 77, k * 29);
            let (x, y) = (320 + (h % 640) as isize, 380 + (h / 640 % 320) as isize);
            r.rect_px(x + 2, y + 3, 26, 17, [40, 40, 54, 255]);
            r.round_rect_px(x, y, 26, 17, 3, OUT);
            r.round_rect_px(x + 2, y + 2, 22, 13, 2, SKIS[h / 9 % 6]);
            r.ellipse_px((x + 12) as f32, (y + 8) as f32, 5.0, 4.0, CREAM);
        }
    }
    drift(&mut r, 1190.0, 560.0, 80.0, 80.0);
    nest(&mut r, 960.0, 600.0, 200.0, 96.0);
    frosted(&mut r, 960, 596, false, true);
    frosted(&mut r, 450, 560, true, false);
    claws(&mut r, 760, 420, 84);
    fallen_boards(&mut r, 640, 110, 7);
    gloom(&mut r);
    r
}

pub(super) const CHALET_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.30, "Digging out the bookshelf"),
    (0.82, 0.30, "Finding a bed already taken"),
    (0.50, 0.46, "Looking up at the light through the snow"),
    (0.18, 0.86, "Wondering who has been doing the dishes"),
    (0.82, 0.84, "Reading a postcard that was never sent"),
];

pub(super) fn build_chalet(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, pine());
    r.draw_v_partition(47, 2, 20, &pal);
    r.draw_h_partition(48, 79, 21, &pal);
    r.carve_v_doorway(47, 12, 6, pine(), &pal);
    r.carve_h_doorway(60, 21, 6, pine(), &pal);
    r.draw_v_partition(27, 28, 48, &pal);
    r.carve_v_doorway(27, 34, 6, pine(), &pal);
    ornate_rug(&mut r, 10, 9, 24, 12, [54, 88, 84, 255], [214, 178, 104, 255], [122, 40, 44, 255], [226, 214, 184, 255]);
    bookshelf(&mut r, 3, 3, 9);
    let (wool, hi, dk) = ([84, 116, 108, 255], [112, 146, 136, 255], [54, 78, 74, 255]);
    sofa_h(&mut r, 32, 5, 8, wool, hi, dk, RED);
    armchair(&mut r, 36, 12, wool, hi, dk);
    bed_king(&mut r, 52, 4, [170, 62, 58, 255], CREAM);
    wardrobe(&mut r, 72, 3);
    nightstand(&mut r, 63, 4);
    kitchen_stove(&mut r, 3, 31);
    kitchen_sink(&mut r, 9, 31);
    fridge(&mut r, 15, 31);
    bistro_set(&mut r, 18, 40, CREAM, RED);
    bed_single(&mut r, 70, 26, TEAL, CREAM);
    bathtub(&mut r, 55, 27);
    frozen(&mut r);
    // A cold hearth, and the snow come down the chimney into it.
    fireplace_hearth(&mut r, 15, 0, 8);
    if r.render_pixels {
        r.rect_px(276, 14, 72, 30, VOID);
        drift(&mut r, 312.0, 52.0, 66.0, 20.0);
    }
    // The snow is over the eaves: blue light, and the weight of it through every window.
    burst(&mut r, 25, 6);
    burst(&mut r, 65, 5);
    icicles(&mut r, 32, 14);
    for (x, y, rx, ry) in [(60.0, 330.0, 60.0, 90.0), (1210.0, 200.0, 66.0, 90.0), (1200.0, 640.0, 90.0, 70.0), (90.0, 690.0, 90.0, 44.0)] {
        drift(&mut r, x, y, rx, ry);
    }
    frosted(&mut r, 360, 250, false, true);
    nest(&mut r, 980.0, 580.0, 190.0, 92.0);
    frosted(&mut r, 980, 576, true, false);
    // Somebody much too big has been in the bed, and has taken most of it with them.
    claws(&mut r, 900, 90, 84);
    claws(&mut r, 560, 380, 80);
    fallen_boards(&mut r, 860, 230, 3);
    bones(&mut r, 520, 540);
    bones(&mut r, 1040, 270);
    gloom(&mut r);
    r
}

pub(super) const SUMMIT_SPOTS: [(f32, f32, &str); 5] = [
    (0.18, 0.28, "Signing the summit book"),
    (0.50, 0.26, "Looking out at four worlds at once"),
    (0.84, 0.28, "Listening to the weather radio say one word"),
    (0.20, 0.86, "Warming up without making a sound"),
    (0.78, 0.84, "Counting the bunks, then the sleepers"),
];

pub(super) fn build_summit(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, slab());
    bookshelf(&mut r, 3, 3, 8);
    office_desk(&mut r, 70, 4, true);
    for x in [3, 9] {
        bed_single(&mut r, x, 24, RED, CREAM);
    }
    for x in [66, 72] {
        bed_single(&mut r, x, 24, TEAL, CREAM);
    }
    banquet_table(&mut r, 15, 12, 10, 4, PINE, CREAM, false);
    crate_barrel_stack(&mut r, 3, 43);
    crate_barrel_stack(&mut r, 6, 44);
    frozen(&mut r);
    // The long window, and out of it the whole range at dusk. Most of the glass is still in.
    if r.render_pixels {
        r.rect_px(400, 0, 480, 32, OUT);
        for x in 0..472isize {
            let near = 15 + ((x as f32 * 0.021).sin() * 6.0 + (x as f32 * 0.09).sin() * 3.0) as isize;
            let far = 9 + ((x as f32 * 0.034 + 2.0).sin() * 4.0 + (x as f32 * 0.13).sin() * 2.0) as isize;
            r.vline_px(404 + x, 3, 29, [236, 178, 150, 255]);
            r.vline_px(404 + x, 3, 8, [118, 140, 196, 255]);
            r.vline_px(404 + x, far, 29, [128, 146, 194, 255]);
            r.vline_px(404 + x, near, 29, [214, 226, 246, 255]);
        }
        for x in (400..884isize).step_by(80) {
            r.rect_px(x, 0, 5, 32, OUT);
        }
        for dy in 0..200isize {
            r.tint_rect_px(404 + dy / 3, 34 + dy, 472, 1, [255, 206, 178, ((200 - dy) * 44 / 200) as u8]);
        }
        // A brass telescope on its legs, still pointing at something.
        for (dx, dy) in [(-20.0f32, 46.0f32), (18.0, 48.0), (2.0, 56.0)] {
            stroke(&mut r, &[(760.0, 96.0), (760.0 + dx, 96.0 + dy)], 3.4, 2.6, OUT);
        }
        limb(&mut r, &[(738.0, 112.0), (782.0, 78.0)], 7.0, 10.0, YELLOW);
    }
    r.mark_tiles(46, 5, 4, 4, CellState::Occupied);
    // The stove, red hot, somebody's coat on the rail.
    r.mark_tiles(37, 16, 6, 4, CellState::Occupied);
    if r.render_pixels {
        for k in (0..9).rev() {
            let rad = 40.0 + k as f32 * 16.0;
            let y0 = 300.0;
            for y in -(rad as isize)..(rad as isize) {
                let half = (rad * rad - (y * y) as f32).max(0.0).sqrt() as isize;
                r.tint_rect_px(640 - half, y0 as isize + y, half * 2, 1, [255, 150, 60, 9]);
            }
        }
        r.ellipse_px(646.0, 322.0, 48.0, 22.0, [28, 28, 40, 255]);
        limb(&mut r, &[(640.0, 280.0), (640.0, 306.0)], 34.0, 36.0, [66, 66, 82, 255]);
        r.round_rect_px(620, 290, 40, 26, 5, OUT);
        r.round_rect_px(623, 293, 34, 20, 4, [255, 140, 50, 255]);
        r.rect_px(628, 300, 24, 12, [255, 214, 110, 255]);
        limb(&mut r, &[(640.0, 262.0), (640.0, 190.0)], 9.0, 9.0, [66, 66, 82, 255]);
        r.ellipse_px(640.0, 262.0, 16.0, 7.0, shade(STEEL, -20));
    }
    icicles(&mut r, 12, 13);
    icicles(&mut r, 55, 14);
    drift(&mut r, 1180.0, 660.0, 96.0, 56.0);
    drift(&mut r, 440.0, 90.0, 90.0, 30.0);
    // They have the floor round the stove.
    frosted(&mut r, 420, 380, false, false);
    frosted(&mut r, 880, 380, true, false);
    nest(&mut r, 960.0, 610.0, 200.0, 90.0);
    frosted(&mut r, 960, 606, true, true);
    crystals(&mut r, 62, 11);
    claws(&mut r, 240, 560, 84);
    claws(&mut r, 1060, 110, 70);
    bones(&mut r, 480, 560);
    bones(&mut r, 250, 90);
    gloom(&mut r);
    r
}
