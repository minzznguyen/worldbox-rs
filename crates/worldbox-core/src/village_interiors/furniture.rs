//! High-resolution (`16 px/tile`) shaded furniture, fixtures, and architectural centerpieces
//! shared across all 16 Classic Village multi-room interiors.
//!
//! Rugs, deck stages, gazebo floors, and baseball turf remain `CellState::Ground`; solid
//! furniture, counters, walls, and pond water are marked `CellState::Occupied`.

use super::canvas::{shade, tile_hash, FloorStyle, HiResRoom};
use crate::world::CellState;

const OUT: [u8; 4] = [30, 20, 18, 255];

// ============================================================================
// Rugs & Walkable Floor Decals (Ground)
// ============================================================================

#[allow(clippy::too_many_arguments)]
pub(super) fn ornate_rug(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    tw: isize,
    th: isize,
    outer: [u8; 4],
    border: [u8; 4],
    inner: [u8; 4],
    fringe: [u8; 4],
) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    let h = th * 16 - 4;
    r.tint_rect_px(x0 + 2, y0 + 2, w, h, [16, 10, 8, 42]);
    r.rect_px(x0, y0, w, h, outer);
    r.stroke_rect_px(x0 + 3, y0 + 3, w - 6, h - 6, border);
    r.rect_px(x0 + 7, y0 + 7, w - 14, h - 14, inner);
    if w >= 48 && h >= 32 {
        r.stroke_rect_px(x0 + 11, y0 + 11, w - 22, h - 22, border);
        // Subtle diamond motif in center
        let cx = x0 + w / 2;
        let cy = y0 + h / 2;
        r.ellipse_px(cx as f32, cy as f32, (w as f32 * 0.16).min(24.0), (h as f32 * 0.22).min(18.0), shade(outer, 12));
        r.ellipse_px(cx as f32, cy as f32, (w as f32 * 0.09).min(14.0), (h as f32 * 0.13).min(10.0), border);
    }
    for py in (y0 + 2..y0 + h - 2).step_by(4) {
        r.rect_px(x0 - 3, py, 3, 2, fringe);
        r.rect_px(x0 + w, py, 3, 2, fringe);
    }
}

pub(super) fn runner_carpet(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    tw: isize,
    th: isize,
    main: [u8; 4],
    trim: [u8; 4],
) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    let h = th * 16 - 4;
    r.rect_px(x0, y0, w, h, main);
    r.stroke_rect_px(x0 + 2, y0 + 2, w - 4, h - 4, trim);
}

// ============================================================================
// Seating & Tables
// ============================================================================

#[allow(clippy::too_many_arguments)]
pub(super) fn sofa_h(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    tw: isize,
    main: [u8; 4],
    hi: [u8; 4],
    dk: [u8; 4],
    cushion: [u8; 4],
) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    let h = 28;
    r.tint_rect_px(x0 + 2, y0 + h, w, 5, [16, 10, 8, 55]);
    r.round_rect_px(x0, y0, w, h, 4, OUT);
    // Backrest
    r.rect_px(x0 + 2, y0 + 2, w - 4, 10, dk);
    r.hline_px(x0 + 4, x0 + w - 5, y0 + 3, shade(main, 12));
    // Seat body
    r.rect_px(x0 + 2, y0 + 11, w - 4, h - 14, main);
    // Arms
    r.rect_px(x0 + 2, y0 + 5, 7, h - 7, dk);
    r.rect_px(x0 + w - 9, y0 + 5, 7, h - 7, dk);
    r.hline_px(x0 + 3, x0 + 7, y0 + 6, shade(main, 10));
    r.hline_px(x0 + w - 8, x0 + w - 4, y0 + 6, shade(main, 10));
    // Tufted cushions
    let n = (tw - 1).max(2);
    let cw = (w - 18) / n;
    for i in 0..n {
        let cx = x0 + 9 + i * cw;
        r.round_rect_px(cx + 1, y0 + 12, cw - 2, h - 16, 2, hi);
        r.hline_px(cx + 2, cx + cw - 3, y0 + 13, shade(hi, 14));
    }
    // Throw pillow
    r.round_rect_px(x0 + 10, y0 + 6, 9, 8, 2, cushion);
    r.round_rect_px(x0 + w - 19, y0 + 6, 9, 8, 2, cushion);
}

pub(super) fn armchair(r: &mut HiResRoom, tx: isize, ty: isize, main: [u8; 4], hi: [u8; 4], dk: [u8; 4]) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 3;
    let y0 = ty * 16 + 3;
    let w = 26;
    let h = 26;
    r.tint_rect_px(x0 + 2, y0 + h, w, 4, [16, 10, 8, 52]);
    r.round_rect_px(x0, y0, w, h, 4, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 8, dk);
    r.rect_px(x0 + 2, y0 + 6, 5, h - 8, dk);
    r.rect_px(x0 + w - 7, y0 + 6, 5, h - 8, dk);
    r.round_rect_px(x0 + 7, y0 + 10, w - 14, h - 13, 2, main);
    r.rect_px(x0 + 8, y0 + 11, w - 16, 5, hi);
}

/// 3x3 cozy bistro table with two flanking wooden chairs, tablecloth, flower vase & porcelain cup.
pub(super) fn bistro_set(r: &mut HiResRoom, tx: isize, ty: isize, cloth: [u8; 4], accent: [u8; 4]) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16;
    let y0 = ty * 16;
    let wood = [128, 82, 48, 255];
    let wood_hi = [168, 114, 70, 255];
    let wood_dk = [86, 50, 28, 255];
    // Left & right chairs
    for &cx in &[x0 + 1, x0 + 38] {
        r.tint_rect_px(cx + 1, y0 + 24, 9, 4, [16, 10, 8, 50]);
        r.rect_px(cx, y0 + 6, 9, 19, OUT);
        r.rect_px(cx + 1, y0 + 7, 7, 17, wood);
        r.rect_px(cx + 2, y0 + 8, 5, 5, wood_hi);
        r.rect_px(cx + 1, y0 + 15, 7, 7, wood_dk);
    }
    // Round/square tabletop with draped cloth
    r.tint_rect_px(x0 + 11, y0 + 25, 26, 6, [16, 10, 8, 58]);
    r.round_rect_px(x0 + 10, y0 + 2, 28, 24, 4, OUT);
    r.rect_px(x0 + 12, y0 + 4, 24, 18, wood_hi);
    r.rect_px(x0 + 13, y0 + 5, 22, 15, cloth);
    r.stroke_rect_px(x0 + 15, y0 + 7, 18, 11, shade(cloth, -18));
    r.rect_px(x0 + 12, y0 + 20, 24, 4, wood_dk);
    // Vase + flower + coffee cup
    r.rect_px(x0 + 21, y0 + 8, 6, 7, OUT);
    r.rect_px(x0 + 22, y0 + 10, 4, 4, [218, 232, 242, 255]);
    r.rect_px(x0 + 22, y0 + 7, 4, 3, accent);
    r.rect_px(x0 + 23, y0 + 6, 2, 2, shade(accent, 28));
    r.rect_px(x0 + 29, y0 + 12, 4, 4, [252, 248, 238, 255]);
    r.set_px(x0 + 30, y0 + 13, [104, 62, 34, 255]);
}

pub(super) fn banquet_table(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    tw: isize,
    th: isize,
    wood: [u8; 4],
    cloth: [u8; 4],
    places: bool,
) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 4;
    let y0 = ty * 16 + 4;
    let w = tw * 16 - 8;
    let h = th * 16 - 8;
    r.tint_rect_px(x0 + 3, y0 + h, w, 6, [16, 10, 8, 56]);
    r.round_rect_px(x0, y0, w, h, 3, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, h - 8, wood);
    r.rect_px(x0 + 3, y0 + 3, w - 6, h - 12, cloth);
    r.hline_px(x0 + 4, x0 + w - 5, y0 + 4, shade(cloth, 14));
    r.rect_px(x0 + 2, y0 + h - 6, w - 4, 4, shade(wood, -30));
    if places {
        let step = 22;
        for px in (x0 + 12..x0 + w - 12).step_by(step) {
            // Top & bottom place settings
            r.ellipse_px(px as f32, (y0 + 10) as f32, 4.5, 3.8, [246, 242, 232, 255]);
            if h >= 28 {
                r.ellipse_px(px as f32, (y0 + h - 16) as f32, 4.5, 3.8, [246, 242, 232, 255]);
            }
        }
        // Centerpiece candle
        let cx = x0 + w / 2;
        let cy = y0 + h / 2 - 4;
        r.rect_px(cx - 2, cy - 2, 5, 6, [232, 186, 68, 255]);
        r.rect_px(cx - 1, cy - 5, 3, 3, [255, 224, 96, 255]);
        r.tint_rect_px(cx - 10, cy - 10, 20, 20, [255, 208, 92, 34]);
    }
}

pub(super) fn diner_booth(r: &mut HiResRoom, tx: isize, ty: isize, leather: [u8; 4], wood: [u8; 4]) {
    r.mark_tiles(tx, ty, 3, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    // Top bench
    r.rect_px(x0, y0, 44, 12, OUT);
    r.rect_px(x0 + 2, y0 + 2, 40, 8, leather);
    r.hline_px(x0 + 3, x0 + 40, y0 + 3, shade(leather, 26));
    // Center table
    r.rect_px(x0 + 4, y0 + 13, 36, 18, OUT);
    r.rect_px(x0 + 6, y0 + 15, 32, 14, [242, 236, 222, 255]);
    r.stroke_rect_px(x0 + 7, y0 + 16, 30, 12, wood);
    // Condiment bottles
    r.rect_px(x0 + 18, y0 + 19, 3, 5, [214, 52, 44, 255]);
    r.rect_px(x0 + 23, y0 + 19, 3, 5, [238, 198, 56, 255]);
    // Bottom bench
    r.rect_px(x0, y0 + 32, 44, 12, OUT);
    r.rect_px(x0 + 2, y0 + 34, 40, 8, leather);
    r.hline_px(x0 + 3, x0 + 40, y0 + 35, shade(leather, 26));
}

pub(super) fn bar_stool(r: &mut HiResRoom, tx: isize, ty: isize, seat: [u8; 4]) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let cx = tx * 16 + 8;
    let cy = ty * 16 + 8;
    r.ellipse_px(cx as f32, (cy + 3) as f32, 6.0, 4.0, [16, 10, 8, 55]);
    r.ellipse_px(cx as f32, cy as f32, 6.2, 5.2, OUT);
    r.ellipse_px(cx as f32, (cy - 1) as f32, 4.8, 3.8, seat);
    r.ellipse_px((cx - 1) as f32, (cy - 2) as f32, 2.2, 1.5, shade(seat, 30));
}

pub(super) fn church_pew(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    r.tint_rect_px(x0 + 2, y0 + 13, w, 4, [16, 10, 8, 52]);
    r.rect_px(x0, y0, w, 13, OUT);
    r.rect_px(x0 + 2, y0 + 1, w - 4, 4, [138, 86, 48, 255]);
    r.rect_px(x0 + 2, y0 + 6, w - 4, 5, [110, 66, 36, 255]);
    r.rect_px(x0 + 5, y0 + 7, w - 10, 3, [148, 42, 44, 255]); // velvet cushion
    // End armrests
    r.rect_px(x0, y0 - 2, 4, 15, OUT);
    r.rect_px(x0 + w - 4, y0 - 2, 4, 15, OUT);
    r.rect_px(x0 + 1, y0 - 1, 2, 13, [164, 106, 62, 255]);
    r.rect_px(x0 + w - 3, y0 - 1, 2, 13, [164, 106, 62, 255]);
}

pub(super) fn park_bench(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    r.tint_rect_px(x0 + 2, y0 + 12, w, 4, [14, 22, 14, 52]);
    r.rect_px(x0, y0 + 1, w, 11, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 3, [156, 102, 58, 255]);
    r.rect_px(x0 + 2, y0 + 6, w - 4, 4, [132, 82, 44, 255]);
    r.rect_px(x0 + 3, y0, 3, 13, [44, 48, 56, 255]);
    r.rect_px(x0 + w - 6, y0, 3, 13, [44, 48, 56, 255]);
}

pub(super) fn bleacher_tier(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, rows: isize) {
    r.mark_tiles(tx, ty, tw, rows, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16;
    let w = tw * 16;
    for i in 0..rows {
        let y0 = (ty + i) * 16;
        let bench = if i % 2 == 0 {
            [188, 194, 202, 255]
        } else {
            [168, 174, 184, 255]
        };
        r.rect_px(x0, y0, w, 16, [58, 62, 72, 255]);
        r.rect_px(x0 + 2, y0 + 2, w - 4, 8, bench);
        r.hline_px(x0 + 2, x0 + w - 3, y0 + 2, [224, 228, 236, 255]);
        r.rect_px(x0 + 2, y0 + 10, w - 4, 4, [96, 102, 114, 255]);
    }
}

// ============================================================================
// Counters, Kitchen & Office
// ============================================================================

pub(super) fn service_counter_h(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    tw: isize,
    top: [u8; 4],
    front: [u8; 4],
    trim: [u8; 4],
) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16;
    let y0 = ty * 16 + 2;
    let w = tw * 16;
    r.tint_rect_px(x0 + 2, y0 + 28, w, 6, [16, 10, 8, 60]);
    r.rect_px(x0, y0, w, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 12, top);
    r.hline_px(x0 + 2, x0 + w - 3, y0 + 2, shade(top, 18));
    r.hline_px(x0 + 2, x0 + w - 3, y0 + 13, shade(top, -22));
    r.rect_px(x0 + 2, y0 + 14, w - 4, 12, front);
    for px in (x0 + 6..x0 + w - 14).step_by(18) {
        r.rect_px(px, y0 + 16, 14, 8, shade(front, -10));
        r.stroke_rect_px(px, y0 + 16, 14, 8, trim);
    }
}

#[allow(dead_code)]
pub(super) fn service_counter_v(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    th: isize,
    top: [u8; 4],
    front: [u8; 4],
    trim: [u8; 4],
) {
    r.mark_tiles(tx, ty, 2, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16;
    let h = th * 16;
    r.tint_rect_px(x0 + 28, y0 + 2, 5, h, [16, 10, 8, 52]);
    r.rect_px(x0, y0, 28, h, OUT);
    r.rect_px(x0 + 2, y0 + 2, 24, h - 4, top);
    r.vline_px(x0 + 3, y0 + 2, y0 + h - 3, shade(top, 18));
    r.rect_px(x0 + 2, y0 + h - 10, 24, 8, front);
    r.stroke_rect_px(x0 + 4, y0 + 4, 20, h - 16, trim);
}

pub(super) fn espresso_station(r: &mut HiResRoom, tx: isize, ty: isize) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 - 4;
    // Brushed chrome dual-group espresso machine
    r.rect_px(x0, y0, 28, 16, OUT);
    r.rect_px(x0 + 2, y0 + 2, 24, 12, [196, 204, 214, 255]);
    r.rect_px(x0 + 3, y0 + 3, 22, 4, [238, 244, 250, 255]);
    r.rect_px(x0 + 4, y0 + 8, 8, 5, [56, 48, 44, 255]);
    r.rect_px(x0 + 16, y0 + 8, 8, 5, [56, 48, 44, 255]);
    // Steaming porcelain cups on top
    r.rect_px(x0 + 5, y0 - 3, 4, 4, [252, 248, 238, 255]);
    r.rect_px(x0 + 11, y0 - 3, 4, 4, [252, 248, 238, 255]);
    r.rect_px(x0 + 19, y0 - 2, 4, 3, [236, 178, 66, 255]);
}

pub(super) fn pastry_case(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16;
    let w = tw * 16 - 4;
    r.rect_px(x0, y0, w, 16, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 12, [202, 232, 244, 255]);
    r.hline_px(x0 + 4, x0 + w - 5, y0 + 4, [242, 252, 255, 255]);
    // Rows of croissants & tarts
    for px in (x0 + 5..x0 + w - 10).step_by(10) {
        r.rect_px(px, y0 + 6, 7, 4, [224, 152, 62, 255]);
        r.rect_px(px + 1, y0 + 10, 6, 3, [198, 92, 86, 255]);
    }
}

pub(super) fn cash_register(r: &mut HiResRoom, tx: isize, ty: isize) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 3;
    let y0 = ty * 16 - 2;
    r.rect_px(x0, y0, 12, 12, OUT);
    r.rect_px(x0 + 1, y0 + 1, 10, 10, [218, 178, 86, 255]);
    r.rect_px(x0 + 2, y0 + 2, 8, 4, [52, 62, 58, 255]);
    r.rect_px(x0 + 3, y0 + 3, 6, 2, [132, 232, 168, 255]);
}

pub(super) fn beer_tap_tower(r: &mut HiResRoom, tx: isize, ty: isize) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 - 6;
    r.rect_px(x0, y0, 14, 14, OUT);
    r.rect_px(x0 + 2, y0 + 2, 10, 10, [226, 178, 66, 255]);
    for dx in [3, 7, 10] {
        r.rect_px(x0 + dx, y0 - 2, 2, 5, [252, 224, 124, 255]);
    }
}

pub(super) fn kitchen_stove(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    r.rect_px(x0, y0, 44, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, 40, 12, [186, 192, 200, 255]);
    r.rect_px(x0 + 2, y0 + 14, 40, 12, [142, 148, 158, 255]);
    // 4 burners + simmering soup pot
    for &(bx, by) in &[(10, 7), (22, 7), (10, 11), (32, 9)] {
        r.ellipse_px((x0 + bx) as f32, (y0 + by) as f32, 4.0, 2.6, [36, 36, 42, 255]);
    }
    r.ellipse_px((x0 + 32) as f32, (y0 + 7) as f32, 5.0, 3.6, [188, 64, 52, 255]);
    r.ellipse_px((x0 + 32) as f32, (y0 + 6) as f32, 3.6, 2.2, [242, 168, 72, 255]);
    // Oven glass door
    r.rect_px(x0 + 8, y0 + 17, 28, 7, [44, 34, 30, 255]);
    r.rect_px(x0 + 10, y0 + 18, 24, 4, [218, 128, 56, 255]);
}

pub(super) fn kitchen_sink(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    r.rect_px(x0, y0, 28, 26, OUT);
    r.rect_px(x0 + 2, y0 + 2, 24, 14, [224, 228, 232, 255]);
    r.rect_px(x0 + 5, y0 + 5, 18, 9, [108, 178, 224, 255]);
    r.rect_px(x0 + 12, y0 + 1, 4, 6, [176, 184, 194, 255]);
    r.rect_px(x0 + 2, y0 + 16, 24, 8, [138, 102, 70, 255]);
}

pub(super) fn fridge(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16;
    r.tint_rect_px(x0 + 3, y0 + 44, 28, 5, [16, 10, 8, 56]);
    r.round_rect_px(x0, y0, 28, 44, 3, OUT);
    r.rect_px(x0 + 2, y0 + 2, 24, 14, [224, 232, 236, 255]);
    r.rect_px(x0 + 2, y0 + 18, 24, 24, [212, 222, 228, 255]);
    r.hline_px(x0 + 2, x0 + 25, y0 + 17, [142, 152, 164, 255]);
    r.rect_px(x0 + 21, y0 + 6, 3, 7, [118, 128, 142, 255]);
    r.rect_px(x0 + 21, y0 + 24, 3, 10, [118, 128, 142, 255]);
    r.rect_px(x0 + 5, y0 + 22, 4, 4, [226, 86, 78, 255]); // fridge magnet
}

pub(super) fn prep_island(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    r.tint_rect_px(x0 + 2, y0 + 28, w, 5, [16, 10, 8, 52]);
    r.rect_px(x0, y0, w, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 16, [238, 234, 226, 255]); // butcher/marble top
    r.rect_px(x0 + 2, y0 + 18, w - 4, 8, [122, 84, 54, 255]);
    // Cutting board & bread loaf
    r.rect_px(x0 + 8, y0 + 5, 16, 10, [188, 134, 78, 255]);
    r.rect_px(x0 + 10, y0 + 7, 10, 5, [224, 162, 68, 255]);
}

pub(super) fn office_desk(r: &mut HiResRoom, tx: isize, ty: isize, has_pc: bool) {
    r.mark_tiles(tx, ty, 4, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    r.tint_rect_px(x0 + 2, y0 + 28, 60, 5, [16, 10, 8, 56]);
    r.rect_px(x0, y0, 60, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, 56, 14, [152, 100, 58, 255]);
    r.hline_px(x0 + 2, x0 + 57, y0 + 3, [186, 128, 82, 255]);
    r.rect_px(x0 + 2, y0 + 16, 56, 10, [104, 66, 38, 255]);
    // Papers & desk lamp
    r.rect_px(x0 + 6, y0 + 5, 12, 9, [246, 244, 236, 255]);
    r.rect_px(x0 + 46, y0 + 4, 8, 6, [72, 142, 86, 255]);
    if has_pc {
        r.rect_px(x0 + 22, y0 + 1, 16, 10, [40, 44, 52, 255]);
        r.rect_px(x0 + 24, y0 + 3, 12, 6, [92, 168, 224, 255]);
    }
}

pub(super) fn school_desk(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 3;
    let y0 = ty * 16 + 2;
    r.rect_px(x0, y0, 26, 15, OUT);
    r.rect_px(x0 + 2, y0 + 2, 22, 11, [206, 158, 98, 255]);
    r.rect_px(x0 + 6, y0 + 4, 10, 7, [248, 246, 240, 255]);
    // Attached chair below
    r.rect_px(x0 + 7, y0 + 17, 12, 10, OUT);
    r.rect_px(x0 + 9, y0 + 19, 8, 6, [182, 128, 72, 255]);
}

pub(super) fn wall_chalkboard(r: &mut HiResRoom, tx: isize, ty_wall: isize, tw: isize) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty_wall * 16 + 3;
    let w = tw * 16 - 4;
    r.rect_px(x0, y0, w, 24, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 20, [138, 88, 52, 255]);
    r.rect_px(x0 + 4, y0 + 4, w - 8, 16, [44, 82, 58, 255]);
    // Chalk writing scribbles
    r.hline_px(x0 + 10, x0 + w / 2 - 4, y0 + 8, [238, 236, 226, 255]);
    r.hline_px(x0 + 10, x0 + w - 16, y0 + 12, [214, 224, 212, 255]);
    r.hline_px(x0 + 10, x0 + w / 3 + 12, y0 + 16, [244, 218, 134, 255]);
}

// ============================================================================
// Bedroom & Bath
// ============================================================================

pub(super) fn bed_king(r: &mut HiResRoom, tx: isize, ty: isize, quilt_a: [u8; 4], quilt_b: [u8; 4]) {
    r.mark_tiles(tx, ty, 4, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 3;
    let y0 = ty * 16 + 2;
    let w = 58;
    let h = 58;
    r.tint_rect_px(x0 + 3, y0 + h, w, 6, [16, 10, 8, 58]);
    r.round_rect_px(x0, y0, w, h, 3, OUT);
    // Carved wood headboard
    r.rect_px(x0 + 2, y0 + 2, w - 4, 10, [118, 72, 40, 255]);
    r.hline_px(x0 + 4, x0 + w - 5, y0 + 3, [168, 114, 68, 255]);
    // Two plump pillows
    r.round_rect_px(x0 + 5, y0 + 11, 22, 13, 3, [248, 244, 236, 255]);
    r.round_rect_px(x0 + 31, y0 + 11, 22, 13, 3, [248, 244, 236, 255]);
    r.rect_px(x0 + 7, y0 + 13, 18, 5, [255, 255, 252, 255]);
    r.rect_px(x0 + 33, y0 + 13, 18, 5, [255, 255, 252, 255]);
    // Duvet & quilt stripes
    r.rect_px(x0 + 3, y0 + 24, w - 6, 28, quilt_a);
    r.rect_px(x0 + 3, y0 + 24, w - 6, 5, [242, 236, 224, 255]); // folded sheet
    for py in (y0 + 32..y0 + 50).step_by(6) {
        r.hline_px(x0 + 4, x0 + w - 5, py, quilt_b);
    }
    // Footboard
    r.rect_px(x0 + 2, y0 + h - 6, w - 4, 4, [104, 62, 34, 255]);
}

pub(super) fn bed_single(r: &mut HiResRoom, tx: isize, ty: isize, quilt_a: [u8; 4], quilt_b: [u8; 4]) {
    r.mark_tiles(tx, ty, 3, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 4;
    let y0 = ty * 16 + 2;
    let w = 40;
    let h = 58;
    r.tint_rect_px(x0 + 2, y0 + h, w, 6, [16, 10, 8, 56]);
    r.round_rect_px(x0, y0, w, h, 3, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 9, [118, 72, 40, 255]);
    r.round_rect_px(x0 + 6, y0 + 11, 28, 12, 3, [248, 244, 236, 255]);
    r.rect_px(x0 + 3, y0 + 23, w - 6, 29, quilt_a);
    r.rect_px(x0 + 3, y0 + 23, w - 6, 5, [242, 236, 224, 255]);
    for py in (y0 + 32..y0 + 50).step_by(6) {
        r.hline_px(x0 + 4, x0 + w - 5, py, quilt_b);
    }
    r.rect_px(x0 + 2, y0 + h - 6, w - 4, 4, [104, 62, 34, 255]);
}

pub(super) fn nightstand(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 1;
    let y0 = ty * 16 + 1;
    r.rect_px(x0, y0, 14, 14, OUT);
    r.rect_px(x0 + 1, y0 + 1, 12, 12, [138, 86, 48, 255]);
    // Tiny bedside lamp
    r.ellipse_px((x0 + 7) as f32, (y0 + 5) as f32, 3.8, 3.2, [252, 228, 152, 255]);
    r.set_px(x0 + 7, y0 + 5, [255, 252, 220, 255]);
}

pub(super) fn wardrobe(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16;
    r.tint_rect_px(x0 + 2, y0 + 30, 44, 5, [16, 10, 8, 56]);
    r.rect_px(x0, y0, 44, 30, OUT);
    r.rect_px(x0 + 2, y0 + 2, 40, 26, [122, 74, 42, 255]);
    r.vline_px(x0 + 22, y0 + 2, y0 + 27, OUT);
    r.stroke_rect_px(x0 + 5, y0 + 5, 14, 20, [86, 48, 26, 255]);
    r.stroke_rect_px(x0 + 25, y0 + 5, 14, 20, [86, 48, 26, 255]);
    r.rect_px(x0 + 18, y0 + 14, 2, 4, [232, 192, 86, 255]);
    r.rect_px(x0 + 24, y0 + 14, 2, 4, [232, 192, 86, 255]);
}

pub(super) fn bathtub(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    r.tint_rect_px(x0 + 2, y0 + 26, 44, 5, [16, 10, 8, 48]);
    r.round_rect_px(x0, y0, 44, 26, 8, OUT);
    r.round_rect_px(x0 + 2, y0 + 2, 40, 22, 6, [242, 244, 248, 255]);
    r.round_rect_px(x0 + 6, y0 + 5, 32, 16, 5, [126, 198, 236, 255]);
    r.hline_px(x0 + 10, x0 + 28, y0 + 8, [202, 238, 255, 255]);
    r.rect_px(x0 + 36, y0 + 10, 6, 4, [224, 186, 88, 255]);
}

pub(super) fn vanity_sink(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 1;
    r.rect_px(x0, y0, 28, 14, OUT);
    r.rect_px(x0 + 2, y0 + 2, 24, 10, [238, 242, 246, 255]);
    r.ellipse_px((x0 + 14) as f32, (y0 + 7) as f32, 7.0, 4.0, [132, 196, 232, 255]);
    r.rect_px(x0 + 12, y0 + 1, 4, 4, [186, 192, 200, 255]);
}

pub(super) fn toilet(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 1, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    r.rect_px(x0, y0, 12, 8, OUT);
    r.rect_px(x0 + 1, y0 + 1, 10, 6, [242, 244, 248, 255]);
    r.ellipse_px((x0 + 6) as f32, (y0 + 16) as f32, 5.5, 6.8, OUT);
    r.ellipse_px((x0 + 6) as f32, (y0 + 16) as f32, 4.2, 5.4, [244, 246, 250, 255]);
}

// ============================================================================
// Library, Living & Store
// ============================================================================

pub(super) fn fireplace_hearth(r: &mut HiResRoom, tx: isize, ty_wall: isize, tw: isize) {
    r.mark_tiles(tx, ty_wall + 2, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16;
    let y0 = ty_wall * 16;
    let w = tw * 16;
    // Warm firelight floor spill
    r.tint_rect_px(x0 - 20, y0 + 34, w + 40, 42, [255, 168, 72, 34]);
    // Chimney breast
    r.rect_px(x0, y0, w, 34, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 30, [132, 126, 118, 255]);
    for sy in (y0 + 4..y0 + 30).step_by(6) {
        r.hline_px(x0 + 2, x0 + w - 3, sy, [88, 82, 76, 255]);
    }
    for sx in (x0 + 8..x0 + w - 8).step_by(12) {
        r.rect_px(sx, y0 + 5, 8, 4, [168, 162, 152, 255]);
    }
    // Mantel shelf & candles
    r.rect_px(x0 - 4, y0 + 10, w + 8, 5, OUT);
    r.rect_px(x0 - 2, y0 + 11, w + 4, 3, [142, 92, 54, 255]);
    r.rect_px(x0 + 6, y0 + 5, 4, 6, [248, 244, 224, 255]);
    r.rect_px(x0 + w - 10, y0 + 5, 4, 6, [248, 244, 224, 255]);
    r.rect_px(x0 + 7, y0 + 3, 2, 2, [255, 220, 88, 255]);
    r.rect_px(x0 + w - 9, y0 + 3, 2, 2, [255, 220, 88, 255]);
    // Firebox + leaping flames
    let fx = x0 + 10;
    let fw = w - 20;
    r.rect_px(fx, y0 + 17, fw, 15, OUT);
    r.rect_px(fx + 2, y0 + 19, fw - 4, 12, [34, 20, 18, 255]);
    r.rect_px(fx + 4, y0 + 25, fw - 8, 5, [224, 86, 32, 255]);
    r.rect_px(fx + 7, y0 + 22, (fw - 14).max(6), 6, [255, 178, 52, 255]);
    r.rect_px(fx + 10, y0 + 23, (fw - 20).max(4), 4, [255, 244, 176, 255]);
    // Stone hearth apron
    r.rect_px(x0 - 4, y0 + 32, w + 8, 12, OUT);
    r.rect_px(x0 - 2, y0 + 34, w + 4, 8, [166, 160, 150, 255]);
}

pub(super) fn bookshelf(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let book_cols = [
        [178, 56, 52, 255],
        [58, 108, 168, 255],
        [68, 146, 86, 255],
        [228, 178, 62, 255],
        [142, 82, 168, 255],
        [218, 126, 62, 255],
    ];
    let x0 = tx * 16 + 1;
    let y0 = ty * 16;
    let w = tw * 16 - 2;
    r.tint_rect_px(x0 + 2, y0 + 30, w, 5, [16, 10, 8, 56]);
    r.rect_px(x0, y0, w, 30, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 26, [122, 76, 44, 255]);
    r.rect_px(x0 + 4, y0 + 4, w - 8, 22, [58, 36, 24, 255]);
    for shelf in 0..3 {
        let sy = y0 + 4 + shelf * 7;
        r.hline_px(x0 + 4, x0 + w - 5, sy + 6, [132, 84, 50, 255]);
        let mut bx = x0 + 5;
        while bx + 3 < x0 + w - 5 {
            let h_seed = tile_hash(bx as usize, sy as usize);
            let bh = 4 + (h_seed % 3) as isize;
            r.rect_px(bx, sy + 6 - bh, 3, bh, book_cols[h_seed % book_cols.len()]);
            bx += 4;
        }
    }
}

pub(super) fn potted_plant(r: &mut HiResRoom, tx: isize, ty: isize, big: bool) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let cx = tx * 16 + 8;
    let cy = ty * 16 + 10;
    let pr = if big { 6.0 } else { 4.5 };
    r.ellipse_px(cx as f32, (cy + 4) as f32, pr + 1.5, 3.0, [16, 10, 8, 52]);
    r.rect_px(cx - 5, cy - 2, 10, 7, OUT);
    r.rect_px(cx - 4, cy - 1, 8, 5, [186, 98, 62, 255]);
    r.hline_px(cx - 4, cx + 3, cy - 1, [224, 134, 92, 255]);
    let fr = if big { 8.0 } else { 6.0 };
    r.ellipse_px(cx as f32, (cy - 6) as f32, fr + 1.0, fr * 0.85, OUT);
    r.ellipse_px(cx as f32, (cy - 6) as f32, fr - 0.3, fr * 0.72, [46, 108, 54, 255]);
    r.ellipse_px((cx - 2) as f32, (cy - 8) as f32, fr * 0.72, fr * 0.56, [74, 152, 68, 255]);
    r.ellipse_px((cx - 3) as f32, (cy - 9) as f32, fr * 0.38, fr * 0.28, [126, 202, 92, 255]);
}

pub(super) fn wall_painting(r: &mut HiResRoom, tx: isize, ty_wall: isize, tw: isize, style: u8) {
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 4;
    let y0 = ty_wall * 16 + 4;
    let w = tw * 16 - 8;
    let h = 20;
    r.rect_px(x0, y0, w, h, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, h - 4, [218, 178, 86, 255]);
    let (bg, mid, acc) = match style % 3 {
        0 => ([126, 186, 228, 255], [68, 134, 72, 255], [244, 214, 92, 255]),
        1 => ([224, 172, 136, 255], [142, 74, 62, 255], [248, 226, 188, 255]),
        _ => ([44, 68, 108, 255], [76, 138, 172, 255], [248, 232, 132, 255]),
    };
    r.rect_px(x0 + 4, y0 + 4, w - 8, h - 8, bg);
    r.rect_px(x0 + 4, y0 + 11, w - 8, 5, mid);
    r.ellipse_px((x0 + w - 9) as f32, (y0 + 7) as f32, 2.5, 2.5, acc);
}

pub(super) fn tv_console(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16;
    r.rect_px(x0, y0 + 2, 44, 14, OUT);
    r.rect_px(x0 + 2, y0 + 4, 40, 10, [118, 76, 46, 255]);
    r.rect_px(x0 + 10, y0 - 8, 28, 14, OUT);
    r.rect_px(x0 + 12, y0 - 6, 24, 10, [48, 86, 128, 255]);
    r.hline_px(x0 + 14, x0 + 26, y0 - 4, [132, 198, 238, 255]);
}

pub(super) fn grandfather_clock(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 1, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 1;
    let y0 = ty * 16 - 4;
    r.rect_px(x0, y0, 14, 34, OUT);
    r.rect_px(x0 + 2, y0 + 2, 10, 30, [118, 70, 38, 255]);
    r.ellipse_px((x0 + 7) as f32, (y0 + 8) as f32, 4.0, 4.0, [248, 242, 224, 255]);
    r.vline_px(x0 + 7, y0 + 5, y0 + 8, OUT);
    r.hline_px(x0 + 7, x0 + 10, y0 + 8, OUT);
    r.rect_px(x0 + 5, y0 + 16, 4, 12, [44, 28, 18, 255]);
    r.ellipse_px((x0 + 7) as f32, (y0 + 24) as f32, 2.0, 2.0, [232, 188, 72, 255]);
}

pub(super) fn glass_display_case(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, accent: [u8; 4]) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    r.tint_rect_px(x0 + 2, y0 + 28, w, 5, [16, 10, 8, 52]);
    r.rect_px(x0, y0, w, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 16, [198, 232, 246, 255]);
    r.hline_px(x0 + 4, x0 + w - 5, y0 + 4, [242, 252, 255, 255]);
    r.rect_px(x0 + 2, y0 + 18, w - 4, 8, [122, 82, 48, 255]);
    for px in (x0 + 8..x0 + w - 10).step_by(14) {
        r.rect_px(px, y0 + 8, 6, 6, accent);
    }
}

pub(super) fn grocery_aisle_rack(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let cols = [
        [218, 68, 58, 255],
        [238, 192, 62, 255],
        [72, 168, 92, 255],
        [76, 134, 212, 255],
        [238, 132, 54, 255],
    ];
    let x0 = tx * 16 + 1;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 2;
    r.tint_rect_px(x0 + 2, y0 + 28, w, 5, [16, 10, 8, 50]);
    r.rect_px(x0, y0, w, 28, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 24, [186, 148, 102, 255]);
    for row_i in 0..2 {
        let sy = y0 + 4 + row_i * 11;
        r.hline_px(x0 + 2, x0 + w - 3, sy + 8, [126, 88, 54, 255]);
        let mut px = x0 + 4;
        while px + 5 < x0 + w - 4 {
            let h = tile_hash(px as usize + seed, sy as usize);
            r.rect_px(px, sy + 1, 5, 7, cols[h % cols.len()]);
            r.rect_px(px + 1, sy + 2, 3, 2, [252, 248, 236, 255]);
            px += 7;
        }
    }
}

pub(super) fn crate_barrel_stack(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    // Wooden crate
    r.rect_px(x0, y0, 16, 16, OUT);
    r.rect_px(x0 + 2, y0 + 2, 12, 12, [176, 122, 68, 255]);
    r.hline_px(x0 + 2, x0 + 13, y0 + 6, [118, 76, 38, 255]);
    r.hline_px(x0 + 2, x0 + 13, y0 + 10, [118, 76, 38, 255]);
    // Barrel next to it
    r.ellipse_px((x0 + 22) as f32, (y0 + 18) as f32, 7.5, 8.5, OUT);
    r.ellipse_px((x0 + 22) as f32, (y0 + 18) as f32, 6.2, 7.2, [136, 86, 46, 255]);
    r.ellipse_px((x0 + 22) as f32, (y0 + 13) as f32, 5.2, 3.0, [168, 114, 66, 255]);
}

pub(super) fn locker_bank(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, col: [u8; 4]) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 1;
    let y0 = ty * 16;
    let w = tw * 16 - 2;
    r.rect_px(x0, y0, w, 30, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 26, col);
    for lx in (x0 + 2..x0 + w - 10).step_by(12) {
        r.stroke_rect_px(lx, y0 + 3, 11, 24, shade(col, -28));
        r.hline_px(lx + 2, lx + 8, y0 + 7, shade(col, -40));
        r.hline_px(lx + 2, lx + 8, y0 + 10, shade(col, -40));
        r.rect_px(lx + 8, y0 + 15, 2, 4, [218, 224, 232, 255]);
    }
}

// ============================================================================
// Specialty Centerpieces
// ============================================================================

pub(super) fn pool_table(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 4;
    let y0 = ty * 16 + 6;
    let w = 88;
    let h = 52;
    r.tint_rect_px(x0 + 4, y0 + h, w, 8, [16, 10, 8, 66]);
    r.round_rect_px(x0, y0, w, h, 5, OUT);
    r.round_rect_px(x0 + 3, y0 + 3, w - 6, h - 6, 3, [122, 68, 34, 255]);
    r.rect_px(x0 + 9, y0 + 9, w - 18, h - 18, [38, 134, 72, 255]);
    r.rect_px(x0 + 11, y0 + 11, w - 22, h - 22, [48, 152, 84, 255]);
    // 6 corner & side pockets
    for &(px, py) in &[
        (x0 + 9, y0 + 9),
        (x0 + w / 2, y0 + 9),
        (x0 + w - 9, y0 + 9),
        (x0 + 9, y0 + h - 9),
        (x0 + w / 2, y0 + h - 9),
        (x0 + w - 9, y0 + h - 9),
    ] {
        r.ellipse_px(px as f32, py as f32, 3.8, 3.8, OUT);
    }
    // Cue ball & triangle rack
    r.ellipse_px((x0 + 26) as f32, (y0 + h / 2) as f32, 2.2, 2.2, [252, 250, 246, 255]);
    for (dx, dy, c) in [
        (0, 0, [238, 68, 56, 255]),
        (4, -2, [242, 198, 58, 255]),
        (4, 2, [58, 124, 224, 255]),
        (8, -4, [154, 72, 188, 255]),
        (8, 0, [26, 24, 28, 255]),
        (8, 4, [238, 134, 52, 255]),
    ] {
        r.ellipse_px((x0 + 58 + dx) as f32, (y0 + h / 2 + dy) as f32, 2.0, 2.0, c);
    }
}

/// Raised wood stage (deck remains walkable `Ground` except the drum kit/amp corner).
pub(super) fn music_stage(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    r.fill_floor(
        tx,
        ty,
        tw,
        th,
        FloorStyle::DeckPlanks {
            a: [134, 88, 52, 255],
            b: [120, 76, 44, 255],
            seam: [76, 46, 26, 255],
        },
    );
    if r.render_pixels {
        let x0 = tx * 16;
        let y0 = ty * 16;
        let w = tw * 16;
        let h = th * 16;
        r.stroke_rect_px(x0, y0, w, h, OUT);
        r.rect_px(x0, y0 + h - 4, w, 4, [218, 178, 72, 255]); // brass lip
        // Footlight bulbs
        for lx in (x0 + 16..x0 + w - 16).step_by(24) {
            r.ellipse_px(lx as f32, (y0 + h - 3) as f32, 3.0, 2.0, [255, 242, 168, 255]);
        }
        // Drum kit in back-left & amp in back-right
        r.ellipse_px((x0 + 28) as f32, (y0 + 22) as f32, 10.0, 8.0, [196, 62, 54, 255]);
        r.ellipse_px((x0 + 44) as f32, (y0 + 18) as f32, 6.0, 4.5, [238, 198, 76, 255]);
        r.rect_px(x0 + w - 28, y0 + 10, 18, 18, OUT);
        r.rect_px(x0 + w - 26, y0 + 12, 14, 14, [52, 52, 58, 255]);
    }
    r.mark_tiles(tx + 1, ty + 1, 2, 1, CellState::Occupied);
    r.mark_tiles(tx + tw - 2, ty + 1, 1, 1, CellState::Occupied);
}

pub(super) fn showroom_car(
    r: &mut HiResRoom,
    tx: isize,
    ty: isize,
    body: [u8; 4],
    hi: [u8; 4],
    facing_right: bool,
) {
    r.mark_tiles(tx, ty, 7, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 6;
    let y0 = ty * 16 + 10;
    let w = 100;
    let h = 44;
    // Ground contact shadow
    r.tint_rect_px(x0 + 2, y0 + h - 2, w - 4, 9, [14, 16, 22, 72]);
    // Tires
    for &wx in &[x0 + 18, x0 + w - 22] {
        r.ellipse_px(wx as f32, (y0 + h - 2) as f32, 11.0, 10.0, OUT);
        r.ellipse_px(wx as f32, (y0 + h - 2) as f32, 6.0, 5.5, [212, 218, 226, 255]);
    }
    // Lower chassis
    r.round_rect_px(x0, y0 + 14, w, 24, 6, OUT);
    r.round_rect_px(x0 + 3, y0 + 17, w - 6, 18, 4, body);
    r.hline_px(x0 + 6, x0 + w - 7, y0 + 19, hi);
    // Roof & cabin
    let rx = if facing_right { x0 + 20 } else { x0 + 26 };
    r.round_rect_px(rx, y0, 54, 20, 7, OUT);
    r.round_rect_px(rx + 3, y0 + 3, 48, 15, 5, body);
    r.rect_px(rx + 7, y0 + 6, 18, 10, [132, 198, 232, 255]);
    r.rect_px(rx + 29, y0 + 6, 18, 10, [132, 198, 232, 255]);
    r.hline_px(rx + 9, rx + 21, y0 + 8, [224, 246, 255, 255]);
    // Headlights & chrome bumper
    let hx = if facing_right { x0 + w - 8 } else { x0 + 2 };
    let tx_l = if facing_right { x0 + 2 } else { x0 + w - 8 };
    r.rect_px(hx, y0 + 21, 6, 6, [255, 246, 176, 255]);
    r.rect_px(tx_l, y0 + 21, 6, 6, [224, 54, 48, 255]);
}

pub(super) fn hydraulic_lift_bay(r: &mut HiResRoom, tx: isize, ty: isize) {
    if r.render_pixels {
        let x0 = tx * 16 + 4;
        let y0 = ty * 16 + 4;
        // Painted yellow bay stripes
        r.stroke_rect_px(x0, y0, 8 * 16 - 8, 5 * 16 - 8, [238, 196, 62, 255]);
        // Two steel lift posts
        r.rect_px(x0 + 8, y0 + 20, 12, 36, OUT);
        r.rect_px(x0 + 10, y0 + 22, 8, 32, [68, 122, 196, 255]);
        r.rect_px(x0 + 8 * 16 - 28, y0 + 20, 12, 36, OUT);
        r.rect_px(x0 + 8 * 16 - 26, y0 + 22, 8, 32, [68, 122, 196, 255]);
    }
    r.mark_tiles(tx, ty + 1, 1, 2, CellState::Occupied);
    r.mark_tiles(tx + 7, ty + 1, 1, 2, CellState::Occupied);
}

pub(super) fn redwood_cistern_tank(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx + 1, ty + 1, 10, 10, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let cx = (tx + 6) * 16;
    let cy = (ty + 6) * 16;
    r.ellipse_px(cx as f32 + 4.0, cy as f32 + 8.0, 84.0, 84.0, [14, 18, 22, 70]);
    r.ellipse_px(cx as f32, cy as f32, 82.0, 82.0, OUT);
    r.ellipse_px(cx as f32, cy as f32, 76.0, 76.0, [132, 78, 46, 255]);
    r.ellipse_px(cx as f32, cy as f32, 68.0, 68.0, [68, 148, 202, 255]); // water inside!
    r.ellipse_px((cx - 10) as f32, (cy - 10) as f32, 46.0, 44.0, [118, 196, 238, 255]);
    r.ellipse_px((cx - 16) as f32, (cy - 18) as f32, 20.0, 14.0, [196, 236, 255, 255]);
    // Iron hoop rim bolts
    for a in 0..12 {
        let ang = a as f32 * std::f32::consts::TAU / 12.0;
        let bx = cx as f32 + ang.cos() * 72.0;
        let by = cy as f32 + ang.sin() * 72.0;
        r.ellipse_px(bx, by, 3.0, 3.0, [212, 218, 226, 255]);
    }
}

pub(super) fn church_altar(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let w = tw * 16 - 4;
    r.rect_px(x0, y0, w, 26, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 12, [246, 242, 232, 255]);
    r.rect_px(x0 + w / 2 - 8, y0 + 2, 16, 22, [158, 38, 42, 255]);
    r.rect_px(x0 + w / 2 - 2, y0 + 6, 4, 12, [242, 206, 86, 255]);
    r.rect_px(x0 + w / 2 - 5, y0 + 9, 10, 3, [242, 206, 86, 255]);
    // Flanking candelabras
    for cx in [x0 + 10, x0 + w - 14] {
        r.rect_px(cx, y0 - 2, 4, 10, [238, 198, 86, 255]);
        r.rect_px(cx, y0 - 5, 4, 3, [255, 228, 102, 255]);
    }
}

pub(super) fn pipe_organ(r: &mut HiResRoom, tx: isize, ty_wall: isize, tw: isize) {
    r.mark_tiles(tx, ty_wall + 2, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty_wall * 16 + 2;
    let w = tw * 16 - 4;
    r.rect_px(x0, y0, w, 40, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 36, [112, 66, 36, 255]);
    let mut px = x0 + 6;
    while px + 4 < x0 + w - 6 {
        let mid = (x0 + w / 2 - px).abs();
        let ph = (28 - mid / 4).max(14);
        r.rect_px(px, y0 + 30 - ph, 4, ph, [232, 194, 92, 255]);
        r.vline_px(px + 1, y0 + 30 - ph, y0 + 29, [252, 228, 142, 255]);
        px += 6;
    }
    r.rect_px(x0 + 6, y0 + 31, w - 12, 6, [248, 244, 232, 255]);
}

/// Octagonal park gazebo with walkable wood floor (`Ground`) and corner posts (`Occupied`).
pub(super) fn park_gazebo(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.fill_floor(
        tx,
        ty,
        10,
        8,
        FloorStyle::DeckPlanks {
            a: [204, 166, 118, 255],
            b: [188, 150, 104, 255],
            seam: [128, 96, 62, 255],
        },
    );
    if r.render_pixels {
        let cx = (tx + 5) * 16;
        let cy = (ty + 4) * 16;
        r.ellipse_px(cx as f32, cy as f32, 74.0, 56.0, [246, 242, 232, 255]);
        r.ellipse_px(cx as f32, cy as f32, 66.0, 48.0, [202, 164, 116, 255]);
        r.ellipse_px(cx as f32, cy as f32, 22.0, 16.0, [238, 226, 196, 255]);
        // White painted corner columns
        for &(px, py) in &[
            (tx, ty),
            (tx + 9, ty),
            (tx, ty + 7),
            (tx + 9, ty + 7),
        ] {
            r.rect_px(px * 16 + 2, py * 16 + 2, 12, 12, OUT);
            r.rect_px(px * 16 + 4, py * 16 + 4, 8, 8, [248, 246, 240, 255]);
        }
    }
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    r.mark_tiles(tx + 9, ty, 1, 1, CellState::Occupied);
    r.mark_tiles(tx, ty + 7, 1, 1, CellState::Occupied);
    r.mark_tiles(tx + 9, ty + 7, 1, 1, CellState::Occupied);
}

/// Tranquil koi pond (`Occupied` water) crossed by a walkable wooden footbridge (`Ground`).
pub(super) fn koi_pond(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    let mid_x = tx + tw / 2 - 1;
    r.mark_tiles(mid_x, ty, 3, th, CellState::Ground);
    if !r.render_pixels {
        return;
    }
    let cx = (tx as f32 + tw as f32 * 0.5) * 16.0;
    let cy = (ty as f32 + th as f32 * 0.5) * 16.0;
    let rx = tw as f32 * 8.0;
    let ry = th as f32 * 8.0;
    r.ellipse_px(cx, cy, rx, ry, [126, 122, 112, 255]); // stone coping
    r.ellipse_px(cx, cy, rx - 8.0, ry - 8.0, [48, 122, 168, 255]);
    r.ellipse_px(cx - 8.0, cy - 6.0, rx - 18.0, ry - 18.0, [68, 152, 198, 255]);
    // Lily pads & orange koi fish
    for &(dx, dy) in &[(-34.0, -14.0), (42.0, 12.0), (-26.0, 20.0)] {
        r.ellipse_px(cx + dx, cy + dy, 9.0, 7.0, [58, 146, 68, 255]);
        r.ellipse_px(cx + dx + 3.0, cy + dy, 3.0, 2.5, [248, 162, 196, 255]);
    }
    r.ellipse_px(cx - 42.0, cy + 4.0, 6.0, 2.5, [244, 124, 48, 255]);
    r.ellipse_px(cx + 38.0, cy - 16.0, 5.5, 2.4, [248, 224, 112, 255]);
    // Arched red-wood footbridge across the middle (walkable Ground!)
    let bx = mid_x * 16;
    let by = ty * 16;
    let bh = th * 16;
    r.rect_px(bx, by, 48, bh, [166, 98, 54, 255]);
    for py in (by + 4..by + bh).step_by(8) {
        r.hline_px(bx, bx + 47, py, [112, 62, 32, 255]);
    }
    r.rect_px(bx, by, 4, bh, [168, 48, 42, 255]);
    r.rect_px(bx + 44, by, 4, bh, [168, 48, 42, 255]);
}

/// Walkable baseball diamond infield + bases + foul lines (`Ground`).
pub(super) fn baseball_diamond_field(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    r.fill_floor(
        tx,
        ty,
        tw,
        th,
        FloorStyle::Turf {
            a: [78, 152, 68, 255],
            b: [68, 138, 58, 255],
            stripe: [92, 168, 76, 255],
        },
    );
    if !r.render_pixels {
        return;
    }
    let cx = (tx + tw / 2) * 16;
    let cy = (ty + th / 2 + 2) * 16;
    // Infield clay diamond
    r.ellipse_px(cx as f32, cy as f32, 128.0, 108.0, [202, 158, 104, 255]);
    r.ellipse_px(cx as f32, (cy - 10) as f32, 76.0, 62.0, [78, 152, 68, 255]);
    // Pitcher's mound
    r.ellipse_px(cx as f32, (cy - 12) as f32, 18.0, 14.0, [196, 148, 92, 255]);
    r.rect_px(cx - 5, cy - 13, 10, 3, [252, 250, 244, 255]);
    // 4 crisp white bases (Home, 1st, 2nd, 3rd)
    for &(bx, by) in &[
        (cx, cy + 72),
        (cx + 88, cy - 12),
        (cx, cy - 86),
        (cx - 88, cy - 12),
    ] {
        r.rect_px(bx - 5, by - 5, 10, 10, OUT);
        r.rect_px(bx - 4, by - 4, 8, 8, [252, 250, 244, 255]);
    }
    // Chalk foul lines
    for i in 0..140isize {
        r.rect_px(cx + i, cy + 72 - i, 2, 2, [250, 248, 240, 255]);
        r.rect_px(cx - i, cy + 72 - i, 2, 2, [250, 248, 240, 255]);
    }
}

pub(super) fn art_easel(r: &mut HiResRoom, tx: isize, ty: isize, accent: [u8; 4]) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 4;
    let y0 = ty * 16 + 2;
    r.vline_px(x0 + 6, y0 + 18, y0 + 28, [122, 82, 46, 255]);
    r.vline_px(x0 + 18, y0 + 18, y0 + 28, [122, 82, 46, 255]);
    r.rect_px(x0 + 2, y0, 20, 20, OUT);
    r.rect_px(x0 + 4, y0 + 2, 16, 16, [250, 246, 234, 255]);
    r.rect_px(x0 + 5, y0 + 3, 14, 9, [132, 194, 228, 255]);
    r.ellipse_px((x0 + 12) as f32, (y0 + 12) as f32, 6.0, 4.0, accent);
}

// ============================================================================
// Bank fittings
// ============================================================================

/// A bank's teller line: a long marble-topped counter with brass grilles over it, one window
/// open in each grille.
pub(super) fn teller_counter(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    service_counter_h(r, tx, ty, tw, [226, 222, 212, 255], [96, 66, 40, 255], [214, 172, 72, 255]);
    if !r.render_pixels {
        return;
    }
    let brass = [214, 172, 72, 255];
    let brass_dk = [150, 112, 40, 255];
    let x0 = tx * 16;
    let y_top = ty * 16 - 14;
    let w = tw * 16;
    // The grille's frame, standing on the counter's back edge
    r.rect_px(x0, y_top, w, 3, OUT);
    r.hline_px(x0 + 1, x0 + w - 2, y_top + 1, brass);
    // Open windows, one every three tiles, each with a little brass sign over it
    let windows: Vec<isize> = (x0 + 12..x0 + w - 20).step_by(48).collect();
    for bx in (x0 + 3..x0 + w - 2).step_by(4) {
        if windows.iter().any(|&wx| bx >= wx && bx < wx + 20) {
            continue;
        }
        r.vline_px(bx, y_top + 3, y_top + 15, brass_dk);
    }
    for &wx in &windows {
        r.vline_px(wx - 1, y_top + 3, y_top + 15, OUT);
        r.vline_px(wx + 20, y_top + 3, y_top + 15, OUT);
        r.rect_px(wx + 4, y_top - 5, 12, 5, OUT);
        r.rect_px(wx + 5, y_top - 4, 10, 3, brass);
    }
}

/// The round steel vault door, set in the north wall of a room (`ty_wall` is the wall's top
/// tile row), with its bolts, wheel and hinge.
pub(super) fn vault_door(r: &mut HiResRoom, tx: isize, ty_wall: isize) {
    r.mark_tiles(tx, ty_wall + 2, 5, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let cx = (tx * 16 + 40) as f32;
    let cy = (ty_wall * 16 + 22) as f32;
    let steel = [150, 156, 164, 255];
    // Frame set into the wall
    r.rect_px(tx * 16 - 2, ty_wall * 16 - 4, 84, 52, OUT);
    r.rect_px(tx * 16, ty_wall * 16 - 2, 80, 48, [96, 100, 108, 255]);
    r.ellipse_px(cx, cy, 24.0, 22.0, OUT);
    r.ellipse_px(cx, cy, 22.0, 20.0, steel);
    r.ellipse_px(cx - 3.0, cy - 3.0, 15.0, 13.0, shade(steel, 16));
    r.ellipse_px(cx, cy, 15.0, 13.0, steel);
    // Bolts round the rim
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let (bx, by) = (cx + a.cos() * 18.5, cy + a.sin() * 16.5);
        r.rect_px(bx as isize - 1, by as isize - 1, 3, 3, [72, 76, 84, 255]);
    }
    // The wheel
    r.ellipse_px(cx, cy, 7.0, 7.0, OUT);
    r.ellipse_px(cx, cy, 5.0, 5.0, [214, 172, 72, 255]);
    r.ellipse_px(cx, cy, 2.0, 2.0, OUT);
    for (dx, dy) in [(1.0f32, 0.0f32), (0.0, 1.0), (0.7, 0.7), (0.7, -0.7)] {
        for s in [-1.0f32, 1.0] {
            let (ex, ey) = (cx + dx * s * 11.0, cy + dy * s * 11.0);
            r.rect_px(ex as isize - 1, ey as isize - 1, 3, 3, [214, 172, 72, 255]);
        }
    }
    // Hinge on the right
    r.rect_px(cx as isize + 22, cy as isize - 10, 6, 20, OUT);
    r.rect_px(cx as isize + 23, cy as isize - 9, 4, 18, [118, 122, 130, 255]);
}

/// A low stack of gold bars on a pallet (2x1 tiles).
pub(super) fn gold_bar_stack(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 2;
    let y0 = ty * 16 + 2;
    let gold = [236, 186, 58, 255];
    r.tint_rect_px(x0 + 2, y0 + 14, 28, 4, [16, 10, 8, 60]);
    r.rect_px(x0, y0 + 10, 28, 5, OUT);
    r.rect_px(x0 + 1, y0 + 11, 26, 3, [120, 86, 52, 255]);
    for (row, n) in [(0isize, 3isize), (1, 2), (2, 1)] {
        let by = y0 + 7 - row * 4;
        let start = x0 + 1 + row * 4;
        for i in 0..n {
            let bx = start + i * 9;
            r.rect_px(bx, by, 8, 4, OUT);
            r.rect_px(bx + 1, by + 1, 6, 2, gold);
            r.hline_px(bx + 1, bx + 6, by + 1, [255, 232, 150, 255]);
        }
    }
}

/// A wall of little brass-handled safe-deposit boxes (`tw` x 2 tiles).
pub(super) fn safe_deposit_wall(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let x0 = tx * 16 + 1;
    let y0 = ty * 16;
    let w = tw * 16 - 2;
    let steel = [168, 172, 178, 255];
    r.rect_px(x0, y0, w, 30, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 26, steel);
    for by in (y0 + 3..y0 + 26).step_by(6) {
        for bx in (x0 + 3..x0 + w - 8).step_by(8) {
            r.stroke_rect_px(bx, by, 7, 5, shade(steel, -40));
            r.set_px(bx + 3, by + 2, [214, 172, 72, 255]);
        }
    }
}

/// Brass posts with a red velvet rope between them, for the queue to the tellers.
pub(super) fn velvet_rope(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    let posts: Vec<isize> = (0..=tw).step_by(2).map(|i| tx * 16 + i * 16).collect();
    for pair in posts.windows(2) {
        let (a, b) = (pair[0] + 2, pair[1] + 2);
        let mid = (a + b) / 2;
        for x in a..=b {
            let sag = 4 - ((x - mid).abs() * 4 / ((b - a) / 2).max(1));
            r.rect_px(x, y0 + 4 + sag, 1, 2, [168, 32, 44, 255]);
        }
    }
    for &px in &posts {
        r.tint_rect_px(px, y0 + 14, 6, 2, [16, 10, 8, 60]);
        r.rect_px(px, y0, 5, 15, OUT);
        r.rect_px(px + 1, y0 + 1, 3, 13, [214, 172, 72, 255]);
        r.rect_px(px - 1, y0 + 12, 7, 3, OUT);
    }
}
