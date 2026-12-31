//! Insides of Camp Frost Hollow, the abandoned summer camp (village/summer_camp.rs). Everything was
//! left where it was the night the head count came out one too many: tables laid, beds made, paint
//! still in the pots. Since then the roofs have opened, the forest has come in, and the animals have
//! each moved into the cabin with their name on it.

use super::canvas::{blend, shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use super::rooms_resort::soft;
use super::rooms_ruins::{claws, fallen_boards, limb, pool, stroke, swept_bare};
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [32, 26, 26, 255];
const DARK: Rgba = [44, 36, 34, 255];
const MOSS: Rgba = [104, 134, 62, 255];
const LEAF: Rgba = [82, 128, 60, 255];
const LEAF_LT: Rgba = [138, 174, 82, 255];
const LEAF_DK: Rgba = [48, 84, 50, 255];
const CREAM: Rgba = [240, 228, 194, 255];
const RED: Rgba = [194, 68, 56, 255];
const MUSTARD: Rgba = [230, 176, 68, 255];
const GREEN: Rgba = [62, 110, 80, 255];
const BLUE: Rgba = [74, 116, 158, 255];
const PLUM: Rgba = [130, 82, 128, 255];
const PINE: Rgba = [158, 114, 72, 255];
const PINE_LT: Rgba = [192, 148, 98, 255];
const PINE_DK: Rgba = [108, 74, 48, 255];
const TIN: Rgba = [150, 156, 160, 255];

const BLANKETS: [Rgba; 6] = [RED, BLUE, GREEN, MUSTARD, PLUM, [84, 150, 150, 255]];

fn boards() -> FloorStyle {
    FloorStyle::Hardwood { a: [176, 134, 90, 255], b: [160, 119, 78, 255], grain: [124, 90, 58, 255] }
}

fn lino(a: Rgba) -> FloorStyle {
    FloorStyle::CheckeredTile { a: [234, 226, 204, 255], b: a, grout: [140, 132, 116, 255] }
}

fn start(render_pixels: bool, floor: FloorStyle) -> (HiResRoom, RoomPalette) {
    let pal = RoomPalette {
        outline: OUT,
        wall_top: [92, 66, 46, 255],
        plaster: [164, 124, 82, 255],
        plaster_hi: [190, 148, 100, 255],
        wainscot_top: [98, 138, 100, 255],
        wainscot_mid: [66, 106, 78, 255],
        wainscot_dk: [42, 72, 56, 255],
        trim: MUSTARD,
        mat_main: [120, 74, 48, 255],
        mat_trim: [206, 170, 106, 255],
    };
    let mut r = HiResRoom::new(render_pixels);
    r.build_shell(&pal, floor);
    (r, pal)
}

/// A steady number between 0 and 1.
fn roll(k: usize, salt: usize) -> f32 {
    (tile_hash(k * 31 + salt, salt * 17 + k * 7 + 5) % 1000) as f32 / 1000.0
}

// ---------------------------------------------------------------------------
// What the years have done
// ---------------------------------------------------------------------------

/// Thirty summers with nobody to sweep up: colours sun-bleached, moss in from the walls, and leaves
/// blown all over the floor.
fn gone_wild(r: &mut HiResRoom, leafy: usize) {
    if !r.render_pixels {
        return;
    }
    let (w, h) = (super::INTERIOR_W, super::INTERIOR_H);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let c = r.px[i];
            let grey = c[0] as f32 * 0.35 + c[1] as f32 * 0.45 + c[2] as f32 * 0.2;
            let mut out = blend(c, [grey as u8, (grey * 1.03).min(255.0) as u8, (grey * 0.9) as u8, 255], 0.24);
            let dim = 0.74 + 0.22 * (soft(x, y, 64, 3) * 0.6 + soft(x, y, 22, 7) * 0.4);
            for k in 0..3 {
                out[k] = (out[k] as f32 * dim) as u8;
            }
            let edge = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / 16.0;
            let green = soft(x, y, 34, 11) + 0.42 * soft(x, y, 9, 13) - 0.1 * edge;
            if green > 0.64 && tile_hash(x / 2, y / 2) % 6 != 0 {
                out = blend(out, shade(MOSS, (tile_hash(x / 2, y / 2) % 26) as i16 - 18), 0.7);
            }
            r.px[i] = out;
        }
    }
    for k in 0..leafy {
        let (x, y) = ((24.0 + roll(k, 3) * 1230.0) as isize, (44.0 + roll(k, 4) * 716.0) as isize);
        // They gather in drifts.
        if soft(x as usize, y as usize, 90, 29) < 0.42 + roll(k, 6) * 0.3 {
            continue;
        }
        leaf(r, x, y, k);
    }
}

fn leaf(r: &mut HiResRoom, x: isize, y: isize, k: usize) {
    let c = [[186, 130, 56, 255], [158, 92, 48, 255], [122, 128, 62, 255], [204, 160, 78, 255], [132, 74, 46, 255]][k % 5];
    r.rect_px(x + 1, y + 2, 5, 3, [52, 40, 32, 255]);
    r.rect_px(x, y, 5, 3, c);
    r.rect_px(x + 1, y - 1, 3, 5, c);
    if k % 2 == 0 {
        r.hline_px(x, x + 4, y + 1, shade(c, -34));
    } else {
        r.vline_px(x + 2, y - 1, y + 3, shade(c, -34));
    }
}

/// A tussock of grass, its foot at (x, y).
pub(super) fn grass(r: &mut HiResRoom, x: f32, y: f32, tall: f32, salt: usize) {
    for k in 0..6 {
        let lean = (k as f32 - 2.5) * 2.6 + roll(k, salt) * 3.0;
        let up = tall * (0.6 + roll(k, salt + 9) * 0.5);
        let col = [LEAF_DK, LEAF, LEAF_LT][k % 3];
        stroke(r, &[(x + (k as f32 - 2.5) * 1.6, y), (x + lean * 0.8, y - up * 0.6), (x + lean * 1.7, y - up)], 1.5, 0.6, col);
    }
}

/// A fern, its crown at (x, y) and its fronds `s` long.
pub(super) fn fern(r: &mut HiResRoom, x: f32, y: f32, s: f32) {
    if !r.render_pixels {
        return;
    }
    for k in 0..s as isize {
        let half = (s * (1.0 - (k as f32 / s - 0.4).abs())) as isize;
        if k % 3 == 0 {
            r.tint_rect_px(x as isize - half, y as isize + 2 + k / 4, half * 2, 1, [20, 26, 18, 60]);
        }
    }
    for k in 0..9 {
        // The ones at the back first.
        let t = [0.0f32, -0.3, 0.3, -0.55, 0.55, -0.78, 0.78, -1.0, 1.0][k];
        let (mid, end) = ((x + t * s * 0.5, y - s * (0.95 - t.abs() * 0.5)), (x + t * s * 1.1, y - s * (0.86 - t.abs() * 0.72)));
        let col = [LEAF_DK, LEAF, LEAF_LT][(k + 1) % 3];
        for j in 0..=12 {
            let u = j as f32 / 12.0;
            let at = |a: f32, b: f32, c: f32| a * (1.0 - u) * (1.0 - u) + 2.0 * b * u * (1.0 - u) + c * u * u;
            let (px, py) = (at(x, mid.0, end.0), at(y, mid.1, end.1));
            let long = (1.0 - (u - 0.35).abs() * 1.3).max(0.12) * s * 0.2;
            stroke(r, &[(px, py), (px - long, py + long * 0.7)], 1.3, 0.6, shade(col, -14));
            stroke(r, &[(px, py), (px + long, py + long * 0.5)], 1.3, 0.6, col);
        }
    }
}

pub(super) fn flower(r: &mut HiResRoom, x: f32, y: f32, col: Rgba) {
    stroke(r, &[(x, y), (x + 1.0, y - 11.0)], 1.0, 0.8, LEAF_DK);
    for (dx, dy) in [(-3.0f32, 0.0f32), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0)] {
        r.ellipse_px(x + 1.0 + dx, y - 13.0 + dy, 2.2, 2.2, col);
    }
    r.ellipse_px(x + 1.0, y - 13.0, 1.8, 1.8, MUSTARD);
}

/// Foxgloves: a spire of bells.
pub(super) fn foxglove(r: &mut HiResRoom, x: f32, y: f32, tall: f32) {
    if !r.render_pixels {
        return;
    }
    for k in 0..4 {
        let t = k as f32 - 1.5;
        stroke(r, &[(x, y), (x + t * 5.0, y - 5.0), (x + t * 9.0, y - 1.0)], 3.0, 1.0, if k % 2 == 0 { LEAF_DK } else { LEAF });
    }
    stroke(r, &[(x, y), (x, y - tall)], 1.6, 1.0, LEAF_DK);
    let n = (tall / 6.0) as usize;
    for k in 0..n {
        let u = k as f32 / n as f32;
        let (yy, s) = (y - tall * (0.3 + 0.7 * u), 4.0 * (1.0 - u) + 1.4);
        for side in [-1.0f32, 1.0] {
            r.ellipse_px(x + side * s, yy + 1.0, s, s * 1.05, if side < 0.0 { [214, 124, 178, 255] } else { [176, 84, 146, 255] });
        }
    }
}

/// Ivy down the back wall and over whatever is against it.
fn ivy(r: &mut HiResRoom, tx: isize, tw: isize, salt: usize) {
    if !r.render_pixels {
        return;
    }
    let n = (tw * 16 / 11).max(1);
    for k in 0..n {
        let x = tx * 16 + 5 + k * 11;
        let long = 20.0 + roll(k as usize, salt) * 46.0;
        let mut y = 0.0f32;
        while y < long {
            let sway = (y * 0.12 + k as f32 * 1.7).sin() * 4.0;
            let c = [LEAF_DK, LEAF, LEAF_DK, LEAF_LT][tile_hash(k as usize + salt, y as usize) % 4];
            r.ellipse_px(x as f32 + sway + ((y as isize / 5) % 2) as f32 * 4.0 - 2.0, y, 4.4, 3.4, shade(c, -26));
            r.ellipse_px(x as f32 + sway + ((y as isize / 5) % 2) as f32 * 4.0 - 2.6, y - 0.8, 3.4, 2.5, c);
            y += 5.0;
        }
    }
}

/// A hole in the roof: the light that falls through it, and what has grown up where it lands.
fn sunlit(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32, salt: usize) {
    if !r.render_pixels {
        return;
    }
    pool(r, cx, cy, rx, ry, [96, 116, 58, 255]);
    pool(r, cx - rx * 0.04, cy - ry * 0.06, rx * 0.84, ry * 0.8, [124, 150, 70, 255]);
    let mut spots: Vec<(f32, f32, usize)> = (0..(rx * ry / 210.0) as usize)
        .map(|k| {
            let (a, d) = (roll(k, salt) * std::f32::consts::TAU, roll(k, salt + 1).sqrt());
            (cx + a.cos() * d * rx * 0.96, cy + a.sin() * d * ry * 0.92, k)
        })
        .collect();
    spots.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y, k) in spots {
        match k % 9 {
            0 => fern(r, x, y, 17.0 + roll(k, salt + 2) * 9.0),
            1 | 5 => flower(r, x, y, [CREAM, [232, 206, 90, 255], [206, 144, 196, 255], [150, 170, 226, 255]][k / 9 % 4]),
            _ => grass(r, x, y, 10.0 + roll(k, salt + 3) * 9.0, k + salt),
        }
    }
    // The light, leaning in from the upper left, brighter down the middle.
    for (wide, a) in [(1.0f32, 24u8), (0.72, 20), (0.4, 18)] {
        for y in 32..(cy + ry * 0.94) as isize {
            let t = ((y as f32 - 32.0) / (cy - 32.0)).min(1.0);
            let below = ((y as f32 - cy) / ry).clamp(0.0, 1.0);
            let half = rx * wide * (0.5 + 0.5 * t) * (1.0 - below * below).sqrt();
            let mid = cx - (cy - y as f32).max(0.0) * 0.3;
            r.tint_rect_px((mid - half) as isize, y, (half * 2.0) as isize, 1, [255, 240, 184, a]);
        }
    }
    // Where it comes in: sky, and the broken ends of the boards.
    let (x0, wide) = ((cx - (cy - 32.0) * 0.3 - rx * 0.5) as isize, rx as isize);
    for x in 0..wide {
        let bite = (tile_hash((x / 7) as usize, salt) % 9) as isize;
        r.vline_px(x0 + x, bite, 31 - bite / 2, OUT);
        r.vline_px(x0 + x, bite + 2, 29 - bite / 2, if (x + bite) % 23 < 9 { [150, 178, 116, 255] } else { [196, 220, 214, 255] });
    }
}

/// Dust hanging in the light.
fn motes(r: &mut HiResRoom, x0: isize, y0: isize, w: isize, h: isize, salt: usize) {
    for k in 0..(w * h / 1500) as usize {
        let (x, y) = (x0 + (roll(k, salt) * w as f32) as isize, y0 + (roll(k, salt + 5) * h as f32) as isize);
        r.tint_rect_px(x, y, 2, 2, [255, 250, 214, 150]);
    }
}

/// Still water over the floor, clear enough to see the boards through.
fn flood(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    if !r.render_pixels {
        return;
    }
    let w = super::INTERIOR_W as isize;
    for y in ty * 16..(ty + th) * 16 {
        for x in tx * 16..(tx + tw) * 16 {
            let i = (y * w + x) as usize;
            let deep = 0.62 + 0.14 * soft(x as usize, y as usize, 70, 31);
            let mut c = blend(r.px[i], [58, 108, 106, 255], deep);
            // Slow bright ripples, thin as thread.
            let v = (x as f32 * 0.05 + (y as f32 * 0.09).sin() * 2.2).sin() + (y as f32 * 0.17 + (x as f32 * 0.031).sin() * 2.6).sin();
            if v.abs() < 0.1 {
                c = blend(c, [184, 222, 208, 255], 0.4);
            }
            r.px[i] = c;
        }
    }
}

/// The ring round something standing in the water.
fn ripple(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32) {
    if !r.render_pixels {
        return;
    }
    for (s, a) in [(1.0f32, 120u8), (1.22, 60)] {
        let n = (rx * s * 5.0) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            r.tint_rect_px((cx + t.cos() * rx * s) as isize, (cy + t.sin() * ry * s) as isize, 2, 1, [214, 240, 226, a]);
        }
    }
}

fn lily(r: &mut HiResRoom, x: f32, y: f32, s: f32, bloom: bool) {
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(x + 2.0, y + 3.0, s, s * 0.6, [34, 70, 66, 255]);
    r.ellipse_px(x, y, s, s * 0.6, LEAF_DK);
    r.ellipse_px(x - 0.6, y - 0.8, s - 1.6, s * 0.6 - 1.4, [104, 156, 82, 255]);
    stroke(r, &[(x, y), (x + s * 0.9, y + s * 0.24)], 1.6, 2.6, [58, 108, 100, 255]);
    if bloom {
        for k in 0..7 {
            let a = k as f32 / 7.0 * std::f32::consts::TAU;
            r.ellipse_px(x - s * 0.2 + a.cos() * 5.0, y - 5.0 + a.sin() * 3.4, 3.4, 2.4, if k % 2 == 0 { [250, 240, 244, 255] } else { [236, 190, 212, 255] });
        }
        r.ellipse_px(x - s * 0.2, y - 6.0, 2.6, 2.0, MUSTARD);
    }
}

// ---------------------------------------------------------------------------
// What the camp was furnished with
// ---------------------------------------------------------------------------

fn letters(r: &mut HiResRoom, x: isize, y: isize, s: &str, scale: isize, ink: Rgba) {
    for (dx, dy) in crate::village::sign_dots(s).0 {
        r.rect_px(x + dx * scale, y + dy * scale, scale, scale, ink);
    }
}

fn wide(s: &str, scale: isize) -> isize {
    crate::village::sign_dots(s).1 * scale
}

/// Writing on a board on the back wall.
fn board(r: &mut HiResRoom, cx: isize, s: &str, back: Rgba, ink: Rgba) {
    if !r.render_pixels {
        return;
    }
    let w = wide(s, 2);
    r.rect_px(cx - w / 2 - 8, 6, w + 16, 20, OUT);
    r.rect_px(cx - w / 2 - 6, 8, w + 12, 16, back);
    r.hline_px(cx - w / 2 - 6, cx + w / 2 + 5, 8, shade(back, 26));
    letters(r, cx - w / 2, 11, s, 2, ink);
}

/// A cabin's banner: a long pennant with its animal's name on.
fn banner(r: &mut HiResRoom, x: isize, y: isize, s: &str, col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let w = wide(s, 2) + 14;
    for dy in 0..34isize {
        let nick = (dy - 22).max(0);
        for dx in 0..w {
            let from_mid = (dx - w / 2).abs();
            if from_mid < nick * w / 24 {
                continue;
            }
            let edge = dx == 0 || dx == w - 1 || dy == 0 || from_mid < (nick + 2) * w / 24 && nick > 0 || dy == 33;
            r.set_px(x + dx, y + dy, if edge { OUT } else { shade(col, if dx < 4 { 20 } else { -((dy / 6) as i16) * 3 }) });
        }
    }
    letters(r, x + 7, y + 8, s, 2, CREAM);
}

/// Paper flags on a string along the wall, some of them still up.
pub(super) fn bunting(r: &mut HiResRoom, x0: isize, x1: isize, y: isize, salt: usize) {
    r.hanging(|r| {
        if !r.render_pixels {
            return;
        }
        let n = (x1 - x0) / 16;
        for x in x0..x1 {
            let t = (x - x0) as f32 / (x1 - x0) as f32;
            r.rect_px(x, y + ((t * std::f32::consts::PI).sin() * 9.0) as isize, 1, 1, CREAM);
        }
        for k in 0..n {
            if roll(k as usize, salt) < 0.24 {
                continue;
            }
            let x = x0 + k * 16 + 3;
            let t = (x + 4 - x0) as f32 / (x1 - x0) as f32;
            let top = y + ((t * std::f32::consts::PI).sin() * 9.0) as isize;
            let c = BLANKETS[(k as usize + salt) % 6];
            for d in 0..9isize {
                r.rect_px(x + d / 2, top + d, 10 - d, 1, if d == 8 { OUT } else { c });
            }
        }
    });
}

/// A child's drawing, pinned up.
pub(super) fn drawing(r: &mut HiResRoom, x: isize, y: isize, k: usize) {
    if !r.render_pixels {
        return;
    }
    r.rect_px(x, y, 22, 18, OUT);
    r.rect_px(x + 1, y + 1, 20, 16, [246, 240, 218, 255]);
    r.rect_px(x + 10, y - 1, 3, 3, RED);
    match k % 6 {
        0 => {
            r.ellipse_px((x + 16) as f32, (y + 5) as f32, 2.6, 2.6, MUSTARD);
            r.rect_px(x + 4, y + 9, 8, 6, RED);
            for d in 0..4isize {
                r.hline_px(x + 4 + d, x + 11 - d, y + 8 - d, BLUE);
            }
            r.hline_px(x + 2, x + 19, y + 15, LEAF);
        }
        1 => {
            r.rect_px(x + 9, y + 9, 3, 6, PINE_DK);
            r.ellipse_px((x + 10) as f32, (y + 7) as f32, 5.0, 4.4, LEAF);
        }
        2 => {
            // Everyone in the cabin, holding hands. There is one more than there should be.
            for p in 0..5isize {
                let c = if p == 4 { [96, 96, 104, 255] } else { BLANKETS[p as usize] };
                r.rect_px(x + 3 + p * 4, y + 5, 2, 2, OUT);
                r.rect_px(x + 3 + p * 4, y + 7, 2, 5, c);
                r.hline_px(x + 2 + p * 4, x + 5 + p * 4, y + 8, c);
            }
            r.hline_px(x + 2, x + 19, y + 14, LEAF);
        }
        3 => {
            r.ellipse_px((x + 10) as f32, (y + 9) as f32, 6.0, 3.6, BLUE);
            r.rect_px(x + 15, y + 7, 4, 5, BLUE);
            r.rect_px(x + 6, y + 7, 2, 2, OUT);
        }
        4 => {
            r.rect_px(x + 3, y + 11, 16, 5, [96, 150, 190, 255]);
            for d in 0..5isize {
                r.hline_px(x + 9, x + 9 + d, y + 5 + d, RED);
            }
            r.rect_px(x + 6, y + 10, 10, 2, PINE_DK);
        }
        _ => {
            r.ellipse_px((x + 10) as f32, (y + 9) as f32, 5.0, 5.0, PINE_DK);
            r.rect_px(x + 6, y + 3, 3, 3, PINE_DK);
            r.rect_px(x + 12, y + 3, 3, 3, PINE_DK);
            r.rect_px(x + 8, y + 8, 1, 1, CREAM);
            r.rect_px(x + 12, y + 8, 1, 1, CREAM);
        }
    }
}

/// A bunk bed, seen from in front and a little above: six tiles long.
fn bunk(r: &mut HiResRoom, tx: isize, ty: isize, top: Rgba, low: Rgba) {
    r.mark_tiles(tx, ty, 6, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 5, y + 60, 94, 8, [12, 10, 8, 80]);
    for px in [x, x + 88] {
        r.rect_px(px, y - 16, 8, 80, OUT);
        r.rect_px(px + 2, y - 14, 4, 76, PINE_LT);
        r.vline_px(px + 5, y - 14, y + 61, PINE_DK);
    }
    // The lower bed, in the dark under the upper.
    r.rect_px(x + 8, y + 24, 80, 36, [50, 40, 36, 255]);
    r.rect_px(x + 8, y + 38, 80, 18, OUT);
    r.rect_px(x + 9, y + 40, 78, 14, shade(low, -26));
    r.round_rect_px(x + 11, y + 34, 22, 14, 4, OUT);
    r.round_rect_px(x + 12, y + 35, 20, 12, 4, shade(CREAM, -34));
    for sx in (x + 42..x + 84).step_by(12) {
        r.rect_px(sx, y + 40, 4, 14, shade(low, 2));
    }
    r.rect_px(x + 6, y + 54, 84, 8, OUT);
    r.rect_px(x + 7, y + 55, 82, 5, PINE);
    // The upper one.
    r.rect_px(x + 6, y - 8, 84, 36, OUT);
    r.rect_px(x + 8, y - 6, 80, 26, top);
    r.rect_px(x + 8, y - 6, 28, 26, shade(CREAM, -16));
    r.round_rect_px(x + 10, y - 3, 21, 19, 5, OUT);
    r.round_rect_px(x + 11, y - 2, 19, 17, 5, CREAM);
    r.rect_px(x + 34, y - 6, 5, 26, shade(top, 34));
    for sx in (x + 48..x + 86).step_by(13) {
        r.rect_px(sx, y - 6, 5, 26, shade(top, 22));
    }
    r.rect_px(x + 6, y + 19, 84, 9, OUT);
    r.rect_px(x + 7, y + 20, 82, 6, PINE);
    r.hline_px(x + 7, x + 88, y + 20, PINE_LT);
    // Initials cut in the rail.
    for k in 0..5isize {
        r.rect_px(x + 14 + k * 9, y + 22, 3 + k % 2, 2, PINE_DK);
    }
    for lx in [x + 66, x + 81] {
        r.rect_px(lx, y + 14, 4, 50, OUT);
        r.rect_px(lx + 1, y + 14, 2, 49, PINE_LT);
    }
    for ly in (y + 22..y + 60).step_by(10) {
        r.rect_px(x + 69, ly, 13, 4, OUT);
        r.rect_px(x + 69, ly + 1, 13, 2, PINE_LT);
    }
}

/// A camper's trunk, stickers and all.
pub(super) fn trunk(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16);
    r.tint_rect_px(x + 3, y + 28, 43, 6, [12, 10, 8, 76]);
    r.round_rect_px(x, y, 44, 30, 3, OUT);
    r.rect_px(x + 2, y + 2, 40, 11, shade(col, 20));
    r.rect_px(x + 2, y + 15, 40, 13, col);
    for bx in [x + 2, x + 38] {
        r.rect_px(bx, y + 2, 4, 26, shade(col, -40));
    }
    r.rect_px(x + 18, y + 11, 8, 8, OUT);
    r.rect_px(x + 19, y + 12, 6, 6, MUSTARD);
    let h = tile_hash(tx as usize, ty as usize);
    r.ellipse_px((x + 12) as f32, (y + 21) as f32, 4.0, 4.0, CREAM);
    r.ellipse_px((x + 12) as f32, (y + 21) as f32, 2.4, 2.4, BLANKETS[h % 6]);
    r.rect_px(x + 28, y + 18, 8, 6, BLANKETS[(h / 6) % 6]);
    r.rect_px(x + 29, y + 20, 6, 1, CREAM);
}

/// A sleeping bag, its owner's head at `a`. Walked over.
fn bag(r: &mut HiResRoom, a: (f32, f32), b: (f32, f32), wide: f32, col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = (-dy / len, dx / len);
    stroke(r, &[(a.0 + 2.0, a.1 + 3.0), (b.0 + 2.0, b.1 + 3.0)], wide, wide * 0.78, [54, 42, 36, 255]);
    stroke(r, &[a, b], wide, wide * 0.78, OUT);
    stroke(r, &[a, b], wide - 1.6, wide * 0.78 - 1.6, col);
    for k in 1..7 {
        let t = k as f32 / 7.0;
        let (px, py, s) = (a.0 + dx * t, a.1 + dy * t, wide * (0.78 - 0.22 * t));
        stroke(r, &[(px - nx * s, py - ny * s), (px + nx * s, py + ny * s)], 0.7, 0.7, shade(col, -34));
    }
    r.ellipse_px(a.0, a.1, wide * 0.78, wide * 0.67, OUT);
    r.ellipse_px(a.0, a.1, wide * 0.78 - 1.4, wide * 0.67 - 1.4, shade(col, 40));
    r.ellipse_px(a.0 - dx / len * 2.0, a.1 - dy / len * 2.0, wide * 0.5, wide * 0.42, CREAM);
}

/// One of the mess hall's long tables, a bench down each side, still laid.
fn mess_table(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, salt: usize) {
    r.mark_tiles(tx, ty, tw, 4, CellState::Occupied);
    for y in [ty * 16 + 4, ty * 16 + 56] {
        super::furniture::seats_along(r, "bench", tx, y, tw);
    }
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16, tw * 16);
    r.tint_rect_px(x + 6, y + 62, w - 6, 7, [12, 10, 8, 76]);
    for by in [y, y + 52] {
        r.rect_px(x + 6, by, w - 12, 11, OUT);
        r.rect_px(x + 7, by + 1, w - 14, 6, PINE);
        r.hline_px(x + 7, x + w - 8, by + 1, PINE_LT);
        r.rect_px(x + 7, by + 7, w - 14, 3, PINE_DK);
    }
    r.rect_px(x, y + 11, w, 40, OUT);
    r.rect_px(x + 2, y + 13, w - 4, 29, PINE_LT);
    for ly in [y + 20, y + 28, y + 35] {
        r.hline_px(x + 2, x + w - 3, ly, PINE);
    }
    r.rect_px(x + 2, y + 43, w - 4, 6, PINE_DK);
    for k in 0..(w / 44) {
        for (side, py) in [(0usize, y + 19), (1, y + 35)] {
            let h = tile_hash(k as usize * 5 + salt, side + salt * 3);
            let px = x + 20 + k * 44;
            if h % 7 == 0 {
                continue;
            }
            r.ellipse_px(px as f32, py as f32, 10.0, 5.6, OUT);
            r.ellipse_px(px as f32, py as f32, 8.6, 4.6, TIN);
            r.ellipse_px(px as f32, py as f32 + 0.6, 5.8, 2.8, shade(TIN, -28));
            if h % 3 == 0 {
                r.ellipse_px(px as f32, py as f32, 4.0, 2.0, [122, 92, 54, 255]);
            }
            let cup = BLANKETS[h / 7 % 6];
            if h % 5 == 1 {
                // Knocked over, long dry.
                r.rect_px(px + 13, py - 1, 9, 6, OUT);
                r.rect_px(px + 14, py, 7, 4, cup);
            } else {
                r.rect_px(px + 13, py - 5, 8, 9, OUT);
                r.rect_px(px + 14, py - 4, 6, 7, cup);
                r.rect_px(px + 15, py - 4, 4, 2, DARK);
            }
            r.vline_px(px - 13, py - 3, py + 3, shade(TIN, 34));
        }
    }
}

/// A canoe seen from above, end to end; `up` is its own way up, with its thwarts showing.
fn canoe(r: &mut HiResRoom, a: (f32, f32), b: (f32, f32), half: f32, col: Rgba, up: bool) {
    if !r.render_pixels {
        return;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = (dx / len, dy / len);
    let mut pass = |grow: f32, off: (f32, f32), c: Rgba, from: f32, to: f32| {
        let n = len as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            if t < from || t > to {
                continue;
            }
            let w = half * (1.0 - (2.0 * t - 1.0).abs().powf(2.6)) + grow;
            if w > 0.4 {
                r.ellipse_px(a.0 + dx * t + off.0, a.1 + dy * t + off.1, w, w, c);
            }
        }
    };
    pass(2.0, (4.0, 7.0), [44, 40, 40, 255], 0.0, 1.0);
    pass(2.0, (0.0, 0.0), OUT, 0.0, 1.0);
    pass(0.0, (0.0, 0.0), col, 0.0, 1.0);
    if up {
        pass(-3.0, (0.0, 0.0), shade(PINE_DK, -34), 0.05, 0.95);
        pass(-5.4, (0.0, 1.6), PINE_DK, 0.08, 0.92);
        let (nx, ny) = (-uy, ux);
        for t in [0.26f32, 0.5, 0.74] {
            let (px, py, w) = (a.0 + dx * t, a.1 + dy * t, half * 0.84);
            stroke(r, &[(px - nx * w, py - ny * w), (px + nx * w, py + ny * w)], 3.4, 3.4, OUT);
            stroke(r, &[(px - nx * w, py - ny * w), (px + nx * w, py + ny * w)], 2.0, 2.0, PINE_LT);
        }
    } else {
        pass(-half * 0.42, (-half * 0.16, -half * 0.2), shade(col, 22), 0.1, 0.9);
        stroke(r, &[(a.0 + dx * 0.06, a.1 + dy * 0.06), (b.0 - dx * 0.06, b.1 - dy * 0.06)], 1.6, 1.6, shade(col, 52));
        stroke(r, &[(a.0 + dx * 0.4 + uy * half * 0.5, a.1 + dy * 0.4 - ux * half * 0.5), (a.0 + dx * 0.6 + uy * half * 0.5, a.1 + dy * 0.6 - ux * half * 0.5)], 2.4, 2.4, CREAM);
    }
}

fn paddle(r: &mut HiResRoom, a: (f32, f32), b: (f32, f32), col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let at = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    stroke(r, &[a, b], 1.6, 1.6, OUT);
    stroke(r, &[at(0.7), b], 3.2, 4.2, OUT);
    stroke(r, &[a, b], 0.8, 0.8, PINE_LT);
    stroke(r, &[at(0.72), b], 2.2, 3.2, col);
    stroke(r, &[at(0.86), at(0.9)], 2.8, 3.0, CREAM);
}

/// An upright piano, half its keys gone.
pub(super) fn piano(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 3, CellState::Occupied);
    r.seat("piano stool", tx * 16 + 47, ty * 16 + 42);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 18);
    r.tint_rect_px(x + 5, y + 62, 92, 8, [12, 10, 8, 80]);
    r.rect_px(x, y, 94, 62, OUT);
    r.rect_px(x + 2, y + 2, 90, 28, [112, 70, 46, 255]);
    r.rect_px(x + 2, y + 2, 90, 4, [152, 100, 66, 255]);
    r.stroke_rect_px(x + 8, y + 9, 34, 17, [78, 46, 32, 255]);
    r.stroke_rect_px(x + 52, y + 9, 34, 17, [78, 46, 32, 255]);
    r.rect_px(x - 2, y + 30, 98, 15, OUT);
    for k in 0..23isize {
        let gone = tile_hash(k as usize, 77) % 5 == 0;
        r.rect_px(x + 1 + k * 4, y + 32, 3, 10, if gone { DARK } else { [240, 234, 216, 255] });
        if k % 7 != 2 && k % 7 != 6 && !gone {
            r.rect_px(x + 3 + k * 4, y + 32, 2, 6, OUT);
        }
    }
    r.rect_px(x + 2, y + 45, 90, 15, [90, 54, 38, 255]);
    r.rect_px(x + 34, y + 56, 26, 4, MUSTARD);
}

/// The chore wheel. It has stopped on the washing-up.
fn chore_wheel(r: &mut HiResRoom, cx: f32, cy: f32) {
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(cx, cy, 15.0, 15.0, OUT);
    for y in -13..=13isize {
        for x in -13..=13isize {
            if x * x + y * y <= 169 {
                let a = ((y as f32).atan2(x as f32) / std::f32::consts::TAU).rem_euclid(1.0) * 6.0;
                let line = a.fract() < 0.08 && x * x + y * y > 6;
                r.set_px(cx as isize + x, cy as isize + y, if line { CREAM } else { BLANKETS[a as usize % 6] });
            }
        }
    }
    stroke(r, &[(cx, cy), (cx + 7.0, cy - 8.0)], 1.8, 1.0, OUT);
    r.ellipse_px(cx, cy, 2.4, 2.4, OUT);
}

/// An easel's worth of poster paint, dried up in its pots.
pub(super) fn paint_pots(r: &mut HiResRoom, x: isize, y: isize, n: isize) {
    if !r.render_pixels {
        return;
    }
    for k in 0..n {
        let (px, c) = (x + k * 13, BLANKETS[(k as usize * 5 + x as usize) % 6]);
        r.rect_px(px, y, 11, 12, OUT);
        r.rect_px(px + 1, y + 1, 9, 10, TIN);
        r.rect_px(px + 1, y + 1, 9, 4, c);
        r.rect_px(px + 3, y + 5, 2, 4, c);
        if k % 2 == 0 {
            stroke(r, &[((px + 6) as f32, (y + 2) as f32), ((px + 11) as f32, (y - 9) as f32)], 1.4, 1.0, PINE_LT);
        }
    }
}

/// Mushrooms, a little ring of them.
fn mushrooms(r: &mut HiResRoom, x: f32, y: f32) {
    if !r.render_pixels {
        return;
    }
    for (dx, dy, s) in [(0.0f32, 0.0f32, 6.0f32), (12.0, 5.0, 4.4), (-11.0, 6.0, 4.0), (6.0, 13.0, 5.0)] {
        r.rect_px((x + dx - 1.6) as isize, (y + dy) as isize, 4, (s * 1.4) as isize, CREAM);
        r.ellipse_px(x + dx, y + dy, s + 1.4, s * 0.72 + 1.2, OUT);
        r.ellipse_px(x + dx, y + dy, s, s * 0.72, RED);
        r.rect_px((x + dx - 2.0) as isize, (y + dy - 2.0) as isize, 2, 2, CREAM);
        r.rect_px((x + dx + 2.0) as isize, (y + dy) as isize, 2, 1, CREAM);
    }
}

/// A lamp still burning, and the light round it.
fn lantern(r: &mut HiResRoom, x: f32, y: f32) {
    if !r.render_pixels {
        return;
    }
    for k in (0..8).rev() {
        let rad = 16.0 + k as f32 * 15.0;
        for dy in -(rad as isize)..rad as isize {
            let half = (rad * rad - (dy * dy) as f32).max(0.0).sqrt() as isize;
            r.tint_rect_px(x as isize - half, y as isize + dy, half * 2, 1, [255, 196, 100, 13]);
        }
    }
    r.rect_px(x as isize - 8, y as isize - 12, 16, 24, OUT);
    r.rect_px(x as isize - 6, y as isize - 8, 12, 15, [255, 216, 120, 255]);
    r.rect_px(x as isize - 3, y as isize - 4, 6, 9, [255, 250, 214, 255]);
    r.rect_px(x as isize - 7, y as isize + 8, 14, 3, RED);
    r.rect_px(x as isize - 5, y as isize - 11, 10, 3, RED);
    stroke(r, &[(x - 6.0, y - 13.0), (x, y - 20.0), (x + 6.0, y - 13.0)], 1.4, 1.4, OUT);
}

/// The oak that came up through the floor, or down through the roof, and stayed. Its foot is at
/// (cx, foot); it goes up out of the top of the room.
fn great_tree(r: &mut HiResRoom, cx: f32, foot: f32) {
    let (tx, ty) = (cx as isize / 16, foot as isize / 16);
    r.mark_tiles(tx - 3, 2, 7, ty - 2, CellState::Occupied);
    r.mark_tiles(tx - 5, ty - 1, 11, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    const BARK: Rgba = [112, 88, 66, 255];
    // Boards heaved up round it.
    for k in 0..14 {
        let a = k as f32 / 14.0 * std::f32::consts::TAU;
        let (x, y) = (cx + a.cos() * 104.0, foot - 6.0 + a.sin() * 40.0);
        stroke(r, &[(x, y), (x + a.cos() * 40.0, y + a.sin() * 18.0 - 6.0)], 6.4, 5.6, OUT);
        stroke(r, &[(x, y), (x + a.cos() * 40.0, y + a.sin() * 18.0 - 6.0)], 4.6, 4.0, if k % 2 == 0 { PINE } else { PINE_DK });
    }
    r.ellipse_px(cx, foot - 4.0, 110.0, 42.0, OUT);
    r.ellipse_px(cx, foot - 4.0, 106.0, 39.0, [84, 66, 48, 255]);
    r.ellipse_px(cx, foot - 8.0, 98.0, 33.0, [108, 118, 62, 255]);
    for (x, y) in [(-96.0f32, 8.0f32), (-66.0, 26.0), (-22.0, 30.0), (30.0, 32.0), (72.0, 22.0), (100.0, 4.0)] {
        limb(r, &[(cx + x * 0.3, foot - 34.0), (cx + x * 0.62, foot - 10.0 + y * 0.3), (cx + x, foot + y * 0.5)], 17.0, 4.0, BARK);
    }
    limb(r, &[(cx, foot - 20.0), (cx - 4.0, foot - 150.0), (cx + 2.0, -20.0)], 46.0, 38.0, BARK);
    for k in 0..30 {
        let x = cx - 40.0 + roll(k, 41) * 78.0;
        let y = 10.0 + roll(k, 42) * (foot - 60.0);
        let long = 20.0 + roll(k, 43) * 46.0;
        stroke(r, &[(x, y), (x + roll(k, 44) * 6.0 - 3.0, (y + long).min(foot - 24.0))], 1.6, 0.8, if k % 3 == 0 { shade(BARK, 26) } else { shade(BARK, -36) });
    }
    // A hollow, with something bright-eyed in it.
    r.ellipse_px(cx + 6.0, foot - 126.0, 15.0, 20.0, OUT);
    r.ellipse_px(cx + 7.0, foot - 124.0, 12.0, 16.0, [28, 22, 24, 255]);
    for ex in [cx + 2.0, cx + 11.0] {
        r.ellipse_px(ex, foot - 126.0, 2.4, 2.4, [255, 224, 120, 255]);
        r.rect_px(ex as isize, foot as isize - 127, 1, 3, OUT);
    }
    // Moss up one side.
    for k in 0..90 {
        let y = 6.0 + roll(k, 45) * (foot - 40.0);
        let x = cx - 44.0 + roll(k, 46) * roll(k, 47) * 44.0;
        r.ellipse_px(x, y, 4.0, 2.4, [MOSS, LEAF_DK, LEAF][k % 3]);
    }
}

/// Leaves: a bough across the top of the room.
fn bough(r: &mut HiResRoom, x0: f32, x1: f32, deep: f32, salt: usize) {
    if !r.render_pixels {
        return;
    }
    let n = ((x1 - x0) / 7.0) as usize;
    for (tone, lift) in [(LEAF_DK, 0.0f32), (LEAF, 6.0), (LEAF_LT, 13.0)] {
        for k in 0..n {
            let t = k as f32 / n as f32;
            let hang = deep * (0.35 + 0.65 * (t * std::f32::consts::PI).sin()) * (0.5 + roll(k, salt) * 0.6) - lift;
            let x = x0 + (x1 - x0) * t + roll(k, salt + 1) * 9.0;
            let mut y = -4.0f32;
            while y < hang {
                let s = 7.0 + roll(k + y as usize, salt + 2) * 5.0;
                if tone == LEAF_DK {
                    r.ellipse_px(x, y, s + 2.0, s * 0.8 + 2.0, shade(LEAF_DK, -30));
                }
                if tone == LEAF_DK || roll(k + y as usize * 3, salt + 4) > 0.42 {
                    r.ellipse_px(x - lift * 0.2, y - lift * 0.2, s * if tone == LEAF_DK { 1.0 } else { 0.62 }, s * if tone == LEAF_DK { 0.8 } else { 0.46 }, tone);
                }
                y += 9.0;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Who lives here now
// ---------------------------------------------------------------------------

/// A raccoon sitting up with something in its paws, its seat at (x, y).
fn raccoon(r: &mut HiResRoom, x: f32, y: f32, left: bool, find: Rgba) {
    r.at_size(0.5, x, y, |r| {
        r.stood_on(x - 14.0, x + 14.0, y, 16.0);
        if !r.render_pixels {
            return;
        }
        const FUR: Rgba = [128, 126, 128, 255];
        let s = if left { -1.0 } else { 1.0 };
        r.ellipse_px(x + 4.0, y + 2.0, 21.0, 6.0, [46, 40, 38, 255]);
        let tail = |t: f32| (x - s * (8.0 + t * 26.0), y - 4.0 - (t * 2.6).sin() * 11.0);
        for (g, inner) in [(2.0f32, false), (0.0, true)] {
            for k in 0..=24 {
                let t = k as f32 / 24.0;
                let (px, py) = tail(t);
                let c = if !inner { OUT } else if (t * 6.4) as usize % 2 == 0 { [66, 60, 64, 255] } else { [172, 168, 164, 255] };
                r.ellipse_px(px, py, 7.0 - t * 2.4 + g, 6.4 - t * 2.4 + g, c);
            }
        }
        limb(r, &[(x, y - 9.0), (x + s, y - 22.0)], 13.0, 9.6, FUR);
        r.ellipse_px(x + s * 3.0, y - 11.0, 7.0, 9.0, [176, 172, 166, 255]);
        let (hx, hy) = (x + s * 3.0, y - 36.0);
        for e in [-9.0f32, 9.0] {
            r.ellipse_px(hx + e, hy - 9.0, 5.0, 5.4, OUT);
            r.ellipse_px(hx + e, hy - 8.4, 3.0, 3.4, [178, 174, 168, 255]);
        }
        r.ellipse_px(hx, hy, 15.0, 12.0, OUT);
        r.ellipse_px(hx, hy, 13.0, 10.0, FUR);
        r.ellipse_px(hx, hy - 4.6, 10.0, 3.0, [208, 204, 196, 255]);
        for e in [-6.0f32, 6.0] {
            r.ellipse_px(hx + e, hy + 0.4, 5.4, 4.0, [40, 34, 38, 255]);
            r.ellipse_px(hx + e * 0.9, hy, 1.8, 1.8, [250, 236, 190, 255]);
        }
        r.ellipse_px(hx, hy + 5.0, 5.0, 4.0, [214, 210, 202, 255]);
        r.ellipse_px(hx, hy + 3.4, 2.4, 1.7, OUT);
        // What it has found, held in both paws.
        let (fx, fy) = (x + s * 8.0, y - 18.0);
        r.ellipse_px(fx, fy, 6.4, 5.4, OUT);
        r.ellipse_px(fx, fy, 5.0, 4.0, find);
        for p in [-5.0f32, 5.0] {
            r.ellipse_px(fx + p, fy + 3.0, 3.4, 3.0, OUT);
            r.ellipse_px(fx + p, fy + 3.0, 2.2, 1.9, [70, 64, 68, 255]);
        }
    });
}

/// A barn owl on its perch, its feet at (x, y).
fn owl(r: &mut HiResRoom, x: f32, y: f32, s: f32, asleep: bool) {
    if !r.render_pixels {
        return;
    }
    const BUFF: Rgba = [212, 164, 98, 255];
    r.ellipse_px(x, y - 17.0 * s, 13.0 * s + 2.0, 19.0 * s + 2.0, OUT);
    r.ellipse_px(x, y - 17.0 * s, 13.0 * s, 19.0 * s, BUFF);
    r.ellipse_px(x, y - 14.0 * s, 8.6 * s, 15.0 * s, [248, 238, 214, 255]);
    for k in 0..9 {
        r.rect_px((x + (roll(k, 61) - 0.5) * 12.0 * s) as isize, (y - (4.0 + roll(k, 62) * 18.0) * s) as isize, 2, 2, [150, 110, 66, 255]);
    }
    for side in [-1.0f32, 1.0] {
        stroke(r, &[(x + side * 11.0 * s, y - 24.0 * s), (x + side * 10.0 * s, y - 4.0 * s)], 4.0 * s, 2.0 * s, shade(BUFF, -40));
    }
    // The heart-shaped face.
    let hy = y - 34.0 * s;
    r.ellipse_px(x, hy, 14.0 * s + 1.6, 12.0 * s + 1.6, OUT);
    r.ellipse_px(x, hy, 14.0 * s, 12.0 * s, BUFF);
    for side in [-1.0f32, 1.0] {
        r.ellipse_px(x + side * 5.0 * s, hy, 6.6 * s, 8.4 * s, [252, 246, 232, 255]);
    }
    for side in [-1.0f32, 1.0] {
        if asleep {
            r.hline_px((x + side * 5.0 * s - 3.0) as isize, (x + side * 5.0 * s + 2.0) as isize, hy as isize, OUT);
        } else {
            r.ellipse_px(x + side * 5.0 * s, hy - 1.0, 3.0 * s, 3.4 * s, OUT);
            r.rect_px((x + side * 5.0 * s) as isize, (hy - 3.0) as isize, 1, 1, [255, 255, 255, 255]);
        }
    }
    stroke(r, &[(x, hy + 1.0), (x, hy + 6.0 * s)], 1.8 * s, 0.8, [196, 140, 90, 255]);
    for side in [-4.0f32, 4.0] {
        r.rect_px((x + side * s - 2.0) as isize, y as isize - 1, 4, 3, MUSTARD);
    }
}

/// A fox curled nose to tail, or a cub if `s` is small.
fn fox(r: &mut HiResRoom, x: f32, y: f32, s: f32, left: bool, awake: bool) {
    r.stood_on(x - 24.0 * s, x + 24.0 * s, y, 22.0 * s);
    if !r.render_pixels {
        return;
    }
    const COAT: Rgba = [214, 116, 52, 255];
    let f = if left { -1.0 } else { 1.0 };
    let at = |dx: f32, dy: f32| (x + f * dx * s, y + dy * s);
    r.ellipse_px(x + 3.0, y + 13.0 * s, 34.0 * s, 9.0 * s, [58, 46, 38, 255]);
    let p = at(0.0, 0.0);
    r.ellipse_px(p.0, p.1, 32.0 * s + 2.0, 18.0 * s + 2.0, OUT);
    r.ellipse_px(p.0, p.1, 32.0 * s, 18.0 * s, shade(COAT, -24));
    r.ellipse_px(p.0 - 2.0 * s, p.1 - 3.0 * s, 28.0 * s, 13.0 * s, COAT);
    r.ellipse_px(p.0 - 6.0 * s, p.1 - 8.0 * s, 16.0 * s, 4.6 * s, shade(COAT, 24));
    // The brush, round in front of it, white at the tip.
    let tail = [at(-26.0, 6.0), at(-8.0, 17.0), at(12.0, 16.0), at(23.0, 10.0)];
    stroke(r, &tail, 8.6 * s + 2.0, 6.0 * s + 2.0, OUT);
    stroke(r, &tail, 8.6 * s, 6.0 * s, shade(COAT, 8));
    stroke(r, &[at(14.0, 15.4), at(24.0, 9.6)], 6.4 * s, 4.0 * s, CREAM);
    // The head on top of all that.
    let h = at(17.0, 2.0);
    for e in [-8.0f32, 7.0] {
        let tip = (h.0 + e * 1.15 * s, h.1 - 17.0 * s);
        stroke(r, &[(h.0 + e * s, h.1 - 6.0 * s), tip], 5.4 * s, 1.6, OUT);
        stroke(r, &[(h.0 + e * s, h.1 - 6.0 * s), tip], 3.8 * s, 0.6, DARK);
    }
    r.ellipse_px(h.0, h.1, 13.0 * s + 1.8, 10.0 * s + 1.8, OUT);
    r.ellipse_px(h.0, h.1, 13.0 * s, 10.0 * s, COAT);
    for side in [-1.0f32, 1.0] {
        r.ellipse_px(h.0 + side * 6.6 * s, h.1 + 4.0 * s, 5.4 * s, 4.4 * s, CREAM);
        let (ex, ey) = ((h.0 + side * 5.0 * s) as isize, (h.1 - 0.5 * s) as isize);
        if awake {
            r.rect_px(ex - 1, ey - 1, 3, 3, OUT);
            r.rect_px(ex, ey - 1, 1, 1, [255, 240, 180, 255]);
        } else {
            r.hline_px(ex - (2.0 * s) as isize, ex + (2.0 * s) as isize, ey, OUT);
        }
    }
    r.ellipse_px(h.0, h.1 + 7.0 * s, 2.4 * s, 1.8 * s, OUT);
}

/// The bear in Bear Cabin, asleep on every mattress it could find. Its middle is at (x, y).
fn bear(r: &mut HiResRoom, x: f32, y: f32) {
    r.at_size(0.62, x, y, |r| {
        r.mark_tiles(x as isize / 16 - 7, y as isize / 16 - 4, 14, 8, CellState::Occupied);
        if !r.render_pixels {
            return;
        }
        const FUR: Rgba = [78, 58, 50, 255];
        // The mattresses, any way up, and the blankets off all of them.
        for (dx, dy, w, h, c) in [(-126isize, -44isize, 104isize, 58isize, CREAM), (10, -56, 112, 60, [198, 206, 214, 255]), (-104, 8, 118, 56, [214, 206, 214, 255]), (4, 4, 116, 58, CREAM)] {
            let (mx, my) = (x as isize + dx, y as isize + dy);
            r.round_rect_px(mx + 5, my + 8, w, h, 6, [48, 38, 34, 255]);
            r.round_rect_px(mx, my, w, h, 6, OUT);
            r.round_rect_px(mx + 2, my + 2, w - 4, h - 4, 5, shade(c, -26));
            for sx in (mx + 10..mx + w - 8).step_by(14) {
                r.rect_px(sx, my + 3, 4, h - 6, shade(BLUE, 50));
            }
        }
        bag(r, (x - 96.0, y + 52.0), (x - 20.0, y + 66.0), 18.0, RED);
        r.ellipse_px(x + 6.0, y + 34.0, 104.0, 28.0, [40, 32, 30, 255]);
        // Back and haunch: one great hill of fur.
        r.ellipse_px(x, y - 6.0, 100.0, 54.0, OUT);
        r.ellipse_px(x, y - 6.0, 97.0, 51.0, shade(FUR, -18));
        r.ellipse_px(x - 6.0, y - 14.0, 88.0, 41.0, FUR);
        r.ellipse_px(x - 18.0, y - 30.0, 54.0, 19.0, shade(FUR, 16));
        for k in 0..150 {
            let a = roll(k, 71) * std::f32::consts::TAU;
            let d = roll(k, 72).sqrt();
            let (px, py) = (x + a.cos() * d * 90.0, y - 8.0 + a.sin() * d * 45.0);
            stroke(r, &[(px, py), (px + 5.0, py + 7.0)], 1.3, 0.7, if k % 3 == 0 { shade(FUR, 28) } else { shade(FUR, -26) });
        }
        limb(r, &[(x - 74.0, y + 16.0), (x - 40.0, y + 38.0), (x - 8.0, y + 40.0)], 21.0, 15.0, FUR);
        for k in 0..4 {
            r.ellipse_px(x + 2.0 + k as f32 * 1.2, y + 31.0 + k as f32 * 5.0, 5.0, 3.6, shade(FUR, 30));
        }
        // The head on a foreleg.
        limb(r, &[(x + 92.0, y + 14.0), (x + 70.0, y + 42.0), (x + 36.0, y + 46.0)], 18.0, 14.0, FUR);
        let (hx, hy) = (x + 62.0, y + 14.0);
        for (ex, ey) in [(-26.0f32, -23.0f32), (22.0, -25.0)] {
            r.ellipse_px(hx + ex, hy + ey, 12.0, 11.0, OUT);
            r.ellipse_px(hx + ex, hy + ey, 10.0, 9.0, FUR);
            r.ellipse_px(hx + ex, hy + ey + 2.0, 5.4, 4.8, [150, 112, 90, 255]);
        }
        r.ellipse_px(hx, hy, 37.0, 30.0, OUT);
        r.ellipse_px(hx, hy, 34.6, 27.6, FUR);
        r.ellipse_px(hx - 4.0, hy - 10.0, 24.0, 13.0, shade(FUR, 14));
        r.ellipse_px(hx - 4.0, hy + 14.0, 19.0, 13.0, OUT);
        r.ellipse_px(hx - 4.0, hy + 13.6, 17.4, 11.6, [186, 150, 112, 255]);
        r.ellipse_px(hx - 4.0, hy + 7.0, 7.6, 5.0, OUT);
        r.ellipse_px(hx - 6.0, hy + 5.6, 2.4, 1.4, [120, 110, 112, 255]);
        stroke(r, &[(hx - 4.0, hy + 11.0), (hx - 4.0, hy + 18.0), (hx + 4.0, hy + 21.0)], 1.2, 1.0, OUT);
        for ex in [-19.0f32, 12.0] {
            stroke(r, &[(hx + ex, hy - 3.0), (hx + ex + 4.0, hy - 0.6), (hx + ex + 9.0, hy - 3.0)], 1.5, 1.5, OUT);
        }
        // Snoring.
        for (dx, dy, s) in [(30isize, -52isize, 2isize), (52, -76, 3), (82, -108, 4)] {
            letters(r, hx as isize + dx, hy as isize + dy, "Z", s, CREAM);
        }
    });
}

/// An otter on its back in the water with a clam on its chest.
fn otter(r: &mut HiResRoom, x: f32, y: f32, left: bool, find: Rgba) {
    r.at_size(0.52, x, y, |r| {
        if !r.render_pixels {
            return;
        }
        const FUR: Rgba = [124, 86, 58, 255];
        let f = if left { -1.0 } else { 1.0 };
        ripple(r, x, y + 2.0, 50.0, 19.0);
        limb(r, &[(x + f * 26.0, y), (x + f * 42.0, y + 3.0), (x + f * 58.0, y - 2.0)], 7.0, 3.0, shade(FUR, -14));
        limb(r, &[(x - f * 16.0, y), (x + f * 24.0, y + 1.0)], 13.0, 11.0, FUR);
        r.ellipse_px(x + f * 4.0, y - 1.0, 21.0, 7.4, [196, 162, 122, 255]);
        for dy in [-9.0f32, 9.0] {
            limb(r, &[(x + f * 24.0, y + dy * 0.5), (x + f * 35.0, y + dy)], 5.0, 4.4, shade(FUR, -20));
        }
        r.ellipse_px(x - f * 2.0, y - 2.0, 7.0, 6.0, OUT);
        r.ellipse_px(x - f * 2.0, y - 2.0, 5.4, 4.6, find);
        for dy in [-7.0f32, 6.0] {
            limb(r, &[(x - f * 12.0, y + dy), (x - f * 4.0, y + dy * 0.6)], 3.6, 3.0, shade(FUR, -12));
        }
        let hx = x - f * 28.0;
        for dy in [-9.0f32, 9.0] {
            r.ellipse_px(hx - f * 2.0, y + dy, 3.6, 3.4, OUT);
            r.ellipse_px(hx - f * 2.0, y + dy, 2.2, 2.0, FUR);
        }
        r.ellipse_px(hx, y, 13.0, 11.6, OUT);
        r.ellipse_px(hx, y, 11.4, 10.0, shade(FUR, 10));
        r.ellipse_px(hx + f * 4.0, y, 6.6, 7.0, [220, 194, 156, 255]);
        r.ellipse_px(hx + f * 5.0, y, 2.6, 2.2, OUT);
        for dy in [-5.0f32, 5.0] {
            r.rect_px((hx - f * 1.0) as isize, (y + dy) as isize - 1, 3, 3, OUT);
            r.rect_px((hx - f * 1.0) as isize, (y + dy) as isize - 1, 1, 1, [255, 255, 255, 255]);
        }
    });
}

pub(super) fn squirrel(r: &mut HiResRoom, x: f32, y: f32, left: bool) {
    r.at_size(0.5, x, y, |r| {
        r.stood_on(x - 9.0, x + 9.0, y, 14.0);
        if !r.render_pixels {
            return;
        }
        const FUR: Rgba = [168, 100, 60, 255];
        let f = if left { -1.0 } else { 1.0 };
        let tail = [(x - f * 7.0, y - 3.0), (x - f * 15.0, y - 13.0), (x - f * 12.0, y - 25.0), (x - f * 5.0, y - 27.0)];
        stroke(r, &tail, 6.4, 7.4, OUT);
        stroke(r, &tail, 4.8, 5.8, shade(FUR, 22));
        limb(r, &[(x, y - 5.0), (x + f * 2.0, y - 13.0)], 6.4, 5.0, FUR);
        r.ellipse_px(x + f * 4.0, y - 8.0, 3.4, 5.0, CREAM);
        r.ellipse_px(x + f * 5.0, y - 20.0, 7.0, 6.0, OUT);
        r.ellipse_px(x + f * 5.0, y - 20.0, 5.6, 4.6, FUR);
        r.rect_px((x + f * 2.0) as isize - 1, (y - 28.0) as isize, 3, 5, OUT);
        r.rect_px((x + f * 7.0) as isize, (y - 21.0) as isize, 2, 2, OUT);
        r.ellipse_px(x + f * 9.0, y - 11.0, 3.4, 3.4, OUT);
        r.ellipse_px(x + f * 9.0, y - 11.0, 2.2, 2.2, [142, 96, 50, 255]);
    });
}

pub(super) fn frog(r: &mut HiResRoom, x: f32, y: f32) {
    r.at_size(0.55, x, y, |r| {
        if !r.render_pixels {
            return;
        }
        r.ellipse_px(x, y, 8.0, 5.6, OUT);
        r.ellipse_px(x, y, 6.6, 4.4, [110, 168, 74, 255]);
        for e in [-4.0f32, 4.0] {
            r.ellipse_px(x + e, y - 5.0, 3.2, 3.0, OUT);
            r.ellipse_px(x + e, y - 5.0, 2.0, 1.9, [232, 220, 110, 255]);
            r.rect_px((x + e) as isize, y as isize - 6, 1, 2, OUT);
            r.ellipse_px(x + e * 1.7, y + 3.0, 3.0, 2.0, [86, 138, 60, 255]);
        }
    });
}

// ---------------------------------------------------------------------------
// The ten
// ---------------------------------------------------------------------------

pub(super) const MESS_SPOTS: [(f32, f32, &str); 5] = [
    (0.10, 0.24, "Finding out which piano keys still play"),
    (0.66, 0.36, "Asking the raccoon what's for supper"),
    (0.50, 0.60, "Standing in the light where the roof came down"),
    (0.20, 0.86, "Counting the places laid. Counting again"),
    (0.86, 0.86, "Seeing whose turn it was to wash up"),
];

pub(super) fn build_mess_hall(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    // The kitchen, behind its hatch.
    r.fill_floor(47, 2, 32, 9, lino([148, 178, 152, 255]));
    kitchen_stove(&mut r, 50, 3);
    kitchen_stove(&mut r, 56, 3);
    kitchen_sink(&mut r, 63, 3);
    fridge(&mut r, 73, 3);
    service_counter_h(&mut r, 47, 11, 27, PINE_LT, GREEN, MUSTARD);
    piano(&mut r, 4, 4);
    for (k, (x, y, w)) in [(4, 13, 25), (4, 22, 25), (4, 31, 25), (52, 19, 24), (52, 28, 24), (52, 37, 24)].into_iter().enumerate() {
        mess_table(&mut r, x, y, w, k * 11 + 3);
    }
    gone_wild(&mut r, 420);
    bunting(&mut r, 190, 740, 30, 3);
    for (x, s, c) in [(210isize, "OWL", PLUM), (300, "FOX", [204, 112, 50, 255]), (390, "BEAR", [118, 84, 60, 255]), (490, "OTTER", BLUE)] {
        banner(&mut r, x, 4, s, c);
    }
    board(&mut r, 1000, "TACO NIGHT", [54, 82, 66, 255], CREAM);
    chore_wheel(&mut r, 1200.0, 16.0);
    sunlit(&mut r, 636.0, 452.0, 136.0, 104.0, 5);
    motes(&mut r, 480, 60, 260, 380, 8);
    ivy(&mut r, 1, 3, 4);
    ivy(&mut r, 70, 9, 6);
    fern(&mut r, 60.0, 740.0, 40.0);
    fern(&mut r, 1226.0, 742.0, 44.0);
    fallen_boards(&mut r, 700, 560, 3);
    fallen_boards(&mut r, 470, 640, 8);
    // Supper, thirty years late.
    raccoon(&mut r, 930.0, 326.0, false, RED);
    raccoon(&mut r, 1020.0, 330.0, true, MUSTARD);
    raccoon(&mut r, 1160.0, 474.0, true, CREAM);
    raccoon(&mut r, 212.0, 520.0, false, [122, 92, 54, 255]);
    squirrel(&mut r, 820.0, 184.0, false);
    mushrooms(&mut r, 740.0, 690.0);
    r
}

pub(super) const OFFICE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.30, "Counting the names on the board. One too many"),
    (0.50, 0.30, "Looking for a left shoe in the lost and found"),
    (0.84, 0.32, "Holding down the button and saying hello"),
    (0.24, 0.80, "Reading a postcard home that never went"),
    (0.76, 0.80, "Finding themselves on the map of the camp"),
];

pub(super) fn build_camp_office(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, boards());
    r.draw_v_partition(52, 2, 24, &pal);
    r.carve_v_doorway(52, 14, 6, boards(), &pal);
    r.draw_h_partition(53, 79, 24, &pal);
    r.carve_h_doorway(62, 24, 6, boards(), &pal);
    service_counter_h(&mut r, 4, 15, 20, PINE_LT, GREEN, MUSTARD);
    office_desk(&mut r, 6, 6, false);
    locker_bank(&mut r, 14, 3, 8, [116, 138, 120, 255]);
    office_desk(&mut r, 57, 6, false);
    bookshelf(&mut r, 70, 3, 7);
    armchair(&mut r, 73, 16, RED, shade(RED, 24), shade(RED, -40));
    sofa_h(&mut r, 5, 41, 9, GREEN, shade(GREEN, 28), shade(GREEN, -30), MUSTARD);
    ornate_rug(&mut r, 29, 22, 20, 13, GREEN, MUSTARD, shade(GREEN, 18), CREAM);
    banquet_table(&mut r, 62, 34, 11, 4, PINE, CREAM, false);
    bookshelf(&mut r, 20, 30, 7);
    gone_wild(&mut r, 260);
    board(&mut r, 196, "HEAD COUNT", [54, 82, 66, 255], CREAM);
    r.mark_tiles(4, 27, 14, 2, CellState::Occupied);
    if r.render_pixels {
        // The blackboard where they did it: 32 in the morning, and then not.
        r.rect_px(464, 0, 176, 34, OUT);
        r.rect_px(467, 2, 170, 29, [52, 74, 64, 255]);
        r.rect_px(467, 2, 170, 1, PINE_LT);
        for (k, (s, c)) in [("32", CREAM), ("32", CREAM), ("33", MUSTARD), ("33", RED)].into_iter().enumerate() {
            let x = 478 + k as isize * 41;
            letters(&mut r, x, 9, s, 3, c);
            if k == 3 {
                for d in 0..2isize {
                    r.hline_px(x - 5, x + 25, 26 + d * 2, RED);
                }
            }
        }
        // Pigeonholes, a letter still in most of them.
        let (x, y) = (64isize, 420isize);
        r.tint_rect_px(x + 6, y + 48, 222, 7, [12, 10, 8, 80]);
        r.rect_px(x, y, 226, 48, OUT);
        for row in 0..3isize {
            for k in 0..14isize {
                let (cx, cy) = (x + 3 + k * 16, y + 3 + row * 15);
                r.rect_px(cx, cy, 13, 12, [58, 42, 34, 255]);
                let h = tile_hash(k as usize + 9, row as usize + 3);
                if h % 5 != 0 {
                    r.rect_px(cx + 2, cy + 4, 9, 7, if h % 3 == 0 { [226, 190, 170, 255] } else { CREAM });
                    r.rect_px(cx + 8, cy + 5, 2, 2, RED);
                    r.hline_px(cx + 3, cx + 7, cy + 8, [120, 110, 100, 255]);
                }
            }
        }
        // Every key on its hook but one.
        r.rect_px(858, 4, 92, 25, OUT);
        r.rect_px(860, 6, 88, 21, PINE_LT);
        for k in 0..8isize {
            let x = 866 + k * 11;
            r.rect_px(x, 8, 2, 3, OUT);
            if k != 5 {
                r.ellipse_px(x as f32 + 1.0, 14.0, 3.0, 3.0, MUSTARD);
                r.rect_px(x, 16, 2, 8, MUSTARD);
                r.rect_px(x + 2, 20, 2, 2, MUSTARD);
            }
        }
        // The loudspeaker, and the microphone under it.
        for k in 0..18isize {
            r.vline_px(1010 + k, 16 - k / 2, 18 + k / 2, if k < 2 { OUT } else { shade(TIN, 20 - k as i16 * 3) });
        }
        r.vline_px(1028, 5, 28, OUT);
        r.rect_px(960, 104, 12, 5, OUT);
        r.rect_px(965, 88, 3, 18, TIN);
        r.ellipse_px(966.0, 86.0, 5.0, 6.0, OUT);
        r.ellipse_px(966.0, 86.0, 3.6, 4.6, TIN);
        r.rect_px(980, 100, 8, 8, OUT);
        r.rect_px(981, 101, 6, 6, RED);
        // The map of the camp on the big table.
        let (x, y) = (62 * 16 + 14, 34 * 16 + 6);
        r.rect_px(x, y, 146, 44, OUT);
        r.rect_px(x + 1, y + 1, 144, 42, [196, 206, 158, 255]);
        r.ellipse_px((x + 96) as f32, (y + 26) as f32, 30.0, 12.0, [92, 148, 164, 255]);
        r.rect_px(x + 90, y + 12, 3, 12, PINE_DK);
        for (dx, dy) in [(20isize, 12isize), (36, 8), (52, 14), (30, 24), (14, 28), (48, 26), (118, 10), (132, 20)] {
            r.rect_px(x + dx, y + dy, 7, 5, OUT);
            r.rect_px(x + dx + 1, y + dy + 1, 5, 3, PINE);
        }
        for k in 0..13isize {
            r.rect_px(x + 6 + k * 6, y + 20 + ((k * 5) % 7) / 2, 3, 1, PINE_DK);
        }
        r.ellipse_px((x + 40) as f32, (y + 19) as f32, 2.6, 2.6, RED);
    }
    // The lost and found: thirty years of single shoes.
    r.mark_tiles(33, 4, 9, 4, CellState::Occupied);
    if r.render_pixels {
        r.rect_px(528, 84, 144, 42, OUT);
        r.rect_px(530, 86, 140, 38, PINE);
        for sx in (546..668isize).step_by(18) {
            r.vline_px(sx, 86, 123, PINE_DK);
        }
        for k in 0..34usize {
            let (x, y) = (536.0 + roll(k, 81) * 124.0, 84.0 - roll(k, 82) * 22.0 * (1.0 - (roll(k, 81) - 0.5).abs() * 1.4));
            let c = BLANKETS[k % 6];
            match k % 4 {
                0 | 1 => {
                    r.ellipse_px(x, y, 9.0, 5.0, OUT);
                    r.ellipse_px(x, y - 0.6, 7.6, 3.6, c);
                    r.rect_px(x as isize - 6, y as isize + 1, 13, 2, CREAM);
                }
                2 => {
                    r.ellipse_px(x, y, 8.0, 6.0, OUT);
                    r.ellipse_px(x, y, 6.6, 4.6, c);
                    r.rect_px(x as isize + 4, y as isize + 1, 9, 3, OUT);
                }
                _ => bag(&mut r, (x - 6.0, y), (x + 8.0, y + 2.0), 9.0, c),
            }
        }
        // And one bear, facing out.
        for e in [-7.0f32, 7.0] {
            r.ellipse_px(604.0 + e, 54.0, 5.0, 5.0, OUT);
            r.ellipse_px(604.0 + e, 54.0, 3.4, 3.4, [186, 130, 78, 255]);
        }
        r.ellipse_px(604.0, 76.0, 12.0, 13.0, OUT);
        r.ellipse_px(604.0, 76.0, 10.0, 11.0, [186, 130, 78, 255]);
        r.ellipse_px(604.0, 62.0, 12.0, 10.0, OUT);
        r.ellipse_px(604.0, 62.0, 10.4, 8.4, [204, 148, 92, 255]);
        r.rect_px(599, 60, 3, 3, OUT);
        r.rect_px(607, 60, 3, 3, OUT);
        r.ellipse_px(604.0, 66.0, 3.4, 2.6, CREAM);
        r.rect_px(603, 65, 2, 2, OUT);
        letters(&mut r, 556, 96, "LOST", 3, CREAM);
        letters(&mut r, 610, 96, "FOUND", 2, CREAM);
    }
    sunlit(&mut r, 560.0, 640.0, 112.0, 72.0, 14);
    ivy(&mut r, 24, 4, 9);
    ivy(&mut r, 66, 4, 12);
    lantern(&mut r, 88.0, 236.0);
    fern(&mut r, 1230.0, 740.0, 42.0);
    squirrel(&mut r, 1150.0, 548.0, true);
    mushrooms(&mut r, 330.0, 700.0);
    r
}

pub(super) const INFIRMARY_SPOTS: [(f32, f32, &str); 5] = [
    (0.14, 0.40, "Taking the end bed, just for a minute"),
    (0.50, 0.24, "Reading the bottom line of the chart out loud"),
    (0.86, 0.26, "Looking for a plaster with a dinosaur on it"),
    (0.40, 0.70, "Walking through foxgloves taller than they are"),
    (0.86, 0.84, "Standing on the scales. They still work"),
];

pub(super) fn build_infirmary(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, lino([156, 188, 184, 255]));
    r.draw_v_partition(57, 2, 22, &pal);
    r.carve_v_doorway(57, 11, 6, lino([156, 188, 184, 255]), &pal);
    let sheet = [236, 238, 232, 255];
    for x in [4isize, 14, 24, 34] {
        bed_single(&mut r, x, 4, sheet, [150, 184, 190, 255]);
        bed_single(&mut r, x, 26, sheet, [196, 160, 160, 255]);
        nightstand(&mut r, x + 4, 4);
        nightstand(&mut r, x + 4, 26);
    }
    glass_display_case(&mut r, 61, 4, 8, RED);
    vanity_sink(&mut r, 72, 4);
    office_desk(&mut r, 62, 15, false);
    bathtub(&mut r, 72, 28);
    locker_bank(&mut r, 60, 40, 7, [198, 206, 200, 255]);
    gone_wild(&mut r, 240);
    if r.render_pixels {
        // Curtains between the beds, some of them down.
        for (x, y0) in [(12isize, 34isize), (22, 34), (32, 34), (12, 404), (32, 404)] {
            for dx in 0..12isize {
                let fold = [0i16, 14, 4, -16, -26, -10][(dx / 2) as usize % 6];
                r.vline_px(x * 16 + dx, y0, y0 + 74 + (dx % 4), shade([186, 208, 206, 255], fold));
            }
            r.rect_px(x * 16 - 3, y0 - 2, 18, 3, TIN);
            r.vline_px(x * 16 - 1, y0, y0 + 74, OUT);
            r.vline_px(x * 16 + 12, y0, y0 + 74, OUT);
        }
        // The eye chart.
        r.rect_px(700, 1, 74, 90, OUT);
        r.rect_px(702, 3, 70, 86, [246, 244, 234, 255]);
        let mut y = 7;
        for (s, k) in [("E", 4isize), ("F P", 3), ("T O Z", 2), ("F O X", 2), ("O W L", 1)] {
            letters(&mut r, 737 - wide(s, k) / 2, y, s, k, OUT);
            y += 5 * k + 4;
        }
        // A red cross on the wall that is only a quilt block now.
        r.rect_px(1050, 6, 22, 22, CREAM);
        r.rect_px(1058, 8, 6, 18, RED);
        r.rect_px(1052, 14, 18, 6, RED);
        // Jars on the case: lollipops, still.
        for k in 0..4isize {
            let x = 990 + k * 26;
            r.rect_px(x, 52, 16, 20, OUT);
            r.rect_px(x + 2, 54, 12, 16, [198, 224, 220, 255]);
            for d in 0..5isize {
                r.rect_px(x + 3 + (d * 7) % 9, 56 + (d * 5) % 12, 3, 3, BLANKETS[((d + k) % 6) as usize]);
            }
        }
        // Scales by the door.
        r.rect_px(1180, 640, 40, 26, OUT);
        r.rect_px(1182, 642, 36, 20, TIN);
        r.rect_px(1196, 566, 7, 76, OUT);
        r.rect_px(1198, 566, 3, 76, TIN);
        r.ellipse_px(1200.0, 562.0, 18.0, 17.0, OUT);
        r.ellipse_px(1200.0, 562.0, 15.6, 14.6, CREAM);
        stroke(&mut r, &[(1200.0, 564.0), (1207.0, 553.0)], 1.4, 0.8, RED);
    }
    r.mark_tiles(74, 38, 3, 4, CellState::Occupied);
    sunlit(&mut r, 520.0, 584.0, 210.0, 118.0, 23);
    for (x, y, t) in [(360.0f32, 560.0f32, 74.0f32), (404.0, 612.0, 92.0), (450.0, 548.0, 82.0), (520.0, 640.0, 104.0), (566.0, 566.0, 78.0), (610.0, 622.0, 90.0), (668.0, 570.0, 70.0), (484.0, 590.0, 66.0), (640.0, 676.0, 84.0)] {
        foxglove(&mut r, x, y, t * 0.5);
    }
    motes(&mut r, 330, 120, 360, 420, 31);
    ivy(&mut r, 1, 4, 3);
    ivy(&mut r, 50, 6, 7);
    fern(&mut r, 1236.0, 748.0, 40.0);
    fern(&mut r, 50.0, 744.0, 44.0);
    squirrel(&mut r, 300.0, 500.0, true);
    r
}

pub(super) const CANTEEN_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.42, "Pressing B 2 on the jukebox, in case"),
    (0.50, 0.42, "Ordering the usual from a squirrel"),
    (0.86, 0.32, "Checking the machine for anyone's change"),
    (0.22, 0.86, "Sharing a booth with a very old milkshake"),
    (0.80, 0.86, "Working out what was the last thing sold"),
];

pub(super) fn build_canteen(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, lino([214, 132, 110, 255]));
    service_counter_h(&mut r, 24, 12, 34, CREAM, RED, MUSTARD);
    cash_register(&mut r, 27, 12);
    fridge(&mut r, 25, 3);
    kitchen_sink(&mut r, 31, 3);
    bookshelf(&mut r, 40, 3, 16);
    for x in [27isize, 32, 37, 42, 47, 52] {
        bar_stool(&mut r, x, 17, RED);
    }
    for (x, y) in [(4, 30), (13, 30), (4, 40), (13, 40)] {
        diner_booth(&mut r, x, y, [86, 148, 150, 255], PINE);
    }
    grocery_aisle_rack(&mut r, 54, 30, 18, 3);
    grocery_aisle_rack(&mut r, 54, 38, 18, 8);
    gone_wild(&mut r, 330);
    swept_bare(&mut r, 40, 3, 16);
    swept_bare(&mut r, 54, 30, 18);
    swept_bare(&mut r, 54, 38, 18);
    bunting(&mut r, 330, 940, 30, 17);
    board(&mut r, 520, "SNACKS", RED, CREAM);
    board(&mut r, 760, "NO CREDIT", [54, 82, 66, 255], CREAM);
    r.mark_tiles(5, 4, 5, 4, CellState::Occupied);
    r.mark_tiles(68, 4, 9, 4, CellState::Occupied);
    r.mark_tiles(13, 5, 4, 3, CellState::Occupied);
    if r.render_pixels {
        // The jukebox, one tube still lit.
        let (x, y) = (84isize, 24isize);
        r.tint_rect_px(x + 4, y + 102, 78, 9, [12, 10, 8, 90]);
        r.round_rect_px(x, y, 76, 104, 24, OUT);
        r.round_rect_px(x + 3, y + 3, 70, 98, 22, [146, 60, 50, 255]);
        r.round_rect_px(x + 9, y + 9, 58, 84, 18, [240, 184, 86, 255]);
        r.round_rect_px(x + 14, y + 14, 48, 74, 14, [92, 52, 44, 255]);
        r.round_rect_px(x + 17, y + 17, 42, 28, 10, [176, 206, 190, 255]);
        for k in 0..6isize {
            r.vline_px(x + 22 + k * 6, y + 24, y + 42, OUT);
        }
        for row in 0..4isize {
            for k in 0..5isize {
                r.rect_px(x + 20 + k * 8, y + 50 + row * 7, 6, 5, if (row + k) % 3 == 0 { RED } else { CREAM });
            }
        }
        for k in 0..7isize {
            r.rect_px(x + 17 + k * 6, y + 80, 4, 8, shade(TIN, -30));
        }
        for k in 0..14isize {
            r.tint_rect_px(x - 14 + k, y + 108 + k, 104 - k * 2, 1, [255, 190, 90, 80 - k as u8 * 5]);
        }
        // The popcorn cart. Something has been making a bed in it.
        let (x, y) = (214isize, 38isize);
        r.rect_px(x, y, 56, 68, OUT);
        r.rect_px(x + 2, y + 2, 52, 9, RED);
        r.rect_px(x + 3, y + 13, 50, 32, [190, 212, 206, 255]);
        for k in 0..60usize {
            r.ellipse_px(x as f32 + 6.0 + roll(k, 91) * 44.0, y as f32 + 43.0 - roll(k, 92) * 14.0, 2.4, 2.0, if k % 4 == 0 { MUSTARD } else { CREAM });
        }
        r.rect_px(x + 2, y + 47, 52, 19, RED);
        for sx in (x + 6..x + 52).step_by(12) {
            r.rect_px(sx, y + 47, 6, 19, CREAM);
        }
        for wx in [x + 10, x + 46] {
            r.ellipse_px(wx as f32, (y + 68) as f32, 9.0, 9.0, OUT);
            r.ellipse_px(wx as f32, (y + 68) as f32, 6.6, 6.6, MUSTARD);
            r.ellipse_px(wx as f32, (y + 68) as f32, 2.0, 2.0, OUT);
        }
        // Two arcade machines, one of them open.
        for (k, x) in [1096isize, 1166].into_iter().enumerate() {
            let c = [BLUE, PLUM][k];
            r.tint_rect_px(x + 6, 122, 56, 9, [12, 10, 8, 90]);
            r.rect_px(x, 18, 58, 106, OUT);
            r.rect_px(x + 2, 20, 54, 102, c);
            r.rect_px(x + 5, 23, 48, 13, MUSTARD);
            letters(&mut r, x + 29 - wide(["OTTER", "MOON"][k], 2) / 2, 25, ["OTTER", "MOON"][k], 2, OUT);
            r.rect_px(x + 7, 40, 44, 34, OUT);
            r.rect_px(x + 9, 42, 40, 30, [40, 54, 58, 255]);
            if k == 0 {
                // Still running the high scores to nobody.
                for (j, w) in [22isize, 26, 18, 24].into_iter().enumerate() {
                    r.rect_px(x + 14, 46 + j as isize * 6, w, 3, [128, 226, 160, 255]);
                }
                for d in 0..22isize {
                    r.tint_rect_px(x - 10 - d / 2, 130 + d, 78 + d, 1, [120, 230, 170, (44 - d * 2) as u8]);
                }
            } else {
                stroke(&mut r, &[((x + 12) as f32, 46.0), ((x + 30) as f32, 58.0), ((x + 24) as f32, 70.0)], 1.0, 1.0, TIN);
                stroke(&mut r, &[((x + 30) as f32, 58.0), ((x + 46) as f32, 48.0)], 1.0, 1.0, TIN);
            }
            r.rect_px(x + 4, 78, 50, 14, shade(c, 40));
            r.rect_px(x + 14, 74, 4, 11, OUT);
            r.ellipse_px((x + 16) as f32, 74.0, 4.0, 4.0, RED);
            for b in 0..3isize {
                r.ellipse_px((x + 30 + b * 8) as f32, 84.0, 3.0, 2.6, [MUSTARD, CREAM, RED][b as usize]);
            }
            r.rect_px(x + 18, 98, 22, 16, shade(c, -40));
            r.rect_px(x + 26, 102, 6, 2, MUSTARD);
        }
    }
    // What the squirrels have put by for the winter.
    pool(&mut r, 900.0, 78.0, 74.0, 20.0, [146, 100, 54, 255]);
    if r.render_pixels {
        for k in 0..80usize {
            let (a, d) = (roll(k, 95) * std::f32::consts::TAU, roll(k, 96).sqrt());
            let (x, y) = (900.0 + a.cos() * d * 66.0, 78.0 + a.sin() * d * 17.0);
            r.ellipse_px(x, y, 3.8, 3.4, OUT);
            r.ellipse_px(x, y, 2.6, 2.3, if k % 3 == 0 { [186, 134, 78, 255] } else { [150, 98, 56, 255] });
        }
    }
    squirrel(&mut r, 646.0, 194.0, false);
    squirrel(&mut r, 760.0, 194.0, true);
    squirrel(&mut r, 846.0, 82.0, false);
    squirrel(&mut r, 1060.0, 488.0, true);
    raccoon(&mut r, 980.0, 712.0, true, RED);
    sunlit(&mut r, 560.0, 560.0, 118.0, 88.0, 37);
    motes(&mut r, 420, 200, 240, 330, 33);
    ivy(&mut r, 18, 5, 21);
    ivy(&mut r, 59, 6, 22);
    fern(&mut r, 1236.0, 744.0, 44.0);
    r
}

pub(super) const CRAFT_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.30, "Mixing a green that isn't there any more"),
    (0.50, 0.26, "Looking along the drawings on the wall"),
    (0.84, 0.32, "Giving the potter's wheel a push"),
    (0.20, 0.86, "Finishing somebody's friendship bracelet"),
    (0.80, 0.86, "Listening to the birdhouses"),
];

pub(super) fn build_craft_hut(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    for (x, y, w) in [(5, 9, 18), (28, 9, 18), (5, 21, 18), (54, 30, 20)] {
        banquet_table(&mut r, x, y, w, 4, PINE, CREAM, false);
    }
    for (x, k) in [(27isize, RED), (33, BLUE), (39, MUSTARD)] {
        art_easel(&mut r, x, 21, k);
    }
    bookshelf(&mut r, 68, 3, 9);
    crate_barrel_stack(&mut r, 3, 43);
    if r.render_pixels {
        // Paint, over everything, as it always was.
        for k in 0..70usize {
            let (x, y) = (60.0 + roll(k, 101) * 700.0, 120.0 + roll(k, 102) * 380.0);
            let s = 2.0 + roll(k, 103) * 6.0;
            r.ellipse_px(x, y, s, s * 0.7, BLANKETS[k % 6]);
        }
    }
    gone_wild(&mut r, 280);
    for k in 0..15usize {
        drawing(&mut r, 90 + k as isize * 42, 5 + (k as isize * 7) % 5, k * 5 + 1);
    }
    board(&mut r, 880, "BE NICE. SHARE", [54, 82, 66, 255], CREAM);
    paint_pots(&mut r, 100, 158, 6);
    paint_pots(&mut r, 250, 162, 5);
    paint_pots(&mut r, 470, 158, 8);
    paint_pots(&mut r, 110, 350, 9);
    r.mark_tiles(58, 9, 7, 5, CellState::Occupied);
    r.mark_tiles(69, 11, 6, 5, CellState::Occupied);
    if r.render_pixels {
        // The wheel, and the pot that was on it.
        let (cx, cy) = (976.0f32, 190.0f32);
        r.ellipse_px(cx + 6.0, cy + 20.0, 54.0, 24.0, [48, 38, 34, 255]);
        r.rect_px(cx as isize - 40, cy as isize, 80, 24, OUT);
        r.rect_px(cx as isize - 38, cy as isize, 76, 22, PINE_DK);
        r.ellipse_px(cx, cy, 46.0, 22.0, OUT);
        r.ellipse_px(cx, cy, 43.0, 19.0, TIN);
        for k in 1..5 {
            let s = k as f32 * 9.0;
            for t in 0..(s * 5.0) as usize {
                let a = t as f32 / (s * 5.0) * std::f32::consts::TAU;
                r.set_px((cx + a.cos() * s) as isize, (cy + a.sin() * s * 0.45) as isize, shade(TIN, -30));
            }
        }
        for y in 0..44isize {
            let t = y as f32 / 44.0;
            let half = 9.0 + (t * 3.4).sin() * 10.0 + if y < 6 { 3.0 } else { 0.0 };
            let lean = (1.0 - t) * 9.0;
            let py = cy as isize - 40 + y;
            r.hline_px((cx + lean - half - 2.0) as isize, (cx + lean + half + 2.0) as isize, py, OUT);
            r.hline_px((cx + lean - half) as isize, (cx + lean + half) as isize, py, [178, 118, 88, 255]);
            r.hline_px((cx + lean - half) as isize, (cx + lean - half * 0.3) as isize, py, [206, 148, 114, 255]);
        }
        r.ellipse_px(cx + 9.0, cy - 40.0, 11.0, 4.0, OUT);
        // The kiln.
        r.round_rect_px(1108, 118, 84, 134, 18, OUT);
        for y in 0..128isize {
            for x in 0..78isize {
                let brick = (y / 8) * 7;
                let joint = y % 8 == 7 || (x + brick) % 18 == 0;
                if !(x < 14 && y < 14 - x) && !(x > 63 && y < x - 63) {
                    r.set_px(1111 + x, 121 + y, if joint { [92, 60, 52, 255] } else { shade([168, 96, 74, 255], ((x + brick) / 18 * 9 % 22) as i16 - 8) });
                }
            }
        }
        r.round_rect_px(1128, 168, 44, 50, 14, OUT);
        r.round_rect_px(1132, 172, 36, 44, 12, [44, 34, 34, 255]);
        for (k, x) in [1137isize, 1149, 1159].into_iter().enumerate() {
            r.rect_px(x, 200 - k as isize * 3, 8, 14 + k as isize * 3, [204, 150, 116, 255]);
        }
    }
    // The birdhouses: the only thing here still in use.
    r.mark_tiles(54, 30, 20, 4, CellState::Occupied);
    if r.render_pixels {
        for k in 0..7isize {
            let (x, y) = (878 + k * 42, 452 + (k % 2) * 8);
            let c = BLANKETS[(k * 5 % 6) as usize];
            r.rect_px(x, y, 28, 30, OUT);
            r.rect_px(x + 2, y + 2, 24, 26, c);
            for d in 0..13isize {
                r.hline_px(x + 13 - d - 3, x + 14 + d + 3, y - 12 + d, if d < 1 || d > 11 { OUT } else { shade(c, -44) });
            }
            r.ellipse_px((x + 14) as f32, (y + 12) as f32, 6.0, 6.0, OUT);
            r.rect_px(x + 13, y + 21, 3, 7, PINE_LT);
            if k % 3 != 1 {
                // Someone at home.
                r.ellipse_px((x + 14) as f32, (y + 12) as f32, 4.6, 4.6, [[110, 150, 196, 255], [222, 180, 80, 255], [196, 104, 76, 255]][(k % 3) as usize]);
                r.rect_px(x + 11, y + 10, 2, 2, OUT);
                r.rect_px(x + 16, y + 10, 2, 2, OUT);
                r.rect_px(x + 13, y + 13, 3, 3, MUSTARD);
            }
        }
        // Friendship bracelets, half done, tied to a rail.
        r.rect_px(66, 604, 190, 5, OUT);
        r.rect_px(67, 605, 188, 2, PINE_LT);
        for k in 0..15isize {
            let long = 26 + (tile_hash(k as usize, 6) % 40) as isize;
            for y in 0..long {
                let c = BLANKETS[((y / 5 + k) % 6) as usize];
                r.rect_px(74 + k * 12 + ((y / 9) % 2), 609 + y, 4, 1, if y % 5 == 0 { OUT } else { c });
            }
        }
    }
    r.mark_tiles(4, 37, 13, 2, CellState::Occupied);
    sunlit(&mut r, 610.0, 580.0, 150.0, 96.0, 47);
    motes(&mut r, 440, 220, 280, 330, 41);
    ivy(&mut r, 1, 4, 31);
    ivy(&mut r, 62, 6, 32);
    fern(&mut r, 1230.0, 744.0, 46.0);
    fern(&mut r, 344.0, 742.0, 34.0);
    mushrooms(&mut r, 1140.0, 700.0);
    r
}

pub(super) const OWL_SPOTS: [(f32, f32, &str); 5] = [
    (0.18, 0.36, "Trying not to wake the owlets"),
    (0.50, 0.28, "Counting the stars somebody stuck on the wall"),
    (0.82, 0.36, "Reading the names cut in the bunk"),
    (0.50, 0.62, "Crawling into the pillow fort"),
    (0.84, 0.84, "Being looked at, without a sound, by an owl"),
];

pub(super) fn build_owl_cabin(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    ornate_rug(&mut r, 27, 15, 26, 16, PLUM, MUSTARD, shade(PLUM, 20), CREAM);
    for (k, (x, y)) in [(4, 6), (14, 6), (59, 6), (69, 6), (4, 21), (69, 21), (4, 35), (69, 35)].into_iter().enumerate() {
        bunk(&mut r, x, y, BLANKETS[k % 6], BLANKETS[(k * 5 + 2) % 6]);
        trunk(&mut r, if x < 40 { x + 7 } else { x - 4 }, y + 2, BLANKETS[(k + 3) % 6]);
    }
    gone_wild(&mut r, 240);
    board(&mut r, 640, "OWL CABIN", PLUM, CREAM);
    if r.render_pixels {
        // Stars on the wall that still glow a little.
        for k in 0..46usize {
            let (x, y) = ((30.0 + roll(k, 111) * 1220.0) as isize, (4.0 + roll(k, 112) * 22.0) as isize);
            if (540..740).contains(&x) {
                continue;
            }
            let c = [206, 244, 170, 255];
            r.tint_rect_px(x - 3, y - 3, 8, 8, [190, 240, 160, 46]);
            r.rect_px(x, y - 1, 2, 4, c);
            r.rect_px(x - 1, y, 4, 2, c);
        }
        // Fairy lights from bunk to bunk, a few of them on.
        for k in 0..74isize {
            let t = k as f32 / 74.0;
            let (x, y) = (330.0 + t * 620.0, 74.0 + (t * std::f32::consts::PI * 3.0).sin().abs() * 26.0);
            r.rect_px(x as isize, y as isize, 9, 1, OUT);
            if k % 4 == 0 {
                let on = tile_hash(k as usize, 4) % 3 != 0;
                if on {
                    for s in [13.0f32, 9.0, 6.0] {
                        for dy in -(s as isize)..s as isize {
                            let half = (s * s - (dy * dy) as f32).max(0.0).sqrt() as isize;
                            r.tint_rect_px(x as isize - half, y as isize + 4 + dy, half * 2, 1, [255, 212, 120, 34]);
                        }
                    }
                }
                r.ellipse_px(x, y + 4.0, 2.6, 3.4, if on { [255, 238, 176, 255] } else { [120, 104, 84, 255] });
            }
        }
    }
    // The fort: every pillow and blanket in the place, and a lamp still going inside it.
    r.mark_tiles(33, 22, 14, 6, CellState::Occupied);
    r.mark_tiles(38, 26, 4, 3, CellState::Ground);
    if r.render_pixels {
        let (x, y) = (528isize, 330isize);
        r.tint_rect_px(x + 6, y + 118, 224, 12, [12, 10, 8, 90]);
        for (k, (x0, x1, top, c)) in [(0isize, 86isize, 22isize, BLUE), (140, 226, 18, GREEN), (60, 168, 0, RED)].into_iter().enumerate() {
            for dx in x0..x1 {
                let t = (dx - x0) as f32 / (x1 - x0) as f32;
                let sag = ((t * std::f32::consts::PI * 2.0).cos() * 7.0) as isize;
                let fold = [0i16, 8, 14, 6, -8, -16, -8][(dx / 5 % 7) as usize];
                r.vline_px(x + dx, y + top + sag + 7, y + 118, shade(c, fold));
                r.vline_px(x + dx, y + top + sag + 5, y + top + sag + 7, OUT);
                if (dx / 12) % 3 == 0 {
                    r.vline_px(x + dx, y + top + sag + 30, y + top + sag + 38, shade(CREAM, fold - 20));
                }
            }
            r.vline_px(x + x0, y + top + 14, y + 118, OUT);
            r.vline_px(x + x1, y + top + 14, y + 118, OUT);
            let _ = k;
        }
        r.hline_px(x, x + 226, y + 118, OUT);
        // The way in, and the light in there.
        for dy in 0..62isize {
            let half = 32 - (12 - dy).max(0) * 2;
            r.hline_px(x + 114 - half - 2, x + 114 + half + 2, y + 56 + dy, OUT);
            r.hline_px(x + 114 - half, x + 114 + half, y + 58 + dy.min(59), shade([226, 158, 84, 255], (dy * 2 - 70).max(-60) as i16));
        }
        for k in 0..40isize {
            r.tint_rect_px(x + 74 - k, y + 118 + k, 80 + k * 2, 1, [255, 200, 110, (96 - k * 2) as u8]);
        }
        r.ellipse_px((x + 114) as f32, (y + 100) as f32, 8.0, 9.0, [255, 244, 196, 255]);
        for (dx, dy, c) in [(-8isize, 104isize, CREAM), (26, 110, MUSTARD), (186, 108, CREAM), (212, 98, PLUM), (158, 112, BLUE)] {
            r.round_rect_px(x + dx, y + dy, 36, 22, 8, OUT);
            r.round_rect_px(x + dx + 2, y + dy + 2, 32, 18, 7, c);
            r.hline_px(x + dx + 6, x + dx + 26, y + dy + 6, shade(c, 24));
        }
    }
    bag(&mut r, (466.0, 600.0), (498.0, 622.0), 9.0, GREEN);
    bag(&mut r, (816.0, 590.0), (790.0, 620.0), 9.0, BLUE);
    bag(&mut r, (640.0, 624.0), (640.0, 664.0), 9.0, MUSTARD);
    // Who lives here now.
    owl(&mut r, 1110.0, 552.0, 0.55, false);
    owl(&mut r, 1160.0, 322.0, 0.5, true);
    for (x, s) in [(98.0f32, 0.32f32), (112.0, 0.36), (126.0, 0.31)] {
        owl(&mut r, x, 332.0, s, x < 100.0);
    }
    owl(&mut r, 248.0, 90.0, 0.52, true);
    if r.render_pixels {
        // Feathers, and pellets nobody has swept up.
        for k in 0..26usize {
            let (x, y) = (1000.0 + roll(k, 121) * 200.0, 640.0 + roll(k, 122) * 90.0);
            stroke(&mut r, &[(x, y), (x + 9.0, y - 5.0)], 2.2, 0.8, if k % 2 == 0 { [248, 240, 222, 255] } else { [206, 162, 100, 255] });
        }
    }
    ivy(&mut r, 24, 6, 41);
    ivy(&mut r, 50, 6, 42);
    fern(&mut r, 400.0, 744.0, 36.0);
    r
}

pub(super) const FOX_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.44, "Finding a trunk with their own name on it"),
    (0.24, 0.84, "Keeping very still for the cubs"),
    (0.50, 0.76, "Looking up the oak at the sky"),
    (0.78, 0.84, "Counting the rings of the camps before"),
    (0.86, 0.44, "Reading what's carved in the bark"),
];

pub(super) fn build_fox_cabin(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    for (k, (x, y)) in [(3, 6), (13, 6), (61, 6), (71, 6), (3, 24), (71, 24)].into_iter().enumerate() {
        bunk(&mut r, x, y, BLANKETS[(k * 5) % 6], BLANKETS[(k + 2) % 6]);
        if k > 3 {
            trunk(&mut r, if x < 40 { x + 1 } else { x + 2 }, y + 6, BLANKETS[(k + 1) % 6]);
        }
    }
    trunk(&mut r, 11, 13, RED);
    trunk(&mut r, 64, 13, BLUE);
    gone_wild(&mut r, 620);
    board(&mut r, 260, "FOX CABIN", [196, 102, 44, 255], CREAM);
    for k in 0..5usize {
        drawing(&mut r, 890 + k as isize * 46, 6 + (k as isize % 2) * 3, k + 2);
    }
    sunlit(&mut r, 640.0, 560.0, 300.0, 130.0, 53);
    great_tree(&mut r, 640.0, 500.0);
    if r.render_pixels {
        // Hearts and initials in the bark.
        letters(&mut r, 610, 220, "E", 3, [198, 168, 128, 255]);
        letters(&mut r, 640, 220, "B", 3, [198, 168, 128, 255]);
        for (dx, dy) in [(0isize, 0isize), (1, 0), (3, 0), (4, 0), (0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (1, 2), (2, 2), (3, 2), (2, 3)] {
            r.rect_px(624 + dx * 2, 224 + dy * 2, 2, 2, RED);
        }
    }
    motes(&mut r, 460, 200, 380, 420, 51);
    // The family between the roots.
    fox(&mut r, 420.0, 604.0, 0.66, false, true);
    fox(&mut r, 380.0, 628.0, 0.38, true, false);
    fox(&mut r, 420.0, 640.0, 0.36, false, true);
    fox(&mut r, 360.0, 604.0, 0.36, false, false);
    fox(&mut r, 880.0, 640.0, 0.62, true, false);
    if r.render_pixels {
        // Their collection: one of everybody's shoes.
        for k in 0..13usize {
            let (x, y) = (960.0 + roll(k, 131) * 150.0, 660.0 + roll(k, 132) * 50.0);
            r.ellipse_px(x, y, 10.0, 5.4, OUT);
            r.ellipse_px(x, y - 0.8, 8.4, 3.8, BLANKETS[k % 6]);
            r.rect_px(x as isize - 7, y as isize + 1, 15, 2, CREAM);
        }
    }
    bough(&mut r, 340.0, 620.0, 96.0, 61);
    bough(&mut r, 660.0, 950.0, 104.0, 67);
    mushrooms(&mut r, 730.0, 570.0);
    mushrooms(&mut r, 170.0, 712.0);
    fern(&mut r, 548.0, 560.0, 34.0);
    fern(&mut r, 760.0, 548.0, 38.0);
    fern(&mut r, 1220.0, 742.0, 46.0);
    fern(&mut r, 56.0, 742.0, 46.0);
    r
}

pub(super) const BEAR_SPOTS: [(f32, f32, &str); 5] = [
    (0.14, 0.40, "Not saying anything"),
    (0.50, 0.24, "Reading the sign, then the room"),
    (0.86, 0.40, "Backing away one board at a time"),
    (0.30, 0.86, "Counting the honey jars"),
    (0.84, 0.86, "Leaving a sandwich, and going"),
];

pub(super) fn build_bear_cabin(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    ornate_rug(&mut r, 22, 13, 36, 24, [116, 82, 56, 255], MUSTARD, [142, 104, 70, 255], CREAM);
    for (k, (x, y)) in [(4, 6), (70, 6), (4, 34), (70, 30)].into_iter().enumerate() {
        bunk(&mut r, x, y, BLANKETS[(k * 2 + 1) % 6], BLANKETS[(k + 4) % 6]);
    }
    trunk(&mut r, 12, 8, GREEN);
    trunk(&mut r, 66, 9, PLUM);
    trunk(&mut r, 12, 37, BLUE);
    gone_wild(&mut r, 300);
    board(&mut r, 420, "BEAR CABIN", [118, 84, 60, 255], CREAM);
    board(&mut r, 956, "DO NOT FEED", RED, CREAM);
    claws(&mut r, 730, 40, 88);
    claws(&mut r, 330, 60, 70);
    // Two bunks it leaned on.
    fallen_boards(&mut r, 250, 300, 5);
    fallen_boards(&mut r, 960, 270, 12);
    fallen_boards(&mut r, 1010, 560, 21);
    bear(&mut r, 640.0, 390.0);
    if r.render_pixels {
        // Everything anybody's family ever sent, opened.
        for k in 0..12usize {
            let (x, y) = (360 + (roll(k, 141) * 180.0) as isize, 560 + (roll(k, 142) * 110.0) as isize);
            if k % 3 == 0 {
                r.rect_px(x, y, 36, 24, OUT);
                r.rect_px(x + 1, y + 1, 34, 22, [198, 160, 110, 255]);
                r.rect_px(x + 15, y + 1, 5, 22, CREAM);
                r.rect_px(x + 4, y - 5, 12, 6, [170, 132, 88, 255]);
            } else {
                r.round_rect_px(x, y, 17, 20, 4, OUT);
                r.round_rect_px(x + 2, y + 2, 13, 16, 3, [232, 166, 52, 255]);
                r.rect_px(x + 1, y, 15, 4, if k % 2 == 0 { RED } else { TIN });
                r.rect_px(x + 4, y + 7, 9, 6, CREAM);
            }
        }
        pool(&mut r, 470.0, 690.0, 40.0, 12.0, [222, 160, 56, 255]);
        // Its prints, in and out, in and out.
        for k in 0..9 {
            let (x, y) = (700.0 + (k % 2) as f32 * 34.0, 520.0 + k as f32 * 27.0);
            r.ellipse_px(x, y, 9.0, 7.0, [88, 66, 48, 255]);
            for t in 0..4 {
                r.ellipse_px(x - 8.0 + t as f32 * 5.4, y - 9.0 - (t % 3) as f32, 2.6, 2.6, [88, 66, 48, 255]);
            }
        }
    }
    sunlit(&mut r, 1000.0, 640.0, 110.0, 70.0, 71);
    ivy(&mut r, 1, 3, 51);
    ivy(&mut r, 64, 5, 52);
    fern(&mut r, 56.0, 744.0, 42.0);
    fern(&mut r, 1232.0, 744.0, 40.0);
    squirrel(&mut r, 1150.0, 470.0, true);
    r
}

pub(super) const OTTER_SPOTS: [(f32, f32, &str); 5] = [
    (0.14, 0.44, "Wading over to the dry bunk"),
    (0.50, 0.30, "Watching the otters go round"),
    (0.86, 0.44, "Mooring to a bedpost"),
    (0.24, 0.84, "Counting frogs"),
    (0.80, 0.84, "Skimming a dinner plate"),
];

pub(super) fn build_otter_cabin(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, boards());
    ornate_rug(&mut r, 27, 14, 26, 16, BLUE, MUSTARD, shade(BLUE, 24), CREAM);
    gone_wild(&mut r, 90);
    // The lake came up one spring and liked it.
    flood(&mut r, 1, 2, 78, 46);
    for (k, (x, y)) in [(4, 6), (14, 6), (59, 6), (69, 6), (4, 23), (69, 23), (4, 37), (69, 37)].into_iter().enumerate() {
        bunk(&mut r, x, y, BLANKETS[(k * 5 + 1) % 6], BLANKETS[(k + 1) % 6]);
        // Up to the lower mattress in it.
        if r.render_pixels {
            let (px, py) = (x * 16, y * 16);
            for d in 0..22isize {
                r.tint_rect_px(px - 2, py + 44 + d, 100, 1, [58, 112, 112, 168]);
            }
            for lx in (px - 2..px + 98).step_by(5) {
                r.rect_px(lx, py + 43 + (lx / 5) % 2, 5, 1, [196, 230, 216, 255]);
            }
            ripple(&mut r, px as f32 + 48.0, py as f32 + 64.0, 60.0, 13.0);
        }
    }
    board(&mut r, 640, "OTTER CABIN", BLUE, CREAM);
    ivy(&mut r, 24, 8, 61);
    ivy(&mut r, 47, 10, 62);
    if r.render_pixels {
        // Trunks afloat.
        for (x, y, c) in [(430isize, 170isize, RED), (300, 520, MUSTARD), (930, 560, GREEN)] {
            r.round_rect_px(x, y, 46, 26, 3, OUT);
            r.rect_px(x + 2, y + 2, 42, 14, shade(c, 16));
            r.rect_px(x + 2, y + 17, 42, 5, shade(c, -20));
            r.rect_px(x + 19, y + 12, 7, 7, MUSTARD);
            for d in 0..8isize {
                r.tint_rect_px(x - 2, y + 20 + d, 50, 1, [58, 112, 112, 150]);
            }
            ripple(&mut r, x as f32 + 23.0, y as f32 + 24.0, 32.0, 9.0);
        }
        // A plate, a lilo, a flip-flop.
        for (x, y) in [(560.0f32, 560.0f32), (1010.0, 470.0)] {
            ripple(&mut r, x, y, 17.0, 9.0);
            r.ellipse_px(x, y, 12.0, 7.0, OUT);
            r.ellipse_px(x, y, 10.4, 5.6, CREAM);
            r.ellipse_px(x, y, 6.0, 3.0, shade(CREAM, -30));
        }
    }
    // Paddled in, and tied up.
    canoe(&mut r, (886.0, 650.0), (992.0, 688.0), 14.0, RED, true);
    r.mark_tiles(55, 40, 7, 3, CellState::Occupied);
    paddle(&mut r, (912.0, 660.0), (962.0, 674.0), MUSTARD);
    if r.render_pixels {
        stroke(&mut r, &[(990.0, 687.0), (1052.0, 702.0), (1104.0, 640.0)], 1.6, 1.6, CREAM);
    }
    // An airbed is a fine thing to be an otter on.
    if r.render_pixels {
        let (x, y) = (616isize, 245isize);
        ripple(&mut r, 646.0, 260.0, 46.0, 21.0);
        r.round_rect_px(x, y, 63, 32, 7, OUT);
        for k in 0..6isize {
            r.round_rect_px(x + 2 + k * 10, y + 2, 9, 28, 4, if k % 2 == 0 { [232, 120, 96, 255] } else { [246, 214, 150, 255] });
        }
    }
    otter(&mut r, 646.0, 260.0, false, CREAM);
    otter(&mut r, 480.0, 380.0, true, [178, 162, 150, 255]);
    otter(&mut r, 800.0, 420.0, false, RED);
    otter(&mut r, 640.0, 480.0, true, [178, 162, 150, 255]);
    for (k, (x, y)) in [(410.0f32, 270.0f32), (440.0, 292.0), (372.0, 300.0), (880.0, 250.0), (912.0, 274.0), (270.0, 640.0), (306.0, 664.0), (240.0, 670.0), (700.0, 600.0), (734.0, 622.0), (520.0, 700.0), (470.0, 660.0), (900.0, 330.0)].into_iter().enumerate() {
        lily(&mut r, x, y, 13.0 + (k % 3) as f32 * 4.0, k % 3 == 0);
    }
    frog(&mut r, 440.0, 286.0);
    frog(&mut r, 306.0, 658.0);
    frog(&mut r, 734.0, 616.0);
    for x in [1190.0f32, 1212.0, 1236.0, 60.0, 84.0] {
        if r.render_pixels {
            stroke(&mut r, &[(x, 758.0), (x + 4.0, 690.0)], 2.0, 1.2, LEAF);
            stroke(&mut r, &[(x + 3.0, 712.0), (x + 4.0, 690.0)], 4.0, 4.0, [112, 72, 48, 255]);
            stroke(&mut r, &[(x, 758.0), (x - 9.0, 712.0)], 2.0, 0.8, LEAF_LT);
        }
    }
    r
}

pub(super) const BOAT_SPOTS: [(f32, f32, &str); 5] = [
    (0.15, 0.40, "Reading the names on the canoes"),
    (0.50, 0.62, "Looking out at the lake through the big doors"),
    (0.85, 0.40, "Choosing a paddle"),
    (0.22, 0.86, "Sanding somebody else's boat"),
    (0.80, 0.86, "Checking the board: one canoe still out"),
];

pub(super) fn build_boathouse(render_pixels: bool) -> HiResRoom {
    let deck = FloorStyle::DeckPlanks { a: [168, 134, 96, 255], b: [154, 121, 85, 255], seam: [104, 78, 54, 255] };
    let (mut r, _) = start(render_pixels, deck);
    locker_bank(&mut r, 64, 40, 9, [196, 112, 70, 255]);
    crate_barrel_stack(&mut r, 73, 41);
    prep_island(&mut r, 6, 41, 11);
    gone_wild(&mut r, 200);
    r.mark_tiles(28, 2, 24, 21, CellState::Occupied);
    if r.render_pixels {
        // The doors at the back, open on the lake: far trees, mist, and the water coming in.
        for y in 0..368isize {
            for x in 448..832isize {
                let c = if y < 6 {
                    [92, 116, 104, 255]
                } else if y < 15 {
                    let tree = 6 + (tile_hash((x / 9) as usize, 7) % 7) as isize;
                    if y > tree { [70, 96, 84, 255] } else { [198, 212, 200, 255] }
                } else if y < 24 {
                    [206, 218, 206, 255]
                } else {
                    let t = (y - 24) as f32 / 344.0;
                    let v = (x as f32 * 0.045 + (y as f32 * 0.07).sin() * 2.4).sin() + (y as f32 * 0.21 + (x as f32 * 0.027).sin() * 2.2).sin();
                    let base = blend([142, 172, 164, 255], [52, 100, 100, 255], (t * 1.7).min(1.0));
                    if v.abs() < 0.12 { blend(base, [214, 232, 218, 255], 0.5) } else { base }
                };
                r.set_px(x, y, c);
            }
        }
        for x in [444isize, 828] {
            r.rect_px(x, 0, 8, 368, OUT);
            r.rect_px(x + 2, 0, 4, 368, PINE_LT);
        }
        r.rect_px(444, 362, 392, 12, OUT);
        r.rect_px(446, 364, 388, 7, PINE_LT);
        for x in (450..830isize).step_by(24) {
            r.vline_px(x, 364, 370, PINE_DK);
        }
        // The doors themselves, folded back.
        for (x, s) in [(396isize, 1isize), (836, -1)] {
            for dx in 0..48isize {
                let lean = (if s > 0 { 48 - dx } else { dx }) / 6;
                r.vline_px(x + dx, lean, 34 + lean, if dx % 12 == 0 { OUT } else { shade(GREEN, (dx % 12) as i16 * 2 - 10) });
                r.set_px(x + dx, 35 + lean, OUT);
            }
        }
    }
    // Canoes on their racks, keel up, and one afloat that nobody took.
    for (k, (y, c)) in [(96.0f32, RED), (164.0, GREEN), (232.0, MUSTARD), (300.0, BLUE)].into_iter().enumerate() {
        for (x0, x1, flip) in [(64.0f32, 348.0f32, false), (932.0, 1216.0, true)] {
            let (col, out) = (if flip { BLANKETS[(k * 5 + 4) % 6] } else { c }, flip && k == 1);
            if r.render_pixels {
                for px in [x0 + 32.0, x0 + 106.0, x1 - 106.0, x1 - 32.0] {
                    r.rect_px(px as isize - 4, y as isize - 20, 8, 42, OUT);
                    r.rect_px(px as isize - 2, y as isize - 18, 4, 38, PINE_DK);
                }
            }
            // (Two to a rack, end to end.)
            canoe(&mut r, (x0, y), (x0 + 136.0, y), 14.0, col, false);
            if !out {
                canoe(&mut r, (x1 - 136.0, y), (x1, y), 14.0, BLANKETS[(k * 2 + 3 + flip as usize) % 6], false);
            }
            r.mark_tiles(x0 as isize / 16, y as isize / 16 - 1, 18, 3, CellState::Occupied);
        }
    }
    canoe(&mut r, (590.0, 262.0), (698.0, 292.0), 14.0, [206, 196, 166, 255], true);
    ripple(&mut r, 645.0, 280.0, 72.0, 28.0);
    otter(&mut r, 560.0, 130.0, true, CREAM);
    for (k, (x, y)) in [(480.0f32, 200.0f32), (500.0, 226.0), (780.0, 150.0), (800.0, 330.0), (762.0, 344.0)].into_iter().enumerate() {
        lily(&mut r, x, y, 13.0 + (k % 2) as f32 * 5.0, k % 2 == 0);
    }
    frog(&mut r, 780.0, 144.0);
    board(&mut r, 200, "CANOES", BLUE, CREAM);
    board(&mut r, 1070, "ONE OUT", RED, CREAM);
    // The one being mended.
    r.mark_tiles(12, 30, 9, 3, CellState::Occupied);
    if r.render_pixels {
        for x in [214isize, 302] {
            r.rect_px(x, 484, 8, 44, OUT);
            r.rect_px(x + 2, 486, 4, 40, PINE);
            r.rect_px(x - 9, 522, 26, 6, OUT);
            r.rect_px(x - 8, 523, 24, 3, PINE_LT);
        }
    }
    canoe(&mut r, (194.0, 502.0), (330.0, 502.0), 15.0, [176, 128, 84, 255], true);
    if r.render_pixels {
        // Ribs showing where the skin is off it.
        for k in 0..7isize {
            r.rect_px(240 + k * 7, 490, 2, 24, PINE_LT);
        }
        pool(&mut r, 262.0, 540.0, 60.0, 8.0, [206, 172, 122, 255]);
        // Paddles in a rack, life jackets on pegs over the lockers.
        r.rect_px(900, 392, 330, 8, OUT);
        r.rect_px(901, 393, 328, 5, PINE);
    }
    for k in 0..11 {
        if k != 6 {
            let x = 918.0 + k as f32 * 29.0;
            paddle(&mut r, (x, 390.0), (x + 1.0, 438.0), BLANKETS[k % 6]);
        }
    }
    r.mark_tiles(56, 25, 21, 2, CellState::Occupied);
    if r.render_pixels {
        for k in 0..5isize {
            let (x, y) = (1016 + k * 30, 606);
            r.round_rect_px(x, y, 26, 30, 5, OUT);
            r.round_rect_px(x + 2, y + 2, 22, 26, 4, [226, 116, 52, 255]);
            r.rect_px(x + 11, y + 2, 4, 26, OUT);
            r.rect_px(x + 3, y + 12, 20, 3, MUSTARD);
            r.rect_px(x + 3, y + 20, 20, 3, MUSTARD);
            r.rect_px(x + 8, y, 10, 7, [120, 74, 50, 255]);
        }
        // The ring by the door.
        for a in 0..90 {
            let t = a as f32 / 90.0 * std::f32::consts::TAU;
            r.ellipse_px(520.0 + t.cos() * 12.0, 700.0 + t.sin() * 8.0, 5.4, 4.8, OUT);
        }
        for a in 0..90 {
            let t = a as f32 / 90.0 * std::f32::consts::TAU;
            r.ellipse_px(520.0 + t.cos() * 12.0, 699.4 + t.sin() * 8.0, 4.0, 3.4, if a / 11 % 2 == 0 { RED } else { CREAM });
        }
    }
    fern(&mut r, 1236.0, 744.0, 40.0);
    ivy(&mut r, 1, 4, 71);
    ivy(&mut r, 73, 6, 72);
    motes(&mut r, 440, 380, 400, 200, 73);
    r
}
