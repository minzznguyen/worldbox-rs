//! The buildings of Lucky Bend, the casino town in River Bend (casino_town.rs), drawn with the
//! same 48x48 `Canvas` as the town's shops. Each is four pictures, so the bulbs chase round the
//! signs, the neon flickers and the riverboat's wheel turns.

use super::{make_interior_shell_48, Canvas};

/// How many pictures each building has.
pub(super) const FRAMES: isize = 4;

const OUT: &str = "#1b1420";

/// A row of bulbs from `(x0, y0)`, every other pixel, chasing one way: one in four is dark.
fn bulbs_h(c: &mut Canvas, x0: isize, x1: isize, y: isize, k: isize, on: u8, off: u8) {
    for (i, x) in (x0..=x1).step_by(2).enumerate() {
        c.set(x, y, if (i as isize + FRAMES - k) % FRAMES == 0 { off } else { on });
    }
}

fn bulbs_v(c: &mut Canvas, x: isize, y0: isize, y1: isize, k: isize, on: u8, off: u8) {
    for (i, y) in (y0..=y1).step_by(2).enumerate() {
        c.set(x, y, if (i as isize + FRAMES - k) % FRAMES == 0 { off } else { on });
    }
}

/// Bulbs all the way round a sign.
#[allow(clippy::too_many_arguments)]
fn bulbs_round(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, k: isize, on: u8, off: u8) {
    bulbs_h(c, x, x + w - 1, y, k, on, off);
    bulbs_h(c, x, x + w - 1, y + h - 1, FRAMES - k, on, off);
    bulbs_v(c, x, y, y + h - 1, FRAMES - k, on, off);
    bulbs_v(c, x + w - 1, y, y + h - 1, k, on, off);
}

/// Draws a little picture given as rows of characters, `#` and the letters in `key`.
fn stamp(c: &mut Canvas, x: isize, y: isize, rows: &[&str], key: &[(char, u8)]) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            if let Some(&(_, col)) = key.iter().find(|k| k.0 == ch) {
                c.set(x + dx as isize, y + dy as isize, col);
            }
        }
    }
}

/// Writes `s` centred on `cx`.
fn sign(c: &mut Canvas, cx: isize, y: isize, s: &str, col: u8, scale: isize) {
    let w = Canvas::text_width_scaled(s, scale);
    c.text_scaled(cx - w / 2, y, s, col, scale);
}

/// Writes `s` twice the size with a dim halo of its own colour round it.
fn neon(c: &mut Canvas, cx: isize, y: isize, s: &str, col: u8, halo: u8) {
    let x = cx - Canvas::text_width_scaled(s, 2) / 2;
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        c.text_scaled(x + dx, y + dy, s, halo, 2);
    }
    c.text_scaled(x, y, s, col, 2);
}

fn canvas(palette: &[&'static str]) -> Canvas {
    Canvas::new(48, 48, palette)
}

const BEAR: [&str; 10] = [
    "...............##...",
    "......#####..######.",
    "....################",
    "...###############o#",
    "..###############oo.",
    "..##############....",
    "..#############o....",
    "..###o####oo###.....",
    "..##o..##o..##......",
    "..###..###..###.....",
];

/// The big one: a purple palace with a gold bear on its roof and CASINO across the front.
fn golden_bear(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#38224e", "#583474", "#7a4c9c", "#f4c452", "#a8701e", "#fff4c4", "#8c5a2c", "#d8343c", "#8a1c30",
        "#20162e", "#ffd676", "#4fdcff", "#ff62ac", "#fbf6ec",
    ]);
    // Roof line and the bear on its plinth, in a fan of gold rays.
    for i in -4..=4isize {
        c.line(24, 14, 24 + i * 5, 1 + (i * i) / 3, if (i + k).rem_euclid(2) == 0 { 6 } else { 5 });
    }
    c.rect(11, 10, 26, 5, 1);
    c.rect(12, 11, 24, 3, 6);
    c.hline(12, 35, 11, 5);
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        stamp(&mut c, 14 + dx, 1 + dy, &BEAR, &[('#', 1), ('o', 1)]);
    }
    stamp(&mut c, 14, 1, &BEAR, &[('#', 5), ('o', 6)]);
    c.set(31, 3, 1);
    // Walls with gold pilasters.
    c.rect(1, 26, 46, 19, 1);
    c.rect(2, 27, 44, 17, 3);
    for x in 2..46isize {
        if x % 3 == 0 {
            c.vline(x, 27, 43, 2);
        }
    }
    for x in [3isize, 14, 31, 42] {
        c.rect(x, 27, 3, 17, 5);
        c.vline(x + 2, 27, 43, 6);
        c.hline(x, x + 2, 27, 7);
    }
    // The board, right across the front.
    c.rect(0, 13, 48, 14, 1);
    c.rect(1, 14, 46, 12, 10);
    c.rect(2, 15, 44, 10, 11);
    neon(&mut c, 24, 15, "CASINO", 5, 10);
    bulbs_round(&mut c, 0, 13, 48, 14, k, 7, 8);
    // Tall windows full of light.
    for x in [7isize, 35] {
        c.rect(x, 30, 6, 11, 1);
        c.rect(x + 1, 31, 4, 9, 12);
        c.vline(x + 3, 31, 39, 6);
        c.hline(x + 1, x + 4, 35, 6);
        c.set(x + 1 + (k % 2) * 3, 32, 14);
        c.set(x + 1 + ((k + 1) % 2) * 3, 37, 13);
    }
    // Red awning, gold doors, and the carpet out to the street.
    c.rect(16, 28, 16, 5, 1);
    for x in 17..31isize {
        c.vline(x, 29, 31, if (x / 2) % 2 == 0 { 9 } else { 15 });
        c.set(x, 32, if (x / 2) % 2 == 0 { 9 } else { 1 });
    }
    c.rect(18, 33, 12, 11, 1);
    c.rect(19, 34, 10, 10, 5);
    c.vline(24, 34, 43, 1);
    c.rect(20, 35, 3, 6, 12);
    c.rect(26, 35, 2, 6, 12);
    c.set(23, 39, 10);
    c.set(25, 39, 10);
    c.rect(17, 44, 14, 4, 10);
    c.rect(18, 44, 12, 4, 9);
    for x in [2isize, 12, 33, 43] {
        c.rect(x, 42, 3, 4, 1);
        c.rect(x, 41, 3, 2, 4);
        c.set(x + 1, 40, 14);
    }
    c
}

/// A pink tower with five cards fanned on the roof and HOTEL down its side.
fn hotel(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#6a2c4c", "#a84a70", "#cf7492", "#f4c452", "#a8701e", "#fff4c4", "#7c4a38", "#e23a48", "#2a1c3a",
        "#ffd676", "#4fdcff", "#1f6e8c", "#fbf6ec", "#40324e",
    ]);
    // Five cards: a royal flush.
    for (i, (x, y)) in [(10isize, 5isize), (15, 2), (20, 1), (25, 2), (30, 5)].into_iter().enumerate() {
        c.rect(x, y, 7, 10, 1);
        c.rect(x + 1, y + 1, 5, 8, 14);
        c.set(x + 1, y + 1, 9);
        c.set(x + 2, y + 4, 9);
        c.set(x + 4, y + 4, 9);
        c.hline(x + 2, x + 4, y + 5, 9);
        c.set(x + 3, y + 6, 9);
        if i as isize == k {
            c.hline(x, x + 6, y, 5);
        }
    }
    // The tower.
    c.rect(9, 11, 32, 34, 1);
    c.rect(10, 12, 30, 32, 3);
    c.vline(10, 12, 43, 4);
    c.vline(11, 12, 43, 4);
    c.rect(37, 12, 3, 32, 2);
    c.rect(8, 11, 34, 3, 1);
    c.hline(9, 40, 12, 5);
    for row in 0..6isize {
        let y = 16 + row * 4;
        c.hline(10, 39, y + 3, 2);
        for col in 0..6isize {
            let x = 13 + col * 4;
            // A light goes on or off somewhere every few frames.
            let lit = (row * 7 + col * 5 + row * col) % 5 != 0;
            let flips = (row * 6 + col) % 11 == k * 2;
            c.rect(x, y, 3, 3, if lit != flips { 11 } else { 10 });
            c.hline(x, x + 2, y + 2, 15);
        }
    }
    // HOTEL, down a blade sign on the left.
    c.rect(1, 9, 8, 34, 1);
    c.rect(2, 10, 6, 32, 10);
    for (i, ch) in ["H", "O", "T", "E", "L"].iter().enumerate() {
        c.text(3, 11 + i as isize * 6, ch, if i as isize == k { 14 } else { 12 });
    }
    bulbs_v(&mut c, 1, 9, 42, k, 7, 8);
    bulbs_v(&mut c, 8, 9, 42, FRAMES - k, 7, 8);
    c.hline(1, 8, 42, 13);
    // The canopy and glass doors.
    c.rect(14, 37, 22, 4, 1);
    c.rect(15, 38, 20, 2, 9);
    bulbs_h(&mut c, 15, 34, 40, k, 7, 8);
    c.rect(18, 41, 14, 5, 1);
    c.rect(19, 41, 12, 5, 11);
    c.vline(25, 41, 45, 1);
    c.vline(22, 41, 45, 6);
    c.vline(28, 41, 45, 6);
    for x in [12isize, 35] {
        c.rect(x, 42, 4, 4, 1);
        c.rect(x + 1, 41, 2, 3, 13);
        c.set(x + 1, 40, 12);
    }
    c.rect(10, 45, 30, 2, 15);
    c
}

/// The poker club: black glass, gold deco lines and a spade in neon.
fn club(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#2a2734", "#3d394c", "#565066", "#f4c452", "#a8701e", "#fff4c4", "#7a5a26", "#ff5c74", "#6e1e3c",
        "#5cf0c8", "#1c6e62", "#ffd676", "#fbf6ec", "#14101a",
    ]);
    // Stepped deco front.
    c.rect(2, 20, 44, 25, 1);
    c.rect(8, 12, 32, 33, 1);
    c.rect(13, 3, 22, 42, 1);
    c.rect(3, 21, 42, 23, 2);
    c.rect(9, 13, 30, 31, 2);
    c.rect(14, 4, 20, 40, 3);
    for (x, top) in [(5isize, 21isize), (42, 21), (10, 13), (37, 13), (15, 4), (32, 4)] {
        c.vline(x, top, 43, 5);
        c.vline(x + 1, top, 43, 6);
    }
    c.hline(3, 8, 21, 5);
    c.hline(39, 44, 21, 5);
    c.hline(9, 13, 13, 5);
    c.hline(34, 38, 13, 5);
    c.hline(14, 33, 4, 5);
    // The spade, pink then green.
    let (lit, dim) = if k < 2 { (9u8, 10u8) } else { (11, 12) };
    c.rect(18, 5, 13, 14, 15);
    let spade = [
        ".....#.....", "....###....", "...##.##...", "..##...##..", ".##.....##.", "##.......##", "##...#...##", "##..###..##",
        ".####.####.", "....###....", "...#####...",
    ];
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, 1)] {
        stamp(&mut c, 19 + dx, 6 + dy, &spade, &[('#', dim)]);
    }
    stamp(&mut c, 19, 6, &spade, &[('#', lit)]);
    // POKER on its board.
    c.rect(2, 20, 44, 13, 1);
    c.rect(3, 21, 42, 11, 15);
    neon(&mut c, 24, 21, "POKER", 5, 8);
    bulbs_round(&mut c, 2, 20, 44, 13, k, 7, 8);
    // Smoked windows, gold doors, a rope outside.
    for x in [5isize, 33] {
        c.rect(x, 35, 10, 6, 1);
        c.rect(x + 1, 36, 8, 4, 15);
        c.hline(x + 2, x + 4, 37, 4);
        c.set(x + 3 + k, 38, 13);
    }
    c.rect(17, 33, 14, 12, 1);
    c.rect(18, 34, 12, 11, 6);
    c.rect(19, 35, 4, 9, 5);
    c.rect(25, 35, 4, 9, 5);
    c.vline(24, 34, 44, 1);
    c.set(22, 39, 14);
    c.set(26, 39, 14);
    c.rect(18, 45, 12, 3, 10);
    for x in [13isize, 33] {
        c.vline(x, 42, 46, 5);
        c.set(x, 41, 7);
    }
    c.line(8, 43, 13, 43, 9);
    c.line(34, 43, 40, 43, 9);
    c.vline(7, 42, 46, 5);
    c.vline(40, 42, 46, 5);
    c
}

const STAR: [&str; 9] = [
    "....#....", "....#....", "...###...", "#########", ".#######.", "..#####..", "..#####..", ".##...##.", ".#.....#.",
];

/// The show: a jutting marquee with a star on top and posters either side of the doors.
fn theater(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#1d3566", "#2c5496", "#4a7cc4", "#f4c452", "#a8701e", "#fff4c4", "#7c5230", "#d8343c", "#8a1c30",
        "#fbf6ec", "#ff7ac0", "#ffd676", "#161226", "#5cf0c8",
    ]);
    // The tall front with a scalloped top.
    c.rect(7, 11, 34, 34, 1);
    c.rect(8, 12, 32, 32, 3);
    c.circle(24.0, 13.0, 11.0, 7.0, 1);
    c.circle(24.0, 13.0, 10.0, 6.0, 3);
    for x in (8..40isize).step_by(4) {
        c.vline(x, 14, 43, 2);
        c.vline(x + 1, 14, 43, 4);
    }
    // The star, bursting.
    let flare = k % 2 == 0;
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        stamp(&mut c, 20 + dx, 5 + dy, &STAR, &[('#', if flare { 6 } else { 1 })]);
    }
    stamp(&mut c, 20, 5, &STAR, &[('#', if flare { 7 } else { 5 })]);
    if flare {
        for (x, y) in [(17isize, 6isize), (31, 6), (24, 2), (18, 13), (30, 13)] {
            c.set(x, y, 7);
        }
    }
    // The marquee.
    c.rect(1, 17, 46, 15, 1);
    c.rect(2, 18, 44, 13, 11);
    c.rect(2, 18, 44, 2, 9);
    c.rect(2, 29, 44, 2, 9);
    let x = 24 - Canvas::text_width_scaled("SHOW", 2) / 2;
    c.text_scaled(x, 20, "SHOW", 10, 2);
    c.set(6, 24, 9);
    c.set(41, 24, 9);
    bulbs_round(&mut c, 1, 17, 46, 15, k, 7, 8);
    // Posters: a dancer in feathers, a magician's hat.
    for (n, x) in [4isize, 36].into_iter().enumerate() {
        c.rect(x, 33, 8, 11, 1);
        c.rect(x + 1, 34, 6, 9, 14);
        if n == 0 {
            c.hline(x + 2, x + 5, 35, 12);
            c.set(x + 1, 36, 12);
            c.set(x + 6, 36, 12);
            c.rect(x + 3, 36, 2, 2, 11);
            c.rect(x + 3, 38, 2, 3, 12);
            c.hline(x + 2, x + 5, 41, 12);
        } else {
            c.rect(x + 3, 35, 2, 3, 11);
            c.hline(x + 2, x + 5, 38, 11);
            c.set(x + 2, 40, 5);
            c.set(x + 4, 41, 15);
            c.set(x + 5, 39, 5);
        }
    }
    // Doors under the lights, the booth between them.
    c.rect(13, 32, 22, 13, 1);
    c.rect(14, 33, 20, 11, 14);
    bulbs_h(&mut c, 14, 33, 33, FRAMES - k, 7, 8);
    for x in [14isize, 28] {
        c.rect(x, 35, 6, 10, 9);
        c.rect(x + 1, 36, 4, 5, 13);
        c.set(x + 4, 42, 5);
    }
    c.rect(21, 35, 6, 10, 5);
    c.rect(22, 36, 4, 4, 13);
    c.rect(23, 37, 2, 3, 2);
    c.hline(21, 26, 41, 6);
    c.rect(12, 45, 24, 2, 10);
    c
}

/// The buffet: a long chrome diner with EATS on the roof and an arrow of bulbs.
fn buffet(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#1f7a78", "#36a8a0", "#8adcd0", "#dfe8ec", "#94a4ae", "#fff4c4", "#7a4a2c", "#ff5a48", "#8a2430",
        "#ffd676", "#1c1628", "#f4c452", "#fbf6ec", "#c8743a",
    ]);
    // Sign on its posts.
    c.rect(10, 14, 2, 12, 6);
    c.rect(36, 14, 2, 12, 6);
    c.rect(5, 3, 36, 15, 1);
    c.rect(6, 4, 34, 13, 12);
    neon(&mut c, 23, 5, "EATS", 9, 10);
    bulbs_round(&mut c, 5, 3, 36, 15, k, 7, 8);
    // An arrow swooping down to the door.
    let path = [(43isize, 5isize), (45, 7), (46, 10), (46, 13), (45, 16), (43, 19), (40, 21)];
    for (i, (x, y)) in path.into_iter().enumerate() {
        c.rect(x - 1, y - 1, 3, 3, 1);
        c.set(x, y, if (i as isize + FRAMES - k) % FRAMES == 0 { 8 } else { 7 });
    }
    // Fork and knife, crossed over the sign.
    c.vline(2, 2, 14, 5);
    c.vline(1, 2, 5, 5);
    c.vline(3, 2, 5, 5);
    // The diner: ribbed chrome, a band of teal, windows with people's supper in them.
    c.rect(1, 24, 46, 21, 1);
    c.rect(2, 22, 44, 3, 1);
    c.hline(3, 44, 23, 5);
    c.rect(2, 25, 44, 19, 5);
    for y in [26isize, 40, 42] {
        c.hline(2, 45, y, 6);
    }
    c.rect(2, 28, 44, 11, 3);
    c.hline(2, 45, 28, 4);
    c.hline(2, 45, 38, 2);
    for x in [4isize, 12, 32, 40] {
        let w = if x == 40 { 5 } else { 7 };
        c.rect(x, 30, w, 7, 1);
        c.rect(x + 1, 31, w - 2, 5, 11);
        c.hline(x + 1, x + w - 2, 35, 15);
        c.set(x + 2, 34, 9);
        c.set(x + w - 3, 34, 14);
        // Steam off the plates.
        c.set(x + 2 + k % 2, 32, 14);
    }
    c.rect(20, 28, 10, 17, 1);
    c.rect(21, 29, 8, 3, 11);
    c.rect(21, 33, 8, 12, 9);
    c.rect(22, 34, 6, 5, 11);
    c.vline(25, 34, 38, 1);
    c.rect(22, 40, 6, 2, 5);
    c.set(27, 39, 13);
    c.rect(19, 45, 12, 2, 6);
    for x in [4isize, 38] {
        c.rect(x, 43, 6, 3, 1);
        c.rect(x + 1, 43, 4, 2, 15);
        c.set(x + 1, 42, 3);
        c.set(x + 3, 41, 3);
        c.set(x + 4, 42, 4);
    }
    c
}

const HEART: [&str; 9] =
    ["..##...##..", ".####.####.", "###########", "###########", ".#########.", "..#######..", "...#####...", "....###....", ".....#....."];

/// The wedding chapel: small, white, steepled, and lit up like a birthday cake.
fn chapel(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#c9b8c4", "#e6dae0", "#fbf6f4", "#ff8cb8", "#c0487c", "#fff4c4", "#94705a", "#ff3c6c", "#7c1c40",
        "#ffd676", "#6c9ad8", "#f4c452", "#4c8c4c", "#8a5a44",
    ]);
    // Steeple.
    for y in 0..9isize {
        let half = y / 2;
        c.hline(24 - half - 1, 24 + half + 1, y + 1, 1);
        c.hline(24 - half, 24 + half, y + 1, 5);
    }
    c.set(24, 0, 13);
    c.rect(19, 9, 11, 9, 1);
    c.rect(20, 10, 9, 8, 4);
    c.rect(22, 11, 5, 6, 11);
    c.vline(24, 11, 16, 8);
    // Pink shingles.
    c.shingled_roof(24, 15, 27, 5, 21, 1, 6, 5, 5, 4);
    c.rect(18, 9, 13, 8, 1);
    c.rect(19, 10, 11, 6, 4);
    c.rect(22, 11, 5, 5, 11);
    c.set(24, 12, 13);
    c.set(23, 13, 13);
    c.set(25, 13, 13);
    // Walls.
    c.rect(5, 26, 38, 19, 1);
    c.rect(6, 27, 36, 17, 4);
    for y in (29..44isize).step_by(3) {
        c.hline(6, 41, y, 3);
    }
    // The heart over the door, beating.
    let big = k % 2 == 0;
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        stamp(&mut c, 19 + dx, 19 + dy, &HEART, &[('#', if big { 5 } else { 10 })]);
    }
    stamp(&mut c, 19, 19, &HEART, &[('#', if big { 9 } else { 6 })]);
    c.set(21, 21, 4);
    // I DO on a board either side of nothing at all.
    c.rect(16, 29, 17, 7, 1);
    c.rect(17, 30, 15, 5, 10);
    sign(&mut c, 24, 30, "I DO", if big { 7 } else { 5 }, 1);
    bulbs_h(&mut c, 7, 41, 27, k, 7, 8);
    // Stained glass and window boxes.
    for x in [9isize, 34] {
        c.rect(x, 31, 6, 9, 1);
        c.rect(x + 1, 32, 4, 7, 12);
        c.rect(x + 1, 34, 4, 2, 9);
        c.set(x + 2, 33, 11);
        c.set(x + 3, 37, 11);
        c.rect(x - 1, 40, 8, 2, 15);
        for i in 0..4isize {
            c.set(x + i * 2 - 1, 39, 5);
            c.set(x + i * 2, 40, 14);
        }
    }
    // Double doors, petals on the step.
    c.rect(19, 36, 11, 9, 1);
    c.rect(20, 37, 9, 8, 15);
    c.vline(24, 37, 44, 1);
    c.set(23, 41, 13);
    c.set(25, 41, 13);
    c.rect(18, 45, 13, 2, 2);
    for (i, x) in [19isize, 22, 26, 29].into_iter().enumerate() {
        c.set(x, 45 + (i as isize + k) % 2, 9);
    }
    c
}

/// The pawn shop: old brick, bars, three gold balls, and everything anyone ever lost.
fn pawn(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#5c2c28", "#86443a", "#a85e4c", "#f4c452", "#a8701e", "#fff4c4", "#3c3a44", "#ff5a48", "#741e2a",
        "#5cf0c8", "#1c1826", "#c8d0d4", "#b87838", "#6c7078",
    ]);
    c.rect(4, 9, 40, 36, 1);
    c.rect(5, 10, 38, 34, 3);
    for y in 10..44isize {
        for x in 5..43isize {
            if y % 3 == 0 || (x + (y / 3) * 3) % 6 == 0 {
                c.set(x, y, 2);
            } else if (x * 5 + y * 7) % 23 == 0 {
                c.set(x, y, 4);
            }
        }
    }
    c.rect(3, 7, 42, 4, 1);
    c.hline(4, 43, 8, 4);
    // The three balls on their bracket.
    c.hline(20, 28, 1, 8);
    c.vline(24, 1, 7, 8);
    for (x, y) in [(20isize, 3isize), (28, 3), (24, 6)] {
        c.circle(x as f32, y as f32, 2.4, 2.4, 1);
        c.circle(x as f32, y as f32, 1.6, 1.6, 5);
        c.set(x - 1, y - 1, 7);
    }
    // PAWN, one letter on the blink.
    c.rect(4, 11, 40, 14, 1);
    c.rect(5, 12, 38, 12, 12);
    let mut x = 24 - Canvas::text_width_scaled("PAWN", 2) / 2;
    for (i, ch) in ["P", "A", "W", "N"].iter().enumerate() {
        let out = i == 2 && k == 1;
        c.text_scaled(x, 13, ch, if out { 10 } else { 9 }, 2);
        x += Canvas::text_width_scaled(ch, 2) + 2;
    }
    c.hline(6, 41, 23, if k == 2 { 9 } else { 10 });
    // Barred windows: a guitar, a trumpet, a stack of rings.
    for x in [6isize, 32] {
        c.rect(x, 27, 10, 12, 1);
        c.rect(x + 1, 28, 8, 10, 12);
    }
    c.circle(10.0, 34.0, 2.0, 2.4, 14);
    c.circle(10.0, 31.5, 1.4, 1.4, 14);
    c.vline(10, 28, 31, 13);
    c.set(10, 34, 1);
    c.hline(34, 39, 32, 5);
    c.rect(38, 31, 2, 3, 5);
    c.set(35, 35, 5);
    c.set(37, 36, 13);
    c.set(39, 35, 11);
    for x in [6isize, 32] {
        for b in (2..9isize).step_by(3) {
            c.vline(x + b, 28, 37, 15);
        }
    }
    // The door, with OPEN lit above it.
    c.rect(16, 26, 16, 7, 1);
    sign(&mut c, 24, 27, "OPEN", if k == 3 { 7 } else { 11 }, 1);
    c.rect(19, 33, 10, 12, 1);
    c.rect(20, 34, 8, 11, 8);
    c.rect(21, 35, 6, 5, 12);
    c.hline(21, 26, 37, 15);
    c.set(26, 42, 5);
    c.rect(2, 45, 44, 2, 15);
    // A guitar amp and a crate out front.
    c.rect(33, 40, 7, 6, 1);
    c.rect(34, 41, 5, 4, 8);
    c.circle(36.0, 43.0, 1.4, 1.4, 15);
    c.rect(8, 41, 7, 5, 1);
    c.rect(9, 42, 5, 3, 14);
    c.hline(9, 13, 43, 6);
    c
}

/// The riverboat: three white decks, two crowned stacks, and a red wheel that turns.
fn riverboat(k: isize) -> Canvas {
    let mut c = canvas(&[
        OUT, "#c8c4c8", "#ece8e4", "#fffdf6", "#f4c452", "#a8701e", "#fff4c4", "#8c6444", "#d8343c", "#8a1c30",
        "#ffd676", "#2a2030", "#3c6ea0", "#8cc8e4", "#5a4038",
    ]);
    // Stacks, with a puff out of each in turn.
    for (n, x) in [11isize, 18].into_iter().enumerate() {
        c.rect(x, 4, 4, 14, 1);
        c.rect(x + 1, 5, 2, 13, 12);
        c.hline(x - 1, x + 4, 4, 5);
        c.set(x - 1, 3, 5);
        c.set(x + 1, 3, 5);
        c.set(x + 2, 3, 5);
        c.set(x + 4, 3, 5);
        if k / 2 == n as isize {
            c.rect(x + k % 2, 1, 3, 2, 2);
            c.set(x + 3, 0, 2);
        }
    }
    // Pilot house.
    c.rect(24, 5, 11, 9, 1);
    c.rect(25, 6, 9, 8, 4);
    c.rect(26, 8, 7, 4, 14);
    c.vline(29, 8, 11, 3);
    c.hline(23, 35, 5, 9);
    c.set(29, 4, 5);
    // Decks, each with its railing, windows and string of lights.
    for (n, (x0, x1, y)) in [(8isize, 38isize, 14isize), (5, 39, 22), (3, 39, 30)].into_iter().enumerate() {
        c.rect(x0, y, x1 - x0 + 1, 9, 1);
        c.rect(x0 + 1, y + 1, x1 - x0 - 1, 7, 4);
        c.hline(x0 + 1, x1 - 1, y + 7, 2);
        c.hline(x0 - 1, x1 + 1, y, 9);
        for x in (x0 + 2..x1 - 3).step_by(5) {
            c.rect(x, y + 2, 3, 4, 11);
            c.vline(x + 1, y + 2, y + 5, 6);
        }
        for x in (x0 + 1..x1).step_by(2) {
            c.set(x, y + 6, 3);
        }
        bulbs_h(&mut c, x0, x1, y + 1, (k + n as isize) % FRAMES, 7, 8);
    }
    // Her name on the boiler deck.
    c.rect(8, 29, 23, 8, 1);
    c.rect(9, 30, 21, 6, 10);
    sign(&mut c, 19, 30, "LUCKY", 5, 1);
    // The door and its gangway.
    c.rect(19, 38, 10, 8, 1);
    // The hull.
    for y in 38..44isize {
        let cut = (y - 38) / 2;
        c.hline(1 + cut, 42, y, if y == 38 { 5 } else { 9 });
        c.set(cut, y, 1);
    }
    c.hline(3, 42, 43, 10);
    c.hline(4, 42, 44, 1);
    c.rect(20, 37, 8, 8, 1);
    c.rect(21, 38, 6, 7, 15);
    c.vline(24, 38, 44, 1);
    c.rect(19, 45, 10, 3, 8);
    for x in (20..29isize).step_by(3) {
        c.vline(x, 45, 47, 15);
    }
    // The wheel.
    let (cx, cy) = (41.0f32, 34.0f32);
    c.circle(cx, cy, 6.4, 11.4, 1);
    c.circle(cx, cy, 5.4, 10.4, 10);
    c.circle(cx, cy, 4.0, 8.8, 12);
    for i in 0..6 {
        let a = (i as f32 + k as f32 / 4.0) / 6.0 * std::f32::consts::TAU;
        c.line(41, 34, (cx + a.cos() * 5.0).round() as isize, (cy + a.sin() * 10.0).round() as isize, 9);
        c.line(
            (cx + a.cos() * 5.6 - 1.0).round() as isize,
            (cy + a.sin() * 10.4).round() as isize,
            (cx + a.cos() * 5.6 + 1.0).round() as isize,
            (cy + a.sin() * 10.4).round() as isize,
            9,
        );
    }
    c.rect(40, 33, 3, 3, 5);
    // Water folding along her side, the wheel throwing it up behind.
    for x in 1..47isize {
        if (x + k * 2) % 6 < 3 && !(19..29).contains(&x) {
            c.set(x, 45, 14);
        }
        if (x + 3 + FRAMES * 2 - k) % 7 < 3 && !(19..29).contains(&x) {
            c.set(x, 46, 13);
        }
    }
    for i in 0..4isize {
        c.set(38 + i * 2 + k % 2, 44 - (i + k) % 3, 4);
    }
    c
}

/// Which building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum House {
    GoldenBear,
    Hotel,
    Club,
    Theater,
    Buffet,
    Chapel,
    Pawn,
    Riverboat,
}

/// A building's four pictures.
pub(super) fn exterior(house: House) -> Vec<String> {
    let draw = match house {
        House::GoldenBear => golden_bear,
        House::Hotel => hotel,
        House::Club => club,
        House::Theater => theater,
        House::Buffet => buffet,
        House::Chapel => chapel,
        House::Pawn => pawn,
        House::Riverboat => riverboat,
    };
    (0..FRAMES).map(|k| draw(k).encode()).collect()
}

/// The small picture of a building's inside that every structure carries (the game shows the big
/// rooms in `village_interiors` instead).
pub(super) fn interior(house: House) -> String {
    let (wall, panel, floor, seam) = match house {
        House::GoldenBear => ("#38224e", "#7a4c9c", "#a8323c", "#8a2430"),
        House::Hotel => ("#6a2c4c", "#cf7492", "#c8a074", "#ac845c"),
        House::Club => ("#1c1826", "#3d394c", "#2c5c48", "#234a3a"),
        House::Theater => ("#1d3566", "#4a7cc4", "#8a1c30", "#701626"),
        House::Buffet => ("#1f7a78", "#8adcd0", "#dfe0d8", "#b8c4bc"),
        House::Chapel => ("#94705a", "#fbf6f4", "#d8b890", "#bc9870"),
        House::Pawn => ("#3c2824", "#86443a", "#8c6444", "#735038"),
        House::Riverboat => ("#5a4038", "#ece8e4", "#b87848", "#9c6238"),
    };
    let mut c = make_interior_shell_48(&[wall, panel, "#a8701e", floor, seam, "#d8343c", "#f4c452", "#2c8c58", "#fbf6ec", "#1b1420"], 1, 2, 3, 4, 5, 6);
    let salt = house as isize;
    // Two green tables, a counter along the back and lamps, moved about from house to house.
    for (x, y) in [(6 + salt % 3, 16isize), (30 - salt % 4, 16 + salt % 3), (6 + salt % 5, 29), (31, 30 - salt % 2)] {
        c.rect(x, y, 11, 7, 10);
        c.rect(x + 1, y + 1, 9, 4, 8);
        c.hline(x + 1, x + 9, y + 5, 3);
        c.set(x + 3, y + 2, 9);
        c.set(x + 6, y + 3, 7);
    }
    c.rect(8 + salt, 10, 24, 3, 10);
    c.rect(9 + salt, 10, 22, 2, 7);
    for x in (4..45isize).step_by(8) {
        c.set(x, 4, 7);
        c.set(x, 5, 9);
    }
    c
        .encode()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_good_pixel_art() {
        use House::*;
        for house in [GoldenBear, Hotel, Club, Theater, Buffet, Chapel, Pawn, Riverboat] {
            let mut all = exterior(house);
            assert!(all.windows(2).all(|w| w[0] != w[1]), "{house:?}: its lights move");
            all.push(interior(house));
            for (i, art) in all.iter().enumerate() {
                let p = crate::parse_pixel_art(art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{house:?} {i}: {e}"));
                assert_eq!((p.width, p.height), (48, 48), "{house:?}");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/casino-{house:?}-{i}.rgba"), p.pixels.concat()).unwrap();
                }
            }
        }
    }
}
