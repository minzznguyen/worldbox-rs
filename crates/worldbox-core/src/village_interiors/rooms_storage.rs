//! Stowaway Storage (`village::storage`): Lou's counter, with sixty lockers down the aisles either side.

use super::canvas::{shade, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::town_shops::shell;
use crate::village::storage::{COUNTER_TILES, RENTS_BOARD, ROWS};
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

const ORANGE: Rgba = [234, 122, 44, 255];
const TEAL: Rgba = [47, 132, 128, 255];
const CARD: Rgba = [200, 147, 90, 255];

pub(super) const STORAGE_SPOTS: Spots = [
    (0.15, 0.20, "Trying to remember which locker it was"),
    (0.50, 0.52, "Taping up a box that won't stay taped"),
    (0.85, 0.38, "Listening at the door of number 12"),
    (0.15, 0.92, "Looking for a light switch"),
    (0.62, 0.86, "Seeing how many boxes fit on the hand truck"),
];

/// A row of six lockers with roll-up doors, numbered from `first`.
fn lockers(r: &mut HiResRoom, (tx, ty, tw): (isize, isize, isize), first: usize, col: Rgba) {
    r.mark_tiles(tx, ty, tw, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16, tw * 16);
    r.tint_rect_px(x0 + 3, y0 + 48, w - 2, 5, [16, 10, 8, 70]);
    r.rect_px(x0, y0 - 6, w, 54, OUT);
    r.rect_px(x0 + 2, y0 - 4, w - 4, 7, shade(STEEL, 16));
    r.rect_px(x0 + 2, y0 + 3, w - 4, 43, shade(STEEL, -30));
    for k in 0..6isize {
        let (x, no) = (x0 + 3 + k * w / 6, first + k as usize);
        let dw = w / 6 - 5;
        r.rect_px(x, y0 + 5, dw, 41, OUT);
        // (Number 12's never quite shut.)
        let down = if no == 12 { 31 } else { 38 };
        for y in 0..down {
            let c = match y % 6 {
                0 => shade(col, 26),
                5 => shade(col, -34),
                _ => col,
            };
            r.rect_px(x + 1, y0 + 6 + y, dw - 2, 1, c);
        }
        if no == 12 {
            for e in [0, 7] {
                r.rect_px(x + 16 + e, y0 + 40, 3, 2, [255, 226, 90, 255]);
            }
        }
        let mid = x + dw / 2;
        r.rect_px(mid - 11, y0 + 11, 22, 13, OUT);
        r.rect_px(mid - 10, y0 + 12, 20, 11, WHITE);
        words(r, mid, y0 + 14, &no.to_string(), 1, DARK);
        // A handle, and a padlock on the hasp
        r.rect_px(mid - 7, y0 + down, 14, 3, OUT);
        r.rect_px(mid - 6, y0 + down, 12, 1, STEEL);
        r.rect_px(x + dw - 10, y0 + 28, 6, 7, OUT);
        r.rect_px(x + dw - 9, y0 + 30, 4, 4, GOLD);
    }
}

/// Every key there is, on its hook.
fn key_wall(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16 - 12, tw * 16);
    r.rect_px(x0, y0, w, 44, OUT);
    r.rect_px(x0 + 2, y0 + 2, w - 4, 40, WALNUT);
    r.rect_px(x0 + 5, y0 + 5, w - 10, 34, [226, 206, 166, 255]);
    for row in 0..3isize {
        for k in 0..(w - 16) / 11 {
            let (x, y) = (x0 + 9 + k * 11, y0 + 7 + row * 11);
            r.rect_px(x, y, 4, 1, DARK);
            // (Some of them are out.)
            if (k * 7 + row * 5) % 6 == 0 {
                continue;
            }
            let c = [GOLD, STEEL, GOLD_DK][((k + row * 2) % 3) as usize];
            r.rect_px(x, y + 1, 4, 3, c);
            r.rect_px(x + 1, y + 4, 2, 4, c);
            r.rect_px(x + 3, y + 6, 1, 1, c);
            r.rect_px(x - 1, y + 1, 1, 3, [ORANGE, TEAL, RED][((k * 3 + row) % 3) as usize]);
        }
    }
}

/// Lou's counter: the till, a bell, the camera screens, and the board with the rents on it.
fn counter(r: &mut HiResRoom) {
    let (tx, ty, tw) = COUNTER_TILES;
    service_counter_h(r, tx, ty, tw, [226, 206, 166, 255], TEAL, ORANGE);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    cash_register(r, tx + 1, ty);
    // A brass bell, and a row of padlocks for sale
    r.ellipse_px((33 * 16 + 14) as f32, (y0 + 8) as f32, 7.0, 3.5, OUT);
    r.ellipse_px((33 * 16 + 14) as f32, (y0 + 5) as f32, 5.5, 4.5, GOLD);
    r.rect_px(33 * 16 + 13, y0 - 1, 2, 2, GOLD_DK);
    // The screens
    let sx = 47 * 16 + 4;
    r.rect_px(sx, y0 - 14, 38, 26, OUT);
    for k in 0..2isize {
        r.rect_px(sx + 2 + k * 18, y0 - 12, 16, 20, [58, 92, 88, 255]);
        for y in 0..5isize {
            r.rect_px(sx + 2 + k * 18, y0 - 11 + y * 4, 16, 1, [84, 128, 120, 255]);
        }
        r.rect_px(sx + 5 + k * 18, y0 - 6, 10, 9, [130, 178, 160, 255]);
    }
    // The rents
    let (x, y, w, h) = RENTS_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 5, x + w - 9] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, ORANGE);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [40, 58, 54, 255]);
    words(r, x + w / 2, y + 6, "RENTS", 2, CREAM);
    for k in 0..3isize {
        let ly = y + 21 + k * 4;
        r.rect_px(x + 7, ly, [14, 20, 26][k as usize], 2, [190, 214, 206, 255]);
        r.rect_px(x + w - 16, ly, 9, 2, [255, 226, 130, 255]);
    }
}

/// A cardboard box, taped up, with its foot at `(x, y)`.
fn carton(r: &mut HiResRoom, x: isize, y: isize, w: isize, h: isize) {
    r.rect_px(x, y - h, w, h, OUT);
    r.rect_px(x + 1, y - h + 1, w - 2, h - 2, CARD);
    r.rect_px(x + 1, y - h + 1, w - 2, 4, shade(CARD, 24));
    r.rect_px(x + w / 2 - 2, y - h + 1, 4, h - 2, shade(CARD, 40));
    r.rect_px(x + 3, y - 6, 6, 3, shade(CARD, -50));
}

/// A stack of them, three tiles by two.
fn cartons(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, (ty + 2) * 16);
    r.tint_rect_px(x + 2, y - 2, 46, 5, [16, 10, 8, 70]);
    carton(r, x + 6, y - 20, 20, 16);
    carton(r, x + 28, y - 16, 16, 13);
    carton(r, x + 1, y, 25, 21);
    carton(r, x + 25, y, 22, 17);
}

/// A hand truck with a load on it.
fn hand_truck(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, (ty + 2) * 16);
    r.tint_rect_px(x + 2, y - 2, 30, 5, [16, 10, 8, 70]);
    for k in [4, 24] {
        r.rect_px(x + k, y - 52, 4, 50, OUT);
        r.rect_px(x + k + 1, y - 51, 2, 48, RED);
    }
    r.rect_px(x + 4, y - 54, 24, 4, OUT);
    r.rect_px(x + 5, y - 53, 22, 2, RED);
    carton(r, x + 3, y - 4, 26, 20);
    carton(r, x + 6, y - 24, 20, 14);
    for k in [2, 24] {
        r.ellipse_px((x + k + 3) as f32, (y - 3) as f32, 4.0, 4.0, OUT);
        r.ellipse_px((x + k + 3) as f32, (y - 3) as f32, 1.5, 1.5, STEEL);
    }
}

pub(super) fn build_storage(render: bool) -> HiResRoom {
    let pal = walls([236, 226, 202, 255], TEAL, ORANGE, [92, 88, 84, 255]);
    let concrete = slabs([168, 164, 156, 255]);
    let mut r = shell(render, &pal, concrete);
    r.fill_floor(25, 2, 30, 47, tiles([238, 230, 210, 255], [204, 214, 206, 255])); // The office
    r.fill_floor(37, 14, 6, 35, carpet(TEAL, ORANGE));
    for x in [23, 56] {
        r.draw_v_partition(x, 2, 49, &pal);
        for y in [8, 17, 26, 35, 44] {
            r.carve_v_doorway(x, y, 4, concrete, &pal);
        }
    }
    for (k, &row) in ROWS.iter().enumerate() {
        lockers(&mut r, row, k * 6 + 1, [ORANGE, TEAL][k % 2]);
    }

    // The office: keys from end to end behind the counter
    sign(&mut r, 640, 4, "STOWAWAY STORAGE", 2, TEAL, ORANGE, CREAM);
    key_wall(&mut r, 32, 4, 16);
    shelf(&mut r, 26, 4, 5, OAK, Goods::Files, 5);
    shelf(&mut r, 49, 4, 5, OAK, Goods::Boxes, 2);
    counter(&mut r);
    for x in [36, 44] {
        hanging_lamp(&mut r, x * 16, 18 * 16, ORANGE);
    }
    // Boxes, tape and blankets for sale down one side, somewhere to wait down the other
    sign(&mut r, 460, 8, "NO TROLLS AFTER DARK", 1, DARK, ORANGE, ORANGE);
    shelf(&mut r, 26, 20, 9, OAK, Goods::Boxes, 7);
    shelf(&mut r, 26, 27, 9, OAK, Goods::Cloth, 3);
    shelf(&mut r, 26, 34, 9, OAK, Goods::Tins, 11);
    cartons(&mut r, 26, 40);
    cartons(&mut r, 30, 45);
    sofa_h(&mut r, 46, 21, 7, ORANGE, shade(ORANGE, 28), shade(ORANGE, -34), DARK);
    round_table(&mut r, 47, 27, OAK, TEAL, Laid::Coffee);
    hand_truck(&mut r, 45, 38);
    hand_truck(&mut r, 51, 37);
    cartons(&mut r, 51, 43);
    potted_plant(&mut r, 26, 15, true);
    potted_plant(&mut r, 52, 15, true);
    r
}
