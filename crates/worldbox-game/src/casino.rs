//! Lucky Bend, the casino town in River Bend (core village/casino_town.rs): its paved strip and
//! plaza, the river's soft edges, the fountain, palms and parked cars, the lights, and the people
//! who work there, always inside the buildings.
//! Scenery only, drawn by each viewer's page, like the logging town (camp.rs).

use bevy::prelude::*;
use worldbox_core::village::scale::Scaled;
use worldbox_core::village::casino_town::{
    is_casino_town, off_the_river, river_half_width, CasinoThing, DOCK, OWNER, PARKING, PLAZA, PROPS,
    STRIP, STRIP_ROW, TOWN_NAME,
};
use worldbox_core::village::wander;
use worldbox_core::village::resident_art::{staff, Step, SECURITY, STAFF, WAITRESS};
use worldbox_core::village_interiors::{casino_people, casino_slots, village_interior_plane};
use worldbox_core::{custom_structure_tile_rect, PlaneGrid, TileKind, World};

use crate::nephilim::{fbm, hash, image_of, tile_to_world, Sheet, OUTLINE};
use crate::sprites::{AVATAR_TALL, INDOORS_SCALE};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_report_casino(s) { if (typeof window !== 'undefined') window.__wbCasino = String(s); }
"#)]
extern "C" {
    fn wb_report_casino(s: &str);
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_report_casino(_s: &str) {}

/// Pixels per tile of the ground picture.
const PX: f32 = 10.0;
/// And for the people, who stand as tall as the characters who come in.
const PERSON_SCALE: f32 = AVATAR_TALL * INDOORS_SCALE / 32.0;
/// How many pictures the things that move have.
const FRAMES: usize = 4;
/// The room fills this many world units when it's open, and stands in front of everything.
const ROOM: Vec2 = Vec2::new(800.0, 500.0);

type Rgb = [u8; 3];
const GOLD: Rgb = [240, 194, 78];
const GOLD_DK: Rgb = [172, 120, 40];
const BULB: Rgb = [255, 246, 200];
const BULB_OFF: Rgb = [150, 104, 60];
const RED: Rgb = [208, 46, 60];
const RED_DK: Rgb = [140, 28, 44];
const PINK: Rgb = [255, 112, 176];
const CYAN: Rgb = [96, 226, 255];
const NIGHT: Rgb = [36, 24, 48];
const STONE: Rgb = [226, 216, 200];
const STONE_DK: Rgb = [178, 166, 154];
const STEEL: Rgb = [176, 182, 194];

fn rect(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.dot(xx, yy, c);
        }
    }
}

fn dim(c: Rgb, by: i32) -> Rgb {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

fn words(s: &mut Sheet, cx: i32, y: i32, text: &str, c: Rgb, scale: i32) {
    let (dots, w) = worldbox_core::village::sign_dots(text);
    let x0 = cx - w as i32 * scale / 2;
    for (dx, dy) in dots {
        rect(s, x0 + dx as i32 * scale, y + dy as i32 * scale, scale, scale, c);
    }
}

/// Bulbs all round a board, chasing: `k` is which picture this is.
fn bulbs(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, k: usize) {
    let lit = |i: i32| if (i + k as i32) % FRAMES as i32 == 0 { BULB_OFF } else { BULB };
    for (i, bx) in (x..x + w).step_by(3).enumerate() {
        rect(s, bx, y, 2, 2, lit(i as i32));
        rect(s, bx, y + h - 2, 2, 2, lit(-(i as i32) + 400));
    }
    for (i, by) in (y..y + h).step_by(3).enumerate() {
        rect(s, x, by, 2, 2, lit(-(i as i32) + 400));
        rect(s, x + w - 2, by, 2, 2, lit(i as i32));
    }
}

/// How many pictures a thing has.
fn frames_of(thing: CasinoThing) -> usize {
    match thing {
        CasinoThing::WelcomeSign | CasinoThing::Fountain | CasinoThing::Lights => FRAMES,
        _ => 1,
    }
}

/// One of the things, as a picture; `k` is which of its pictures.
pub(crate) fn draw_thing(thing: CasinoThing, k: usize) -> Sheet {
    let v = Vec2::new;
    match thing {
        CasinoThing::WelcomeSign => {
            let mut s = Sheet::new(116, 96);
            for x in [22, 88] {
                s.part(|l| {
                    rect(l, x, 40, 6, 53, STEEL);
                    rect(l, x + 4, 40, 2, 53, dim(STEEL, -50));
                });
                s.part(|l| l.blob(x as f32 + 3.0, 92.0, 8.0, 3.0, STONE_DK));
            }
            // An arrow of bulbs down to the strip, and a gold star over it all.
            s.part(|l| {
                rect(l, 3, 14, 110, 48, NIGHT);
                rect(l, 5, 16, 106, 44, RED_DK);
                rect(l, 9, 20, 98, 36, [48, 26, 70]);
            });
            bulbs(&mut s, 5, 16, 106, 44, k);
            words(&mut s, 59, 25, "WELCOME TO", CYAN, 1);
            words(&mut s, 59, 34, "LUCKY BEND", GOLD_DK, 2);
            words(&mut s, 58, 33, "LUCKY BEND", if k == 2 { BULB } else { GOLD }, 2);
            words(&mut s, 58, 48, "OPEN ALL NIGHT", if k % 2 == 0 { PINK } else { dim(PINK, -40) }, 1);
            s.part(|l| {
                for i in 0..5 {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 5.0 * std::f32::consts::TAU;
                    let b = a + std::f32::consts::TAU / 10.0;
                    let c = a - std::f32::consts::TAU / 10.0;
                    let at = |a: f32, r: f32| v(58.0 + a.cos() * r, 12.0 + a.sin() * r);
                    for t in 0..9 {
                        let tip = at(a, 11.0);
                        let base = at(b, 4.4).lerp(at(c, 4.4), t as f32 / 8.0);
                        l.limb(&[tip, base], 0.6, 0.9, GOLD);
                    }
                }
                l.blob(58.0, 12.0, 4.0, 4.0, if k % 2 == 0 { BULB } else { GOLD });
            });
            s
        }
        CasinoThing::Fountain => {
            let mut s = Sheet::new(104, 84);
            let water: Rgb = [84, 190, 226];
            s.part(|l| {
                l.blob(52.0, 64.0, 49.0, 17.0, STONE_DK);
                l.blob(52.0, 61.0, 49.0, 17.0, STONE);
            });
            s.part(|l| {
                l.blob(52.0, 60.0, 43.0, 13.0, [40, 118, 168]);
                l.blob(52.0, 61.5, 42.0, 11.0, water);
            });
            for i in 0..26 {
                let (a, r) = (hash(i, 1, 5) * std::f32::consts::TAU, 0.35 + 0.6 * hash(i, 2, 5));
                let slide = ((k as i32 + i) % 4) as f32 * 1.6;
                let (x, y) = (52.0 + a.cos() * 40.0 * r + slide, 61.5 + a.sin() * 10.0 * r);
                rect(&mut s, x as i32, y as i32, 5, 1, [206, 244, 255]);
            }
            // The middle bowl, on its stem.
            s.part(|l| {
                rect(l, 47, 40, 10, 22, STONE_DK);
                rect(l, 49, 40, 3, 22, STONE);
            });
            s.part(|l| {
                l.blob(52.0, 40.0, 21.0, 6.5, STONE_DK);
                l.blob(52.0, 38.0, 21.0, 6.0, STONE);
                l.blob(52.0, 37.5, 18.0, 4.2, water);
            });
            // Jets: droplets along arcs, a step further on in each picture.
            for (n, (x0, y0, reach, high)) in
                [(52.0f32, 34.0f32, 0.0f32, 26.0f32), (52.0, 34.0, 15.0, 17.0), (52.0, 34.0, -15.0, 17.0), (52.0, 36.0, 31.0, 14.0), (52.0, 36.0, -31.0, 14.0)]
                    .into_iter()
                    .enumerate()
            {
                for i in 0..22 {
                    let t = (i as f32 + k as f32 / FRAMES as f32 * 2.0) / 22.0;
                    let fall = if reach == 0.0 { 0.0 } else if reach.abs() > 20.0 { 24.0 } else { 3.0 };
                    let (x, y) = (x0 + reach * t, y0 - high * 4.0 * t * (1.0 - t) + fall * t * t);
                    let c = if i % 3 == 0 { [255, 255, 255] } else { [178, 232, 250] };
                    let w = if n == 0 { 2 + (i % 3) } else { 2 };
                    rect(&mut s, x as i32 - w / 2, y as i32, w, 2, c);
                }
            }
            for (i, x) in [(0i32, 16), (1, 84), (2, 50), (3, 32), (0, 68)] {
                if (i as usize + k) % 4 != 0 {
                    rect(&mut s, x, 62 + i % 3, 7, 1, [255, 255, 255]);
                    rect(&mut s, x + 2, 60 + i % 3, 2, 2, [220, 246, 255]);
                }
            }
            // Lights under the rim.
            for i in 0..11 {
                let a = 0.25 + i as f32 / 10.0 * (std::f32::consts::PI - 0.5);
                let c = [PINK, GOLD, CYAN][(i + k) % 3];
                rect(&mut s, (52.0 + a.cos() * 46.0) as i32, (64.0 + a.sin() * 14.0) as i32, 3, 2, c);
            }
            s
        }
        CasinoThing::BearStatue => {
            let mut s = Sheet::new(58, 70);
            s.part(|l| {
                rect(l, 10, 50, 38, 17, [96, 40, 62]);
                rect(l, 7, 47, 44, 5, STONE);
                rect(l, 7, 64, 44, 4, STONE_DK);
            });
            words(&mut s, 29, 55, "LUCKY", GOLD, 1);
            // Up on his hind legs, one paw out to be shaken.
            s.part(|l| {
                l.blob(21.0, 42.0, 6.0, 6.0, GOLD_DK);
                l.blob(36.0, 42.0, 6.0, 6.0, GOLD_DK);
                l.blob(28.5, 31.0, 12.0, 14.0, GOLD);
                l.blob(28.5, 34.0, 7.5, 9.0, dim(GOLD, 14));
            });
            s.part(|l| l.limb(&[v(19.0, 25.0), v(13.0, 34.0), v(17.0, 38.0)], 3.6, 3.0, GOLD));
            s.part(|l| l.limb(&[v(38.0, 25.0), v(46.0, 24.0), v(50.0, 18.0)], 3.6, 3.0, GOLD));
            s.part(|l| {
                l.blob(21.0, 7.0, 3.6, 3.6, GOLD_DK);
                l.blob(36.0, 7.0, 3.6, 3.6, GOLD_DK);
                l.blob(28.5, 13.0, 10.0, 9.0, GOLD);
                l.blob(28.5, 16.5, 5.0, 3.8, BULB);
                rect(l, 27, 14, 3, 2, OUTLINE);
                rect(l, 23, 11, 2, 2, OUTLINE);
                rect(l, 32, 11, 2, 2, OUTLINE);
                rect(l, 22, 6, 2, 2, BULB);
            });
            s
        }
        CasinoThing::Palm => {
            let mut s = Sheet::new(52, 78);
            s.part(|l| {
                l.blob(26.0, 73.0, 9.0, 3.6, STONE_DK);
                l.blob(26.0, 71.5, 8.0, 2.8, [104, 74, 52]);
            });
            s.part(|l| {
                l.limb(&[v(26.0, 71.0), v(25.0, 50.0), v(27.5, 24.0)], 2.8, 1.9, [168, 122, 80]);
                for y in (28..70).step_by(5) {
                    rect(l, 23, y, 6, 1, [118, 80, 54]);
                }
            });
            // Fairy lights wound up the trunk.
            for (i, y) in (30..68).step_by(7).enumerate() {
                rect(&mut s, 24 + (i as i32 % 2) * 3, y, 2, 2, [BULB, PINK, CYAN][i % 3]);
            }
            for (i, (dx, dy, droop)) in [(-23.0f32, 2.0f32, 15.0f32), (23.0, 1.0, 15.0), (-20.0, -9.0, 5.0), (20.0, -10.0, 6.0), (-9.0, -17.0, -2.0), (10.0, -17.0, -2.0), (-12.0, 9.0, 17.0), (13.0, 9.0, 17.0)]
                .into_iter()
                .enumerate()
            {
                let green = if i % 2 == 0 { [70, 146, 74] } else { [94, 176, 88] };
                s.part(|l| {
                    let (a, m, b) = (v(27.0, 22.0), v(27.0 + dx * 0.55, 20.0 + dy), v(27.0 + dx, 20.0 + dy.min(4.0) + droop));
                    l.limb(&[a, m, b], 2.8, 0.7, green);
                    l.limb(&[a, m, b], 0.5, 0.4, dim(green, 40));
                });
            }
            s.part(|l| {
                l.blob(25.0, 24.0, 2.0, 2.0, [142, 92, 52]);
                l.blob(29.5, 24.5, 2.0, 2.0, [142, 92, 52]);
            });
            s
        }
        CasinoThing::Car(n) => {
            // Nose out, headlamps to the lane.
            let c = [RED, [64, 118, 206], GOLD, [242, 240, 234], [64, 160, 128], [154, 88, 190]][n as usize % 6];
            let mut s = Sheet::new(36, 36);
            s.part(|l| {
                rect(l, 4, 27, 6, 7, [34, 32, 40]);
                rect(l, 26, 27, 6, 7, [34, 32, 40]);
            });
            s.part(|l| {
                rect(l, 8, 4, 20, 11, dim(c, -14));
                rect(l, 9, 3, 18, 3, dim(c, 24));
            });
            s.part(|l| {
                rect(l, 9, 7, 18, 7, [126, 196, 222]);
                rect(l, 11, 8, 4, 4, [214, 242, 250]);
            });
            s.part(|l| {
                rect(l, 3, 15, 30, 14, c);
                rect(l, 4, 15, 28, 3, dim(c, 30));
                rect(l, 3, 26, 30, 3, dim(c, -44));
            });
            rect(&mut s, 12, 22, 12, 4, [50, 46, 56]);
            for x in (13..24).step_by(3) {
                rect(&mut s, x, 22, 1, 4, STEEL);
            }
            for x in [5, 26] {
                rect(&mut s, x, 21, 5, 5, OUTLINE);
                rect(&mut s, x + 1, 22, 3, 3, BULB);
            }
            rect(&mut s, 15, 27, 6, 2, [250, 250, 244]);
            s
        }
        CasinoThing::Limo => {
            let mut s = Sheet::new(96, 32);
            let c: Rgb = [250, 248, 242];
            s.part(|l| {
                l.blob(20.0, 11.0, 7.0, 8.0, c);
                rect(l, 18, 3, 54, 13, c);
                l.blob(71.0, 11.0, 9.0, 8.0, c);
            });
            for x in [18, 30, 42, 54, 66] {
                s.part(|l| rect(l, x, 6, 9, 7, [74, 70, 104]));
                rect(&mut s, x + 1, 7, 2, 4, [160, 164, 206]);
            }
            s.part(|l| {
                rect(l, 4, 14, 88, 12, c);
                rect(l, 4, 14, 88, 2, [255, 255, 255]);
                rect(l, 4, 21, 88, 2, GOLD);
                rect(l, 4, 24, 88, 2, dim(c, -60));
            });
            rect(&mut s, 89, 16, 4, 4, BULB);
            rect(&mut s, 3, 16, 3, 4, RED);
            for x in [16.0f32, 78.0] {
                s.part(|l| {
                    l.blob(x, 26.0, 5.0, 5.0, [38, 36, 46]);
                    l.blob(x, 26.0, 2.4, 2.4, STEEL);
                });
            }
            s
        }
        CasinoThing::Lights => {
            let mut s = Sheet::new(104, 44);
            for x in [4, 97] {
                s.part(|l| rect(l, x, 6, 3, 36, [84, 62, 70]));
            }
            for i in 0..=30 {
                let t = i as f32 / 30.0;
                let y = 8.0 + 16.0 * 4.0 * t * (1.0 - t) * 0.6;
                let x = 6.0 + t * 92.0;
                rect(&mut s, x as i32, y as i32, 3, 1, OUTLINE);
                if i % 3 == 1 {
                    let c = [GOLD, PINK, CYAN, BULB][(i / 3) % 4];
                    let lit = (i / 3 + k) % FRAMES != 0;
                    rect(&mut s, x as i32 - 1, y as i32 + 1, 4, 5, OUTLINE);
                    rect(&mut s, x as i32, y as i32 + 2, 2, 3, if lit { c } else { dim(c, -110) });
                }
            }
            s
        }
    }
}

/// The part of the map the ground picture covers, in tiles.
const X0: f32 = 0.0;
const Y0: f32 = 52.0;
const X1: f32 = 180.0;
const Y1: f32 = 150.0;

/// The ground of the town: pavements either side of the strip, forecourts and red carpets, the
/// plaza's rings of tile, the parking lot, the dock's planks, and the river's edge smoothed off.
fn paint_ground(world: &World) -> (Vec<u8>, usize, usize) {
    let (w, h) = (((X1 - X0) * PX) as usize, ((Y1 - Y0) * PX) as usize);
    let mut raw = vec![0u8; w * h * 4];
    let doors: Vec<(f32, f32, f32, bool)> = world
        .custom_structures
        .iter()
        .filter(|cs| cs.creator == OWNER)
        .filter_map(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint))
        .filter(|r| r.0 > DOCK.2 || r.3 < DOCK.1 - 6)
        .map(|(x0, _, x1, y1)| ((x0 + x1 + 1) as f32 * 0.5, y1 as f32 + 1.0, (x1 - x0 + 1) as f32 * 0.5, y1 < STRIP_ROW))
        .collect();
    let strip = (STRIP_ROW as f32, STRIP_ROW as f32 + 2.0);
    for py in 0..h {
        let v = Y0 + (py as f32 + 0.5) / PX;
        for px in 0..w {
            let u = X0 + (px as f32 + 0.5) / PX;
            let (ix, iy) = (px as i32, py as i32);
            let grain = hash(ix, iy, 21);
            let mut put = |c: [f32; 3], a: f32| {
                let i = (py * w + px) * 4;
                raw[i] = c[0] as u8;
                raw[i + 1] = c[1] as u8;
                raw[i + 2] = c[2] as u8;
                raw[i + 3] = (a * 255.0) as u8;
            };
            // ── The river's edge ──
            let (off, along) = off_the_river(u, v);
            let shore = off - river_half_width(along) + (fbm(u * 0.7, v * 0.7, 31) - 0.5) * 0.9;
            let on_dock = u >= DOCK.0 as f32 && u < DOCK.2 as f32 + 1.0 && v >= DOCK.1 as f32 && v < DOCK.3 as f32 + 1.0;
            if on_dock {
                // Planks across, a dark gap between, posts along the outer edge.
                let plank = (u * 2.5) as i32;
                let gap = (u * 2.5).fract() < 0.1;
                let edge = v - (DOCK.1 as f32) < 0.12 || DOCK.3 as f32 + 1.0 - v < 0.25;
                let base = 150.0 + hash(plank, 3, 22) * 34.0 + (grain - 0.5) * 14.0;
                let c = if gap || edge { [78.0, 54.0, 40.0] } else { [base, base * 0.74, base * 0.5] };
                put(c, 1.0);
                continue;
            }
            if shore < 1.7 {
                // Where it gets deep: tiles below, a drawn edge here.
                let deep = off - river_half_width(along) * 0.5 + (fbm(u * 0.6, v * 0.6, 32) - 0.5) * 0.8;
                if deep.abs() < 1.25 {
                    let c = if deep + (grain - 0.5) * 0.5 < 0.0 { [22.0, 60.0, 96.0] } else { [46.0, 106.0, 140.0] };
                    put(c.map(|x: f32| x + (grain - 0.5) * 5.0), 1.0);
                    continue;
                }
                if shore > -1.5 {
                    let step = ((shore + grain * 0.22) * 5.0).floor() / 5.0;
                    let c = if step > 0.75 {
                        [224.0, 200.0, 146.0]
                    } else if step > 0.15 {
                        [204.0, 176.0, 122.0]
                    } else if step > -0.1 {
                        [236.0, 246.0, 246.0]
                    } else if step > -0.75 {
                        [104.0, 186.0, 212.0]
                    } else {
                        [80.0, 160.0, 200.0]
                    };
                    let fade = if shore > 1.3 { (1.7 - shore) / 0.4 } else if shore < -1.1 { (shore + 1.5) / 0.4 } else { 1.0 };
                    if fade > grain || fade >= 1.0 {
                        put(c.map(|x: f32| x + (grain - 0.5) * 12.0), 1.0);
                    }
                }
                continue;
            }
            let tile = world.tile(u as usize, v as usize);
            // Slabs: a shade each, with a dark joint.
            let slab = |size: f32, a: [f32; 3], vary: f32| {
                let (gx, gy) = ((u / size).floor(), (v / size).floor());
                let joint = (u / size).fract() * size * PX < 1.0 || (v / size).fract() * size * PX < 1.0;
                let k = if joint { -30.0 } else { (hash(gx as i32, gy as i32, 23) - 0.5) * vary + (grain - 0.5) * 7.0 };
                a.map(|x| x + k)
            };
            let along_strip = u > STRIP.0 as f32 - 1.5 && u < STRIP.1 as f32 + 2.5;
            // ── The plaza ──
            let (pdx, pdy) = ((u - PLAZA.0) / PLAZA.2, (v - PLAZA.1) / PLAZA.3);
            let ring = (pdx * pdx + pdy * pdy).sqrt();
            if ring < 1.0 {
                let a = pdy.atan2(pdx);
                let wedge = ((a / std::f32::consts::TAU + 0.5) * 24.0) as i32;
                let band = (ring * 7.0) as i32;
                let edge = (ring * 7.0).fract() < 0.1;
                let c = if ring > 0.94 || edge {
                    [206.0, 158.0, 84.0]
                } else if band == 6 || band == 3 {
                    if wedge % 2 == 0 { [186.0, 72.0, 82.0] } else { [240.0, 226.0, 200.0] }
                } else {
                    [232.0, 212.0, 188.0]
                };
                put(c.map(|x: f32| x + (grain - 0.5) * 9.0), 1.0);
                continue;
            }
            // ── Red carpets, straight out from each door to the kerb ──
            let carpet = doors.iter().any(|d| d.3 && (u - d.0).abs() < 1.15 && v > d.1 && v < strip.0);
            if carpet {
                let side = doors.iter().map(|d| (u - d.0).abs()).fold(f32::MAX, f32::min);
                put(if side > 0.9 { [232.0, 186.0, 84.0] } else { [190.0 + grain * 14.0, 40.0, 56.0] }, 1.0);
                continue;
            }
            // ── The strip itself: smooth dark road, gold lines, wet with neon ──
            if along_strip && v > strip.0 && v < strip.1 && tile == TileKind::Road {
                let mid = (v - (strip.0 + 1.0)).abs();
                let c = if mid < 0.1 && (u * 0.5).fract() < 0.6 {
                    [240.0, 200.0, 96.0]
                } else {
                    let k = 56.0 + (grain - 0.5) * 9.0;
                    let hue = fbm(u * 0.12, 4.0, 24);
                    let shine = (fbm(u * 0.5, v * 2.2, 25) - 0.55).max(0.0) * 130.0;
                    if hue > 0.55 { [k + shine, k * 0.94 + shine * 0.35, k * 1.12 + shine * 0.7] } else { [k + shine * 0.2, k * 0.96 + shine * 0.7, k * 1.12 + shine] }
                };
                put(c, 1.0);
                continue;
            }
            // ── Pavements and forecourts ──
            let walk = along_strip && ((v > strip.0 - 2.4 && v <= strip.0) || (v >= strip.1 && v < strip.1 + 2.0));
            if walk {
                let kerb = (v > strip.0 - 0.22 && v <= strip.0) || (v >= strip.1 && v < strip.1 + 0.22);
                put(if kerb { [240.0, 234.0, 222.0] } else { slab(1.2, [206.0, 192.0, 184.0], 20.0) }, 1.0);
                continue;
            }
            if doors.iter().any(|d| (u - d.0).abs() < d.2 + 0.8 && v > d.1 - 0.4 && v < d.1 + if d.3 { 3.0 } else { 2.6 }) {
                put(slab(0.8, [222.0, 188.0, 176.0], 24.0), 1.0);
                continue;
            }
            // ── The parking lot ──
            let (l, t, r, b) = PARKING;
            if u > l && u < r && v > t && v < b && !world.custom_structures.iter().any(|cs| {
                custom_structure_tile_rect(cs.x, cs.y, cs.footprint).is_some_and(|q| u > q.0 as f32 - 0.6 && u < q.2 as f32 + 1.6 && v > q.1 as f32 && v < q.3 as f32 + 1.0)
            }) {
                let bay = ((u - 156.5) / 3.4).rem_euclid(1.0);
                let row = (v > 86.2 && v < 89.6) || (v > 92.2 && v < 95.4);
                let line = row && u < 170.8 && (bay < 0.04 || bay > 0.96);
                let edge = u < l + 0.2 || u > r - 0.2 || v < t + 0.2 || v > b - 0.2;
                let k = 84.0 + (grain - 0.5) * 11.0 + (fbm(u, v, 26) - 0.5) * 14.0;
                put(if line { [240.0, 236.0, 220.0] } else if edge { [216.0, 206.0, 192.0] } else { [k, k * 0.97, k * 1.08] }, 1.0);
                continue;
            }
            // ── The lanes, cobbled ──
            let lane = tile == TileKind::Path && u > 80.0 && v > strip.1 && (v < 101.5 || u < 100.0);
            if lane {
                put(slab(0.6, [198.0, 176.0, 156.0], 40.0), 1.0);
                continue;
            }
            // Lawns, clipped in stripes, wherever else is in town.
            let (dx, dy) = ((u - 126.0) / 47.0, (v - 88.0) / 16.0);
            let town = dx.powi(4) + dy.powi(4) + (fbm(u * 0.4, v * 0.4, 27) - 0.5) * 0.3;
            if town < 1.0 && matches!(tile, TileKind::Plains) {
                let stripe = if ((u + v) * 0.35).rem_euclid(2.0) < 1.0 { 0.0 } else { 9.0 };
                put([104.0 + stripe, 170.0 + stripe, 92.0 + (grain - 0.5) * 12.0], ((1.0 - town) * 5.0).clamp(0.0, 0.62));
            }
        }
    }
    (raw, w, h)
}

/// A soft pool of light, fading out in a few flat steps.
fn paint_glow(c: Rgb) -> (Vec<u8>, usize, usize) {
    let (w, h) = (48usize, 28usize);
    let mut raw = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0, (y as f32 + 0.5) / h as f32 * 2.0 - 1.0);
            let a = (1.0 - (dx * dx + dy * dy)).max(0.0);
            let a = (a * 6.0 + hash(x as i32, y as i32, 5) * 0.4).floor() / 6.0;
            let i = (y * w + x) * 4;
            raw[i..i + 3].copy_from_slice(&c);
            raw[i + 3] = (a * 150.0) as u8;
        }
    }
    (raw, w, h)
}

/// Something whose picture changes.
#[derive(Component)]
pub struct Flicker {
    frames: Vec<Handle<Image>>,
    phase: usize,
}

/// A pool of light, brightening and dimming.
#[derive(Component)]
pub struct Pool(f32);

/// The lit top of a slot machine, changing colour.
#[derive(Component)]
pub struct SlotLight(i32);

/// Somebody who works in the room that's open. They never come outside.
#[derive(Component)]
pub struct Worker {
    kind: usize,
    /// In tiles of the room.
    pos: Vec2,
    /// The corners still to go round on the way to wherever they're off to.
    way: Vec<Vec2>,
    /// Their post, which most of them never wander far from.
    home: Vec2,
    wait: f32,
    step: f32,
    left: bool,
    rng: u64,
}

fn unit(rng: &mut u64) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    (*rng >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Resource, Default)]
pub struct CasinoScene {
    seed: u64,
    showing: bool,
    root: Option<Entity>,
    /// Which building's inside is showing, and who is in it.
    room: Option<String>,
    indoors: Option<Entity>,
    /// Each of the staff standing, on the left foot and on the right.
    people: Vec<[Handle<Image>; 3]>,
    light: Option<Handle<Image>>,
}

/// Lays the town out when it shows, and clears it away when it goes; and puts the people into a
/// building when its inside opens.
pub fn sync_casino(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut scene: ResMut<CasinoScene>,
) {
    let world = &sandbox.world;
    let here = is_casino_town(world);
    if scene.showing != here || (here && scene.seed != world.seed) {
        scene.showing = here;
        scene.seed = world.seed;
        for e in [scene.root.take(), scene.indoors.take()].into_iter().flatten() {
            commands.entity(e).despawn_recursive();
        }
        scene.room = None;
        if here {
            if scene.people.is_empty() {
                scene.people = (0..STAFF)
                    .map(|k| {
                        [Step::Stand, Step::Left, Step::Right]
                            .map(|s| image_of(&mut images, 24, 32, staff(k, s).concat()))
                    })
                    .collect();
                scene.light = Some(image_of(&mut images, 1, 1, vec![255; 4]));
            }
            scene.root = Some(lay_out(&mut commands, &mut images, world));
        }
    }
    if !here {
        return;
    }
    // Who's in?
    let open = crate::buildings::active_expanded_home(&sandbox)
        .and_then(|(x, y)| world.custom_house_at(x, y))
        .filter(|cs| cs.creator == OWNER)
        .map(|cs| cs.name.clone());
    if open == scene.room {
        return;
    }
    if let Some(e) = scene.indoors.take() {
        commands.entity(e).despawn_recursive();
    }
    scene.room = open.clone();
    let Some(name) = open else { return };
    let (people, light) = (scene.people.clone(), scene.light.clone().unwrap_or_default());
    let e = commands
        .spawn((Transform::default(), Visibility::Visible))
        .with_children(|kids| {
            for (i, &(kind, x, y)) in casino_people(&name).iter().enumerate() {
                let pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.8);
                let mut rng = (i as u64 + 3).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ world.seed;
                let wait = 2.0 + unit(&mut rng) * 12.0;
                kids.spawn((
                    person(&people[kind][0]),
                    Transform::from_xyz(0.0, 0.0, crate::buildings::room_depth(y as f32)),
                    Worker { kind, pos, way: Vec::new(), home: pos, wait, step: 0.0, left: i % 2 == 0, rng },
                ));
            }
            for (i, (x, y)) in casino_slots(&name).into_iter().enumerate() {
                // Over the lit panel at the top of the machine (rooms_casino.rs `slots`).
                let px = Vec2::new(x as f32 * 16.0 + 16.0, y as f32 * 16.0 - 6.0);
                let at = Vec2::new((px.x / 1280.0 - 0.5) * ROOM.x, (0.5 - px.y / 800.0) * ROOM.y);
                kids.spawn((
                    Sprite { image: light.clone(), custom_size: Some(Vec2::new(10.0, 3.75)), ..default() },
                    Transform::from_xyz(at.x, at.y, crate::buildings::room_depth(y as f32)),
                    SlotLight(i as i32),
                ));
            }
        })
        .id();
    scene.indoors = Some(e);
}

fn person(image: &Handle<Image>) -> Sprite {
    Sprite { image: image.clone(), custom_size: Some(Vec2::new(24.0, 32.0) * PERSON_SCALE), ..default() }
}

fn lay_out(commands: &mut Commands, images: &mut Assets<Image>, world: &World) -> Entity {
    let (raw, w, h) = paint_ground(world);
    let ground = image_of(images, w, h, raw);
    let mid = tile_to_world((X0 + X1) * 0.5, (Y0 + Y1) * 0.5);
    let mut pictures: Vec<(CasinoThing, Vec<Handle<Image>>, Vec2)> = Vec::new();
    for p in &PROPS {
        if !pictures.iter().any(|x| x.0 == p.thing) {
            let sheets: Vec<Sheet> = (0..frames_of(p.thing)).map(|k| draw_thing(p.thing, k)).collect();
            let size = Vec2::new(sheets[0].w as f32, sheets[0].h as f32) * p.thing.per_px();
            let frames = sheets.iter().map(|s| image_of(images, s.w, s.h, s.finish())).collect();
            pictures.push((p.thing, frames, size));
        }
    }
    let glows = [PINK, GOLD, CYAN, RED].map(|c| {
        let (raw, w, h) = paint_glow(c);
        image_of(images, w, h, raw)
    });
    commands
        .spawn((Transform::default(), Visibility::Visible))
        .with_children(|kids| {
            kids.spawn((
                Sprite { image: ground, custom_size: Some(Vec2::new(X1 - X0, Y1 - Y0) * 10.0), ..default() },
                Transform::from_xyz(mid.x, mid.y, 0.5),
            ));
            for (i, cs) in world.custom_structures.iter().filter(|cs| cs.creator == OWNER && cs.y < DOCK.1 - 5).enumerate() {
                let Some((_, _, _, y1)) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint) else { continue };
                let at = tile_to_world(cs.x as f32 + 0.5, y1 as f32 + 2.2);
                kids.spawn((
                    Sprite { image: glows[i % 4].clone(), custom_size: Some(Vec2::new(cs.footprint as f32 * 30.0, 52.0)), ..default() },
                    Transform::from_xyz(at.x, at.y, 0.6),
                    Pool(i as f32),
                ));
            }
            for (i, p) in PROPS.iter().enumerate() {
                let (_, frames, size) = pictures.iter().find(|x| x.0 == p.thing).unwrap().clone();
                let at = tile_to_world(p.x, p.y);
                let mut e = kids.spawn((
                    Sprite { image: frames[0].clone(), custom_size: Some(size), flip_x: p.flip, ..default() },
                    Transform::from_xyz(at.x, at.y + size.y * 0.5 - 2.0, crate::render::depth(p.y)),
                ));
                if frames.len() > 1 {
                    e.insert(Flicker { frames, phase: i });
                }
            }
        })
        .id()
}

impl Worker {
    /// Gets on with it for `dt` seconds, among the others standing about (`folk`); `true` while
    /// they're walking.
    fn step(&mut self, dt: f32, room: &PlaneGrid, folk: &[(f32, f32)]) -> bool {
        let Some(&to) = self.way.first() else {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.wait = 2.0 + unit(&mut self.rng) * 9.0;
                self.set_off(room, folk);
            }
            return false;
        };
        let (gap, left) = (to - self.pos, (to - self.pos).length());
        let step = (2.3 * dt).min(left);
        if left > 0.0001 {
            self.pos += gap / left * step;
        }
        self.step += step;
        if gap.x.abs() > 0.1 {
            self.left = gap.x < 0.0;
        }
        if left - step < 0.02 {
            self.way.remove(0);
        }
        true
    }

    /// Somewhere to go: anywhere in the building for the waitresses and security, and about their
    /// post for everybody else, who're soon back at it.
    fn set_off(&mut self, room: &PlaneGrid, folk: &[(f32, f32)]) {
        let rounds = self.kind == WAITRESS || self.kind == SECURITY;
        let here = (self.pos.x, self.pos.y);
        let places = wander::stops(room, here);
        for _ in 0..10 {
            let back = !rounds && self.pos.distance(self.home) > 0.5 && unit(&mut self.rng) < 0.55;
            let to = if back {
                self.home
            } else {
                let near: Vec<&(f32, f32)> = places
                    .iter()
                    .filter(|p| {
                        let (off, far) = (Vec2::from(**p).distance(self.home), Vec2::from(**p).distance(self.pos));
                        far > 0.9 && if rounds { true } else { off < 5.5 } && folk.iter().all(|f| Vec2::from(*f).distance(Vec2::from(**p)) > 1.6)
                    })
                    .collect();
                if near.is_empty() {
                    break;
                }
                let p = near[(unit(&mut self.rng) * near.len() as f32) as usize % near.len()];
                Vec2::new(p.0 + unit(&mut self.rng) * 0.6 - 0.3, p.1 + unit(&mut self.rng) * 0.4)
            };
            let Some(way) = wander::way(room, here, (to.x, to.y), folk) else { continue };
            let way: Vec<Vec2> = way.into_iter().map(Vec2::from).collect();
            let far: f32 = std::iter::once(&self.pos).chain(&way).zip(&way).map(|(a, b)| a.distance(*b)).sum();
            // (Not all the way round the tables, to get to the other side of their own.)
            if back || rounds || far < 8.0 {
                self.way = way;
                return;
            }
        }
        self.left = !self.left;
    }
}

/// Runs the lights and walks the people about. The street hides while a room fills the view.
#[allow(clippy::type_complexity)]
pub fn animate_casino(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    scene: Res<CasinoScene>,
    mut workers: Query<(&mut Worker, &mut Transform, &mut Sprite), (Without<Flicker>, Without<Pool>, Without<SlotLight>)>,
    mut flickers: Query<(&Flicker, &mut Sprite), (Without<Worker>, Without<Pool>, Without<SlotLight>)>,
    mut pools: Query<(&Pool, &mut Sprite), (Without<Worker>, Without<Flicker>, Without<SlotLight>)>,
    mut slots: Query<(&SlotLight, &mut Sprite), (Without<Worker>, Without<Flicker>, Without<Pool>)>,
    mut vis: Query<&mut Visibility>,
    mut report_in: Local<f32>,
) {
    let Some(root) = scene.root else { return };
    let inside = sandbox.selected_home.is_some();
    if let Ok(mut v) = vis.get_mut(root) {
        let want = if inside { Visibility::Hidden } else { Visibility::Visible };
        if *v != want {
            *v = want;
        }
    }
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().min(0.1));
    if inside {
        for (l, mut s) in &mut slots {
            // Each blinks to its own time; now and then one hits, and goes gold and white.
            let beat = (t * 3.0 + l.0 as f32 * 0.37) as i32;
            let won = hash(beat / 14, l.0, 71) < 0.04;
            let c = if won {
                if beat % 2 == 0 { GOLD } else { [255, 255, 255] }
            } else {
                [PINK, CYAN, GOLD, RED, BULB, [120, 240, 150]][(hash(beat, l.0, 70) * 5.99) as usize]
            };
            s.color = Color::srgba_u8(c[0], c[1], c[2], if won { 235 } else { 150 });
        }
    } else {
        for (f, mut s) in &mut flickers {
            let k = ((t * 6.0) as usize + f.phase) % f.frames.len();
            if s.image != f.frames[k] {
                s.image = f.frames[k].clone();
            }
        }
        for (p, mut s) in &mut pools {
            s.color = Color::srgba(1.0, 1.0, 1.0, 0.62 + 0.3 * (t * 1.7 + p.0 * 1.9).sin());
        }
    }

    let plane = scene.room.as_deref().and_then(village_interior_plane);
    // Whoever's standing about in there, to go round
    let mut folk: Vec<(f32, f32)> = workers.iter().filter(|(g, ..)| g.way.is_empty()).map(|(g, ..)| (g.pos.x, g.pos.y)).collect();
    if let Some(at) = crate::buildings::active_expanded_home(&sandbox) {
        let guests = sandbox.world.units.iter().filter(|u| u.hp > 0.0 && u.inside_home == Some(at) && u.seat.is_none());
        folk.extend(guests.map(|u| (u.home_room_x * 80.0, u.home_room_y * 50.0)));
    }
    let mut within = 0;
    for (mut g, mut tf, mut sprite) in &mut workers {
        within += 1;
        let me = (g.pos.x, g.pos.y);
        let others: Vec<(f32, f32)> = folk.iter().copied().filter(|f| *f != me).collect();
        let walking = plane.is_some_and(|room| g.step(dt, room, &others));
        let pose = if !walking { 0 } else { [0, 1, 0, 2][(g.step * 2.6) as usize % 4] };
        let bob = if !walking && (t * 1.3 + g.home.x).sin() > 0.4 { -0.4 } else { 0.0 };
        if let Some(p) = scene.people.get(g.kind) {
            if sprite.image != p[pose] {
                sprite.image = p[pose].clone();
            }
        }
        sprite.flip_x = g.left;
        let tall = 32.0 * PERSON_SCALE * 0.5 - 0.9;
        tf.translation = Vec3::new(
            (g.pos.x / 80.0 - 0.5) * ROOM.x,
            (0.5 - g.pos.y / 50.0) * ROOM.y + tall + bob,
            crate::buildings::room_depth(g.pos.y),
        );
    }
    *report_in -= dt;
    if *report_in <= 0.0 {
        *report_in = 1.0;
        wb_report_casino(&format!("{TOWN_NAME}|room={}|in={within}", scene.room.as_deref().unwrap_or("-")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{casino_town::CASINO_AREA_SLUG, Spot};

    #[test]
    fn the_town_and_its_things_are_painted() {
        let world = World::generate_area(7, Spot::from_slug(CASINO_AREA_SLUG).unwrap());
        let (raw, w, h) = paint_ground(&world);
        assert_eq!(raw.len(), w * h * 4);
        let covered = raw.chunks(4).filter(|p| p[3] > 0).count();
        assert!(covered > w * h / 20 && covered < w * h * 3 / 4, "{covered} of {}", w * h);
        let mut seen = Vec::new();
        for p in &PROPS {
            if seen.contains(&p.thing) {
                continue;
            }
            seen.push(p.thing);
            for k in 0..frames_of(p.thing) {
                let s = draw_thing(p.thing, k);
                let inked = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y).is_some()).count();
                assert!(inked * 9 > s.w * s.h, "{:?} {k} is nearly empty", p.thing);
                if let Ok(dir) = std::env::var("ART_OUT") {
                    std::fs::write(format!("{dir}/cthing-{:?}-{k}-{}x{}.rgba", p.thing, s.w, s.h), s.finish()).unwrap();
                }
            }
        }
        if let Ok(dir) = std::env::var("ART_OUT") {
            std::fs::write(format!("{dir}/cground-{w}x{h}.rgba"), raw).unwrap();
        }
    }

    #[test]
    fn the_staff_get_about_and_go_round_the_furniture() {
        for name in ["Golden Bear Casino", "Royal Flush Hotel", "I Do Chapel", "Starlight Theater", "High Roller Poker Club", "All-Night Buffet", "Last Chance Pawn", "Lucky Otter Riverboat"] {
            let room = village_interior_plane(name).unwrap();
            let mut staff: Vec<Worker> = casino_people(name)
                .iter()
                .enumerate()
                .map(|(i, &(kind, x, y))| {
                    let pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.8);
                    Worker { kind, pos, way: Vec::new(), home: pos, wait: 1.0, step: 0.0, left: false, rng: 77 + i as u64 * 9_999 }
                })
                .collect();
            assert!(!staff.is_empty());
            let mut been = vec![std::collections::HashSet::new(); staff.len()];
            for _ in 0..6_000 {
                for i in 0..staff.len() {
                    let folk: Vec<(f32, f32)> = staff.iter().enumerate().filter(|(j, w)| *j != i && w.way.is_empty()).map(|(_, w)| (w.pos.x, w.pos.y)).collect();
                    let w = &mut staff[i];
                    let was = w.pos;
                    w.step(0.1, room, &folk);
                    assert!(was.distance(w.pos) < 0.24, "{name}: {i} jumped");
                    assert!(room.is_ground(w.pos.x as usize, w.pos.y as usize), "{name}: {i} is in the furniture at {:?}", w.pos);
                    assert!(w.kind == WAITRESS || w.kind == SECURITY || w.pos.distance(w.home) < 9.0, "{name}: {i} has left their post");
                    if w.way.is_empty() {
                        been[i].insert((w.pos.x as i32, w.pos.y as i32));
                    }
                }
            }
            for (i, b) in been.iter().enumerate() {
                assert!(b.len() >= if staff[i].kind == WAITRESS || staff[i].kind == SECURITY { 25 } else { 5 }, "{name}: {i} ({}) only stood in {} places", staff[i].kind, b.len());
            }
        }
        assert!(casino_slots("Golden Bear Casino").len() > 30);
    }
}
