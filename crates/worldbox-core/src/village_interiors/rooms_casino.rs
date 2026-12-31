//! Insides of Lucky Bend, the casino town in River Bend (village/casino_town.rs): eight big rooms
//! full of things to play, eat and look at, and the people who work in them.

use super::canvas::{blend, shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use crate::village::resident_art::{BROKER, CHEF, DANCER, DANCER_TWO, DEALER, DEALER_TWO, SECURITY, SINGER, WAITRESS};
use crate::world::CellState;

type Rgba = [u8; 4];

const OUT: Rgba = [24, 16, 26, 255];
const GOLD: Rgba = [240, 194, 78, 255];
const GOLD_DK: Rgba = [168, 118, 38, 255];
const BULB: Rgba = [255, 246, 200, 255];
const RED: Rgba = [204, 44, 58, 255];
const RED_DK: Rgba = [142, 28, 44, 255];
const FELT: Rgba = [38, 122, 78, 255];
const FELT_DK: Rgba = [26, 92, 60, 255];
const WHITE: Rgba = [250, 246, 238, 255];
const INK: Rgba = [40, 34, 46, 255];
const PINK: Rgba = [255, 120, 176, 255];
const CYAN: Rgba = [92, 224, 255, 255];
const WOOD: Rgba = [120, 72, 42, 255];
const WOOD_DK: Rgba = [80, 46, 28, 255];
const STEEL: Rgba = [182, 188, 198, 255];

/// Somebody who works here: which of the staff, and the tile they stand at.
pub(super) type Person = (usize, isize, isize);

fn room(wall: Rgba, dado: Rgba, trim: Rgba, mat: Rgba) -> RoomPalette {
    RoomPalette {
        outline: OUT,
        wall_top: shade(dado, 22),
        plaster: wall,
        plaster_hi: shade(wall, 18),
        wainscot_top: trim,
        wainscot_mid: dado,
        wainscot_dk: shade(dado, -26),
        trim,
        mat_main: mat,
        mat_trim: trim,
    }
}

fn carpet(main: Rgba, pattern: Rgba, accent: Rgba) -> FloorStyle {
    FloorStyle::Carpet { main, pattern, accent }
}

fn boards(a: Rgba) -> FloorStyle {
    FloorStyle::Hardwood { a, b: shade(a, -12), grain: shade(a, -40) }
}

fn tiles(a: Rgba, b: Rgba) -> FloorStyle {
    FloorStyle::CheckeredTile { a, b, grout: shade(b, -20) }
}

/// The usual plan: a wall across the middle, and one or two up it on either side.
fn plan(render: bool, pal: &RoomPalette, floor: FloorStyle, north: &[isize], south: &[isize], arches: &[isize]) -> HiResRoom {
    let mut r = HiResRoom::new(render);
    r.build_shell(pal, floor);
    r.draw_h_partition(1, 79, 24, pal);
    for &x in north {
        r.draw_v_partition(x, 2, 24, pal);
        r.carve_v_doorway(x, 12, 5, floor, pal);
    }
    for &x in south {
        r.draw_v_partition(x, 26, 49, pal);
        r.carve_v_doorway(x, 36, 5, floor, pal);
    }
    for &x in arches {
        r.carve_h_doorway(x, 24, 6, floor, pal);
    }
    r
}

// ---------------------------------------------------------------------------
// Lights and signs
// ---------------------------------------------------------------------------

/// A pool of coloured light on the floor.
pub(super) fn glow(r: &mut HiResRoom, cx: isize, cy: isize, rx: isize, ry: isize, col: Rgba, strength: f32) {
    if !r.render_pixels {
        return;
    }
    let (w, h) = (super::INTERIOR_W as isize, super::INTERIOR_H as isize);
    for y in (cy - ry).max(0)..(cy + ry).min(h) {
        for x in (cx - rx).max(0)..(cx + rx).min(w) {
            let d = ((x - cx) as f32 / rx as f32).powi(2) + ((y - cy) as f32 / ry as f32).powi(2);
            if d < 1.0 {
                let i = (y * w + x) as usize;
                r.px[i] = blend(r.px[i], col, (1.0 - d) * strength);
            }
        }
    }
}

/// Words in the sign font, `scale` pixels to the dot, centred on `cx`.
fn words(r: &mut HiResRoom, cx: isize, y: isize, s: &str, col: Rgba, scale: isize) -> isize {
    let (dots, w) = crate::village::sign_dots(s);
    let x0 = cx - w * scale / 2;
    for (dx, dy) in dots {
        r.rect_px(x0 + dx * scale, y + dy * scale, scale, scale, col);
    }
    w * scale
}

/// A lit sign on the wall, tubes glowing on black, with bulbs round it. Its top edge is `y`.
pub(super) fn neon(r: &mut HiResRoom, cx: isize, y: isize, s: &str, col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let w = crate::village::sign_dots(s).1 * 3 + 20;
    let x = cx - w / 2;
    glow(r, cx, y + 30, w * 3 / 4, 50, col, 0.3);
    r.rect_px(x, y, w, 27, OUT);
    r.rect_px(x + 2, y + 2, w - 4, 23, [30, 20, 38, 255]);
    words(r, cx + 1, y + 7, s, blend(col, OUT, 0.6), 3);
    words(r, cx, y + 6, s, col, 3);
    for (i, bx) in (x + 3..x + w - 3).step_by(6).enumerate() {
        let c = if i % 3 == 0 { GOLD_DK } else { BULB };
        r.rect_px(bx, y + 1, 2, 2, c);
        r.rect_px(bx, y + 24, 2, 2, c);
    }
}

/// A chandelier's light on the floor, and the thing itself hanging over it.
pub(super) fn chandelier(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.hanging(|r| {
        let (cx, cy) = (tx * 16 + 8, ty * 16);
        glow(r, cx, cy + 34, 88, 52, [255, 222, 140, 255], 0.28);
        if !r.render_pixels {
            return;
        }
        r.vline_px(cx, cy - 28, cy - 12, GOLD_DK);
        for (half, y) in [(22isize, 0isize), (13, -8)] {
            r.rect_px(cx - half - 1, cy + y - 1, half * 2 + 3, 5, OUT);
            r.rect_px(cx - half, cy + y, half * 2 + 1, 3, GOLD);
            for x in (cx - half..=cx + half).step_by(if half > 20 { 11 } else { 13 }) {
                r.rect_px(x - 1, cy + y - 5, 3, 5, BULB);
                r.rect_px(x - 1, cy + y + 4, 2, 4, [196, 232, 250, 255]);
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Things to play
// ---------------------------------------------------------------------------

/// A row of slot machines, two tiles each, back to the wall behind.
fn slots(r: &mut HiResRoom, tx: isize, ty: isize, n: isize, seed: usize) {
    r.mark_tiles(tx, ty, n * 2, 2, CellState::Occupied);
    r.slots.extend((0..n).map(|i| (tx + i * 2, ty)));
    if !r.render_pixels {
        return;
    }
    let paints: [(Rgba, Rgba); 5] = [
        (RED, GOLD),
        ([104, 58, 158, 255], CYAN),
        ([36, 96, 176, 255], GOLD),
        ([28, 132, 112, 255], PINK),
        ([208, 104, 38, 255], BULB),
    ];
    r.tint_rect_px(tx * 16, ty * 16 + 30, n * 32, 7, [12, 8, 14, 90]);
    for i in 0..n {
        let (body, trim) = paints[(i as usize + seed) % 5];
        let (x, y) = ((tx + i * 2) * 16 + 2, ty * 16 - 14);
        let h = tile_hash(i as usize + seed * 7, seed + 3);
        r.round_rect_px(x, y, 28, 46, 4, OUT);
        r.round_rect_px(x + 2, y + 2, 24, 42, 3, body);
        r.rect_px(x + 3, y + 4, 2, 38, shade(body, 34));
        r.rect_px(x + 23, y + 4, 2, 38, shade(body, -30));
        // The lit top, with bulbs.
        r.rect_px(x + 5, y + 4, 18, 8, OUT);
        r.rect_px(x + 6, y + 5, 16, 6, trim);
        for b in 0..4 {
            r.rect_px(x + 7 + b * 4, y + 7, 2, 2, if (h >> b) & 1 == 0 { WHITE } else { shade(trim, -50) });
        }
        // Three reels.
        r.rect_px(x + 4, y + 14, 20, 11, OUT);
        for k in 0..3isize {
            let rx = x + 5 + k * 6;
            r.rect_px(rx, y + 15, 6, 9, WHITE);
            r.vline_px(rx + 5, y + 15, y + 23, [170, 164, 160, 255]);
            let c = [RED, GOLD, [70, 170, 80, 255], [92, 80, 200, 255]][(h >> (k * 2 + 4)) & 3];
            r.rect_px(rx + 1, y + 17, 3, 4, c);
            r.set_px(rx + 2, y + 16, shade(c, -40));
            r.set_px(rx + 2, y + 21, c);
        }
        r.hline_px(x + 5, x + 22, y + 19, blend(RED, WHITE, 0.4));
        // Buttons, tray and arm.
        r.rect_px(x + 4, y + 27, 20, 4, shade(body, -44));
        for b in 0..4 {
            r.rect_px(x + 6 + b * 5, y + 28, 2, 2, [CYAN, GOLD, PINK, WHITE][b as usize]);
        }
        r.rect_px(x + 7, y + 35, 14, 6, OUT);
        r.rect_px(x + 8, y + 38, 12, 2, STEEL);
        if h % 3 == 0 {
            r.rect_px(x + 10, y + 36, 7, 3, GOLD);
        }
        r.rect_px(x + 27, y + 14, 2, 12, STEEL);
        r.rect_px(x + 26, y + 11, 4, 4, RED);
        glow(r, x + 14, y + 52, 20, 12, trim, 0.22);
    }
}

fn card(r: &mut HiResRoom, x: isize, y: isize, red: bool) {
    r.rect_px(x, y, 6, 8, OUT);
    r.rect_px(x + 1, y + 1, 4, 6, WHITE);
    r.rect_px(x + 2, y + 3, 2, 2, if red { RED } else { INK });
}

fn chips(r: &mut HiResRoom, x: isize, y: isize, high: isize, col: Rgba) {
    r.rect_px(x - 1, y - high * 2 - 1, 7, high * 2 + 4, OUT);
    for i in 0..high {
        r.rect_px(x, y - i * 2, 5, 2, if i % 2 == 0 { col } else { shade(col, 30) });
        r.set_px(x + 2, y - i * 2, WHITE);
    }
    r.rect_px(x, y - high * 2, 5, 2, shade(col, 48));
}

/// A blackjack table, five tiles by three: the flat side is the dealer's.
fn blackjack(r: &mut HiResRoom, tx: isize, ty: isize, felt: Rgba) {
    r.mark_tiles(tx, ty, 5, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    let cx = (x + 40) as f32;
    r.tint_rect_px(x + 4, y + 40, 76, 10, [12, 8, 14, 80]);
    r.rect_px(x + 32, y + 30, 16, 18, OUT);
    r.rect_px(x + 34, y + 30, 12, 16, WOOD_DK);
    // Half an ellipse of rail, then felt.
    for (grow, drop, col) in [(40.0f32, 4isize, OUT), (38.0, 3, WOOD_DK), (38.0, 0, WOOD), (33.0, 0, shade(felt, -26)), (32.0, 0, felt)] {
        for dy in 0..38isize {
            let t = 1.0 - (dy as f32 / (grow - 3.0)).powi(2);
            if t > 0.0 {
                let half = (grow * t.sqrt()) as isize;
                r.rect_px(cx as isize - half, y + 4 + dy + drop, half * 2, 1, col);
            }
        }
    }
    r.rect_px(x, y + 2, 80, 4, OUT);
    r.rect_px(x + 1, y + 3, 78, 2, shade(WOOD, 20));
    // The shoe, the rack, the hands.
    r.rect_px(x + 62, y + 8, 8, 9, OUT);
    r.rect_px(x + 63, y + 9, 6, 6, RED_DK);
    r.rect_px(x + 28, y + 7, 24, 5, OUT);
    for (i, c) in [RED, [46, 104, 190, 255], GOLD, [44, 160, 100, 255]].into_iter().enumerate() {
        r.rect_px(x + 29 + i as isize * 6, y + 8, 4, 3, c);
    }
    card(r, x + 34, y + 14, true);
    card(r, x + 41, y + 14, false);
    for (dx, dy, red) in [(14isize, 18isize, false), (35, 27, true), (57, 18, false)] {
        card(r, x + dx, y + dy, red);
        card(r, x + dx + 5, y + dy + 1, !red);
    }
    chips(r, x + 27, y + 30, 2, RED);
    chips(r, x + 50, y + 29, 3, GOLD);
}

/// Roulette, eight tiles by three: the wheel, then the numbers.
fn roulette(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 8, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 4, y + 42, 126, 9, [12, 8, 14, 80]);
    r.round_rect_px(x, y + 2, 128, 46, 8, OUT);
    r.round_rect_px(x + 2, y + 38, 124, 8, 5, WOOD_DK);
    r.round_rect_px(x + 2, y + 4, 124, 37, 8, WOOD);
    r.round_rect_px(x + 6, y + 7, 116, 31, 6, FELT_DK);
    r.round_rect_px(x + 7, y + 8, 114, 29, 6, FELT);
    let (cx, cy) = (x + 26, y + 20);
    r.ellipse_px(cx as f32, cy as f32, 22.0, 18.0, OUT);
    r.ellipse_px(cx as f32, cy as f32, 20.5, 16.5, WOOD);
    r.ellipse_px(cx as f32, cy as f32, 18.0, 14.0, GOLD);
    for dy in -13..=13isize {
        for dx in -17..=17isize {
            let (fx, fy) = (dx as f32 / 17.0, dy as f32 / 13.0);
            let d = fx * fx + fy * fy;
            if d < 1.0 && d > 0.36 {
                let a = ((fy.atan2(fx) + std::f32::consts::PI) / std::f32::consts::TAU * 18.0) as isize;
                r.set_px(cx + dx, cy + dy, if a == 4 { [40, 160, 84, 255] } else if a % 2 == 0 { RED } else { INK });
            }
        }
    }
    r.ellipse_px(cx as f32, cy as f32, 10.0, 7.6, WOOD);
    r.ellipse_px(cx as f32, cy as f32, 4.0, 3.4, GOLD);
    r.rect_px(cx + 11, cy - 6, 3, 3, WHITE);
    // Twelve by three.
    for i in 0..12isize {
        for j in 0..3isize {
            let (gx, gy) = (x + 54 + i * 5, y + 11 + j * 6);
            r.rect_px(gx, gy, 5, 6, blend(FELT, WHITE, 0.6));
            r.rect_px(gx, gy, 4, 5, if (i + j) % 2 == 0 { RED } else { INK });
        }
    }
    for i in 0..3isize {
        r.stroke_rect_px(x + 54 + i * 20, y + 30, 19, 5, blend(FELT, WHITE, 0.6));
    }
    chips(r, x + 67, y + 19, 2, GOLD);
    chips(r, x + 93, y + 26, 3, [46, 104, 190, 255]);
    chips(r, x + 80, y + 33, 1, WHITE);
}

/// A craps table, nine tiles by four, with its high padded rail.
fn craps(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 9, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 4, y + 56, 142, 10, [12, 8, 14, 80]);
    r.round_rect_px(x, y, 144, 62, 14, OUT);
    r.round_rect_px(x + 2, y + 40, 140, 20, 12, WOOD_DK);
    r.round_rect_px(x + 2, y + 2, 140, 50, 13, WOOD);
    r.round_rect_px(x + 5, y + 4, 134, 44, 11, shade(WOOD, 24));
    r.round_rect_px(x + 9, y + 8, 126, 37, 8, OUT);
    r.round_rect_px(x + 10, y + 11, 124, 33, 7, FELT);
    let line = blend(FELT, WHITE, 0.7);
    r.stroke_rect_px(x + 16, y + 15, 112, 25, line);
    r.hline_px(x + 16, x + 127, y + 31, line);
    r.vline_px(x + 58, y + 15, y + 31, line);
    r.vline_px(x + 86, y + 15, y + 31, line);
    words(r, x + 72, y + 33, "PASS LINE", WHITE, 1);
    words(r, x + 37, y + 20, "COME", RED, 2);
    words(r, x + 107, y + 20, "FIELD", GOLD, 2);
    for (dx, dy) in [(68isize, 18isize), (77, 23)] {
        r.rect_px(x + dx, y + dy, 7, 7, OUT);
        r.rect_px(x + dx + 1, y + dy + 1, 5, 5, RED);
        r.set_px(x + dx + 2, y + dy + 2, WHITE);
        r.set_px(x + dx + 3, y + dy + 3, WHITE);
        r.set_px(x + dx + 4, y + dy + 4, WHITE);
    }
    chips(r, x + 24, y + 36, 3, RED);
    chips(r, x + 114, y + 36, 2, GOLD);
}

/// A poker table, eight tiles by five with its chairs.
pub(super) fn poker(r: &mut HiResRoom, tx: isize, ty: isize, felt: Rgba) {
    r.mark_tiles(tx, ty, 8, 5, CellState::Occupied);
    let (x, y) = (tx * 16, ty * 16);
    const CHAIRS: [(isize, isize); 5] = [(34, 9), (64, 7), (94, 9), (9, 38), (119, 38)];
    for (cx, cy) in CHAIRS {
        r.seat("poker chair", x + cx, y + cy);
    }
    if !r.render_pixels {
        return;
    }
    let chair = |r: &mut HiResRoom, cx: isize, cy: isize| {
        r.round_rect_px(cx - 8, cy - 7, 16, 15, 4, OUT);
        r.round_rect_px(cx - 6, cy - 5, 12, 11, 3, RED_DK);
        r.rect_px(cx - 4, cy - 4, 8, 3, RED);
    };
    for (cx, cy) in CHAIRS {
        chair(r, x + cx, y + cy);
    }
    let (cx, cy) = ((x + 64) as f32, (y + 38) as f32);
    r.ellipse_px(cx, cy + 9.0, 54.0, 30.0, [14, 10, 16, 255]);
    r.ellipse_px(cx, cy + 4.0, 54.0, 29.0, WOOD_DK);
    r.ellipse_px(cx, cy, 54.0, 28.0, OUT);
    r.ellipse_px(cx, cy, 52.0, 26.0, WOOD);
    r.ellipse_px(cx, cy, 46.0, 21.0, shade(felt, -28));
    r.ellipse_px(cx, cy + 1.0, 45.0, 20.0, felt);
    for i in 0..5isize {
        card(r, x + 47 + i * 7, y + 34, i % 2 == 0);
    }
    for (dx, dy) in [(30isize, 24isize), (88, 24), (24, 42), (96, 42), (58, 21)] {
        r.rect_px(x + dx, y + dy, 9, 7, OUT);
        r.rect_px(x + dx + 1, y + dy + 1, 3, 5, [70, 92, 190, 255]);
        r.rect_px(x + dx + 5, y + dy + 1, 3, 5, [70, 92, 190, 255]);
    }
    chips(r, x + 60, y + 52, 4, GOLD);
    chips(r, x + 67, y + 53, 2, RED);
    chips(r, x + 40, y + 48, 3, [46, 104, 190, 255]);
    chips(r, x + 84, y + 50, 3, [44, 160, 100, 255]);
}

/// The big prize wheel on its stand, five tiles wide and two deep.
fn prize_wheel(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = (tx * 16 + 40, ty * 16 - 12);
    glow(r, cx, ty * 16 + 34, 64, 26, GOLD, 0.3);
    r.rect_px(cx - 26, ty * 16 + 20, 52, 12, OUT);
    r.rect_px(cx - 24, ty * 16 + 22, 48, 8, RED);
    r.rect_px(cx - 6, cy, 12, 48, OUT);
    r.rect_px(cx - 4, cy, 8, 46, GOLD_DK);
    r.ellipse_px(cx as f32, cy as f32, 37.0, 37.0, OUT);
    r.ellipse_px(cx as f32, cy as f32, 35.0, 35.0, GOLD);
    let wedge = [RED, WHITE, [46, 104, 190, 255], GOLD, [44, 160, 100, 255], PINK, [104, 58, 158, 255], CYAN];
    for dy in -30..=30isize {
        for dx in -30..=30isize {
            if dx * dx + dy * dy < 900 {
                let a = (dy as f32).atan2(dx as f32) + std::f32::consts::PI + 0.2;
                let k = a / std::f32::consts::TAU * 16.0;
                let c = if k.fract() < 0.05 { OUT } else { wedge[k as usize % 8] };
                r.set_px(cx + dx, cy + dy, c);
            }
        }
    }
    for i in 0..16 {
        let a = i as f32 / 16.0 * std::f32::consts::TAU;
        r.rect_px(cx + (a.cos() * 32.0) as isize - 1, cy + (a.sin() * 32.0) as isize - 1, 3, 3, BULB);
    }
    r.ellipse_px(cx as f32, cy as f32, 8.0, 8.0, OUT);
    r.ellipse_px(cx as f32, cy as f32, 6.0, 6.0, GOLD);
    r.rect_px(cx - 4, cy - 42, 9, 6, OUT);
    r.rect_px(cx - 2, cy - 41, 5, 8, RED);
}

/// The Golden Bear on his plinth, six tiles by four.
fn golden_bear(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    glow(r, x + 48, y + 44, 92, 56, GOLD, 0.4);
    r.ellipse_px((x + 48) as f32, (y + 48) as f32, 48.0, 17.0, OUT);
    r.ellipse_px((x + 48) as f32, (y + 46) as f32, 46.0, 15.0, [92, 36, 60, 255]);
    r.ellipse_px((x + 48) as f32, (y + 41) as f32, 40.0, 13.0, OUT);
    r.ellipse_px((x + 48) as f32, (y + 39) as f32, 38.0, 11.0, [240, 232, 220, 255]);
    let blob = |r: &mut HiResRoom, grow: f32, lift: f32, col: Rgba| {
        for (bx, by, rx, ry) in [
            (28.0f32, 32.0f32, 7.0f32, 10.0f32), (40.0, 34.0, 6.0, 9.0), (58.0, 34.0, 6.0, 9.0), (68.0, 32.0, 6.0, 10.0),
            (46.0, 16.0, 26.0, 15.0), (32.0, 12.0, 14.0, 13.0), (72.0, 4.0, 12.0, 11.0), (83.0, 8.0, 7.0, 5.0),
            (65.0, -6.0, 4.0, 4.0), (77.0, -6.0, 4.0, 4.0),
        ] {
            r.ellipse_px(x as f32 + bx - lift, y as f32 + by - lift, (rx + grow).max(1.0), (ry + grow).max(1.0), col);
        }
    };
    blob(r, 2.0, 0.0, OUT);
    blob(r, 0.0, 0.0, GOLD_DK);
    blob(r, -2.0, 1.0, GOLD);
    blob(r, -6.0, 3.0, [255, 228, 140, 255]);
    r.rect_px(x + 76, y + 1, 3, 3, OUT);
    r.rect_px(x + 87, y + 5, 4, 3, OUT);
}

// ---------------------------------------------------------------------------
// The rest of the furniture
// ---------------------------------------------------------------------------

/// Heavy curtains in a row along the wall, `tw` tiles of them and `h` pixels deep.
pub(super) fn drapes(r: &mut HiResRoom, tx: isize, y: isize, tw: isize, h: isize, col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16;
    r.rect_px(x0, y, tw * 16, h, OUT);
    for x in 0..tw * 16 {
        let fold = ((x % 16) - 8).abs();
        let c = shade(col, (fold * 5 - 22) as i16);
        r.vline_px(x0 + x, y + 2, y + h - 3 - (x / 8) % 2, c);
    }
    r.rect_px(x0, y, tw * 16, 4, GOLD);
    r.hline_px(x0, x0 + tw * 16 - 1, y + 4, GOLD_DK);
    for x in (x0..x0 + tw * 16).step_by(8) {
        r.rect_px(x + 2, y + h - 4, 3, 3, GOLD);
    }
}

/// A stage of polished boards with footlights; the front edge can't be crossed but for the steps.
pub(super) fn stage(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize, steps: &[isize]) {
    r.fill_floor(tx, ty, tw, th, FloorStyle::DeckPlanks { a: [186, 126, 74, 255], b: [172, 114, 66, 255], seam: [116, 72, 42, 255] });
    let (x, y, w) = (tx * 16, (ty + th) * 16, tw * 16);
    r.mark_tiles(tx, ty + th, tw, 1, CellState::Occupied);
    r.rect_px(x, y - 2, w, 18, OUT);
    r.rect_px(x + 2, y, w - 4, 12, RED_DK);
    for (i, lx) in (x + 8..x + w - 8).step_by(16).enumerate() {
        r.rect_px(lx - 2, y - 5, 7, 5, OUT);
        r.rect_px(lx - 1, y - 4, 5, 3, if i % 2 == 0 { BULB } else { GOLD });
        r.rect_px(lx - 1, y + 4, 4, 4, GOLD_DK);
    }
    for &s in steps {
        r.mark_tiles(s, ty + th, 3, 1, CellState::Ground);
        for k in 0..4isize {
            r.rect_px(s * 16, y - 2 + k * 5, 48, 5, shade([186, 126, 74, 255], 14 - k as i16 * 18));
            r.hline_px(s * 16, s * 16 + 47, y + 2 + k * 5, WOOD_DK);
        }
    }
}

/// A row of red plush seats.
pub(super) fn seats(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 1, CellState::Occupied);
    for i in 0..tw {
        let (x, y) = ((tx + i) * 16, ty * 16 - 4);
        r.seat("theater seat", x + 8, y + 8);
        r.round_rect_px(x, y, 16, 20, 4, OUT);
        r.round_rect_px(x + 2, y + 2, 12, 11, 3, RED);
        r.rect_px(x + 4, y + 3, 8, 2, shade(RED, 34));
        r.rect_px(x + 2, y + 13, 12, 5, RED_DK);
        r.rect_px(x, y + 9, 2, 8, GOLD_DK);
    }
}

/// A counter of hot trays under a glass shelf.
pub(super) fn buffet_line(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16, tw * 16);
    r.tint_rect_px(x + 3, y + 30, w, 7, [12, 8, 14, 80]);
    r.rect_px(x, y - 2, w, 34, OUT);
    r.rect_px(x + 2, y, w - 4, 20, STEEL);
    r.rect_px(x + 2, y + 20, w - 4, 10, [34, 140, 140, 255]);
    r.hline_px(x + 2, x + w - 3, y + 20, WHITE);
    let food: [(Rgba, Rgba); 8] = [
        ([232, 132, 44, 255], [255, 184, 84, 255]),
        ([188, 60, 48, 255], [232, 108, 84, 255]),
        ([96, 156, 66, 255], [150, 202, 96, 255]),
        ([244, 216, 120, 255], [255, 242, 184, 255]),
        ([136, 78, 44, 255], [180, 114, 68, 255]),
        ([240, 150, 160, 255], [255, 204, 206, 255]),
        ([238, 232, 214, 255], [255, 255, 250, 255]),
        ([212, 88, 40, 255], [250, 150, 60, 255]),
    ];
    for i in 0..(w - 8) / 24 {
        let (tray_x, (a, b)) = (x + 5 + i * 24, food[(i as usize * 3 + seed) % 8]);
        r.rect_px(tray_x, y + 3, 21, 15, OUT);
        r.rect_px(tray_x + 1, y + 4, 19, 13, a);
        for d in 0..14usize {
            let h = tile_hash(d + seed, i as usize * 5 + seed);
            r.rect_px(tray_x + 2 + (h % 15) as isize, y + 5 + ((h >> 5) % 9) as isize, 3, 2, if d % 3 == 0 { shade(a, -28) } else { b });
        }
        if i % 2 == 0 {
            r.vline_px(tray_x + 6, y - 9, y - 4, [244, 244, 250, 255]);
            r.vline_px(tray_x + 13, y - 11, y - 5, [244, 244, 250, 255]);
        }
    }
    r.tint_rect_px(x + 2, y - 2, w - 4, 7, [200, 240, 250, 120]);
    r.hline_px(x + 2, x + w - 3, y - 2, WHITE);
    for px in (x + 2..x + w - 3).step_by(48) {
        r.rect_px(px, y - 2, 2, 22, GOLD);
    }
}

/// A tiered cake, two tiles square.
pub(super) fn cake(r: &mut HiResRoom, tx: isize, ty: isize, icing: Rgba) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    let (cx, y) = (tx * 16 + 24, ty * 16);
    r.ellipse_px(cx as f32, (y + 24) as f32, 24.0, 9.0, OUT);
    r.ellipse_px(cx as f32, (y + 22) as f32, 22.0, 8.0, WHITE);
    for (half, top, h) in [(16isize, 10isize, 13isize), (11, -1, 12), (6, -11, 11)] {
        r.rect_px(cx - half - 1, y + top - 1, half * 2 + 2, h + 2, OUT);
        r.rect_px(cx - half, y + top, half * 2, h, WHITE);
        r.rect_px(cx - half, y + top, half * 2, 3, icing);
        for x in (cx - half + 1..cx + half - 1).step_by(5) {
            r.rect_px(x, y + top + 3, 2, 2, icing);
        }
    }
    r.rect_px(cx - 4, y - 19, 3, 7, INK);
    r.rect_px(cx + 1, y - 19, 3, 7, shade(WHITE, -8));
    r.rect_px(cx - 1, y - 22, 3, 3, RED);
}

/// An arch of flowers, seven tiles across, to stand under.
pub(super) fn flower_arch(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    r.mark_tiles(tx + 6, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, base) = ((tx * 16 + 56) as f32, (ty * 16 + 14) as f32);
    let n = 110;
    for pass in 0..3 {
        for i in 0..=n {
            let t = i as f32 / n as f32;
            // Up one side, over, and down the other.
            let (px, py) = if t < 0.25 {
                (cx - 48.0, base - t * 4.0 * 36.0)
            } else if t > 0.75 {
                (cx + 48.0, base - (1.0 - t) * 4.0 * 36.0)
            } else {
                let a = (t - 0.25) * 2.0 * std::f32::consts::PI;
                (cx - 48.0 * a.cos(), base - 36.0 - 40.0 * a.sin())
            };
            let h = tile_hash(i, pass * 31 + 5);
            let (jx, jy) = ((h % 9) as f32 - 4.0, ((h >> 5) % 9) as f32 - 4.0);
            match pass {
                0 => r.ellipse_px(px, py, 8.0, 8.0, OUT),
                1 => r.ellipse_px(px + jx * 0.5, py + jy * 0.5, 5.5, 5.5, shade([92, 150, 84, 255], (h % 30) as i16 - 14)),
                _ if i % 2 == 0 => {
                    let c = [PINK, WHITE, [255, 176, 204, 255], RED][(h >> 9) & 3];
                    r.ellipse_px(px + jx, py + jy, 3.2, 3.2, c);
                    r.set_px((px + jx) as isize, (py + jy) as isize, GOLD);
                }
                _ => {}
            }
        }
    }
}

/// A swimming pool with a stone lip, lane shadows and light on the water.
pub(super) fn pool(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    r.lying(|r| {
        r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
        if !r.render_pixels {
            return;
        }
        let (x, y, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
        r.round_rect_px(x, y, w, h, 18, OUT);
        r.round_rect_px(x + 2, y + 2, w - 4, h - 4, 17, [236, 228, 212, 255]);
        r.round_rect_px(x + 8, y + 8, w - 16, h - 16, 14, [22, 104, 150, 255]);
        r.round_rect_px(x + 10, y + 14, w - 20, h - 24, 12, [64, 186, 220, 255]);
        for i in 0..(tw * th * 2) as usize {
            let k = tile_hash(i, 77);
            let (px, py) = (x + 18 + (k % (w - 48) as usize) as isize, y + 20 + ((k >> 9) % (h - 42) as usize) as isize);
            r.rect_px(px, py, 10, 2, [150, 230, 246, 255]);
            r.rect_px(px + 7, py + 2, 8, 2, [120, 216, 238, 255]);
        }
        // A rubber ring, gone adrift.
        let (cx, cy) = ((x + w * 2 / 3) as f32, (y + h / 2) as f32);
        r.ellipse_px(cx, cy, 15.0, 12.0, OUT);
        r.ellipse_px(cx, cy, 13.0, 10.0, PINK);
        r.ellipse_px(cx - 3.0, cy - 4.0, 5.0, 2.0, WHITE);
        r.ellipse_px(cx, cy, 6.0, 4.5, OUT);
        r.ellipse_px(cx, cy + 0.5, 4.5, 3.2, [64, 186, 220, 255]);
    });
}

pub(super) fn lounger(r: &mut HiResRoom, tx: isize, ty: isize, towel: Rgba) {
    r.mark_tiles(tx, ty, 2, 3, CellState::Occupied);
    r.seat("sun lounger", tx * 16 + 16, ty * 16 + 20);
    let (x, y) = (tx * 16, ty * 16);
    r.round_rect_px(x + 3, y, 26, 46, 4, OUT);
    r.round_rect_px(x + 5, y + 2, 22, 42, 3, WHITE);
    r.rect_px(x + 5, y + 16, 22, 28, towel);
    for k in 0..3 {
        r.rect_px(x + 5, y + 20 + k * 8, 22, 3, shade(towel, 40));
    }
    r.rect_px(x + 8, y + 4, 16, 8, shade(towel, 60));
}

/// A tub shaped like a heart, four tiles square.
pub(super) fn heart_tub(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 4, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = (tx * 16 + 32, ty * 16 + 30);
    for (s, col) in [(27.0f32, OUT), (25.0, RED), (20.0, [255, 176, 204, 255]), (18.0, [170, 226, 244, 255])] {
        for dy in -34..=34isize {
            for dx in -34..=34isize {
                let (fx, fy) = (dx as f32 / s, -(dy as f32) / s);
                let a = fx * fx + fy * fy - 1.0;
                if a * a * a - fx * fx * fy * fy * fy < 0.0 {
                    r.set_px(cx + dx, cy + dy, col);
                }
            }
        }
    }
    for i in 0..26 {
        let h = tile_hash(i, 19);
        r.ellipse_px((cx - 13 + (h % 27) as isize) as f32, (cy - 12 + ((h >> 6) % 16) as isize) as f32, 3.0, 2.6, WHITE);
    }
}

/// A shelf of whatever people have had to part with.
fn pledges(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 - 14, tw * 16);
    r.tint_rect_px(x + 3, y + 44, w, 6, [12, 8, 14, 80]);
    r.rect_px(x, y, w, 46, OUT);
    r.rect_px(x + 2, y + 2, w - 4, 42, WOOD_DK);
    for shelf in 0..2isize {
        let floor = y + 21 + shelf * 21;
        r.rect_px(x + 2, floor, w - 4, 3, shade(WOOD, 18));
        for i in 0..(w - 8) / 17 {
            let (ix, k) = (x + 5 + i * 17, tile_hash(i as usize + seed, shelf as usize * 3 + seed));
            match k % 7 {
                0 => { // a guitar
                    r.rect_px(ix + 6, floor - 17, 2, 9, WOOD_DK);
                    r.ellipse_px((ix + 7) as f32, floor as f32 - 5.0, 5.0, 4.6, [206, 112, 46, 255]);
                    r.rect_px(ix + 6, floor - 6, 2, 2, OUT);
                    r.rect_px(ix + 6, floor - 17, 2, 9, GOLD_DK);
                }
                1 => { // a television
                    r.rect_px(ix, floor - 13, 14, 13, OUT);
                    r.rect_px(ix + 1, floor - 12, 12, 9, [96, 170, 190, 255]);
                    r.rect_px(ix + 2, floor - 11, 4, 2, WHITE);
                    r.rect_px(ix + 2, floor - 2, 2, 1, RED);
                }
                2 => { // a trophy
                    r.rect_px(ix + 3, floor - 14, 8, 7, GOLD);
                    r.rect_px(ix + 6, floor - 7, 2, 4, GOLD_DK);
                    r.rect_px(ix + 3, floor - 3, 8, 3, INK);
                    r.rect_px(ix + 4, floor - 13, 2, 4, BULB);
                }
                3 => { // a clock
                    r.ellipse_px((ix + 7) as f32, floor as f32 - 7.0, 7.0, 7.0, GOLD_DK);
                    r.ellipse_px((ix + 7) as f32, floor as f32 - 7.0, 5.0, 5.0, WHITE);
                    r.vline_px(ix + 7, floor - 10, floor - 7, INK);
                    r.hline_px(ix + 7, ix + 9, floor - 7, INK);
                }
                4 => { // a saxophone
                    r.rect_px(ix + 3, floor - 16, 2, 13, GOLD);
                    r.rect_px(ix + 3, floor - 4, 8, 3, GOLD);
                    r.rect_px(ix + 9, floor - 9, 4, 6, GOLD);
                    r.rect_px(ix + 1, floor - 16, 3, 2, INK);
                }
                5 => { // a radio
                    r.rect_px(ix, floor - 10, 15, 10, RED_DK);
                    r.ellipse_px((ix + 4) as f32, floor as f32 - 5.0, 3.0, 3.0, INK);
                    r.rect_px(ix + 9, floor - 8, 5, 3, BULB);
                    r.vline_px(ix + 13, floor - 16, floor - 10, STEEL);
                }
                _ => { // a hat
                    r.rect_px(ix, floor - 4, 15, 3, [196, 156, 104, 255]);
                    r.rect_px(ix + 4, floor - 10, 7, 7, [196, 156, 104, 255]);
                    r.rect_px(ix + 4, floor - 6, 7, 2, RED_DK);
                }
            }
        }
    }
}

/// A safe with a dial, two tiles square.
pub(super) fn safe(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    let (x, y) = (tx * 16, ty * 16 - 6);
    r.round_rect_px(x + 1, y, 30, 38, 3, OUT);
    r.round_rect_px(x + 3, y + 2, 26, 32, 2, [74, 82, 96, 255]);
    r.stroke_rect_px(x + 6, y + 5, 20, 26, [112, 122, 138, 255]);
    r.ellipse_px((x + 13) as f32, (y + 17) as f32, 5.0, 5.0, STEEL);
    r.ellipse_px((x + 13) as f32, (y + 17) as f32, 2.0, 2.0, OUT);
    r.rect_px(x + 21, y + 13, 3, 9, GOLD);
}

/// The river past the rail: water nobody can walk on, with a white railing in front of it.
fn over_the_side(r: &mut HiResRoom, tx: isize, tw: isize, ty: isize, th: isize, rail_right: bool) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
    r.rect_px(x, y, w, h, [44, 122, 166, 255]);
    for i in 0..(th * 3) as usize {
        let k = tile_hash(i, 41 + tx as usize);
        let py = y + (k >> 7) as isize % (h - 3);
        r.rect_px(x + (k % (w - 14) as usize) as isize, py, 12, 2, [126, 196, 222, 255]);
    }
    let rx = if rail_right { x + w - 5 } else { x };
    r.rect_px(rx - 1, y, 7, h, OUT);
    r.rect_px(rx, y, 4, h, WHITE);
    for py in (y + 4..y + h).step_by(20) {
        r.rect_px(rx - 2, py, 8, 5, OUT);
        r.rect_px(rx - 1, py + 1, 6, 3, RED);
    }
}

/// The boat's engine: a riveted boiler, a flywheel and its rods. Ten tiles by four.
fn steam_engine(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 11, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 4, y + 58, 172, 9, [12, 8, 14, 80]);
    r.rect_px(x + 28, y - 20, 14, 26, OUT);
    r.rect_px(x + 30, y - 20, 10, 26, [92, 96, 108, 255]);
    r.round_rect_px(x, y, 104, 62, 16, OUT);
    r.round_rect_px(x + 2, y + 2, 100, 58, 15, [150, 72, 44, 255]);
    r.round_rect_px(x + 6, y + 6, 92, 16, 8, [214, 124, 76, 255]);
    for sx in [22isize, 50, 78] {
        r.rect_px(x + sx, y + 2, 5, 58, [104, 46, 30, 255]);
        for k in 0..6 {
            r.rect_px(x + sx + 1, y + 6 + k * 9, 2, 2, GOLD);
        }
    }
    r.rect_px(x + 34, y + 34, 26, 20, OUT);
    r.rect_px(x + 36, y + 36, 22, 16, [255, 126, 40, 255]);
    r.rect_px(x + 41, y + 41, 12, 11, [255, 214, 96, 255]);
    for gx in (x + 38..x + 58).step_by(5) {
        r.vline_px(gx, y + 36, y + 51, OUT);
    }
    r.ellipse_px((x + 86) as f32, (y + 38) as f32, 9.0, 9.0, OUT);
    r.ellipse_px((x + 86) as f32, (y + 38) as f32, 7.0, 7.0, WHITE);
    r.rect_px(x + 86, y + 32, 2, 7, RED);
    r.rect_px(x + 100, y + 28, 46, 8, OUT);
    r.rect_px(x + 100, y + 30, 46, 4, STEEL);
    let (cx, cy) = ((x + 146) as f32, (y + 32) as f32);
    r.ellipse_px(cx, cy, 30.0, 30.0, OUT);
    r.ellipse_px(cx, cy, 28.0, 28.0, RED);
    r.ellipse_px(cx, cy, 21.0, 21.0, [60, 40, 44, 255]);
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 + 0.3;
        for d in -22..=22isize {
            r.rect_px((cx + a.cos() * d as f32) as isize - 1, (cy + a.sin() * d as f32) as isize - 1, 4, 4, RED);
        }
    }
    r.ellipse_px(cx, cy, 6.0, 6.0, GOLD);
    glow(r, x + 47, y + 72, 50, 22, [255, 140, 50, 255], 0.35);
}

/// The ship's wheel at its post.
fn helm(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = (tx * 16 + 24, ty * 16);
    r.rect_px(cx - 6, cy, 12, 32, OUT);
    r.rect_px(cx - 4, cy, 8, 30, WOOD);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        for d in 0..27 {
            let (px, py) = ((cx as f32 + a.cos() * d as f32) as isize, (cy as f32 + a.sin() * d as f32) as isize);
            r.rect_px(px - 2, py - 2, 5, 5, OUT);
        }
    }
    r.ellipse_px(cx as f32, cy as f32, 21.0, 21.0, OUT);
    for dy in -19..=19isize {
        for dx in -19..=19isize {
            let d = dx * dx + dy * dy;
            if d < 361 {
                r.set_px(cx + dx, cy + dy, if d > 210 { shade(WOOD, 26) } else { [150, 196, 210, 255] });
            }
        }
    }
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        for d in 0..26 {
            let (px, py) = ((cx as f32 + a.cos() * d as f32) as isize, (cy as f32 + a.sin() * d as f32) as isize);
            r.rect_px(px - 1, py - 1, 3, 3, shade(WOOD, 34));
        }
    }
    r.ellipse_px(cx as f32, cy as f32, 5.0, 5.0, GOLD);
}

/// A mirror ringed with bulbs over a dressing table, three tiles by two.
pub(super) fn dressing_table(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    let (x, y) = (tx * 16, ty * 16);
    r.round_rect_px(x + 5, y - 22, 38, 32, 4, OUT);
    r.round_rect_px(x + 7, y - 20, 34, 28, 3, GOLD);
    r.rect_px(x + 11, y - 16, 26, 20, [176, 214, 226, 255]);
    r.rect_px(x + 14, y - 14, 4, 12, WHITE);
    for k in 0..4 {
        r.rect_px(x + 9 + k * 9, y - 19, 3, 3, BULB);
        r.rect_px(x + 8, y - 15 + k * 6, 3, 3, BULB);
        r.rect_px(x + 37, y - 15 + k * 6, 3, 3, BULB);
    }
    r.rect_px(x, y + 8, 48, 22, OUT);
    r.rect_px(x + 2, y + 10, 44, 7, WHITE);
    r.rect_px(x + 2, y + 18, 44, 10, PINK);
    r.rect_px(x + 9, y + 8, 4, 6, RED);
    r.rect_px(x + 17, y + 9, 6, 4, GOLD);
    r.rect_px(x + 30, y + 7, 3, 7, CYAN);
}

/// Bottles behind the bar, the bar, and stools along it.
fn bar(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, top: Rgba, seat: Rgba) {
    grocery_aisle_rack(r, tx, ty, tw - 3, 29);
    service_counter_h(r, tx, ty + 5, tw, top, shade(top, -60), GOLD);
    beer_tap_tower(r, tx + 4, ty + 5);
    cash_register(r, tx + tw - 4, ty + 5);
    for sx in (tx + 1..tx + tw - 1).step_by(4) {
        bar_stool(r, sx, ty + 8, seat);
    }
}

const NIGHT: (Rgba, Rgba) = ([58, 46, 108, 255], [116, 72, 146, 255]);

fn window(r: &mut HiResRoom, tx: isize, ty: isize, w: isize, frame: Rgba) {
    r.north_window(tx, ty, w, NIGHT.0, NIGHT.1, frame, OUT, [255, 170, 220, 34]);
}

// ---------------------------------------------------------------------------
// Golden Bear Casino
// ---------------------------------------------------------------------------

pub(super) const GOLDEN_BEAR_SPOTS: [(f32, f32, &str); 5] = [
    (0.18, 0.42, "Watching the little white ball go round"),
    (0.80, 0.27, "Blowing on the dice at the craps table"),
    (0.50, 0.86, "Rubbing the Golden Bear's nose for luck"),
    (0.20, 0.72, "Feeding quarters to a slot machine"),
    (0.78, 0.72, "Cashing in a very small win"),
];
pub(super) const GOLDEN_BEAR_PEOPLE: [Person; 14] = [
    (DEALER, 9, 5), (DEALER_TWO, 25, 5), (DEALER_TWO, 7, 15), (DEALER, 20, 15), (DEALER_TWO, 33, 15), (DEALER, 50, 5), (DEALER_TWO, 69, 5), (DEALER_TWO, 61, 29), (DEALER, 69, 29), (DEALER, 62, 43), (WAITRESS, 29, 38), (WAITRESS, 68, 20), (SECURITY, 45, 21), (SECURITY, 48, 46),
];

pub(super) fn build_golden_bear(render: bool) -> HiResRoom {
    let pal = room([122, 38, 62, 255], [74, 36, 96, 255], GOLD, RED_DK);
    let floor = carpet([92, 28, 62, 255], [116, 40, 78, 255], GOLD);
    let mut r = plan(render, &pal, floor, &[40], &[], &[9, 27, 37, 47, 65]);
    r.fill_floor(41, 2, 38, 22, carpet([34, 60, 104, 255], [46, 78, 128, 255], GOLD));
    r.fill_floor(31, 26, 18, 23, FloorStyle::Terrazzo { base: [238, 226, 206, 255], speck_a: GOLD, speck_b: [186, 120, 120, 255] });
    runner_carpet(&mut r, 37, 40, 6, 6, RED, GOLD);
    neon(&mut r, 160, 1, "TABLES", GOLD);
    neon(&mut r, 480, 1, "ROULETTE", PINK);
    neon(&mut r, 960, 1, "DICE", CYAN);
    neon(&mut r, 330, 385, "SLOTS", PINK);
    neon(&mut r, 960, 385, "CASHIER", GOLD);

    // The pit.
    roulette(&mut r, 6, 6);
    roulette(&mut r, 22, 6);
    for (x, felt) in [(5, FELT), (18, [120, 34, 52, 255]), (31, [34, 78, 140, 255])] {
        blackjack(&mut r, x, 16, felt);
    }
    // Dice, and the car you might win.
    craps(&mut r, 46, 6);
    craps(&mut r, 65, 6);
    ornate_rug(&mut r, 54, 14, 13, 9, RED_DK, GOLD, RED, BULB);
    showroom_car(&mut r, 57, 16, [240, 190, 60, 255], [255, 236, 160, 255], true);
    velvet_rope(&mut r, 55, 21, 10);
    slots(&mut r, 70, 16, 4, 2);
    potted_plant(&mut r, 42, 3, true);
    potted_plant(&mut r, 77, 3, true);

    // Rank on rank of machines.
    for (row, y) in [30isize, 36, 42].into_iter().enumerate() {
        slots(&mut r, 3, y, 6, row * 2);
        slots(&mut r, 17, y, 6, row * 2 + 1);
    }
    for (x, y) in [(5, 32), (13, 32), (24, 32), (4, 38), (20, 38), (26, 38), (8, 44), (15, 44)] {
        bar_stool(&mut r, x, y, RED);
    }
    golden_bear(&mut r, 37, 32);
    chandelier(&mut r, 39, 29);
    chandelier(&mut r, 20, 13);
    chandelier(&mut r, 60, 13);
    // The cage, the strongroom behind it, and the bar.
    teller_counter(&mut r, 52, 31, 24);
    vault_door(&mut r, 70, 24);
    gold_bar_stack(&mut r, 54, 28);
    gold_bar_stack(&mut r, 57, 28);
    velvet_rope(&mut r, 56, 35, 5);
    velvet_rope(&mut r, 65, 35, 5);
    bar(&mut r, 54, 39, 18, [110, 48, 66, 255], GOLD);
    prize_wheel(&mut r, 73, 43);
    r
}

// ---------------------------------------------------------------------------
// Royal Flush Hotel
// ---------------------------------------------------------------------------

pub(super) const HOTEL_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.36, "Testing the heart-shaped tub"),
    (0.80, 0.36, "Jumping on the bed in the King Suite"),
    (0.50, 0.86, "Checking in under the chandelier"),
    (0.18, 0.88, "Dipping a toe in the pool"),
    (0.82, 0.72, "Nursing a coffee in the lounge"),
];
pub(super) const HOTEL_PEOPLE: [Person; 6] = [
    (DEALER, 37, 30), (DEALER_TWO, 42, 30), (SECURITY, 33, 45), (WAITRESS, 66, 34), (WAITRESS, 22, 30), (DEALER, 46, 10),
];

pub(super) fn build_hotel(render: bool) -> HiResRoom {
    let pal = room([198, 112, 130, 255], [96, 38, 62, 255], GOLD, [38, 78, 140, 255]);
    let floor = FloorStyle::Terrazzo { base: [240, 228, 212, 255], speck_a: [214, 150, 150, 255], speck_b: GOLD };
    let mut r = plan(render, &pal, floor, &[27, 53], &[26, 54], &[10, 37, 65]);
    r.fill_floor(1, 2, 26, 22, carpet([176, 74, 104, 255], [198, 98, 126, 255], [255, 214, 224, 255]));
    r.fill_floor(28, 2, 25, 22, boards([150, 100, 62, 255]));
    r.fill_floor(54, 2, 25, 22, carpet([52, 54, 116, 255], [70, 72, 142, 255], GOLD));
    r.fill_floor(1, 26, 25, 23, tiles([222, 240, 240, 255], [176, 216, 218, 255]));
    r.fill_floor(55, 26, 24, 23, carpet([40, 96, 92, 255], [54, 116, 110, 255], GOLD));

    // The Honeymoon Suite.
    neon(&mut r, 220, 1, "SUITE 2", PINK);
    bed_king(&mut r, 4, 4, RED, [255, 176, 204, 255]);
    nightstand(&mut r, 3, 4);
    nightstand(&mut r, 8, 4);
    heart_tub(&mut r, 19, 5);
    potted_plant(&mut r, 25, 3, true);
    ornate_rug(&mut r, 5, 11, 10, 7, RED_DK, GOLD, PINK, WHITE);
    sofa_h(&mut r, 4, 20, 5, PINK, [255, 176, 204, 255], RED_DK, WHITE);
    wardrobe(&mut r, 21, 20);
    // The corridor of old photographs, and the ice.
    window(&mut r, 34, 0, 5, GOLD);
    window(&mut r, 42, 0, 5, GOLD);
    wall_painting(&mut r, 30, 0, 3, 1);
    wall_painting(&mut r, 48, 0, 3, 2);
    runner_carpet(&mut r, 37, 3, 6, 21, RED_DK, GOLD);
    locker_bank(&mut r, 29, 3, 5, [96, 172, 206, 255]);
    grandfather_clock(&mut r, 51, 3);
    sofa_h(&mut r, 29, 19, 6, [70, 90, 160, 255], [104, 126, 196, 255], [42, 54, 110, 255], GOLD);
    sofa_h(&mut r, 45, 19, 6, [70, 90, 160, 255], [104, 126, 196, 255], [42, 54, 110, 255], GOLD);
    // The King Suite.
    neon(&mut r, 1060, 1, "KING SUITE", GOLD);
    bed_king(&mut r, 73, 4, [92, 54, 150, 255], GOLD);
    nightstand(&mut r, 72, 4);
    nightstand(&mut r, 77, 4);
    tv_console(&mut r, 56, 4);
    poker(&mut r, 57, 11, FELT);
    ornate_rug(&mut r, 68, 12, 9, 7, [60, 36, 110, 255], GOLD, [110, 74, 170, 255], WHITE);
    vanity_sink(&mut r, 56, 21);
    bathtub(&mut r, 73, 20);
    potted_plant(&mut r, 77, 17, true);
    // Lobby.
    service_counter_h(&mut r, 32, 31, 17, [240, 232, 220, 255], [120, 40, 64, 255], GOLD);
    cash_register(&mut r, 34, 31);
    wall_painting(&mut r, 44, 24, 4, 0);
    ornate_rug(&mut r, 32, 37, 17, 8, [40, 60, 124, 255], GOLD, [62, 90, 164, 255], WHITE);
    chandelier(&mut r, 40, 39);
    potted_plant(&mut r, 28, 27, true);
    potted_plant(&mut r, 52, 27, true);
    potted_plant(&mut r, 28, 47, true);
    potted_plant(&mut r, 52, 47, true);
    // Pool.
    neon(&mut r, 90, 385, "POOL", CYAN);
    pool(&mut r, 3, 32, 18, 9);
    for (i, x) in [9isize, 13, 17].into_iter().enumerate() {
        lounger(&mut r, x, 44, [RED, [46, 104, 190, 255], GOLD][i]);
    }
    potted_plant(&mut r, 2, 28, true);
    potted_plant(&mut r, 24, 47, true);
    // Lounge.
    fireplace_hearth(&mut r, 72, 24, 6);
    armchair(&mut r, 71, 30, RED, shade(RED, 30), RED_DK);
    armchair(&mut r, 76, 30, RED, shade(RED, 30), RED_DK);
    bistro_set(&mut r, 58, 30, WHITE, GOLD);
    bistro_set(&mut r, 58, 43, WHITE, GOLD);
    bistro_set(&mut r, 68, 40, WHITE, GOLD);
    slots(&mut r, 64, 46, 5, 3);
    chandelier(&mut r, 66, 36);
    r
}

// ---------------------------------------------------------------------------
// I Do Chapel
// ---------------------------------------------------------------------------

pub(super) const CHAPEL_SPOTS: [(f32, f32, &str); 5] = [
    (0.13, 0.40, "Trying on somebody else's veil"),
    (0.50, 0.30, "Crying at a stranger's wedding"),
    (0.86, 0.40, "Posing in front of the painted moon"),
    (0.25, 0.86, "Having a second slice of cake"),
    (0.78, 0.72, "Signing the licence"),
];
pub(super) const CHAPEL_PEOPLE: [Person; 6] = [
    (SINGER, 40, 6), (DEALER_TWO, 63, 30), (WAITRESS, 8, 45), (CHEF, 15, 29), (SECURITY, 56, 20), (DEALER, 71, 30),
];

pub(super) fn build_chapel(render: bool) -> HiResRoom {
    let pal = room([255, 214, 226, 255], [206, 110, 146, 255], WHITE, RED);
    let floor = boards([224, 186, 150, 255]);
    let mut r = plan(render, &pal, floor, &[21, 58], &[46], &[8, 37, 66]);
    r.fill_floor(22, 2, 36, 22, carpet([246, 226, 226, 255], [255, 240, 240, 255], [255, 178, 202, 255]));
    r.fill_floor(1, 26, 45, 23, tiles([255, 236, 240, 255], [250, 196, 214, 255]));

    // The aisle.
    neon(&mut r, 640, 1, "I DO", PINK);
    r.north_window(25, 0, 5, [255, 216, 232, 255], PINK, WHITE, OUT, [255, 130, 180, 44]);
    r.north_window(50, 0, 5, [216, 236, 255, 255], [120, 160, 240, 255], WHITE, OUT, [140, 180, 255, 44]);
    runner_carpet(&mut r, 38, 7, 4, 17, RED, GOLD);
    flower_arch(&mut r, 36, 8);
    for y in [12, 15, 18, 21] {
        church_pew(&mut r, 26, y, 10);
        church_pew(&mut r, 44, y, 10);
    }
    for x in [24, 55] {
        potted_plant(&mut r, x, 4, true);
        potted_plant(&mut r, x, 8, true);
    }
    // Where you get ready.
    for x in [3, 8, 13] {
        dressing_table(&mut r, x, 4);
    }
    wardrobe(&mut r, 17, 4);
    ornate_rug(&mut r, 5, 11, 11, 6, PINK, WHITE, [255, 176, 204, 255], GOLD);
    sofa_h(&mut r, 4, 20, 6, WHITE, WHITE, [214, 186, 196, 255], PINK);
    armchair(&mut r, 16, 19, PINK, [255, 176, 204, 255], RED_DK);
    // Pictures, against a painted night.
    if r.render_pixels {
        let (x, y) = (63 * 16, 34);
        r.rect_px(x, y, 176, 66, OUT);
        r.rect_px(x + 3, y + 3, 170, 60, [38, 34, 92, 255]);
        for i in 0..40 {
            let h = tile_hash(i, 9);
            r.rect_px(x + 6 + (h % 160) as isize, y + 6 + ((h >> 8) % 44) as isize, 2, 2, BULB);
        }
        r.ellipse_px((x + 88) as f32, (y + 30) as f32, 20.0, 20.0, [255, 240, 190, 255]);
        r.ellipse_px((x + 97) as f32, (y + 25) as f32, 16.0, 16.0, [38, 34, 92, 255]);
        r.rect_px(x + 3, y + 52, 170, 11, [70, 52, 120, 255]);
    }
    r.mark_tiles(63, 2, 11, 5, CellState::Occupied);
    art_easel(&mut r, 61, 16, PINK);
    sofa_h(&mut r, 65, 19, 7, RED, shade(RED, 30), RED_DK, WHITE);
    potted_plant(&mut r, 76, 4, true);
    // The party.
    neon(&mut r, 440, 385, "HAPPY EVER AFTER", PINK);
    cake(&mut r, 5, 30, PINK);
    banquet_table(&mut r, 11, 30, 10, 3, WOOD, WHITE, true);
    r.fill_floor(5, 37, 14, 8, tiles(WHITE, [60, 44, 72, 255]));
    glow(&mut r, 12 * 16, 41 * 16, 130, 74, PINK, 0.26);
    music_stage(&mut r, 24, 41, 9, 5);
    bistro_set(&mut r, 25, 30, WHITE, PINK);
    bistro_set(&mut r, 32, 33, WHITE, PINK);
    chandelier(&mut r, 12, 35);
    chandelier(&mut r, 39, 34);
    // Licences, rings and flowers.
    office_desk(&mut r, 61, 31, true);
    glass_display_case(&mut r, 68, 31, 8, GOLD);
    neon(&mut r, 900, 385, "RINGS", GOLD);
    bookshelf(&mut r, 49, 28, 6);
    for (x, y) in [(50, 45), (53, 46), (56, 45), (59, 46), (62, 45), (65, 46)] {
        potted_plant(&mut r, x, y, true);
    }
    sofa_h(&mut r, 70, 43, 6, PINK, [255, 176, 204, 255], RED_DK, WHITE);
    r
}

// ---------------------------------------------------------------------------
// Starlight Theater
// ---------------------------------------------------------------------------

pub(super) const THEATER_SPOTS: [(f32, f32, &str); 5] = [
    (0.10, 0.44, "Shuffling along the row, sorry, sorry"),
    (0.50, 0.46, "Watching the second show"),
    (0.90, 0.44, "Humming along from the cheap seats"),
    (0.18, 0.72, "Waiting for popcorn"),
    (0.80, 0.74, "Peeking into the dressing room"),
];
pub(super) const THEATER_PEOPLE: [Person; 8] = [
    (SINGER, 40, 6), (DANCER, 30, 7), (DANCER_TWO, 50, 7), (DEALER, 21, 7), (SECURITY, 76, 14), (DEALER_TWO, 12, 30), (DEALER, 46, 28), (WAITRESS, 32, 36),
];

pub(super) fn build_theater(render: bool) -> HiResRoom {
    let pal = room([42, 56, 118, 255], [30, 34, 78, 255], GOLD, RED);
    let floor = carpet([34, 40, 92, 255], [46, 56, 118, 255], GOLD);
    let mut r = plan(render, &pal, floor, &[], &[27, 53], &[5, 37, 69]);
    r.fill_floor(28, 26, 25, 23, FloorStyle::Terrazzo { base: [230, 224, 236, 255], speck_a: GOLD, speck_b: [110, 124, 190, 255] });
    r.fill_floor(54, 26, 25, 23, boards([150, 104, 74, 255]));

    // The stage, curtains and all.
    stage(&mut r, 10, 4, 60, 7, &[14, 63]);
    drapes(&mut r, 10, 2, 60, 58, RED);
    drapes(&mut r, 8, 2, 5, 176, RED);
    drapes(&mut r, 67, 2, 5, 176, RED);
    r.mark_tiles(8, 2, 5, 9, CellState::Occupied);
    r.mark_tiles(67, 2, 5, 9, CellState::Occupied);
    neon(&mut r, 640, 18, "STARLIGHT", BULB);
    r.mark_tiles(13, 2, 54, 3, CellState::Occupied);
    for (x, c) in [(640isize, BULB), (490, PINK), (806, CYAN)] {
        glow(&mut r, x, 128, 70, 40, c, 0.5);
    }
    // A grand piano, stage right.
    r.mark_tiles(22, 6, 5, 3, CellState::Occupied);
    r.ellipse_px(24.5 * 16.0, 7.4 * 16.0, 40.0, 24.0, OUT);
    r.ellipse_px(24.5 * 16.0, 7.1 * 16.0, 37.0, 21.0, [58, 52, 66, 255]);
    r.ellipse_px(24.2 * 16.0, 6.7 * 16.0, 26.0, 11.0, [84, 78, 96, 255]);
    r.rect_px(22 * 16, 8 * 16, 78, 13, OUT);
    r.rect_px(22 * 16 + 2, 8 * 16 + 2, 74, 7, WHITE);
    for x in (22 * 16 + 5..26 * 16 + 8).step_by(7) {
        r.rect_px(x, 8 * 16 + 2, 3, 4, OUT);
    }
    for y in [15, 17, 19, 21] {
        seats(&mut r, 6, y, 28);
        seats(&mut r, 46, y, 28);
    }
    // Popcorn and playbills.
    neon(&mut r, 260, 385, "SNACKS", GOLD);
    service_counter_h(&mut r, 5, 31, 18, WHITE, RED, GOLD);
    pastry_case(&mut r, 9, 31, 5);
    cash_register(&mut r, 19, 31);
    if r.render_pixels {
        let (x, y) = (6 * 16, 30 * 16 - 8);
        r.rect_px(x, y, 34, 30, OUT);
        r.rect_px(x + 2, y + 2, 30, 6, RED);
        r.rect_px(x + 2, y + 9, 30, 19, [255, 236, 170, 255]);
        for i in 0..46 {
            let h = tile_hash(i, 3);
            r.rect_px(x + 3 + (h % 26) as isize, y + 14 + ((h >> 6) % 12) as isize, 3, 2, if i % 3 == 0 { GOLD } else { WHITE });
        }
    }
    bistro_set(&mut r, 5, 40, WHITE, RED);
    bistro_set(&mut r, 12, 43, WHITE, RED);
    bistro_set(&mut r, 19, 40, WHITE, RED);
    // The box office stands in the lobby.
    teller_counter(&mut r, 43, 30, 8);
    neon(&mut r, 750, 385, "TICKETS", CYAN);
    velvet_rope(&mut r, 43, 35, 4);
    ornate_rug(&mut r, 33, 38, 14, 7, RED_DK, GOLD, RED, BULB);
    chandelier(&mut r, 40, 36);
    potted_plant(&mut r, 29, 27, true);
    potted_plant(&mut r, 29, 47, true);
    potted_plant(&mut r, 51, 47, true);
    // Backstage.
    neon(&mut r, 960, 385, "STARS", PINK);
    for x in [56, 61] {
        dressing_table(&mut r, x, 30);
    }
    dressing_table(&mut r, 74, 30);
    if r.render_pixels {
        // A rail of costumes.
        let (x, y) = (57 * 16, 42 * 16);
        r.rect_px(x, y - 26, 160, 4, STEEL);
        r.rect_px(x, y - 26, 4, 56, STEEL);
        r.rect_px(x + 156, y - 26, 4, 56, STEEL);
        for (i, c) in [RED, GOLD, PINK, CYAN, [104, 58, 158, 255], WHITE, [44, 160, 100, 255], INK, GOLD].into_iter().enumerate() {
            let cx = x + 8 + i as isize * 16;
            r.rect_px(cx, y - 22, 14, 38, OUT);
            r.rect_px(cx + 1, y - 21, 12, 36, c);
            for k in 0..8usize {
                let h = tile_hash(k + i * 9, 2);
                r.rect_px(cx + 2 + (h % 9) as isize, y - 19 + ((h >> 5) % 31) as isize, 2, 2, shade(c, 60));
            }
        }
    }
    r.mark_tiles(57, 41, 10, 3, CellState::Occupied);
    crate_barrel_stack(&mut r, 75, 44);
    crate_barrel_stack(&mut r, 72, 45);
    sofa_h(&mut r, 57, 46, 6, PINK, [255, 176, 204, 255], RED_DK, WHITE);
    r
}

// ---------------------------------------------------------------------------
// High Roller Poker Club
// ---------------------------------------------------------------------------

pub(super) const CLUB_SPOTS: [(f32, f32, &str); 5] = [
    (0.24, 0.44, "Keeping a very straight face"),
    (0.82, 0.42, "Watching the big game from behind the rope"),
    (0.50, 0.84, "Handing over a hat at the door"),
    (0.18, 0.76, "Telling the story of the one that got away"),
    (0.80, 0.86, "Ordering something with an umbrella in it"),
];
pub(super) const CLUB_PEOPLE: [Person; 10] = [
    (DEALER, 10, 5), (DEALER_TWO, 28, 5), (DEALER_TWO, 10, 14), (DEALER, 28, 14), (DEALER, 59, 7), (DEALER_TWO, 66, 33), (DEALER, 35, 30), (SECURITY, 45, 20), (SECURITY, 44, 45), (WAITRESS, 60, 41),
];

pub(super) fn build_club(render: bool) -> HiResRoom {
    let pal = room([66, 34, 44, 255], [48, 28, 26, 255], GOLD, RED_DK);
    let floor = carpet([38, 32, 42, 255], [52, 44, 56, 255], GOLD);
    let mut r = plan(render, &pal, floor, &[41], &[29, 51], &[9, 27, 37, 58]);
    r.fill_floor(42, 2, 37, 22, carpet([102, 24, 40, 255], [126, 36, 52, 255], GOLD));
    r.fill_floor(1, 26, 28, 23, boards([112, 70, 44, 255]));
    r.fill_floor(52, 26, 27, 23, boards([96, 58, 40, 255]));

    neon(&mut r, 330, 1, "POKER", RED);
    for (x, y, felt) in [(6, 6, FELT), (24, 6, [34, 78, 140, 255]), (6, 15, [120, 34, 52, 255]), (24, 15, FELT)] {
        glow(&mut r, x * 16 + 64, y * 16 + 40, 96, 60, [255, 220, 150, 255], 0.24);
        poker(&mut r, x, y, felt);
    }
    // The big game.
    neon(&mut r, 950, 1, "NO LIMIT", GOLD);
    ornate_rug(&mut r, 51, 5, 17, 11, [40, 20, 30, 255], GOLD, [70, 30, 44, 255], BULB);
    poker(&mut r, 55, 8, [44, 36, 96, 255]);
    chandelier(&mut r, 59, 5);
    velvet_rope(&mut r, 48, 17, 7);
    velvet_rope(&mut r, 62, 17, 9);
    safe(&mut r, 75, 4);
    safe(&mut r, 72, 4);
    gold_bar_stack(&mut r, 75, 8);
    gold_bar_stack(&mut r, 72, 8);
    glass_display_case(&mut r, 69, 20, 9, GOLD);
    // Leather, a fire, and tall stories.
    fireplace_hearth(&mut r, 17, 24, 7);
    armchair(&mut r, 14, 30, [120, 62, 38, 255], [156, 88, 56, 255], [76, 38, 26, 255]);
    armchair(&mut r, 25, 30, [120, 62, 38, 255], [156, 88, 56, 255], [76, 38, 26, 255]);
    ornate_rug(&mut r, 16, 33, 9, 6, RED_DK, GOLD, RED, BULB);
    bookshelf(&mut r, 3, 27, 5);
    pool_table(&mut r, 4, 34);
    grandfather_clock(&mut r, 2, 31);
    sofa_h(&mut r, 4, 45, 7, [120, 62, 38, 255], [156, 88, 56, 255], [76, 38, 26, 255], GOLD);
    sofa_h(&mut r, 15, 45, 7, [120, 62, 38, 255], [156, 88, 56, 255], [76, 38, 26, 255], GOLD);
    // The door.
    service_counter_h(&mut r, 32, 31, 7, WOOD, WOOD_DK, GOLD);
    locker_bank(&mut r, 31, 27, 5, WOOD);
    runner_carpet(&mut r, 38, 34, 4, 12, RED, GOLD);
    potted_plant(&mut r, 31, 47, true);
    potted_plant(&mut r, 49, 47, true);
    wall_painting(&mut r, 45, 24, 4, 2);
    // The bar.
    neon(&mut r, 1100, 385, "BAR", CYAN);
    bar(&mut r, 56, 29, 20, [120, 40, 52, 255], GOLD);
    bistro_set(&mut r, 55, 44, WHITE, GOLD);
    bistro_set(&mut r, 64, 43, WHITE, GOLD);
    bistro_set(&mut r, 73, 44, WHITE, GOLD);
    chandelier(&mut r, 65, 41);
    r
}

// ---------------------------------------------------------------------------
// All-Night Buffet
// ---------------------------------------------------------------------------

pub(super) const BUFFET_SPOTS: [(f32, f32, &str); 5] = [
    (0.12, 0.44, "Standing too near the chocolate fountain"),
    (0.45, 0.42, "Going back for thirds"),
    (0.86, 0.45, "Asking the chef what that one is"),
    (0.20, 0.86, "Saving a booth with a jacket"),
    (0.80, 0.86, "Wondering if it is morning"),
];
pub(super) const BUFFET_PEOPLE: [Person; 6] = [
    (CHEF, 66, 10), (CHEF, 72, 13), (CHEF, 33, 10), (WAITRESS, 40, 37), (WAITRESS, 60, 38), (DEALER_TWO, 45, 30),
];

pub(super) fn build_buffet(render: bool) -> HiResRoom {
    let pal = room([92, 188, 180, 255], [32, 112, 112, 255], WHITE, [232, 96, 56, 255]);
    let floor = tiles([244, 238, 224, 255], [92, 184, 176, 255]);
    let mut r = plan(render, &pal, floor, &[24, 57], &[], &[9, 29, 37, 45, 66]);
    r.fill_floor(1, 2, 23, 22, tiles([255, 232, 238, 255], [244, 158, 178, 255]));
    r.fill_floor(58, 2, 21, 22, tiles([236, 238, 242, 255], [204, 210, 218, 255]));

    // Sweet things.
    neon(&mut r, 190, 1, "DESSERTS", PINK);
    glass_display_case(&mut r, 3, 5, 9, PINK);
    cake(&mut r, 14, 5, [140, 84, 52, 255]);
    cake(&mut r, 19, 5, PINK);
    r.mark_tiles(9, 13, 4, 3, CellState::Occupied);
    if r.render_pixels {
        // The chocolate fountain.
        let (cx, y) = (11 * 16, 13 * 16);
        for (rx, dy) in [(32.0f32, 32isize), (22.0, 14), (13.0, 0), (6.0, -12)] {
            r.ellipse_px(cx as f32, (y + dy) as f32, rx, rx * 0.42, OUT);
            r.ellipse_px(cx as f32, (y + dy - 2) as f32, rx - 2.0, rx * 0.42 - 1.0, [110, 58, 34, 255]);
            r.ellipse_px(cx as f32 - 3.0, (y + dy - 4) as f32, rx * 0.5, rx * 0.16, [156, 92, 58, 255]);
            if dy < 32 {
                for k in -2..=2isize {
                    r.vline_px(cx + k * (rx as isize - 3) / 2, y + dy + 2, y + dy + 14, [132, 72, 44, 255]);
                }
            }
        }
    }
    bistro_set(&mut r, 3, 19, WHITE, PINK);
    bistro_set(&mut r, 17, 18, WHITE, PINK);
    // Three lines of it.
    neon(&mut r, 640, 1, "ALL YOU CAN EAT", RED);
    buffet_line(&mut r, 27, 5, 12, 0);
    buffet_line(&mut r, 42, 5, 12, 3);
    buffet_line(&mut r, 27, 11, 12, 5);
    buffet_line(&mut r, 42, 11, 12, 1);
    buffet_line(&mut r, 27, 17, 12, 2);
    buffet_line(&mut r, 42, 17, 12, 6);
    // Kitchen.
    kitchen_stove(&mut r, 60, 4);
    kitchen_stove(&mut r, 64, 4);
    kitchen_sink(&mut r, 69, 4);
    fridge(&mut r, 73, 4);
    fridge(&mut r, 76, 4);
    prep_island(&mut r, 62, 11, 8);
    prep_island(&mut r, 62, 17, 8);
    crate_barrel_stack(&mut r, 76, 20);
    // The dining room.
    for (i, x) in [3isize, 9, 15, 21].into_iter().enumerate() {
        let c = if i % 2 == 0 { [226, 92, 54, 255] } else { [32, 140, 140, 255] };
        for y in [29, 35, 43] {
            diner_booth(&mut r, x, y, c, STEEL);
            diner_booth(&mut r, 77 - x - 1, y, c, STEEL);
        }
    }
    service_counter_h(&mut r, 42, 31, 8, WHITE, [32, 140, 140, 255], GOLD);
    cash_register(&mut r, 44, 31);
    runner_carpet(&mut r, 38, 28, 4, 17, [226, 92, 54, 255], GOLD);
    slots(&mut r, 30, 29, 3, 4);
    potted_plant(&mut r, 33, 47, true);
    potted_plant(&mut r, 47, 47, true);
    r
}

// ---------------------------------------------------------------------------
// Last Chance Pawn
// ---------------------------------------------------------------------------

pub(super) const PAWN_SPOTS: [(f32, f32, &str); 5] = [
    (0.17, 0.42, "Tuning a guitar that was somebody's everything"),
    (0.55, 0.42, "Looking at a tray of wedding rings"),
    (0.88, 0.42, "Not asking about the safes"),
    (0.20, 0.72, "Winding a stopped watch"),
    (0.80, 0.84, "Haggling over a trophy"),
];
pub(super) const PAWN_PEOPLE: [Person; 4] = [
    (BROKER, 40, 29), (DEALER_TWO, 8, 29), (DEALER, 43, 13), (SECURITY, 74, 13),
];

pub(super) fn build_pawn(render: bool) -> HiResRoom {
    let pal = room([128, 112, 92, 255], [82, 50, 38, 255], GOLD, [52, 92, 72, 255]);
    let floor = boards([138, 102, 72, 255]);
    let mut r = plan(render, &pal, floor, &[27, 60], &[26, 54], &[10, 37, 66]);
    r.fill_floor(61, 2, 18, 22, FloorStyle::StoneTile { base: [104, 106, 114, 255], hi: [132, 134, 142, 255], lo: [76, 78, 86, 255], grout: [54, 56, 62, 255] });
    r.fill_floor(28, 2, 32, 22, carpet([44, 78, 62, 255], [56, 94, 76, 255], GOLD));

    neon(&mut r, 220, 1, "MUSIC", CYAN);
    pledges(&mut r, 3, 4, 10, 1);
    pledges(&mut r, 15, 4, 10, 8);
    pledges(&mut r, 4, 15, 8, 21);
    pledges(&mut r, 15, 15, 8, 33);
    neon(&mut r, 700, 1, "RINGS AND THINGS", GOLD);
    glass_display_case(&mut r, 31, 6, 10, GOLD);
    glass_display_case(&mut r, 46, 6, 10, CYAN);
    glass_display_case(&mut r, 31, 16, 10, PINK);
    glass_display_case(&mut r, 46, 16, 10, GOLD);
    grandfather_clock(&mut r, 29, 3);
    grandfather_clock(&mut r, 58, 3);
    for (x, y) in [(63, 4), (66, 4), (69, 4), (72, 4), (75, 4)] {
        safe(&mut r, x, y);
    }
    gold_bar_stack(&mut r, 64, 9);
    gold_bar_stack(&mut r, 68, 9);
    safe_deposit_wall(&mut r, 63, 18, 13);
    // The mending bench.
    prep_island(&mut r, 4, 30, 9);
    office_desk(&mut r, 17, 30, false);
    pledges(&mut r, 4, 43, 9, 52);
    pledges(&mut r, 15, 45, 8, 60);
    crate_barrel_stack(&mut r, 23, 27);
    // The counter you slide things across.
    teller_counter(&mut r, 32, 31, 17);
    neon(&mut r, 750, 385, "OPEN", [96, 255, 170, 255]);
    ornate_rug(&mut r, 34, 38, 13, 6, RED_DK, GOLD, RED, BULB);
    potted_plant(&mut r, 28, 47, false);
    // Bigger things.
    tv_console(&mut r, 57, 28);
    tv_console(&mut r, 61, 28);
    tv_console(&mut r, 74, 28);
    showroom_car(&mut r, 62, 34, [196, 60, 50, 255], [240, 130, 110, 255], false);
    slots(&mut r, 57, 44, 4, 1);
    pledges(&mut r, 68, 44, 9, 74);
    r
}

// ---------------------------------------------------------------------------
// Lucky Otter Riverboat
// ---------------------------------------------------------------------------

pub(super) const RIVERBOAT_SPOTS: [(f32, f32, &str); 5] = [
    (0.20, 0.42, "Dancing on a very slightly tilted floor"),
    (0.50, 0.36, "Pretending to steer"),
    (0.80, 0.46, "Listening to the big engine turn over"),
    (0.20, 0.74, "Playing the river slots"),
    (0.80, 0.72, "Leaning on the rail with a cold drink"),
];
pub(super) const RIVERBOAT_PEOPLE: [Person; 8] = [
    (SINGER, 14, 5), (SECURITY, 40, 9), (BROKER, 60, 12), (DEALER, 14, 29), (DEALER_TWO, 10, 43), (DEALER, 21, 43), (WAITRESS, 42, 38), (DEALER_TWO, 64, 32),
];

pub(super) fn build_riverboat(render: bool) -> HiResRoom {
    let pal = room([250, 244, 230, 255], [176, 40, 50, 255], GOLD, [38, 78, 140, 255]);
    let floor = FloorStyle::DeckPlanks { a: [196, 150, 98, 255], b: [184, 138, 88, 255], seam: [128, 90, 56, 255] };
    let mut r = plan(render, &pal, floor, &[30, 50], &[28, 52], &[12, 37, 62]);
    r.fill_floor(1, 26, 27, 23, carpet([38, 70, 120, 255], [50, 86, 142, 255], GOLD));
    r.fill_floor(51, 2, 28, 22, FloorStyle::StoneTile { base: [112, 106, 104, 255], hi: [138, 132, 128, 255], lo: [84, 80, 80, 255], grout: [60, 56, 58, 255] });
    over_the_side(&mut r, 1, 3, 2, 22, true);
    over_the_side(&mut r, 1, 3, 26, 23, true);
    over_the_side(&mut r, 76, 3, 26, 23, false);

    // The ballroom.
    neon(&mut r, 270, 1, "SHOWBOAT", RED);
    music_stage(&mut r, 8, 3, 14, 5);
    r.fill_floor(9, 13, 16, 8, tiles([250, 244, 230, 255], [176, 40, 50, 255]));
    chandelier(&mut r, 16, 12);
    bistro_set(&mut r, 26, 5, WHITE, RED);
    bistro_set(&mut r, 26, 20, WHITE, RED);
    bistro_set(&mut r, 5, 21, WHITE, RED);
    // The wheelhouse.
    for x in [32, 37, 42] {
        r.north_window(x, 0, 5, [190, 226, 246, 255], [110, 176, 216, 255], WHITE, OUT, [180, 230, 255, 40]);
    }
    helm(&mut r, 39, 6);
    ornate_rug(&mut r, 36, 10, 9, 7, [38, 70, 120, 255], GOLD, [60, 100, 160, 255], WHITE);
    office_desk(&mut r, 32, 19, false);
    grandfather_clock(&mut r, 48, 3);
    wardrobe(&mut r, 45, 20);
    // The engine.
    neon(&mut r, 1160, 1, "HOT", [255, 140, 50, 255]);
    steam_engine(&mut r, 54, 6);
    crate_barrel_stack(&mut r, 72, 5);
    crate_barrel_stack(&mut r, 75, 5);
    crate_barrel_stack(&mut r, 72, 19);
    crate_barrel_stack(&mut r, 75, 20);
    prep_island(&mut r, 55, 19, 7);
    // Cards and slots on the water.
    neon(&mut r, 90, 385, "LUCKY", GOLD);
    roulette(&mut r, 11, 30);
    slots(&mut r, 6, 38, 5, 0);
    slots(&mut r, 18, 38, 4, 2);
    blackjack(&mut r, 8, 44, [34, 78, 140, 255]);
    blackjack(&mut r, 19, 44, FELT);
    // The gangway and the grand stair.
    ornate_rug(&mut r, 33, 37, 15, 7, RED_DK, GOLD, RED, BULB);
    chandelier(&mut r, 40, 32);
    potted_plant(&mut r, 30, 27, true);
    potted_plant(&mut r, 50, 27, true);
    crate_barrel_stack(&mut r, 30, 46);
    wall_painting(&mut r, 46, 24, 4, 1);
    // The promenade bar.
    neon(&mut r, 900, 385, "RIVER BAR", CYAN);
    bar(&mut r, 56, 28, 17, [176, 40, 50, 255], [38, 78, 140, 255]);
    bistro_set(&mut r, 55, 43, WHITE, RED);
    bistro_set(&mut r, 63, 44, WHITE, RED);
    lounger(&mut r, 72, 41, [38, 78, 140, 255]);
    lounger(&mut r, 69, 41, RED);
    r
}
