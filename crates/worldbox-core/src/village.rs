//! Classic Village generator: a small inland Northern California town of 19 buildings, each a
//! 48x48 exterior with a clickable cutaway interior. Downtown (Redwood Coffee, General
//! Store, Library & Studio, Victorian Inn) is in local vernacular styles: false-front clapboard
//! storefronts, a white Carpenter Gothic library with a Mendocino-style redwood water tank and a
//! painted-lady Victorian inn. Round it (see `town_extras`): the loggers' bar, gun shop, run-down
//! antique shop, junky trailer, car dealership out on the highway, steel water tower, town hall,
//! town park, elementary school, steepled church, ball field and three houses (Lurve Mansion,
//! Yellow Cottage, Ranch House). Stocked with crisp 16x16 interactive items on walkable Ground cells.

pub mod bar;
mod camp_art;
mod casino_art;
pub mod casino_town;
pub mod coast;
mod coast_art;
pub mod crater;
pub mod deep_woods;
mod logging_art;
pub mod logging_town;
mod ski_art;
pub mod ski_mountain;
pub mod ski_resort;
pub mod decor;
pub mod resident_art;
pub mod residents;
pub mod summer_camp;
mod town_extras;
use town_extras as te;
pub mod ways;
pub use ways::{highway_row, links, way_out, ways_from, Edge, Link, Spot};

use crate::world::{
    custom_structure_tile_rect, CustomItem, TileKind, World, WorldItem, WORLD_H, WORLD_W,
};

struct Canvas {
    w: usize,
    h: usize,
    palette: Vec<&'static str>,
    px: Vec<u8>,
}

/// The dots of `s` in the sign font, and how many wide it is: for writing on walls indoors.
pub fn sign_dots(s: &str) -> (Vec<(isize, isize)>, isize) {
    let w = Canvas::text_width(s);
    let mut c = Canvas::new(w as usize, 5, &[]);
    c.text(0, 0, s, 1);
    ((0..5).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| c.px[(y * w + x) as usize] != 0).collect(), w)
}

impl Canvas {
    fn new(w: usize, h: usize, palette: &[&'static str]) -> Self {
        debug_assert!(palette.len() <= 15, "palette max is 15 colors");
        Self {
            w,
            h,
            palette: palette.to_vec(),
            px: vec![0; w * h],
        }
    }

    fn set(&mut self, x: isize, y: isize, col: u8) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = col;
        }
    }

    fn rect(&mut self, x0: isize, y0: isize, rw: isize, rh: isize, col: u8) {
        for y in y0..(y0 + rh) {
            for x in x0..(x0 + rw) {
                self.set(x, y, col);
            }
        }
    }

    fn hline(&mut self, x0: isize, x1: isize, y: isize, col: u8) {
        for x in x0..=x1 {
            self.set(x, y, col);
        }
    }

    fn vline(&mut self, x: isize, y0: isize, y1: isize, col: u8) {
        for y in y0..=y1 {
            self.set(x, y, col);
        }
    }

    fn stroke_rect(&mut self, x0: isize, y0: isize, rw: isize, rh: isize, col: u8) {
        self.hline(x0, x0 + rw - 1, y0, col);
        self.hline(x0, x0 + rw - 1, y0 + rh - 1, col);
        self.vline(x0, y0, y0 + rh - 1, col);
        self.vline(x0 + rw - 1, y0, y0 + rh - 1, col);
    }

    fn circle(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u8) {
        let x0 = (cx - rx - 1.0).floor() as isize;
        let x1 = (cx + rx + 1.0).ceil() as isize;
        let y0 = (cy - ry - 1.0).floor() as isize;
        let y1 = (cy + ry + 1.0).ceil() as isize;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x as f32 - cx) / rx;
                let dy = (y as f32 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, col);
                }
            }
        }
    }

    /// Draws a 3/4-perspective pitched/hipped roof with staggered overlapping shingle tiles,
    /// directional top-left sunlight, warm ridge highlight, and crisp bargeboard trim.
    #[allow(clippy::too_many_arguments)]
    fn shingled_roof(
        &mut self,
        cx: isize,
        y_top: isize,
        y_bot: isize,
        half_top: isize,
        half_bot: isize,
        outline: u8,
        dark: u8,
        mid: u8,
        hi: u8,
        trim: u8,
    ) {
        let rows = (y_bot - y_top).max(1);
        for y in y_top..=y_bot {
            let t = y - y_top;
            let half = half_top + ((half_bot - half_top) * t) / rows;
            let x0 = (cx - half).max(1);
            let x1 = (cx + half).min(self.w as isize - 2);
            let course = (y - y_top) % 3;
            let offset = if ((y - y_top) / 3) % 2 == 0 { 0 } else { 2 };
            for x in x0..=x1 {
                let col = if y == y_top || y == y_bot || x == x0 || x == x1 {
                    outline
                } else if y == y_top + 1 {
                    hi
                } else if y == y_bot - 1 {
                    trim
                } else if x == x0 + 1 || x == x1 - 1 {
                    trim
                } else {
                    let is_joint = (x + offset) % 4 == 0;
                    if course == 2 {
                        dark
                    } else if course == 0 {
                        if is_joint {
                            dark
                        } else if x < cx + 2 {
                            hi
                        } else {
                            mid
                        }
                    } else if is_joint {
                        dark
                    } else if x > cx + 6 {
                        dark
                    } else {
                        mid
                    }
                };
                self.set(x, y, col);
            }
        }
    }

    /// Adds a subtle 1px dark outer silhouette outline around transparent pixels touching opaque art.
    fn auto_silhouette_outline(&mut self, outline: u8, skip_col: u8) {
        let orig = self.px.clone();
        for y in 0..self.h as isize {
            for x in 0..self.w as isize {
                if orig[y as usize * self.w + x as usize] != 0 {
                    continue;
                }
                let touches = [(-1isize, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                        let v = orig[ny as usize * self.w + nx as usize];
                        v != 0 && v != skip_col
                    } else {
                        false
                    }
                });
                if touches {
                    self.set(x, y, outline);
                }
            }
        }
    }

    /// Glyph for the town's tiny 3x5 sign font: (width, rows as bit patterns, MSB = left).
    /// `I` is 1px wide, `N` 4px and `M` 5px so they read clearly at this size.
    fn glyph(ch: char) -> (isize, [u8; 5]) {
        match ch {
            'A' => (3, [0b010, 0b101, 0b111, 0b101, 0b101]),
            'B' => (3, [0b110, 0b101, 0b110, 0b101, 0b110]),
            'C' => (3, [0b011, 0b100, 0b100, 0b100, 0b011]),
            'D' => (3, [0b110, 0b101, 0b101, 0b101, 0b110]),
            'E' => (3, [0b111, 0b100, 0b110, 0b100, 0b111]),
            'F' => (3, [0b111, 0b100, 0b110, 0b100, 0b100]),
            'G' => (3, [0b011, 0b100, 0b101, 0b101, 0b011]),
            'H' => (3, [0b101, 0b101, 0b111, 0b101, 0b101]),
            'I' => (1, [0b1, 0b1, 0b1, 0b1, 0b1]),
            'J' => (3, [0b001, 0b001, 0b001, 0b101, 0b010]),
            'K' => (3, [0b101, 0b101, 0b110, 0b101, 0b101]),
            'L' => (3, [0b100, 0b100, 0b100, 0b100, 0b111]),
            'M' => (5, [0b10001, 0b11011, 0b10101, 0b10001, 0b10001]),
            'N' => (4, [0b1001, 0b1101, 0b1011, 0b1001, 0b1001]),
            'O' => (3, [0b010, 0b101, 0b101, 0b101, 0b010]),
            'P' => (3, [0b110, 0b101, 0b110, 0b100, 0b100]),
            'Q' => (3, [0b010, 0b101, 0b101, 0b110, 0b011]),
            'R' => (3, [0b110, 0b101, 0b110, 0b101, 0b101]),
            'S' => (3, [0b011, 0b100, 0b010, 0b001, 0b110]),
            'T' => (3, [0b111, 0b010, 0b010, 0b010, 0b010]),
            'U' => (3, [0b101, 0b101, 0b101, 0b101, 0b111]),
            'V' => (3, [0b101, 0b101, 0b101, 0b101, 0b010]),
            'W' => (5, [0b10001, 0b10001, 0b10101, 0b10101, 0b01010]),
            'X' => (3, [0b101, 0b101, 0b010, 0b101, 0b101]),
            'Y' => (3, [0b101, 0b101, 0b010, 0b010, 0b010]),
            'Z' => (3, [0b111, 0b001, 0b010, 0b100, 0b111]),
            '2' => (3, [0b111, 0b001, 0b111, 0b100, 0b111]),
            '3' => (3, [0b111, 0b001, 0b011, 0b001, 0b111]),
            _ => (2, [0; 5]),
        }
    }

    /// Writes `s` in the 3x5 sign font, each font pixel drawn as a `scale`x`scale` block, with its
    /// top-left at `(x, y)`. Returns the text's width in pixels.
    fn text_scaled(&mut self, x: isize, y: isize, s: &str, col: u8, scale: isize) -> isize {
        let mut cx = x;
        for ch in s.chars() {
            let (w, rows) = Self::glyph(ch);
            for (ry, bits) in rows.iter().enumerate() {
                for rx in 0..w {
                    if bits & (1 << (w - 1 - rx)) != 0 {
                        self.rect(cx + rx * scale, y + ry as isize * scale, scale, scale, col);
                    }
                }
            }
            cx += (w + 1) * scale;
        }
        cx - x - scale
    }

    /// Writes `s` in the 3x5 sign font with its top-left at `(x, y)`; returns the width.
    fn text(&mut self, x: isize, y: isize, s: &str, col: u8) -> isize {
        self.text_scaled(x, y, s, col, 1)
    }

    /// Width in pixels of `s` in the sign font at `scale`.
    fn text_width_scaled(s: &str, scale: isize) -> isize {
        s.chars().map(|c| (Self::glyph(c).0 + 1) * scale).sum::<isize>() - scale
    }

    /// Width in pixels of `s` in the 3x5 sign font.
    fn text_width(s: &str) -> isize {
        Self::text_width_scaled(s, 1)
    }

    /// Straight 1px line from `(x0, y0)` to `(x1, y1)` (inclusive).
    fn line(&mut self, x0: isize, y0: isize, x1: isize, y1: isize, col: u8) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            let x = x0 + ((x1 - x0) * i + steps / 2 * (x1 - x0).signum()) / steps;
            let y = y0 + ((y1 - y0) * i + steps / 2 * (y1 - y0).signum()) / steps;
            self.set(x, y, col);
        }
    }

    /// Encodes the grid into our compact math-expression RLE format `WxH|#pal,...|row0/row1/...`.
    fn encode(&self) -> String {
        fn idx_char(idx: u8) -> char {
            match idx {
                0..=9 => (b'0' + idx) as char,
                10..=15 => (b'a' + (idx - 10)) as char,
                _ => '0',
            }
        }
        let mut out = format!("{}x{}|{}|", self.w, self.h, self.palette.join(","));
        for y in 0..self.h {
            if y > 0 {
                out.push('/');
            }
            let row = &self.px[y * self.w..(y + 1) * self.w];
            let mut x = 0;
            while x < self.w {
                let v = row[x];
                let mut run = 1;
                while x + run < self.w && row[x + run] == v {
                    run += 1;
                }
                if run >= 3 {
                    out.push(idx_char(v));
                    out.push('*');
                    out.push_str(&run.to_string());
                    if x + run < self.w {
                        out.push(' ');
                    }
                } else {
                    for _ in 0..run {
                        out.push(idx_char(v));
                    }
                }
                x += run;
            }
        }
        out
    }
}

/// Shared Stardew-style 48x48 cutaway interior shell:
/// - 3/4 top-down north wall (7px tall with plaster, wainscoting & crown molding)
/// - Staggered hardwood plank floor (two close warm wood tones -> 100% Ground!)
/// - Framed bottom-center doorway + welcome mat
fn make_interior_shell_48(
    palette: &[&'static str],
    wall_dark: u8,
    wall_panel: u8,
    wall_wainscot: u8,
    floor_a: u8,
    floor_b: u8,
    mat_col: u8,
) -> Canvas {
    let mut c = Canvas::new(48, 48, palette);
    c.rect(0, 0, 48, 48, wall_dark);
    c.rect(2, 2, 44, 4, wall_panel);
    c.rect(2, 6, 44, 2, wall_wainscot);
    c.hline(2, 45, 8, wall_dark);
    for y in 9..46 {
        let is_seam = y % 4 == 0;
        let stagger = if (y / 4) % 2 == 0 { 0 } else { 5 };
        for x in 2..46 {
            let plank = if is_seam || (x + stagger) % 10 == 0 {
                floor_b
            } else {
                floor_a
            };
            c.set(x, y, plank);
        }
    }
    c.hline(2, 45, 9, floor_b);
    c.rect(20, 46, 8, 2, floor_a);
    c.rect(19, 45, 1, 3, wall_dark);
    c.rect(28, 45, 1, 3, wall_dark);
    c.rect(20, 42, 8, 3, mat_col);
    c.stroke_rect(20, 42, 8, 3, wall_dark);
    c
}

// ---------------------------------------------------------------------------
// 1. Redwood Coffee (48x48 sage-green board-and-batten false-front coffee house)
// ---------------------------------------------------------------------------
fn cafe_exterior() -> String {
    // 1 outline  2 sage dark  3 sage mid  4 sage light  5 cream trim  6 cream shadow
    // 7 wood dark  8 wood mid  9 window bright  a window glow  b sign red  c tin dark
    // d tin light  e plant green  f concrete
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1c1a1d", "#4b6650", "#6f8f74", "#98b59a", "#f2ead7", "#cbbfa3", "#4f3322",
            "#87593a", "#fff3b8", "#eaa944", "#8e2d29", "#3d4650", "#7f8a94", "#3f7a45",
            "#a3a29c",
        ],
    );

    // Concrete sidewalk the shop sits on
    c.rect(1, 44, 46, 3, 15);
    c.hline(1, 46, 47, 1);
    for x in (5..46).step_by(9) {
        c.vline(x, 44, 46, 13);
    }

    // Stovepipe peeking over the false front, with a curl of steam
    c.rect(37, 0, 3, 6, 1);
    c.vline(38, 1, 5, 13);
    c.set(40, 0, 5);
    c.set(41, 1, 5);

    // Raised pediment on the false front
    c.rect(15, 1, 18, 5, 1);
    c.rect(16, 2, 16, 3, 5);
    c.hline(16, 31, 4, 6);

    // False-front facade: sage-green board-and-batten
    c.rect(4, 5, 40, 39, 1);
    c.rect(5, 6, 38, 37, 3);
    for x in (7..42).step_by(4) {
        c.vline(x, 10, 42, 4);
        c.vline(x + 1, 10, 42, 2);
    }
    c.rect(41, 6, 2, 37, 2);

    // Cream cornice with brackets
    c.rect(3, 5, 42, 3, 1);
    c.hline(4, 43, 6, 5);
    c.hline(4, 43, 7, 6);
    for x in [5, 14, 23, 24, 33, 42] {
        c.set(x, 8, 5);
        c.set(x, 9, 6);
    }

    // Hand-painted sign: COFFEE in cream on barn red
    c.rect(8, 11, 32, 9, 1);
    c.rect(9, 12, 30, 7, 11);
    let tw = Canvas::text_width("COFFEE");
    c.text(9 + (30 - tw) / 2, 13, "COFFEE", 5);

    // Corrugated tin awning over the storefront
    c.rect(2, 22, 44, 5, 1);
    c.rect(3, 23, 42, 3, 12);
    for x in (3..45).step_by(2) {
        c.vline(x, 23, 25, 13);
    }
    c.hline(5, 42, 27, 2);

    // Big display windows with the warm glow of the espresso bar
    for x0 in [6, 29] {
        c.rect(x0, 28, 13, 12, 1);
        c.rect(x0 + 1, 29, 11, 10, 5);
        c.rect(x0 + 2, 30, 9, 8, 10);
        c.rect(x0 + 2, 30, 9, 3, 9);
        c.vline(x0 + 6, 30, 37, 5);
        // Kickplate under the window
        c.rect(x0, 40, 13, 4, 1);
        c.rect(x0 + 1, 41, 11, 2, 8);
    }
    // Coffee cup decal in the left window
    c.rect(9, 34, 3, 2, 5);
    c.set(12, 34, 5);
    c.set(10, 33, 6);

    // Glass-paned wood door with transom
    c.rect(20, 27, 8, 17, 1);
    c.rect(21, 28, 6, 15, 8);
    c.rect(22, 28, 4, 2, 9);
    c.rect(22, 31, 4, 6, 9);
    c.rect(22, 34, 4, 3, 10);
    c.set(25, 38, 10);
    c.hline(21, 26, 42, 7);

    // Bench out front, potted plants by the door, chalkboard A-frame
    c.rect(7, 40, 11, 1, 1);
    c.rect(7, 41, 11, 1, 8);
    c.vline(8, 42, 43, 1);
    c.vline(16, 42, 43, 1);
    for px in [18, 28] {
        c.rect(px, 41, 2, 3, 7);
        c.circle(px as f32 + 0.5, 39.5, 1.6, 1.6, 14);
    }
    c.rect(41, 37, 5, 8, 1);
    c.rect(42, 38, 3, 5, 12);
    c.set(42, 39, 5);
    c.set(43, 40, 5);
    c.set(44, 41, 10);
    c.encode()
}

fn cafe_interior() -> String {
    // 1:#281a15 wall_dark  2:#e8d4b4 cream_wall 3:#8c5a34 wainscot   4:#d6a972 floor_a
    // 5:#c99c66 floor_b    6:#52311c wood_dark  7:#b53832 rug_red    8:#f7ebd6 cream_marble
    // 9:#f2b744 pastry_gd  a:#9db0c4 steel      b:#3d7f46 plant_dk   c:#69b359 plant_hi
    // d:#e86a82 tart_pink  e:#fff4b8 lamp_glow  f:#3b2d38 chalkboard
    let mut c = make_interior_shell_48(
        &[
            "#281a15", "#e8d4b4", "#8c5a34", "#d6a972", "#c99c66", "#52311c", "#b53832",
            "#f7ebd6", "#f2b744", "#9db0c4", "#3d7f46", "#69b359", "#e86a82", "#fff4b8",
            "#3b2d38",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Chalkboard coffee menu + sunny framed window + hanging pendant lamps on north wall
    c.rect(5, 2, 14, 5, 1);
    c.rect(6, 3, 12, 3, 15);
    c.hline(7, 16, 4, 8);
    c.hline(7, 13, 5, 9);
    c.rect(25, 2, 11, 5, 1);
    c.rect(26, 3, 9, 3, 14);
    c.vline(30, 3, 5, 3);
    c.set(22, 3, 9); // small hanging coffee plaque
    // Marble-topped espresso bar counter + glass pastry cabinet
    c.rect(4, 10, 31, 7, 1);
    c.rect(5, 11, 29, 3, 8);
    c.rect(5, 14, 29, 2, 6);
    for x in (8..32).step_by(5) {
        c.vline(x, 14, 15, 3);
    }
    // Gleaming espresso machine + golden mug
    c.rect(6, 9, 7, 4, 1);
    c.rect(7, 10, 5, 2, 10);
    c.set(8, 10, 14);
    c.set(11, 11, 7);
    c.rect(14, 11, 2, 2, 9);
    // Glass pastry display cabinet
    c.rect(19, 10, 14, 4, 1);
    c.rect(20, 11, 12, 2, 14);
    for (x, col) in [(21, 9), (23, 13), (25, 9), (27, 13), (29, 9), (31, 13)] {
        c.set(x, 12, col);
    }
    // Cozy round wooden barstools right in front of espresso bar!
    for sx in [8isize, 14, 21, 28] {
        c.rect(sx, 18, 3, 2, 6);
        c.set(sx + 1, 18, 3);
    }
    // Lush potted fiddle-leaf cafe plants in corners
    c.rect(39, 10, 5, 6, 1);
    c.rect(40, 13, 3, 2, 3);
    c.circle(41.5, 11.5, 2.8, 2.2, 11);
    c.circle(41.0, 10.8, 1.8, 1.4, 12);
    c.rect(4, 38, 5, 6, 1);
    c.rect(5, 41, 3, 2, 3);
    c.circle(6.5, 39.5, 2.6, 2.2, 11);
    c.circle(6.0, 38.8, 1.6, 1.3, 12);
    // Woven crimson & cream checkered rug in center
    c.rect(15, 23, 18, 13, 7);
    c.stroke_rect(16, 24, 16, 11, 8);
    c.rect(18, 26, 12, 7, 8);
    c.rect(20, 28, 8, 3, 7);
    // Three cozy round bistro tables with flanking wooden chairs & rose vases
    for &(tx, ty) in &[(6isize, 24isize), (36, 23), (36, 35)] {
        c.rect(tx, ty + 1, 7, 6, 1);
        c.rect(tx + 1, ty + 2, 5, 4, 3);
        c.rect(tx + 2, ty + 3, 3, 2, 8);
        c.set(tx + 3, ty + 3, 13);
        c.rect(tx - 2, ty + 3, 2, 3, 6);
        c.rect(tx + 7, ty + 3, 2, 3, 6);
    }
    c.encode()
}

// ---------------------------------------------------------------------------
// 2. General Store (48x48 white clapboard false-front with a tin-roofed porch)
// ---------------------------------------------------------------------------
fn general_store_exterior() -> String {
    // 1 outline  2 white shadow  3 white  4 red dark  5 red  6 cream letters  7 wood dark
    // 8 wood mid  9 porch boards  a window bright  b window glow  c tin dark  d tin light
    // e produce green  f produce orange
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1c1a1d", "#bdb8ac", "#ecebe3", "#6b1f1c", "#a3322b", "#f4ead0", "#4b3222",
            "#7a5233", "#a87b4d", "#fff3b8", "#eaa944", "#474c55", "#868d96", "#4f8a3f",
            "#d8643a",
        ],
    );

    // Small red pediment on top of the false front
    c.rect(18, 1, 12, 4, 1);
    c.rect(19, 2, 10, 3, 5);
    c.hline(19, 28, 2, 4);

    // White clapboard false front with red corner boards and cap
    c.rect(3, 4, 42, 40, 1);
    c.rect(4, 5, 40, 38, 3);
    for y in (6..42).step_by(2) {
        c.hline(4, 43, y, 2);
    }
    c.hline(4, 43, 5, 5);
    c.vline(4, 5, 42, 5);
    c.vline(43, 5, 42, 4);

    // Two-line sign: GENERAL / STORE
    c.rect(7, 8, 34, 15, 1);
    c.rect(8, 9, 32, 13, 5);
    c.hline(8, 39, 9, 4);
    let w1 = Canvas::text_width("GENERAL");
    let w2 = Canvas::text_width("STORE");
    c.text(8 + (32 - w1) / 2, 10, "GENERAL", 6);
    c.text(8 + (32 - w2) / 2, 16, "STORE", 6);

    // Tin porch roof
    c.rect(1, 24, 46, 4, 1);
    c.rect(2, 25, 44, 2, 12);
    for x in (2..46).step_by(2) {
        c.vline(x, 25, 26, 13);
    }
    c.hline(4, 43, 28, 2);

    // Shop windows with four lights each
    for x0 in [6, 30] {
        c.rect(x0, 29, 12, 10, 1);
        c.rect(x0 + 1, 30, 10, 8, 11);
        c.rect(x0 + 1, 30, 10, 3, 10);
        c.vline(x0 + 5, 30, 37, 3);
        c.hline(x0 + 1, x0 + 10, 33, 3);
    }

    // Double doors with glass
    c.rect(19, 29, 10, 13, 1);
    c.rect(20, 30, 8, 11, 8);
    c.vline(23, 30, 40, 7);
    c.vline(24, 30, 40, 7);
    c.rect(21, 31, 2, 5, 10);
    c.rect(25, 31, 2, 5, 10);
    c.set(22, 37, 11);
    c.set(25, 37, 11);

    // Porch posts
    for x0 in [2, 43] {
        c.rect(x0, 28, 3, 13, 1);
        c.vline(x0 + 1, 28, 40, 3);
    }

    // Plank boardwalk and front step
    c.rect(1, 41, 46, 4, 1);
    c.rect(2, 42, 44, 2, 9);
    for x in (6..46).step_by(6) {
        c.vline(x, 42, 43, 8);
    }
    c.rect(19, 44, 10, 3, 1);
    c.rect(20, 45, 8, 1, 9);

    // Produce crates (apples, greens) and a pumpkin by the right window
    c.rect(6, 37, 6, 5, 1);
    c.rect(7, 39, 4, 2, 8);
    for x in [7, 9] {
        c.set(x, 38, 15);
    }
    c.set(8, 37, 15);
    c.set(10, 38, 15);
    c.rect(12, 37, 6, 5, 1);
    c.rect(13, 39, 4, 2, 8);
    c.hline(13, 16, 38, 14);
    c.set(14, 37, 14);
    c.circle(36.0, 39.5, 2.4, 1.8, 1);
    c.circle(36.0, 39.5, 1.6, 1.0, 15);
    c.set(36, 37, 14);
    c.encode()
}

fn general_store_interior() -> String {
    // 1:#231e1a wall_dark  2:#e6cfa5 plaster    3:#7d522e wainscot   4:#d9b884 floor_a
    // 5:#ccb07c floor_b    6:#4a2e1a shelf_dk   7:#2b6e49 rug_green  8:#d9483b jar_red
    // 9:#f2c14e brass_gd   a:#4d8fc9 jar_blue   b:#b57b38 crate_gd   c:#5aa655 herb_grn
    // d:#f7efe0 cloth_crm  e:#fff2a6 lamp       f:#784d2c oak_mid
    let mut c = make_interior_shell_48(
        &[
            "#231e1a", "#e6cfa5", "#7d522e", "#d9b884", "#ccb07c", "#4a2e1a", "#2b6e49",
            "#d9483b", "#f2c14e", "#4d8fc9", "#b57b38", "#5aa655", "#f7efe0", "#fff2a6",
            "#784d2c",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Wall-to-wall stocked mercantile shelves along north wall
    c.rect(3, 2, 42, 8, 1);
    c.rect(4, 3, 40, 6, 6);
    c.hline(4, 43, 5, 15);
    c.hline(4, 43, 8, 15);
    for (i, x) in (5..42).step_by(3).enumerate() {
        let col = [8, 9, 10, 12, 13][i % 5];
        c.rect(x, 3, 2, 2, col);
        c.rect(x, 6, 2, 2, [10, 12, 8, 13, 9][i % 5]);
    }
    // L-shaped oak checkout counter on west with brass register, lamp & ledger
    c.rect(3, 14, 10, 20, 1);
    c.rect(4, 15, 8, 18, 15);
    c.rect(5, 16, 6, 16, 3);
    c.rect(6, 18, 4, 4, 1);
    c.rect(7, 19, 2, 2, 9);
    c.rect(6, 25, 4, 3, 13);
    c.set(8, 30, 14); // counter brass lantern
    // Right display tables, cloth bolts, potion jars & supply crates
    c.rect(34, 13, 10, 8, 1);
    c.rect(35, 14, 8, 6, 11);
    c.rect(36, 15, 2, 4, 8);
    c.rect(39, 15, 3, 4, 10);
    c.rect(35, 25, 9, 9, 1);
    c.rect(36, 26, 7, 7, 15);
    c.rect(37, 27, 2, 2, 12);
    c.rect(40, 27, 2, 2, 9);
    c.rect(38, 30, 3, 2, 14);
    // Corner apple & herb barrels in south corners
    c.rect(4, 37, 6, 6, 1);
    c.rect(5, 38, 4, 4, 11);
    c.rect(6, 39, 2, 2, 8);
    c.rect(38, 37, 6, 6, 1);
    c.rect(39, 38, 4, 4, 11);
    c.rect(40, 39, 2, 2, 12);
    // Braided forest-green & gold-trimmed runner rug in center
    c.rect(17, 17, 14, 22, 7);
    c.stroke_rect(18, 18, 12, 20, 13);
    c.stroke_rect(20, 20, 8, 16, 9);
    c.rect(21, 21, 6, 14, 7);
    c.encode()
}

// ---------------------------------------------------------------------------
// 3. Library & Studio (48x48 white Carpenter Gothic front gable + Mendocino water tower)
// ---------------------------------------------------------------------------
fn library_studio_exterior() -> String {
    // 1 outline  2 white shadow  3 white  4 shingle dark  5 shingle mid  6 shingle light
    // 7 redwood dark  8 redwood mid  9 redwood light  a window bright  b window glow / poppies
    // c blue-grey trim  d blue-grey light  e garden green  f iron hoop grey
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1c1a1d", "#c6c3b8", "#eeede6", "#4f463f", "#6f6156", "#94816f", "#5e3020",
            "#8f4a2f", "#ba6e48", "#fff3b8", "#eaa944", "#36536d", "#5d7e98", "#3f7a3f",
            "#9d9b94",
        ],
    );

    // --- Mendocino water tower on the right: shingled redwood tower + stave tank ---
    // Tapering shingled tower body (y 16..43)
    for y in 16..=43isize {
        let inset = (43 - y) / 12;
        let x0 = 32 + inset;
        let x1 = 46 - inset;
        for x in x0..=x1 {
            // Vertical redwood boards, lit from the left, with two horizontal girts
            let col = if x == x0 || x == x1 {
                1
            } else if y == 22 || y == 34 {
                7
            } else if (x - 32) % 3 == 0 {
                7
            } else if x < x0 + 4 {
                9
            } else {
                8
            };
            c.set(x, y, col);
        }
    }
    c.rect(37, 25, 5, 6, 1);
    c.rect(38, 26, 3, 4, 10);
    c.set(38, 26, 10);
    c.rect(36, 36, 7, 8, 1);
    c.rect(37, 37, 5, 7, 12);
    c.vline(39, 37, 43, 13);
    // Stave tank on top (y 4..15) with iron hoops
    c.rect(31, 4, 16, 12, 1);
    for x in 32..=45isize {
        let col = if x <= 33 {
            9
        } else if x >= 44 {
            7
        } else if x % 2 == 0 {
            8
        } else {
            9
        };
        c.vline(x, 5, 14, col);
    }
    c.hline(32, 45, 7, 15);
    c.hline(32, 45, 12, 15);
    c.hline(31, 46, 15, 1);
    // Shallow shingled cap
    c.hline(37, 40, 1, 1);
    c.hline(35, 42, 2, 4);
    c.hline(33, 44, 3, 5);
    c.hline(31, 46, 4, 1);
    c.set(38, 0, 1);
    c.set(38, 2, 6);
    c.set(36, 3, 6);

    // --- Main building: white front-gable with shingled rakes ---
    for y in 6..=20isize {
        let hw = 1 + (y - 6);
        let x0 = 16 - hw;
        let x1 = 15 + hw;
        for x in x0..=x1 {
            let from_edge = (x - x0).min(x1 - x);
            let col = if from_edge == 0 {
                1
            } else if from_edge <= 2 {
                if from_edge == 1 {
                    4
                } else if x < 16 {
                    6
                } else {
                    5
                }
            } else if from_edge == 3 {
                2
            } else if y % 2 == 0 {
                2
            } else {
                3
            };
            c.set(x, y, col);
        }
    }
    c.set(15, 5, 1);
    c.set(16, 5, 1);
    // Pointed Gothic window in the gable
    c.rect(13, 12, 6, 7, 1);
    c.rect(14, 13, 4, 5, 11);
    c.rect(14, 13, 4, 2, 10);
    c.set(15, 11, 1);
    c.set(16, 11, 1);
    c.vline(15, 13, 17, 3);
    // Eave trim
    c.hline(0, 31, 20, 1);
    c.hline(1, 30, 21, 5);

    // Clapboard walls
    c.rect(1, 22, 30, 22, 1);
    c.rect(2, 22, 28, 21, 3);
    for y in (23..42).step_by(2) {
        c.hline(2, 29, y, 2);
    }

    // LIBRARY frieze board
    c.rect(1, 23, 30, 8, 1);
    c.rect(2, 24, 28, 6, 12);
    let tw = Canvas::text_width("LIBRARY");
    c.text(2 + (28 - tw) / 2, 24, "LIBRARY", 3);

    // Windows with blue-grey shutters
    for x0 in [4, 21] {
        c.rect(x0, 32, 7, 8, 1);
        c.rect(x0 + 1, 33, 5, 6, 11);
        c.rect(x0 + 1, 33, 5, 2, 10);
        c.vline(x0 + 3, 33, 38, 3);
        c.vline(x0 - 1, 32, 39, 12);
        c.vline(x0 + 7, 32, 39, 12);
    }

    // Blue panelled front door with a glass light
    c.rect(12, 31, 8, 13, 1);
    c.rect(13, 32, 6, 12, 12);
    c.rect(14, 33, 4, 3, 10);
    c.rect(14, 37, 4, 5, 13);
    c.set(17, 39, 11);
    c.rect(11, 44, 10, 2, 1);
    c.hline(12, 19, 44, 2);

    // White picket fence with California poppies behind it
    for (x0, x1) in [(1isize, 10isize), (21, 30)] {
        for x in x0..=x1 {
            if (x - x0) % 3 == 1 {
                c.set(x, 39, 11);
                c.set(x, 40, 14);
            }
        }
        c.hline(x0, x1, 42, 3);
        for x in (x0..=x1).step_by(2) {
            c.vline(x, 41, 44, 3);
            c.set(x, 40, 3);
        }
        c.hline(x0, x1, 45, 1);
    }
    c.encode()
}

fn library_studio_interior() -> String {
    // 1:#1d1b29 wall_dark  2:#dfd7c8 wall_crm   3:#5c4230 wainscot   4:#cfa674 floor_a
    // 5:#c29967 floor_b    6:#472d1c mahogany   7:#2d4f82 rug_blue   8:#ebc765 rug_gold
    // 9:#d14343 book_red   a:#3aa69b book_teal  b:#f7f4eb canvas_wh  c:#e67c3e paint_or
    // d:#9ad4ff win_sky    e:#734c31 oak_mid    f:#5c9e54 plant_grn
    let mut c = make_interior_shell_48(
        &[
            "#1d1b29", "#dfd7c8", "#5c4230", "#cfa674", "#c29967", "#472d1c", "#2d4f82",
            "#ebc765", "#d14343", "#3aa69b", "#f7f4eb", "#e67c3e", "#9ad4ff", "#734c31",
            "#5c9e54",
        ],
        1,
        2,
        3,
        4,
        5,
        7,
    );
    // Tall skylight studio window on north wall
    c.rect(19, 2, 10, 6, 1);
    c.rect(20, 3, 8, 4, 13);
    c.vline(24, 3, 6, 1);
    // Flanking mahogany bookcases packed with jewel-toned volumes
    for bx in [3isize, 31] {
        c.rect(bx, 2, 14, 8, 1);
        c.rect(bx + 1, 3, 12, 6, 6);
        c.hline(bx + 1, bx + 12, 5, 14);
        c.hline(bx + 1, bx + 12, 8, 14);
        for (i, x) in (bx + 1..bx + 12).step_by(2).enumerate() {
            c.rect(x, 3, 1, 2, [9, 8, 10, 12, 7][i % 5]);
            c.rect(x, 6, 1, 2, [10, 9, 7, 8, 12][i % 5]);
        }
    }
    // West wall bookcase + plush crimson reading armchair + tiny side table
    c.rect(3, 13, 6, 18, 1);
    c.rect(4, 14, 4, 16, 6);
    for (i, y) in (15..29).step_by(3).enumerate() {
        c.hline(5, 7, y, [9, 10, 8, 12, 7][i % 5]);
    }
    c.rect(4, 34, 7, 7, 1);
    c.rect(5, 35, 5, 5, 9);
    c.rect(6, 36, 3, 3, 8);
    // East Art Studio corner: large easel + painting + drafting desk + potted fern
    c.rect(35, 13, 9, 9, 1);
    c.rect(36, 14, 7, 7, 11);
    c.hline(36, 42, 15, 13);
    c.hline(36, 42, 16, 13);
    c.hline(36, 42, 18, 15);
    c.hline(36, 42, 19, 15);
    c.set(38, 17, 9);
    c.set(40, 15, 8);
    c.rect(34, 26, 10, 11, 1);
    c.rect(35, 27, 8, 9, 14);
    c.rect(36, 28, 4, 5, 11);
    c.set(41, 28, 9);
    c.set(41, 30, 10);
    c.set(41, 32, 12);
    c.set(41, 34, 8);
    c.circle(40.5, 41.0, 2.5, 2.2, 15);
    // Royal-blue & gold ornate reading rug in center
    c.rect(14, 17, 17, 17, 7);
    c.stroke_rect(15, 18, 15, 15, 8);
    c.rect(18, 21, 9, 9, 7);
    c.stroke_rect(19, 22, 7, 7, 8);
    c.encode()
}

// ---------------------------------------------------------------------------
// 4. Victorian Inn (48x48 painted-lady Queen Anne: turret, gingerbread gable, porch)
// ---------------------------------------------------------------------------
fn village_inn_exterior() -> String {
    // 1 outline  2 mint shadow  3 mint  4 cream trim  5 cream shadow  6 rose accent
    // 7 slate dark  8 slate mid  9 slate light  a window bright  b window glow
    // c wood dark  d wood mid  e garden green  f gold
    let mut c = Canvas::new(
        48,
        48,
        &[
            "#1c1a1d", "#5f8d85", "#8fbdb2", "#f3ead6", "#cdc1a3", "#b5495e", "#3b3f55",
            "#5c6180", "#8489a8", "#fff3b8", "#eaa944", "#5a3a26", "#8a5a36", "#3f7a3f",
            "#e0b13c",
        ],
    );

    // Hipped slate roof over the middle section
    c.shingled_roof(21, 9, 17, 4, 8, 1, 7, 8, 9, 5);

    // Upper-storey walls (mint fish-scale-free clapboard)
    c.rect(14, 17, 32, 13, 1);
    c.rect(15, 17, 30, 12, 3);
    for y in (18..29).step_by(2) {
        c.hline(15, 44, y, 2);
    }

    // --- Right front gable with gingerbread bargeboard ---
    for y in 3..=16isize {
        let hw = ((y - 3) * 9 + 6) / 13 + 1;
        let x0 = 36 - hw;
        let x1 = 36 + hw;
        for x in x0..=x1 {
            let from_edge = (x - x0).min(x1 - x);
            let col = if from_edge == 0 {
                1
            } else if from_edge == 1 {
                if x < 36 {
                    9
                } else {
                    8
                }
            } else if from_edge == 2 {
                4
            } else if from_edge == 3 && y % 2 == 0 {
                4 // gingerbread drops
            } else if y > 12 {
                // Rose fish-scale shingles: rows of little scallops
                if y % 2 == 0 && (x + (y / 2) % 2 * 2) % 4 == 0 {
                    4
                } else {
                    6
                }
            } else {
                3
            };
            c.set(x, y, col);
        }
    }
    c.hline(26, 46, 17, 1);
    // Round attic window
    c.circle(36.0, 10.5, 2.2, 2.2, 1);
    c.circle(36.0, 10.5, 1.3, 1.3, 10);
    c.set(36, 11, 11);
    // Finial
    c.vline(36, 0, 2, 15);

    // Paired tall sash windows upstairs (gable section) + one in the middle section
    for x0 in [29, 38, 19] {
        c.rect(x0, 18, 6, 10, 1);
        c.rect(x0 + 1, 19, 4, 8, 11);
        c.rect(x0 + 1, 19, 4, 3, 10);
        c.hline(x0 + 1, x0 + 4, 23, 4);
        c.hline(x0 - 1, x0 + 6, 17, 4);
        c.set(x0 + 2, 16, 6);
        c.set(x0 + 3, 16, 6);
    }

    // --- Turret on the left: witch's-hat slate roof, rose scallop band, round tower ---
    for y in 1..=13isize {
        let hw = (y * 7 + 6) / 13;
        let x0 = 8 - hw;
        let x1 = 8 + hw;
        for x in x0..=x1 {
            let col = if x == x0 || x == x1 {
                1
            } else if (x + (y % 2)) % 2 == 0 {
                7
            } else if x < 8 {
                9
            } else {
                8
            };
            c.set(x, y, col);
        }
    }
    c.set(8, 0, 15);
    c.hline(0, 16, 14, 1);
    c.rect(1, 15, 15, 3, 6);
    for x in (2..15).step_by(2) {
        c.set(x, 16, 4);
    }
    c.rect(1, 18, 15, 26, 1);
    c.rect(2, 18, 13, 25, 3);
    c.vline(13, 18, 42, 2);
    c.vline(14, 18, 42, 2);
    for y in (19..42).step_by(2) {
        c.hline(2, 12, y, 2);
    }
    // Turret window upstairs
    for y0 in [20] {
        c.rect(5, y0, 6, 8, 1);
        c.rect(6, y0 + 1, 4, 6, 11);
        c.rect(6, y0 + 1, 4, 2, 10);
        c.vline(7, y0 + 1, y0 + 6, 4);
        c.hline(4, 11, y0 - 1, 4);
    }
    c.hline(2, 14, 29, 4);
    c.hline(2, 14, 30, 5);

    // INN sign on the turret's ground floor
    c.rect(1, 33, 15, 8, 1);
    c.rect(2, 34, 13, 6, 6);
    c.hline(2, 14, 34, 4);
    let tw = Canvas::text_width("INN");
    c.text(2 + (13 - tw) / 2, 35, "INN", 4);
    c.hline(1, 15, 43, 1);

    // --- Ground floor behind a spindled porch ---
    c.rect(15, 30, 31, 14, 3);
    c.hline(15, 45, 30, 2);
    // Bay window (right)
    c.rect(29, 33, 15, 9, 1);
    c.rect(30, 34, 13, 7, 11);
    c.rect(30, 34, 13, 3, 10);
    c.vline(33, 34, 40, 4);
    c.vline(39, 34, 40, 4);
    // Front door with glass and brass lamp
    c.rect(19, 33, 7, 11, 1);
    c.rect(20, 34, 5, 10, 13);
    c.rect(21, 35, 3, 3, 10);
    c.set(23, 39, 15);
    c.set(17, 34, 15);
    c.set(17, 35, 11);
    // Porch roof with cream edge and spindle frieze
    c.rect(14, 29, 33, 3, 1);
    c.hline(15, 45, 30, 8);
    c.hline(15, 45, 31, 4);
    for x in (15..46).step_by(2) {
        c.set(x, 32, 4);
    }
    // Turned porch posts
    for x in [15, 27, 45] {
        c.vline(x, 32, 42, 4);
        c.set(x, 36, 5);
    }
    // Railing with balusters, gap at the steps
    for (x0, x1) in [(15isize, 18isize), (27, 45)] {
        c.hline(x0, x1, 39, 4);
        for x in (x0..=x1).step_by(2) {
            c.vline(x, 40, 42, 4);
        }
        c.hline(x0, x1, 43, 5);
    }
    // Steps and porch floor
    c.hline(14, 46, 43, 1);
    c.rect(18, 43, 9, 4, 1);
    c.hline(19, 25, 44, 4);
    c.hline(19, 25, 45, 5);
    // Rose bushes
    c.circle(45.5, 44.0, 2.0, 1.8, 14);
    c.set(45, 43, 6);
    c.set(46, 44, 6);
    c.circle(16.0, 45.0, 1.8, 1.5, 14);
    c.set(16, 44, 6);
    c.encode()
}

fn village_inn_interior() -> String {
    // 1:#221712 wall_dark  2:#e3d0b1 plaster    3:#6e4427 wainscot   4:#cca16c floor_a
    // 5:#bf945f floor_b    6:#5c6069 stone_dk   7:#8b909c stone_hi   8:#e85822 fire_or
    // 9:#ffd954 fire_gold  a:#b83535 quilt_red  b:#f7f4ed pillow_wh  c:#4a2b17 oak_dark
    // d:#7d4e2b oak_mid    e:#a85d28 rug_amber  f:#3e8048 plant_grn
    let mut c = make_interior_shell_48(
        &[
            "#221712", "#e3d0b1", "#6e4427", "#cca16c", "#bf945f", "#5c6069", "#8b909c",
            "#e85822", "#ffd954", "#b83535", "#f7f4ed", "#4a2b17", "#7d4e2b", "#a85d28",
            "#3e8048",
        ],
        1,
        2,
        3,
        4,
        5,
        14,
    );
    // Grand river-stone hearth & crackling fireplace along north center
    c.rect(16, 1, 16, 9, 1);
    c.rect(17, 2, 14, 7, 6);
    for x in (18..30).step_by(3) {
        c.rect(x, 3, 2, 2, 7);
    }
    c.rect(20, 5, 8, 4, 1);
    c.rect(21, 6, 6, 3, 8);
    c.rect(22, 7, 4, 2, 9);
    c.set(23, 6, 9);
    c.set(25, 6, 9);
    c.rect(18, 9, 12, 2, 7);
    // Warm amber hearth rug glowing softly in front of fireplace
    c.rect(17, 13, 14, 7, 14);
    c.stroke_rect(18, 14, 12, 5, 9);
    c.rect(21, 15, 6, 3, 8);

    // Rustic Tavern Tap Bar + round stools on west side
    c.rect(3, 10, 8, 13, 1);
    c.rect(4, 11, 6, 11, 13);
    c.rect(5, 12, 4, 9, 12);
    c.rect(5, 13, 3, 2, 9);
    c.rect(5, 18, 3, 2, 11);
    for sy in [13isize, 18] {
        c.rect(12, sy, 2, 3, 12);
        c.set(12, sy + 1, 13);
    }
    // Communal oak banquet table with benches on south-west
    c.rect(5, 28, 12, 9, 1);
    c.rect(6, 29, 10, 7, 13);
    c.rect(7, 30, 8, 5, 3);
    c.set(9, 32, 9);
    c.set(13, 32, 11);
    c.rect(7, 26, 8, 2, 12);
    c.rect(7, 37, 8, 2, 12);

    // Two cozy timber-frame guest beds on east side with plump pillows, quilts & glowing bedside lamps
    for by in [11isize, 26] {
        c.rect(34, by, 10, 12, 1);
        c.rect(35, by + 1, 8, 10, 12);
        c.rect(36, by + 2, 6, 3, 11);
        c.rect(36, by + 5, 6, 5, 10);
        c.hline(36, 41, by + 6, 9);
        c.rect(29, by + 1, 4, 4, 1);
        c.rect(30, by + 2, 2, 2, 13);
        c.set(31, by + 2, 9);
    }
    c.circle(6.5, 42.0, 2.5, 2.2, 15);
    c.encode()
}

// ---------------------------------------------------------------------------
// Pre-stocked Starter Shop Items (16x16 crisp high-detail pixel art)
// ---------------------------------------------------------------------------
fn item_coffee_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1e161b", "#faf4eb", "#dfd3c1", "#6b3e24", "#b57445", "#ffffff"],
    );
    c.set(6, 2, 6);
    c.set(7, 1, 6);
    c.set(10, 2, 6);
    c.set(9, 1, 6);
    c.rect(3, 4, 9, 9, 1);
    c.rect(4, 5, 7, 2, 4);
    c.hline(5, 8, 5, 5);
    c.rect(4, 7, 7, 5, 2);
    c.rect(9, 7, 2, 5, 3);
    c.rect(12, 6, 3, 5, 1);
    c.rect(12, 7, 2, 3, 2);
    c.set(12, 8, 0);
    c.rect(2, 13, 11, 2, 1);
    c.hline(3, 11, 13, 2);
    c.encode()
}

fn item_croissant_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#291910", "#a85f1f", "#de8d35", "#f7ba5c", "#ffe29c"],
    );
    c.circle(8.0, 8.5, 5.5, 3.6, 3);
    c.circle(8.0, 7.6, 4.2, 2.3, 4);
    c.circle(7.6, 7.0, 2.3, 1.3, 5);
    c.rect(2, 9, 3, 3, 2);
    c.rect(11, 9, 3, 3, 2);
    c.vline(6, 6, 10, 2);
    c.vline(10, 6, 10, 2);
    c.rect(6, 11, 4, 2, 0);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_lantern_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1a1b22", "#8f621e", "#d6a038", "#ffdf6b", "#fff9cc"],
    );
    c.stroke_rect(6, 1, 4, 3, 1);
    c.rect(5, 3, 6, 2, 2);
    c.rect(4, 4, 8, 2, 3);
    c.rect(5, 6, 6, 6, 4);
    c.rect(6, 7, 4, 4, 5);
    c.vline(4, 6, 11, 2);
    c.vline(11, 6, 11, 2);
    c.rect(4, 12, 8, 2, 2);
    c.hline(5, 10, 12, 3);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_compass_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1a1b22", "#9e6f24", "#e0b14a", "#f7f3e4", "#d93d36", "#3a76c7"],
    );
    c.rect(6, 1, 4, 2, 2);
    c.circle(8.0, 9.0, 5.5, 5.5, 2);
    c.circle(8.0, 9.0, 4.6, 4.6, 3);
    c.circle(8.0, 9.0, 3.6, 3.6, 4);
    c.vline(8, 6, 8, 5);
    c.set(9, 7, 5);
    c.vline(8, 10, 12, 6);
    c.set(7, 11, 6);
    c.set(8, 9, 2);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_sketchbook_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#191a24", "#2c4978", "#4d78ba", "#f7f3e6", "#e05252", "#f5c842"],
    );
    c.rect(3, 2, 10, 12, 2);
    c.rect(4, 3, 8, 10, 3);
    c.rect(5, 4, 6, 6, 4);
    c.rect(6, 5, 2, 2, 5);
    c.rect(8, 6, 2, 2, 6);
    c.hline(4, 11, 12, 4);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_pie_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#291910", "#a65b20", "#de8d3a", "#ffcf6e", "#f7f3e8"],
    );
    c.set(6, 2, 5);
    c.set(9, 3, 5);
    c.circle(8.0, 10.0, 6.0, 3.6, 5);
    c.circle(8.0, 9.4, 5.2, 3.0, 2);
    c.circle(8.0, 8.8, 4.5, 2.3, 3);
    for (x, y) in [(6, 8), (8, 8), (10, 8), (7, 9), (9, 9)] {
        c.set(x, y, 4);
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_watch_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1e1912", "#8f6520", "#d9a944", "#fae396", "#f7f3e6", "#3d3328"],
    );
    c.stroke_rect(6, 1, 4, 3, 2);
    c.rect(7, 3, 2, 2, 3);
    c.circle(8.0, 9.5, 5.0, 5.0, 2);
    c.circle(8.0, 9.5, 4.1, 4.1, 3);
    c.circle(8.0, 9.5, 3.1, 3.1, 5);
    c.vline(8, 7, 9, 6);
    c.hline(8, 10, 9, 6);
    c.set(6, 7, 4);
    c.set(7, 6, 4);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_glove_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#24160e", "#7a4424", "#ad6538", "#d48d56", "#f2dfc0"],
    );
    c.circle(8.0, 9.0, 5.0, 5.0, 2);
    c.circle(7.6, 8.6, 4.1, 4.1, 3);
    // Fingers & web lacing
    c.rect(3, 4, 3, 5, 3);
    c.rect(6, 3, 3, 5, 4);
    c.rect(9, 4, 3, 5, 3);
    c.rect(12, 6, 2, 4, 2);
    c.rect(5, 8, 5, 4, 2);
    c.hline(5, 9, 9, 5);
    c.vline(7, 6, 8, 5);
    c.rect(6, 13, 5, 2, 2);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_apple_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1d1414", "#8c2424", "#cf3c34", "#f26b5c", "#59a148", "#f7f3e4"],
    );
    // Stem & leaf
    c.vline(8, 2, 4, 1);
    c.rect(9, 2, 3, 2, 5);
    c.set(10, 3, 5);
    // Crisp apple body
    c.circle(6.8, 9.0, 3.6, 4.4, 3);
    c.circle(9.2, 9.0, 3.6, 4.4, 2);
    c.circle(7.0, 8.5, 2.8, 3.6, 3);
    c.rect(5, 6, 2, 2, 4);
    c.set(5, 6, 6);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_guitar_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#21140e", "#6e3b1f", "#b8743a", "#e6ab62", "#f5ebd6", "#42342a"],
    );
    // Diagonal neck & headstock (top-right to bottom-left)
    c.rect(11, 2, 3, 3, 6);
    for i in 0..6 {
        c.rect(10 - i, 4 + i, 2, 2, 6);
    }
    // Acoustic body
    c.circle(6.2, 10.6, 4.2, 3.8, 3);
    c.circle(6.2, 10.6, 3.3, 3.0, 4);
    c.circle(8.4, 8.6, 2.6, 2.4, 3);
    // Soundhole & bridge
    c.circle(6.8, 9.8, 1.3, 1.3, 1);
    c.rect(4, 11, 2, 1, 2);
    c.set(7, 8, 5);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_keys_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1e1a18", "#9e7424", "#e3b642", "#fff0a6", "#424a59", "#d64842"],
    );
    // Key fob + keyring + brass key blade
    c.rect(3, 5, 5, 6, 6);
    c.rect(4, 6, 3, 2, 5);
    c.stroke_rect(6, 3, 4, 4, 3);
    c.circle(8.0, 4.5, 2.0, 1.5, 4);
    c.rect(8, 7, 2, 7, 3);
    c.rect(10, 10, 3, 2, 2);
    c.rect(10, 13, 2, 1, 3);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_telescope_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1b1614", "#784e1e", "#c99438", "#f7dc7a", "#7ec4f2", "#e8f7ff"],
    );
    // Diagonal brass spyglass
    for i in 0..9 {
        let w = if i < 3 { 4 } else if i < 6 { 3 } else { 2 };
        c.rect(2 + i, 10 - i, w, 3, if i % 3 == 0 { 2 } else { 3 });
    }
    c.rect(2, 10, 3, 3, 5);
    c.set(3, 11, 6);
    c.rect(10, 2, 3, 2, 4);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_hymnal_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1f1414", "#6e1c24", "#a82d38", "#e8bd54", "#faf5e6", "#d6ccb4"],
    );
    c.rect(3, 2, 10, 12, 2);
    c.rect(4, 3, 8, 10, 3);
    c.hline(4, 11, 12, 5);
    c.hline(5, 10, 13, 6);
    // Gold cross on cover
    c.vline(8, 5, 10, 4);
    c.hline(6, 10, 7, 4);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_bouquet_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1a1e16", "#3d7a42", "#62ab58", "#cf3248", "#f56c84", "#f0e3c7"],
    );
    // Paper wrap & stems
    c.rect(6, 10, 4, 4, 6);
    c.rect(5, 9, 6, 2, 3);
    c.vline(7, 6, 9, 2);
    c.vline(9, 6, 9, 2);
    // Lush red & pink rose blooms
    c.circle(6.0, 5.5, 2.5, 2.3, 4);
    c.circle(10.0, 5.5, 2.5, 2.3, 4);
    c.circle(8.0, 4.0, 2.8, 2.5, 5);
    c.set(8, 3, 4);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_skillet_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#141518", "#343740", "#555a66", "#878c99", "#b5743c"],
    );
    // Heavy cast-iron pan + handle
    c.circle(6.5, 9.5, 4.8, 4.0, 2);
    c.circle(6.5, 9.0, 3.6, 2.9, 3);
    c.hline(5, 8, 8, 4);
    for i in 0..5 {
        c.rect(10 + i, 6 - i / 2, 2, 2, 2);
    }
    c.set(14, 4, 5);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn item_jam_art() -> String {
    let mut c = Canvas::new(
        16,
        16,
        &["#1e141a", "#7c1f48", "#c23b72", "#f085ab", "#faf3e8", "#d94f4f"],
    );
    // Cloth bonnet lid + ribbon + glossy berry jar
    c.rect(4, 2, 8, 3, 5);
    c.hline(4, 11, 4, 6);
    c.rect(3, 5, 10, 9, 2);
    c.rect(4, 6, 8, 7, 3);
    c.rect(5, 7, 2, 5, 4);
    c.rect(5, 8, 6, 4, 5);
    c.hline(6, 9, 10, 3);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

#[allow(clippy::too_many_arguments)]
fn place_shop_item(
    world: &mut World,
    hx: usize,
    hy: usize,
    rx: f32,
    ry: f32,
    name: &str,
    category: &str,
    description: &str,
    art: String,
    hold_style: &str,
    anim_motion: &str,
) {
    let (clean_rx, clean_ry) = world
        .interior_plane(hx, hy)
        .map(|plane| plane.nearest_ground_norm(rx, ry))
        .unwrap_or((rx.clamp(0.2, 0.8), ry.clamp(0.2, 0.8)));
    let id = world.next_custom_id;
    world.next_custom_id = world.next_custom_id.saturating_add(1);
    let rarity = crate::world::ItemRarity::roll(&mut world.rng);
    let display_name =
        crate::world::format_item_name_with_rarity(name, category, hold_style, rarity);
    let abilities = crate::combat::assign_weapon_abilities(
        &display_name,
        category,
        hold_style,
        rarity,
        id as u64,
    );
    world.world_items.push(WorldItem {
        id,
        item: CustomItem {
            id,
            name: display_name,
            category: category.to_string(),
            description: description.to_string(),
            qty: 1,
            art,
            hold_style: hold_style.to_string(),
            anim_frames: Vec::new(),
            anim_fps: 0,
            anim_motion: anim_motion.to_string(),
            rarity,
            abilities,
        },
        x: hx as f32 + 0.5,
        y: hy as f32 + 0.5,
        inside_home: Some((hx, hy, clean_rx, clean_ry)),
    });
}

/// True where a road may be laid: dry land inside the map margins, not under a shop.
fn road_can_go(world: &World, x: isize, y: isize) -> bool {
    if x < 2 || y < 2 || x >= WORLD_W as isize - 2 || y >= WORLD_H as isize - 2 {
        return false;
    }
    let (ux, uy) = (x as usize, y as usize);
    if !world.tile(ux, uy).is_land_walkable() {
        return false;
    }
    !world.custom_structures.iter().any(|cs| {
        custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
            .map(|(x0, y0, x1, y1)| ux >= x0 && ux <= x1 && uy >= y0 && uy <= y1)
            .unwrap_or(false)
    })
}

/// Rank of a laid surface: where two meet, the higher one stays (asphalt over dirt path over
/// garden beds over bare ground).
fn surface_rank(kind: TileKind) -> u8 {
    match kind {
        TileKind::Road => 3,
        TileKind::Path => 2,
        TileKind::Farmland => 1,
        _ => 0,
    }
}

/// Lays one tile of `kind` (asphalt, dirt path or garden bed), if it may go there and
/// nothing laid there already outranks it: where a path meets a street, the street wins.
fn paint_tile(world: &mut World, x: isize, y: isize, kind: TileKind) {
    if !road_can_go(world, x, y) {
        return;
    }
    let idx = y as usize * WORLD_W + x as usize;
    if surface_rank(world.tiles[idx]) > surface_rank(kind) {
        return;
    }
    world.tiles[idx] = kind;
    world.resource_hp[idx] = 0;
    world.fire[idx] = 0;
}

/// Fills the rectangle `x0..=x1` x `y0..=y1` with `kind`.
fn paint_rect(world: &mut World, x0: isize, y0: isize, x1: isize, y1: isize, kind: TileKind) {
    for y in y0.min(y1)..=y0.max(y1) {
        for x in x0.min(x1)..=x0.max(x1) {
            paint_tile(world, x, y, kind);
        }
    }
}

/// Two-lane east-west road on rows `y` and `y + 1` from `x0` to `x1` (inclusive).
fn paint_road_ew(world: &mut World, x0: isize, x1: isize, y: isize) {
    paint_rect(world, x0, y, x1, y + 1, TileKind::Road);
}

/// A walkway two tiles wide through `points` (each the top-left of the 2x2 brush; consecutive
/// points share a row or a column, so the walk turns square corners).
fn paint_walk(world: &mut World, kind: TileKind, points: &[(isize, isize)]) {
    for pair in points.windows(2) {
        let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
        debug_assert!(ax == bx || ay == by, "walk legs must be straight: {:?}", pair);
        paint_rect(world, ax.min(bx), ay.min(by), ax.max(bx) + 1, ay.max(by) + 1, kind);
    }
}

/// A winding lane through `points` (tile coordinates), drawn as a smooth Catmull-Rom curve
/// through every point with a round brush of radius `radius` tiles, so it bends like a country
/// path instead of turning square corners.
fn paint_lane(world: &mut World, kind: TileKind, points: &[(isize, isize)], radius: f32) {
    if points.len() < 2 {
        return;
    }
    let p = |i: isize| {
        let i = i.clamp(0, points.len() as isize - 1) as usize;
        (points[i].0 as f32 + 0.5, points[i].1 as f32 + 0.5)
    };
    let reach = radius.ceil() as isize;
    for seg in 0..points.len() as isize - 1 {
        let (p0, p1, p2, p3) = (p(seg - 1), p(seg), p(seg + 1), p(seg + 2));
        let len = ((p2.0 - p1.0).powi(2) + (p2.1 - p1.1).powi(2)).sqrt();
        let steps = (len * 4.0).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let cr = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            let (cx, cy) = (cr(p0.0, p1.0, p2.0, p3.0), cr(p0.1, p1.1, p2.1, p3.1));
            let (tx, ty) = (cx.floor() as isize, cy.floor() as isize);
            for y in ty - reach..=ty + reach {
                for x in tx - reach..=tx + reach {
                    let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    if dx * dx + dy * dy <= radius * radius {
                        paint_tile(world, x, y, kind);
                    }
                }
            }
        }
    }
}

/// Puts a piece of decor on bare ground (grass, or a redwood it replaces): never on a street,
/// a path or a garden bed, nor under a building. Returns whether it went down.
fn put_decor(world: &mut World, x: isize, y: isize, kind: TileKind) -> bool {
    if !road_can_go(world, x, y) {
        return false;
    }
    let idx = y as usize * WORLD_W + x as usize;
    if !matches!(world.tiles[idx], TileKind::Plains | TileKind::Forest) {
        return false;
    }
    world.tiles[idx] = kind;
    world.resource_hp[idx] = 0;
    world.fire[idx] = 0;
    if kind.is_sprite_decor() {
        clear_trees_in_front(world, x, y);
    }
    true
}

/// Fells redwoods standing just in front of a piece of standing decor, whose crowns would
/// hide it (a redwood's crown reaches ~5.6 tiles above its trunk).
fn clear_trees_in_front(world: &mut World, x: isize, y: isize) {
    for ny in y + 1..=y + 5 {
        for nx in x - 1..=x + 1 {
            if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                continue;
            }
            let idx = ny as usize * WORLD_W + nx as usize;
            if world.tiles[idx] == TileKind::Forest {
                world.tiles[idx] = TileKind::Plains;
                world.resource_hp[idx] = 0;
            }
        }
    }
}

/// Decor over the rectangle `x0..=x1` x `y0..=y1` (flower beds, fence runs).
fn decor_rect(world: &mut World, x0: isize, y0: isize, x1: isize, y1: isize, kind: TileKind) {
    for y in y0.min(y1)..=y0.max(y1) {
        for x in x0.min(x1)..=x0.max(x1) {
            put_decor(world, x, y, kind);
        }
    }
}

/// A picket fence round a front yard: along row `front` from column `x0` to `x1`, and up both
/// sides to row `back`. Where a walk crosses it the fence leaves a gate.
fn yard_fence(world: &mut World, x0: isize, x1: isize, back: isize, front: isize) {
    decor_rect(world, x0, front, x1, front, TileKind::PicketFence);
    decor_rect(world, x0, back, x0, front, TileKind::PicketFence);
    decor_rect(world, x1, back, x1, front, TileKind::PicketFence);
}

/// Dresses the town (see step 7 of `seed_classic_village`); `(vx, vy)` is the square's centre.
fn dress_the_town(world: &mut World, vx: isize, vy: isize) {
    use TileKind::*;
    let put = |world: &mut World, kind: TileKind, spots: &[(isize, isize)]| {
        for &(dx, dy) in spots {
            put_decor(world, vx + dx, vy + dy, kind);
        }
    };
    let rect = |world: &mut World, kind: TileKind, dx0: isize, dy0: isize, dx1: isize, dy1: isize| {
        decor_rect(world, vx + dx0, vy + dy0, vx + dx1, vy + dy1, kind);
    };

    // The square: lamps where the walks come in off the ring and at its outer corners, benches
    // facing the cross walk, a flower bed on each lawn and a shrub in each corner.
    put(world, LampPost, &[
        (-2, -8), (1, -8), (-2, 9), (1, 9), (-14, -1), (-14, 2), (14, -1), (14, 2),
        (-17, -11), (17, -11), (-17, 12), (17, 12),
    ]);
    put(world, Bench, &[(-9, -1), (-9, 2), (9, -1), (9, 2)]);
    rect(world, FlowerBed, -9, -7, -5, -6);
    rect(world, FlowerBed, 4, -7, 8, -6);
    rect(world, FlowerBed, -9, 6, -5, 7);
    rect(world, FlowerBed, 4, 6, 8, 7);
    put(world, Bush, &[(-14, -8), (14, -8), (-14, 9), (14, 9)]);

    // Main Street: lamps down both sides, and the welcome sign off the highway.
    put(world, LampPost, &[(-2, -27), (1, -27), (-2, -19), (1, -19), (-2, -14), (1, -14)]);
    put(world, WelcomeSign, &[(5, -27)]);

    // Downtown: planters by the coffee house's and the library's doors, a bench outside the
    // coffee house, barrels by the General Store and the antique shop.
    put(world, Planter, &[(-12, -12), (-7, -12), (12, -23), (15, -23), (11, -12)]);
    put(world, Bench, &[(-5, -12), (17, -23)]);
    put(world, Barrel, &[(6, -12), (-13, -24)]);

    // On the highway: barrels and a woodpile at the Loggers Bar, a barrel at the Gun Shop.
    put(world, Barrel, &[(-23, -37), (-22, -37), (14, -37)]);
    put(world, Woodpile, &[(-34, -37)]);

    // The inn: a flower bed and planters by its walk, a bench out front.
    rect(world, FlowerBed, -32, 1, -30, 2);
    put(world, Planter, &[(-26, 1)]);
    put(world, Bench, &[(-23, 1)]);

    // The church: shrubs either side of its walk.
    put(world, Bush, &[(-37, -16), (-32, -16)]);

    // The Town Hall's and the school's flagpoles; picnic tables and a bench at the school;
    // benches by the ball field.
    put(world, Flagpole, &[(30, 6), (43, 21)]);
    put(world, PicnicTable, &[(44, 24), (47, 22)]);
    put(world, Bench, &[(34, 23), (53, 23), (62, 23)]);

    // The houses: a picket-fenced front yard with flower beds and a mailbox for the cottage;
    // a clipped hedge across the front of the Lurve Mansion's grounds, lamps either side of its
    // walk, a mailbox by the gate and flower beds by its steps; shrubs and a mailbox at the ranch house.
    yard_fence(world, vx - 24, vx - 15, vy + 15, vy + 23);
    rect(world, FlowerBed, -23, 21, -22, 22);
    rect(world, FlowerBed, -17, 21, -16, 22);
    put(world, Mailbox, &[(-21, 24)]);
    for dx in (-44..=-28).filter(|dx| !(-39..=-34).contains(dx)) {
        put(world, Bush, &[(dx, 26)]);
    }
    put(world, LampPost, &[(-39, 26), (-34, 26)]);
    put(world, Mailbox, &[(-41, 27)]);
    rect(world, FlowerBed, -43, 23, -40, 24);
    rect(world, FlowerBed, -33, 23, -30, 24);
    put(world, Bush, &[(13, 24), (18, 24)]);
    put(world, Mailbox, &[(17, 25)]);

    // The old trailer: a woodpile, a rusty barrel and a boulder.
    put(world, Woodpile, &[(-63, 32)]);
    put(world, Barrel, &[(-54, 33)]);
    put(world, Boulder, &[(-62, 36)]);

    // The community garden: a picket fence round its beds and a scarecrow in them.
    decor_rect(world, vx - 17, vy + 41, vx - 4, vy + 41, PicketFence);
    decor_rect(world, vx - 17, vy + 35, vx - 17, vy + 41, PicketFence);
    decor_rect(world, vx - 4, vy + 35, vx - 4, vy + 41, PicketFence);
    let (sx, sy) = ((vx - 11) as usize, (vy + 37) as usize);
    if world.tile(sx, sy) == Farmland {
        world.tiles[sy * WORLD_W + sx] = Scarecrow;
        clear_trees_in_front(world, sx as isize, sy as isize);
    }
}

/// More redwoods through the town: groves out in the meadows, trees along the lanes and
/// redwoods standing about between the buildings in the middle of town, on the same 2-tile grid the game draws redwoods on. A tree only goes where
/// its trunk is clear of every path and its crown (about 2 tiles wide, reaching ~6 tiles up)
/// hangs over no street, building or standing decor. The square keeps its own four trees.
fn plant_town_redwoods(world: &mut World, vx: isize, vy: isize) {
    let seed = world.seed;
    let tile = |world: &World, x: isize, y: isize| -> Option<TileKind> {
        (x >= 0 && y >= 0 && x < WORLD_W as isize && y < WORLD_H as isize)
            .then(|| world.tile(x as usize, y as usize))
    };
    let lots: Vec<(isize, isize, isize, isize)> = world
        .custom_structures
        .iter()
        .filter_map(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint))
        .map(|(x0, y0, x1, y1)| (x0 as isize, y0 as isize, x1 as isize, y1 as isize))
        .collect();
    let can_stand = |world: &World, x: isize, y: isize| -> bool {
        if x < 3 || y < 3 || x >= WORLD_W as isize - 3 || y >= WORLD_H as isize - 3 {
            return false;
        }
        if tile(world, x, y) != Some(TileKind::Plains) {
            return false;
        }
        // The square and the garden keep their own look
        if (x - vx).abs() <= 18 && (y - vy).abs() <= 13 {
            return false;
        }
        // Trunk a tile back from every path, street and garden bed
        for ny in y - 1..=y + 1 {
            for nx in x - 1..=x + 1 {
                if matches!(tile(world, nx, ny), Some(TileKind::Road | TileKind::Path | TileKind::Farmland)) {
                    return false;
                }
            }
        }
        // Crown over no street (and no tree right in front of one), and over no lamp, bench,
        // fence or flower bed; the meadows' wildflowers may grow under it
        for ny in y - 6..=y + 2 {
            for nx in x - 2..=x + 2 {
                let Some(t) = tile(world, nx, ny) else { continue };
                if t == TileKind::Road && (nx - x).abs() <= 1 && ny >= y - 5 {
                    return false;
                }
                if t.is_decor() && t != TileKind::Wildflowers {
                    return false;
                }
            }
        }
        // Clear of the buildings: beside, above, and well in front of them
        !lots.iter().any(|&(x0, y0, x1, y1)| x >= x0 - 2 && x <= x1 + 2 && y >= y0 - 2 && y <= y1 + 6)
    };
    for cy in (0..WORLD_H as isize).step_by(2) {
        for cx in (0..WORLD_W as isize).step_by(2) {
            if (cx - vx).abs() > 80 || (cy - vy).abs() > 52 {
                continue;
            }
            let h = (cx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (cy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ seed;
            let h = (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let h = h ^ (h >> 32);
            let (x, y) = (cx + (h & 1) as isize, cy + ((h >> 1) & 1) as isize);
            let grove = crate::world::fbm(x as f32 * 0.075 + 17.0, y as f32 * 0.075 + 4.0, seed ^ 0x6E_D600D);
            let in_grove = grove > 0.64 && (h >> 8) % 2 == 0;
            let mut near_lane = false;
            'look: for ny in y - 3..=y + 3 {
                for nx in x - 3..=x + 3 {
                    if tile(world, nx, ny) == Some(TileKind::Path) {
                        near_lane = true;
                        break 'look;
                    }
                }
            }
            let by_lane = near_lane && (h >> 16) % 12 == 0;
            let in_town = (x - vx).abs() <= 48 && (y - vy).abs() <= 36 && (h >> 24) % 16 == 0;
            if (in_grove || by_lane || in_town) && can_stand(world, x, y) {
                let idx = y as usize * WORLD_W + x as usize;
                world.tiles[idx] = TileKind::Forest;
                world.resource_hp[idx] = TileKind::Forest.initial_resource_charges();
            }
        }
    }
}

/// Wildflower patches, boulders and shrubs scattered over the town's open meadows: only on
/// grass at least two tiles from any path or street and well clear of every lot.
fn scatter_meadow_decor(world: &mut World, vx: isize, vy: isize) {
    let mut state = world.seed ^ 0x5eed_dec0_u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let open_meadow = |world: &World, x: isize, y: isize| -> bool {
        if x < 4 || y < 4 || x >= WORLD_W as isize - 4 || y >= WORLD_H as isize - 4 {
            return false;
        }
        if world.tile(x as usize, y as usize) != TileKind::Plains {
            return false;
        }
        for ny in y - 2..=y + 2 {
            for nx in x - 2..=x + 2 {
                let t = world.tile(nx as usize, ny as usize);
                let crowded = t.is_decor() && t != TileKind::Wildflowers;
                if t == TileKind::Road || t == TileKind::Path || t == TileKind::Farmland || crowded {
                    return false;
                }
            }
        }
        !world.custom_structures.iter().any(|cs| {
            custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
                .map(|(x0, y0, x1, y1)| {
                    x >= x0 as isize - 3
                        && x <= x1 as isize + 3
                        && y >= y0 as isize - 3
                        && y <= y1 as isize + 4
                })
                .unwrap_or(false)
        })
    };
    // Wildflower patches: ragged blobs a few tiles across
    let mut patches = 0;
    for _ in 0..400 {
        if patches >= 16 {
            break;
        }
        let x = vx - 70 + (next() % 141) as isize;
        let y = vy - 44 + (next() % 92) as isize;
        if (x - vx).abs() <= 18 && (y - vy).abs() <= 13 {
            continue;
        }
        if !open_meadow(world, x, y) {
            continue;
        }
        let r = 1.4 + (next() % 10) as f32 * 0.12;
        let reach = r.ceil() as isize;
        for ny in y - reach..=y + reach {
            for nx in x - reach - 1..=x + reach + 1 {
                let (dx, dy) = ((nx - x) as f32 / 1.4, (ny - y) as f32);
                if dx * dx + dy * dy <= r * r && next() % 5 != 0 && open_meadow(world, nx, ny) {
                    put_decor(world, nx, ny, TileKind::Wildflowers);
                }
            }
        }
        patches += 1;
    }
    // Boulders and shrubs, one at a time
    for (kind, want) in [(TileKind::Boulder, 12), (TileKind::Bush, 10)] {
        let mut n = 0;
        for _ in 0..600 {
            if n >= want {
                break;
            }
            let x = vx - 70 + (next() % 141) as isize;
            let y = vy - 44 + (next() % 92) as isize;
            if (x - vx).abs() <= 18 && (y - vy).abs() <= 13 {
                continue;
            }
            let hidden = (y + 1..=y + 6).any(|ny| {
                (x - 1..=x + 1).any(|nx| world.tile(nx as usize, ny as usize) == TileKind::Forest)
            });
            if !hidden && open_meadow(world, x, y) && put_decor(world, x, y, kind) {
                n += 1;
            }
        }
    }
}

/// Fells redwoods that would stand on a road's verge or hang over it: one tile either side and
/// above each road tile, five below it (a redwood's crown reaches ~5.6 tiles above its trunk),
/// and the same around and in front of every shop. Dirt paths are left alone: a tree
/// may lean over a garden walk.
fn clear_trees_around_roads_and_shops(world: &mut World) {
    let mut clear: Vec<(isize, isize, isize, isize)> = Vec::new();
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            if world.tiles[y * WORLD_W + x] == TileKind::Road {
                let (x, y) = (x as isize, y as isize);
                clear.push((x - 1, y - 1, x + 1, y + 5));
            }
        }
    }
    for cs in &world.custom_structures {
        if let Some((x0, y0, x1, y1)) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint) {
            clear.push((x0 as isize - 1, y0 as isize - 1, x1 as isize + 1, y1 as isize + 5));
        }
    }
    for (x0, y0, x1, y1) in clear {
        for y in y0.max(0)..=y1.min(WORLD_H as isize - 1) {
            for x in x0.max(0)..=x1.min(WORLD_W as isize - 1) {
                let idx = y as usize * WORLD_W + x as usize;
                if world.tiles[idx] == TileKind::Forest {
                    world.tiles[idx] = TileKind::Plains;
                    world.resource_hp[idx] = 0;
                }
            }
        }
    }
}

/// Clears the town's meadow out of the redwoods: a rounded box round `(vx, vy)` with a ragged
/// edge, and a few thickets left standing in its outer reaches. The empty worlds off the map's
/// edges get the same kind of clearing.
fn clear_town_meadow(world: &mut World, vx: isize, vy: isize) {
    let seed = world.seed;
    for y in 0..WORLD_H as isize {
        for x in 0..WORLD_W as isize {
            let u = ((x - (vx + 1)) as f32 / 72.0).abs();
            let v = ((y - (vy + 2)) as f32 / 48.0).abs();
            let r = u * u * u + v * v * v;
            let edge = 0.82
                + 0.36
                    * crate::world::fbm(
                        x as f32 * 0.09 + 5.0,
                        y as f32 * 0.09 + 9.0,
                        seed ^ 0x70_57EE,
                    );
            if r >= edge {
                continue;
            }
            let thicket = r > 0.50
                && crate::world::fbm(
                    x as f32 * 0.16 + 41.0,
                    y as f32 * 0.16 + 3.0,
                    seed ^ 0x6_80FE,
                ) > 0.62;
            let idx = y as usize * WORLD_W + x as usize;
            let new = if thicket {
                TileKind::Forest
            } else {
                TileKind::Plains
            };
            world.tiles[idx] = new;
            world.resource_hp[idx] = new.initial_resource_charges();
        }
    }
}

/// One building in the town plan.
struct Lot {
    name: &'static str,
    /// Anchor (bottom-centre of the lot) relative to the centre of the town square.
    dx: isize,
    dy: isize,
    footprint: u8,
    exterior: fn() -> String,
    interior: fn() -> String,
}

/// The town plan (19 buildings), matching Edward's `norcal-town` layout on the 240x150 map,
/// relative to the centre of the town square (`(vx, vy)` in [`seed_classic_village`]).
const TOWN_PLAN: [Lot; 19] = [
    Lot { name: "Loggers Bar", dx: -27, dy: -36, footprint: 3, exterior: te::loggers_bar_exterior, interior: te::loggers_bar_interior },
    Lot { name: "Gun Shop", dx: 10, dy: -36, footprint: 3, exterior: te::gun_shop_exterior, interior: te::gun_shop_interior },
    Lot { name: "Car Dealership", dx: 40, dy: -36, footprint: 4, exterior: te::car_dealership_exterior, interior: te::car_dealership_interior },
    Lot { name: "Antique Shop", dx: -15, dy: -25, footprint: 3, exterior: te::antique_shop_exterior, interior: te::antique_shop_interior },
    Lot { name: "Library & Studio", dx: 14, dy: -24, footprint: 3, exterior: library_studio_exterior, interior: library_studio_interior },
    Lot { name: "Redwood Coffee", dx: -9, dy: -13, footprint: 3, exterior: cafe_exterior, interior: cafe_interior },
    Lot { name: "General Store", dx: 9, dy: -13, footprint: 3, exterior: general_store_exterior, interior: general_store_interior },
    Lot { name: "Pioneer Bank", dx: 24, dy: -13, footprint: 3, exterior: te::bank_exterior, interior: te::bank_interior },
    Lot { name: "Community Church", dx: -34, dy: -18, footprint: 3, exterior: te::church_exterior, interior: te::church_interior },
    Lot { name: "Victorian Inn", dx: -27, dy: 0, footprint: 3, exterior: village_inn_exterior, interior: village_inn_interior },
    Lot { name: "Town Park", dx: 0, dy: 3, footprint: 4, exterior: te::town_park_exterior, interior: te::town_park_interior },
    Lot { name: "Town Hall", dx: 26, dy: 3, footprint: 4, exterior: te::town_hall_exterior, interior: te::town_hall_interior },
    Lot { name: "Water Tower", dx: 36, dy: -14, footprint: 4, exterior: te::water_tower_exterior, interior: te::water_tower_interior },
    Lot { name: "Elementary School", dx: 38, dy: 19, footprint: 4, exterior: te::school_exterior, interior: te::school_interior },
    Lot { name: "Baseball Field", dx: 58, dy: 21, footprint: 4, exterior: te::baseball_field_exterior, interior: te::baseball_field_interior },
    Lot { name: "Lurve Mansion", dx: -36, dy: 21, footprint: 4, exterior: te::mansion_exterior, interior: te::mansion_interior },
    Lot { name: "Yellow Cottage", dx: -19, dy: 19, footprint: 3, exterior: te::yellow_cottage_exterior, interior: te::yellow_cottage_interior },
    Lot { name: "Ranch House", dx: 16, dy: 23, footprint: 3, exterior: te::ranch_house_exterior, interior: te::ranch_house_interior },
    Lot { name: "Old Trailer", dx: -58, dy: 33, footprint: 3, exterior: te::old_trailer_exterior, interior: te::old_trailer_interior },
];

/// Row of the highway and column of Main Street, relative to the centre of the square.
const HIGHWAY_DY: isize = -32;
const MAIN_STREET_DX: isize = -1;

/// Redwoods planted inside the town, relative to the centre of the square.
const TOWN_TREES: [(isize, isize); 34] = [
    (-12, -2), (12, -2), (-12, 9), (12, 9),
    (-25, -9), (-22, -8), (-24, -6),
    (22, 10), (24, 13), (20, 15),
    (-30, 12), (-27, 10), (-9, 14), (-11, 17),
    (-64, 26), (-62, 23), (-66, 30),
    (29, 25), (32, 27), (44, 19),
    (22, -24), (24, -21), (20, -19),
    (-40, -27), (-38, -24), (-42, -23),
    (44, -12), (47, -9), (45, -6), (50, -14),
    (-46, 6), (-43, 8), (-48, 10),
    (8, 36),
];

/// Seeds the Classic Village (a small inland Northern California town on the 240x150 map):
/// - Clears a broad meadow for the town out of the redwoods, ragged at the edges
/// - Places 19 buildings, each with a 48x48 exterior and our 1280x800 5-room interior
/// - Lays the asphalt highway + dealership forecourt, dirt square/Main Street/winding lanes, and garden
/// - Dresses the town with 15 decor types, interior redwoods, and meadow wildflowers/boulders/shrubs
/// - Stocks all 16 interactive 16x16 starter items cleanly on Ground floor cells
/// - Keeps Population = 0 (zero NPCs; 100% AI-agent controlled)
pub fn seed_classic_village(world: &mut World) {
    let (vx, vy) = ((WORLD_W / 2) as isize, (WORLD_H / 2) as isize + 1);

    // 1. Clear a meadow for the town out of the redwoods.
    clear_town_meadow(world, vx, vy);
    for &(dx, dy) in &TOWN_TREES {
        let (x, y) = (vx + dx, vy + dy);
        if x >= 2 && y >= 2 && x < WORLD_W as isize - 2 && y < WORLD_H as isize - 2 {
            let idx = y as usize * WORLD_W + x as usize;
            world.tiles[idx] = TileKind::Forest;
            world.resource_hp[idx] = TileKind::Forest.initial_resource_charges();
        }
    }

    // 2. Put up the 19 buildings.
    let mut placed: Vec<(&'static str, usize, usize)> = Vec::new();
    for lot in &TOWN_PLAN {
        let x = (vx + lot.dx).clamp(4, WORLD_W as isize - 5) as usize;
        let y = (vy + lot.dy).clamp(4, WORLD_H as isize - 5) as usize;
        let Ok(id) = world.place_custom_structure(
            "Village".to_string(),
            lot.name.to_string(),
            x,
            y,
            lot.footprint,
            (lot.exterior)(),
            Vec::new(),
            0,
            "none".to_string(),
            Some((lot.interior)()),
        ) else {
            continue;
        };
        if let Some(cs) = world.custom_structures.iter().find(|s| s.id == id) {
            placed.push((lot.name, cs.x, cs.y));
        }
    }
    let home_of = |name: &str| placed.iter().find(|p| p.0 == name).map(|p| (p.1, p.2));

    // 3. Stock the town venues with all 16 interactive 16x16 starter items.
    if let Some((hx, hy)) = home_of("Redwood Coffee") {
        place_shop_item(world, hx, hy, 0.35, 0.40, "Hot Coffee", "food",
            "Freshly brewed village espresso", item_coffee_art(), "tool", "none");
        place_shop_item(world, hx, hy, 0.65, 0.40, "Warm Croissant", "food",
            "Flaky golden pastry from Redwood Coffee", item_croissant_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("General Store") {
        place_shop_item(world, hx, hy, 0.44, 0.45, "Village Lantern", "tool",
            "Warm brass lantern for evening strolls", item_lantern_art(), "torch", "flicker");
        place_shop_item(world, hx, hy, 0.58, 0.45, "Field Compass", "tool",
            "Brass explorer compass from the General Store", item_compass_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Library & Studio") {
        place_shop_item(world, hx, hy, 0.52, 0.68, "Art Sketchbook", "tool",
            "Leather sketchbook and brush from the Studio", item_sketchbook_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Victorian Inn") {
        place_shop_item(world, hx, hy, 0.46, 0.52, "Honey Pie", "food",
            "Warm honey lattice pie fresh from the Inn hearth", item_pie_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Antique Shop") {
        place_shop_item(world, hx, hy, 0.48, 0.58, "Antique Watch", "treasure",
            "Heirloom brass pocket watch ticking softly", item_watch_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Baseball Field") {
        place_shop_item(world, hx, hy, 0.50, 0.64, "Baseball Glove", "gear",
            "Well-oiled leather catcher's mitt", item_glove_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Elementary School") {
        place_shop_item(world, hx, hy, 0.50, 0.50, "Chalk & Apple", "food",
            "Crisp orchard apple left on the teacher's desk", item_apple_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Loggers Bar") {
        place_shop_item(world, hx, hy, 0.22, 0.78, "Acoustic Guitar", "instrument",
            "Worn cedar dreadnought from the Loggers Bar stage", item_guitar_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Car Dealership") {
        place_shop_item(world, hx, hy, 0.80, 0.34, "Car Keys", "tool",
            "Red fob keys to the showroom coupe", item_keys_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Water Tower") {
        place_shop_item(world, hx, hy, 0.16, 0.24, "Brass Telescope", "tool",
            "Valley-view brass spyglass from the Observation Deck", item_telescope_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Community Church") {
        place_shop_item(world, hx, hy, 0.14, 0.34, "Hymnal Book", "book",
            "Gold-leaf choir hymnal from the Pastor's Study", item_hymnal_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Town Park") {
        place_shop_item(world, hx, hy, 0.83, 0.32, "Rose Bouquet", "gift",
            "Freshly cut roses from the Botanical Conservatory", item_bouquet_art(), "mascot", "none");
    }
    if let Some((hx, hy)) = home_of("Lurve Mansion") {
        place_shop_item(world, hx, hy, 0.82, 0.30, "Cast Iron Skillet", "tool",
            "Seasoned heirloom skillet from the Lurve Mansion kitchen", item_skillet_art(), "tool", "none");
    }
    if let Some((hx, hy)) = home_of("Yellow Cottage") {
        place_shop_item(world, hx, hy, 0.16, 0.30, "Berry Jam", "food",
            "Homemade blackberry jam jar from the Cottage kitchen", item_jam_art(), "mascot", "none");
    }

    // 4. Asphalt: the highway and the dealership's forecourt. Everything off the highway is
    //    dirt, starting with Main Street, which runs from it down to the square.
    let at = |dx: isize, dy: isize| (vx + dx, vy + dy);
    let dirt = TileKind::Path;
    paint_road_ew(world, 3, WORLD_W as isize - 4, vy + HIGHWAY_DY);
    paint_rect(world, vx + 34, vy - 35, vx + 46, vy - 33, TileKind::Road);
    paint_rect(world, vx + MAIN_STREET_DX, vy + HIGHWAY_DY + 2, vx + MAIN_STREET_DX + 1, vy - 11, dirt);

    // 5. The town square: a dirt ring round the lawn, and walks crossing it to the gazebo.
    paint_rect(world, vx - 16, vy - 10, vx + 16, vy - 9, dirt);
    paint_rect(world, vx - 16, vy + 10, vx + 16, vy + 11, dirt);
    paint_rect(world, vx - 16, vy - 10, vx - 15, vy + 11, dirt);
    paint_rect(world, vx + 15, vy - 10, vx + 16, vy + 11, dirt);
    paint_rect(world, vx - 1, vy - 8, vx, vy - 5, dirt);
    paint_rect(world, vx - 1, vy + 4, vx, vy + 9, dirt);
    paint_rect(world, vx - 14, vy, vx - 5, vy + 1, dirt);
    paint_rect(world, vx + 4, vy, vx + 14, vy + 1, dirt);
    // Downtown walks: from the shop doors to the square or to Main Street, and the inn's.
    paint_walk(world, dirt, &[at(-10, -12), at(-10, -11)]);
    paint_walk(world, dirt, &[at(8, -12), at(8, -11)]);
    // The bank's front walk, down to the lane from the water tower.
    paint_walk(world, dirt, &[at(23, -12), at(23, -9)]);
    paint_walk(world, dirt, &[at(-16, -24), at(-16, -22), at(-3, -22)]);
    paint_walk(world, dirt, &[at(13, -23), at(13, -22), at(1, -22)]);
    paint_walk(world, dirt, &[at(-28, 1), at(-28, 2), at(-18, 2)]);

    // 6. Winding dirt lanes between the square and everything round it, short straight walks
    //    from the doors down to them, and trails that run on into the woods.
    paint_lane(world, dirt, &[at(-1, 12), at(-1, 20), at(0, 26)], 1.3);
    paint_lane(
        world,
        dirt,
        &[at(0, 26), at(-9, 28), at(-19, 27), at(-29, 29), at(-37, 29), at(-46, 31), at(-52, 34), at(-57, 36)],
        1.5,
    );
    paint_lane(
        world,
        dirt,
        &[at(0, 26), at(9, 28), at(16, 27), at(26, 29), at(37, 27), at(47, 28), at(57, 26), at(66, 28), at(78, 25), at(92, 27), at(102, 27), at(110, 27)],
        1.5,
    );
    paint_walk(world, dirt, &[at(-20, 20), at(-20, 26)]);
    paint_walk(world, dirt, &[at(-37, 22), at(-37, 28)]);
    paint_walk(world, dirt, &[at(15, 24), at(15, 26)]);
    paint_walk(world, dirt, &[at(37, 20), at(37, 26)]);
    paint_walk(world, dirt, &[at(57, 22), at(57, 25)]);
    paint_walk(world, dirt, &[at(-59, 34), at(-56, 34)]);
    // The trail past the trailer runs on south to the edge of the map (the way to South Woods).
    paint_lane(world, dirt, &[at(-57, 36), at(-60, 44), at(-56, 52), at(-60, 62), at(-60, 64)], 1.1);
    paint_walk(world, dirt, &[at(-61, 62), at(-61, 66)]);
    paint_walk(world, dirt, &[at(-35, -17), at(-35, -15)]);
    paint_lane(world, dirt, &[at(-34, -14), at(-28, -12), at(-22, -11), at(-17, -9)], 1.3);
    paint_lane(world, dirt, &[at(-34, -14), at(-43, -16), at(-52, -13), at(-62, -15), at(-76, -12)], 1.1);
    paint_walk(world, dirt, &[at(25, 4), at(25, 6), at(17, 6)]);
    paint_walk(world, dirt, &[at(35, -13), at(35, -11)]);
    paint_lane(world, dirt, &[at(35, -10), at(28, -9), at(21, -8), at(17, -8)], 1.3);
    paint_lane(world, dirt, &[at(17, 6), at(23, 8), at(27, 14), at(32, 20), at(36, 22)], 1.2);
    paint_rect(world, vx - 32, vy - 35, vx - 22, vy - 33, dirt);
    paint_rect(world, vx + 5, vy - 35, vx + 15, vy - 33, dirt);
    // The east lane's last stretch to the edge of the map (the second way to East Highway).
    paint_walk(world, dirt, &[at(108, 27), at(113, 27)]);
    // The ways off the map: the town is the north-west corner of the grid, so they go east (the
    // highway and the trail past the stadium) and south, each to a world of its own (see `ways`).
    // The highway's west end runs off the edge too, on out of the country.
    ways::lay_ways_out_of_town(world);
    paint_walk(world, dirt, &[at(-10, 29), at(-10, 32)]);
    paint_rect(world, vx - 17, vy + 33, vx - 4, vy + 34, dirt);
    paint_rect(world, vx - 16, vy + 35, vx - 5, vy + 40, TileKind::Farmland);

    clear_trees_around_roads_and_shops(world);

    // 7. Decor
    dress_the_town(world, vx, vy);

    // 8. More redwoods
    plant_town_redwoods(world, vx, vy);

    // 9. Wildflowers, boulders, shrubs in open meadows
    scatter_meadow_decor(world, vx, vy);

    world.events.clear();
    world.push_event(
        "* Town founded — Main Street runs down from the highway to the town square and its park, with the Town Hall, the inn and the church round it, the Pioneer Bank by the General Store, and the gun shop out on the highway; the lane south of the square winds west past the houses to the old trailer and east to the school and the ball field!"
            .to_string(),
    );
}

#[cfg(test)]
mod tree_tests {
    use crate::world::{TileKind, World, WorldGenConfig, WORLD_H, WORLD_W};

    fn trees_in_town(world: &World) -> (usize, usize, usize) {
        let (vx, vy) = ((WORLD_W / 2) as isize, (WORLD_H / 2) as isize + 1);
        let (mut core, mut meadow, mut cells) = (0, 0, 0);
        for cy in (0..WORLD_H as isize).step_by(2) {
            for cx in (0..WORLD_W as isize).step_by(2) {
                let (dx, dy) = (cx - vx, cy - vy);
                if dx.abs() > 64 || dy.abs() > 42 {
                    continue;
                }
                let tree = (0..2).any(|oy| {
                    (0..2).any(|ox| world.tile((cx + ox) as usize, (cy + oy) as usize) == TileKind::Forest)
                });
                let in_core = dx.abs() <= 48 && dy.abs() <= 34;
                if in_core {
                    cells += 1;
                }
                if tree {
                    meadow += 1;
                    if in_core {
                        core += 1;
                    }
                }
            }
        }
        (core, cells, meadow)
    }

    #[test]
    fn no_redwood_on_a_lot_or_over_a_street() {
        for seed in [7u64, 11, 42, 1234, 99999, 31337] {
            let w = World::generate_empty_with_config(seed, &WorldGenConfig::classic());
            let lots: Vec<_> = w
                .custom_structures
                .iter()
                .filter_map(|cs| {
                    crate::world::custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
                        .map(|r| (cs.name.clone(), r))
                })
                .collect();
            for y in 0..WORLD_H {
                for x in 0..WORLD_W {
                    if w.tile(x, y) != TileKind::Forest {
                        continue;
                    }
                    for (name, (x0, y0, x1, y1)) in &lots {
                        assert!(
                            !(x >= *x0 && x <= *x1 && y >= *y0 && y <= *y1),
                            "seed {}: redwood on the {} lot at ({}, {})",
                            seed,
                            name,
                            x,
                            y
                        );
                    }
                    for ny in y.saturating_sub(5)..=(y + 1).min(WORLD_H - 1) {
                        for nx in x.saturating_sub(1)..=(x + 1).min(WORLD_W - 1) {
                            assert_ne!(
                                w.tile(nx, ny),
                                TileKind::Road,
                                "seed {}: redwood at ({}, {}) hangs over the street",
                                seed,
                                x,
                                y
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn trees_stay_where_the_map_put_them() {
        let mut w = World::generate_empty_with_config(7, &WorldGenConfig::classic());
        let count = |w: &World| (0..WORLD_W * WORLD_H).filter(|&i| w.tiles[i] == TileKind::Forest).count();
        let before = count(&w);
        for _ in 0..3000 {
            w.tick();
        }
        assert_eq!(count(&w), before);
    }

    #[test]
    fn the_middle_of_town_stays_open() {
        for seed in [7u64, 11, 42, 1234, 99999] {
            let w = World::generate_empty_with_config(seed, &WorldGenConfig::classic());
            let (core, cells, _) = trees_in_town(&w);
            let share = core as f32 / cells as f32;
            assert!(share <= 0.11, "seed {}: {:.0}% of the middle of town is trees", seed, 100.0 * share);
            assert!(core >= 40, "seed {}: only {} redwoods left in town", seed, core);
        }
    }
}
