//! The buildings of the abandoned logging town in Walnut Grove (logging_town.rs), drawn with the
//! same 48x48 `Canvas` as the town's shops but grey, holed and coming apart, and the wrecked
//! rooms inside them, where the Nephilim sleep.

use super::{make_interior_shell_48, Canvas};

// The outsides share one palette, so the helpers below can use the colours by name.
const PALETTE: [&str; 15] = [
    "#1c1a1d", "#3b332d", "#5c5148", "#7d7166", "#9a8f82", "#6b3a22", "#96552e", "#4a4f52", "#7c8486", "#55663a",
    "#0f0d10", "#ffcc40", "#cfc3a4", "#7a2f28", "#8a7350",
];
const OUT: u8 = 1;
const DARK: u8 = 2;
const PLANK: u8 = 3;
const GREY: u8 = 4;
const PALE: u8 = 5;
const RUST_DK: u8 = 6;
const RUST: u8 = 7;
const TIN_DK: u8 = 8;
const TIN: u8 = 9;
const MOSS: u8 = 10;
const VOID: u8 = 11;
const EYE: u8 = 12;
const PAINT: u8 = 13;
const RED: u8 = 14;
const MUD: u8 = 15;

/// A steady scatter: the same number every time for the same spot.
pub(super) fn chance(x: isize, y: isize, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85EB_CA6B);
    (h ^ (h >> 16)) % 100
}

/// Weathered upright planks: every one a slightly different grey, some split or gone at the foot.
fn plank_wall(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, salt: u32) {
    c.rect(x0 - 1, y0, x1 - x0 + 3, y1 - y0 + 2, OUT);
    let mut x = x0;
    while x <= x1 {
        let w = 3.min(x1 - x + 1);
        let tone = [PLANK, GREY, PLANK, PLANK, GREY, PALE][(chance(x, 1, salt) % 6) as usize];
        c.rect(x, y0, w, y1 - y0 + 1, tone);
        c.vline(x + w - 1, y0, y1, DARK);
        // Splits, knots and nail heads.
        for y in y0..=y1 {
            if chance(x, y, salt + 1) < 9 {
                c.set(x, y, DARK);
            }
        }
        // A board broken off short.
        if chance(x, 2, salt) < 16 {
            let gone = 3 + (chance(x, 3, salt) % 5) as isize;
            c.rect(x, y1 - gone + 1, w - 1, gone, VOID);
            c.set(x, y1 - gone, OUT);
        }
        x += 3;
    }
    // Damp and moss creeping up from the ground.
    for x in x0..=x1 {
        let up = (chance(x, 4, salt) % 4) as isize;
        for y in (y1 - up + 1)..=y1 {
            c.set(x, y, MOSS);
        }
    }
}

/// A hole torn through a roof: black inside, bare rafters across it, splintered edges.
fn roof_hole(c: &mut Canvas, cx: isize, cy: isize, rx: isize, ry: isize) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            let i = (cy + y) * c.w as isize + cx + x;
            if i < 0 || i as usize >= c.px.len() || c.px[i as usize] == 0 {
                continue;
            }
            let d = (x * x * 100) / (rx * rx).max(1) + (y * y * 100) / (ry * ry).max(1);
            let ragged = chance(cx + x, cy + y, 77) as isize / 2;
            if d + ragged < 105 {
                let rafter = (x + 40) % 4 == 0;
                c.set(cx + x, cy + y, if rafter { DARK } else { VOID });
            } else if d < 125 {
                c.set(cx + x, cy + y, OUT);
            }
        }
    }
}

/// Moss lying along the courses of a roof.
fn moss_on(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize, salt: u32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = y as usize * c.w + x as usize;
            let here = c.px[i];
            if (here == PLANK || here == GREY || here == PALE) && chance(x / 3, y / 2, salt) < 24 && chance(x, y, salt) < 70 {
                c.px[i] = MOSS;
            }
        }
    }
}

/// A smashed window: black glass and boards nailed across it.
fn boarded(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize) {
    c.rect(x, y, w, h, OUT);
    c.rect(x + 1, y + 1, w - 2, h - 2, VOID);
    c.line(x, y + 1, x + w - 1, y + h - 3, PALE);
    c.line(x, y + 2, x + w - 1, y + h - 2, PLANK);
    c.line(x, y + h - 3, x + w - 1, y + 2, GREY);
}

/// Something looking out of the dark.
fn eyes(c: &mut Canvas, x: isize, y: isize, open: bool) {
    let col = if open { EYE } else { VOID };
    c.set(x, y, col);
    c.set(x + 3, y, col);
    if open {
        c.set(x + 1, y, RED);
        c.set(x + 4, y, RED);
    }
}

/// Four long gouges down the boards.
fn claws(c: &mut Canvas, x: isize, y: isize, len: isize) {
    for k in 0..4isize {
        c.line(x + k * 2 + 2, y + k % 2, x + k * 2, y + len - (k + 1) % 2, VOID);
    }
}

fn boardwalk(c: &mut Canvas, x0: isize, x1: isize, y: isize) {
    c.rect(x0, y, x1 - x0 + 1, 3, OUT);
    for x in x0 + 1..x1 {
        let gone = chance(x / 3, y, 5) < 18;
        c.set(x, y + 1, if gone { VOID } else if x % 5 == 0 { DARK } else { GREY });
    }
}

fn canvas() -> Canvas {
    Canvas::new(48, 48, &PALETTE)
}

/// A picture with something looking out of it, and the same with its eyes shut.
pub(super) struct Blinking {
    pub open: String,
    pub shut: Option<String>,
}

pub(super) fn blinking(draw: impl Fn(bool) -> Canvas) -> Blinking {
    Blinking { open: draw(true).encode(), shut: Some(draw(false).encode()) }
}

pub(super) fn still(c: Canvas) -> Blinking {
    Blinking { open: c.encode(), shut: None }
}

// ---------------------------------------------------------------------------
// The sawmill (footprint 4): a long shed open at the front on the head saw
// ---------------------------------------------------------------------------
pub(super) fn sawmill_exterior() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        plank_wall(&mut c, 3, 18, 44, 43, 11);
        c.shingled_roof(23, 3, 19, 15, 22, OUT, DARK, PLANK, GREY, DARK);
        moss_on(&mut c, 2, 4, 45, 18, 21);
        roof_hole(&mut c, 33, 10, 7, 5);
        roof_hole(&mut c, 13, 13, 3, 2);
        // The ridge has sagged at the broken end.
        for x in 27..40isize {
            c.set(x, 3, if x < 30 { OUT } else { 0 });
            if x > 31 {
                c.set(x, 4, OUT);
            }
        }
        // The company's name, half the letters gone.
        c.rect(5, 20, 27, 8, OUT);
        c.rect(6, 21, 25, 6, PLANK);
        c.hline(6, 30, 21, GREY);
        c.text(8, 21, "DE", PAINT);
        c.text(19, 21, "F LL", PAINT);
        c.line(29, 22, 31, 27, VOID);
        // The open front.
        c.rect(5, 29, 27, 15, OUT);
        c.rect(6, 30, 25, 14, VOID);
        c.vline(18, 30, 33, DARK);
        // The head saw, rusted where it stopped, with a log still on the carriage.
        c.circle(21.0, 36.0, 6.4, 6.4, OUT);
        c.circle(21.0, 36.0, 5.4, 5.4, TIN_DK);
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            c.set((21.0 + a.cos() * 6.2).round() as isize, (36.0 + a.sin() * 6.2).round() as isize, TIN);
        }
        for (x, y) in [(19, 33), (23, 34), (22, 38), (18, 37), (20, 35), (24, 37)] {
            c.set(x, y, RUST);
            c.set(x + 1, y, RUST_DK);
        }
        c.rect(20, 35, 3, 3, OUT);
        c.set(21, 36, TIN);
        c.rect(5, 38, 20, 5, OUT);
        c.rect(6, 39, 18, 3, RUST_DK);
        c.hline(6, 23, 39, MUD);
        c.rect(22, 38, 4, 5, OUT);
        c.rect(23, 39, 2, 3, PAINT);
        c.set(23, 40, MUD);
        c.hline(4, 31, 43, TIN_DK);
        for x in (6..31isize).step_by(4) {
            c.set(x, 44, DARK);
        }
        eyes(&mut c, 9, 33, open);
        // The door on the right, off one hinge, and the gouges beside it.
        c.rect(35, 31, 8, 13, OUT);
        c.rect(36, 32, 6, 12, VOID);
        for k in 0..11isize {
            c.hline(37 + k / 4, 40 + k / 4, 33 + k, if k % 4 == 3 { DARK } else { PLANK });
            c.set(41 + k / 4, 33 + k, OUT);
        }
        claws(&mut c, 34, 21, 8);
        // Sawdust drifted against the front.
        for x in 2..34isize {
            let top = 45 - (chance(x / 4, 9, 3) % 2) as isize;
            for y in top..=46 {
                c.set(x, y, MUD);
            }
        }
        c.hline(2, 45, 47, OUT);
        c
    })
}

// ---------------------------------------------------------------------------
// The sawdust burner (footprint 4): a rusted steel cone with a wire dome
// ---------------------------------------------------------------------------
pub(super) fn burner_exterior() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        // Spark-screen dome.
        c.circle(23.5, 7.0, 8.0, 6.0, OUT);
        for y in 2..8isize {
            for x in 16..32isize {
                let (dx, dy) = ((x as f32 - 23.5) / 7.0, (y as f32 - 7.0) / 5.0);
                if dx * dx + dy * dy <= 1.0 {
                    c.set(x, y, if (x + y) % 2 == 0 { TIN_DK } else { VOID });
                }
            }
        }
        // The cone, panel by panel.
        for y in 7..45isize {
            let half = 8 + (y - 7) * 12 / 37;
            let (x0, x1) = (24 - half, 23 + half);
            c.set(x0 - 1, y, OUT);
            c.set(x1 + 1, y, OUT);
            for x in x0..=x1 {
                let across = (x - x0) as f32 / (x1 - x0).max(1) as f32;
                let panel = (across * 8.0) as isize;
                let seam = ((across * 8.0).fract()) < 0.14;
                let band = (y - 7) % 9 == 0;
                let col = if band || seam {
                    RUST_DK
                } else if across > 0.72 {
                    if chance(x, y, 31) < 30 { DARK } else { RUST_DK }
                } else if chance(panel, y / 9, 32) < 22 {
                    TIN_DK
                } else if across < 0.2 && chance(x, y, 33) < 60 {
                    MUD
                } else if chance(x, y / 3, 34) < 22 {
                    RUST_DK
                } else {
                    RUST
                };
                c.set(x, y, col);
            }
            if (y - 7) % 9 == 1 {
                for x in ((x0 + 1)..x1).step_by(3) {
                    c.set(x, y, OUT);
                }
            }
        }
        // Panels ripped out from the inside, bent back at the edges.
        for (y, x0, x1) in [
            (18isize, 27isize, 31isize), (19, 26, 33), (20, 26, 34), (21, 25, 34), (22, 26, 35), (23, 27, 35), (24, 27, 34), (25, 28, 33), (26, 29, 31),
        ] {
            c.hline(x0, x1, y, VOID);
            c.set(x0 - 1, y, TIN);
            c.set(x1 + 1, y, OUT);
        }
        eyes(&mut c, 28, 22, open);
        // The fire door.
        c.circle(20.5, 38.0, 6.5, 7.5, OUT);
        c.rect(14, 37, 14, 9, OUT);
        c.circle(20.5, 38.0, 5.5, 6.5, VOID);
        c.rect(15, 37, 12, 9, VOID);
        c.hline(15, 26, 45, MUD);
        c.hline(17, 24, 44, DARK);
        c.set(18, 43, PAINT);
        c.set(19, 43, PAINT);
        c.set(23, 44, PAINT);
        c.rect(3, 45, 42, 2, OUT);
        c.hline(4, 43, 45, TIN_DK);
        for x in 4..44isize {
            if chance(x, 1, 35) < 35 {
                c.set(x, 45, MOSS);
            }
        }
        c
    })
}

// ---------------------------------------------------------------------------
// The company store (footprint 4): a false front, boarded up, the porch down at one end
// ---------------------------------------------------------------------------
pub(super) fn store_exterior() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        plank_wall(&mut c, 4, 6, 43, 43, 41);
        c.rect(2, 4, 44, 3, OUT);
        c.hline(3, 32, 5, PALE);
        c.hline(33, 44, 5, PLANK);
        // A bite out of the top of the false front.
        for (y, x0) in [(4isize, 34isize), (5, 35), (6, 36), (7, 38), (8, 40)] {
            for x in x0..48 {
                c.set(x, y, 0);
            }
            c.set(x0 - 1, y, OUT);
            c.set(x0, y + 1, OUT);
            c.set(x0 + 1, y + 1, OUT);
        }
        // STORE, less a letter or two.
        c.rect(6, 9, 30, 13, OUT);
        c.rect(7, 10, 28, 11, RED);
        c.text_scaled(8, 11, "S", PAINT, 2);
        c.text_scaled(15, 11, "T", PAINT, 2);
        c.text_scaled(29, 11, "E", PAINT, 2);
        c.set(23, 13, DARK);
        c.set(26, 17, DARK);
        for (x, y) in [(10, 14), (12, 19), (17, 12), (30, 16), (33, 19)] {
            c.set(x, y, RED);
            c.set(x + 1, y, DARK);
        }
        claws(&mut c, 36, 13, 9);
        // Porch roof, held up at the left, fallen at the right.
        for k in 0..42isize {
            let drop = if k > 26 { (k - 26) * 2 / 3 } else { 0 };
            let y = 23 + drop;
            for d in 0..4 {
                let col = [OUT, GREY, PLANK, OUT][d as usize];
                let hole = k > 8 && k < 13 && d < 3;
                c.set(3 + k, y + d, if hole { VOID } else if d == 1 && chance(k, 2, 43) < 40 { MOSS } else { col });
            }
        }
        c.rect(4, 27, 2, 17, OUT);
        c.vline(5, 27, 43, GREY);
        c.line(31, 29, 29, 43, OUT);
        c.line(32, 29, 30, 43, GREY);
        boarded(&mut c, 8, 29, 9, 9);
        boarded(&mut c, 33, 34, 9, 8);
        // The door stands open.
        c.rect(19, 31, 10, 13, OUT);
        c.rect(20, 32, 8, 12, VOID);
        c.rect(20, 32, 3, 12, PLANK);
        c.vline(22, 32, 43, DARK);
        c.set(21, 38, TIN);
        eyes(&mut c, 24, 35, open);
        boardwalk(&mut c, 1, 46, 44);
        c.rect(9, 40, 5, 5, OUT);
        c.rect(10, 41, 3, 3, RUST_DK);
        c.hline(10, 12, 42, TIN_DK);
        c
    })
}

// ---------------------------------------------------------------------------
// The foreman's office (footprint 3): one room, stove in
// ---------------------------------------------------------------------------
pub(super) fn office_exterior() -> Blinking {
    let mut c = canvas();
    plank_wall(&mut c, 6, 20, 41, 43, 51);
    c.rect(33, 1, 4, 9, OUT);
    c.rect(34, 2, 2, 8, RUST);
    c.line(33, 1, 38, 3, OUT);
    c.shingled_roof(23, 6, 21, 11, 21, OUT, DARK, PLANK, GREY, DARK);
    moss_on(&mut c, 3, 7, 44, 20, 53);
    // Caved in at the left, where something leaned on it.
    roof_hole(&mut c, 11, 15, 7, 5);
    // OFFICE, hanging by one nail.
    for (i, ch) in ["O", "F", "F"].iter().enumerate() {
        let (x, y) = (23 + i as isize * 5, 22 + i as isize);
        c.rect(x - 1, y - 1, 6, 8, OUT);
        c.rect(x - 1, y, 5, 6, RED);
        c.text(x, y, ch, PAINT);
    }
    boarded(&mut c, 29, 32, 10, 9);
    c.rect(10, 28, 11, 16, OUT);
    c.rect(11, 29, 9, 15, VOID);
    // The door lies split across the step.
    c.line(11, 43, 19, 36, PLANK);
    c.line(12, 43, 20, 36, GREY);
    c.line(13, 43, 20, 37, PLANK);
    claws(&mut c, 22, 32, 9);
    boardwalk(&mut c, 4, 43, 44);
    still(c)
}

// ---------------------------------------------------------------------------
// The water tower (footprint 4): a wooden tank leaning on its last good legs
// ---------------------------------------------------------------------------
pub(super) fn tower_exterior() -> Blinking {
    let mut c = canvas();
    // Legs and bracing, the whole thing leaning right.
    for (tx, bx, broken) in [(12isize, 8isize, false), (20, 18, false), (29, 29, true), (37, 40, false)] {
        for y in 23..46isize {
            let x = tx + (bx - tx) * (y - 23) / 22;
            if broken && y > 36 {
                continue;
            }
            c.set(x, y, OUT);
            c.set(x + 1, y, GREY);
            c.set(x + 2, y, DARK);
            c.set(x + 3, y, OUT);
        }
    }
    c.line(29, 45, 34, 38, OUT);
    c.line(30, 45, 35, 38, GREY);
    c.line(11, 30, 39, 41, DARK);
    c.line(11, 41, 38, 30, DARK);
    c.hline(10, 40, 34, OUT);
    c.hline(11, 39, 33, PLANK);
    // Tank staves.
    for y in 7..25isize {
        let lean = (24 - y) / 6;
        for x in 8..41isize {
            let e = x == 8 || x == 40 || y == 24;
            let tone = [PLANK, GREY, PLANK, PALE, PLANK][(chance(x / 3, 1, 61) % 5) as usize];
            let hoop = matches!(y, 10 | 16 | 22);
            let col = if e {
                OUT
            } else if hoop {
                if chance(x, y, 62) < 30 { RUST } else { RUST_DK }
            } else if x % 3 == 1 || x > 36 {
                DARK
            } else {
                tone
            };
            c.set(x + lean, y, col);
        }
    }
    // Staves sprung out, the last of the water's stain below them.
    for (x, y0, y1) in [(26isize, 12isize, 21isize), (27, 11, 22), (28, 12, 23), (29, 13, 21), (30, 15, 19)] {
        c.vline(x, y0, y1, VOID);
    }
    c.line(31, 13, 35, 9, PALE);
    for x in 24..31isize {
        for y in 23..(26 + (chance(x, 7, 63) % 12) as isize) {
            if c.px[y as usize * 48 + x as usize] != 0 {
                c.set(x, y, MOSS);
            }
        }
    }
    // Cone roof, one side gone.
    for y in 0..8isize {
        let half = 2 + y * 5 / 2;
        for x in (25 - half)..=(25 + half) {
            let edge = x == 25 - half || x == 25 + half || y == 7;
            let gone = x > 32 && chance(x / 2, y, 64) < 55;
            if gone && !edge {
                c.set(x, y, VOID);
            } else {
                c.set(x, y, if edge { OUT } else if (x + y) % 4 == 0 { DARK } else if x < 24 { GREY } else { PLANK });
            }
        }
    }
    moss_on(&mut c, 8, 1, 30, 6, 65);
    // The pump house door between the legs.
    c.rect(20, 34, 10, 12, OUT);
    c.rect(21, 35, 8, 11, PLANK);
    c.rect(23, 37, 5, 9, VOID);
    c.hline(21, 28, 35, GREY);
    c.rect(6, 45, 38, 2, OUT);
    c.hline(7, 42, 45, MUD);
    still(c)
}

// ---------------------------------------------------------------------------
// The bunkhouses (footprint 4): long, low and sagging; the second has burned
// ---------------------------------------------------------------------------
pub(super) fn bunkhouse_exterior(burned: bool) -> Blinking {
    blinking(move |open| {
        let mut c = canvas();
        let salt = if burned { 75 } else { 71 };
        plank_wall(&mut c, 3, 22, 44, 43, salt);
        c.shingled_roof(23, 8, 24, 18, 23, OUT, DARK, PLANK, GREY, DARK);
        // The ridge sags in the middle.
        for x in 14..33isize {
            let sag = 3 - (x - 23).abs() / 3;
            for y in 8..8 + sag {
                c.set(x, y, 0);
            }
            c.set(x, 8 + sag, OUT);
        }
        moss_on(&mut c, 1, 9, 46, 23, salt);
        if burned {
            // The right half is charred rafters against the sky.
            for y in 7..24isize {
                for x in 27..48isize {
                    let keep = (x + y / 3) % 6 == 0 || y == 22;
                    let i = y as usize * 48 + x as usize;
                    if c.px[i] == 0 {
                        continue;
                    }
                    let edge = x < 27 + (chance(y, 1, 76) % 4) as isize;
                    c.px[i] = if edge || keep { OUT } else if y > 14 { VOID } else { 0 };
                }
            }
            for y in 24..43isize {
                for x in 28..45isize {
                    let i = y as usize * 48 + x as usize;
                    if chance(x / 2, y / 3, 78) < 62 && c.px[i] != OUT {
                        c.px[i] = if chance(x, y, 79) < 50 { VOID } else { DARK };
                    }
                }
            }
            c.rect(31, 28, 9, 9, VOID);
            eyes(&mut c, 33, 31, open);
        } else {
            roof_hole(&mut c, 36, 16, 5, 4);
            boarded(&mut c, 32, 28, 9, 9);
        }
        boarded(&mut c, 6, 28, 9, 9);
        // Its number, on a board over the door.
        c.rect(17, 24, 15, 7, OUT);
        c.rect(18, 25, 13, 5, DARK);
        c.text(19, 25, "NO", PAINT);
        if burned {
            c.text(28, 25, "2", PAINT);
        } else {
            c.vline(29, 25, 29, PAINT);
            c.set(28, 26, PAINT);
        }
        c.rect(19, 31, 9, 13, OUT);
        c.rect(20, 32, 7, 12, VOID);
        if burned {
            c.line(20, 32, 26, 43, DARK);
            c.line(21, 32, 27, 43, OUT);
        } else {
            c.rect(24, 32, 3, 12, PLANK);
            c.vline(24, 32, 43, DARK);
            eyes(&mut c, 20, 35, open);
            claws(&mut c, 5, 38, 5);
        }
        boardwalk(&mut c, 1, 46, 44);
        c
    })
}

// ---------------------------------------------------------------------------
// The cookhouse (footprint 4): a stone chimney still standing beside a caved-in roof
// ---------------------------------------------------------------------------
pub(super) fn cookhouse_exterior() -> Blinking {
    let mut c = canvas();
    plank_wall(&mut c, 3, 22, 38, 43, 81);
    c.shingled_roof(20, 8, 23, 12, 20, OUT, DARK, PLANK, GREY, DARK);
    moss_on(&mut c, 1, 9, 40, 22, 82);
    roof_hole(&mut c, 14, 15, 8, 5);
    // Fieldstone chimney, cracked down its length.
    c.rect(35, 2, 11, 43, OUT);
    for y in 3..44isize {
        for x in 36..45isize {
            let row = (y - 3) / 4;
            let joint = (y - 3) % 4 == 3 || (x + row * 3) % 5 == 0;
            c.set(x, y, if joint { DARK } else if chance((x + row * 3) / 5, row, 83) < 45 { TIN } else { TIN_DK });
        }
    }
    c.line(42, 3, 39, 20, VOID);
    c.line(39, 20, 41, 33, VOID);
    for (x, y) in [(43, 2), (44, 2), (45, 2), (44, 3), (45, 3), (45, 4)] {
        c.set(x, y, 0);
    }
    for y in 30..44isize {
        for x in 36..45isize {
            if chance(x / 2, y / 2, 84) < 30 {
                c.set(x, y, MOSS);
            }
        }
    }
    // The dinner bell nobody rings.
    c.line(27, 24, 24, 29, TIN);
    c.line(27, 24, 30, 29, TIN);
    c.hline(24, 29, 29, TIN);
    c.rect(4, 24, 17, 7, OUT);
    c.rect(5, 25, 15, 5, RED);
    c.text(6, 25, "C", PAINT);
    c.text(15, 25, "K", PAINT);
    // Wall burst outward: planks strewn at its foot.
    for (y, x0, x1) in [
        (31isize, 8isize, 12isize), (32, 6, 14), (33, 6, 15), (34, 5, 15), (35, 5, 16), (36, 5, 16), (37, 5, 15), (38, 5, 16), (39, 6, 16), (40, 5, 16), (41, 5, 17), (42, 5, 17), (43, 5, 17),
    ] {
        c.hline(x0, x1, y, VOID);
        c.set(x0 - 1, y, OUT);
        c.set(x1 + 1, y, if y % 3 == 0 { PALE } else { OUT });
    }
    c.rect(7, 40, 6, 4, DARK);
    c.hline(7, 12, 40, GREY);
    c.rect(23, 32, 9, 12, OUT);
    c.rect(24, 33, 7, 11, PLANK);
    c.vline(27, 33, 43, DARK);
    c.line(23, 35, 31, 39, PALE);
    c.line(23, 40, 31, 36, GREY);
    boardwalk(&mut c, 1, 46, 44);
    c.line(3, 46, 11, 43, PALE);
    c.line(12, 46, 19, 44, GREY);
    still(c)
}

// ---------------------------------------------------------------------------
// The engine shed (footprint 4): two bays, one with an engine rusting in it
// ---------------------------------------------------------------------------
pub(super) fn engine_shed_exterior() -> Blinking {
    blinking(|open| {
        let mut c = canvas();
        plank_wall(&mut c, 3, 16, 44, 45, 91);
        c.shingled_roof(23, 2, 17, 14, 22, OUT, DARK, TIN_DK, TIN, RUST_DK);
        for y in 3..17isize {
            for x in 2..46isize {
                let i = y as usize * 48 + x as usize;
                if matches!(c.px[i], TIN | TIN_DK) && chance(x / 3, y / 3, 92) < 45 {
                    c.px[i] = if chance(x, y, 93) < 60 { RUST } else { RUST_DK };
                }
            }
        }
        roof_hole(&mut c, 14, 9, 6, 4);
        // Two arched bays.
        for bx in [5isize, 26] {
            c.circle((bx + 8) as f32, 26.0, 8.6, 6.0, OUT);
            c.rect(bx, 26, 17, 20, OUT);
            c.circle((bx + 8) as f32, 26.0, 7.6, 5.0, VOID);
            c.rect(bx + 1, 26, 15, 20, VOID);
        }
        // The engine, nose out: smokebox, dead lamp, stack, cowcatcher.
        c.rect(32, 20, 5, 5, OUT);
        c.rect(33, 20, 3, 5, RUST_DK);
        c.hline(31, 37, 20, OUT);
        c.circle(34.0, 31.0, 6.4, 6.4, OUT);
        c.circle(34.0, 31.0, 5.4, 5.4, RUST);
        c.circle(34.0, 31.0, 3.4, 3.4, RUST_DK);
        c.circle(34.0, 31.0, 1.4, 1.4, TIN_DK);
        for (x, y) in [(30, 28), (38, 28), (30, 34), (38, 34), (34, 26), (34, 36)] {
            c.set(x, y, OUT);
        }
        c.rect(32, 23, 5, 4, OUT);
        c.rect(33, 24, 3, 2, TIN);
        c.set(34, 24, VOID);
        c.rect(28, 37, 13, 2, OUT);
        c.hline(28, 40, 38, RED);
        for y in 39..45isize {
            let half = 3 + (y - 39) / 2;
            for x in 34 - half..=34 + half {
                c.set(x, y, if (x + y) % 2 == 0 { TIN_DK } else { OUT });
            }
        }
        for y in (28..36isize).step_by(3) {
            c.set(31, y, MOSS);
        }
        // The empty bay is not empty.
        eyes(&mut c, 9, 29, open);
        eyes(&mut c, 14, 36, open);
        // Its door, thrown down in front.
        c.rect(4, 41, 13, 5, OUT);
        c.rect(5, 42, 11, 3, PLANK);
        c.line(5, 44, 15, 42, PALE);
        c.hline(2, 45, 46, OUT);
        c.vline(31, 45, 47, TIN_DK);
        c.vline(37, 45, 47, TIN_DK);
        c.hline(30, 38, 47, DARK);
        c
    })
}

// ===========================================================================
// The insides
// ===========================================================================
const INSIDE: [&str; 15] = [
    "#1e1815", "#4a4038", "#352c26", "#6b5c4b", "#4c4035", "#6b3a22", "#8f7a5e", "#7c8486", "#4a4f52", "#55663a",
    "#0f0d10", "#ffcc40", "#cfc3a4", "#8c7c6a", "#3a2c28",
];
const I_OUT: u8 = 1;
const I_WALL: u8 = 2;
const I_WALL_DK: u8 = 3;
const I_FLOOR: u8 = 4;
const I_SEAM: u8 = 5;
const I_RUST: u8 = 6;
const I_WOOD: u8 = 7;
const I_STEEL: u8 = 8;
const I_STEEL_DK: u8 = 9;
const I_MOSS: u8 = 10;
const I_VOID: u8 = 11;
const I_EYE: u8 = 12;
const I_BONE: u8 = 13;
const I_SKIN: u8 = 14;
const I_HIDE: u8 = 15;

/// A room left to rot: holes in the walls and floor, moss, the floor scored with claw marks.
fn ruin(salt: u32) -> Canvas {
    let mut c = make_interior_shell_48(&INSIDE, I_OUT, I_WALL, I_WALL_DK, I_FLOOR, I_SEAM, I_RUST);
    // Wall boards gone, daylight and vines through them.
    for k in 0..5isize {
        let x = 4 + k * 9 + (chance(k, 1, salt) % 4) as isize;
        if chance(k, 2, salt) < 60 {
            c.rect(x, 2, 2, 6, I_VOID);
        } else {
            c.vline(x, 2, 4 + (chance(k, 3, salt) % 4) as isize, I_MOSS);
            c.vline(x + 1, 2, 3 + (chance(k, 4, salt) % 3) as isize, I_MOSS);
        }
    }
    for y in 9..46isize {
        for x in 2..46isize {
            let near_wall = x < 5 || x > 42 || y < 12 || y > 43;
            let r = chance(x / 2, y / 2, salt + 9);
            if near_wall && r < 30 && chance(x, y, salt) < 70 {
                c.set(x, y, I_MOSS);
            } else if chance(x, y, salt + 3) < 5 {
                c.set(x, y, I_SEAM);
            }
        }
    }
    c
}

/// A room left to rot with one of them asleep in it: what stands in for a ruin's own rooms
/// (village_interiors) where those aren't drawn.
pub(super) fn plain_ruin(salt: u32) -> String {
    let mut c = ruin(salt);
    smashed_bunk(&mut c, 5, 11, false);
    crate_box(&mut c, 36, 12);
    floor_hole(&mut c, 33, 33, 10, 8);
    sleeper(&mut c, 7, 26, salt % 2 == 0);
    bones(&mut c, 20, 14);
    c.encode()
}

fn floor_hole(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize) {
    c.rect(x, y, w, h, I_OUT);
    c.rect(x + 1, y + 1, w - 2, h - 2, I_VOID);
    for k in (x + 2..x + w - 2).step_by(4) {
        c.set(k, y, I_WOOD);
        c.set(k + 1, y + h - 1, I_WOOD);
    }
}

fn gouges(c: &mut Canvas, x: isize, y: isize, len: isize) {
    for k in 0..4isize {
        c.line(x + k * 2, y, x + k * 2 + 2, y + len, I_VOID);
    }
}

fn bones(c: &mut Canvas, x: isize, y: isize) {
    c.rect(x, y, 4, 3, I_BONE);
    c.set(x + 1, y + 1, I_VOID);
    c.set(x + 3, y + 1, I_VOID);
    c.set(x, y + 2, I_OUT);
    c.line(x + 5, y, x + 9, y + 2, I_BONE);
    c.line(x + 1, y + 4, x + 6, y + 4, I_BONE);
    c.set(x + 9, y + 3, I_BONE);
    c.set(x + 7, y + 5, I_BONE);
}

/// One of them asleep, sprawled on its back, seen from above: head at the left, feet at the
/// right, 28 wide and 16 tall. `watching` has its eyes open.
fn sleeper(c: &mut Canvas, x: isize, y: isize, watching: bool) {
    let (fx, fy) = (x as f32, y as f32);
    // A limb, outlined: thick at the start, thinner at the end.
    let limb = |c: &mut Canvas, a: (f32, f32), b: (f32, f32), r: f32| {
        for (grow, col) in [(1.0, I_OUT), (0.0, I_SKIN)] {
            for k in 0..=12 {
                let t = k as f32 / 12.0;
                let rr = r * (1.0 - 0.3 * t) + grow;
                c.circle(fx + a.0 + (b.0 - a.0) * t, fy + a.1 + (b.1 - a.1) * t, rr, rr, col);
            }
        }
    };
    // Hair spread out behind the head.
    c.circle(fx + 1.0, fy + 7.0, 4.2, 5.4, I_HIDE);
    c.line(x - 2, y + 10, x - 4, y + 13, I_HIDE);
    c.line(x - 2, y + 4, x - 4, y + 2, I_HIDE);
    // Legs, one knee bent; one arm flung up, one out to the side.
    limb(c, (16.0, 5.0), (25.0, 3.0), 2.2);
    limb(c, (16.0, 9.0), (21.0, 13.0), 2.4);
    limb(c, (21.0, 13.0), (26.0, 10.0), 1.8);
    limb(c, (8.0, 3.5), (13.0, -0.5), 1.8);
    limb(c, (7.0, 11.0), (11.0, 15.0), 1.9);
    // Chest and belly.
    c.circle(fx + 10.0, fy + 7.0, 7.4, 5.4, I_OUT);
    c.circle(fx + 10.0, fy + 7.0, 6.4, 4.4, I_SKIN);
    for k in 0..3isize {
        c.vline(x + 8 + k * 2, y + 5, y + 6, I_FLOOR);
        c.vline(x + 8 + k * 2, y + 8, y + 9, I_FLOOR);
    }
    // Hide round the hips.
    c.rect(x + 14, y + 3, 4, 9, I_OUT);
    c.rect(x + 15, y + 4, 2, 7, I_RUST);
    // Face up: brow, eyes, a dark beard on the chest.
    c.circle(fx + 3.0, fy + 7.0, 3.8, 3.8, I_OUT);
    c.circle(fx + 3.0, fy + 7.0, 2.8, 2.8, I_SKIN);
    c.rect(x + 5, y + 5, 3, 5, I_HIDE);
    let eye = if watching { I_EYE } else { I_OUT };
    c.set(x + 3, y + 5, eye);
    c.set(x + 3, y + 8, eye);
}

fn smashed_bunk(c: &mut Canvas, x: isize, y: isize, tipped: bool) {
    c.rect(x, y, 8, 12, I_OUT);
    c.rect(x + 1, y + 1, 6, 10, I_WOOD);
    if tipped {
        c.line(x + 1, y + 2, x + 6, y + 9, I_OUT);
        c.line(x + 1, y + 7, x + 6, y + 4, I_SEAM);
    } else {
        c.rect(x + 2, y + 2, 4, 2, I_BONE);
        c.rect(x + 1, y + 5, 6, 5, I_HIDE);
        c.set(x + 3, y + 7, I_RUST);
        c.set(x + 5, y + 6, I_RUST);
    }
}

fn crate_box(c: &mut Canvas, x: isize, y: isize) {
    c.rect(x, y, 6, 6, I_OUT);
    c.rect(x + 1, y + 1, 4, 4, I_WOOD);
    c.line(x + 1, y + 1, x + 4, y + 4, I_SEAM);
}

fn log(c: &mut Canvas, x: isize, y: isize, len: isize) {
    c.rect(x, y, len, 5, I_OUT);
    c.rect(x + 1, y + 1, len - 2, 3, I_RUST);
    c.hline(x + 1, x + len - 5, y + 1, I_SEAM);
    c.rect(x + len - 4, y + 1, 3, 3, I_BONE);
    c.set(x + len - 3, y + 2, I_RUST);
}

pub(super) fn sawmill_interior() -> String {
    let mut c = ruin(111);
    // The log carriage on its rails, running up to the head saw.
    for y in [18isize, 23] {
        c.hline(3, 44, y, I_STEEL_DK);
    }
    for x in (4..44isize).step_by(4) {
        c.vline(x, 19, 22, I_SEAM);
    }
    log(&mut c, 4, 18, 22);
    c.circle(30.0, 20.5, 6.5, 6.5, I_OUT);
    c.circle(30.0, 20.5, 5.5, 5.5, I_STEEL);
    for k in 0..10 {
        let a = k as f32 / 10.0 * std::f32::consts::TAU;
        c.set((30.0 + a.cos() * 4.6).round() as isize, (20.5 + a.sin() * 4.6).round() as isize, I_RUST);
    }
    c.rect(29, 19, 3, 3, I_OUT);
    c.set(30, 20, I_STEEL_DK);
    // Belts and pulleys along the back wall.
    for x in [8isize, 20, 38] {
        c.circle(x as f32, 11.0, 3.0, 3.0, I_OUT);
        c.circle(x as f32, 11.0, 1.8, 1.8, I_STEEL_DK);
    }
    c.line(8, 9, 20, 9, I_HIDE);
    c.line(20, 13, 27, 17, I_HIDE);
    // Drifts of sawdust, bedded down in.
    c.circle(16.0, 35.0, 14.0, 8.0, I_WOOD);
    sleeper(&mut c, 5, 27, true);
    floor_hole(&mut c, 35, 33, 10, 8);
    c.set(38, 36, I_EYE);
    c.set(41, 36, I_EYE);
    gouges(&mut c, 36, 27, 4);
    c.encode()
}

pub(super) fn burner_interior() -> String {
    let mut c = ruin(121);
    // Round, and black with fifty years of fires.
    for y in 9..46isize {
        for x in 2..46isize {
            let (dx, dy) = ((x as f32 - 23.5) / 21.5, (y as f32 - 27.0) / 18.5);
            let d = dx * dx + dy * dy;
            let col = if d > 1.0 && !(y > 40 && (19..29).contains(&x)) {
                I_OUT
            } else if d > 0.86 {
                I_RUST
            } else if chance(x / 2, y / 2, 122) < 30 {
                I_SEAM
            } else if chance(x, y, 123) < 40 {
                I_WALL_DK
            } else {
                I_WALL
            };
            c.set(x, y, col);
        }
    }
    // A nest of beams, hides and bones where the fire used to be.
    c.circle(23.5, 25.0, 13.5, 9.5, I_OUT);
    c.circle(23.5, 25.0, 12.5, 8.5, I_HIDE);
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU;
        let (x, y) = (23.5 + a.cos() * 12.0, 25.0 + a.sin() * 8.2);
        c.line(x as isize, y as isize, (x + a.sin() * 4.0) as isize, (y - a.cos() * 3.0) as isize, if k % 2 == 0 { I_WOOD } else { I_SEAM });
    }
    sleeper(&mut c, 11, 18, false);
    bones(&mut c, 8, 37);
    bones(&mut c, 32, 38);
    bones(&mut c, 33, 13);
    c.rect(20, 42, 8, 3, I_WALL);
    c.encode()
}

pub(super) fn store_interior() -> String {
    let mut c = ruin(131);
    // Shelves along the back, mostly swept to the floor.
    for x0 in [3isize, 17, 32] {
        c.rect(x0, 9, 12, 6, I_OUT);
        c.rect(x0 + 1, 10, 10, 4, I_WALL_DK);
        c.hline(x0 + 1, x0 + 10, 12, I_WOOD);
        for k in 0..5isize {
            if chance(k, x0, 132) < 45 {
                c.set(x0 + 2 + k * 2, 11, [I_RUST, I_STEEL, I_BONE][(k % 3) as usize]);
            }
        }
    }
    // The counter, broken in two; the till on the floor.
    c.rect(4, 22, 14, 5, I_OUT);
    c.rect(5, 23, 12, 3, I_WOOD);
    for k in 0..12isize {
        c.set(21 + k, 23 + k / 3, I_OUT);
        c.set(21 + k, 24 + k / 3, I_WOOD);
        c.set(21 + k, 25 + k / 3, I_WOOD);
        c.set(21 + k, 26 + k / 3, I_OUT);
    }
    c.rect(18, 29, 5, 4, I_OUT);
    c.rect(19, 30, 3, 2, I_STEEL);
    for (x, y) in [(8, 31), (13, 34), (26, 33), (10, 38), (16, 18), (29, 19), (36, 18)] {
        c.rect(x, y, 2, 2, I_STEEL_DK);
        c.set(x, y, I_STEEL);
    }
    crate_box(&mut c, 4, 38);
    crate_box(&mut c, 9, 40);
    sleeper(&mut c, 17, 28, true);
    gouges(&mut c, 4, 29, 6);
    c.encode()
}

pub(super) fn office_interior() -> String {
    let mut c = ruin(141);
    // A map of the claims on the wall, the desk stove in beneath it.
    c.rect(16, 1, 15, 7, I_OUT);
    c.rect(17, 2, 13, 5, I_BONE);
    c.line(18, 5, 28, 3, I_RUST);
    c.set(21, 3, I_MOSS);
    c.set(25, 5, I_MOSS);
    c.line(26, 2, 28, 6, I_VOID);
    c.rect(12, 16, 23, 9, I_OUT);
    c.rect(13, 17, 21, 7, I_WOOD);
    for k in 0..7isize {
        c.set(23 + (k % 2), 17 + k, I_VOID);
    }
    for (x, y) in [(15, 18), (19, 20), (28, 19), (30, 21), (10, 27), (27, 28), (33, 30), (17, 29)] {
        c.rect(x, y, 3, 2, I_BONE);
        c.set(x + 1, y + 1, I_SEAM);
    }
    // Stove on its side, pipe down.
    c.circle(40.0, 14.0, 4.4, 4.0, I_OUT);
    c.circle(40.0, 14.0, 3.4, 3.0, I_STEEL_DK);
    c.line(35, 18, 28, 12, I_STEEL_DK);
    // The wages safe, peeled open.
    c.rect(4, 11, 8, 9, I_OUT);
    c.rect(5, 12, 6, 7, I_STEEL_DK);
    c.rect(7, 13, 4, 5, I_VOID);
    c.line(12, 12, 15, 10, I_STEEL);
    // One print of a bare foot, twice the length of a boot.
    c.circle(12.0, 36.0, 4.0, 6.4, I_SEAM);
    for k in 0..5isize {
        c.set(9 + k * 2 - k / 3, 28 + (k - 1).abs() / 2, I_SEAM);
        c.set(9 + k * 2 - k / 3, 29 + (k - 1).abs() / 2, I_SEAM);
    }
    bones(&mut c, 32, 37);
    gouges(&mut c, 36, 24, 8);
    c.encode()
}

pub(super) fn tower_interior() -> String {
    let mut c = ruin(151);
    // The dry pump and the riser pipe.
    c.rect(20, 9, 8, 14, I_OUT);
    c.rect(21, 10, 6, 12, I_RUST);
    c.vline(22, 10, 21, I_STEEL_DK);
    c.circle(12.0, 18.0, 6.0, 6.0, I_OUT);
    c.circle(12.0, 18.0, 5.0, 5.0, I_STEEL_DK);
    c.circle(12.0, 18.0, 3.6, 3.6, I_OUT);
    c.circle(12.0, 18.0, 1.6, 1.6, I_RUST);
    c.line(7, 18, 17, 18, I_STEEL_DK);
    c.line(12, 13, 12, 23, I_STEEL_DK);
    c.rect(18, 17, 4, 3, I_STEEL_DK);
    // Green water standing where the floor has dropped.
    c.circle(33.0, 32.0, 10.0, 6.5, I_OUT);
    c.circle(33.0, 32.0, 9.0, 5.5, I_MOSS);
    c.circle(31.0, 31.0, 5.0, 2.6, I_VOID);
    c.set(29, 31, I_EYE);
    c.set(32, 31, I_EYE);
    crate_box(&mut c, 38, 10);
    bones(&mut c, 6, 34);
    gouges(&mut c, 7, 27, 4);
    c.encode()
}

pub(super) fn bunkhouse_interior(burned: bool) -> String {
    let mut c = ruin(if burned { 165 } else { 161 });
    for (i, x) in [3isize, 13, 27, 37].into_iter().enumerate() {
        smashed_bunk(&mut c, x, 10, i % 2 == 1 || (burned && i > 1));
    }
    if burned {
        for y in 9..46isize {
            for x in 26..46isize {
                let i = y as usize * 48 + x as usize;
                if chance(x / 3, y / 3, 166) < 50 {
                    c.px[i] = if chance(x, y, 167) < 50 { I_VOID } else { I_OUT };
                }
            }
        }
        c.line(24, 11, 44, 30, I_OUT);
        c.line(25, 11, 45, 30, I_WALL_DK);
        c.line(26, 40, 43, 22, I_OUT);
        c.set(38, 36, I_EYE);
        c.set(41, 36, I_EYE);
        sleeper(&mut c, 6, 26, false);
        bones(&mut c, 32, 38);
    } else {
        // Two of them, on the wreck of the other bunks.
        c.circle(15.0, 31.0, 13.0, 7.0, I_SEAM);
        sleeper(&mut c, 5, 24, false);
        sleeper(&mut c, 17, 32, true);
        c.rect(3, 40, 7, 5, I_OUT);
        c.rect(4, 41, 5, 3, I_RUST);
        c.hline(4, 8, 42, I_STEEL);
    }
    c.encode()
}

pub(super) fn cookhouse_interior() -> String {
    let mut c = ruin(171);
    // The great iron range.
    c.rect(4, 9, 17, 8, I_OUT);
    c.rect(5, 10, 15, 6, I_STEEL_DK);
    for x in [8isize, 13, 18] {
        c.circle(x as f32, 12.0, 1.6, 1.6, I_OUT);
    }
    c.rect(11, 14, 5, 2, I_VOID);
    c.rect(33, 9, 11, 7, I_OUT);
    c.rect(34, 10, 9, 5, I_WOOD);
    for (x, y) in [(35, 11), (38, 12), (41, 11)] {
        c.set(x, y, I_STEEL);
    }
    // The long tables, one snapped, one with a meal on it that was not cooked.
    for y in [21isize] {
        c.rect(5, y, 37, 6, I_OUT);
        c.rect(6, y + 1, 35, 4, I_WOOD);
        c.hline(6, 40, y + 3, I_SEAM);
        c.rect(23, y, 3, 6, I_VOID);
    }
    bones(&mut c, 9, 21);
    bones(&mut c, 30, 21);
    c.rect(3, 30, 9, 6, I_OUT);
    c.rect(4, 31, 7, 4, I_WOOD);
    c.line(5, 31, 9, 34, I_VOID);
    bones(&mut c, 7, 39);
    bones(&mut c, 23, 11);
    sleeper(&mut c, 17, 29, false);
    c.encode()
}

pub(super) fn engine_shed_interior() -> String {
    let mut c = ruin(181);
    // Two roads of rail, a pit in one, the engine on the other.
    for x in [8isize, 15, 32, 39] {
        c.vline(x, 9, 45, I_STEEL_DK);
    }
    for y in (10..45isize).step_by(3) {
        c.hline(7, 16, y, I_SEAM);
        c.hline(31, 40, y, I_SEAM);
    }
    c.rect(30, 9, 12, 27, I_OUT);
    c.rect(31, 10, 10, 9, I_STEEL_DK);
    c.rect(32, 11, 8, 7, I_VOID);
    c.rect(32, 19, 8, 14, I_RUST);
    c.vline(33, 19, 32, I_STEEL);
    c.hline(32, 39, 23, I_OUT);
    c.hline(32, 39, 28, I_OUT);
    c.circle(35.5, 25.5, 1.6, 1.6, I_OUT);
    c.circle(35.5, 31.0, 2.2, 2.2, I_OUT);
    c.set(35, 31, I_VOID);
    for (k, y) in (36..40isize).enumerate() {
        c.hline(32 + k as isize, 39 - k as isize, y, I_STEEL_DK);
    }
    for (x, y) in [(29, 14), (42, 14), (29, 22), (42, 22), (29, 28), (42, 28)] {
        c.rect(x, y, 1, 4, I_STEEL_DK);
    }
    floor_hole(&mut c, 7, 12, 10, 13);
    c.set(10, 17, I_EYE);
    c.set(13, 17, I_EYE);
    sleeper(&mut c, 5, 28, false);
    c.rect(21, 10, 6, 5, I_OUT);
    c.rect(22, 11, 4, 3, I_STEEL);
    crate_box(&mut c, 21, 17);
    bones(&mut c, 33, 40);
    c.encode()
}

#[cfg(test)]
pub(super) fn all_art() -> Vec<(&'static str, Blinking, String)> {
    vec![
        ("sawmill", sawmill_exterior(), sawmill_interior()),
        ("burner", burner_exterior(), burner_interior()),
        ("store", store_exterior(), store_interior()),
        ("office", office_exterior(), office_interior()),
        ("tower", tower_exterior(), tower_interior()),
        ("bunk1", bunkhouse_exterior(false), bunkhouse_interior(false)),
        ("bunk2", bunkhouse_exterior(true), bunkhouse_interior(true)),
        ("cook", cookhouse_exterior(), cookhouse_interior()),
        ("engine", engine_shed_exterior(), engine_shed_interior()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_good_pixel_art() {
        for (name, out, inside) in all_art() {
            let mut all = vec![out.open, inside];
            all.extend(out.shut);
            for (i, art) in all.iter().enumerate() {
                let p = crate::parse_pixel_art(art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{name} {i}: {e}"));
                assert_eq!((p.width, p.height), (48, 48), "{name}");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/{name}-{i}.rgba"), p.pixels.concat()).unwrap();
                }
            }
        }
    }
}
