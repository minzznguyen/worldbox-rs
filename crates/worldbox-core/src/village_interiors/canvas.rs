//! High-resolution (`80x50` tiles at `16 px/tile` = `1280x800` RGBA) multi-room interior
//! canvas and 3/4-perspective Stardew/RPG architectural builder.
//!
//! When `render_pixels == false`, zero RGBA memory is allocated and only the compact
//! `80x50` (`4,000`-cell) `PlaneGrid` is populated for cached server collision & pathfinding.

use crate::world::{CellState, PlaneGrid};

pub const INTERIOR_TILES_W: usize = 80;
pub const INTERIOR_TILES_H: usize = 50;
pub const INTERIOR_PX_PER_TILE: usize = 16;
pub const INTERIOR_W: usize = INTERIOR_TILES_W * INTERIOR_PX_PER_TILE; // 1280
pub const INTERIOR_H: usize = INTERIOR_TILES_H * INTERIOR_PX_PER_TILE; // 800

#[inline]
pub(super) fn tile_hash(x: usize, y: usize) -> usize {
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

#[inline]
pub(super) fn shade(c: [u8; 4], delta: i16) -> [u8; 4] {
    [
        (c[0] as i16 + delta).clamp(0, 255) as u8,
        (c[1] as i16 + delta).clamp(0, 255) as u8,
        (c[2] as i16 + delta).clamp(0, 255) as u8,
        c[3],
    ]
}

#[inline]
pub(super) fn blend(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let inv = 1.0 - t;
    [
        (a[0] as f32 * inv + b[0] as f32 * t) as u8,
        (a[1] as f32 * inv + b[1] as f32 * t) as u8,
        (a[2] as f32 * inv + b[2] as f32 * t) as u8,
        255,
    ]
}

#[derive(Clone, Copy)]
pub(super) struct RoomPalette {
    pub outline: [u8; 4],
    pub wall_top: [u8; 4],
    pub plaster: [u8; 4],
    pub plaster_hi: [u8; 4],
    pub wainscot_top: [u8; 4],
    pub wainscot_mid: [u8; 4],
    pub wainscot_dk: [u8; 4],
    pub trim: [u8; 4],
    pub mat_main: [u8; 4],
    pub mat_trim: [u8; 4],
}

#[derive(Clone, Copy)]
pub(super) enum FloorStyle {
    Hardwood {
        a: [u8; 4],
        b: [u8; 4],
        grain: [u8; 4],
    },
    CheckeredTile {
        a: [u8; 4],
        b: [u8; 4],
        grout: [u8; 4],
    },
    StoneTile {
        base: [u8; 4],
        hi: [u8; 4],
        lo: [u8; 4],
        grout: [u8; 4],
    },
    Carpet {
        main: [u8; 4],
        pattern: [u8; 4],
        accent: [u8; 4],
    },
    Terrazzo {
        base: [u8; 4],
        speck_a: [u8; 4],
        speck_b: [u8; 4],
    },
    Turf {
        a: [u8; 4],
        b: [u8; 4],
        stripe: [u8; 4],
    },
    InfieldDirt {
        base: [u8; 4],
        pebble: [u8; 4],
    },
    DeckPlanks {
        a: [u8; 4],
        b: [u8; 4],
        seam: [u8; 4],
    },
}

/// What stands in a room with its back at one row of its cells, to be drawn over anybody behind it.
pub struct RoomFront {
    /// The row, of the room's 50. Whoever's above it is behind this. (50 is hung up over everybody.)
    pub row: usize,
    /// Where it goes in the room's picture, its size, and its pixels.
    pub at: (usize, usize),
    pub size: (usize, usize),
    pub px: Vec<[u8; 4]>,
}

const FLAT: u8 = 0;
const UP: u8 = 1;
const OVER: u8 = 2;
/// And bedclothes, over whoever's in the bed: this, and the row of cells they come down to.
const COVERS: u8 = 100;
/// On a layer of [`HiResRoom::at_size`]: nothing's been drawn here, or only a tint.
const BARE: u8 = 255;
const TINT: u8 = 254;

pub(super) struct HiResRoom {
    pub px: Vec<[u8; 4]>,
    pub cells: Vec<CellState>,
    pub render_pixels: bool,
    /// What each pixel is of: the floor and what's lying on it, something standing, or something
    /// hung overhead ([`FLAT`], [`UP`], [`OVER`]).
    how: Vec<u8>,
    /// The same, of what's being drawn just now.
    drawing: u8,
    /// Where the slot machines stand, for their lights to flash.
    pub slots: Vec<(isize, isize)>,
    /// Everything that can be sat on: what it is, and the pixel in the middle of whoever's on it.
    pub seats: Vec<(&'static str, isize, isize)>,
    /// Things there are to do something with, in the houses people have built: what each is, and the
    /// cells it's on (left, top, width and height).
    pub things: Vec<(&'static str, (isize, isize, isize, isize))>,
    /// If this is a layer of [`HiResRoom::at_size`], what's been stood on it: left, right, foot, and
    /// how deep, in pixels.
    layer: Option<Vec<(f32, f32, f32, f32)>>,
}

impl HiResRoom {
    pub fn new(render_pixels: bool) -> Self {
        Self {
            px: if render_pixels {
                vec![[0, 0, 0, 255]; INTERIOR_W * INTERIOR_H]
            } else {
                Vec::new()
            },
            cells: vec![CellState::Occupied; INTERIOR_TILES_W * INTERIOR_TILES_H],
            render_pixels,
            how: vec![FLAT; if render_pixels { INTERIOR_W * INTERIOR_H } else { 0 }],
            drawing: UP,
            slots: Vec::new(),
            things: Vec::new(),
            seats: Vec::new(),
            layer: None,
        }
    }

    /// Draws something `k` times the size it draws itself, about the point (`x`, `y`) it stands at, and
    /// takes up that much less of the floor. (Things are drawn by eye; this puts them in scale with the
    /// people, who are [`PERSON_PX`](crate::village::scale::PERSON_PX) tall in here.)
    pub fn at_size(&mut self, k: f32, x: f32, y: f32, draw: impl FnOnce(&mut Self)) {
        let mut layer = Self::new(self.render_pixels);
        layer.how.fill(BARE);
        layer.drawing = self.drawing;
        layer.layer = Some(Vec::new());
        draw(&mut layer);
        let to = |v: f32, o: f32| o + (v - o) * k;
        for (x0, x1, foot, deep) in layer.layer.take().unwrap_or_default() {
            self.stood_on(to(x0, x), to(x1, x), to(foot, y), (deep * k).max(4.0));
        }
        for (what, sx, sy) in layer.seats.drain(..) {
            self.seats.push((what, to(sx as f32, x) as isize, to(sy as f32, y) as isize));
        }
        if !self.render_pixels {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (INTERIOR_W, INTERIOR_H, 0, 0);
        for i in (0..layer.how.len()).filter(|&i| layer.how[i] != BARE) {
            let (px, py) = (i % INTERIOR_W, i / INTERIOR_W);
            (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px + 1), y1.max(py + 1));
        }
        if x1 == 0 {
            return;
        }
        let span = |a: usize, b: usize, o: f32, most: usize| (to(a as f32, o).floor().max(0.0) as usize, (to(b as f32, o).ceil() as usize).min(most));
        let ((ax, bx), (ay, by)) = (span(x0, x1, x, INTERIOR_W), span(y0, y1, y, INTERIOR_H));
        // Each pixel is the middling colour of those that come down to it, if most of them are drawn on.
        let from = |v: usize, o: f32, most: usize| {
            let at = |v: f32| (o + (v - o) / k).round().max(0.0) as usize;
            let a = at(v as f32).min(most - 1);
            a..at(v as f32 + 1.0).clamp(a + 1, most)
        };
        for py in ay..by {
            for px in ax..bx {
                let (mut n, mut solid, mut tinted, mut sum, mut tint, mut how) = (0u32, 0u32, 0u32, [0u32; 3], [0u32; 4], FLAT);
                for sy in from(py, y, INTERIOR_H) {
                    for sx in from(px, x, INTERIOR_W) {
                        let i = sy * INTERIOR_W + sx;
                        n += 1;
                        match layer.how[i] {
                            BARE => {}
                            TINT => {
                                tinted += 1;
                                (0..4).for_each(|c| tint[c] += layer.px[i][c] as u32);
                            }
                            h => {
                                solid += 1;
                                how = how.max(h);
                                (0..3).for_each(|c| sum[c] += layer.px[i][c] as u32);
                            }
                        }
                    }
                }
                let i = py * INTERIOR_W + px;
                if solid * 2 >= n {
                    let c = sum.map(|c| (c / solid) as u8);
                    self.px[i] = [c[0], c[1], c[2], 255];
                    self.how[i] = how;
                } else if tinted > 0 {
                    let c = tint.map(|c| (c / tinted) as u8);
                    self.tint_rect_px(px as isize, py as isize, 1, 1, [c[0], c[1], c[2], (c[3] as u32 * tinted / n) as u8]);
                }
            }
        }
    }

    /// Draws something that lies flat on the floor, for people to stand on.
    pub fn lying(&mut self, draw: impl FnOnce(&mut Self)) {
        let was = std::mem::replace(&mut self.drawing, FLAT);
        draw(self);
        self.drawing = was;
    }

    /// Draws something hung up high, for people to go under.
    pub fn hanging(&mut self, draw: impl FnOnce(&mut Self)) {
        let was = std::mem::replace(&mut self.drawing, OVER);
        draw(self);
        self.drawing = was;
    }

    /// Takes up the cells something small stands on: from `x0` to `x1` and `deep` back from its `foot`,
    /// in pixels.
    pub fn stood_on(&mut self, x0: f32, x1: f32, foot: f32, deep: f32) {
        if let Some(stood) = &mut self.layer {
            stood.push((x0, x1, foot, deep));
            return;
        }
        let cell = |v: f32| (v / INTERIOR_PX_PER_TILE as f32).floor() as isize;
        // (Those it's over the middle of, and at the least the one it's in the middle of.)
        let along = |a: f32, b: f32| (cell(a + 8.0), cell(b - 8.0).max(cell(a + 8.0).min(cell((a + b) / 2.0))));
        let ((tx0, tx1), (ty0, ty1)) = (along(x0, x1), along(foot - deep, foot));
        self.mark_tiles(tx0, ty0, tx1 - tx0 + 1, ty1 - ty0 + 1, CellState::Occupied);
    }

    /// Draws bedclothes that come down to this row of cells: over whoever's in the bed, and behind
    /// whoever's in front of it.
    pub fn covering(&mut self, row: isize, draw: impl FnOnce(&mut Self)) {
        let was = std::mem::replace(&mut self.drawing, COVERS + row.clamp(0, INTERIOR_TILES_H as isize - 1) as u8);
        draw(self);
        self.drawing = was;
    }

    /// Notes something to do something with.
    pub fn thing(&mut self, what: &'static str, tx: isize, ty: isize, tw: isize, th: isize) {
        self.things.push((what, (tx, ty, tw, th)));
    }

    /// Notes somewhere to sit.
    pub fn seat(&mut self, what: &'static str, x: isize, y: isize) {
        self.seats.push((what, x, y));
    }

    #[inline]
    pub fn set_px(&mut self, x: isize, y: isize, col: [u8; 4]) {
        if !self.render_pixels {
            return;
        }
        if x >= 0 && y >= 0 && (x as usize) < INTERIOR_W && (y as usize) < INTERIOR_H {
            self.px[y as usize * INTERIOR_W + x as usize] = col;
            self.how[y as usize * INTERIOR_W + x as usize] = self.drawing;
        }
    }

    pub fn rect_px(&mut self, x0: isize, y0: isize, w: isize, h: isize, col: [u8; 4]) {
        if !self.render_pixels || w <= 0 || h <= 0 {
            return;
        }
        let xa = x0.max(0) as usize;
        let xb = (x0 + w).min(INTERIOR_W as isize).max(0) as usize;
        let ya = y0.max(0) as usize;
        let yb = (y0 + h).min(INTERIOR_H as isize).max(0) as usize;
        for y in ya..yb {
            let row = y * INTERIOR_W;
            for x in xa..xb {
                self.px[row + x] = col;
                self.how[row + x] = self.drawing;
            }
        }
    }

    pub fn hline_px(&mut self, x0: isize, x1: isize, y: isize, col: [u8; 4]) {
        if !self.render_pixels || y < 0 || y >= INTERIOR_H as isize {
            return;
        }
        let xa = x0.min(x1).max(0) as usize;
        let xb = x0.max(x1).min(INTERIOR_W as isize - 1);
        if xb < 0 {
            return;
        }
        let row = y as usize * INTERIOR_W;
        for x in xa..=(xb as usize) {
            self.px[row + x] = col;
            self.how[row + x] = self.drawing;
        }
    }

    pub fn vline_px(&mut self, x: isize, y0: isize, y1: isize, col: [u8; 4]) {
        if !self.render_pixels || x < 0 || x >= INTERIOR_W as isize {
            return;
        }
        let ya = y0.min(y1).max(0) as usize;
        let yb = y0.max(y1).min(INTERIOR_H as isize - 1);
        if yb < 0 {
            return;
        }
        let ux = x as usize;
        for y in ya..=(yb as usize) {
            self.px[y * INTERIOR_W + ux] = col;
            self.how[y * INTERIOR_W + ux] = self.drawing;
        }
    }

    pub fn stroke_rect_px(&mut self, x0: isize, y0: isize, w: isize, h: isize, col: [u8; 4]) {
        if !self.render_pixels || w <= 0 || h <= 0 {
            return;
        }
        self.hline_px(x0, x0 + w - 1, y0, col);
        self.hline_px(x0, x0 + w - 1, y0 + h - 1, col);
        self.vline_px(x0, y0, y0 + h - 1, col);
        self.vline_px(x0 + w - 1, y0, y0 + h - 1, col);
    }

    pub fn tint_rect_px(&mut self, x0: isize, y0: isize, w: isize, h: isize, rgba: [u8; 4]) {
        if !self.render_pixels || w <= 0 || h <= 0 || rgba[3] == 0 {
            return;
        }
        let a = rgba[3] as u32;
        let inv = 255 - a;
        let xa = x0.max(0) as usize;
        let xb = (x0 + w).min(INTERIOR_W as isize).max(0) as usize;
        let ya = y0.max(0) as usize;
        let yb = (y0 + h).min(INTERIOR_H as isize).max(0) as usize;
        for y in ya..yb {
            let row = y * INTERIOR_W;
            for x in xa..xb {
                let dst = self.px[row + x];
                if self.layer.is_some() && self.how[row + x] >= TINT {
                    // (Nothing under it to tint, until this is put in the room.)
                    let over = if self.how[row + x] == TINT { dst[3] as u32 } else { 0 };
                    let mixed = |c: usize| ((rgba[c] as u32 * a + dst[c] as u32 * over) / (a + over)) as u8;
                    self.px[row + x] = [mixed(0), mixed(1), mixed(2), (255 - inv * (255 - over) / 255) as u8];
                    self.how[row + x] = TINT;
                    continue;
                }
                self.px[row + x] = [
                    ((rgba[0] as u32 * a + dst[0] as u32 * inv) / 255) as u8,
                    ((rgba[1] as u32 * a + dst[1] as u32 * inv) / 255) as u8,
                    ((rgba[2] as u32 * a + dst[2] as u32 * inv) / 255) as u8,
                    255,
                ];
            }
        }
    }

    pub fn ellipse_px(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: [u8; 4]) {
        if !self.render_pixels || rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let x0 = (cx - rx - 1.0).floor() as isize;
        let x1 = (cx + rx + 1.0).ceil() as isize;
        let y0 = (cy - ry - 1.0).floor() as isize;
        let y1 = (cy + ry + 1.0).ceil() as isize;
        for y in y0..=y1 {
            let dy = (y as f32 - cy) / ry;
            let dy2 = dy * dy;
            if dy2 > 1.0 {
                continue;
            }
            for x in x0..=x1 {
                let dx = (x as f32 - cx) / rx;
                if dx * dx + dy2 <= 1.0 {
                    self.set_px(x, y, col);
                }
            }
        }
    }

    pub fn round_rect_px(&mut self, x0: isize, y0: isize, w: isize, h: isize, r: isize, col: [u8; 4]) {
        if !self.render_pixels || w <= 0 || h <= 0 {
            return;
        }
        let rr = r.max(0).min(w / 2).min(h / 2);
        self.rect_px(x0 + rr, y0, w - rr * 2, h, col);
        self.rect_px(x0, y0 + rr, w, h - rr * 2, col);
        let rf = rr as f32;
        if rr > 0 {
            self.ellipse_px((x0 + rr) as f32, (y0 + rr) as f32, rf, rf, col);
            self.ellipse_px((x0 + w - rr - 1) as f32, (y0 + rr) as f32, rf, rf, col);
            self.ellipse_px((x0 + rr) as f32, (y0 + h - rr - 1) as f32, rf, rf, col);
            self.ellipse_px((x0 + w - rr - 1) as f32, (y0 + h - rr - 1) as f32, rf, rf, col);
        }
    }

    #[inline]
    pub fn set_tile(&mut self, tx: isize, ty: isize, st: CellState) {
        if tx >= 0 && ty >= 0 && (tx as usize) < INTERIOR_TILES_W && (ty as usize) < INTERIOR_TILES_H
        {
            self.cells[ty as usize * INTERIOR_TILES_W + tx as usize] = st;
        }
    }

    pub fn mark_tiles(&mut self, tx: isize, ty: isize, tw: isize, th: isize, st: CellState) {
        if let (Some(stood), CellState::Occupied) = (&mut self.layer, st) {
            let px = |t: isize| (t * INTERIOR_PX_PER_TILE as isize) as f32;
            stood.push((px(tx), px(tx + tw), px(ty + th), px(th)));
            return;
        }
        for y in ty..(ty + th) {
            for x in tx..(tx + tw) {
                self.set_tile(x, y, st);
            }
        }
    }

    /// Fills tile rectangle `[tx..tx+tw, ty..ty+th]` with a crisp 16x16 procedural floor texture
    /// AND marks every tile in the rectangle `CellState::Ground`.
    pub fn fill_floor(&mut self, tx: isize, ty: isize, tw: isize, th: isize, style: FloorStyle) {
        self.mark_tiles(tx, ty, tw, th, CellState::Ground);
        if !self.render_pixels || tw <= 0 || th <= 0 {
            return;
        }
        let x0 = (tx * INTERIOR_PX_PER_TILE as isize).max(0) as usize;
        let y0 = (ty * INTERIOR_PX_PER_TILE as isize).max(0) as usize;
        let x1 = ((tx + tw) * INTERIOR_PX_PER_TILE as isize)
            .min(INTERIOR_W as isize)
            .max(0) as usize;
        let y1 = ((ty + th) * INTERIOR_PX_PER_TILE as isize)
            .min(INTERIOR_H as isize)
            .max(0) as usize;

        for py in y0..y1 {
            let row = py * INTERIOR_W;
            let ty_i = py / INTERIOR_PX_PER_TILE;
            let sy = py % INTERIOR_PX_PER_TILE;
            for px in x0..x1 {
                let tx_i = px / INTERIOR_PX_PER_TILE;
                let sx = px % INTERIOR_PX_PER_TILE;
                let h = tile_hash(px, py);
                let col = match style {
                    FloorStyle::Hardwood { a, b, grain } => {
                        let plank_row = py / 8;
                        let local_y = py % 8;
                        let stagger = (plank_row % 3) * 11;
                        let is_h_seam = local_y == 0;
                        let is_v_seam = (px + stagger) % 32 == 0;
                        if is_h_seam || is_v_seam {
                            grain
                        } else if local_y == 1 {
                            shade(if (plank_row + (px + stagger) / 32) % 2 == 0 { a } else { b }, 8)
                        } else {
                            let base = if (plank_row + (px + stagger) / 32) % 2 == 0 {
                                a
                            } else {
                                b
                            };
                            let n = ((h & 3) as i16 - 1) * 3;
                            let knot = local_y == 4 && (px + stagger + plank_row * 7) % 47 == 0;
                            if knot {
                                grain
                            } else if local_y == 3 && (h & 7) == 0 {
                                shade(base, -6)
                            } else {
                                shade(base, n)
                            }
                        }
                    }
                    FloorStyle::CheckeredTile { a, b, grout } => {
                        let lx = px % 16;
                        let ly = py % 16;
                        if lx == 0 || ly == 0 {
                            grout
                        } else {
                            let cell_even = ((px / 16) + (py / 16)) % 2 == 0;
                            let base = if cell_even { a } else { b };
                            if lx == 1 || ly == 1 {
                                shade(base, 10)
                            } else if lx == 15 || ly == 15 {
                                shade(base, -10)
                            } else if lx == 3 && ly == 3 {
                                shade(base, 14)
                            } else {
                                shade(base, ((h & 3) as i16 - 1) * 2)
                            }
                        }
                    }
                    FloorStyle::StoneTile { base, hi, lo, grout } => {
                        let st_row = py / 16;
                        let stagger = if st_row % 2 == 0 { 0 } else { 8 };
                        let lx = (px + stagger) % 16;
                        let ly = py % 16;
                        let th_cell = tile_hash((px + stagger) / 16, st_row);
                        if lx == 0 || ly == 0 {
                            grout
                        } else {
                            let mut c = match th_cell % 3 {
                                0 => base,
                                1 => shade(base, 7),
                                _ => shade(base, -6),
                            };
                            if ly == 1 || lx == 1 {
                                c = blend(c, hi, 0.45);
                            } else if ly == 15 || lx == 15 {
                                c = blend(c, lo, 0.45);
                            } else if (h & 15) == 0 {
                                c = shade(c, -9);
                            } else if (h & 31) == 1 {
                                c = shade(c, 9);
                            }
                            c
                        }
                    }
                    FloorStyle::Carpet {
                        main,
                        pattern,
                        accent,
                    } => {
                        let mx = px % 16;
                        let my = py % 16;
                        let d = ((mx as isize - 8).abs() + (my as isize - 8).abs()) as usize;
                        let grain = ((h & 3) as i16 - 1) * 3;
                        let c = if d == 0 || d == 1 {
                            accent
                        } else if d == 6 || d == 7 {
                            pattern
                        } else if (mx + my) % 4 == 0 && (mx ^ my) & 2 != 0 {
                            shade(main, 6)
                        } else {
                            main
                        };
                        shade(c, grain)
                    }
                    FloorStyle::Terrazzo {
                        base,
                        speck_a,
                        speck_b,
                    } => {
                        let lx = px % 32;
                        let ly = py % 32;
                        if lx == 0 || ly == 0 {
                            shade(base, -18)
                        } else if (h % 29) == 0 {
                            speck_a
                        } else if (h % 37) == 0 {
                            speck_b
                        } else if lx == 1 || ly == 1 {
                            shade(base, 7)
                        } else {
                            shade(base, ((h & 3) as i16 - 1) * 2)
                        }
                    }
                    FloorStyle::Turf { a, b, stripe } => {
                        let mow = if (tx_i / 2) % 2 == 0 { a } else { b };
                        let n = ((h & 7) as i16 - 3) * 3;
                        let mut c = shade(mow, n);
                        if sy % 5 == 2 && (sx + tx_i * 3) % 7 == 0 {
                            c = shade(mow, 16);
                        } else if sy % 6 == 4 && (sx + ty_i * 5) % 9 == 0 {
                            c = shade(stripe, -10);
                        } else if tile_hash(tx_i, ty_i) % 11 == 0 && sx == 7 && sy == 8 {
                            c = [250, 232, 118, 255];
                        } else if tile_hash(tx_i, ty_i) % 13 == 0 && sx == 10 && sy == 5 {
                            c = [248, 246, 252, 255];
                        }
                        c
                    }
                    FloorStyle::InfieldDirt { base, pebble } => {
                        let n = ((h & 7) as i16 - 3) * 3;
                        if (h % 23) == 0 {
                            pebble
                        } else if (h % 31) == 0 {
                            shade(base, -14)
                        } else {
                            shade(base, n)
                        }
                    }
                    FloorStyle::DeckPlanks { a, b, seam } => {
                        let plank = px / 8;
                        let lx = px % 8;
                        if lx == 0 || (py + (plank % 2) * 16) % 32 == 0 {
                            seam
                        } else {
                            let base = if plank % 2 == 0 { a } else { b };
                            let nail = (lx == 2 || lx == 6) && (py + (plank % 2) * 16) % 32 == 2;
                            if nail {
                                shade(seam, -16)
                            } else if lx == 1 {
                                shade(base, 8)
                            } else {
                                shade(base, ((h & 3) as i16 - 1) * 3)
                            }
                        }
                    }
                };
                self.px[row + px] = col;
                self.how[row + px] = FLAT;
            }
        }
    }

    /// Paints a lush 3/4-perspective outer building shell:
    /// - Thick dark timber side walls (`tx=0`, `tx=79`), bottom wall (`ty=49`)
    /// - Tall 2-tile (`32 px`) north interior wall (`ty=0..2`) with plaster, crown molding & wainscoting
    /// - Default floor across `tx=1..79, ty=2..49`
    /// - Grand 6-tile-wide south entrance doorway at `tx=37..43, ty=48..50` + welcome mat
    pub fn build_shell(&mut self, pal: &RoomPalette, default_floor: FloorStyle) {
        // Fill outer frame
        self.rect_px(0, 0, INTERIOR_W as isize, INTERIOR_H as isize, pal.outline);
        // Subtle bevel trim around exterior rim
        self.stroke_rect_px(2, 2, INTERIOR_W as isize - 4, INTERIOR_H as isize - 4, pal.wainscot_dk);
        self.stroke_rect_px(6, 6, INTERIOR_W as isize - 12, INTERIOR_H as isize - 12, pal.wainscot_mid);
        self.stroke_rect_px(12, 12, INTERIOR_W as isize - 24, INTERIOR_H as isize - 24, pal.outline);

        // Tall 3/4-perspective north wall (y: 0..32 px = tiles ty=0..2)
        self.rect_px(16, 0, (INTERIOR_TILES_W - 2) as isize * 16, 4, pal.wall_top);
        self.rect_px(16, 4, (INTERIOR_TILES_W - 2) as isize * 16, 14, pal.plaster);
        self.hline_px(16, INTERIOR_W as isize - 17, 4, pal.plaster_hi);
        self.hline_px(16, INTERIOR_W as isize - 17, 17, pal.wainscot_top);
        self.hline_px(16, INTERIOR_W as isize - 17, 18, pal.trim);
        self.rect_px(16, 19, (INTERIOR_TILES_W - 2) as isize * 16, 11, pal.wainscot_mid);
        for x in (20..INTERIOR_W as isize - 20).step_by(16) {
            self.vline_px(x, 19, 29, pal.wainscot_dk);
            self.rect_px(x + 2, 21, 12, 7, shade(pal.wainscot_mid, 6));
            self.stroke_rect_px(x + 2, 21, 12, 7, pal.wainscot_dk);
        }
        self.hline_px(16, INTERIOR_W as isize - 17, 30, pal.wainscot_dk);
        self.hline_px(16, INTERIOR_W as isize - 17, 31, pal.outline);

        // Fill default floor interior (Ground)
        self.fill_floor(1, 2, 78, 47, default_floor);
        // Subtle AO wall shadows along outer edges
        self.tint_rect_px(16, 32, 78 * 16, 6, [18, 12, 10, 48]);
        self.tint_rect_px(16, 32, 5, 47 * 16, [18, 12, 10, 32]);
        self.tint_rect_px(79 * 16 - 5, 32, 5, 47 * 16, [18, 12, 10, 26]);

        // Grand bottom-center entrance doorway (tx=37..43, ty=48..50)
        self.fill_floor(37, 48, 6, 2, default_floor);
        self.rect_px(37 * 16 - 4, 48 * 16, 4, 32, pal.outline);
        self.rect_px(43 * 16, 48 * 16, 4, 32, pal.outline);
        self.rect_px(37 * 16 - 2, 48 * 16 + 2, 2, 28, pal.trim);
        self.rect_px(43 * 16, 48 * 16 + 2, 2, 28, pal.trim);
        self.hline_px(37 * 16, 43 * 16 - 1, INTERIOR_H as isize - 3, pal.wainscot_top);
        self.hline_px(37 * 16, 43 * 16 - 1, INTERIOR_H as isize - 2, pal.wainscot_dk);

        // Plush welcome mat (tx=37..43, ty=46..48 — Ground)
        let mx = 37 * 16 + 4;
        let my = 46 * 16 + 2;
        let mw = 6 * 16 - 8;
        let mh = 2 * 16 - 4;
        self.tint_rect_px(mx + 2, my + 2, mw, mh, [16, 10, 8, 46]);
        self.lying(|r| {
            r.rect_px(mx, my, mw, mh, pal.outline);
            r.rect_px(mx + 2, my + 2, mw - 4, mh - 4, pal.mat_main);
            r.stroke_rect_px(mx + 5, my + 5, mw - 10, mh - 10, pal.mat_trim);
            r.stroke_rect_px(mx + 8, my + 8, mw - 16, mh - 16, shade(pal.mat_main, 16));
        });
    }

    /// Draws a 2-tile-tall (`ty..ty+2`, `32 px`) horizontal interior partition wall with
    /// plaster face, wainscoting panels, baseboard, and soft floor shadow; marks `Occupied`.
    pub fn draw_h_partition(&mut self, tx0: isize, tx1: isize, ty: isize, pal: &RoomPalette) {
        let w_tiles = tx1 - tx0;
        if w_tiles <= 0 {
            return;
        }
        self.mark_tiles(tx0, ty, w_tiles, 2, CellState::Occupied);
        if !self.render_pixels {
            return;
        }
        let x0 = tx0 * 16;
        let y0 = ty * 16;
        let pw = w_tiles * 16;
        // Soft drop shadow cast south onto the floor
        self.tint_rect_px(x0, y0 + 32, pw, 6, [18, 12, 10, 52]);
        // Top cap + trim
        self.rect_px(x0, y0, pw, 32, pal.outline);
        self.rect_px(x0, y0 + 1, pw, 4, pal.wall_top);
        self.hline_px(x0, x0 + pw - 1, y0 + 2, shade(pal.wall_top, 16));
        // Upper plaster strip
        self.rect_px(x0, y0 + 5, pw, 12, pal.plaster);
        self.hline_px(x0, x0 + pw - 1, y0 + 5, pal.plaster_hi);
        // Chair rail
        self.hline_px(x0, x0 + pw - 1, y0 + 17, pal.wainscot_top);
        self.hline_px(x0, x0 + pw - 1, y0 + 18, pal.trim);
        // Lower wainscoting panels
        self.rect_px(x0, y0 + 19, pw, 11, pal.wainscot_mid);
        for x in (x0 + 4..x0 + pw - 12).step_by(16) {
            self.rect_px(x, y0 + 21, 12, 7, shade(pal.wainscot_mid, 6));
            self.stroke_rect_px(x, y0 + 21, 12, 7, pal.wainscot_dk);
        }
        self.hline_px(x0, x0 + pw - 1, y0 + 30, pal.wainscot_dk);
        self.hline_px(x0, x0 + pw - 1, y0 + 31, pal.outline);
    }

    /// Draws a 1-tile-wide (`16 px`) vertical interior partition wall from `ty0` to `ty1`; marks `Occupied`.
    pub fn draw_v_partition(&mut self, tx: isize, ty0: isize, ty1: isize, pal: &RoomPalette) {
        let h_tiles = ty1 - ty0;
        if h_tiles <= 0 {
            return;
        }
        self.mark_tiles(tx, ty0, 1, h_tiles, CellState::Occupied);
        if !self.render_pixels {
            return;
        }
        let x0 = tx * 16;
        let y0 = ty0 * 16;
        let ph = h_tiles * 16;
        // Soft shadow cast right onto floor
        self.tint_rect_px(x0 + 16, y0 + 2, 5, ph, [18, 12, 10, 44]);
        self.rect_px(x0, y0, 16, ph, pal.outline);
        self.rect_px(x0 + 2, y0, 12, ph, pal.wall_top);
        self.rect_px(x0 + 4, y0, 8, ph, pal.wainscot_mid);
        self.vline_px(x0 + 4, y0, y0 + ph - 1, pal.wainscot_top);
        self.vline_px(x0 + 11, y0, y0 + ph - 1, pal.wainscot_dk);
        // Cross braces every 2 tiles for architectural crispness
        for y in (y0 + 16..y0 + ph - 8).step_by(32) {
            self.hline_px(x0 + 2, x0 + 13, y, pal.wainscot_dk);
        }
    }

    /// Opens a wide walkable archway through a horizontal partition wall at `(tx..tx+width, ty..ty+2)`.
    pub fn carve_h_doorway(
        &mut self,
        tx: isize,
        ty: isize,
        width_tiles: isize,
        floor: FloorStyle,
        pal: &RoomPalette,
    ) {
        self.fill_floor(tx, ty, width_tiles, 2, floor);
        if !self.render_pixels {
            return;
        }
        let x0 = tx * 16;
        let x1 = (tx + width_tiles) * 16;
        let y0 = ty * 16;
        // Brass threshold strip + timber side jambs
        self.lying(|r| {
            r.rect_px(x0, y0 + 14, x1 - x0, 4, shade(pal.trim, -12));
            r.hline_px(x0, x1 - 1, y0 + 15, shade(pal.trim, 16));
        });
        self.rect_px(x0 - 3, y0, 4, 32, pal.outline);
        self.rect_px(x0 - 1, y0 + 1, 2, 30, pal.wainscot_top);
        self.rect_px(x1 - 1, y0, 4, 32, pal.outline);
        self.rect_px(x1 - 1, y0 + 1, 2, 30, pal.wainscot_top);
    }

    /// Opens a wide walkable archway through a vertical partition wall at `(tx, ty..ty+height)`.
    pub fn carve_v_doorway(
        &mut self,
        tx: isize,
        ty: isize,
        height_tiles: isize,
        floor: FloorStyle,
        pal: &RoomPalette,
    ) {
        self.fill_floor(tx, ty, 1, height_tiles, floor);
        if !self.render_pixels {
            return;
        }
        let x0 = tx * 16;
        let y0 = ty * 16;
        let y1 = (ty + height_tiles) * 16;
        // Top header cap + brass floor threshold
        self.rect_px(x0, y0 - 3, 16, 4, pal.outline);
        self.rect_px(x0 + 1, y0 - 1, 14, 2, pal.wainscot_top);
        self.lying(|r| {
            r.rect_px(x0 + 6, y0, 4, y1 - y0, shade(pal.trim, -12));
            r.vline_px(x0 + 7, y0, y1 - 1, shade(pal.trim, 16));
        });
        self.rect_px(x0, y1, 16, 3, pal.outline);
        self.hline_px(x0 + 1, x0 + 14, y1 + 1, pal.wainscot_top);
    }

    /// Draws a high-resolution mullioned window along a north wall (`ty_wall` is top row of the 2-tile wall)
    /// and casts a soft warm diagonal sunbeam onto the floor below.
    #[allow(clippy::too_many_arguments)]
    pub fn north_window(
        &mut self,
        tx: isize,
        ty_wall: isize,
        w_tiles: isize,
        sky_hi: [u8; 4],
        sky_mid: [u8; 4],
        frame: [u8; 4],
        outline: [u8; 4],
        sunbeam: [u8; 4],
    ) {
        if !self.render_pixels {
            return;
        }
        let x0 = tx * 16 + 4;
        let w = w_tiles * 16 - 8;
        let y0 = ty_wall * 16 + 4;
        let h = 22;
        self.rect_px(x0 - 2, y0 - 1, w + 4, h + 3, outline);
        self.rect_px(x0, y0 + 1, w, h - 1, sky_mid);
        self.rect_px(x0, y0 + 1, w, 7, sky_hi);
        // Subtle sunlit window shimmer line
        for i in 0..5 {
            self.vline_px(x0 + 4 + i, y0 + 2 + i, y0 + 10 + i, [255, 255, 255, 255]);
        }
        // Mullion frame
        let mid_x = x0 + w / 2;
        self.rect_px(mid_x - 1, y0 + 1, 3, h - 1, frame);
        if w >= 48 {
            self.rect_px(x0 + w / 4, y0 + 1, 2, h - 1, frame);
            self.rect_px(x0 + (w * 3) / 4, y0 + 1, 2, h - 1, frame);
        }
        self.rect_px(x0, y0 + h / 2, w, 2, frame);
        // Sill
        self.rect_px(x0 - 4, y0 + h, w + 8, 4, outline);
        self.rect_px(x0 - 3, y0 + h + 1, w + 6, 2, shade(frame, 18));
        // Diagonal warm sunbeam spilling onto the floor below
        let floor_y = (ty_wall + 2) * 16;
        for dy in 0..38isize {
            let shift = dy / 3;
            let fade = ((38 - dy) as u32 * sunbeam[3] as u32 / 38) as u8;
            self.tint_rect_px(
                x0 + shift,
                floor_y + dy,
                w,
                1,
                [sunbeam[0], sunbeam[1], sunbeam[2], fade],
            );
        }
    }

    /// Everything that stands in the room, cut out by how far down it the back of it is: what goes over
    /// anybody further back than that. That's what's drawn on the cells nobody can walk on, and as much
    /// of the same thing as sticks up over the floor behind.
    pub fn fronts(&self) -> Vec<RoomFront> {
        const P: usize = INTERIOR_PX_PER_TILE;
        /// How far up and to the side of its own cells something can stick out, in pixels.
        const TALL: usize = 6 * P;
        const WIDE: usize = 28;
        if !self.render_pixels {
            return Vec::new();
        }
        let shut = |x: usize, y: usize| self.cells[y * INTERIOR_TILES_W + x] == CellState::Occupied;
        let mut back = vec![0u8; INTERIOR_TILES_W * INTERIOR_TILES_H];
        for i in 0..back.len() {
            let (x, y) = (i % INTERIOR_TILES_W, i / INTERIOR_TILES_W);
            if shut(x, y) {
                back[i] = if y > 0 && shut(x, y - 1) { back[i - INTERIOR_TILES_W] } else { y as u8 };
            }
        }
        // Whose each pixel is: the row its back is at. (Nobody gets behind what's against the top wall.)
        let mut whose = vec![0u8; self.px.len()];
        let mut all: Vec<(u32, u16)> = Vec::new();
        for i in (0..whose.len()).filter(|&i| self.how[i] != FLAT) {
            if self.how[i] == OVER {
                whose[i] = INTERIOR_TILES_H as u8;
                continue;
            }
            if self.how[i] >= COVERS {
                whose[i] = self.how[i] - COVERS;
                continue;
            }
            let (x, y) = (i % INTERIOR_W, i / INTERIOR_W);
            let row = back[y / P * INTERIOR_TILES_W + x / P];
            if row > 2 {
                whose[i] = row;
                all.push((i as u32, x as u16));
            }
        }
        let mut n = 0;
        while n < all.len() {
            let (i, from) = (all[n].0 as usize, all[n].1);
            n += 1;
            let (x, y) = (i % INTERIOR_W, i / INTERIOR_W);
            let row = whose[i];
            let foot = row as usize * P;
            for (go, j) in [(y > 0, i.wrapping_sub(INTERIOR_W)), (x > 0, i.wrapping_sub(1)), (x + 1 < INTERIOR_W, i + 1)] {
                if !go || whose[j] != 0 || self.how[j] != UP {
                    continue;
                }
                let (jx, jy) = (j % INTERIOR_W, j / INTERIOR_W);
                if !shut(jx / P, jy / P) && jy < foot && foot - jy <= TALL && jx.abs_diff(from as usize) <= WIDE {
                    whose[j] = row;
                    all.push((j as u32, from));
                }
            }
        }
        // One picture for each lot of things standing together, and not of the bare floor between them.
        let mut rows: Vec<Vec<(usize, usize)>> = vec![vec![(usize::MAX, 0); INTERIOR_W]; INTERIOR_TILES_H + 1];
        for (i, &row) in whose.iter().enumerate().filter(|w| *w.1 != 0) {
            let tall = &mut rows[row as usize][i % INTERIOR_W];
            *tall = (tall.0.min(i / INTERIOR_W), i / INTERIOR_W + 1);
        }
        let mut out = Vec::new();
        for (row, tall) in rows.iter().enumerate() {
            let mut x = 0;
            while let Some(x0) = (x..INTERIOR_W).find(|&x| tall[x].1 > 0) {
                let mut x1 = x0 + 1;
                while let Some(n) = (x1..INTERIOR_W.min(x1 + P)).find(|&x| tall[x].1 > 0) {
                    x1 = n + 1;
                }
                let (y0, y1) = tall[x0..x1].iter().filter(|t| t.1 > 0).fold((usize::MAX, 0), |a, t| (a.0.min(t.0), a.1.max(t.1)));
                let px = (y0..y1).flat_map(|y| (x0..x1).map(move |x| y * INTERIOR_W + x)).map(|i| if whose[i] as usize == row { self.px[i] } else { [0; 4] }).collect();
                out.push(RoomFront { row, at: (x0, y0), size: (x1 - x0, y1 - y0), px });
                x = x1;
            }
        }
        out
    }

    pub fn finish(self) -> (usize, usize, Vec<[u8; 4]>, PlaneGrid) {
        (
            INTERIOR_W,
            INTERIOR_H,
            self.px,
            PlaneGrid {
                width: INTERIOR_TILES_W,
                height: INTERIOR_TILES_H,
                cells: self.cells,
            },
        )
    }
}
