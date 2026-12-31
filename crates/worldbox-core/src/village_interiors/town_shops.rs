//! The shops and businesses of the town, each laid out as what it is: Pioneer Bank, Redwood
//! Coffee, the General Store, the Loggers Bar, the Antique Shop and the Car Dealership (the Gun
//! Shop is in `rooms_downtown`).

use super::canvas::{shade, tile_hash, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::rooms_casino::{chandelier, drapes, glow, neon};
use super::rooms_coast::{bottled_ship, gear, sea_chest};
use super::rooms_ruins::stroke;
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

pub(super) fn shell(render: bool, pal: &super::canvas::RoomPalette, floor: super::canvas::FloorStyle) -> HiResRoom {
    let mut r = HiResRoom::new(render);
    r.build_shell(pal, floor);
    r
}

// ---------------------------------------------------------------------------
// Pioneer Bank
// ---------------------------------------------------------------------------

pub(super) const PIONEER_BANK_SPOTS: Spots = [
    (0.13, 0.36, "Counting gold bars through the bars of the vault"),
    (0.45, 0.24, "Waiting at the teller's window"),
    (0.87, 0.42, "Talking savings in the manager's office"),
    (0.14, 0.80, "Waiting by the fire in the lounge"),
    (0.85, 0.80, "Reading loan papers very slowly"),
];

const BRASS: Rgba = [222, 178, 78, 255];
const MARBLE: Rgba = [234, 230, 222, 255];
const NAVY: Rgba = [44, 60, 92, 255];
const BANK_GREEN: Rgba = [34, 84, 66, 255];

/// The great round door of the strongroom, in the wall behind the teller.
fn great_vault(r: &mut HiResRoom, cx: isize) {
    let (x, y) = (cx as f32, 42.0);
    r.mark_tiles(cx / 16 - 4, 2, 8, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    r.rect_px(cx - 68, 0, 136, 84, OUT);
    r.rect_px(cx - 66, 2, 132, 80, [92, 98, 108, 255]);
    r.stroke_rect_px(cx - 63, 5, 126, 74, [128, 134, 144, 255]);
    for (rx, ry) in [(-58, 10), (55, 10), (-58, 72), (55, 72), (-58, 41), (55, 41)] {
        r.rect_px(cx + rx, ry, 4, 4, [172, 178, 188, 255]);
    }
    for (rad, c) in [(39.0, OUT), (37.0, [116, 122, 132, 255]), (33.0, OUT), (32.0, [184, 190, 200, 255]), (25.0, [148, 154, 164, 255]), (24.0, [170, 176, 186, 255])] {
        r.ellipse_px(x, y, rad, rad, c);
    }
    r.ellipse_px(x - 7.0, y - 8.0, 13.0, 11.0, [198, 204, 212, 255]);
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * std::f32::consts::TAU;
        let (bx, by) = (x + a.cos() * 28.6, y + a.sin() * 28.6);
        r.ellipse_px(bx, by, 3.2, 3.2, OUT);
        r.ellipse_px(bx, by, 2.2, 2.2, BRASS);
    }
    // The wheel
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU - 0.5;
        stroke(r, &[(x, y), (x + a.cos() * 17.0, y + a.sin() * 17.0)], 2.4, 2.4, OUT);
        stroke(r, &[(x, y), (x + a.cos() * 16.0, y + a.sin() * 16.0)], 1.4, 1.4, BRASS);
        r.ellipse_px(x + a.cos() * 17.0, y + a.sin() * 17.0, 3.6, 3.6, OUT);
        r.ellipse_px(x + a.cos() * 17.0, y + a.sin() * 17.0, 2.6, 2.6, [250, 220, 130, 255]);
    }
    r.ellipse_px(x, y, 6.0, 6.0, OUT);
    r.ellipse_px(x, y, 4.8, 4.8, BRASS);
    // Its hinges
    for hy in [26, 52] {
        r.rect_px(cx + 34, hy, 26, 9, OUT);
        r.rect_px(cx + 35, hy + 1, 24, 7, [140, 146, 156, 255]);
        r.rect_px(cx + 40, hy + 2, 3, 5, BRASS);
    }
}

/// The teller's counter: marble, with brass posts between its windows and what Bill keeps on it.
fn bank_counter(r: &mut HiResRoom) {
    use crate::village::bank::{ACCOUNTS_BOARD, COUNTER_TILES, POSTS};
    let (tx, ty, tw) = COUNTER_TILES;
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 + 1, tw * 16);
    r.tint_rect_px(x + 3, y + 31, w, 7, [16, 10, 8, 80]);
    r.rect_px(x, y, w, 32, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 11, MARBLE);
    r.hline_px(x + 1, x + w - 2, y + 1, [252, 250, 244, 255]);
    for k in 0..w / 9 {
        let h = tile_hash(k as usize, 5);
        r.rect_px(x + 4 + k * 9, y + 3 + (h % 6) as isize, 5, 1, [204, 200, 194, 255]);
    }
    r.rect_px(x + 1, y + 12, w - 2, 2, BRASS);
    r.rect_px(x + 1, y + 15, w - 2, 16, [104, 66, 42, 255]);
    for px in (x + 5..x + w - 30).step_by(32) {
        r.rect_px(px, y + 17, 28, 12, [84, 52, 34, 255]);
        r.stroke_rect_px(px, y + 17, 28, 12, [146, 98, 60, 255]);
        r.ellipse_px((px + 14) as f32, (y + 23) as f32, 3.4, 3.4, BRASS);
        r.ellipse_px((px + 14) as f32, (y + 23) as f32, 1.6, 1.6, [84, 52, 34, 255]);
    }
    // Brass posts with a rail along the top of them
    r.rect_px(x, y - 33, w, 5, OUT);
    r.rect_px(x + 1, y - 32, w - 2, 3, BRASS);
    r.hline_px(x + 1, x + w - 2, y - 32, [252, 226, 146, 255]);
    for post in POSTS {
        let px = (post * 16.0) as isize;
        r.rect_px(px - 3, y - 30, 6, 33, OUT);
        r.rect_px(px - 2, y - 30, 4, 32, BRASS);
        r.vline_px(px - 1, y - 30, y + 1, [252, 226, 146, 255]);
        r.rect_px(px - 5, y - 1, 10, 4, OUT);
        r.rect_px(px - 4, y - 1, 8, 3, BRASS);
        r.ellipse_px(px as f32, (y - 36) as f32, 4.4, 4.4, OUT);
        r.ellipse_px(px as f32, (y - 36) as f32, 3.4, 3.4, BRASS);
    }
    // Scales, a ledger and its pen, coins in rows, a bell and a lamp
    let sx = 26 * 16;
    r.rect_px(sx + 8, y - 10, 3, 15, BRASS);
    r.rect_px(sx + 4, y + 4, 11, 3, [150, 112, 40, 255]);
    r.rect_px(sx - 2, y - 11, 23, 2, BRASS);
    for (dx, dy) in [(-4isize, 0isize), (15, -3)] {
        r.ellipse_px((sx + dx + 5) as f32, (y + dy) as f32, 5.0, 2.4, OUT);
        r.ellipse_px((sx + dx + 5) as f32, (y + dy) as f32 - 0.6, 4.2, 1.6, [252, 226, 146, 255]);
    }
    let bx = 33 * 16;
    r.rect_px(bx, y + 1, 28, 10, [96, 34, 40, 255]);
    r.rect_px(bx + 2, y + 1, 12, 8, WHITE);
    r.rect_px(bx + 14, y + 1, 12, 8, CREAM);
    for k in 0..3 {
        r.hline_px(bx + 4, bx + 11, y + 3 + k * 2, [130, 142, 170, 255]);
        r.hline_px(bx + 16, bx + 23, y + 3 + k * 2, [130, 142, 170, 255]);
    }
    for k in 0..6isize {
        let (cx, high) = (45 * 16 + k * 8, 2 + (k * 5) % 4);
        for c in 0..high {
            r.ellipse_px(cx as f32, (y + 6 - c * 2) as f32, 3.6, 2.2, OUT);
            r.ellipse_px(cx as f32, (y + 5 - c * 2) as f32, 3.0, 1.6, if k % 3 == 2 { [214, 220, 228, 255] } else { [250, 206, 90, 255] });
        }
    }
    let lx = 52 * 16;
    r.rect_px(lx - 9, y - 12, 18, 7, OUT);
    r.rect_px(lx - 8, y - 11, 16, 5, [44, 132, 92, 255]);
    r.rect_px(lx - 1, y - 6, 2, 9, BRASS);
    r.rect_px(lx - 5, y + 2, 10, 3, [150, 112, 40, 255]);

    // The accounts board, standing on the counter to be read
    let (x, y, w, h) = ACCOUNTS_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 4, x + w - 8] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, BRASS);
    r.hline_px(x + 1, x + w - 2, y + 1, [252, 226, 146, 255]);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, BANK_GREEN);
    r.stroke_rect_px(x + 3, y + 3, w - 6, h - 6, shade(BANK_GREEN, -26));
    words(r, x + w / 2, y + 6, "ACCOUNTS", 1, [255, 246, 222, 255]);
    r.hline_px(x + 7, x + w - 8, y + 13, BRASS);
    words(r, x + 14, y + 16, "3%", 1, [255, 226, 130, 255]);
    r.hline_px(x + 24, x + w - 9, y + 18, [206, 226, 208, 255]);
    words(r, x + 14, y + 23, "5%", 1, [255, 190, 150, 255]);
    r.hline_px(x + 24, x + w - 12, y + 25, [206, 226, 208, 255]);
}

/// A high table to write at standing up, with pens on chains and slips: six tiles.
fn writing_stand(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 4);
    r.tint_rect_px(x + 4, y + 35, 94, 6, [16, 10, 8, 80]);
    r.rect_px(x + 6, y + 14, 84, 22, OUT);
    r.rect_px(x + 8, y + 15, 80, 19, [92, 58, 38, 255]);
    r.round_rect_px(x, y, 96, 18, 3, OUT);
    r.round_rect_px(x + 1, y + 1, 94, 15, 3, MARBLE);
    r.rect_px(x + 2, y + 13, 92, 2, BRASS);
    for k in 0..3 {
        let cx = x + 10 + k * 30;
        r.rect_px(cx, y + 3, 14, 8, WHITE);
        r.hline_px(cx + 2, cx + 10, y + 5, [150, 160, 180, 255]);
        r.hline_px(cx + 2, cx + 7, y + 8, [150, 160, 180, 255]);
        r.rect_px(cx + 17, y + 2, 5, 5, NAVY);
        stroke(r, &[((cx + 19) as f32, (y + 3) as f32), ((cx + 24) as f32, (y - 4) as f32)], 0.8, 0.8, BRASS);
    }
}

pub(super) fn build_pioneer_bank(render: bool) -> HiResRoom {
    let pal = walls([222, 214, 194, 255], [104, 68, 44, 255], BRASS, BANK_GREEN);
    let marble = tiles(MARBLE, [188, 192, 194, 255]);
    let walnut = boards([126, 86, 56, 255]);
    let mut r = shell(render, &pal, marble);
    r.fill_floor(1, 2, 18, 22, slabs([112, 118, 126, 255])); // NW: the strongroom
    r.fill_floor(61, 2, 18, 22, walnut); // NE: the manager
    r.fill_floor(1, 26, 18, 23, carpet([104, 34, 44, 255], BRASS)); // SW: the lounge
    r.fill_floor(61, 26, 18, 23, walnut); // SE: loans
    r.fill_floor(20, 5, 40, 4, carpet([40, 72, 62, 255], BRASS));
    r.draw_h_partition(1, 20, 24, &pal);
    r.draw_h_partition(60, 79, 24, &pal);
    r.draw_v_partition(19, 2, 49, &pal);
    r.draw_v_partition(60, 2, 49, &pal);
    r.carve_v_doorway(19, 14, 6, marble, &pal);
    r.carve_v_doorway(60, 14, 6, marble, &pal);
    r.carve_v_doorway(19, 33, 6, marble, &pal);
    r.carve_v_doorway(60, 33, 6, marble, &pal);

    // The hall: the great vault, the counter, columns either side of the carpet
    great_vault(&mut r, 640);
    sign(&mut r, 420, 4, "SAVINGS 3%", 2, BANK_GREEN, BRASS, [255, 240, 190, 255]);
    sign(&mut r, 860, 4, "LOANS 5%", 2, BANK_GREEN, BRASS, [255, 240, 190, 255]);
    clock(&mut r, 520, 20, 13.0, BRASS);
    clock(&mut r, 760, 20, 13.0, BRASS);
    shelf(&mut r, 21, 3, 5, WALNUT, Goods::Files, 3);
    shelf(&mut r, 54, 3, 5, WALNUT, Goods::Files, 9);
    // A band of green stone let into the marble, and the bank's own star in the middle of it
    if render {
        for (x, y, w, h) in [(352isize, 200isize, 576isize, 520isize), (360, 208, 560, 504)] {
            r.stroke_rect_px(x, y, w, h, BANK_GREEN);
            r.stroke_rect_px(x + 1, y + 1, w - 2, h - 2, BRASS);
        }
    }
    runner_carpet(&mut r, 38, 13, 4, 32, BANK_GREEN, BRASS);
    if render {
        round_rug(&mut r, 640, 470, 62.0, 42.0, &[BRASS, BANK_GREEN]);
        r.ellipse_px(640.0, 470.0, 52.0, 33.0, BANK_GREEN);
        r.ellipse_px(640.0, 470.0, 46.0, 28.0, BRASS);
        r.ellipse_px(640.0, 470.0, 44.0, 26.0, BANK_GREEN);
        words(&mut r, 640, 460, "1889", 4, [255, 236, 170, 255]);
    }
    bank_counter(&mut r);
    for y in [18, 27, 36] {
        column(&mut r, 24, y, MARBLE, BRASS);
        column(&mut r, 54, y, MARBLE, BRASS);
    }
    velvet_rope(&mut r, 31, 15, 6);
    velvet_rope(&mut r, 43, 15, 6);
    writing_stand(&mut r, 29, 23);
    writing_stand(&mut r, 45, 23);
    for x in [28, 47] {
        sofa_h(&mut r, x, 33, 5, [132, 44, 50, 255], [160, 62, 66, 255], [92, 26, 34, 255], BRASS);
    }
    money_plant(&mut r);
    chandelier(&mut r, 39, 19);
    chandelier(&mut r, 39, 39);

    // The strongroom, behind bars
    for x in [2, 10] {
        safe_deposit_wall(&mut r, x, 3, 8);
    }
    bars(&mut r, 1, 13, 18, (8, 4), STEEL);
    for (x, y) in [(2, 7), (5, 7), (2, 10), (5, 10)] {
        gold_bar_stack(&mut r, x, y);
    }
    money(&mut r, 13, 6);
    money(&mut r, 15, 9);
    sign(&mut r, 160, 4, "VAULT", 2, [60, 66, 76, 255], STEEL, WHITE);
    safe_deposit_wall(&mut r, 2, 20, 7);
    money(&mut r, 14, 20);

    // The manager's office, with the three Bills on the wall
    for (k, coat) in [[70, 60, 56, 255], NAVY, BANK_GREEN].into_iter().enumerate() {
        picture(&mut r, 1040 + k as isize * 44, 1, 28, 34, GOLD, Art::Person(coat));
    }
    ornate_rug(&mut r, 63, 7, 14, 10, NAVY, BRASS, [64, 82, 120, 255], CREAM);
    desk(&mut r, 66, 5, 8, WALNUT, [120, 40, 44, 255], Desk::Lamp);
    armchair(&mut r, 66, 11, NAVY, [70, 90, 128, 255], [28, 40, 62, 255]);
    armchair(&mut r, 72, 11, NAVY, [70, 90, 128, 255], [28, 40, 62, 255]);
    globe(&mut r, 62, 4);
    grandfather_clock(&mut r, 77, 3);
    shelf(&mut r, 67, 21, 11, WALNUT, Goods::Books, 4);
    palm(&mut r, 62, 22);

    // The lounge
    fireplace_hearth(&mut r, 7, 24, 6);
    picture(&mut r, 34, 385, 44, 26, GOLD, Art::Hills);
    picture(&mut r, 240, 385, 44, 26, GOLD, Art::Redwoods);
    ornate_rug(&mut r, 4, 30, 12, 9, BANK_GREEN, BRASS, [58, 112, 88, 255], CREAM);
    armchair(&mut r, 4, 31, [120, 72, 44, 255], [158, 100, 62, 255], [82, 46, 28, 255]);
    armchair(&mut r, 14, 31, [120, 72, 44, 255], [158, 100, 62, 255], [82, 46, 28, 255]);
    sofa_h(&mut r, 6, 36, 8, [120, 72, 44, 255], [158, 100, 62, 255], [82, 46, 28, 255], BRASS);
    shelf(&mut r, 2, 45, 9, WALNUT, Goods::Books, 7);
    palm(&mut r, 17, 28);
    palm(&mut r, 2, 28);
    round_table(&mut r, 12, 42, WALNUT, BANK_GREEN, Laid::Coffee);

    // Loans
    sign(&mut r, 1120, 389, "LOANS", 3, BANK_GREEN, BRASS, [255, 240, 190, 255]);
    desk(&mut r, 63, 28, 6, OAK, BANK_GREEN, Desk::Computer);
    desk(&mut r, 72, 28, 6, OAK, BANK_GREEN, Desk::Typewriter);
    for x in [65, 74] {
        armchair(&mut r, x, 32, BANK_GREEN, [62, 122, 96, 255], [22, 56, 44, 255]);
    }
    ornate_rug(&mut r, 63, 37, 14, 5, [104, 34, 44, 255], BRASS, [140, 54, 62, 255], CREAM);
    shelf(&mut r, 62, 44, 16, WALNUT, Goods::Files, 5);
    palm(&mut r, 77, 39);
    r
}

/// Palms along the hall.
fn money_plant(r: &mut HiResRoom) {
    for (x, y) in [(21, 13), (58, 13), (21, 44), (58, 44), (33, 44), (46, 44)] {
        palm(r, x, y);
    }
}

// ---------------------------------------------------------------------------
// Redwood Coffee
// ---------------------------------------------------------------------------

pub(super) const COFFEE_SPOTS: Spots = [
    (0.12, 0.38, "Watching the beans go round in the roaster"),
    (0.42, 0.30, "Ordering an oat milk something at the bar"),
    (0.86, 0.36, "Sneaking a warm croissant from the kitchen"),
    (0.15, 0.80, "Reading by the fire"),
    (0.84, 0.78, "Sitting out under the lights on the patio"),
];

/// A living redwood the café was built round, with a bench about its foot.
fn great_redwood(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 8, 4, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = ((tx * 16 + 64) as f32, (ty * 16 + 34) as f32);
    glow(r, cx as isize + 6, y as isize + 8, 90, 36, [20, 10, 6, 255], 0.5);
    r.ellipse_px(cx, y, 63.0, 28.0, OUT);
    r.ellipse_px(cx, y - 1.0, 61.0, 26.0, [116, 74, 44, 255]);
    r.ellipse_px(cx, y - 4.0, 61.0, 24.0, [190, 134, 82, 255]);
    for k in 0..22 {
        let a = k as f32 / 22.0 * std::f32::consts::TAU;
        stroke(r, &[(cx + a.cos() * 42.0, y - 4.0 + a.sin() * 16.0), (cx + a.cos() * 60.0, y - 4.0 + a.sin() * 23.0)], 0.8, 0.8, [138, 90, 52, 255]);
    }
    r.ellipse_px(cx, y - 6.0, 43.0, 16.0, [70, 46, 32, 255]);
    let bark = [146, 78, 52, 255];
    for k in 0..150isize {
        let up = k as f32;
        let half = 28.0 + 12.0 * (1.0 - (up / 34.0).min(1.0)).powi(2);
        let yy = y as isize - 2 - k;
        r.hline_px((cx - half) as isize - 2, (cx + half) as isize + 2, yy, OUT);
        for dx in -(half as isize)..=half as isize {
            let ridge = ((dx as f32 / half * 26.0 + (up * 0.06).sin() * 1.4) as isize).rem_euclid(5);
            let round = (-(dx as f32 / half).powi(2) * 40.0) as i16 + 10;
            let c = shade(bark, round + [-34, -6, 12, 18, 2][ridge as usize]);
            r.set_px(cx as isize + dx, yy, c);
        }
    }
    // Ferns and moss at the foot, and a heart somebody cut
    for (dx, s) in [(-38.0f32, 14.0f32), (36.0, 15.0), (-20.0, 10.0), (18.0, 11.0)] {
        super::rooms_camp::fern(r, cx + dx, y + 2.0, s);
    }
    r.rect_px(cx as isize - 14, y as isize - 66, 28, 18, shade(bark, -46));
    words(r, cx as isize - 8, y as isize - 60, "L", 1, [236, 196, 146, 255]);
    heart(r, cx, y - 58.0, 4.0, [214, 90, 84, 255]);
    words(r, cx as isize + 8, y as isize - 60, "?", 1, [236, 196, 146, 255]);
}

/// The roaster: a copper drum on a cast-iron stand with a hopper and a cooling tray, 7 by 3.
fn roaster(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 7, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    let copper = [204, 116, 66, 255];
    r.tint_rect_px(x + 4, y + 43, 108, 8, [14, 8, 6, 90]);
    r.rect_px(x + 48, y - 60, 12, 40, OUT);
    r.rect_px(x + 50, y - 60, 8, 40, STEEL);
    r.rect_px(x + 6, y + 10, 62, 34, OUT);
    r.rect_px(x + 8, y + 12, 58, 30, [58, 62, 70, 255]);
    r.ellipse_px((x + 36) as f32, (y + 4) as f32, 34.0, 28.0, OUT);
    r.ellipse_px((x + 36) as f32, (y + 4) as f32, 32.0, 26.0, shade(copper, -24));
    r.ellipse_px((x + 34) as f32, (y + 1) as f32, 28.0, 22.0, copper);
    r.ellipse_px((x + 28) as f32, (y - 7) as f32, 14.0, 8.0, shade(copper, 44));
    r.ellipse_px((x + 36) as f32, (y + 6) as f32, 11.0, 11.0, OUT);
    r.ellipse_px((x + 36) as f32, (y + 6) as f32, 9.0, 9.0, [250, 190, 90, 255]);
    for k in 0..12isize {
        r.rect_px(x + 29 + (k * 5) % 14, y + 1 + (k * 7) % 11, 3, 2, [92, 52, 32, 255]);
    }
    r.rect_px(x + 18, y - 34, 26, 14, OUT);
    r.rect_px(x + 20, y - 33, 22, 11, GOLD);
    // The tray, full of beans
    r.ellipse_px((x + 88) as f32, (y + 24) as f32, 24.0, 15.0, OUT);
    r.ellipse_px((x + 88) as f32, (y + 23) as f32, 22.0, 13.0, STEEL);
    r.ellipse_px((x + 88) as f32, (y + 23) as f32, 18.0, 10.0, [72, 40, 26, 255]);
    for k in 0..34usize {
        let h = tile_hash(k, 3);
        r.rect_px(x + 74 + (h % 28) as isize, y + 16 + ((h >> 5) % 14) as isize, 2, 1, [120, 72, 46, 255]);
    }
    r.rect_px(x + 86, y + 12, 4, 12, GOLD);
    r.rect_px(x + 74, y + 22, 28, 2, GOLD);
    glow(r, x + 36, y + 30, 50, 34, [255, 150, 60, 255], 0.28);
}

/// A chalkboard with words on it, one line under another.
fn chalked(r: &mut HiResRoom, x: isize, y: isize, w: isize, h: isize, lines: &[(&str, Rgba)]) {
    if !r.render_pixels {
        return;
    }
    r.tint_rect_px(x + 2, y + 3, w, h, [14, 8, 6, 80]);
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, OAK);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [40, 54, 50, 255]);
    for (k, (s, c)) in lines.iter().enumerate() {
        words(r, x + w / 2, y + 6 + k as isize * 7, s, 1, *c);
    }
}

pub(super) fn build_redwood_coffee(render: bool) -> HiResRoom {
    let pal = walls([238, 222, 192, 255], [122, 74, 46, 255], [216, 166, 92, 255], [110, 60, 128, 255]);
    let wood = boards([176, 124, 78, 255]);
    let purple = [128, 78, 150, 255];
    let mut r = shell(render, &pal, wood);
    let brick = slabs([158, 104, 84, 255]);
    r.fill_floor(1, 2, 19, 22, brick);
    r.fill_floor(61, 2, 18, 22, tiles([244, 238, 226, 255], [196, 214, 208, 255]));
    r.fill_floor(57, 26, 22, 23, slabs([178, 166, 146, 255]));
    r.draw_h_partition(1, 20, 24, &pal);
    r.draw_h_partition(57, 79, 24, &pal);
    r.draw_v_partition(20, 2, 26, &pal);
    r.draw_v_partition(60, 2, 24, &pal);
    r.draw_v_partition(56, 24, 49, &pal);
    r.carve_v_doorway(20, 14, 6, brick, &pal);
    r.carve_v_doorway(60, 13, 6, wood, &pal);
    r.carve_v_doorway(56, 30, 12, wood, &pal);

    // The bar, and everything there is chalked up over it
    shelf(&mut r, 22, 2, 8, WALNUT, Goods::Jars, 5);
    shelf(&mut r, 53, 2, 6, WALNUT, Goods::Boxes, 5);
    chalked(&mut r, 484, 2, 56, 50, &[("COFFEE", CREAM), ("LATTE 4", [250, 206, 130, 255]), ("MOCHA 5", [250, 206, 130, 255]), ("COCOA 3", [250, 206, 130, 255]), ("TEA 2", [180, 226, 190, 255])]);
    chalked(&mut r, 744, 2, 100, 50, &[("LINDAS PICK", [214, 170, 240, 255]), ("LAVENDER OAT", CREAM), ("ON OAT", CREAM), ("WITH OAT", CREAM), ("6 COINS", [250, 206, 130, 255])]);
    service_counter_h(&mut r, 24, 9, 32, [196, 138, 84, 255], [96, 56, 112, 255], [214, 166, 230, 255]);
    espresso_station(&mut r, 27, 9);
    espresso_station(&mut r, 32, 9);
    pastry_case(&mut r, 42, 9, 8);
    cash_register(&mut r, 52, 9);
    neon(&mut r, 642, 2, "REDWOOD COFFEE", [226, 150, 246, 255]);
    for x in (25..55).step_by(4) {
        bar_stool(&mut r, x, 13, purple);
    }
    for x in [30, 40, 50] {
        hanging_lamp(&mut r, x * 16, 140, purple);
    }

    great_redwood(&mut r, 34, 25);
    for (x, y) in [(23, 18), (30, 18), (47, 18), (53, 18), (24, 26), (48, 25), (24, 33), (47, 33), (30, 38), (47, 41)] {
        round_table(&mut r, x, y, [206, 150, 94, 255], if (x + y) % 2 == 0 { purple } else { LEAF }, Laid::Coffee);
    }
    // Open mic night
    r.fill_floor(22, 43, 12, 5, deck([150, 100, 60, 255]));
    if render {
        r.stroke_rect_px(352, 688, 192, 80, OUT);
        sign(&mut r, 448, 672, "OPEN MIC", 2, [50, 40, 60, 255], GOLD, [255, 226, 130, 255]);
        stroke(&mut r, &[(448.0, 752.0), (448.0, 712.0)], 1.4, 1.4, STEEL);
        r.ellipse_px(448.0, 708.0, 4.0, 5.0, DARK);
        glow(&mut r, 448, 736, 60, 32, SUN, 0.4);
        // A guitar on its stand
        r.ellipse_px(500.0, 746.0, 10.0, 11.0, OUT);
        r.ellipse_px(500.0, 746.0, 8.8, 9.8, [214, 142, 66, 255]);
        r.ellipse_px(500.0, 734.0, 7.0, 7.0, [214, 142, 66, 255]);
        r.ellipse_px(500.0, 743.0, 3.0, 3.0, DARK);
        r.rect_px(499, 700, 3, 38, [92, 54, 34, 255]);
    }
    r.mark_tiles(30, 45, 3, 2, CellState::Occupied);

    // The roastery
    roaster(&mut r, 6, 7);
    shelf(&mut r, 2, 2, 8, OAK, Goods::Jars, 8);
    sign(&mut r, 235, 5, "ROASTERY", 2, [92, 52, 34, 255], GOLD, CREAM);
    sacks(&mut r, 2, 13, 3, [104, 62, 40, 255]);
    sacks(&mut r, 2, 18, 4, [150, 178, 110, 255]);
    sacks(&mut r, 12, 19, 3, [104, 62, 40, 255]);
    barrel(&mut r, 16, 4, Some([104, 62, 40, 255]));

    // The bakery
    kitchen(&mut r, 62, 3, 14, [196, 226, 214, 255], WHITE);
    icebox(&mut r, 77, 3, [150, 206, 200, 255]);
    prep_island(&mut r, 64, 9, 10);
    shelf(&mut r, 64, 20, 14, OAK, Goods::Bread, 2);
    shelf(&mut r, 70, 14, 8, OAK, Goods::Bread, 6);
    // Two flights up is where Linda lives
    // The reading room by the fire
    fireplace_hearth(&mut r, 6, 24, 7);
    picture(&mut r, 32, 386, 50, 24, GOLD, Art::Redwoods);
    picture(&mut r, 232, 386, 50, 24, GOLD, Art::Blots(4));
    round_rug(&mut r, 150, 540, 104.0, 66.0, &[[120, 62, 58, 255], CREAM, purple, CREAM, LEAF, [120, 62, 58, 255]]);
    armchair(&mut r, 3, 30, purple, shade(purple, 26), shade(purple, -36));
    armchair(&mut r, 14, 30, LEAF, shade(LEAF, 26), shade(LEAF, -36));
    sofa_h(&mut r, 5, 36, 8, [196, 118, 62, 255], [226, 152, 90, 255], [138, 76, 38, 255], CREAM);
    shelf(&mut r, 2, 44, 9, WALNUT, Goods::Books, 1);
    shelf(&mut r, 12, 44, 7, WALNUT, Goods::Books, 2);
    palm(&mut r, 19, 28);

    // The patio
    string_lights(&mut r, 57 * 16, 79 * 16, 424);
    string_lights(&mut r, 57 * 16, 79 * 16, 540);
    string_lights(&mut r, 57 * 16, 79 * 16, 660);
    for (x, y) in [(60, 30), (69, 30), (60, 37), (69, 37)] {
        round_table(&mut r, x, y, [232, 232, 226, 255], [70, 150, 150, 255], Laid::Coffee);
    }
    flowerbed(&mut r, 58, 46, 9, 3, 2);
    flowerbed(&mut r, 69, 46, 9, 3, 5);
    flowerbed(&mut r, 76, 28, 3, 15, 3);
    for (x, y) in [(58, 28), (67, 28), (67, 43), (58, 43)] {
        palm(&mut r, x, y);
    }
    r
}

// ---------------------------------------------------------------------------
// General Store
// ---------------------------------------------------------------------------

pub(super) const GENERAL_STORE_SPOTS: Spots = [
    (0.16, 0.36, "Squeezing the tomatoes"),
    (0.50, 0.44, "Losing at checkers by the stove"),
    (0.86, 0.36, "Looking for a left-handed screwdriver"),
    (0.16, 0.76, "Trying on boots"),
    (0.86, 0.80, "Counting boxes in the stockroom"),
];

/// The pot-bellied stove, its pipe going up through the roof.
fn stove(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = ((tx * 16 + 24) as f32, (ty * 16) as f32);
    glow(r, cx as isize, y as isize + 26, 110, 66, [255, 150, 60, 255], 0.3);
    r.rect_px(cx as isize - 32, y as isize + 16, 64, 18, OUT);
    r.rect_px(cx as isize - 31, y as isize + 17, 62, 16, [150, 88, 66, 255]);
    r.rect_px(cx as isize - 6, y as isize - 90, 12, 78, OUT);
    r.rect_px(cx as isize - 5, y as isize - 90, 10, 78, [88, 92, 100, 255]);
    r.vline_px(cx as isize - 3, y as isize - 90, y as isize - 14, [140, 146, 156, 255]);
    r.ellipse_px(cx, y + 4.0, 19.0, 22.0, OUT);
    r.ellipse_px(cx, y + 4.0, 17.4, 20.4, [66, 66, 74, 255]);
    r.ellipse_px(cx - 5.0, y - 3.0, 7.0, 9.0, [100, 102, 112, 255]);
    r.rect_px(cx as isize - 14, y as isize - 14, 28, 5, [110, 114, 122, 255]);
    r.round_rect_px(cx as isize - 9, y as isize + 2, 18, 13, 3, OUT);
    r.round_rect_px(cx as isize - 7, y as isize + 4, 14, 9, 2, [255, 150, 50, 255]);
    r.rect_px(cx as isize - 4, y as isize + 7, 8, 5, [255, 230, 130, 255]);
    for k in [-13isize, 9] {
        r.rect_px(cx as isize + k, y as isize + 22, 4, 8, DARK);
    }
}

/// A checkers board on a barrel with a chair either side: five tiles by three.
fn checkers(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 2, CellState::Occupied);
    for dx in [17, 81] {
        r.seat("chair", tx * 16 + dx, ty * 16 + 5);
    }
    if !r.render_pixels {
        return;
    }
    barrel(r, tx + 2, ty, None);
    let (x, y) = (tx * 16 + 33, ty * 16 - 10);
    r.rect_px(x, y, 30, 20, OUT);
    for k in 0..32isize {
        let (cx, cy) = (k % 8, k / 8);
        r.rect_px(x + 1 + cx * 3 + cx / 2, y + 1 + cy * 4 + cy / 2, 4, 5, if (cx + cy) % 2 == 0 { RED } else { CREAM });
    }
    for (dx, dy, c) in [(4, 4, DARK), (12, 10, DARK), (20, 5, CREAM), (25, 13, DARK), (8, 14, CREAM)] {
        r.ellipse_px((x + dx) as f32, (y + dy) as f32, 2.0, 1.6, c);
    }
    chair(r, tx * 16 + 10, y + 8, RED, false);
    chair(r, tx * 16 + 74, y + 8, RED, false);
    r.mark_tiles(tx + 2, ty, 2, 2, CellState::Occupied);
}

/// Gwen's counter, and what she keeps on it: sweets in jars, a rack of cigarettes, the scales, her price list and the till.
fn store_counter(r: &mut HiResRoom) {
    use crate::village::grocer::{COUNTER_TILES, PRICE_BOARD, TILL};
    let (tx, ty, tw) = COUNTER_TILES;
    let green = [60, 92, 62, 255];
    service_counter_h(r, tx, ty, tw, [196, 140, 86, 255], [92, 116, 80, 255], GOLD);
    if !r.render_pixels {
        return;
    }
    cash_register(r, TILL, ty);
    for (k, c) in [RED, GOLD, PINK, [110, 180, 210, 255]].into_iter().enumerate() {
        let x = 25 * 16 + 8 + k as isize * 16;
        r.rect_px(x, 148, 13, 17, OUT);
        r.rect_px(x + 1, 151, 11, 13, [222, 238, 240, 255]);
        for s in 0..9isize {
            r.rect_px(x + 2 + (s * 4) % 8, 155 + (s * 3) % 8, 3, 2, shade(c, (s as i16 % 3) * 20 - 10));
        }
        r.rect_px(x, 147, 13, 4, RED);
    }
    // (The packs, two shelves of them)
    let px = 29 * 16 + 10;
    r.rect_px(px, 143, 22, 22, OUT);
    r.rect_px(px + 1, 144, 20, 20, OAK);
    for k in 0..6isize {
        let (x, y) = (px + 3 + k % 3 * 6, 146 + k / 3 * 9);
        r.rect_px(x, y, 5, 7, [168, 52, 39, 255]);
        r.rect_px(x, y, 5, 2, CREAM);
        r.rect_px(x + 1, y + 4, 3, 2, [243, 226, 184, 255]);
    }
    let sx = 31 * 16 + 6;
    r.rect_px(sx, 158, 26, 6, STEEL);
    r.rect_px(sx + 6, 148, 14, 10, OUT);
    r.ellipse_px((sx + 13) as f32, 153.0, 5.0, 4.0, WHITE);
    r.vline_px(sx + 13, 150, 153, RED);
    // The price list, on a chalkboard with a picture of an apple
    let (x, y, w, h) = PRICE_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, OAK);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, green);
    words(r, x + w / 2, y + 6, "FOOD", 2, CREAM);
    for k in 0..3isize {
        let ly = y + 20 + k * 4;
        r.rect_px(x + 7, ly, [18, 22, 14][k as usize], 2, [206, 226, 190, 255]);
        r.rect_px(x + w - 14, ly, 7, 2, GOLD);
    }
}

pub(super) fn build_general_store(render: bool) -> HiResRoom {
    let pal = walls([206, 178, 132, 255], [96, 116, 82, 255], [222, 180, 92, 255], [168, 62, 48, 255]);
    let wood = boards([170, 126, 84, 255]);
    let mut r = shell(render, &pal, wood);
    r.fill_floor(1, 2, 22, 22, tiles([222, 214, 192, 255], [170, 190, 156, 255])); // Produce
    r.fill_floor(61, 2, 18, 22, slabs([140, 134, 128, 255])); // Hardware
    r.fill_floor(61, 26, 18, 23, slabs([124, 116, 108, 255])); // Stockroom
    r.draw_v_partition(60, 2, 49, &pal);
    r.draw_h_partition(61, 79, 24, &pal);
    r.carve_v_doorway(60, 11, 9, wood, &pal);
    r.carve_v_doorway(60, 35, 5, wood, &pal);

    // Along the back wall, everything in its place
    let green = [60, 92, 62, 255];
    for (x, tw, what, seed, label) in [
        (2isize, 9isize, Goods::Jars, 2usize, "PICKLES"),
        (12, 9, Goods::Bread, 4, "BREAD"),
        (24, 11, Goods::Tins, 3, "GROCERIES"),
        (36, 11, Goods::Bottles, 7, "TONICS"),
        (48, 11, Goods::Cloth, 5, "CLOTH"),
    ] {
        shelf(&mut r, x, 3, tw, OAK, what, seed);
        sign(&mut r, x * 16 + tw * 8, 6, label, 2, green, GOLD, CREAM);
    }
    // Fruit and vegetables under an awning's worth of baskets
    for (x, y, seed) in [(3, 9, 0), (12, 9, 3), (3, 14, 5), (12, 14, 1)] {
        produce(&mut r, x, y, 7, seed);
    }
    sacks(&mut r, 2, 20, 4, [226, 206, 150, 255]);
    sacks(&mut r, 12, 20, 4, [196, 120, 70, 255]);

    store_counter(&mut r);
    for (x, c) in [(44isize, [120, 160, 70, 255]), (47, [212, 74, 60, 255]), (50, [214, 170, 90, 255]), (53, [236, 214, 160, 255]), (56, [110, 66, 44, 255])] {
        barrel(&mut r, x, 10, Some(c));
    }

    // The stove, with the regulars' chairs round it
    round_rug(&mut r, 640, 380, 118.0, 60.0, &[[134, 58, 46, 255], GOLD, [92, 116, 80, 255], CREAM, [134, 58, 46, 255]]);
    stove(&mut r, 38, 20);
    checkers(&mut r, 30, 22);
    armchair(&mut r, 45, 21, [150, 84, 50, 255], [186, 116, 74, 255], [102, 54, 32, 255]);
    armchair(&mut r, 33, 26, [150, 84, 50, 255], [186, 116, 74, 255], [102, 54, 32, 255]);
    armchair(&mut r, 44, 26, [150, 84, 50, 255], [186, 116, 74, 255], [102, 54, 32, 255]);

    // Aisles
    for (x, y, tw, what, seed) in [
        (3, 28, 11, Goods::Boots, 3),
        (16, 28, 11, Goods::Cloth, 8),
        (3, 34, 11, Goods::Toys, 2),
        (16, 34, 11, Goods::Vases, 6),
        (3, 40, 11, Goods::Tins, 12),
        (16, 40, 11, Goods::Jars, 13),
        (47, 31, 11, Goods::Books, 3),
        (47, 37, 11, Goods::Plants, 5),
    ] {
        shelf(&mut r, x, y, tw, OAK, what, seed);
    }
    sign(&mut r, 9 * 16, 27 * 16 + 4, "BOOTS", 1, green, GOLD, CREAM);
    toy_corner(&mut r, 30, 33);
    for (x, c) in [(29isize, [232, 128, 40, 255]), (32, [226, 116, 36, 255]), (35, [236, 206, 90, 255])] {
        barrel(&mut r, x, 38, Some(c));
    }
    produce(&mut r, 29, 43, 8, 2);
    crate_barrel_stack(&mut r, 3, 45);
    produce(&mut r, 9, 45, 8, 6);
    produce(&mut r, 47, 44, 10, 4);
    if render {
        // Hams, onions and lanterns hanging over the counter
        for k in 0..7isize {
            let x = 430 + k * 48;
            r.vline_px(x, 60, 84, DARK);
            if k % 2 == 0 {
                r.ellipse_px(x as f32, 92.0, 6.0, 10.0, OUT);
                r.ellipse_px(x as f32, 92.0, 4.8, 8.8, [196, 92, 70, 255]);
                r.ellipse_px(x as f32 - 1.0, 88.0, 2.0, 3.0, [240, 200, 176, 255]);
            } else {
                for s in 0..5 {
                    r.ellipse_px((x + (s % 2) * 4 - 2) as f32, (84 + s * 5) as f32, 3.4, 3.2, [222, 172, 96, 255]);
                }
            }
        }
    }
    hanging_lamp(&mut r, 15 * 16, 420, GREEN);
    hanging_lamp(&mut r, 640, 560, RED);
    hanging_lamp(&mut r, 52 * 16, 470, GREEN);

    // Hardware
    sign(&mut r, 1120, 3, "HARDWARE", 2, [160, 54, 40, 255], GOLD, CREAM);
    tool_wall(&mut r, 61 * 16 + 4, 22, 280, 44);
    r.mark_tiles(61, 2, 18, 3, CellState::Occupied);
    shelf(&mut r, 62, 8, 7, STEEL, Goods::Paint, 3);
    shelf(&mut r, 71, 8, 7, STEEL, Goods::Paint, 7);
    shelf(&mut r, 62, 14, 7, STEEL, Goods::Tools, 5);
    shelf(&mut r, 71, 14, 7, STEEL, Goods::Tools, 9);
    tyres(&mut r, 62, 20, 2);
    barrel(&mut r, 66, 20, Some(STEEL));
    barrel(&mut r, 69, 20, Some([190, 150, 90, 255]));
    crate_barrel_stack(&mut r, 75, 20);

    // The stockroom
    shelf(&mut r, 62, 28, 16, OAK, Goods::Boxes, 3);
    shelf(&mut r, 65, 34, 13, OAK, Goods::Boxes, 8);
    sacks(&mut r, 70, 39, 4, [236, 226, 200, 255]);
    barrel(&mut r, 62, 43, None);
    barrel(&mut r, 65, 43, None);
    barrel(&mut r, 62, 46, None);
    for (x, y) in [(70, 44), (74, 44), (70, 47), (75, 47)] {
        crate_barrel_stack(&mut r, x, y);
    }
    r
}

// ---------------------------------------------------------------------------
// Loggers Bar
// ---------------------------------------------------------------------------

pub(super) const LOGGERS_BAR_SPOTS: Spots = [
    (0.18, 0.30, "Sharing stories at the mahogany bar"),
    (0.80, 0.42, "Lining up a shot in the pool room"),
    (0.20, 0.80, "Dancing in front of the stage"),
    (0.50, 0.80, "Cozying up in a booth by the fire"),
    (0.86, 0.80, "Tapping a cask in the cellar"),
];

/// Bottles on mirrored shelves behind the bar.
fn back_bar(r: &mut HiResRoom) {
    r.mark_tiles(5, 2, 24, 3, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (5 * 16, 4isize, 24 * 16);
    r.rect_px(x, y, w, 75, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 73, [104, 60, 36, 255]);
    r.rect_px(x + 1, y + 1, w - 2, 4, [170, 110, 66, 255]);
    r.rect_px(x + 6, y + 8, w - 12, 58, [92, 118, 126, 255]);
    for k in 0..w / 3 {
        r.set_px(x + 8 + k * 3, y + 10 + (k * 7) % 50, [130, 160, 168, 255]);
    }
    for row in 0..3isize {
        let foot = y + 26 + row * 19;
        let mut bx = x + 10;
        let mut n = row as usize * 17;
        while bx < x + w - 14 {
            if (x + w / 2 - 62..x + w / 2 + 60).contains(&bx) && row == 0 {
                bx += 5;
                continue;
            }
            let h = tile_hash(n, 11 + row as usize);
            let g = [[58, 118, 70, 255], [156, 92, 40, 255], [206, 226, 228, 255], [128, 40, 52, 255], [226, 170, 64, 255], [62, 104, 160, 255]][h % 6];
            let tall = 10 + (h >> 4) as isize % 5;
            r.rect_px(bx, foot - tall, 6, tall, OUT);
            r.rect_px(bx + 1, foot - tall + 1, 4, tall - 1, g);
            r.rect_px(bx + 2, foot - tall - 4, 2, 5, shade(g, -20));
            r.rect_px(bx + 1, foot - 6, 4, 3, CREAM);
            r.vline_px(bx + 1, foot - tall + 2, foot - 8, shade(g, 50));
            bx += 8;
            n += 1;
        }
        r.rect_px(x + 4, foot, w - 8, 3, [178, 116, 70, 255]);
        r.hline_px(x + 4, x + w - 5, foot + 3, OUT);
    }
    neon(r, x + w / 2, y + 3, "LOGGERS BAR", [255, 150, 70, 255]);
}

/// The two-man saw over the fire.
fn crosscut(r: &mut HiResRoom, x: isize, y: isize, w: isize) {
    if !r.render_pixels {
        return;
    }
    for k in 0..w {
        let u = k as f32 / w as f32;
        let deep = 6 + ((u * std::f32::consts::PI).sin() * 6.0) as isize;
        r.vline_px(x + k, y - 1, y + deep + 1 + (k % 4) / 2 * 2, OUT);
        r.vline_px(x + k, y, y + deep + (k % 4) / 2, if k % 4 < 2 { STEEL } else { shade(STEEL, 24) });
    }
    for hx in [x - 4, x + w - 1] {
        r.rect_px(hx, y - 8, 6, 16, OUT);
        r.rect_px(hx + 1, y - 7, 4, 14, OAK);
    }
}

pub(super) fn build_loggers_bar(render: bool) -> HiResRoom {
    let amber = [228, 178, 66, 255];
    let pal = walls([146, 98, 62, 255], [92, 56, 34, 255], amber, [148, 42, 42, 255]);
    let wood = boards([136, 90, 56, 255]);
    let red = [150, 40, 42, 255];
    let mut r = shell(render, &pal, wood);
    let felt = carpet([34, 78, 58, 255], amber);
    let stone = slabs([108, 102, 98, 255]);
    r.fill_floor(49, 2, 30, 22, felt); // NE: pool
    r.fill_floor(61, 26, 18, 23, stone); // SE: cellar
    r.fill_floor(5, 5, 24, 4, boards([104, 68, 44, 255]));
    r.draw_h_partition(26, 79, 24, &pal);
    r.draw_v_partition(48, 2, 24, &pal);
    r.draw_v_partition(60, 24, 49, &pal);
    r.carve_v_doorway(48, 11, 7, wood, &pal);
    r.carve_h_doorway(29, 24, 6, wood, &pal);
    r.carve_h_doorway(50, 24, 6, wood, &pal);
    r.carve_v_doorway(60, 36, 6, wood, &pal);
    if render {
        // Log walls: rounded courses along the top
        for x in (16..1264).step_by(4) {
            let c = shade([146, 98, 62, 255], (tile_hash(x as usize, 1) % 18) as i16 - 9);
            r.rect_px(x, 5, 4, 5, c);
            r.rect_px(x, 10, 4, 1, [86, 54, 34, 255]);
            r.rect_px(x, 11, 4, 6, shade(c, -8));
        }
    }

    // The taproom
    back_bar(&mut r);
    super::rooms_downtown::bar_counter(&mut r, amber);
    for (sx, sy) in crate::village::bar::STOOLS {
        bar_stool(&mut r, sx as isize, sy as isize, red);
    }
    moose(&mut r, 34 * 16, 4);
    picture(&mut r, 37 * 16, 4, 54, 32, GOLD_DK, Art::Redwoods);
    clock(&mut r, 43 * 16, 20, 12.0, amber);
    moose(&mut r, 46 * 16 - 6, 6);
    jukebox(&mut r, 45, 4);
    cask(&mut r, 33, 5);
    cask(&mut r, 38, 5);
    barrel(&mut r, 2, 4, None);
    barrel(&mut r, 2, 7, None);
    // Tables cut from the trunks themselves
    for (x, y) in [(3, 17), (10, 17), (17, 17), (24, 17), (32, 11), (40, 11), (32, 18), (40, 18)] {
        round_table(&mut r, x, y, [214, 160, 102, 255], red, Laid::Dinner);
        if render {
            let (cx, cy) = ((x * 16 + 40) as f32, (y * 16 + 23) as f32);
            for k in 1..4 {
                let f = k as f32 * 5.5;
                r.ellipse_px(cx, cy, 23.0 - f + 0.8, 14.0 - f * 0.6 + 0.8, [176, 120, 70, 255]);
                r.ellipse_px(cx, cy, 23.0 - f, 14.0 - f * 0.6, [214, 160, 102, 255]);
            }
            for dx in [-9isize, 8] {
                let (mx, my) = (cx as isize + dx, cy as isize - 8);
                r.rect_px(mx, my, 7, 10, OUT);
                r.rect_px(mx + 1, my + 3, 5, 6, [236, 170, 60, 255]);
                r.rect_px(mx + 1, my + 1, 5, 3, WHITE);
            }
        }
    }
    for x in [9, 17, 25, 36] {
        hanging_lamp(&mut r, x * 16, 238, red);
    }

    // Pool and darts
    neon(&mut r, 64 * 16, 1, "POOL", [110, 236, 170, 255]);
    pool_table(&mut r, 52, 6);
    pool_table(&mut r, 65, 6);
    pool_table(&mut r, 52, 16);
    pool_table(&mut r, 65, 16);
    for (x, y) in [(56, 5), (69, 5), (56, 15), (69, 15)] {
        hanging_lamp(&mut r, x * 16 - 8, y * 16, GREEN);
    }
    dartboard(&mut r, 52 * 16, 18);
    dartboard(&mut r, 76 * 16, 18);
    if render {
        // Cues in their rack
        r.rect_px(57 * 16, 5, 44, 24, OUT);
        r.rect_px(57 * 16 + 1, 6, 42, 22, WALNUT);
        for k in 0..6 {
            r.vline_px(57 * 16 + 5 + k * 6, 8, 26, OAK);
            r.vline_px(57 * 16 + 6 + k * 6, 18, 26, DARK);
        }
    }
    sofa_h(&mut r, 73, 21, 5, red, shade(red, 26), shade(red, -40), amber);
    bar_stool(&mut r, 77, 8, red);
    bar_stool(&mut r, 77, 12, red);

    // The stage, and room to dance
    drapes(&mut r, 2, 25 * 16, 22, 46, [128, 30, 40, 255]);
    r.mark_tiles(1, 25, 24, 3, CellState::Occupied);
    music_stage(&mut r, 2, 28, 22, 6);
    sign(&mut r, 13 * 16, 25 * 16 + 14, "LIVE TONIGHT", 2, [40, 28, 40, 255], amber, [255, 226, 130, 255]);
    for (x0, x1, foot, deep) in [(128.0, 164.0, 484.0, 20.0), (240.0, 276.0, 484.0, 20.0), (178.0, 194.0, 506.0, 16.0), (212.0, 224.0, 526.0, 10.0)] {
        r.stood_on(x0, x1, foot, deep);
    }
    if render {
        // Hay bales on it, a mic, a banjo and a washboard
        for x in [8isize, 15] {
            r.rect_px(x * 16, 29 * 16, 36, 20, OUT);
            r.rect_px(x * 16 + 1, 29 * 16 + 1, 34, 18, [224, 188, 96, 255]);
            for k in 0..8 {
                r.rect_px(x * 16 + 3 + (k * 9) % 28, 29 * 16 + 3 + (k * 5) % 13, 5, 1, [180, 140, 60, 255]);
            }
            r.vline_px(x * 16 + 11, 29 * 16 + 1, 30 * 16 + 2, RED);
            r.vline_px(x * 16 + 25, 29 * 16 + 1, 30 * 16 + 2, RED);
        }
        let (bx, by) = (11.6 * 16.0, 31.0 * 16.0);
        r.ellipse_px(bx, by, 10.0, 10.0, OUT);
        r.ellipse_px(bx, by, 8.6, 8.6, CREAM);
        stroke(&mut r, &[(bx + 6.0, by - 6.0), (bx + 26.0, by - 26.0)], 1.8, 1.4, WALNUT);
        stroke(&mut r, &[(13.6 * 16.0, 32.8 * 16.0), (13.6 * 16.0, 30.0 * 16.0)], 1.2, 1.2, STEEL);
        r.ellipse_px(13.6 * 16.0, 29.8 * 16.0, 3.6, 4.4, DARK);
        glow(&mut r, 13 * 16, 32 * 16, 150, 60, [255, 200, 110, 255], 0.3);
        // A dance floor of lighter boards
        for (cx, cy) in (0..9).flat_map(|x| (0..5).map(move |y| (x, y))) {
            let c = if (cx + cy) % 2 == 0 { [196, 146, 92, 255] } else { [160, 108, 64, 255] };
            r.rect_px(4 * 16 + cx * 32, 36 * 16 + cy * 26, 32, 26, c);
            r.stroke_rect_px(4 * 16 + cx * 32, 36 * 16 + cy * 26, 32, 26, shade(c, -22));
        }
        r.stroke_rect_px(4 * 16 - 2, 36 * 16 - 2, 292, 134, amber);
    }
    for (x, y) in [(2, 45), (9, 45), (16, 45)] {
        round_table(&mut r, x, y, [214, 160, 102, 255], red, Laid::Coffee);
    }

    // Booths by the fire
    fireplace_hearth(&mut r, 38, 24, 8);
    crosscut(&mut r, 38 * 16 + 14, 24 * 16 - 12, 100);
    ornate_rug(&mut r, 36, 29, 13, 8, red, amber, shade(red, 22), CREAM);
    sofa_h(&mut r, 32, 29, 4, [116, 72, 44, 255], [150, 98, 62, 255], [80, 46, 28, 255], amber);
    sofa_h(&mut r, 49, 29, 4, [116, 72, 44, 255], [150, 98, 62, 255], [80, 46, 28, 255], amber);
    table(&mut r, 28, 34, 7, OAK, red, Laid::Dinner);
    table(&mut r, 50, 34, 7, OAK, red, Laid::Dinner);
    table(&mut r, 28, 42, 7, OAK, red, Laid::Dinner);
    table(&mut r, 50, 42, 7, OAK, red, Laid::Dinner);
    hanging_lamp(&mut r, 640, 38 * 16, red);

    // The cellar
    sign(&mut r, 70 * 16, 24 * 16 + 5, "CELLAR", 2, [56, 40, 32, 255], amber, CREAM);
    for (x, y) in [(63, 29), (68, 29), (73, 29), (68, 35), (73, 35)] {
        cask(&mut r, x, y);
    }
    for (x, y) in [(63, 44), (66, 44), (69, 44), (72, 44), (75, 44), (75, 40), (72, 40)] {
        barrel(&mut r, x, y, None);
    }
    shelf(&mut r, 62, 46, 6, WALNUT, Goods::Bottles, 9);
    r
}

// ---------------------------------------------------------------------------
// Antique Shop
// ---------------------------------------------------------------------------

pub(super) const ANTIQUE_SHOP_SPOTS: Spots = [
    (0.14, 0.40, "Winding clocks that all say something different"),
    (0.50, 0.42, "Wondering who the bust is meant to be"),
    (0.86, 0.40, "Turning over a teacup to read the bottom"),
    (0.14, 0.76, "Smelling very old books"),
    (0.86, 0.76, "Watching a chair get a new leg"),
];

/// A dresser of blue and white plates: six tiles by two.
fn china(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 6, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 24);
    r.tint_rect_px(x + 3, y + 55, 94, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, 96, 56, OUT);
    r.rect_px(x + 1, y + 1, 94, 54, [124, 76, 46, 255]);
    r.rect_px(x + 4, y + 5, 88, 30, [78, 46, 30, 255]);
    for row in 0..2isize {
        for k in 0..6isize {
            let (cx, cy) = ((x + 13 + k * 14) as f32, (y + 12 + row * 15) as f32);
            r.ellipse_px(cx, cy, 6.0, 6.0, WHITE);
            r.ellipse_px(cx, cy, 4.6, 4.6, [96, 136, 190, 255]);
            r.ellipse_px(cx, cy, 3.4, 3.4, WHITE);
            r.rect_px(cx as isize - 1, cy as isize - 1, 3, 2, [70, 110, 172, 255]);
        }
        r.rect_px(x + 4, y + 18 + row * 15, 88, 2, [166, 110, 68, 255]);
    }
    for k in 0..3 {
        r.rect_px(x + 5 + k * 30, y + 39, 26, 12, [146, 92, 56, 255]);
        r.stroke_rect_px(x + 5 + k * 30, y + 39, 26, 12, [92, 54, 34, 255]);
        r.rect_px(x + 16 + k * 30, y + 44, 4, 2, GOLD);
    }
}

pub(super) fn build_antique_shop(render: bool) -> HiResRoom {
    let gilt = [216, 172, 84, 255];
    let pal = walls([150, 74, 72, 255], [84, 50, 36, 255], gilt, [62, 48, 92, 255]);
    let parquet = boards([140, 92, 56, 255]);
    let mut r = shell(render, &pal, parquet);
    let blue = carpet([44, 58, 92, 255], gilt);
    r.fill_floor(1, 2, 20, 22, blue);
    r.fill_floor(1, 26, 20, 23, carpet([62, 76, 58, 255], gilt));
    r.fill_floor(59, 26, 20, 23, deck([176, 132, 88, 255]));
    r.draw_h_partition(1, 21, 24, &pal);
    r.draw_h_partition(59, 79, 24, &pal);
    r.draw_v_partition(21, 2, 49, &pal);
    r.draw_v_partition(58, 2, 49, &pal);
    for (x, y) in [(21, 14), (21, 36), (58, 14), (58, 36)] {
        r.carve_v_doorway(x, y, 6, parquet, &pal);
    }

    // The gallery, one thing after another down to the door
    for (k, (w, art)) in [(44, Art::Hills), (30, Art::Person([96, 40, 52, 255])), (56, Art::Sea), (30, Art::Person([40, 60, 96, 255])), (44, Art::Redwoods), (30, Art::Person([60, 84, 60, 255])), (50, Art::Hills), (30, Art::Person(DARK)), (44, Art::Sea)].into_iter().enumerate() {
        picture(&mut r, 358 + k as isize * 62, if k % 2 == 0 { 3 } else { 1 }, w, if k % 2 == 0 { 28 } else { 36 }, GOLD, art);
    }
    ornate_rug(&mut r, 30, 12, 20, 11, [120, 36, 46, 255], gilt, [66, 48, 96, 255], CREAM);
    statue(&mut r, 38, 14, [196, 206, 200, 255], "UNKNOWN");
    knight(&mut r, 23, 5, RED);
    knight(&mut r, 27, 5, BLUE);
    knight(&mut r, 51, 5, GREEN);
    knight(&mut r, 55, 5, GOLD);
    glass_display_case(&mut r, 32, 6, 7, [150, 60, 70, 255]);
    glass_display_case(&mut r, 42, 6, 7, [70, 90, 150, 255]);
    gramophone(&mut r, 24, 13);
    gramophone(&mut r, 54, 13);
    globe(&mut r, 24, 19);
    globe(&mut r, 54, 19);
    super::rooms_camp::piano(&mut r, 23, 27);
    china(&mut r, 51, 27);
    service_counter_h(&mut r, 34, 28, 12, [150, 92, 54, 255], [72, 44, 34, 255], gilt);
    cash_register(&mut r, 42, 28);
    if render {
        bottled_ship(&mut r, 35 * 16, 27 * 16 + 14);
        r.rect_px(39 * 16, 28 * 16 - 6, 2, 14, gilt);
        r.rect_px(39 * 16 - 6, 28 * 16 - 6, 14, 2, gilt);
    }
    sofa_h(&mut r, 23, 34, 6, [128, 42, 74, 255], [164, 70, 102, 255], [84, 24, 48, 255], gilt);
    sofa_h(&mut r, 51, 34, 6, [44, 92, 96, 255], [70, 126, 128, 255], [26, 58, 62, 255], gilt);
    round_table(&mut r, 24, 39, WALNUT, RED, Laid::Dinner);
    round_table(&mut r, 51, 39, WALNUT, BLUE, Laid::Dinner);
    sea_chest(&mut r, 23, 45);
    sea_chest(&mut r, 53, 45);
    runner_carpet(&mut r, 37, 32, 6, 13, [62, 48, 92, 255], gilt);
    for y in [32, 38] {
        column(&mut r, 32, y, [214, 196, 160, 255], gilt);
        column(&mut r, 46, y, [214, 196, 160, 255], gilt);
    }
    chandelier(&mut r, 39, 10);
    chandelier(&mut r, 39, 36);

    // The clock room
    if render {
        for k in 0..11isize {
            let (cx, cy, rad) = (34 + k * 27, 10 + (k * 7) % 13, 6.0 + (k * 5 % 4) as f32 * 1.6);
            clock(&mut r, cx, cy, rad, if k % 3 == 0 { gilt } else if k % 3 == 1 { WALNUT } else { STEEL });
        }
    }
    for x in [2, 5, 8, 11, 14, 17] {
        grandfather_clock(&mut r, x, 4);
    }
    super::rooms_coast::clockwork(&mut r, 3, 14);
    glass_display_case(&mut r, 11, 14, 7, [60, 70, 110, 255]);
    round_rug(&mut r, 170, 300, 70.0, 40.0, &[gilt, [44, 58, 92, 255], gilt, WHITE, [44, 58, 92, 255]]);
    if render {
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            r.rect_px((170.0 + a.cos() * 46.0) as isize, (300.0 + a.sin() * 26.0) as isize, 4, 4, gilt);
        }
        stroke(&mut r, &[(170.0, 300.0), (148.0, 286.0)], 2.0, 1.0, DARK);
        stroke(&mut r, &[(170.0, 300.0), (200.0, 284.0)], 1.6, 0.8, DARK);
    }
    // China and glass
    china(&mut r, 60, 4);
    china(&mut r, 67, 4);
    grandfather_clock(&mut r, 75, 4);
    shelf(&mut r, 60, 10, 8, WALNUT, Goods::Vases, 4);
    shelf(&mut r, 70, 10, 8, WALNUT, Goods::Vases, 11);
    shelf(&mut r, 63, 20, 15, WALNUT, Goods::Curios, 3);
    table(&mut r, 64, 14, 10, WALNUT, [128, 42, 74, 255], Laid::Dinner);
    // Books, maps and a chair to read them in
    for (x, y, tw, seed) in [(2, 27, 9, 1), (12, 27, 8, 2), (2, 33, 9, 3), (2, 39, 9, 4), (2, 45, 9, 5), (12, 45, 8, 6)] {
        shelf(&mut r, x, y, tw, WALNUT, Goods::Books, seed);
    }
    armchair(&mut r, 14, 33, [120, 72, 44, 255], [158, 100, 62, 255], [82, 46, 28, 255]);
    round_table(&mut r, 13, 40, WALNUT, [62, 76, 58, 255], Laid::Papers);
    hanging_lamp(&mut r, 15 * 16, 36 * 16, GREEN);
    // The workshop, where things are mended
    tool_wall(&mut r, 60 * 16, 385, 296, 46);
    r.mark_tiles(60, 26, 18, 1, CellState::Occupied);
    prep_island(&mut r, 62, 30, 13);
    if render {
        for (k, rad) in [9.0f32, 6.0, 7.0].into_iter().enumerate() {
            gear(&mut r, (64 + k * 3) as f32 * 16.0, 30.0 * 16.0 + 4.0, rad);
        }
        chair(&mut r, 72 * 16, 30 * 16 - 12, GREEN, false);
        for k in 0..40usize {
            let h = tile_hash(k, 91);
            r.rect_px(62 * 16 + (h % 220) as isize, 33 * 16 + ((h >> 8) % 60) as isize, 4, 1, [228, 188, 130, 255]);
        }
    }
    knight(&mut r, 74, 36, PINK);
    armchair(&mut r, 61, 37, [178, 150, 110, 255], [206, 182, 142, 255], [130, 104, 70, 255]);
    wardrobe(&mut r, 66, 37);
    sea_chest(&mut r, 61, 45);
    shelf(&mut r, 67, 45, 11, OAK, Goods::Paint, 8);
    r
}

// ---------------------------------------------------------------------------
// Car Dealership
// ---------------------------------------------------------------------------

pub(super) const CAR_DEALERSHIP_SPOTS: Spots = [
    (0.12, 0.42, "Getting talked into undercoating"),
    (0.42, 0.42, "Kicking the tires"),
    (0.88, 0.40, "Drinking free coffee and signing nothing"),
    (0.68, 0.78, "Looking under a car that's up on the lift"),
    (0.50, 0.80, "Hearing about the extended warranty"),
];

use crate::village::car_art::View;
use crate::village::car_lot::{BAY, BAYS, COUNTER_TILES, IN_THE_ROOM, ON_SHOW, PRICE_BOARD, STOCK, TILL};

/// An engine hanging from its hoist: five tiles by three.
fn hoist(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = ((tx * 16) as f32, (ty * 16) as f32);
    r.tint_rect_px(tx * 16 + 4, ty * 16 + 27, 76, 7, [14, 8, 6, 90]);
    for (g, c) in [(1.4f32, OUT), (0.0, [226, 172, 40, 255])] {
        stroke(r, &[(x + 6.0, y + 28.0), (x + 40.0, y + 28.0)], 2.6 + g, 2.6 + g, c);
        stroke(r, &[(x + 12.0, y + 28.0), (x + 12.0, y - 40.0), (x + 60.0, y - 34.0)], 2.6 + g, 2.6 + g, c);
        stroke(r, &[(x + 12.0, y - 6.0), (x + 34.0, y - 36.0)], 1.8 + g, 1.8 + g, c);
    }
    r.vline_px(tx * 16 + 58, ty * 16 - 32, ty * 16 - 6, STEEL);
    r.rect_px(tx * 16 + 40, ty * 16 - 8, 38, 30, OUT);
    r.rect_px(tx * 16 + 41, ty * 16 - 7, 36, 28, [112, 118, 128, 255]);
    r.rect_px(tx * 16 + 41, ty * 16 - 7, 36, 7, [196, 60, 48, 255]);
    for k in 0..4 {
        r.rect_px(tx * 16 + 44 + k * 8, ty * 16 + 3, 5, 12, [70, 74, 84, 255]);
        r.rect_px(tx * 16 + 45 + k * 8, ty * 16 - 5, 3, 3, GOLD);
    }
}

/// One of Dave's cars, side on, with its left end and top at `(x, y)`.
fn park(r: &mut HiResRoom, which: usize, x: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    let art = crate::village::car_art::picture(&STOCK[which], View::Side, IN_THE_ROOM, None);
    r.ellipse_px((x + art.width as isize / 2) as f32, (y + art.height as isize - 3) as f32, art.width as f32 * 0.47, 4.0, [60, 64, 76, 255]);
    for (i, p) in art.pixels.iter().enumerate().filter(|(_, p)| p[3] > 0) {
        r.set_px(x + (i % art.width) as isize, y + (i / art.width) as isize, *p);
    }
}

/// Dave's counter, and what he keeps on it.
fn car_counter(r: &mut HiResRoom) {
    let (tx, ty, tw) = COUNTER_TILES;
    let blue = [36, 78, 150, 255];
    service_counter_h(r, tx, ty, tw, [240, 242, 246, 255], blue, [232, 64, 52, 255]);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    cash_register(r, TILL, ty);
    // The keys, a telephone and a cup of pens
    for k in 0..4isize {
        let x = 46 * 16 - 8 + (k % 2) * 9;
        r.rect_px(x, y0 + 2 + (k / 2) * 5, 5, 4, GOLD);
        r.rect_px(x + 4, y0 + 3 + (k / 2) * 5, 4, 2, GOLD_DK);
    }
    r.rect_px(33 * 16 + 5, y0 + 1, 16, 10, OUT);
    r.rect_px(33 * 16 + 6, y0 + 4, 14, 6, RED);
    r.rect_px(33 * 16 + 4, y0 - 1, 18, 4, OUT);
    r.rect_px(33 * 16 + 5, y0, 16, 2, shade(RED, 40));
    // The price board, standing on it to be read
    let (x, y, w, h) = PRICE_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 4, x + w - 8] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, [226, 230, 236, 255]);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, blue);
    r.stroke_rect_px(x + 3, y + 3, w - 6, h - 6, shade(blue, -30));
    words(r, x + w / 2, y + 6, "CARS", 2, [255, 246, 222, 255]);
    for k in 0..3 {
        let ly = y + 20 + k * 4;
        r.rect_px(x + 7, ly, [22, 16, 25][k as usize], 2, [170, 200, 240, 255]);
        r.rect_px(x + w - 15, ly, 8, 2, [255, 226, 90, 255]);
    }
}

pub(super) fn build_car_dealership(render: bool) -> HiResRoom {
    let blue = [36, 78, 150, 255];
    let pal = walls([236, 238, 242, 255], blue, [232, 64, 52, 255], RED);
    let shiny = tiles([240, 242, 246, 255], [206, 214, 226, 255]);
    let mut r = shell(render, &pal, shiny);
    let concrete = slabs([128, 130, 134, 255]);
    let grey = carpet([72, 82, 108, 255], [232, 64, 52, 255]);
    r.fill_floor(1, 2, 16, 24, grey);
    r.fill_floor(63, 2, 16, 24, grey);
    r.fill_floor(1, 28, 34, 21, concrete);
    r.fill_floor(47, 28, 32, 21, concrete);
    r.draw_v_partition(17, 2, 26, &pal);
    r.draw_v_partition(62, 2, 26, &pal);
    r.draw_h_partition(1, 35, 26, &pal);
    r.draw_h_partition(46, 79, 26, &pal);
    r.draw_v_partition(34, 28, 49, &pal);
    r.draw_v_partition(46, 28, 49, &pal);
    r.carve_v_doorway(17, 17, 6, shiny, &pal);
    r.carve_v_doorway(62, 17, 6, shiny, &pal);
    r.carve_v_doorway(34, 36, 7, concrete, &pal);
    r.carve_v_doorway(46, 36, 7, concrete, &pal);

    // The showroom: plate glass all along, four cars under the lights
    for x in [19, 27, 46, 54] {
        window(&mut r, x, 0, 7, STEEL);
    }
    neon(&mut r, 640, 2, "DAVES CARS", [255, 90, 76, 255]);
    pennants(&mut r, 18 * 16, 62 * 16, 46, &[RED, WHITE, BLUE, GOLD]);
    for (k, (i, x, y)) in ON_SHOW.into_iter().enumerate() {
        r.mark_tiles(x + 1, y + 2, 8, 3, CellState::Occupied);
        spotlit(&mut r, x * 16 + 80, y * 16 + 60, 78.0, 30.0, if k % 2 == 0 { GOLD } else { STEEL }, [226, 232, 242, 255]);
        park(&mut r, i, x * 16 + 28, y * 16 + 6);
        if render {
            sign(&mut r, x * 16 + 80, y * 16 + 79, &STOCK[i].price.to_string(), 2, [250, 226, 90, 255], RED, [180, 34, 34, 255]);
        }
    }
    // Four-time best seller of the North Region
    r.mark_tiles(37, 6, 6, 2, CellState::Occupied);
    if render {
        r.rect_px(37 * 16, 5 * 16, 96, 46, OUT);
        r.rect_px(37 * 16 + 1, 5 * 16 + 1, 94, 44, WALNUT);
        r.rect_px(37 * 16 + 4, 5 * 16 + 4, 88, 24, shade(WALNUT, -34));
        for k in 0..4isize {
            let x = 38 * 16 + k * 21;
            r.rect_px(x, 84, 14, 9, GOLD);
            r.rect_px(x - 2, 86, 18, 3, GOLD);
            r.rect_px(x + 5, 93, 4, 7, GOLD_DK);
            r.rect_px(x + 2, 100, 10, 5, OUT);
            r.rect_px(x + 2, 84, 2, 7, WHITE);
        }
        words(&mut r, 640, 113, "BEST SELLER X 4", 1, [255, 226, 130, 255]);
    }
    car_counter(&mut r);
    for (x, y) in [(18, 13), (61, 13), (35, 24), (44, 24)] {
        palm(&mut r, x, y);
    }
    runner_carpet(&mut r, 37, 20, 6, 25, RED, WHITE);

    // Dave's office
    sign(&mut r, 140, 4, "DAVE", 3, RED, WHITE, WHITE);
    picture(&mut r, 24, 2, 30, 34, GOLD, Art::Person([196, 172, 110, 255]));
    if render {
        for k in 0..6isize {
            r.rect_px(212 + k * 9, 6, 6, 20, [60, 64, 74, 255]);
            r.rect_px(213 + k * 9, 9, 4, 4, GOLD);
            r.rect_px(214 + k * 9, 13, 2, 8, GOLD);
        }
    }
    desk(&mut r, 4, 6, 9, WALNUT, RED, Desk::Computer);
    armchair(&mut r, 4, 11, blue, shade(blue, 30), shade(blue, -34));
    armchair(&mut r, 10, 11, blue, shade(blue, 30), shade(blue, -34));
    shelf(&mut r, 2, 22, 13, WALNUT, Goods::Trophies, 2);
    ornate_rug(&mut r, 2, 14, 13, 6, RED, WHITE, shade(RED, 22), WHITE);
    palm(&mut r, 15, 4);

    // Somewhere to wait
    sign(&mut r, 71 * 16, 4, "FREE COFFEE", 2, blue, WHITE, WHITE);
    service_counter_h(&mut r, 64, 3, 9, WHITE, blue, STEEL);
    espresso_station(&mut r, 66, 3);
    icebox(&mut r, 75, 4, RED);
    tv_console(&mut r, 68, 9);
    sofa_h(&mut r, 65, 13, 9, blue, shade(blue, 34), shade(blue, -34), RED);
    armchair(&mut r, 76, 13, RED, shade(RED, 30), shade(RED, -44));
    toy_corner(&mut r, 65, 22);
    shelf(&mut r, 72, 22, 6, STEEL, Goods::Books, 9);

    // Where customers' cars are kept, a bay for each (the cars are drawn by whoever has them)
    sign(&mut r, 18 * 16, 26 * 16 + 8, "CUSTOMERS CARS", 2, [40, 44, 54, 255], [240, 196, 60, 255], [255, 226, 130, 255]);
    for (n, (x, y)) in BAYS.into_iter().enumerate() {
        let (x, y, w, h) = ((x * 16.0) as isize, (y * 16.0) as isize, (BAY.0 * 16.0) as isize, (BAY.1 * 16.0) as isize);
        r.mark_tiles((x + 8) / 16, y / 16 + 1, 10, 3, CellState::Occupied);
        if render {
            r.lying(|r| {
                r.rect_px(x, y, w, h, [112, 114, 120, 255]);
                for (lx, ly, lw, lh) in [(x, y, 3, h), (x + w - 3, y, 3, h), (x, y, w, 3)] {
                    r.rect_px(lx, ly, lw, lh, [240, 196, 60, 255]);
                }
                words(r, x + w / 2, y + h / 2 - 5, &(n + 1).to_string(), 2, [146, 148, 154, 255]);
            });
        }
    }

    // The garage: one up on the lift, one with no engine, and the engine
    sign(&mut r, 62 * 16, 26 * 16 + 8, "GARAGE AND PARTS", 2, [40, 44, 54, 255], [240, 196, 60, 255], [255, 226, 130, 255]);
    if render {
        for (x, w) in [(48isize, 14isize), (64, 14)] {
            r.stroke_rect_px(x * 16, 30 * 16, w * 16, 8 * 16, [240, 196, 60, 255]);
            r.stroke_rect_px(x * 16 + 1, 30 * 16 + 1, w * 16 - 2, 8 * 16 - 2, [240, 196, 60, 255]);
        }
        for (cx, cy, rx) in [(880isize, 588isize, 26.0f32), (1150, 590, 34.0)] {
            r.ellipse_px(cx as f32, cy as f32, rx, 9.0, [74, 72, 78, 255]);
        }
    }
    r.mark_tiles(50, 33, 10, 2, CellState::Occupied);
    if render {
        for x in [880 - 72isize, 880 + 58] {
            r.rect_px(x, 30 * 16, 14, 80, OUT);
            r.rect_px(x + 2, 30 * 16 + 1, 10, 78, [230, 178, 44, 255]);
            r.vline_px(x + 4, 30 * 16 + 2, 35 * 16 - 4, [255, 220, 120, 255]);
        }
        r.rect_px(880 - 72, 33 * 16 + 4, 144, 7, OUT);
        r.rect_px(880 - 71, 33 * 16 + 5, 142, 5, [230, 178, 44, 255]);
    }
    r.mark_tiles(51, 31, 8, 3, CellState::Occupied);
    park(&mut r, 2, 880 - 52, 480);
    r.mark_tiles(68, 33, 6, 3, CellState::Occupied);
    park(&mut r, 0, 1136 - 52, 518);
    if render {
        // Its bonnet's off and there's nothing in there
        r.rect_px(1158, 546, 24, 10, OUT);
        r.rect_px(1159, 547, 22, 8, [34, 30, 34, 255]);
        words(&mut r, 1170, 548, "GONE", 1, [250, 226, 90, 255]);
    }
    tool_wall(&mut r, 48 * 16, 26 * 16 + 1, 96, 40);
    hoist(&mut r, 72, 40);
    service_counter_h(&mut r, 50, 40, 12, STEEL, RED, WHITE);
    cash_register(&mut r, 54, 40);
    tool_chest(&mut r, 65, 41, RED);
    shelf(&mut r, 49, 45, 9, STEEL, Goods::Tools, 6);
    shelf(&mut r, 59, 45, 9, STEEL, Goods::Boxes, 9);
    for (x, n) in [(69, 4), (72, 3), (75, 4)] {
        tyres(&mut r, x, 45, n);
    }
    r
}

// ---------------------------------------------------------------------------
// Auction House
// ---------------------------------------------------------------------------

pub(super) const AUCTION_HOUSE_SPOTS: Spots = [
    (0.50, 0.32, "Watching the bidding at the rostrum"),
    (0.11, 0.40, "Looking over the glass cases in the viewing room"),
    (0.89, 0.40, "Asking what it's worth in the valuer's office"),
    (0.11, 0.80, "Having a cup of tea in the parlour"),
    (0.89, 0.80, "Rummaging through the storeroom"),
];

const PLUM: Rgba = [108, 36, 72, 255];
const TEAL: Rgba = [42, 150, 148, 255];

/// Abe's rostrum, and what he keeps on it: the takings, his gavel and block, a bell, and the board
/// that says what's up.
fn rostrum(r: &mut HiResRoom) {
    use crate::village::auction::{COUNTER_TILES, LOTS_BOARD};
    let (tx, ty, tw) = COUNTER_TILES;
    service_counter_h(r, tx, ty, tw, [150, 92, 50, 255], [96, 52, 32, 255], GOLD);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    // Carved panels along the front, with a gold gavel in the middle
    for k in 0..6isize {
        let x = tx * 16 + 8 + k * 46;
        r.stroke_rect_px(x, y0 + 18, 40, 11, GOLD_DK);
        r.rect_px(x + 17, y0 + 21, 6, 5, if k == 2 || k == 3 { GOLD } else { [122, 70, 42, 255] });
    }
    cash_register(r, tx + 1, ty);
    // The gavel on its block
    let gx = 34 * 16 + 4;
    r.ellipse_px((gx + 9) as f32, (y0 + 8) as f32, 10.0, 4.0, OUT);
    r.ellipse_px((gx + 9) as f32, (y0 + 7) as f32, 9.0, 3.2, [186, 122, 70, 255]);
    r.rect_px(gx + 3, y0 - 2, 12, 7, OUT);
    r.rect_px(gx + 4, y0 - 1, 10, 5, [134, 76, 40, 255]);
    r.rect_px(gx + 5, y0 - 1, 2, 5, GOLD);
    r.rect_px(gx + 11, y0 - 1, 2, 5, GOLD);
    r.rect_px(gx + 14, y0 + 1, 12, 3, OUT);
    r.rect_px(gx + 14, y0 + 2, 11, 1, [186, 122, 70, 255]);
    // What's up, chalked on a board
    let (x, y, w, h) = LOTS_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 5, x + w - 9] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, GOLD);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [40, 58, 54, 255]);
    words(r, x + w / 2, y + 6, "LOTS", 2, CREAM);
    for k in 0..3isize {
        let ly = y + 21 + k * 4;
        r.rect_px(x + 7, ly, [26, 20, 29][k as usize], 2, [190, 214, 206, 255]);
        r.rect_px(x + w - 16, ly, 9, 2, [255, 226, 130, 255]);
    }
}

/// A stand draped in cloth, for something that's up to be shown on: the middle of its top in tiles.
fn stand(r: &mut HiResRoom, (cx, top): (f32, f32)) {
    let (x, y) = ((cx * 16.0) as isize, (top * 16.0) as isize);
    r.mark_tiles((x - 18) / 16, y / 16, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    r.ellipse_px(x as f32, (y + 27) as f32, 24.0, 6.0, [58, 30, 28, 255]);
    r.rect_px(x - 18, y, 36, 27, OUT);
    r.rect_px(x - 17, y + 1, 34, 25, [84, 26, 56, 255]);
    for k in 0..6isize {
        r.rect_px(x - 16 + k * 6, y + 6, 3, 20, PLUM);
    }
    r.rect_px(x - 17, y + 23, 34, 2, GOLD);
    r.ellipse_px(x as f32, (y + 2) as f32, 20.0, 6.0, OUT);
    r.ellipse_px(x as f32, (y + 1) as f32, 19.0, 5.0, [146, 56, 100, 255]);
    r.ellipse_px(x as f32, y as f32, 13.0, 3.0, [176, 84, 130, 255]);
}

pub(super) fn build_auction_house(render: bool) -> HiResRoom {
    use crate::village::auction::STANDS;
    let pal = walls([232, 218, 190, 255], PLUM, GOLD, [146, 58, 44, 255]);
    let parquet = boards([158, 98, 56, 255]);
    let mut r = shell(render, &pal, parquet);
    let red = carpet([122, 34, 48, 255], GOLD);
    r.fill_floor(1, 2, 16, 24, carpet([52, 92, 98, 255], [214, 178, 96, 255])); // Viewing room
    r.fill_floor(63, 2, 16, 24, boards([126, 80, 50, 255])); // Valuer
    r.fill_floor(1, 28, 16, 21, tiles([238, 230, 210, 255], [186, 126, 104, 255])); // Parlour
    r.fill_floor(63, 28, 16, 21, slabs([130, 124, 118, 255])); // Storeroom
    r.fill_floor(37, 14, 6, 35, red);
    r.fill_floor(19, 14, 42, 4, red);
    for x in [17, 62] {
        r.draw_v_partition(x, 2, 49, &pal);
        r.carve_v_doorway(x, 17, 6, parquet, &pal);
        r.carve_v_doorway(x, 36, 6, parquet, &pal);
    }
    r.draw_h_partition(1, 17, 26, &pal);
    r.draw_h_partition(63, 79, 26, &pal);

    // The hall: a stage hung with drapes, and the name of the place in lights
    drapes(&mut r, 19, 2, 42, 66, PLUM);
    r.mark_tiles(18, 2, 44, 3, CellState::Occupied);
    neon(&mut r, 640, 14, "GOING GOING GONE", [255, 208, 110, 255]);
    if render {
        for k in 0..42isize {
            r.rect_px(19 * 16 + k * 16, 72, 14, 5, if k % 2 == 0 { GOLD } else { GOLD_DK });
        }
    }
    rostrum(&mut r);
    for at in STANDS {
        stand(&mut r, at);
    }
    for (x, y) in [(18, 5), (59, 5)] {
        column(&mut r, x, y, MARBLE, GOLD);
    }
    // Rows of seats with a way up the middle
    for y in [20, 25, 30, 35, 40] {
        pew(&mut r, 20, y, 15);
        pew(&mut r, 45, y, 15);
    }
    for x in [28, 50] {
        chandelier(&mut r, x, 22);
    }
    for x in [19, 59] {
        palm(&mut r, x, 46);
    }

    // The viewing room: the good things, under glass
    sign(&mut r, 9 * 16, 4, "VIEWING", 2, TEAL, GOLD, CREAM);
    glass_display_case(&mut r, 2, 6, 6, GOLD);
    glass_display_case(&mut r, 10, 6, 6, TEAL);
    glass_display_case(&mut r, 2, 11, 6, RED);
    glass_display_case(&mut r, 10, 11, 5, PLUM);
    shelf(&mut r, 2, 22, 13, WALNUT, Goods::Curios, 4);
    globe(&mut r, 3, 16);
    gramophone(&mut r, 12, 16);

    // The valuer's office
    sign(&mut r, 71 * 16, 4, "VALUATIONS", 2, PLUM, GOLD, CREAM);
    desk(&mut r, 67, 7, 8, WALNUT, PLUM, Desk::Lamp);
    armchair(&mut r, 66, 13, TEAL, shade(TEAL, 30), shade(TEAL, -34));
    armchair(&mut r, 73, 13, TEAL, shade(TEAL, 30), shade(TEAL, -34));
    shelf(&mut r, 64, 22, 14, WALNUT, Goods::Files, 3);
    money(&mut r, 76, 4);
    clock(&mut r, 64 * 16 + 14, 24, 11.0, GOLD);

    // Tea in the parlour, for those whose hearts can't take it
    sign(&mut r, 9 * 16, 26 * 16 + 8, "TEA AND NERVES", 1, TEAL, GOLD, CREAM);
    round_table(&mut r, 3, 32, WALNUT, PLUM, Laid::Coffee);
    round_table(&mut r, 10, 40, WALNUT, PLUM, Laid::Coffee);
    sofa_h(&mut r, 2, 44, 7, PLUM, shade(PLUM, 34), shade(PLUM, -20), GOLD);
    palm(&mut r, 14, 30);

    // The storeroom: everything that hasn't been collected
    sign(&mut r, 71 * 16, 26 * 16 + 8, "STOREROOM", 1, [70, 64, 60, 255], GOLD, CREAM);
    shelf(&mut r, 65, 30, 13, OAK, Goods::Boxes, 5);
    shelf(&mut r, 65, 36, 13, OAK, Goods::Vases, 9);
    knight(&mut r, 75, 41, TEAL);
    for (x, y) in [(66, 41), (69, 41), (66, 45), (70, 45), (74, 46)] {
        crate_barrel_stack(&mut r, x, y);
    }
    r
}
