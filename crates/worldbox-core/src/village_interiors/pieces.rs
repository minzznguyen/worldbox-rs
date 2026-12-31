//! Set pieces for the town's own buildings: the big, particular things that make each place what
//! it is (shelves of whatever it sells, the bank's columns, the inn's staircase, a car up on a
//! lift), as against the plain furniture in `furniture`.

use super::canvas::{shade, tile_hash, FloorStyle, HiResRoom, RoomPalette};
use super::furniture::OUT;
use super::rooms_casino::glow;
use super::rooms_ruins::stroke;
use crate::world::CellState;

pub(super) type Rgba = [u8; 4];

pub(super) const WHITE: Rgba = [250, 246, 236, 255];
pub(super) const CREAM: Rgba = [240, 228, 200, 255];
pub(super) const GOLD: Rgba = [232, 186, 74, 255];
pub(super) const GOLD_DK: Rgba = [160, 116, 40, 255];
pub(super) const RED: Rgba = [186, 48, 48, 255];
pub(super) const BLUE: Rgba = [54, 98, 166, 255];
pub(super) const GREEN: Rgba = [66, 134, 72, 255];
pub(super) const OAK: Rgba = [172, 118, 68, 255];
pub(super) const WALNUT: Rgba = [112, 70, 42, 255];
pub(super) const STEEL: Rgba = [172, 180, 190, 255];
pub(super) const DARK: Rgba = [44, 38, 40, 255];
pub(super) const PINK: Rgba = [232, 128, 160, 255];
pub(super) const LEAF: Rgba = [64, 134, 62, 255];
/// Sunlight on the floor.
pub(super) const SUN: Rgba = [255, 226, 150, 255];

const BRIGHTS: [Rgba; 7] = [
    [204, 62, 52, 255],
    [236, 178, 60, 255],
    [70, 140, 84, 255],
    [60, 108, 176, 255],
    [150, 88, 164, 255],
    [226, 122, 56, 255],
    [240, 230, 206, 255],
];

// ---------------------------------------------------------------------------
// Walls, floors and signs
// ---------------------------------------------------------------------------

pub(super) fn walls(plaster: Rgba, dado: Rgba, trim: Rgba, mat: Rgba) -> RoomPalette {
    RoomPalette {
        outline: OUT,
        wall_top: shade(dado, 20),
        plaster,
        plaster_hi: shade(plaster, 14),
        wainscot_top: shade(dado, 40),
        wainscot_mid: dado,
        wainscot_dk: shade(dado, -28),
        trim,
        mat_main: mat,
        mat_trim: trim,
    }
}

pub(super) fn boards(a: Rgba) -> FloorStyle {
    FloorStyle::Hardwood { a, b: shade(a, -11), grain: shade(a, -36) }
}
pub(super) fn deck(a: Rgba) -> FloorStyle {
    FloorStyle::DeckPlanks { a, b: shade(a, -12), seam: shade(a, -46) }
}
pub(super) fn tiles(a: Rgba, b: Rgba) -> FloorStyle {
    FloorStyle::CheckeredTile { a, b, grout: shade(b, -22) }
}
pub(super) fn slabs(a: Rgba) -> FloorStyle {
    FloorStyle::StoneTile { base: a, hi: shade(a, 16), lo: shade(a, -14), grout: shade(a, -36) }
}
pub(super) fn carpet(a: Rgba, accent: Rgba) -> FloorStyle {
    FloorStyle::Carpet { main: a, pattern: shade(a, 14), accent }
}

pub(super) fn wide(s: &str, k: isize) -> isize {
    crate::village::sign_dots(s).1 * k
}

/// Lettering, `k` pixels to the dot, centred on `cx`.
pub(super) fn words(r: &mut HiResRoom, cx: isize, y: isize, s: &str, k: isize, col: Rgba) {
    if !r.render_pixels {
        return;
    }
    let (dots, w) = crate::village::sign_dots(s);
    for (dx, dy) in dots {
        r.rect_px(cx - w * k / 2 + dx * k, y + dy * k, k, k, col);
    }
}

/// A painted board with words on it, its top at `y`.
pub(super) fn sign(r: &mut HiResRoom, cx: isize, y: isize, s: &str, k: isize, back: Rgba, trim: Rgba, ink: Rgba) {
    let (w, h) = (wide(s, k) + 14, 5 * k + 10);
    let x = cx - w / 2;
    r.tint_rect_px(x + 2, y + 3, w, h, [14, 8, 6, 80]);
    r.round_rect_px(x, y, w, h, 2, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, trim);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, back);
    r.hline_px(x + 3, x + w - 4, y + 3, shade(back, 18));
    words(r, cx + 1, y + 6, s, k, shade(back, -34));
    words(r, cx, y + 5, s, k, ink);
}

/// A window in the back wall with daylight in it, letting some onto the floor.
pub(super) fn window(r: &mut HiResRoom, tx: isize, ty: isize, w: isize, frame: Rgba) {
    r.north_window(tx, ty, w, [214, 240, 255, 255], [150, 204, 242, 255], frame, OUT, [255, 236, 180, 40]);
}

#[derive(Clone, Copy)]
pub(super) enum Art {
    Hills,
    Sea,
    Person(Rgba),
    Heart,
    Blots(usize),
    Redwoods,
}

/// A framed picture, on the wall or stood somewhere.
pub(super) fn picture(r: &mut HiResRoom, x: isize, y: isize, w: isize, h: isize, frame: Rgba, art: Art) {
    if !r.render_pixels {
        return;
    }
    r.tint_rect_px(x + 2, y + 2, w, h, [14, 8, 6, 90]);
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, frame);
    r.hline_px(x + 1, x + w - 2, y + 1, shade(frame, 40));
    let (ix, iy, iw, ih) = (x + 3, y + 3, w - 6, h - 6);
    let sky = [168, 210, 232, 255];
    match art {
        Art::Hills | Art::Redwoods | Art::Sea => {
            r.rect_px(ix, iy, iw, ih, if matches!(art, Art::Sea) { [246, 202, 150, 255] } else { sky });
            for k in 0..iw {
                let u = k as f32 / iw as f32;
                let hill = ((u * 6.0).sin() * 0.14 + 0.5) * ih as f32;
                match art {
                    Art::Sea => {
                        r.vline_px(ix + k, iy + ih / 2, iy + ih - 1, [58, 116, 156, 255]);
                        if k % 5 < 2 {
                            r.set_px(ix + k, iy + ih / 2 + 2 + k % 3, WHITE);
                        }
                    }
                    Art::Redwoods => {
                        r.vline_px(ix + k, iy + ih * 3 / 4, iy + ih - 1, [96, 128, 70, 255]);
                        if k % 6 < 2 {
                            r.vline_px(ix + k, iy + (k * 7) % 4, iy + ih - 2, [136, 74, 48, 255]);
                        } else if k % 6 == 3 {
                            r.vline_px(ix + k, iy + 1, iy + ih / 2, [50, 100, 62, 255]);
                        }
                    }
                    _ => {
                        r.vline_px(ix + k, iy + ih - 1 - hill as isize, iy + ih - 1, [92, 148, 80, 255]);
                        r.vline_px(ix + k, iy + ih * 4 / 5, iy + ih - 1, [214, 180, 90, 255]);
                    }
                }
            }
            if !matches!(art, Art::Redwoods) {
                r.ellipse_px((ix + iw * 3 / 4) as f32, (iy + ih / 4) as f32, 2.4, 2.4, [255, 240, 170, 255]);
            }
        }
        Art::Person(coat) => {
            r.rect_px(ix, iy, iw, ih, [74, 58, 50, 255]);
            let cx = (ix + iw / 2) as f32;
            r.ellipse_px(cx, (iy + ih) as f32, iw as f32 * 0.4, ih as f32 * 0.42, coat);
            r.rect_px(ix, iy + ih, iw, 3, frame);
            r.ellipse_px(cx, iy as f32 + ih as f32 * 0.38, iw as f32 * 0.2, ih as f32 * 0.22, [232, 186, 148, 255]);
            r.ellipse_px(cx, iy as f32 + ih as f32 * 0.22, iw as f32 * 0.22, ih as f32 * 0.13, [92, 62, 44, 255]);
            r.rect_px(x, y + h - 1, w, 1, OUT);
            for dy in 0..3 {
                r.hline_px(x + 1, x + w - 2, y + h + dy - 4, frame);
            }
            r.tint_rect_px(x, y + h, w, 3, [14, 8, 6, 70]);
        }
        Art::Heart => {
            r.rect_px(ix, iy, iw, ih, [250, 214, 224, 255]);
            heart(r, (ix + iw / 2) as f32, (iy + ih / 2) as f32, ih as f32 * 0.36, RED);
        }
        Art::Blots(seed) => {
            r.rect_px(ix, iy, iw, ih, WHITE);
            for k in 0..7usize {
                let n = tile_hash(seed + k, seed * 3 + 1);
                let (bx, by) = ((n % iw.max(1) as usize) as isize, ((n >> 6) % ih.max(1) as usize) as isize);
                let (bw, bh) = ((3 + n % 5) as isize, (2 + (n >> 4) % 4) as isize);
                r.rect_px(ix + bx.min(iw - bw), iy + by.min(ih - bh), bw, bh, BRIGHTS[(n >> 8) % 6]);
            }
        }
    }
}

pub(super) fn heart(r: &mut HiResRoom, cx: f32, cy: f32, s: f32, col: Rgba) {
    r.ellipse_px(cx - s * 0.5, cy - s * 0.3, s * 0.58, s * 0.56, col);
    r.ellipse_px(cx + s * 0.5, cy - s * 0.3, s * 0.58, s * 0.56, col);
    let n = (s * 1.35) as isize;
    for k in 0..n {
        let half = (s * 1.02 * (1.0 - k as f32 / n as f32)) as isize;
        r.hline_px(cx as isize - half, cx as isize + half, cy as isize + k, col);
    }
}

/// A round clock on a wall, at ten past ten as all clocks in pictures are.
pub(super) fn clock(r: &mut HiResRoom, cx: isize, cy: isize, rad: f32, rim: Rgba) {
    let (x, y) = (cx as f32, cy as f32);
    r.ellipse_px(x, y, rad + 1.5, rad + 1.5, OUT);
    r.ellipse_px(x, y, rad, rad, rim);
    r.ellipse_px(x, y, rad - 2.0, rad - 2.0, WHITE);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        r.set_px((x + a.cos() * (rad - 3.4)) as isize, (y + a.sin() * (rad - 3.4)) as isize, DARK);
    }
    stroke(r, &[(x, y), (x - rad * 0.4, y - rad * 0.32)], 0.8, 0.8, DARK);
    stroke(r, &[(x, y), (x + rad * 0.52, y - rad * 0.4)], 0.8, 0.8, DARK);
}

/// Stained glass, tall and pointed, and its colours thrown on the floor below.
pub(super) fn stained_glass(r: &mut HiResRoom, cx: isize, y: isize, w: isize, h: isize, seed: usize) {
    if !r.render_pixels {
        return;
    }
    let half = w / 2;
    for dy in 0..h {
        let m = ((dy as f32 / (half as f32 * 1.4)).min(1.0)).sqrt() * half as f32;
        let m = m as isize;
        r.hline_px(cx - m - 2, cx + m + 2, y + dy, OUT);
        for dx in -m..=m {
            let lead = (dx + dy / 2 + 60) % 7 == 0 || (dx - dy / 2 + 400) % 9 == 0;
            let n = tile_hash(((dx + 60) / 7) as usize + seed, (dy / 7) as usize + seed * 5);
            r.set_px(cx + dx, y + dy, if lead { DARK } else { shade(BRIGHTS[n % 6], 28) });
        }
    }
    r.rect_px(cx - half - 3, y + h, w + 6, 3, OUT);
    r.ellipse_px(cx as f32, (y + h * 2 / 5) as f32, 4.0, 4.0, [255, 240, 170, 255]);
    for k in 0..5isize {
        let col = shade(BRIGHTS[(k as usize + seed) % 6], 40);
        glow(r, cx - half + k * w / 4, y + h + 44 + (k % 2) * 14, 11, 26, col, 0.38);
    }
}

/// A row of little flags on a string.
pub(super) fn pennants(r: &mut HiResRoom, x0: isize, x1: isize, y: isize, cols: &[Rgba]) {
    r.hanging(|r| {
        if !r.render_pixels {
            return;
        }
        let mut n = 0;
        let mut x = x0;
        while x + 12 <= x1 {
            let sag = (((x - x0) % 96 - 48).abs() / 9) * -1 + 5;
            r.hline_px(x, x + 13, y + sag, DARK);
            let c = cols[n % cols.len()];
            for k in 0..10 {
                r.hline_px(x + 1 + k / 2, x + 11 - k / 2, y + sag + 1 + k, if k < 2 { shade(c, 26) } else { c });
            }
            n += 1;
            x += 14;
        }
    });
}

/// Bulbs strung along, lit.
pub(super) fn string_lights(r: &mut HiResRoom, x0: isize, x1: isize, y: isize) {
    r.hanging(|r| {
        if !r.render_pixels {
            return;
        }
        for x in x0..x1 {
            let sag = 6 - (((x - x0) % 80 - 40).pow(2) / 270);
            r.set_px(x, y + sag, DARK);
            if (x - x0) % 16 == 8 {
                glow(r, x, y + sag + 4, 12, 12, SUN, 0.5);
                r.rect_px(x - 1, y + sag + 1, 3, 4, [255, 240, 170, 255]);
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Shelves, and what's on them
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Goods {
    Books,
    Jars,
    Tins,
    Bottles,
    Toys,
    Boots,
    Vases,
    Tools,
    Files,
    Cloth,
    Bread,
    Trophies,
    Plants,
    Paint,
    Boxes,
    Curios,
}

/// One thing standing on a shelf at `(x, y)` (its foot), no taller than 9; returns how wide it is.
fn thing(r: &mut HiResRoom, x: isize, y: isize, what: Goods, n: usize) -> isize {
    let c = BRIGHTS[n % 7];
    let h = (n >> 4) % 3;
    match what {
        Goods::Books => {
            let tall = 6 + h as isize;
            r.rect_px(x, y - tall, 3, tall, c);
            r.vline_px(x, y - tall, y - 1, shade(c, 24));
            r.set_px(x + 1, y - tall + 2, WHITE);
            3 + (n % 11 == 0) as isize * 3
        }
        Goods::Jars => {
            r.rect_px(x, y - 8, 6, 8, [210, 230, 232, 255]);
            r.rect_px(x + 1, y - 6, 4, 5, c);
            r.rect_px(x, y - 9, 6, 2, GOLD_DK);
            7
        }
        Goods::Tins => {
            for k in 0..(1 + (h > 0) as isize) {
                r.rect_px(x, y - 4 - k * 5, 5, 4, c);
                r.hline_px(x, x + 4, y - 4 - k * 5, STEEL);
                r.rect_px(x + 1, y - 3 - k * 5, 3, 1, WHITE);
            }
            6
        }
        Goods::Bottles => {
            let g = [[70, 124, 74, 255], [142, 84, 40, 255], [190, 216, 220, 255], [120, 40, 52, 255], [214, 160, 62, 255]][n % 5];
            r.rect_px(x, y - 6, 4, 6, g);
            r.rect_px(x + 1, y - 9, 2, 3, shade(g, -14));
            r.rect_px(x, y - 4, 4, 2, WHITE);
            r.vline_px(x, y - 6, y - 5, shade(g, 50));
            5
        }
        Goods::Toys => {
            match n % 4 {
                0 => {
                    r.ellipse_px((x + 4) as f32, (y - 4) as f32, 4.0, 4.0, c);
                    r.rect_px(x + 2, y - 6, 2, 2, WHITE);
                }
                1 => {
                    r.rect_px(x, y - 6, 8, 4, c);
                    r.rect_px(x + 5, y - 9, 3, 3, shade(c, -30));
                    r.rect_px(x + 1, y - 2, 2, 2, DARK);
                    r.rect_px(x + 5, y - 2, 2, 2, DARK);
                }
                2 => {
                    let b = [168, 112, 66, 255];
                    r.ellipse_px((x + 4) as f32, (y - 3) as f32, 3.4, 3.0, b);
                    r.ellipse_px((x + 4) as f32, (y - 7) as f32, 2.8, 2.4, shade(b, 14));
                    r.set_px(x + 2, y - 9, b);
                    r.set_px(x + 6, y - 9, b);
                    r.set_px(x + 3, y - 7, DARK);
                    r.set_px(x + 5, y - 7, DARK);
                }
                _ => {
                    r.rect_px(x, y - 4, 4, 4, c);
                    r.rect_px(x + 4, y - 4, 4, 4, BRIGHTS[(n + 2) % 7]);
                    r.rect_px(x + 2, y - 8, 4, 4, BRIGHTS[(n + 4) % 7]);
                }
            }
            10
        }
        Goods::Boots => {
            let b = [[132, 82, 48, 255], [76, 56, 48, 255], [176, 124, 66, 255]][n % 3];
            for k in [0, 5] {
                r.rect_px(x + k, y - 8, 3, 7, b);
                r.rect_px(x + k, y - 3, 4, 3, shade(b, -14));
                r.hline_px(x + k, x + k + 3, y - 1, DARK);
            }
            11
        }
        Goods::Vases => {
            r.ellipse_px((x + 4) as f32, (y - 4) as f32, 3.6, 3.8, c);
            r.rect_px(x + 3, y - 9, 3, 3, c);
            r.rect_px(x + 2, y - 9, 5, 1, shade(c, 34));
            r.rect_px(x + 1, y - 4, 6, 1, WHITE);
            r.rect_px(x + 2, y - 6, 1, 3, shade(c, 50));
            9
        }
        Goods::Tools => {
            r.rect_px(x + 1, y - 6, 2, 6, [178, 122, 70, 255]);
            match n % 3 {
                0 => r.rect_px(x, y - 9, 5, 3, STEEL),
                1 => r.rect_px(x, y - 9, 3, 4, c),
                _ => {
                    r.rect_px(x + 1, y - 9, 2, 9, STEEL);
                    r.rect_px(x, y - 3, 4, 3, c);
                }
            }
            6
        }
        Goods::Files => {
            let b = [[214, 196, 150, 255], [150, 168, 190, 255], [196, 172, 124, 255]][n % 3];
            r.rect_px(x, y - 9, 5, 9, b);
            r.rect_px(x + 1, y - 7, 3, 3, WHITE);
            r.vline_px(x + 4, y - 9, y - 1, shade(b, -36));
            r.set_px(x + 2, y - 2, DARK);
            5 + (n % 9 == 0) as isize * 3
        }
        Goods::Cloth => {
            for k in 0..3isize {
                let c = BRIGHTS[(n + k as usize * 2) % 7];
                r.rect_px(x, y - 3 - k * 3, 12, 3, c);
                r.hline_px(x, x + 11, y - 3 - k * 3, shade(c, 26));
                r.vline_px(x + 11, y - 3 - k * 3, y - 1 - k * 3, shade(c, -34));
            }
            14
        }
        Goods::Bread => {
            let b = [[214, 152, 78, 255], [184, 116, 58, 255], [232, 180, 104, 255]][n % 3];
            if n % 4 == 0 {
                r.rect_px(x, y - 9, 2, 9, b);
                r.rect_px(x + 3, y - 8, 2, 8, shade(b, -14));
                return 7;
            }
            r.ellipse_px((x + 5) as f32, (y - 3) as f32, 5.0, 3.4, shade(b, -30));
            r.ellipse_px((x + 5) as f32, (y - 4) as f32, 4.6, 2.8, b);
            for k in [2, 5, 8] {
                r.set_px(x + k, y - 5, shade(b, 34));
            }
            12
        }
        Goods::Trophies => {
            r.rect_px(x + 1, y - 9, 6, 4, GOLD);
            r.rect_px(x, y - 8, 8, 1, GOLD);
            r.rect_px(x + 3, y - 5, 2, 3, GOLD_DK);
            r.rect_px(x + 2, y - 2, 4, 2, WALNUT);
            r.rect_px(x + 2, y - 9, 1, 3, WHITE);
            10
        }
        Goods::Plants => {
            r.rect_px(x + 1, y - 4, 6, 4, [190, 104, 66, 255]);
            r.ellipse_px((x + 4) as f32, (y - 6) as f32, 4.0, 3.0, shade(LEAF, (h as i16 - 1) * 16));
            if n % 2 == 0 {
                r.rect_px(x + 2, y - 8, 2, 2, c);
                r.rect_px(x + 5, y - 7, 2, 2, c);
            }
            10
        }
        Goods::Paint => {
            r.rect_px(x, y - 7, 7, 7, STEEL);
            r.rect_px(x, y - 5, 7, 4, c);
            r.hline_px(x + 1, x + 5, y - 8, c);
            r.vline_px(x, y - 7, y - 1, WHITE);
            8
        }
        Goods::Boxes => {
            let b = [198, 150, 94, 255];
            let w = 9 + (n % 4) as isize;
            let tall = 6 + h as isize;
            r.rect_px(x, y - tall, w, tall, shade(b, (n % 3) as i16 * 10 - 10));
            r.vline_px(x + w / 2, y - tall, y - 1, shade(b, 34));
            r.rect_px(x + 1, y - 3, 3, 2, WHITE);
            w + 1
        }
        Goods::Curios => match n % 6 {
            0 => {
                r.rect_px(x, y - 8, 8, 8, WALNUT);
                r.ellipse_px((x + 4) as f32, (y - 4) as f32, 2.8, 2.8, WHITE);
                r.set_px(x + 4, y - 5, DARK);
                10
            }
            1 => {
                r.ellipse_px((x + 4) as f32, (y - 5) as f32, 3.8, 3.8, [86, 150, 190, 255]);
                r.rect_px(x + 2, y - 7, 3, 2, GREEN);
                r.rect_px(x + 2, y - 1, 5, 1, GOLD_DK);
                10
            }
            2 => {
                r.rect_px(x + 2, y - 9, 1, 9, GOLD);
                r.rect_px(x, y - 7, 5, 1, GOLD);
                r.rect_px(x, y - 9, 1, 2, WHITE);
                r.rect_px(x + 4, y - 9, 1, 2, WHITE);
                r.rect_px(x + 1, y - 1, 3, 1, GOLD_DK);
                7
            }
            3 => {
                r.ellipse_px((x + 4) as f32, (y - 3) as f32, 4.0, 3.0, STEEL);
                r.rect_px(x + 8, y - 5, 2, 1, STEEL);
                r.rect_px(x + 3, y - 7, 2, 2, DARK);
                12
            }
            4 => {
                r.rect_px(x, y - 7, 11, 7, [150, 90, 52, 255]);
                r.rect_px(x + 1, y - 6, 5, 5, CREAM);
                r.rect_px(x + 7, y - 5, 3, 1, GOLD);
                r.rect_px(x + 7, y - 3, 3, 1, GOLD);
                13
            }
            _ => thing(r, x, y, Goods::Vases, n / 6),
        },
    }
}

/// A tall shelf of something, two tiles deep; its top stands well up the wall behind it.
pub(super) fn shelf(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, wood: Rgba, what: Goods, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16 + 1, ty * 16 - 14, tw * 16 - 2);
    r.tint_rect_px(x + 3, y + 45, w, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 46, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 44, wood);
    r.rect_px(x + 1, y + 1, w - 2, 4, shade(wood, 24));
    r.rect_px(x + 1, y + 41, w - 2, 4, shade(wood, -26));
    r.rect_px(x + 4, y + 6, w - 8, 35, shade(wood, -58));
    for row in 0..3isize {
        let foot = y + 17 + row * 12;
        let mut gx = x + 6 + (tile_hash(seed + row as usize, 9) % 4) as isize;
        let mut k = 0usize;
        while gx + 14 <= x + w - 2 {
            let n = tile_hash(k * 7 + seed * 13 + row as usize * 31, seed + k);
            gx += thing(r, gx, foot, what, n) + (n % 13 == 0) as isize * 4;
            k += 1;
        }
        r.rect_px(x + 3, foot, w - 6, 1, shade(wood, 26));
        r.rect_px(x + 3, foot + 1, w - 6, 1, shade(wood, -34));
    }
    for px in (x + 96..x + w - 20).step_by(96) {
        r.rect_px(px, y + 5, 3, 37, wood);
        r.vline_px(px, y + 5, y + 41, shade(wood, 24));
    }
}

/// A slanted stand of fruit and vegetables in crates.
pub(super) fn produce(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 - 6, tw * 16);
    r.tint_rect_px(x + 3, y + 37, w, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 38, OUT);
    let crops: [(Rgba, f32); 8] = [
        ([206, 50, 44, 255], 3.0),
        ([240, 150, 44, 255], 3.0),
        ([236, 206, 70, 255], 2.6),
        ([96, 160, 66, 255], 4.0),
        ([112, 56, 120, 255], 2.4),
        ([222, 116, 52, 255], 2.2),
        ([196, 156, 98, 255], 3.0),
        ([160, 196, 90, 255], 3.2),
    ];
    let n = (w / 32).max(1);
    for i in 0..n {
        for row in 0..2isize {
            let (cx, cy, cw) = (x + 1 + i * (w - 2) / n, y + 2 + row * 16, (w - 2) / n - 1);
            let (col, rad) = crops[(i as usize * 3 + row as usize * 5 + seed) % 8];
            r.rect_px(cx, cy, cw, 16, OAK);
            r.rect_px(cx + 1, cy + 1, cw - 2, 10, shade(col, -60));
            for k in 0..(cw / 5) * 3 {
                let (fx, fy) = (cx + 3 + (k % (cw / 5)) * 5 + (k / (cw / 5)) % 2 * 2, cy + 3 + k / (cw / 5) * 3);
                if fx + 2 < cx + cw {
                    r.ellipse_px(fx as f32, fy as f32, rad, rad * 0.9, shade(col, -26));
                    r.ellipse_px(fx as f32 - 0.4, fy as f32 - 0.5, rad * 0.75, rad * 0.65, shade(col, (tile_hash(k as usize, seed) % 24) as i16 - 6));
                    r.set_px(fx - 1, fy - 1, shade(col, 60));
                }
            }
            r.rect_px(cx, cy + 11, cw, 4, shade(OAK, 12));
            r.rect_px(cx + cw / 2 - 5, cy + 11, 10, 4, WHITE);
            r.rect_px(cx + cw / 2 - 3, cy + 12, 6, 1, DARK);
        }
    }
    r.rect_px(x + 1, y + 34, w - 2, 3, shade(OAK, -36));
}

// ---------------------------------------------------------------------------
// Tables, desks and beds
// ---------------------------------------------------------------------------

/// A wooden chair, seen from the front (`back` false) or from behind.
pub(super) fn chair(r: &mut HiResRoom, x: isize, y: isize, seat: Rgba, back: bool) {
    r.rect_px(x, y, 14, 16, OUT);
    r.rect_px(x + 1, y + 1, 12, 14, WALNUT);
    if back {
        r.rect_px(x + 2, y + 2, 10, 3, seat);
        r.rect_px(x + 1, y + 7, 12, 7, shade(WALNUT, 22));
        for k in [3, 6, 9] {
            r.rect_px(x + k, y + 8, 2, 6, shade(WALNUT, -20));
        }
    } else {
        r.rect_px(x + 2, y + 2, 10, 5, shade(WALNUT, 24));
        r.rect_px(x + 2, y + 8, 10, 5, seat);
        r.hline_px(x + 2, x + 11, y + 8, shade(seat, 28));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Laid {
    Dinner,
    Papers,
    Crafts,
    Coffee,
}

/// A long table with chairs down both sides: `tw` wide and 4 tiles from chair to chair.
pub(super) fn table(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, top: Rgba, seat: Rgba, laid: Laid) {
    r.mark_tiles(tx, ty, tw, 4, CellState::Occupied);
    let (x, y, w) = (tx * 16, ty * 16, tw * 16);
    let n = (w - 12) / 28;
    let at = |i: isize| x + (w - n * 28) / 2 + 7 + i * 28;
    for i in 0..n {
        r.seat("chair", at(i) + 7, y + 6);
        r.seat("chair", at(i) + 7, y + 52);
    }
    if !r.render_pixels {
        return;
    }
    for i in 0..n {
        chair(r, at(i), y + 2, seat, false);
    }
    r.tint_rect_px(x + 4, y + 48, w - 4, 7, [14, 8, 6, 80]);
    r.round_rect_px(x, y + 12, w, 38, 3, OUT);
    r.rect_px(x + 2, y + 14, w - 4, 27, top);
    r.hline_px(x + 2, x + w - 3, y + 14, shade(top, 24));
    r.rect_px(x + 2, y + 42, w - 4, 6, shade(top, -34));
    for i in 0..n {
        let cx = at(i) + 7;
        for (side, cy) in [(0usize, y + 20), (1, y + 34)] {
            let h = tile_hash(i as usize * 3 + tx as usize, side + ty as usize);
            let c = BRIGHTS[h % 6];
            match laid {
                Laid::Dinner => {
                    r.ellipse_px(cx as f32, cy as f32, 7.5, 4.6, shade(top, -40));
                    r.ellipse_px(cx as f32, cy as f32, 6.8, 4.0, WHITE);
                    r.ellipse_px(cx as f32, cy as f32, 4.0, 2.2, if h % 3 == 0 { [206, 214, 222, 255] } else { c });
                    r.vline_px(cx - 9, cy - 3, cy + 3, STEEL);
                    r.rect_px(cx + 9, cy - 4, 3, 5, [196, 226, 236, 255]);
                }
                Laid::Papers => {
                    r.rect_px(cx - 7, cy - 4, 9, 8, WHITE);
                    for k in 0..3 {
                        r.hline_px(cx - 5, cx, cy - 2 + k * 2, [160, 164, 172, 255]);
                    }
                    if h % 2 == 0 {
                        r.rect_px(cx + 4, cy - 3, 6, 6, c);
                        r.rect_px(cx + 5, cy - 2, 4, 1, WHITE);
                    }
                }
                Laid::Crafts => {
                    r.rect_px(cx - 6, cy - 4, 11, 8, WHITE);
                    r.ellipse_px(cx as f32, cy as f32, 2.6, 2.6, c);
                    r.rect_px(cx - 5, cy + 1, 4, 2, BRIGHTS[(h + 2) % 6]);
                    r.rect_px(cx + 8, cy - 2, 2, 5, BRIGHTS[(h + 3) % 6]);
                    r.rect_px(cx + 11, cy - 3, 2, 5, BRIGHTS[(h + 5) % 6]);
                }
                Laid::Coffee => {
                    r.ellipse_px(cx as f32, cy as f32, 4.6, 3.2, WHITE);
                    r.ellipse_px(cx as f32, cy as f32 - 1.0, 2.4, 1.8, [96, 58, 36, 255]);
                }
            }
        }
    }
    if laid == Laid::Dinner {
        let cx = x + w / 2;
        r.rect_px(cx - 1, y + 19, 3, 8, GOLD);
        r.rect_px(cx - 5, y + 20, 11, 2, GOLD);
        for k in [-5, 0, 5] {
            r.rect_px(cx + k, y + 15, 2, 5, WHITE);
            r.set_px(cx + k, y + 14, [255, 190, 70, 255]);
        }
    }
    for i in 0..n {
        chair(r, at(i), y + 48, seat, true);
    }
}

/// A round table with a chair at each side: five tiles by three.
pub(super) fn round_table(r: &mut HiResRoom, tx: isize, ty: isize, top: Rgba, seat: Rgba, laid: Laid) {
    r.mark_tiles(tx, ty, 5, 3, CellState::Occupied);
    for dx in [7, 73] {
        r.seat("chair", tx * 16 + dx, ty * 16 + 19);
    }
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = (tx * 16 + 40, ty * 16 + 24);
    chair(r, tx * 16, cy - 10, seat, false);
    chair(r, tx * 16 + 66, cy - 10, seat, false);
    r.ellipse_px((cx + 2) as f32, (cy + 9) as f32, 25.0, 14.0, shade(DARK, -10));
    r.ellipse_px(cx as f32, (cy + 3) as f32, 25.0, 17.0, OUT);
    r.ellipse_px(cx as f32, (cy + 2) as f32, 23.5, 15.5, shade(top, -36));
    r.ellipse_px(cx as f32, cy as f32 - 1.0, 23.5, 14.0, top);
    r.ellipse_px(cx as f32 - 3.0, cy as f32 - 4.0, 15.0, 7.0, shade(top, 12));
    let h = tile_hash(tx as usize, ty as usize);
    match laid {
        Laid::Papers | Laid::Crafts => {
            r.rect_px(cx - 14, cy - 7, 11, 9, WHITE);
            r.rect_px(cx + 3, cy - 4, 10, 7, BRIGHTS[h % 6]);
        }
        _ => {
            for (k, dx) in [-13isize, 13].into_iter().enumerate() {
                r.ellipse_px((cx + dx) as f32, cy as f32, 5.6, 3.8, WHITE);
                r.ellipse_px((cx + dx) as f32, cy as f32, 3.0, 2.0, if laid == Laid::Coffee { [96, 58, 36, 255] } else { BRIGHTS[(h + k) % 6] });
            }
            r.rect_px(cx - 2, cy - 9, 5, 8, [120, 170, 196, 255]);
            r.ellipse_px(cx as f32, (cy - 12) as f32, 5.0, 4.0, LEAF);
            r.rect_px(cx - 3, cy - 14, 2, 2, BRIGHTS[(h + 1) % 6]);
            r.rect_px(cx + 1, cy - 13, 2, 2, BRIGHTS[(h + 3) % 6]);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Desk {
    Computer,
    Lamp,
    Typewriter,
}

/// A big desk with a chair behind it, `tw` wide and three tiles with the chair.
pub(super) fn desk(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, wood: Rgba, seat: Rgba, on: Desk) {
    r.mark_tiles(tx, ty, tw, 3, CellState::Occupied);
    r.seat("desk chair", (tx * 2 + tw) * 8, ty * 16 + 5);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 + 14, tw * 16);
    let cx = x + w / 2;
    r.round_rect_px(cx - 11, y - 18, 22, 24, 4, OUT);
    r.round_rect_px(cx - 9, y - 16, 18, 20, 3, seat);
    r.rect_px(cx - 6, y - 14, 12, 3, shade(seat, 26));
    r.tint_rect_px(x + 3, y + 32, w, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 33, OUT);
    r.rect_px(x + 2, y + 2, w - 4, 14, wood);
    r.hline_px(x + 2, x + w - 3, y + 2, shade(wood, 30));
    r.rect_px(x + 2, y + 17, w - 4, 14, shade(wood, -24));
    for (dx, dw) in [(4, w / 3 - 4), (w - w / 3, w / 3 - 4)] {
        for k in 0..2 {
            r.rect_px(x + dx, y + 18 + k * 6, dw, 5, shade(wood, -10));
            r.rect_px(x + dx + dw / 2 - 2, y + 20 + k * 6, 4, 1, GOLD);
        }
    }
    r.rect_px(x + 6, y + 5, 12, 8, WHITE);
    r.rect_px(x + 8, y + 7, 7, 1, [150, 156, 166, 255]);
    r.rect_px(x + 8, y + 10, 5, 1, [150, 156, 166, 255]);
    r.rect_px(x + w - 12, y + 3, 5, 5, BRIGHTS[tx as usize % 6]);
    match on {
        Desk::Computer => {
            r.rect_px(cx - 10, y - 7, 20, 15, OUT);
            r.rect_px(cx - 8, y - 5, 16, 10, [92, 168, 214, 255]);
            r.rect_px(cx - 6, y - 3, 8, 1, WHITE);
            r.rect_px(cx - 6, y, 11, 1, WHITE);
            r.rect_px(cx - 7, y + 9, 14, 4, [210, 212, 216, 255]);
        }
        Desk::Lamp => {
            glow(r, x + w - 24, y + 4, 42, 24, SUN, 0.35);
            r.rect_px(x + w - 31, y - 6, 16, 6, OUT);
            r.rect_px(x + w - 30, y - 5, 14, 4, [44, 122, 84, 255]);
            r.rect_px(x + w - 24, y, 2, 6, GOLD);
            r.rect_px(x + w - 28, y + 6, 10, 3, GOLD_DK);
            r.rect_px(cx - 6, y + 4, 14, 10, [122, 40, 44, 255]);
            r.rect_px(cx - 5, y + 5, 6, 8, CREAM);
            r.rect_px(cx + 1, y + 5, 6, 8, WHITE);
        }
        Desk::Typewriter => {
            r.rect_px(cx - 10, y - 2, 20, 14, OUT);
            r.rect_px(cx - 8, y + 4, 16, 6, [70, 78, 84, 255]);
            r.rect_px(cx - 6, y - 7, 12, 9, WHITE);
            for k in 0..5 {
                r.rect_px(cx - 7 + k * 3, y + 7, 2, 2, CREAM);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Quilt {
    Stripes(Rgba, Rgba),
    Patchwork,
    Hearts(Rgba),
}

/// A proper double bed, five tiles by five; `canopy` hangs curtains round its head.
pub(super) fn bed(r: &mut HiResRoom, tx: isize, ty: isize, wood: Rgba, quilt: Quilt, canopy: Option<Rgba>) {
    r.mark_tiles(tx, ty, 5, 5, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16 - 6);
    r.tint_rect_px(x + 4, y + 82, 76, 7, [14, 8, 6, 90]);
    r.round_rect_px(x, y, 76, 84, 3, OUT);
    r.round_rect_px(x + 2, y + 2, 72, 20, 3, wood);
    r.rect_px(x + 6, y + 6, 64, 8, shade(wood, -22));
    r.hline_px(x + 4, x + 71, y + 3, shade(wood, 34));
    for px in [x + 7, x + 40] {
        r.round_rect_px(px, y + 16, 29, 15, 4, shade(WHITE, -26));
        r.round_rect_px(px + 1, y + 16, 27, 12, 4, WHITE);
    }
    // (The bedclothes go over whoever's in it.)
    r.covering(ty + 4, |r| bedclothes(r, x, y, quilt));
    r.rect_px(x + 2, y + 76, 72, 6, wood);
    r.hline_px(x + 2, x + 73, y + 76, shade(wood, 30));
    if let Some(c) = canopy {
        r.rect_px(x - 4, y - 14, 84, 14, OUT);
        for k in 0..82isize {
            let f = ((k % 12) - 6).abs() as i16 * 6 - 18;
            r.vline_px(x - 3 + k, y - 13, y - 3 - (k / 6) % 2 * 2, shade(c, f));
        }
        r.rect_px(x - 3, y - 13, 82, 2, GOLD);
        for (px, dir) in [(x - 4, 1isize), (x + 69, -1)] {
            r.rect_px(px, y, 11, 54, OUT);
            for k in 0..9isize {
                r.vline_px(px + 1 + k, y, y + 52, shade(c, ((k * dir).rem_euclid(5)) as i16 * 9 - 18));
            }
            r.rect_px(px, y + 26, 11, 3, GOLD);
        }
    }
}

fn bedclothes(r: &mut HiResRoom, x: isize, y: isize, quilt: Quilt) {
    r.rect_px(x + 3, y + 30, 70, 46, shade(WHITE, -12));
    for dy in 0..42isize {
        for dx in 0..70isize {
            let c = match quilt {
                Quilt::Stripes(a, b) => if dy % 12 < 3 { b } else { a },
                Quilt::Patchwork => {
                    let c = BRIGHTS[tile_hash((dx / 10) as usize + 3, (dy / 10) as usize + 1) % 7];
                    if dx % 10 == 0 || dy % 10 == 0 { shade(c, -34) } else if (dx % 10 + dy % 10) == 9 { shade(c, 30) } else { c }
                }
                Quilt::Hearts(a) => a,
            };
            r.set_px(x + 3 + dx, y + 34 + dy, if dy > 38 || dx > 67 { shade(c, -26) } else { c });
        }
    }
    if let Quilt::Hearts(a) = quilt {
        for (k, (dx, dy)) in [(14, 10), (38, 10), (60, 10), (26, 24), (50, 24)].into_iter().enumerate() {
            heart(r, (x + dx) as f32, (y + 36 + dy) as f32, 5.0, if k % 2 == 0 { WHITE } else { shade(a, -44) });
        }
    }
    r.rect_px(x + 3, y + 30, 70, 6, WHITE);
}

/// A run of kitchen along the wall: cupboards, a sink, a stove and what's on top. `tw` >= 8.
pub(super) fn kitchen(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, cupboards: Rgba, top: Rgba) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 - 4, tw * 16);
    r.tint_rect_px(x + 3, y + 36, w, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 37, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 14, top);
    r.hline_px(x + 1, x + w - 2, y + 1, shade(top, 22));
    r.rect_px(x + 1, y + 16, w - 2, 20, cupboards);
    for cx in (x + 3..x + w - 18).step_by(24) {
        r.stroke_rect_px(cx, y + 18, 21, 15, shade(cupboards, -34));
        r.hline_px(cx + 1, cx + 19, y + 19, shade(cupboards, 24));
        r.rect_px(cx + 16, y + 24, 2, 4, GOLD);
    }
    // The sink, a third of the way along
    let sx = x + w / 4;
    r.rect_px(sx, y + 3, 28, 11, [120, 130, 140, 255]);
    r.rect_px(sx + 2, y + 5, 24, 8, [176, 210, 224, 255]);
    r.rect_px(sx + 12, y - 5, 3, 9, STEEL);
    r.rect_px(sx + 12, y - 5, 7, 2, STEEL);
    // The stove
    let vx = x + w * 3 / 5;
    r.rect_px(vx, y - 1, 40, 37, OUT);
    r.rect_px(vx + 1, y, 38, 35, [226, 228, 230, 255]);
    r.rect_px(vx + 1, y, 38, 14, [58, 60, 66, 255]);
    for (dx, dy) in [(10, 4), (28, 4), (10, 10), (28, 10)] {
        r.ellipse_px((vx + dx) as f32, (y + dy) as f32, 5.0, 2.6, [30, 30, 34, 255]);
        r.ellipse_px((vx + dx) as f32, (y + dy) as f32, 3.0, 1.4, [232, 104, 48, 255]);
    }
    r.rect_px(vx + 5, y + 20, 30, 12, OUT);
    r.rect_px(vx + 7, y + 22, 26, 8, [250, 176, 80, 255]);
    r.rect_px(vx + 5, y + 16, 30, 2, STEEL);
    // A kettle and a pan
    r.ellipse_px((vx + 28) as f32, (y - 3) as f32, 7.0, 5.0, OUT);
    r.ellipse_px((vx + 28) as f32, (y - 3) as f32, 6.0, 4.0, RED);
    r.rect_px(vx + 26, y - 10, 5, 2, DARK);
    r.ellipse_px((vx + 10) as f32, (y + 3) as f32, 6.0, 3.4, [80, 84, 92, 255]);
    r.ellipse_px((vx + 10) as f32, (y + 2) as f32, 4.6, 2.4, [240, 200, 96, 255]);
    // Jars, a board and a loaf
    for k in 0..3 {
        thing(r, x + 6 + k * 8, y + 7, Goods::Jars, k as usize * 5 + 1);
    }
    let bx = x + w - 30;
    r.rect_px(bx, y + 4, 24, 9, [206, 156, 96, 255]);
    r.ellipse_px((bx + 9) as f32, (y + 6) as f32, 7.0, 4.0, [190, 124, 62, 255]);
    r.ellipse_px((bx + 8) as f32, (y + 5) as f32, 5.0, 2.4, [222, 160, 88, 255]);
    r.rect_px(bx + 18, y + 5, 2, 7, STEEL);
}

/// A tall fridge, two tiles by two, with notes on it.
pub(super) fn icebox(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    let (x, y) = (tx * 16, ty * 16 - 24);
    r.tint_rect_px(x + 3, y + 54, 32, 6, [14, 8, 6, 80]);
    r.round_rect_px(x, y, 32, 56, 4, OUT);
    r.round_rect_px(x + 2, y + 2, 28, 52, 3, col);
    r.vline_px(x + 4, y + 5, y + 50, shade(col, 26));
    r.rect_px(x + 2, y + 20, 28, 2, shade(col, -50));
    r.rect_px(x + 25, y + 11, 2, 7, STEEL);
    r.rect_px(x + 25, y + 25, 2, 10, STEEL);
    r.rect_px(x + 8, y + 26, 8, 9, WHITE);
    r.rect_px(x + 10, y + 28, 4, 4, RED);
    r.rect_px(x + 13, y + 38, 7, 6, [250, 226, 120, 255]);
}

// ---------------------------------------------------------------------------
// Grand things
// ---------------------------------------------------------------------------

/// A marble column, two tiles wide, standing on the tile row `ty` and reaching up out of sight.
pub(super) fn column(r: &mut HiResRoom, tx: isize, ty: isize, stone: Rgba, cap: Rgba) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 + 15);
    r.tint_rect_px(x + 6, y - 3, 34, 9, [14, 10, 10, 70]);
    r.rect_px(x, y - 7, 32, 8, OUT);
    r.rect_px(x + 1, y - 6, 30, 6, stone);
    r.rect_px(x + 3, y - 11, 26, 5, OUT);
    r.rect_px(x + 4, y - 10, 24, 4, cap);
    r.rect_px(x + 5, y - 70, 22, 60, OUT);
    for k in 0..20isize {
        let s = [14, 26, 6, -4, 12, 18, 0, -10, 6, 10, -4, -14, 0, 2, -12, -22, -10, -18, -30, -36][k as usize];
        r.vline_px(x + 6 + k, y - 69, y - 11, shade(stone, s));
    }
    r.rect_px(x + 1, y - 80, 30, 11, OUT);
    r.rect_px(x + 2, y - 79, 28, 4, cap);
    r.rect_px(x + 4, y - 75, 24, 5, shade(cap, -24));
    for px in [x + 2, x + 24] {
        r.ellipse_px((px + 3) as f32, (y - 73) as f32, 3.4, 3.4, cap);
        r.ellipse_px((px + 3) as f32, (y - 73) as f32, 1.4, 1.4, shade(cap, -50));
    }
}

/// A wide flight of stairs going up the page, with a runner; nobody can climb it.
pub(super) fn staircase(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize, tread: Rgba, runner: Rgba) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
    r.rect_px(x, y, w, h, OUT);
    let n = h / 8;
    for k in 0..n {
        let sy = y + h - (k + 1) * 8;
        let c = shade(tread, 10 - (k * 34 / n) as i16);
        r.rect_px(x + 6, sy, w - 12, 5, c);
        r.hline_px(x + 6, x + w - 7, sy, shade(c, 24));
        r.rect_px(x + 6, sy + 5, w - 12, 3, shade(c, -42));
        let rc = shade(runner, 6 - (k * 30 / n) as i16);
        r.rect_px(x + w / 4, sy, w / 2, 5, rc);
        r.rect_px(x + w / 4, sy + 5, w / 2, 3, shade(rc, -30));
        r.rect_px(x + w / 4, sy, 2, 8, GOLD);
        r.rect_px(x + w * 3 / 4 - 2, sy, 2, 8, GOLD);
    }
    for (rx, inner) in [(x, x + 5), (x + w - 8, x + w - 9)] {
        r.rect_px(rx, y - 8, 8, h + 8, OUT);
        r.rect_px(rx + 1, y - 7, 6, h + 6, shade(tread, -10));
        r.vline_px(rx + 2, y - 7, y + h - 2, shade(tread, 34));
        r.vline_px(inner, y, y + h - 1, OUT);
        r.round_rect_px(rx - 2, y + h - 18, 12, 20, 2, OUT);
        r.rect_px(rx, y + h - 16, 8, 16, tread);
        r.ellipse_px((rx + 4) as f32, (y + h - 20) as f32, 5.0, 5.0, OUT);
        r.ellipse_px((rx + 4) as f32, (y + h - 20) as f32, 4.0, 4.0, GOLD);
    }
}

/// A statue on a plinth: three tiles by two.
pub(super) fn statue(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba, cap: &str) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = (tx * 16 + 24, ty * 16 + 30);
    r.tint_rect_px(cx - 18, y - 2, 46, 8, [14, 10, 10, 80]);
    r.rect_px(cx - 23, y - 18, 46, 19, OUT);
    r.rect_px(cx - 22, y - 17, 44, 17, [206, 200, 190, 255]);
    r.rect_px(cx - 22, y - 17, 44, 3, WHITE);
    r.rect_px(cx - 18, y - 12, 36, 9, GOLD_DK);
    words(r, cx, y - 10, cap, 1, [255, 240, 190, 255]);
    let f = |r: &mut HiResRoom, grow: f32, c: Rgba| {
        let (x, y) = (cx as f32, y as f32);
        r.ellipse_px(x, y - 24.0, 10.0 + grow, 8.0 + grow, c);
        r.ellipse_px(x, y - 38.0, 9.0 + grow, 13.0 + grow, c);
        r.ellipse_px(x, y - 56.0, 6.0 + grow, 7.0 + grow, c);
        stroke(r, &[(x + 6.0, y - 44.0), (x + 15.0, y - 52.0), (x + 15.0, y - 66.0)], 2.6 + grow, 2.2 + grow, c);
        stroke(r, &[(x - 7.0, y - 44.0), (x - 12.0, y - 34.0), (x - 8.0, y - 28.0)], 2.6 + grow, 2.2 + grow, c);
    };
    f(r, 1.4, OUT);
    f(r, 0.0, col);
    r.ellipse_px(cx as f32 - 3.0, y as f32 - 41.0, 3.0, 8.0, shade(col, 34));
    r.ellipse_px(cx as f32 - 2.0, y as f32 - 58.0, 2.4, 3.0, shade(col, 40));
}

/// A fountain with a basin of water: seven tiles by five.
pub(super) fn fountain(r: &mut HiResRoom, tx: isize, ty: isize, stone: Rgba) {
    r.mark_tiles(tx, ty, 7, 5, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = ((tx * 16 + 56) as f32, (ty * 16 + 44) as f32);
    r.ellipse_px(cx + 4.0, cy + 9.0, 57.0, 36.0, [70, 64, 60, 255]);
    r.ellipse_px(cx, cy + 4.0, 56.0, 36.0, OUT);
    r.ellipse_px(cx, cy + 3.0, 54.0, 34.0, shade(stone, -40));
    r.ellipse_px(cx, cy - 2.0, 54.0, 33.0, stone);
    r.ellipse_px(cx, cy - 1.0, 46.0, 26.0, shade(stone, -60));
    r.ellipse_px(cx, cy, 45.0, 25.0, [66, 146, 196, 255]);
    for k in 0..26usize {
        let h = tile_hash(k, 77);
        let a = (h % 360) as f32;
        let d = 14.0 + (h >> 9) as f32 % 26.0;
        let (px, py) = (cx + a.cos() * d, cy + a.sin() * d * 0.56);
        r.hline_px(px as isize - 3, px as isize + 3, py as isize, [150, 214, 240, 255]);
    }
    for (rad, up) in [(18.0f32, 20.0f32), (10.0, 40.0)] {
        r.rect_px(cx as isize - 4, (cy - up) as isize, 8, 22, OUT);
        r.rect_px(cx as isize - 3, (cy - up) as isize, 6, 21, shade(stone, -14));
        r.ellipse_px(cx, cy - up, rad + 1.4, rad * 0.42 + 1.4, OUT);
        r.ellipse_px(cx, cy - up, rad, rad * 0.42, stone);
        r.ellipse_px(cx, cy - up - 0.6, rad - 3.0, rad * 0.42 - 2.0, [150, 214, 240, 255]);
        for s in [-1.0f32, 1.0] {
            for k in 0..14 {
                let t = k as f32 / 13.0;
                let (px, py) = (cx + s * (rad - 1.0 + t * 5.0), cy - up + t * t * 19.0);
                r.rect_px(px as isize, py as isize, 2, 2, if k % 3 == 0 { WHITE } else { [178, 226, 246, 255] });
            }
        }
    }
    for k in 0..10isize {
        r.set_px(cx as isize + (k % 3) - 1, cy as isize - 44 - k, WHITE);
    }
}

/// A standing globe in a brass ring.
pub(super) fn globe(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    let (cx, cy) = ((tx * 16 + 16) as f32, (ty * 16 + 8) as f32);
    r.tint_rect_px(cx as isize - 10, cy as isize + 21, 26, 5, [14, 8, 6, 80]);
    stroke(r, &[(cx, cy + 12.0), (cx, cy + 20.0)], 2.4, 2.4, WALNUT);
    r.rect_px(cx as isize - 9, cy as isize + 19, 18, 4, OUT);
    r.rect_px(cx as isize - 8, cy as isize + 20, 16, 2, WALNUT);
    r.ellipse_px(cx, cy, 16.0, 16.0, OUT);
    r.ellipse_px(cx, cy, 15.0, 15.0, GOLD_DK);
    r.ellipse_px(cx, cy, 13.0, 13.0, [76, 142, 190, 255]);
    r.ellipse_px(cx - 5.0, cy - 4.0, 5.0, 4.0, [106, 162, 88, 255]);
    r.ellipse_px(cx - 3.0, cy + 5.0, 3.0, 4.0, [106, 162, 88, 255]);
    r.ellipse_px(cx + 6.0, cy - 1.0, 4.0, 6.0, [196, 176, 100, 255]);
    r.ellipse_px(cx - 6.0, cy - 7.0, 3.0, 2.0, [200, 232, 244, 255]);
}

/// A potted palm as tall as a person, on one tile.
pub(super) fn palm(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = ((tx * 16 + 8) as f32, (ty * 16 + 14) as f32);
    r.ellipse_px(cx + 2.0, y + 1.0, 10.0, 3.0, shade(DARK, 10));
    for k in 0..9 {
        let a = -std::f32::consts::PI * (0.06 + k as f32 / 9.0 * 0.95);
        let (ex, ey) = (cx + a.cos() * 18.0, y - 24.0 + a.sin() * 20.0 + (a.cos().abs() * 9.0));
        stroke(r, &[(cx, y - 16.0), (cx + a.cos() * 9.0, y - 27.0 + a.sin() * 12.0), (ex, ey)], 3.2, 1.8, OUT);
        stroke(r, &[(cx, y - 16.0), (cx + a.cos() * 9.0, y - 27.0 + a.sin() * 12.0), (ex, ey)], 2.2, 0.8, shade(LEAF, (k as i16 % 3) * 18 - 12));
    }
    r.rect_px(cx as isize - 8, y as isize - 15, 16, 16, OUT);
    r.rect_px(cx as isize - 7, y as isize - 14, 14, 14, [186, 98, 62, 255]);
    r.rect_px(cx as isize - 7, y as isize - 14, 14, 3, [224, 134, 92, 255]);
    r.rect_px(cx as isize - 7, y as isize - 9, 14, 2, CREAM);
}

/// A tree growing in the ground, its crown `s` across (its foot is one tile).
pub(super) fn tree(r: &mut HiResRoom, tx: isize, ty: isize, s: f32, leaves: Rgba) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = ((tx * 16 + 8) as f32, (ty * 16 + 13) as f32);
    for k in 0..6 {
        glow(r, cx as isize + 4, y as isize, (s * 0.8) as isize - k, 9, [20, 40, 24, 255], 0.1);
    }
    r.rect_px(cx as isize - 5, (y - s * 0.5) as isize, 10, (s * 0.5) as isize + 2, OUT);
    r.rect_px(cx as isize - 4, (y - s * 0.5) as isize, 8, (s * 0.5) as isize + 1, [128, 82, 52, 255]);
    r.vline_px(cx as isize - 2, (y - s * 0.5) as isize, y as isize, [164, 110, 72, 255]);
    let top = y - s * 0.95;
    let puffs = [(0.0f32, 0.0f32, 0.62f32), (-0.42, 0.16, 0.42), (0.42, 0.18, 0.42), (-0.2, -0.3, 0.42), (0.24, -0.28, 0.4)];
    for (g, c) in [(2.0, OUT), (0.0, shade(leaves, -20))] {
        for (dx, dy, k) in puffs {
            r.ellipse_px(cx + dx * s, top + dy * s, s * k + g, s * k * 0.86 + g, c);
        }
    }
    for (dx, dy, k) in puffs {
        r.ellipse_px(cx + dx * s - s * 0.06, top + dy * s - s * 0.08, s * k * 0.8, s * k * 0.64, leaves);
        r.ellipse_px(cx + dx * s - s * 0.12, top + dy * s - s * 0.17, s * k * 0.48, s * k * 0.34, shade(leaves, 24));
    }
    for k in 0..(s as usize) {
        let h = tile_hash(k + tx as usize, ty as usize * 3);
        let (dx, dy) = ((h % 100) as f32 / 50.0 - 1.0, ((h >> 7) % 100) as f32 / 50.0 - 1.0);
        if dx * dx + dy * dy < 0.8 {
            r.rect_px((cx + dx * s * 0.8) as isize, (top + dy * s * 0.62) as isize, 2, 1, shade(leaves, if k % 2 == 0 { 44 } else { -36 }));
        }
    }
}

/// A clipped hedge.
pub(super) fn hedge(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = (tx * 16, ty * 16 - 8, tw * 16, th * 16 + 6);
    r.tint_rect_px(x + 4, y + h, w, 6, [14, 24, 12, 90]);
    r.round_rect_px(x, y, w, h, 5, [26, 56, 34, 255]);
    r.round_rect_px(x + 1, y + 1, w - 2, h - 10, 4, [70, 138, 66, 255]);
    r.rect_px(x + 2, y + h - 10, w - 4, 8, [46, 98, 52, 255]);
    for k in 0..(w * h / 26) as usize {
        let n = tile_hash(k + tx as usize * 7, ty as usize + k / 5);
        let (dx, dy) = ((n % (w - 6) as usize) as isize + 3, ((n >> 9) % (h - 6) as usize) as isize + 3);
        r.rect_px(x + dx, y + dy, 2, 1, if n % 3 == 0 { [108, 176, 88, 255] } else { [52, 110, 56, 255] });
    }
}

/// A bed of flowers with a low edge round it.
pub(super) fn flowerbed(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, th: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
    r.round_rect_px(x, y, w, h, 5, OUT);
    r.round_rect_px(x + 1, y + 1, w - 2, h - 2, 5, [178, 168, 152, 255]);
    r.round_rect_px(x + 4, y + 4, w - 8, h - 8, 4, [98, 66, 44, 255]);
    let mut k = 0usize;
    for fy in (y + 6..y + h - 5).step_by(7) {
        for fx in (x + 7..x + w - 6).step_by(8) {
            let n = tile_hash(k + seed * 11, seed + k / 3);
            let (px, py) = (fx + (n % 3) as isize - 1, fy + ((n >> 3) % 3) as isize - 1);
            r.ellipse_px(px as f32, py as f32 + 3.0, 4.0, 2.6, shade(LEAF, (n % 30) as i16 - 18));
            let c = [BRIGHTS[(seed + (fx - x) as usize / 40) % 7], PINK, WHITE][(n >> 5) % 3];
            r.rect_px(px - 2, py - 1, 5, 3, c);
            r.rect_px(px - 1, py - 2, 3, 5, c);
            r.set_px(px, py, GOLD);
            k += 1;
        }
    }
}

/// How much smaller than it draws itself a [`car`] is, to be in scale with whoever drives it, and the
/// point it's drawn down to when it's at (tx, ty).
pub(super) const CAR: f32 = 0.68;
pub(super) fn car_foot(tx: isize, ty: isize) -> (f32, f32) {
    ((tx * 16 + 80) as f32, (ty * 16 + 64) as f32)
}

/// A car, side on, polished: seven tiles by three, in the middle of ten by four.
pub(super) fn car(r: &mut HiResRoom, tx: isize, ty: isize, body: Rgba, truck: bool) {
    let foot = car_foot(tx, ty);
    r.at_size(CAR, foot.0, foot.1, |r| {
        r.mark_tiles(tx, ty, 10, 4, CellState::Occupied);
        if !r.render_pixels {
            return;
        }
        let (x, y) = (tx * 16 + 2, ty * 16 - 6);
        glow(r, x + 80, y + 64, 84, 12, [10, 12, 20, 255], 0.6);
        let glass = [150, 206, 232, 255];
        // The cabin
        for dy in 0..26isize {
            let lean = dy * 6 / 10;
            let (l, w) = if truck { (x + 74 - lean / 2, 44 + lean) } else { (x + 44 - lean, 68 + lean * 2) };
            r.hline_px(l, l + w, y + 4 + dy, if dy < 2 { OUT } else { body });
            r.rect_px(l, y + 4 + dy, 2, 1, OUT);
            r.rect_px(l + w, y + 4 + dy, 2, 1, OUT);
            if (5..23).contains(&dy) {
                let parts: &[(isize, isize)] = if truck { &[(6, w - 12)] } else { &[(6, w / 2 - 9), (w / 2 + 2, w / 2 - 8)] };
                for &(gx, gw) in parts {
                    r.hline_px(l + gx, l + gx + gw, y + 4 + dy, if dy < 7 { shade(glass, -40) } else { glass });
                    r.rect_px(l + gx + gw - 6 - dy / 2, y + 4 + dy, 4, 1, WHITE);
                }
            }
        }
        r.hline_px(if truck { x + 74 } else { x + 46 }, if truck { x + 118 } else { x + 110 }, y + 5, shade(body, 54));
        // The body
        r.round_rect_px(x, y + 28, 156, 30, 8, OUT);
        r.round_rect_px(x + 2, y + 30, 152, 26, 7, body);
        r.rect_px(x + 8, y + 31, 140, 3, shade(body, 50));
        r.rect_px(x + 4, y + 46, 148, 9, shade(body, -32));
        r.rect_px(x + 2, y + 44, 152, 2, [226, 230, 236, 255]);
        if truck {
            r.rect_px(x + 6, y + 24, 66, 7, OUT);
            r.rect_px(x + 7, y + 25, 64, 5, shade(body, -20));
        }
        for dx in if truck { [73isize, 116] } else { [62, 98] } {
            r.vline_px(x + dx, y + 31, y + 53, shade(body, -54));
        }
        r.rect_px(x + 66, y + 38, 9, 2, [240, 242, 246, 255]);
        r.rect_px(x + 148, y + 34, 7, 8, [255, 244, 176, 255]);
        r.rect_px(x + 1, y + 34, 5, 8, [226, 58, 48, 255]);
        r.rect_px(x + 146, y + 52, 12, 5, STEEL);
        r.rect_px(x - 2, y + 52, 12, 5, STEEL);
        for wx in [x + 32, x + 124] {
            let (cx, cy) = (wx as f32, (y + 56) as f32);
            r.ellipse_px(cx, cy - 1.0, 17.0, 16.0, OUT);
            r.ellipse_px(cx, cy, 14.0, 13.6, [46, 44, 50, 255]);
            r.ellipse_px(cx, cy, 8.4, 8.0, [222, 226, 232, 255]);
            r.ellipse_px(cx, cy, 3.0, 3.0, [96, 102, 112, 255]);
            for k in 0..5 {
                let a = k as f32 / 5.0 * std::f32::consts::TAU;
                r.rect_px((cx + a.cos() * 5.6) as isize, (cy + a.sin() * 5.4) as isize, 2, 2, [120, 126, 136, 255]);
            }
        }
    });
}

/// A turntable's ring on the showroom floor (walked over), with light on it.
pub(super) fn spotlit(r: &mut HiResRoom, cx: isize, cy: isize, rx: f32, ry: f32, rim: Rgba, top: Rgba) {
    r.lying(|r| {
        r.ellipse_px(cx as f32, cy as f32 + 5.0, rx + 2.0, ry + 2.0, OUT);
        r.ellipse_px(cx as f32, cy as f32 + 3.0, rx, ry, shade(rim, -40));
        r.ellipse_px(cx as f32, cy as f32, rx, ry, rim);
        r.ellipse_px(cx as f32, cy as f32, rx - 5.0, ry - 4.0, top);
    });
    glow(r, cx, cy, (rx * 0.95) as isize, (ry * 0.95) as isize, [255, 250, 226, 255], 0.5);
}

/// Tyres in a stack.
pub(super) fn tyres(r: &mut HiResRoom, tx: isize, ty: isize, n: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    let (cx, y) = ((tx * 16 + 16) as f32, (ty * 16 + 20) as f32);
    r.ellipse_px(cx + 3.0, y + 6.0, 17.0, 9.0, shade(DARK, 8));
    for k in 0..n {
        let cy = y - k as f32 * 8.0;
        r.ellipse_px(cx, cy + 2.0, 16.0, 10.0, OUT);
        r.ellipse_px(cx, cy, 15.0, 9.0, [62, 60, 66, 255]);
        r.ellipse_px(cx, cy - 0.6, 13.0, 7.4, [80, 78, 86, 255]);
        r.ellipse_px(cx, cy, 7.0, 4.0, OUT);
    }
}

/// A mechanic's red chest of drawers with tools on it.
pub(super) fn tool_chest(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 4, 2, CellState::Occupied);
    let (x, y) = (tx * 16, ty * 16 - 14);
    r.tint_rect_px(x + 3, y + 45, 64, 6, [14, 8, 6, 80]);
    r.rect_px(x, y, 64, 46, OUT);
    r.rect_px(x + 1, y + 1, 62, 42, col);
    r.rect_px(x + 1, y + 1, 62, 5, shade(col, 34));
    for k in 0..4 {
        r.rect_px(x + 4, y + 9 + k * 9, 56, 7, shade(col, -26));
        r.rect_px(x + 18, y + 11 + k * 9, 28, 2, STEEL);
    }
    for k in 0..5 {
        thing(r, x + 5 + k * 12, y + 2, Goods::Tools, k as usize * 7 + 2);
    }
}

/// A board of tools on a wall.
pub(super) fn tool_wall(r: &mut HiResRoom, x: isize, y: isize, w: isize, h: isize) {
    if !r.render_pixels {
        return;
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, OAK);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [196, 170, 128, 255]);
    for py in (y + 6..y + h - 4).step_by(5) {
        for px in (x + 6..x + w - 4).step_by(5) {
            r.set_px(px, py, [150, 122, 84, 255]);
        }
    }
    for (k, tx) in (x + 10..x + w - 14).step_by(18).enumerate() {
        let c = BRIGHTS[k % 6];
        match k % 5 {
            0 => {
                r.rect_px(tx + 3, y + 9, 3, h - 16, [150, 96, 52, 255]);
                r.rect_px(tx - 1, y + 6, 11, 5, STEEL);
            }
            1 => {
                r.rect_px(tx + 3, y + 6, 3, h - 14, STEEL);
                r.ellipse_px((tx + 4) as f32, (y + 7) as f32, 4.0, 4.0, STEEL);
                r.rect_px(tx + 3, y + 4, 3, 4, [196, 170, 128, 255]);
            }
            2 => {
                r.rect_px(tx, y + 6, 13, h / 3, STEEL);
                for t in 0..6 {
                    r.set_px(tx + t * 2, y + 6 + h / 3, STEEL);
                }
                r.rect_px(tx + 2, y + 7 + h / 3, 8, 5, c);
            }
            3 => {
                r.rect_px(tx + 3, y + 5, 2, h / 2, STEEL);
                r.rect_px(tx + 1, y + 5 + h / 2, 6, (h / 3).max(4), c);
            }
            _ => {
                r.ellipse_px((tx + 5) as f32, (y + h / 2) as f32, 7.0, 7.0, c);
                r.ellipse_px((tx + 5) as f32, (y + h / 2) as f32, 4.0, 4.0, [196, 170, 128, 255]);
            }
        }
    }
}

/// Barrels and kegs. On end, with a lid of `what` if there's anything in it.
pub(super) fn barrel(r: &mut HiResRoom, tx: isize, ty: isize, full: Option<Rgba>) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16 - 4);
    r.ellipse_px((x + 16) as f32, (y + 33) as f32, 14.0, 5.0, shade(DARK, 6));
    r.round_rect_px(x, y + 4, 28, 31, 5, OUT);
    r.round_rect_px(x + 1, y + 5, 26, 29, 5, [158, 102, 58, 255]);
    for k in [6isize, 12, 19] {
        r.vline_px(x + k, y + 8, y + 33, [116, 72, 40, 255]);
    }
    for by in [y + 13, y + 26] {
        r.rect_px(x + 1, by, 26, 3, [92, 96, 104, 255]);
        r.hline_px(x + 3, x + 22, by, [150, 156, 166, 255]);
    }
    r.ellipse_px((x + 14) as f32, (y + 7) as f32, 13.5, 6.5, OUT);
    r.ellipse_px((x + 14) as f32, (y + 7) as f32, 12.0, 5.2, [190, 134, 82, 255]);
    if let Some(c) = full {
        r.ellipse_px((x + 14) as f32, (y + 7) as f32, 10.4, 4.2, shade(c, -30));
        for k in 0..14usize {
            let h = tile_hash(k + tx as usize, ty as usize);
            r.rect_px(x + 5 + (h % 17) as isize, y + 4 + ((h >> 5) % 6) as isize, 3, 2, shade(c, (h % 40) as i16 - 10));
        }
    }
}

/// A great cask on its side in a cradle, with a tap: four tiles by two.
pub(super) fn cask(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 4, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = ((tx * 16 + 32) as f32, (ty * 16 + 2) as f32);
    r.tint_rect_px(tx * 16 + 5, ty * 16 + 28, 60, 7, [14, 8, 6, 90]);
    r.rect_px(tx * 16 + 3, ty * 16 + 20, 58, 11, OUT);
    r.rect_px(tx * 16 + 4, ty * 16 + 21, 56, 8, [96, 62, 38, 255]);
    r.ellipse_px(cx, cy, 28.0, 26.0, OUT);
    r.ellipse_px(cx, cy, 26.0, 24.0, [94, 98, 106, 255]);
    r.ellipse_px(cx, cy, 23.0, 21.0, [168, 110, 62, 255]);
    for k in -3isize..=3 {
        let half = (1.0 - (k as f32 * 6.0 / 23.0).powi(2)).max(0.0).sqrt() * 21.0;
        r.vline_px(cx as isize + k * 6, (cy - half) as isize, (cy + half) as isize, [124, 78, 44, 255]);
    }
    r.rect_px(cx as isize - 20, cy as isize - 3, 40, 6, [196, 138, 84, 255]);
    r.rect_px(cx as isize - 3, cy as isize + 9, 6, 12, GOLD);
    r.rect_px(cx as isize - 5, cy as isize + 8, 10, 3, GOLD_DK);
}

/// A jukebox, lit up: two tiles by two.
pub(super) fn jukebox(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 18);
    glow(r, x + 16, y + 42, 46, 34, [255, 120, 180, 255], 0.42);
    r.round_rect_px(x, y, 32, 50, 10, OUT);
    r.round_rect_px(x + 2, y + 2, 28, 46, 9, [236, 154, 60, 255]);
    r.round_rect_px(x + 4, y + 4, 24, 42, 8, [206, 62, 98, 255]);
    r.round_rect_px(x + 7, y + 7, 18, 14, 5, [255, 236, 170, 255]);
    for k in 0..3 {
        r.rect_px(x + 9 + k * 5, y + 10, 4, 8, [60, 50, 80, 255]);
        r.rect_px(x + 10 + k * 5, y + 12, 2, 2, [120, 220, 240, 255]);
    }
    for k in 0..4 {
        r.rect_px(x + 8, y + 25 + k * 5, 16, 3, if k % 2 == 0 { [120, 220, 240, 255] } else { GOLD });
    }
}

/// A dartboard with darts in it.
pub(super) fn dartboard(r: &mut HiResRoom, cx: isize, cy: isize) {
    let (x, y) = (cx as f32, cy as f32);
    r.ellipse_px(x, y, 13.0, 13.0, OUT);
    for (rad, c) in [(12.0, DARK), (9.5, CREAM), (7.0, [52, 110, 66, 255]), (4.6, CREAM), (2.6, RED)] {
        r.ellipse_px(x, y, rad, rad, c);
    }
    stroke(r, &[(x + 2.0, y - 2.0), (x + 7.0, y - 7.0)], 0.8, 1.4, GOLD);
    stroke(r, &[(x - 5.0, y + 1.0), (x - 9.0, y - 4.0)], 0.8, 1.4, [70, 130, 210, 255]);
}

/// The head of a moose, on a board.
pub(super) fn moose(r: &mut HiResRoom, cx: isize, y: isize) {
    if !r.render_pixels {
        return;
    }
    let x = cx as f32;
    let y = y as f32;
    for (g, c) in [(1.4f32, OUT), (0.0, [216, 186, 136, 255])] {
        for s in [-1.0f32, 1.0] {
            stroke(r, &[(x + s * 5.0, y + 10.0), (x + s * 16.0, y + 6.0), (x + s * 27.0, y + 1.0)], 3.4 + g, 3.0 + g, c);
            for k in 0..4 {
                let bx = x + s * (14.0 + k as f32 * 5.0);
                stroke(r, &[(bx, y + 5.0), (bx + s * 1.5, y - 3.0 - (k % 2) as f32 * 2.0)], 1.5 + g, 0.8 + g, c);
            }
        }
    }
    r.ellipse_px(x, y + 16.0, 8.0, 10.0, OUT);
    r.ellipse_px(x, y + 16.0, 6.8, 8.8, [116, 74, 48, 255]);
    r.ellipse_px(x, y + 23.0, 6.8, 6.4, OUT);
    r.ellipse_px(x, y + 23.0, 5.6, 5.2, [148, 102, 70, 255]);
    r.rect_px(cx - 4, y as isize + 13, 2, 2, OUT);
    r.rect_px(cx + 3, y as isize + 13, 2, 2, OUT);
    r.rect_px(cx - 3, y as isize + 24, 2, 2, OUT);
    r.rect_px(cx + 2, y as isize + 24, 2, 2, OUT);
}

/// A flag on a pole in a stand.
pub(super) fn flag(r: &mut HiResRoom, tx: isize, ty: isize, field: Rgba, star: Rgba) {
    r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
    let (x, y) = (tx * 16 + 7, ty * 16 + 12);
    r.ellipse_px((x + 1) as f32, y as f32, 7.0, 3.0, OUT);
    r.ellipse_px((x + 1) as f32, y as f32 - 0.6, 5.6, 2.0, GOLD_DK);
    r.rect_px(x, y - 54, 3, 54, OUT);
    r.vline_px(x + 1, y - 53, y - 1, GOLD);
    r.ellipse_px((x + 1) as f32, (y - 55) as f32, 3.0, 3.0, GOLD);
    for k in 0..17isize {
        let drop = 26 + (k * 5) % 7;
        r.vline_px(x + 3 + k, y - 51 + k / 3, y - 51 + drop + k / 3, OUT);
        r.vline_px(x + 3 + k, y - 50 + k / 3, y - 52 + drop + k / 3, shade(field, if k % 6 < 3 { 10 } else { -18 }));
    }
    r.ellipse_px((x + 11) as f32, (y - 35) as f32, 4.0, 4.0, star);
}

/// Bags and bundles of money in a heap: three tiles by two.
pub(super) fn money(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 3, y + 27, 48, 6, [14, 8, 6, 80]);
    for (dx, dy) in [(24isize, 4isize), (10, 14), (36, 14)] {
        let (cx, cy) = ((x + dx) as f32, (y + dy) as f32);
        r.ellipse_px(cx, cy + 4.0, 12.5, 11.0, OUT);
        r.ellipse_px(cx, cy + 4.0, 11.2, 9.8, [196, 170, 116, 255]);
        r.ellipse_px(cx - 3.0, cy + 1.0, 5.0, 4.6, [222, 200, 150, 255]);
        r.rect_px(cx as isize - 5, cy as isize - 10, 10, 6, OUT);
        r.rect_px(cx as isize - 4, cy as isize - 9, 8, 4, [196, 170, 116, 255]);
        r.rect_px(cx as isize - 5, cy as isize - 5, 10, 2, RED);
        r.ellipse_px(cx, cy + 5.0, 4.0, 4.0, GOLD_DK);
        r.ellipse_px(cx, cy + 5.0, 2.8, 2.8, GOLD);
    }
    for k in 0..5isize {
        r.ellipse_px((x + 8 + k * 9) as f32, (y + 28 + k % 2 * 2) as f32, 3.4, 2.2, OUT);
        r.ellipse_px((x + 8 + k * 9) as f32, (y + 27 + k % 2 * 2) as f32, 2.8, 1.6, GOLD);
    }
}

/// Iron bars from floor to ceiling along a tile row, with the gate at `gate` left open.
pub(super) fn bars(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, gate: (isize, isize), col: Rgba) {
    for k in 0..tw {
        if (gate.0..gate.0 + gate.1).contains(&(tx + k)) {
            continue;
        }
        r.mark_tiles(tx + k, ty, 1, 1, CellState::Occupied);
        let (x, y) = ((tx + k) * 16, ty * 16);
        r.tint_rect_px(x, y + 14, 16, 5, [14, 10, 10, 70]);
        for b in [2isize, 10] {
            r.rect_px(x + b, y - 24, 4, 38, OUT);
            r.rect_px(x + b + 1, y - 24, 2, 37, col);
        }
        for by in [y - 26, y - 6, y + 11] {
            r.rect_px(x, by, 16, 4, OUT);
            r.rect_px(x, by + 1, 16, 2, shade(col, 26));
        }
    }
    for gx in [gate.0 * 16 - 3, (gate.0 + gate.1) * 16 - 2] {
        r.rect_px(gx, ty * 16 - 28, 6, 44, OUT);
        r.rect_px(gx + 1, ty * 16 - 27, 4, 42, GOLD_DK);
        r.vline_px(gx + 2, ty * 16 - 27, ty * 16 + 13, GOLD);
    }
}

/// A round rug.
pub(super) fn round_rug(r: &mut HiResRoom, cx: isize, cy: isize, rx: f32, ry: f32, cols: &[Rgba]) {
    let (x, y) = (cx as f32, cy as f32);
    r.lying(|r| {
        r.ellipse_px(x + 1.0, y + 2.0, rx + 1.0, ry + 1.0, shade(cols[0], -60));
        let n = cols.len() as f32;
        for (k, &c) in cols.iter().enumerate() {
            let f = 1.0 - k as f32 / n;
            r.ellipse_px(x, y, rx * f, ry * f, c);
        }
    });
}

/// A big old wind-up gramophone on a cabinet: two tiles by two.
pub(super) fn gramophone(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 3, y + 29, 30, 6, [14, 8, 6, 80]);
    r.rect_px(x + 1, y + 4, 30, 27, OUT);
    r.rect_px(x + 2, y + 5, 28, 25, WALNUT);
    r.rect_px(x + 5, y + 14, 22, 13, shade(WALNUT, 20));
    r.ellipse_px((x + 14) as f32, (y + 6) as f32, 11.0, 4.0, DARK);
    r.ellipse_px((x + 14) as f32, (y + 6) as f32, 3.0, 1.2, RED);
    let (hx, hy) = ((x + 20) as f32, (y - 12) as f32);
    stroke(r, &[((x + 24) as f32, (y + 4) as f32), ((x + 28) as f32, (y - 4) as f32), (hx, hy)], 2.6, 4.0, OUT);
    r.ellipse_px(hx, hy, 14.0, 12.0, OUT);
    r.ellipse_px(hx, hy, 12.6, 10.6, GOLD);
    r.ellipse_px(hx, hy, 9.0, 7.6, GOLD_DK);
    r.ellipse_px(hx + 1.0, hy + 1.0, 4.4, 3.6, DARK);
}

/// A suit of armour, stood to attention: two tiles by one.
pub(super) fn knight(r: &mut HiResRoom, tx: isize, ty: isize, plume: Rgba) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, y) = ((tx * 16 + 16) as f32, (ty * 16 + 13) as f32);
    r.ellipse_px(cx, y, 13.0, 4.0, OUT);
    r.ellipse_px(cx, y - 1.0, 11.6, 3.0, WALNUT);
    for (g, c) in [(1.4f32, OUT), (0.0, STEEL)] {
        for s in [-1.0f32, 1.0] {
            stroke(r, &[(cx + s * 4.0, y - 18.0), (cx + s * 4.4, y - 3.0)], 3.0 + g, 3.0 + g, c);
            stroke(r, &[(cx + s * 7.0, y - 31.0), (cx + s * 11.0, y - 21.0)], 2.8 + g, 2.4 + g, c);
        }
        r.ellipse_px(cx, y - 26.0, 7.6 + g, 9.6 + g, c);
        r.ellipse_px(cx, y - 41.0, 5.4 + g, 6.4 + g, c);
    }
    r.rect_px(cx as isize - 4, y as isize - 42, 8, 2, OUT);
    r.vline_px(cx as isize, y as isize - 40, y as isize - 36, OUT);
    r.vline_px(cx as isize - 2, y as isize - 32, y as isize - 22, WHITE);
    stroke(r, &[(cx, y - 47.0), (cx - 5.0, y - 52.0), (cx - 9.0, y - 46.0)], 2.6, 1.4, plume);
    stroke(r, &[(cx + 13.0, y - 1.0), (cx + 13.0, y - 50.0)], 1.8, 1.8, OUT);
    stroke(r, &[(cx + 13.0, y - 1.0), (cx + 13.0, y - 46.0)], 1.0, 1.0, OAK);
    stroke(r, &[(cx + 13.0, y - 46.0), (cx + 13.0, y - 53.0)], 2.2, 0.6, WHITE);
}

/// Sacks of something, open at the top, `n` of them in a row, two tiles each.
pub(super) fn sacks(r: &mut HiResRoom, tx: isize, ty: isize, n: isize, what: Rgba) {
    r.mark_tiles(tx, ty, n * 2, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    for i in 0..n {
        let (x, y) = ((tx + i * 2) * 16 + 2, ty * 16 - 2);
        let cloth = shade([200, 168, 116, 255], (i % 2) as i16 * -12);
        r.tint_rect_px(x + 3, y + 30, 28, 5, [14, 8, 6, 80]);
        r.round_rect_px(x, y + 4, 28, 29, 7, OUT);
        r.round_rect_px(x + 1, y + 5, 26, 27, 7, cloth);
        r.vline_px(x + 7, y + 13, y + 27, shade(cloth, -22));
        r.vline_px(x + 20, y + 13, y + 27, shade(cloth, -22));
        r.ellipse_px((x + 14) as f32, (y + 7) as f32, 13.0, 6.0, OUT);
        r.ellipse_px((x + 14) as f32, (y + 7) as f32, 11.6, 4.8, shade(cloth, 18));
        r.ellipse_px((x + 14) as f32, (y + 7) as f32, 9.0, 3.6, shade(what, -26));
        for k in 0..16usize {
            let h = tile_hash(k + i as usize * 5, tx as usize + ty as usize);
            r.rect_px(x + 7 + (h % 14) as isize, y + 4 + ((h >> 5) % 6) as isize, 2, 1, shade(what, (h % 44) as i16 - 8));
        }
        r.ellipse_px((x + 14) as f32, (y + 21) as f32, 4.0, 3.4, what);
    }
}

/// Rows of school desks with a chair at each; `cols` across and `rows` down, 4 by 4 tiles apiece.
pub(super) fn pupils(r: &mut HiResRoom, tx: isize, ty: isize, cols: isize, rows: isize, seat: Rgba) {
    for row in 0..rows {
        for col in 0..cols {
            let (dx, dy) = (tx + col * 4, ty + row * 4);
            r.mark_tiles(dx, dy, 2, 2, CellState::Occupied);
            let (x, y) = (dx * 16, dy * 16);
            r.seat("school chair", x + 16, y + 21);
            r.tint_rect_px(x + 3, y + 17, 30, 5, [14, 8, 6, 60]);
            r.rect_px(x, y, 32, 18, OUT);
            r.rect_px(x + 1, y + 1, 30, 11, [226, 180, 118, 255]);
            r.hline_px(x + 1, x + 30, y + 1, [246, 208, 152, 255]);
            r.rect_px(x + 1, y + 13, 30, 4, STEEL);
            let h = tile_hash(dx as usize, dy as usize);
            r.rect_px(x + 5, y + 3, 9, 7, if h % 3 == 0 { BRIGHTS[h % 6] } else { WHITE });
            r.rect_px(x + 18, y + 4, 8, 1, BRIGHTS[(h >> 4) % 6]);
            r.rect_px(x + 9, y + 17, 14, 13, OUT);
            r.rect_px(x + 10, y + 18, 12, 5, seat);
            r.rect_px(x + 10, y + 25, 12, 4, shade(seat, -24));
        }
    }
}

/// Oak pews facing up the page: `tw` wide, with hymn books on the back.
pub(super) fn pew(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize) {
    r.mark_tiles(tx, ty, tw, 1, CellState::Occupied);
    super::furniture::seats_along(r, "pew", tx, ty * 16 - 2, tw);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 - 8, tw * 16);
    r.tint_rect_px(x + 3, y + 24, w, 5, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 25, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 8, [142, 46, 52, 255]);
    r.hline_px(x + 1, x + w - 2, y + 1, [184, 74, 78, 255]);
    r.rect_px(x + 1, y + 10, w - 2, 14, [146, 94, 54, 255]);
    r.hline_px(x + 1, x + w - 2, y + 10, [192, 136, 84, 255]);
    for k in (x + 6..x + w - 12).step_by(22) {
        r.stroke_rect_px(k, y + 13, 18, 9, [110, 68, 38, 255]);
        if (k / 22) % 2 == 0 {
            r.rect_px(k + 5, y + 11, 6, 4, BRIGHTS[(k / 22) as usize % 4]);
        }
    }
    for ex in [x - 1, x + w - 5] {
        r.rect_px(ex, y - 3, 6, 29, OUT);
        r.rect_px(ex + 1, y - 2, 4, 27, [168, 112, 66, 255]);
    }
}

/// A low table with a train set, blocks and a bear: for whoever's small.
pub(super) fn toy_corner(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16);
    r.tint_rect_px(x + 3, y + 29, 78, 5, [14, 8, 6, 70]);
    r.round_rect_px(x, y + 2, 80, 28, 5, OUT);
    r.round_rect_px(x + 1, y + 3, 78, 20, 5, [106, 176, 112, 255]);
    r.rect_px(x + 2, y + 24, 76, 5, [60, 116, 72, 255]);
    r.ellipse_px((x + 34) as f32, (y + 13) as f32, 26.0, 8.0, DARK);
    r.ellipse_px((x + 34) as f32, (y + 13) as f32, 23.0, 5.8, [106, 176, 112, 255]);
    for (k, c) in [RED, BLUE, GOLD].into_iter().enumerate() {
        r.rect_px(x + 20 + k as isize * 11, y + 16, 9, 7, OUT);
        r.rect_px(x + 21 + k as isize * 11, y + 17, 7, 4, c);
    }
    thing(r, x + 64, y + 18, Goods::Toys, 2);
    thing(r, x + 64, y + 9, Goods::Toys, 3);
}

/// Light from a lamp overhead: a shade on a wire and its pool on the floor.
pub(super) fn hanging_lamp(r: &mut HiResRoom, cx: isize, y: isize, col: Rgba) {
    r.hanging(|r| {
        if !r.render_pixels {
            return;
        }
        glow(r, cx, y + 40, 66, 40, SUN, 0.3);
        r.vline_px(cx, y - 18, y - 4, DARK);
        for k in 0..8isize {
            r.hline_px(cx - 4 - k, cx + 4 + k, y - 4 + k, if k == 7 { OUT } else { shade(col, 20 - k as i16 * 6) });
        }
        r.rect_px(cx - 5, y + 4, 10, 3, [255, 242, 184, 255]);
    });
}
