//! Camp Frost Hollow (core village/summer_camp.rs): the lake and its dock, paths half grown over,
//! the field gone to meadow, and everything the campers left there. Animals have the run of it. No
//! one else is here; it is only that a swing keeps going, a lamp still comes on, and now and then
//! somebody small and wet walks up the dock, and is gone by the time their footprints dry.
//! Scenery only, drawn by each viewer's page, like the coast (coast.rs). The pictures of the
//! things themselves are in camp_left.rs.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::utils::Instant;
use worldbox_core::village::scale::Scaled;
use worldbox_core::village::summer_camp::{
    is_camp, left_behind, off_lake, on_beach, on_boards, open_ground, Left, DOCK, DOCK_HEAD, JETTY, LAKE,
};
use worldbox_core::{TileKind, World, WORLD_H, WORLD_W};

use crate::camp_left::{draw_left, draw_local, flagpole, swing, washing, weathered, Local, LOCALS, SWINGS};
use crate::coast_life::{depth, draw_beast, Beast, ALOFT, THING_SCALE};
use crate::nephilim::{fbm, hash, image_of, tile_to_world, Sheet};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_report_summer(s) { if (typeof window !== 'undefined') window.__wbSummer = String(s); }
"#)]
extern "C" {
    fn wb_report_summer(s: &str);
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_report_summer(_s: &str) {}

/// Pixels per tile of the ground, and how many rows of them make one strip.
const PX: usize = 8;
const STRIP: usize = 60;
/// How long to spend painting each frame.
const BUDGET_MS: u128 = 14;

const TW: f32 = WORLD_W as f32;

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn lift(c: Rgb, by: f32) -> Rgb {
    c.map(|v| v + by)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

// ---------------------------------------------------------------------------
// The ground
// ---------------------------------------------------------------------------

/// Something known at a few spots to the tile, and read smoothly in between.
struct Field {
    fine: usize,
    w: usize,
    h: usize,
    at: Vec<f32>,
}

impl Field {
    fn new(fine: usize, f: impl Fn(f32, f32) -> f32) -> Self {
        let (w, h) = (WORLD_W * fine + 1, WORLD_H * fine + 1);
        let at = (0..w * h).map(|i| f((i % w) as f32 / fine as f32, (i / w) as f32 / fine as f32)).collect();
        Field { fine, w, h, at }
    }

    fn get(&self, x: f32, y: f32) -> f32 {
        let (u, v) = ((x * self.fine as f32).max(0.0), (y * self.fine as f32).max(0.0));
        let (i, j) = ((u as usize).min(self.w - 2), (v as usize).min(self.h - 2));
        let (fx, fy) = ((u - i as f32).min(1.0), (v - j as f32).min(1.0));
        let a = &self.at[j * self.w + i..];
        let (p, q, r, s) = (a[0], a[1], a[self.w], a[self.w + 1]);
        p + (q - p) * fx + (r - p) * fy + (p - q - r + s) * fx * fy
    }
}

/// Ground trodden or dug bare, and what is on it: its middle and half its size.
#[derive(Clone, Copy, PartialEq)]
enum Bare {
    /// Ash and earth round the fire.
    Fire,
    /// Bark chips under the playthings.
    Chips,
    /// Worn by feet.
    Worn,
}

const BARES: [(f32, f32, f32, f32, Bare); 9] = [
    (102.6, 108.2, 8.6, 5.0, Bare::Fire),
    (217.0, 81.6, 4.6, 2.6, Bare::Fire),
    (98.0, 95.0, 7.4, 2.8, Bare::Chips),
    (109.6, 94.6, 5.0, 2.8, Bare::Chips),
    (116.0, 87.2, 3.6, 2.0, Bare::Worn),
    (106.4, 77.2, 2.8, 1.8, Bare::Worn),
    (121.6, 79.8, 4.6, 1.8, Bare::Worn),
    (163.0, 16.8, 5.6, 2.4, Bare::Worn),
    (112.4, 104.6, 4.0, 1.8, Bare::Worn),
];

/// The lake by depth, from the shallows out.
const DEPTHS: [(f32, Rgb); 7] = [
    (0.5, [150.0, 158.0, 118.0]),
    (1.3, [122.0, 152.0, 124.0]),
    (2.6, [92.0, 136.0, 122.0]),
    (4.6, [66.0, 116.0, 112.0]),
    (7.5, [50.0, 98.0, 100.0]),
    (11.5, [38.0, 82.0, 90.0]),
    (f32::MAX, [30.0, 68.0, 80.0]),
];

/// The ground's picture while it is being painted, a strip at a time.
struct Painting {
    grass: Rgb,
    /// How far out of the lake, and how far into the open, everywhere is.
    lake: Field,
    open: Field,
    path: Vec<f32>,
    flowers: Vec<bool>,
    row: usize,
    strip: Vec<u8>,
    started: Instant,
}

impl Painting {
    fn new(world: &World, grass: [u8; 3]) -> Self {
        Painting {
            grass: grass.map(f32::from),
            lake: Field::new(2, |x, y| if y > 82.0 && x > 106.0 && x < 212.0 { off_lake(x, y) } else { 30.0 }),
            open: Field::new(1, open_ground),
            path: world.tiles.iter().map(|&t| (t == TileKind::Path) as u8 as f32).collect(),
            flowers: world.tiles.iter().map(|&t| t == TileKind::Wildflowers).collect(),
            row: 0,
            strip: Vec::with_capacity(WORLD_W * PX * STRIP * 4),
            started: Instant::now(),
        }
    }

    /// How far into a path a place is: 1 in the middle of one, 0 off it.
    fn trodden(&self, x: f32, y: f32) -> f32 {
        let (u, v) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
        let (i, j) = (u as usize, v as usize);
        let at = |i: usize, j: usize| self.path[j.min(WORLD_H - 1) * WORLD_W + i.min(WORLD_W - 1)];
        let (fx, fy) = (u.fract(), v.fract());
        (at(i, j) * (1.0 - fx) + at(i + 1, j) * fx) * (1.0 - fy) + (at(i, j + 1) * (1.0 - fx) + at(i + 1, j + 1) * fx) * fy
    }

    /// Meadow grass, longer and greener than it was ever meant to be.
    fn turf(&self, x: f32, y: f32, open: f32, px: i32, py: i32) -> Rgb {
        let gold = worldbox_core::norcal::meadow_gold(x.max(0.0) as usize, y.max(0.0) as usize);
        let n = fbm(x * 0.2, y * 0.2, 1100);
        let mut c = mix(self.grass, [150.0, 172.0, 92.0], gold * 0.45 + (n - 0.5) * 0.9);
        if n < 0.42 {
            c = mix(c, [74.0, 128.0, 66.0], (0.42 - n) * 3.2);
        }
        // Blades: short upright strokes, lit on one side.
        let (cx, cy) = (px.div_euclid(3), (py + (hash(px.div_euclid(3), 7, 1101) * 5.0) as i32).div_euclid(5));
        if hash(cx, cy, 1102) < 0.4 {
            c = lift(c, [0.0, 18.0, -16.0][px.rem_euclid(3) as usize]);
        }
        // Clover in patches, and little white stars of it.
        let clover = fbm(x * 0.27, y * 0.31, 1103);
        if clover > 0.62 {
            let h = hash(px.div_euclid(2), py.div_euclid(2), 1104);
            if h < 0.018 {
                return [236.0, 232.0, 214.0];
            }
            if h < 0.4 {
                c = mix(c, [88.0, 142.0, 78.0], 0.6);
            }
        }
        // The frost the place is named for: here and there in the shade of the trees it never
        // quite lifts, and the tips of the grass stay white.
        let shade = 1.0 - ((open - 1.1).abs() / 0.24).min(1.0);
        let frost = fbm(x * 0.13, y * 0.15, 1105) - 0.56;
        if shade > 0.0 && frost > 0.0 {
            let (white, h) = ((frost * 5.0).min(0.6) * shade, hash(px, py.div_euclid(2), 1106));
            if h < white {
                c = mix(c, [214.0, 232.0, 226.0], if h < white * 0.35 { 0.62 } else { 0.34 });
            }
        }
        lift(c, (hash(px, py, 1107) - 0.5) * 9.0)
    }

    /// Under the trees: needles and dead leaves, moss, and the odd one still red.
    fn litter(&self, x: f32, y: f32, px: i32, py: i32) -> Rgb {
        let n = fbm(x * 0.24, y * 0.24, 1110);
        let mut c = if n > 0.58 { [70.0, 90.0, 52.0] } else if n > 0.46 { [82.0, 80.0, 52.0] } else { [90.0, 72.0, 52.0] };
        let h = hash(px.div_euclid(2), py, 1111);
        if h < 0.2 {
            c = lift(c, -14.0);
        } else if h > 0.86 {
            c = lift(c, 13.0);
        }
        let leaf = hash(px.div_euclid(2), py.div_euclid(2), 1112);
        if leaf < 0.012 {
            return [[192.0, 104.0, 48.0], [206.0, 154.0, 66.0], [160.0, 70.0, 44.0]][(leaf * 250.0) as usize % 3];
        }
        c
    }

    /// Earth: the paths, and wherever else has been trodden.
    fn earth(&self, x: f32, y: f32, px: i32, py: i32) -> Rgb {
        let n = fbm(x * 0.4, y * 0.5, 1115);
        let mut c = if n > 0.58 { [168.0, 136.0, 98.0] } else if n < 0.42 { [136.0, 106.0, 76.0] } else { [152.0, 121.0, 86.0] };
        let stone = hash(px.div_euclid(2), py.div_euclid(2), 1116);
        if stone < 0.03 {
            c = [182.0, 172.0, 152.0];
        } else if stone > 0.965 {
            c = [112.0, 88.0, 66.0];
        }
        lift(c, (hash(px, py, 1117) - 0.5) * 12.0)
    }

    fn boards(&self, x: f32, y: f32, px: i32, py: i32) -> Rgb {
        // The planks lie across the way you walk.
        let across = y >= DOCK_HEAD.2 && x < DOCK.0 - 0.2 || y >= DOCK_HEAD.2 && x >= DOCK.1 + 0.2 || x < JETTY.1;
        let along = if across { x } else { y } * 1.8;
        let (plank, k) = (along.floor() as i32, along.fract());
        if k < 0.16 {
            return [58.0, 46.0, 42.0];
        }
        let old = hash(plank, across as i32 + 3, 1120);
        let mut c = mix([158.0, 132.0, 102.0], [128.0, 118.0, 104.0], old);
        if hash(px.div_euclid(if across { 1 } else { 6 }), py.div_euclid(if across { 6 } else { 1 }), 1121) < 0.12 {
            c = lift(c, -18.0);
        }
        if k > 0.8 {
            c = lift(c, -14.0);
        } else if k < 0.34 {
            c = lift(c, 12.0);
        }
        if fbm(x * 0.7, y * 0.7, 1122) > 0.66 {
            c = mix(c, [96.0, 122.0, 66.0], 0.6);
        }
        c
    }

    /// A board that has gone altogether.
    fn gone(&self, x: f32, y: f32) -> bool {
        let plank = (y * 1.8).floor() as i32;
        let side = (x > (DOCK.0 + DOCK.1) * 0.5) as i32;
        // Never both halves of one, so the dock can still be walked.
        x >= DOCK.0 && x < DOCK.1 && y > DOCK.2 + 2.0 && y < DOCK_HEAD.2 - 0.6 && hash(plank, 9, 1123) < 0.24 && (hash(plank, 10, 1123) < 0.5) as i32 == side
    }

    fn water(&self, x: f32, y: f32, d: f32, px: i32, py: i32) -> Rgb {
        let deep = -d;
        let ragged = deep + (hash(px, py, 1125) - 0.5) * (0.1 + deep * 0.06) + (fbm(x * 0.3, y * 0.5, 1126) - 0.5) * deep.min(5.0) * 0.5;
        let mut c = DEPTHS.iter().find(|b| ragged < b.0).unwrap().1;
        // The bottom, where it's shallow enough to see.
        if deep < 2.0 {
            let stone = hash(px.div_euclid(3), py.div_euclid(2), 1127);
            if stone < 0.1 {
                c = lift(c, -22.0);
            } else if stone > 0.93 {
                c = lift(c, 18.0);
            }
        }
        // The trees along the far side, upside down in it.
        let above = self.lake.get(x, y - 6.0);
        let shore_gap = if above > 0.0 { (6.0 - above).clamp(0.0, 6.0) } else { 6.5 };
        if above > 0.0 && on_beach(x, y - 7.0) <= 0.0 && on_beach(x, y - 5.0) <= 0.0 && deep > 0.4 {
            let smear = fbm(x * 0.9, y * 0.09, 1128) + (hash(px.div_euclid(2), py.div_euclid(5), 1129) - 0.5) * 0.22;
            if smear > 0.36 + shore_gap * 0.03 {
                c = mix(c, [34.0, 66.0, 56.0], 0.62);
            }
        }
        // Flat calm: long level streaks, and here and there a breath of wind.
        let streak = fbm(x * 0.16, y * 1.9, 1130);
        if streak > 0.64 {
            c = lift(c, 13.0);
        } else if streak < 0.36 {
            c = lift(c, -8.0);
        }
        c
    }

    fn pixel(&self, col: usize, row: usize) -> [u8; 4] {
        let (x, y) = ((col as f32 + 0.5) / PX as f32, (row as f32 + 0.5) / PX as f32);
        let (px, py) = (col as i32, row as i32);
        let c = self.ground(x, y, px, py);
        let [r, g, b] = c.map(|v| v.clamp(0.0, 255.0) as u8);
        [r, g, b, 255]
    }

    fn ground(&self, x: f32, y: f32, px: i32, py: i32) -> Rgb {
        let wander = (fbm(x * 0.8, y * 0.8, 1135) - 0.5) * 0.9;
        let d = self.lake.get(x, y) + wander;
        if on_boards(x, y) && !self.gone(x, y) {
            let edge = !on_boards(x - 0.2, y) || !on_boards(x + 0.2, y) || !on_boards(x, y + 0.2) || !on_boards(x, y - 0.2);
            // Where the dock comes ashore there are boards on the sand too.
            return if edge && d < 0.6 { [92.0, 72.0, 56.0] } else { self.boards(x, y, px, py) };
        }
        if d < 0.0 {
            // The boards' shadow lies on the water to the south and east of them, and the ends of
            // the piles stand in it.
            if on_boards(x, y - 0.45) && !self.gone(x, y - 0.45) {
                let pile = (x * 0.5).fract() < 0.13;
                return if pile { [74.0, 58.0, 48.0] } else { [70.0, 56.0, 46.0] };
            }
            let c = self.water(x, y, d, px, py);
            if on_boards(x - 0.7, y - 1.1) || on_boards(x - 0.3, y - 0.8) {
                return mix(c, [16.0, 38.0, 44.0], 0.42);
            }
            // The first of it laps pale along the shore.
            return if d > -0.16 { [196.0, 214.0, 198.0] } else { c };
        }
        let sand = on_beach(x, y);
        let grain = hash(px, py, 1136);
        if sand > 0.45 + (fbm(x * 0.9, y * 0.9, 1137) - 0.5) * 0.7 {
            let n = fbm(x * 0.34, y * 0.5, 1138);
            let mut c = if n > 0.6 { [228.0, 208.0, 162.0] } else if n < 0.4 { [204.0, 182.0, 138.0] } else { [218.0, 196.0, 150.0] };
            if d < 0.8 {
                c = mix(c, [158.0, 134.0, 98.0], 0.7);
            } else if d < 1.5 {
                c = mix(c, [186.0, 162.0, 120.0], 0.6);
            }
            if (y * 2.2 + fbm(x * 0.5, y * 0.4, 1139) * 3.0).rem_euclid(1.0) < 0.18 {
                c = lift(c, -9.0);
            }
            // Grass finding its way out through it.
            if fbm(x * 0.5, y * 0.6, 1140) > 0.63 && grain < 0.5 {
                c = [128.0, 152.0, 82.0];
            }
            return lift(c, (grain - 0.5) * 9.0);
        }
        // Mud along the edge of the lake, under a lip of turf.
        if d < 0.55 {
            return lift(if d < 0.25 { [82.0, 74.0, 54.0] } else { [104.0, 92.0, 62.0] }, (grain - 0.5) * 16.0);
        }
        if d < 0.8 {
            return if grain < 0.5 { [62.0, 100.0, 54.0] } else { [84.0, 124.0, 62.0] };
        }
        let ragged = fbm(x * 0.6, y * 0.6, 1141) - 0.5;
        for (cx, cy, rx, ry, what) in BARES {
            let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
            let e = (dx * dx + dy * dy).sqrt() + ragged * 0.7;
            if e < 1.0 {
                let c = self.earth(x, y, px, py);
                return match what {
                    Bare::Fire if e < 0.42 => mix([88.0, 80.0, 76.0], c, e * 1.2),
                    Bare::Chips => {
                        let chip = hash(px.div_euclid(3), py.div_euclid(2), 1142);
                        if chip < 0.3 { [174.0, 122.0, 78.0] } else if chip < 0.6 { [142.0, 94.0, 62.0] } else { [118.0, 80.0, 56.0] }
                    }
                    _ if e > 0.72 && hash(px.div_euclid(2), py.div_euclid(3), 1143) < 0.5 => self.turf(x, y, 2.0, px, py),
                    _ => c,
                };
            }
        }
        let open = self.open.get(x, y) + ragged * 0.24;
        // The paths, with the grass coming in from both sides and up the middle.
        let trod = self.trodden(x, y);
        if trod > 0.0 {
            let grown = fbm(x * 0.36, y * 0.36, 1144) * 0.55 + (hash(px.div_euclid(2), py.div_euclid(3), 1145) - 0.5) * 0.3;
            if trod > 0.18 + grown {
                let middle = trod > 0.96 && fbm(x * 0.5, y * 0.5, 1146) > 0.55;
                if !(middle && hash(px.div_euclid(2), py.div_euclid(3), 1147) < 0.6) {
                    return self.earth(x, y, px, py);
                }
            } else if trod > 0.12 + grown {
                return lift(self.turf(x, y, 2.0, px, py), -20.0);
            }
        }
        // Lanes still showing on the archery range, and the line they shot from.
        if (33.0..63.0).contains(&x) && (84.0..98.0).contains(&y) {
            if (y - 96.4).abs() < 0.2 && (37.0..60.0).contains(&x) && hash(px.div_euclid(5), 3, 1148) < 0.7 {
                return [222.0, 220.0, 200.0];
            }
            let lane = [41.0f32, 48.0, 55.0].iter().map(|l| (x - l).abs()).fold(f32::MAX, f32::min);
            if lane < 1.7 + ragged && y < 96.0 {
                return lift(self.turf(x, y, 2.0, px, py), 13.0);
            }
        }
        // Into the trees.
        let wood = smooth((1.1 - open) * 3.4);
        if hash(px.div_euclid(2), py.div_euclid(2), 1149) < wood {
            return self.litter(x, y, px, py);
        }
        let c = self.turf(x, y, open, px, py);
        if self.flowers[(y as usize).min(WORLD_H - 1) * WORLD_W + (x as usize).min(WORLD_W - 1)] || fbm(x * 0.17, y * 0.21, 1150) > 0.66 {
            let h = hash(px.div_euclid(2), py.div_euclid(2), 1151);
            if h < 0.045 {
                return [[244.0, 240.0, 226.0], [240.0, 200.0, 86.0], [204.0, 128.0, 180.0], [136.0, 144.0, 210.0]][(hash(px.div_euclid(24), py.div_euclid(20), 1152) * 3.99) as usize];
            }
        }
        // Leaves blown out from under the trees.
        if hash(px.div_euclid(2), py.div_euclid(2), 1153) < 0.0035 {
            return [196.0, 120.0, 58.0];
        }
        c
    }

    /// Paints for a little while. The strip just finished, if one was: its first row, and its pixels.
    fn work(&mut self, budget: u128) -> Option<(usize, Vec<u8>)> {
        let began = Instant::now();
        while self.row < WORLD_H * PX {
            for px in 0..WORLD_W * PX {
                let c = self.pixel(px, self.row);
                self.strip.extend(c);
            }
            self.row += 1;
            if self.row % STRIP == 0 {
                return Some((self.row - STRIP, std::mem::take(&mut self.strip)));
            }
            if began.elapsed().as_millis() >= budget {
                break;
            }
        }
        None
    }
}

/// Light lying on the lake, in long level flecks: one of two pictures that take turns.
fn paint_shimmer(k: u32) -> (usize, usize, Vec<u8>) {
    let (w, h) = ((LAKE.2 * 2.0) as usize * PX, (LAKE.3 * 2.0) as usize * PX);
    let raw = (0..w * h)
        .flat_map(|i| {
            let (x, y) = (LAKE.0 - LAKE.2 + ((i % w) as f32 + 0.5) / PX as f32, LAKE.1 - LAKE.3 + ((i / w) as f32 + 0.5) / PX as f32);
            let n = fbm(x * 0.4 + k as f32 * 7.0, y * 3.4, 1160 + k);
            let a = if n > 0.68 { 104 } else if n > 0.63 { 48 } else { 0 };
            let lies = a > 0 && off_lake(x, y) < -1.6 && !on_boards(x, y) && !on_boards(x, y - 1.0);
            [226, 242, 230, if lies { a } else { 0 }]
        })
        .collect();
    (w, h, raw)
}

// ---------------------------------------------------------------------------
// What moves
// ---------------------------------------------------------------------------

/// How something moves. Where everything is follows from the time alone, so nothing strays.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Its pictures one after another, this many a second.
    Reel(f32),
    /// Back and forth, sometimes high, sometimes hardly at all, with nobody on it.
    Swing,
    /// On the water: how far up and down.
    Bob(f32),
    /// Slowly round and round the middle of the lake.
    Adrift,
    /// Light on the lake: which of the two.
    Shimmer(u32),
    Glint,
    /// Rings where a fish came up.
    Rise,
    /// The owl over the gate.
    Perch,
    Rummage,
    /// The loon, and her chicks after her: which in the line.
    Paddle(usize),
    Bask,
    /// From one lily pad to another and back.
    Hop(Vec2),
    Dart,
    Flutter,
    /// The crow on the lifeguard's chair.
    Loiter,
    Stalk,
    /// The ball, which will not stay where it's put.
    Roll,
    /// Wet feet, up the dock: which step.
    Step(usize),
    /// The lamp by the fire circle.
    Flicker,
    /// The one in the den.
    Hearth,
    /// The ashes, still warm: and which puff of the smoke.
    Ember,
    Smoke(usize),
    Firefly,
    /// A leaf coming down.
    Fall,
    Mist,
}

#[derive(Component)]
pub struct Stirring {
    way: Way,
    /// Where it belongs, in tiles.
    at: Vec2,
    /// Its own number between 0 and 1, so no two keep time together.
    own: f32,
    size: Vec2,
    frames: Vec<Handle<Image>>,
    frame: usize,
}

#[derive(Resource, Default)]
pub struct SummerScene {
    seed: u64,
    showing: bool,
    root: Option<Entity>,
    painting: Option<Painting>,
    stirring: usize,
    pictures: Pictures,
}

/// Is the camp showing? Its lake is painted here, so the map under it needn't move.
pub fn lake_is_ours(scene: &SummerScene) -> bool {
    scene.showing
}

/// Where to look first: over the field, with the mess hall above and the lake below.
pub fn first_look(world: &World) -> Option<(f32, f32)> {
    is_camp(world).then_some((117.0, 82.0))
}

type Film = (Vec<Handle<Image>>, Vec2);

/// Pictures that have been made already.
#[derive(Default)]
struct Pictures {
    things: Vec<(Left, Handle<Image>, Vec2)>,
    films: Vec<(String, Film)>,
}

impl Pictures {
    fn thing(&mut self, images: &mut Assets<Image>, t: Left) -> (Handle<Image>, Vec2) {
        if let Some((_, i, s)) = self.things.iter().find(|x| x.0 == t) {
            return (i.clone(), *s);
        }
        let s = weathered(draw_left(t), 1170);
        let made = (image_of(images, s.w, s.h, s.finish()), v(s.w as f32, s.h as f32) * t.per_px());
        self.things.push((t, made.0.clone(), made.1));
        made
    }

    fn film(&mut self, name: &str, make: impl FnOnce() -> Film) -> Film {
        if let Some((_, f)) = self.films.iter().find(|x| x.0 == name) {
            return f.clone();
        }
        let f = make();
        self.films.push((name.to_string(), f.clone()));
        f
    }

    fn sheets(&mut self, images: &mut Assets<Image>, name: &str, n: usize, scale: f32, draw: impl Fn(usize) -> Sheet) -> Film {
        self.film(name, || {
            let drawn: Vec<Sheet> = (0..n).map(draw).collect();
            let size = v(drawn[0].w as f32, drawn[0].h as f32) * scale;
            (drawn.iter().map(|s| image_of(images, s.w, s.h, s.finish())).collect(), size)
        })
    }

    fn local(&mut self, images: &mut Assets<Image>, who: Local) -> Film {
        let n = LOCALS.iter().find(|x| x.0 == who).map_or(1, |x| x.1);
        let scale = match who {
            // (The smallest a little bigger than life, to be seen at all.)
            Local::Owl => 0.34,
            Local::Butterfly(_) | Local::Dragonfly | Local::Raccoon | Local::Crow | Local::Turtle | Local::Loon => 0.3,
            Local::Chick | Local::Frog | Local::Ball => 0.26,
        };
        self.sheets(images, &format!("{who:?}"), n, scale, |k| draw_local(who, k))
    }

    /// Something soft: `w` by `h`, a colour, and how solid it is at each spot from -1 to 1.
    fn soft(&mut self, images: &mut Assets<Image>, name: &str, (w, h): (usize, usize), c: [u8; 3], n: usize, a: impl Fn(usize, f32, f32) -> f32) -> Film {
        self.film(name, || {
            let frames = (0..n).map(|k| {
                let raw = (0..w * h)
                    .flat_map(|i| {
                        let (x, y) = (((i % w) as f32 + 0.5) / w as f32 * 2.0 - 1.0, ((i / w) as f32 + 0.5) / h as f32 * 2.0 - 1.0);
                        [c[0], c[1], c[2], (a(k, x, y).clamp(0.0, 1.0) * 255.0) as u8]
                    })
                    .collect();
                image_of(images, w, h, raw)
            });
            (frames.collect(), v(w as f32, h as f32) * THING_SCALE)
        })
    }
}

/// A lamp's light on the ground and the air round it.
fn halo(_: usize, x: f32, y: f32) -> f32 {
    let d = x.hypot(y);
    ((1.0 - d).max(0.0).powf(1.7) * 6.0).floor() / 6.0
}

impl SummerScene {
    pub(crate) fn showing(&self) -> bool {
        self.showing
    }
}

/// Lays the camp out when it shows, and clears it away when it goes.
pub fn sync_summer(mut commands: Commands, sandbox: Res<SandboxRes>, mut images: ResMut<Assets<Image>>, mut scene: ResMut<SummerScene>) {
    let world = &sandbox.world;
    let here = is_camp(world);
    if scene.showing == here && (!here || scene.seed == world.seed) {
        return;
    }
    let scene = &mut *scene;
    scene.showing = here;
    scene.seed = world.seed;
    scene.painting = None;
    if let Some(e) = scene.root.take() {
        commands.entity(e).despawn_recursive();
    }
    if !here {
        return;
    }
    scene.painting = Some(Painting::new(world, sandbox.theme.plains));
    let root = commands.spawn((Transform::default(), Visibility::Visible)).id();
    scene.stirring = lay_out(&mut commands, &mut images, &mut scene.pictures, root, world);
    scene.root = Some(root);
}

fn lay_out(commands: &mut Commands, images: &mut Assets<Image>, pics: &mut Pictures, root: Entity, world: &World) -> usize {
    let mut still: Vec<(Sprite, Transform)> = Vec::new();
    let mut lively: Vec<(Stirring, f32)> = Vec::new();
    let r = |n: i32, k: i32| hash(n, k, 1180);
    let mut live = |way: Way, at: Vec2, own: f32, (frames, size): Film, z: f32| {
        lively.push((Stirring { way, at, own, size, frames, frame: usize::MAX }, z));
    };
    let left = left_behind(world);
    let one = |(image, size): (Handle<Image>, Vec2)| (vec![image], size);

    for (n, p) in left.iter().enumerate() {
        let (n, at) = (n as i32, v(p.x, p.y));
        match p.what {
            Left::Flagpole => live(Way::Reel(5.0), at, 0.0, pics.sheets(images, "flag", 4, p.what.per_px(), flagpole), depth(p.y)),
            Left::WashingLine => live(Way::Reel(2.4), at, 0.0, pics.sheets(images, "washing", 4, p.what.per_px(), washing), depth(p.y)),
            Left::Float | Left::Raft | Left::TurtleLog | Left::SunkCanoe => {
                let high = if p.what == Left::Float { 0.9 } else if p.what == Left::SunkCanoe { 0.3 } else { 0.7 };
                live(Way::Bob(high), at, r(n, 1), one(pics.thing(images, p.what)), depth(p.y));
            }
            Left::AdriftCanoe => live(Way::Adrift, at, 0.3, one(pics.thing(images, p.what)), depth(p.y)),
            _ => {
                let (image, size) = pics.thing(images, p.what);
                let foot = tile_to_world(p.x, p.y);
                let words = matches!(p.what, Left::Arch | Left::Bus | Left::Signpost | Left::Notices | Left::Ropes | Left::Fort);
                let flat = matches!(p.what, Left::Towel(_) | Left::Lilies(_));
                still.push((
                    Sprite { image, custom_size: Some(size), flip_x: p.flip && !words, ..default() },
                    Transform::from_xyz(foot.x, foot.y + size.y * 0.5 - 2.0, if flat { 1.2 } else { depth(p.y) }),
                ));
            }
        }
        // What goes with each of them.
        let big = p.what.big();
        match p.what {
            Left::Swings => {
                let film = pics.sheets(images, "swing", SWINGS, p.what.per_px(), swing);
                live(Way::Swing, at + v(-0.27, 0.0) * big, 0.0, film, depth(p.y) + 0.0003);
            }
            Left::Lamp => {
                let film = pics.soft(images, "halo", (56, 56), [255, 214, 128], 1, halo);
                live(Way::Flicker, at + v(0.6, -4.2) * big, 0.0, film, crate::night::SHINING_Z);
            }
            Left::Fort => {
                let film = pics.soft(images, "halo", (56, 56), [255, 214, 128], 1, halo);
                live(Way::Hearth, at + v(0.0, -1.2) * big, 0.0, film, crate::night::SHINING_Z);
            }
            Left::FireRing if p.x < 150.0 => {
                live(Way::Ember, at + v(0.0, -1.0) * big, 0.0, pics.soft(images, "ember", (24, 14), [255, 122, 48], 1, halo), crate::night::SHINING_Z);
                for k in 0..5 {
                    let film = pics.soft(images, "puff", (18, 18), [206, 204, 200], 1, |_, x, y| {
                        let d = x.hypot(y) + (fbm(x * 3.0, y * 3.0, 1171) - 0.5) * 0.7;
                        if d < 0.55 { 0.62 } else if d < 0.8 { 0.34 } else { 0.0 }
                    });
                    live(Way::Smoke(k), at + v(0.0, -1.4) * big, k as f32 / 5.0, film, ALOFT - 0.004);
                }
            }
            Left::Arch => live(Way::Perch, at + v(3.1, -5.15) * big, 0.2, pics.local(images, Local::Owl), depth(p.y) + 0.0004),
            Left::LifeguardChair => live(Way::Loiter, at + v(-0.6, -6.7) * big, 0.4, pics.local(images, Local::Crow), depth(p.y) + 0.0004),
            Left::Picnic(k) if k == 0 && p.x < 100.0 || p.x > 140.0 && k == 0 => {
                live(Way::Rummage, at + v(if p.flip { -1.6 } else { 1.7 } * big, 0.35), r(n, 2), pics.local(images, Local::Raccoon), depth(p.y + 0.35));
            }
            Left::TurtleLog => {
                for (k, dx) in [-2.6f32, -0.9, 1.4].into_iter().enumerate() {
                    live(Way::Bask, at + v(dx, -1.05) * big, r(k as i32, 3), pics.local(images, Local::Turtle), depth(p.y) + 0.0004 + k as f32 * 0.00001);
                }
            }
            _ => {}
        }
    }

    // On and over the lake.
    for k in 0..2 {
        let film = pics.film(&format!("shimmer{k}"), || {
            let (w, h, raw) = paint_shimmer(k);
            (vec![image_of(images, w, h, raw)], v(LAKE.2, LAKE.3) * 20.0)
        });
        live(Way::Shimmer(k), v(LAKE.0, LAKE.1), 0.0, film, 0.55);
    }
    const GLINT: [u8; 25] = [0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 1, 2, 3, 2, 1, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0];
    for n in 0..26 {
        let film = pics.film("glint", || (vec![image_of(images, 5, 5, GLINT.iter().flat_map(|&a| [255, 255, 240, a * 85]).collect())], v(4.5, 4.5)));
        live(Way::Glint, Vec2::ZERO, r(n, 5), film, 0.57);
    }
    for n in 0..4 {
        let film = pics.soft(images, "rise", (44, 20), [222, 240, 232], 6, |k, x, y| {
            let (d, at) = (x.hypot(y), 0.12 + k as f32 * 0.16);
            let thin = 1.0 - k as f32 / 6.5;
            let band = |c: f32| if (d - c).abs() < 0.06 { thin } else { 0.0 };
            band(at).max(band(at - 0.26) * 0.7)
        });
        live(Way::Rise, Vec2::ZERO, r(n, 6), film, 0.58);
    }
    for k in 0..4 {
        let film = pics.local(images, if k == 0 { Local::Loon } else { Local::Chick });
        live(Way::Paddle(k), Vec2::ZERO, 0.1, film, 0.0);
    }
    let afloat = |p: &&worldbox_core::village::summer_camp::Leaving| matches!(p.what, Left::Lilies(_));
    let pads: Vec<Vec2> = left.iter().filter(afloat).map(|p| v(p.x, p.y)).collect();
    for (n, a) in pads.iter().enumerate().step_by(4).take(6) {
        let near = pads.iter().filter(|b| (**b - *a).length() > 1.0).min_by(|b, c| (**b - *a).length().total_cmp(&(**c - *a).length()));
        if let Some(b) = near.filter(|b| (**b - *a).length() < 6.5) {
            live(Way::Hop(*b), *a, r(n as i32, 7), pics.local(images, Local::Frog), 0.0);
        }
    }
    let reeds: Vec<Vec2> = left.iter().filter(|p| matches!(p.what, Left::Reeds(_))).map(|p| v(p.x, p.y)).collect();
    for (n, at) in reeds.iter().enumerate().step_by((reeds.len() / 9).max(1)).take(10) {
        live(Way::Dart, *at, r(n as i32, 8), pics.local(images, Local::Dragonfly), ALOFT);
    }
    for (n, at) in [v(184.6, 112.4), v(197.6, 112.8)].into_iter().enumerate() {
        let film = pics.sheets(images, "otter", 2, crate::coast_life::beast_px(Beast::Otter), |k| draw_beast(Beast::Otter, k));
        live(Way::Reel(1.1), at, n as f32 * 0.4, film, 0.59);
    }
    for (n, at) in [v(119.6, 113.4), v(180.4, 124.6)].into_iter().enumerate() {
        let film = pics.sheets(images, "heron", 3, crate::coast_life::beast_px(Beast::Heron), |k| draw_beast(Beast::Heron, k));
        live(Way::Stalk, at, 0.3 + n as f32 * 0.4, film, 0.0);
    }

    // On the grass.
    let blooms: Vec<Vec2> = left.iter().filter(|p| matches!(p.what, Left::Daisies(_))).map(|p| v(p.x, p.y)).collect();
    for (n, at) in blooms.iter().enumerate().step_by((blooms.len() / 14).max(1)).take(16) {
        live(Way::Flutter, *at, r(n as i32, 9), pics.local(images, Local::Butterfly((n % 2) as u8)), ALOFT);
    }
    live(Way::Roll, v(103.0, 88.6), 0.0, pics.local(images, Local::Ball), 0.0);
    for k in 0..STEPS {
        let film = pics.soft(images, "print", (7, 6), [30, 52, 62], 1, |_, x, y| {
            // A bare foot: the ball of it, the heel, and toes.
            let foot = (x / 0.62).hypot((y - 0.1) / 0.7) < 1.0 && !(y > 0.3 && x.abs() > 0.4);
            if foot || (y < -0.6 && (x * 3.5).fract().abs() < 0.6) { 0.8 } else { 0.0 }
        });
        live(Way::Step(k), Vec2::ZERO, 0.0, film, 0.62);
    }

    // In the air.
    let shady = [(102.6f32, 106.0f32, 10.0f32, 6.0f32), (163.0, 14.0, 9.0, 5.0), (81.0, 52.0, 10.0, 5.0), (212.0, 78.0, 10.0, 6.0), (122.0, 104.0, 7.0, 6.0)];
    for n in 0..46 {
        let (cx, cy, rx, ry) = shady[n as usize % shady.len()];
        let at = v(cx + (r(n, 10) * 2.0 - 1.0) * rx, cy + (r(n, 11) * 2.0 - 1.0) * ry);
        live(Way::Firefly, at, r(n, 12), pics.soft(images, "firefly", (9, 9), [226, 250, 130], 1, |_, x, y| if x.hypot(y) < 0.36 { 1.0 } else { (1.0 - x.hypot(y)).max(0.0) * 0.5 }), crate::night::SHINING_Z);
    }
    for n in 0..34 {
        let c = [[206u8, 128, 56], [222, 176, 78], [168, 92, 52]][n as usize % 3];
        let film = pics.soft(images, &format!("leaf{}", n % 3), (5, 4), c, 1, |_, x, y| if x.abs() + y.abs() < 1.1 { 1.0 } else { 0.0 });
        live(Way::Fall, v(40.0 + r(n, 13) * 170.0, 40.0 + r(n, 14) * 76.0), r(n, 15), film, ALOFT + 0.002);
    }
    for n in 0..9 {
        let film = pics.film(&format!("mist{}", n % 2), || {
            let (raw, w, h) = crate::camp::paint_mist(170 + n as u32 % 2);
            (vec![image_of(images, w, h, raw)], v(w as f32, h as f32) * THING_SCALE)
        });
        let big = v(1.9 + r(n, 16) * 1.5, 0.9 + r(n, 17) * 0.6);
        live(Way::Mist, v(104.0 + r(n, 18) * 100.0, 97.0 + r(n, 19) * 32.0), r(n, 20), (film.0, film.1 * big), 2.507 + n as f32 * 0.00002);
    }

    let count = lively.len();
    commands.entity(root).with_children(|kids| {
        for it in still {
            kids.spawn(it);
        }
        for (l, z) in lively {
            let at = tile_to_world(l.at.x, l.at.y);
            let stands = matches!(l.way, Way::Bob(_) | Way::Reel(_) | Way::Swing | Way::Adrift | Way::Perch | Way::Loiter | Way::Rummage | Way::Bask) && z > 1.0;
            let y = at.y + if stands { l.size.y * 0.5 - 2.0 } else { 0.0 };
            kids.spawn((
                Sprite { image: l.frames[0].clone(), custom_size: Some(l.size), ..default() },
                Transform::from_xyz(at.x, y, z),
                Visibility::Hidden,
                l,
            ));
        }
    });
    count
}

/// Paints the ground a little each frame, so the page never stops for it.
pub fn paint_summer(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut scene: ResMut<SummerScene>) {
    let scene = &mut *scene;
    let (Some(root), Some(p)) = (scene.root, scene.painting.as_mut()) else { return };
    if let Some((first, raw)) = p.work(BUDGET_MS) {
        let image = image_of(&mut images, WORLD_W * PX, STRIP, raw);
        let mid = tile_to_world(TW * 0.5, (first as f32 + STRIP as f32 * 0.5) / PX as f32);
        let size = Vec2::new(TW, STRIP as f32 / PX as f32) * 10.0;
        let e = commands.spawn((Sprite { image, custom_size: Some(size), ..default() }, Transform::from_xyz(mid.x, mid.y, 0.5))).id();
        commands.entity(root).add_child(e);
        wb_report_summer(&format!("painted={}%|stirring={}", p.row * 100 / (WORLD_H * PX), scene.stirring));
    }
    if p.row >= WORLD_H * PX {
        info!("camp painted in {:?}", p.started.elapsed());
        scene.painting = None;
    }
}

/// How many steps it is from the end of the dock to the top of the beach.
const STEPS: usize = 26;
/// Seconds between one walk up the dock and the next, and from step to step.
const WALK_EVERY: f32 = 47.0;
const STRIDE: f32 = 0.52;

/// How wet a footprint still is, `t` seconds into a walk: 1 just trodden, 0 not there.
fn wet(step: usize, t: f32) -> f32 {
    let since = t - 3.0 - step as f32 * STRIDE;
    if since < 0.0 {
        0.0
    } else {
        (1.0 - since / 9.0).clamp(0.0, 1.0)
    }
}

/// How far the middle swing is over, -1 to 1: it works itself up, and dies away.
fn swung(t: f32) -> f32 {
    let high = 0.16 + 0.84 * smooth((t * 0.075).sin() * 0.5 + 0.55);
    (t * 2.3).sin() * high
}

/// Keeps it all going. It hides with the rest of the map while a building's inside fills the view.
pub fn stir_the_camp(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    scene: Res<SummerScene>,
    mut roots: Query<&mut Visibility, Without<Stirring>>,
    mut all: Query<(&mut Stirring, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let Some(root) = scene.root else { return };
    let inside = sandbox.selected_home.is_some();
    if let Ok(mut vis) = roots.get_mut(root) {
        let want = if inside { Visibility::Hidden } else { Visibility::Visible };
        if *vis != want {
            *vis = want;
        }
    }
    if inside {
        return;
    }
    let t = time.elapsed_secs();
    for (mut l, mut tf, mut sprite, mut vis) in &mut all {
        let (own, home, size) = (l.own, l.at, l.size);
        let roll = |n: i32, k: i32| hash(n, k + (own * 9973.0) as i32, 1190);
        // A foot on the ground at a spot, and how far up off it.
        let put = |tf: &mut Transform, x: f32, y: f32, up: f32| {
            let at = tile_to_world(x, y);
            tf.translation = Vec3::new(at.x, at.y + size.y * 0.5 - 2.0 + up, depth(y));
        };
        let over = |tf: &mut Transform, x: f32, y: f32, up: f32| {
            let at = tile_to_world(x, y);
            tf.translation.x = at.x;
            tf.translation.y = at.y + up;
        };
        let solid = |sprite: &mut Sprite, a: f32| sprite.color = Color::srgba(1.0, 1.0, 1.0, a.clamp(0.0, 1.0));
        let frame: Option<usize> = match l.way {
            Way::Reel(fps) => Some(((t + own * 7.0) * fps) as usize % l.frames.len()),
            Way::Swing => Some(((swung(t) * 0.5 + 0.5) * (SWINGS - 1) as f32).round() as usize),
            Way::Bob(high) => {
                let at = tile_to_world(home.x, home.y);
                tf.translation.y = at.y + size.y * 0.5 - 2.0 + (t * 0.9 + own * 20.0).sin() * high;
                tf.rotation = Quat::from_rotation_z((t * 0.7 + own * 30.0).sin() * high * 0.022);
                Some(0)
            }
            Way::Adrift => {
                let a = t / 190.0 * TAU + own * TAU;
                put(&mut tf, LAKE.0 + 6.0 + a.cos() * 15.0, LAKE.1 + 6.4 + a.sin() * 4.6, (t * 0.8).sin() * 0.8);
                sprite.flip_x = a.sin() > 0.0;
                tf.rotation = Quat::from_rotation_z((t * 0.55).sin() * 0.02);
                Some(0)
            }
            Way::Shimmer(k) => {
                let a = (t * 0.42 + k as f32 * PI).sin() * 0.5 + 0.5;
                over(&mut tf, home.x + (t * 0.19 + k as f32).sin() * 0.7, home.y, (t * 0.31).sin() * 1.4);
                solid(&mut sprite, a * 0.62);
                Some(0)
            }
            Way::Glint | Way::Rise => {
                let ring = l.way == Way::Rise;
                let long = if ring { 6.5 + own * 6.0 } else { 1.7 + own * 2.2 };
                let beat = t / long + own * 50.0;
                let (n, p) = (beat.floor() as i32, beat.fract());
                let (x, y) = (LAKE.0 + (roll(n, 2) * 2.0 - 1.0) * LAKE.2, LAKE.1 + (roll(n, 3) * 2.0 - 1.0) * LAKE.3);
                let there = off_lake(x, y) < if ring { -4.0 } else { -1.2 } && !on_boards(x, y) && !on_boards(x, y - 1.6);
                over(&mut tf, x, y, 0.0);
                if ring {
                    // Out for two seconds, and gone.
                    let k = p * long / 0.34;
                    (there && k < 6.0).then_some(k as usize)
                } else {
                    let shine = (p * PI).sin().powi(3);
                    solid(&mut sprite, shine * 0.85);
                    sprite.custom_size = Some(size * (0.6 + shine * 0.9));
                    there.then_some(0)
                }
            }
            Way::Perch => {
                // Mostly watching; it blinks slowly, and looks away.
                let beat = t / 5.5 + own;
                let mood = roll(beat.floor() as i32, 4);
                Some(if beat.fract() < 0.05 || mood < 0.3 { 1 } else if mood > 0.72 { 2 } else { 0 })
            }
            Way::Rummage => {
                let beat = t / 3.8 + own * 9.0;
                let up = roll(beat.floor() as i32, 5) < 0.42;
                if !up {
                    let at = tile_to_world(home.x, home.y);
                    tf.translation.x = at.x + (t * 9.0).sin() * 0.35;
                }
                sprite.flip_x = own < 0.5;
                Some(up as usize)
            }
            Way::Paddle(k) => {
                // A long slow figure of eight in the open water south of the dock.
                let along = |t: f32| {
                    let a = t / 88.0 * TAU;
                    v(LAKE.0 - 7.0 + a.cos() * 19.0, LAKE.1 + 7.6 + (a * 2.0).sin() * 3.6)
                };
                let back = if k == 0 { 0.0 } else { 1.9 + k as f32 * 1.35 };
                let (at, next) = (along(t - back), along(t - back + 0.4));
                put(&mut tf, at.x, at.y, (t * 1.6 + k as f32).sin() * 0.35);
                sprite.flip_x = next.x < at.x;
                // She goes under now and then. They wait for her.
                let dive = t.rem_euclid(26.0);
                match (k, dive) {
                    (0, d) if d < 0.7 => Some(1),
                    (0, d) if d < 6.4 => None,
                    _ => Some(0),
                }
            }
            Way::Bask => {
                let beat = t / 4.6 + own * 17.0;
                sprite.flip_x = own < 0.5;
                Some((roll(beat.floor() as i32, 6) < 0.3) as usize)
            }
            Way::Hop(to) => {
                let long = 9.0 + own * 6.0;
                let beat = t / long + own * 13.0;
                let (n, s) = (beat.floor() as i32, beat.fract() * long);
                let (a, b) = if n % 2 == 0 { (home, to) } else { (to, home) };
                let k = (s / 0.55).min(1.0);
                let p = a.lerp(b, k);
                put(&mut tf, p.x, p.y, 1.2 + (k * PI).sin() * 9.0);
                tf.translation.z = if k < 1.0 { ALOFT } else { 1.21 };
                sprite.flip_x = b.x < a.x;
                Some((k < 1.0) as usize)
            }
            Way::Dart => {
                let beat = t / 1.5 + own * 23.0;
                let (n, p) = (beat.floor() as i32, beat.fract());
                let spot = |n: i32| home + v((roll(n, 7) - 0.5) * 7.0, (roll(n, 8) - 0.5) * 3.6 - 0.8);
                let (a, b) = (spot(n - 1), spot(n));
                let at = a.lerp(b, smooth(p / 0.3));
                over(&mut tf, at.x, at.y, 9.0 + (t * 6.0 + own * 9.0).sin() * 0.7);
                sprite.flip_x = b.x < a.x;
                Some((t * 26.0 + own * 5.0) as usize % 2)
            }
            Way::Flutter => {
                let (a, b) = (t * 0.33 + own * 40.0, t * 0.21 + own * 70.0);
                over(&mut tf, home.x + a.sin() * 3.4 + (t * 1.3 + own * 9.0).sin() * 0.7, home.y - 1.0 + b.sin() * 1.8, 4.0 + (t * 3.1 + own * 20.0).sin() * 2.2);
                // It settles, and opens and shuts its wings.
                let resting = (t * 0.13 + own * 5.0).fract() < 0.18;
                Some((t * if resting { 1.6 } else { 9.0 } + own * 3.0) as usize % 2)
            }
            Way::Loiter => {
                let beat = t / 2.7 + own * 5.0;
                let (n, p) = (beat.floor() as i32, beat.fract());
                let mood = roll(n, 9);
                sprite.flip_x = roll(n / 3, 10) < 0.5;
                Some(if mood < 0.18 { (p * 6.0) as usize % 2 } else if mood > 0.8 { 2 } else { 0 })
            }
            Way::Stalk => {
                put(&mut tf, home.x, home.y, 0.0);
                sprite.flip_x = own < 0.5;
                let beat = t / 3.4 + own * 13.0;
                let mood = roll(beat.floor() as i32, 11);
                Some(if mood < 0.6 { 0 } else if mood < 0.88 { 1 } else if beat.fract() < 0.3 { 2 } else { 1 })
            }
            Way::Roll => {
                // Still for a good while; then off across the grass, as if it had been kicked.
                const EVERY: f32 = 17.0;
                const SPOTS: [Vec2; 5] = [Vec2::new(103.0, 88.6), Vec2::new(109.4, 90.4), Vec2::new(104.6, 91.6), Vec2::new(94.6, 90.4), Vec2::new(99.0, 91.4)];
                let beat = t / EVERY;
                let (n, s) = (beat.floor() as usize, beat.fract() * EVERY);
                let (a, b) = (SPOTS[n % 5], SPOTS[(n + 1) % 5]);
                let k = 1.0 - (1.0 - (s / 3.4).min(1.0)).powi(3);
                let p = a.lerp(b, k);
                put(&mut tf, p.x, p.y, if s < 0.9 { (s / 0.9 * PI).sin() * 5.0 } else { 0.0 });
                let rolled = (b - a).length() * k * 1.5 * (b.x - a.x).signum();
                Some((rolled + 400.0) as usize % 4)
            }
            Way::Step(k) => {
                // From the end of the dock to the top of the sand, left, right, left.
                let walk = t.rem_euclid(WALK_EVERY);
                let along = k as f32 / (STEPS - 1) as f32;
                let y = DOCK.3 - 1.2 - along * (DOCK.3 - 1.2 - 86.4);
                over(&mut tf, 150.5 + if k % 2 == 0 { -0.32 } else { 0.32 } + (along * 5.0).sin() * 0.3, y, 0.0);
                sprite.flip_x = k % 2 == 0;
                let a = wet(k, walk);
                solid(&mut sprite, a * 0.8);
                (a > 0.0).then_some(0)
            }
            Way::Flicker => {
                // On, more or less; a stutter now and then, and once in a while out altogether.
                let beat = t / 11.0;
                let (n, s) = (beat.floor() as i32, beat.fract() * 11.0);
                let mood = roll(n, 12);
                let lit = if mood < 0.3 && s < 1.6 {
                    (hash((s * 14.0) as i32, n, 1191) < 0.5) as i32 as f32
                } else if mood > 0.86 && s < 4.0 {
                    0.0
                } else {
                    0.86 + (t * 7.0).sin() * 0.05 + (t * 11.3).sin() * 0.05
                };
                solid(&mut sprite, lit * 0.8);
                sprite.custom_size = Some(size * 1.25);
                Some(0)
            }
            Way::Hearth => {
                // Something goes by in front of the light in there, about twice a minute.
                let pass = t.rem_euclid(28.0);
                let dim = if pass < 1.1 { 1.0 - 0.75 * (pass / 1.1 * PI).sin() } else { 1.0 };
                solid(&mut sprite, dim * (0.66 + (t * 5.1).sin() * 0.05 + (t * 8.7).sin() * 0.04));
                sprite.custom_size = Some(size * 1.15);
                Some(0)
            }
            Way::Ember => {
                solid(&mut sprite, 0.5 + (t * 1.4).sin() * 0.22 + (t * 3.7).sin() * 0.08);
                Some(0)
            }
            Way::Smoke(_) => {
                let p = (t / 7.5 + own).fract();
                over(&mut tf, home.x + (p * 5.0 + t * 0.2).sin() * 0.5 * p + p * 1.8, home.y - p * 7.0, 0.0);
                sprite.custom_size = Some(size * (0.35 + p * 0.9));
                solid(&mut sprite, (p * 6.0).min(1.0) * (1.0 - p) * 0.55);
                Some(0)
            }
            Way::Firefly => {
                let (a, b) = (t * 0.23 + own * 50.0, t * 0.17 + own * 90.0);
                over(&mut tf, home.x + a.sin() * 2.2, home.y + b.sin() * 1.3, 7.0 + (t * 0.5 + own * 20.0).sin() * 4.0);
                let glow = ((t * 0.9 + own * 40.0).sin() * 1.6 - 0.5).clamp(0.0, 1.0);
                solid(&mut sprite, glow);
                (glow > 0.01).then_some(0)
            }
            Way::Fall => {
                let long = 9.0 + own * 5.0;
                let beat = t / long + own * 21.0;
                let (n, p) = (beat.floor() as i32, beat.fract());
                let start = home + v((roll(n, 13) - 0.5) * 24.0, (roll(n, 14) - 0.5) * 14.0);
                let drop = 62.0 * (1.0 - p);
                over(&mut tf, start.x + (p * 14.0 + own * 9.0).sin() * 1.1 + p * 3.0, start.y, drop);
                tf.rotation = Quat::from_rotation_z((p * 14.0 + own * 9.0).cos() * 0.9);
                solid(&mut sprite, (p * 8.0).min((1.0 - p) * 8.0));
                Some(0)
            }
            Way::Mist => {
                let x = (home.x - 96.0 + t * (0.22 + own * 0.3)).rem_euclid(118.0) + 96.0;
                over(&mut tf, x, home.y + (t * 0.1 + own * 20.0).sin() * 1.2, 0.0);
                let edge = ((x - 96.0).min(214.0 - x) / 16.0).clamp(0.0, 1.0);
                sprite.color = Color::srgba(0.95, 0.99, 0.97, (0.5 + 0.2 * (t * 0.15 + own * 30.0).sin()) * edge);
                Some(0)
            }
        };
        let want = if frame.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if let Some(k) = frame {
            let k = k.min(l.frames.len() - 1);
            if l.frame != k {
                l.frame = k;
                sprite.image = l.frames[k].clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{summer_camp::CAMP_AREA_SLUG, Spot};

    #[test]
    fn the_ground_is_painted_and_the_dock_reaches_out_over_the_lake() {
        let world = World::generate_area(7, Spot::from_slug(CAMP_AREA_SLUG).unwrap());
        let began = std::time::Instant::now();
        let mut p = Painting::new(&world, [104, 152, 72]);
        println!("0: {:?} to set out", began.elapsed());
        let mut raw = Vec::new();
        while raw.len() < WORLD_W * PX * WORLD_H * PX * 4 {
            if let Some((first, strip)) = p.work(1000) {
                assert_eq!(first * WORLD_W * PX * 4, raw.len());
                raw.extend(strip);
            }
        }
        println!("1: {:?} to paint", began.elapsed());
        assert!(raw.chunks_exact(4).all(|c| c[3] == 255), "no holes in it");
        if let Ok(dir) = std::env::var("ART_OUT") {
            std::fs::write(format!("{dir}/campground-{}x{}.rgba", WORLD_W * PX, WORLD_H * PX), &raw).unwrap();
        }
        // Enough of the dock is there to walk on, however many boards are gone.
        for row in (DOCK.2 as usize * PX)..(DOCK.3 as usize * PX) {
            let y = (row as f32 + 0.5) / PX as f32;
            assert!([149.6f32, 151.4].iter().any(|&x| on_boards(x, y) && !p.gone(x, y)), "nothing to stand on at {y}");
        }
        assert!((0..60).any(|k| p.gone(149.5, 93.0 + k as f32 * 0.15) || p.gone(151.5, 93.0 + k as f32 * 0.15)), "a board or two is missing");
    }

    #[test]
    fn the_footprints_come_up_the_dock_and_dry() {
        assert!((0..STEPS).all(|k| wet(k, 0.0) == 0.0));
        // Step by step: the first is wet before the last is there at all.
        assert!(wet(0, 4.0) > 0.0 && wet(STEPS - 1, 4.0) == 0.0);
        // All dry again before the next time.
        assert!((0..STEPS).all(|k| wet(k, WALK_EVERY - 1.0) == 0.0));
        let last = 3.0 + (STEPS - 1) as f32 * STRIDE + 0.1;
        assert!(wet(STEPS - 1, last) > 0.9 && wet(0, last) < 0.1);
    }

    #[test]
    fn the_swing_never_goes_over_the_top() {
        let all: Vec<f32> = (0..20_000).map(|k| swung(k as f32 * 0.05)).collect();
        assert!(all.iter().all(|a| (-1.0..=1.0).contains(a)));
        assert!(all.iter().any(|a| *a > 0.9), "it does get going");
    }
}
