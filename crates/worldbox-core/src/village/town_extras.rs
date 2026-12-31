//! The rest of the Northern California town: a car dealership on the highway, the town park,
//! the elementary school, a steel water tower, the ball field, a white steepled church, a
//! run-down antique shop, a junky single-wide trailer, the loggers' bar and three houses
//! (a Craftsman bungalow, a yellow cottage and a 1960s ranch house). Each is a 48x48 exterior
//! plus a 48x48 top-down cutaway interior, drawn with the same `Canvas` as the downtown shops.

use super::{make_interior_shell_48, Canvas};

const OUTLINE: &str = "#1c1a1d";

/// Repaints every pixel of colour `from` inside the inclusive box with colour `to`.
fn recolor(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, from: u8, to: u8) {
    for y in y0.max(0)..=y1.min(c.h as isize - 1) {
        for x in x0.max(0)..=x1.min(c.w as isize - 1) {
            let i = y as usize * c.w + x as usize;
            if c.px[i] == from {
                c.px[i] = to;
            }
        }
    }
}

/// Lap siding: fills the box with `base` and draws a `line` every `every` rows.
pub(super) fn lap_siding(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, base: u8, line: u8, every: isize) {
    c.rect(x0, y0, x1 - x0 + 1, y1 - y0 + 1, base);
    let mut y = y0 + every - 1;
    while y <= y1 {
        c.hline(x0, x1, y, line);
        y += every;
    }
}

/// Lit sash window: outline, trim frame, bright upper glass over warm lower glass, with a
/// centre muntin (when wide enough) and a mid rail.
#[allow(clippy::too_many_arguments)]
pub(super) fn glow_window(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, outline: u8, trim: u8, bright: u8, glow: u8) {
    c.rect(x, y, w, h, outline);
    c.rect(x + 1, y + 1, w - 2, h - 2, trim);
    c.rect(x + 2, y + 2, w - 4, h - 4, glow);
    c.rect(x + 2, y + 2, w - 4, (h - 4) / 2, bright);
    if w >= 7 && w % 2 == 1 {
        c.vline(x + w / 2, y + 2, y + h - 3, trim);
    }
    c.hline(x + 2, x + w - 3, y + 1 + (h - 2) / 2, trim);
}

/// Front gable: a triangle centred between columns `cl` and `cl + 1`, apex row `y_top`, eave
/// row `y_bot` with half-width `half_bot`; outline on the rakes, a 2px `edge` band (the roof's
/// edge seen end-on) and `fill` (the gable wall) inside.
#[allow(clippy::too_many_arguments)]
pub(super) fn front_gable(c: &mut Canvas, cl: isize, y_top: isize, y_bot: isize, half_bot: isize, outline: u8, edge: u8, fill: u8) {
    let rows = (y_bot - y_top).max(1);
    for y in y_top..=y_bot {
        let half = (half_bot * (y - y_top)) / rows;
        let (x0, x1) = (cl - half, cl + 1 + half);
        c.hline(x0, x1, y, if y == y_top { outline } else { fill });
        for k in 0..3 {
            let col = if k == 0 { outline } else { edge };
            c.set(x0 + k, y, col);
            c.set(x1 - k, y, col);
        }
        // The edge band follows the slope: also paint the pixels just under the rake.
        if y > y_top {
            c.set(x0 + 1, y - 1, edge);
            c.set(x1 - 1, y - 1, edge);
        }
    }
}

/// Front view of a car, 12x8, at `(x, y)` (top-left).
#[allow(clippy::too_many_arguments)]
fn car_front(c: &mut Canvas, x: isize, y: isize, body: u8, shade: u8, glass: u8, light: u8, chrome: u8, tyre: u8, outline: u8) {
    c.rect(x + 2, y, 8, 4, outline);
    c.rect(x + 3, y + 1, 6, 2, glass);
    c.set(x + 4, y + 1, chrome);
    c.rect(x, y + 3, 12, 4, outline);
    c.rect(x + 1, y + 3, 10, 3, body);
    c.hline(x + 1, x + 10, y + 5, shade);
    c.rect(x + 1, y + 4, 2, 1, light);
    c.rect(x + 9, y + 4, 2, 1, light);
    c.rect(x + 4, y + 4, 4, 2, outline);
    c.hline(x + 5, x + 6, y + 4, chrome);
    c.hline(x, x + 11, y + 6, chrome);
    c.set(x, y + 6, outline);
    c.set(x + 11, y + 6, outline);
    c.rect(x + 1, y + 7, 2, 1, tyre);
    c.rect(x + 9, y + 7, 2, 1, tyre);
}

/// Top-down car, 10x18 (front at the top), at `(x, y)`.
#[allow(clippy::too_many_arguments)]
fn car_top(c: &mut Canvas, x: isize, y: isize, body: u8, shade: u8, glass: u8, light: u8, tyre: u8, outline: u8) {
    for (wy, wx) in [(y + 3, x - 1), (y + 3, x + 10), (y + 12, x - 1), (y + 12, x + 10)] {
        c.rect(wx, wy, 1, 3, tyre);
    }
    c.rect(x + 1, y, 8, 18, outline);
    c.rect(x, y + 1, 10, 16, outline);
    c.rect(x + 1, y + 1, 8, 16, body);
    c.rect(x + 2, y + 5, 6, 3, glass);
    c.rect(x + 2, y + 8, 6, 4, shade);
    c.rect(x + 2, y + 12, 6, 2, glass);
    c.set(x + 1, y + 1, light);
    c.set(x + 8, y + 1, light);
    c.vline(x + 4, y + 1, y + 4, shade);
    c.vline(x + 5, y + 1, y + 4, shade);
}

/// Pointed-arch (lancet) stained-glass window, 5 wide, apex at `(x + 2, y)`, `h` tall.
fn lancet(c: &mut Canvas, x: isize, y: isize, h: isize, outline: u8, glass: &[u8]) {
    c.set(x + 2, y, outline);
    c.rect(x + 1, y + 1, 3, 1, outline);
    c.rect(x, y + 2, 5, h - 2, outline);
    c.set(x + 2, y + 1, glass[0]);
    for (i, yy) in (y + 2..y + h - 1).enumerate() {
        c.hline(x + 1, x + 3, yy, glass[(i / 2) % glass.len()]);
    }
    c.vline(x + 2, y + 3, y + h - 2, outline);
}

// ---------------------------------------------------------------------------
// Water Tower (footprint 4): steel tank on four legs, with a pump room at its foot
// ---------------------------------------------------------------------------
pub(super) fn water_tower_exterior() -> String {
    // 1 outline 2 tank light 3 tank mid 4 tank shadow 5 roof 6 letters 7 steel 8 steel dark
    // 9 concrete 10 rust 11 beacon
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#e4eaee", "#bcc7cf", "#8d9ca8", "#66727c", "#2d5f9a", "#7c8790", "#4e5860",
            "#a3a29c", "#9a5a34", "#d8402f",
        ],
    );
    // Legs as (top-left x, bottom-left x); each leg is 4px: outline, steel, dark steel, outline.
    let legs = [(10isize, 5isize), (17, 16), (27, 28), (34, 39)];
    let leg_left = |i: usize, y: isize| -> isize {
        let (tx, bx) = legs[i];
        tx + ((bx - tx) * (y - 22)) / 22
    };
    // Bracing: struts and X-rods between neighbouring legs, behind the legs.
    for (y0, y1) in [(23isize, 30isize), (30, 37), (37, 44)] {
        for i in 0..3 {
            let a0 = leg_left(i, y0) + 3;
            let a1 = leg_left(i, y1) + 3;
            let b0 = leg_left(i + 1, y0);
            let b1 = leg_left(i + 1, y1);
            c.line(a0, y0, b1, y1, 8);
            c.line(a1, y1, b0, y0, 8);
        }
        c.hline(leg_left(0, y0), leg_left(3, y0) + 3, y0, 8);
    }
    for i in 0..4 {
        for y in 22..=44 {
            let x = leg_left(i, y);
            c.set(x, y, 1);
            c.set(x + 1, y, 7);
            c.set(x + 2, y, 8);
            c.set(x + 3, y, 1);
        }
        let bx = leg_left(i, 44);
        c.rect(bx - 1, 44, 6, 3, 1);
        c.rect(bx, 45, 4, 1, 9);
    }
    // Riser pipe straight down the middle
    c.rect(21, 22, 6, 23, 1);
    c.rect(22, 22, 4, 23, 3);
    c.vline(22, 22, 44, 2);
    c.vline(25, 22, 44, 4);
    c.rect(20, 44, 8, 3, 1);
    c.rect(21, 45, 6, 1, 9);

    // Tank: cylinder with a rounded bowl underneath
    c.circle(23.5, 18.5, 16.5, 4.8, 1);
    c.rect(7, 6, 34, 13, 1);
    c.circle(23.5, 18.5, 15.5, 3.8, 3);
    c.rect(8, 7, 32, 12, 3);
    recolor(&mut c, 12, 7, 19, 23, 3, 2);
    recolor(&mut c, 33, 7, 40, 23, 3, 4);
    // Weld seams
    for y in [9isize, 16] {
        recolor(&mut c, 8, y, 39, y, 2, 3);
        recolor(&mut c, 8, y, 39, y, 4, 5);
    }
    let tw = Canvas::text_width("REDWOOD");
    c.text(8 + (32 - tw) / 2, 10, "REDWOOD", 6);
    // Rust weeping from the seams
    for (x, y0, y1) in [(14isize, 17isize, 19isize), (29, 17, 18), (36, 10, 12)] {
        c.vline(x, y0, y1, 10);
    }

    // Conical roof with a finial and a red aircraft beacon
    for y in 1..=6isize {
        let half = (y - 1) * 3 + 1;
        let (x0, x1) = (23 - half, 24 + half);
        c.hline(x0, x1, y, 5);
        c.hline(x0, (x0 + x1) / 2 - 2, y, 4);
        c.set(x0, y, 1);
        c.set(x1, y, 1);
    }
    c.hline(22, 25, 1, 1);
    c.rect(23, 0, 2, 1, 11);

    // Catwalk round the tank: railing, posts and deck
    c.hline(4, 43, 18, 1);
    for x in (4..=43).step_by(3) {
        c.vline(x, 18, 21, 1);
    }
    c.rect(4, 21, 40, 2, 1);
    c.hline(5, 42, 21, 7);
    // Ladder from the ground up the riser to the catwalk
    for y in (24..=42).step_by(3) {
        c.hline(22, 25, y, 8);
    }
    c.encode()
}

pub(super) fn water_tower_interior() -> String {
    // Pump room under the tank: cinder-block walls, concrete floor, the riser coming down
    // through the ceiling into the pump, gauges, a ladder up to the tank, chlorine drums.
    let mut c = make_interior_shell_48(
        &[
            "#2a2c30", "#9a9c98", "#6e706c", "#b4b2aa", "#a8a69e", "#7c8790", "#3d4650",
            "#c4ccd2", "#c8322c", "#2f6fb0", "#87593a", "#f2efe4", "#4e5860", "#f2c23a",
            "#3fa35a",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Cinder-block coursing on the north wall
    for y in [3isize, 5] {
        c.hline(2, 45, y, 3);
    }
    for y in 2..6isize {
        let off = if (y / 2) % 2 == 0 { 0 } else { 3 };
        for x in (2 + off..46).step_by(6) {
            c.set(x, y, 3);
        }
    }
    // Control panel with status lights, two pressure gauges, ladder up into the tank
    c.rect(13, 1, 9, 6, 1);
    c.rect(14, 2, 7, 4, 13);
    for (x, col) in [(15isize, 15u8), (17, 15), (19, 9)] {
        c.set(x, 3, col);
    }
    c.hline(15, 19, 5, 8);
    for gx in [6.5f32, 40.5] {
        c.circle(gx, 3.5, 2.2, 2.2, 1);
        c.circle(gx, 3.5, 1.4, 1.4, 12);
        c.set(gx as isize + 1, 3, 9);
    }
    for x in [28isize, 32] {
        c.vline(x, 0, 12, 11);
    }
    for y in (1..12isize).step_by(2) {
        c.hline(29, 31, y, 11);
    }
    // Pipe run along the foot of the north wall
    c.rect(2, 9, 26, 2, 13);
    c.hline(2, 27, 9, 6);
    // The riser: a fat steel pipe coming down into the room
    c.circle(23.5, 20.5, 6.0, 6.0, 1);
    c.circle(23.5, 20.5, 5.0, 5.0, 13);
    c.circle(23.5, 20.5, 4.0, 4.0, 6);
    c.circle(22.5, 19.5, 2.0, 2.0, 8);
    for (x, y) in [(17isize, 20isize), (29, 20), (23, 14), (23, 26)] {
        c.set(x, y, 8);
    }
    // Pump and motor with a red valve wheel, plumbed into the riser
    c.rect(5, 21, 11, 8, 1);
    c.rect(6, 22, 9, 6, 13);
    c.rect(7, 23, 4, 4, 6);
    c.hline(11, 14, 24, 8);
    c.rect(15, 23, 4, 3, 1);
    c.hline(15, 18, 24, 6);
    c.circle(10.5, 31.5, 2.5, 2.5, 9);
    c.circle(10.5, 31.5, 1.2, 1.2, 4);
    c.set(10, 31, 1);
    // Yellow safety line round the pump
    for x in (4..=17isize).step_by(2) {
        c.set(x, 19, 14);
        c.set(x, 35, 14);
    }
    // Chlorine drums
    for (dx, dy) in [(38.5f32, 30.5f32), (42.5, 33.5), (38.5, 36.5)] {
        c.circle(dx, dy, 2.6, 2.6, 1);
        c.circle(dx, dy, 1.8, 1.8, 10);
        c.set(dx as isize, dy as isize, 12);
    }
    // Workbench with tools
    c.rect(32, 12, 13, 5, 1);
    c.rect(33, 13, 11, 3, 11);
    c.hline(34, 37, 14, 8);
    c.rect(40, 13, 2, 2, 9);
    c.encode()
}

// ---------------------------------------------------------------------------
// Car Dealership (footprint 4): glass showroom on the highway with a lot full of cars
// ---------------------------------------------------------------------------
pub(super) fn car_dealership_exterior() -> String {
    // 1 outline 2 white 3 white shadow 4 blue dark 5 blue 6 glass dark 7 glass light
    // 8 asphalt 9 white paint 10 red 11 red dark 12 yellow 13 tyre 14 green 15 chrome
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#eef0ea", "#c4c8c4", "#1f4f8a", "#3a78c2", "#4a6f86", "#9fd0e6", "#5c5c62",
            "#f4f4ee", "#c8322c", "#82201d", "#f2c23a", "#2c2c30", "#3fa35a", "#9aa0a6",
        ],
    );
    // Lot
    c.rect(0, 34, 48, 13, 1);
    c.rect(1, 35, 46, 11, 8);
    for x in [4isize, 17, 30, 43] {
        c.vline(x, 37, 45, 9);
    }
    // Showroom walls and the big glass front
    c.rect(3, 19, 42, 16, 1);
    c.rect(4, 19, 40, 15, 2);
    c.vline(43, 19, 33, 3);
    c.rect(6, 21, 37, 12, 1);
    c.rect(7, 22, 35, 10, 7);
    c.rect(7, 28, 35, 4, 6);
    for x in [18isize, 30] {
        c.vline(x, 22, 31, 2);
    }
    // A shiny new car on the showroom floor, then the glass door
    car_front(&mut c, 10, 24, 12, 3, 6, 9, 15, 13, 1);
    c.rect(33, 23, 7, 10, 1);
    c.rect(34, 24, 5, 9, 6);
    c.set(37, 28, 2);
    // Reflections on the glass
    for (x0, y0) in [(22isize, 30isize), (25, 30)] {
        c.line(x0, y0, x0 + 5, y0 - 7, 9);
    }
    // Fascia sign
    c.rect(2, 11, 44, 9, 1);
    c.rect(3, 12, 42, 7, 4);
    c.hline(3, 44, 18, 5);
    let tw = Canvas::text_width("AUTO SALES");
    c.text(3 + (42 - tw) / 2, 13, "AUTO SALES", 9);
    // Pennant string between two poles, balloons on the left pole
    for x in [1isize, 46] {
        c.vline(x, 4, 34, 13);
    }
    for x in 1..=46isize {
        let t = (x as f32 - 23.5) / 22.5;
        let y = 4 + ((1.0 - t * t) * 4.0).round() as isize;
        c.set(x, y, 13);
        if x % 3 == 0 && x > 1 && x < 46 {
            let col = [10u8, 12, 5, 14][((x / 3) % 4) as usize];
            c.set(x, y + 1, col);
            c.set(x + 1, y + 1, col);
            c.set(x, y + 2, col);
        }
    }
    for (bx, by, col) in [(2.5f32, 1.5f32, 10u8), (5.0, 2.5, 12), (3.5, 4.0, 5)] {
        c.circle(bx, by, 1.4, 1.6, col);
    }
    // Cars for sale on the lot, a price sticker on each windscreen
    for (x, body, shade, light) in [(5isize, 10u8, 11u8, 12u8), (18, 5, 4, 12), (31, 12, 3, 9)] {
        car_front(&mut c, x, 37, body, shade, 6, light, 15, 13, 1);
        c.set(x + 7, 38, 9);
    }
    c.encode()
}

pub(super) fn car_dealership_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#2a2c30", "#9fd0e6", "#e6e8e4", "#dcdcd6", "#cfcfc8", "#6e4a30", "#3a78c2",
            "#c8322c", "#82201d", "#2f6fb0", "#46525a", "#2c2c30", "#3f7a45", "#f2c23a",
            "#f8f8f4",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Polished showroom tiles over the shell's planks
    for y in 10..46isize {
        for x in 2..46isize {
            if y >= 42 && (19..=28).contains(&x) {
                continue;
            }
            let col = if ((x / 4) + (y / 4)) % 2 == 0 { 4 } else { 5 };
            c.set(x, y, col);
        }
    }
    c.hline(2, 45, 9, 5);
    // Window wall mullions and a "SALE" banner
    for x in (8..46isize).step_by(8) {
        c.vline(x, 2, 5, 3);
    }
    c.rect(15, 1, 18, 7, 1);
    c.rect(16, 2, 16, 5, 8);
    let tw = Canvas::text_width("SALE");
    c.text(16 + (16 - tw) / 2, 2, "SALE", 15);
    // Two cars on display, one on a turntable
    c.circle(13.5, 22.5, 10.0, 10.5, 3);
    c.circle(13.5, 22.5, 9.0, 9.5, 5);
    car_top(&mut c, 9, 13, 8, 9, 11, 14, 12, 1);
    car_top(&mut c, 31, 13, 10, 7, 11, 14, 12, 1);
    // Salesman's desk with a computer and two chairs
    c.rect(4, 36, 12, 5, 1);
    c.rect(5, 37, 10, 3, 6);
    c.rect(7, 37, 3, 2, 12);
    c.set(12, 38, 15);
    for x in [5isize, 12] {
        c.rect(x, 41, 3, 2, 7);
    }
    // Potted plants and a bunch of balloons
    for (px, py) in [(43.5f32, 12.5f32), (4.5, 12.5)] {
        c.circle(px, py, 2.0, 2.0, 13);
    }
    for (bx, by, col) in [(40.5f32, 36.5f32, 8u8), (43.5, 35.5, 14), (42.0, 39.0, 10)] {
        c.circle(bx, by, 1.6, 1.8, col);
    }
    c.line(41, 40, 42, 43, 1);
    c.encode()
}

// ---------------------------------------------------------------------------
// Town Park (footprint 4): white gazebo under two valley oaks, benches and flower beds
// ---------------------------------------------------------------------------
pub(super) fn town_park_exterior() -> String {
    // 1 outline 2 lawn 3 lawn light 4 tree dark 5 tree mid 6 tree light 7 trunk 8 white
    // 9 white shadow 10 gazebo roof 11 roof dark 12 path 13 red flowers 14 yellow flowers 15 sign
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#6fa64a", "#86bd58", "#2f5e2c", "#3f7a35", "#5c9a44", "#5a3a24", "#f2efe4",
            "#c9c4b4", "#557a74", "#3b5550", "#d6c49a", "#d8402f", "#f2c23a", "#87593a",
        ],
    );
    // Lawn with mowing stripes
    c.rect(2, 27, 44, 20, 2);
    c.hline(4, 43, 26, 2);
    for x in (4..44isize).step_by(8) {
        c.rect(x, 27, 4, 20, 3);
    }
    // Two big valley oaks behind the gazebo
    for (tx, ty) in [(9.5f32, 14.5f32), (38.5, 13.5)] {
        let x = tx as isize;
        c.rect(x - 1, ty as isize + 6, 3, 10, 1);
        c.vline(x, ty as isize + 6, ty as isize + 14, 7);
        c.circle(tx, ty, 9.0, 8.0, 1);
        c.circle(tx, ty, 8.0, 7.0, 5);
        c.circle(tx + 2.0, ty + 2.5, 5.5, 4.0, 4);
        c.circle(tx - 2.5, ty - 2.5, 4.0, 3.0, 6);
        c.circle(tx - 4.0, ty + 1.0, 1.8, 1.4, 6);
        c.circle(tx + 4.5, ty - 2.0, 1.6, 1.3, 6);
    }
    // Gazebo: octagonal roof, open sides with white posts and railing, raised floor, steps
    c.rect(12, 33, 24, 4, 1);
    c.rect(13, 33, 22, 2, 8);
    c.rect(13, 35, 22, 1, 9);
    c.rect(12, 19, 24, 14, 4);
    for x in [12isize, 18, 29, 35] {
        c.rect(x, 19, 1, 15, 1);
    }
    for x in [13isize, 19, 30, 34] {
        c.vline(x, 20, 32, 8);
    }
    c.hline(13, 34, 27, 8);
    for x in (14..34isize).step_by(2) {
        c.vline(x, 28, 32, 9);
    }
    for y in 6..=19isize {
        let half = 2 + ((y - 6) * 11) / 13;
        let (x0, x1) = (23 - half, 24 + half);
        c.hline(x0, x1, y, 10);
        c.hline(24, x1, y, 11);
        c.set(x0, y, 1);
        c.set(x1, y, 1);
    }
    c.hline(21, 26, 6, 1);
    c.vline(23, 3, 5, 8);
    c.vline(24, 3, 5, 9);
    // Scalloped white trim under the eaves
    c.hline(10, 37, 20, 1);
    for x in (11..37isize).step_by(2) {
        c.set(x, 21, 8);
    }
    // Steps and a path down to the street
    for (i, y) in (37..40isize).enumerate() {
        let i = i as isize;
        c.hline(19 - i, 28 + i, y, if y % 2 == 0 { 8 } else { 9 });
    }
    for y in 40..48isize {
        let w = (y - 40) / 2;
        c.hline(20 - w, 27 + w, y, 12);
    }
    // Park sign on two posts
    c.rect(0, 32, 19, 9, 1);
    c.rect(1, 33, 17, 7, 15);
    let tw = Canvas::text_width("PARK");
    c.text(1 + (17 - tw) / 2, 34, "PARK", 8);
    for x in [3isize, 14] {
        c.rect(x, 41, 2, 4, 1);
        c.vline(x, 41, 44, 7);
    }
    // Bench on the right (as big as the ones along the streets)
    c.rect(34, 38, 8, 3, 1);
    c.hline(35, 40, 39, 15);
    c.rect(33, 41, 10, 2, 1);
    c.hline(34, 41, 41, 15);
    for x in [34isize, 41] {
        c.set(x, 43, 1);
    }
    // Lamp post beside the path
    c.vline(45, 28, 44, 1);
    c.rect(44, 26, 3, 3, 1);
    c.set(45, 27, 14);
    // Flower beds along the front
    for x in (6..44isize).step_by(2) {
        if (17..31).contains(&x) {
            continue;
        }
        c.set(x, 45, 4);
        c.set(x, 44, if x % 4 == 0 { 13 } else { 14 });
        c.set(x + 1, 45, 5);
    }
    c.encode()
}

pub(super) fn town_park_interior() -> String {
    // Hedged lawn seen from above: gazebo, oaks, benches, flower beds, picnic table.
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1f3d24", "#2f5e2c", "#3f7a35", "#74ad4c", "#80b856", "#2a5a2a", "#4f8f3f", "#f2efe4",
            "#557a74", "#3b5550", "#87593a", "#d8402f", "#f2c23a", "#5a3a24", "#b4b2aa",
        ],
    );
    c.rect(0, 0, 48, 48, 1);
    c.rect(1, 1, 46, 46, 2);
    for y in 1..47isize {
        for x in 1..47isize {
            if (x + y) % 5 == 0 {
                c.set(x, y, 3);
            }
        }
    }
    // Mown lawn in stripes
    for y in 4..44isize {
        for x in 4..44isize {
            c.set(x, y, if (x / 4) % 2 == 0 { 4 } else { 5 });
        }
    }
    // Gate in the hedge at the bottom centre
    for y in 44..48isize {
        for x in 20..28isize {
            c.set(x, y, if (x / 4) % 2 == 0 { 4 } else { 5 });
        }
    }
    // Gazebo roof from above: octagon with ridges and a finial
    c.circle(23.5, 16.5, 7.6, 7.6, 1);
    c.circle(23.5, 16.5, 6.6, 6.6, 9);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        for r in 1..7 {
            let x = (23.5 + a.cos() * r as f32).round() as isize;
            let y = (16.5 + a.sin() * r as f32).round() as isize;
            c.set(x, y, 10);
        }
    }
    c.rect(23, 16, 2, 2, 8);
    // Oaks in the corners
    for (tx, ty) in [(8.5f32, 8.5f32), (39.5, 8.5), (8.5, 34.5)] {
        c.circle(tx, ty, 5.6, 5.6, 1);
        c.circle(tx, ty, 4.8, 4.8, 6);
        c.circle(tx - 1.2, ty - 1.2, 2.8, 2.8, 7);
    }
    // Benches facing the gazebo
    for (bx, by) in [(12isize, 26isize), (30, 26)] {
        c.rect(bx, by, 7, 3, 1);
        c.hline(bx + 1, bx + 5, by + 1, 11);
    }
    // Flower beds
    for (fx, fy) in [(23.5f32, 30.5f32), (40.0, 22.0)] {
        c.circle(fx, fy, 3.2, 2.2, 14);
        for (dx, dy, col) in [(-2isize, 0isize, 12u8), (0, -1, 13), (2, 0, 12), (0, 1, 13), (-1, 1, 12), (1, -1, 12)] {
            c.set(fx as isize + dx, fy as isize + dy, col);
        }
    }
    // Picnic table
    c.rect(32, 34, 10, 2, 1);
    c.rect(31, 37, 12, 4, 1);
    c.rect(32, 38, 10, 2, 11);
    c.rect(32, 42, 10, 2, 1);
    // Lamp post and a stone birdbath
    c.circle(16.5, 39.5, 1.5, 1.5, 15);
    c.set(16, 39, 8);
    c.encode()
}

// ---------------------------------------------------------------------------
// Elementary School (footprint 4): red brick with a bell cupola, a flagpole and tall windows
// ---------------------------------------------------------------------------
pub(super) fn school_exterior() -> String {
    // 1 outline 2 brick 3 brick dark 4 mortar 5 white 6 white shadow 7 roof dark 8 roof mid
    // 9 roof light 10 window bright 11 window glow 12 gold 13 door green 14 flag blue 15 concrete
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#a8432f", "#7a2e22", "#c98a6e", "#f2efe4", "#c9c4b4", "#3d4650", "#5d6874",
            "#8792a0", "#fff3b8", "#eaa944", "#d9a43a", "#2f5d4a", "#2d4f9a", "#a3a29c",
        ],
    );
    // Brick facade
    c.rect(2, 16, 44, 27, 1);
    c.rect(3, 17, 42, 25, 2);
    for y in 17..42isize {
        if (y - 17) % 3 == 2 {
            c.hline(3, 44, y, 4);
        } else {
            let off = if ((y - 17) / 3) % 2 == 0 { 0 } else { 3 };
            for x in (3 + off..45).step_by(6) {
                c.set(x, y, 4);
            }
        }
    }
    recolor(&mut c, 40, 17, 44, 41, 2, 3);
    // Hipped slate roof with a white cornice
    c.shingled_roof(24, 8, 16, 16, 22, 1, 7, 8, 9, 5);
    c.rect(2, 16, 44, 2, 5);
    c.hline(2, 45, 17, 6);
    c.hline(2, 45, 15, 1);
    // Parapet name board on the roof
    c.rect(11, 8, 26, 7, 1);
    c.rect(12, 9, 24, 5, 5);
    let tw = Canvas::text_width("SCHOOL");
    c.text(12 + (24 - tw) / 2, 9, "SCHOOL", 2);
    // Bell cupola on the ridge
    c.rect(19, 3, 10, 1, 1);
    c.hline(21, 26, 2, 1);
    c.hline(22, 25, 1, 8);
    c.hline(23, 24, 0, 1);
    c.set(22, 2, 8);
    c.set(25, 2, 8);
    c.rect(20, 4, 8, 5, 1);
    c.rect(21, 4, 6, 4, 5);
    c.rect(22, 5, 4, 3, 1);
    c.rect(23, 5, 2, 2, 12);
    c.hline(22, 25, 7, 12);
    // Tall classroom windows
    for x in [3isize, 10, 32, 39] {
        c.rect(x, 20, 6, 15, 1);
        c.rect(x + 1, 21, 4, 13, 11);
        c.rect(x + 1, 21, 4, 6, 10);
        c.hline(x + 1, x + 4, 27, 5);
        c.hline(x, x + 5, 35, 5);
        c.hline(x, x + 5, 36, 6);
    }
    // Entrance: white portico with a pediment, columns and green double doors
    for (i, y) in (24..=27isize).enumerate() {
        let i = i as isize;
        c.hline(22 - i * 2, 25 + i * 2, y, if i == 0 { 1 } else { 5 });
        c.set(22 - i * 2, y, 1);
        c.set(25 + i * 2, y, 1);
    }
    c.hline(16, 31, 28, 1);
    for x in [17isize, 29] {
        c.rect(x - 1, 29, 4, 13, 1);
        c.vline(x, 29, 41, 5);
        c.vline(x + 1, 29, 41, 6);
    }
    c.rect(20, 29, 8, 13, 1);
    c.rect(21, 30, 6, 12, 13);
    c.vline(24, 30, 41, 1);
    c.rect(21, 31, 2, 3, 10);
    c.rect(25, 31, 2, 3, 10);
    c.set(23, 36, 12);
    c.set(25, 36, 12);
    // Steps
    c.rect(16, 42, 16, 2, 15);
    c.hline(16, 31, 42, 6);
    c.rect(14, 44, 20, 2, 15);
    c.hline(14, 33, 46, 1);
    c.hline(16, 31, 43, 1);
    // Flagpole with the flag
    c.vline(0, 1, 46, 6);
    c.set(0, 0, 12);
    for y in 2..=7isize {
        c.hline(1, 9, y, if y % 2 == 0 { 2 } else { 5 });
    }
    c.rect(1, 2, 4, 3, 14);
    c.encode()
}

pub(super) fn school_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#2a1f1a", "#efe3c4", "#9c6a3e", "#d9b98a", "#ccab7c", "#2f5a44", "#b53832",
            "#f4f4ee", "#c89a5c", "#6e4a30", "#3a78c2", "#d8402f", "#2f6fb0", "#3fa35a",
            "#f2c23a",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Chalkboard with the day's lesson, a wall clock, and a strip of the alphabet
    c.rect(11, 0, 26, 8, 1);
    c.rect(12, 1, 24, 6, 6);
    c.text(14, 2, "ABC", 8);
    c.hline(28, 33, 3, 8);
    c.hline(28, 31, 5, 8);
    c.hline(12, 35, 7, 10);
    c.circle(42.5, 3.5, 2.2, 2.2, 1);
    c.circle(42.5, 3.5, 1.5, 1.5, 8);
    c.set(42, 3, 1);
    c.set(42, 2, 1);
    for (i, x) in (3..10isize).step_by(2).enumerate() {
        c.rect(x, 2, 1, 2, [12u8, 15, 14, 13][i % 4]);
    }
    // Teacher's desk with an apple
    c.rect(16, 10, 16, 5, 1);
    c.rect(17, 11, 14, 3, 9);
    c.set(29, 11, 12);
    c.set(29, 10, 14);
    c.rect(18, 11, 3, 2, 8);
    // Rows of pupils' desks with their chairs
    for y in [19isize, 27, 35] {
        for x in [7isize, 21, 35] {
            c.rect(x, y, 7, 4, 1);
            c.rect(x + 1, y + 1, 5, 2, 9);
            c.rect(x + 2, y + 4, 3, 2, 11);
        }
    }
    // Globe on a stand and the cubbies
    c.circle(5.5, 12.5, 2.6, 2.6, 1);
    c.circle(5.5, 12.5, 1.9, 1.9, 13);
    c.set(5, 12, 14);
    c.set(6, 13, 14);
    c.rect(42, 14, 4, 22, 1);
    for y in (15..35isize).step_by(3) {
        c.rect(43, y, 2, 2, [12u8, 11, 15, 14][((y / 3) % 4) as usize]);
    }
    c.encode()
}

// ---------------------------------------------------------------------------
// Baseball Field (footprint 4): diamond, light towers, scoreboard, bleachers and dugout
// ---------------------------------------------------------------------------
pub(super) fn baseball_field_exterior() -> String {
    // 1 outline 2 grass 3 grass light 4 dirt 5 dirt dark 6 chalk white 7 fence green
    // 8 fence cap yellow 9 steel 10 steel dark 11 lamp 12 board green 13 amber 14 silver 15 roof red
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#6fa64a", "#86bd58", "#c08a55", "#9c6a3e", "#f4f4ee", "#2f5e3a", "#f2c23a",
            "#9aa0a6", "#5c6268", "#fff7c2", "#1f3d2c", "#eaa944", "#c4cad0", "#a8432f",
        ],
    );
    // Outfield grass in mown bands
    for y in 17..47isize {
        c.hline(4, 43, y, if (y / 3) % 2 == 0 { 2 } else { 3 });
    }
    // Skinned infield diamond with infield grass and the pitcher's mound
    for y in 18..44isize {
        for x in 4..44isize {
            let dx = (x as f32 - 23.5).abs();
            let dy = (y as f32 - 31.0).abs();
            if dx / 17.0 + dy / 11.0 <= 1.0 {
                c.set(x, y, 4);
                if dx / 11.5 + (y as f32 - 31.5).abs() / 7.0 <= 1.0 {
                    c.set(x, y, if (y / 3) % 2 == 0 { 2 } else { 3 });
                }
            }
        }
    }
    c.circle(23.5, 31.0, 2.4, 1.5, 4);
    c.hline(23, 24, 31, 6);
    // Bases and home plate
    for (x, y) in [(23isize, 21isize), (7, 31), (39, 31)] {
        c.rect(x, y, 2, 1, 6);
    }
    c.hline(22, 25, 40, 6);
    c.hline(23, 24, 41, 6);
    // Foul lines
    c.line(22, 41, 4, 29, 6);
    c.line(25, 41, 43, 29, 6);
    // Scoreboard on posts behind the outfield fence
    c.rect(11, 0, 26, 14, 1);
    c.rect(12, 1, 24, 12, 12);
    c.text(13, 2, "HOME", 6);
    c.text(33, 2, "3", 13);
    c.text(13, 8, "GUEST", 6);
    c.text(33, 8, "2", 13);
    // Outfield fence
    c.rect(3, 13, 42, 5, 1);
    c.rect(4, 14, 40, 3, 7);
    c.hline(4, 43, 14, 8);
    // Light towers
    for (px, bank) in [(2isize, 0isize), (44, 42)] {
        c.vline(px, 5, 44, 10);
        c.vline(px + 1, 5, 44, 9);
        c.rect(bank, 0, 6, 5, 1);
        c.rect(bank + 1, 1, 4, 3, 11);
        c.vline(bank + 3, 1, 3, 9);
        c.hline(bank + 1, bank + 4, 2, 9);
    }
    // Aluminium bleachers along the third-base line, a dugout on the first-base side
    c.rect(4, 34, 11, 10, 1);
    for (i, y) in [35isize, 38, 41].into_iter().enumerate() {
        let i = i as isize;
        c.hline(5 - i, 13, y, 14);
        c.hline(5 - i, 13, y + 1, 10);
        c.hline(5 - i, 13, y + 2, 9);
    }
    c.rect(34, 35, 11, 9, 1);
    c.rect(35, 35, 9, 2, 15);
    c.rect(35, 37, 9, 4, 1);
    c.hline(36, 42, 39, 4);
    c.rect(35, 41, 9, 2, 9);
    // Chain-link backstop behind home plate
    c.hline(14, 33, 42, 10);
    for x in [14isize, 20, 27, 33] {
        c.vline(x, 42, 47, 10);
    }
    for y in 43..48isize {
        for x in 15..33isize {
            if (x + y) % 3 == 0 || (x - y).rem_euclid(3) == 0 {
                c.set(x, y, 14);
            }
        }
    }
    c.encode()
}

pub(super) fn baseball_field_interior() -> String {
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1f2a1f", "#2f5e3a", "#f2c23a", "#6fa64a", "#7ab354", "#c08a55", "#9c6a3e", "#f4f4ee",
            "#9aa0a6", "#5c6268", "#a8432f", "#d9b27a", "#c4cad0", "#1f3d2c", "#eaa944",
        ],
    );
    // Outfield fence round the edge, gate at the bottom
    c.rect(0, 0, 48, 48, 1);
    c.rect(1, 1, 46, 46, 2);
    c.hline(1, 46, 3, 3);
    for y in 4..45isize {
        for x in 4..44isize {
            c.set(x, y, if (x / 4) % 2 == 0 { 4 } else { 5 });
        }
    }
    for y in 45..48isize {
        for x in 20..28isize {
            c.set(x, y, if (x / 4) % 2 == 0 { 4 } else { 5 });
        }
    }
    // Scoreboard over the centre-field fence
    c.rect(16, 0, 16, 3, 14);
    for x in (18..31isize).step_by(3) {
        c.set(x, 1, 15);
    }
    // Infield: dirt base paths round the infield grass, the mound, bases and home plate
    let (cx, cy) = (23.5f32, 25.5f32);
    for y in 10..42isize {
        for x in 6..42isize {
            let d = (x as f32 - cx).abs() + (y as f32 - cy).abs();
            if d <= 13.0 && d > 9.0 {
                c.set(x, y, 6);
            }
        }
    }
    c.circle(cx, cy, 2.2, 2.2, 6);
    c.hline(23, 24, 25, 8);
    for (x, y) in [(23isize, 13isize), (10, 25), (36, 25), (23, 37)] {
        c.rect(x, y, 2, 2, 8);
    }
    // Foul lines out to the corners
    c.line(22, 38, 5, 21, 8);
    c.line(25, 38, 42, 21, 8);
    // Dugouts either side of home, bleachers down the left-field line
    c.rect(4, 40, 12, 4, 1);
    c.rect(5, 41, 10, 2, 11);
    c.rect(32, 40, 12, 4, 1);
    c.rect(33, 41, 10, 2, 11);
    c.rect(4, 6, 4, 14, 1);
    for y in (7..19isize).step_by(2) {
        c.hline(5, 6, y, 13);
    }
    // A bat and a bucket of balls by the first-base dugout
    c.line(35, 36, 40, 34, 12);
    c.circle(41.5, 37.5, 1.5, 1.5, 9);
    c.set(41, 37, 8);
    c.encode()
}

// ---------------------------------------------------------------------------
// Community Church (footprint 3): white clapboard with a steeple, cross and stained glass
// ---------------------------------------------------------------------------
pub(super) fn church_exterior() -> String {
    // 1 outline 2 white 3 white shadow 4 roof dark 5 roof mid 6 roof light 7 door red
    // 8 door dark 9 glass blue 10 glass red 11 glass yellow 12 glass green 13 louvre dark
    // 14 concrete 15 shrub
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#f2efe4", "#c9c4b4", "#3d4650", "#5d6874", "#8792a0", "#a8322c", "#6e1f1c",
            "#3a78c2", "#d8402f", "#f2c23a", "#3fa35a", "#4a4a50", "#a3a29c", "#3f7a45",
        ],
    );
    // Nave: front gable and clapboard walls either side of the tower
    front_gable(&mut c, 23, 16, 28, 20, 1, 4, 2);
    c.rect(3, 28, 42, 16, 1);
    lap_siding(&mut c, 4, 29, 43, 42, 2, 3, 3);
    for x in [7isize, 36] {
        lancet(&mut c, x, 30, 12, 1, &[10, 11, 9, 12]);
    }
    // Steeple tower: base with the doors, a rose window, the belfry, then the spire and cross
    c.rect(17, 19, 14, 25, 1);
    lap_siding(&mut c, 18, 20, 29, 42, 2, 3, 3);
    c.vline(29, 20, 42, 3);
    c.hline(16, 31, 27, 1);
    c.hline(17, 30, 28, 3);
    c.circle(23.5, 23.5, 2.8, 2.8, 1);
    c.circle(23.5, 23.5, 2.0, 2.0, 9);
    c.rect(23, 23, 2, 2, 11);
    c.set(23, 21, 10);
    c.set(24, 26, 12);
    // Belfry with louvred openings
    c.rect(18, 11, 12, 9, 1);
    c.rect(19, 12, 10, 7, 2);
    c.hline(17, 30, 11, 1);
    c.hline(17, 30, 19, 1);
    for x in [20isize, 25] {
        c.rect(x, 13, 3, 5, 13);
        for y in [14isize, 16] {
            c.hline(x, x + 2, y, 3);
        }
    }
    // Spire
    for y in 3..=10isize {
        let k = y - 3;
        let (x0, x1) = (23 - k / 2 - k % 2, 24 + k / 2 + k % 2);
        c.hline(x0, x1, y, 5);
        c.hline(x0, 23, y, 6);
        c.set(x0, y, 1);
        c.set(x1, y, 1);
    }
    c.hline(17, 30, 10, 1);
    // Cross on top
    c.vline(23, 0, 3, 11);
    c.vline(24, 0, 3, 1);
    c.hline(22, 25, 1, 11);
    // Red double doors under a fanlight
    c.rect(20, 31, 8, 13, 1);
    c.rect(21, 30, 6, 1, 1);
    c.rect(21, 31, 6, 2, 11);
    c.vline(24, 31, 32, 1);
    c.rect(21, 33, 6, 11, 7);
    c.vline(24, 33, 43, 8);
    c.set(23, 38, 11);
    c.set(25, 38, 11);
    // Steps and shrubs
    c.rect(18, 44, 12, 1, 14);
    c.rect(16, 45, 16, 2, 14);
    c.hline(16, 31, 47, 1);
    for sx in [5.5f32, 42.5] {
        c.circle(sx, 43.5, 3.0, 2.4, 1);
        c.circle(sx, 43.5, 2.2, 1.6, 15);
    }
    c.encode()
}

pub(super) fn church_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#2a1f1a", "#efe8d8", "#9c6a3e", "#c9a06c", "#bb925e", "#5a3a24", "#9a2a2a",
            "#7a5034", "#f8f4ec", "#d9a43a", "#3a78c2", "#d8402f", "#f2c23a", "#3f7a45",
            "#b6c2ca",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Stained-glass windows and a gold cross on the north wall
    for x in [5isize, 38] {
        c.rect(x, 1, 5, 7, 1);
        for (i, y) in (2..7isize).enumerate() {
            c.hline(x + 1, x + 3, y, [11u8, 13, 12, 14, 11][i]);
        }
    }
    c.rect(22, 1, 4, 7, 1);
    c.vline(23, 1, 6, 10);
    c.vline(24, 1, 6, 10);
    c.hline(21, 26, 3, 10);
    // Altar with candles, pulpit, organ, flowers
    c.rect(15, 10, 18, 5, 1);
    c.rect(16, 11, 16, 3, 9);
    c.hline(16, 31, 13, 10);
    for x in [17isize, 30] {
        c.set(x, 10, 13);
        c.set(x, 11, 10);
    }
    c.rect(5, 10, 6, 6, 1);
    c.rect(6, 11, 4, 4, 8);
    c.rect(37, 9, 8, 7, 1);
    c.rect(38, 10, 6, 5, 6);
    for x in (38..44isize).step_by(2) {
        c.vline(x, 10, 12, 15);
    }
    for fx in [13.5f32, 34.5] {
        c.circle(fx, 12.0, 1.4, 1.4, 14);
        c.set(fx as isize, 11, 12);
    }
    // Pews either side of the centre aisle
    for y in (18..=38isize).step_by(5) {
        for x in [4isize, 28] {
            c.rect(x, y, 16, 3, 1);
            c.rect(x + 1, y + 1, 14, 1, 8);
            c.hline(x + 1, x + 14, y, 6);
        }
    }
    c.encode()
}

// ---------------------------------------------------------------------------
// Antique Shop (footprint 3): a run-down false front with peeling paint and a fallen letter
// ---------------------------------------------------------------------------
pub(super) fn antique_shop_exterior() -> String {
    // 1 outline 2 faded teal 3 teal shadow 4 bare wood 5 bare wood dark 6 sign cream
    // 7 faded red 8 rust 9 rust light 10 dusty glass 11 dim glow 12 plank 13 weeds
    // 14 dark wood 15 door
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#8fa8a0", "#6f8580", "#a39c8c", "#6e675a", "#d8ccae", "#8a4a3a", "#9a5a34",
            "#c27a48", "#4a5458", "#a0905a", "#7a5a3a", "#5f8a3a", "#5a3a24", "#4f3322",
        ],
    );
    // Stepped false front, faded paint on old boards
    c.rect(5, 6, 38, 38, 1);
    c.rect(6, 7, 36, 36, 2);
    c.rect(14, 2, 20, 5, 1);
    c.rect(15, 3, 18, 5, 2);
    for x in (9..42isize).step_by(4) {
        c.vline(x, 7, 42, 3);
        if (15..=32).contains(&x) {
            c.vline(x, 3, 6, 3);
        }
    }
    // Peeling patches down to grey boards
    for (x, y, w, h) in [(7isize, 29isize, 5isize, 5isize), (35, 8, 6, 7), (30, 38, 7, 3), (16, 3, 5, 3), (6, 19, 3, 4)] {
        c.rect(x, y, w, h, 4);
        c.hline(x, x + w - 1, y + h - 1, 5);
        c.set(x + w - 1, y, 5);
    }
    // Crooked sign; the last S has come loose and hangs off it
    c.rect(8, 9, 32, 10, 1);
    c.rect(9, 10, 30, 8, 6);
    c.hline(9, 38, 17, 4);
    c.text(9, 11, "ANTIQUE", 7);
    c.text(36, 13, "S", 7);
    c.set(37, 12, 1);
    // Rusty tin awning sagging at one end, a sheet hanging loose
    c.rect(3, 21, 42, 4, 1);
    c.hline(4, 43, 22, 9);
    c.hline(4, 43, 23, 8);
    for x in (5..44isize).step_by(3) {
        c.set(x, 22, 8);
    }
    for x in 33..=44isize {
        let sag = (x - 32) / 4;
        c.vline(x, 21, 24 + sag, 8);
        c.set(x, 25 + sag, 1);
    }
    c.line(41, 26, 44, 31, 8);
    c.line(42, 26, 45, 31, 1);
    c.rect(18, 22, 3, 1, 1);
    // Boarded-up window
    c.rect(7, 27, 12, 11, 1);
    c.rect(8, 28, 10, 9, 10);
    c.line(8, 28, 17, 36, 12);
    c.line(9, 28, 17, 35, 12);
    c.line(8, 36, 17, 28, 12);
    c.rect(7, 31, 12, 2, 12);
    c.hline(7, 18, 33, 1);
    // Dusty display window with old junk inside, the glass cracked
    c.rect(29, 27, 12, 11, 1);
    c.rect(30, 28, 10, 9, 11);
    c.rect(30, 28, 10, 3, 10);
    c.circle(33.0, 31.0, 2.0, 1.4, 14);
    c.vline(33, 32, 35, 14);
    c.rect(36, 33, 3, 4, 14);
    c.line(31, 28, 35, 34, 6);
    c.line(35, 34, 38, 31, 6);
    // Door with a dim window
    c.rect(21, 27, 7, 17, 1);
    c.rect(22, 28, 5, 15, 15);
    c.rect(22, 29, 5, 4, 11);
    c.vline(24, 29, 32, 1);
    c.set(26, 36, 9);
    // Sagging boardwalk with a broken board
    c.rect(1, 43, 46, 4, 1);
    c.hline(2, 45, 44, 12);
    c.hline(2, 45, 45, 14);
    for x in (4..46isize).step_by(5) {
        c.vline(x, 44, 45, 1);
    }
    c.rect(31, 44, 4, 2, 1);
    // Junk on the porch: rocking chair, wagon wheel, crate
    c.vline(2, 33, 43, 14);
    c.hline(2, 6, 38, 14);
    c.vline(6, 38, 42, 14);
    c.line(1, 43, 7, 42, 14);
    c.circle(44.0, 38.0, 3.6, 3.6, 14);
    c.circle(44.0, 38.0, 2.6, 2.6, 0);
    c.line(44, 35, 44, 41, 14);
    c.line(41, 38, 47, 38, 14);
    c.rect(11, 38, 6, 5, 1);
    c.rect(12, 39, 4, 3, 12);
    // Weeds
    for (x, h) in [(5isize, 3isize), (9, 2), (19, 3), (29, 2), (37, 3), (46, 4)] {
        c.vline(x, 46 - h, 46, 13);
        c.set(x - 1, 46 - h + 1, 13);
    }
    c.encode()
}

pub(super) fn antique_shop_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#241a14", "#c8b89a", "#7a5a3a", "#b08a60", "#a17c54", "#5a3a24", "#8a6a5a",
            "#c9a040", "#9fb4bc", "#d8d8d0", "#8e2d29", "#4f7a45", "#ece6d6", "#e6d8a8",
            "#87593a",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Old paintings in gilt frames, a mirror, a mounted clock
    for (x, w, col) in [(12isize, 7isize, 12u8), (21, 5, 9), (30, 8, 11)] {
        c.rect(x, 1, w, 6, 8);
        c.rect(x + 1, 2, w - 2, 4, col);
    }
    // Grandfather clock
    c.rect(3, 2, 6, 14, 1);
    c.rect(4, 3, 4, 12, 6);
    c.circle(5.5, 5.5, 1.4, 1.4, 14);
    c.vline(5, 9, 13, 8);
    // Glass display counter of old jewellery, with the till
    c.rect(13, 11, 22, 6, 1);
    c.rect(14, 12, 20, 4, 9);
    for (x, y) in [(16isize, 13isize), (19, 14), (23, 13), (26, 14), (30, 13)] {
        c.set(x, y, 8);
    }
    c.rect(29, 9, 5, 3, 1);
    c.rect(30, 10, 3, 1, 8);
    // Shelves crammed with odds and ends along the east wall
    c.rect(40, 10, 6, 32, 1);
    c.rect(41, 11, 4, 30, 6);
    for y in (12..40isize).step_by(4) {
        c.hline(41, 44, y + 2, 1);
        c.set(41, y, 13);
        c.set(42, y + 1, 8);
        c.set(43, y, 11);
        c.set(44, y + 1, 12);
    }
    // Gramophone, a red velvet armchair, a steamer trunk, a stack of chairs, a lamp
    c.circle(9.5, 22.5, 3.0, 3.0, 8);
    c.circle(9.5, 22.5, 1.6, 1.6, 6);
    c.rect(7, 25, 5, 3, 15);
    c.rect(4, 31, 10, 6, 1);
    c.rect(5, 32, 8, 4, 11);
    c.hline(5, 12, 32, 15);
    c.rect(28, 33, 9, 6, 1);
    c.rect(29, 34, 7, 4, 15);
    c.vline(31, 34, 37, 8);
    c.vline(34, 34, 37, 8);
    c.rect(18, 36, 5, 5, 1);
    c.rect(19, 37, 3, 3, 15);
    c.circle(34.0, 24.0, 2.4, 2.4, 12);
    c.set(34, 24, 14);
    // Cobwebs in the corners
    for (x, y, dx) in [(2isize, 9isize, 1isize), (45, 9, -1)] {
        for k in 0..4 {
            c.set(x + dx * k, y + 3 - k, 10);
        }
        c.set(x + dx, y + 1, 10);
    }
    c.encode()
}

// ---------------------------------------------------------------------------
// Old Trailer (footprint 3): a junky single-wide on cinder blocks, tarp on the roof
// ---------------------------------------------------------------------------
pub(super) fn old_trailer_exterior() -> String {
    // 1 outline 2 cream 3 cream shadow 4 faded turquoise 5 rust 6 tarp 7 tarp light
    // 8 aluminium 9 dark 10 glass 11 glow 12 cinder block 13 flamingo pink 14 weeds 15 foil
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#e0d8c0", "#b8ae94", "#5f9a94", "#9a5a34", "#2f6fb0", "#4f8fd0", "#a8aeb2",
            "#2c2c30", "#46525a", "#d9b25a", "#8a8a86", "#e87aa0", "#5f8a3a", "#d8dde0",
        ],
    );
    // Dark gap under the trailer, cinder-block piers
    c.rect(4, 37, 40, 4, 9);
    for x in [6isize, 14, 31, 38] {
        c.rect(x, 37, 5, 6, 1);
        c.rect(x + 1, 38, 3, 4, 12);
        c.set(x + 2, 39, 9);
    }
    // Body: rounded box with ribbed siding and a faded stripe
    c.rect(3, 19, 42, 19, 1);
    lap_siding(&mut c, 4, 20, 43, 36, 2, 3, 3);
    for (x, y) in [(3isize, 19isize), (44, 19), (3, 37), (44, 37)] {
        c.set(x, y, 0);
    }
    c.hline(4, 43, 20, 8);
    c.rect(4, 31, 40, 2, 4);
    c.rect(11, 31, 3, 2, 2);
    c.set(12, 32, 5);
    c.rect(28, 31, 2, 1, 2);
    c.hline(4, 43, 36, 3);
    // A dent and rust streaks
    c.hline(15, 18, 33, 3);
    c.hline(16, 17, 34, 3);
    for (x, y0, y1) in [(9isize, 29isize, 33isize), (33, 29, 31), (41, 21, 24), (19, 21, 23)] {
        c.vline(x, y0, y1, 5);
    }
    // Windows: one cracked and taped up, one foiled over, one with a light on
    c.rect(6, 23, 9, 6, 1);
    c.rect(7, 24, 7, 4, 10);
    c.line(7, 24, 13, 27, 15);
    c.line(7, 27, 13, 24, 15);
    c.rect(30, 23, 9, 6, 1);
    c.rect(31, 24, 7, 4, 15);
    c.set(33, 25, 8);
    c.set(36, 26, 8);
    c.set(34, 27, 8);
    c.rect(40, 23, 4, 5, 1);
    c.rect(41, 24, 2, 3, 11);
    // Aluminium door up rickety cinder-block steps
    c.rect(20, 22, 7, 16, 1);
    c.rect(21, 23, 5, 14, 8);
    c.rect(21, 24, 5, 3, 10);
    c.set(25, 30, 1);
    c.rect(20, 38, 7, 3, 1);
    c.rect(21, 39, 5, 1, 12);
    c.rect(18, 41, 11, 3, 1);
    c.rect(19, 42, 9, 1, 12);
    c.set(21, 42, 9);
    c.set(25, 42, 9);
    // Blue tarp over a leaky roof, weighed down with old tyres
    c.rect(5, 14, 21, 7, 1);
    c.rect(6, 15, 19, 5, 6);
    for x in (8..25isize).step_by(4) {
        c.vline(x, 15, 19, 7);
    }
    c.rect(7, 20, 4, 3, 6);
    c.rect(18, 20, 5, 2, 6);
    c.vline(7, 20, 22, 1);
    c.vline(22, 20, 21, 1);
    for tx in [10.5f32, 20.5] {
        c.circle(tx, 14.5, 2.8, 1.6, 9);
        c.rect(tx as isize - 1, 14, 2, 1, 1);
    }
    // Satellite dish
    c.vline(37, 14, 19, 8);
    c.circle(35.5, 12.5, 3.6, 3.2, 1);
    c.circle(35.5, 12.5, 2.6, 2.2, 15);
    c.set(35, 12, 8);
    // Propane tank on the end
    c.rect(45, 29, 3, 8, 1);
    c.rect(46, 30, 1, 6, 15);
    // Junk in the yard: a pink flamingo, a tyre, a lawn chair, a kettle grill, beer cans
    c.vline(3, 38, 40, 13);
    c.set(4, 38, 13);
    c.set(5, 38, 1);
    c.circle(2.5, 41.5, 1.8, 1.2, 13);
    c.vline(2, 43, 46, 1);
    c.circle(13.0, 45.0, 3.2, 1.6, 9);
    c.circle(13.0, 45.0, 1.4, 0.6, 0);
    c.vline(31, 43, 47, 2);
    c.hline(31, 34, 45, 2);
    c.vline(34, 45, 47, 2);
    c.hline(31, 33, 44, 3);
    c.circle(44.5, 42.5, 2.5, 2.0, 9);
    c.line(43, 44, 42, 47, 9);
    c.line(46, 44, 47, 47, 9);
    for (x, y) in [(17isize, 46isize), (29, 45), (37, 47)] {
        c.set(x, y, 15);
        c.set(x + 1, y, 5);
    }
    // Weeds along the skirt
    for (x, h) in [(5isize, 3isize), (12, 2), (29, 3), (36, 2)] {
        c.vline(x, 42 - h, 42, 14);
    }
    c.encode()
}

pub(super) fn old_trailer_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#241a14", "#8a6038", "#6a4628", "#d8c890", "#ccbb82", "#a8643a", "#5a5a3a",
            "#6e3e22", "#4a4a50", "#6ab0d0", "#c4ccd2", "#c8322c", "#d8d0b8", "#2f6fb0",
            "#5f8a3a",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Fake wood panelling and a water stain
    for x in (4..46isize).step_by(4) {
        c.vline(x, 2, 7, 3);
    }
    c.circle(17.0, 3.0, 2.0, 1.2, 3);
    // Saggy couch facing an old TV on a milk crate
    c.rect(4, 10, 15, 6, 1);
    c.rect(5, 11, 13, 4, 6);
    c.vline(9, 12, 14, 8);
    c.vline(13, 12, 14, 8);
    c.set(7, 12, 12);
    c.rect(7, 21, 9, 6, 1);
    c.rect(8, 22, 7, 4, 9);
    c.rect(9, 22, 5, 3, 10);
    c.rect(8, 27, 7, 4, 14);
    c.hline(8, 14, 29, 1);
    // Kitchenette: stove, sink piled with dishes
    c.rect(29, 9, 17, 6, 1);
    c.rect(30, 10, 15, 4, 3);
    c.rect(31, 10, 5, 4, 9);
    c.set(32, 11, 1);
    c.set(34, 12, 1);
    c.rect(39, 10, 5, 3, 11);
    c.set(40, 11, 13);
    c.set(42, 11, 12);
    // Folding table, two chairs, an overflowing ashtray
    c.rect(31, 22, 9, 6, 1);
    c.rect(32, 23, 7, 4, 13);
    c.set(35, 24, 9);
    for x in [29isize, 40] {
        c.rect(x, 24, 2, 3, 14);
    }
    // Mattress on the floor
    c.rect(3, 34, 13, 9, 1);
    c.rect(4, 35, 11, 7, 13);
    c.rect(5, 36, 4, 2, 11);
    c.circle(11.0, 39.0, 1.6, 1.0, 5);
    // Beer cans everywhere, a trash bag, a box fan
    for (x, y) in [(21isize, 17isize), (24, 31), (28, 37), (37, 33), (19, 40), (26, 13)] {
        c.set(x, y, 11);
        c.set(x, y + 1, 12);
    }
    c.circle(42.5, 30.5, 2.5, 2.5, 1);
    c.circle(42.0, 30.0, 1.4, 1.4, 9);
    c.rect(38, 37, 6, 6, 1);
    c.rect(39, 38, 4, 4, 9);
    c.line(39, 38, 42, 41, 11);
    c.line(39, 41, 42, 38, 11);
    c.encode()
}

// ---------------------------------------------------------------------------
// Loggers Bar (footprint 3): dark plank false front, neon BAR sign, axes and a crosscut saw
// ---------------------------------------------------------------------------
pub(super) fn loggers_bar_exterior() -> String {
    // 1 outline 2 wood dark 3 wood mid 4 wood light 5 cream 6 neon red 7 neon glow
    // 8 dark glass 9 neon blue 10 amber 11 steel 12 tin dark 13 tin light 14 keg 15 neon green
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#3a2618", "#5a3a24", "#7a5034", "#e8dcc0", "#ff5a48", "#8e2d29", "#2a2430",
            "#5ad0ff", "#eaa944", "#9aa0a6", "#3d4650", "#7f8a94", "#87593a", "#7cf05a",
        ],
    );
    // Stovepipe
    c.rect(38, 0, 3, 6, 1);
    c.vline(39, 1, 5, 13);
    // Plank false front
    c.rect(3, 5, 42, 39, 1);
    c.rect(4, 6, 40, 37, 3);
    for x in (4..44isize).step_by(4) {
        c.vline(x, 7, 42, 2);
        c.vline(x + 1, 7, 42, 4);
    }
    c.rect(2, 4, 44, 3, 1);
    c.hline(3, 44, 5, 4);
    // Carved LOGGERS board
    c.rect(8, 8, 32, 8, 1);
    c.rect(9, 9, 30, 6, 2);
    let tw = Canvas::text_width("LOGGERS");
    c.text(9 + (30 - tw) / 2, 10, "LOGGERS", 5);
    // Neon BAR sign glowing on a dark board
    c.rect(10, 17, 28, 13, 1);
    c.rect(11, 18, 26, 11, 8);
    let bw = Canvas::text_width_scaled("BAR", 2);
    let (bx, by) = (11 + (26 - bw) / 2, 19);
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        c.text_scaled(bx + dx, by + dy, "BAR", 7, 2);
    }
    c.text_scaled(bx, by, "BAR", 6, 2);
    // Crossed felling axes on the left, a crosscut saw on the right
    c.line(4, 18, 9, 28, 14);
    c.line(9, 18, 4, 28, 14);
    c.rect(3, 17, 2, 2, 11);
    c.rect(8, 17, 2, 2, 11);
    c.rect(40, 16, 3, 13, 1);
    c.rect(41, 17, 1, 11, 11);
    for y in (17..28isize).step_by(2) {
        c.set(42, y, 13);
    }
    c.rect(40, 14, 3, 2, 14);
    c.rect(40, 29, 3, 2, 14);
    // Windows with neon beer signs
    for x in [5isize, 32] {
        c.rect(x, 31, 11, 9, 1);
        c.rect(x + 1, 32, 9, 7, 8);
    }
    c.rect(8, 34, 3, 3, 10);
    c.hline(8, 10, 33, 5);
    c.set(11, 35, 10);
    c.hline(13, 14, 34, 9);
    c.set(13, 36, 9);
    for (i, x) in (34..41isize).enumerate() {
        c.set(x, 35 + (i as isize % 2), 15);
    }
    c.hline(35, 39, 33, 9);
    // Heavy plank door with iron straps
    c.rect(19, 31, 10, 13, 1);
    c.rect(20, 32, 8, 12, 14);
    c.vline(22, 32, 43, 2);
    c.vline(25, 32, 43, 2);
    for y in [34isize, 40] {
        c.hline(20, 27, y, 11);
    }
    c.set(26, 37, 11);
    // Boardwalk, a bench and two kegs
    c.rect(1, 44, 46, 3, 1);
    c.hline(2, 45, 45, 4);
    for x in (5..46isize).step_by(6) {
        c.set(x, 45, 2);
    }
    c.hline(5, 15, 41, 4);
    c.hline(5, 15, 42, 1);
    c.vline(6, 42, 43, 1);
    c.vline(14, 42, 43, 1);
    for kx in [32isize, 37] {
        c.rect(kx, 39, 5, 5, 1);
        c.rect(kx + 1, 40, 3, 3, 14);
        c.hline(kx + 1, kx + 3, 41, 11);
    }
    c.encode()
}

pub(super) fn loggers_bar_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#1e1612", "#6a4628", "#4a3020", "#8a6040", "#7e5638", "#3a2618", "#8e2d29",
            "#a8784a", "#3fa35a", "#eaa944", "#2f7a4a", "#ff5a48", "#c4ccd2", "#ffd860",
            "#e8dcc0",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Back bar: bottles on shelves, a mirror, a neon sign and a dartboard
    for x in (3..26isize).step_by(2) {
        c.set(x, 2, [9u8, 10, 15, 9][((x / 2) % 4) as usize]);
        c.set(x, 4, [10u8, 9, 9, 15][((x / 2) % 4) as usize]);
    }
    c.hline(2, 25, 3, 6);
    c.hline(2, 25, 5, 6);
    c.rect(11, 1, 8, 4, 13);
    c.text(27, 2, "BAR", 12);
    c.circle(42.5, 3.5, 2.2, 2.2, 7);
    c.circle(42.5, 3.5, 1.2, 1.2, 15);
    c.set(42, 3, 12);
    // The bar counter with beer taps, and stools
    c.rect(3, 10, 30, 5, 1);
    c.rect(4, 11, 28, 2, 8);
    c.hline(4, 31, 13, 6);
    for x in [10isize, 12, 14] {
        c.set(x, 10, 13);
    }
    for sx in [6.5f32, 11.5, 16.5, 21.5, 26.5] {
        c.circle(sx, 17.0, 1.5, 1.5, 1);
        c.set(sx as isize, 17, 12);
    }
    // Pool table
    c.rect(26, 22, 16, 10, 1);
    c.rect(27, 23, 14, 8, 6);
    c.rect(28, 24, 12, 6, 11);
    for (x, y) in [(28isize, 24isize), (39, 24), (28, 29), (39, 29), (33, 24), (34, 29)] {
        c.set(x, y, 1);
    }
    for (x, y, col) in [(31isize, 26isize, 15u8), (35, 27, 12), (36, 25, 10), (37, 27, 9)] {
        c.set(x, y, col);
    }
    c.line(29, 28, 34, 26, 14);
    // Round tables with chairs
    for (tx, ty) in [(8.5f32, 25.5f32), (8.5, 36.5)] {
        c.circle(tx, ty, 3.0, 3.0, 1);
        c.circle(tx, ty, 2.2, 2.2, 8);
        c.set(tx as isize, ty as isize, 10);
        for (dx, dy) in [(-4.5f32, 0.0f32), (4.5, 0.0)] {
            c.circle(tx + dx, ty + dy, 1.1, 1.1, 6);
        }
    }
    // Jukebox glowing in the corner
    c.rect(39, 36, 7, 8, 1);
    c.rect(40, 37, 5, 6, 14);
    c.hline(40, 44, 39, 12);
    c.rect(41, 40, 3, 2, 6);
    c.encode()
}

// ---------------------------------------------------------------------------
// Craftsman House (footprint 3): low front gable, deep porch, tapered columns on stone piers
// ---------------------------------------------------------------------------
#[allow(dead_code)]
pub(super) fn craftsman_house_exterior() -> String {
    // 1 outline 2 olive siding 3 siding shadow 4 cream trim 5 trim shadow 6 roof dark
    // 7 roof mid 8 roof light 9 stone 10 stone dark 11 window bright 12 window glow 13 door
    // 14 shrub 15 chimney brick
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#7a8a5a", "#5e6c44", "#efe3c4", "#cbbf9f", "#4a3a30", "#6e5444", "#8e7058",
            "#8a8478", "#66615a", "#fff3b8", "#eaa944", "#87593a", "#3f7a45", "#a8543a",
        ],
    );
    // Chimney (behind the roof)
    c.rect(35, 4, 5, 12, 1);
    c.rect(36, 5, 3, 11, 15);
    c.hline(34, 40, 4, 1);
    // Walls
    c.rect(4, 20, 40, 23, 1);
    lap_siding(&mut c, 5, 21, 42, 42, 2, 3, 2);
    // Main front gable: wide eaves, shingled gable, attic vent window
    front_gable(&mut c, 23, 7, 21, 23, 1, 7, 2);
    for y in (10..21isize).step_by(2) {
        recolor(&mut c, 3, y, 44, y, 2, 3);
    }
    c.rect(18, 14, 12, 5, 1);
    c.rect(19, 15, 10, 3, 12);
    c.vline(22, 15, 17, 1);
    c.vline(25, 15, 17, 1);
    // Knee braces under the eaves
    for (x, dx) in [(3isize, 1isize), (44, -1)] {
        c.set(x, 22, 4);
        c.set(x + dx, 22, 4);
        c.set(x + dx, 23, 4);
    }
    // Porch roof across the front
    c.rect(1, 23, 46, 4, 1);
    c.hline(2, 45, 24, 8);
    c.hline(2, 45, 25, 7);
    c.hline(1, 46, 26, 4);
    // Windows either side of the door: craftsman upper sashes
    for x in [8isize, 30] {
        c.rect(x, 29, 10, 9, 1);
        c.rect(x + 1, 30, 8, 7, 12);
        c.rect(x + 1, 30, 8, 3, 11);
        c.hline(x + 1, x + 8, 33, 4);
        for k in [3isize, 6] {
            c.vline(x + k, 30, 32, 4);
        }
        c.rect(x, 29, 10, 1, 1);
    }
    // Front door with a row of lights
    c.rect(20, 28, 8, 15, 1);
    c.rect(21, 29, 6, 14, 13);
    c.rect(21, 30, 6, 2, 11);
    c.vline(23, 30, 31, 1);
    c.vline(25, 30, 31, 1);
    c.set(25, 36, 12);
    // Tapered porch columns on stone piers
    for x in [2isize, 42] {
        c.rect(x + 1, 27, 2, 4, 4);
        c.rect(x, 31, 4, 4, 4);
        c.vline(x + 3, 27, 34, 5);
        c.rect(x - 1, 35, 6, 9, 1);
        c.rect(x, 36, 4, 7, 9);
        c.hline(x, x + 3, 38, 10);
        c.hline(x, x + 3, 41, 10);
        c.vline(x + 2, 36, 37, 10);
        c.vline(x + 1, 39, 40, 10);
    }
    // Porch rail, porch floor, stone steps
    for (x0, x1) in [(7isize, 18isize), (29, 40)] {
        c.hline(x0, x1, 38, 4);
        for x in (x0..=x1).step_by(2) {
            c.vline(x, 39, 42, 5);
        }
    }
    c.rect(1, 43, 46, 2, 1);
    c.hline(2, 45, 43, 13);
    c.rect(18, 44, 12, 2, 9);
    c.hline(18, 29, 46, 1);
    c.hline(18, 29, 45, 10);
    // Shrubs
    for sx in [12.0f32, 35.0] {
        c.circle(sx, 44.0, 3.0, 2.0, 1);
        c.circle(sx, 44.0, 2.2, 1.4, 14);
    }
    c.encode()
}

#[allow(dead_code)]
pub(super) fn craftsman_house_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#2a1f1a", "#a8b48a", "#7a5034", "#c08850", "#b27c48", "#5a3a24", "#6e3e22",
            "#8a8478", "#f29a3a", "#ffd860", "#5e6c44", "#e6d8b0", "#8e4a2a", "#3f7a45",
            "#e8b860",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // River-rock fireplace with a fire, built-in bookcases either side
    c.rect(18, 0, 12, 10, 1);
    c.rect(19, 1, 10, 8, 8);
    for (x, y) in [(20isize, 2isize), (24, 1), (27, 3), (19, 6), (28, 7)] {
        c.set(x, y, 7);
    }
    c.rect(21, 4, 6, 5, 1);
    c.rect(22, 6, 4, 3, 9);
    c.rect(23, 7, 2, 2, 10);
    for x0 in [8isize, 32] {
        c.rect(x0, 1, 8, 7, 6);
        for (i, x) in (x0 + 1..x0 + 7).enumerate() {
            c.vline(x, 2, 3, [12u8, 13, 14, 11, 15, 12][i]);
            c.vline(x, 5, 6, [14u8, 11, 12, 13, 12, 15][i]);
        }
    }
    // Rug, leather sofa and a pair of Morris chairs round the hearth
    c.rect(14, 14, 20, 11, 11);
    c.stroke_rect(15, 15, 18, 9, 12);
    c.rect(16, 27, 16, 5, 1);
    c.rect(17, 28, 14, 3, 13);
    c.hline(17, 30, 28, 6);
    for x in [7isize, 36] {
        c.rect(x, 14, 6, 6, 1);
        c.rect(x + 1, 15, 4, 4, 13);
    }
    // Lamp, plant, dining table with chairs
    c.circle(43.0, 23.0, 2.0, 2.0, 15);
    c.circle(4.5, 23.5, 2.2, 2.2, 14);
    c.rect(32, 35, 11, 6, 1);
    c.rect(33, 36, 9, 4, 6);
    for (x, y) in [(34isize, 33isize), (39, 33), (34, 41), (39, 41)] {
        c.rect(x, y, 2, 2, 3);
    }
    c.encode()
}

// ---------------------------------------------------------------------------
// Yellow Cottage (footprint 3): little yellow clapboard cottage behind a white picket fence
// ---------------------------------------------------------------------------
pub(super) fn yellow_cottage_exterior() -> String {
    // 1 outline 2 yellow 3 yellow shadow 4 white 5 white shadow 6 roof dark 7 roof mid
    // 8 roof light 9 window bright 10 window glow 11 door red 12 pink 13 leaf 14 brick 15 smoke
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#e8c454", "#c49a3a", "#f6f1e2", "#cfc8b4", "#5a3030", "#7e4038", "#a05848",
            "#fff3b8", "#eaa944", "#b53832", "#e87aa0", "#3f7a45", "#9a5040", "#d8d8d4",
        ],
    );
    // Chimney with a wisp of smoke
    c.rect(11, 4, 5, 10, 1);
    c.rect(12, 5, 3, 9, 14);
    c.hline(10, 16, 4, 1);
    c.circle(14.0, 2.0, 1.6, 1.2, 15);
    c.circle(17.0, 0.8, 1.4, 0.9, 15);
    // Body
    c.rect(8, 22, 32, 20, 1);
    lap_siding(&mut c, 9, 23, 38, 41, 2, 3, 2);
    // Steep side-gable roof with a centre dormer
    c.shingled_roof(24, 9, 23, 12, 19, 1, 6, 7, 8, 4);
    front_gable(&mut c, 23, 7, 14, 6, 1, 7, 2);
    c.rect(18, 14, 12, 6, 1);
    lap_siding(&mut c, 19, 14, 28, 19, 2, 3, 2);
    c.circle(23.5, 16.0, 2.4, 2.4, 1);
    c.circle(23.5, 16.0, 1.5, 1.5, 9);
    c.set(23, 16, 4);
    c.set(24, 16, 4);
    // Shuttered windows with flower boxes
    for x in [11isize, 29] {
        glow_window(&mut c, x, 26, 8, 9, 1, 4, 9, 10);
        c.rect(x - 1, 26, 1, 9, 13);
        c.rect(x + 8, 26, 1, 9, 13);
        c.rect(x, 35, 8, 2, 1);
        c.hline(x + 1, x + 6, 35, 13);
        for k in (1..7isize).step_by(2) {
            c.set(x + k, 34, 12);
        }
    }
    // Red front door with a fanlight
    c.rect(20, 27, 8, 15, 1);
    c.rect(21, 28, 6, 14, 11);
    c.rect(21, 28, 6, 2, 9);
    c.vline(24, 28, 29, 1);
    c.set(25, 35, 4);
    // Hollyhocks by the walls
    for x in [4isize, 6, 42, 44] {
        c.vline(x, 32, 41, 13);
        for y in (33..40isize).step_by(2) {
            c.set(x + if y % 4 == 1 { 1 } else { -1 }, y, 12);
        }
    }
    // White picket fence with a gate gap and the front walk
    for x in (1..47isize).step_by(2) {
        if (19..29).contains(&x) {
            continue;
        }
        c.vline(x, 41, 46, 4);
        c.set(x, 40, 5);
    }
    for y in [42isize, 45] {
        c.hline(1, 18, y, 5);
        c.hline(29, 46, y, 5);
    }
    c.rect(20, 42, 8, 6, 5);
    c.encode()
}

pub(super) fn yellow_cottage_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#2a1f1a", "#f2e2b0", "#d8cdb4", "#d6a972", "#c99c66", "#6e4a30", "#6a8ab0",
            "#c8322c", "#f2c23a", "#f6f1e2", "#2c2c30", "#f29a3a", "#3f7a45", "#e87aa0",
            "#c27a48",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Sprigged wallpaper, a window with gingham curtains, a plate rack
    for y in [3isize, 5] {
        for x in (3 + y % 4..45).step_by(4) {
            c.set(x, y, 14);
        }
    }
    c.rect(19, 1, 10, 6, 1);
    c.rect(20, 2, 8, 4, 10);
    c.rect(20, 2, 2, 4, 8);
    c.rect(26, 2, 2, 4, 8);
    // Bed with a patchwork quilt
    c.rect(3, 10, 12, 15, 1);
    c.rect(4, 11, 10, 3, 10);
    for y in 14..24isize {
        for x in 4..14isize {
            c.set(x, y, [8u8, 9, 7, 14][(((x - 4) / 3 + (y - 14) / 3) % 4) as usize]);
        }
    }
    // Wood stove with a copper kettle, and a kitchen shelf
    c.rect(36, 9, 8, 8, 1);
    c.rect(37, 10, 6, 6, 11);
    c.rect(38, 13, 4, 2, 12);
    c.circle(39.5, 11.0, 1.4, 1.0, 15);
    c.vline(40, 0, 8, 11);
    c.rect(28, 9, 7, 4, 1);
    c.rect(29, 10, 5, 2, 6);
    c.set(30, 10, 15);
    c.set(32, 10, 9);
    // Round table with a jug of flowers and two chairs
    c.circle(24.0, 26.0, 4.0, 3.4, 1);
    c.circle(24.0, 26.0, 3.2, 2.6, 6);
    c.set(24, 25, 14);
    c.set(23, 26, 13);
    c.set(25, 26, 8);
    for x in [17isize, 29] {
        c.rect(x, 25, 3, 3, 6);
    }
    // Rag rug, rocking chair, a cat asleep by the stove
    c.circle(13.0, 36.0, 6.0, 3.6, 7);
    c.circle(13.0, 36.0, 3.6, 1.8, 10);
    c.rect(36, 30, 6, 5, 1);
    c.rect(37, 31, 4, 3, 15);
    c.line(35, 36, 42, 36, 6);
    c.circle(39.5, 19.5, 1.8, 1.2, 12);
    c.set(41, 19, 12);
    c.encode()
}

// ---------------------------------------------------------------------------
// Ranch House (footprint 3): long, low 1960s ranch with a picture window and a garage
// ---------------------------------------------------------------------------
pub(super) fn ranch_house_exterior() -> String {
    // 1 outline 2 tan 3 tan shadow 4 brick 5 mortar 6 roof dark 7 roof mid 8 roof light
    // 9 window bright 10 window glow 11 garage white 12 garage shadow 13 door teal 14 shrub
    // 15 concrete
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#d8c8a8", "#b8a888", "#a8543a", "#c98a6e", "#4a4a50", "#66666e", "#85858c",
            "#fff3b8", "#eaa944", "#eeeae0", "#c4c0b4", "#2f7a7a", "#3f7a45", "#a3a29c",
        ],
    );
    // TV antenna on the roof
    c.vline(11, 4, 17, 6);
    for (y, half) in [(5isize, 4isize), (8, 3), (11, 2)] {
        c.hline(11 - half, 11 + half, y, 6);
    }
    // Body with brick wainscot on the living side
    c.rect(2, 22, 44, 21, 1);
    c.rect(3, 23, 42, 19, 2);
    for x in (3..45isize).step_by(3) {
        c.vline(x, 23, 41, 3);
    }
    c.rect(3, 35, 24, 7, 4);
    for y in [37isize, 39] {
        c.hline(3, 26, y, 5);
    }
    for y in 35..42isize {
        let off = if (y / 2) % 2 == 0 { 0 } else { 2 };
        for x in (3 + off..27).step_by(4) {
            c.set(x, y, 5);
        }
    }
    // Low hipped roof with deep eaves
    c.shingled_roof(24, 13, 23, 16, 23, 1, 6, 7, 8, 11);
    c.hline(1, 46, 23, 1);
    // Picture window
    c.rect(4, 26, 14, 9, 1);
    c.rect(5, 27, 12, 7, 10);
    c.rect(5, 27, 12, 3, 9);
    for x in [9isize, 13] {
        c.vline(x, 27, 33, 11);
    }
    // Front door with a sidelight
    c.rect(19, 26, 7, 16, 1);
    c.rect(20, 27, 3, 15, 13);
    c.vline(23, 27, 41, 1);
    c.vline(24, 27, 41, 9);
    c.set(22, 34, 9);
    // Two-car garage door
    c.rect(28, 26, 17, 16, 1);
    c.rect(29, 27, 15, 15, 11);
    for y in [30isize, 34, 38] {
        c.hline(29, 43, y, 12);
    }
    for x in (31..43isize).step_by(4) {
        c.rect(x, 28, 2, 1, 6);
    }
    // Driveway, front walk, mailbox, shrubs
    for y in 42..48isize {
        c.hline(28 - (y - 42) / 2, 44, y, 15);
    }
    c.rect(21, 42, 4, 6, 15);
    c.vline(1, 41, 46, 6);
    c.rect(0, 38, 4, 3, 1);
    c.rect(1, 39, 2, 1, 7);
    for sx in [6.0f32, 11.0, 16.0] {
        c.circle(sx, 42.0, 2.6, 2.0, 1);
        c.circle(sx, 42.0, 1.8, 1.3, 14);
    }
    c.encode()
}

pub(super) fn ranch_house_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#241f1a", "#9a7048", "#6e4e30", "#c8a070", "#bb9262", "#d8742a", "#7a8a3a",
            "#5a3a24", "#6ab0d0", "#eeeae0", "#d9a43a", "#fff3b8", "#9fb4bc", "#3f7a45",
            "#a8643a",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Wood-panelled den: a long orange sofa, shag rug, glass coffee table, TV console
    for x in (3..46isize).step_by(3) {
        c.vline(x, 2, 7, 3);
    }
    c.rect(4, 10, 22, 6, 1);
    c.rect(5, 11, 20, 4, 6);
    for x in [11isize, 18] {
        c.vline(x, 12, 14, 15);
    }
    c.rect(6, 19, 18, 10, 15);
    for y in 19..29isize {
        for x in 6..24isize {
            if (x * 7 + y * 3) % 5 == 0 {
                c.set(x, y, 6);
            }
        }
    }
    c.rect(10, 22, 10, 4, 1);
    c.rect(11, 23, 8, 2, 13);
    c.rect(7, 33, 16, 5, 1);
    c.rect(8, 34, 14, 3, 8);
    c.rect(12, 34, 6, 3, 1);
    c.rect(13, 35, 4, 1, 9);
    // Kitchen: counter with a breakfast bar and stools, a harvest-gold fridge
    c.rect(30, 9, 16, 5, 1);
    c.rect(31, 10, 14, 3, 10);
    c.rect(41, 9, 5, 9, 1);
    c.rect(42, 10, 3, 7, 11);
    c.rect(30, 22, 4, 14, 1);
    c.rect(31, 23, 2, 12, 10);
    for y in [25isize, 30] {
        c.circle(36.0, y as f32 + 0.5, 1.4, 1.4, 6);
    }
    // Lamp and a potted plant
    c.circle(27.5, 12.5, 1.8, 1.8, 12);
    c.circle(42.5, 40.5, 2.4, 2.4, 14);
    c.encode()
}

// ---------------------------------------------------------------------------
// Lurve Mansion (footprint 4): cream stucco Georgian mansion with pediment, portico & stone steps
// ---------------------------------------------------------------------------
pub(super) fn mansion_exterior() -> String {
    // 1 outline 2 cream 3 cream shadow 4 white trim 5 trim shadow 6 roof dark 7 roof mid
    // 8 roof light 9 window bright 10 window glow 11 shutter green 12 gold 13 stone
    // 14 stone dark 15 topiary green
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#f1e6cf", "#d2c3a6", "#fbf8f0", "#cfcabd", "#2e3540", "#46505e", "#67727f",
            "#fff3b8", "#eaa944", "#24493a", "#e2b64c", "#aaa69c", "#7b786f", "#4f7d45",
        ],
    );
    // Two stone chimneys behind the roof
    for x in [7isize, 36] {
        c.rect(x - 1, 1, 7, 3, 1);
        c.hline(x, x + 4, 2, 13);
        c.rect(x, 4, 5, 6, 1);
        c.rect(x + 1, 4, 3, 6, 13);
        c.vline(x + 3, 4, 9, 14);
    }
    // Hipped slate roof, with a dormer either side
    c.shingled_roof(24, 6, 16, 15, 23, 1, 6, 7, 8, 4);
    for x in [9isize, 33] {
        c.hline(x + 2, x + 3, 8, 1);
        c.hline(x + 1, x + 4, 9, 1);
        c.hline(x + 2, x + 3, 9, 4);
        c.rect(x, 10, 6, 5, 1);
        c.rect(x + 1, 10, 4, 4, 4);
        c.rect(x + 2, 11, 2, 3, 10);
        c.hline(x + 2, x + 3, 11, 9);
    }
    // The house: two storeys of cream stucco, a cornice under the roof, a belt course between
    // the floors and white quoins up the corners
    c.rect(2, 17, 44, 27, 1);
    c.rect(3, 18, 42, 25, 2);
    c.vline(44, 18, 42, 3);
    c.hline(3, 44, 18, 4);
    c.hline(3, 44, 19, 5);
    c.hline(3, 44, 30, 4);
    c.hline(3, 44, 31, 5);
    for y in (21..42isize).step_by(3) {
        c.rect(3, y, 2, 2, 4);
        c.rect(43, y, 2, 2, 4);
    }
    // Pediment over the middle, with the Lurves' gold L in it
    front_gable(&mut c, 23, 9, 18, 10, 1, 4, 2);
    c.hline(13, 34, 18, 4);
    c.circle(23.5, 14.5, 2.8, 2.4, 1);
    c.circle(23.5, 14.5, 2.0, 1.6, 12);
    c.text(23, 13, "L", 1);
    // Tall green-shuttered windows: four upstairs, two down
    for (x, y, h) in [(7isize, 21isize, 8isize), (14, 21, 8), (29, 21, 8), (36, 21, 8), (7, 32, 9), (36, 32, 9)] {
        glow_window(&mut c, x, y, 5, h, 1, 4, 9, 10);
        c.vline(x - 1, y, y + h - 1, 11);
        c.vline(x + 5, y, y + h - 1, 11);
    }
    // French doors onto the balcony
    c.rect(20, 21, 8, 8, 1);
    c.rect(21, 22, 6, 7, 4);
    c.rect(22, 23, 4, 6, 10);
    c.rect(22, 23, 4, 2, 9);
    // Portico: a balustered balcony on an entablature, on four white columns
    c.hline(13, 34, 25, 1);
    c.hline(14, 33, 26, 4);
    for x in (14..=33isize).step_by(2) {
        c.vline(x, 27, 28, 4);
    }
    c.rect(13, 29, 22, 3, 1);
    c.hline(14, 33, 30, 4);
    for x in (15..=32isize).step_by(3) {
        c.set(x, 31, 12);
    }
    // The front door: green double doors with gold knobs under a fanlight
    c.rect(21, 32, 6, 11, 1);
    c.rect(22, 33, 4, 10, 11);
    c.rect(22, 33, 4, 2, 9);
    c.hline(22, 25, 35, 1);
    c.set(23, 38, 12);
    c.set(24, 38, 12);
    for x in [15isize, 19, 27, 31] {
        c.rect(x - 1, 32, 4, 11, 1);
        c.vline(x, 32, 42, 4);
        c.vline(x + 1, 32, 42, 5);
        c.hline(x - 1, x + 2, 32, 4);
    }
    // Wide stone steps
    c.rect(12, 43, 24, 2, 13);
    c.hline(12, 35, 43, 14);
    c.rect(10, 45, 28, 2, 13);
    c.hline(10, 37, 45, 14);
    c.hline(10, 37, 47, 1);
    // Clipped topiaries in stone urns at the corners
    for x in [5.0f32, 42.0] {
        c.circle(x, 42.0, 3.2, 3.0, 1);
        c.circle(x, 42.0, 2.4, 2.2, 15);
        c.rect(x as isize - 2, 45, 5, 2, 1);
        c.hline(x as isize - 1, x as isize + 1, 45, 13);
    }
    c.encode()
}

pub(super) fn mansion_interior() -> String {
    // 1 wall dark 2 panel 3 wainscot 4 floor a 5 floor b 6 marble 7 rug red 8 gold 9 sofa
    // 10 wood 11 green 12 cream
    let mut c = make_interior_shell_48(
        &[
            "#241c18", "#e8dfc9", "#a38f70", "#9e6b3f", "#8a5c35", "#e8e3d8", "#8e2d34", "#d9b04a",
            "#355c4a", "#5c3b24", "#47754d", "#f4eee0",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Grand checkerboard foyer rug
    c.rect(16, 22, 16, 16, 7);
    c.stroke_rect(17, 23, 14, 14, 8);
    // Dining table & velvet sofa
    c.rect(6, 13, 14, 8, 1);
    c.rect(7, 14, 12, 6, 10);
    c.rect(30, 14, 12, 5, 1);
    c.rect(31, 15, 10, 3, 9);
    c.circle(24.0, 14.0, 3.0, 2.5, 6);
    c.circle(8.0, 36.0, 2.5, 2.5, 11);
    c.circle(40.0, 36.0, 2.5, 2.5, 11);
    c.encode()
}

// ---------------------------------------------------------------------------
// Town Hall (footprint 4): white clapboard civic hall with a clock tower on the ridge, its name
// across the frieze, a columned doorway and stone steps
// ---------------------------------------------------------------------------
pub(super) fn town_hall_exterior() -> String {
    // 1 outline 2 white 3 white shadow 4 roof dark 5 roof mid 6 roof light 7 sign green
    // 8 gold 9 window bright 10 window glow 11 shutter green 12 clock face 13 stone
    // 14 stone dark 15 shrub green
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#efebe0", "#cfc8b8", "#39434f", "#56626f", "#7c8a98", "#2d4f3e", "#e2b64c",
            "#fff3b8", "#eaa944", "#2f5d4a", "#f7f2df", "#aaa69c", "#7b786f", "#4f7d45",
        ],
    );
    // Hipped slate roof
    c.shingled_roof(24, 9, 17, 14, 22, 1, 4, 5, 6, 2);
    // Clapboard hall
    c.rect(2, 17, 44, 27, 1);
    lap_siding(&mut c, 3, 18, 44, 42, 2, 3, 3);
    c.vline(44, 18, 42, 3);
    // Name board across the frieze, with a cornice under it
    c.rect(3, 18, 42, 9, 1);
    c.rect(4, 19, 40, 7, 7);
    let tw = Canvas::text_width("TOWN HALL");
    c.text(4 + (40 - tw) / 2, 20, "TOWN HALL", 8);
    c.hline(2, 45, 27, 1);
    c.hline(3, 44, 28, 3);
    // A tall window with green shutters each side of the door
    for x in [5isize, 36] {
        glow_window(&mut c, x, 30, 7, 11, 1, 2, 9, 10);
        c.vline(x - 1, 30, 40, 11);
        c.vline(x + 7, 30, 40, 11);
    }
    // Doorway: two columns, a fanlight and green double doors
    for x in [16isize, 29] {
        c.rect(x - 1, 29, 4, 13, 1);
        c.vline(x, 29, 41, 2);
        c.vline(x + 1, 29, 41, 3);
        c.hline(x - 1, x + 2, 29, 2);
    }
    c.rect(19, 29, 9, 3, 1);
    c.rect(20, 30, 7, 1, 9);
    c.rect(19, 31, 9, 13, 1);
    c.rect(20, 32, 7, 11, 11);
    c.vline(23, 32, 42, 1);
    c.rect(20, 33, 3, 3, 10);
    c.rect(24, 33, 3, 3, 10);
    c.set(22, 37, 8);
    c.set(24, 37, 8);
    // Stone steps
    c.rect(12, 42, 23, 2, 13);
    c.hline(12, 34, 42, 14);
    c.rect(10, 44, 27, 2, 13);
    c.hline(10, 36, 46, 1);
    c.hline(12, 34, 44, 14);
    // Clipped shrubs at the corners
    for x in [6.0f32, 41.0] {
        c.circle(x, 43.0, 3.2, 2.4, 1);
        c.circle(x, 43.0, 2.4, 1.6, 15);
    }
    // Clock tower on the ridge, under a pyramid cap
    c.rect(18, 4, 12, 10, 1);
    c.rect(19, 5, 10, 9, 2);
    c.vline(28, 5, 13, 3);
    c.circle(23.5, 9.0, 3.6, 3.6, 8);
    c.circle(23.5, 9.0, 2.9, 2.9, 12);
    c.vline(23, 7, 9, 1);
    c.hline(24, 25, 9, 1);
    for (i, y) in (0..4isize).enumerate() {
        let half = i as isize * 2 + 1;
        let (x0, x1) = (23 - half, 24 + half);
        c.hline(x0, x1, y, if y == 0 { 1 } else { 5 });
        c.set(x0, y, 1);
        c.set(x1, y, 1);
        if y > 0 {
            c.hline(x0 + 1, 23, y, 6);
        }
    }
    c.encode()
}

pub(super) fn town_hall_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#21242b", "#ebe5d8", "#2d4f3e", "#8f6d45", "#7d5e3b", "#d9d4c8", "#2f5d4a", "#e2b64c",
            "#5c3b24", "#47754d",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Council dais & carpet runner
    c.rect(10, 11, 28, 6, 1);
    c.rect(11, 12, 26, 4, 9);
    c.rect(20, 18, 8, 22, 7);
    c.stroke_rect(21, 19, 6, 20, 8);
    // Public gallery benches
    for y in [23isize, 29, 35] {
        c.rect(6, y, 11, 3, 1);
        c.rect(7, y + 1, 9, 1, 9);
        c.rect(31, y, 11, 3, 1);
        c.rect(32, y + 1, 9, 1, 9);
    }
    c.circle(7.0, 14.0, 2.0, 2.0, 10);
    c.circle(41.0, 14.0, 2.0, 2.0, 10);
    c.encode()
}

// ---------------------------------------------------------------------------
// Gun Shop (footprint 3): forest-green board-and-batten false front with a mounted elk rack,
// a big GUNS sign, a blaze-orange awning and barred display windows
// ---------------------------------------------------------------------------
pub(super) fn gun_shop_exterior() -> String {
    // 1 outline 2 forest green 3 green shadow 4 batten 5 sign cream 6 sign red 7 wood dark
    // 8 wood mid 9 dark glass 10 window glow 11 iron 12 antler 13 blaze orange 14 orange dark
    // 15 gunmetal
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#4e5b3a", "#3b4630", "#66744b", "#e8dcbc", "#a3322a", "#5a3a24", "#87593a",
            "#2c3438", "#d9a04a", "#8a8f94", "#e9dfc6", "#e2742a", "#b0521e", "#5d646b",
        ],
    );
    // Board-and-batten false front, stepped at the top, with a wooden cap
    c.rect(4, 15, 40, 29, 1);
    c.rect(5, 16, 38, 27, 2);
    c.rect(7, 7, 34, 9, 1);
    c.rect(8, 8, 32, 8, 2);
    for x in (7..42isize).step_by(4) {
        c.vline(x, 16, 42, 4);
        c.vline(x + 1, 16, 42, 3);
        if (8..=38).contains(&x) {
            c.vline(x, 8, 15, 4);
            c.vline(x + 1, 8, 15, 3);
        }
    }
    c.rect(6, 6, 36, 2, 1);
    c.hline(7, 40, 7, 8);
    // Elk rack mounted on a plaque on top
    c.rect(22, 3, 4, 3, 1);
    c.rect(23, 4, 2, 1, 8);
    for (dir, base) in [(-1isize, 22isize), (1, 25)] {
        c.line(base, 3, base + dir * 7, 0, 12);
        for k in [2isize, 4, 6] {
            c.set(base + dir * k, 1 - (k / 4), 12);
            c.set(base + dir * (k + 1), 0, 12);
        }
    }
    // The sign
    c.rect(6, 9, 36, 14, 1);
    c.rect(7, 10, 34, 12, 5);
    let tw = Canvas::text_width_scaled("GUNS", 2);
    c.text_scaled(7 + (34 - tw) / 2, 11, "GUNS", 6, 2);
    // Blaze-orange striped awning
    c.rect(3, 24, 42, 4, 1);
    for x in 4..=43isize {
        c.vline(x, 25, 26, if (x / 3) % 2 == 0 { 13 } else { 14 });
    }
    for x in (4..44isize).step_by(3) {
        c.set(x, 27, 14);
    }
    // Display windows behind iron bars: a rifle on its stand, and a target
    for x in [6isize, 30] {
        c.rect(x, 29, 12, 11, 1);
        c.rect(x + 1, 30, 10, 9, 9);
        c.rect(x + 1, 35, 10, 4, 10);
    }
    c.line(8, 33, 15, 32, 15);
    c.rect(14, 32, 3, 2, 7);
    c.vline(11, 34, 37, 7);
    c.circle(35.5, 34.0, 3.2, 3.2, 5);
    c.circle(35.5, 34.0, 2.2, 2.2, 6);
    c.circle(35.5, 34.0, 1.2, 1.2, 5);
    c.set(35, 34, 6);
    for x in [6isize, 30] {
        for bx in (x + 2..x + 11).step_by(2) {
            c.vline(bx, 30, 38, 11);
        }
    }
    // Door with a lit window
    c.rect(19, 28, 10, 16, 1);
    c.rect(20, 29, 8, 14, 8);
    c.rect(21, 30, 6, 5, 9);
    c.rect(21, 32, 6, 3, 10);
    c.hline(20, 27, 37, 7);
    c.set(26, 38, 12);
    // Boardwalk, and a barrel by the wall
    c.rect(1, 43, 46, 4, 1);
    c.hline(2, 45, 44, 8);
    c.hline(2, 45, 45, 7);
    for x in (4..46isize).step_by(5) {
        c.vline(x, 44, 45, 1);
    }
    c.rect(0, 36, 4, 7, 1);
    c.rect(1, 37, 2, 5, 8);
    c.hline(1, 2, 39, 7);
    c.encode()
}

pub(super) fn gun_shop_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#1c1a1d", "#5e5444", "#4e5b3a", "#7c6548", "#6b563c", "#8f949a", "#e2742a", "#4a3322",
            "#a3322a", "#e8dcbc",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Display counter + racks + target lane
    c.rect(6, 14, 22, 6, 1);
    c.rect(7, 15, 20, 4, 8);
    c.rect(32, 11, 10, 20, 1);
    c.rect(33, 12, 8, 18, 6);
    c.circle(37.0, 16.0, 2.5, 2.5, 10);
    c.circle(37.0, 16.0, 1.5, 1.5, 9);
    c.rect(8, 28, 12, 4, 8);
    c.encode()
}

// ---------------------------------------------------------------------------
// Pioneer Bank (footprint 3): a little granite bank in the old style, a pediment with a clock,
// a navy frieze with gilt BANK lettering, four white columns, bronze doors under a lit
// fanlight, tall windows and wide stone steps
// ---------------------------------------------------------------------------
pub(super) fn bank_exterior() -> String {
    // 1 outline 2 granite 3 granite shade 4 column white 5 column shade 6 navy 7 gold
    // 8 gold dark 9 bronze 10 bronze dark 11 dark glass 12 window glow 13 step 14 step dark
    // 15 cornice
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#d8d2c4", "#b3ab9a", "#f1ede2", "#c9c2b0", "#2f3e5a", "#e0b13c", "#a87a1c",
            "#6a4626", "#3e2816", "#2c3438", "#d9a04a", "#a9a294", "#8a8476", "#8d8576",
        ],
    );
    // Pediment: a shallow stone gable, with a round clock in it
    for row in 0..9isize {
        let y = 2 + row;
        let hw = 1 + row * 22 / 8;
        c.hline(24 - hw, 23 + hw, y, 2);
        c.set(24 - hw, y, 1);
        c.set(23 + hw, y, 1);
    }
    c.hline(22, 25, 1, 1);
    for row in 3..9isize {
        let hw = 1 + row * 22 / 8;
        c.set(25 - hw, 2 + row, 3);
    }
    c.circle(23.5, 6.5, 3.0, 3.0, 1);
    c.circle(23.5, 6.5, 2.1, 2.1, 4);
    c.set(23, 5, 1);
    c.set(23, 6, 1);
    c.set(24, 6, 1);
    // Cornice
    c.rect(1, 11, 46, 2, 1);
    c.hline(2, 45, 11, 15);
    // Frieze: a navy board with gilt lettering
    c.rect(3, 13, 42, 13, 1);
    c.rect(4, 14, 40, 11, 6);
    c.hline(4, 43, 14, 8);
    c.hline(4, 43, 24, 8);
    let tw = Canvas::text_width_scaled("BANK", 2);
    c.text_scaled(4 + (40 - tw) / 2, 15, "BANK", 7, 2);
    // The granite front behind the columns, in courses
    c.rect(3, 26, 42, 16, 1);
    c.rect(4, 26, 40, 15, 2);
    for (i, y) in (29..41isize).step_by(4).enumerate() {
        c.hline(4, 43, y, 3);
        let off = if i % 2 == 0 { 0 } else { 4 };
        for x in ((6 + off)..44isize).step_by(8) {
            c.vline(x, y + 1, (y + 3).min(40), 3);
        }
    }
    // Tall windows with warm light
    for x0 in [9isize, 34] {
        c.rect(x0, 28, 5, 12, 1);
        c.rect(x0 + 1, 29, 3, 10, 11);
        c.rect(x0 + 1, 33, 3, 6, 12);
        c.hline(x0 + 1, x0 + 3, 32, 1);
    }
    // Bronze double doors under a lit fanlight
    c.rect(19, 27, 10, 15, 1);
    c.rect(20, 28, 8, 3, 12);
    c.set(20, 28, 1);
    c.set(27, 28, 1);
    c.hline(20, 27, 31, 1);
    c.rect(20, 32, 8, 9, 9);
    c.vline(23, 32, 40, 10);
    c.vline(24, 32, 40, 10);
    c.rect(21, 33, 2, 3, 10);
    c.rect(25, 33, 2, 3, 10);
    c.set(22, 37, 7);
    c.set(25, 37, 7);
    // Four white columns with capitals and bases
    for x in [5isize, 15, 30, 40] {
        c.rect(x - 1, 26, 5, 16, 1);
        c.rect(x, 28, 3, 12, 4);
        c.vline(x + 2, 28, 39, 5);
        c.rect(x - 1, 26, 5, 2, 1);
        c.hline(x - 1, x + 3, 27, 4);
        c.hline(x - 1, x + 3, 40, 5);
    }
    // Wide stone steps
    c.rect(1, 41, 46, 6, 1);
    c.hline(2, 45, 42, 13);
    c.hline(2, 45, 43, 14);
    c.hline(1, 46, 44, 13);
    c.hline(1, 46, 45, 14);
    // Brass lamps by the door
    for x in [17isize, 30] {
        c.set(x, 30, 1);
        c.set(x, 31, 7);
        c.set(x, 32, 8);
    }
    c.encode()
}

pub(super) fn bank_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#1c1a1d", "#d8d2c4", "#2f3e5a", "#b3ab9a", "#9a8f7c", "#8f949a", "#e0b13c", "#4a3322",
            "#6a4626", "#f1ede2",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Teller counter, the vault door, and a rug
    c.rect(6, 12, 24, 6, 1);
    c.rect(7, 13, 22, 4, 9);
    c.circle(38.0, 16.0, 5.0, 5.0, 1);
    c.circle(38.0, 16.0, 4.0, 4.0, 6);
    c.circle(38.0, 16.0, 1.5, 1.5, 7);
    c.rect(10, 28, 14, 5, 3);
    c.encode()
}

// ---------------------------------------------------------------------------
// Auction House (footprint 4): a brick hall with a great arched door, plum drapes in the windows,
// a gilded gavel over it and lots waiting outside.
// ---------------------------------------------------------------------------

pub(super) fn auction_house_exterior() -> String {
    // 1 outline 2 brick 3 brick dark 4 stone 5 stone dark 6 plum 7 plum dark 8 gold 9 glow
    // 10 roof 11 roof light 12 wood 13 wood dark 14 cream 15 teal
    let mut c = Canvas::new(
        48,
        48,
        &[
            OUTLINE, "#a8553c", "#8a4230", "#e6dcc6", "#b8ab92", "#6c2448", "#4c1834", "#ecbe4a",
            "#ffd98a", "#3c4452", "#5a6678", "#9a6236", "#6e4224", "#f7efdc", "#2a9694",
        ],
    );
    // The hall, in courses of brick, with stone at the corners
    c.rect(2, 16, 44, 28, 1);
    c.rect(3, 17, 42, 26, 2);
    for y in (18..43isize).step_by(3) {
        c.hline(3, 44, y, 3);
        for x in ((3 + (y / 3 % 2) * 3)..45).step_by(6) {
            c.vline(x, y - 2, y, 3);
        }
    }
    for x in [3isize, 42] {
        for (k, y) in (17..43isize).step_by(4).enumerate() {
            let w = if k % 2 == 0 { 3 } else { 2 };
            c.rect(if x < 20 { x } else { 45 - w }, y, w, 3, 4);
            c.hline(if x < 20 { x } else { 45 - w }, if x < 20 { x + w - 1 } else { 44 }, y + 2, 5);
        }
    }
    // A stepped gable, slate behind it, with a round window made of a gavel
    for (i, y) in (2..12isize).enumerate() {
        let half = 6 + (i as isize / 2) * 4;
        c.hline(23 - half, 24 + half, y, 1);
        c.hline(24 - half, 23 + half, y, if i < 1 { 1 } else { 2 });
    }
    for k in 0..5isize {
        // (Each step's coping is only where it sticks out past the one above it.)
        let (half, y) = (6 + k * 4, 2 + k * 2);
        for (x0, x1) in if k == 0 { [(23 - half, 23), (24, 24 + half)] } else { [(23 - half, 27 - half), (20 + half, 24 + half)] } {
            c.hline(x0, x1, y - 1, 1);
            c.hline(x0, x1, y, 4);
        }
        c.vline(23 - half, y, y + 1, 1);
        c.vline(24 + half, y, y + 1, 1);
    }
    for (y, half) in [(4isize, 5isize), (7, 13), (10, 21)] {
        c.hline(23 - half, 24 + half, y, 3);
    }
    c.rect(0, 12, 48, 5, 1);
    c.rect(1, 13, 46, 3, 10);
    c.hline(1, 46, 13, 11);
    c.circle(23.5, 7.0, 4.6, 4.4, 1);
    c.circle(23.5, 7.0, 3.8, 3.6, 6);
    c.line(22, 9, 25, 6, 12);
    c.rect(23, 4, 4, 3, 8);
    c.rect(20, 10, 6, 1, 8);
    // The name, in gold on plum
    c.rect(5, 17, 38, 9, 1);
    c.rect(6, 18, 36, 7, 6);
    c.hline(6, 41, 18, 7);
    let tw = Canvas::text_width("AUCTIONS");
    c.text(6 + (36 - tw) / 2, 19, "AUCTIONS", 8);
    // A tall window each side, with drapes
    for x in [6isize, 33] {
        c.rect(x, 28, 9, 12, 1);
        c.rect(x + 1, 29, 7, 10, 9);
        c.vline(x + 4, 29, 38, 14);
        c.hline(x + 1, x + 7, 33, 14);
        for k in 0..3isize {
            c.vline(x + 1 + k, 29, 38 - k * 3, if k == 1 { 7 } else { 6 });
            c.vline(x + 7 - k, 29, 38 - k * 3, if k == 1 { 7 } else { 6 });
        }
        c.hline(x - 1, x + 9, 40, 4);
        c.hline(x - 1, x + 9, 41, 5);
    }
    // The great door, under a stone arch
    c.circle(23.5, 33.0, 7.6, 5.6, 1);
    c.rect(16, 33, 16, 11, 1);
    c.circle(23.5, 33.2, 6.6, 4.8, 4);
    c.rect(17, 33, 14, 11, 4);
    c.circle(23.5, 34.0, 5.0, 4.0, 1);
    c.rect(19, 34, 10, 10, 1);
    c.circle(23.5, 34.0, 4.2, 3.2, 9);
    c.rect(20, 35, 8, 9, 12);
    c.vline(23, 35, 43, 1);
    for x in [20isize, 25] {
        c.rect(x, 36, 3, 3, 13);
        c.rect(x, 40, 3, 3, 13);
    }
    c.set(22, 39, 8);
    c.set(25, 39, 8);
    c.rect(22, 27, 4, 3, 8);
    // Banners either side of it, lots waiting to go in, and steps
    for x in [16isize, 30] {
        c.vline(x, 27, 32, 15);
        c.vline(x + 1, 27, 31, 15);
        c.set(x, 28, 8);
    }
    c.rect(13, 44, 22, 2, 4);
    c.hline(13, 34, 45, 5);
    c.hline(12, 35, 46, 1);
    c.rect(37, 38, 8, 8, 1);
    c.rect(38, 39, 6, 6, 12);
    c.stroke_rect(38, 39, 6, 6, 13);
    c.line(38, 44, 43, 39, 13);
    c.rect(4, 39, 6, 7, 1);
    c.rect(5, 40, 4, 5, 15);
    c.rect(5, 39, 4, 1, 8);
    c.hline(5, 8, 42, 14);
    c.encode()
}

pub(super) fn auction_house_interior() -> String {
    let mut c = make_interior_shell_48(
        &[
            "#1c1a1d", "#e6dcc6", "#6c2448", "#9a6236", "#7e4e2a", "#8f949a", "#ecbe4a", "#4a3322",
            "#2a9694", "#f7efdc",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // The rostrum, and rows of seats
    c.rect(14, 13, 20, 6, 1);
    c.rect(15, 14, 18, 4, 8);
    c.rect(22, 12, 4, 3, 7);
    for y in [24isize, 29, 34] {
        c.rect(10, y, 11, 2, 3);
        c.rect(27, y, 11, 2, 3);
    }
    c.encode()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::{parse_pixel_art, MAX_STRUCT_ART_DIM};

    #[test]
    fn every_new_town_building_parses_at_48x48() {
        let all = [
            water_tower_exterior(),
            water_tower_interior(),
            car_dealership_exterior(),
            car_dealership_interior(),
            town_park_exterior(),
            town_park_interior(),
            school_exterior(),
            school_interior(),
            baseball_field_exterior(),
            baseball_field_interior(),
            church_exterior(),
            church_interior(),
            antique_shop_exterior(),
            antique_shop_interior(),
            old_trailer_exterior(),
            old_trailer_interior(),
            loggers_bar_exterior(),
            loggers_bar_interior(),
            craftsman_house_exterior(),
            craftsman_house_interior(),
            yellow_cottage_exterior(),
            yellow_cottage_interior(),
            ranch_house_exterior(),
            ranch_house_interior(),
            mansion_exterior(),
            mansion_interior(),
            town_hall_exterior(),
            town_hall_interior(),
            gun_shop_exterior(),
            gun_shop_interior(),
            bank_exterior(),
            bank_interior(),
            auction_house_exterior(),
            auction_house_interior(),
        ];
        for (i, art) in all.iter().enumerate() {
            let parsed = parse_pixel_art(art, MAX_STRUCT_ART_DIM)
                .unwrap_or_else(|e| panic!("art #{i} does not parse: {e}"));
            assert_eq!((parsed.width, parsed.height), (48, 48), "art #{i}");
        }
    }
}
