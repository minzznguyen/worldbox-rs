//! The buildings of Camp Frost Hollow, the abandoned summer camp (summer_camp.rs), drawn with the
//! same 48x48 `Canvas` as the town's shops: brown logs and green trim, thirty summers unpainted, with
//! moss on the roofs and the forest leaning in. The four cabins each have a look of the animal they
//! are named after, who has since moved in.

use super::Canvas;

const OUT: u8 = 1;
const LOG_DK: u8 = 2;
const LOG: u8 = 3;
const LOG_LT: u8 = 4;
const GREEN_DK: u8 = 5;
const GREEN: u8 = 6;
const GREEN_LT: u8 = 7;
const MOSS: u8 = 8;
const GREY: u8 = 9;
const CREAM: u8 = 10;
const RED: u8 = 11;
const MUSTARD: u8 = 12;
const VOID: u8 = 13;
const GLASS: u8 = 14;
/// Each building's own colour.
const OWN: u8 = 15;

/// A picture, and the same with its lamp out or its eyes shut.
pub(super) struct Blinking {
    pub open: String,
    pub shut: String,
}

fn blinking(own: &'static str, draw: impl Fn(&mut Canvas, bool)) -> Blinking {
    let one = |open| {
        let mut c = Canvas::new(
            48,
            48,
            &[
                "#221c1e", "#4e3527", "#7a5438", "#a67a4f", "#2b4637", "#456a4d", "#6e9167", "#84a048", "#8d8b82", "#eee0b8",
                "#b3473b", "#e6ab45", "#131014", "#93b8b0", own,
            ],
        );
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

/// Round logs laid one on another, the cut ends showing at the corners, green along the foot.
fn log_wall(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, salt: u32) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        let tone = [LOG_LT, LOG, LOG_DK][((y - y0) % 3) as usize];
        c.hline(x0, x1, y, tone);
        for x in x0..=x1 {
            if chance(x / 3, y, salt) < 13 {
                c.set(x, y, LOG_DK);
            }
        }
        if (y - y0) % 3 < 2 {
            c.set(x0, y, CREAM);
            c.set(x1, y, LOG_LT);
        }
    }
    for x in x0..=x1 {
        let up = (chance(x / 2, 4, salt) % 4) as isize;
        for y in (y1 - up + 1)..=y1 {
            c.set(x, y, if chance(x, y, salt) < 30 { GREEN } else { MOSS });
        }
    }
}

/// Painted boards, the paint in the building's own colour and coming off.
fn painted_wall(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, col: u8, worn: u32, salt: u32) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for x in x0..=x1 {
        for y in y0..=y1 {
            let bare = chance(x / 2, y / 4, salt) < worn;
            let seam = (x - x0) % 4 == 3;
            c.set(x, y, if seam { LOG_DK } else if bare { if chance(x, y, salt) < 50 { LOG } else { LOG_LT } } else { col });
        }
        let up = (chance(x / 2, 4, salt) % 4) as isize;
        for y in (y1 - up + 1)..=y1 {
            c.set(x, y, MOSS);
        }
    }
}

/// A broad shingled roof in camp green, mossed over, with things growing out of it.
#[allow(clippy::too_many_arguments)]
fn mossy_roof(c: &mut Canvas, cx: isize, top: isize, bot: isize, half_top: isize, half_bot: isize, moss: u32, salt: u32) {
    c.shingled_roof(cx, top, bot, half_top, half_bot, OUT, GREEN_DK, GREEN, GREEN_LT, LOG_DK);
    let rows = (bot - top).max(1);
    for y in top + 1..bot {
        let half = half_top + (half_bot - half_top) * (y - top) / rows;
        for x in (cx - half + 1).max(1)..(cx + half).min(47) {
            let patch = chance(x / 4, y / 3, salt) + chance(x / 9, y / 6, salt + 1) / 2;
            if patch < moss && chance(x, y, salt + 2) < 78 {
                c.set(x, y, if chance(x, y, salt + 3) < 22 { GREEN_LT } else { MOSS });
            } else if chance(x / 3, y / 2, salt + 4) < 7 {
                // Shingles gone.
                c.set(x, y, LOG_DK);
            }
        }
    }
    // Seedlings along the ridge and in the gutter.
    for (y, a, b) in [(top, cx - half_top + 2, cx + half_top - 2), (bot, cx - half_bot + 2, cx + half_bot - 2)] {
        for x in a.max(1)..=b.min(46) {
            if chance(x, y, salt + 5) < 24 {
                c.set(x, y - 1, MOSS);
                if chance(x, y, salt + 6) < 45 {
                    c.set(x, y - 2, GREEN_LT);
                }
            }
        }
    }
}

/// A steep gable, seen square on: boards from the ridge at (cx, top) down to eaves `half` either
/// side at `eave`, with a painted edge.
fn gable(c: &mut Canvas, cx: isize, top: isize, eave: isize, half: isize, col: u8, salt: u32) {
    let rows = (eave - top).max(1);
    for y in top..=eave {
        let w = (y - top) * half / rows;
        for x in cx - w..=cx + w {
            let worn = chance(x / 2, y / 3, salt) < 24;
            c.set(x, y, if (y - top) % 4 == 3 { LOG_DK } else if worn { LOG } else { col });
        }
    }
    for y in top - 3..=eave + 1 {
        let w = (y - top) * half / rows;
        for side in [-1isize, 1] {
            for (k, tone) in [OUT, GREEN_LT, GREEN, GREEN_DK, OUT].into_iter().enumerate() {
                let x = cx + side * (w + 3 - k as isize);
                if (x - cx) * side >= 0 {
                    let mossy = k == 1 && chance(y, side, salt) < 55;
                    c.set(x, y, if mossy { MOSS } else { tone });
                }
            }
        }
    }
    c.hline(cx - 1, cx + 1, top - 4, OUT);
}

/// A hole in a roof, ragged, bare rafters across it.
fn hole(c: &mut Canvas, cx: isize, cy: isize, rx: isize, ry: isize) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            let d = (x * x * 100) / (rx * rx).max(1) + (y * y * 100) / (ry * ry).max(1);
            let ragged = chance(cx + x, cy + y, 77) as isize / 2;
            if d + ragged < 105 {
                c.set(cx + x, cy + y, if (x + 40) % 4 == 0 { LOG_DK } else { VOID });
            } else if d < 125 {
                c.set(cx + x, cy + y, OUT);
            }
        }
    }
}

/// Ivy down over an eave or up a wall: between two columns, from `y0` for about `long`.
fn ivy(c: &mut Canvas, x0: isize, x1: isize, y0: isize, long: isize, salt: u32) {
    for x in x0..=x1 {
        let down = long * (40 + chance(x / 2, 1, salt) as isize) / 100;
        for y in y0..=y0 + down {
            if chance(x, y, salt) < 84 {
                c.set(x, y, [GREEN_DK, GREEN, MOSS, GREEN][(chance(x, y, salt + 1) % 4) as usize]);
            }
        }
    }
}

/// Grass and weeds grown up along the foot of a wall.
fn weeds(c: &mut Canvas, x0: isize, x1: isize, y: isize, salt: u32) {
    for x in x0..=x1 {
        let up = 1 + (chance(x, 3, salt) % 5) as isize;
        for k in 0..up {
            c.set(x, y - k, if k + 1 == up { MOSS } else if chance(x, k, salt) < 40 { GREEN_LT } else { GREEN });
        }
        c.set(x, y + 1, GREEN_DK);
        if chance(x, 7, salt) < 7 {
            c.set(x, y - up, [CREAM, MUSTARD][(x % 2) as usize]);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pane {
    Dark,
    Whole,
    Lit,
}

fn window(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, pane: Pane) {
    c.rect(x - 1, y - 1, w + 2, h + 2, OUT);
    let col = match pane {
        Pane::Dark => VOID,
        Pane::Whole => GLASS,
        Pane::Lit => MUSTARD,
    };
    c.rect(x, y, w, h, col);
    if pane == Pane::Dark {
        c.set(x, y, GLASS);
        c.set(x + 1, y, GLASS);
        c.set(x, y + 1, GLASS);
        c.set(x + w - 1, y + h - 1, GLASS);
    } else {
        c.vline(x + w / 2, y, y + h - 1, LOG_DK);
        c.set(x + 1, y + 1, CREAM);
    }
    c.hline(x - 1, x + w, y + h, LOG_LT);
}

/// A dark doorway, its door hanging open to one side.
fn doorway(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, door: u8) {
    c.rect(x - 1, y - 1, w + 2, h + 1, OUT);
    c.rect(x, y, w, h, VOID);
    for k in 0..3isize {
        c.vline(x + k, y + k, y + h - 1, if k == 2 { OUT } else { door });
    }
}

fn eyes(c: &mut Canvas, x: isize, y: isize, open: bool) {
    let col = if open { MUSTARD } else { VOID };
    c.set(x, y, col);
    c.set(x + 3, y, col);
}

/// A painted board, one end of it slipped by `slip`.
fn board(c: &mut Canvas, cx: isize, y: isize, s: &str, ground: u8, ink: u8, slip: isize) {
    let w = Canvas::text_width(s);
    let x = cx - w / 2;
    for dx in -3..w + 3 {
        let d = (dx + 3) * slip / (w + 5).max(1);
        c.vline(x + dx, y - 2 + d, y + 6 + d, if dx == -3 || dx == w + 2 { OUT } else { ground });
        c.set(x + dx, y - 2 + d, OUT);
        c.set(x + dx, y + 6 + d, OUT);
    }
    let mut dx = 0;
    for ch in s.chars() {
        let one = ch.to_string();
        let d = (dx + 3 + Canvas::text_width(&one) / 2) * slip / (w + 5).max(1);
        c.text(x + dx, y + d, &one, ink);
        dx += Canvas::text_width(&one) + 1;
    }
}

fn steps(c: &mut Canvas, x0: isize, x1: isize, y: isize) {
    c.rect(x0 - 1, y, x1 - x0 + 3, 4, OUT);
    c.hline(x0, x1, y, LOG_LT);
    c.hline(x0, x1, y + 2, LOG);
}

// ---------------------------------------------------------------------------
// The ten
// ---------------------------------------------------------------------------

/// The mess hall: a long log hall with a stone chimney, the dinner triangle still on its hook.
pub(super) fn mess_hall() -> Blinking {
    blinking("#6d6a78", |c, open| {
        // The chimney, a young tree out of the top of it.
        c.rect(36, 3, 7, 14, OUT);
        for y in 4..17isize {
            for x in 37..42isize {
                c.set(x, y, if (y % 3 == 0) || (x + y / 3 * 2) % 4 == 0 { OWN } else { GREY });
            }
        }
        c.rect(35, 3, 9, 2, OUT);
        c.vline(39, 0, 3, LOG_DK);
        for (x, y) in [(38isize, 0isize), (40, 0), (37, 1), (41, 1), (39, 0), (40, 2)] {
            c.set(x, y, MOSS);
        }
        log_wall(c, 2, 26, 45, 43, 5);
        mossy_roof(c, 24, 7, 26, 19, 23, 52, 11);
        hole(c, 14, 15, 5, 4);
        c.rect(12, 12, 3, 2, MOSS);
        ivy(c, 38, 45, 26, 16, 4);
        board(c, 21, 19, "MESS HALL", CREAM, RED, 2);
        window(c, 5, 31, 7, 7, Pane::Dark);
        eyes(c, 7, 34, open);
        window(c, 34, 31, 6, 7, Pane::Whole);
        doorway(c, 18, 32, 12, 12, GREEN);
        c.vline(24, 30, 43, OUT);
        for y in (32..43isize).step_by(3) {
            c.hline(26, 29, y, LOG_DK);
        }
        // The triangle.
        c.vline(15, 27, 31, GREY);
        c.line(15, 31, 13, 36, GREY);
        c.line(15, 31, 17, 36, GREY);
        c.hline(13, 16, 36, GREY);
        steps(c, 16, 31, 43);
        weeds(c, 1, 14, 45, 3);
        weeds(c, 33, 46, 45, 8);
    })
}

/// The office, with the loudspeaker on its roof and a lamp that still comes on.
pub(super) fn office() -> Blinking {
    blinking("#5d7f8c", |c, open| {
        log_wall(c, 6, 24, 41, 43, 9);
        mossy_roof(c, 24, 9, 25, 13, 21, 40, 23);
        // The horns.
        c.vline(24, 1, 10, OUT);
        for (x, s) in [(23isize, -1isize), (25, 1)] {
            for k in 0..6isize {
                c.vline(x + s * k, 3 - k / 2, 4 + k / 2, if k == 5 { OUT } else { GREY });
            }
            c.set(x + s * 4, 3, VOID);
        }
        board(c, 24, 17, "OFFICE", OWN, CREAM, 0);
        window(c, 9, 29, 8, 7, if open { Pane::Lit } else { Pane::Dark });
        if open {
            // What it throws on the ground.
            for (y, a, b) in [(38isize, 9isize, 17isize), (40, 8, 18)] {
                for x in a..b {
                    if (x + y) % 2 == 0 {
                        c.set(x, y, MUSTARD);
                    }
                }
            }
        }
        window(c, 33, 29, 6, 7, Pane::Whole);
        doorway(c, 21, 32, 9, 12, GREEN);
        steps(c, 20, 30, 43);
        // The post box, stuffed.
        c.rect(40, 34, 6, 6, OUT);
        c.rect(41, 35, 4, 4, RED);
        c.rect(41, 34, 3, 1, CREAM);
        c.vline(43, 40, 45, LOG_DK);
        ivy(c, 5, 11, 25, 7, 14);
        weeds(c, 4, 18, 45, 5);
        weeds(c, 32, 45, 45, 12);
    })
}

/// The nurse's hut, white once, foxgloves to the windows.
pub(super) fn infirmary() -> Blinking {
    blinking("#cfd6cc", |c, open| {
        painted_wall(c, 6, 24, 41, 43, OWN, 24, 7);
        mossy_roof(c, 24, 8, 25, 13, 21, 46, 31);
        // The cross on the gable end.
        c.circle(24.0, 11.0, 6.2, 6.2, OUT);
        c.circle(24.0, 11.0, 5.2, 5.2, CREAM);
        c.rect(23, 7, 3, 9, RED);
        c.rect(20, 10, 9, 3, RED);
        board(c, 24, 21, "NURSE", CREAM, RED, 0);
        window(c, 8, 30, 6, 6, Pane::Dark);
        eyes(c, 9, 33, open);
        window(c, 35, 30, 5, 6, Pane::Whole);
        // A curtain still blowing out of the broken one.
        c.vline(13, 31, 37, CREAM);
        c.vline(14, 33, 39, if open { CREAM } else { OWN });
        c.set(15, if open { 38 } else { 37 }, CREAM);
        doorway(c, 20, 35, 9, 9, CREAM);
        steps(c, 19, 30, 43);
        weeds(c, 3, 17, 45, 9);
        weeds(c, 32, 45, 45, 15);
        for (x, h) in [(5isize, 12isize), (9, 9), (35, 11), (39, 14), (43, 9)] {
            c.vline(x, 45 - h, 45, GREEN);
            for k in 0..h - 3 {
                c.set(x + (k % 2) * 2 - 1, 45 - h + k, if k % 3 == 0 { CREAM } else { RED });
            }
        }
    })
}

/// The canteen: a hatch under a striped awning, and an ice-cream cone nobody could reach.
pub(super) fn canteen() -> Blinking {
    blinking("#e7a7a0", |c, open| {
        log_wall(c, 4, 22, 43, 43, 13);
        mossy_roof(c, 24, 11, 22, 17, 22, 34, 41);
        // The cone, leaning.
        for k in 0..9isize {
            c.hline(20 + k / 2, 29 - (k + 1) / 2, 9 + k, if k % 3 == 2 { LOG } else { LOG_LT });
            c.set(19 + k / 2, 9 + k, OUT);
            c.set(30 - (k + 1) / 2, 9 + k, OUT);
        }
        c.circle(24.5, 5.0, 6.4, 5.4, OUT);
        c.circle(24.5, 5.0, 5.4, 4.4, OWN);
        c.circle(22.8, 3.4, 2.0, 1.4, CREAM);
        for x in [20isize, 23, 27] {
            c.set(x, 9, OWN);
            c.set(x, 10, OWN);
        }
        // The hatch.
        c.rect(7, 28, 27, 11, OUT);
        c.rect(8, 29, 25, 9, VOID);
        eyes(c, 12, 33, open);
        eyes(c, 24, 35, !open);
        for (x, h) in [(18isize, 3isize), (20, 4), (22, 2)] {
            c.rect(x, 38 - h, 2, h, [GLASS, RED, MUSTARD][(x as usize / 2) % 3]);
        }
        c.rect(6, 38, 29, 3, OUT);
        c.hline(7, 33, 39, LOG_LT);
        // The awning, torn at one end.
        for x in 5..36isize {
            let long = 28 + if x > 28 { (chance(x, 1, 6) % 4) as isize - 3 } else { (x % 4 == 3) as isize };
            c.vline(x, 22, long, if (x / 4) % 2 == 0 { RED } else { CREAM });
            c.set(x, long + 1, OUT);
            c.set(x, 22, OUT);
        }
        // The door at the side.
        doorway(c, 37, 32, 6, 12, GREEN);
        board(c, 21, 17, "CANTEEN", CREAM, RED, -2);
        for x in [10isize, 17, 24] {
            c.rect(x, 43, 4, 2, RED);
            c.vline(x + 1, 45, 46, GREY);
            c.hline(x - 1, x + 4, 42, OUT);
        }
        weeds(c, 1, 8, 45, 4);
        weeds(c, 28, 35, 45, 6);
        ivy(c, 41, 45, 23, 14, 9);
    })
}

/// The craft hut, every child's hand on its walls in paint.
pub(super) fn craft_hut() -> Blinking {
    blinking("#5b86b4", |c, open| {
        c.rect(35, 5, 5, 12, OUT);
        c.rect(36, 6, 3, 10, RED);
        c.hline(36, 38, 9, LOG_DK);
        c.hline(36, 38, 12, LOG_DK);
        painted_wall(c, 6, 24, 41, 43, CREAM, 20, 17);
        mossy_roof(c, 24, 9, 25, 13, 21, 48, 53);
        board(c, 24, 17, "CRAFTS", OWN, CREAM, -1);
        // Hands: a palm and three fingers each.
        for (k, (x, y)) in [(8isize, 28isize), (13, 34), (9, 38), (17, 28), (33, 28), (38, 33), (33, 37), (38, 40), (29, 40), (17, 40)].into_iter().enumerate() {
            let col = [RED, OWN, MUSTARD, GREEN][k % 4];
            c.rect(x, y, 3, 2, col);
            for f in [0isize, 2] {
                c.set(x + f, y - 1, col);
            }
            c.set(x + 1, y - 2, col);
            c.set(x + 3, y, col);
        }
        doorway(c, 21, 32, 8, 12, OWN);
        c.rect(30, 30, 3, 4, OUT);
        c.set(31, 31, if open { MUSTARD } else { LOG });
        // Wind chimes, one lot of which still work.
        for (x, y) in [(12isize, 26isize), (14, 27), (36, 26), (38, 27)] {
            c.vline(x + (open && x > 20) as isize, y, y + 4, GREY);
        }
        // Birdhouses on a pole.
        c.vline(3, 20, 45, LOG_DK);
        c.rect(1, 15, 6, 6, OUT);
        c.rect(2, 16, 4, 4, MUSTARD);
        c.set(4, 18, VOID);
        c.line(0, 15, 3, 12, RED);
        c.line(3, 12, 7, 15, RED);
        steps(c, 20, 29, 43);
        weeds(c, 5, 18, 45, 13);
        weeds(c, 31, 45, 45, 17);
    })
}

/// Owl Cabin: a steep front with two round windows for eyes. They do blink.
pub(super) fn owl_cabin() -> Blinking {
    blinking("#8a6a86", |c, open| {
        gable(c, 24, 5, 41, 20, LOG_LT, 19);
        // Feathers, cut in the boards.
        for y in (12..40isize).step_by(4) {
            let w = (y - 5) * 20 / 36 - 3;
            for x in (24 - w..=24 + w).step_by(4) {
                c.set(x, y, OWN);
                c.set(x + 1, y + 1, OWN);
                c.set(x + 2, y, OWN);
            }
        }
        // The face.
        for x in [16.5f32, 31.5] {
            c.circle(x, 23.0, 6.6, 6.6, OUT);
            c.circle(x, 23.0, 5.6, 5.6, CREAM);
            if open {
                c.circle(x, 23.0, 3.8, 3.8, MUSTARD);
                c.circle(x, 23.0, 2.0, 2.0, VOID);
                c.set(x as isize - 1, 21, CREAM);
            } else {
                c.hline(x as isize - 4, x as isize + 4, 24, OUT);
                c.hline(x as isize - 3, x as isize + 3, 25, LOG_DK);
            }
        }
        for k in 0..4isize {
            c.hline(22 + k / 2, 26 - k / 2, 25 + k, if k == 0 { OUT } else { MUSTARD });
        }
        board(c, 24, 12, "OWL", OWN, CREAM, 0);
        doorway(c, 20, 33, 9, 11, OWN);
        steps(c, 17, 31, 43);
        weeds(c, 1, 16, 45, 21);
        weeds(c, 33, 46, 45, 22);
        ivy(c, 6, 10, 34, 9, 6);
    })
}

/// Fox Cabin: rust-red, two peaked dormers for ears, and an oak up through the middle of it.
pub(super) fn fox_cabin() -> Blinking {
    blinking("#c8682f", |c, open| {
        painted_wall(c, 5, 28, 42, 43, OWN, 22, 23);
        mossy_roof(c, 24, 16, 28, 17, 22, 36, 61);
        for cx in [10isize, 38] {
            gable(c, cx, 13, 23, 5, OWN, 29);
            c.rect(cx - 1, 19, 3, 4, VOID);
        }
        hole(c, 24, 21, 8, 5);
        // The oak.
        c.rect(21, 6, 7, 18, OUT);
        c.rect(22, 6, 5, 17, LOG);
        c.vline(22, 6, 22, LOG_LT);
        c.vline(26, 6, 22, LOG_DK);
        for (x, y, rx, ry) in [(24.0f32, 6.0f32, 13.0f32, 6.4f32), (14.0, 8.0, 7.0, 4.6), (34.0, 8.0, 7.0, 4.6), (24.0, 3.4, 9.0, 3.4)] {
            c.circle(x, y, rx, ry, OUT);
        }
        for (x, y, rx, ry, col) in [
            (24.0f32, 6.0f32, 12.0f32, 5.4f32, GREEN_DK), (14.0, 8.0, 6.0, 3.6, GREEN_DK), (34.0, 8.0, 6.0, 3.6, GREEN_DK), (24.0, 3.6, 8.0, 2.6, GREEN),
            (17.0, 5.6, 5.4, 2.8, GREEN), (31.0, 5.8, 5.0, 2.6, GREEN), (21.0, 3.2, 4.0, 1.6, MOSS), (13.0, 7.0, 3.0, 1.4, MOSS), (30.0, 4.6, 3.0, 1.4, MOSS),
        ] {
            c.circle(x, y, rx, ry, col);
        }
        board(c, 24, 30, "FOX", CREAM, OWN, 0);
        window(c, 8, 33, 6, 6, Pane::Dark);
        eyes(c, 9, 36, open);
        window(c, 34, 33, 6, 6, Pane::Whole);
        doorway(c, 20, 37, 9, 7, CREAM);
        steps(c, 18, 30, 43);
        weeds(c, 3, 16, 45, 25);
        weeds(c, 32, 45, 45, 26);
    })
}

/// Bear Cabin: big round ears on the ridge, and the door off, because of who came in by it.
pub(super) fn bear_cabin() -> Blinking {
    blinking("#5c4338", |c, _| {
        for cx in [10.5f32, 37.5] {
            c.circle(cx, 11.0, 6.4, 6.4, OUT);
            c.circle(cx, 11.0, 5.4, 5.4, OWN);
            c.circle(cx, 11.6, 3.0, 3.0, LOG_LT);
        }
        log_wall(c, 3, 26, 44, 43, 27);
        mossy_roof(c, 24, 9, 26, 15, 23, 44, 71);
        board(c, 24, 18, "BEAR", OWN, CREAM, 2);
        window(c, 6, 31, 7, 7, Pane::Whole);
        window(c, 36, 31, 6, 7, Pane::Dark);
        // What was a door, and quite a lot of the wall beside it.
        c.rect(16, 28, 16, 16, OUT);
        for x in 17..31isize {
            let top = 29 + (chance(x, 2, 8) % 4) as isize;
            c.vline(x, top, 43, VOID);
        }
        for (x, y) in [(16isize, 33isize), (17, 37), (30, 31), (31, 36), (30, 40)] {
            c.hline(x - 1, x + 1, y, LOG_LT);
        }
        // The door, flat on the steps.
        c.rect(12, 42, 14, 4, OUT);
        c.rect(13, 43, 12, 2, GREEN);
        c.set(23, 43, MUSTARD);
        for k in 0..4isize {
            c.line(34 + k * 2, 28 + k % 2, 32 + k * 2, 35, VOID);
        }
        // A picnic hamper it didn't finish.
        c.rect(34, 40, 9, 6, OUT);
        c.rect(35, 41, 7, 4, MUSTARD);
        c.hline(35, 41, 42, LOG_DK);
        c.rect(36, 39, 4, 2, CREAM);
        weeds(c, 1, 11, 45, 31);
        weeds(c, 43, 46, 45, 32);
        ivy(c, 2, 6, 26, 14, 33);
    })
}

/// Otter Cabin: blue, on short stilts, and the lake up over its steps.
pub(super) fn otter_cabin() -> Blinking {
    blinking("#4f86a0", |c, open| {
        painted_wall(c, 6, 21, 41, 39, OWN, 20, 37);
        mossy_roof(c, 24, 6, 22, 14, 21, 42, 83);
        board(c, 24, 14, "OTTER", CREAM, OWN, 1);
        window(c, 9, 26, 7, 7, Pane::Whole);
        window(c, 33, 26, 6, 7, Pane::Dark);
        eyes(c, 34, 29, open);
        doorway(c, 20, 27, 9, 12, CREAM);
        // The lake: over the sills of the doors, bright where it moves.
        for y in 37..48isize {
            for x in 0..48isize {
                let ripple = (x + y * 5 + open as isize * 3) % 13 < 3 && y % 2 == 0;
                c.set(x, y, if y == 37 { CREAM } else if ripple { GLASS } else if y < 42 { OWN } else if chance(x / 3, y / 2, 4) < 40 { GREEN_DK } else { OWN });
            }
        }
        for y in 38..41isize {
            c.hline(20, 28, y, VOID);
        }
        // The rail of the steps, going down into it, and a duck board adrift.
        c.vline(17, 33, 41, LOG_LT);
        c.vline(31, 33, 41, LOG_LT);
        c.line(17, 33, 17, 36, LOG_DK);
        c.rect(34, 42, 11, 3, OUT);
        c.hline(35, 43, 43, LOG_LT);
        for (x, y) in [(5isize, 42isize), (10, 44), (26, 45)] {
            c.rect(x, y, 4, 2, MOSS);
            c.set(x + 1, y - 1, if x == 10 { RED } else { CREAM });
        }
        ivy(c, 38, 42, 22, 9, 35);
    })
}

/// The boathouse, a canoe hung over its doors.
pub(super) fn boathouse() -> Blinking {
    blinking("#4d7f8e", |c, open| {
        painted_wall(c, 4, 24, 43, 43, GREEN, 26, 43);
        mossy_roof(c, 24, 8, 25, 16, 22, 38, 91);
        // The canoe.
        for k in -15..=15isize {
            let deep = 4 - (k * k) / 62;
            c.vline(24 + k, 17 - deep / 2 - 1, 17 + deep / 2 + 1, OUT);
            c.vline(24 + k, 17 - deep / 2, 17 + deep / 2, if k % 7 == 0 { CREAM } else { RED });
        }
        c.hline(12, 36, 16, MUSTARD);
        board(c, 24, 26, "BOATS", CREAM, RED, 0);
        // Big doors, one ajar, water beyond.
        c.rect(12, 32, 25, 12, OUT);
        c.rect(13, 33, 23, 11, VOID);
        for y in 36..44isize {
            for x in 19..36isize {
                if (x + y * 3 + open as isize * 2) % 7 < 2 {
                    c.set(x, y, OWN);
                }
            }
        }
        for x in 13..19isize {
            c.vline(x, 33, 43, if x % 3 == 0 { LOG_DK } else { GREEN_LT });
        }
        c.line(13, 34, 18, 42, CREAM);
        for (x, col) in [(7isize, MUSTARD), (9, RED), (40, OWN)] {
            c.vline(x, 29, 43, LOG_LT);
            c.rect(x - 1, 28, 3, 5, OUT);
            c.vline(x, 28, 32, col);
        }
        // Boards of the jetty.
        c.rect(0, 43, 48, 4, OUT);
        for x in 1..47isize {
            c.vline(x, 44, 45, if x % 4 == 0 { LOG_DK } else if chance(x / 4, 1, 3) < 16 { VOID } else { LOG_LT });
        }
        ivy(c, 3, 7, 25, 4, 55);
    })
}

/// A small plan of a room gone wild, no two alike (the game shows the big rooms in
/// village_interiors/rooms_camp.rs; this is what goes with the building's picture).
pub(super) fn wild_room(salt: u32) -> String {
    let mut c = super::make_interior_shell_48(
        &[
            "#221c1e", "#4e3527", "#7a5438", "#a67a4f", "#2b4637", "#456a4d", "#6e9167", "#84a048", "#8d8b82", "#eee0b8", "#b3473b",
            "#e6ab45", "#131014", "#93b8b0", "#c8682f",
        ],
        OUT,
        LOG,
        GREEN,
        LOG_LT,
        LOG,
        GREEN_DK,
    );
    for y in 9..44isize {
        for x in 2..46isize {
            let edge = (x - 2).min(45 - x).min(y - 9) as u32;
            if chance(x / 3, y / 3, salt) + edge * 8 < 52 {
                c.set(x, y, if chance(x, y, salt + 1) < 30 { GREEN_LT } else { MOSS });
            }
        }
    }
    for k in 0..4u32 {
        let (x, y) = (5 + (chance(k as isize, 1, salt) % 30) as isize, 12 + (chance(k as isize, 2, salt) % 24) as isize);
        c.rect(x, y, 9, 6, OUT);
        c.rect(x + 1, y + 1, 7, 4, [RED, GLASS, MUSTARD, OWN][k as usize]);
        c.rect(x + 1, y + 1, 2, 4, CREAM);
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
            ("mess", mess_hall), ("office", office), ("infirmary", infirmary), ("canteen", canteen), ("craft", craft_hut),
            ("owl", owl_cabin), ("fox", fox_cabin), ("bear", bear_cabin), ("otter", otter_cabin), ("boathouse", boathouse),
        ];
        for (i, (name, draw)) in all.iter().enumerate() {
            let pic = draw();
            assert_eq!(pic.open != pic.shut, *name != "bear", "{name}: only the bear is fast asleep");
            for (k, art) in [pic.open, pic.shut, wild_room(i as u32 + 1)].iter().enumerate() {
                let p = crate::parse_pixel_art(art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{name} {k}: {e}"));
                assert_eq!((p.width, p.height), (48, 48), "{name}");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/camp-{i}-{name}-{k}.rgba"), p.pixels.concat()).unwrap();
                }
            }
        }
    }
}
