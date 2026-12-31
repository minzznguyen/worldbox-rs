//! What stands and lives along the coast: the light on the point, the rocks offshore, the pier's
//! boats, the wreck, and the birds, seals, elk and whales. Where each thing stands is settled in
//! core (village/coast.rs); how it looks and moves is here.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use worldbox_core::village::scale::Scaled;
use worldbox_core::village::coast::{
    canyon, coast_props, goldness, off_fresh_water, rocks, shore, CoastThing, Rock, RockSort, ELK_PRAIRIE, FERN_CANYON, LAGOON, MILL_CREEK,
    MILL_WHEEL, NORTH_RIDGE, OLD_ORCHARD, WATERFALL,
};
use worldbox_core::{TileKind, World, WORLD_H, WORLD_W};

use crate::coast::{behind, rock_colour, wash_at, CoastScene, PERIOD};
use crate::nephilim::{fbm, hash, image_of, tile_to_world, Sheet, OUTLINE};
use crate::SandboxRes;

pub(crate) type Rgb = [u8; 3];

/// Things stand at this many world units to the pixel, so this many pixels to the tile.
pub(crate) const THING_SCALE: f32 = worldbox_core::village::scale::THING_PER_PX;
pub(crate) const T: f32 = 10.0 / THING_SCALE;

pub(crate) const WHITE: Rgb = [246, 246, 240];
pub(crate) const CREAM: Rgb = [242, 232, 206];
pub(crate) const WOOD: Rgb = [150, 112, 76];
pub(crate) const WOOD_DK: Rgb = [98, 70, 50];
pub(crate) const GREY_WOOD: Rgb = [168, 158, 142];
pub(crate) const GREY_DK: Rgb = [118, 108, 98];
pub(crate) const BLEACHED: Rgb = [206, 196, 178];
pub(crate) const RED: Rgb = [196, 56, 48];
pub(crate) const RED_DK: Rgb = [146, 38, 40];
pub(crate) const ORANGE: Rgb = [236, 132, 52];
pub(crate) const YELLOW: Rgb = [244, 196, 78];
pub(crate) const TEAL: Rgb = [62, 142, 148];
pub(crate) const NAVY: Rgb = [42, 66, 104];
pub(crate) const IRON: Rgb = [58, 62, 72];
pub(crate) const RUST: Rgb = [148, 84, 52];
pub(crate) const GLASS: Rgb = [70, 98, 116];
pub(crate) const VOID: Rgb = [20, 20, 28];

pub(crate) fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(crate) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn lift(c: Rgb, by: i16) -> Rgb {
    c.map(|v| (v as i16 + by).clamp(0, 255) as u8)
}

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t.clamp(0.0, 1.0)) as u8)
}

pub(crate) fn rect(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.dot(xx, yy, c);
        }
    }
}

pub(crate) fn words(s: &mut Sheet, cx: i32, y: i32, text: &str, c: Rgb, scale: i32) {
    let (dots, w) = worldbox_core::village::sign_dots(text);
    let x0 = cx - w as i32 * scale / 2;
    for (dx, dy) in dots {
        rect(s, x0 + dx as i32 * scale, y + dy as i32 * scale, scale, scale, c);
    }
}

/// A line one pixel wide.
pub(crate) fn line(s: &mut Sheet, a: Vec2, b: Vec2, c: Rgb) {
    let n = (b - a).abs().max_element().ceil().max(1.0) as i32;
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32);
        s.dot(p.x.floor() as i32, p.y.floor() as i32, c);
    }
}

/// A dark edge all round what `on` has drawn so far.
pub(crate) fn edged(s: &mut Sheet, c: Rgb) {
    let bare: Vec<(i32, i32)> = (0..s.h as i32)
        .flat_map(|y| (0..s.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| s.get(x, y).is_none() && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| s.get(x + d.0, y + d.1).is_some()))
        .collect();
    for (x, y) in bare {
        s.dot(x, y, c);
    }
}

/// A little unevenness over everything drawn so far, but the outlines.
pub(crate) fn worn(s: &mut Sheet, by: f32, salt: u32) {
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            if let Some(c) = s.get(x, y).filter(|c| *c != OUTLINE && *c != VOID) {
                s.dot(x, y, lift(c, ((hash(x, y, salt) - 0.5) * 2.0 * by) as i16));
            }
        }
    }
}

/// Leaves: overlapping clumps, each lit from the upper left, edged as one mass. Dark to light.
pub(crate) fn foliage(s: &mut Sheet, clumps: &[(f32, f32, f32, f32)], tones: [Rgb; 4], salt: u32) {
    let mut l = Sheet::new(s.w, s.h);
    for (n, &(cx, cy, rx, ry)) in clumps.iter().enumerate() {
        for y in (cy - ry * 1.3) as i32..=(cy + ry * 1.3) as i32 {
            for x in (cx - rx * 1.3) as i32..=(cx + rx * 1.3) as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let ragged = (fbm(x as f32 * 0.42, y as f32 * 0.42, salt) - 0.5) * 0.9;
                if dx * dx + dy * dy + ragged > 1.0 {
                    continue;
                }
                let light = -dy * 0.75 - dx * 0.35 + (fbm(x as f32 * 0.34, y as f32 * 0.5, salt + 7 + n as u32) - 0.5) * 1.7;
                l.dot(x, y, tones[if light > 0.62 { 3 } else if light > 0.16 { 2 } else if light > -0.42 { 1 } else { 0 }]);
            }
        }
    }
    edged(&mut l, OUTLINE);
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            if let Some(c) = l.get(x, y) {
                s.dot(x, y, c);
            }
        }
    }
}

/// A shadow lying on the ground at the foot of something.
pub(crate) fn shade(s: &mut Sheet, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
    let mut l = Sheet::new(s.w, s.h);
    l.blob(cx, cy, rx, ry, c);
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            if l.get(x, y).is_some() && s.get(x, y).is_none() && (x + y) % 2 == 0 {
                s.dot(x, y, c);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The rocks offshore
// ---------------------------------------------------------------------------

/// A rock in the sea, and how far up the picture the middle of its foot is, in pixels.
fn draw_rock(r: &Rock, gold: f32) -> (Sheet, f32) {
    let (w, h) = (((r.rx * 2.0 + 2.4) * T) as i32, ((r.tall + r.ry * 2.4 + 1.6) * T) as i32);
    let below = (r.ry + 0.5) * T;
    let mut s = Sheet::new(w as usize, h as usize);
    let salt = 400 + (r.rx * 100.0) as u32 + (r.tall * 10.0) as u32;
    let own = r.x * 0.37;
    let lean = (hash(salt as i32, 1, 401) - 0.5) * if r.sort == RockSort::Tooth { 1.3 } else { 0.7 };
    // Half its width, this far up it, on one side.
    let half = |t: f32, side: f32| {
        let up = t * r.tall;
        let rough = (fbm(up * 0.5 + side * 9.0, own, 402) - 0.5) * 2.0 + (fbm(up * 1.7 + side * 9.0, own, 403) - 0.5) * 0.7;
        let shape = match r.sort {
            RockSort::Stack | RockSort::Roost => 1.0 - 0.34 * smooth(t / 0.32) + 0.05 * smooth((t - 0.75) / 0.2),
            RockSort::Arch => 1.0 - 0.12 * smooth(t / 0.4),
            RockSort::Tooth => (1.0 - t).max(0.0).powf(0.7),
            RockSort::Shelf => 1.0 - 0.1 * t,
        };
        let jag = if r.sort == RockSort::Tooth { 2.3 * (1.0 - t).max(0.0).sqrt() } else { 1.0 };
        (shape * r.rx + rough * (0.24 + r.rx * 0.1) * t.min(0.2) * 5.0 * jag).max(0.0)
    };
    let feet = r.feet().map(|(x, _, hw, hd)| (x - r.x, hw, hd));
    // The line the water comes up to in front, below the middle of its foot.
    let front = |u: f32| feet.iter().map(|&(m, hw, hd)| hd * (1.0 - ((u - m) / hw).powi(2)).max(0.0).sqrt()).fold(0.0, f32::max);
    let hole = |u: f32, up: f32| {
        let (dx, dy) = ((u + 0.145 * r.rx) / (0.345 * r.rx), up.max(0.0) / (r.tall * 0.68));
        r.sort == RockSort::Arch && dx * dx + dy * dy + (fbm(u, up, 404) - 0.5) * 0.12 < 1.0
    };
    let cap = r.ry * match r.sort {
        RockSort::Shelf => 0.9,
        RockSort::Arch => 0.44,
        _ => 0.62,
    };
    for py in 0..h {
        for px in 0..w {
            let u = (px as f32 + 0.5 - w as f32 * 0.5) / T;
            let up = (h as f32 - below - py as f32 - 0.5) / T;
            let t = (up / r.tall).clamp(0.0, 1.0);
            let x = u - lean * t;
            let side = (x > 0.0) as i32 as f32;
            let grain = hash(px / 2, py / 2, salt);
            let fine = hash(px, py, salt + 1);
            if r.sort != RockSort::Tooth {
                // The top of it.
                let e = (x / half(1.0, side).max(0.1)).powi(2) + ((up - r.tall) / cap).powi(2) + (fbm(u * 0.8, up * 0.9, salt) - 0.5) * 0.55;
                if e < 1.0 {
                    let lit = (up - r.tall) / cap;
                    let n = fbm(u * 0.9 + own, up * 1.4, 405);
                    let c = match r.sort {
                        RockSort::Roost => lift([228, 226, 214], if n > 0.56 { -26 } else { ((fine - 0.5) * 16.0) as i16 }),
                        RockSort::Shelf => {
                            let pool = fbm(u * 0.7 + 3.0, up * 2.2, 406);
                            if pool < 0.34 {
                                [96, 156, 160]
                            } else {
                                lift(mix(rock_colour(gold, 1.6 + n * 2.4).map(|v| v as u8), [84, 92, 74], if n > 0.55 { 0.5 } else { 0.1 }), ((fine - 0.5) * 16.0) as i16)
                            }
                        }
                        _ if fine < 0.03 => [238, 150, 60],
                        _ if fine < 0.045 => [222, 84, 156],
                        _ => lift(mix([92, 134, 66], [176, 172, 96], n * 1.5 - 0.35), if hash(px, py / 3, salt + 2) < 0.3 { 16 } else { (lit * 8.0) as i16 }),
                    };
                    s.dot(px, py, c);
                    continue;
                }
            }
            if up > r.tall || hole(u, up) && (up > 0.0 || feet.iter().all(|f| (u - f.0).abs() > f.1)) {
                // Through the arch, the inner side of its far leg, in shade.
                if up <= r.tall && hole(u, up) && !hole(u + 1.1, up) && up > -front(u) - 0.2 {
                    s.dot(px, py, rock_colour(gold, 0.6 + grain * 1.2).map(|v| v as u8));
                }
                continue;
            }
            let hw = half(t, side);
            if up < 0.0 && -up > front(u) || up >= 0.0 && x.abs() > hw {
                continue;
            }
            let across = (x / hw.max(0.3)).clamp(-1.0, 1.0);
            let flute = fbm(u * 1.1 + own + fbm(u * 0.4, up * 0.3, 407) * 1.4, up * 0.12, 408) - fbm((u + 0.35) * 1.1 + own + fbm(u * 0.4, up * 0.3, 407) * 1.4, up * 0.12, 408);
            let ledge = (up * 0.7 + fbm(u * 0.22 + own, 2.0, 409) * 2.4).rem_euclid(1.0);
            let mut light = 2.9 - across * 1.45 - (across - 0.55).max(0.0) * 1.6 - flute * 9.0 + (fbm(u * 0.4, up * 0.9 + own, 410) - 0.5) * 2.6 + (grain - 0.5) * 0.8;
            light += if ledge < 0.12 { -1.2 } else if ledge < 0.26 { 0.7 } else { 0.0 };
            let c = rock_colour(gold, light).map(|v| v as u8);
            let wet = up + front(u);
            let c = if wet < 0.55 + grain * 0.35 {
                if fine < 0.25 { [50, 66, 46] } else { [36, 40, 42] }
            } else if wet < 1.1 + grain * 0.3 {
                mix(rock_colour(gold, light - 1.2).map(|v| v as u8), [92, 92, 84], 0.5)
            } else if r.sort == RockSort::Roost && fbm(u * 1.8 + own, up * 0.1, 411) + (t - 0.75) * 0.7 > 0.5 {
                mix(c, [236, 234, 224], 0.74)
            } else if matches!(r.sort, RockSort::Stack | RockSort::Arch) && r.tall - cap * (1.0 - (x / half(1.0, side).max(0.1)).powi(2)).max(0.0).sqrt() - up < 0.35 + grain * 0.6 {
                // Turf hanging over its edge.
                if fine < 0.4 { [150, 168, 84] } else { [104, 134, 66] }
            } else if r.sort != RockSort::Shelf && fbm(u * 0.8 + own, up * 0.8, 412) > 0.63 && ledge < 0.5 {
                [96, 122, 70]
            } else {
                c
            };
            s.dot(px, py, c);
        }
    }
    // Darker round its edge, so it stands out from the water behind.
    let rim: Vec<(i32, i32, Rgb)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter_map(|(x, y)| s.get(x, y).map(|c| (x, y, c)))
        .filter(|&(x, y, _)| [(1, 0), (-1, 0), (0, -1)].iter().any(|d| s.get(x + d.0, y + d.1).is_none()))
        .collect();
    for (x, y, c) in rim {
        s.dot(x, y, mix(c, [30, 28, 34], 0.62));
    }
    if r.sort == RockSort::Roost {
        // Cormorants drying their wings, and murres in rows.
        let top = h as f32 - below - r.tall * T;
        for k in 0..(r.rx * 2.2) as i32 {
            let x = w as f32 * 0.5 + lean * T + (hash(k, 5, salt) - 0.5) * r.rx * 1.05 * T;
            let y = top + (hash(k, 6, salt) - 0.4) * cap * T * 0.9;
            let (x, y) = (x as i32, y as i32);
            rect(&mut s, x, y - 5, 2, 5, [34, 34, 44]);
            rect(&mut s, x + 1, y - 7, 2, 2, [34, 34, 44]);
            s.dot(x + 3, y - 6, ORANGE);
            if k % 3 == 0 {
                rect(&mut s, x - 3, y - 5, 8, 1, [34, 34, 44]);
                rect(&mut s, x - 3, y - 4, 1, 2, [34, 34, 44]);
                rect(&mut s, x + 4, y - 4, 1, 2, [34, 34, 44]);
            } else {
                rect(&mut s, x + 1, y - 4, 1, 3, WHITE);
            }
        }
    }
    (s, below)
}

// ---------------------------------------------------------------------------
// What stands about
// ---------------------------------------------------------------------------

/// The light on the point: a white tower, a red band, a black gallery and the lantern on top.
fn draw_lighthouse() -> Sheet {
    let mut s = Sheet::new(92, 186);
    let mid = 46.0;
    shade(&mut s, 58.0, 178.0, 32.0, 6.0, [58, 82, 50]);
    // Its plinth.
    s.part(|l| {
        rect(l, 20, 168, 52, 12, [150, 142, 132]);
        rect(l, 17, 175, 58, 7, [128, 120, 114]);
    });
    for x in (20..72).step_by(9) {
        rect(&mut s, x, 169, 1, 6, [112, 104, 100]);
    }
    // The tower, round and tapering.
    let wide = |y: f32| 12.5 + (y - 58.0) / 110.0 * 8.5;
    let mut l = Sheet::new(92, 186);
    for y in 58..170 {
        let half = wide(y as f32);
        for x in 0..92 {
            let u = (x as f32 + 0.5 - mid) / half;
            if u.abs() > 1.0 {
                continue;
            }
            let base: Rgb = if (92..116).contains(&y) { [204, 58, 50] } else { [246, 242, 230] };
            // Lit from the upper left; dark round the right.
            let dim = (u + 0.38).max(0.0).powf(1.5) * 78.0 + (-0.5 - u).max(0.0) * 60.0;
            let run = fbm(x as f32 * 0.5, y as f32 * 0.03, 420);
            let mut c = lift(base, -(dim as i16));
            if run > 0.62 && hash(x, y / 4, 421) < 0.5 {
                c = mix(c, [150, 122, 92], 0.22);
            }
            // Courses of brick, just showing.
            if y % 7 == 0 && hash(x / 4, y, 422) < 0.6 {
                c = lift(c, -11);
            }
            l.dot(x, y, c);
        }
    }
    edged(&mut l, OUTLINE);
    for y in 0..186 {
        for x in 0..92 {
            if let Some(c) = l.get(x, y) {
                s.dot(x, y, c);
            }
        }
    }
    for y in [76, 128] {
        s.part(|l| rect(l, 43, y, 6, 10, [92, 104, 118]));
        rect(&mut s, 44, y + 1, 2, 3, [170, 200, 210]);
        rect(&mut s, 42, y + 11, 8, 1, [176, 170, 160]);
    }
    // The door, and two steps up to it.
    s.part(|l| {
        l.blob(46.0, 152.0, 6.0, 5.0, [52, 92, 88]);
        rect(l, 40, 152, 12, 19, [52, 92, 88]);
    });
    rect(&mut s, 45, 152, 1, 18, [36, 66, 66]);
    s.dot(49, 162, YELLOW);
    s.part(|l| rect(l, 36, 171, 20, 4, [170, 162, 150]));
    // The gallery and its rail.
    s.part(|l| {
        rect(l, 28, 55, 36, 4, IRON);
        rect(l, 32, 59, 28, 3, [44, 46, 56]);
    });
    // The lantern, the great lens alight inside.
    s.part(|l| rect(l, 36, 29, 20, 26, [252, 226, 140]));
    rect(&mut s, 41, 33, 10, 18, [255, 248, 214]);
    s.blob(46.0, 42.0, 3.4, 6.0, [255, 255, 250]);
    for x in [36, 42, 49, 55] {
        rect(&mut s, x, 29, 1, 26, IRON);
    }
    rect(&mut s, 36, 41, 20, 1, IRON);
    for x in (28..=64).step_by(6) {
        rect(&mut s, x.min(63), 44, 1, 12, IRON);
    }
    rect(&mut s, 28, 44, 36, 1, IRON);
    rect(&mut s, 28, 49, 36, 1, IRON);
    // The roof.
    s.part(|l| {
        for k in 0..14 {
            let half = 13.0 * (1.0 - (k as f32 / 14.5).powi(2)).sqrt();
            rect(l, (mid - half) as i32, 28 - k, (half * 2.0) as i32, 1, if k < 2 { RED_DK } else { RED });
        }
        l.blob(46.0, 13.0, 3.2, 3.2, RED_DK);
    });
    for k in 0..9 {
        s.dot(38 + k / 3, 25 - k, lift(RED, 48));
    }
    rect(&mut s, 45, 2, 1, 9, IRON);
    s
}

/// A Monterey cypress, combed over by the wind.
fn draw_cypress(k: u8) -> Sheet {
    let mut s = Sheet::new(104, 78);
    let tall = [0.0f32, 8.0, -4.0][k as usize % 3];
    let bark: Rgb = [116, 100, 88];
    shade(&mut s, 44.0, 73.0, 30.0, 4.0, [62, 88, 50]);
    s.part(|l| {
        l.limb(&[v(27.0, 74.0), v(28.0, 62.0), v(36.0, 50.0), v(50.0, 40.0 - tall * 0.4), v(68.0, 33.0 - tall * 0.5)], 4.6, 1.6, bark);
        l.limb(&[v(22.0, 75.0), v(27.0, 69.0)], 1.6, 2.6, bark);
        l.limb(&[v(34.0, 75.0), v(29.0, 68.0)], 1.4, 2.4, bark);
        l.limb(&[v(32.0, 55.0), v(28.0, 44.0), v(36.0, 34.0)], 2.4, 1.2, bark);
        l.limb(&[v(42.0, 46.0), v(60.0, 46.0), v(78.0, 42.0)], 1.9, 1.0, bark);
    });
    for y in (46..72).step_by(3) {
        let x = 28 + ((66 - y).max(0) as f32 * 0.42) as i32;
        s.dot(x, y, [82, 70, 64]);
        s.dot(x + 1, y + 1, [82, 70, 64]);
    }
    if k == 2 {
        // One dead spar, silver.
        s.part(|l| l.limb(&[v(30.0, 56.0), v(20.0, 44.0), v(17.0, 32.0)], 1.5, 0.6, BLEACHED));
    }
    // Flat plates of green, streaming off downwind, the lowest first.
    const TONES: [Rgb; 4] = [[34, 60, 50], [50, 84, 58], [76, 112, 66], [116, 146, 82]];
    let up = 28.0 - tall * 0.7;
    foliage(&mut s, &[(70.0, 45.0, 17.0, 4.6), (84.0, 42.0, 12.0, 3.6), (58.0, 48.0, 9.0, 3.4)], TONES, 430 + k as u32);
    foliage(&mut s, &[(36.0, up + 9.0, 15.0, 6.0), (52.0, up + 7.0, 18.0, 6.4), (72.0, up + 6.0, 18.0, 5.4), (88.0, up + 5.0, 12.0, 3.8), (97.0, up + 4.0, 5.0, 2.0)], TONES, 440 + k as u32);
    foliage(&mut s, &[(40.0, up - 1.0, 13.0, 5.6), (56.0, up - 3.0, 17.0, 6.0), (74.0, up - 2.0, 14.0, 4.4), (87.0, up - 1.0, 8.0, 2.8)], TONES, 450 + k as u32);
    s
}

fn draw_juniper(k: u8) -> Sheet {
    let mut s = Sheet::new(48, 34);
    const TONES: [Rgb; 4] = [[44, 72, 66], [64, 100, 84], [92, 128, 100], [134, 162, 124]];
    shade(&mut s, 25.0, 30.0, 20.0, 3.0, [82, 104, 60]);
    s.part(|l| {
        l.limb(&[v(20.0, 31.0), v(23.0, 24.0), v(30.0, 18.0)], 1.8, 1.0, WOOD_DK);
        l.limb(&[v(21.0, 30.0), v(14.0, 23.0)], 1.2, 0.8, WOOD_DK);
    });
    let clumps: &[(f32, f32, f32, f32)] = match k {
        0 => &[(14.0, 22.0, 9.0, 5.6), (34.0, 22.0, 10.0, 5.4), (24.0, 17.0, 13.0, 8.0)],
        1 => &[(12.0, 25.0, 9.0, 4.0), (26.0, 23.0, 15.0, 5.4), (38.0, 25.0, 7.0, 3.6)],
        _ => &[(16.0, 23.0, 8.0, 5.0), (25.0, 20.0, 9.0, 6.0), (30.0, 12.0, 8.0, 7.0), (36.0, 21.0, 8.0, 5.0)],
    };
    foliage(&mut s, clumps, TONES, 460 + k as u32);
    for i in 0..9 {
        let (x, y) = (6 + (hash(i, k as i32, 461) * 36.0) as i32, 10 + (hash(i, k as i32, 462) * 18.0) as i32);
        if s.get(x, y).is_some_and(|c| c != OUTLINE) {
            s.dot(x, y, [94, 108, 158]);
        }
    }
    s
}

fn draw_apple_tree(k: u8) -> Sheet {
    let mut s = Sheet::new(62, 66);
    let bark: Rgb = [122, 102, 86];
    shade(&mut s, 33.0, 61.0, 22.0, 4.0, [70, 100, 52]);
    s.part(|l| {
        l.limb(&[v(30.0, 63.0), v(31.0, 52.0), v(28.0, 42.0)], 3.8, 2.6, bark);
        l.limb(&[v(29.0, 46.0), v(18.0, 36.0), v(11.0, 27.0)], 2.2, 1.0, bark);
        l.limb(&[v(30.0, 46.0), v(42.0, 36.0), v(50.0, 27.0)], 2.2, 1.0, bark);
        l.limb(&[v(29.0, 44.0), v(32.0, 26.0)], 1.9, 1.0, bark);
    });
    rect(&mut s, 30, 50, 1, 9, [88, 72, 62]);
    // Lichen on the old bark.
    for i in 0..6 {
        s.dot(28 + i % 4, 46 + i * 2, [164, 174, 140]);
    }
    const TONES: [Rgb; 4] = [[52, 84, 46], [76, 116, 54], [108, 148, 64], [156, 184, 88]];
    let clumps: &[(f32, f32, f32, f32)] = match k {
        0 => &[(14.0, 32.0, 11.0, 9.0), (47.0, 32.0, 12.0, 9.0), (31.0, 34.0, 14.0, 9.0), (21.0, 19.0, 13.0, 10.0), (41.0, 18.0, 13.0, 10.0), (31.0, 13.0, 13.0, 9.0)],
        1 => &[(13.0, 30.0, 9.0, 7.0), (47.0, 28.0, 11.0, 8.0), (30.0, 20.0, 12.0, 9.0), (38.0, 36.0, 9.0, 6.0)],
        _ => &[(16.0, 28.0, 12.0, 10.0), (45.0, 31.0, 12.0, 9.0), (32.0, 18.0, 15.0, 12.0), (30.0, 35.0, 12.0, 7.0)],
    };
    foliage(&mut s, clumps, TONES, 470 + k as u32);
    let mut n = 0;
    for i in 0..60 {
        let (x, y) = (5 + (hash(i, k as i32, 471) * 52.0) as i32, 10 + (hash(i, k as i32, 472) * 32.0) as i32);
        if n < 15 && (0..3).all(|d| s.get(x + d, y + d).is_some_and(|c| c != OUTLINE && c != RED)) {
            rect(&mut s, x, y, 3, 3, RED);
            s.dot(x, y, [240, 128, 96]);
            rect(&mut s, x + 1, y + 2, 2, 1, RED_DK);
            s.dot(x + 1, y - 1, WOOD_DK);
            n += 1;
        }
    }
    // Windfalls.
    for (x, y) in [(16, 61), (42, 62), (49, 59)].into_iter().take(1 + k as usize) {
        rect(&mut s, x, y, 3, 2, RED);
        s.dot(x, y, [240, 128, 96]);
    }
    s
}

/// Blades from one root, bending over as they go: how many, how far they splay, how tall.
pub(crate) fn tuft(s: &mut Sheet, cx: f32, foot: f32, n: i32, splay: f32, tall: f32, tones: &[Rgb], salt: u32) {
    for i in 0..n {
        let r = |k: i32| hash(i, k, salt);
        let to = (r(1) - 0.45) * 2.0 * splay;
        let up = tall * (0.5 + r(2) * 0.5) * (1.0 - (to / splay).abs() * 0.3);
        let c = tones[(r(3) * tones.len() as f32) as usize % tones.len()];
        let (a, b, d) = (v(cx + to * 0.16, foot), v(cx + to * 0.3, foot - up * 0.8), v(cx + to, foot - up));
        let mut last = a;
        for k in 1..=6 {
            let t = k as f32 / 6.0;
            let p = a.lerp(b, t).lerp(b.lerp(d, t), t);
            line(s, last, p, if k < 3 { lift(c, -22) } else { c });
            last = p;
        }
    }
}

pub(crate) fn draw_small_plant(thing: CoastThing) -> Sheet {
    match thing {
        CoastThing::Dunegrass(k) => {
            let mut s = Sheet::new(30, 24);
            shade(&mut s, 15.0, 21.0, 9.0, 2.0, [176, 152, 108]);
            tuft(&mut s, 14.0, 21.5, 26 + k as i32 * 5, 13.0, 19.0, &[[142, 152, 84], [178, 178, 104], [204, 194, 128], [112, 130, 74]], 480 + k as u32);
            // Seed heads.
            for i in 0..3 + k as i32 {
                let x = 5.0 + hash(i, k as i32, 481) * 19.0;
                line(&mut s, v(14.0, 18.0), v(x, 6.0), [184, 172, 112]);
                line(&mut s, v(x, 6.0), v(x + 1.0, 1.5 + hash(i, 3, 481) * 2.0), [236, 218, 162]);
            }
            s
        }
        CoastThing::Reeds(k) => {
            let mut s = Sheet::new(26, 40);
            tuft(&mut s, 13.0, 37.0, 26, 11.0, 32.0, &[[84, 122, 62], [116, 150, 74], [150, 170, 92], [70, 100, 58]], 490 + k as u32);
            for i in 0..3 + k as i32 % 2 {
                let (x, y) = (4 + i * 6 + (hash(i, k as i32, 491) * 4.0) as i32, 6 + (hash(i, k as i32, 492) * 9.0) as i32);
                line(&mut s, v(13.0, 36.0), v(x as f32 + 0.5, y as f32 + 6.0), [140, 148, 84]);
                rect(&mut s, x, y, 2, 7, [122, 76, 46]);
                rect(&mut s, x, y, 1, 6, [158, 104, 62]);
                rect(&mut s, x, y - 3, 1, 3, [186, 160, 100]);
            }
            s
        }
        CoastThing::Fern(k) => {
            let mut s = Sheet::new(38, 26);
            shade(&mut s, 19.0, 23.0, 12.0, 2.0, [70, 62, 48]);
            let n = 7 + k as i32;
            for i in 0..n {
                let a = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                let tip = v(19.0 + a * 17.0, 8.0 + a.abs() * 9.0 - hash(i, k as i32, 495) * 5.0);
                let top = v(19.0 + a * 8.0, tip.y - 1.5);
                let c: Rgb = if i % 3 == 0 { [98, 158, 78] } else if i % 3 == 1 { [66, 124, 62] } else { [46, 94, 54] };
                // A frond: a spine with leaflets either side.
                for t in 0..14 {
                    let t = t as f32 / 13.0;
                    let p = v(19.0, 23.0).lerp(top, t).lerp(top.lerp(tip, t), t);
                    let wide = 2.6 * (1.0 - t * 0.8);
                    s.limb(&[p + v(-wide * 0.4, wide * 0.6), p + v(wide * 0.4, -wide * 0.6)], 0.5, 0.4, c);
                    s.dot(p.x as i32, p.y as i32, lift(c, 26));
                }
            }
            s
        }
        CoastThing::Poppies(k) => {
            let mut s = Sheet::new(34, 24);
            tuft(&mut s, 12.0, 21.0, 9, 9.0, 10.0, &[[92, 130, 82], [120, 152, 94]], 500 + k as u32);
            tuft(&mut s, 23.0, 21.5, 9, 8.0, 10.0, &[[92, 130, 82], [120, 152, 94]], 510 + k as u32);
            for i in 0..11 {
                let (x, y) = (3 + (hash(i, k as i32, 501) * 27.0) as i32, 4 + (hash(i, k as i32, 502) * 12.0) as i32);
                if k == 0 || k == 2 && i % 2 == 0 {
                    // Poppies: open cups.
                    rect(&mut s, x, y, 4, 2, ORANGE);
                    rect(&mut s, x + 1, y + 2, 2, 1, [206, 100, 36]);
                    s.dot(x, y - 1, [250, 176, 74]);
                    s.dot(x + 3, y - 1, [250, 176, 74]);
                    rect(&mut s, x + 1, y + 3, 1, 3, [104, 142, 84]);
                } else {
                    // Lupin: spikes of blue and violet.
                    for j in 0..7 {
                        let c: Rgb = if j < 2 { [196, 176, 232] } else if (i + j) % 2 == 0 { [112, 96, 196] } else { [146, 124, 216] };
                        rect(&mut s, x + (j % 2), y - 2 + j, if j < 2 { 1 } else { 2 }, 1, c);
                    }
                    rect(&mut s, x + 1, y + 5, 1, 4, [104, 142, 84]);
                }
            }
            s
        }
        _ => {
            // Kelp: a raft of it on the water, blades trailing off the floats.
            let k = if let CoastThing::Kelp(k) = thing { k as u32 } else { 0 };
            let mut s = Sheet::new(132, 48);
            for i in 0..34 {
                let r = |n: i32| hash(i, n, 520 + k);
                let (a, d) = (r(1) * std::f32::consts::TAU, r(2).sqrt());
                let p = v(62.0 + a.cos() * d * 48.0, 24.0 + a.sin() * d * 17.0);
                let c: Rgb = [[108, 92, 44], [138, 116, 52], [82, 78, 42], [164, 140, 68]][i as usize % 4];
                let to = p + v(9.0 + r(3) * 11.0, (r(4) - 0.5) * 9.0);
                s.limb(&[p, p.lerp(to, 0.5) + v(0.0, (r(5) - 0.5) * 5.0), to], 1.5, 0.4, c);
                s.blob(p.x, p.y, 1.8, 1.6, lift(c, 24));
                s.dot(p.x as i32, p.y as i32 - 1, [226, 206, 130]);
            }
            s
        }
    }
}

/// Everything but the rocks and the animals.
pub(crate) fn draw_thing(thing: CoastThing) -> Sheet {
    match thing {
        CoastThing::Lighthouse => draw_lighthouse(),
        CoastThing::Cypress(k) => draw_cypress(k),
        CoastThing::Juniper(k) => draw_juniper(k),
        CoastThing::AppleTree(k) => draw_apple_tree(k),
        CoastThing::Dunegrass(_) | CoastThing::Reeds(_) | CoastThing::Fern(_) | CoastThing::Poppies(_) | CoastThing::Kelp(_) => draw_small_plant(thing),
        _ => draw_made(thing),
    }
}

/// What people have made, or the sea has left.
fn draw_made(thing: CoastThing) -> Sheet {
    match thing {
        CoastThing::FogHorn => {
            let mut s = Sheet::new(52, 40);
            shade(&mut s, 28.0, 36.0, 20.0, 3.0, [62, 88, 50]);
            s.part(|l| rect(l, 8, 14, 26, 22, [236, 230, 214]));
            for y in (17..36).step_by(4) {
                rect(&mut s, 8, y, 26, 1, [206, 198, 182]);
            }
            s.part(|l| {
                for k in 0..7 {
                    rect(l, 5 + k, 14 - k, 32 - k * 2, 1, RED);
                }
            });
            s.part(|l| rect(l, 12, 22, 8, 14, TEAL));
            // Two trumpets, pointed out to sea.
            for y in [17.0f32, 27.0] {
                s.part(|l| {
                    l.limb(&[v(31.0, y), v(42.0, y + 1.0)], 1.8, 4.4, RED);
                    l.blob(44.5, y + 1.0, 3.0, 5.2, RED_DK);
                });
                s.blob(45.0, y + 1.0, 1.9, 3.8, VOID);
            }
            worn(&mut s, 5.0, 530);
            s
        }
        CoastThing::Anchor => {
            let mut s = Sheet::new(40, 46);
            shade(&mut s, 21.0, 42.0, 18.0, 3.0, [62, 88, 50]);
            s.part(|l| rect(l, 6, 37, 28, 7, [150, 142, 132]));
            s.part(|l| {
                l.limb(&[v(20.0, 9.0), v(20.0, 34.0)], 1.9, 2.3, RUST);
                l.limb(&[v(11.0, 13.0), v(29.0, 13.0)], 1.5, 1.5, RUST);
                l.limb(&[v(5.0, 24.0), v(9.0, 32.0), v(20.0, 36.0), v(31.0, 32.0), v(35.0, 24.0)], 1.6, 1.6, RUST);
                l.limb(&[v(5.0, 22.0), v(2.5, 27.0)], 1.2, 1.8, RUST);
                l.limb(&[v(35.0, 22.0), v(37.5, 27.0)], 1.2, 1.8, RUST);
            });
            s.part(|l| {
                l.blob(20.0, 5.5, 3.9, 3.9, RUST);
            });
            s.blob(20.0, 5.5, 1.7, 1.7, [118, 158, 84]);
            // A few links of its chain.
            for (x, y) in [(23, 7), (26, 9), (28, 12), (29, 15), (29, 18)] {
                rect(&mut s, x, y, 3, 2, [96, 92, 96]);
                s.dot(x + 1, y, [150, 146, 150]);
            }
            worn(&mut s, 12.0, 531);
            s
        }
        CoastThing::Flag => draw_flag(0),
        CoastThing::Ladder => {
            let mut s = Sheet::new(26, 52);
            s.part(|l| l.limb(&[v(13.0, 4.0), v(22.0, 48.0)], 0.9, 0.9, WOOD_DK));
            s.part(|l| {
                l.limb(&[v(12.0, 3.0), v(3.0, 49.0)], 1.1, 1.3, WOOD);
                l.limb(&[v(14.0, 3.0), v(18.0, 49.0)], 1.1, 1.3, WOOD);
                for k in 0..7 {
                    let t = 0.12 + k as f32 * 0.13;
                    l.limb(&[v(12.0 - 9.0 * t, 3.0 + 46.0 * t), v(14.0 + 4.0 * t, 3.0 + 46.0 * t)], 0.8, 0.8, lift(WOOD, 18));
                }
            });
            s
        }
        CoastThing::AppleCrates => {
            let mut s = Sheet::new(48, 38);
            shade(&mut s, 25.0, 34.0, 22.0, 3.0, [70, 100, 52]);
            for (x, y, full) in [(4, 20, true), (24, 20, true), (13, 5, false)] {
                s.part(|l| rect(l, x, y, 20, 14, [178, 136, 88]));
                for k in 1..3 {
                    rect(&mut s, x, y + k * 5 - 1, 20, 1, [110, 80, 54]);
                }
                rect(&mut s, x + 1, y, 2, 14, [146, 108, 70]);
                rect(&mut s, x + 17, y, 2, 14, [146, 108, 70]);
                for k in 0..6 {
                    let c = if (k + x) % 4 == 0 && full { [168, 184, 74] } else { RED };
                    let (ax, ay) = (x + 1 + k * 3, y - 2 - (k % 2));
                    s.part(|l| rect(l, ax, ay, 3, 3, c));
                    s.dot(ax, ay, lift(c, 56));
                }
            }
            s
        }
        CoastThing::CrabPots => {
            let mut s = Sheet::new(52, 38);
            for (x, y) in [(3, 19), (27, 19), (15, 5)] {
                s.part(|l| {
                    rect(l, x, y + 3, 22, 11, [92, 84, 74]);
                    l.blob(x as f32 + 11.0, y as f32 + 3.5, 11.0, 3.4, [116, 106, 92]);
                });
                // Netting.
                for i in 0..22 {
                    for j in 2..14 {
                        if (i + j) % 4 == 0 || (i - j + 16) % 4 == 0 {
                            s.dot(x + i, y + j, [168, 158, 134]);
                        }
                    }
                }
                rect(&mut s, x, y + 13, 22, 1, [70, 62, 56]);
                rect(&mut s, x + 8, y + 6, 6, 4, VOID);
            }
            // Floats and a coil of line.
            for (x, y, c) in [(8.0f32, 33.0f32, ORANGE), (40.0, 6.0, WHITE), (45.0, 11.0, ORANGE)] {
                s.part(|l| {
                    l.blob(x, y, 3.6, 2.8, c);
                    l.limb(&[v(x - 1.0, y - 2.0), v(x + 1.0, y + 2.0)], 0.7, 0.7, if c == WHITE { RED } else { WHITE });
                });
            }
            s.part(|l| l.blob(5.0, 14.0, 4.6, 2.9, [212, 186, 116]));
            s.blob(5.0, 13.8, 2.0, 1.1, [122, 100, 62]);
            s
        }
        CoastThing::Boat(k) => draw_boat(k),
        CoastThing::BaitShack => {
            let mut s = Sheet::new(70, 66);
            s.part(|l| rect(l, 6, 24, 58, 38, [116, 158, 164]));
            for x in (9..64).step_by(5) {
                rect(&mut s, x, 24, 1, 38, [90, 130, 140]);
            }
            // Tin roof.
            s.part(|l| {
                for k in 0..13 {
                    rect(l, 2 + k / 3, 23 - k, 66 - k / 3 * 2, 1, [150, 152, 156]);
                }
            });
            for x in (6..66).step_by(4) {
                rect(&mut s, x, 12, 1, 11, [118, 120, 128]);
            }
            for (x, y) in [(14, 18), (31, 14), (50, 19), (44, 15)] {
                rect(&mut s, x, y, 3, 2, RUST);
            }
            // Its hatch, shut, with a shelf below; and a door.
            s.part(|l| rect(l, 11, 32, 26, 15, [214, 196, 152]));
            for x in (13..36).step_by(4) {
                rect(&mut s, x, 33, 1, 13, [178, 158, 118]);
            }
            s.part(|l| rect(l, 8, 47, 32, 3, WOOD));
            s.part(|l| rect(l, 45, 34, 13, 28, NAVY));
            rect(&mut s, 47, 37, 9, 9, GLASS);
            s.dot(55, 50, YELLOW);
            // The sign, and a fish on it.
            s.part(|l| rect(l, 13, 1, 42, 12, CREAM));
            words(&mut s, 28, 4, "BAIT", RED, 1);
            s.blob(45.0, 7.0, 4.5, 2.4, TEAL);
            for d in 0..3 {
                rect(&mut s, 49 + d, 7 - d, 1, d * 2 + 1, TEAL);
            }
            s.dot(42, 6, VOID);
            // Stovepipe, and a ring for throwing.
            s.part(|l| rect(l, 58, 3, 4, 13, IRON));
            s.part(|l| rect(l, 56, 1, 8, 3, IRON));
            s.part(|l| l.blob(41.0, 56.0, 4.6, 4.6, WHITE));
            s.blob(41.0, 56.0, 2.0, 2.0, [90, 130, 140]);
            for (x, y) in [(40, 51), (40, 59), (36, 55), (44, 55)] {
                rect(&mut s, x, y, 2, 2, RED);
            }
            worn(&mut s, 5.0, 533);
            s
        }
        CoastThing::Lamp => {
            let mut s = Sheet::new(18, 52);
            s.part(|l| rect(l, 8, 10, 3, 40, IRON));
            s.part(|l| rect(l, 6, 46, 7, 4, IRON));
            s.part(|l| rect(l, 5, 5, 9, 9, [255, 226, 142]));
            rect(&mut s, 7, 7, 5, 5, [255, 246, 212]);
            s.part(|l| {
                rect(l, 4, 3, 11, 2, IRON);
                rect(l, 7, 1, 5, 2, IRON);
            });
            s
        }
        CoastThing::Piling => {
            let mut s = Sheet::new(22, 44);
            s.part(|l| rect(l, 7, 16, 8, 26, GREY_WOOD));
            rect(&mut s, 9, 18, 1, 22, GREY_DK);
            rect(&mut s, 12, 20, 1, 18, GREY_DK);
            rect(&mut s, 7, 33, 8, 9, [70, 78, 58]);
            s.part(|l| rect(l, 6, 22, 10, 3, [212, 186, 116]));
            // Somebody's always sitting on it.
            gull_standing(&mut s, 11, 16, false);
            s
        }
        CoastThing::Surfboards => {
            let mut s = Sheet::new(66, 60);
            let boards: [(f32, f32, Rgb, Rgb); 4] =
                [(11.0, -2.0, [250, 206, 92], RED), (26.0, 1.5, [104, 192, 196], WHITE), (41.0, -1.0, [240, 122, 84], CREAM), (55.0, 2.5, [240, 240, 232], NAVY)];
            for (i, (x, lean, c, stripe)) in boards.into_iter().enumerate() {
                shade(&mut s, x + 4.0, 56.0, 8.0, 2.0, [176, 150, 108]);
                s.part(|l| {
                    for k in 0..50 {
                        let t = k as f32 / 50.0;
                        let half = 6.0 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.5);
                        let mid = x + lean * (1.0 - t);
                        for px in (mid - half) as i32..=(mid + half) as i32 {
                            let on = if i % 2 == 0 { (k - 14) as u32 % 40 < 6 } else { (px - mid as i32).abs() < 2 };
                            l.dot(px, 5 + k, if on { stripe } else { c });
                        }
                    }
                });
                // Stood in a little heap of sand.
                s.blob(x, 56.0, 7.5, 2.6, [226, 204, 158]);
                s.blob(x - 1.0, 55.2, 5.5, 1.6, [240, 222, 180]);
            }
            s
        }
        CoastThing::LifeguardTower => {
            let mut s = Sheet::new(86, 88);
            shade(&mut s, 46.0, 82.0, 34.0, 5.0, [182, 156, 112]);
            // Stilts and cross-braces.
            for (x, c) in [(18, WOOD_DK), (58, WOOD_DK), (13, WOOD), (62, WOOD)] {
                s.part(|l| rect(l, x, 50, 4, if c == WOOD { 34 } else { 28 }, c));
            }
            s.part(|l| l.limb(&[v(16.0, 80.0), v(63.0, 56.0)], 0.9, 0.9, WOOD));
            s.part(|l| l.limb(&[v(16.0, 56.0), v(63.0, 80.0)], 0.9, 0.9, WOOD));
            // The deck, and the ramp down to the sand.
            s.part(|l| rect(l, 5, 48, 70, 5, GREY_WOOD));
            s.part(|l| {
                for k in 0..30 {
                    rect(l, 54 + k, 52 + k, 3, 4, GREY_WOOD);
                }
            });
            // The hut, shuttered for the winter.
            s.part(|l| rect(l, 14, 18, 46, 30, [126, 188, 204]));
            for y in (21..48).step_by(4) {
                rect(&mut s, 14, y, 46, 1, [102, 162, 182]);
            }
            s.part(|l| rect(l, 19, 24, 16, 13, WHITE));
            for y in (26..36).step_by(3) {
                rect(&mut s, 20, y, 14, 1, [188, 200, 204]);
            }
            s.part(|l| rect(l, 44, 24, 11, 24, WHITE));
            s.dot(53, 37, IRON);
            s.part(|l| {
                for k in 0..9 {
                    rect(l, 8 + k, 18 - k, 58 - k * 2, 1, if k == 0 { RED_DK } else { RED });
                }
            });
            // Rail, flag and a rescue can.
            for x in (6..75).step_by(8) {
                rect(&mut s, x, 39, 1, 9, [216, 220, 216]);
            }
            rect(&mut s, 5, 39, 9, 1, [216, 220, 216]);
            rect(&mut s, 60, 39, 15, 1, [216, 220, 216]);
            rect(&mut s, 64, 2, 1, 16, IRON);
            s.part(|l| rect(l, 65, 2, 13, 8, YELLOW));
            s.part(|l| l.limb(&[v(67.0, 42.0), v(67.0, 47.0)], 2.2, 1.6, RED));
            worn(&mut s, 4.0, 534);
            s
        }
        CoastThing::Net => {
            let mut s = Sheet::new(104, 40);
            for x in [4, 97] {
                shade(&mut s, x as f32 + 2.0, 37.0, 6.0, 1.6, [176, 150, 108]);
                s.part(|l| rect(l, x, 4, 3, 34, WOOD));
            }
            for x in 7..97 {
                let sag = ((x as f32 - 52.0) / 45.0).powi(2) * -3.0 + 3.0;
                let y0 = 6 + sag as i32;
                rect(&mut s, x, y0, 1, 2, WHITE);
                for y in y0 + 2..y0 + 14 {
                    if x % 4 == 0 || (y - y0) % 4 == 0 {
                        s.dot(x, y, [226, 222, 208]);
                    }
                }
                s.dot(x, y0 + 14, WHITE);
            }
            // The ball, where it stopped.
            s.part(|l| l.blob(74.0, 35.0, 3.4, 3.4, WHITE));
            line(&mut s, v(72.0, 33.0), v(76.0, 37.0), [118, 156, 190]);
            s.dot(75, 33, YELLOW);
            s
        }
        CoastThing::Camper => {
            let mut s = Sheet::new(92, 62);
            shade(&mut s, 48.0, 56.0, 42.0, 5.0, [66, 94, 50]);
            // A long rounded box: cream over orange.
            s.part(|l| {
                rect(l, 7, 24, 76, 28, [226, 128, 70]);
                l.blob(11.0, 40.0, 6.0, 12.0, [226, 128, 70]);
                l.blob(80.0, 38.0, 6.5, 14.0, [226, 128, 70]);
            });
            s.part(|l| {
                rect(l, 12, 14, 64, 17, CREAM);
                l.blob(14.0, 23.0, 7.0, 8.6, CREAM);
                l.blob(74.0, 24.0, 8.0, 9.4, CREAM);
            });
            for (x, w) in [(12, 14), (29, 14), (46, 14), (63, 15)] {
                s.part(|l| rect(l, x, 18, w, 10, GLASS));
                line(&mut s, v(x as f32 + 2.0, 26.0), v(x as f32 + 7.0, 19.0), [150, 184, 196]);
            }
            // Curtains.
            for x in [30, 39, 47, 56] {
                rect(&mut s, x, 19, 3, 8, [240, 216, 150]);
            }
            rect(&mut s, 8, 33, 75, 1, CREAM);
            rect(&mut s, 43, 30, 1, 20, [170, 88, 48]);
            rect(&mut s, 61, 30, 1, 20, [170, 88, 48]);
            rect(&mut s, 58, 36, 3, 1, [230, 230, 226]);
            s.part(|l| rect(l, 82, 38, 4, 5, [255, 238, 170]));
            s.part(|l| rect(l, 6, 40, 3, 5, RED_DK));
            s.part(|l| rect(l, 3, 48, 84, 4, [206, 204, 198]));
            for x in [22.0f32, 68.0] {
                s.part(|l| l.blob(x, 51.0, 7.4, 7.4, [44, 42, 48]));
                s.blob(x, 51.0, 3.8, 3.8, [214, 212, 206]);
                s.blob(x, 51.0, 1.4, 1.4, [130, 128, 128]);
            }
            // Boards on the roof rack.
            s.part(|l| rect(l, 18, 11, 48, 2, IRON));
            s.part(|l| l.limb(&[v(13.0, 9.0), v(73.0, 9.0)], 1.7, 1.2, [104, 192, 196]));
            s.part(|l| l.limb(&[v(17.0, 5.6), v(69.0, 5.6)], 1.6, 1.1, [250, 206, 92]));
            worn(&mut s, 4.0, 535);
            s
        }
        CoastThing::FireRing => {
            let mut s = Sheet::new(64, 30);
            // Logs to sit on.
            s.part(|l| l.limb(&[v(5.0, 17.0), v(14.0, 25.0)], 2.8, 2.6, BLEACHED));
            s.part(|l| l.limb(&[v(58.0, 15.0), v(51.0, 25.0)], 2.8, 2.4, BLEACHED));
            s.blob(32.0, 18.0, 12.0, 6.0, [84, 74, 70]);
            for k in 0..14 {
                let (x, y) = (24.0 + hash(k, 1, 536) * 16.0, 15.0 + hash(k, 2, 536) * 6.0);
                s.dot(x as i32, y as i32, if k % 3 == 0 { [176, 170, 164] } else { [48, 42, 44] });
            }
            s.part(|l| l.limb(&[v(26.0, 20.0), v(37.0, 14.0)], 1.5, 1.2, [66, 50, 46]));
            s.part(|l| l.limb(&[v(38.0, 20.0), v(28.0, 14.0)], 1.5, 1.2, [78, 58, 50]));
            for k in 0..13 {
                let a = k as f32 / 13.0 * std::f32::consts::TAU;
                let (x, y) = (32.0 + a.cos() * 13.5, 18.0 + a.sin() * 7.2);
                let c = 130 + (hash(k, 3, 536) * 40.0) as u8;
                s.part(|l| l.blob(x, y, 3.0, 2.4, [c, c - 6, c - 14]));
            }
            s
        }
        CoastThing::Parasol(k) => {
            let (a, b): (Rgb, Rgb) = [(RED, WHITE), ([66, 146, 178], [246, 226, 150]), ([240, 176, 64], WHITE)][k as usize % 3];
            let mut s = Sheet::new(66, 58);
            shade(&mut s, 40.0, 50.0, 22.0, 5.0, [182, 156, 112]);
            // A towel spread out, a cooler, a pair of sandals.
            s.part(|l| {
                for y in 0..12 {
                    rect(l, 6 + y / 3, 41 + y, 26, 1, if y % 4 < 2 { b } else { a });
                }
            });
            s.part(|l| rect(l, 46, 43, 13, 9, if k == 1 { RED } else { TEAL }));
            s.part(|l| rect(l, 45, 40, 15, 4, WHITE));
            rect(&mut s, 38, 53, 2, 3, ORANGE);
            rect(&mut s, 41, 54, 2, 3, ORANGE);
            s.part(|l| l.limb(&[v(36.0, 10.0), v(40.0, 50.0)], 0.9, 0.9, [226, 220, 206]));
            s.part(|l| {
                for y in 0..15 {
                    let t = y as f32 / 14.0;
                    let half = 27.0 * (1.0 - (1.0 - t).powi(2)).sqrt();
                    for x in (34.0 - half) as i32..=(34.0 + half) as i32 {
                        let g = (x as f32 - 34.0) / half.max(1.0);
                        // Gores, narrowing round the sides.
                        let gore = (g.clamp(-1.0, 1.0).asin() / std::f32::consts::PI * 8.0 + 20.5) as i32;
                        l.dot(x, 5 + y + ((1.0 - g * g) * 3.0) as i32, if gore % 2 == 0 { a } else { b });
                    }
                }
            });
            s.part(|l| rect(l, 33, 3, 3, 4, WHITE));
            s
        }
        CoastThing::SandCastle => {
            let mut s = Sheet::new(48, 36);
            const SAND: Rgb = [222, 194, 142];
            shade(&mut s, 26.0, 32.0, 20.0, 3.0, [182, 156, 112]);
            s.part(|l| rect(l, 9, 19, 26, 13, SAND));
            for x in (9..35).step_by(5) {
                s.part(|l| rect(l, x, 16, 3, 4, SAND));
            }
            for (x, y) in [(5, 14), (32, 14), (18, 8)] {
                s.part(|l| rect(l, x, y, 8, 33 - y - if x == 18 { 8 } else { 0 }, lift(SAND, 10)));
                for k in [0, 3, 6] {
                    s.part(|l| rect(l, x + k, y - 2, 2, 3, lift(SAND, 10)));
                }
            }
            s.blob(22.0, 31.0, 3.4, 5.0, [138, 106, 74]);
            rect(&mut s, 22, 0, 1, 7, WOOD_DK);
            rect(&mut s, 23, 0, 6, 4, RED);
            // The bucket it was made with.
            s.part(|l| {
                for k in 0..8 {
                    rect(l, 41 - k / 4, 25 + k, 5 + k / 4 * 2 - 1, 1, TEAL);
                }
            });
            worn(&mut s, 8.0, 537);
            s
        }
        CoastThing::Driftwood(k) => {
            let mut s = Sheet::new(62, 28);
            shade(&mut s, 32.0, 24.0, 26.0, 2.6, [182, 156, 112]);
            if k == 0 {
                s.part(|l| {
                    l.limb(&[v(5.0, 21.0), v(26.0, 18.0), v(55.0, 20.0)], 3.4, 2.0, BLEACHED);
                    l.limb(&[v(22.0, 18.0), v(32.0, 9.0), v(34.0, 3.0)], 1.7, 0.7, BLEACHED);
                    l.limb(&[v(40.0, 19.0), v(50.0, 12.0)], 1.3, 0.6, BLEACHED);
                });
                line(&mut s, v(8.0, 21.0), v(50.0, 20.0), [160, 148, 132]);
            } else {
                s.part(|l| l.limb(&[v(8.0, 14.0), v(40.0, 22.0)], 2.4, 2.8, GREY_WOOD));
                s.part(|l| l.limb(&[v(12.0, 23.0), v(52.0, 15.0)], 2.6, 1.8, BLEACHED));
                s.part(|l| l.limb(&[v(44.0, 17.0), v(56.0, 8.0)], 1.2, 0.6, BLEACHED));
                line(&mut s, v(16.0, 22.0), v(46.0, 16.0), [160, 148, 132]);
            }
            worn(&mut s, 9.0, 538 + k as u32);
            s
        }
        CoastThing::BigLog => {
            let mut s = Sheet::new(120, 44);
            shade(&mut s, 58.0, 37.0, 54.0, 4.6, [182, 156, 112]);
            s.part(|l| l.limb(&[v(24.0, 26.0), v(112.0, 30.0)], 9.4, 6.0, BLEACHED));
            // Its roots, in the air at one end.
            for (x, y, r) in [(3.0f32, 9.0f32, 2.0f32), (13.0, 2.0, 1.9), (2.0, 24.0, 2.2), (6.0, 38.0, 2.0), (27.0, 6.0, 1.6)] {
                s.part(|l| l.limb(&[v(19.0, 25.0), v((19.0 + x) * 0.5 - 1.0, (25.0 + y) * 0.5 + 1.0), v(x, y)], r + 2.0, 0.7, BLEACHED));
            }
            s.part(|l| l.blob(19.0, 25.0, 8.0, 9.0, lift(BLEACHED, -14)));
            s.blob(19.0, 25.0, 4.0, 5.0, [150, 134, 114]);
            for k in 0..9 {
                let y = 19.0 + k as f32 * 2.2;
                let x0 = 30.0 + hash(k, 1, 539) * 22.0;
                line(&mut s, v(x0, y), v(x0 + 24.0 + hash(k, 2, 539) * 30.0, y + 1.6), if k % 2 == 0 { [168, 154, 136] } else { [226, 218, 202] });
            }
            s.part(|l| l.limb(&[v(78.0, 24.0), v(84.0, 13.0)], 1.8, 1.0, BLEACHED));
            worn(&mut s, 8.0, 540);
            s
        }
        CoastThing::Wreck => draw_wreck(),
        CoastThing::Bench => {
            let mut s = Sheet::new(44, 30);
            shade(&mut s, 23.0, 26.0, 19.0, 2.6, [66, 94, 50]);
            for x in [6, 35] {
                s.part(|l| rect(l, x, 6, 3, 21, IRON));
            }
            for y in [5, 10] {
                s.part(|l| rect(l, 3, y, 38, 4, WOOD));
            }
            s.part(|l| rect(l, 3, 17, 38, 4, lift(WOOD, 14)));
            rect(&mut s, 18, 11, 8, 2, [214, 178, 92]);
            worn(&mut s, 7.0, 541);
            s
        }
        CoastThing::TidePool(k) => {
            let mut s = Sheet::new(84, 46);
            let salt = 545 + k as u32 * 3;
            for y in 0..46 {
                for x in 0..84 {
                    let (dx, dy) = ((x as f32 - 42.0) / 39.0, (y as f32 - 25.0) / 18.0);
                    let n = fbm(x as f32 * 0.1, y as f32 * 0.14, salt);
                    let e = dx * dx + dy * dy + (n - 0.5) * 0.9;
                    if e > 1.0 {
                        continue;
                    }
                    let up = fbm(x as f32 * 0.13, (y + 2) as f32 * 0.17, salt + 1) - fbm(x as f32 * 0.13, y as f32 * 0.17, salt + 1);
                    let g = hash(x, y, salt + 2);
                    let pool = fbm(x as f32 * 0.075 + 4.0, y as f32 * 0.12, salt + 1);
                    let c = if pool > 0.56 && e < 0.72 {
                        // Clear water, deeper in the middle.
                        if pool < 0.585 { [168, 206, 196] } else if pool > 0.68 { [44, 104, 122] } else { [78, 152, 160] }
                    } else {
                        let l = 100.0 + up * 420.0 + (g - 0.5) * 18.0 - (e - 0.7).max(0.0) * 90.0;
                        let l = l.clamp(44.0, 156.0);
                        if g < 0.1 { [70, 78, 58] } else { [l as u8, (l * 0.95) as u8, (l * 0.93) as u8] }
                    };
                    s.dot(x, y, c);
                }
            }
            edged(&mut s, OUTLINE);
            // Who lives there.
            let mut lives = 0;
            for i in 0..90 {
                let (x, y) = (9 + (hash(i, 1, salt) * 64.0) as i32, 11 + (hash(i, 2, salt) * 26.0) as i32);
                let wet = s.get(x, y).is_some_and(|c| c[2] as i32 > c[0] as i32 + 30);
                if lives > 15 || s.get(x - 3, y - 3).is_none() || s.get(x + 3, y + 3).is_none() {
                    continue;
                }
                lives += 1;
                match (i % 4, wet) {
                    (0, _) => {
                        // A sea star.
                        let c: Rgb = [ORANGE, [150, 84, 168], [204, 72, 60]][i as usize / 4 % 3];
                        for (dx, dy) in [(0, -2), (0, -1), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (1, 1), (-2, 2), (2, 2)] {
                            s.dot(x + dx, y + dy, c);
                        }
                        s.dot(x, y, lift(c, 40));
                    }
                    (1, true) => {
                        // A green anemone, open.
                        for (dx, dy) in [(-1, -1), (1, -1), (-2, 0), (2, 0), (-1, 1), (1, 1), (0, -2), (0, 2)] {
                            s.dot(x + dx, y + dy, [140, 214, 148]);
                        }
                        rect(&mut s, x - 1, y, 3, 1, [72, 160, 112]);
                        s.dot(x, y - 1, [72, 160, 112]);
                    }
                    (2, true) => {
                        // An urchin.
                        rect(&mut s, x - 1, y - 1, 3, 3, [96, 54, 122]);
                        for (dx, dy) in [(-2, -2), (2, -2), (-2, 2), (2, 2), (0, -2), (0, 2), (-2, 0), (2, 0)] {
                            s.dot(x + dx, y + dy, [136, 84, 162]);
                        }
                    }
                    _ => {
                        // Mussels.
                        for (dx, dy) in [(0, 0), (2, 1), (-2, 1), (1, 3)] {
                            rect(&mut s, x + dx, y + dy, 2, 2, [40, 44, 70]);
                            s.dot(x + dx, y + dy, [104, 112, 150]);
                        }
                    }
                }
            }
            s
        }
        CoastThing::Spyglass => {
            let mut s = Sheet::new(26, 40);
            shade(&mut s, 14.0, 37.0, 9.0, 2.0, [66, 94, 50]);
            s.part(|l| rect(l, 11, 18, 4, 19, IRON));
            s.part(|l| rect(l, 8, 34, 10, 4, IRON));
            s.part(|l| {
                l.blob(13.0, 11.0, 9.0, 7.0, [128, 146, 156]);
                rect(l, 10, 15, 6, 5, [104, 122, 134]);
            });
            s.part(|l| l.blob(9.0, 10.0, 2.8, 2.8, IRON));
            s.part(|l| l.blob(17.0, 10.0, 2.8, 2.8, IRON));
            s.dot(8, 9, [180, 210, 220]);
            s.dot(16, 9, [180, 210, 220]);
            rect(&mut s, 12, 17, 2, 1, YELLOW);
            s
        }
        CoastThing::TrailSign(k) => {
            let name = ["NORTH RIDGE", "OLD ORCHARD", "SUNNY BLUFFS", "JUNIPER FLATS", "ELK PRAIRIE", "MILL CREEK", "FERN CANYON"][k as usize % 7];
            let wide = worldbox_core::village::sign_dots(name).1 as i32 + 16;
            let mut s = Sheet::new(wide as usize + 6, 46);
            let mid = wide / 2 + 3;
            shade(&mut s, mid as f32 + 3.0, 42.0, wide as f32 * 0.4, 2.6, [66, 94, 50]);
            for x in [9, wide - 7] {
                s.part(|l| rect(l, x, 8, 4, 35, WOOD_DK));
            }
            s.part(|l| rect(l, 3, 7, wide, 24, WOOD));
            for y in [13, 20, 27] {
                rect(&mut s, 4, y, wide - 2, 1, [126, 92, 62]);
            }
            words(&mut s, mid, 11, name, CREAM, 1);
            // A line of waves under it.
            for x in 8..wide - 2 {
                let y = 23 + if x % 8 < 2 { 0 } else if x % 8 < 4 { 1 } else if x % 8 < 6 { 2 } else { 1 };
                rect(&mut s, x, y, 1, 2, [150, 200, 206]);
            }
            s.part(|l| rect(l, 6, 4, wide - 6, 3, lift(WOOD_DK, -8)));
            s
        }
        CoastThing::MillHouse => draw_mill(),
        CoastThing::FallenRedwood => {
            let mut s = Sheet::new(190, 58);
            const BARK: Rgb = [134, 78, 56];
            shade(&mut s, 96.0, 50.0, 88.0, 5.0, [70, 60, 46]);
            s.part(|l| l.limb(&[v(24.0, 33.0), v(174.0, 24.0)], 17.0, 11.0, BARK));
            // Furrows running the length of it.
            for k in 0..26 {
                let t = k as f32 / 25.0;
                let y = 18.0 + t * 31.0;
                let x0 = 34.0 + hash(k, 1, 550) * 50.0;
                let x1 = x0 + 30.0 + hash(k, 2, 550) * 70.0;
                for x in x0 as i32..(x1 as i32).min(178) {
                    let yy = (y - (x as f32 - 24.0) * (0.058 + (t - 0.5) * 0.068)) as i32 + ((x as f32 * 0.2 + k as f32).sin() * 0.8) as i32;
                    if s.get(x, yy).is_some_and(|c| c != OUTLINE) {
                        s.dot(x, yy, if k % 2 == 0 { [92, 50, 40] } else { [164, 104, 76] });
                    }
                }
            }
            // The broken end, ring inside ring.
            s.part(|l| l.blob(21.0, 33.0, 13.0, 17.0, [204, 142, 96]));
            for (r, c) in [(0.8f32, [180, 116, 76]), (0.62, [208, 148, 102]), (0.42, [176, 112, 74]), (0.2, [122, 74, 54])] {
                s.blob(21.0, 33.0, 13.0 * r, 17.0 * r, c);
            }
            // Moss along the top, and ferns grown up through it.
            for x in 32..180 {
                let top = 33.0 - (x as f32 - 24.0) * 0.058 - (17.0 - (x as f32 - 24.0) * 0.0385);
                let deep = fbm(x as f32 * 0.11, 2.0, 551) * 15.0 - 3.0;
                for d in 0..deep.max(0.0) as i32 {
                    if s.get(x, top as i32 + d).is_some() {
                        s.dot(x, top as i32 + d, if hash(x, d, 552) < 0.4 { [128, 164, 76] } else { [94, 132, 62] });
                    }
                }
            }
            for (x, y) in [(58.0f32, 19.0f32), (92.0, 17.0), (134.0, 14.0), (156.0, 14.0)] {
                tuft(&mut s, x, y, 13, 11.0, 13.0, &[[66, 124, 62], [98, 158, 78], [46, 94, 54]], 553 + x as u32);
            }
            s
        }
        CoastThing::Buoy => {
            let mut s = Sheet::new(34, 54);
            s.part(|l| l.blob(17.0, 44.0, 14.0, 6.6, RED));
            s.part(|l| {
                rect(l, 4, 36, 26, 9, RED);
                l.blob(17.0, 36.0, 13.0, 4.0, lift(RED, 22));
            });
            s.part(|l| {
                l.limb(&[v(9.0, 36.0), v(14.0, 13.0)], 1.1, 0.9, IRON);
                l.limb(&[v(25.0, 36.0), v(20.0, 13.0)], 1.1, 0.9, IRON);
                l.limb(&[v(11.0, 27.0), v(23.0, 27.0)], 0.9, 0.9, IRON);
            });
            s.part(|l| l.blob(17.0, 24.0, 3.2, 3.6, [204, 160, 74]));
            s.part(|l| rect(l, 11, 10, 12, 4, IRON));
            s.part(|l| l.blob(17.0, 7.0, 3.4, 3.8, [255, 120, 84]));
            s.dot(16, 5, WHITE);
            rect(&mut s, 5, 41, 24, 1, WHITE);
            worn(&mut s, 7.0, 554);
            s
        }
        _ => unreachable!("{thing:?} has its own picture"),
    }
}

/// The bear and star, out on the wind.
fn draw_flag(frame: usize) -> Sheet {
    let mut s = Sheet::new(42, 74);
    shade(&mut s, 9.0, 71.0, 6.0, 1.6, [62, 88, 50]);
    s.part(|l| rect(l, 4, 3, 2, 69, [214, 214, 210]));
    s.part(|l| l.blob(5.0, 2.8, 1.8, 1.8, YELLOW));
    s.part(|l| {
        for x in 0..32 {
            let wave = ((x as f32 * 0.42 - frame as f32 * std::f32::consts::FRAC_PI_2).sin() * (x as f32 / 32.0) * 2.4) as i32;
            for y in 0..19 {
                let c: Rgb = if y >= 16 { RED } else { WHITE };
                l.dot(7 + x, 6 + y + wave, c);
            }
        }
    });
    let wave = |x: i32| ((x as f32 * 0.42 - frame as f32 * std::f32::consts::FRAC_PI_2).sin() * (x as f32 / 32.0) * 2.4) as i32;
    // The bear.
    for (x, y, w, h) in [(12, 8, 12, 4), (10, 9, 3, 2), (23, 7, 4, 3), (13, 12, 2, 2), (21, 12, 2, 2), (26, 9, 2, 1)] {
        for dx in 0..w {
            rect(&mut s, 7 + x + dx, 6 + y - 1 + wave(x + dx), 1, h, [122, 80, 52]);
        }
    }
    for (x, y) in [(5, 3), (4, 4), (5, 4), (6, 4), (5, 5)] {
        s.dot(7 + x, 6 + y + wave(x), RED);
    }
    s
}

fn draw_boat(k: u8) -> Sheet {
    match k {
        0 => {
            // A crab boat: high bow, wheelhouse aft, a boom.
            let mut s = Sheet::new(112, 84);
            s.part(|l| l.limb(&[v(62.0, 54.0), v(62.0, 6.0)], 1.2, 0.9, WOOD));
            line(&mut s, v(62.0, 8.0), v(104.0, 50.0), IRON);
            line(&mut s, v(62.0, 8.0), v(8.0, 56.0), IRON);
            s.part(|l| l.limb(&[v(62.0, 44.0), v(38.0, 22.0)], 1.0, 0.8, WOOD));
            line(&mut s, v(38.0, 22.0), v(38.0, 44.0), IRON);
            s.part(|l| {
                for y in 0..22 {
                    let t = y as f32 / 21.0;
                    // Sheer: low amidships, sweeping up to the bow.
                    let (x0, x1) = (6.0 + t * 5.0, 107.0 - t * 19.0);
                    for x in x0 as i32..x1 as i32 {
                        let u = (x as f32 - 40.0) / 66.0;
                        let top = 58.0 - u.max(0.0).powi(2) * 13.0 - (-u).max(0.0) * 3.0;
                        let yy = top + t * (78.0 - top);
                        rect(l, x, yy as i32, 1, 2, if t > 0.82 { [142, 58, 50] } else if t < 0.16 { WHITE } else { [52, 98, 142] });
                    }
                }
            });
            words(&mut s, 80, 62, "PEARL", WHITE, 1);
            s.part(|l| rect(l, 66, 30, 24, 24, WHITE));
            s.part(|l| rect(l, 63, 27, 31, 4, [208, 92, 60]));
            for x in [69, 79] {
                s.part(|l| rect(l, x, 35, 8, 8, GLASS));
                s.dot(x + 1, 36, [170, 200, 210]);
            }
            // Pots on the deck.
            for (x, y) in [(18, 47), (33, 48), (25, 40)] {
                s.part(|l| rect(l, x, y, 14, 9, [104, 96, 84]));
                for i in 0..14 {
                    for j in 0..9 {
                        if (i + j) % 4 == 0 || (i - j + 16) % 4 == 0 {
                            s.dot(x + i, y + j, [170, 160, 136]);
                        }
                    }
                }
            }
            for x in [44.0f32, 52.0] {
                s.part(|l| l.blob(x, 58.0, 3.0, 4.0, ORANGE));
            }
            worn(&mut s, 5.0, 560);
            s
        }
        1 => {
            // A little sloop with her sails furled.
            let mut s = Sheet::new(86, 104);
            s.part(|l| l.limb(&[v(42.0, 82.0), v(42.0, 4.0)], 1.2, 0.8, [206, 176, 130]));
            line(&mut s, v(42.0, 5.0), v(80.0, 80.0), IRON);
            line(&mut s, v(42.0, 5.0), v(5.0, 82.0), IRON);
            s.part(|l| l.limb(&[v(42.0, 66.0), v(10.0, 68.0)], 2.6, 1.6, [240, 236, 222]));
            for x in [16, 24, 32] {
                rect(&mut s, x, 64, 1, 6, [178, 150, 104]);
            }
            s.part(|l| {
                for y in 0..19 {
                    let t = y as f32 / 18.0;
                    let (x0, x1) = (4.0 + t * 7.0, 83.0 - t * 20.0);
                    for x in x0 as i32..x1 as i32 {
                        let u = (x as f32 - 34.0) / 48.0;
                        let top = 80.0 - u.max(0.0).powi(2) * 6.0;
                        rect(l, x, (top + t * (99.0 - top)) as i32, 1, 2, if t > 0.8 { NAVY } else if t > 0.18 && t < 0.3 { RED } else { WHITE });
                    }
                }
            });
            s.part(|l| rect(l, 32, 72, 26, 8, [222, 190, 140]));
            for x in [36, 44, 51] {
                rect(&mut s, x, 74, 4, 3, GLASS);
            }
            rect(&mut s, 43, 2, 7, 4, RED);
            worn(&mut s, 4.0, 561);
            s
        }
        _ => {
            // A dory pulled up on the sand, oars in her.
            let mut s = Sheet::new(70, 34);
            shade(&mut s, 37.0, 29.0, 30.0, 3.2, [182, 156, 112]);
            s.part(|l| {
                for y in 0..15 {
                    let t = y as f32 / 14.0;
                    let (x0, x1) = (3.0 + t * 9.0, 66.0 - t * 11.0);
                    for x in x0 as i32..x1 as i32 {
                        let u = (x as f32 - 34.0) / 32.0;
                        let top = 15.0 - u * u * 5.0;
                        rect(l, x, (top + t * (29.0 - top)) as i32, 1, 2, if t < 0.16 { CREAM } else if t > 0.55 { [188, 74, 58] } else { [70, 142, 138] });
                    }
                }
            });
            s.part(|l| {
                for x in 9..60 {
                    let u = (x as f32 - 34.0) / 26.0;
                    let deep = 4.0 * (1.0 - u * u).max(0.0).sqrt();
                    rect(l, x, (13.0 - u * u * 3.0) as i32, 1, deep as i32 + 1, [112, 82, 58]);
                }
            });
            for x in [22, 38] {
                rect(&mut s, x, 12, 6, 4, WOOD);
            }
            s.part(|l| l.limb(&[v(12.0, 14.0), v(58.0, 6.0)], 0.9, 0.9, [214, 180, 128]));
            s.part(|l| l.limb(&[v(58.0, 6.0), v(66.0, 4.0)], 1.7, 1.5, [214, 180, 128]));
            worn(&mut s, 6.0, 562);
            s
        }
    }
}

/// The ribs and keel of an old ship, going down into the sand.
fn draw_wreck() -> Sheet {
    let mut s = Sheet::new(196, 104);
    const RIB: Rgb = [112, 92, 78];
    const RIB_DK: Rgb = [78, 64, 58];
    shade(&mut s, 98.0, 88.0, 90.0, 11.0, [176, 150, 108]);
    // How far along her length a rib is, and how much of it is left.
    let ribs: [(f32, f32); 12] =
        [(0.04, 0.62), (0.12, 0.86), (0.2, 0.5), (0.28, 0.95), (0.36, 1.0), (0.45, 0.7), (0.53, 0.98), (0.62, 0.42), (0.7, 0.84), (0.78, 0.9), (0.87, 0.58), (0.94, 0.8)];
    // The far side first, leaning away.
    for &(t, left) in &ribs {
        let (x, tall) = (16.0 + t * 160.0, (34.0 + (t * std::f32::consts::PI).sin() * 26.0) * (0.4 + 0.6 * hash((t * 100.0) as i32, 1, 570)) * left);
        s.part(|l| l.limb(&[v(x, 74.0), v(x + 1.0, 74.0 - tall * 0.6), v(x + 6.0, 74.0 - tall)], 2.0, 1.3, RIB_DK));
    }
    // The keel, and planks still pinned to her.
    s.part(|l| l.limb(&[v(8.0, 82.0), v(96.0, 86.0), v(186.0, 78.0)], 3.2, 3.2, RIB_DK));
    for (a, b, y) in [(0.24f32, 0.56f32, 52.0f32), (0.3, 0.5, 60.0), (0.66, 0.92, 62.0), (0.02, 0.24, 66.0), (0.44, 0.76, 71.0)] {
        s.part(|l| {
            l.limb(&[v(16.0 + a * 160.0, y), v(16.0 + b * 160.0, y + 2.0)], 2.5, 2.2, [138, 116, 96]);
        });
        line(&mut s, v(18.0 + a * 160.0, y + 1.0), v(14.0 + b * 160.0, y + 2.6), [104, 84, 70]);
    }
    for &(t, left) in &ribs {
        let (x, tall) = (12.0 + t * 166.0, (44.0 + (t * std::f32::consts::PI).sin() * 34.0) * left);
        s.part(|l| l.limb(&[v(x + 4.0, 92.0), v(x - 5.0, 92.0 - tall * 0.45), v(x - 3.0, 92.0 - tall * 0.8), v(x + 3.0, 92.0 - tall)], 3.0, 1.5, RIB));
        // Bolts, and weed as far up as the tide comes.
        s.dot((x - 4.0) as i32, (92.0 - tall * 0.5) as i32, RUST);
        for k in 0..9 {
            let (dx, dy) = ((hash(k, (t * 99.0) as i32, 571) * 5.0) as i32 - 3, (hash(k, (t * 99.0) as i32, 572) * 15.0) as i32);
            if s.get(x as i32 + dx, 91 - dy).is_some_and(|c| c != OUTLINE) {
                s.dot(x as i32 + dx, 91 - dy, if k % 2 == 0 { [74, 92, 56] } else { [96, 116, 66] });
            }
        }
    }
    // Her stem, still standing, with an iron strap on it.
    s.part(|l| l.limb(&[v(180.0, 92.0), v(187.0, 66.0), v(190.0, 38.0)], 3.8, 2.6, RIB));
    s.part(|l| l.limb(&[v(184.0, 70.0), v(191.0, 68.0)], 1.5, 1.5, RUST));
    gull_standing(&mut s, 190, 37, true);
    gull_standing(&mut s, 74, 18, false);
    // Sand banked up along her.
    for x in 4..192 {
        let up = 5.0 + fbm(x as f32 * 0.06, 1.0, 573) * 12.0 - ((x as f32 - 98.0) / 96.0).powi(4) * 9.0;
        for y in 0..up.max(0.0) as i32 {
            s.dot(x, 97 - y, if y as f32 > up - 2.0 { [244, 226, 184] } else if hash(x, y, 574) < 0.12 { [214, 190, 146] } else { [232, 211, 166] });
        }
    }
    worn(&mut s, 7.0, 575);
    s
}

/// What is left of the mill: stone below, boards above, half its roof gone to moss. The wheel that
/// goes with it is drawn by itself, since it still turns.
fn draw_mill() -> Sheet {
    let mut s = Sheet::new(150, 132);
    shade(&mut s, 82.0, 124.0, 68.0, 7.0, [52, 78, 46]);
    // Stone footings.
    s.part(|l| rect(l, 14, 92, 122, 34, [140, 134, 124]));
    for y in 0..5 {
        for x in 0..14 {
            let (px, py) = (15 + x * 9 + (y % 2) * 4, 93 + y * 7);
            let c = 116 + (hash(x, y, 580) * 50.0) as u8;
            for j in 0..6 {
                for i in 0..8 {
                    if px + i < 135 && py + j < 125 {
                        s.dot(px + i, py + j, if j == 0 { [c + 18, c + 14, c + 4] } else { [c, c - 4, c - 14] });
                    }
                }
            }
        }
    }
    // Weathered boards, some missing.
    s.part(|l| rect(l, 18, 48, 114, 45, [138, 104, 78]));
    for k in 0..19 {
        let x = 18 + k * 6;
        let gone = hash(k, 2, 581) < 0.12;
        let c = lift([138, 104, 78], ((hash(k, 1, 581) - 0.5) * 34.0) as i16);
        rect(&mut s, x, 49, 5, 43, if gone { [44, 34, 34] } else { c });
        rect(&mut s, x + 5, 49, 1, 43, [84, 62, 50]);
    }
    // The loft door with its hoist; two windows; the way in.
    s.part(|l| rect(l, 62, 54, 24, 20, [92, 68, 54]));
    line(&mut s, v(63.0, 55.0), v(84.0, 72.0), [138, 104, 78]);
    line(&mut s, v(84.0, 55.0), v(63.0, 72.0), [138, 104, 78]);
    for x in [28, 104] {
        s.part(|l| rect(l, x, 58, 16, 14, [38, 44, 54]));
        rect(&mut s, x + 7, 58, 2, 14, [150, 120, 92]);
        rect(&mut s, x, 64, 16, 2, [150, 120, 92]);
        line(&mut s, v(x as f32 + 2.0, 62.0), v(x as f32 + 5.0, 59.0), [130, 156, 166]);
    }
    s.part(|l| rect(l, 64, 96, 20, 30, [84, 60, 48]));
    rect(&mut s, 74, 97, 1, 28, [52, 38, 34]);
    s.dot(77, 112, [190, 156, 84]);
    // A millstone leaned up by the door.
    s.part(|l| l.blob(100.0, 116.0, 10.0, 10.0, [158, 152, 142]));
    s.blob(100.0, 116.0, 2.4, 2.4, [60, 54, 52]);
    for a in 0..8 {
        let a = a as f32 * 0.785;
        line(&mut s, v(100.0 + a.cos() * 4.0, 116.0 + a.sin() * 4.0), v(100.0 + a.cos() * 8.5, 116.0 + a.sin() * 8.5), [128, 122, 114]);
    }
    // The roof: shakes in rows, moss, and a hole where the ridge has gone.
    s.part(|l| {
        for y in 0..42 {
            let half = 48.0 + y as f32 * 0.5;
            let sag = |x: f32| ((x / 60.0 + 0.3) * 3.0).sin() * 2.0;
            for x in (75.0 - half) as i32..(75.0 + half) as i32 {
                let row = y / 6;
                let shake = (x + row * 3).div_euclid(5);
                let c = [104, 92, 84].map(|q: u8| (q as f32 + (hash(shake, row, 582) - 0.5) * 34.0) as u8);
                l.dot(x, 8 + y + sag(x as f32 - 75.0) as i32, if y % 6 == 5 { [62, 54, 52] } else { c });
            }
        }
    });
    for y in 6..54 {
        for x in 6..146 {
            let Some(c) = s.get(x, y).filter(|c| *c != OUTLINE) else { continue };
            let gap = ((x as f32 - 108.0) / 17.0).powi(2) + ((y as f32 - 22.0) / 10.0).powi(2) + (fbm(x as f32 * 0.2, y as f32 * 0.2, 583) - 0.5) * 1.1;
            if gap < 1.0 {
                // Rafters across the dark.
                s.dot(x, y, if (x + y / 2) % 9 < 2 { [116, 88, 66] } else { [30, 26, 32] });
            } else if fbm(x as f32 * 0.09, y as f32 * 0.13, 584) > 0.52 {
                s.dot(x, y, if hash(x, y, 585) < 0.35 { [126, 158, 76] } else { mix(c, [88, 122, 60], 0.8) });
            }
        }
    }
    // A young alder growing out of it, and ivy up one corner.
    s.part(|l| l.limb(&[v(108.0, 24.0), v(111.0, 10.0)], 1.0, 0.7, [150, 144, 132]));
    foliage(&mut s, &[(106.0, 10.0, 8.0, 6.0), (116.0, 8.0, 8.0, 6.0)], [[60, 96, 50], [88, 130, 60], [124, 162, 74], [168, 196, 96]], 586);
    let ivy = [(20.0, 60.0, 5.0, 8.0), (26.0, 70.0, 7.0, 9.0), (19.0, 78.0, 8.0, 10.0), (27.0, 87.0, 9.0, 10.0), (19.0, 95.0, 9.0, 11.0), (29.0, 104.0, 9.0, 9.0), (19.0, 111.0, 11.0, 11.0), (30.0, 118.0, 12.0, 8.0)];
    foliage(&mut s, &ivy, [[34, 62, 44], [48, 86, 50], [70, 116, 58], [104, 148, 72]], 587);
    s
}

/// A gull standing at (x, foot).
fn gull_standing(s: &mut Sheet, x: i32, foot: i32, left: bool) {
    let f = if left { -1 } else { 1 };
    let dot = |s: &mut Sheet, dx: i32, dy: i32, c: Rgb| s.dot(x + dx * f, foot + dy, c);
    let body: [(i32, i32, i32, Rgb); 7] = [
        (-4, 5, -4, [150, 160, 172]),
        (-3, 5, -5, [172, 182, 192]),
        (-2, 5, -3, WHITE),
        (0, 4, -6, WHITE),
        (1, 4, -7, WHITE),
        (1, 4, -8, WHITE),
        (1, 3, -9, WHITE),
    ];
    for (x0, x1, y, c) in body {
        for dx in x0..x1 {
            dot(s, dx, y, c);
        }
    }
    dot(s, -5, -4, VOID);
    dot(s, -6, -4, VOID);
    dot(s, 2, -8, VOID);
    dot(s, 4, -8, YELLOW);
    dot(s, 5, -8, YELLOW);
    dot(s, 5, -7, [214, 90, 50]);
    for dx in [0, 2] {
        dot(s, dx, -2, ORANGE);
        dot(s, dx, -1, ORANGE);
    }
}

// ---------------------------------------------------------------------------
// What lives there
// ---------------------------------------------------------------------------

/// Something alive, or something else that moves, for its pictures.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Beast {
    /// On the wing: up, out, down.
    Gull,
    Pelican,
    /// Running, running, pecking.
    Piper,
    /// Asleep, head up, barking.
    SeaLion,
    /// A head in the water, and only the ring where it was.
    Seal,
    Otter,
    /// The long back, coming up and going down.
    Whale,
    Flukes,
    Dolphin,
    /// Grazing, looking up, and two steps of a walk.
    Bull,
    Cow,
    /// Standing, stooping, striking.
    Heron,
    Egret,
    Crab,
}

use Beast::*;
const BEASTS: [(Beast, usize); 14] = [
    (Gull, 3),
    (Pelican, 3),
    (Piper, 3),
    (SeaLion, 3),
    (Seal, 2),
    (Otter, 2),
    (Whale, 3),
    (Flukes, 3),
    (Dolphin, 1),
    (Bull, 4),
    (Cow, 4),
    (Heron, 3),
    (Egret, 3),
    (Crab, 2),
];

/// Every animal faces right.
pub(crate) fn draw_beast(b: Beast, frame: usize) -> Sheet {
    match b {
        Gull => {
            let mut s = Sheet::new(28, 18);
            // Far wing, body, near wing.
            let up = [-6.0f32, -1.0, 4.0][frame];
            s.part(|l| {
                l.limb(&[v(14.0, 9.0), v(17.0, 9.0 + up * 0.8), v(20.0, 9.0 + up * 1.1)], 1.6, 0.6, [164, 174, 186]);
            });
            s.part(|l| {
                l.limb(&[v(7.0, 10.0), v(18.0, 9.0)], 1.5, 2.0, WHITE);
                l.blob(20.0, 8.6, 2.2, 2.0, WHITE);
            });
            rect(&mut s, 22, 8, 3, 1, YELLOW);
            s.dot(20, 8, VOID);
            s.part(|l| {
                l.limb(&[v(14.0, 9.5), v(10.0, 9.0 + up * 0.9), v(3.0, 9.0 + up * 1.2)], 2.1, 0.8, [178, 188, 198]);
            });
            for x in 1..5 {
                let y = (9.0 + up * 1.2 + (4 - x) as f32 * 0.15) as i32;
                s.dot(x, y, VOID);
            }
            s
        }
        Pelican => {
            let mut s = Sheet::new(46, 28);
            const BROWN: Rgb = [116, 98, 86];
            let up = [-8.0f32, -1.0, 5.0][frame];
            s.part(|l| l.limb(&[v(22.0, 13.0), v(27.0, 13.0 + up * 0.7), v(31.0, 13.0 + up)], 2.2, 0.8, [92, 78, 72]));
            s.part(|l| {
                l.limb(&[v(9.0, 15.0), v(18.0, 14.0), v(26.0, 13.5)], 1.6, 3.6, BROWN);
            });
            // Neck folded back, pale head, and that bill.
            s.part(|l| {
                l.limb(&[v(26.0, 12.0), v(30.0, 9.5), v(33.0, 10.5)], 2.0, 2.4, [236, 222, 182]);
            });
            s.part(|l| {
                l.limb(&[v(34.0, 11.5), v(44.0, 15.0)], 1.5, 0.6, [206, 168, 104]);
            });
            rect(&mut s, 35, 13, 5, 1, [150, 116, 84]);
            s.dot(33, 10, VOID);
            s.part(|l| {
                l.limb(&[v(22.0, 14.0), v(14.0, 13.0 + up * 0.8), v(3.0, 13.0 + up * 1.25)], 3.4, 1.0, BROWN);
            });
            for k in 0..5 {
                let (x, y) = (3 + k * 3, (13.0 + up * (1.2 - k as f32 * 0.12)) as i32 + 1);
                if s.get(x, y).is_some() {
                    s.dot(x, y, [70, 60, 60]);
                }
            }
            s
        }
        Piper => {
            let mut s = Sheet::new(14, 13);
            let peck = frame == 2;
            for (x0, x1, y, c) in [(3, 9, 4, [168, 148, 122]), (2, 10, 5, [188, 168, 140]), (3, 10, 6, [228, 220, 204]), (4, 9, 7, WHITE)] {
                for x in x0..x1 {
                    s.dot(x, y, c);
                }
            }
            if peck {
                rect(&mut s, 9, 6, 3, 2, [188, 168, 140]);
                rect(&mut s, 12, 8, 1, 3, VOID);
                s.dot(10, 6, VOID);
            } else {
                rect(&mut s, 8, 1, 3, 3, [188, 168, 140]);
                s.dot(8, 3, WHITE);
                rect(&mut s, 11, 2, 3, 1, VOID);
                s.dot(10, 2, VOID);
            }
            let legs: [(i32, i32); 2] = [[(3, 8), (9, 11)], [(5, 6), (7, 6)], [(5, 5), (7, 7)]][frame].map(|(a, b): (i32, i32)| (a, b));
            for (n, (x0, x1)) in legs.into_iter().enumerate() {
                let _ = n;
                line(&mut s, v(6.0, 8.0), v(x0 as f32, 11.0), [60, 54, 52]);
                line(&mut s, v(7.0, 8.0), v(x1 as f32, 11.0), [60, 54, 52]);
            }
            s
        }
        SeaLion => {
            let mut s = Sheet::new(58, 40);
            const FUR: Rgb = [128, 92, 66];
            const WET: Rgb = [96, 66, 50];
            shade(&mut s, 27.0, 36.0, 24.0, 3.0, [48, 48, 50]);
            // Hind flippers, the long body, then neck and head up or down.
            s.part(|l| l.limb(&[v(9.0, 33.0), v(2.0, 35.5)], 1.8, 1.1, WET));
            s.part(|l| {
                l.limb(&[v(8.0, 32.0), v(22.0, 28.0), v(36.0, 28.0)], 3.0, 8.0, FUR);
                l.blob(26.0, 30.0, 13.0, 6.6, FUR);
            });
            match frame {
                0 => {
                    s.part(|l| {
                        l.limb(&[v(36.0, 29.0), v(47.0, 33.0)], 6.0, 3.4, FUR);
                        l.blob(49.0, 33.0, 4.0, 3.2, FUR);
                    });
                    rect(&mut s, 49, 32, 2, 1, VOID);
                    s.dot(53, 33, VOID);
                }
                _ => {
                    let (hx, hy) = if frame == 1 { (45.0, 11.0) } else { (44.0, 9.0) };
                    s.part(|l| {
                        l.limb(&[v(35.0, 28.0), v(41.0, 20.0), v(hx, hy)], 7.0, 3.4, FUR);
                        l.blob(hx + 1.0, hy, 4.0, 3.4, FUR);
                        l.limb(&[v(hx + 3.0, hy - if frame == 2 { 1.5 } else { 0.0 }), v(hx + 7.0, hy - if frame == 2 { 3.0 } else { 0.0 })], 1.9, 1.2, FUR);
                        if frame == 2 {
                            l.limb(&[v(hx + 3.0, hy + 2.5), v(hx + 6.0, hy + 3.0)], 1.0, 0.7, WET);
                        }
                    });
                    s.dot(hx as i32 + 2, hy as i32 - 1, VOID);
                    s.dot(hx as i32 + 7, hy as i32 - if frame == 2 { 3 } else { 0 }, VOID);
                    if frame == 2 {
                        rect(&mut s, hx as i32 + 4, hy as i32 + 1, 2, 1, [206, 96, 92]);
                    }
                }
            }
            s.part(|l| l.limb(&[v(34.0, 32.0), v(38.0, 36.0), v(43.0, 37.0)], 2.6, 1.4, WET));
            // Wet highlights along the back.
            for x in (13..34).step_by(3) {
                if s.get(x, 24).is_some_and(|c| c != OUTLINE) {
                    s.dot(x, 24, [176, 138, 106]);
                }
            }
            s
        }
        Seal => {
            let mut s = Sheet::new(26, 20);
            for (a, c) in [(0.0f32, [196, 222, 224]), (3.14, [150, 192, 200])] {
                for k in 0..26 {
                    let a = a + k as f32 / 26.0 * 3.14;
                    s.dot((13.0 + a.cos() * 11.5) as i32, (15.0 + a.sin() * 3.4) as i32, c);
                }
            }
            if frame == 0 {
                s.part(|l| {
                    l.blob(13.0, 9.5, 5.0, 5.0, [122, 122, 126]);
                    rect(l, 8, 10, 10, 5, [122, 122, 126]);
                });
                s.blob(13.0, 11.5, 2.8, 2.0, [170, 168, 166]);
                rect(&mut s, 10, 8, 2, 2, VOID);
                rect(&mut s, 15, 8, 2, 2, VOID);
                rect(&mut s, 12, 10, 3, 1, VOID);
                for (x, y) in [(9, 5), (15, 6), (12, 5)] {
                    if s.get(x, y).is_some_and(|c| c != OUTLINE) {
                        s.dot(x, y, [84, 84, 92]);
                    }
                }
            } else {
                for k in 0..14 {
                    let a = k as f32 / 14.0 * 6.28;
                    s.dot((13.0 + a.cos() * 6.0) as i32, (15.0 + a.sin() * 1.8) as i32, [214, 234, 234]);
                }
            }
            s
        }
        Otter => {
            let mut s = Sheet::new(40, 18);
            const FUR: Rgb = [118, 82, 60];
            // On its back: feet, belly, paws, and a pale whiskery face.
            s.part(|l| l.limb(&[v(4.0, 11.0), v(14.0, 11.5), v(27.0, 10.5)], 2.0, 4.2, FUR));
            for y in [7.0f32, 11.0] {
                s.part(|l| l.limb(&[v(5.0, y + 1.0), v(2.5, y - 2.0)], 1.3, 1.4, [84, 58, 46]));
            }
            s.part(|l| l.blob(32.0, 9.5, 4.8, 4.4, [196, 168, 136]));
            rect(&mut s, 33, 7, 1, 1, VOID);
            rect(&mut s, 33, 11, 1, 1, VOID);
            rect(&mut s, 35, 9, 2, 1, VOID);
            s.part(|l| l.limb(&[v(24.0, 7.0), v(21.0 + frame as f32 * 1.5, 9.0)], 1.3, 1.2, [84, 58, 46]));
            s.part(|l| l.limb(&[v(24.0, 13.0), v(21.0 + frame as f32 * 1.5, 11.0)], 1.3, 1.2, [84, 58, 46]));
            // Breakfast.
            rect(&mut s, 19 + frame as i32, 9, 3, 3, [198, 98, 70]);
            for x in (1..38).step_by(3) {
                s.dot(x, 16 - ((x as i32 - 20).abs() / 9), [200, 226, 226]);
            }
            s
        }
        Whale => {
            let mut s = Sheet::new(116, 30);
            const HIDE: Rgb = [92, 100, 112];
            let up = [7.0f32, 13.0, 10.0][frame];
            for x in 4..112 {
                let u = (x as f32 - 58.0) / 54.0;
                let top = 24.0 - up * (1.0 - u * u).max(0.0).powf(0.75);
                for y in top as i32..24 {
                    let d = y as f32 - top;
                    let n = fbm(x as f32 * 0.22, y as f32 * 0.4, 600);
                    let c = if d < 1.0 { [150, 162, 172] } else if n > 0.64 { [176, 174, 164] } else { lift(HIDE, -(d * 2.6) as i16) };
                    s.dot(x, y, c);
                }
            }
            // The knuckles down its spine, towards the tail.
            if frame > 0 {
                for k in 0..6 {
                    let x = 16 + k * 6;
                    let u = (x as f32 - 58.0) / 54.0;
                    let top = (24.0 - up * (1.0 - u * u).max(0.0).powf(0.75)) as i32;
                    rect(&mut s, x, top - 1, 3, 2, [116, 124, 134]);
                }
                rect(&mut s, 82, 24 - up as i32 + 1, 5, 2, [58, 62, 74]);
            }
            edged(&mut s, [30, 48, 66]);
            for x in 1..115 {
                if hash(x / 2, 1, 601) < 0.72 {
                    s.dot(x, 24 + (hash(x / 3, 2, 601) * 3.0) as i32, [222, 238, 238]);
                }
            }
            s
        }
        Flukes => {
            let mut s = Sheet::new(68, 56);
            const HIDE: Rgb = [84, 92, 104];
            let (rise, tip) = [(20.0f32, 4.0f32), (4.0, -3.0), (24.0, 9.0)][frame];
            s.part(|l| l.limb(&[v(34.0, 52.0), v(34.0, rise + 10.0)], 6.0, 3.2, HIDE));
            s.part(|l| {
                for side in [-1.0f32, 1.0] {
                    l.limb(&[v(34.0, rise + 10.0), v(34.0 + side * 14.0, rise + 5.0), v(34.0 + side * 29.0, rise + 5.0 + tip)], 4.6, 1.0, HIDE);
                }
            });
            for (x, y) in [(20, 6), (25, 9), (44, 8), (50, 6), (33, 16), (36, 24)] {
                rect(&mut s, x, y + rise as i32, 2, 1, [186, 184, 174]);
            }
            // Water running off it.
            for k in 0..12 {
                let (x, y) = (8 + (hash(k, frame as i32, 602) * 52.0) as i32, rise as i32 + 12 + (hash(k, frame as i32, 603) * 26.0) as i32);
                if y < 50 {
                    rect(&mut s, x, y, 1, 3, [206, 230, 232]);
                }
            }
            for x in 14..54 {
                if hash(x / 2, frame as i32, 604) < 0.75 {
                    rect(&mut s, x, 50 + (hash(x / 3, 2, 604) * 4.0) as i32, 1, 2, [226, 240, 240]);
                }
            }
            s
        }
        Dolphin => {
            let mut s = Sheet::new(48, 26);
            s.part(|l| {
                l.limb(&[v(4.0, 17.0), v(13.0, 14.0), v(26.0, 12.0), v(38.0, 14.0)], 1.5, 4.4, [108, 124, 142]);
                l.blob(26.0, 13.0, 9.0, 5.6, [108, 124, 142]);
                l.limb(&[v(40.0, 15.0), v(45.5, 16.5)], 1.7, 1.0, [108, 124, 142]);
            });
            for x in 16..42 {
                for y in 15..19 {
                    if s.get(x, y).is_some_and(|c| c != OUTLINE) {
                        s.dot(x, y, [212, 218, 222]);
                    }
                }
            }
            s.part(|l| l.limb(&[v(25.0, 9.0), v(20.0, 3.0)], 2.2, 0.8, [84, 98, 118]));
            s.part(|l| l.limb(&[v(30.0, 17.0), v(26.0, 23.0)], 1.8, 0.8, [84, 98, 118]));
            s.part(|l| {
                l.limb(&[v(5.0, 17.0), v(1.5, 12.0)], 1.4, 0.8, [84, 98, 118]);
                l.limb(&[v(5.0, 17.0), v(1.5, 21.0)], 1.4, 0.8, [84, 98, 118]);
            });
            s.dot(39, 13, VOID);
            s
        }
        Bull | Cow => draw_elk(b == Bull, frame),
        Heron | Egret => {
            let mut s = Sheet::new(34, 48);
            let (body, dark, neck): (Rgb, Rgb, Rgb) = if b == Heron { ([126, 146, 168], [76, 92, 116], [206, 208, 206]) } else { (WHITE, [206, 212, 212], WHITE) };
            let leg: Rgb = if b == Heron { [112, 100, 82] } else { [40, 40, 44] };
            for x in [14, 18] {
                rect(&mut s, x, 28, 1, 18, leg);
                rect(&mut s, x, 46, 3, 1, leg);
            }
            s.part(|l| {
                l.limb(&[v(6.0, 29.0), v(13.0, 25.0), v(20.0, 22.0)], 1.4, 5.0, body);
            });
            line(&mut s, v(5.0, 30.0), v(15.0, 25.0), dark);
            line(&mut s, v(6.0, 31.0), v(16.0, 27.0), dark);
            let path: &[Vec2] = match frame {
                0 => &[Vec2::new(21.0, 21.0), Vec2::new(24.0, 15.0), Vec2::new(20.0, 10.0), Vec2::new(22.0, 5.0)],
                1 => &[Vec2::new(21.0, 21.0), Vec2::new(27.0, 21.0), Vec2::new(26.0, 16.0), Vec2::new(28.0, 13.0)],
                _ => &[Vec2::new(21.0, 22.0), Vec2::new(26.0, 26.0), Vec2::new(27.0, 34.0), Vec2::new(28.0, 38.0)],
            };
            s.part(|l| l.limb(path, 1.9, 1.3, neck));
            let head = path[path.len() - 1];
            let beak = if frame == 2 { v(1.0, 8.0) } else { v(8.0, 1.5) };
            s.part(|l| l.blob(head.x, head.y, 2.6, 2.1, neck));
            if b == Heron {
                line(&mut s, head + v(0.0, -2.0), head + v(-5.0, -0.5), [44, 48, 64]);
            }
            line(&mut s, head + v(2.0, 0.0), head + beak, [232, 178, 70]);
            line(&mut s, head + v(2.0, 1.0), head + beak * 0.8, [198, 140, 54]);
            s.dot(head.x as i32 + 1, head.y as i32 - 1, VOID);
            s
        }
        Crab => {
            let mut s = Sheet::new(18, 12);
            for (x, y) in [(3, 8), (13, 8), (4, 9), (12, 9)] {
                rect(&mut s, x - (frame as i32) * (x < 8) as i32, y, 2, 1, RED_DK);
                rect(&mut s, x + (frame as i32) * (x >= 8) as i32, y + 1, 1, 1, RED_DK);
            }
            s.part(|l| l.blob(9.0, 6.5, 5.0, 3.0, [214, 84, 56]));
            for x in [2.0f32, 16.0] {
                s.part(|l| l.blob(x, 3.0 + frame as f32 * 0.6, 1.7, 1.5, [232, 108, 68]));
            }
            rect(&mut s, 7, 2, 1, 2, VOID);
            rect(&mut s, 10, 2, 1, 2, VOID);
            s
        }
    }
}

/// A Roosevelt elk: dark head and mane, tan body, pale rump; a bull has his antlers.
fn draw_elk(bull: bool, frame: usize) -> Sheet {
    let mut s = Sheet::new(94, 92);
    const TAN: Rgb = [172, 132, 92];
    const DARK: Rgb = [94, 64, 48];
    let step = match frame {
        2 => 5.0f32,
        3 => -5.0,
        _ => 0.0,
    };
    shade(&mut s, 36.0, 88.0, 27.0, 3.0, [70, 96, 50]);
    // A leg: haunch or shoulder, a knee, a thin shank and a hoof.
    let leg = |l: &mut Sheet, x: f32, swing: f32, back: f32, c: Rgb| {
        let knee = v(x + swing * 0.5 + back, 73.0);
        l.limb(&[v(x, 60.0), knee], 3.6, 1.7, c);
        l.limb(&[knee, v(x + swing, 86.0)], 1.5, 1.2, c);
        l.limb(&[v(x + swing, 87.0), v(x + swing + 1.5, 87.5)], 1.5, 1.2, [40, 32, 32]);
    };
    s.part(|l| leg(l, 23.0, -step, -2.0, lift(DARK, -16)));
    s.part(|l| leg(l, 46.0, step, 0.8, lift(DARK, -16)));
    // Deep chest, tucked belly, high shoulder.
    s.part(|l| {
        l.limb(&[v(19.0, 54.0), v(32.0, 54.0), v(46.0, 53.0)], 9.4, 11.0, TAN);
        l.blob(47.0, 50.0, 8.0, 10.0, TAN);
    });
    for x in 16..52 {
        for y in 60..66 {
            if s.get(x, y).is_some_and(|c| c != OUTLINE) && hash(x, y, 605) < 0.7 {
                s.dot(x, y, [134, 98, 70]);
            }
        }
    }
    s.part(|l| l.blob(12.0, 53.0, 4.2, 7.0, [228, 208, 172]));
    s.limb(&[v(10.5, 49.0), v(9.5, 54.0)], 0.8, 0.6, [150, 112, 78]);
    s.part(|l| leg(l, 18.0, step, -2.4, DARK));
    s.part(|l| leg(l, 49.0, -step, 0.8, DARK));
    // Neck and head: down in the grass, or up and watching.
    let down = frame == 0;
    let (nape, head, nose) = if down { (v(59.0, 62.0), v(65.0, 73.0), v(68.0, 82.0)) } else { (v(57.0, 38.0), v(60.0, 29.0), v(70.0, 33.0)) };
    s.part(|l| {
        l.limb(&[v(49.0, 50.0), nape, head], 8.4, 3.8, DARK);
    });
    // The mane, hanging in points.
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let p = v(52.0, 57.0).lerp(nape + if down { v(-4.0, 5.0) } else { v(4.0, 6.0) }, t);
        s.limb(&[p, p + v(0.5, 5.0 - t * 2.0)], 1.0, 0.4, lift(DARK, -20));
    }
    s.part(|l| {
        l.limb(&[head, nose], 3.9, 2.0, [118, 84, 62]);
    });
    let ear = if down { [v(61.0, 68.0), v(55.0, 65.0)] } else { [v(57.0, 27.0), v(50.0, 25.0)] };
    s.part(|l| l.limb(&ear, 1.8, 0.7, [140, 102, 76]));
    let eye = head.lerp(nose, 0.32);
    s.dot(eye.x as i32, eye.y as i32 - 1, VOID);
    s.dot(nose.x as i32 + 1, nose.y as i32 - 1, VOID);
    if bull {
        // Two beams swept up and back, tines curling forward off them.
        const HORN: Rgb = [218, 192, 150];
        let turn = |p: Vec2| if down { v(p.x * 0.5 - p.y * 0.86, p.x * 0.86 + p.y * 0.5) } else { p };
        for (side, c) in [(4.0f32, lift(HORN, -46)), (0.0, HORN)] {
            let root = head + turn(v(-1.0 + side, -3.5));
            let at = |x: f32, y: f32| root + turn(v(x + side * 0.6, y) * 0.88);
            s.part(|l| {
                l.limb(&[at(0.0, 0.0), at(-6.0, -5.0), at(-12.0, -13.0), at(-13.0, -23.0)], 1.4, 0.7, c);
                for (a, b, d) in [((-1.0, -1.0), (5.0, -3.0), (9.0, -8.0)), ((-4.0, -4.0), (2.0, -8.0), (5.0, -14.0)), ((-10.0, -10.0), (-4.0, -15.0), (-3.0, -21.0)), ((-13.0, -18.0), (-9.0, -23.0), (-8.0, -26.0)), ((-12.5, -15.0), (-18.0, -20.0), (-20.0, -25.0))] {
                    l.limb(&[at(a.0, a.1), at(b.0, b.1), at(d.0, d.1)], 0.95, 0.45, c);
                }
            });
        }
    }
    s
}

/// A burst of spray where a wave meets rock, `frame` of 6: thrown up in fingers, then falling to mist.
fn draw_spray(frame: usize) -> (Vec<u8>, usize, usize) {
    let (w, h) = (72usize, 84usize);
    let mut raw = vec![0u8; w * h * 4];
    let t = (frame as f32 + 0.5) / 6.0;
    let mut dot = |x: f32, y: f32, r: f32, a: f32| {
        for yy in (y - r) as i32..=(y + r) as i32 {
            for xx in (x - r) as i32..=(x + r) as i32 {
                if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h && (xx as f32 + 0.5 - x).powi(2) + (yy as f32 + 0.5 - y).powi(2) <= r * r + 0.3 {
                    let i = (yy as usize * w + xx as usize) * 4;
                    let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
                    if raw[i + 3] < a {
                        let c = if hash(xx, yy, 610) < 0.3 { [208, 230, 236] } else { [248, 252, 252] };
                        raw[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], a]);
                    }
                }
            }
        }
    };
    let foot = 80.0;
    for k in 0..15 {
        // A finger of water: where it leans, how hard it was thrown.
        let r = |n: i32| hash(k, n, 611);
        let lean = (r(1) - 0.5) * 2.0;
        let lean = lean * lean.abs().sqrt();
        let hard = (1.0 - lean.abs() * 0.62) * (0.62 + r(2) * 0.5);
        for j in 0..22 {
            let q = j as f32 / 21.0;
            let s = |n: i32| hash(k * 40 + j, n, 612);
            // Each drop left a little after the one ahead of it.
            let tt = (t * 1.12 - (1.0 - q) * 0.16).max(0.0);
            let up = hard * 250.0 * (tt - tt * tt * 1.02);
            let x = 36.0 + lean * (5.0 + tt * 34.0) + (s(1) - 0.5) * (2.0 + tt * 9.0);
            let y = foot - up * (0.35 + q * 0.65) + (s(2) - 0.5) * (2.0 + tt * 8.0);
            dot(x, y, (2.5 - tt * 2.1) * (0.5 + s(3) * 0.6), 1.35 - t * 1.15 - (1.0 - q) * 0.12);
        }
    }
    // The water it was thrown from, white at its foot.
    for k in 0..46 {
        let r = |n: i32| hash(k, n, 613);
        let x = 36.0 + (r(1) - 0.5) * (30.0 + t * 34.0);
        dot(x, foot - r(2) * 7.0 * (1.0 - t) - 1.0, 2.4 * (1.0 - t * 0.6), (1.1 - t) * (0.6 + r(3) * 0.4));
    }
    (raw, w, h)
}

/// A whale's breath: a column that leans off on the wind and thins.
fn draw_blow(frame: usize) -> (Vec<u8>, usize, usize) {
    let (w, h) = (40usize, 60usize);
    let mut raw = vec![0u8; w * h * 4];
    let t = (frame as f32 + 0.7) / 4.0;
    for y in 0..h {
        for x in 0..w {
            let up = (56.0 - y as f32) / 54.0;
            let tall = (t * 2.4).min(1.0);
            if up < 0.0 || up > tall {
                continue;
            }
            let mid = 16.0 + up * t * 9.0;
            // Two spouts, joined at the bottom: heart-shaped, like a grey whale's.
            let part = up * up * 6.0;
            let d = (x as f32 - mid - part).abs().min((x as f32 - mid + part).abs()) / (1.6 + up * 5.0);
            let n = fbm(x as f32 * 0.24, y as f32 * 0.24 + frame as f32 * 5.0, 612);
            let a = ((1.0 - d) * 1.5 + (n - 0.5) * 2.0) * (1.25 - t) * (1.0 - (up / tall - 0.7).max(0.0) * 1.6);
            if a > 0.12 {
                raw[(y * w + x) * 4..][..4].copy_from_slice(&[240, 248, 250, (a.min(0.9) * 255.0) as u8]);
            }
        }
    }
    (raw, w, h)
}

/// The mill's wheel, a sixteenth of a turn further on each frame.
fn draw_wheel(frame: usize) -> Sheet {
    let mut s = Sheet::new(60, 60);
    let turn = frame as f32 / 4.0 * std::f32::consts::TAU / 8.0;
    let at = |a: f32, r: f32| v(30.0 + a.cos() * r, 30.0 + a.sin() * r);
    s.part(|l| {
        for k in 0..64 {
            let a = k as f32 / 64.0 * std::f32::consts::TAU;
            l.limb(&[at(a, 24.0), at(a + 0.12, 24.0)], 1.3, 1.3, [124, 92, 68]);
            l.limb(&[at(a, 17.0), at(a + 0.12, 17.0)], 0.9, 0.9, [104, 76, 58]);
        }
        for k in 0..8 {
            let a = turn + k as f32 / 8.0 * std::f32::consts::TAU;
            l.limb(&[v(30.0, 30.0), at(a, 24.0)], 1.2, 1.0, [138, 104, 76]);
        }
        for k in 0..16 {
            let a = turn + k as f32 / 16.0 * std::f32::consts::TAU;
            l.limb(&[at(a, 19.0), at(a + 0.05, 28.0)], 1.5, 1.6, [150, 116, 84]);
        }
        l.blob(30.0, 30.0, 4.0, 4.0, [92, 70, 58]);
    });
    s.blob(30.0, 30.0, 1.6, 1.6, IRON);
    // Moss, and water in the buckets on the way round.
    for k in 0..60 {
        let a = hash(k, 1, 620) * std::f32::consts::TAU + turn;
        let p = at(a, 23.0 + hash(k, 2, 620) * 4.0);
        if s.get(p.x as i32, p.y as i32).is_some_and(|c| c != OUTLINE) {
            s.dot(p.x as i32, p.y as i32, if k % 3 == 0 { [150, 200, 206] } else { [100, 134, 72] });
        }
    }
    for k in 0..9 {
        rect(&mut s, 4 + k * 6, 52 + (hash(k, frame as i32, 621) * 5.0) as i32, 3, 1, [214, 234, 236]);
    }
    s
}

/// The fall at the head of the canyon, coming down, `frame` of 4.
fn draw_falls(frame: usize) -> (Vec<u8>, usize, usize) {
    let (w, h) = (36usize, 124usize);
    let mut raw = vec![0u8; w * h * 4];
    let slip = frame as f32 * 6.0;
    for y in 0..h {
        for x in 0..w {
            let t = y as f32 / h as f32;
            let wide = 9.5 + t * 4.5 + (fbm(t * 9.0, (x > 18) as i32 as f32 * 4.0, 630) - 0.5) * 4.0;
            let d = (x as f32 + 0.5 - 18.0).abs() / wide;
            let i = (y * w + x) * 4;
            if t > 0.9 {
                // Where it lands.
                let e = ((x as f32 - 18.0) / 17.0).powi(2) + ((y as f32 - 117.0) / 6.5).powi(2);
                let n = fbm(x as f32 * 0.3 + slip, y as f32 * 0.4 - slip, 631);
                if e + (n - 0.5) < 0.95 {
                    raw[i..i + 4].copy_from_slice(&if n > 0.44 { [248, 252, 252, 250] } else { [196, 226, 230, 230] });
                    continue;
                }
            }
            if d > 1.0 {
                continue;
            }
            let strand = fbm(x as f32 * 0.55, (y as f32 - slip) * 0.035, 632);
            let drop = fbm(x as f32 * 0.9, (y as f32 - slip * 2.0) * 0.12, 633);
            let k = strand * 0.62 + drop * 0.46;
            let c = if k > 0.62 { [250, 253, 253] } else if k > 0.52 { [212, 234, 238] } else if k > 0.42 { [160, 204, 214] } else { [112, 170, 184] };
            raw[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], if d > 0.86 { 190 } else { 255 }]);
        }
    }
    (raw, w, h)
}

/// One of the light's two beams: a long wedge, brightest at the lamp.
fn draw_beam() -> (Vec<u8>, usize, usize) {
    let (w, h) = (160usize, 40usize);
    let raw = (0..w * h).flat_map(|i| {
        let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 - 19.5);
        let half = 1.6 + x * 17.0;
        let a = (1.0 - (y / half).abs()).clamp(0.0, 1.0).powf(0.7) * (1.0 - x).powf(1.3);
        [255, 246, 206, (a * 150.0) as u8]
    });
    (raw.collect(), w, h)
}

// ---------------------------------------------------------------------------
// Setting it all out, and setting it going
// ---------------------------------------------------------------------------

const TAU: f32 = std::f32::consts::TAU;
const TW: f32 = WORLD_W as f32;

/// How something moves. Where everything is follows from the time alone, so nothing strays.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Riding the swell: how far up and down, and how far over it leans.
    Bob(f32, f32),
    /// Its pictures one after another, this many a second.
    Reel(f32),
    /// Thrown up where a wave meets rock.
    Spray,
    Glint,
    /// Round and round over the shore: how wide, how deep, and seconds to go round.
    Circle(f32, f32, f32),
    /// Its place in the line.
    Glide(usize),
    /// Up and down the sand with the waves: its place in the flock.
    Run(usize),
    HaulOut,
    Peep,
    /// The whale's back, its breath and its tail.
    Back,
    Breath,
    Tail,
    Leap(usize),
    Splash(usize),
    Graze,
    Stalk,
    Scuttle,
    Drift,
    /// The light, turning: this far round from the first beam.
    Beam(f32),
    Glow,
}

#[derive(Component)]
pub struct Living {
    way: Way,
    /// Where it belongs, in tiles.
    at: Vec2,
    /// Its own number between 0 and 1, so no two keep time together.
    own: f32,
    /// How far behind the waves come here.
    late: f32,
    size: Vec2,
    frames: Vec<Handle<Image>>,
    frame: usize,
}

/// Pictures that have been made already.
#[derive(Default, Clone)]
pub struct Pictures {
    things: Vec<(CoastThing, Handle<Image>, Vec2)>,
    beasts: Vec<(Beast, Vec<Handle<Image>>, Vec2)>,
    reels: Vec<(&'static str, Vec<Handle<Image>>, Vec2)>,
    /// The water's edge in the stretch now showing, smoothed, from 60 tiles before it to 60 after.
    line: Vec<f32>,
}

impl Pictures {
    fn thing(&mut self, images: &mut Assets<Image>, t: CoastThing) -> (Handle<Image>, Vec2) {
        if let Some((_, i, s)) = self.things.iter().find(|x| x.0 == t) {
            return (i.clone(), *s);
        }
        let s = draw_thing(t);
        let made = (image_of(images, s.w, s.h, s.finish()), v(s.w as f32, s.h as f32) * t.per_px());
        self.things.push((t, made.0.clone(), made.1));
        made
    }

    fn beast(&mut self, images: &mut Assets<Image>, b: Beast) -> (Vec<Handle<Image>>, Vec2) {
        if let Some((_, i, s)) = self.beasts.iter().find(|x| x.0 == b) {
            return (i.clone(), *s);
        }
        let n = BEASTS.iter().find(|x| x.0 == b).map_or(1, |x| x.1);
        let drawn: Vec<Sheet> = (0..n).map(|k| draw_beast(b, k)).collect();
        let size = v(drawn[0].w as f32, drawn[0].h as f32) * beast_px(b);
        let made: Vec<_> = drawn.iter().map(|s| image_of(images, s.w, s.h, s.finish())).collect();
        self.beasts.push((b, made.clone(), size));
        (made, size)
    }

    fn reel(&mut self, images: &mut Assets<Image>, name: &'static str) -> (Vec<Handle<Image>>, Vec2) {
        if let Some((_, i, s)) = self.reels.iter().find(|x| x.0 == name) {
            return (i.clone(), *s);
        }
        let sheet = |s: Sheet| (s.finish(), s.w, s.h);
        let drawn: Vec<(Vec<u8>, usize, usize)> = match name {
            "flag" => (0..4).map(|k| sheet(draw_flag(k))).collect(),
            "wheel" => (0..4).map(|k| sheet(draw_wheel(k))).collect(),
            "falls" => (0..4).map(draw_falls).collect(),
            "spray" => (0..6).map(draw_spray).collect(),
            "blow" => (0..4).map(draw_blow).collect(),
            "beam" => vec![draw_beam()],
            "fog" => (0..2).map(|k| crate::camp::paint_mist(130 + k)).collect(),
            "glow" => {
                let a = |i: usize| {
                    let d = v((i % 48) as f32 - 23.5, (i / 48) as f32 - 23.5).length() / 23.5;
                    ((1.0 - d).max(0.0).powf(1.8) * 255.0) as u8
                };
                vec![((0..48 * 48).flat_map(|i| [255, 248, 214, a(i)]).collect(), 48, 48)]
            }
            _ => {
                // A glint: four points of light.
                const SHAPE: [u8; 25] = [0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 1, 2, 3, 2, 1, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0];
                vec![(SHAPE.iter().flat_map(|&a| [255, 255, 246, a * 85]).collect(), 5, 5)]
            }
        };
        let big = match name {
            "flag" => CoastThing::Flag.big(),
            "wheel" => WHEEL_BIG,
            _ => 1.0,
        };
        let size = v(drawn[0].1 as f32, drawn[0].2 as f32) * THING_SCALE * big;
        let made: Vec<_> = drawn.into_iter().map(|(raw, w, h)| image_of(images, w, h, raw)).collect();
        self.reels.push((name, made.clone(), size));
        (made, size)
    }

    /// The water's edge at a column, without its small ins and outs.
    fn edge(&self, x: f32) -> f32 {
        let k = (x + 60.0).clamp(0.0, self.line.len() as f32 - 1.001);
        let i = k as usize;
        self.line[i] + (self.line[i + 1] - self.line[i]) * k.fract()
    }
}

/// Units to a pixel of a creature's picture: how big it is beside a person (see
/// [`worldbox_core::village::scale`]), the smallest a little bigger than life, to be seen at all.
pub(crate) fn beast_px(b: Beast) -> f32 {
    match b {
        Whale => 1.0,
        Flukes => 0.8,
        Dolphin => 0.55,
        SeaLion | Seal => 0.42,
        Gull | Pelican => 0.4,
        Bull | Cow => 0.36,
        Otter | Heron | Egret | Piper => 0.3,
        Crab => 0.28,
    }
}

pub(crate) use crate::render::depth;

/// How big the mill's wheel's shown.
const WHEEL_BIG: f32 = 0.8;

/// Above everything on the ground.
pub(crate) const ALOFT: f32 = 2.6;

pub(crate) fn lay_out(commands: &mut Commands, images: &mut Assets<Image>, pics: &mut Pictures, root: Entity, part: usize, world: &World) {
    let x0 = part as f32 * TW;
    let edge = |x: f32| shore(x0 + x).water;
    let rough: Vec<f32> = (-66..WORLD_W as i32 + 67).map(|x| edge(x as f32)).collect();
    pics.line = rough.windows(13).map(|w| w.iter().sum::<f32>() / 13.0).collect();
    let mut still: Vec<(Sprite, Transform)> = Vec::new();
    let mut lively: Vec<(Living, f32)> = Vec::new();
    let r = |n: i32, k: i32| hash(n, k, 700 + part as u32);
    let mut live = |way: Way, at: Vec2, own: f32, (frames, size): (Vec<Handle<Image>>, Vec2), z: f32| {
        let late = behind(x0 + at.x, at.y, (at.y - edge(at.x)).max(0.0));
        lively.push((Living { way, at, own, late, size, frames, frame: usize::MAX }, z));
    };
    let one = |(image, size): (Handle<Image>, Vec2)| (vec![image], size);

    // What stands about.
    for (n, p) in coast_props(part, world).iter().enumerate() {
        let n = n as i32;
        let at = v(p.x, p.y);
        match p.thing {
            CoastThing::Flag => live(Way::Reel(6.0), at, r(n, 1), pics.reel(images, "flag"), depth(p.y)),
            CoastThing::Boat(0 | 1) => live(Way::Bob(1.5, 0.028), at, r(n, 1), one(pics.thing(images, p.thing)), depth(p.y)),
            CoastThing::Buoy => live(Way::Bob(2.4, 0.13), at, r(n, 1), one(pics.thing(images, p.thing)), depth(p.y)),
            CoastThing::Kelp(_) => {
                live(Way::Bob(1.2, 0.012), at, r(n, 1), one(pics.thing(images, p.thing)), 0.58);
                for k in 0..2 {
                    let at = at + v(-3.0 + k as f32 * 5.0 + r(n, 2 + k), -0.6 + r(n, 4 + k) * 1.4);
                    live(Way::Reel(1.1), at, r(n, 6 + k), pics.beast(images, Otter), 0.59);
                }
            }
            _ => {
                let (image, size) = pics.thing(images, p.thing);
                let foot = tile_to_world(p.x, p.y);
                let flat = matches!(p.thing, CoastThing::TidePool(_));
                still.push((
                    Sprite { image, custom_size: Some(size), flip_x: p.flip && !matches!(p.thing, CoastThing::TrailSign(_)), ..default() },
                    Transform::from_xyz(foot.x, foot.y + size.y * 0.5 - 2.0, if flat { 1.2 } else { depth(p.y) }),
                ));
                if p.thing == CoastThing::Lighthouse {
                    let lamp = v(p.x, p.y + 0.2 - (186.0 - 42.0) * p.thing.per_px() / 10.0);
                    for k in 0..2 {
                        live(Way::Beam(k as f32 * 0.5), lamp, depth(p.y), pics.reel(images, "beam"), depth(p.y) - 0.0004);
                    }
                    live(Way::Glow, lamp, 0.0, pics.reel(images, "glow"), crate::night::SHINING_Z + 0.01);
                }
            }
        }
    }

    // The rocks, and the sea breaking on them.
    for (n, k) in rocks(part).enumerate() {
        let (s, below) = draw_rock(&k, goldness(x0 + k.x));
        let size = v(s.w as f32, s.h as f32) * THING_SCALE;
        let foot = tile_to_world(k.x, k.y);
        let image = image_of(images, s.w, s.h, s.finish());
        still.push((
            Sprite { image, custom_size: Some(size), ..default() },
            Transform::from_xyz(foot.x, foot.y + size.y * 0.5 - below * THING_SCALE, depth(k.y + k.ry * 0.4)),
        ));
        for (j, (fx, fy, hw, hd)) in k.feet().into_iter().enumerate() {
            if j == 1 && k.sort != RockSort::Arch {
                break;
            }
            let (frames, size) = pics.reel(images, "spray");
            let big = (0.5 + hw * 0.17).min(1.3) * if k.sort == RockSort::Shelf { 0.6 } else { 1.0 };
            live(Way::Spray, v(fx - hw * 0.25, fy + hd * 0.85), r(n as i32, 20 + j as i32), (frames, size * big), depth(fy + hd));
        }
        if k.sort == RockSort::Shelf {
            for j in 0..6 {
                let q = r(j, 30 + n as i32);
                let at = v(k.x + (j as f32 - 2.4) * k.rx * 0.3 + q, k.y - k.tall + (r(j, 31) - 0.3) * k.ry * 0.9 + 0.7);
                live(Way::HaulOut, at, q, pics.beast(images, SeaLion), depth(k.y + k.ry * 0.5) + 0.0002 * at.y);
            }
        }
    }
    // And on the foot of the cliffs.
    let mut x = 5.0 + r(0, 40) * 6.0;
    while x < TW - 4.0 {
        let s = shore(x0 + x);
        if s.rocky > 0.55 {
            let (frames, size) = pics.reel(images, "spray");
            live(Way::Spray, v(x, s.water + 0.5), r(x as i32, 41), (frames, size * (0.6 + r(x as i32, 42) * 0.55)), depth(s.water + 0.4));
        }
        x += 7.0 + r(x as i32, 43) * 7.0;
    }

    // Light on the water.
    for n in 0..80 {
        live(Way::Glint, v(0.0, 0.0), r(n, 50), pics.reel(images, "glint"), 0.57);
    }

    // Birds.
    for n in 0..if part == OLD_ORCHARD { 10 } else { 7 } {
        let x = if part == OLD_ORCHARD && n < 5 { 104.0 + r(n, 60) * 16.0 } else { 12.0 + (n as f32 + r(n, 61)) / 7.0 * 216.0 };
        let y = if part == OLD_ORCHARD && n < 5 { 108.0 } else { edge(x) } + r(n, 62) * 8.0 - 3.0;
        let way = Way::Circle(7.0 + r(n, 63) * 11.0, 3.0 + r(n, 64) * 5.0, 20.0 + r(n, 65) * 22.0);
        live(way, v(x, y), r(n, 66), pics.beast(images, Gull), ALOFT);
    }
    for n in 0..8 {
        live(Way::Glide(n), Vec2::ZERO, r(0, 67), pics.beast(images, Pelican), ALOFT + 0.001);
    }
    let sandy: Vec<f32> = (16..224).step_by(8).map(|x| x as f32).filter(|&x| (-1..=1).all(|k| shore(x0 + x + k as f32 * 7.0).beach() > 4.5)).collect();
    for flock in 0..2 {
        if sandy.is_empty() {
            break;
        }
        let x = sandy[(r(flock, 70) * sandy.len() as f32) as usize % sandy.len()];
        for n in 0..8 {
            live(Way::Run(n), v(x, 0.0), r(flock, 71), pics.beast(images, Piper), 0.0);
        }
    }

    // In the water.
    for n in 0..3 {
        live(Way::Peep, Vec2::ZERO, r(n, 72), pics.beast(images, Seal), 0.0);
    }
    let own = (part as f32 * 0.37).fract();
    live(Way::Back, Vec2::ZERO, own, pics.beast(images, Whale), 0.0);
    live(Way::Tail, Vec2::ZERO, own, pics.beast(images, Flukes), 0.0);
    live(Way::Breath, Vec2::ZERO, own, pics.reel(images, "blow"), 0.0);
    for n in 0..4 {
        live(Way::Leap(n), Vec2::ZERO, own, pics.beast(images, Dolphin), 0.0);
        let (frames, size) = pics.reel(images, "spray");
        live(Way::Splash(n), Vec2::ZERO, own, (frames, size * 0.42), 0.0);
    }

    // On the sand.
    for n in 0..7 {
        if sandy.is_empty() {
            break;
        }
        let x = sandy[(r(n, 74) * sandy.len() as f32) as usize % sandy.len()] + r(n, 75) * 8.0;
        let s = shore(x0 + x);
        live(Way::Scuttle, v(x, s.foot + s.beach() * (0.4 + r(n, 76) * 0.3)), r(n, 77), pics.beast(images, Crab), 0.0);
    }

    let props = coast_props(part, world);
    let open = |x: f32, y: f32, w: i32, h: i32| {
        (-h..=h).all(|j| {
            (-w..=w).all(|i| {
                let (x, y) = (x as i32 + i, y as i32 + j);
                (0..WORLD_W as i32).contains(&x) && (0..WORLD_H as i32).contains(&y) && matches!(world.tile(x as usize, y as usize), TileKind::Plains | TileKind::Wildflowers | TileKind::Sand | TileKind::Path)
            })
        }) && !props.iter().any(|p| (p.x - x).abs() < 5.0 && (p.y - y).abs() < 3.0)
    };
    if part == ELK_PRAIRIE {
        // A herd on the grass, a few of them down on the sand.
        let mut herd: Vec<Vec2> = Vec::new();
        for n in 0..900 {
            if herd.len() >= 17 {
                break;
            }
            let on_sand = herd.len() >= 13;
            let x = 34.0 + r(n, 80) * 168.0;
            let s = shore(x0 + x);
            let y = if on_sand { s.foot + s.beach() * (0.2 + r(n, 81) * 0.3) } else { 28.0 + r(n, 81) * 40.0 };
            if (on_sand && s.beach() > 7.0 || !on_sand && y < s.edge - 4.0 && open(x, y, 4, 2)) && herd.iter().all(|h| (h.x - x).abs() > 7.0 || (h.y - y).abs() > 3.6) {
                herd.push(v(x, y));
            }
        }
        for (n, at) in herd.into_iter().enumerate() {
            live(Way::Graze, at, r(n as i32, 82), pics.beast(images, if n % 5 == 0 { Bull } else { Cow }), 0.0);
        }
    }
    if part == MILL_CREEK {
        live(Way::Reel(5.0), v(MILL_WHEEL.0, MILL_WHEEL.1), 0.0, pics.reel(images, "wheel"), depth(MILL_WHEEL.1));
        let mut found = 0;
        for n in 0..300 {
            let (x, y) = (LAGOON.0 + (r(n, 85) - 0.5) * LAGOON.2 * 2.2, LAGOON.1 + (r(n, 86) - 0.5) * LAGOON.3 * 2.2);
            if found < 8 && (-1.1..-0.3).contains(&off_fresh_water(part, x, y)) {
                found += 1;
                live(Way::Stalk, v(x, y), r(n, 87), pics.beast(images, if found % 3 == 0 { Egret } else { Heron }), 0.0);
            }
        }
    }
    if part == FERN_CANYON {
        let foot = canyon(part, WATERFALL.0).map_or(WATERFALL.1, |c| c.foot + 0.6);
        live(Way::Reel(8.0), v(WATERFALL.0, foot), 0.0, pics.reel(images, "falls"), depth(foot - 1.0));
    }

    // Fog: a bank of it always lying out to sea, and more ashore where it comes in.
    let ashore = match part {
        ELK_PRAIRIE => 9,
        NORTH_RIDGE | FERN_CANYON => 5,
        _ => 2,
    };
    for n in 0..8 + ashore {
        let out = n < 8;
        let (frames, size) = pics.reel(images, "fog");
        let y = if out { 145.0 + r(n, 90) * 6.0 } else if part == ELK_PRAIRIE { 18.0 + r(n, 90) * 52.0 } else { edge(120.0) - 22.0 + r(n, 90) * 34.0 };
        let big = if out { v(4.6, 2.4) } else { v(2.4 + r(n, 91) * 1.8, 1.0 + r(n, 92) * 0.7) };
        let at = v(if out { n as f32 * 36.0 } else { r(n, 93) * 300.0 }, y);
        live(Way::Drift, at, r(n, 94), (vec![frames[n as usize % 2].clone()], size * big), 2.507 + n as f32 * 0.00002);
    }

    commands.entity(root).with_children(|kids| {
        for it in still {
            kids.spawn(it);
        }
        for (l, z) in lively {
            let at = tile_to_world(l.at.x, l.at.y);
            let stands = matches!(l.way, Way::Bob(..) | Way::Reel(_)) && z > 1.0;
            let y = at.y + if stands { l.size.y * 0.5 - 2.0 } else { 0.0 };
            let anchor = if matches!(l.way, Way::Beam(_)) { Anchor::CenterLeft } else { Anchor::Center };
            kids.spawn((
                Sprite { image: l.frames[0].clone(), custom_size: Some(l.size), anchor, ..default() },
                Transform::from_xyz(at.x, y, z),
                Visibility::Hidden,
                l,
            ));
        }
    });
}

/// Where a whale is in its round, `t` seconds in: which rise this is and how long since it came up,
/// if it's up; or how long its tail has been in the air.
#[derive(PartialEq, Debug)]
enum Whaling {
    Up(f32, f32),
    Tail(f32),
    Down,
}

const WHALE_ROUND: f32 = 52.0;

fn whaling(t: f32) -> Whaling {
    for (from, long) in [(0.0, 6.0), (9.5, 5.5), (18.5, 4.4)] {
        if t >= from && t < from + long {
            return Whaling::Up(t - from, long);
        }
    }
    if (22.9..26.7).contains(&t) {
        return Whaling::Tail(t - 22.9);
    }
    Whaling::Down
}

/// Keeps it all going. It hides with the rest of the coast while a building's inside fills the view.
pub fn live_on_the_coast(time: Res<Time>, sandbox: Res<SandboxRes>, scene: Res<CoastScene>, mut all: Query<(&mut Living, &mut Transform, &mut Sprite, &mut Visibility)>) {
    let Some(part) = scene.showing else { return };
    if sandbox.selected_home.is_some() {
        return;
    }
    let t = time.elapsed_secs();
    let x0 = part as f32 * TW;
    let line = |x: f32| scene.life.edge(x);
    for (mut l, mut tf, mut sprite, mut vis) in &mut all {
        let (own, home, size) = (l.own, l.at, l.size);
        let roll = |n: i32, k: i32| hash(n, k + (own * 9973.0) as i32, 710);
        // Where its foot is in tiles, how far off the ground in world units, which way it faces,
        // its picture; or nothing, if it can't be seen.
        let put = |tf: &mut Transform, x: f32, y: f32, up: f32| {
            let at = tile_to_world(x, y);
            tf.translation = Vec3::new(at.x, at.y + size.y * 0.5 - 2.0 + up, depth(y));
        };
        let wings = |beat: f32| [0usize, 1, 2, 1][(beat * 4.0).rem_euclid(4.0) as usize];
        let frame: Option<usize> = match l.way {
            Way::Bob(high, lean) => {
                let swell = (t / PERIOD + l.late) * TAU;
                let at = tile_to_world(home.x, home.y);
                let stands = if tf.translation.z > 1.0 { size.y * 0.5 - 2.0 } else { 0.0 };
                tf.translation.y = at.y + stands + swell.sin() * high + (t * 1.7 + own * 9.0).sin() * high * 0.3;
                tf.rotation = Quat::from_rotation_z((swell + 1.2).cos() * lean + (t * 1.3 + own * 20.0).sin() * lean * 0.5);
                Some(0)
            }
            Way::Reel(fps) => Some(((t + own * 7.0) * fps) as usize % l.frames.len()),
            Way::Spray => {
                let w = t / PERIOD + l.late;
                let (wave, p) = (w.floor() as i32, w.rem_euclid(1.0));
                // Not every wave is big enough.
                let big = roll(wave, 1);
                let k = (p - 0.01) / 0.2;
                (big > 0.42 && (0.0..1.0).contains(&k)).then(|| {
                    let s = size * (0.62 + big * 0.5);
                    sprite.custom_size = Some(s);
                    let at = tile_to_world(home.x, home.y);
                    tf.translation.x = at.x;
                    tf.translation.y = at.y + s.y * 0.46 - 2.0;
                    (k * 6.0) as usize
                })
            }
            Way::Glint => {
                let beat = t / (1.6 + own * 2.4) + own * 50.0;
                let (n, p) = (beat.floor() as i32, beat.fract());
                let x = roll(n, 2) * TW;
                let y = line(x) + 7.0 + roll(n, 3) * (WORLD_H as f32 - line(x) - 7.0);
                let at = tile_to_world(x, y);
                tf.translation.x = at.x;
                tf.translation.y = at.y;
                let shine = (p * std::f32::consts::PI).sin().powi(3);
                sprite.color = Color::srgba(1.0, 1.0, 1.0, shine * 0.9);
                sprite.custom_size = Some(size * (0.6 + shine * 1.1));
                (y < WORLD_H as f32 - 1.0).then_some(0)
            }
            Way::Circle(wide, deep, secs) => {
                let spin = if own > 0.5 { 1.0 } else { -1.0 };
                let a = (t / secs + own) * TAU * spin;
                let wander = v((t * 0.05 + own * 30.0).sin() * 9.0, (t * 0.07 + own * 50.0).sin() * 3.0);
                let at = tile_to_world(home.x + a.cos() * wide + wander.x, home.y + a.sin() * deep + wander.y);
                tf.translation.x = at.x;
                tf.translation.y = at.y + 42.0 + (t * 0.6 + own * 20.0).sin() * 9.0;
                let going = -a.sin() * spin;
                sprite.flip_x = going < 0.0;
                tf.rotation = Quat::from_rotation_z(-a.cos() * spin * deep / wide * 0.5 * going.signum());
                // A few beats, then a long glide.
                let r = (t * 0.23 + own * 8.0).fract();
                Some(if r < 0.36 { wings(t * 2.6 + own) } else { 1 })
            }
            Way::Glide(n) => {
                let over = 330.0;
                let x = (t * 8.5 + own * over).rem_euclid(over) - 40.0 - n as f32 * 3.1;
                let low = (t * 0.5 - n as f32 * 0.34).sin();
                let at = tile_to_world(x, line(x) + 6.5 + n as f32 * 0.12);
                tf.translation.x = at.x;
                tf.translation.y = at.y + 13.0 + low * 5.0;
                // The beat passes back down the line from the leader.
                let r = (t * 0.27 - n as f32 * 0.045).rem_euclid(1.0);
                (-4.0..TW + 4.0).contains(&x).then(|| if r < 0.4 { wings(t * 1.7 - n as f32 * 0.2) } else { 1 })
            }
            Way::Run(n) => {
                let k = n as i32;
                let along = (t * 0.045 + own * 20.0).sin() * 11.0 + home.x;
                let x = along + (n as f32 - 3.5) * 1.05 + (roll(k, 4) - 0.5) * 0.9 + (t * 0.31 + roll(k, 5) * 9.0).sin() * 0.6;
                let water = shore(x0 + x).water;
                let (now, next) = (wash_at(t + 0.45, x0 + x, water), wash_at(t + 0.6, x0 + x, water));
                let y = water - now - 0.55 - roll(k, 6) * 1.1;
                put(&mut tf, x, y, 0.0);
                sprite.flip_x = roll(k + (t / 3.7 + roll(k, 7) * 3.0) as i32 * 13, 8) < 0.5;
                Some(if (next - now).abs() > 0.03 { (t * 14.0 + n as f32) as usize % 2 } else if (t * 2.3 + roll(k, 9) * 5.0).fract() < 0.55 { 2 } else { 1 })
            }
            Way::HaulOut => {
                let at = tile_to_world(home.x, home.y);
                tf.translation.x = at.x;
                tf.translation.y = at.y + size.y * 0.3;
                sprite.flip_x = own < 0.5;
                let beat = t / 7.0 + own * 11.0;
                let mood = roll(beat.floor() as i32, 10);
                Some(if mood < 0.52 { 0 } else if mood < 0.8 { 1 } else { 1 + (t * 2.6).fract().round() as usize })
            }
            Way::Peep => {
                let beat = t / 15.0 + own * 9.0;
                let (n, p) = (beat.floor() as i32, beat.fract() * 15.0);
                let x = 14.0 + roll(n, 11) * (TW - 28.0) + p * (roll(n, 12) - 0.5) * 0.5;
                let y = line(x) + 9.0 + roll(n, 13) * 7.0;
                put(&mut tf, x, y, (t * 1.9 + own * 7.0).sin());
                sprite.flip_x = roll(n, 14) < 0.5;
                (p < 9.0).then_some((p < 0.5 || p > 8.3) as usize)
            }
            Way::Back | Way::Breath | Way::Tail => {
                let round = t / WHALE_ROUND + own;
                let (n, s) = (round.floor() as i32, round.fract() * WHALE_ROUND);
                let dir = if roll(n, 15) < 0.5 { 1.0 } else { -1.0 };
                let x = 50.0 + roll(n, 16) * 140.0 + dir * (s - 13.0) * 1.3;
                let y = (line(x) + 27.0 + roll(n, 17) * 8.0).min(142.0);
                sprite.flip_x = dir < 0.0;
                match (l.way, whaling(s)) {
                    (Way::Back, Whaling::Up(s, long)) => {
                        put(&mut tf, x, y, 0.0);
                        // Fading as it slips under.
                        sprite.color = Color::srgba(1.0, 1.0, 1.0, (s * 2.0).min((long - s) * 2.0).clamp(0.0, 1.0));
                        Some(if s < 0.8 || s > long - 0.8 { 0 } else if s < long * 0.5 { 1 } else { 2 })
                    }
                    (Way::Breath, Whaling::Up(s, _)) if s > 0.7 => {
                        put(&mut tf, x + dir * 2.6, y - 0.6, 9.0);
                        let k = ((s - 0.7) / 0.5) as usize;
                        (k < 4).then_some(k)
                    }
                    (Way::Tail, Whaling::Tail(s)) => {
                        put(&mut tf, x - dir * 3.0, y, 0.0);
                        sprite.color = Color::srgba(1.0, 1.0, 1.0, ((3.8 - s) * 1.6).clamp(0.0, 1.0));
                        Some(if s < 0.7 { 0 } else if s < 2.7 { 1 } else { 2 })
                    }
                    _ => None,
                }
            }
            Way::Leap(n) | Way::Splash(n) => {
                let round = t / 44.0 + own + 0.4;
                let (k, s) = (round.floor() as i32, round.fract() * 44.0);
                let dir = if roll(k, 18) < 0.5 { 1.0 } else { -1.0 };
                let swum = -24.0 + s * 9.0 - n as f32 * 4.3;
                let x = if dir > 0.0 { swum } else { TW - swum };
                let y = (line(x) + 18.0 + roll(k, 19) * 7.0 + n as f32 * 1.3).min(143.0);
                let leap = s / 2.5 - n as f32 * 0.21;
                let p = leap.rem_euclid(1.0) / 0.46;
                sprite.flip_x = dir < 0.0;
                let here = (2.0..TW - 2.0).contains(&x);
                if matches!(l.way, Way::Leap(_)) {
                    put(&mut tf, x, y, 4.0 * p * (1.0 - p) * 30.0 - 6.0);
                    tf.rotation = Quat::from_rotation_z((1.0 - 2.0 * p) * 0.85 * dir);
                    (here && p < 1.0).then_some(0)
                } else {
                    // Where it went in.
                    let since = leap.rem_euclid(1.0) - 0.43;
                    put(&mut tf, x - dir * since * 2.5 * 9.0, y, 0.0);
                    (here && (0.0..0.36).contains(&since)).then(|| (since / 0.06) as usize)
                }
            }
            Way::Graze => {
                let long = 15.0 + own * 9.0;
                let beat = t / long + own * 7.0;
                let (n, s) = (beat.floor() as i32, beat.fract() * long);
                let spot = |n: i32| home + v((roll(n, 20) - 0.5) * 6.4, (roll(n, 21) - 0.5) * 3.0);
                let (a, b) = (spot(n - 1), spot(n));
                let walk = ((b - a).length() / 1.05).max(0.5);
                let p = a.lerp(b, (s / walk).min(1.0));
                put(&mut tf, p.x, p.y, 0.0);
                sprite.flip_x = b.x < a.x;
                Some(if s < walk { [2, 1, 3, 1][(t * 4.6 + own * 4.0) as usize % 4] } else { (roll(n * 3 + (s / 4.0) as i32, 22) < 0.3) as usize })
            }
            Way::Stalk => {
                put(&mut tf, home.x, home.y, 0.0);
                sprite.flip_x = own < 0.5;
                let beat = t / 3.4 + own * 13.0;
                let mood = roll(beat.floor() as i32, 23);
                Some(if mood < 0.6 { 0 } else if mood < 0.88 { 1 } else if beat.fract() < 0.3 { 2 } else { 1 })
            }
            Way::Scuttle => {
                let beat = t / 4.2 + own * 17.0;
                let (n, s) = (beat.floor() as i32, beat.fract() * 4.2);
                let spot = |n: i32| home.x + (roll(n, 24) - 0.5) * 4.0;
                let k = (s / 0.9).min(1.0);
                put(&mut tf, spot(n - 1) + (spot(n) - spot(n - 1)) * k, home.y, 0.0);
                Some(if k < 1.0 { (t * 16.0) as usize % 2 } else { 0 })
            }
            Way::Drift => {
                let out = home.y > 140.0;
                let x = (home.x + t * (0.5 + own * 0.7)).rem_euclid(300.0) - 30.0;
                let at = tile_to_world(x, home.y + (t * 0.11 + own * 20.0).sin() * 1.6);
                tf.translation.x = at.x;
                tf.translation.y = at.y;
                let edge = ((x + 30.0).min(270.0 - x) / 26.0).clamp(0.0, 1.0);
                let a = if out { 0.9 } else { 0.62 + 0.24 * (t * 0.17 + own * 30.0).sin() };
                sprite.color = Color::srgba(0.95, 0.97, 1.0, a * edge);
                Some(0)
            }
            Way::Beam(round) => {
                let a = (t / 12.0 + round).fract() * TAU;
                // Seen from above and to the south, so it's foreshortened coming and going.
                let d = v(a.cos(), a.sin() * 0.46);
                let away = a.sin() > 0.0;
                tf.rotation = Quat::from_rotation_z(d.y.atan2(d.x));
                sprite.custom_size = Some(v(430.0 * d.length(), 74.0 * (0.62 + 0.5 * a.sin().abs())));
                // After dark it shines through the night.
                let dark = crate::night::darkness_now() > 0.0;
                tf.translation.z = if dark { crate::night::SHINING_Z } else if away { own - 0.0004 } else { ALOFT - 0.002 };
                sprite.color = Color::srgba(1.0, 1.0, 1.0, if away { 0.7 } else { 0.9 });
                Some(0)
            }
            Way::Glow => {
                let a = (t / 12.0).fract() * TAU;
                let full = a.sin().abs().powi(14);
                sprite.custom_size = Some(size * (0.75 + full * 1.9));
                sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.55 + full * 0.45);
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
    use worldbox_core::village::{coast::COAST_SLUGS, Spot};

    fn save(name: &str, s: &Sheet) {
        let inked = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y).is_some()).count();
        assert!(inked * 9 > s.w * s.h, "{name} is nearly empty");
        if let Ok(dir) = std::env::var("ART_OUT") {
            std::fs::write(format!("{dir}/coast-{name}-{}x{}.rgba", s.w, s.h), s.finish()).unwrap();
        }
    }

    #[test]
    fn the_things_along_the_coast_are_drawn() {
        let mut seen = Vec::new();
        for (part, slug) in COAST_SLUGS.iter().enumerate() {
            let world = World::generate_area(7, Spot::from_slug(slug).unwrap());
            for p in coast_props(part, &world) {
                if !seen.contains(&p.thing) {
                    seen.push(p.thing);
                    save(&format!("{:?}", p.thing).replace(['(', ')'], "_"), &draw_thing(p.thing));
                }
            }
            for (k, r) in rocks(part).enumerate() {
                save(&format!("rock{part}{k}"), &draw_rock(&r, goldness((part * WORLD_W) as f32 + r.x)).0);
            }
        }
        assert!(seen.len() > 40, "{}", seen.len());
        for (b, frames) in BEASTS {
            // The seal's second picture is only the ring it left on the water.
            for k in (0..frames).filter(|&k| (b, k) != (Seal, 1)) {
                save(&format!("beast{b:?}{k}"), &draw_beast(b, k));
            }
        }
        for k in 0..4 {
            save(&format!("wheel{k}"), &draw_wheel(k));
            save(&format!("flag{k}"), &draw_flag(k));
        }
        if let Ok(dir) = std::env::var("ART_OUT") {
            let raws = (0..6).map(|k| (format!("spray{k}"), draw_spray(k))).chain((0..4).map(|k| (format!("blow{k}"), draw_blow(k))));
            for (name, (raw, w, h)) in raws.chain((0..4).map(|k| (format!("falls{k}"), draw_falls(k)))).chain([("beam".into(), draw_beam())]) {
                std::fs::write(format!("{dir}/coast-fx{name}-{w}x{h}.rgba"), raw).unwrap();
            }
        }
    }

    #[test]
    fn the_whale_comes_up_three_times_then_shows_its_tail() {
        let mut seen = Vec::new();
        for k in 0..(WHALE_ROUND * 20.0) as i32 {
            let now = match whaling(k as f32 / 20.0) {
                Whaling::Up(..) => 'u',
                Whaling::Tail(_) => 't',
                Whaling::Down => '-',
            };
            if seen.last() != Some(&now) {
                seen.push(now);
            }
        }
        assert_eq!(seen.iter().collect::<String>(), "u-u-ut-");
    }
}
