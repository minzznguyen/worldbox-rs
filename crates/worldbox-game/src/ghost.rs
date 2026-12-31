//! What there is to see at the deserted town in Granite Falls (core village/ghost_town.rs): the
//! granite cliff and the waterfall coming down it, streets cracked open and going back to grass,
//! and everything that was left where it stood the night the town emptied.
//! Scenery only, drawn by each viewer's page, like the crater and the Nephilim (nephilim.rs).

use bevy::prelude::*;
use worldbox_core::village::scale::Scaled;
use worldbox_core::village::ghost_town::{cliff, is_ghost_town, left_lying, Lying, FALLS_HALF, FALLS_X, POOL, STREETS};
use worldbox_core::village::sign_dots;
use worldbox_core::World;

use crate::nephilim::{fbm, hash, image_of, tile_to_world, Sheet, OUTLINE};
use crate::SandboxRes;

/// The ground picture: which tiles it covers, and pixels per tile.
const X0: f32 = 58.0;
const Y0: f32 = 8.0;
const X1: f32 = 170.0;
const Y1: f32 = 104.0;
const PX: f32 = 10.0;
const BANKS_OF_MIST: usize = 8;
/// The falls: how many pictures they run through, and how far they come down between two.
const FRAMES: usize = 8;
const DROP: i32 = 5;

type Rgb = [u8; 3];
const RUST: Rgb = [146, 82, 46];
const RUST_DK: Rgb = [102, 56, 36];
const IRON: Rgb = [70, 74, 78];
const IRON_LT: Rgb = [118, 124, 128];
const CHROME: Rgb = [168, 172, 170];
const TYRE: Rgb = [40, 38, 40];
const GLASS: Rgb = [36, 46, 52];
const VOID: Rgb = [16, 13, 15];
const SOOT: Rgb = [48, 43, 43];
const MOSS: Rgb = [92, 112, 62];
const MOSS_LT: Rgb = [126, 142, 78];
const DRY: Rgb = [168, 154, 98];
const WOOD: Rgb = [124, 96, 68];
const WOOD_DK: Rgb = [86, 64, 48];
const STONE: Rgb = [142, 142, 140];
const STONE_DK: Rgb = [104, 104, 106];
const BRICK: Rgb = [136, 80, 62];
const BRONZE: Rgb = [104, 132, 108];
const BONE: Rgb = [214, 204, 178];
const PAINT: Rgb = [214, 204, 176];
const RED: Rgb = [164, 64, 50];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn rect(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.dot(xx, yy, c);
        }
    }
}

fn darker(c: Rgb, by: u8) -> Rgb {
    c.map(|v| v.saturating_sub(by))
}

fn line(s: &mut Sheet, pts: &[(f32, f32)], r: f32, c: Rgb) {
    let pts: Vec<Vec2> = pts.iter().map(|&p| p.into()).collect();
    s.part(|l| l.limb(&pts, r, r, c));
}

/// A wire or a chain: one dot wide, with no outline.
fn wire(s: &mut Sheet, pts: &[(f32, f32)], c: Rgb) {
    for w in pts.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let n = (b - a).abs().max_element().ceil().max(1.0);
        for i in 0..=n as i32 {
            let p = a.lerp(b, i as f32 / n);
            s.dot(p.x as i32, p.y as i32, c);
        }
    }
}

/// Words, centred on `cx`.
fn words(s: &mut Sheet, cx: i32, y: i32, text: &str, c: Rgb) {
    let (dots, w) = sign_dots(text);
    for (x, dy) in dots {
        s.dot(cx - w as i32 / 2 + x as i32, y + dy as i32, c);
    }
}

/// Years of it: rust through the paint, moss along the tops, weeds up the foot.
fn age(s: &mut Sheet, salt: u32, rust: f32, moss: f32) {
    let (w, h) = (s.w as i32, s.h as i32);
    let was: Vec<Option<Rgb>> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| s.get(x, y)).collect();
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { None } else { was[(y * w + x) as usize] };
    for y in 0..h {
        for x in 0..w {
            let Some(c) = at(x, y) else { continue };
            let bright = c.iter().map(|&v| v as u32).sum::<u32>();
            if bright > 190 && fbm(x as f32 * 0.24, y as f32 * 0.24, salt) + y as f32 / h as f32 * 0.16 > 1.0 - rust {
                s.dot(x, y, if hash(x, y, salt) < 0.55 { RUST } else { RUST_DK });
            }
            let top = c != OUTLINE && at(x, y - 1).is_none_or(|a| a == OUTLINE);
            if top && fbm(x as f32 * 0.2, 3.0, salt + 1) > 1.0 - moss {
                s.dot(x, y, if hash(x, y, salt + 2) < 0.5 { MOSS } else { MOSS_LT });
            }
        }
    }
    for x in 0..w {
        if at(x, h - 3).is_some() && hash(x / 2, 1, salt) < 0.4 {
            for k in 0..(2 + (hash(x, 2, salt) * 5.0) as i32) {
                s.dot(x, h - 1 - k, if hash(x, k, salt + 3) < 0.7 { MOSS } else { MOSS_LT });
            }
        }
    }
}

fn wheel(s: &mut Sheet, cx: f32, cy: f32, r: f32, flat: bool) {
    s.part(|l| {
        l.blob(cx, if flat { cy + 1.2 } else { cy }, if flat { r + 0.6 } else { r }, if flat { r - 1.2 } else { r }, TYRE);
        l.blob(cx, cy, r * 0.5, r * 0.5, IRON_LT);
    });
}

/// A saloon car from the side, facing right, on a sheet of its own.
fn sedan(body: Rgb, salt: u32) -> Sheet {
    let mut s = Sheet::new(62, 31);
    s.part(|l| {
        for y in 4..14 {
            let k = (y - 4) as f32;
            rect(l, (19.0 - k * 0.7) as i32, y, (24.0 + k * 1.7) as i32, 1, darker(body, 8));
        }
    });
    s.part(|l| {
        rect(l, 4, 14, 54, 9, body);
        l.blob(6.0, 18.0, 4.0, 4.6, body);
        l.blob(56.0, 18.5, 4.0, 4.4, body);
        rect(l, 5, 21, 52, 2, darker(body, 34));
        rect(l, 6, 17, 50, 1, CHROME);
    });
    // Windows, one of them gone and the others starred.
    for (x, w) in [(18, 11), (31, 12)] {
        for y in 6..13 {
            let lean = (y - 6) / 2;
            let (a, b) = if x < 30 { (x - lean, x + w) } else { (x, x + w + lean - 2) };
            for xx in a..b {
                s.dot(xx, y, if x > 30 { VOID } else { GLASS });
            }
        }
    }
    for (dx, dy) in [(0, 0), (1, 1), (2, 2), (-1, 1), (-2, 2), (0, -2), (1, 3), (3, 0), (-3, 0)] {
        s.dot(23 + dx, 9 + dy, [132, 146, 146]);
    }
    rect(&mut s, 30, 15, 1, 7, darker(body, 50));
    rect(&mut s, 44, 15, 1, 6, darker(body, 50));
    rect(&mut s, 33, 18, 4, 1, CHROME);
    s.part(|l| rect(l, 57, 20, 4, 3, CHROME));
    s.part(|l| rect(l, 1, 20, 4, 3, CHROME));
    s.part(|l| l.blob(57.5, 17.0, 1.6, 1.8, if salt % 2 == 0 { VOID } else { [206, 200, 168] }));
    s.dot(3, 17, RED);
    s.dot(3, 18, RED);
    for (x, k) in [(14.0, 0), (47.0, 1)] {
        s.part(|l| l.blob(x, 23.0, 6.0, 5.4, VOID));
        wheel(&mut s, x, 25.0, 4.6, salt % 3 != k);
    }
    s
}

fn lamp(lit: bool) -> Sheet {
    let mut s = Sheet::new(26, 66);
    let c = [64, 84, 80];
    line(&mut s, &[(8.0, 62.0), (9.0, 30.0), (11.0, 12.0)], 1.3, c);
    line(&mut s, &[(11.0, 12.0), (15.0, 8.0), (20.0, 9.0)], 1.0, c);
    s.part(|l| {
        rect(l, 5, 58, 7, 5, c);
        rect(l, 6, 50, 5, 1, c);
    });
    s.part(|l| {
        l.blob(20.0, 11.0, 4.6, 2.4, c);
        rect(l, 17, 12, 7, 6, if lit { [255, 236, 168] } else { [104, 112, 106] });
    });
    if lit {
        rect(&mut s, 19, 13, 3, 4, [255, 250, 222]);
    } else {
        line(&mut s, &[(18.0, 13.0), (22.0, 17.0)], 0.4, VOID);
    }
    age(&mut s, 14, 0.4, 0.4);
    s
}

/// The school swings, `sway` out from straight down.
fn swings(sway: f32) -> Sheet {
    let mut s = Sheet::new(64, 44);
    for x in [8.0f32, 56.0] {
        line(&mut s, &[(x - 6.0, 41.0), (x, 5.0), (x + 6.0, 41.0)], 1.1, RUST);
    }
    line(&mut s, &[(8.0, 5.0), (56.0, 5.0)], 1.3, RED);
    for (k, x) in [18.0f32, 34.0].into_iter().enumerate() {
        let d = sway * if k == 0 { 7.0 } else { 2.0 };
        let y = 31.0 - d.abs() * 0.3;
        for e in [-4.0f32, 4.0] {
            wire(&mut s, &[(x + e, 7.0), (x + e + d, y)], IRON);
        }
        s.part(|l| rect(l, (x + d - 6.0) as i32, y as i32, 12, 2, WOOD));
    }
    // The third hangs by one chain.
    wire(&mut s, &[(47.0, 7.0), (48.0, 33.0)], IRON);
    line(&mut s, &[(48.0, 33.0), (50.0, 41.0)], 1.0, WOOD);
    age(&mut s, 60, 0.3, 0.3);
    s
}

/// One of the things, as a picture.
pub(crate) fn draw_thing(what: Lying) -> Sheet {
    match what {
        Lying::Sedan(n) => {
            let n = n as usize % 4;
            let mut s = sedan([[108, 134, 138], [158, 122, 82], [132, 74, 66], [128, 138, 108]][n], n as u32);
            if n == 1 {
                // The driver's door, still open.
                line(&mut s, &[(43.0, 14.0), (47.0, 16.0), (47.0, 25.0), (43.0, 22.0)], 1.0, [158, 122, 82]);
            }
            if n == 2 {
                // Something put a fist through the roof.
                s.part(|l| l.blob(31.0, 4.0, 7.0, 3.4, VOID));
            }
            age(&mut s, 20 + n as u32, 0.36, 0.56);
            s
        }
        Lying::PoliceCar => {
            let mut s = sedan([56, 60, 68], 5);
            s.part(|l| rect(l, 18, 14, 26, 8, PAINT));
            s.part(|l| {
                for (x, y) in [(31, 15), (31, 16), (29, 17), (30, 17), (31, 17), (32, 17), (33, 17), (30, 18), (31, 18), (32, 18), (30, 19), (32, 19)] {
                    l.dot(x, y, [196, 152, 62]);
                }
            });
            s.part(|l| {
                rect(l, 26, 1, 5, 3, [150, 46, 42]);
                rect(l, 31, 1, 5, 3, [52, 82, 138]);
            });
            // Four long marks down its side.
            for k in 0..4 {
                s.part(|l| l.limb(&[v(46.0 + k as f32 * 3.4, 13.0), v(42.0 + k as f32 * 3.4, 21.0)], 0.7, 0.6, VOID));
            }
            age(&mut s, 26, 0.38, 0.5);
            s
        }
        Lying::FlippedCar => {
            let mut up = sedan([112, 120, 132], 4);
            age(&mut up, 28, 0.5, 0.0);
            let mut s = Sheet::new(62, 32);
            for y in 0..up.h as i32 {
                for x in 0..62 {
                    if let Some(c) = up.get(x, y) {
                        s.dot(x, 30 - y, c);
                    }
                }
            }
            age(&mut s, 29, 0.2, 0.5);
            s
        }
        Lying::BurntCar => {
            let car = sedan([92, 70, 62], 1);
            let mut s = Sheet::new(car.w, car.h);
            for y in 0..car.h as i32 {
                for x in 0..car.w as i32 {
                    let Some(c) = car.get(x, y) else { continue };
                    let n = fbm(x as f32 * 0.2, y as f32 * 0.2, 33);
                    // The glass and the tyres went first.
                    if (6..13).contains(&y) && (c == VOID || c == GLASS) {
                        continue;
                    }
                    let c = if c == OUTLINE || c == TYRE { VOID } else if n > 0.58 { RUST_DK } else if n > 0.4 { SOOT } else { [70, 62, 60] };
                    s.dot(x, y, c);
                }
            }
            age(&mut s, 34, 0.2, 0.3);
            s
        }
        Lying::Pickup => {
            let mut s = Sheet::new(66, 34);
            let body = [118, 142, 134];
            s.part(|l| {
                rect(l, 4, 15, 32, 10, body);
                rect(l, 5, 18, 30, 1, PAINT);
            });
            s.part(|l| {
                for y in 4..16 {
                    rect(l, 31, y, 17 + (y - 4) / 3, 1, body);
                }
                rect(l, 31, 16, 31, 9, body);
                l.blob(60.0, 20.0, 3.4, 5.0, body);
                rect(l, 32, 23, 28, 2, darker(body, 34));
            });
            rect(&mut s, 34, 6, 12, 8, GLASS);
            rect(&mut s, 40, 6, 1, 8, OUTLINE);
            s.part(|l| rect(l, 61, 22, 4, 3, CHROME));
            s.part(|l| rect(l, 1, 23, 4, 3, CHROME));
            // A life, packed in a hurry.
            s.part(|l| rect(l, 6, 8, 9, 7, WOOD));
            s.part(|l| rect(l, 15, 5, 7, 10, [142, 72, 62]));
            s.part(|l| l.limb(&[v(24.0, 14.0), v(27.0, 3.0)], 1.6, 1.2, [150, 142, 110]));
            for (x, flat) in [(14.0, true), (52.0, false)] {
                s.part(|l| l.blob(x, 25.0, 6.4, 5.6, VOID));
                wheel(&mut s, x, 27.4, 5.0, flat);
            }
            age(&mut s, 30, 0.38, 0.5);
            s
        }
        Lying::SchoolBus => {
            let mut s = Sheet::new(116, 48);
            let y = [200, 152, 58];
            s.part(|l| {
                rect(l, 3, 7, 92, 32, y);
                l.blob(8.0, 9.0, 5.0, 4.0, y);
                rect(l, 9, 5, 84, 3, PAINT);
            });
            s.part(|l| {
                rect(l, 94, 22, 17, 17, y);
                l.blob(108.0, 25.0, 4.6, 4.0, y);
            });
            for k in 0..8 {
                let x = 7 + k * 10;
                s.part(|l| rect(l, x, 11, 8, 9, if k == 3 || k == 6 { VOID } else { GLASS }));
                if k % 3 == 1 {
                    wire(&mut s, &[(x as f32 + 1.0, 18.0), (x as f32 + 6.0, 12.0)], [126, 140, 140]);
                }
            }
            // Something's looking out of the back of it.
            for x in [41, 45] {
                rect(&mut s, x, 15, 2, 1, [255, 204, 64]);
            }
            s.part(|l| rect(l, 86, 11, 8, 26, VOID));
            rect(&mut s, 3, 23, 82, 1, OUTLINE);
            rect(&mut s, 3, 34, 82, 1, OUTLINE);
            words(&mut s, 44, 26, "FALLS SCHOOL", OUTLINE);
            s.part(|l| rect(l, 109, 34, 6, 4, IRON));
            s.part(|l| l.blob(110.5, 29.0, 1.8, 2.0, PAINT));
            for (x, flat) in [(22.0, true), (99.0, false)] {
                s.part(|l| l.blob(x, 39.0, 8.0, 6.6, VOID));
                wheel(&mut s, x, 41.0, 6.0, flat);
            }
            age(&mut s, 32, 0.42, 0.52);
            s
        }
        Lying::Lamp => lamp(false),
        Lying::LampLit => lamp(true),
        Lying::LampDown => {
            let mut s = Sheet::new(66, 18);
            let c = [64, 84, 80];
            line(&mut s, &[(4.0, 12.0), (30.0, 9.0), (54.0, 11.0)], 1.4, c);
            s.part(|l| rect(l, 1, 9, 5, 7, c));
            s.part(|l| l.blob(58.0, 12.0, 4.4, 3.4, c));
            for x in [60, 62, 64, 57] {
                s.dot(x, 16, [150, 166, 160]);
            }
            age(&mut s, 15, 0.4, 0.5);
            s
        }
        Lying::TrafficLight => {
            let mut s = Sheet::new(48, 74);
            line(&mut s, &[(6.0, 70.0), (7.0, 8.0)], 1.5, [96, 104, 96]);
            line(&mut s, &[(7.0, 9.0), (26.0, 7.0), (40.0, 13.0)], 1.1, [96, 104, 96]);
            s.part(|l| rect(l, 2, 66, 9, 5, STONE_DK));
            // Hung crooked, by its wire.
            line(&mut s, &[(39.0, 13.0), (38.0, 20.0)], 0.4, VOID);
            s.part(|l| {
                for y in 20..42 {
                    rect(l, 33 + (y - 20) / 7, y, 10, 1, [176, 138, 52]);
                }
            });
            for (k, c) in [[122, 40, 36], [150, 108, 40], [44, 84, 58]].into_iter().enumerate() {
                s.part(|l| l.blob(38.6 + k as f32, 24.5 + k as f32 * 6.6, 2.4, 2.4, c));
            }
            age(&mut s, 35, 0.36, 0.3);
            s
        }
        Lying::PhoneBooth => {
            let mut s = Sheet::new(26, 48);
            s.part(|l| rect(l, 3, 3, 20, 42, [150, 60, 50]));
            s.part(|l| rect(l, 4, 4, 18, 5, PAINT));
            words(&mut s, 13, 4, "TEL", RED);
            s.part(|l| rect(l, 6, 12, 14, 30, VOID));
            // The receiver's still swinging.
            s.part(|l| rect(l, 8, 17, 6, 9, IRON_LT));
            wire(&mut s, &[(13.0, 25.0), (16.0, 31.0), (15.0, 36.0)], IRON_LT);
            s.part(|l| l.limb(&[v(14.0, 36.0), v(17.0, 38.0)], 1.0, 1.0, TYRE));
            for (a, b) in [((7.0, 13.0), (12.0, 22.0)), ((19.0, 30.0), (13.0, 41.0))] {
                wire(&mut s, &[a, b], [98, 112, 112]);
            }
            age(&mut s, 36, 0.36, 0.5);
            s
        }
        Lying::PowerPole => {
            let mut s = Sheet::new(54, 92);
            line(&mut s, &[(24.0, 88.0), (27.0, 4.0)], 1.9, WOOD);
            line(&mut s, &[(7.0, 15.0), (47.0, 10.0)], 1.4, WOOD_DK);
            line(&mut s, &[(12.0, 24.0), (43.0, 21.0)], 1.2, WOOD_DK);
            for (x, y) in [(9.0f32, 12.0f32), (18.0, 11.0), (36.0, 9.0), (45.0, 7.0)] {
                s.part(|l| l.blob(x, y, 1.6, 2.0, [116, 146, 142]));
            }
            s.part(|l| rect(l, 29, 28, 7, 12, IRON));
            // Every wire's down.
            for p in [[(9.0, 12.0), (5.0, 34.0), (8.0, 58.0), (3.0, 86.0)], [(45.0, 7.0), (49.0, 30.0), (46.0, 52.0), (50.0, 74.0)], [(18.0, 11.0), (15.0, 26.0), (17.0, 38.0), (14.0, 49.0)]] {
                wire(&mut s, &p, OUTLINE);
            }
            age(&mut s, 37, 0.0, 0.5);
            s
        }
        Lying::Hydrant => {
            let mut s = Sheet::new(14, 18);
            s.part(|l| {
                rect(l, 4, 5, 6, 10, RED);
                l.blob(7.0, 5.0, 3.4, 3.0, RED);
                rect(l, 2, 8, 10, 3, RED);
                rect(l, 3, 14, 8, 2, RED);
            });
            age(&mut s, 38, 0.36, 0.4);
            s
        }
        Lying::Cart => {
            let mut s = Sheet::new(28, 20);
            // On its side.
            rect(&mut s, 4, 6, 19, 11, IRON);
            for k in 0..7 {
                wire(&mut s, &[(4.0 + k as f32 * 3.0, 6.0), (4.0 + k as f32 * 3.0, 16.0)], CHROME);
            }
            for y in [6.0f32, 9.0, 13.0, 16.0] {
                wire(&mut s, &[(3.0, y), (22.0, y)], CHROME);
            }
            line(&mut s, &[(22.0, 5.0), (26.0, 2.0)], 0.8, RED);
            for y in [6.0f32, 14.0] {
                wheel(&mut s, 25.0, y + 1.0, 2.0, false);
            }
            age(&mut s, 39, 0.4, 0.2);
            s
        }
        Lying::WelcomeSign => {
            let mut s = Sheet::new(110, 60);
            for x in [18.0f32, 90.0] {
                line(&mut s, &[(x, 56.0), (x + 1.0, 8.0)], 2.4, WOOD);
            }
            s.part(|l| {
                rect(l, 5, 8, 100, 34, [70, 98, 84]);
                l.blob(55.0, 9.0, 30.0, 6.0, [70, 98, 84]);
            });
            for (x, y, w, h) in [(7, 10, 96, 1), (7, 39, 96, 1), (7, 10, 1, 30), (102, 10, 1, 30)] {
                rect(&mut s, x, y, w, h, PAINT);
            }
            words(&mut s, 55, 13, "WELCOME TO", PAINT);
            words(&mut s, 55, 21, "GRANITE FALLS", [226, 196, 112]);
            words(&mut s, 46, 31, "POP. 412", PAINT);
            // Somebody's put that right.
            for y in [33.0f32, 34.0] {
                wire(&mut s, &[(48.0, y + 1.0), (63.0, y - 1.0)], [196, 48, 38]);
            }
            words(&mut s, 70, 31, "0", [222, 70, 52]);
            for k in 0..4 {
                s.part(|l| l.limb(&[v(94.0 + k as f32 * 3.0, 14.0), v(86.0 + k as f32 * 3.0, 37.0)], 0.8, 0.3, VOID));
            }
            age(&mut s, 40, 0.14, 0.6);
            s
        }
        Lying::Billboard => {
            let mut s = Sheet::new(112, 74);
            for x in [16.0f32, 54.0, 92.0] {
                line(&mut s, &[(x, 70.0), (x, 40.0)], 2.0, WOOD_DK);
            }
            line(&mut s, &[(16.0, 66.0), (54.0, 48.0)], 0.9, WOOD_DK);
            s.part(|l| rect(l, 4, 6, 104, 44, WOOD));
            for y in [14, 23, 32, 41] {
                rect(&mut s, 4, y, 104, 1, WOOD_DK);
            }
            // What's left of the poster.
            for y in 8..48 {
                for x in 7..105 {
                    let edge = (x - 7).min(104 - x).min(y - 8).min(47 - y) as f32;
                    if fbm(x as f32 * 0.09, y as f32 * 0.12, 77) + (7.0 - edge).max(0.0) * 0.04 < 0.6 {
                        let far = 30.0 + (x as f32 * 0.16).sin() * 4.0;
                        let c = if (74..83).contains(&x) && y > 16 { [206, 220, 218] } else if (y as f32) < far - 8.0 { [186, 176, 142] } else if (y as f32) < far { [146, 146, 140] } else { [112, 126, 86] };
                        s.dot(x, y, c);
                    }
                }
            }
            words(&mut s, 41, 13, "SEE THE FALLS", [132, 48, 40]);
            words(&mut s, 41, 38, "AND STAY FOREVER", [60, 46, 40]);
            for k in 0..4 {
                s.part(|l| l.limb(&[v(84.0 + k as f32 * 6.0, 9.0), v(74.0 + k as f32 * 6.0, 47.0)], 1.3, 0.7, VOID));
            }
            age(&mut s, 41, 0.0, 0.5);
            s
        }
        Lying::Barricade => {
            let mut s = Sheet::new(42, 25);
            for x in [8.0f32, 34.0] {
                line(&mut s, &[(x - 4.0, 22.0), (x, 4.0), (x + 4.0, 22.0)], 1.0, WOOD_DK);
            }
            for y in [5, 13] {
                s.part(|l| {
                    for yy in 0..5 {
                        for x in 2..40 {
                            l.dot(x, y + yy, if (x + yy) / 5 % 2 == 0 { [188, 92, 48] } else { PAINT });
                        }
                    }
                });
            }
            age(&mut s, 42, 0.3, 0.4);
            s
        }
        Lying::Plinth => {
            let mut s = Sheet::new(42, 48);
            s.part(|l| rect(l, 3, 38, 36, 7, STONE_DK));
            s.part(|l| rect(l, 7, 20, 28, 19, STONE));
            s.part(|l| rect(l, 5, 17, 32, 4, STONE));
            s.part(|l| rect(l, 11, 25, 20, 9, [152, 120, 62]));
            words(&mut s, 21, 27, "HALE", OUTLINE);
            // Bronze boots, snapped off at the shin.
            for x in [16.0f32, 25.0] {
                s.part(|l| {
                    l.limb(&[v(x, 15.0), v(x, 6.0)], 2.4, 2.8, BRONZE);
                    l.limb(&[v(x, 15.0), v(x + 4.0, 15.6)], 2.0, 1.8, BRONZE);
                });
                s.part(|l| l.blob(x, 4.6, 2.4, 1.2, VOID));
            }
            age(&mut s, 43, 0.0, 0.6);
            s
        }
        Lying::FallenStatue => {
            // The founder, flat on their back, still pointing the way.
            let mut s = Sheet::new(62, 40);
            line(&mut s, &[(46.0, 33.0), (58.0, 35.0)], 3.0, BRONZE);
            line(&mut s, &[(46.0, 30.0), (59.0, 30.0)], 3.0, BRONZE);
            s.part(|l| {
                l.limb(&[v(22.0, 30.0), v(44.0, 31.0)], 6.0, 5.4, BRONZE);
                rect(l, 31, 25, 1, 11, darker(BRONZE, 40));
            });
            line(&mut s, &[(25.0, 26.0), (29.0, 14.0), (36.0, 4.0)], 2.2, BRONZE);
            s.part(|l| l.limb(&[v(36.0, 4.0), v(39.0, 1.5)], 1.0, 0.8, BRONZE));
            // Head and hat, the hat's brim edge-on.
            s.part(|l| rect(l, 1, 24, 6, 10, darker(BRONZE, 14)));
            s.part(|l| l.blob(13.0, 29.0, 5.0, 5.0, BRONZE));
            s.part(|l| l.limb(&[v(8.0, 21.0), v(8.0, 36.0)], 1.0, 1.0, darker(BRONZE, 26)));
            for (x, y) in [(12, 26), (12, 27), (15, 25), (16, 25)] {
                s.dot(x, y, OUTLINE);
            }
            // Lapels and buttons.
            wire(&mut s, &[(20.0, 27.0), (27.0, 30.0), (20.0, 34.0)], darker(BRONZE, 44));
            for x in [33, 37, 41] {
                s.dot(x, 30, [190, 206, 170]);
            }
            age(&mut s, 44, 0.0, 0.62);
            s
        }
        Lying::Bench => {
            let mut s = Sheet::new(36, 21);
            for x in [6.0f32, 30.0] {
                line(&mut s, &[(x, 18.0), (x, 4.0)], 1.0, IRON);
            }
            for y in [4, 8] {
                s.part(|l| rect(l, 2, y, 32, 3, WOOD));
            }
            // One slat's gone through.
            s.part(|l| rect(l, 2, 13, 18, 3, WOOD));
            line(&mut s, &[(21.0, 14.0), (27.0, 19.0)], 1.1, WOOD);
            age(&mut s, 45, 0.0, 0.6);
            s
        }
        Lying::FallenTree => {
            let mut s = Sheet::new(100, 40);
            // The root plate, torn up.
            for k in 0..7 {
                let a = 1.7 + k as f32 * 0.52;
                s.part(|l| l.limb(&[v(12.0, 24.0), v(12.0 + a.cos() * 11.0, 24.0 - a.sin() * 13.0)], 2.6, 0.7, WOOD_DK));
            }
            s.part(|l| l.blob(12.0, 24.0, 5.6, 9.0, [82, 64, 48]));
            for (x, dx, up) in [(46.0f32, 6.0f32, 15.0f32), (62.0, 9.0, 18.0), (74.0, 10.0, 13.0), (56.0, 8.0, -8.0)] {
                s.part(|l| l.limb(&[v(x, 26.0), v(x + dx, 26.0 - up)], 1.8, 0.6, WOOD_DK));
            }
            s.part(|l| {
                l.limb(&[v(14.0, 25.0), v(52.0, 27.0), v(95.0, 24.0)], 5.4, 1.4, WOOD);
                for x in 16..90 {
                    if hash(x, 1, 46) < 0.3 {
                        for k in 0..4 {
                            if l.get(x + k, 24 + (x % 5)).is_some() {
                                l.dot(x + k, 24 + (x % 5), WOOD_DK);
                            }
                        }
                    }
                }
            });
            age(&mut s, 46, 0.0, 0.66);
            s
        }
        Lying::Pumps => {
            let mut s = Sheet::new(52, 44);
            s.part(|l| rect(l, 2, 37, 48, 5, STONE));
            for x in [9, 30] {
                s.part(|l| {
                    rect(l, x, 14, 13, 24, [168, 70, 54]);
                    rect(l, x, 22, 13, 2, PAINT);
                });
                s.part(|l| l.blob(x as f32 + 6.5, 8.0, 5.0, 5.0, [204, 198, 176]));
                rect(&mut s, x + 5, 5, 2, 6, RED);
                s.part(|l| rect(l, x + 2, 16, 9, 5, VOID));
                for k in 0..3 {
                    s.dot(x + 3 + k * 3, 18, PAINT);
                    s.dot(x + 3 + k * 3, 19, PAINT);
                }
            }
            // One hose is on the hook, the other's on the ground.
            line(&mut s, &[(23.0, 24.0), (27.0, 34.0), (23.0, 36.0)], 0.7, TYRE);
            line(&mut s, &[(43.0, 24.0), (47.0, 36.0), (42.0, 41.0), (50.0, 41.0)], 0.7, TYRE);
            age(&mut s, 47, 0.42, 0.4);
            s
        }
        Lying::Tyres => {
            let mut s = Sheet::new(34, 28);
            for (x, y) in [(10.0f32, 22.0f32), (24.0, 22.5), (10.0, 17.5), (11.0, 13.0), (23.0, 17.5)] {
                s.part(|l| {
                    l.blob(x, y, 7.6, 4.0, TYRE);
                    l.blob(x, y - 0.8, 3.8, 1.7, VOID);
                });
            }
            age(&mut s, 48, 0.0, 0.5);
            s
        }
        Lying::Grave(n) => {
            let mut s = Sheet::new(18, 23);
            match n % 4 {
                0 => s.part(|l| {
                    rect(l, 4, 7, 10, 13, STONE);
                    l.blob(9.0, 7.0, 5.2, 4.6, STONE);
                }),
                1 => s.part(|l| {
                    rect(l, 7, 2, 4, 18, STONE);
                    rect(l, 3, 6, 12, 4, STONE);
                }),
                2 => s.part(|l| {
                    for y in 5..20 {
                        rect(l, 3 + (20 - y) / 5, y, 10, 1, STONE);
                    }
                }),
                _ => s.part(|l| {
                    // Snapped across the middle.
                    for x in 3..15 {
                        let top = 11 + [0, 1, 3, 2, 0, 1, 2, 4, 3, 1, 2, 0][x as usize - 3];
                        rect(l, x, top, 1, 20 - top, STONE);
                    }
                }),
            }
            if n % 4 != 1 {
                rect(&mut s, 6, 13, 6, 1, STONE_DK);
                rect(&mut s, 7, 15, 4, 1, STONE_DK);
            }
            age(&mut s, 50 + n as u32, 0.0, 0.62);
            s
        }
        Lying::OpenGrave => {
            let mut s = Sheet::new(42, 28);
            let earth = [96, 74, 54];
            // Thrown out from inside.
            for (x, y, r) in [(7.0f32, 14.0f32, 6.0f32), (35.0, 13.0, 6.0), (30.0, 23.0, 5.0), (11.0, 23.0, 5.0)] {
                s.part(|l| l.blob(x, y, r, r * 0.6, earth));
            }
            s.part(|l| {
                l.blob(21.0, 16.0, 13.0, 8.0, [58, 44, 36]);
                l.blob(21.0, 17.0, 11.4, 6.6, VOID);
            });
            for (x, y) in [(3, 20), (39, 19), (20, 26), (36, 8), (5, 9)] {
                rect(&mut s, x, y, 2, 1, earth);
            }
            s
        }
        Lying::Swings => swings(0.0),
        Lying::Slide => {
            let mut s = Sheet::new(54, 42);
            for x in [9.0f32, 16.0] {
                line(&mut s, &[(x - 3.0, 39.0), (x + 1.0, 8.0)], 0.9, RUST);
            }
            for y in [16.0f32, 23.0, 30.0] {
                line(&mut s, &[(9.0, y), (16.0, y)], 0.7, RUST);
            }
            s.part(|l| l.limb(&[v(15.0, 11.0), v(30.0, 22.0), v(42.0, 34.0), v(50.0, 36.0)], 2.6, 2.6, [152, 160, 158]));
            line(&mut s, &[(16.0, 8.0), (31.0, 19.0), (43.0, 31.0)], 0.7, RED);
            age(&mut s, 61, 0.44, 0.3);
            s
        }
        Lying::Chimney => {
            let mut s = Sheet::new(38, 70);
            let bricks = |l: &mut Sheet, x0: i32, y0: i32, w: i32, h: i32| {
                for y in y0..y0 + h {
                    for x in x0..x0 + w {
                        let row = y / 3;
                        let joint = y % 3 == 0 || (x + row % 2 * 3) % 6 == 0;
                        let c = if joint { [88, 58, 48] } else if hash((x + row % 2 * 3) / 6, row, 62) < 0.3 { darker(BRICK, 22) } else { BRICK };
                        l.dot(x, y, c);
                    }
                }
            };
            s.part(|l| bricks(l, 12, 8, 13, 40));
            // Its top's broken off ragged.
            for x in 12..25 {
                for y in 8..8 + [3, 5, 2, 0, 1, 4, 6, 3, 1, 0, 2, 4, 5][x as usize - 12] {
                    s.px_clear(x, y);
                }
            }
            s.part(|l| bricks(l, 5, 42, 28, 24));
            s.part(|l| rect(l, 4, 39, 30, 3, STONE));
            s.part(|l| {
                rect(l, 12, 51, 14, 15, VOID);
                l.blob(19.0, 51.0, 7.0, 3.4, VOID);
            });
            for (x, y) in [(17, 57), (21, 57)] {
                rect(&mut s, x, y, 2, 1, [255, 204, 64]);
            }
            for y in 42..60 {
                for x in 9..30 {
                    if s.get(x, y).is_some_and(|c| c != VOID && c[0] > 90) && hash(x, y, 63) < 0.5 - (y - 42) as f32 * 0.03 {
                        s.dot(x, y, SOOT);
                    }
                }
            }
            age(&mut s, 62, 0.0, 0.5);
            s
        }
        Lying::Railing => {
            let mut s = Sheet::new(58, 22);
            for x in [5.0f32, 21.0, 37.0, 53.0] {
                line(&mut s, &[(x, 19.0), (x, 4.0)], 1.2, STONE);
            }
            for y in [6.0f32, 12.0] {
                let sag = if y > 10.0 { 5.0 } else { 0.0 };
                line(&mut s, &[(3.0, y), (28.0, y + sag), (55.0, y)], 0.8, IRON_LT);
            }
            age(&mut s, 64, 0.44, 0.4);
            s
        }
        Lying::Viewer => {
            let mut s = Sheet::new(22, 34);
            line(&mut s, &[(10.0, 31.0), (10.0, 15.0)], 1.5, IRON_LT);
            s.part(|l| rect(l, 5, 29, 11, 3, STONE_DK));
            s.part(|l| {
                l.limb(&[v(6.0, 11.0), v(15.0, 7.0)], 4.4, 3.4, [92, 124, 128]);
                l.blob(17.0, 6.4, 2.2, 3.0, VOID);
            });
            rect(&mut s, 8, 17, 4, 1, VOID);
            age(&mut s, 65, 0.36, 0.3);
            s
        }
        Lying::ParkSign => {
            let mut s = Sheet::new(74, 40);
            for x in [10.0f32, 63.0] {
                line(&mut s, &[(x, 37.0), (x, 5.0)], 2.0, WOOD_DK);
            }
            s.part(|l| rect(l, 4, 6, 66, 21, [112, 78, 52]));
            words(&mut s, 37, 10, "FALLS OVERLOOK", PAINT);
            words(&mut s, 37, 19, "DO NOT FEED", PAINT);
            age(&mut s, 66, 0.0, 0.6);
            s
        }
        Lying::Bicycle => {
            let mut s = Sheet::new(38, 25);
            for x in [9.0f32, 28.0] {
                for k in 0..26 {
                    let a = k as f32 / 26.0 * std::f32::consts::TAU;
                    let bent = if x > 20.0 { 0.78 } else { 1.0 };
                    s.dot((x + a.cos() * 6.6 * bent) as i32, (16.0 + a.sin() * 6.6) as i32, TYRE);
                }
                s.dot(x as i32, 16, CHROME);
            }
            for (a, b) in [((9.0, 16.0), (15.0, 9.0)), ((15.0, 9.0), (25.0, 9.0)), ((18.0, 16.0), (25.0, 9.0)), ((9.0, 16.0), (18.0, 16.0)), ((15.0, 8.0), (18.0, 16.0)), ((25.0, 6.0), (28.0, 16.0))] {
                line(&mut s, &[a, b], 0.5, [176, 76, 60]);
            }
            s.part(|l| rect(l, 12, 6, 6, 2, TYRE));
            line(&mut s, &[(24.0, 5.0), (29.0, 5.0)], 0.5, CHROME);
            age(&mut s, 67, 0.3, 0.2);
            s
        }
        Lying::Bones => {
            let mut s = Sheet::new(44, 21);
            line(&mut s, &[(10.0, 14.0), (23.0, 11.0), (39.0, 15.0)], 1.1, BONE);
            for k in 0..5 {
                let x = 15.0 + k as f32 * 4.0;
                s.part(|l| l.limb(&[v(x, 12.0), v(x + 3.0, 5.0), v(x + 5.0, 15.0)], 0.7, 0.5, BONE));
            }
            s.part(|l| {
                l.blob(6.5, 13.0, 4.4, 3.8, BONE);
                l.limb(&[v(4.0, 15.0), v(2.0, 17.5)], 1.5, 1.0, BONE);
                l.dot(5, 12, OUTLINE);
                l.dot(6, 12, OUTLINE);
            });
            s
        }
        Lying::Rubble => {
            let mut s = Sheet::new(48, 24);
            for k in 0..22i32 {
                let (a, b) = (hash(k, 1, 68), hash(k, 2, 68));
                let y = 9.0 + k as f32 * 0.55;
                let x = 24.0 + (a - 0.5) * (12.0 + k as f32 * 1.7);
                let c = [BRICK, STONE, darker(BRICK, 24), STONE_DK][(b * 3.99) as usize];
                s.part(|l| rect(l, (x - 3.0) as i32, (y - 2.0) as i32, 5 + (b * 3.0) as i32, 4, c));
            }
            line(&mut s, &[(10.0, 19.0), (22.0, 4.0)], 1.1, WOOD_DK);
            line(&mut s, &[(30.0, 7.0), (42.0, 18.0)], 0.9, WOOD_DK);
            age(&mut s, 68, 0.0, 0.5);
            s
        }
        Lying::Weeds(n) => {
            let mut s = Sheet::new(26, 24);
            let n = n as i32 % 4;
            for k in 0..26i32 {
                let r = |m: i32| hash(k, m, 70 + n as u32);
                // The ones at the back first, and taller.
                let base = 17.0 + k as f32 * 0.2;
                let x = 4.0 + r(1) * 18.0;
                let up = (6.0 + r(2) * if n == 3 { 13.0 } else { 8.0 }) * (1.0 - ((x - 13.0) / 13.0).powi(2) * 0.6);
                let lean = (x - 13.0) * 0.42 + (r(3) - 0.5) * 4.0;
                let c: Rgb = match n {
                    0 => [MOSS, MOSS_LT, [70, 92, 50]],
                    1 => [DRY, [142, 128, 82], [192, 178, 122]],
                    2 => [MOSS, [70, 92, 50], MOSS_LT],
                    _ => [[142, 128, 82], DRY, MOSS],
                }[(r(4) * 2.99) as usize];
                for i in 0..up as i32 {
                    let t = i as f32 / up;
                    let (px, py) = ((x + lean * t * t) as i32, base as i32 - i);
                    s.dot(px, py, c);
                    if t < 0.55 {
                        s.dot(px + 1, py, darker(c, 26));
                    }
                }
                if n == 2 && k % 5 == 0 {
                    let (x, y) = ((x + lean) as i32, base as i32 - up as i32);
                    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, -1), (0, 1)] {
                        s.dot(x + dx, y + dy, if (dx, dy) == (0, 0) { [120, 80, 50] } else { [218, 192, 96] });
                    }
                }
            }
            s
        }
        Lying::Sapling => {
            let mut s = Sheet::new(30, 44);
            line(&mut s, &[(14.0, 41.0), (15.0, 24.0), (14.0, 12.0)], 1.0, WOOD_DK);
            for (x, y, r) in [(9.0f32, 22.0f32, 5.6f32), (21.0, 20.0, 5.8), (14.0, 11.0, 7.4)] {
                s.part(|l| {
                    l.blob(x, y, r, r * 0.86, [84, 110, 62]);
                    l.blob(x - 1.5, y - 1.5, r * 0.5, r * 0.4, [112, 136, 76]);
                });
            }
            s
        }
    }
}

// ---------------------------------------------------------------------------
// The ground
// ---------------------------------------------------------------------------

/// How far outside every street a spot is, in tiles (below nought on one).
fn off_the_street(x: f32, y: f32) -> f32 {
    STREETS
        .iter()
        .map(|&(x0, y0, x1, y1)| {
            let dx = (x0 as f32 - x).max(x - x1 as f32 - 1.0);
            let dy = (y0 as f32 - y).max(y - y1 as f32 - 1.0);
            if dx <= 0.0 && dy <= 0.0 { dx.max(dy) } else { (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() }
        })
        .fold(f32::MAX, f32::min)
}

type Dot = Option<([f32; 3], f32)>;

fn lift(c: [f32; 3], by: f32) -> [f32; 3] {
    c.map(|v| (v + by).clamp(0.0, 255.0))
}

/// The cliff at a spot: great slabs of granite, split by joints and stained where the water runs.
fn granite(x: f32, y: f32, grain: f32) -> Dot {
    let (top, foot) = cliff(x)?;
    let rag = (fbm(x * 0.9, y * 0.4, 81) - 0.5) * 1.8;
    if y < top - 0.7 + rag || y > foot + 0.5 + rag {
        return None;
    }
    let down = ((y - top) / (foot - top)).clamp(0.0, 1.0);
    // Two sizes of buttress, no two as wide, their faces square rather than round; each is lit from
    // the left and drops the next one into shade.
    let stone = |scale: f32, salt: u32| -> (i32, f32) {
        let warp = (fbm(x / scale * 0.9, (y * 0.35).floor() * 0.13, salt) - 0.5) * 1.9 + (y * 0.35).fract() * 0.08;
        let a = x / scale + warp + 20.0;
        (a.floor() as i32, a.fract())
    };
    let ((big, big_side), (small, side)) = (stone(9.5, 82), stone(3.3, 104));
    let tone = hash(big, 1, 83) * 22.0 - 11.0 + hash(small, big, 105) * 18.0 - 9.0;
    let mut c = [150.0 + tone, 151.0 + tone, 154.0 + tone * 0.8];
    c = lift(c, 20.0 - big_side * 44.0);
    c = lift(c, if side < 0.16 { 16.0 } else if side > 0.8 { -20.0 } else { 0.0 });
    if big_side > 0.955 {
        c = [58.0, 60.0, 68.0];
    } else if side > 0.95 {
        c = lift(c, -38.0);
    } else if big_side < 0.03 {
        c = lift(c, 20.0);
    }
    // Ledges: here and there across a face, never right the way along.
    let step = (y + hash(big, 2, 84) * 4.0 + hash(small, 4, 84) * 1.6 + x * 0.06) / (3.6 + hash(big, 3, 85) * 3.0);
    let ledge = step.fract();
    if hash(small, step as i32, 106) > 0.42 {
        if ledge < 0.06 {
            c = lift(c, 32.0);
            if fbm(x * 0.6, y * 0.6, 86) > 0.52 {
                c = [98.0 + grain * 30.0, 118.0 + grain * 24.0, 68.0];
            }
        } else if ledge < 0.2 {
            c = lift(c, -30.0 + ledge * 60.0);
        }
    }
    // Hairline cracks, and grain.
    if (fbm(x * 0.34, y * 0.5, 87) - 0.5).abs() < 0.006 {
        c = lift(c, -30.0);
    }
    c = lift(c, (grain - 0.5) * 16.0 - down * 22.0);
    // Rust-coloured streaks from old seeps, and black wet rock by the falls.
    if fbm(x * 0.8, y * 0.04, 88) > 0.66 {
        c = [c[0] * 0.98 + 4.0, c[1] * 0.9, c[2] * 0.8];
    }
    let wet = 1.0 - ((x - FALLS_X).abs() - FALLS_HALF) / 2.6 + (fbm(x * 0.7, y * 0.3, 89) - 0.5);
    if wet > 0.0 {
        let k = wet.min(1.0) * 0.55;
        c = [c[0] * (1.0 - k) + 42.0 * k, c[1] * (1.0 - k) + 58.0 * k, c[2] * (1.0 - k) + 64.0 * k];
    }
    // The brow catches the light; broken rock lies along the foot.
    if y < top + 0.25 + rag {
        c = if fbm(x * 0.5, 1.0, 90) > 0.5 { [112.0, 130.0, 78.0] } else { lift(c, 34.0) };
    }
    Some((c, 1.0))
}

/// Boulders at the foot of the cliff.
fn boulder(x: f32, y: f32, grain: f32) -> Dot {
    let (_, foot) = cliff(x)?;
    let mut best: Dot = None;
    let cell = (x / 2.2).floor() as i32;
    for k in cell - 1..=cell + 1 {
        let r = 0.45 + hash(k, 5, 91) * 0.75;
        let (bx, by) = ((k as f32 + 0.2 + hash(k, 6, 91) * 0.6) * 2.2, foot + 0.4 + hash(k, 7, 91) * 1.5);
        if (bx - POOL.0).abs() < POOL.2 - 1.5 || hash(k, 8, 91) < 0.25 {
            continue;
        }
        let (dx, dy) = ((x - bx) / r, (y - by) / (r * 0.72));
        let d = dx * dx + dy * dy;
        if d < 1.0 {
            let c = lift([134.0, 136.0, 140.0], (-dx - dy) * 24.0 + (grain - 0.5) * 14.0);
            best = Some((if d > 0.78 { [58.0, 58.0, 64.0] } else { c }, 1.0));
        } else if best.is_none() && d < 1.5 && dy > 0.0 {
            best = Some(([40.0, 48.0, 34.0], 0.4));
        }
    }
    best
}

/// The pool under the falls: pale where they land, dark further out, and a ring of worn stones.
fn pool(x: f32, y: f32, grain: f32) -> Dot {
    let d = (((x - POOL.0) / POOL.2).powi(2) + ((y - POOL.1) / POOL.3).powi(2)).sqrt() + (fbm(x * 0.5, y * 0.5, 92) - 0.5) * 0.1;
    if d < 0.98 {
        let land = ((x - FALLS_X).powi(2) + ((y - 36.0) * 1.5).powi(2)).sqrt();
        let k = (land / 9.0).min(1.0);
        let c = [104.0 - 60.0 * k, 168.0 - 62.0 * k, 172.0 - 44.0 * k];
        return Some((lift(c, (grain - 0.5) * 8.0 + if d > 0.86 { 16.0 } else { 0.0 }), 1.0));
    }
    let around = 40.0 + ((y - POOL.1) / POOL.3).atan2((x - POOL.0) / POOL.2) * 11.0;
    let stone = hash(around.floor() as i32, 1, 93);
    // (Open where the creek runs out, on the south-west.)
    if d < 1.03 + stone * 0.09 && !(x < 101.0 && y > 40.0) {
        let edge = around.fract();
        let c = if edge < 0.12 { [54.0, 56.0, 60.0] } else { lift([122.0, 126.0, 128.0], stone * 24.0 - edge * 30.0) };
        return Some((c, 1.0));
    }
    None
}

/// The streets: tar gone grey and cracked open, with the grass coming up, and slab pavements.
fn street(x: f32, y: f32, grain: f32) -> Dot {
    let off = off_the_street(x, y);
    let eaten = fbm(x * 0.42, y * 0.42, 94);
    if off < 0.0 {
        let worn = fbm(x * 0.16, y * 0.16, 95);
        let mut c = lift([94.0, 92.0, 94.0], (worn - 0.5) * 46.0 + (grain - 0.5) * 12.0);
        // Patches of newer tar, and holes down to the dirt.
        if fbm(x * 0.28 + 9.0, y * 0.4, 96) > 0.68 {
            c = lift(c, -16.0);
        }
        let hole = fbm(x * 0.4, y * 0.5 + 7.0, 97);
        if hole > 0.735 {
            c = [104.0, 88.0, 66.0];
        } else if hole > 0.71 {
            c = [58.0, 54.0, 54.0];
        }
        // What's left of the line down the middle, and the crossing.
        let faded = fbm(x * 0.7, y * 0.7, 98) > 0.4 && grain > 0.2;
        for (n, &(x0, y0, x1, y1)) in STREETS.iter().enumerate() {
            let (cx, cy) = ((x0 + x1 + 1) as f32 * 0.5, (y0 + y1 + 1) as f32 * 0.5);
            let tall = n == 1;
            let (along, side) = if tall { (y, x - cx) } else { (x, y - cy) };
            let here = x >= x0 as f32 && x <= x1 as f32 + 1.0 && y >= y0 as f32 && y <= y1 as f32 + 1.0;
            let junction = (x - 120.0).abs() < 4.4 && (n != 1 || (y - 76.0).abs() < 4.4 || y > 94.0);
            if here && !junction && faded && side.abs() < 0.13 && (along / 2.2).fract() < 0.55 {
                c = [188.0, 164.0, 92.0];
            }
        }
        for cx in [116.4f32, 122.6] {
            if (y - 76.0).abs() < 1.8 && (x - cx).abs() < 0.6 && (y * 1.6).fract() < 0.5 && faded {
                c = [186.0, 184.0, 176.0];
            }
        }
        // Cracks, and what grows in them.
        let crack = (fbm(x * 0.36, y * 0.36, 99) - 0.5).abs().min((fbm(x * 0.8 + 20.0, y * 0.8, 100) - 0.5).abs() * 0.8);
        if crack < 0.006 {
            c = [46.0, 44.0, 46.0];
        } else if crack < 0.02 && eaten > 0.47 {
            c = if grain < 0.5 { [94.0, 116.0, 62.0] } else { [122.0, 138.0, 78.0] };
        }
        // The grass is coming in from the edges.
        if eaten + (1.0 + off).max(0.0) * 0.3 > 0.93 - grain * 0.05 {
            return None;
        }
        if off > -0.14 {
            c = [66.0, 64.0, 66.0];
        }
        return Some((c, 1.0));
    }
    // Pavements, except along the lane up to the falls and out past the town.
    let paved = off < 1.35 && y > 52.0 && !(y < 97.0 && x < 78.0 && y > 80.0);
    if paved && eaten + grain * 0.06 < 0.62 - off * 0.05 {
        let (sx, sy) = ((x / 1.35).fract(), off / 1.35);
        let slab = hash((x / 1.35) as i32, (y / 1.35) as i32, 101);
        if slab > 0.9 {
            return None;
        }
        let mut c = lift([156.0, 152.0, 142.0], slab * 26.0 - 16.0 + (grain - 0.5) * 12.0);
        if off < 0.16 {
            c = lift(c, 18.0);
        } else if sx < 0.08 || sy > 0.94 || (off_the_street(x, y) > 0.2 && (y / 1.35).fract() < 0.08 && (x - 120.0).abs() < 4.0) {
            c = [96.0, 100.0, 78.0];
        } else if (fbm(x * 0.9, y * 0.9, 102) - 0.5).abs() < 0.012 {
            c = [84.0, 80.0, 76.0];
        }
        return Some((c, 1.0));
    }
    None
}

/// The ground of the town, from the brow of the cliff to the last street.
fn paint_ground(world: &World) -> (Vec<u8>, usize, usize) {
    let (w, h) = (((X1 - X0) * PX) as usize, ((Y1 - Y0) * PX) as usize);
    let mut raw = vec![0u8; w * h * 4];
    let mut put = |x: i32, y: i32, c: [f32; 3], a: f32| {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            return;
        }
        let i = (y as usize * w + x as usize) * 4;
        let old = raw[i + 3] as f32 / 255.0;
        let out = a + old * (1.0 - a);
        for n in 0..3 {
            raw[i + n] = ((c[n] * a + raw[i + n] as f32 * old * (1.0 - a)) / out.max(0.001)) as u8;
        }
        raw[i + 3] = (out * 255.0) as u8;
    };
    for py in 0..h as i32 {
        for px in 0..w as i32 {
            let (x, y) = (X0 + (px as f32 + 0.5) / PX, Y0 + (py as f32 + 0.5) / PX);
            let grain = hash(px / 2, py / 2, 80);
            if y < 48.0 {
                for d in [granite(x, y, grain), boulder(x, y, grain), pool(x, y, grain)].into_iter().flatten() {
                    put(px, py, d.0, d.1);
                }
                continue;
            }
            if let Some((c, a)) = street(x, y, grain) {
                put(px, py, c, a);
                continue;
            }
            let tile = world.tile(x as usize, y as usize);
            if !tile.is_land_walkable() || tile == worldbox_core::TileKind::Path {
                continue;
            }
            // Lawns gone to straw, thinning out toward the edge of town.
            let inside = ((x - X0 - 4.0).min(X1 - 4.0 - x) / 10.0).min((y - 50.0) / 6.0).min((Y1 - 1.0 - y) / 5.0).clamp(0.0, 1.0);
            let n = fbm(x * 0.22, y * 0.22, 103);
            if n * inside + grain * 0.14 > 0.56 {
                put(px, py, if grain > 0.5 { [172.0, 160.0, 102.0] } else { [150.0, 142.0, 88.0] }, 0.55);
            }
            // The forecourt of the gas station, and the plot of the house that burned.
            if x > 147.5 && x < 158.5 && y > 71.6 && y < 74.0 && n < 0.66 {
                let joint = (x / 2.2).fract() < 0.05 || (y - 71.6) < 0.1;
                put(px, py, if joint { [96.0, 96.0, 88.0] } else { lift([150.0, 148.0, 142.0], grain * 14.0 - n * 30.0) }, 1.0);
            }
            let ash = ((x - 110.5) / 5.6).powi(2) + ((y - 90.8) / 3.0).powi(2) + (n - 0.5) * 1.1;
            if ash < 1.0 {
                let wall = ((x - 110.5).abs() - 4.0).abs() < 0.18 && (y - 90.8).abs() < 2.2 || ((y - 90.8).abs() - 2.2).abs() < 0.18 && (x - 110.5).abs() < 4.0;
                put(px, py, if wall { [130.0, 126.0, 120.0] } else { lift([62.0, 56.0, 54.0], grain * 22.0) }, if wall { 1.0 } else { 0.85 });
            }
        }
    }
    // Bare feet, pressed right into the tar.
    for (k, trail) in [
        [(163.0f32, 78.0f32), (126.0, 74.6)],
        [(121.0, 54.0), (118.6, 72.0)],
        [(116.0, 77.6), (84.0, 74.8)],
        [(119.4, 80.0), (120.6, 95.0)],
        [(116.0, 97.4), (84.0, 98.4)],
        [(126.0, 98.6), (152.0, 97.0)],
        [(137.0, 91.6), (131.0, 80.0)],
        [(104.0, 47.4), (117.0, 56.0)],
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (Vec2::from(trail[0]), Vec2::from(trail[1]));
        let dir = (b - a).normalize();
        let side = Vec2::new(-dir.y, dir.x);
        for i in 0..((b - a).length() / 3.4) as i32 {
            let foot = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let at = a + dir * (i as f32 * 3.4) + side * (foot * 0.9 + (i as f32 * 0.7 + k as f32).sin() * 0.4);
            for py in -18..=18 {
                for px in -18..=18 {
                    let p = Vec2::new(px as f32, py as f32) / (PX * 1.4);
                    let (l, s) = (p.dot(dir), p.dot(side) * foot);
                    let sole = (l / 0.72).powi(2) + (s / 0.34).powi(2) < 1.0;
                    let toes = (0..5).any(|t| {
                        let (tl, ts) = (0.86 - (t as f32 - 0.6).abs() * 0.07, 0.3 - t as f32 * 0.15);
                        (l - tl).powi(2) + (s - ts).powi(2) < 0.0072
                    });
                    if sole || toes {
                        put(((at.x - X0) * PX) as i32 + px, ((at.y - Y0) * PX) as i32 + py, [42.0, 36.0, 34.0], 0.38);
                    }
                }
            }
        }
    }
    (raw, w, h)
}

// ---------------------------------------------------------------------------
// The waterfall
// ---------------------------------------------------------------------------

/// The picture of the falls: how wide, how tall, and how many pixels of it are above the brow.
const FALL_W: usize = 170;
const FALL_OVER: f32 = 8.0;

fn falls_tall() -> usize {
    let (top, foot) = cliff(FALLS_X).unwrap_or((14.0, 34.0));
    ((foot - top + 5.0) * PX) as usize
}

/// One of the pictures the falls run through. They come round to the first again after the last.
fn paint_falls(frame: usize) -> (Vec<u8>, usize, usize) {
    let (w, h) = (FALL_W, falls_tall());
    let mut raw = vec![0u8; w * h * 4];
    let round = FRAMES as i32 * DROP;
    let foot = h as f32 - 5.0 * PX + FALL_OVER;
    // Something that comes round every `round` pixels down and moves with the water.
    let run = |x: i32, y: i32, long: i32, salt: u32| {
        let y = (y - frame as i32 * DROP).rem_euclid(round);
        let (row, part) = (y / long, (y % long) as f32 / long as f32);
        let rows = round / long;
        let (a, b) = (hash(x, row, salt), hash(x, (row + 1) % rows, salt));
        a + (b - a) * part
    };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mid = (x as f32 - w as f32 / 2.0) / PX;
            let down = (y as f32 - FALL_OVER) / (foot - FALL_OVER);
            // Two ledges break it on the way, and it spreads below each.
            let spread = if down > 0.62 { 0.72 } else if down > 0.3 { 0.36 } else { 0.0 };
            let half = FALLS_HALF - 1.0 + spread + 0.25 * (y as f32 * 0.05).sin() + (hash(y / 5, (mid > 0.0) as i32, 110) - 0.5) * 0.35;
            let i = (y as usize * w + x as usize) * 4;
            if (y as f32) < foot {
                if mid.abs() < half {
                    let edge = (half - mid.abs()).min(1.0);
                    let n = run(x / 2, y, 20, 111) * 0.6 + run(x / 5, y, 10, 112) * 0.4;
                    let torn = hash(x / 3, 4, 116) * 7.0 + (mid * 1.1).cos() * 5.0;
                    let below = [0.3f32, 0.62].iter().map(|l| (down - l) * (foot - FALL_OVER) - torn).any(|d| (0.0..3.0 + n * 9.0).contains(&d));
                    let c = if below || n > 0.66 {
                        [240, 247, 246]
                    } else if n > 0.48 {
                        [204, 226, 228]
                    } else if n > 0.32 {
                        [160, 200, 208]
                    } else {
                        [112, 164, 180]
                    };
                    // Torn into strings along the sides.
                    if edge > 0.35 || n > 0.5 {
                        raw[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], if n < 0.32 { 214 } else { 246 }]);
                    }
                } else if mid.abs() < half + 0.7 && hash(x / 2, (y - frame as i32 * DROP).rem_euclid(round) / 3, 113) > 0.93 {
                    raw[i..i + 4].copy_from_slice(&[222, 236, 236, 210]);
                }
            }
            // Where it lands: foam boiling up, rings going out.
            let (dx, dy) = (mid / (FALLS_HALF + 1.6), (y as f32 - foot) / PX / 1.5);
            let boil = 1.0 - (dx * dx + dy * dy).sqrt();
            let lump = hash(x / 5 + (frame as i32 / 2) * 31, y / 4 + (frame as i32 / 2) * 17, 114);
            if boil + (lump - 0.5) * 0.7 > 0.22 {
                raw[i..i + 4].copy_from_slice(if lump > 0.4 { &[246, 250, 248, 250] } else { &[196, 222, 224, 240] });
            } else if y as f32 > foot {
                let d = ((mid / 8.0).powi(2) + ((y as f32 - foot) / PX / 4.4).powi(2)).sqrt();
                let ring = (d * 4.0 - frame as f32 / FRAMES as f32).rem_euclid(1.0);
                if d < 0.96 && ring < 0.1 && hash(x / 4, y / 2, 115) > 0.3 + d * 0.4 {
                    raw[i..i + 4].copy_from_slice(&[206, 232, 232, ((1.0 - d) * 230.0) as u8]);
                }
            }
        }
    }
    (raw, w, h)
}

// ---------------------------------------------------------------------------
// Laying it out
// ---------------------------------------------------------------------------

/// Something that goes through a few pictures.
#[derive(Component)]
pub enum Stirs {
    Falls,
    Swings,
    /// The lamp that can't make its mind up: lit, then not.
    Lamp,
}

#[derive(Component)]
pub struct Haze {
    speed: f32,
    phase: f32,
    y: f32,
}

#[derive(Component)]
pub struct Reel(Vec<Handle<Image>>);

#[derive(Resource, Default)]
pub struct GhostScene {
    seed: u64,
    showing: bool,
    root: Option<Entity>,
}

/// Where to look first, for somebody only passing through.
pub fn first_look(world: &World) -> Option<(f32, f32)> {
    is_ghost_town(world).then_some((112.0, 68.0))
}

/// Lays the town's scenery out when it shows, and clears it away when it goes.
pub fn sync_ghost(mut commands: Commands, sandbox: Res<SandboxRes>, mut images: ResMut<Assets<Image>>, mut scene: ResMut<GhostScene>) {
    let world = &sandbox.world;
    let here = is_ghost_town(world);
    if scene.showing == here && (!here || scene.seed == world.seed) {
        return;
    }
    scene.showing = here;
    scene.seed = world.seed;
    if let Some(e) = scene.root.take() {
        commands.entity(e).despawn_recursive();
    }
    if !here {
        return;
    }
    let (raw, w, h) = paint_ground(world);
    let ground = image_of(&mut images, w, h, raw);
    let falls: Vec<Handle<Image>> = (0..FRAMES)
        .map(|f| {
            let (raw, w, h) = paint_falls(f);
            image_of(&mut images, w, h, raw)
        })
        .collect();
    let mut film = |sheets: Vec<Sheet>| -> Vec<Handle<Image>> { sheets.iter().map(|s| image_of(&mut images, s.w, s.h, s.finish())).collect() };
    let swinging = film([-1.0f32, -0.5, 0.0, 0.5, 1.0].map(swings).into());
    let lamps = film(vec![lamp(true), lamp(false)]);
    let mut pictures: Vec<(Lying, Handle<Image>, Vec2)> = Vec::new();
    let mut lying = Vec::new();
    for p in left_lying(world) {
        if !pictures.iter().any(|x| x.0 == p.what) {
            let s = draw_thing(p.what);
            pictures.push((p.what, image_of(&mut images, s.w, s.h, s.finish()), Vec2::new(s.w as f32, s.h as f32) * p.what.per_px()));
        }
        let (_, img, size) = pictures.iter().find(|x| x.0 == p.what).unwrap().clone();
        lying.push((p, img, size));
    }
    let mists: Vec<Handle<Image>> = (0..3)
        .map(|k| {
            let (raw, w, h) = crate::camp::paint_mist(190 + k * 7);
            image_of(&mut images, w, h, raw)
        })
        .collect();
    let mid = tile_to_world((X0 + X1) * 0.5, (Y0 + Y1) * 0.5);
    let (top, _) = cliff(FALLS_X).unwrap_or((14.0, 34.0));
    let tall = falls_tall() as f32;
    let falling = tile_to_world(FALLS_X, top + (tall * 0.5 - FALL_OVER) / PX);
    // Everything hangs on one root, so it can all be hidden together.
    let root = commands
        .spawn((Transform::default(), Visibility::Visible))
        .with_children(|kids| {
            kids.spawn((
                Sprite { image: ground, custom_size: Some(Vec2::new(X1 - X0, Y1 - Y0) * 10.0), ..default() },
                Transform::from_xyz(mid.x, mid.y, 0.5),
            ));
            kids.spawn((
                Sprite { image: falls[0].clone(), custom_size: Some(Vec2::new(FALL_W as f32, tall) * 10.0 / PX), ..default() },
                Transform::from_xyz(falling.x, falling.y, 0.55),
                Stirs::Falls,
                Reel(falls),
            ));
            for (p, image, size) in lying {
                let at = tile_to_world(p.x, p.y);
                let mut thing = kids.spawn((
                    Sprite { image, custom_size: Some(size), flip_x: p.flip, ..default() },
                    Transform::from_xyz(at.x, at.y + size.y * 0.5 - 2.0, crate::render::depth(p.y)),
                ));
                match p.what {
                    Lying::Swings => {
                        thing.insert((Stirs::Swings, Reel(swinging.clone())));
                    }
                    Lying::LampLit => {
                        thing.insert((Stirs::Lamp, Reel(lamps.clone())));
                    }
                    _ => {}
                }
            }
            for k in 0..BANKS_OF_MIST {
                let r = |n: i32| hash(k as i32, n, world.seed as u32);
                // Two hang in the spray under the falls; the rest go through the streets.
                let spray = k < 2;
                let y = if spray { 35.0 + k as f32 * 2.0 } else { 52.0 + (k - 2) as f32 * 8.6 + r(1) * 5.0 };
                let big = if spray { 1.5 } else { 2.2 + r(2) * 1.4 };
                kids.spawn((
                    Sprite { image: mists[k % 3].clone(), custom_size: Some(Vec2::new(150.0, 48.0) * big), ..default() },
                    Transform::from_xyz(0.0, 0.0, 2.505),
                    Haze { speed: if spray { 0.0 } else { 0.35 + r(3) * 0.5 }, phase: r(4), y },
                ));
            }
        })
        .id();
    scene.root = Some(root);
}

/// Is the bad lamp lit just now? Mostly, with a stutter every few seconds.
pub fn lamp_is_lit(t: f32) -> bool {
    let beat = (t * 9.0) as i32;
    hash((t / 2.6) as i32, 1, 120) < 0.6 || hash(beat, 2, 121) > 0.45
}

/// The falls fall, the mist goes through, and one of the swings is never quite still. All of it
/// hides while a building's inside fills the view.
#[allow(clippy::type_complexity)]
pub fn stir_ghost(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    scene: Res<GhostScene>,
    mut reels: Query<(&Stirs, &Reel, &mut Sprite), Without<Haze>>,
    mut haze: Query<(&Haze, &mut Transform, &mut Sprite), Without<Stirs>>,
    mut vis: Query<&mut Visibility>,
) {
    let Some(root) = scene.root else { return };
    let indoors = sandbox.selected_home.is_some();
    if let Ok(mut v) = vis.get_mut(root) {
        *v = if indoors { Visibility::Hidden } else { Visibility::Visible };
    }
    if indoors {
        return;
    }
    let t = time.elapsed_secs();
    for (stirs, reel, mut s) in &mut reels {
        let i = match stirs {
            Stirs::Falls => (t * 12.0) as usize % reel.0.len(),
            Stirs::Swings => (((t * 1.7).sin() * (0.65 + 0.35 * (t * 0.21).sin()) * 0.5 + 0.5) * 4.99) as usize,
            Stirs::Lamp => !lamp_is_lit(t) as usize,
        };
        if s.image != reel.0[i] {
            s.image = reel.0[i].clone();
        }
    }
    for (m, mut tf, mut s) in &mut haze {
        let (at, thin) = if m.speed == 0.0 {
            // The spray breathes where it is.
            (tile_to_world(FALLS_X + (t * 0.3 + m.phase * 9.0).sin() * 1.6, m.y), 0.8)
        } else {
            let across = (m.phase + t * m.speed / 140.0).fract();
            // Thinning out at either side, so none of it pops in.
            (tile_to_world(50.0 + across * 140.0, m.y + (t * 0.05 + m.phase * 9.0).sin() * 1.5), (across.min(1.0 - across) * 8.0).min(1.0))
        };
        tf.translation.x = at.x;
        tf.translation.y = at.y;
        s.color = Color::srgba(1.0, 1.0, 1.0, thin * (0.75 + 0.25 * (t * 0.13 + m.phase * 20.0).sin()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{ghost_town::GHOST_AREA_SLUG, Spot};

    #[test]
    fn the_town_the_cliff_and_the_falls_are_painted() {
        let out = std::env::var("ART_OUT").ok();
        let save = |name: String, raw: Vec<u8>| {
            if let Some(dir) = &out {
                std::fs::write(format!("{dir}/{name}.rgba"), raw).unwrap();
            }
        };
        let world = World::generate_area(7, Spot::from_slug(GHOST_AREA_SLUG).unwrap());
        let (raw, w, h) = paint_ground(&world);
        let covered = raw.chunks(4).filter(|p| p[3] > 0).count();
        assert!(covered > w * h / 5 && covered < w * h * 9 / 10, "{covered} of {}", w * h);
        save(format!("ghostground-{w}x{h}"), raw);
        for f in 0..FRAMES {
            let (raw, w, h) = paint_falls(f);
            assert!(raw.chunks(4).filter(|p| p[3] > 0).count() > w * h / 5);
            save(format!("falls-{f}-{w}x{h}"), raw);
        }
        assert_ne!(paint_falls(0).0, paint_falls(1).0, "they move");
        let mut seen: Vec<Lying> = Vec::new();
        for p in left_lying(&world) {
            if seen.contains(&p.what) {
                continue;
            }
            seen.push(p.what);
            let s = draw_thing(p.what);
            let inked = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y).is_some()).count();
            assert!(inked * 12 > s.w * s.h, "{:?} is nearly empty", p.what);
            save(format!("thing-ghost{:?}-0-{}x{}", p.what, s.w, s.h), s.finish());
        }
        assert!(seen.len() > 38, "only {} kinds of thing", seen.len());
        assert!((0..400).any(|k| lamp_is_lit(k as f32 * 0.1)) && (0..400).any(|k| !lamp_is_lit(k as f32 * 0.1)));
    }
}
