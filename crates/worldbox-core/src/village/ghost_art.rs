//! The buildings of the deserted town at Granite Falls (ghost_town.rs), drawn with the same 48x48
//! `Canvas` as every other town's: brick, granite and faded paint, with the roofs in, the glass out
//! and the ivy over it, and something looking out of the dark.

use super::logging_art::{blinking, chance, still, Blinking};
use super::Canvas;

const PALETTE: [&str; 15] = [
    "#1c1a1d", "#3d3633", "#74453a", "#96614e", "#b8ab8c", "#8c8069", "#5f8a86", "#3d5a5c", "#92969a", "#63686f", "#55703a",
    "#0f0d10", "#ffcc40", "#a83c2e", "#dcd3b4",
];
const OUT: u8 = 1;
const DARK: u8 = 2;
const BRICK: u8 = 3;
const BRICK_LT: u8 = 4;
const CREAM: u8 = 5;
const CREAM_DK: u8 = 6;
const TEAL: u8 = 7;
const TEAL_DK: u8 = 8;
const STONE: u8 = 9;
const STONE_DK: u8 = 10;
const IVY: u8 = 11;
const VOID: u8 = 12;
const EYE: u8 = 13;
const RED: u8 = 14;
const SIGN: u8 = 15;

fn canvas() -> Canvas {
    Canvas::new(48, 48, &PALETTE)
}

fn px(c: &Canvas, x: isize, y: isize) -> u8 {
    if x < 0 || y < 0 || x >= c.w as isize || y >= c.h as isize {
        0
    } else {
        c.px[y as usize * c.w + x as usize]
    }
}

/// Brickwork, with bricks fallen out of it.
fn bricks(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, lt: u8, dk: u8, salt: u32) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let row = (y - y0) / 2;
            let brick = (x + (row % 2) * 2) / 4;
            let joint = (y - y0) % 2 == 1 && chance(x, y, salt) < 34 || (x + (row % 2) * 2) % 4 == 0 && (y - y0) % 2 == 0;
            let col = if chance(brick, row, salt + 1) < 3 {
                DARK
            } else if joint || chance(brick, row, salt + 2) < 26 {
                dk
            } else {
                lt
            };
            c.set(x, y, col);
        }
    }
}

/// Painted boards laid flat, the paint coming off in patches.
fn boards(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, lt: u8, dk: u8, salt: u32) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let bare = chance(x / 3, (y - y0) / 3, salt) < 15 && chance(x, y, salt + 1) < 80;
            let col = if (y - y0) % 3 == 2 { dk } else if bare { CREAM_DK } else { lt };
            c.set(x, y, if bare && (y - y0) % 3 == 2 { DARK } else { col });
        }
    }
}

/// Cut granite, coursed.
fn granite(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, salt: u32) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let row = (y - y0) / 4;
            let joint = (y - y0) % 4 == 3 || (x + row * 3) % 7 == 0;
            let block = chance((x + row * 3) / 7, row, salt);
            c.set(x, y, if joint { STONE_DK } else if block < 14 { CREAM_DK } else if block < 24 { STONE_DK } else { STONE });
        }
    }
}

/// A hole broken in, ragged all round: the dark inside and what's left of the rafters.
fn hole(c: &mut Canvas, cx: isize, cy: isize, rx: isize, ry: isize, rafters: bool) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            if px(c, cx + x, cy + y) == 0 {
                continue;
            }
            let d = (x * x * 100) / (rx * rx).max(1) + (y * y * 100) / (ry * ry).max(1);
            if d + chance(cx + x, cy + y, 77) as isize / 2 < 105 {
                c.set(cx + x, cy + y, if rafters && (x + 40) % 4 == 0 { DARK } else { VOID });
            } else if d < 125 {
                c.set(cx + x, cy + y, OUT);
            }
        }
    }
}

/// Ivy let grow: hanging from `y0` down, longer in some places than others.
fn ivy(c: &mut Canvas, x0: isize, x1: isize, y0: isize, long: isize, salt: u32) {
    for x in x0..=x1 {
        let reach = long * chance(x / 3, 1, salt) as isize / 100 + (chance(x, 2, salt) % 3) as isize;
        for y in y0..y0 + reach {
            let here = px(c, x, y);
            if here != 0 && here != EYE && chance(x, y, salt + 3) < 82 {
                c.set(x, y, if chance(x, y, salt + 4) < 22 { TEAL_DK } else { IVY });
            }
        }
    }
}

/// Weeds along the foot of a wall.
fn weeds(c: &mut Canvas, x0: isize, x1: isize, y: isize, salt: u32) {
    for x in x0..=x1 {
        if chance(x, 7, salt) < 46 {
            c.vline(x, y - (chance(x, 8, salt) % 4) as isize, y, IVY);
        }
    }
}

/// A window with the glass gone: a few teeth of it left, and the dark.
fn window(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize) {
    c.rect(x, y, w, h, OUT);
    c.rect(x + 1, y + 1, w - 2, h - 2, VOID);
    c.set(x + 1, y + 1, STONE);
    c.set(x + w - 2, y + h - 2, STONE);
    c.set(x + w - 2, y + h - 3, TEAL);
    c.set(x + 1, y + h - 2, TEAL);
}

/// The same with boards nailed over it, for all the good it did.
fn boarded(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize) {
    window(c, x, y, w, h);
    c.line(x, y + 1, x + w - 1, y + h - 3, CREAM);
    c.line(x, y + 2, x + w - 1, y + h - 2, CREAM_DK);
    c.line(x, y + h - 3, x + w - 1, y + 2, CREAM_DK);
}

fn eyes(c: &mut Canvas, x: isize, y: isize, open: bool) {
    let col = if open { EYE } else { VOID };
    c.set(x, y, col);
    c.set(x + 3, y, col);
    if open {
        c.set(x + 1, y, RED);
        c.set(x + 4, y, RED);
    }
}

fn claws(c: &mut Canvas, x: isize, y: isize, len: isize) {
    for k in 0..4isize {
        c.line(x + k * 2 + 2, y + k % 2, x + k * 2, y + len - (k + 1) % 2, VOID);
    }
}

/// An open doorway, the door gone or hanging.
fn doorway(c: &mut Canvas, x: isize, y: isize, w: isize, foot: isize, hung: Option<u8>) {
    c.rect(x, y, w, foot - y + 1, OUT);
    c.rect(x + 1, y + 1, w - 2, foot - y, VOID);
    if let Some(col) = hung {
        for k in 0..(foot - y) {
            c.hline(x + 1 + k / 6, x + 3 + k / 6, y + 1 + k, if k % 5 == 4 { DARK } else { col });
            c.set(x + 4 + k / 6, y + 1 + k, OUT);
        }
    }
}

/// The cracked concrete in front.
fn pavement(c: &mut Canvas, x0: isize, x1: isize) {
    c.rect(x0, 44, x1 - x0 + 1, 3, OUT);
    for x in x0 + 1..x1 {
        let gone = chance(x / 2, 3, 5) < 14;
        c.set(x, 45, if gone { IVY } else if x % 8 == 0 { DARK } else { STONE });
    }
}

/// Letters on a board, those named in `lost` fallen off (their ghosts still show).
fn lettering(c: &mut Canvas, x: isize, y: isize, s: &str, scale: isize, ink: u8, ghost: u8, lost: &[usize]) {
    let mut cx = x;
    for (i, ch) in s.chars().enumerate() {
        let one = ch.to_string();
        let wide = if ch == ' ' { 2 * scale } else { c.text_scaled(cx, y, &one, if lost.contains(&i) { ghost } else { ink }, scale) };
        cx += wide + scale;
    }
}

// ---------------------------------------------------------------------------
// Main Street
// ---------------------------------------------------------------------------

/// The sheriff's office (footprint 3): granite, with a barred window, and the bars bent apart.
pub(super) fn sheriff() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        granite(&mut c, 4, 14, 43, 43, 11);
        // The parapet, knocked down at the right.
        for x in 2..46isize {
            let drop = if x > 30 { (x - 30) / 3 + (chance(x, 1, 12) % 3) as isize } else { 0 };
            c.rect(x, 9 + drop, 1, 6, if x == 2 || x == 45 { OUT } else { STONE });
            c.set(x, 9 + drop, OUT);
            c.set(x, 10 + drop, SIGN);
            c.set(x, 14.max(14 + drop - 3), STONE_DK);
            for y in 7..9 + drop {
                c.set(x, y, 0);
            }
        }
        // SHERIFF, and the star over it.
        c.rect(6, 17, 32, 9, OUT);
        c.rect(7, 18, 30, 7, TEAL_DK);
        lettering(&mut c, 9, 19, "SHERIFF", 1, SIGN, DARK, &[4]);
        for (x, y, w) in [(21isize, 5isize, 1isize), (20, 6, 3), (17, 7, 9), (18, 8, 7), (19, 9, 5), (18, 10, 7), (18, 11, 2), (23, 11, 2)] {
            c.rect(x, y, w, 1, EYE);
        }
        for (x, y) in [(20isize, 5isize), (22, 5), (19, 6), (23, 6), (16, 7), (26, 7), (17, 8), (25, 8), (18, 9), (24, 9), (17, 10), (25, 10), (17, 11), (25, 11)] {
            c.set(x, y, OUT);
        }
        // The cell window: the bars pulled open like a curtain.
        c.rect(26, 29, 15, 10, OUT);
        c.rect(27, 30, 13, 8, VOID);
        for (x0, x1) in [(28isize, 28isize), (31, 29), (36, 38), (39, 39)] {
            c.line(x0, 30, x1, 34, STONE);
            c.line(x1, 34, x0, 37, STONE);
        }
        eyes(&mut c, 31, 33, open);
        doorway(&mut c, 9, 29, 11, 43, Some(TEAL));
        claws(&mut c, 20, 30, 9);
        ivy(&mut c, 36, 44, 18, 16, 13);
        pavement(&mut c, 2, 45);
        weeds(&mut c, 3, 44, 44, 14);
        c
    })
}

/// The mercantile (footprint 4): two storeys of brick, the awning in rags.
pub(super) fn mercantile() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        bricks(&mut c, 3, 7, 44, 43, BRICK_LT, BRICK, 21);
        // A cornice with a piece out of it.
        c.rect(1, 3, 46, 5, OUT);
        c.hline(2, 45, 4, SIGN);
        c.hline(2, 45, 5, CREAM);
        c.hline(2, 45, 6, CREAM_DK);
        for x in (3..45isize).step_by(4) {
            c.set(x, 6, OUT);
        }
        for (y, x0, x1) in [(3isize, 9isize, 17isize), (4, 10, 17), (5, 10, 16), (6, 11, 15), (7, 12, 14)] {
            c.rect(x0, y, x1 - x0 + 1, 1, 0);
            c.set(x0 - 1, y, OUT);
            c.set(x1 + 1, y, OUT);
        }
        c.hline(11, 15, 8, OUT);
        // Upstairs windows; one has been put through from inside.
        window(&mut c, 6, 10, 7, 8);
        boarded(&mut c, 17, 10, 7, 8);
        window(&mut c, 36, 10, 7, 8);
        hole(&mut c, 29, 13, 5, 5, false);
        eyes(&mut c, 27, 13, open);
        // MERCANTILE
        c.rect(3, 19, 42, 8, OUT);
        c.rect(4, 20, 40, 6, SIGN);
        lettering(&mut c, 5, 21, "MERCANTILE", 1, RED, CREAM_DK, &[3, 8]);
        // The awning: stripes, slashed through, down at the right.
        for x in 3..45isize {
            let drop = if x > 28 { (x - 28) / 3 } else { 0 };
            let torn = chance(x / 2, 5, 22) < 26;
            let deep = if torn { 2 } else { 5 + (chance(x, 6, 22) % 2) as isize };
            for k in 0..deep {
                c.set(x, 28 + drop + k, if k == 0 { OUT } else if (x / 3) % 2 == 0 { RED } else { CREAM });
            }
            c.set(x, 28 + drop + deep, OUT);
        }
        // The shop windows and the door between.
        c.rect(4, 34, 14, 9, OUT);
        c.rect(5, 35, 12, 7, VOID);
        c.line(5, 41, 9, 35, STONE);
        c.line(12, 41, 14, 38, TEAL);
        c.rect(31, 38, 13, 6, OUT);
        c.rect(32, 39, 11, 4, VOID);
        c.set(34, 42, STONE);
        c.set(40, 41, TEAL);
        doorway(&mut c, 20, 33, 9, 43, None);
        c.line(21, 43, 27, 38, CREAM_DK);
        eyes(&mut c, 9, 38, open);
        ivy(&mut c, 38, 45, 8, 20, 23);
        pavement(&mut c, 1, 46);
        weeds(&mut c, 2, 45, 44, 24);
        c
    })
}

/// The Bijou (footprint 4): a marquee that still says what was on, less a few letters.
pub(super) fn cinema() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        bricks(&mut c, 4, 10, 43, 43, CREAM, CREAM_DK, 31);
        // A stepped front.
        for (x0, x1, y) in [(4isize, 43isize, 9isize), (9, 38, 6), (15, 32, 3)] {
            c.rect(x0 - 1, y - 1, x1 - x0 + 3, 12 - y, OUT);
            c.rect(x0, y, x1 - x0 + 1, 11 - y, CREAM);
            c.hline(x0, x1, y, SIGN);
        }
        for x in [8isize, 14, 33, 39] {
            c.vline(x, 11, 27, CREAM_DK);
            c.vline(x + 1, 11, 27, SIGN);
        }
        // The upright sign, swung out of true.
        for y in 1..29isize {
            let lean = (y - 1) / 9;
            c.hline(19 + lean, 27 + lean, y, OUT);
            c.hline(20 + lean, 26 + lean, y, if y == 1 || y == 28 { OUT } else { RED });
            if y % 3 == 0 {
                c.set(20 + lean, y, if chance(y, 1, 32) < 50 { EYE } else { DARK });
                c.set(26 + lean, y, if chance(y, 2, 32) < 50 { EYE } else { DARK });
            }
        }
        for (i, ch) in ["B", "I", "J", "O", "U"].iter().enumerate() {
            let (x, y) = (22 + (i as isize * 5) / 9, 3 + i as isize * 5);
            c.text(if *ch == "I" { x + 1 } else { x }, y, ch, if i == 3 { DARK } else { SIGN });
        }
        // The marquee, cracked across and hanging off its chains at the right.
        for x in 2..46isize {
            let drop = if x > 30 { (x - 30) / 4 } else { 0 };
            c.vline(x, 28 + drop, 36 + drop, OUT);
            c.vline(x, 30 + drop, 34 + drop, SIGN);
            c.set(x, 29 + drop, if x % 3 == 0 { EYE } else { BRICK });
            c.set(x, 35 + drop, if x % 3 == 1 { EYE } else { BRICK });
        }
        lettering(&mut c, 5, 30, "THE EN", 1, OUT, CREAM, &[5]);
        c.set(37, 33, OUT);
        c.set(38, 34, OUT);
        c.line(29, 29, 32, 36, VOID);
        // Under it, the way in.
        c.rect(6, 37, 36, 8, OUT);
        c.rect(7, 37, 34, 7, VOID);
        c.rect(20, 38, 7, 6, OUT);
        c.rect(21, 39, 5, 5, TEAL_DK);
        c.rect(22, 39, 3, 2, VOID);
        eyes(&mut c, 10, 40, open);
        eyes(&mut c, 32, 41, open);
        // Posters nobody took down.
        for x in [16isize, 29] {
            c.rect(x, 38, 3, 5, CREAM_DK);
            c.set(x + 1, 40, RED);
        }
        ivy(&mut c, 3, 12, 11, 15, 33);
        pavement(&mut c, 1, 46);
        weeds(&mut c, 2, 45, 44, 34);
        c
    })
}

/// The Silver Spoon (footprint 4): a chrome diner with its side torn open.
pub(super) fn diner() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        // The car: a long rounded box.
        c.rect(3, 18, 42, 26, OUT);
        c.rect(5, 16, 38, 3, OUT);
        c.rect(5, 17, 38, 2, STONE);
        for y in 19..43isize {
            let col = match y {
                19 | 20 => SIGN,
                21 | 36 => TEAL_DK,
                22..=24 | 37..=39 => TEAL,
                25 | 35 | 40 => STONE_DK,
                41 | 42 => STONE,
                _ => VOID,
            };
            c.hline(4, 43, y, col);
        }
        for x in 4..44isize {
            for y in [22isize, 23, 24, 37, 38, 39, 41, 42] {
                if chance(x / 2, y / 2, 41) < 17 {
                    c.set(x, y, BRICK);
                }
            }
        }
        // The windows, end to end.
        for x in (4..44isize).step_by(8) {
            c.vline(x, 26, 34, STONE);
            c.vline(x + 1, 26, 34, OUT);
        }
        c.line(6, 33, 10, 27, STONE);
        c.line(15, 34, 18, 30, TEAL);
        eyes(&mut c, 14, 30, open);
        // Ripped open by the door, the metal peeled back.
        for (y, x0, x1) in [(20isize, 33isize, 35isize), (21, 32, 37), (22, 32, 39), (23, 31, 39), (24, 31, 40), (25, 32, 40), (26, 31, 41)] {
            c.hline(x0, x1, y, VOID);
            c.set(x0 - 1, y, SIGN);
            c.set(x1 + 1, y, OUT);
        }
        c.rect(31, 27, 11, 17, OUT);
        c.rect(32, 27, 9, 17, VOID);
        eyes(&mut c, 34, 31, open);
        c.line(40, 43, 43, 36, SIGN);
        // The roof sign: a spoon as long as the diner, and what it says.
        c.vline(9, 11, 16, OUT);
        c.vline(38, 12, 16, OUT);
        c.rect(5, 4, 31, 9, OUT);
        c.rect(6, 5, 29, 7, RED);
        lettering(&mut c, 9, 6, "DINER", 1, SIGN, BRICK, &[1]);
        c.line(28, 11, 40, 5, OUT);
        c.line(28, 10, 40, 4, SIGN);
        c.circle(42.0, 3.5, 3.4, 2.6, OUT);
        c.circle(42.0, 3.5, 2.4, 1.6, STONE);
        for (x, y) in [(6isize, 11isize), (7, 11), (6, 10), (33, 5), (34, 5), (34, 6)] {
            c.set(x, y, 0);
        }
        claws(&mut c, 21, 36, 7);
        pavement(&mut c, 1, 46);
        weeds(&mut c, 2, 45, 44, 42);
        c
    })
}

/// The courthouse (footprint 4): granite columns, and a clock that stopped at ten past three.
pub(super) fn courthouse() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        granite(&mut c, 3, 22, 44, 41, 51);
        // The clock tower, cracked from top to bottom.
        granite(&mut c, 17, 5, 30, 20, 52);
        for y in 0..6isize {
            c.hline(23 - y, 24 + y, y, if y == 0 { OUT } else { TEAL_DK });
            c.set(22 - y, y, OUT);
            c.set(25 + y, y, OUT);
        }
        for (x, y) in [(27isize, 3isize), (28, 4), (29, 5), (28, 3), (29, 4)] {
            c.set(x, y, 0);
        }
        c.circle(23.5, 11.5, 5.4, 5.4, OUT);
        c.circle(23.5, 11.5, 4.4, 4.4, SIGN);
        c.line(23, 11, 27, 11, OUT);
        c.line(23, 11, 25, 9, RED);
        for (x, y) in [(23isize, 8isize), (23, 15), (20, 11)] {
            c.set(x, y, DARK);
        }
        c.line(30, 6, 29, 14, VOID);
        c.line(29, 14, 26, 21, VOID);
        // The pediment and its columns; one of them lies on the steps.
        for y in 0..7isize {
            c.hline(23 - y * 3, 24 + y * 3, 19 + y, if y == 6 { SIGN } else { STONE });
            c.set(22 - y * 3, 19 + y, OUT);
            c.set(25 + y * 3, 19 + y, OUT);
            c.set(23 - y * 3, 19 + y, SIGN);
        }
        c.hline(3, 44, 26, OUT);
        c.rect(5, 27, 38, 14, VOID);
        for (k, x) in [5isize, 13, 30, 38].into_iter().enumerate() {
            if k == 2 {
                c.rect(x, 27, 5, 3, STONE);
                c.hline(x, x + 4, 30, OUT);
                c.rect(x, 38, 5, 3, STONE);
                c.hline(x, x + 4, 37, OUT);
                continue;
            }
            c.vline(x, 27, 40, SIGN);
            c.rect(x + 1, 27, 3, 14, STONE);
            c.vline(x + 4, 27, 40, STONE_DK);
            c.vline(x + 5, 27, 40, OUT);
            c.hline(x - 1, x + 5, 27, SIGN);
        }
        eyes(&mut c, 21, 31, open);
        eyes(&mut c, 34, 34, open);
        c.rect(20, 36, 8, 5, DARK);
        c.rect(21, 37, 6, 4, VOID);
        // Steps.
        for (k, y) in [41isize, 42, 43, 44, 45].into_iter().enumerate() {
            let k = k as isize;
            c.hline(4 - k, 43 + k, y, if k % 2 == 0 { STONE } else { STONE_DK });
            c.set(3 - k, y, OUT);
            c.set(44 + k, y, OUT);
        }
        c.hline(0, 47, 46, OUT);
        // The fallen one, in drums.
        for (x, y) in [(27isize, 42isize), (32, 43), (37, 42)] {
            c.rect(x, y - 1, 5, 4, OUT);
            c.rect(x + 1, y, 3, 2, SIGN);
        }
        ivy(&mut c, 3, 14, 23, 16, 53);
        ivy(&mut c, 16, 18, 13, 9, 54);
        weeds(&mut c, 1, 46, 46, 55);
        c
    })
}

/// The Pine Rest (footprint 4): a row of numbered doors, all of them open.
pub(super) fn motel() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        boards(&mut c, 3, 21, 44, 43, TEAL, TEAL_DK, 61);
        // A long low roof, fallen in over the end room.
        for y in 13..21isize {
            let half = 20 + (y - 13) / 2;
            for x in 23 - half..=24 + half {
                let edge = y == 13 || y == 20 || x == 23 - half || x == 24 + half;
                let col = if edge { OUT } else if (y - 13) % 3 == 0 { DARK } else if chance(x / 3, y / 3, 62) < 22 { BRICK } else { BRICK_LT };
                c.set(x, y, col);
            }
        }
        hole(&mut c, 37, 17, 7, 4, true);
        // The sign on its pole: the arrow, MOTEL, and VACANCY for good.
        c.rect(6, 7, 2, 12, OUT);
        c.rect(1, 1, 26, 9, OUT);
        c.rect(2, 2, 24, 7, SIGN);
        lettering(&mut c, 4, 3, "MOTEL", 1, RED, CREAM, &[2]);
        c.rect(10, 10, 17, 3, OUT);
        c.hline(11, 25, 11, EYE);
        for x in [13isize, 16, 17, 21, 24] {
            c.set(x, 11, OUT);
        }
        for (k, (x, w)) in [(27isize, 5isize), (27, 8), (27, 5)].into_iter().enumerate() {
            c.hline(x, x + w - 2, 4 + k as isize, RED);
            c.set(x + w - 1, 4 + k as isize, OUT);
        }
        // Three doors and their windows.
        for (k, x) in [5isize, 18, 31].into_iter().enumerate() {
            window(&mut c, x, 26, 6, 7);
            c.vline(x + 2, 27, 31, CREAM_DK);
            doorway(&mut c, x + 6, 31, 7, 43, (k == 1).then_some(CREAM));
            c.rect(x + 8, 27, 3, 3, SIGN);
            c.set(x + 9, 28, OUT);
        }
        eyes(&mut c, 12, 34, open);
        eyes(&mut c, 38, 35, open);
        claws(&mut c, 17, 35, 7);
        // The ice machine, tipped over.
        c.rect(29, 37, 9, 7, OUT);
        c.rect(30, 38, 7, 5, STONE);
        c.hline(30, 36, 38, SIGN);
        c.set(32, 41, TEAL_DK);
        c.set(34, 41, TEAL_DK);
        ivy(&mut c, 40, 45, 20, 20, 63);
        pavement(&mut c, 1, 46);
        weeds(&mut c, 2, 45, 44, 64);
        c
    })
}

/// The Last Drop (footprint 4): a canopy on three good legs, and the office behind it.
pub(super) fn gas_station() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        boards(&mut c, 8, 20, 43, 41, SIGN, CREAM, 71);
        c.rect(7, 17, 38, 4, OUT);
        c.hline(8, 43, 18, RED);
        c.hline(8, 43, 19, BRICK);
        // The big sign on the roof.
        c.circle(35.0, 8.5, 8.6, 8.0, OUT);
        c.circle(35.0, 8.5, 7.6, 7.0, SIGN);
        c.rect(27, 5, 16, 7, RED);
        lettering(&mut c, 29, 6, "GAS", 1, SIGN, BRICK, &[]);
        c.line(38, 1, 36, 8, VOID);
        c.line(36, 8, 40, 16, VOID);
        // The garage bay, its door rolled half up and buckled.
        c.rect(24, 24, 18, 20, OUT);
        c.rect(25, 25, 16, 18, VOID);
        for y in 25..32isize {
            for x in 25..41isize {
                if y < 29 + (x - 25) / 4 {
                    c.set(x, y, if y % 2 == 0 { STONE } else { STONE_DK });
                }
            }
        }
        eyes(&mut c, 29, 36, open);
        c.rect(33, 39, 7, 4, BRICK);
        c.hline(33, 39, 39, BRICK_LT);
        c.set(34, 43, STONE);
        c.set(38, 43, STONE);
        // The office.
        window(&mut c, 9, 25, 7, 8);
        doorway(&mut c, 17, 31, 6, 43, None);
        // The canopy, down at the left on top of whatever was under it.
        for x in 0..24isize {
            let drop = (23 - x) / 2;
            for k in 0..4 {
                c.set(x, 20 + drop + k, [OUT, SIGN, RED, OUT][k as usize]);
            }
        }
        c.vline(22, 23, 43, OUT);
        c.vline(23, 23, 43, STONE);
        c.line(5, 35, 2, 44, STONE);
        c.line(6, 35, 3, 44, OUT);
        c.rect(8, 37, 6, 7, OUT);
        c.rect(9, 38, 4, 6, RED);
        c.rect(9, 39, 4, 2, SIGN);
        ivy(&mut c, 38, 44, 21, 14, 72);
        pavement(&mut c, 0, 47);
        weeds(&mut c, 1, 46, 44, 73);
        c
    })
}

// ---------------------------------------------------------------------------
// Quarry Street
// ---------------------------------------------------------------------------

/// Number 9 (footprint 4): a big porch house, something having come out through its front.
pub(super) fn number_nine() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        boards(&mut c, 6, 19, 41, 42, CREAM, CREAM_DK, 81);
        c.rect(36, 1, 5, 10, OUT);
        c.rect(37, 2, 3, 9, BRICK);
        c.set(38, 4, BRICK_LT);
        c.shingled_roof(23, 4, 19, 7, 22, OUT, DARK, TEAL_DK, TEAL, OUT);
        hole(&mut c, 32, 12, 6, 5, true);
        // The attic window, lit by nothing.
        c.rect(14, 9, 9, 9, OUT);
        c.rect(15, 10, 7, 7, CREAM);
        c.rect(16, 11, 5, 6, VOID);
        eyes(&mut c, 16, 13, open);
        // Porch roof, broken in the middle, and its posts.
        for x in 3..45isize {
            let sag = if (19..31).contains(&x) { 3 - (x - 25).abs() / 2 } else { 0 };
            c.vline(x, 24 + sag, 27 + sag, OUT);
            c.set(x, 25 + sag, TEAL);
            c.set(x, 26 + sag, TEAL_DK);
        }
        for x in [5isize, 14, 41] {
            c.vline(x, 28, 43, SIGN);
            c.vline(x + 1, 28, 43, OUT);
        }
        window(&mut c, 7, 30, 6, 8);
        c.vline(9, 31, 36, RED);
        boarded(&mut c, 34, 30, 7, 8);
        // Where the front door was, and a good deal of wall with it.
        hole(&mut c, 24, 37, 9, 9, false);
        c.rect(19, 38, 9, 6, VOID);
        eyes(&mut c, 21, 34, open);
        for (x0, y0, x1, y1) in [(14isize, 45isize, 21isize, 43isize), (26, 44, 34, 46), (18, 46, 27, 45)] {
            c.line(x0, y0, x1, y1, CREAM);
        }
        c.hline(4, 43, 43, OUT);
        for x in 5..43isize {
            if !(17..31).contains(&x) {
                c.set(x, 42, CREAM_DK);
            }
        }
        ivy(&mut c, 34, 42, 20, 20, 82);
        ivy(&mut c, 2, 9, 17, 13, 83);
        weeds(&mut c, 2, 45, 46, 84);
        c
    })
}

/// Number 12 (footprint 4): a neat little place, going under the ivy, its curtains still drawn.
pub(super) fn number_twelve() -> Blinking {
    let mut c = canvas();
    boards(&mut c, 7, 23, 40, 43, SIGN, CREAM, 91);
    c.rect(9, 3, 6, 10, OUT);
    c.rect(10, 4, 4, 9, BRICK_LT);
    c.shingled_roof(23, 7, 24, 9, 21, OUT, DARK, BRICK, BRICK_LT, OUT);
    hole(&mut c, 14, 18, 5, 4, true);
    for (x, w) in [(9isize, 9isize), (30, 9)] {
        c.rect(x - 1, 27, w + 2, 10, OUT);
        c.rect(x, 28, w, 8, CREAM_DK);
        c.vline(x + w / 2, 28, 35, VOID);
        c.vline(x + w / 2 + 1, 28, 35, VOID);
        c.hline(x, x + w - 1, 32, SIGN);
        for k in (x..x + w).step_by(3) {
            c.vline(k, 29, 34, RED);
        }
        // A window box run wild.
        c.rect(x - 1, 37, w + 2, 3, OUT);
        c.hline(x, x + w - 1, 38, BRICK);
        for k in x - 1..=x + w {
            c.vline(k, 37 - (chance(k, 1, 92) % 4) as isize, 37, IVY);
        }
        c.set(x + 2, 34, EYE);
        c.set(x + 6, 35, RED);
    }
    // The door ajar, a chain across the gap.
    c.rect(20, 28, 9, 16, OUT);
    c.rect(21, 29, 7, 15, TEAL);
    c.rect(25, 29, 3, 15, VOID);
    c.vline(24, 29, 43, OUT);
    // (With a light over it.)
    c.rect(21, 29, 7, 2, TEAL_DK);
    c.hline(20, 28, 31, OUT);
    c.set(23, 36, EYE);
    c.set(25, 34, STONE);
    c.set(26, 35, STONE);
    c.set(27, 34, STONE);
    c.rect(18, 26, 13, 3, OUT);
    c.hline(19, 29, 27, TEAL_DK);
    ivy(&mut c, 2, 45, 8, 13, 93);
    ivy(&mut c, 7, 19, 24, 14, 94);
    ivy(&mut c, 38, 41, 24, 22, 95);
    c.rect(19, 44, 11, 2, OUT);
    c.hline(20, 28, 44, STONE);
    weeds(&mut c, 5, 42, 45, 96);
    still(c)
}

/// The church (footprint 4): the steeple snapped off and stuck, point down, in the roof.
pub(super) fn church() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        boards(&mut c, 5, 24, 42, 43, SIGN, CREAM, 101);
        c.shingled_roof(23, 11, 25, 5, 22, OUT, DARK, STONE_DK, STONE, OUT);
        // The bell tower, broken off short, the bell showing.
        boards(&mut c, 17, 8, 30, 43, SIGN, CREAM, 102);
        for x in 16..32isize {
            let up = 3 + (chance(x, 1, 103) % 5) as isize;
            c.vline(x, up + 3, 8, if x == 16 || x == 31 { OUT } else { CREAM });
            c.set(x, up + 2, OUT);
        }
        c.rect(19, 10, 10, 10, OUT);
        c.rect(20, 11, 8, 8, VOID);
        c.circle(23.5, 14.5, 2.6, 2.6, EYE);
        c.rect(21, 15, 6, 2, EYE);
        c.set(23, 17, CREAM_DK);
        // The steeple itself, driven into the roof.
        for y in 0..18isize {
            let half = (17 - y) / 4;
            let mid = 37 + y / 9;
            c.hline(mid - half, mid + half, y + 2, TEAL_DK);
            c.set(mid - half, y + 2, TEAL);
            c.set(mid - half - 1, y + 2, OUT);
            c.set(mid + half + 1, y + 2, OUT);
        }
        c.hline(32, 42, 1, OUT);
        // The round window: half the colours are still in it.
        c.circle(23.5, 26.0, 4.8, 4.8, OUT);
        c.circle(23.5, 26.0, 3.8, 3.8, VOID);
        for (x, y, col) in [(21isize, 24isize, RED), (22, 23, RED), (21, 25, EYE), (22, 24, EYE), (20, 26, TEAL), (21, 27, TEAL), (22, 28, TEAL), (24, 29, RED), (25, 28, EYE)] {
            c.set(x, y, col);
        }
        // Doors burst outward.
        c.circle(23.5, 34.5, 5.6, 3.6, OUT);
        doorway(&mut c, 18, 34, 12, 43, None);
        c.circle(23.5, 35.0, 4.6, 2.8, VOID);
        c.rect(11, 38, 7, 7, OUT);
        c.rect(12, 39, 5, 5, BRICK);
        c.rect(31, 40, 8, 5, OUT);
        c.rect(32, 41, 6, 3, BRICK);
        eyes(&mut c, 21, 37, open);
        window(&mut c, 8, 28, 5, 9);
        c.set(10, 30, RED);
        c.set(10, 34, EYE);
        window(&mut c, 35, 28, 5, 9);
        c.set(37, 31, TEAL);
        ivy(&mut c, 16, 21, 9, 18, 104);
        ivy(&mut c, 38, 43, 25, 20, 105);
        c.rect(16, 44, 16, 2, OUT);
        c.hline(17, 30, 44, STONE);
        weeds(&mut c, 4, 43, 45, 106);
        c
    })
}

/// The schoolhouse (footprint 4): red brick, tall windows, one giant hand's width of wall missing.
pub(super) fn school() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        bricks(&mut c, 3, 18, 44, 43, BRICK_LT, BRICK, 111);
        c.shingled_roof(23, 8, 18, 17, 23, OUT, DARK, STONE_DK, STONE, OUT);
        // A little open belfry.
        c.rect(19, 1, 10, 9, OUT);
        c.rect(20, 4, 8, 5, VOID);
        c.hline(20, 27, 2, SIGN);
        c.hline(20, 27, 3, RED);
        c.vline(20, 4, 8, SIGN);
        c.vline(27, 4, 8, SIGN);
        c.line(23, 4, 25, 7, EYE);
        c.set(24, 7, EYE);
        c.set(26, 7, EYE);
        // SCHOOL, over the door.
        c.rect(9, 19, 30, 7, OUT);
        c.rect(10, 20, 28, 5, SIGN);
        lettering(&mut c, 12, 20, "SCHOOL", 1, TEAL_DK, CREAM, &[4]);
        for x in [5isize, 11] {
            window(&mut c, x, 28, 5, 11);
            c.hline(x, x + 4, 33, SIGN);
        }
        // Paper snowflakes, still stuck to the last of the glass.
        c.set(7, 30, SIGN);
        c.set(12, 31, SIGN);
        c.set(13, 36, SIGN);
        doorway(&mut c, 18, 31, 11, 43, Some(RED));
        // And the wall that went.
        hole(&mut c, 37, 34, 8, 9, false);
        c.rect(33, 36, 9, 8, VOID);
        eyes(&mut c, 35, 32, open);
        eyes(&mut c, 38, 38, open);
        for (x, y) in [(30isize, 44isize), (33, 45), (36, 44), (40, 45), (43, 44), (28, 45)] {
            c.rect(x, y, 3, 2, BRICK_LT);
            c.set(x + 2, y + 1, OUT);
        }
        hole(&mut c, 11, 13, 5, 3, true);
        ivy(&mut c, 2, 9, 18, 14, 112);
        c.rect(17, 44, 13, 2, OUT);
        c.hline(18, 28, 44, STONE);
        weeds(&mut c, 3, 44, 46, 113);
        c
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_front_is_good_pixel_art() {
        let all: [(&str, fn() -> Blinking); 11] = [
            ("sheriff", sheriff), ("mercantile", mercantile), ("cinema", cinema), ("diner", diner), ("courthouse", courthouse), ("motel", motel),
            ("gas", gas_station), ("nine", number_nine), ("twelve", number_twelve), ("church", church), ("school", school),
        ];
        for (name, draw) in all {
            let pic = draw();
            for (i, art) in [Some(pic.open), pic.shut].into_iter().flatten().enumerate() {
                let p = crate::parse_pixel_art(&art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{name} {i}: {e}"));
                assert_eq!((p.width, p.height), (48, 48), "{name}");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/ghost-{name}-{i}.txt"), &art).unwrap();
                }
            }
        }
    }
}
