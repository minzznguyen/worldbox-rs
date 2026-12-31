//! The pictures that go with the land ([`super::land`]): the Construction Company, the five houses it
//! builds (in any of its paints and roofs), a building site, the signs on the lots, and a deed.

use std::sync::OnceLock;

use super::land::{PLANS, ROOFS, WALLS};
use super::town_extras::{front_gable, glow_window, lap_siding};
use super::{make_interior_shell_48, Canvas};

const OUTLINE: &str = "#1c1a1d";

/// The front of a house built to this plan, with these walls and this roof.
pub(super) fn house(plan: usize, wall: usize, roof: usize) -> String {
    static ALL: OnceLock<Vec<String>> = OnceLock::new();
    let (w, r) = (WALLS.len(), ROOFS.len());
    let all = ALL.get_or_init(|| (0..PLANS.len() * w * r).map(|i| draw_house(i / (w * r), i / r % w, i % r)).collect());
    all[(plan * w + wall) * r + roof].clone()
}

fn draw_house(plan: usize, wall: usize, roof: usize) -> String {
    let (w, r) = (WALLS[wall].1, ROOFS[roof].1);
    // 1 outline 2 wall 3 wall shadow 4 trim 5 trim shadow 6 roof dark 7 roof mid 8 roof light
    // 9 window bright 10 window glow 11 wood 12 wood dark 13 leaf 14 stone 15 stone dark
    let pal = [OUTLINE, w[0], w[1], "#fbf6e8", "#cfc6b0", r[2], r[1], r[0], "#fff3b8", "#eaa944", "#9a6238", "#6b4024", "#4a8048", "#a9a59c", "#7c7870"];
    let mut c = Canvas::new(48, 48, &pal);
    match plan {
        0 => cabin(&mut c),
        1 => cottage(&mut c),
        2 => farmhouse(&mut c),
        3 => modern(&mut c),
        _ => manor(&mut c),
    }
    c.encode()
}

/// A stone chimney with a curl of smoke.
fn chimney(c: &mut Canvas, x: isize, y: isize, h: isize) {
    c.rect(x, y, 7, h, 1);
    c.rect(x + 1, y + 1, 5, h - 1, 14);
    for k in (2..h).step_by(3) {
        c.hline(x + 1, x + 5, y + k, 15);
        c.set(x + 2 + k % 2 * 2, y + k + 1, 15);
    }
    c.rect(x - 1, y, 9, 2, 1);
    c.hline(x, x + 6, y, 15);
}

/// A front door, with its top light and step.
fn door(c: &mut Canvas, x: isize, y: isize, h: isize) {
    c.rect(x, y, 8, h, 1);
    c.rect(x + 1, y + 1, 6, h - 1, 11);
    c.rect(x + 2, y + 2, 4, 2, 10);
    c.vline(x + 4, y + 5, y + h - 1, 12);
    c.set(x + 5, y + h / 2 + 1, 9);
}

/// A bush, or a tub of flowers.
fn bush(c: &mut Canvas, x: isize, y: isize, flowers: u8) {
    c.circle(x as f32, y as f32, 3.4, 2.8, 1);
    c.circle(x as f32, y as f32, 2.6, 2.0, 13);
    c.set(x - 1, y - 1, flowers);
    c.set(x + 1, y, flowers);
}

fn cabin(c: &mut Canvas) {
    chimney(c, 34, 7, 16);
    // Round logs, notched at the corners
    c.rect(5, 23, 38, 20, 1);
    for (k, y) in (24..42isize).step_by(3).enumerate() {
        c.rect(6, y, 36, 3, 2);
        c.hline(6, 41, y + 2, 3);
        let out = k as isize % 2;
        for x in [4 - out, 41 + out] {
            c.rect(x, y, 3, 3, 1);
            c.rect(x, y, 2, 2, 11);
        }
    }
    c.shingled_roof(24, 9, 24, 15, 22, 1, 6, 7, 8, 12);
    // A porch on two posts, and its own bit of roof
    c.rect(14, 26, 20, 3, 1);
    c.hline(15, 32, 27, 7);
    for x in [15isize, 31] {
        c.rect(x, 29, 2, 14, 12);
    }
    door(c, 20, 31, 12);
    for x in [7isize, 34] {
        glow_window(c, x, 29, 7, 8, 1, 12, 9, 10);
    }
    // Firewood, and a step
    c.rect(35, 39, 9, 5, 1);
    for (k, x) in (36..43isize).step_by(2).enumerate() {
        c.set(x, 40 + k as isize % 2, 11);
        c.set(x, 42 + k as isize % 2, 11);
        c.set(x + 1, 41, 12);
    }
    c.rect(17, 43, 14, 3, 1);
    c.rect(18, 43, 12, 2, 11);
    c.hline(18, 29, 44, 12);
    bush(c, 8, 42, 4);
}

fn cottage(c: &mut Canvas) {
    chimney(c, 9, 5, 16);
    c.rect(6, 23, 36, 21, 1);
    lap_siding(c, 7, 24, 40, 42, 2, 3, 3);
    c.shingled_roof(24, 8, 24, 13, 21, 1, 6, 7, 8, 5);
    // A gable over the door, with a round window in it
    front_gable(c, 23, 12, 24, 10, 1, 4, 2);
    c.circle(23.5, 20.0, 2.6, 2.4, 1);
    c.circle(23.5, 20.0, 1.7, 1.6, 9);
    // A bay window one side, and a sash the other with a flower box
    c.rect(7, 27, 11, 13, 1);
    c.rect(8, 28, 9, 11, 4);
    for x in [9isize, 12, 15] {
        c.rect(x, 30, 2, 6, 10);
        c.rect(x, 30, 2, 3, 9);
    }
    c.hline(7, 17, 27, 6);
    c.hline(8, 16, 37, 5);
    glow_window(c, 31, 28, 9, 9, 1, 4, 9, 10);
    c.rect(30, 37, 11, 2, 1);
    c.hline(31, 39, 37, 13);
    for x in (31..40isize).step_by(2) {
        c.set(x, 36, 4);
    }
    door(c, 20, 31, 12);
    c.rect(19, 27, 10, 2, 1);
    c.hline(20, 27, 27, 4);
    // Climbing roses, a hedge and the front path
    for (x, y) in [(18isize, 40isize), (18, 37), (29, 39), (29, 35), (18, 34)] {
        c.set(x, y, 13);
        c.set(x, y + 1, 13);
        c.set(x + 1, y, 4);
    }
    for x in [4isize, 10, 15] {
        bush(c, x, 43, 9);
    }
    for x in [33isize, 38, 43] {
        bush(c, x, 43, 4);
    }
    c.rect(20, 43, 8, 4, 1);
    c.rect(21, 43, 6, 3, 14);
    c.hline(21, 26, 44, 15);
}

fn farmhouse(c: &mut Canvas) {
    chimney(c, 36, 3, 14);
    // Two floors, under a steep roof
    c.rect(6, 16, 36, 28, 1);
    lap_siding(c, 7, 17, 40, 42, 2, 3, 3);
    c.shingled_roof(24, 4, 15, 14, 20, 1, 6, 7, 8, 5);
    front_gable(c, 23, 2, 17, 13, 1, 4, 2);
    glow_window(c, 20, 9, 8, 8, 1, 4, 9, 10);
    for x in [9isize, 32] {
        glow_window(c, x, 19, 7, 8, 1, 4, 9, 10);
        c.vline(x - 1, 19, 26, 6);
        c.vline(x + 7, 19, 26, 6);
    }
    // A porch the width of the house, on white posts
    c.rect(2, 28, 44, 4, 1);
    c.hline(3, 44, 29, 8);
    c.hline(3, 44, 30, 7);
    door(c, 20, 32, 11);
    for x in [9isize, 32] {
        glow_window(c, x, 33, 7, 7, 1, 4, 9, 10);
    }
    for x in [3isize, 17, 29, 43] {
        c.rect(x, 32, 2, 11, 4);
        c.vline(x + 1, 32, 42, 5);
    }
    // The rail, a rocking chair, and the steps
    for (a, b) in [(5isize, 16isize), (31, 42)] {
        c.hline(a, b, 38, 4);
        for x in (a..=b).step_by(2) {
            c.vline(x, 39, 42, 4);
        }
    }
    c.rect(2, 43, 44, 3, 1);
    c.rect(3, 43, 42, 2, 11);
    c.hline(3, 44, 44, 12);
    c.rect(18, 44, 12, 3, 1);
    c.rect(19, 44, 10, 2, 14);
    c.hline(19, 28, 45, 15);
    bush(c, 6, 45, 9);
    bush(c, 41, 45, 9);
}

fn modern(c: &mut Canvas) {
    // The top floor, set back to one side and jutting out over the terrace
    c.rect(16, 4, 30, 17, 1);
    c.rect(17, 5, 28, 15, 2);
    c.rect(15, 3, 32, 3, 1);
    c.hline(16, 45, 4, 7);
    c.rect(20, 8, 23, 10, 1);
    c.rect(21, 9, 21, 8, 10);
    c.rect(21, 9, 21, 4, 9);
    for x in [26isize, 31, 36] {
        c.vline(x, 9, 16, 1);
    }
    c.hline(17, 44, 19, 3);
    // Solar panels, and a bit of green on the lower roof
    for x in [19isize, 25, 31, 37] {
        c.rect(x, 0, 5, 3, 1);
        c.hline(x + 1, x + 3, 1, 6);
    }
    // The ground floor, long and low: one end all glass, the other cedar
    c.rect(1, 20, 46, 24, 1);
    c.rect(2, 23, 44, 20, 2);
    c.rect(0, 19, 48, 4, 1);
    c.hline(1, 46, 20, 8);
    c.hline(1, 46, 21, 7);
    for x in (3..15isize).step_by(4) {
        c.circle(x as f32, 18.6, 2.0, 1.4, 13);
    }
    c.rect(3, 26, 15, 15, 1);
    c.rect(4, 27, 13, 13, 10);
    c.rect(4, 27, 13, 6, 9);
    for x in [8isize, 12] {
        c.vline(x, 27, 39, 1);
    }
    // (A lamp, a sofa and a plant to be seen through it)
    c.rect(5, 36, 7, 3, 7);
    c.vline(14, 32, 38, 12);
    c.rect(13, 30, 3, 2, 4);
    for x in (31..46isize).step_by(3) {
        c.rect(x, 24, 2, 19, 11);
        c.vline(x + 2, 24, 42, 12);
    }
    c.rect(33, 28, 11, 7, 1);
    c.rect(34, 29, 9, 5, 9);
    // The door, tall and plain, under a slab, and water either side of the step
    c.rect(18, 24, 12, 2, 1);
    c.rect(19, 26, 10, 17, 1);
    c.rect(20, 27, 8, 3, 10);
    c.rect(20, 31, 5, 12, 6);
    c.rect(26, 31, 2, 11, 10);
    c.vline(23, 34, 39, 4);
    c.rect(16, 43, 16, 4, 1);
    c.rect(17, 43, 14, 3, 14);
    c.hline(17, 30, 45, 15);
    for x in [4isize, 9, 36, 42] {
        bush(c, x, 43, 4);
    }
}

fn manor(c: &mut Canvas) {
    chimney(c, 6, 1, 14);
    chimney(c, 35, 1, 14);
    // The main house in cut stone, painted
    c.rect(4, 15, 40, 29, 1);
    c.rect(5, 16, 38, 27, 2);
    for (k, y) in (18..43isize).step_by(4).enumerate() {
        c.hline(5, 42, y, 3);
        for x in ((7 + (k as isize % 2) * 4)..42).step_by(8) {
            c.vline(x, y - 3, y, 3);
        }
    }
    c.shingled_roof(24, 5, 16, 14, 21, 1, 6, 7, 8, 5);
    // A tower at each end, with a pointed roof
    for x in [0isize, 37] {
        c.rect(x, 17, 11, 27, 1);
        c.rect(x + 1, 18, 9, 25, 2);
        c.vline(x + 9, 18, 42, 3);
        for y in (21..42isize).step_by(4) {
            c.hline(x + 1, x + 9, y, 3);
        }
        for k in 0..12isize {
            let half = k / 2;
            c.hline(x + 5 - half, x + 5 + half, 6 + k, if k < 1 { 1 } else { 7 });
            c.set(x + 5 - half, 6 + k, 1);
            c.set(x + 5 + half, 6 + k, 1);
            if half > 1 {
                c.set(x + 6 - half, 6 + k, 8);
                c.set(x + 4 + half, 6 + k, 6);
            }
        }
        c.hline(x, x + 10, 17, 1);
        c.set(x + 5, 5, 9);
        for y in [22isize, 32] {
            c.circle(x as f32 + 5.0, y as f32, 2.6, 2.4, 1);
            c.rect(x + 3, y, 5, 7, 1);
            c.circle(x as f32 + 5.0, y as f32, 1.6, 1.4, 9);
            c.rect(x + 4, y, 3, 5, 10);
            c.vline(x + 5, y - 1, y + 4, 4);
        }
    }
    // A gable with a rose window, over an arched door
    front_gable(c, 23, 7, 20, 10, 1, 4, 2);
    c.circle(23.5, 16.0, 3.2, 3.0, 1);
    c.circle(23.5, 16.0, 2.3, 2.1, 9);
    c.vline(23, 14, 18, 1);
    c.hline(21, 26, 16, 1);
    for x in [12isize, 29] {
        glow_window(c, x, 23, 7, 9, 1, 4, 9, 10);
        glow_window(c, x, 34, 7, 8, 1, 4, 9, 10);
    }
    c.circle(23.5, 32.0, 5.6, 4.6, 1);
    c.rect(18, 32, 12, 12, 1);
    c.circle(23.5, 32.4, 4.6, 3.8, 4);
    c.rect(19, 32, 10, 12, 4);
    c.circle(23.5, 33.0, 3.4, 2.8, 11);
    c.rect(20, 33, 8, 11, 11);
    c.vline(23, 31, 43, 1);
    c.vline(24, 31, 43, 12);
    c.set(22, 38, 9);
    c.set(25, 38, 9);
    // Steps, and clipped yews in urns
    c.rect(15, 43, 18, 4, 1);
    c.rect(16, 43, 16, 1, 14);
    c.hline(16, 31, 44, 15);
    c.hline(16, 31, 45, 14);
    for x in [13isize, 34] {
        c.circle(x as f32, 38.5, 2.6, 3.6, 1);
        c.circle(x as f32, 38.5, 1.8, 2.8, 13);
        c.rect(x - 2, 42, 5, 4, 1);
        c.rect(x - 1, 42, 3, 3, 14);
    }
}

/// A house on its way up: footings, a timber frame, and scaffolding round it.
pub(super) fn building_site(large: bool) -> String {
    // 1 outline 2 timber 3 timber dark 4 pole 5 pole dark 6 dirt 7 dirt dark 8 board 9 blue sheet
    // 10 orange 11 white 12 grey 13 yellow
    let mut c = Canvas::new(48, 48, &[OUTLINE, "#d8a868", "#a87640", "#b8bcc4", "#80868f", "#9a7450", "#7c5a3c", "#c89858", "#3f78b0", "#ea7a2c", "#f4f0e4", "#8c8a86", "#f2c230"]);
    let top = if large { 6 } else { 12 };
    c.rect(2, 38, 44, 8, 7);
    c.rect(3, 39, 42, 6, 6);
    // The frame: a floor, studs, a ridge and rafters
    c.rect(7, 36, 34, 6, 1);
    c.rect(8, 37, 32, 4, 12);
    for x in (8..40isize).step_by(5) {
        c.rect(x, top + 12, 2, 26 - top, 2);
        c.vline(x + 1, top + 12, 37, 3);
    }
    c.rect(7, top + 11, 34, 2, 2);
    c.hline(7, 40, top + 12, 3);
    for k in 0..12isize {
        for d in [0isize, 10] {
            c.set(23 - k - d / 2, top + k, 2);
            c.set(24 + k + d / 2, top + k, 2);
            c.set(23 - k - d / 2, top + k + 1, 3);
            c.set(24 + k + d / 2, top + k + 1, 3);
        }
    }
    c.hline(18, 29, top, 2);
    // A sheet over one side, and boards on the other
    for k in 0..10isize {
        c.hline(8 + k / 5, 18 - k / 6, top + 15 + k, 9);
    }
    for y in (top + 16..36).step_by(3) {
        c.rect(29, y, 11, 2, 8);
        c.hline(29, 39, y + 1, 3);
    }
    // The scaffolding
    for x in [3isize, 23, 43] {
        c.rect(x, top + 6, 2, 38 - top, 4);
        c.vline(x + 1, top + 6, 43, 5);
    }
    for y in [top + 9, top + 20] {
        c.rect(2, y, 44, 2, 8);
        c.hline(2, 45, y + 1, 3);
        c.hline(2, 45, y - 4, 4);
    }
    c.line(4, top + 19, 22, top + 11, 5);
    c.line(25, top + 11, 43, top + 19, 5);
    // A ladder, a mixer's worth of cement, a cone each side and the tape
    for x in [13isize, 17] {
        c.vline(x, top + 10, 42, 13);
    }
    for y in (top + 12..42).step_by(3) {
        c.hline(14, 16, y, 13);
    }
    for x in [8isize, 38] {
        c.rect(x - 2, 45, 5, 1, 10);
        c.vline(x, 41, 44, 10);
        c.rect(x - 1, 43, 3, 2, 10);
        c.hline(x - 1, x + 1, 43, 11);
    }
    for x in (12..36isize).step_by(4) {
        c.hline(x, x + 1, 43, 13);
        c.hline(x + 2, x + 3, 43, 1);
    }
    c.encode()
}

/// The deed to a piece of land, with the house drawn on it if there is one.
pub(super) fn deed(house: bool) -> String {
    // 1 outline 2 paper 3 paper dark 4 ink 5 red 6 red dark 7 green 8 blue
    let mut c = Canvas::new(20, 20, &[OUTLINE, "#f6ead0", "#d8c49a", "#7a6448", "#c23a34", "#8c2622", "#5f9a54", "#4f7fb0"]);
    c.rect(2, 1, 16, 17, 1);
    c.rect(3, 2, 14, 15, 2);
    c.rect(1, 1, 18, 3, 1);
    c.rect(2, 1, 16, 2, 3);
    c.rect(1, 16, 18, 3, 1);
    c.rect(2, 17, 16, 1, 3);
    if house {
        for k in 0..4isize {
            c.hline(9 - k, 10 + k, 5 + k, 5);
        }
        c.rect(7, 9, 6, 3, 8);
        c.rect(9, 10, 2, 2, 1);
        c.hline(4, 15, 12, 7);
    } else {
        c.rect(5, 6, 10, 6, 7);
        c.stroke_rect(5, 6, 10, 6, 4);
        c.vline(10, 6, 11, 4);
    }
    c.hline(5, 10, 14, 4);
    c.hline(4, 9, 15, 3);
    c.circle(14.0, 14.4, 1.9, 1.9, 6);
    c.circle(14.0, 14.0, 1.2, 1.2, 5);
    c.encode()
}

/// What a sign on a lot says.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Sign {
    ForSale,
    Sold,
    Auction,
}

/// The sign on a lot: 40 by 24, standing on two posts. RGBA, with its size.
pub fn sign(what: Sign) -> (usize, usize, Vec<[u8; 4]>) {
    // 1 outline 2 board 3 board edge 4 ink 5 post 6 post dark 7 accent
    let (board, edge, ink, accent, words): (_, _, _, _, [&str; 2]) = match what {
        Sign::ForSale => ("#f6f1e0", "#3f8a4c", "#26402c", "#3f8a4c", ["LAND", "FOR SALE"]),
        Sign::Sold => ("#f6f1e0", "#b53832", "#b53832", "#e8c454", ["", "SOLD"]),
        Sign::Auction => ("#5c2244", "#ecbe4a", "#ffe9b0", "#ecbe4a", ["AT", "AUCTION"]),
    };
    let mut c = Canvas::new(40, 24, &[OUTLINE, board, edge, ink, "#9a6238", "#6b4024", accent]);
    for x in [7isize, 31] {
        c.rect(x - 1, 14, 4, 10, 1);
        c.rect(x, 14, 2, 9, 5);
        c.vline(x + 1, 14, 22, 6);
    }
    c.rect(0, 0, 40, 17, 1);
    c.rect(1, 1, 38, 15, 3);
    c.rect(2, 2, 36, 13, 2);
    let mid = |c: &mut Canvas, s: &str, y: isize, col: u8| {
        let w = Canvas::text_width(s);
        c.text((40 - w) / 2, y, s, col);
    };
    if words[0].is_empty() {
        let w = Canvas::text_width_scaled(words[1], 2);
        c.text_scaled((40 - w) / 2, 4, words[1], 4, 2);
    } else {
        mid(&mut c, words[0], 3, 4);
        mid(&mut c, words[1], 9, if what == Sign::ForSale { 7 } else { 4 });
    }
    let p = crate::pixel_art::parse_pixel_art(&c.encode(), crate::pixel_art::MAX_STRUCT_ART_DIM).expect("a sign's a picture");
    (p.width, p.height, p.pixels)
}

pub(super) fn company_exterior() -> String {
    // 1 outline 2 corrugated 3 corrugated dark 4 yellow 5 yellow dark 6 black 7 cream 8 glow bright
    // 9 glow 10 timber 11 timber dark 12 steel 13 steel dark 14 orange 15 concrete
    let mut c = Canvas::new(48, 48, &[OUTLINE, "#5f7f8e", "#48646f", "#f2bc2e", "#c88e1c", "#2a2a30", "#f6efdc", "#fff3b8", "#eaa944", "#d0a064", "#996c3a", "#b8bec6", "#7f868f", "#ea7a2c", "#b4aea2"]);
    c.rect(1, 43, 46, 4, 1);
    c.rect(2, 43, 44, 3, 15);
    // The shed, in ribbed steel, with a shallow roof
    c.rect(2, 12, 44, 32, 1);
    c.rect(3, 13, 42, 30, 2);
    for x in (4..45isize).step_by(3) {
        c.vline(x, 13, 42, 3);
    }
    for y in 6..13isize {
        let half = 10 + (y - 6) * 2;
        c.hline(23 - half, 24 + half, y, 13);
        c.set(23 - half, y, 1);
        c.set(24 + half, y, 1);
    }
    c.hline(13, 34, 5, 1);
    c.rect(0, 12, 48, 3, 1);
    c.hline(1, 46, 13, 12);
    // The name on a hazard-striped board
    c.rect(4, 14, 40, 13, 1);
    c.rect(5, 15, 38, 11, 4);
    for x in 5..43isize {
        let k = if x / 2 % 2 == 0 { 6 } else { 4 };
        c.set(x, 15, k);
        c.set(x, 25, k);
    }
    let name = "HOMES";
    c.text_scaled(5 + (38 - Canvas::text_width_scaled(name, 1)) / 2, 18, name, 6, 1);
    // A roller door with a digger nosing out of it
    c.rect(3, 28, 15, 16, 1);
    c.rect(4, 29, 13, 5, 12);
    for y in [30isize, 32] {
        c.hline(4, 16, y, 13);
    }
    c.rect(4, 34, 13, 9, 6);
    c.rect(5, 34, 8, 6, 4);
    c.rect(6, 35, 4, 3, 8);
    c.hline(5, 12, 39, 5);
    c.rect(4, 40, 11, 3, 1);
    c.hline(5, 13, 41, 13);
    c.line(12, 35, 16, 37, 5);
    c.rect(14, 38, 4, 3, 5);
    // The office door, under a little awning, and a window with plans in it
    c.rect(18, 28, 12, 3, 1);
    c.hline(19, 28, 29, 14);
    c.rect(20, 31, 8, 13, 1);
    c.rect(21, 32, 6, 12, 10);
    c.rect(22, 33, 4, 4, 9);
    c.rect(22, 33, 4, 2, 8);
    c.set(25, 39, 4);
    c.rect(31, 29, 13, 10, 1);
    c.rect(32, 30, 11, 8, 9);
    c.rect(32, 30, 11, 4, 8);
    c.rect(34, 32, 7, 5, 7);
    c.stroke_rect(35, 33, 4, 3, 3);
    c.vline(37, 30, 37, 1);
    // Timber stacked by the wall, and a cone
    for (k, y) in [(0isize, 43isize), (1, 41)] {
        c.rect(32 + k, y - 1, 13 - k * 2, 3, 1);
        c.hline(33 + k, 43 - k, y - 1, 10);
        c.hline(33 + k, 43 - k, y, 11);
    }
    c.vline(30, 40, 41, 14);
    c.rect(29, 42, 3, 1, 7);
    c.rect(28, 43, 5, 2, 14);
    // A crane behind it all
    c.rect(38, 0, 3, 7, 1);
    c.vline(39, 0, 7, 4);
    c.rect(14, 0, 32, 3, 1);
    for x in 15..45isize {
        c.set(x, if x % 4 < 2 { 0 } else { 1 }, 4);
    }
    c.vline(18, 3, 4, 13);
    c.set(18, 5, 14);
    c.encode()
}

pub(super) fn company_interior() -> String {
    let mut c = make_interior_shell_48(&["#1c1a1d", "#e8dcc0", "#3f6278", "#b08050", "#94683c", "#f2bc2e", "#2a2a30", "#f6efdc", "#5f9a54"], 1, 2, 3, 4, 5, 7);
    c.rect(14, 13, 20, 5, 1);
    c.rect(15, 14, 18, 3, 6);
    c.rect(17, 24, 14, 8, 1);
    c.rect(18, 25, 12, 6, 9);
    c.set(21, 27, 8);
    c.set(26, 28, 8);
    for x in [5isize, 37] {
        c.rect(x, 12, 6, 8, 1);
        c.rect(x + 1, 13, 4, 6, 8);
    }
    c.encode()
}

/// What's in a house, in small: its big rooms are drawn by `village_interiors`.
pub(super) fn rooms(plan: usize) -> String {
    static ALL: OnceLock<Vec<String>> = OnceLock::new();
    ALL.get_or_init(|| {
        const WALL: [&str; 5] = ["#b98a58", "#f0dcc0", "#e8e4d0", "#e4e6ea", "#a8a096"];
        const FLOOR: [[&str; 2]; 5] = [["#a87444", "#8c5c34"], ["#c89864", "#ac7e4c"], ["#b07c48", "#946238"], ["#cfc8bc", "#b4aca0"], ["#8c5638", "#70422a"]];
        const RUG: [&str; 5] = ["#a83a30", "#7fa878", "#4a6fa0", "#4a5260", "#7c2a40"];
        (0..PLANS.len())
            .map(|i| {
                let mut c = make_interior_shell_48(&["#1c1a1d", WALL[i], "#7a5434", FLOOR[i][0], FLOOR[i][1], RUG[i], "#f6efdc", "#5f9a54"], 1, 2, 3, 4, 5, 6);
                c.rect(16, 22, 16, 10, 6);
                c.stroke_rect(17, 23, 14, 8, 7);
                c.rect(4, 10, 9, 11, 1);
                c.rect(5, 11, 7, 9, 7);
                c.rect(5, 14, 7, 6, 6);
                c.rect(33, 10, 11, 5, 1);
                c.rect(34, 11, 9, 3, 3);
                c.rect(20, 9, 8, 4, 1);
                c.rect(4 + i as isize, 32, 6, 6, 3);
                c.set(38, 36, 8);
                c.encode()
            })
            .collect()
    })[plan]
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::{parse_pixel_art, validate_creation_art, MAX_ITEM_ART_DIM, MAX_STRUCT_ART_DIM};

    #[test]
    fn every_picture_is_one() {
        let mut fronts = std::collections::HashSet::new();
        for p in 0..PLANS.len() {
            for w in 0..WALLS.len() {
                for r in 0..ROOFS.len() {
                    let art = house(p, w, r);
                    let got = parse_pixel_art(&art, MAX_STRUCT_ART_DIM).unwrap();
                    assert_eq!((got.width, got.height), (48, 48));
                    assert!(fronts.insert(art), "{p} {w} {r} is like another");
                }
            }
            validate_creation_art(&rooms(p), true).unwrap();
        }
        for art in [company_exterior(), company_interior(), building_site(true), building_site(false)] {
            validate_creation_art(&art, true).unwrap();
        }
        for h in [true, false] {
            parse_pixel_art(&deed(h), MAX_ITEM_ART_DIM).unwrap();
        }
        for s in [Sign::ForSale, Sign::Sold, Sign::Auction] {
            assert_eq!((sign(s).0, sign(s).1), (40, 24));
        }
    }
}
