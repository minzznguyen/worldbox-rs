//! Insides of the abandoned logging town in Walnut Grove (village/logging_town.rs). They are
//! furnished like the town's rooms and then left to rot: greyed with dust, holed, overgrown and
//! scored with claw marks, with the Nephilim asleep in the wreckage.

use super::canvas::{blend, shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [24, 17, 16, 255];
const VOID: Rgba = [9, 7, 9, 255];
const SKIN: Rgba = [140, 124, 106, 255];
const HAIR: Rgba = [46, 40, 42, 255];
const HIDE: Rgba = [112, 74, 44, 255];
const BRONZE: Rgba = [186, 134, 54, 255];
const BONE: Rgba = [216, 206, 180, 255];
const EYE: Rgba = [255, 204, 64, 255];
const MOSS: Rgba = [84, 108, 56, 255];
const IRON: Rgba = [78, 82, 86, 255];
const RUST: Rgba = [142, 80, 46, 255];
const LOG: Rgba = [104, 72, 50, 255];
const CUT: Rgba = [188, 154, 106, 255];

pub(super) fn plank() -> FloorStyle {
    FloorStyle::Hardwood { a: [164, 122, 82, 255], b: [146, 106, 70, 255], grain: [116, 84, 56, 255] }
}

pub(super) fn dirt() -> FloorStyle {
    FloorStyle::InfieldDirt { base: [112, 92, 70, 255], pebble: [142, 124, 100, 255] }
}

fn walls() -> RoomPalette {
    RoomPalette {
        outline: OUT,
        wall_top: [70, 58, 48, 255],
        plaster: [122, 108, 92, 255],
        plaster_hi: [146, 130, 112, 255],
        wainscot_top: [104, 86, 68, 255],
        wainscot_mid: [84, 68, 54, 255],
        wainscot_dk: [54, 42, 34, 255],
        trim: [128, 104, 78, 255],
        mat_main: [92, 54, 42, 255],
        mat_trim: [138, 116, 84, 255],
    }
}

pub(super) fn start(render_pixels: bool, floor: FloorStyle) -> (HiResRoom, RoomPalette) {
    let mut r = HiResRoom::new(render_pixels);
    let pal = walls();
    r.build_shell(&pal, floor);
    (r, pal)
}

// ---------------------------------------------------------------------------
// Rot and ruin
// ---------------------------------------------------------------------------

/// Fifty years of dust and damp over everything drawn so far: darker, greyer, blotched, with moss
/// spreading from the walls. `sooty` is how much of it burned (0 to 1, from the right-hand side).
pub(super) fn left_to_rot(r: &mut HiResRoom, sooty: f32) {
    if !r.render_pixels {
        return;
    }
    let (w, h) = (super::INTERIOR_W, super::INTERIOR_H);
    let soft = |x: usize, y: usize, cell: usize, salt: usize| -> f32 {
        // Smoothed noise over cells.
        let (cx, cy) = (x / cell, y / cell);
        let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
        let n = |a: usize, b: usize| (tile_hash(a + salt, b + salt * 3) & 255) as f32 / 255.0;
        let top = n(cx, cy) + (n(cx + 1, cy) - n(cx, cy)) * fx;
        let low = n(cx, cy + 1) + (n(cx + 1, cy + 1) - n(cx, cy + 1)) * fx;
        top + (low - top) * fy
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let c = r.px[i];
            let grey = (c[0] as f32 * 0.35 + c[1] as f32 * 0.45 + c[2] as f32 * 0.2) as u8;
            let blotch = soft(x, y, 64, 3) * 0.6 + soft(x, y, 22, 7) * 0.4;
            let mut out = blend(c, [grey, grey, (grey as f32 * 0.96) as u8, 255], 0.36);
            let dim = 0.62 + 0.2 * blotch;
            for k in 0..3 {
                out[k] = (out[k] as f32 * dim) as u8;
            }
            // Moss from the edges inward.
            let edge = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / 16.0;
            let green = soft(x, y, 30, 11) + 0.4 * soft(x, y, 9, 13) - 0.13 * edge;
            if green > 0.62 && tile_hash(x / 2, y / 2) % 5 != 0 {
                out = blend(out, shade(MOSS, (tile_hash(x / 2, y / 2) % 24) as i16 - 22), 0.72);
            }
            let burn = (x as f32 / w as f32 - (1.0 - sooty)) * 5.0 + soft(x, y, 48, 17) - 0.4;
            if sooty > 0.0 && burn > 0.0 {
                out = blend(out, [22, 19, 20, 255], (burn * 1.3).min(0.8));
            }
            r.px[i] = out;
        }
    }
}

/// A line of round brush strokes from point to point, `r0` thick to `r1`.
pub(super) fn stroke(r: &mut HiResRoom, pts: &[(f32, f32)], r0: f32, r1: f32, col: Rgba) {
    let n = (pts.len() - 1).max(1) as f32;
    for (i, w) in pts.windows(2).enumerate() {
        let len = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        let steps = (len / 1.5).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let rr = r0 + (r1 - r0) * (i as f32 + t) / n;
            r.ellipse_px(w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t, rr, rr, col);
        }
    }
}

/// The same, as something solid: outlined, lit from the upper left.
pub(super) fn limb(r: &mut HiResRoom, pts: &[(f32, f32)], r0: f32, r1: f32, col: Rgba) {
    stroke(r, pts, r0 + 2.0, r1 + 2.0, OUT);
    stroke(r, pts, r0, r1, shade(col, -26));
    let up: Vec<_> = pts.iter().map(|p| (p.0 - r0 * 0.18, p.1 - r0 * 0.24)).collect();
    stroke(r, &up, r0 * 0.78, r1 * 0.78, col);
    let hi: Vec<_> = pts.iter().map(|p| (p.0 - r0 * 0.32, p.1 - r0 * 0.44)).collect();
    stroke(r, &hi, r0 * 0.3, r1 * 0.3, shade(col, 18));
}

/// A hole broken through the floor, boards splintered round it. Nobody walks here.
pub(super) fn floor_hole(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize, eyes: &[(isize, isize)]) {
    r.lying(|r| {
        r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
        if !r.render_pixels {
            return;
        }
        let (x0, y0, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
        for y in 0..h {
            let ragged = |s: usize| (tile_hash((y / 8) as usize, s + tx as usize) % 14) as isize;
            let (a, b) = (ragged(1), w - ragged(2));
            // A lip of broken board, a lit edge, then the dark.
            r.hline_px(x0 + a - 3, x0 + b + 3, y0 + y, OUT);
            r.hline_px(x0 + a, x0 + b, y0 + y, if y < 5 { [46, 36, 30, 255] } else { VOID });
        }
        for k in (x0 + 14..x0 + w - 12).step_by(34) {
            let long = 12 + (tile_hash(k as usize, ty as usize) % 26) as isize;
            r.rect_px(k, y0, 7, long, OUT);
            r.rect_px(k + 1, y0, 5, long - 2, [92, 76, 60, 255]);
            r.rect_px(k + 10, y0 + h - long / 2, 6, long / 2, [74, 60, 48, 255]);
        }
        for &(ex, ey) in eyes {
            eyes_in_the_dark(r, x0 + ex, y0 + ey);
        }
    });
}

pub(super) fn eyes_in_the_dark(r: &mut HiResRoom, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    for ex in [x, x + 17] {
        r.ellipse_px(ex as f32 + 3.0, y as f32 + 2.0, 7.0, 5.0, [58, 34, 16, 255]);
        r.rect_px(ex, y, 7, 4, EYE);
        r.rect_px(ex + 3, y, 2, 4, [140, 40, 20, 255]);
        r.hline_px(ex, ex + 6, y - 1, OUT);
    }
}

/// Four gouges, each as long as an arm.
pub(super) fn claws(r: &mut HiResRoom, x: isize, y: isize, len: isize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for k in 0..4isize {
            let (a, b) = (((x + k * 13) as f32, (y + (k % 2) * 6) as f32), ((x + k * 13 - len / 3) as f32, (y + len - (k % 3) * 9) as f32));
            stroke(r, &[(a.0 + 1.5, a.1 + 1.5), (b.0 + 1.5, b.1)], 2.6, 0.8, [150, 128, 104, 255]);
            stroke(r, &[a, b], 2.4, 0.7, VOID);
        }
    });
}

/// Old bones, a skull among them. Walked over.
pub(super) fn bones(r: &mut HiResRoom, x: isize, y: isize) {
    r.lying(|r| r.at_size(0.58, x as f32 + 46.0, y as f32 + 14.0, |r| {
        if !r.render_pixels {
            return;
        }
        let (fx, fy) = (x as f32, y as f32);
        limb(r, &[(fx + 22.0, fy + 4.0), (fx + 52.0, fy + 14.0)], 2.6, 2.6, BONE);
        r.ellipse_px(fx + 52.0, fy + 11.0, 3.6, 3.0, BONE);
        r.ellipse_px(fx + 53.0, fy + 17.0, 3.6, 3.0, BONE);
        limb(r, &[(fx + 14.0, fy + 26.0), (fx + 46.0, fy + 22.0)], 2.2, 2.2, BONE);
        for k in 0..4 {
            let rx = fx + 58.0 + k as f32 * 8.0;
            stroke(r, &[(rx, fy + 28.0), (rx + 5.0, fy + 14.0), (rx + 12.0, fy + 10.0)], 2.6, 1.6, OUT);
            stroke(r, &[(rx, fy + 28.0), (rx + 5.0, fy + 14.0), (rx + 12.0, fy + 10.0)], 1.5, 0.8, BONE);
        }
        r.ellipse_px(fx + 8.0, fy + 9.0, 11.0, 10.0, OUT);
        r.ellipse_px(fx + 8.0, fy + 9.0, 9.0, 8.0, BONE);
        r.rect_px(x + 4, y + 14, 9, 7, OUT);
        r.rect_px(x + 5, y + 14, 7, 5, shade(BONE, -24));
        for k in [3isize, 10] {
            r.rect_px(x + k, y + 7, 4, 5, OUT);
        }
        for k in [6isize, 9] {
            r.vline_px(x + k, y + 15, y + 18, OUT);
        }
    }));
}

/// Loose boards fallen from the roof. Walked over.
pub(super) fn fallen_boards(r: &mut HiResRoom, x: isize, y: isize, salt: usize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for k in 0..4usize {
            let h = tile_hash(salt + k, salt * 7 + k);
            let (ax, ay) = ((x + (h % 60) as isize) as f32, (y + (h / 60 % 40) as isize) as f32);
            let a = (h / 2400 % 100) as f32 / 100.0 * 2.4 - 1.2;
            let len = 44.0 + (h / 7 % 40) as f32;
            let b = (ax + a.cos() * len, ay + a.sin() * len);
            stroke(r, &[(ax + 3.0, ay + 4.0), (b.0 + 3.0, b.1 + 4.0)], 4.6, 4.6, [30, 23, 20, 255]);
            stroke(r, &[(ax, ay), b], 4.4, 4.4, OUT);
            stroke(r, &[(ax, ay), b], 3.0, 3.0, shade([108, 90, 72, 255], (h % 30) as i16 - 15));
            stroke(r, &[(ax, ay - 1.0), (b.0, b.1 - 1.0)], 0.8, 0.8, [146, 126, 104, 255]);
        }
    });
}

/// A breach in the back wall: grey daylight and vines, and the light it throws on the floor.
pub(super) fn breach(r: &mut HiResRoom, tx: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let (x0, w) = (tx * 16, tw * 16);
    for x in 0..w {
        let bite = (tile_hash((x / 5) as usize, tx as usize) % 8) as isize;
        r.vline_px(x0 + x, bite, 31 - bite / 2, OUT);
        r.vline_px(x0 + x, bite + 2, 28 - bite / 2, [150, 164, 156, 255]);
        if tile_hash((x / 7) as usize, 5) % 3 == 0 {
            r.vline_px(x0 + x, 12 + bite, 28 - bite / 2, [74, 96, 70, 255]);
        }
    }
    for dy in 0..230isize {
        let fade = ((230 - dy) as u32 * 46 / 230) as u8;
        let spread = dy / 7;
        r.tint_rect_px(x0 + dy / 3 - spread / 2, 32 + dy, w + spread, 1, [190, 204, 190, fade]);
    }
    for k in 0..(w / 13) {
        let x = x0 + 4 + k * 13;
        let long = 26 + (tile_hash(k as usize, 9) % 34) as isize;
        for y in 0..long {
            let sway = ((y / 9 + k) % 3) - 1;
            r.rect_px(x + sway, y + 2, 2, 1, shade(MOSS, -18));
            if y % 7 == 3 {
                r.rect_px(x + sway - 2, y + 2, 6, 3, MOSS);
            }
        }
    }
}

/// Shelves with most of what was on them gone.
pub(super) fn swept_bare(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for row in 0..2isize {
            for k in 0..tw * 2 {
                if tile_hash((tx * 5 + k) as usize, (ty * 3 + row) as usize) % 100 < 80 {
                    r.rect_px(tx * 16 + 2 + k * 8, ty * 16 + 5 + row * 12, 8, 9, [38, 29, 25, 255]);
                }
            }
        }
    });
}

/// A bed of torn hides, brush and splintered beams.
pub(super) fn nest(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        r.ellipse_px(cx + 4.0, cy + 8.0, rx, ry, [20, 15, 14, 255]);
        r.ellipse_px(cx, cy, rx, ry, [52, 40, 32, 255]);
        let mut k = 0usize;
        while k < 130 {
            let h = tile_hash(k + 17, cx as usize + k * 3);
            let a = k as f32 / 130.0 * std::f32::consts::TAU * 3.0;
            let d = 0.62 + (h % 40) as f32 / 100.0;
            let (x, y) = (cx + a.cos() * rx * d, cy + a.sin() * ry * d);
            let turn = a + 1.2 + (h / 40 % 80) as f32 / 100.0;
            let len = 16.0 + (h / 3200 % 22) as f32;
            let end = (x + turn.cos() * len, y + turn.sin() * len * 0.7);
            stroke(r, &[(x, y), end], 2.8, 1.6, OUT);
            let col = [[104, 82, 60, 255], [82, 62, 46, 255], [126, 104, 78, 255], [66, 80, 46, 255]][h % 4];
            stroke(r, &[(x, y - 0.6), (end.0, end.1 - 0.6)], 1.6, 0.8, col);
            k += 1;
        }
        r.ellipse_px(cx, cy, rx * 0.62, ry * 0.6, [70, 50, 38, 255]);
    });
}

/// One of the Nephilim asleep on its back, seen from above, its middle at (cx, cy): eleven tiles
/// from hair to heel. `turned` puts its head at the right; `watching` has its eyes open.
pub(super) fn sleeper(r: &mut HiResRoom, cx: isize, cy: isize, turned: bool, watching: bool) {
    r.mark_tiles((cx - 80) / 16, (cy - 34) / 16, 9, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let s = 6.6f32;
    let at = |x: f32, y: f32| {
        let dx = (x - 11.5) * s;
        (cx as f32 + if turned { -dx } else { dx }, cy as f32 + (y - 7.0) * s)
    };
    // The shadow it lies in.
    let c = at(9.0, 8.4);
    r.ellipse_px(c.0, c.1, 52.0, 42.0, [28, 21, 19, 255]);
    // Hair spread over the floor.
    for k in 0..15 {
        let a = 1.9 + k as f32 * 0.17;
        let (hx, hy) = (3.0 + a.cos() * (6.0 + (k % 3) as f32), 7.0 + a.sin() * (6.6 + (k % 4) as f32 * 0.6));
        stroke(r, &[at(3.0, 7.0), at(hx * 0.5 + 1.2, hy + 0.5), at(hx, hy)], 5.5, 1.0, if k % 4 == 0 { shade(HAIR, 26) } else { HAIR });
    }
    // Legs: one straight, one drawn up at the knee; long feet.
    limb(r, &[at(16.0, 4.6), at(21.5, 3.4), at(26.5, 3.0)], 14.0, 9.0, SKIN);
    limb(r, &[at(27.0, 3.6), at(27.6, 0.8)], 6.5, 4.5, shade(SKIN, -14));
    limb(r, &[at(16.0, 9.4), at(21.0, 14.2)], 15.5, 12.0, SKIN);
    limb(r, &[at(21.0, 14.2), at(26.4, 11.4)], 11.0, 8.0, SKIN);
    limb(r, &[at(26.9, 11.6), at(28.4, 9.0)], 6.5, 4.5, shade(SKIN, -14));
    // The far arm flung up over its head.
    limb(r, &[at(8.0, 3.2), at(12.0, -1.2), at(8.4, -3.6)], 11.0, 8.0, SKIN);
    let (hx, hy) = at(7.0, -4.0);
    r.ellipse_px(hx, hy, 11.0, 9.5, OUT);
    r.ellipse_px(hx, hy, 9.0, 7.5, shade(SKIN, -12));
    // Chest and belly.
    for (x, y, rx, ry) in [(8.0f32, 7.0f32, 33.0f32, 34.0f32), (12.0, 7.0, 32.0, 28.0)] {
        let p = at(x, y);
        r.ellipse_px(p.0, p.1, rx + 2.0, ry + 2.0, OUT);
    }
    for (x, y, rx, ry) in [(8.0f32, 7.0f32, 33.0f32, 34.0f32), (12.0, 7.0, 32.0, 28.0)] {
        let p = at(x, y);
        r.ellipse_px(p.0, p.1, rx, ry, shade(SKIN, -26));
        r.ellipse_px(p.0 - 3.0, p.1 - 5.0, rx * 0.88, ry * 0.8, SKIN);
    }
    let p = at(8.2, 4.4);
    r.ellipse_px(p.0, p.1, 15.0, 8.0, shade(SKIN, 14));
    let p = at(8.2, 9.2);
    r.ellipse_px(p.0, p.1, 15.0, 8.0, shade(SKIN, 7));
    for k in 0..4 {
        for (a, b) in [(4.4f32, 6.2f32), (7.8, 9.6)] {
            let x = 10.4 + k as f32 * 1.0;
            stroke(r, &[at(x, a), at(x + 0.4, b)], 1.1, 0.7, shade(SKIN, -34));
        }
    }
    // An old wound, badly healed.
    stroke(r, &[at(6.0, 9.6), at(10.6, 5.4)], 1.8, 1.0, [92, 66, 58, 255]);
    // Hide round the hips.
    for (g, col) in [(2.0f32, OUT), (0.0, HIDE)] {
        stroke(r, &[at(15.2, 3.4), at(15.7, 7.0), at(15.2, 10.8)], 12.0 + g, 12.0 + g, col);
    }
    for k in 0..6 {
        stroke(r, &[at(14.4, 3.2 + k as f32 * 1.5), at(16.8, 3.6 + k as f32 * 1.4)], 1.2, 0.8, shade(HIDE, -28));
    }
    // The near arm across the floor, bronze shackle at the wrist, fingers loose.
    limb(r, &[at(7.0, 11.0), at(9.6, 15.4), at(14.4, 16.6)], 11.5, 8.0, SKIN);
    let (hx, hy) = at(16.2, 16.8);
    for k in 0..4 {
        let f = at(18.6, 15.4 + k as f32 * 0.95);
        limb(r, &[(hx, hy), f], 3.6, 2.4, shade(SKIN, -8));
    }
    r.ellipse_px(hx, hy, 9.0, 8.0, shade(SKIN, -8));
    stroke(r, &[at(13.3, 15.1), at(13.3, 17.9)], 4.4, 4.4, OUT);
    stroke(r, &[at(13.3, 15.1), at(13.3, 17.9)], 2.8, 2.8, BRONZE);
    // The head: heavy brow, broad nose, grey in the beard.
    let (hx, hy) = at(2.6, 7.0);
    r.ellipse_px(hx, hy, 23.0, 22.0, OUT);
    r.ellipse_px(hx, hy, 21.0, 20.0, shade(SKIN, -18));
    r.ellipse_px(hx - 2.0, hy - 3.0, 18.0, 16.5, SKIN);
    for k in 0..9 {
        let y = 4.6 + k as f32 * 0.6;
        stroke(r, &[at(4.6, y), at(7.8 - (k as f32 - 4.0).abs() * 0.35, y + 0.2)], 3.0, 1.2, if k % 3 == 1 { [104, 98, 96, 255] } else { HAIR });
    }
    stroke(r, &[at(1.7, 4.9), at(1.5, 7.0), at(1.7, 9.1)], 2.4, 2.4, shade(SKIN, -32));
    stroke(r, &[at(2.2, 7.0), at(3.8, 7.0)], 3.0, 4.4, shade(SKIN, 10));
    stroke(r, &[at(4.9, 6.2), at(4.9, 7.8)], 1.2, 1.2, OUT);
    for y in [5.6f32, 8.4] {
        let (ex, ey) = at(2.5, y);
        r.ellipse_px(ex, ey, 4.4, 4.4, [52, 40, 38, 255]);
        if watching {
            r.ellipse_px(ex, ey, 3.2, 3.2, EYE);
            r.ellipse_px(ex, ey, 1.2, 1.2, [120, 30, 20, 255]);
        } else {
            r.vline_px(ex as isize, ey as isize - 3, ey as isize + 3, OUT);
        }
    }
}

/// Everything a little darker away from the middle, so the corners are not to be trusted.
pub(super) fn gloom(r: &mut HiResRoom) {
    if !r.render_pixels {
        return;
    }
    let (w, h) = (super::INTERIOR_W, super::INTERIOR_H);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 / w as f32 * 2.0 - 1.0, y as f32 / h as f32 * 2.0 - 1.0);
            let d = (dx * dx * 0.8 + dy * dy * 0.7).sqrt();
            // In steps, so it sits with the pixel art.
            let g = (tile_hash(x / 2, y / 2) % 100) as f32 / 100.0;
            let k = ((d - 0.45).max(0.0) * 0.55 * 12.0 + g).floor() / 12.0;
            if k > 0.0 {
                let i = y * w + x;
                r.px[i] = blend(r.px[i], [10, 9, 12, 255], k.min(0.6));
            }
        }
    }
}

/// A log lying along the floor. Nobody walks through it.
fn log_h(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, x1, y) = ((tx * 16 + 14) as f32, ((tx + tw) * 16 - 16) as f32, (ty * 16 + 16) as f32);
    limb(r, &[(x0, y), (x1, y)], 14.0, 14.0, LOG);
    for k in 0..(tw * 5) {
        let h = tile_hash(k as usize, (tx + ty * 3) as usize);
        let (x, yy) = (x0 as isize + (h % (tw * 15).max(1) as usize) as isize, y as isize - 10 + (h / 97 % 20) as isize);
        r.rect_px(x, yy, 10 + (h % 9) as isize, 2, shade(LOG, -30));
    }
    for (rr, c) in [(16.0, OUT), (14.0, LOG), (12.0, CUT), (8.5, shade(CUT, -26)), (6.5, CUT), (3.0, shade(CUT, -26)), (1.4, CUT)] {
        r.ellipse_px(x1, y, rr * 0.8, rr, c);
    }
}

/// A big circular saw, its teeth caught the light once.
fn saw_blade(r: &mut HiResRoom, cx: f32, cy: f32, rad: f32) {
    let t = (rad / 16.0).ceil() as isize;
    r.mark_tiles(cx as isize / 16 - t + 1, cy as isize / 16 - t + 1, t * 2 - 1, t * 2 - 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(cx + 5.0, cy + 8.0, rad + 3.0, rad + 3.0, [24, 18, 16, 255]);
    let teeth = (rad * 0.55) as usize;
    for k in 0..teeth {
        let a = k as f32 / teeth as f32 * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        let b = a + 0.07;
        stroke(r, &[(cx + c * (rad - 4.0), cy + s * (rad - 4.0)), (cx + b.cos() * (rad + 6.0), cy + b.sin() * (rad + 6.0))], 4.2, 1.6, OUT);
        stroke(r, &[(cx + c * (rad - 4.0), cy + s * (rad - 4.0)), (cx + b.cos() * (rad + 4.5), cy + b.sin() * (rad + 4.5))], 2.8, 0.8, shade(IRON, 46));
    }
    r.ellipse_px(cx, cy, rad, rad, OUT);
    r.ellipse_px(cx, cy, rad - 2.0, rad - 2.0, shade(IRON, 14));
    for y in -(rad as isize)..=(rad as isize) {
        for x in -(rad as isize)..=(rad as isize) {
            let d = ((x * x + y * y) as f32).sqrt();
            if d > rad - 3.0 {
                continue;
            }
            let h = tile_hash((x + 200) as usize / 3, (y + 200) as usize / 3) % 100;
            let big = tile_hash((x + 200) as usize / 14, (y + 200) as usize / 14) % 100;
            if big < 42 && h < 60 {
                r.set_px(cx as isize + x, cy as isize + y, shade(RUST, (h % 30) as i16 - 15));
            } else if (d as isize) % 11 == 0 {
                r.set_px(cx as isize + x, cy as isize + y, shade(IRON, 30));
            }
        }
    }
    r.ellipse_px(cx, cy, 15.0, 15.0, OUT);
    r.ellipse_px(cx, cy, 13.0, 13.0, IRON);
    r.ellipse_px(cx, cy, 5.0, 5.0, OUT);
}

pub(super) fn rails_h(r: &mut HiResRoom, tx0: isize, tx1: isize, ty: isize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for x in (tx0 * 16..tx1 * 16).step_by(26) {
            if tile_hash(x as usize, 3) % 7 != 0 {
                r.rect_px(x, ty * 16 - 4, 11, 56, OUT);
                r.rect_px(x + 1, ty * 16 - 3, 9, 54, [74, 58, 46, 255]);
            }
        }
        for y in [ty * 16 + 5, ty * 16 + 39] {
            r.rect_px(tx0 * 16, y, (tx1 - tx0) * 16, 6, OUT);
            r.rect_px(tx0 * 16, y + 1, (tx1 - tx0) * 16, 3, shade(RUST, -10));
            r.hline_px(tx0 * 16, tx1 * 16, y + 1, shade(IRON, 40));
        }
    });
}

fn rails_v(r: &mut HiResRoom, tx: isize, ty0: isize, ty1: isize) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for y in (ty0 * 16..ty1 * 16).step_by(26) {
            if tile_hash(y as usize, tx as usize) % 7 != 0 {
                r.rect_px(tx * 16 - 10, y, 116, 11, OUT);
                r.rect_px(tx * 16 - 9, y + 1, 114, 9, [74, 58, 46, 255]);
            }
        }
        for x in [tx * 16 + 6, tx * 16 + 82] {
            r.rect_px(x, ty0 * 16, 7, (ty1 - ty0) * 16, OUT);
            r.rect_px(x + 1, ty0 * 16, 4, (ty1 - ty0) * 16, shade(RUST, -10));
            r.vline_px(x + 1, ty0 * 16, ty1 * 16, shade(IRON, 40));
        }
    });
}

/// Sawdust, or ash, or standing water, lying on the floor in a ragged pool.
pub(super) fn pool(r: &mut HiResRoom, cx: f32, cy: f32, rx: f32, ry: f32, col: Rgba) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        for y in (cy - ry * 1.2) as isize..(cy + ry * 1.2) as isize {
            for x in (cx - rx * 1.2) as isize..(cx + rx * 1.2) as isize {
                let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                let a = dy.atan2(dx);
                let edge = 1.0 + 0.05 * (a * 3.0 + cx).sin() + 0.05 * (a * 7.0 + cy).sin() + 0.03 * (a * 13.0).sin();
                let d = (dx * dx + dy * dy).sqrt() / edge;
                let g = (tile_hash(x.max(0) as usize / 2, y.max(0) as usize / 2) % 100) as f32 / 100.0;
                if d + g * 0.16 < 1.0 {
                    r.set_px(x, y, shade(col, (g * 22.0) as i16 - 11 + ((1.0 - d) * 12.0) as i16));
                }
            }
        }
    });
}

/// An iron stove on its side, its pipe down across the floor.
fn fallen_stove(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 4, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = ((tx * 16) as f32, (ty * 16) as f32);
    limb(r, &[(x + 60.0, y + 24.0), (x + 128.0, y + 52.0)], 8.0, 8.0, [58, 56, 58, 255]);
    limb(r, &[(x + 16.0, y + 24.0), (x + 46.0, y + 24.0)], 21.0, 18.0, [64, 62, 64, 255]);
    r.rect_px(tx * 16 + 16, ty * 16 + 14, 22, 18, OUT);
    r.rect_px(tx * 16 + 18, ty * 16 + 16, 18, 14, VOID);
    pool(r, x + 20.0, y + 56.0, 38.0, 14.0, [66, 62, 62, 255]);
}

// ---------------------------------------------------------------------------
// The nine
// ---------------------------------------------------------------------------

pub(super) const SAWMILL_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.24, "Reading the names cut in the wall by the belts"),
    (0.80, 0.24, "Trying the lever of the dead saw"),
    (0.50, 0.70, "Standing very still in the sawdust"),
    (0.36, 0.86, "Watching the giant breathe"),
    (0.80, 0.86, "Listening at the hole in the floor"),
];

pub(super) fn build_sawmill(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, plank());
    r.draw_v_partition(62, 2, 13, &pal);
    r.draw_h_partition(62, 79, 13, &pal);
    r.carve_h_doorway(68, 13, 5, plank(), &pal);
    office_desk(&mut r, 72, 4, false);
    locker_bank(&mut r, 64, 3, 6, [104, 112, 108, 255]);
    crate_barrel_stack(&mut r, 3, 3);
    crate_barrel_stack(&mut r, 6, 4);
    crate_barrel_stack(&mut r, 75, 24);
    crate_barrel_stack(&mut r, 73, 26);
    left_to_rot(&mut r, 0.0);
    // Pulleys along the wall and the belts still on them.
    if r.render_pixels {
        for (x, rad) in [(190.0f32, 22.0f32), (330.0, 30.0), (520.0, 22.0), (700.0, 34.0)] {
            r.ellipse_px(x, 52.0, rad + 2.0, rad * 0.8 + 2.0, OUT);
            r.ellipse_px(x, 52.0, rad, rad * 0.8, RUST);
            r.ellipse_px(x, 52.0, rad - 6.0, rad * 0.8 - 6.0, [58, 46, 42, 255]);
            r.ellipse_px(x, 52.0, 5.0, 5.0, IRON);
        }
        stroke(&mut r, &[(190.0, 32.0), (330.0, 27.0)], 3.0, 3.0, [52, 38, 32, 255]);
        stroke(&mut r, &[(190.0, 70.0), (330.0, 76.0)], 3.0, 3.0, [52, 38, 32, 255]);
        stroke(&mut r, &[(700.0, 80.0), (690.0, 180.0), (712.0, 262.0)], 3.4, 3.4, [52, 38, 32, 255]);
    }
    breach(&mut r, 24, 8);
    // The log carriage, stopped halfway through a cut.
    rails_h(&mut r, 2, 60, 17);
    log_h(&mut r, 6, 17, 32);
    saw_blade(&mut r, 712.0, 304.0, 66.0);
    pool(&mut r, 800.0, 372.0, 120.0, 34.0, [186, 154, 108, 255]);
    fallen_boards(&mut r, 860, 250, 4);
    pool(&mut r, 270.0, 610.0, 230.0, 118.0, [178, 146, 100, 255]);
    sleeper(&mut r, 260, 604, false, true);
    floor_hole(&mut r, 60, 32, 13, 9, &[(60, 58), (130, 92)]);
    claws(&mut r, 900, 470, 74);
    claws(&mut r, 520, 440, 60);
    bones(&mut r, 760, 640);
    fallen_boards(&mut r, 1090, 660, 9);
    gloom(&mut r);
    r
}

pub(super) const BURNER_SPOTS: [(f32, f32, &str); 5] = [
    (0.24, 0.36, "Tracing the claw marks up the iron"),
    (0.76, 0.36, "Looking up at the sky through the torn plates"),
    (0.50, 0.24, "Counting the bones"),
    (0.27, 0.72, "Backing away from the nest"),
    (0.73, 0.72, "Holding their breath"),
];

pub(super) fn build_burner(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, dirt());
    left_to_rot(&mut r, 0.0);
    // Round and made of iron: nothing outside the ring but dark.
    let ring = |tx: f32, ty: f32| ((tx - 40.0) / 34.5).powi(2) + ((ty - 25.0) / 21.5).powi(2);
    for ty in 0..48isize {
        for tx in 0..80isize {
            let door = (37..43).contains(&tx) && ty > 40;
            if ring(tx as f32 + 0.5, ty as f32 + 0.5) > 0.93 && !door {
                r.set_tile(tx, ty, CellState::Occupied);
            }
        }
    }
    if r.render_pixels {
        for y in 0..768isize {
            for x in 0..1280isize {
                let (u, v) = (x as f32 / 16.0, y as f32 / 16.0);
                let d = ring(u, v);
                if (592..688).contains(&x) && y > 640 {
                    if !(596..684).contains(&x) && d > 0.93 {
                        r.set_px(x, y, OUT);
                    }
                    continue;
                }
                let g = (tile_hash(x as usize / 3, y as usize / 3) % 100) as i16;
                if d > 1.16 {
                    r.set_px(x, y, VOID);
                } else if d > 0.93 {
                    // The plates, riveted, lit where the tear lets the sky in.
                    let a = (v - 25.0).atan2(u - 40.0);
                    let seam = (a * 9.0).rem_euclid(1.0) < 0.05 || d < 0.945 || d > 1.145;
                    let rivet = (a * 45.0).rem_euclid(1.0) < 0.3 && (0.965..0.985).contains(&d);
                    let lit = if a > -2.6 && a < -0.6 { 0 } else { -26 };
                    let c = if seam {
                        OUT
                    } else if rivet {
                        shade(IRON, 20)
                    } else if tile_hash(((a + 4.0) * 9.0) as usize, 2) % 4 == 0 {
                        shade(IRON, g / 5 - 14 + lit)
                    } else {
                        shade(RUST, g / 4 - 24 + lit)
                    };
                    r.set_px(x, y, c);
                } else {
                    // Black ground, a last crust of ash.
                    let i = y as usize * super::INTERIOR_W + x as usize;
                    r.px[i] = blend(r.px[i], [34, 30, 31, 255], 0.45 + 0.4 * d);
                }
            }
        }
    }
    pool(&mut r, 640.0, 400.0, 390.0, 220.0, [72, 66, 64, 255]);
    nest(&mut r, 640.0, 384.0, 210.0, 128.0);
    sleeper(&mut r, 640, 384, false, false);
    for (x, y) in [(300, 260), (900, 230), (330, 540), (880, 560), (610, 130), (210, 420)] {
        bones(&mut r, x, y);
    }
    claws(&mut r, 1010, 380, 80);
    claws(&mut r, 420, 170, 60);
    gloom(&mut r);
    r
}

pub(super) const STORE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.28, "Picking over the last tins on the shelves"),
    (0.52, 0.32, "Looking for the till money"),
    (0.84, 0.28, "Trying the stockroom door"),
    (0.20, 0.84, "Edging past the sleeper"),
    (0.76, 0.76, "Reading what the company was owed"),
];

pub(super) fn build_store(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, plank());
    r.draw_v_partition(56, 2, 26, &pal);
    r.draw_h_partition(56, 79, 26, &pal);
    r.carve_v_doorway(56, 12, 5, plank(), &pal);
    r.carve_h_doorway(65, 26, 6, plank(), &pal);
    for (x, s) in [(3, 1), (20, 2), (37, 3)] {
        grocery_aisle_rack(&mut r, x, 3, 13, s);
    }
    grocery_aisle_rack(&mut r, 3, 11, 13, 4);
    grocery_aisle_rack(&mut r, 24, 11, 10, 5);
    service_counter_h(&mut r, 40, 17, 14, [150, 110, 70, 255], [92, 60, 38, 255], pal.trim);
    cash_register(&mut r, 45, 17);
    for (x, y) in [(59, 4), (63, 4), (67, 5), (74, 4), (74, 8), (59, 20), (74, 20)] {
        crate_barrel_stack(&mut r, x, y);
    }
    bookshelf(&mut r, 58, 29, 7);
    office_desk(&mut r, 70, 38, false);
    glass_display_case(&mut r, 48, 30, 6, [150, 140, 120, 255]);
    left_to_rot(&mut r, 0.0);
    for (tx, ty, tw) in [(3, 3, 13), (20, 3, 13), (37, 3, 13), (3, 11, 13), (24, 11, 10)] {
        swept_bare(&mut r, tx, ty, tw);
    }
    breach(&mut r, 46, 7);
    // Tins and sacks all over the floor.
    if r.render_pixels {
        for k in 0..64usize {
            let h = tile_hash(k + 31, k * 5);
            let (x, y) = (60 + (h % 780) as isize, 290 + (h / 780 % 420) as isize);
            r.ellipse_px(x as f32, y as f32 + 3.0, 6.0, 4.0, OUT);
            r.rect_px(x - 5, y - 6, 10, 9, OUT);
            r.rect_px(x - 4, y - 5, 8, 7, [[120, 66, 48, 255], [96, 104, 100, 255], [122, 110, 78, 255]][h % 3]);
            r.hline_px(x - 4, x + 3, y - 5, [150, 152, 148, 255]);
        }
    }
    sleeper(&mut r, 330, 560, false, true);
    floor_hole(&mut r, 62, 34, 6, 5, &[(34, 36)]);
    claws(&mut r, 700, 380, 70);
    claws(&mut r, 180, 330, 64);
    bones(&mut r, 560, 650);
    bones(&mut r, 1010, 250);
    fallen_boards(&mut r, 740, 540, 3);
    fallen_boards(&mut r, 980, 330, 12);
    gloom(&mut r);
    r
}

pub(super) const OFFICE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.34, "Studying the map of the claims"),
    (0.66, 0.34, "Looking into the opened safe"),
    (0.84, 0.44, "Turning over the unmade bed"),
    (0.24, 0.80, "Measuring a footprint against their own"),
    (0.74, 0.80, "Reading the last page of the log book"),
];

pub(super) fn build_office(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, plank());
    r.draw_v_partition(52, 2, 25, &pal);
    r.draw_h_partition(1, 79, 25, &pal);
    r.carve_v_doorway(52, 13, 5, plank(), &pal);
    r.carve_h_doorway(20, 25, 6, plank(), &pal);
    r.carve_h_doorway(38, 25, 6, plank(), &pal);
    r.carve_h_doorway(62, 25, 6, plank(), &pal);
    office_desk(&mut r, 14, 9, false);
    office_desk(&mut r, 32, 9, false);
    bookshelf(&mut r, 3, 3, 8);
    bookshelf(&mut r, 42, 3, 8);
    bed_single(&mut r, 73, 4, [110, 96, 82, 255], [84, 70, 60, 255]);
    wardrobe(&mut r, 66, 3);
    nightstand(&mut r, 70, 4);
    vault_door(&mut r, 55, 0);
    bookshelf(&mut r, 3, 29, 7);
    office_desk(&mut r, 60, 38, false);
    grandfather_clock(&mut r, 74, 29);
    crate_barrel_stack(&mut r, 74, 42);
    left_to_rot(&mut r, 0.0);
    if r.render_pixels {
        // The claims, pinned over the desks, every square of the grove crossed out.
        r.rect_px(300, 2, 190, 27, OUT);
        r.rect_px(303, 4, 184, 23, [176, 162, 128, 255]);
        for k in 0..11isize {
            let x = 310 + k * 16;
            r.stroke_rect_px(x, 7, 14, 17, [112, 98, 74, 255]);
            if k != 7 {
                stroke(&mut r, &[(x as f32 + 2.0, 9.0), (x as f32 + 11.0, 21.0)], 1.0, 1.0, [138, 50, 40, 255]);
                stroke(&mut r, &[(x as f32 + 11.0, 9.0), (x as f32 + 2.0, 21.0)], 1.0, 1.0, [138, 50, 40, 255]);
            }
        }
        // Papers everywhere.
        for k in 0..46usize {
            let h = tile_hash(k + 5, k * 11 + 2);
            let (x, y) = (90 + (h % 700) as isize, 190 + (h / 700 % 190) as isize);
            r.rect_px(x + 1, y + 2, 13, 10, [30, 24, 22, 255]);
            r.rect_px(x, y, 13, 10, shade([176, 166, 140, 255], (h % 30) as i16 - 18));
            r.hline_px(x + 2, x + 9, y + 3, [108, 98, 82, 255]);
            r.hline_px(x + 2, x + 7, y + 6, [108, 98, 82, 255]);
        }
        // One print of a bare foot, longer than the desk.
        let print = [46, 36, 30, 255];
        for (x, y, rx, ry) in [(250.0f32, 640.0f32, 56.0f32, 38.0f32), (330.0, 632.0, 52.0, 32.0), (400.0, 634.0, 44.0, 44.0)] {
            r.ellipse_px(x, y, rx, ry, print);
        }
        for k in 0..5 {
            let y = 594.0 + k as f32 * 19.0;
            let big = if k == 0 { 19.0 } else { 13.0 - k as f32 };
            r.ellipse_px(464.0 - k as f32 * 6.0, y, big, big * 0.8, print);
        }
    }
    breach(&mut r, 34, 6);
    fallen_stove(&mut r, 42, 32);
    floor_hole(&mut r, 24, 17, 7, 5, &[(40, 38)]);
    claws(&mut r, 1160, 130, 84);
    claws(&mut r, 640, 160, 70);
    claws(&mut r, 560, 640, 60);
    bones(&mut r, 1080, 540);
    bones(&mut r, 960, 250);
    fallen_boards(&mut r, 700, 640, 21);
    fallen_boards(&mut r, 180, 480, 6);
    gloom(&mut r);
    r
}

pub(super) const TOWER_SPOTS: [(f32, f32, &str); 5] = [
    (0.22, 0.30, "Turning a valve that does nothing"),
    (0.50, 0.40, "Listening to the tank creak overhead"),
    (0.80, 0.30, "Reading the water marks on the wall"),
    (0.20, 0.80, "Looking for the way the giants got in"),
    (0.52, 0.84, "Not looking into the water"),
];

pub(super) fn build_tower(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, FloorStyle::StoneTile {
        base: [124, 122, 114, 255],
        hi: [148, 146, 136, 255],
        lo: [92, 90, 84, 255],
        grout: [66, 62, 58, 255],
    });
    r.draw_v_partition(26, 2, 20, &pal);
    r.carve_v_doorway(26, 11, 5, plank(), &pal);
    redwood_cistern_tank(&mut r, 34, 4);
    locker_bank(&mut r, 3, 3, 8, [104, 108, 104, 255]);
    crate_barrel_stack(&mut r, 74, 4);
    crate_barrel_stack(&mut r, 71, 5);
    crate_barrel_stack(&mut r, 3, 43);
    left_to_rot(&mut r, 0.0);
    breach(&mut r, 58, 9);
    // The pipes and the great wheel.
    r.mark_tiles(14, 6, 7, 7, CellState::Occupied);
    if r.render_pixels {
        limb(&mut r, &[(270.0, 150.0), (270.0, 330.0), (420.0, 352.0), (520.0, 352.0)], 9.0, 9.0, RUST);
        r.ellipse_px(276.0, 152.0, 58.0, 54.0, OUT);
        r.ellipse_px(276.0, 152.0, 54.0, 50.0, RUST);
        r.ellipse_px(276.0, 152.0, 42.0, 38.0, [44, 38, 36, 255]);
        for k in 0..6 {
            let a = k as f32 / 6.0 * std::f32::consts::TAU + 0.3;
            stroke(&mut r, &[(276.0, 152.0), (276.0 + a.cos() * 46.0, 152.0 + a.sin() * 42.0)], 4.6, 4.0, OUT);
            stroke(&mut r, &[(276.0, 152.0), (276.0 + a.cos() * 46.0, 152.0 + a.sin() * 42.0)], 3.0, 2.6, RUST);
        }
        r.ellipse_px(276.0, 152.0, 9.0, 9.0, IRON);
    }
    // Where the floor went, the last of the water stands, green and deep.
    r.mark_tiles(50, 29, 24, 13, CellState::Occupied);
    pool(&mut r, 990.0, 568.0, 214.0, 124.0, [40, 34, 30, 255]);
    pool(&mut r, 990.0, 572.0, 200.0, 112.0, [62, 84, 58, 255]);
    pool(&mut r, 990.0, 578.0, 150.0, 78.0, [30, 46, 38, 255]);
    pool(&mut r, 985.0, 582.0, 92.0, 46.0, [14, 22, 20, 255]);
    eyes_in_the_dark(&mut r, 960, 566);
    eyes_in_the_dark(&mut r, 1034, 596);
    if r.render_pixels {
        for (x, y, w) in [(860, 530, 60), (1080, 610, 70), (900, 640, 50), (1050, 510, 44)] {
            r.rect_px(x, y, w, 2, [104, 132, 98, 255]);
        }
    }
    sleeper(&mut r, 250, 540, true, false);
    claws(&mut r, 760, 420, 80);
    claws(&mut r, 480, 600, 60);
    bones(&mut r, 560, 640);
    bones(&mut r, 420, 420);
    fallen_boards(&mut r, 820, 270, 8);
    gloom(&mut r);
    r
}

pub(super) const BUNKHOUSE_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.27, "Finding a name scratched on a bedpost"),
    (0.50, 0.30, "Feeling the cold stove"),
    (0.80, 0.27, "Straightening a blanket, out of habit"),
    (0.36, 0.86, "Stepping over an arm"),
    (0.66, 0.86, "Counting the sleepers twice"),
];

pub(super) fn build_bunkhouse(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, plank());
    let (wool, dark) = ([126, 78, 62, 255], [88, 52, 44, 255]);
    for (k, x) in [3, 9, 15, 21, 27, 48, 54, 60, 66, 72].into_iter().enumerate() {
        if k != 3 && k != 7 {
            bed_single(&mut r, x, 4, if k % 2 == 0 { wool } else { [90, 98, 104, 255] }, dark);
        }
    }
    for x in [6, 24, 57, 69] {
        nightstand(&mut r, x, 4);
    }
    banquet_table(&mut r, 34, 14, 12, 3, [116, 86, 60, 255], [112, 96, 76, 255], false);
    crate_barrel_stack(&mut r, 3, 44);
    crate_barrel_stack(&mut r, 75, 44);
    left_to_rot(&mut r, 0.0);
    breach(&mut r, 33, 7);
    fallen_stove(&mut r, 37, 20);
    fallen_boards(&mut r, 320, 90, 2);
    fallen_boards(&mut r, 930, 90, 14);
    // Three of them, where the other bunks were.
    nest(&mut r, 250.0, 330.0, 190.0, 92.0);
    sleeper(&mut r, 250, 326, false, false);
    nest(&mut r, 1010.0, 330.0, 190.0, 92.0);
    sleeper(&mut r, 1010, 326, true, false);
    sleeper(&mut r, 340, 596, false, true);
    floor_hole(&mut r, 58, 34, 10, 6, &[(50, 40), (96, 62)]);
    claws(&mut r, 700, 470, 80);
    claws(&mut r, 1190, 440, 70);
    bones(&mut r, 760, 620);
    bones(&mut r, 110, 460);
    fallen_boards(&mut r, 1090, 600, 11);
    gloom(&mut r);
    r
}

pub(super) const BURNED_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.32, "Going through a trunk nobody came back for"),
    (0.46, 0.34, "Wiping the soot off a photograph"),
    (0.80, 0.34, "Testing the floor with one foot"),
    (0.36, 0.84, "Listening to it snore"),
    (0.74, 0.84, "Working out where the fire began"),
];

pub(super) fn build_burned_bunkhouse(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, plank());
    r.draw_v_partition(46, 2, 14, &pal);
    let (wool, dark) = ([92, 104, 82, 255], [62, 72, 56, 255]);
    for x in [3, 10, 17, 24, 31, 50, 64, 72] {
        bed_single(&mut r, x, 4, wool, dark);
    }
    wardrobe(&mut r, 38, 3);
    nightstand(&mut r, 27, 4);
    banquet_table(&mut r, 24, 16, 12, 3, [116, 86, 60, 255], [112, 96, 76, 255], false);
    crate_barrel_stack(&mut r, 3, 42);
    left_to_rot(&mut r, 0.55);
    breach(&mut r, 52, 10);
    breach(&mut r, 68, 6);
    // Roof beams, burned through, down across the floor.
    if r.render_pixels {
        for (a, b) in [((700.0, 110.0), (1010.0, 420.0)), ((1200.0, 90.0), (900.0, 360.0)), ((820.0, 560.0), (1200.0, 460.0))] {
            stroke(&mut r, &[(a.0 + 5.0, a.1 + 9.0), (b.0 + 5.0, b.1 + 9.0)], 12.0, 12.0, [12, 10, 11, 255]);
            // (Leaning, still, with room to go under.)
            r.hanging(|r| {
                limb(r, &[a, b], 11.0, 9.0, [44, 38, 38, 255]);
                for k in 0..16 {
                    let t = k as f32 / 16.0;
                    let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    stroke(r, &[(p.0 - 6.0, p.1 - 6.0), (p.0 + 5.0, p.1 + 7.0)], 1.0, 1.0, VOID);
                }
            });
        }
    }
    pool(&mut r, 1000.0, 500.0, 170.0, 60.0, [54, 50, 52, 255]);
    floor_hole(&mut r, 60, 31, 9, 6, &[(46, 34), (92, 60)]);
    floor_hole(&mut r, 70, 18, 6, 5, &[]);
    nest(&mut r, 300.0, 540.0, 200.0, 104.0);
    sleeper(&mut r, 300, 536, true, false);
    claws(&mut r, 610, 420, 80);
    bones(&mut r, 600, 610);
    bones(&mut r, 1080, 660);
    bones(&mut r, 130, 330);
    fallen_boards(&mut r, 480, 360, 5);
    gloom(&mut r);
    r
}

pub(super) const COOKHOUSE_SPOTS: [(f32, f32, &str); 5] = [
    (0.22, 0.26, "Lifting a lid, and putting it back"),
    (0.68, 0.24, "Looking for anything still in a tin"),
    (0.50, 0.55, "Taking a seat at the long table"),
    (0.20, 0.86, "Looking out through the burst wall"),
    (0.72, 0.88, "Deciding not to ask what was for supper"),
];

pub(super) fn build_cookhouse(render_pixels: bool) -> HiResRoom {
    let (mut r, pal) = start(render_pixels, plank());
    r.draw_h_partition(1, 79, 16, &pal);
    r.carve_h_doorway(12, 16, 6, plank(), &pal);
    r.carve_h_doorway(37, 16, 6, plank(), &pal);
    r.carve_h_doorway(60, 16, 6, plank(), &pal);
    for x in [3, 9, 15] {
        kitchen_stove(&mut r, x, 3);
    }
    kitchen_sink(&mut r, 22, 3);
    kitchen_sink(&mut r, 27, 3);
    prep_island(&mut r, 24, 10, 10);
    grocery_aisle_rack(&mut r, 46, 3, 12, 8);
    grocery_aisle_rack(&mut r, 62, 3, 14, 9);
    crate_barrel_stack(&mut r, 75, 11);
    crate_barrel_stack(&mut r, 50, 10);
    let (oak, cloth) = ([122, 90, 60, 255], [120, 104, 82, 255]);
    banquet_table(&mut r, 5, 21, 26, 4, oak, cloth, false);
    banquet_table(&mut r, 48, 21, 26, 4, oak, cloth, false);
    banquet_table(&mut r, 5, 41, 16, 4, oak, cloth, false);
    left_to_rot(&mut r, 0.0);
    swept_bare(&mut r, 46, 3, 12);
    swept_bare(&mut r, 62, 3, 14);
    breach(&mut r, 34, 9);
    // What was left on the tables, and it was not left by loggers.
    for (x, y) in [(120, 350), (280, 352), (800, 350), (960, 352), (1090, 350), (120, 672)] {
        bones(&mut r, x, y);
    }
    if r.render_pixels {
        pool(&mut r, 1060.0, 640.0, 130.0, 40.0, [64, 46, 36, 255]);
        for k in 0..40usize {
            let h = tile_hash(k + 90, k * 13);
            let (x, y) = (90 + (h % 1080) as isize, 430 + (h / 1080 % 280) as isize);
            r.ellipse_px(x as f32, y as f32, 7.0, 5.5, OUT);
            r.ellipse_px(x as f32, y as f32 - 0.5, 5.5, 4.0, [132, 134, 130, 255]);
            r.ellipse_px(x as f32, y as f32, 3.4, 2.4, [94, 96, 94, 255]);
        }
    }
    nest(&mut r, 800.0, 590.0, 206.0, 104.0);
    sleeper(&mut r, 800, 586, false, false);
    sleeper(&mut r, 250, 540, true, true);
    bones(&mut r, 1060, 620);
    bones(&mut r, 480, 660);
    claws(&mut r, 1130, 440, 80);
    claws(&mut r, 560, 420, 70);
    fallen_boards(&mut r, 640, 180, 15);
    gloom(&mut r);
    r
}

pub(super) const ENGINE_SHED_SPOTS: [(f32, f32, &str); 5] = [
    (0.10, 0.28, "Sorting through the tool crib"),
    (0.50, 0.34, "Knocking on the boiler"),
    (0.88, 0.30, "Climbing up to the cab"),
    (0.50, 0.80, "Walking the rail for balance"),
    (0.88, 0.84, "Reading the builder's plate"),
];

pub(super) fn build_engine_shed(render_pixels: bool) -> HiResRoom {
    let (mut r, _) = start(render_pixels, dirt());
    locker_bank(&mut r, 3, 3, 9, [104, 108, 104, 255]);
    office_desk(&mut r, 34, 4, false);
    office_desk(&mut r, 42, 4, false);
    crate_barrel_stack(&mut r, 75, 4);
    crate_barrel_stack(&mut r, 75, 8);
    crate_barrel_stack(&mut r, 48, 40);
    left_to_rot(&mut r, 0.0);
    breach(&mut r, 24, 8);
    rails_v(&mut r, 17, 2, 48);
    rails_v(&mut r, 60, 2, 48);
    // The pit between the rails of the near road.
    floor_hole(&mut r, 18, 9, 5, 14, &[(28, 90), (22, 170)]);
    // The engine on the far one, seen from above, nose to the door.
    r.mark_tiles(59, 6, 8, 29, CellState::Occupied);
    if r.render_pixels {
        let x = 1014.0f32;
        r.tint_rect_px(960, 110, 130, 470, [8, 6, 6, 120]);
        for y in [330isize, 390, 450, 210, 160] {
            for side in [948isize, 1062] {
                r.rect_px(side, y, 18, 44, OUT);
                r.rect_px(side + 2, y + 2, 14, 40, shade(IRON, -12));
                r.vline_px(side + 4, y + 4, y + 38, RUST);
            }
        }
        // Bunker, cab with its roof torn back, boiler.
        r.rect_px(956, 96, 116, 66, OUT);
        r.rect_px(960, 100, 108, 58, IRON);
        r.rect_px(970, 108, 88, 44, [40, 34, 32, 255]);
        for k in 0..6isize {
            r.ellipse_px(984.0 + (k % 3) as f32 * 28.0, 118.0 + (k / 3) as f32 * 22.0, 12.0, 9.0, shade(LOG, (k * 5) as i16 - 14));
        }
        r.rect_px(950, 160, 128, 104, OUT);
        r.rect_px(955, 165, 118, 94, shade(RUST, -16));
        r.rect_px(972, 184, 78, 62, VOID);
        eyes_in_the_dark(&mut r, 1000, 216);
        stroke(&mut r, &[(958.0, 180.0), (976.0, 206.0), (968.0, 244.0)], 4.0, 2.0, shade(IRON, 40));
        limb(&mut r, &[(x, 290.0), (x, 510.0)], 42.0, 40.0, [96, 78, 66, 255]);
        for y in [296isize, 350, 404, 458, 506] {
            r.rect_px(972, y, 84, 7, OUT);
            r.rect_px(973, y + 1, 82, 4, shade(IRON, 22));
        }
        for (y, rad, c) in [(326.0f32, 20.0f32, RUST), (378.0, 13.0, BRONZE), (432.0, 20.0, RUST), (486.0, 17.0, [54, 50, 52, 255])] {
            r.ellipse_px(x + 2.0, y + 4.0, rad + 2.0, rad + 2.0, [26, 20, 20, 255]);
            r.ellipse_px(x, y, rad + 2.0, rad + 2.0, OUT);
            r.ellipse_px(x, y, rad, rad, shade(c, -18));
            r.ellipse_px(x - 3.0, y - 4.0, rad * 0.6, rad * 0.6, shade(c, 12));
        }
        r.ellipse_px(x, 486.0, 10.0, 10.0, VOID);
        for k in 0..9isize {
            let y = 552 + k * 4;
            r.rect_px(976 + k * 4, y, 76 - k * 8, 4, if k % 2 == 0 { shade(IRON, -10) } else { OUT });
        }
        claws(&mut r, 1000, 392, 60);
        // A chain hoist hanging over it all.
        for k in 0..22isize {
            r.rect_px(1120 + (k % 2) * 2, 34 + k * 9, 5, 8, OUT);
            r.rect_px(1121 + (k % 2) * 2, 35 + k * 9, 3, 6, shade(IRON, 26));
        }
        stroke(&mut r, &[(1124.0, 232.0), (1132.0, 246.0), (1120.0, 258.0), (1112.0, 248.0)], 4.0, 3.0, OUT);
        stroke(&mut r, &[(1124.0, 232.0), (1132.0, 246.0), (1120.0, 258.0), (1112.0, 248.0)], 2.4, 1.6, RUST);
    }
    nest(&mut r, 640.0, 330.0, 200.0, 100.0);
    sleeper(&mut r, 640, 326, true, false);
    sleeper(&mut r, 300, 560, false, true);
    claws(&mut r, 760, 480, 80);
    claws(&mut r, 170, 330, 70);
    bones(&mut r, 560, 640);
    bones(&mut r, 110, 660);
    bones(&mut r, 1130, 620);
    fallen_boards(&mut r, 700, 600, 19);
    gloom(&mut r);
    r
}
