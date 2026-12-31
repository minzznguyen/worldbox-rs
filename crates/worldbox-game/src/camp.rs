//! What lies about the abandoned logging town in Walnut Grove (core village/logging_town.rs):
//! the mud, sawdust and giant footprints, the rusting railway and the engine that died on it,
//! log piles, stumps by the hundred, and the mist that never quite lifts.
//! Scenery only, drawn by each viewer's page, like the crater and the Nephilim (nephilim.rs).

use bevy::prelude::*;
use worldbox_core::village::scale::Scaled;
use worldbox_core::village::logging_town::{
    camp_props, is_logging_town, off_the_rails, CampThing, RAILS,
};
use worldbox_core::{custom_structure_tile_rect, TileKind, WORLD_W};

use crate::nephilim::{fbm, hash, image_of, tile_to_world, Sheet, OUTLINE};
use crate::SandboxRes;

/// The ground picture: which tiles it covers, and pixels per tile.
const X0: f32 = 50.0;
const Y0: f32 = 50.0;
const X1: f32 = 182.0;
const Y1: f32 = 114.0;
const PX: f32 = 10.0;
const BANKS_OF_MIST: usize = 9;

type Rgb = [u8; 3];
const BARK: Rgb = [96, 66, 48];
const BARK_DK: Rgb = [66, 44, 34];
const CUT: Rgb = [196, 164, 116];
const CUT_DK: Rgb = [156, 122, 82];
const GREYED: Rgb = [136, 124, 110];
const MOSS: Rgb = [92, 112, 62];
const RUST: Rgb = [146, 82, 46];
const RUST_DK: Rgb = [102, 56, 36];
const IRON: Rgb = [70, 74, 78];
const IRON_LT: Rgb = [112, 118, 122];
const SOOT: Rgb = [42, 38, 38];
const BONE: Rgb = [214, 204, 178];
const VOID: Rgb = [16, 13, 15];

fn rect(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.dot(xx, yy, c);
        }
    }
}

/// The sawn end of a log, ringed.
fn log_end(s: &mut Sheet, cx: f32, cy: f32, r: f32) {
    s.part(|l| {
        l.blob(cx, cy, r, r, BARK);
        l.blob(cx, cy, r - 1.0, r - 1.0, CUT);
        if r > 3.5 {
            l.blob(cx, cy, r - 2.2, r - 2.2, CUT_DK);
            l.blob(cx, cy, r - 3.0, r - 3.0, CUT);
        }
        l.dot(cx as i32, cy as i32, BARK_DK);
    });
}

/// A log lying from `a` to `b`, its sawn end at `b`.
fn log_side(s: &mut Sheet, a: Vec2, b: Vec2, r: f32, salt: u32) {
    s.part(|l| {
        l.limb(&[a, b], r, r, BARK);
        let n = (b - a).length() as i32;
        let dir = (b - a).normalize_or_zero();
        let up = Vec2::new(dir.y, -dir.x);
        for i in 0..n {
            for k in -(r as i32)..=(r as i32) {
                let p = a + dir * i as f32 + up * k as f32;
                let h = hash(i / 3, k, salt);
                if h < 0.22 {
                    l.dot(p.x as i32, p.y as i32, BARK_DK);
                } else if k > r as i32 - 2 && h > 0.55 {
                    l.dot(p.x as i32, p.y as i32, MOSS);
                }
            }
        }
    });
    log_end(s, b.x, b.y, r);
}

fn wheel(s: &mut Sheet, cx: f32, cy: f32, r: f32) {
    s.part(|l| {
        l.blob(cx, cy, r, r, IRON);
        l.blob(cx, cy, r - 1.4, r - 1.4, RUST_DK);
        if r > 4.0 {
            for k in 0..6 {
                let a = k as f32 / 6.0 * std::f32::consts::TAU;
                l.limb(&[Vec2::new(cx, cy), Vec2::new(cx + a.cos() * (r - 1.5), cy + a.sin() * (r - 1.5))], 0.5, 0.5, IRON);
            }
        }
        l.blob(cx, cy, 1.0, 1.0, IRON_LT);
    });
}

/// Rust worked over the sheet metal, and weeds grown up along the foot.
fn weather(s: &mut Sheet, salt: u32) {
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let Some(c) = s.get(x, y) else { continue };
            if (c[0] as i32 - c[2] as i32).abs() < 26 && c[0] > 56 && c[0] < 120 && fbm(x as f32 * 0.3, y as f32 * 0.3, salt) > 0.56 {
                s.dot(x, y, if hash(x, y, salt) < 0.6 { RUST } else { RUST_DK });
            }
        }
    }
    let h = s.h as i32;
    for x in 0..s.w as i32 {
        if s.get(x, h - 3).is_some() && hash(x / 2, 1, salt) < 0.35 {
            for k in 0..(2 + (hash(x, 2, salt) * 4.0) as i32) {
                s.dot(x, h - 1 - k, MOSS);
            }
        }
    }
}

/// One of the things, as a picture. `cut` picks among the stumps.
pub(crate) fn draw_thing(thing: CampThing, cut: u32) -> Sheet {
    let v = Vec2::new;
    match thing {
        CampThing::Stump => {
            // Old-growth: as wide as a table, sawn or splintered.
            let (w, h) = [(20, 15), (15, 13), (24, 17), (17, 18)][cut as usize % 4];
            let mut s = Sheet::new(w, h);
            let (cx, r) = (w as f32 / 2.0, w as f32 / 2.0 - 3.0);
            let top = if cut % 4 == 3 { 8.0 } else { 5.0 };
            s.part(|l| {
                l.blob(cx - r * 0.7, h as f32 - 3.0, 3.2, 1.8, BARK_DK);
                l.blob(cx + r * 0.8, h as f32 - 2.6, 3.0, 1.6, BARK_DK);
                l.blob(cx, h as f32 - 4.0, r + 0.6, 3.0, BARK);
                rect(l, (cx - r) as i32, top as i32, (r * 2.0) as i32, h as i32 - 4 - top as i32, BARK);
                for x in 0..w as i32 {
                    if hash(x, 3, cut) < 0.4 {
                        for y in top as i32 + 2..h as i32 - 3 {
                            if l.get(x, y).is_some() {
                                l.dot(x, y, if hash(x, y, cut) < 0.75 { BARK_DK } else { MOSS });
                            }
                        }
                    }
                }
            });
            if cut % 4 == 3 {
                // Snapped, not sawn: by something bigger than a saw.
                s.part(|l| {
                    for (k, x) in ((cx - r) as i32..(cx + r) as i32).enumerate() {
                        let up = [6, 3, 7, 4, 1, 5, 3, 6, 2, 4, 6, 3][k % 12];
                        rect(l, x, up, 1, 10 - up, if k % 3 == 0 { CUT_DK } else { CUT });
                    }
                });
            } else {
                s.part(|l| {
                    l.blob(cx, top, r, r * 0.45, CUT);
                    l.blob(cx, top, r * 0.68, r * 0.3, CUT_DK);
                    l.blob(cx, top, r * 0.45, r * 0.19, CUT);
                    l.limb(&[v(cx, top), v(cx + r * 0.7, top + 1.0)], 0.4, 0.4, BARK_DK);
                    if cut % 4 == 2 {
                        l.blob(cx - r * 0.5, top, 3.0, 1.4, MOSS);
                    }
                });
            }
            s
        }
        CampThing::LogDeck => {
            let mut s = Sheet::new(86, 46);
            for (row, n) in [(0, 6), (1, 5), (2, 3)] {
                for k in 0..n {
                    // The top row has started to roll.
                    let slip = if row == 2 { k as f32 * 2.5 } else { 0.0 };
                    let x = 8.0 + row as f32 * 5.5 + k as f32 * 11.0 + slip;
                    let y = 39.0 - row as f32 * 9.4;
                    let r = 5.2 + hash(k, row, 6) * 0.8;
                    log_side(&mut s, v(x + 13.0, y - 7.0), v(x, y), r, (row * 7 + k) as u32);
                }
            }
            weather(&mut s, 5);
            s
        }
        CampThing::FallenLog => {
            let mut s = Sheet::new(92, 22);
            log_side(&mut s, v(8.0, 13.0), v(82.0, 14.0), 6.4, 40);
            for x in [22.0f32, 47.0, 63.0] {
                s.part(|l| l.limb(&[v(x, 8.0), v(x + 3.0, 2.5)], 1.6, 1.0, BARK_DK));
            }
            weather(&mut s, 6);
            s
        }
        CampThing::Locomotive => {
            // A little geared logging engine, facing right, going nowhere.
            let mut s = Sheet::new(108, 62);
            // Frame and buffer beam.
            s.part(|l| rect(l, 6, 44, 94, 4, RUST_DK));
            // Cab, windows black, roof buckled.
            s.part(|l| rect(l, 24, 16, 22, 28, IRON));
            s.part(|l| rect(l, 28, 20, 13, 11, VOID));
            s.part(|l| l.limb(&[v(20.0, 14.0), v(34.0, 13.0), v(50.0, 16.5)], 1.8, 1.4, RUST));
            // Tender bunker, still with a little cordwood in it.
            s.part(|l| rect(l, 6, 28, 17, 16, IRON));
            for (k, x) in [9.0f32, 13.5, 18.0].into_iter().enumerate() {
                log_end(&mut s, x, 25.5 + (k % 2) as f32, 2.6);
            }
            // Boiler, bands, domes, the tall stack leaning.
            s.part(|l| {
                rect(l, 46, 23, 44, 17, IRON);
                l.blob(90.0, 31.5, 3.0, 8.5, IRON);
                for x in [52, 63, 74, 85] {
                    rect(l, x, 23, 2, 17, IRON_LT);
                }
                rect(l, 47, 26, 40, 1, IRON_LT);
                rect(l, 47, 36, 40, 2, SOOT);
            });
            s.part(|l| {
                l.blob(58.0, 20.5, 4.6, 4.0, RUST);
                rect(l, 54, 20, 9, 4, RUST);
            });
            s.part(|l| rect(l, 69, 17, 5, 6, IRON_LT));
            s.part(|l| {
                l.limb(&[v(82.0, 23.0), v(84.0, 8.0)], 2.6, 3.0, SOOT);
                l.limb(&[v(80.0, 5.0), v(89.0, 6.0)], 2.4, 2.4, SOOT);
            });
            // Dead headlamp, smokebox door hanging open.
            s.part(|l| {
                rect(l, 91, 18, 6, 6, IRON_LT);
                rect(l, 94, 19, 3, 4, VOID);
            });
            s.part(|l| l.limb(&[v(94.0, 27.0), v(100.0, 30.0), v(101.0, 38.0)], 1.2, 1.2, RUST));
            // Something tore the side of the boiler open.
            s.part(|l| {
                for k in 0..4 {
                    let x = 65.0 + k as f32 * 3.4;
                    l.limb(&[v(x + 2.0, 26.0), v(x, 37.0)], 0.8, 0.4, VOID);
                }
            });
            // Pilot.
            s.part(|l| {
                for k in 0..5 {
                    l.limb(&[v(96.0, 46.0), v(98.0 + k as f32 * 1.8, 57.0)], 0.8, 0.8, RUST_DK);
                }
            });
            for x in [13.0f32, 25.0] {
                wheel(&mut s, x, 52.0, 5.0);
            }
            for x in [48.0f32, 62.0, 76.0] {
                wheel(&mut s, x, 50.5, 7.0);
            }
            wheel(&mut s, 89.0, 53.0, 4.2);
            s.part(|l| l.limb(&[v(47.0, 51.0), v(77.0, 52.0)], 1.2, 1.2, IRON_LT));
            weather(&mut s, 7);
            s
        }
        CampThing::LogCar => {
            let mut s = Sheet::new(78, 44);
            for (row, n) in [(0, 3), (1, 2)] {
                for k in 0..n {
                    let y = 27.0 - row as f32 * 8.0 - k as f32 * 2.2;
                    log_side(&mut s, v(6.0 + k as f32 * 2.0, y), v(66.0 + k as f32 * 3.0, y), 4.6, (row * 5 + k) as u32 + 50);
                }
            }
            s.part(|l| rect(l, 3, 31, 72, 4, RUST_DK));
            for x in [9, 38, 67] {
                s.part(|l| rect(l, x, 12, 2, 20, IRON));
            }
            for x in [12.0f32, 23.0, 55.0, 66.0] {
                wheel(&mut s, x, 38.0, 4.4);
            }
            weather(&mut s, 8);
            s
        }
        CampThing::WreckedCar => {
            let mut s = Sheet::new(104, 50);
            // Tipped on its side, wheels to the sky, logs where they rolled.
            s.part(|l| l.limb(&[v(8.0, 40.0), v(64.0, 22.0)], 2.6, 2.6, RUST_DK));
            for (x, y) in [(14.0f32, 30.0f32), (24.0, 27.0), (46.0, 20.0), (56.0, 17.0)] {
                wheel(&mut s, x, y, 4.6);
            }
            log_side(&mut s, v(26.0, 33.0), v(84.0, 27.0), 4.8, 61);
            log_side(&mut s, v(16.0, 42.0), v(74.0, 41.0), 5.0, 62);
            log_side(&mut s, v(52.0, 46.0), v(97.0, 35.0), 4.6, 63);
            weather(&mut s, 9);
            s
        }
        CampThing::SteamDonkey => {
            let mut s = Sheet::new(66, 66);
            // Log skids, a drum of rotten cable, an upright boiler with its stack bent over.
            log_side(&mut s, v(5.0, 56.0), v(58.0, 56.0), 4.0, 70);
            s.part(|l| {
                rect(l, 12, 20, 20, 32, IRON);
                l.blob(22.0, 20.0, 10.0, 4.0, IRON_LT);
                for y in [27, 36, 45] {
                    rect(l, 12, y, 20, 2, IRON_LT);
                }
                rect(l, 18, 39, 8, 6, VOID);
            });
            s.part(|l| l.limb(&[v(22.0, 17.0), v(22.0, 9.0), v(30.0, 5.0)], 3.0, 3.0, SOOT));
            s.part(|l| {
                l.blob(46.0, 43.0, 10.0, 10.0, IRON);
                l.blob(46.0, 43.0, 7.5, 7.5, RUST);
                for k in 0..4 {
                    l.limb(&[v(39.5, 38.0 + k as f32 * 3.0), v(52.5, 38.0 + k as f32 * 3.0)], 0.4, 0.4, RUST_DK);
                }
                l.blob(46.0, 43.0, 2.0, 2.0, SOOT);
            });
            s.part(|l| l.limb(&[v(54.0, 48.0), v(60.0, 58.0), v(64.0, 62.0)], 0.9, 0.9, RUST_DK));
            log_side(&mut s, v(2.0, 61.0), v(56.0, 61.0), 4.0, 71);
            weather(&mut s, 10);
            s
        }
        CampThing::SawBlade => {
            // Half sunk in the ground where it was flung.
            let mut s = Sheet::new(32, 20);
            s.part(|l| {
                for k in 0..22 {
                    let a = std::f32::consts::PI * (1.0 + k as f32 / 21.0);
                    l.blob(16.0 + a.cos() * 14.0, 17.0 + a.sin() * 14.0, 1.3, 1.3, IRON_LT);
                }
                l.blob(16.0, 17.0, 13.0, 13.0, IRON);
                l.blob(16.0, 17.0, 3.0, 3.0, SOOT);
            });
            for y in 18..20 {
                for x in 0..32 {
                    s.dot(x, y, if hash(x, y, 80) < 0.5 { MOSS } else { BARK_DK });
                }
            }
            weather(&mut s, 11);
            s
        }
        CampThing::Bones => {
            // Something big, picked clean.
            let mut s = Sheet::new(42, 20);
            s.part(|l| l.limb(&[v(9.0, 14.0), v(22.0, 11.0), v(36.0, 15.0)], 1.4, 0.9, BONE));
            for k in 0..5 {
                let x = 14.0 + k as f32 * 4.0;
                s.part(|l| l.limb(&[v(x, 12.0), v(x + 3.0, 5.0), v(x + 5.0, 15.0)], 0.7, 0.5, BONE));
            }
            s.part(|l| {
                l.blob(6.0, 13.0, 4.2, 3.6, BONE);
                l.limb(&[v(4.0, 15.0), v(1.5, 17.0)], 1.5, 1.0, BONE);
                l.dot(5, 12, OUTLINE);
                l.dot(6, 12, OUTLINE);
            });
            s
        }
    }
}

/// The railway smoothed into close steps: where, and which way it runs there.
fn rail_steps() -> Vec<(Vec2, Vec2)> {
    let p: Vec<Vec2> = RAILS.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut pts = Vec::new();
    for seg in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(seg - 1), at(seg), at(seg + 1), at(seg + 2));
        let n = ((c - b).length() * 24.0) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            pts.push(
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t),
            );
        }
    }
    (0..pts.len() - 1).map(|i| (pts[i], (pts[i + 1] - pts[i]).normalize_or(Vec2::X))).collect()
}

/// The ground of the town: mud trodden bare round the buildings, sawdust by the mill, ash by the
/// burned bunkhouse, footprints twice the length of a person, and the railway laid over it.
fn paint_ground(world: &worldbox_core::World) -> (Vec<u8>, usize, usize) {
    let (w, h) = (((X1 - X0) * PX) as usize, ((Y1 - Y0) * PX) as usize);
    let mut raw = vec![0u8; w * h * 4];
    let mut put = |x: i32, y: i32, c: [f32; 3], a: f32| {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            return;
        }
        let i = (y as usize * w + x as usize) * 4;
        let k = a.clamp(0.0, 1.0);
        let old = raw[i + 3] as f32 / 255.0;
        let out = k + old * (1.0 - k);
        for n in 0..3 {
            raw[i + n] = ((c[n] * k + raw[i + n] as f32 * old * (1.0 - k)) / out.max(0.001)) as u8;
        }
        raw[i + 3] = (out * 255.0) as u8;
    };
    // How bare each tile is: most by the doors and lanes.
    let (tw, th) = ((X1 - X0) as usize, (Y1 - Y0) as usize);
    let mut bare = vec![0.0f32; (tw + 1) * (th + 1)];
    for ty in 0..=th {
        for tx in 0..=tw {
            let (x, y) = (X0 + tx as f32, Y0 + ty as f32);
            // How far to the nearest wall.
            let off = world
                .custom_structures
                .iter()
                .filter_map(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint))
                .map(|(x0, y0, x1, y1)| {
                    let dx = (x0 as f32 - x).max(x - x1 as f32 - 1.0).max(0.0);
                    let dy = (y0 as f32 + 2.0 - y).max(y - y1 as f32 - 1.5).max(0.0);
                    (dx * dx + dy * dy).sqrt()
                })
                .fold(f32::MAX, f32::min);
            let b = 0.72 * (1.0 - off / 5.5).clamp(0.0, 1.0);
            let near_path = (-2..=2).any(|oy: i32| {
                (-2..=2).any(|ox: i32| world.tile((x as i32 + ox) as usize, (y as i32 + oy) as usize) == TileKind::Path)
            });
            let rail = off_the_rails(x, y).0;
            bare[ty * (tw + 1) + tx] = b + if near_path { 0.3 } else { 0.0 } + if rail < 2.4 { 0.35 } else { 0.0 };
        }
    }
    for py in 0..h as i32 {
        for px in 0..w as i32 {
            let (fx, fy) = ((px as f32 + 0.5) / PX, (py as f32 + 0.5) / PX);
            let (ix, iy) = (fx as usize, fy as usize);
            let (sx, sy) = (fx.fract(), fy.fract());
            let b = |x: usize, y: usize| bare[y.min(th) * (tw + 1) + x.min(tw)];
            let amount = (b(ix, iy) * (1.0 - sx) + b(ix + 1, iy) * sx) * (1.0 - sy)
                + (b(ix, iy + 1) * (1.0 - sx) + b(ix + 1, iy + 1) * sx) * sy;
            let (u, v) = (X0 + fx, Y0 + fy);
            let (n, grain) = (fbm(u * 0.55, v * 0.55, 61), hash(px / 2, py / 2, 62));
            if world.tile(u as usize, v as usize) == TileKind::Path {
                continue;
            }
            if amount + n * 0.95 + grain * 0.12 > 0.98 {
                let c = if n > 0.55 { [104.0, 84.0, 60.0] } else { [118.0, 98.0, 70.0] };
                put(px, py, c, 0.82);
            } else if amount + n * 0.95 + grain * 0.4 > 0.98 {
                put(px, py, [126.0, 122.0, 74.0], 0.6);
            }
            // Sawdust fanned out from the mill and under the burner, ash by the burned bunkhouse.
            for (cx, cy, rx, ry, c) in [
                (141.0, 75.5, 9.0, 3.4, [204.0, 172.0, 118.0]),
                (147.5, 71.0, 5.0, 5.0, [190.0, 156.0, 104.0]),
                (94.0, 88.5, 5.5, 2.6, [58.0, 54.0, 54.0]),
                (153.0, 74.0, 5.0, 2.4, [70.0, 62.0, 58.0]),
            ] {
                let d = ((u - cx) / rx).powi(2) + ((v - cy) / ry).powi(2);
                if d + n * 0.7 + grain * 0.5 < 1.0 {
                    put(px, py, c, 0.85);
                }
            }
        }
    }
    // Bare feet, each print longer than a person is wide by three, crossing and recrossing town.
    for (k, trail) in [
        [(150.0f32, 77.0f32), (126.0, 86.0)],
        [(114.0, 78.0), (100.0, 80.5)],
        [(88.0, 92.0), (112.0, 99.0)],
        [(137.0, 98.0), (160.0, 86.0)],
        [(80.0, 68.0), (92.0, 76.0)],
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (Vec2::from(trail[0]), Vec2::from(trail[1]));
        let dir = (b - a).normalize();
        let side = Vec2::new(-dir.y, dir.x);
        let n = ((b - a).length() / 3.6) as i32;
        for i in 0..n {
            let foot = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = a + dir * (i as f32 * 3.6) + side * (foot + (i as f32 * 0.7 + k as f32).sin() * 0.4);
            for py in -20..=20 {
                for px in -20..=20 {
                    let p = Vec2::new(px as f32, py as f32) / (PX * 1.5);
                    let (l, s) = (p.dot(dir), p.dot(side) * foot.signum());
                    let sole = (l / 0.72).powi(2) + (s / 0.34).powi(2) < 1.0;
                    let toes = (0..5).any(|t| {
                        let (tl, ts) = (0.86 - (t as f32 - 0.6).abs() * 0.07, 0.3 - t as f32 * 0.15);
                        (l - tl).powi(2) + (s - ts).powi(2) < 0.0072
                    });
                    if sole || toes {
                        put(((at.x - X0) * PX) as i32 + px, ((at.y - Y0) * PX) as i32 + py, [58.0, 48.0, 36.0], 0.5);
                    }
                }
            }
        }
    }
    // The railway: ballast, then ties (some rotted out), then rails (some lifted).
    let steps = rail_steps();
    for pass in 0..3 {
        for (i, &(p, dir)) in steps.iter().enumerate() {
            let side = Vec2::new(-dir.y, dir.x);
            let s = i as f32 / 24.0;
            let tie = (s / 0.9) as i32;
            for k in -26..=26 {
                let d = k as f32 / 20.0;
                let q = (p + side * d - Vec2::new(X0, Y0)) * PX;
                let (x, y) = (q.x as i32, q.y as i32);
                let g = hash(x, y, 63);
                match pass {
                    0 if g < 0.5 - (d.abs() - 1.0).max(0.0) => put(x, y, [120.0 + g * 40.0, 112.0 + g * 40.0, 100.0 + g * 40.0], 0.9),
                    1 if d.abs() < 1.0 && s / 0.9 - (tie as f32) < 0.42 && hash(tie, 5, 64) > 0.16 => {
                        let c = if hash(tie, k / 4, 65) < 0.3 { GREYED } else { BARK_DK };
                        put(x, y, c.map(f32::from), 1.0);
                    }
                    2 if (d.abs() - 0.62).abs() < 0.085 && hash(tie / 3, (d > 0.0) as i32, 66) > 0.07 => {
                        let c = if g < 0.35 { RUST_DK } else if d.abs() > 0.62 { IRON_LT } else { RUST };
                        put(x, y, c.map(f32::from), 1.0);
                    }
                    _ => {}
                }
            }
        }
    }
    (raw, w, h)
}

/// A bank of mist: a long soft shape in a few flat steps, so it sits with the pixel art.
pub(crate) fn paint_mist(salt: u32) -> (Vec<u8>, usize, usize) {
    let (w, h) = (150usize, 48usize);
    let mut raw = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = ((x as f32 / w as f32 - 0.5) * 2.0, (y as f32 / h as f32 - 0.5) * 2.0);
            let round = 1.0 - (dx * dx + dy * dy);
            let a = (round * 1.1 + (fbm(x as f32 * 0.05, y as f32 * 0.13, salt) - 0.5) * 1.7).clamp(0.0, 1.0) * round.clamp(0.0, 0.5) * 2.0;
            let steps = (a * 5.0 + hash(x as i32, y as i32, salt) * 0.35).floor() / 5.0;
            let i = (y * w + x) * 4;
            raw[i..i + 4].copy_from_slice(&[206, 214, 212, (steps.clamp(0.0, 1.0) * 72.0) as u8]);
        }
    }
    (raw, w, h)
}

#[derive(Component)]
pub struct Mist {
    speed: f32,
    phase: f32,
    y: f32,
}

#[derive(Resource, Default)]
pub struct CampScene {
    seed: u64,
    showing: bool,
    entities: Vec<Entity>,
}

/// Lays the scenery out when the logging town shows, and clears it away when it goes.
pub fn sync_camp(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut scene: ResMut<CampScene>,
) {
    let world = &sandbox.world;
    let here = is_logging_town(world);
    if scene.showing == here && (!here || scene.seed == world.seed) {
        return;
    }
    scene.showing = here;
    scene.seed = world.seed;
    for e in scene.entities.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    if !here {
        return;
    }
    // Everything hangs on one root, so it can all be hidden together.
    let (raw, w, h) = paint_ground(world);
    let ground = image_of(&mut images, w, h, raw);
    let mid = tile_to_world((X0 + X1) * 0.5, (Y0 + Y1) * 0.5);
    let mut pictures: Vec<((CampThing, u32), Handle<Image>, Vec2)> = Vec::new();
    let mut lying = Vec::new();
    for (i, p) in camp_props(world).into_iter().enumerate() {
        let cut = if p.thing == CampThing::Stump { (hash(i as i32, 7, 12) * 3.6) as u32 } else { 0 };
        let key = (p.thing, cut);
        if !pictures.iter().any(|x| x.0 == key) {
            let s = draw_thing(p.thing, cut);
            let img = image_of(&mut images, s.w, s.h, s.finish());
            pictures.push((key, img, Vec2::new(s.w as f32, s.h as f32) * p.thing.per_px()));
        }
        let (_, img, size) = pictures.iter().find(|x| x.0 == key).unwrap().clone();
        lying.push((p, img, size));
    }
    let mists: Vec<Handle<Image>> = (0..3)
        .map(|k| {
            let (raw, w, h) = paint_mist(90 + k * 7);
            image_of(&mut images, w, h, raw)
        })
        .collect();
    let root = commands
        .spawn((Transform::default(), Visibility::Visible))
        .with_children(|kids| {
            kids.spawn((
                Sprite { image: ground, custom_size: Some(Vec2::new(X1 - X0, Y1 - Y0) * 10.0), ..default() },
                Transform::from_xyz(mid.x, mid.y, 0.5),
            ));
            for (p, image, size) in lying {
                let at = tile_to_world(p.x, p.y);
                kids.spawn((
                    Sprite { image, custom_size: Some(size), flip_x: p.flip, ..default() },
                    Transform::from_xyz(at.x, at.y + size.y * 0.5 - 2.0, crate::render::depth(p.y)),
                ));
            }
            for k in 0..BANKS_OF_MIST {
                let r = |n: i32| hash(k as i32, n, world.seed as u32);
                let y = 54.0 + k as f32 * 6.6 + r(1) * 5.0;
                kids.spawn((
                    Sprite {
                        image: mists[k % 3].clone(),
                        custom_size: Some(Vec2::new(150.0, 48.0) * (2.2 + r(2) * 1.4)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 2.505),
                    Mist { speed: 0.35 + r(3) * 0.5, phase: r(4), y },
                ));
            }
        })
        .id();
    scene.entities.push(root);
}

/// The mist drifts through from west to east and round again. All of it hides while a building's
/// inside fills the view.
pub fn drift_mist(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    scene: Res<CampScene>,
    mut mist: Query<(&Mist, &mut Transform, &mut Sprite)>,
    mut vis: Query<&mut Visibility>,
) {
    let Some(&root) = scene.entities.first() else { return };
    if let Ok(mut v) = vis.get_mut(root) {
        *v = if sandbox.selected_home.is_some() { Visibility::Hidden } else { Visibility::Visible };
    }
    let t = time.elapsed_secs();
    for (m, mut tf, mut s) in &mut mist {
        let across = (m.phase + t * m.speed / 150.0).fract();
        let at = tile_to_world(45.0 + across * 150.0, m.y + (t * 0.05 + m.phase * 9.0).sin() * 1.5);
        tf.translation.x = at.x.clamp(-(WORLD_W as f32) * 5.0, WORLD_W as f32 * 5.0);
        tf.translation.y = at.y;
        // Thinning out at either side, so none of it pops in.
        let edge = (across.min(1.0 - across) * 8.0).min(1.0);
        s.color = Color::srgba(1.0, 1.0, 1.0, edge * (0.75 + 0.25 * (t * 0.13 + m.phase * 20.0).sin()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{logging_town::LOGGING_AREA_SLUG, Spot};

    #[test]
    fn the_things_lying_about_and_the_ground_are_painted() {
        let world = worldbox_core::World::generate_area(7, Spot::from_slug(LOGGING_AREA_SLUG).unwrap());
        let (raw, w, h) = paint_ground(&world);
        assert_eq!(raw.len(), w * h * 4);
        let covered = raw.chunks(4).filter(|p| p[3] > 0).count();
        assert!(covered > w * h / 20 && covered < w * h * 3 / 4, "{covered} of {}", w * h);
        for thing in [
            CampThing::Stump, CampThing::LogDeck, CampThing::FallenLog, CampThing::Locomotive, CampThing::LogCar,
            CampThing::WreckedCar, CampThing::SteamDonkey, CampThing::SawBlade, CampThing::Bones,
        ] {
            for cut in 0..if thing == CampThing::Stump { 4 } else { 1 } {
                let s = draw_thing(thing, cut);
                let inked = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y).is_some()).count();
                assert!(inked * 5 > s.w * s.h, "{thing:?} {cut} is nearly empty");
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/thing-{thing:?}-{cut}-{}x{}.rgba", s.w, s.h), s.finish()).unwrap();
                }
            }
        }
        if let Ok(dir) = std::env::var("ART_OUT") {
            std::fs::write(format!("{dir}/ground-{w}x{h}.rgba"), raw).unwrap();
        }
    }
}
