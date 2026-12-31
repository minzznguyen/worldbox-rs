//! The Gun Shop, five rooms at `80x50` tiles (`1280x800` px), and the counter of the Loggers Bar
//! (the rest of the bar, and the other shops, are in `town_shops`).

use super::canvas::{shade, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;
use crate::world::CellState;

/// The bar's counter and what stands on it.
pub(super) fn bar_counter(r: &mut HiResRoom, trim: [u8; 4]) {
    service_counter_h(r, 5, 9, 24, [156, 88, 48, 255], [90, 50, 28, 255], trim);
    beer_tap_tower(r, 10, 9);
    beer_tap_tower(r, 17, 9);
    beer_tap_tower(r, 24, 9);
    cash_register(r, 27, 9);
    menu_board(r);
}

/// Larry's menu, chalked up on a board on the counter.
fn menu_board(r: &mut HiResRoom) {
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = crate::village::bar::MENU_BOARD;
    let (wood, wood_hi) = ([176, 118, 62, 255], [214, 158, 92, 255]);
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 4, x + w - 8] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, wood);
    r.hline_px(x + 1, x + w - 2, y + 1, wood_hi);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [30, 44, 40, 255]);
    r.stroke_rect_px(x + 3, y + 3, w - 6, h - 6, [20, 30, 28, 255]);
    let (dots, tw) = crate::village::sign_dots("MENU");
    for (dx, dy) in dots {
        r.rect_px(x + (w - tw * 2) / 2 + dx * 2, y + 6 + dy * 2, 2, 2, [250, 246, 226, 255]);
    }
    for (i, col) in [[255, 208, 98, 255], [198, 226, 214, 255], [240, 154, 140, 255]].into_iter().enumerate() {
        let ly = y + 19 + i as isize * 3;
        r.hline_px(x + 7, x + 22 + (i as isize * 5) % 7, ly, col);
        r.hline_px(x + w - 12, x + w - 8, ly, [250, 246, 226, 255]);
    }
}

pub(super) const GUN_SHOP_SPOTS: [(f32, f32, &str); 5] = [
    (0.15, 0.41, "Lining up a shot at the range"),
    (0.45, 0.24, "Browsing at the gun counter"),
    (0.86, 0.27, "Watching a rifle get fixed at the workbench"),
    (0.14, 0.76, "Trying on armour in the armoury"),
    (0.85, 0.72, "Swapping hunting stories by the fire"),
];

const GUN_TRIM: [u8; 4] = [226, 118, 44, 255];
const STEEL: [u8; 4] = [104, 114, 126, 255];
const STEEL_HI: [u8; 4] = [168, 180, 192, 255];
const STEEL_DK: [u8; 4] = [58, 66, 76, 255];

/// Pastes a little picture into the room, with a soft shadow behind it.
fn stamp(r: &mut HiResRoom, x: isize, y: isize, art: &crate::pixel_art::PixelArt, shadow: bool) {
    if !r.render_pixels {
        return;
    }
    let at = |i: usize| (x + (i % art.width) as isize, y + (i / art.width) as isize);
    if shadow {
        for (i, _) in art.pixels.iter().enumerate().filter(|(_, p)| p[3] > 0) {
            let (px, py) = at(i);
            r.tint_rect_px(px + 1, py + 2, 1, 1, [14, 8, 6, 60]);
        }
    }
    for (i, p) in art.pixels.iter().enumerate().filter(|(_, p)| p[3] > 0) {
        let (px, py) = at(i);
        r.set_px(px, py, *p);
    }
}

fn gear(r: &mut HiResRoom, x: isize, y: isize, name: &str) {
    if r.render_pixels {
        stamp(r, x, y, &crate::village::gun_shop::gear_pixels(name), true);
    }
}

/// A long gun on its two pegs, 46 x 16.
fn hung_gun(r: &mut HiResRoom, x: isize, y: isize, n: usize) {
    if !r.render_pixels {
        return;
    }
    stamp(r, x, y, crate::village::gun_shop::wall_gun(n), true);
    for px in [x + 11, x + 31] {
        r.rect_px(px, y + 10, 2, 3, [236, 196, 104, 255]);
        r.set_px(px, y + 12, OUT);
    }
}

fn words(r: &mut HiResRoom, cx: isize, y: isize, s: &str, k: isize, col: [u8; 4]) {
    let (dots, w) = crate::village::sign_dots(s);
    for (dx, dy) in dots {
        r.rect_px(cx - w * k / 2 + dx * k, y + dy * k, k, k, col);
    }
}

/// A slatted board for hanging things on, framed in wood.
fn slat_wall(r: &mut HiResRoom, x: isize, y: isize, w: isize, h: isize, wood: [u8; 4]) {
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, [150, 96, 52, 255]);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, wood);
    for sy in (y + 7..y + h - 4).step_by(6) {
        r.hline_px(x + 3, x + w - 4, sy, shade(wood, -20));
        r.hline_px(x + 3, x + w - 4, sy + 1, shade(wood, 9));
    }
    r.hline_px(x + 1, x + w - 2, y + 1, [196, 138, 82, 255]);
    r.tint_rect_px(x + 2, y + h, w - 2, 5, [16, 10, 8, 80]);
}

/// The wall of guns behind the counter, with the shop's name over it in lights.
fn gun_wall(r: &mut HiResRoom) {
    let (x, y, w, h) = crate::village::gun_shop::GUN_WALL;
    r.mark_tiles(x / 16, 2, w / 16 + 1, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    slat_wall(r, x, y, w, h, [92, 66, 46, 255]);
    let mid = x + w / 2;
    // Lamps throwing light down it
    for lx in (x + 40..x + w - 30).step_by(80) {
        for i in 0..18 {
            r.tint_rect_px(lx - 6 - i, y + 4 + i * 2, 12 + i * 2, 2, [255, 214, 140, 26 - i as u8]);
        }
        r.rect_px(lx - 7, y + 1, 14, 3, OUT);
        r.rect_px(lx - 6, y + 1, 12, 2, [250, 226, 150, 255]);
    }
    // The sign
    let (sw, sh) = (150, 34);
    let (sx, sy) = (mid - sw / 2, y + 5);
    r.tint_rect_px(sx - 6, sy - 4, sw + 12, sh + 10, [255, 120, 50, 34]);
    r.rect_px(sx, sy, sw, sh, OUT);
    r.rect_px(sx + 2, sy + 2, sw - 4, sh - 4, [38, 44, 36, 255]);
    r.stroke_rect_px(sx + 3, sy + 3, sw - 6, sh - 6, GUN_TRIM);
    words(r, mid, sy + 6, "HILLBILLY HARRY", 1, [255, 224, 140, 255]);
    words(r, mid, sy + 14, "GUNS", 3, [255, 96, 52, 255]);
    words(r, mid - 1, sy + 13, "GUNS", 3, [255, 206, 150, 255]);
    for bx in [sx + 14, sx + sw - 34] {
        r.rect_px(bx, sy + 19, 20, 2, GUN_TRIM);
        r.rect_px(bx + 4, sy + 23, 12, 2, GUN_TRIM);
    }
    // Four rows of long guns, and handguns on their pegs at the ends and under the sign
    let mut n = 0;
    for row in 0..4 {
        let gy = y + 6 + row * 17;
        for side in 0..2 {
            for col in 0..4 {
                let gx = if side == 0 { x + 10 + col * 48 } else { x + w - 56 - col * 48 };
                hung_gun(r, gx, gy, n * 5 + row as usize);
                n += 1;
            }
        }
    }
    let pegs = ["Six-Shot Revolver", "Deputy's Pistol", "Dry Gulch Peacekeeper", "Pocket Derringer", "Six-Shot Revolver", "Deputy's Pistol"];
    for (i, name) in pegs.into_iter().enumerate() {
        gear(r, mid - 73 + i as isize * 25, y + 40, name);
    }
    r.rect_px(mid - 74, y + 62, 148, 11, [58, 40, 28, 255]);
    for i in 0..14 {
        let col = [[196, 58, 44, 255], [226, 178, 62, 255], [70, 112, 78, 255], [58, 92, 138, 255]][i % 4];
        let bx = mid - 72 + i as isize * 10 + (i as isize / 7) * 2;
        r.rect_px(bx, y + 63, 9, 9, OUT);
        r.rect_px(bx + 1, y + 64, 7, 7, col);
        r.rect_px(bx + 2, y + 66, 5, 2, [246, 236, 208, 255]);
    }
}

/// Harry's counter, glass-topped with handguns lying in it, and what stands on it.
fn gun_counter(r: &mut HiResRoom) {
    let (tx, ty, tw) = crate::village::gun_shop::COUNTER_TILES;
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16 + 1, tw * 16);
    r.tint_rect_px(x0 + 2, y0 + 30, w, 7, [16, 10, 8, 70]);
    r.rect_px(x0, y0, w, 31, OUT);
    // Wooden ends and top edge
    r.rect_px(x0 + 1, y0 + 1, w - 2, 29, [128, 78, 42, 255]);
    r.hline_px(x0 + 1, x0 + w - 2, y0 + 1, [186, 126, 74, 255]);
    // Glass panes of 3 tiles, each with something in it
    let inside = ["Dry Gulch Peacekeeper", "Trail Knife", "Deputy's Pistol", "Six-Shot Revolver", "Pocket Derringer"];
    let mut i = 0;
    let mut px = x0 + 5;
    while px + 46 <= x0 + w - 4 {
        let velvet = if i % 2 == 0 { [112, 28, 34, 255] } else { [34, 58, 50, 255] };
        r.rect_px(px, y0 + 3, 45, 16, OUT);
        r.rect_px(px + 1, y0 + 4, 43, 14, velvet);
        for k in 0..2 {
            let art = crate::village::gun_shop::gear_pixels(inside[(i + k) % inside.len()]);
            // (They're 24 tall, with the gun in the upper part: what doesn't fit is cut off.)
            for (j, p) in art.pixels.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                let (ax, ay) = ((j % 24) as isize, (j / 24) as isize * 7 / 10);
                if ay < 13 {
                    r.set_px(px + 1 + k as isize * 21 + ax * 9 / 10, y0 + 4 + ay, *p);
                }
            }
        }
        // The shine on the glass
        r.tint_rect_px(px + 1, y0 + 4, 43, 3, [220, 244, 255, 60]);
        for s in 0..7 {
            r.tint_rect_px(px + 30 + s, y0 + 10 - s, 3, 1, [240, 250, 255, 110]);
        }
        // Boxes of cartridges behind the lower pane
        r.rect_px(px, y0 + 20, 45, 9, [38, 28, 24, 255]);
        for b in 0..6 {
            let col = [[196, 58, 44, 255], [226, 178, 62, 255], [70, 112, 78, 255], [58, 92, 138, 255], [214, 206, 184, 255]][(b + i * 2) % 5];
            r.rect_px(px + 2 + b as isize * 7, y0 + 22, 6, 6, col);
            r.hline_px(px + 3 + b as isize * 7, px + 6 + b as isize * 7, y0 + 24, [250, 240, 212, 255]);
        }
        r.tint_rect_px(px, y0 + 20, 45, 2, [210, 236, 250, 90]);
        px += 47;
        i += 1;
    }
    r.hline_px(x0 + 1, x0 + w - 2, y0 + 19, [212, 160, 72, 255]);
    r.hline_px(x0 + 1, x0 + w - 2, y0 + 29, [74, 44, 26, 255]);

    // On it: a rifle on a cleaning mat, a tin of oil, the till, a bell and a jar of jerky
    r.rect_px(33 * 16 - 4, y0 + 1, 58, 15, [44, 74, 62, 255]);
    r.stroke_rect_px(33 * 16 - 4, y0 + 1, 58, 15, [26, 44, 38, 255]);
    stamp(r, 33 * 16 + 2, y0 + 1, crate::village::gun_shop::wall_gun(2), true);
    r.rect_px(33 * 16 + 58, y0 - 4, 6, 10, OUT);
    r.rect_px(33 * 16 + 59, y0 - 3, 4, 8, [204, 62, 44, 255]);
    r.rect_px(33 * 16 + 59, y0 - 1, 4, 2, [250, 240, 212, 255]);
    let till = crate::village::gun_shop::TILL * 16 - 4;
    r.rect_px(till, y0 - 12, 26, 20, OUT);
    r.rect_px(till + 1, y0 - 11, 24, 18, [206, 162, 74, 255]);
    r.hline_px(till + 1, till + 24, y0 - 11, [250, 220, 134, 255]);
    r.rect_px(till + 4, y0 - 9, 18, 6, [40, 52, 46, 255]);
    r.rect_px(till + 7, y0 - 7, 12, 2, [130, 236, 160, 255]);
    for k in 0..8 {
        r.rect_px(till + 4 + (k % 4) * 5, y0 - 1 + (k / 4) * 4, 3, 2, [250, 240, 212, 255]);
    }
    let jar = 45 * 16;
    r.rect_px(jar, y0 - 9, 14, 17, OUT);
    r.rect_px(jar + 1, y0 - 6, 12, 13, [206, 226, 230, 255]);
    r.rect_px(jar + 2, y0 - 3, 10, 9, [150, 62, 36, 255]);
    for k in 0..4 {
        r.vline_px(jar + 3 + k * 2, y0 - 3 + k % 2, y0 + 4, [198, 100, 60, 255]);
    }
    r.rect_px(jar, y0 - 10, 14, 4, [196, 58, 44, 255]);
    let bell = 26 * 16;
    r.ellipse_px((bell + 5) as f32, (y0 + 6) as f32, 6.0, 5.0, OUT);
    r.ellipse_px((bell + 5) as f32, (y0 + 6) as f32, 5.0, 4.0, [232, 186, 74, 255]);
    r.rect_px(bell + 3, y0 + 3, 2, 2, [255, 240, 178, 255]);
    r.rect_px(bell + 4, y0, 3, 2, OUT);
    price_board(r);
}

/// The price board, standing on the counter to be read (`gun_shop::PRICE_BOARD`).
fn price_board(r: &mut HiResRoom) {
    let (x, y, w, h) = crate::village::gun_shop::PRICE_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 4, x + w - 8] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, [150, 156, 164, 255]);
    r.hline_px(x + 1, x + w - 2, y + 1, [214, 220, 228, 255]);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [196, 62, 36, 255]);
    r.stroke_rect_px(x + 3, y + 3, w - 6, h - 6, [128, 34, 20, 255]);
    words(r, x + w / 2, y + 6, "PRICES", 1, [255, 246, 222, 255]);
    r.hline_px(x + 7, x + w - 8, y + 13, [255, 206, 120, 255]);
    for (i, len) in [16, 21, 13, 18].into_iter().enumerate() {
        let ly = y + 16 + i as isize * 3;
        r.hline_px(x + 7, x + 7 + len, ly, [255, 226, 190, 255]);
        r.hline_px(x + w - 13, x + w - 8, ly, [255, 246, 222, 255]);
    }
}

/// A floor rack with rifles stood up in it, `tw` tiles long.
fn rifle_rack(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty + 1, tw, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16 + 1, ty * 16 - 10, tw * 16 - 2);
    r.tint_rect_px(x0 + 2, y0 + 40, w, 6, [16, 10, 8, 70]);
    r.rect_px(x0, y0 + 31, w, 11, OUT);
    r.rect_px(x0 + 1, y0 + 32, w - 2, 9, [122, 74, 40, 255]);
    r.hline_px(x0 + 1, x0 + w - 2, y0 + 32, [178, 118, 68, 255]);
    r.rect_px(x0, y0 + 12, w, 5, OUT);
    r.rect_px(x0 + 1, y0 + 13, w - 2, 3, [146, 92, 50, 255]);
    for post in [x0, x0 + w - 4] {
        r.rect_px(post, y0 + 8, 4, 28, OUT);
        r.rect_px(post + 1, y0 + 9, 2, 26, [150, 96, 52, 255]);
    }
    for (i, gx) in (x0 + 7..x0 + w - 9).step_by(9).enumerate() {
        let wood = [[150, 88, 46, 255], [124, 50, 32, 255], [182, 126, 62, 255], [54, 60, 68, 255], [92, 100, 58, 255]][(i * 3 + seed) % 5];
        // Barrel, action, and the butt in the bottom of the rack
        r.rect_px(gx + 1, y0 - 2, 4, 20, OUT);
        r.rect_px(gx + 2, y0 - 1, 2, 19, STEEL);
        r.vline_px(gx + 2, y0 - 1, y0 + 16, STEEL_HI);
        r.rect_px(gx + 1, y0 + 6, 4, 8, wood);
        r.vline_px(gx + 1, y0 + 6, y0 + 13, shade(wood, 34));
        r.rect_px(gx, y0 + 16, 6, 8, OUT);
        r.rect_px(gx + 1, y0 + 17, 4, 6, if (i + seed) % 4 == 0 { [214, 162, 62, 255] } else { STEEL_DK });
        r.rect_px(gx - 1, y0 + 23, 8, 12, OUT);
        r.rect_px(gx, y0 + 23, 6, 11, wood);
        r.vline_px(gx, y0 + 23, y0 + 33, shade(wood, 34));
        r.vline_px(gx + 5, y0 + 23, y0 + 33, shade(wood, -26));
    }
    r.rect_px(x0 + w / 2 - 13, y0 + 34, 26, 7, [40, 46, 38, 255]);
    r.hline_px(x0 + w / 2 - 9, x0 + w / 2 + 8, y0 + 37, [250, 224, 150, 255]);
}

/// A glass case on legs, with these laid out in it.
fn gun_case(r: &mut HiResRoom, tx: isize, ty: isize, things: &[&str]) {
    let tw = (things.len() as isize * 26 + 8 + 15) / 16;
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16 - 4, tw * 16);
    r.tint_rect_px(x0 + 2, y0 + 34, w, 6, [16, 10, 8, 70]);
    r.rect_px(x0, y0, w, 36, OUT);
    r.rect_px(x0 + 1, y0 + 1, w - 2, 34, [128, 78, 42, 255]);
    r.hline_px(x0 + 1, x0 + w - 2, y0 + 1, [186, 126, 74, 255]);
    r.rect_px(x0 + 3, y0 + 3, w - 6, 24, OUT);
    r.rect_px(x0 + 4, y0 + 4, w - 8, 22, [108, 28, 36, 255]);
    r.stroke_rect_px(x0 + 5, y0 + 5, w - 10, 20, [142, 46, 52, 255]);
    let gap = (w - 8) / things.len() as isize;
    for (i, name) in things.iter().enumerate() {
        gear(r, x0 + 4 + gap * i as isize + (gap - 24) / 2, y0 + 3, name);
    }
    for s in 0..12 {
        r.tint_rect_px(x0 + w - 24 + s, y0 + 16 - s, 4, 1, [240, 250, 255, 90]);
    }
    r.tint_rect_px(x0 + 4, y0 + 4, w - 8, 3, [220, 244, 255, 54]);
    r.rect_px(x0 + 3, y0 + 29, w - 6, 4, [92, 54, 30, 255]);
    r.hline_px(x0 + 3, x0 + w - 4, y0 + 28, GUN_TRIM);
}

/// A dummy in a suit of something: its vest or coat, and what's on its head.
fn armour_dummy(r: &mut HiResRoom, tx: isize, ty: isize, body: &str, head: &str) {
    r.mark_tiles(tx, ty + 1, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0) = (tx * 16 + 2, ty * 16 - 14);
    r.tint_rect_px(x0 + 1, y0 + 42, 28, 6, [16, 10, 8, 80]);
    r.ellipse_px((x0 + 14) as f32, (y0 + 44) as f32, 11.0, 4.0, OUT);
    r.ellipse_px((x0 + 14) as f32, (y0 + 43) as f32, 9.5, 3.0, [112, 70, 40, 255]);
    r.rect_px(x0 + 12, y0 + 30, 4, 13, OUT);
    r.rect_px(x0 + 13, y0 + 30, 2, 13, [186, 126, 74, 255]);
    // The dummy's own head and neck, in cloth
    r.rect_px(x0 + 11, y0 + 12, 6, 8, [178, 152, 116, 255]);
    r.ellipse_px((x0 + 14) as f32, (y0 + 9) as f32, 6.5, 7.5, OUT);
    r.ellipse_px((x0 + 14) as f32, (y0 + 9) as f32, 5.5, 6.5, [206, 182, 142, 255]);
    gear(r, x0 + 2, y0 + 14, body);
    if !head.is_empty() {
        gear(r, x0 + 2, y0 - 9, head);
    }
}

/// Boxes of cartridges stacked up on a barrel.
fn ammo_stack(r: &mut HiResRoom, tx: isize, ty: isize, seed: usize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y0) = (tx * 16 + 16, ty * 16);
    r.tint_rect_px(cx - 14, y0 + 28, 30, 6, [16, 10, 8, 80]);
    r.round_rect_px(cx - 14, y0 + 6, 28, 26, 4, OUT);
    r.round_rect_px(cx - 13, y0 + 7, 26, 24, 4, [140, 88, 48, 255]);
    for y in [y0 + 14, y0 + 25] {
        r.rect_px(cx - 13, y, 26, 2, STEEL_DK);
    }
    for x in [cx - 7, cx, cx + 7] {
        r.vline_px(x, y0 + 9, y0 + 30, [108, 66, 34, 255]);
    }
    for (row, n) in [(0, 3), (1, 2), (2, 1)] {
        for i in 0..n {
            let col = [[196, 58, 44, 255], [226, 178, 62, 255], [70, 112, 78, 255], [58, 92, 138, 255]][(i as usize + row as usize * 2 + seed) % 4];
            let (x, y) = (cx - n * 5 + i * 10, y0 + 2 - row * 7);
            r.rect_px(x, y, 10, 8, OUT);
            r.rect_px(x + 1, y + 1, 8, 6, col);
            r.hline_px(x + 1, x + 8, y + 1, shade(col, 34));
            r.rect_px(x + 2, y + 3, 6, 2, [250, 240, 212, 255]);
        }
    }
}

/// A deer's head on a shield of wood.
fn deer_head(r: &mut HiResRoom, cx: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(cx as f32, (y + 17) as f32, 9.0, 11.0, OUT);
    r.ellipse_px(cx as f32, (y + 17) as f32, 8.0, 10.0, [112, 66, 36, 255]);
    let horn = [232, 214, 176, 255];
    for s in [-1isize, 1] {
        for (i, (dx, dy)) in [(3, 8), (5, 6), (7, 4), (9, 2), (11, 0), (12, -2)].into_iter().enumerate() {
            r.rect_px(cx + s * dx - 1, y + dy - 1, 4, 4, OUT);
            r.rect_px(cx + s * dx, y + dy, 2, 2, horn);
            if i % 2 == 1 {
                r.rect_px(cx + s * (dx - 1), y + dy - 5, 2, 5, horn);
            }
        }
        r.rect_px(cx + s * 7 - 2, y + 10, 5, 3, [150, 102, 62, 255]);
    }
    r.ellipse_px(cx as f32, (y + 15) as f32, 6.0, 8.0, OUT);
    r.ellipse_px(cx as f32, (y + 15) as f32, 5.0, 7.0, [166, 114, 70, 255]);
    r.rect_px(cx - 2, y + 18, 5, 5, [218, 190, 150, 255]);
    r.rect_px(cx - 1, y + 20, 3, 2, [34, 24, 22, 255]);
    r.rect_px(cx - 4, y + 13, 2, 2, [24, 18, 18, 255]);
    r.rect_px(cx + 3, y + 13, 2, 2, [24, 18, 18, 255]);
}

/// A paper target on its string at the end of a lane, shot at a good deal.
fn target(r: &mut HiResRoom, cx: isize, y: isize, man: bool, seed: usize) {
    if !r.render_pixels {
        return;
    }
    r.vline_px(cx - 10, y - 8, y, [210, 214, 220, 255]);
    r.vline_px(cx + 10, y - 8, y, [210, 214, 220, 255]);
    r.tint_rect_px(cx - 15, y + 2, 34, 42, [12, 10, 10, 60]);
    r.rect_px(cx - 17, y, 34, 42, OUT);
    r.rect_px(cx - 16, y + 1, 32, 40, [244, 238, 220, 255]);
    let c = (cx as f32 - 0.5, (y + 21) as f32);
    if man {
        let ink = [46, 48, 56, 255];
        r.ellipse_px(c.0, c.1 - 11.0, 5.5, 6.5, ink);
        r.round_rect_px(cx - 12, y + 16, 24, 24, 6, ink);
        r.ellipse_px(c.0, c.1 + 5.0, 6.0, 6.0, [244, 238, 220, 255]);
        r.ellipse_px(c.0, c.1 + 5.0, 4.5, 4.5, ink);
        r.ellipse_px(c.0, c.1 + 5.0, 2.0, 2.0, [214, 60, 44, 255]);
    } else {
        for (rad, col) in [(14.0, [46, 48, 56, 255]), (11.0, [244, 238, 220, 255]), (8.0, [72, 132, 196, 255]), (5.5, [214, 60, 44, 255]), (2.5, [250, 212, 74, 255])] {
            r.ellipse_px(c.0, c.1, rad, rad, col);
        }
    }
    for i in 0..7usize {
        let h = (i * 37 + seed * 53) % 97;
        let (dx, dy) = ((h % 21) as isize - 10, ((h * 7) % 25) as isize - 12);
        r.rect_px(cx + dx, y + 21 + dy, 2, 2, [20, 16, 16, 255]);
    }
}

pub(super) fn build_gun_shop(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [28, 24, 20, 255],
        wall_top: [62, 72, 46, 255],
        plaster: [150, 104, 64, 255],
        plaster_hi: [184, 134, 88, 255],
        wainscot_top: [170, 116, 66, 255],
        wainscot_mid: [94, 62, 36, 255],
        wainscot_dk: [58, 38, 22, 255],
        trim: GUN_TRIM,
        mat_main: [78, 92, 58, 255],
        mat_trim: [226, 124, 48, 255],
    };
    let pine = FloorStyle::Hardwood { a: [136, 102, 68, 255], b: [120, 88, 58, 255], grain: [82, 58, 36, 255] };
    let concrete = FloorStyle::StoneTile { base: [118, 120, 122, 255], hi: [136, 138, 140, 255], lo: [98, 100, 102, 255], grout: [82, 84, 86, 255] };
    let armoury = FloorStyle::StoneTile { base: [92, 90, 94, 255], hi: [112, 110, 114, 255], lo: [72, 70, 74, 255], grout: [54, 52, 56, 255] };
    let deck = FloorStyle::DeckPlanks { a: [150, 104, 64, 255], b: [134, 92, 56, 255], seam: [90, 60, 36, 255] };

    r.build_shell(&pal, pine);
    r.fill_floor(1, 2, 20, 22, concrete); // NW: the range
    r.fill_floor(59, 2, 20, 22, concrete); // NE: the workshop
    r.fill_floor(1, 26, 20, 23, armoury); // SW: the armoury
    r.fill_floor(59, 26, 20, 23, deck); // SE: the trophy den

    // One big shop floor from the front door to the counter, with a room off each corner
    r.draw_h_partition(1, 21, 24, &pal);
    r.draw_h_partition(59, 79, 24, &pal);
    r.draw_v_partition(21, 2, 49, &pal);
    r.draw_v_partition(58, 2, 49, &pal);
    r.carve_v_doorway(21, 18, 5, pine, &pal);
    r.carve_v_doorway(58, 12, 5, concrete, &pal);
    r.carve_v_doorway(21, 34, 5, armoury, &pal);
    r.carve_v_doorway(58, 34, 5, deck, &pal);

    // ── The shop floor ──
    r.fill_floor(22, 5, 36, 4, FloorStyle::Hardwood { a: [104, 72, 46, 255], b: [92, 62, 40, 255], grain: [62, 42, 28, 255] });
    gun_wall(&mut r);
    runner_carpet(&mut r, 38, 13, 4, 32, [122, 44, 36, 255], GUN_TRIM);
    gun_counter(&mut r);
    if render_pixels {
        // The swing gate at the end of the counter
        r.rect_px(55 * 16 + 1, 9 * 16 + 10, 46, 7, OUT);
        r.rect_px(55 * 16 + 2, 9 * 16 + 11, 44, 5, [150, 96, 52, 255]);
        r.hline_px(55 * 16 + 2, 57 * 16 + 13, 9 * 16 + 11, [196, 138, 82, 255]);
        r.rect_px(56 * 16 + 6, 9 * 16 + 12, 4, 3, GUN_TRIM);
    }
    for (x, y, seed) in [(24, 16, 0), (24, 21, 2), (47, 16, 1), (47, 21, 3)] {
        rifle_rack(&mut r, x, y, 9, seed);
    }
    gun_case(&mut r, 24, 27, &["Dry Gulch Peacekeeper", "Six-Shot Revolver", "Deputy's Pistol", "Pocket Derringer"]);
    gun_case(&mut r, 48, 27, &["Trail Knife", "Camp Hatchet", "Cold Crown Crossbow", "Redwood Longbow"]);
    for (x, y, body, head) in [
        (24, 33, "Orange Hunting Vest", "Camo Trucker Cap"),
        (28, 33, "Leather Duster", ""),
        (50, 33, "Bulletproof Vest", "Steel Helmet"),
        (54, 33, "Quarry Plate Armour", "Quarry Hard Hat"),
    ] {
        armour_dummy(&mut r, x, y, body, head);
    }
    rifle_rack(&mut r, 24, 40, 9, 4);
    rifle_rack(&mut r, 47, 40, 9, 2);
    for (x, y, seed) in [(34, 27, 0), (44, 27, 2), (34, 34, 1), (44, 34, 3)] {
        ammo_stack(&mut r, x, y, seed);
    }
    crate_barrel_stack(&mut r, 23, 45);
    crate_barrel_stack(&mut r, 54, 45);

    // ── NW: the shooting range ──
    r.mark_tiles(1, 2, 20, 14, CellState::Occupied);
    if render_pixels {
        // Sandbags at the far end, the lanes, and the targets
        r.rect_px(16, 32, 320, 30, [62, 58, 54, 255]);
        for row in 0..3 {
            for i in 0..17 {
                let (sx, sy) = (16 + i * 19 + (row % 2) * 9, 34 + row * 9);
                if sx + 18 <= 336 {
                    r.round_rect_px(sx, sy, 18, 9, 3, OUT);
                    r.round_rect_px(sx + 1, sy + 1, 16, 7, 3, if (i + row) % 3 == 0 { [190, 164, 112, 255] } else { [172, 146, 98, 255] });
                }
            }
        }
        for lane in 0..4 {
            let lx = 16 + lane * 80;
            r.tint_rect_px(lx + 4, 64, 72, 192, [255, 226, 160, 16]);
            if lane > 0 {
                r.rect_px(lx - 1, 62, 2, 196, [226, 178, 62, 255]);
            }
            target(&mut r, lx + 40, 54, lane % 2 == 1, lane as usize);
            for s in 0..8 {
                r.rect_px(lx + 12 + (s * 23) % 58, 200 + (s * 31) % 48, 3, 1, [232, 186, 74, 255]);
            }
        }
    }
    r.mark_tiles(1, 16, 17, 2, CellState::Occupied);
    if render_pixels {
        // The firing line: a bench with a stall for each lane
        service_counter_h(&mut r, 1, 16, 20, [112, 82, 54, 255], [70, 80, 52, 255], GUN_TRIM);
        for lane in 0..5 {
            let lx = (14 + lane * 80).min(332);
            r.rect_px(lx, 236, 6, 50, OUT);
            r.rect_px(lx + 1, 237, 4, 48, [94, 104, 70, 255]);
            r.vline_px(lx + 1, 237, 284, [134, 146, 104, 255]);
        }
        for lane in 0..4 {
            let lx = 16 + lane * 80;
            gear(&mut r, lx + 30, 252, ["Six-Shot Revolver", "Deputy's Pistol", "Dry Gulch Peacekeeper", "Pocket Derringer"][lane as usize]);
            // Ear muffs
            r.stroke_rect_px(lx + 58, 258, 11, 8, OUT);
            r.rect_px(lx + 56, 262, 5, 7, [214, 60, 44, 255]);
            r.rect_px(lx + 66, 262, 5, 7, [214, 60, 44, 255]);
        }
    }
    r.mark_tiles(18, 16, 3, 2, CellState::Occupied);
    crate_barrel_stack(&mut r, 2, 21);
    if render_pixels {
        words(&mut r, 176, 7, "RANGE", 2, [255, 224, 140, 255]);
    }

    // ── NE: the workshop, with a board of tools and guns in for repair ──
    r.mark_tiles(60, 2, 18, 3, CellState::Occupied);
    if render_pixels {
        slat_wall(&mut r, 60 * 16, 3, 18 * 16, 76, [104, 110, 108, 255]);
        for (i, (gx, gy)) in [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (0, 2), (1, 2)].into_iter().enumerate() {
            hung_gun(&mut r, 60 * 16 + 10 + gx * 52, 11 + gy * 20, i * 5 + 3);
        }
        // Outlined tools
        for i in 0..6 {
            let tx = 60 * 16 + 172 + (i % 3) * 36;
            let ty = 12 + (i / 3) * 32;
            r.rect_px(tx, ty, 5, 24, OUT);
            r.rect_px(tx + 1, ty + 9, 3, 14, [[204, 62, 44, 255], [226, 178, 62, 255], [62, 98, 146, 255]][i as usize % 3]);
            r.rect_px(tx + 1, ty + 1, 3, 8, STEEL_HI);
            r.rect_px(tx - 5, ty, 15, 6, OUT);
            r.rect_px(tx - 4, ty + 1, 13, 4, if i % 2 == 0 { STEEL } else { STEEL_HI });
        }
    }
    r.mark_tiles(61, 8, 14, 2, CellState::Occupied);
    if render_pixels {
        // The bench: a rifle in a vice, a lamp and parts all over
        let (bx, by, bw) = (61 * 16, 8 * 16 - 2, 14 * 16);
        r.tint_rect_px(bx + 2, by + 34, bw, 6, [16, 10, 8, 70]);
        r.rect_px(bx, by, bw, 34, OUT);
        r.rect_px(bx + 1, by + 1, bw - 2, 20, [168, 118, 70, 255]);
        r.hline_px(bx + 1, bx + bw - 2, by + 1, [212, 162, 108, 255]);
        for k in 0..5 {
            r.hline_px(bx + 8 + k * 41, bx + 30 + k * 41, by + 8 + (k * 5) % 9, [142, 96, 54, 255]);
        }
        r.rect_px(bx + 1, by + 22, bw - 2, 11, [106, 68, 38, 255]);
        for k in 0..4 {
            r.rect_px(bx + 6 + k * 54, by + 23, 48, 8, [126, 82, 48, 255]);
            r.rect_px(bx + 27 + k * 54, by + 26, 6, 2, GUN_TRIM);
        }
        r.tint_rect_px(bx + 54, by + 1, 80, 20, [255, 236, 170, 60]);
        stamp(&mut r, bx + 70, by + 3, crate::village::gun_shop::wall_gun(0), true);
        r.rect_px(bx + 84, by + 11, 14, 10, OUT);
        r.rect_px(bx + 85, by + 12, 12, 8, [62, 98, 146, 255]);
        r.rect_px(bx + 87, by + 8, 3, 6, STEEL_HI);
        r.rect_px(bx + 93, by + 8, 3, 6, STEEL_HI);
        gear(&mut r, bx + 14, by - 1, "Dry Gulch Peacekeeper");
        for (i, dx) in [44, 50, 56, 140, 147, 153, 160, 168].into_iter().enumerate() {
            r.rect_px(bx + dx, by + 6 + (i as isize * 5) % 11, 4, 3, if i % 2 == 0 { STEEL_HI } else { [232, 186, 74, 255] });
        }
        gear(&mut r, bx + 184, by - 1, "Deputy's Pistol");
        r.rect_px(bx + 128, by - 14, 3, 18, OUT);
        r.rect_px(bx + 112, by - 18, 22, 8, OUT);
        r.rect_px(bx + 113, by - 17, 20, 5, [70, 126, 82, 255]);
        r.rect_px(bx + 114, by - 12, 18, 2, [255, 244, 190, 255]);
    }
    bar_stool(&mut r, 67, 11, [70, 80, 52, 255]);
    prep_island(&mut r, 62, 18, 8);
    if render_pixels {
        stamp(&mut r, 62 * 16 + 14, 18 * 16, crate::village::gun_shop::wall_gun(3), true);
        stamp(&mut r, 62 * 16 + 70, 18 * 16 + 2, crate::village::gun_shop::wall_gun(7), true);
    }
    locker_bank(&mut r, 72, 18, 6, [92, 96, 102, 255]);
    crate_barrel_stack(&mut r, 76, 13);

    // ── SW: the armoury ──
    r.mark_tiles(2, 26, 18, 1, CellState::Occupied);
    if render_pixels {
        slat_wall(&mut r, 2 * 16, 24 * 16 + 1, 18 * 16, 46, [66, 72, 80, 255]);
        let hung = ["Barrel Lid Shield", "Riot Shield", "Steel Helmet", "Quarry Plate Armour", "Nephilim Skull Helm", "Quarry Plate Armour", "Steel Helmet", "Riot Shield", "Barrel Lid Shield"];
        for (i, name) in hung.into_iter().enumerate() {
            gear(&mut r, 2 * 16 + 11 + i as isize * 30, 24 * 16 + 12, name);
        }
    }
    let suits = [
        ("Quarry Plate Armour", "Steel Helmet"),
        ("Bulletproof Vest", "Quarry Hard Hat"),
        ("Leather Duster", "Camo Trucker Cap"),
        ("Orange Hunting Vest", ""),
        ("Bulletproof Vest", "Steel Helmet"),
        ("Quarry Plate Armour", "Nephilim Skull Helm"),
        ("Orange Hunting Vest", "Camo Trucker Cap"),
        ("Leather Duster", ""),
    ];
    for (i, (body, head)) in suits.into_iter().enumerate() {
        armour_dummy(&mut r, 3 + (i as isize % 4) * 4, 31 + (i as isize / 4) * 12, body, head);
    }
    ornate_rug(&mut r, 5, 35, 11, 5, [120, 44, 36, 255], GUN_TRIM, [150, 62, 48, 255], [236, 214, 170, 255]);
    gun_case(&mut r, 6, 46, &["Trail Knife", "Nephilim Skull Helm", "Camp Hatchet", "Steel Helmet"]);

    // ── SE: the trophy den ──
    fireplace_hearth(&mut r, 66, 24, 6);
    for cx in [61 * 16 + 14, 64 * 16 + 4, 73 * 16 + 14, 76 * 16 + 10] {
        deer_head(&mut r, cx, 24 * 16 + 1);
    }
    ornate_rug(&mut r, 63, 30, 12, 8, [78, 92, 58, 255], GUN_TRIM, [106, 122, 78, 255], [236, 224, 194, 255]);
    if render_pixels {
        hung_gun(&mut r, 68 * 16 - 8, 24 * 16 - 9, 5);
    }
    armchair(&mut r, 62, 31, [122, 62, 38, 255], [156, 88, 56, 255], [82, 40, 26, 255]);
    armchair(&mut r, 74, 31, [122, 62, 38, 255], [156, 88, 56, 255], [82, 40, 26, 255]);
    sofa_h(&mut r, 65, 38, 8, [122, 62, 38, 255], [156, 88, 56, 255], [82, 40, 26, 255], GUN_TRIM);
    bookshelf(&mut r, 60, 45, 7);
    banquet_table(&mut r, 69, 44, 8, 2, [122, 78, 44, 255], [226, 124, 48, 255], false);
    potted_plant(&mut r, 76, 28, true);
    r
}
