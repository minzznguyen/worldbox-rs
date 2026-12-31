//! Mercy Hospital (`village::hospital`): Jojo's desk and the waiting room, a ward of beds down one side,
//! and the treatment room and the dispensary down the other.

use super::canvas::{shade, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::town_shops::shell;
use crate::village::hospital::COUNTER_TILES;
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

const TEAL: Rgba = [58, 154, 148, 255];
const MINT: Rgba = [206, 228, 220, 255];
const SHEET: Rgba = [246, 248, 246, 255];
const BONE: Rgba = [238, 232, 214, 255];
const LIGHT: Rgba = [206, 236, 250, 255];

pub(super) const HOSPITAL_SPOTS: Spots = [
    (0.16, 0.27, "Trying out the button that makes the bed go up"),
    (0.50, 0.56, "Reading a magazine from nine years ago"),
    (0.86, 0.36, "Saying 'aah' to nobody"),
    (0.15, 0.90, "Racing somebody in a wheelchair, and losing"),
    (0.85, 0.88, "Reading what's on all the bottles"),
];

/// Where each bed on the ward is: its left and top, in tiles.
const BEDS: [(isize, isize); 9] = [(3, 5), (9, 5), (15, 5), (3, 17), (9, 17), (15, 17), (3, 29), (9, 29), (15, 29)];

/// A hospital bed, three tiles by five: rails, wheels, a chart on the end, and somebody's head on the pillow
/// if there's anybody in it.
fn ward_bed(r: &mut HiResRoom, (tx, ty): (isize, isize), blanket: Rgba) {
    r.mark_tiles(tx, ty, 3, 5, CellState::Occupied);
    r.seat("bed", tx * 16 + 24, ty * 16 + 24);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16 - 6);
    r.tint_rect_px(x + 3, y + 82, 42, 6, [14, 8, 6, 80]);
    for wx in [x + 2, x + 36] {
        r.rect_px(wx, y + 80, 6, 6, OUT);
        r.rect_px(wx + 2, y + 82, 2, 2, STEEL);
    }
    r.round_rect_px(x, y, 44, 82, 3, OUT);
    r.round_rect_px(x + 2, y + 2, 40, 14, 3, STEEL);
    r.hline_px(x + 4, x + 39, y + 4, shade(STEEL, 40));
    r.rect_px(x + 8, y + 7, 28, 5, shade(STEEL, -40));
    r.rect_px(x + 3, y + 15, 38, 60, shade(SHEET, -14));
    r.round_rect_px(x + 7, y + 16, 30, 15, 4, shade(WHITE, -26));
    r.round_rect_px(x + 8, y + 16, 28, 12, 4, WHITE);
    r.covering(ty + 4, |r| {
        r.rect_px(x + 3, y + 30, 38, 46, blanket);
        r.rect_px(x + 3, y + 30, 38, 7, SHEET);
        r.hline_px(x + 3, x + 40, y + 37, shade(blanket, -30));
        for ly in (y + 44..y + 72).step_by(9) {
            r.hline_px(x + 4, x + 39, ly, shade(blanket, 26));
        }
        r.vline_px(x + 40, y + 38, y + 75, shade(blanket, -30));
    });
    // Rails down the sides, and the foot of the bed with the chart hung on it
    for rx in [x, x + 41] {
        r.rect_px(rx, y + 34, 3, 26, OUT);
        r.vline_px(rx + 1, y + 35, y + 58, STEEL);
    }
    r.rect_px(x + 2, y + 74, 40, 7, STEEL);
    r.hline_px(x + 3, x + 40, y + 75, shade(STEEL, 36));
    r.rect_px(x + 16, y + 72, 12, 12, OUT);
    r.rect_px(x + 17, y + 73, 10, 10, WHITE);
    r.rect_px(x + 20, y + 71, 4, 3, GOLD);
    for (k, w) in [(0isize, 7isize), (1, 5), (2, 6)] {
        r.hline_px(x + 18, x + 17 + w, y + 76 + k * 2, [120, 130, 140, 255]);
    }
}

/// A drip on a stand, with its foot at `(x, y)`.
fn drip(r: &mut HiResRoom, x: isize, y: isize, bag: Rgba) {
    r.stood_on((x - 7) as f32, (x + 7) as f32, y as f32, 10.0);
    if !r.render_pixels {
        return;
    }
    r.tint_rect_px(x - 7, y - 1, 16, 4, [14, 8, 6, 70]);
    r.rect_px(x - 7, y - 4, 15, 4, OUT);
    r.hline_px(x - 6, x + 6, y - 3, STEEL);
    r.rect_px(x - 1, y - 52, 3, 50, OUT);
    r.vline_px(x, y - 51, y - 4, shade(STEEL, 20));
    r.rect_px(x - 6, y - 53, 13, 3, OUT);
    r.rect_px(x + 2, y - 51, 9, 15, OUT);
    r.rect_px(x + 3, y - 50, 7, 13, shade(bag, 50));
    r.rect_px(x + 3, y - 45, 7, 8, bag);
    r.vline_px(x + 6, y - 36, y - 20, shade(bag, 30));
}

/// A folding screen between two beds.
fn screen(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty + 1, 1, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16 - 16);
    r.tint_rect_px(x + 1, y + 62, 14, 4, [14, 8, 6, 70]);
    r.rect_px(x, y, 13, 62, OUT);
    for k in 0..11isize {
        r.vline_px(x + 1 + k, y + 3, y + 55, shade(MINT, [0, 10, 2, -14, -22, -8][(k % 6) as usize]));
    }
    r.rect_px(x + 1, y + 1, 11, 2, STEEL);
    r.rect_px(x + 1, y + 56, 11, 2, STEEL);
}

/// A row of plastic chairs bolted together.
fn waiting(r: &mut HiResRoom, tx: isize, ty: isize, n: isize, col: Rgba) {
    r.mark_tiles(tx, ty, n * 2, 1, CellState::Occupied);
    for k in 0..n {
        r.seat("chair", tx * 16 + k * 32 + 16, ty * 16 + 5);
    }
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 8);
    r.tint_rect_px(x + 4, y + 25, n * 32 - 6, 4, [14, 8, 6, 70]);
    r.rect_px(x + 2, y + 18, n * 32 - 4, 3, OUT);
    for k in 0..n {
        let cx = x + k * 32 + 5;
        r.rect_px(cx + 9, y + 19, 4, 7, OUT);
        r.round_rect_px(cx, y - 2, 22, 15, 4, OUT);
        r.round_rect_px(cx + 1, y - 1, 20, 13, 4, col);
        r.hline_px(cx + 4, cx + 17, y, shade(col, 40));
        r.round_rect_px(cx - 1, y + 11, 24, 9, 3, OUT);
        r.round_rect_px(cx, y + 12, 22, 7, 3, shade(col, 16));
        r.hline_px(cx + 2, cx + 19, y + 17, shade(col, -34));
    }
}

/// The chart nobody can read the bottom of.
fn eye_chart(r: &mut HiResRoom, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    r.rect_px(x, y, 30, 40, OUT);
    r.rect_px(x + 1, y + 1, 28, 38, WHITE);
    words(r, x + 15, y + 4, "E", 2, DARK);
    words(r, x + 15, y + 17, "J O", 1, DARK);
    words(r, x + 15, y + 25, "J O K", 1, DARK);
    for k in 0..6isize {
        r.rect_px(x + 6 + k * 3, y + 34, 2, 1, DARK);
    }
}

/// A box of light with somebody's insides on it.
fn x_ray(r: &mut HiResRoom, x: isize, y: isize, hand: bool) {
    if !r.render_pixels {
        return;
    }
    r.rect_px(x, y, 34, 36, OUT);
    r.rect_px(x + 1, y + 1, 32, 34, STEEL);
    r.rect_px(x + 3, y + 3, 28, 30, [26, 48, 70, 255]);
    if hand {
        r.rect_px(x + 12, y + 18, 11, 8, [150, 196, 218, 255]);
        for k in 0..4isize {
            r.rect_px(x + 12 + k * 3, y + 7 + [3, 0, 1, 4][k as usize], 2, 11, LIGHT);
        }
        r.rect_px(x + 7, y + 17, 5, 2, LIGHT);
        r.rect_px(x + 14, y + 26, 2, 6, LIGHT);
        r.rect_px(x + 18, y + 26, 2, 6, LIGHT);
    } else {
        r.rect_px(x + 16, y + 5, 2, 26, LIGHT);
        for k in 0..5isize {
            let w = [6, 9, 10, 9, 6][k as usize];
            r.hline_px(x + 17 - w, x + 16 + w, y + 8 + k * 4, [150, 196, 218, 255]);
        }
        // (A spoon. Nobody's saying whose.)
        r.rect_px(x + 21, y + 13, 3, 4, WHITE);
        r.rect_px(x + 22, y + 17, 1, 8, WHITE);
    }
}

/// The one member of staff who never answers back.
fn skeleton(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty + 1, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 16, (ty + 2) * 16 - 3);
    r.tint_rect_px(x - 11, y - 1, 24, 4, [14, 8, 6, 70]);
    r.rect_px(x - 9, y - 4, 19, 4, OUT);
    r.rect_px(x - 1, y - 60, 2, 57, [90, 96, 104, 255]);
    let mut bone = |bx: isize, by: isize, w: isize, h: isize| {
        r.rect_px(bx - 1, by - 1, w + 2, h + 2, OUT);
        r.rect_px(bx, by, w, h, BONE);
    };
    for (dx, w) in [(-5, 3), (3, 3)] {
        bone(x + dx, y - 22, w, 16);
        bone(x + dx - 1, y - 6, w + 1, 2);
    }
    bone(x - 5, y - 26, 11, 4);
    bone(x - 1, y - 42, 3, 16);
    for k in 0..3isize {
        bone(x - 6 + k, y - 40 + k * 4, 13 - k * 2, 2);
    }
    bone(x - 10, y - 40, 2, 16);
    bone(x + 9, y - 40, 2, 16);
    bone(x - 5, y - 57, 11, 11);
    r.rect_px(x - 3, y - 53, 3, 3, OUT);
    r.rect_px(x + 2, y - 53, 3, 3, OUT);
    r.hline_px(x - 2, x + 3, y - 48, OUT);
    // (Somebody's lent them a hat.)
    r.rect_px(x - 6, y - 62, 13, 6, OUT);
    r.rect_px(x - 5, y - 61, 11, 4, WHITE);
    r.rect_px(x, y - 61, 1, 4, RED);
    r.rect_px(x - 1, y - 60, 3, 1, RED);
}

/// A padded couch with paper down it, for being looked at on.
fn couch(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 4, y + 31, 92, 5, [14, 8, 6, 80]);
    for lx in [x + 6, x + 84] {
        r.rect_px(lx, y + 20, 6, 13, OUT);
        r.rect_px(lx + 2, y + 20, 2, 11, STEEL);
    }
    r.round_rect_px(x, y - 2, 96, 25, 4, OUT);
    r.round_rect_px(x + 1, y - 1, 94, 17, 4, TEAL);
    r.rect_px(x + 2, y + 16, 92, 6, shade(TEAL, -36));
    r.rect_px(x + 26, y - 1, 56, 17, SHEET);
    r.rect_px(x + 26, y + 16, 56, 5, shade(SHEET, -24));
    r.round_rect_px(x + 4, y + 1, 19, 12, 3, shade(TEAL, 34));
}

/// Scales, for standing on and arguing with.
fn scales(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty + 1, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 4, (ty + 2) * 16);
    r.tint_rect_px(x + 1, y - 2, 26, 4, [14, 8, 6, 70]);
    r.rect_px(x + 9, y - 42, 5, 34, OUT);
    r.vline_px(x + 11, y - 41, y - 9, STEEL);
    r.ellipse_px((x + 11) as f32, (y - 46) as f32, 10.0, 10.0, OUT);
    r.ellipse_px((x + 11) as f32, (y - 46) as f32, 8.0, 8.0, WHITE);
    r.rect_px(x + 11, y - 52, 1, 7, RED);
    r.rect_px(x, y - 11, 24, 10, OUT);
    r.rect_px(x + 1, y - 10, 22, 5, STEEL);
}

/// A wheelchair, facing the room.
fn wheelchair(r: &mut HiResRoom, tx: isize, ty: isize, seat: Rgba) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    r.seat("wheelchair", tx * 16 + 16, ty * 16 + 14);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 4);
    r.tint_rect_px(x + 2, y + 31, 30, 5, [14, 8, 6, 70]);
    r.rect_px(x + 6, y, 20, 16, OUT);
    r.rect_px(x + 7, y + 1, 18, 14, seat);
    r.hline_px(x + 8, x + 23, y + 2, shade(seat, 34));
    r.rect_px(x + 6, y + 15, 20, 9, OUT);
    r.rect_px(x + 7, y + 16, 18, 6, shade(seat, 18));
    for wx in [x + 1, x + 25] {
        r.round_rect_px(wx, y + 8, 6, 25, 2, OUT);
        r.rect_px(wx + 2, y + 11, 2, 19, STEEL);
    }
    r.rect_px(x + 9, y + 27, 14, 4, OUT);
    r.rect_px(x + 10, y + 28, 12, 2, STEEL);
}

/// Fish, for looking at while nobody calls your name.
fn fish_tank(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 20);
    r.tint_rect_px(x + 3, y + 51, 78, 4, [14, 8, 6, 80]);
    r.rect_px(x, y + 30, 80, 22, OUT);
    r.rect_px(x + 1, y + 31, 78, 19, WALNUT);
    r.rect_px(x + 39, y + 32, 2, 18, shade(WALNUT, -30));
    r.rect_px(x + 1, y, 78, 31, OUT);
    r.rect_px(x + 3, y + 2, 74, 27, [74, 156, 190, 255]);
    r.rect_px(x + 3, y + 2, 74, 4, [168, 220, 236, 255]);
    r.rect_px(x + 3, y + 25, 74, 4, [214, 190, 132, 255]);
    for (k, h) in [(9isize, 14isize), (14, 9), (58, 16), (64, 11), (69, 7)] {
        r.rect_px(x + k, y + 25 - h, 2, h, LEAF);
    }
    for (fx, fy, c) in [(22isize, 11isize, [240, 140, 50, 255]), (40, 17, GOLD), (50, 9, PINK), (30, 20, [240, 140, 50, 255])] {
        r.rect_px(x + fx, y + fy, 7, 4, c);
        r.rect_px(x + fx - 2, y + fy - 1, 2, 6, shade(c, -30));
        r.rect_px(x + fx + 5, y + fy + 1, 1, 1, DARK);
    }
}

/// Jojo's desk: a bell nobody's to ring, files, a telephone, and what's thought of the patients.
fn desk_front(r: &mut HiResRoom) {
    let (tx, ty, tw) = COUNTER_TILES;
    service_counter_h(r, tx, ty, tw, SHEET, TEAL, RED);
    if !r.render_pixels {
        return;
    }
    let (x0, y0) = (tx * 16, ty * 16);
    // The computer, off at one end
    r.rect_px(x0 + 10, y0 - 17, 28, 21, OUT);
    r.rect_px(x0 + 12, y0 - 15, 24, 15, [58, 92, 104, 255]);
    r.rect_px(x0 + 14, y0 - 8, 5, 2, [130, 224, 168, 255]);
    r.rect_px(x0 + 19, y0 - 12, 2, 8, [130, 224, 168, 255]);
    r.rect_px(x0 + 21, y0 - 7, 12, 2, [130, 224, 168, 255]);
    r.rect_px(x0 + 20, y0 + 4, 8, 4, OUT);
    // A pile of files, and a mug with a heart on it
    for k in 0..4isize {
        r.rect_px(x0 + 44, y0 + 3 - k * 4, 22, 5, OUT);
        r.rect_px(x0 + 45, y0 + 4 - k * 4, 20, 3, [GOLD, WHITE, PINK, [150, 196, 218, 255]][k as usize]);
    }
    // The bell, with a note by it, and lollipops for the brave
    let bx = x0 + tw * 16 - 60;
    r.ellipse_px(bx as f32, (y0 + 8) as f32, 7.0, 3.5, OUT);
    r.ellipse_px(bx as f32, (y0 + 5) as f32, 5.5, 4.5, GOLD);
    r.rect_px(bx - 1, y0 - 1, 2, 2, GOLD_DK);
    r.rect_px(bx + 14, y0 - 10, 16, 18, OUT);
    r.rect_px(bx + 15, y0 - 4, 14, 11, LIGHT);
    for (k, c) in [RED, GOLD, PINK, GREEN].into_iter().enumerate() {
        r.rect_px(bx + 15 + k as isize * 4, y0 - 14 + (k as isize % 2) * 3, 3, 5, c);
        r.rect_px(bx + 16 + k as isize * 4, y0 - 9 + (k as isize % 2) * 3, 1, 5, WHITE);
    }
    // Hung on the front of the desk, where it can be read
    sign(r, x0 + tw * 8, y0 + 22, "NO WHINING", 1, WHITE, RED, RED);
}

pub(super) fn build_hospital(render: bool) -> HiResRoom {
    let pal = walls([236, 242, 238, 255], TEAL, WHITE, [92, 150, 146, 255]);
    let lino = tiles([232, 238, 236, 255], [212, 224, 222, 255]);
    let mut r = shell(render, &pal, lino);
    r.fill_floor(1, 2, 22, 47, tiles([226, 236, 240, 255], [208, 222, 230, 255])); // The ward
    r.fill_floor(57, 2, 22, 26, tiles([232, 238, 236, 255], [198, 222, 214, 255])); // The treatment room
    r.fill_floor(57, 29, 22, 20, slabs([206, 210, 204, 255])); // The dispensary
    r.fill_floor(37, 14, 6, 35, carpet(TEAL, WHITE));
    for x in [23, 56] {
        r.draw_v_partition(x, 2, 49, &pal);
        for y in [11, 23, 35, 44] {
            r.carve_v_doorway(x, y, 4, lino, &pal);
        }
    }

    // The front desk, with the records behind it
    sign(&mut r, 640, 4, "MERCY HOSPITAL", 2, TEAL, WHITE, WHITE);
    shelf(&mut r, 26, 4, 5, OAK, Goods::Files, 3);
    shelf(&mut r, 32, 4, 5, OAK, Goods::Files, 8);
    shelf(&mut r, 43, 4, 5, OAK, Goods::Files, 6);
    shelf(&mut r, 49, 4, 5, OAK, Goods::Bottles, 4);
    if r.render_pixels {
        heart(&mut r, 640.0, 62.0, 17.0, OUT);
        heart(&mut r, 640.0, 62.0, 14.5, RED);
        r.rect_px(637, 52, 6, 18, WHITE);
        r.rect_px(631, 58, 18, 6, WHITE);
    }
    desk_front(&mut r);

    // The waiting room
    for (tx, col) in [(26isize, TEAL), (44, TEAL)] {
        waiting(&mut r, tx, 20, 5, col);
        waiting(&mut r, tx, 27, 5, shade(col, 18));
    }
    fish_tank(&mut r, 26, 34);
    round_table(&mut r, 46, 33, OAK, TEAL, Laid::Papers);
    toy_corner(&mut r, 26, 42);
    potted_plant(&mut r, 25, 15, true);
    potted_plant(&mut r, 53, 15, true);
    potted_plant(&mut r, 52, 44, true);
    wheelchair(&mut r, 48, 42, RED);
    for x in [36, 44] {
        hanging_lamp(&mut r, x * 16, 18 * 16, TEAL);
    }

    // The ward
    sign(&mut r, 200, 8, "WARD", 1, TEAL, WHITE, WHITE);
    for (k, &at) in BEDS.iter().enumerate() {
        ward_bed(&mut r, at, [[150, 200, 214, 255], [236, 176, 186, 255], [178, 214, 178, 255]][k % 3]);
    }
    for y in [5, 17, 29] {
        screen(&mut r, 7, y);
        screen(&mut r, 13, y);
    }
    for (x, y, c) in [(302isize, 122isize, [236, 214, 120, 255]), (302, 506, [220, 120, 120, 255])] {
        drip(&mut r, x, y, c);
    }
    wheelchair(&mut r, 4, 40, BLUE);
    wheelchair(&mut r, 9, 40, RED);
    potted_plant(&mut r, 18, 44, false);

    // The treatment room
    eye_chart(&mut r, 926, 4);
    x_ray(&mut r, 1040, 4, true);
    x_ray(&mut r, 1084, 4, false);
    couch(&mut r, 60, 9);
    skeleton(&mut r, 74, 5);
    scales(&mut r, 69, 6);
    desk(&mut r, 69, 16, 7, OAK, TEAL, Desk::Computer);
    drip(&mut r, 948, 176, [140, 200, 220, 255]);
    glass_display_case(&mut r, 60, 20, 7, TEAL);

    // The dispensary
    r.draw_h_partition(57, 78, 29, &pal);
    r.carve_h_doorway(65, 29, 5, lino, &pal);
    shelf(&mut r, 58, 33, 7, WHITE, Goods::Bottles, 1);
    shelf(&mut r, 70, 33, 7, WHITE, Goods::Jars, 9);
    shelf(&mut r, 58, 39, 7, WHITE, Goods::Jars, 5);
    shelf(&mut r, 70, 39, 7, WHITE, Goods::Bottles, 12);
    vanity_sink(&mut r, 73, 44);
    r
}
