//! The buildings of Cold Crown, the ski resort on the mountain (ski_resort.rs), drawn with the
//! same 48x48 `Canvas` as the town's shops: timber and stone under a winter's worth of snow, with
//! the doors in and something looking out.

use super::Canvas;

const PALETTE: [&str; 15] = [
    "#1a1c2a", "#4a3128", "#74492f", "#9a6a42", "#f6faff", "#c3d6ee", "#8ea8d0", "#7b8193", "#555a6e", "#0d0f18",
    "#ffcc40", "#b8343a", "#3d5a80", "#f1dfae", "#2f8f94",
];
const OUT: u8 = 1;
const WOOD_DK: u8 = 2;
const WOOD: u8 = 3;
const WOOD_LT: u8 = 4;
const SNOW: u8 = 5;
const SHADE: u8 = 6;
const BLUE: u8 = 7;
const STONE: u8 = 8;
const STONE_DK: u8 = 9;
const VOID: u8 = 10;
const EYE: u8 = 11;
const RED: u8 = 12;
const GLASS: u8 = 13;
const CREAM: u8 = 14;
const TEAL: u8 = 15;

/// A picture with something looking out of it, and the same with its eyes shut.
pub(super) struct Blinking {
    pub open: String,
    pub shut: String,
}

fn blinking(draw: impl Fn(&mut Canvas, bool)) -> Blinking {
    let one = |open| {
        let mut c = Canvas::new(48, 48, &PALETTE);
        draw(&mut c, open);
        c.encode()
    };
    Blinking { open: one(true), shut: one(false) }
}

/// A steady scatter: the same number (0 to 99) every time for the same spot.
fn chance(x: isize, y: isize, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85EB_CA6B);
    (h ^ (h >> 16)) % 100
}

/// Round logs laid one on another, the ends showing at the corners.
fn log_wall(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize) {
    c.rect(x0 - 1, y0, x1 - x0 + 3, y1 - y0 + 2, OUT);
    for y in y0..=y1 {
        let tone = [WOOD_LT, WOOD, WOOD_DK][((y - y0) % 3) as usize];
        c.hline(x0, x1, y, tone);
        for x in x0..=x1 {
            if chance(x / 3, y, 3) < 12 {
                c.set(x, y, WOOD_DK);
            }
        }
        if (y - y0) % 3 < 2 {
            c.set(x0, y, CREAM);
            c.set(x1, y, WOOD_LT);
        }
    }
}

fn stone_wall(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let row = (y - y0) / 3;
            let joint = (y - y0) % 3 == 2 || (x + row * 3) % 6 == 0;
            let pale = chance((x + row * 3) / 6, row, 5) < 35;
            c.set(x, y, if joint { STONE_DK } else if pale { SHADE } else { STONE });
        }
    }
}

/// Snow lying along the top of something: a ragged white cap with blue under it.
fn cap(c: &mut Canvas, x0: isize, x1: isize, y: isize, deep: isize) {
    for x in x0..=x1 {
        let end = if x - x0 < 2 { 2 - (x - x0) } else if x1 - x < 2 { 2 - (x1 - x) } else { 0 };
        let top = y - deep + end + (chance(x / 3, y, 7) % 2) as isize;
        c.set(x, top - 1, OUT);
        c.vline(x, top, y, SNOW);
        c.set(x, y, if chance(x / 2, 1, 8) < 60 { SHADE } else { SNOW });
        c.set(x, y + 1, if chance(x / 2, 2, 8) < 45 { SHADE } else { BLUE });
    }
}

/// Icicles off an eave.
fn icicles(c: &mut Canvas, x0: isize, x1: isize, y: isize) {
    for x in x0..=x1 {
        let long = [0, 3, 1, 0, 4, 2, 0, 1, 5, 2][(chance(x, y, 11) % 10) as usize];
        for k in 0..long {
            c.set(x, y + k, if k + 1 == long { BLUE } else { SHADE });
        }
    }
}

/// A steep gable, seen square on: timbers under snow from the ridge at (cx, top) down to eaves
/// `half` either side at `eave`.
fn gable(c: &mut Canvas, cx: isize, top: isize, eave: isize, half: isize) {
    let rows = (eave - top).max(1);
    for y in top..=eave {
        let w = (y - top) * half / rows;
        for x in cx - w..=cx + w {
            c.set(x, y, [WOOD_LT, WOOD, WOOD_DK][((y - top) % 3) as usize]);
        }
    }
    for y in (top - 4)..=eave + 1 {
        let w = (y - top) * half / rows;
        for side in [-1isize, 1] {
            // Outline, snow three deep, then its shadow on the boards.
            for (k, col) in [OUT, SNOW, SNOW, if side < 0 { SNOW } else { SHADE }, if side < 0 { SHADE } else { BLUE }, OUT].into_iter().enumerate() {
                let x = cx + side * (w + 4 - k as isize);
                if (x - cx) * side >= 0 {
                    c.set(x, y, col);
                }
            }
        }
    }
    c.hline(cx - 1, cx + 1, top - 5, OUT);
}

/// A broad roof sloping toward you, under snow with patches slid off.
#[allow(clippy::too_many_arguments)]
fn snow_roof(c: &mut Canvas, cx: isize, top: isize, bot: isize, half_top: isize, half_bot: isize, bare: u32, salt: u32) {
    c.shingled_roof(cx, top, bot, half_top, half_bot, OUT, WOOD_DK, WOOD, WOOD_LT, WOOD_DK);
    let rows = (bot - top).max(1);
    for y in top + 1..bot {
        let half = half_top + (half_bot - half_top) * (y - top) / rows;
        for x in (cx - half + 1).max(1)..(cx + half).min(47) {
            let slid = chance(x / 5, (y + x / 7) / 4, salt) < bare && y > top + 2;
            if slid {
                continue;
            }
            let under = chance((x - 1) / 5, (y - 1 + (x - 1) / 7) / 4, salt) < bare && y > top + 3;
            let ripple = chance(x / 4, y / 2, salt + 1) < 26;
            c.set(x, y, if under || x > cx + half - 5 { SHADE } else if ripple { SHADE } else { SNOW });
        }
    }
    cap(c, (cx - half_bot).max(1), (cx + half_bot).min(46), bot, 2);
    icicles(c, (cx - half_bot + 1).max(2), (cx + half_bot - 1).min(45), bot + 2);
}

/// Something looking out of the dark.
fn eyes(c: &mut Canvas, x: isize, y: isize, open: bool) {
    let (a, b) = if open { (EYE, RED) } else { (VOID, VOID) };
    for k in [0isize, 4] {
        c.set(x + k, y, a);
        c.set(x + k + 1, y, b);
    }
}

fn window(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, broken: bool) {
    c.rect(x, y, w, h, OUT);
    c.rect(x + 1, y + 1, w - 2, h - 2, if broken { VOID } else { GLASS });
    if broken {
        c.line(x + 1, y + 1, x + 2, y + 2, SHADE);
        c.set(x + w - 2, y + h - 2, SHADE);
        c.set(x + w - 2, y + 1, SHADE);
    } else {
        c.line(x + 1, y + h - 3, x + 3, y + 1, SHADE);
        c.vline(x + w / 2, y + 1, y + h - 2, WOOD_DK);
    }
    // Snow on the sill.
    c.hline(x - 1, x + w, y + h, SNOW);
    c.hline(x, x + w - 1, y + h + 1, BLUE);
}

/// A doorway with the door gone.
fn doorway(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize) {
    c.rect(x - 1, y - 1, w + 2, h + 1, OUT);
    c.rect(x, y, w, h, VOID);
    c.hline(x - 1, x + w, y - 2, WOOD_LT);
}

fn claws(c: &mut Canvas, x: isize, y: isize, len: isize) {
    for k in 0..4isize {
        c.line(x + k * 2 + 2, y + k % 2, x + k * 2, y + len - (k + 1) % 2, VOID);
    }
}

/// The company's boards: cream letters on a painted ground, snow along the top.
fn board(c: &mut Canvas, cx: isize, y: isize, s: &str, ground: u8) {
    let w = Canvas::text_width(s);
    let x = cx - w / 2;
    c.rect(x - 3, y - 2, w + 6, 10, OUT);
    c.rect(x - 2, y - 1, w + 4, 8, ground);
    c.text(x, y, s, CREAM);
    c.hline(x - 2, x + w + 1, y - 2, SNOW);
    c.hline(x, x + w / 2, y - 3, SNOW);
}

/// Snow blown up against the foot of a wall.
fn drift(c: &mut Canvas, x0: isize, x1: isize, y: isize, high: isize, salt: u32) {
    for x in x0..=x1 {
        let t = (x - x0) as f32 / (x1 - x0).max(1) as f32;
        let swell = ((t * 9.0 + salt as f32).sin() * 0.5 + 0.5) * high as f32;
        let up = 1 + swell as isize;
        for k in 0..=up {
            c.set(x, y - k, if k == up { SNOW } else if k == 0 { BLUE } else if chance(x / 2, k, salt) < 30 { SHADE } else { SNOW });
        }
    }
}

fn skis(c: &mut Canvas, x: isize, y: isize, len: isize, col: u8) {
    for k in [0isize, 3] {
        c.vline(x + k, y, y + len, OUT);
        c.vline(x + k + 1, y - 1, y + len, col);
        c.set(x + k + 1, y + len / 2, CREAM);
    }
}

// ---------------------------------------------------------------------------
// The ten
// ---------------------------------------------------------------------------

/// The big one: a great glass-fronted gable between two wings, a fire once in every room.
pub(super) fn lodge() -> Blinking {
    blinking(|c, open| {
        // Wings and their roofs.
        log_wall(c, 2, 24, 45, 43);
        snow_roof(c, 24, 13, 24, 20, 23, 16, 21);
        c.rect(38, 4, 6, 11, OUT);
        c.rect(39, 5, 4, 10, STONE);
        c.vline(42, 5, 14, STONE_DK);
        c.rect(37, 2, 8, 3, OUT);
        c.hline(38, 43, 3, SNOW);
        for (x, broken) in [(3isize, false), (39, true)] {
            window(c, x, 28, 6, 6, broken);
        }
        window(c, 3, 36, 6, 5, true);
        window(c, 39, 36, 6, 5, false);
        // The gable, all glass once.
        gable(c, 24, 6, 30, 13);
        c.rect(12, 30, 25, 14, OUT);
        c.rect(13, 30, 23, 14, WOOD);
        for y in 13..29isize {
            let w = (y - 6) * 13 / 24 - 2;
            for x in 24 - w..=24 + w {
                let bar = (x - 24) % 5 == 0 || y == 20;
                let gone = x > 24 && y > 14 && chance(x / 2, y / 3, 23) < 48;
                c.set(x, y, if bar { WOOD_DK } else if gone { VOID } else if (x + y) % 9 < 2 { SHADE } else { GLASS });
            }
        }
        eyes(c, 26, 25, open);
        board(c, 24, 32, "LODGE", RED);
        doorway(c, 20, 40, 9, 6);
        for y in 41..45isize {
            c.set(20, y, WOOD_LT);
            c.set(21, y, WOOD);
        }
        claws(c, 30, 40, 5);
        drift(c, 1, 17, 46, 3, 2);
        drift(c, 31, 46, 46, 4, 5);
        c.hline(18, 30, 46, SHADE);
    })
}

/// The bar, with a mug over the door as big as the door.
pub(super) fn mug() -> Blinking {
    blinking(|c, open| {
        log_wall(c, 4, 25, 43, 43);
        snow_roof(c, 24, 8, 25, 14, 23, 14, 31);
        c.rect(6, 4, 6, 10, OUT);
        c.rect(7, 5, 4, 9, STONE);
        c.hline(6, 11, 3, SNOW);
        c.hline(7, 10, 2, SNOW);
        // The mug, foam frozen over its side.
        c.rect(17, 10, 14, 16, OUT);
        c.rect(18, 13, 12, 12, EYE);
        for x in [20isize, 24, 28] {
            c.vline(x, 14, 23, WOOD_LT);
        }
        c.rect(31, 14, 5, 8, OUT);
        c.rect(31, 16, 3, 4, SNOW);
        c.vline(34, 15, 20, CREAM);
        for (x, y, w) in [(16isize, 9isize, 16isize), (15, 11, 18), (17, 13, 5), (26, 13, 5)] {
            c.rect(x, y, w, 2, SNOW);
        }
        c.hline(16, 31, 8, OUT);
        c.vline(18, 14, 18, SHADE);
        c.vline(28, 15, 20, SHADE);
        window(c, 6, 30, 9, 8, true);
        eyes(c, 8, 33, open);
        window(c, 34, 30, 8, 8, false);
        doorway(c, 19, 32, 10, 12);
        c.line(20, 43, 25, 31, WOOD_LT);
        c.line(21, 43, 26, 32, WOOD);
        c.line(22, 43, 27, 33, WOOD_DK);
        claws(c, 30, 32, 8);
        c.rect(35, 40, 7, 5, OUT);
        c.rect(36, 40, 5, 4, WOOD);
        c.hline(36, 40, 41, STONE);
        c.hline(36, 40, 39, SNOW);
        drift(c, 2, 17, 46, 3, 3);
        drift(c, 30, 46, 46, 2, 9);
        c.hline(17, 30, 46, SHADE);
    })
}

/// The rental shop: a false front, boards and skis leaning all along it.
pub(super) fn rental() -> Blinking {
    blinking(|c, open| {
        c.rect(3, 9, 42, 36, OUT);
        for x in 4..44isize {
            c.vline(x, 10, 43, if x % 4 == 0 { OUT } else if x % 4 == 1 { TEAL } else { GLASS });
        }
        cap(c, 2, 45, 9, 4);
        icicles(c, 4, 43, 11);
        c.rect(6, 13, 36, 15, OUT);
        c.rect(7, 14, 34, 13, CREAM);
        c.text_scaled(10, 15, "SKIS", RED, 2);
        // Something took a bite out of the board.
        for (y, x0) in [(21isize, 36isize), (22, 34), (23, 33), (24, 33), (25, 32), (26, 31), (27, 31)] {
            c.hline(x0, 42, y, GLASS);
            c.set(x0 - 1, y, OUT);
        }
        c.rect(6, 29, 13, 11, OUT);
        c.rect(7, 30, 11, 9, VOID);
        c.line(7, 38, 11, 30, SHADE);
        c.set(16, 31, SHADE);
        c.set(17, 37, SHADE);
        eyes(c, 10, 34, open);
        c.hline(5, 19, 40, SNOW);
        doorway(c, 22, 32, 9, 12);
        c.vline(22, 31, 43, TEAL);
        c.vline(23, 33, 43, GLASS);
        skis(c, 33, 27, 16, RED);
        skis(c, 38, 25, 18, EYE);
        c.line(43, 44, 38, 30, OUT);
        c.rect(4, 40, 3, 5, OUT);
        c.rect(4, 41, 2, 3, RED);
        drift(c, 1, 20, 46, 2, 4);
        drift(c, 31, 47, 46, 3, 8);
        c.hline(20, 31, 46, SHADE);
    })
}

/// The foot of the gondola: concrete, a great open mouth, the wheel still turning.
pub(super) fn gondola() -> Blinking {
    blinking(|c, open| {
        stone_wall(c, 3, 18, 44, 43);
        c.rect(1, 10, 46, 9, OUT);
        c.rect(2, 11, 44, 7, STONE_DK);
        c.hline(2, 45, 11, STONE);
        cap(c, 1, 46, 11, 5);
        c.rect(5, 13, 38, 8, OUT);
        c.rect(6, 14, 36, 6, RED);
        c.text(24 - Canvas::text_width("GONDOLA") / 2, 14, "GONDOLA", CREAM);
        // The mouth, and the bullwheel hung in the roof of it.
        c.rect(6, 22, 30, 22, OUT);
        c.rect(7, 23, 28, 21, VOID);
        c.circle(21.0, 26.0, 11.0, 3.4, OUT);
        c.circle(21.0, 25.6, 10.0, 2.6, EYE);
        c.circle(21.0, 25.6, 7.5, 1.6, VOID);
        c.hline(12, 30, 26, STONE);
        c.vline(21, 23, 27, STONE);
        // A cabin on its hanger, door open.
        c.vline(15, 27, 31, STONE);
        c.rect(9, 31, 13, 12, OUT);
        c.rect(10, 32, 11, 10, RED);
        c.rect(11, 33, 9, 4, SHADE);
        c.vline(15, 32, 41, OUT);
        c.rect(16, 33, 4, 9, VOID);
        c.hline(10, 20, 31, SNOW);
        eyes(c, 26, 35, open);
        c.hline(7, 34, 43, EYE);
        for x in (8..34isize).step_by(4) {
            c.set(x, 43, OUT);
            c.set(x + 1, 43, OUT);
        }
        window(c, 38, 24, 6, 6, true);
        c.rect(38, 33, 6, 11, OUT);
        c.rect(39, 34, 4, 10, TEAL);
        c.set(42, 39, CREAM);
        claws(c, 37, 34, 6);
        drift(c, 1, 8, 46, 4, 2);
        drift(c, 34, 47, 46, 3, 7);
        c.hline(8, 34, 45, SHADE);
        c.hline(8, 34, 46, BLUE);
    })
}

/// The ski patrol: a red hut, a white cross, a stretcher nobody came back for.
pub(super) fn patrol() -> Blinking {
    blinking(|c, open| {
        c.rect(6, 24, 36, 21, OUT);
        for x in 7..41isize {
            c.vline(x, 24, 43, if x % 4 == 0 { VOID } else { RED });
        }
        snow_roof(c, 24, 7, 24, 11, 22, 10, 41);
        // The cross.
        c.rect(16, 11, 15, 13, OUT);
        c.rect(17, 12, 13, 11, RED);
        c.rect(22, 13, 3, 9, SNOW);
        c.rect(19, 16, 9, 3, SNOW);
        window(c, 9, 29, 9, 8, true);
        eyes(c, 11, 32, open);
        doorway(c, 21, 29, 9, 15);
        c.vline(29, 29, 43, WOOD_LT);
        c.vline(28, 31, 43, WOOD);
        c.text(33, 27, "2", CREAM);
        // The toboggan on end against the wall.
        c.rect(33, 32, 7, 13, OUT);
        c.rect(34, 32, 5, 12, WOOD_LT);
        for y in [34isize, 37, 40] {
            c.hline(34, 38, y, WOOD_DK);
        }
        c.hline(34, 38, 31, SNOW);
        claws(c, 8, 39, 5);
        // The radio mast, bent over.
        c.vline(40, 2, 9, OUT);
        c.line(40, 2, 45, 6, OUT);
        c.set(45, 7, RED);
        drift(c, 3, 19, 46, 3, 6);
        drift(c, 31, 45, 46, 2, 2);
        c.hline(19, 31, 46, SHADE);
    })
}

/// The snowcat garage: a tin half-barrel, its door peeled up from below.
pub(super) fn garage() -> Blinking {
    blinking(|c, open| {
        for y in 8..45isize {
            let t = ((44 - y) as f32 / 36.0).min(1.0);
            let half = (22.5 * (1.0 - t * t).sqrt()) as isize;
            c.set(24 - half - 1, y, OUT);
            c.set(23 + half + 1, y, OUT);
            for x in 24 - half..=23 + half {
                let k = (x - 24 + half) * 5 / (half * 2).max(1);
                let rib = (x + 2) % 5 == 0;
                c.set(x, y, if rib { OUT } else { [SHADE, STONE, STONE, STONE_DK, STONE_DK][k.clamp(0, 4) as usize] });
            }
        }
        // Snow over the top of the curve.
        for y in 5..24isize {
            let t = ((44 - y) as f32 / 39.0).min(1.0);
            let half = (23.5 * (1.0 - t * t).max(0.0).sqrt()) as isize;
            for x in 24 - half..=23 + half {
                let edge = 13 + ((x - 24).abs() * (x - 24).abs()) / 46 + (chance(x / 3, 1, 9) % 3) as isize;
                if y < edge {
                    c.set(x, y, if y + 2 > edge { SHADE } else { SNOW });
                } else if y == edge {
                    c.set(x, y, BLUE);
                }
            }
            c.set(24 - half - 1, y, OUT);
            c.set(23 + half + 1, y, OUT);
        }
        c.hline(18, 29, 5, OUT);
        board(c, 24, 18, "SNOWCATS", GLASS);
        // The door.
        c.rect(8, 27, 32, 18, OUT);
        c.rect(9, 28, 30, 17, VOID);
        for y in 28..36isize {
            for x in 9..39isize {
                let torn = 36 - (chance(x / 3, 2, 13) % 6) as isize - (x - 9) / 6;
                if y < torn {
                    c.set(x, y, if y % 3 == 0 { STONE_DK } else { STONE });
                } else if y == torn {
                    c.set(x, y, SHADE);
                }
            }
        }
        // The nose of one of the cats, lamps dead.
        c.rect(11, 36, 12, 8, OUT);
        c.rect(12, 37, 10, 4, RED);
        c.rect(13, 37, 8, 2, GLASS);
        c.set(12, 40, CREAM);
        c.set(21, 40, CREAM);
        c.rect(9, 41, 16, 3, OUT);
        c.hline(10, 23, 42, EYE);
        eyes(c, 29, 39, open);
        drift(c, 0, 10, 46, 4, 5);
        drift(c, 36, 47, 46, 4, 1);
        c.hline(10, 36, 45, SHADE);
        c.hline(10, 36, 46, BLUE);
    })
}

/// The way into the mine: a timber portal under a brow of rock, prised wide.
pub(super) fn mine() -> Blinking {
    blinking(|c, open| {
        // The rock.
        for y in 3..46isize {
            for x in 1..47isize {
                let top = 5 + ((x - 22) * (x - 22)) / 28 + (chance(x / 4, 3, 51) % 5) as isize;
                if y < top {
                    continue;
                }
                let k = chance((x + y / 3) / 4, y / 5, 52);
                let col = if y == top {
                    OUT
                } else if y < top + 4 + (chance(x / 3, 5, 53) % 3) as isize {
                    if chance(x, y, 54) < 18 { SHADE } else { SNOW }
                } else if chance((x + y / 3) / 4, y / 5, 55) % 7 == 0 && (x + y / 3) % 4 == 0 {
                    OUT
                } else if k < 38 {
                    STONE_DK
                } else if k < 80 {
                    STONE
                } else {
                    BLUE
                };
                c.set(x, y, col);
            }
        }
        // The hole.
        c.circle(24.0, 32.0, 14.0, 13.0, OUT);
        c.rect(10, 32, 28, 14, OUT);
        c.circle(24.0, 32.0, 13.0, 12.0, VOID);
        c.rect(11, 32, 26, 14, VOID);
        // Timbers: one post standing, one snapped, the lintel hanging.
        c.rect(9, 22, 5, 24, OUT);
        c.rect(10, 22, 3, 23, WOOD);
        c.vline(10, 22, 44, WOOD_LT);
        c.rect(34, 33, 5, 13, OUT);
        c.rect(35, 34, 3, 11, WOOD);
        c.line(34, 33, 36, 30, WOOD_LT);
        for k in 0..32isize {
            let y = 18 + k / 7;
            c.vline(8 + k, y, y + 4, OUT);
            c.vline(8 + k, y + 1, y + 3, if k % 9 == 0 { WOOD_DK } else { WOOD_LT });
        }
        cap(c, 9, 24, 18, 2);
        c.rect(14, 12, 20, 9, OUT);
        c.rect(15, 13, 18, 7, CREAM);
        c.text(24 - Canvas::text_width("MINE") / 2, 14, "MINE", OUT);
        icicles(c, 14, 33, 24);
        // Rails out of the dark, a cart just inside.
        for y in 36..46isize {
            let w = 3 + (y - 36) / 2;
            c.set(24 - w, y, STONE);
            c.set(24 + w, y, STONE);
            if y % 3 == 0 {
                c.hline(24 - w - 1, 24 + w + 1, y, WOOD_DK);
            }
        }
        eyes(c, 17, 30, open);
        eyes(c, 27, 34, open);
        eyes(c, 22, 27, !open);
        claws(c, 40, 30, 9);
        drift(c, 0, 12, 46, 4, 3);
        drift(c, 36, 47, 46, 5, 6);
    })
}

/// Halfway up: a long low cafeteria with a sun deck, its umbrellas blown inside out.
pub(super) fn grill() -> Blinking {
    blinking(|c, open| {
        log_wall(c, 2, 22, 45, 40);
        snow_roof(c, 24, 7, 22, 18, 23, 20, 61);
        c.rect(33, 2, 5, 9, OUT);
        c.rect(34, 3, 3, 8, STONE);
        c.hline(33, 37, 2, SNOW);
        c.rect(8, 11, 23, 9, OUT);
        c.rect(9, 12, 21, 7, RED);
        c.text(20 - Canvas::text_width("GRILL") / 2, 13, "GRILL", CREAM);
        c.hline(9, 27, 11, SNOW);
        // The long window, stove in along most of it.
        c.rect(4, 26, 25, 9, OUT);
        for x in 5..28isize {
            for y in 27..34isize {
                let jag = 27 + (chance(x / 2, 1, 63) % 5) as isize;
                c.set(x, y, if x % 8 == 4 { WOOD_DK } else if x < 11 || y < jag { GLASS } else { VOID });
            }
        }
        eyes(c, 15, 31, open);
        c.hline(3, 29, 35, SNOW);
        doorway(c, 33, 29, 9, 12);
        c.vline(41, 28, 40, WOOD_LT);
        // The deck.
        c.rect(0, 40, 48, 6, OUT);
        for x in 1..47isize {
            c.vline(x, 41, 44, if x % 4 == 0 { WOOD_DK } else { WOOD });
            if chance(x / 3, 4, 64) < 62 {
                c.set(x, 41, SNOW);
                c.set(x, 42, SHADE);
            }
        }
        for (x, lean) in [(7isize, 0isize), (21, 3)] {
            c.line(x, 43, x + lean, 33, CREAM);
            for k in -5..=5isize {
                let y = 33 - (5 - k.abs()) / 2 + if lean != 0 { k / 2 } else { 0 };
                c.vline(x + lean + k, y, y + 1, if (k + 5) / 2 % 2 == 0 { TEAL } else { CREAM });
                c.set(x + lean + k, y - 1, OUT);
            }
        }
        claws(c, 29, 27, 7);
        c.hline(33, 42, 45, SHADE);
    })
}

/// A chalet under the snow to its upstairs window. Somebody has dug down to the door.
pub(super) fn chalet() -> Blinking {
    blinking(|c, open| {
        gable(c, 24, 9, 38, 19);
        c.rect(33, 6, 5, 12, OUT);
        c.rect(34, 7, 3, 11, STONE);
        c.hline(33, 37, 6, SNOW);
        c.hline(34, 36, 5, SNOW);
        // Carved boards under the gable, and the balcony.
        for k in 0..7isize {
            c.set(18 + k * 2, 21 - (k - 3).abs(), CREAM);
        }
        window(c, 18, 23, 13, 9, true);
        eyes(c, 21, 27, open);
        c.vline(24, 24, 25, WOOD_LT);
        c.rect(11, 33, 26, 5, OUT);
        for x in 12..36isize {
            c.vline(x, 34, 36, if x % 3 == 0 { WOOD_LT } else { WOOD_DK });
        }
        c.hline(11, 36, 33, SNOW);
        // Snow to the balcony, with a trench clawed down to the door.
        for x in 0..48isize {
            let top = 35 + ((x as f32 * 0.24).sin() * 2.0) as isize - (x - 24).abs() / 9 + if (18..31).contains(&x) { 5 } else { 0 };
            for y in top..46 {
                let col = if y == top { SNOW } else if y > 43 { BLUE } else if chance(x / 3, y / 2, 71) < 26 { SHADE } else { SNOW };
                c.set(x, y, col);
            }
            c.set(x, top - 1, OUT);
            c.set(x, 46, BLUE);
        }
        c.rect(19, 39, 11, 7, OUT);
        c.rect(20, 40, 9, 6, VOID);
        c.hline(20, 28, 39, WOOD_LT);
        eyes(c, 22, 43, !open);
        for k in 0..4isize {
            c.line(14 + k * 2, 39 + k % 2, 12 + k * 2, 44, BLUE);
        }
    })
}

/// The hut on the summit: thick stone, shutters, a mast bearded with ice.
pub(super) fn summit() -> Blinking {
    blinking(|c, open| {
        stone_wall(c, 6, 24, 41, 43);
        snow_roof(c, 24, 11, 24, 14, 21, 6, 81);
        // The mast, its instruments iced to one side by the wind.
        c.vline(10, 1, 14, OUT);
        c.vline(11, 1, 14, STONE);
        for (y, w) in [(2isize, 5isize), (5, 4), (8, 6), (11, 4)] {
            c.hline(12, 12 + w, y, SNOW);
            c.hline(12, 11 + w, y + 1, SHADE);
        }
        c.rect(8, 0, 5, 2, OUT);
        // Rime off the roof, all blown one way.
        for (x, y, w) in [(42isize, 14isize, 4isize), (44, 18, 3), (45, 21, 2)] {
            c.hline(x, x + w, y, SNOW);
            c.hline(x, x + w - 1, y + 1, BLUE);
        }
        board(c, 25, 16, "SUMMIT", TEAL);
        for (x, broken) in [(9isize, true), (31, false)] {
            window(c, x, 29, 7, 7, broken);
            c.rect(x - 2, 29, 2, 7, RED);
            c.rect(x + 7, 29, 2, 7, RED);
        }
        eyes(c, 10, 32, open);
        doorway(c, 20, 32, 9, 12);
        c.rect(20, 30, 4, 14, RED);
        c.vline(22, 30, 43, WOOD_DK);
        c.set(23, 37, EYE);
        claws(c, 24, 26, 4);
        drift(c, 2, 19, 46, 5, 4);
        drift(c, 30, 46, 46, 6, 9);
        c.hline(19, 30, 46, SHADE);
    })
}

/// A small plan of a wrecked, snowed-in room, no two alike (the game shows the big rooms in
/// village_interiors/rooms_resort.rs; this is what goes with the building's picture).
pub(super) fn wrecked_room(salt: u32) -> String {
    let mut c = super::make_interior_shell_48(&PALETTE, OUT, WOOD_DK, WOOD, WOOD_LT, WOOD, RED);
    for y in 9..42isize {
        for x in 2..46isize {
            let edge = (x - 2).min(45 - x).min(y - 9) as u32;
            if chance(x / 3, y / 3, salt) + edge * 9 < 58 {
                c.set(x, y, if chance(x, y, salt + 1) < 30 { SHADE } else { SNOW });
            }
        }
    }
    for k in 0..5u32 {
        let (x, y) = (5 + (chance(k as isize, 1, salt) % 30) as isize, 12 + (chance(k as isize, 2, salt) % 24) as isize);
        c.rect(x, y, 8, 5, OUT);
        c.rect(x + 1, y + 1, 6, 3, [WOOD, STONE, RED, TEAL, CREAM][k as usize]);
        c.hline(x + 1, x + 5, y, SNOW);
    }
    eyes(&mut c, 21, 11 + (chance(3, 3, salt) % 6) as isize, true);
    c.encode()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_building_is_good_pixel_art() {
        let all: [(&str, fn() -> Blinking); 10] = [
            ("lodge", lodge), ("mug", mug), ("rental", rental), ("gondola", gondola), ("patrol", patrol),
            ("garage", garage), ("mine", mine), ("grill", grill), ("chalet", chalet), ("summit", summit),
        ];
        for (i, (name, draw)) in all.iter().enumerate() {
            let pic = draw();
            assert_ne!(pic.open, pic.shut, "{name}: nothing looks out");
            for (k, art) in [pic.open, pic.shut, wrecked_room(i as u32 + 1)].iter().enumerate() {
                let p = crate::parse_pixel_art(art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{name} {k}: {e}"));
                assert_eq!((p.width, p.height), (48, 48), "{name}");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/ski-{i}-{name}-{k}.rgba"), p.pixels.concat()).unwrap();
                }
            }
        }
    }
}
