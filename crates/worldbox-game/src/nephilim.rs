//! The great crater in Dry Gulch and the ancient Nephilim that crawl out of it.
//!
//! The crater's ground is set by the world (core village/crater.rs); this paints it as one
//! picture over that ground: thrown-out rock and rays round it, a pale rim, walls of banded
//! rock lit from the north-west, a cracked ash floor with embers in the cracks, and the black
//! pit at the heart, which breathes a dull red glow. Out of the pit come the Nephilim: giants
//! three times a person's height. Each rises out of the dark, crawls up the crater wall on all
//! fours, stands at the rim and lumbers about the gulch for a while, then goes back and down.
//!
//! They walk the Nephilim Forest as well (four areas; core village/deep_woods.rs), among redwoods packed so thick that
//! only their heads and shoulders show, except where they stop in the glades. There is no pit
//! there: the same few are always about.
//!
//! And they have moved into the abandoned logging town in Walnut Grove (core
//! village/logging_town.rs), more of them than anywhere: some on foot in the lanes, some prowling
//! on all fours between the ruins and the stumps.
//!
//! They have the deserted town at Granite Falls too (core village/ghost_town.rs): along Main Street,
//! among the graves, down by the falls (ghost.rs draws the rest of the place).
//!
//! And they have the run of Cold Crown, the ski resort (core village/ski_resort.rs): white with rime,
//! wandering its four worlds on foot, runs and all (ski.rs draws the rest of the place).
//!
//! Like the critters they are scenery, drawn by each viewer's page.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::village::crater::{
    crater_depth, CRATER_R, CRATER_X, CRATER_Y, EJECTA_OUTER, FLOOR_EDGE, PIT_EDGE, RIM_CREST, RIM_OUTER,
};
use worldbox_core::village::deep_woods::{glade_depth, glades, in_forest, Glade, FIRST};
use worldbox_core::village::ghost_town::is_ghost_town;
use worldbox_core::village::logging_town::{by_a_building, is_logging_town};
use worldbox_core::village::ski_mountain::Which;
use worldbox_core::village::ski_resort::quarter_of;
use worldbox_core::village::{travel, Spot};
use worldbox_core::{TileKind, WORLD_H, WORLD_W};

use crate::render::{depth, WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_report_nephilim(s) { if (typeof window !== 'undefined') window.__wbNephilim = String(s); }
export function wb_report_art(s) { if (typeof window !== 'undefined') window.__wbNephilimArt = String(s).split(' '); }
"#)]
extern "C" {
    fn wb_report_nephilim(s: &str);
    fn wb_report_art(s: &str);
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_report_nephilim(_s: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_report_art(_s: &str) {}

/// The giants' pictures as PNG data URLs (window.__wbNephilimArt), for looking at them closely.
fn art_urls(poses: &[(Vec<u8>, usize, usize)]) -> String {
    poses
        .iter()
        .map(|(raw, w, h)| {
            let mut out = Vec::new();
            {
                let mut enc = png::Encoder::new(&mut out, *w as u32, *h as u32);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                if let Ok(mut wr) = enc.write_header() {
                    let _ = wr.write_image_data(raw);
                }
            }
            format!("data:image/png;base64,{}", worldbox_core::b64_encode(&out))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Picture pixels per tile for the crater (trees are ~11, the ground 16).
const CRATER_PX: f32 = 12.0;
/// Half the crater picture's width, in tiles.
const HALF: f32 = 44.0;
/// World units per pixel for the giants (people are 0.8).
const GIANT_SCALE: f32 = 1.2;
/// How many walk the gulch at once.
const MOST: usize = 4;
/// How much bigger the ones in the deep woods are, to stand over the old trees there.
const WOODS_GROWTH: f32 = 1.25;
/// How many live in the deep woods.
const IN_WOODS: usize = 9;
/// The part of the forest they're first seen in: the next one on from [`FIRST`].
const MET_IN: &str = "quarry-hill";
/// How many have moved into the logging town, and how many of those go about on all fours.
const IN_CAMP: usize = 15;
const PROWLERS: usize = 6;
/// How many have the run of the deserted town, and how many of those go about on all fours.
const IN_TOWN: usize = 18;
const TOWN_PROWLERS: usize = 7;
/// How many wander each of the ski resort's worlds, and how many of those go about on all fours.
const IN_RESORT: usize = 16;
const RESORT_PROWLERS: usize = 5;

pub(crate) fn tile_to_world(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

// ── A little noise ─────────────────────────────────────────────────────────────

pub(crate) fn hash(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65535.0
}

fn vnoise(x: f32, y: f32, salt: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let a = hash(ix, iy, salt);
    let b = hash(ix + 1, iy, salt);
    let c = hash(ix, iy + 1, salt);
    let d = hash(ix + 1, iy + 1, salt);
    a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
}

pub(crate) fn fbm(x: f32, y: f32, salt: u32) -> f32 {
    vnoise(x, y, salt) * 0.55 + vnoise(x * 2.1, y * 2.1, salt + 1) * 0.3 + vnoise(x * 4.3, y * 4.3, salt + 2) * 0.15
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

// ── The crater picture ─────────────────────────────────────────────────────────

/// Height of the ground (in tiles) at a crater depth: the walls fall in terraces from a rim a
/// little above the land round it to a ledge ~22 tiles down at the mouth of the shaft.
fn height(d: f32) -> f32 {
    if d < FLOOR_EDGE {
        -22.0
    } else if d < RIM_CREST {
        let t = (d - FLOOR_EDGE) / (RIM_CREST - FLOOR_EDGE);
        // Five terraces: flat ledges and steep drops between them.
        let x = t * 5.0;
        let stairs = (x.floor() + smooth((x.fract() - 0.5) / 0.5)) / 5.0;
        -22.0 + 23.2 * (0.35 * t + 0.65 * stairs).powf(1.3)
    } else {
        1.2 * (-((d - RIM_CREST) / 0.11).powi(2)).exp()
    }
}

const STRATA: [[f32; 3]; 6] = [
    [146.0, 108.0, 76.0],
    [124.0, 92.0, 70.0],
    [166.0, 132.0, 94.0],
    [112.0, 88.0, 76.0],
    [158.0, 124.0, 84.0],
    [134.0, 112.0, 94.0],
];

/// The light from the sun (north-west, high).
fn sun() -> Vec3 {
    Vec3::new(-0.5, -0.62, 0.6).normalize()
}

/// One pixel of the crater picture at (u, v) tiles; None where it's see-through.
fn crater_pixel(u: f32, v: f32) -> Option<[u8; 4]> {
    let d = crater_depth(u, v);
    let ang = (v - CRATER_Y).atan2(u - CRATER_X);
    let n = fbm(u * 0.35, v * 0.35, 7);
    let grain = hash((u * CRATER_PX) as i32, (v * CRATER_PX) as i32, 3);

    // Thrown-out rock: thick by the rim, thinning to blotches and rays out on the grass.
    if d >= RIM_OUTER {
        let rays = (0.5 + 0.5 * (ang * 13.0 + n * 3.0).sin()).powf(3.0);
        let reach = 1.18 + 0.2 * n + 0.22 * rays;
        let fade = 1.0 - smooth((d - RIM_OUTER) / (reach - RIM_OUTER).max(0.05));
        let cover = fade * (0.55 + 0.6 * vnoise(u * 1.3, v * 1.3, 11));
        if cover < 0.5 + 0.18 * grain || d > EJECTA_OUTER + 0.1 {
            return None;
        }
        let base = mix([176.0, 154.0, 118.0], [150.0, 132.0, 104.0], n);
        let rock = grain > 0.93;
        let c = if rock { [118.0, 106.0, 96.0] } else { base };
        return Some(shaded(c, u, v, d, grain));
    }

    if d < PIT_EDGE {
        return Some(shaft_pixel(u, v, d, n, grain));
    }

    let c = if d < FLOOR_EDGE {
        // The ledge round the mouth of the shaft: black basalt, hot cracks by the edge.
        let ridge = (vnoise(u * 0.9, v * 0.9, 21) - 0.5).abs() + (vnoise(u * 2.2, v * 2.2, 22) - 0.5).abs() * 0.5;
        let heat = 1.0 - smooth((d - PIT_EDGE) / (FLOOR_EDGE - PIT_EDGE));
        if ridge < 0.06 && grain > 0.2 {
            mix([150.0, 52.0, 30.0], [238.0, 128.0, 48.0], heat)
        } else {
            mix([70.0, 60.0, 58.0], [92.0, 80.0, 72.0], n)
        }
    } else if d < RIM_CREST - 0.06 {
        // The walls: bands of rock laid down long ago, with scree.
        let h = height(d);
        let band = ((h + 22.0) * 0.32 + n * 1.4) as i32;
        let c = STRATA[band.rem_euclid(6) as usize];
        if grain > 0.9 { mix(c, [90.0, 74.0, 64.0], 0.6) } else { c }
    } else {
        // The rim: pale broken rock.
        let c = mix([184.0, 162.0, 124.0], [160.0, 140.0, 110.0], n);
        if grain > 0.88 { [126.0, 114.0, 102.0] } else { c }
    };
    Some(shaded(c, u, v, d, grain))
}

/// Looking down the shaft: rings of rock closing in toward a point, darker the deeper they
/// go, the sunlit side brighter, until it's black; and right at the bottom, the earth's core.
fn shaft_pixel(u: f32, v: f32, d: f32, n: f32, grain: f32) -> [u8; 4] {
    let (dx, dy) = (u - CRATER_X, v - CRATER_Y);
    let round = (dx * dx + dy * dy).sqrt() / CRATER_R;
    // Rounder the deeper it goes, so the rings close in on one point.
    let dd = round + (d - round) * smooth(d / PIT_EDGE);
    let z = (PIT_EDGE / dd.max(0.004)).ln();
    // Strata running down the shaft walls, ledge-shadows between them.
    let ring = z * 3.2 + n * 0.8;
    let mut c = STRATA[(ring as i32).rem_euclid(6) as usize];
    if ring.fract() < 0.12 {
        c = mix(c, [20.0, 14.0, 14.0], 0.7);
    }
    if grain > 0.92 {
        c = mix(c, [60.0, 50.0, 46.0], 0.5);
    }
    // The wall facing the sun (the far, south-east side) catches a little light.
    let out = Vec2::new(dx, dy).normalize_or_zero();
    let s = sun();
    let facing = (-out).dot(Vec2::new(s.x, s.y).normalize()).max(0.0);
    let light = (0.62 + 0.5 * facing) * (-z * 0.9).exp();
    let stepped = (light * 10.0).round() / 10.0;
    let mut col = [c[0] * stepped, c[1] * stepped, c[2] * stepped];
    // The core: a white-hot point far below and its red glow up the shaft.
    let glow = (-(dd / 0.05).powi(2)).exp() + 0.35 * (-(dd / 0.13).powi(2)).exp();
    col = [col[0] + 255.0 * glow, col[1] + 120.0 * glow, col[2] + 40.0 * glow];
    if dd < 0.016 {
        col = [255.0, 238.0, 176.0];
    } else if dd < 0.03 {
        col = [255.0, 186.0, 90.0];
    }
    rgba(col)
}

fn rgba(c: [f32; 3]) -> [u8; 4] {
    [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8, 255]
}

/// Lights a pixel by the slope of the ground there, sun in the north-west, in a few steps.
fn shaded(c: [f32; 3], u: f32, v: f32, d: f32, grain: f32) -> [u8; 4] {
    let e = 0.25;
    let hx = height(crater_depth(u + e, v)) - height(crater_depth(u - e, v));
    let hy = height(crater_depth(u, v + e)) - height(crater_depth(u, v - e));
    let n = Vec3::new(-hx / (2.0 * e), -hy / (2.0 * e), 1.0).normalize();
    let light = sun();
    let lit = (n.dot(light).max(0.0) / light.z).clamp(0.2, 1.5);
    // A few steps of light, like the rest of the pixel art.
    let stepped = ((lit + (grain - 0.5) * 0.08) * 6.0).round() / 6.0;
    // Darker the deeper it is, down where little light reaches.
    let dim = if d < FLOOR_EDGE {
        0.5
    } else if d < RIM_CREST {
        0.5 + 0.5 * smooth((d - FLOOR_EDGE) / (RIM_CREST - FLOOR_EDGE))
    } else {
        1.0
    };
    rgba([c[0] * stepped * dim, c[1] * stepped * dim, c[2] * stepped * dim])
}

pub(crate) fn image_of(images: &mut Assets<Image>, w: usize, h: usize, raw: Vec<u8>) -> Handle<Image> {
    let mut img = Image::new(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

/// The crater picture, and the pit's glow.
fn paint_crater(images: &mut Assets<Image>) -> (Handle<Image>, Handle<Image>, usize) {
    let size = (HALF * 2.0 * CRATER_PX) as usize;
    let mut raw = vec![0u8; size * size * 4];
    for py in 0..size {
        for px in 0..size {
            let u = CRATER_X - HALF + (px as f32 + 0.5) / CRATER_PX;
            let v = CRATER_Y - HALF + (py as f32 + 0.5) / CRATER_PX;
            if let Some(c) = crater_pixel(u, v) {
                raw[(py * size + px) * 4..(py * size + px) * 4 + 4].copy_from_slice(&c);
            }
        }
    }
    // The glow: the core's red light breathing up the shaft, stippled at its edge.
    let gs = (CRATER_R * 0.6 * CRATER_PX) as usize;
    let mut glow = vec![0u8; gs * gs * 4];
    for py in 0..gs {
        for px in 0..gs {
            let u = CRATER_X - CRATER_R * 0.3 + (px as f32 + 0.5) / CRATER_PX;
            let v = CRATER_Y - CRATER_R * 0.3 + (py as f32 + 0.5) / CRATER_PX;
            let (dx, dy) = (u - CRATER_X, v - CRATER_Y);
            let dd = (dx * dx + dy * dy).sqrt() / CRATER_R;
            let a = (-(dd / 0.16).powi(2)).exp();
            if a < 0.05 || hash(px as i32, py as i32, 41) > a + 0.2 {
                continue;
            }
            let c = mix([150.0, 30.0, 20.0], [255.0, 140.0, 50.0], a * a);
            let i = (py * gs + px) * 4;
            glow[i..i + 4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, (a * 140.0) as u8]);
        }
    }
    (image_of(images, size, size, raw), image_of(images, gs, gs, glow), gs)
}

// ── The giants ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Pose {
    Stand,
    WalkA,
    WalkB,
    CrawlA,
    CrawlB,
}

/// A small canvas the giants are drawn on with round brushes, one part at a time: each part
/// gets light on its upper-left edges, shade on its lower-right, and a dark outline over
/// whatever is behind it, so arms, legs and head read apart from the body.
pub(crate) struct Sheet {
    pub(crate) w: usize,
    pub(crate) h: usize,
    px: Vec<Option<[u8; 3]>>,
}

pub(crate) const OUTLINE: [u8; 3] = [30, 20, 18];

impl Sheet {
    pub(crate) fn new(w: usize, h: usize) -> Self {
        Self { w, h, px: vec![None; w * h] }
    }
    pub(crate) fn dot(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = Some(c);
        }
    }
    /// Takes a pixel away again.
    pub(crate) fn px_clear(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = None;
        }
    }
    pub(crate) fn blob(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 3]) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.dot(x, y, c);
                }
            }
        }
    }
    /// A limb through the points, r thick at the start and r2 at the end.
    pub(crate) fn limb(&mut self, pts: &[Vec2], r: f32, r2: f32, c: [u8; 3]) {
        let total: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>().max(0.01);
        let mut done = 0.0;
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let len = (b - a).length();
            let n = (len * 2.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let p = a + (b - a) * t;
                let k = (done + len * t) / total;
                let rr = r + (r2 - r) * k;
                self.blob(p.x, p.y, rr, rr, c);
            }
            done += len;
        }
    }
    pub(crate) fn get(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            None
        } else {
            self.px[y as usize * self.w + x as usize]
        }
    }
    /// Draws one part on a layer of its own and lays it on, lit, shaded and outlined.
    pub(crate) fn part(&mut self, draw: impl FnOnce(&mut Sheet)) {
        let mut l = Sheet::new(self.w, self.h);
        draw(&mut l);
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if l.get(x, y).is_none()
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| l.get(x + dx, y + dy).is_some())
                {
                    self.dot(x, y, OUTLINE);
                }
            }
        }
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if let Some(c) = l.get(x, y) {
                    let lit = l.get(x - 1, y).is_none() || l.get(x, y - 1).is_none();
                    let dark = l.get(x + 1, y).is_none() || l.get(x, y + 1).is_none();
                    let k: i16 = if lit && !dark { 16 } else if dark && !lit { -20 } else { 0 };
                    let s = |v: u8| (v as i16 + k).clamp(0, 255) as u8;
                    // Details drawn in the outline colour stay as they are.
                    let c = if c == OUTLINE { c } else { [s(c[0]), s(c[1]), s(c[2])] };
                    self.dot(x, y, c);
                }
            }
        }
    }
    pub(crate) fn finish(&self) -> Vec<u8> {
        let mut raw = vec![0u8; self.w * self.h * 4];
        for (i, p) in self.px.iter().enumerate() {
            if let Some(c) = p {
                raw[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        raw
    }
}

const SKIN: [u8; 3] = [140, 124, 106];
const SKIN_DK: [u8; 3] = [108, 94, 82];
const FAR: [u8; 3] = [104, 90, 80];
const SCAR: [u8; 3] = [84, 66, 60];
const HAIR: [u8; 3] = [46, 42, 44];
const HAIR_LT: [u8; 3] = [86, 82, 82];
const HIDE: [u8; 3] = [118, 80, 46];
const HIDE_DK: [u8; 3] = [86, 56, 32];
const BRONZE: [u8; 3] = [186, 134, 54];
const BONE: [u8; 3] = [226, 214, 186];
const EYE: [u8; 3] = [255, 204, 64];

/// An ancient giant facing right, in one pose. Upright poses are 40x64; crawling, 64x40.
fn draw_giant(pose: Pose) -> (Vec<u8>, usize, usize) {
    let crawl = matches!(pose, Pose::CrawlA | Pose::CrawlB);
    let (w, h) = if crawl { (64, 40) } else { (40, 64) };
    let mut s = Sheet::new(w, h);
    let v = |x: f32, y: f32| Vec2::new(x, y);
    if crawl {
        // Reaching and pushing, the near and far sides in turn.
        let f = if pose == Pose::CrawlB { 4.0 } else { -4.0 };
        // Far leg and arm, in shadow.
        s.part(|l| {
            l.limb(&[v(17.0, 20.0), v(12.0 + f * 0.4, 32.0), v(4.0 + f * 0.4, 35.0)], 4.6, 2.8, FAR);
            l.blob(3.0 + f * 0.4, 35.5, 2.6, 2.0, FAR);
        });
        s.part(|l| {
            l.limb(&[v(44.0, 18.0), v(48.0 - f * 0.5, 27.0), v(51.0 - f, 36.0)], 4.0, 3.0, FAR);
            l.blob(52.0 - f, 37.0, 3.4, 1.8, FAR);
        });
        // The long arched back, shoulders high, haunches low.
        s.part(|l| {
            l.blob(17.0, 21.0, 8.5, 7.5, SKIN);
            l.blob(30.0, 18.0, 12.0, 7.0, SKIN);
            l.blob(43.0, 16.0, 9.0, 8.5, SKIN);
            // Spine and old scars.
            for i in 0..6 {
                l.dot(22 + i * 4, 12 + (i as i32 - 3).abs() / 2, SKIN_DK);
            }
            for i in 0..3 {
                let x = 28.0 + i as f32 * 5.0;
                l.limb(&[v(x, 15.0), v(x + 2.0, 20.0)], 0.5, 0.5, SCAR);
            }
            l.limb(&[v(36.0, 22.0), v(46.0, 21.0)], 0.6, 0.6, SKIN_DK);
        });
        s.part(|l| {
            l.blob(17.0, 23.0, 7.5, 4.5, HIDE);
            l.limb(&[v(11.0, 26.0), v(9.0, 30.0)], 1.6, 1.0, HIDE_DK);
            l.limb(&[v(19.0, 27.0), v(20.0, 30.0)], 1.6, 1.0, HIDE_DK);
        });
        // Near leg: knee down, foot trailing.
        s.part(|l| {
            l.limb(&[v(20.0, 22.0), v(17.0 - f * 0.4, 33.0), v(8.0 - f * 0.4, 36.0)], 5.0, 3.0, SKIN);
            l.blob(7.0 - f * 0.4, 36.5, 3.0, 2.0, SKIN_DK);
        });
        // Head low and forward, hair hanging in a curtain.
        s.part(|l| {
            l.blob(55.0, 17.0, 5.8, 6.0, SKIN);
            l.blob(59.0, 19.0, 3.2, 2.8, SKIN_DK);
            l.limb(&[v(55.0, 13.0), v(60.0, 13.5)], 0.6, 0.6, SKIN_DK);
            l.dot(57, 14, OUTLINE);
            l.dot(58, 15, EYE);
            l.dot(59, 15, EYE);
            l.limb(&[v(57.5, 20.0), v(60.0, 20.0)], 0.45, 0.45, OUTLINE);
        });
        s.part(|l| {
            l.blob(52.0, 12.0, 5.2, 3.0, HAIR);
            l.limb(&[v(49.0, 12.0), v(47.0, 20.0), v(48.0, 29.0)], 2.4, 1.1, HAIR);
            l.limb(&[v(51.0, 13.0), v(50.0, 24.0)], 0.8, 0.6, HAIR_LT);
            l.limb(&[v(58.0, 22.5), v(57.0, 29.0)], 1.8, 0.9, HAIR);
        });
        // Near arm reaching forward, bronze shackle at the wrist.
        s.part(|l| {
            l.limb(&[v(45.0, 19.0), v(50.0 + f * 0.5, 28.0), v(55.0 + f, 36.0)], 4.2, 3.0, SKIN);
            l.blob(56.5 + f, 37.0, 3.8, 1.9, SKIN_DK);
            l.blob(53.0 + f * 0.82, 32.0, 3.4, 1.1, BRONZE);
        });
    } else {
        let st = match pose {
            Pose::WalkA => 4.0,
            Pose::WalkB => -4.0,
            _ => 0.0,
        };
        // Far arm and leg, in shadow.
        s.part(|l| {
            l.limb(&[v(17.0, 21.0), v(14.0, 33.0), v(14.0 - st * 0.6, 44.0)], 4.0, 3.0, FAR);
            l.blob(14.0 - st * 0.6, 46.0, 3.2, 3.0, FAR);
        });
        s.part(|l| {
            l.limb(&[v(18.0, 42.0), v(17.0 - st * 0.5, 52.0), v(17.0 - st, 60.0)], 5.0, 3.8, FAR);
            l.blob(19.0 - st, 62.0, 4.6, 1.8, FAR);
        });
        // Body: a great hunched back and shoulders, deep chest.
        s.part(|l| {
            l.blob(18.0, 21.0, 9.5, 7.0, SKIN);
            l.blob(22.0, 26.0, 9.5, 8.5, SKIN);
            l.blob(20.0, 35.0, 8.0, 7.0, SKIN);
            // Chest, ribs, an old wound across the back.
            l.limb(&[v(24.0, 22.0), v(29.0, 25.0)], 0.5, 0.5, SKIN_DK);
            for i in 0..3 {
                let y = 29.0 + i as f32 * 2.5;
                l.limb(&[v(23.0, y), v(27.0, y + 0.6)], 0.45, 0.45, SKIN_DK);
            }
            l.limb(&[v(12.0, 19.0), v(17.0, 29.0)], 0.5, 0.5, SCAR);
            for i in 0..5 {
                l.blob(24.0 + i as f32 * 1.8, 20.5 + (i as f32 - 2.0).abs() * 0.7, 0.9, 1.3, BONE);
            }
        });
        // Hide wrap round the hips.
        s.part(|l| {
            l.blob(20.0, 41.0, 8.5, 4.5, HIDE);
            l.limb(&[v(15.0, 43.0), v(14.0, 49.0)], 2.0, 1.2, HIDE_DK);
            l.limb(&[v(23.0, 44.0), v(25.0, 49.0)], 2.0, 1.2, HIDE_DK);
        });
        // Near leg.
        s.part(|l| {
            l.limb(&[v(22.0, 43.0), v(23.0 + st * 0.5, 52.0), v(23.0 + st, 60.0)], 5.4, 4.0, SKIN);
            l.blob(25.5 + st, 62.0, 5.0, 1.9, SKIN_DK);
        });
        // Head thrust forward, low between the shoulders.
        s.part(|l| {
            l.blob(29.5, 13.0, 5.5, 6.0, SKIN);
            l.blob(33.0, 16.0, 3.0, 2.6, SKIN_DK);
            // Heavy brow, sunken glowing eye, broad nose, grim mouth.
            l.limb(&[v(30.0, 10.0), v(34.5, 10.5)], 0.6, 0.6, SKIN_DK);
            l.dot(32, 11, OUTLINE);
            l.dot(33, 12, EYE);
            l.dot(34, 12, EYE);
            l.dot(35, 13, SKIN_DK);
            l.dot(35, 14, SKIN_DK);
            l.limb(&[v(32.0, 16.5), v(34.5, 16.5)], 0.45, 0.45, OUTLINE);
            l.dot(29, 9, SCAR);
            l.dot(30, 8, SCAR);
        });
        // Matted hair down the back, and a long beard.
        s.part(|l| {
            l.blob(25.0, 8.5, 5.2, 3.4, HAIR);
            l.limb(&[v(22.0, 9.0), v(18.0, 16.0), v(15.0, 25.0)], 3.0, 1.4, HAIR);
            l.limb(&[v(24.0, 9.0), v(20.0, 19.0)], 0.9, 0.7, HAIR_LT);
            l.limb(&[v(31.5, 19.0), v(31.0, 24.0), v(29.5, 29.0)], 2.2, 1.0, HAIR);
            l.limb(&[v(32.0, 20.0), v(31.5, 25.0)], 0.6, 0.5, HAIR_LT);
        });
        // Near arm, long, hanging past the knee, a bronze shackle at the wrist.
        s.part(|l| {
            l.limb(&[v(25.0, 21.0), v(28.0 + st * 0.3, 33.0), v(29.0 + st * 0.6, 44.0)], 4.4, 3.2, SKIN);
            l.blob(29.5 + st * 0.6, 47.0, 3.4, 3.0, SKIN_DK);
            l.blob(28.8 + st * 0.57, 41.0, 3.6, 1.1, BRONZE);
        });
    }
    (s.finish(), w, h)
}

/// The same giant a winter on the mountain later: skin blue with cold, hair and shoulders white.
fn rime(mut raw: Vec<u8>, w: usize, h: usize) -> Vec<u8> {
    let was = raw.clone();
    let solid = |x: usize, y: isize| y >= 0 && was[(y as usize * w + x) * 4 + 3] > 0;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if was[i + 3] == 0 {
                continue;
            }
            let c = [was[i] as f32, was[i + 1] as f32, was[i + 2] as f32];
            let grey = c[0] * 0.3 + c[1] * 0.5 + c[2] * 0.2;
            let bright = c[0] > 200.0 && c[1] > 150.0;
            let outline = grey < 27.0;
            // Skin is the warm grey; hair and hide are left darker so they still read.
            let new = if bright || outline {
                c
            } else if (c[0] - c[2]).abs() < 12.0 {
                // Hair: frozen white.
                [150.0 + grey * 0.9, 166.0 + grey * 0.8, 190.0 + grey * 0.6]
            } else if c[0] - c[2] < 52.0 {
                [grey * 0.93, grey * 1.06, grey * 1.34]
            } else {
                c
            };
            // Snow settled on whatever faces the sky.
            let open_sky = (1..=3).all(|k| !solid(x, y as isize - k));
            let new = if open_sky && !bright && hash(x as i32 / 2, 5, 78) < 0.8 { [240.0, 246.0, 255.0] } else { new };
            for k in 0..3 {
                raw[i + k] = new[k].clamp(0.0, 255.0) as u8;
            }
        }
    }
    raw
}

#[derive(Resource)]
pub struct NephilimBank {
    /// Stand, walk A, walk B, crawl A, crawl B: image and size (world units).
    poses: Vec<(Handle<Image>, Vec2)>,
    /// The same, white with rime.
    rimed: Vec<(Handle<Image>, Vec2)>,
}

pub fn setup_nephilim(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let drawn: Vec<(Vec<u8>, usize, usize)> =
        [Pose::Stand, Pose::WalkA, Pose::WalkB, Pose::CrawlA, Pose::CrawlB].iter().map(|&p| draw_giant(p)).collect();
    wb_report_art(&art_urls(&drawn));
    let mut bank = |drawn: Vec<(Vec<u8>, usize, usize)>| -> Vec<(Handle<Image>, Vec2)> {
        drawn
            .into_iter()
            .map(|(raw, w, h)| (image_of(&mut images, w, h, raw), Vec2::new(w as f32, h as f32) * GIANT_SCALE))
            .collect()
    };
    let rimed = drawn.iter().cloned().map(|(raw, w, h)| (rime(raw, w, h), w, h)).collect();
    let (rimed, poses) = (bank(rimed), bank(drawn));
    commands.insert_resource(NephilimBank { poses, rimed });
    commands.insert_resource(crate::ski::SkiScene::default());
    commands.insert_resource(CraterScene::default());
    commands.insert_resource(crate::camp::CampScene::default());
    commands.insert_resource(crate::casino::CasinoScene::default());
}

#[derive(Resource, Default)]
pub struct CraterScene {
    seed: u64,
    revision: u64,
    /// The part of the Nephilim Forest showing, if it is one.
    woods: Option<&'static str>,
    /// Whether it is the logging town.
    camp: bool,
    /// Whether it is the deserted town.
    town: bool,
    /// The part of the ski resort's mountain, if it is on it.
    resort: Option<Which>,
    entities: Vec<Entity>,
    /// Seconds until the next one comes up.
    next_in: f32,
    rng: u64,
}

#[derive(Component)]
pub struct PitGlow;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    /// Coming up out of the pit (0..1 of the way).
    Rising(f32),
    Climbing,
    StandingUp(f32),
    Walking,
    Resting(f32),
    /// Back down the wall to the pit, then sinking into it.
    Descending,
    Sinking(f32),
}

#[derive(Component)]
pub struct Giant {
    pos: Vec2,
    goal: Vec2,
    doing: Doing,
    /// Seconds left of walking the gulch before going back.
    stay: f32,
    rng: u64,
    facing_left: bool,
    step: f32,
    /// Goes about on all fours.
    prowls: bool,
    /// Never goes far from here.
    keeps: Option<Vec2>,
}

fn next(rng: &mut u64) -> u64 {
    let mut x = *rng;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *rng = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn unit(rng: &mut u64) -> f32 {
    (next(rng) >> 40) as f32 / (1u64 << 24) as f32
}

/// The part of the Nephilim Forest showing (its slug), if the world showing is one.
pub fn in_deep_woods() -> Option<&'static str> {
    let here = crate::input::wb_current_world_id();
    Spot::area_from_world_id(&here).filter(|&s| in_forest(s)).and_then(|s| s.slug())
}

fn has_crater(world: &worldbox_core::World) -> bool {
    world.tile(CRATER_X as usize, CRATER_Y as usize) == TileKind::Abyss
}

/// Paints the crater when a world with one shows, and clears it all away when it goes.
pub fn sync_crater(
    mut commands: Commands,
    sandbox: Res<SandboxRes>,
    mut images: ResMut<Assets<Image>>,
    mut scene: ResMut<CraterScene>,
    giants: Query<Entity, With<Giant>>,
) {
    let world = &sandbox.world;
    let woods = in_deep_woods();
    let camp = is_logging_town(world);
    let town = is_ghost_town(world);
    let resort = quarter_of(world);
    let same_world =
        scene.seed == world.seed && scene.woods == woods && scene.camp == camp && scene.town == town && scene.resort == resort;
    if same_world && scene.revision == sandbox.terrain_revision {
        return;
    }
    scene.revision = sandbox.terrain_revision;
    if same_world && ((woods.is_some_and(|w| w != FIRST) || camp || town || resort.is_some() || has_crater(world)) == !scene.entities.is_empty()) {
        return;
    }
    scene.seed = world.seed;
    scene.woods = woods;
    scene.camp = camp;
    scene.town = town;
    scene.resort = resort;
    for e in scene.entities.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    for e in &giants {
        commands.entity(e).despawn_recursive();
    }
    if let Some(slug) = woods {
        scene.rng = world.seed ^ 0x0DD5_F00D_4321_8765 | 1;
        for (k, (p, keeps)) in where_they_stand(world, slug, &mut scene.rng).into_iter().enumerate() {
            let rng = next(&mut scene.rng) | 1;
            let e = spawn_giant(&mut commands, p, Doing::Resting(1.0 + k as f32 * 1.3), false, rng);
            commands.entity(e).entry::<Giant>().and_modify(move |mut g| g.keeps = keeps);
            scene.entities.push(e);
        }
        return;
    }
    if camp {
        scene.rng = world.seed ^ 0x0DEA_DFA1_1BAD_1066 | 1;
        let mut taken: Vec<Vec2> = Vec::new();
        for k in 0..IN_CAMP {
            let mut rng = next(&mut scene.rng) | 1;
            let from = HAUNTS[k % HAUNTS.len()];
            let p = camp_goal(world, Vec2::new(from.0, from.1), 7.0, &taken, false, &mut rng);
            taken.push(p);
            let rest = 0.5 + (k * 5 % IN_CAMP) as f32 * 0.6;
            let e = spawn_giant(&mut commands, p, Doing::Resting(rest), k * PROWLERS % IN_CAMP < PROWLERS, rng);
            scene.entities.push(e);
        }
        return;
    }
    if town {
        scene.rng = world.seed ^ 0x0412_60E5_7A11_FA11 | 1;
        let mut taken: Vec<Vec2> = Vec::new();
        for (k, &from) in TOWN_HAUNTS.iter().enumerate() {
            let mut rng = next(&mut scene.rng) | 1;
            let p = town_goal(world, from.into(), 4.0, &taken, false, &mut rng);
            taken.push(p);
            let rest = 0.5 + (k * 5 % IN_TOWN) as f32 * 0.6;
            let e = spawn_giant(&mut commands, p, Doing::Resting(rest), k * TOWN_PROWLERS % IN_TOWN < TOWN_PROWLERS, rng);
            scene.entities.push(e);
        }
        return;
    }
    if resort.is_some() {
        scene.rng = world.seed ^ 0x0C01_DC20_3B00_7E55 | 1;
        let mut taken: Vec<Vec2> = Vec::new();
        for k in 0..IN_RESORT {
            let mut rng = next(&mut scene.rng) | 1;
            // Spread over the map, a few of them by the buildings.
            let lots: Vec<Vec2> = world.custom_structures.iter().map(|cs| Vec2::new(cs.x as f32, cs.y as f32 + 4.0)).collect();
            let from = if k < 5 && !lots.is_empty() {
                lots[k % lots.len()]
            } else {
                Vec2::new(24.0 + (k * 7 % 13) as f32 / 12.0 * 192.0, 24.0 + (k * 5 % 13) as f32 / 12.0 * 104.0)
            };
            let p = resort_goal(world, from, 16.0, &taken, false, &mut rng);
            taken.push(p);
            let rest = 0.5 + (k * 5 % IN_RESORT) as f32 * 0.6;
            let e = spawn_giant(&mut commands, p, Doing::Resting(rest), k * RESORT_PROWLERS % IN_RESORT < RESORT_PROWLERS, rng);
            scene.entities.push(e);
        }
        return;
    }
    if !has_crater(world) {
        return;
    }
    let (picture, glow, gs) = paint_crater(&mut images);
    let at = tile_to_world(CRATER_X, CRATER_Y);
    let side = HALF * 2.0 * 10.0;
    let e = commands
        .spawn((
            Sprite { image: picture, custom_size: Some(Vec2::splat(side)), ..default() },
            Transform::from_xyz(at.x, at.y, 0.5),
        ))
        .id();
    scene.entities.push(e);
    let g = commands
        .spawn((
            Sprite { image: glow, custom_size: Some(Vec2::splat(gs as f32 / CRATER_PX * 10.0)), ..default() },
            Transform::from_xyz(at.x, at.y, 0.55),
            PitGlow,
        ))
        .id();
    scene.entities.push(g);
    scene.rng = world.seed ^ 0x0BAD_5EED_1234_5678 | 1;
    // Two are already out when you arrive; the rest come up over the next minute.
    scene.next_in = 2.0;
    for k in 0..2 {
        let mut rng = next(&mut scene.rng) | 1;
        let a = unit(&mut rng) * std::f32::consts::TAU;
        let r = CRATER_R * (1.3 + unit(&mut rng) * 0.9) + k as f32 * 4.0;
        let p = Vec2::new(CRATER_X + a.cos() * r, CRATER_Y + a.sin() * r * 0.8);
        let p = Vec2::new(p.x.clamp(6.0, WORLD_W as f32 - 6.0), p.y.clamp(10.0, WORLD_H as f32 - 3.0));
        let e = spawn_giant(&mut commands, p, Doing::Resting(2.0 + k as f32 * 3.0), false, rng);
        scene.entities.push(e);
    }
}

/// Where the giants are when a part of the forest shows, and where they keep to, those that do.
/// There are none in Summit Pass, where it's entered: nothing's to be seen there but tracks. Quarry
/// Hill, the next part in, is where they're met with first, so some of them are always about by the
/// way in from there and by the ring of stones the tracks lead to.
fn where_they_stand(world: &worldbox_core::World, slug: &'static str, rng: &mut u64) -> Vec<(Vec2, Option<Vec2>)> {
    if slug == FIRST {
        return Vec::new();
    }
    let glades = glades(slug);
    let ring = Vec2::new(glades[0].0, glades[0].1 - 1.0);
    let met = slug == MET_IN;
    let mut all: Vec<(Vec2, Option<Vec2>)> = Vec::new();
    for k in 0..IN_WOODS {
        // Two in the big glade, one in each of the others, the rest deep in the trees.
        all.push(match k {
            0 | 1 if met => (beside(world, ring, k == 0, rng), Some(ring)),
            0 => (Vec2::new(glades[0].0 - 4.0, glades[0].1), None),
            1 => (Vec2::new(glades[0].0 + 5.0, glades[0].1 - 3.0), None),
            2..=5 => (Vec2::new(glades[k - 1].0, glades[k - 1].1), None),
            _ => (woods_goal(world, &glades, [Vec2::new(70.0, 70.0), Vec2::new(135.0, 100.0), Vec2::new(165.0, 65.0)][k - 6], 12.0, rng), None),
        });
    }
    if met {
        let from = Spot::from_slug(slug).zip(Spot::from_slug(FIRST)).and_then(|(here, first)| travel::way_in(first, here));
        if let Some((_, (x, y))) = from {
            // (A little way along the trail.)
            let at = Vec2::new(x as f32, y as f32);
            let at = at + (ring - at).clamp_length_max(18.0);
            all.push((beside(world, at, true, rng), Some(at)));
            all.push((beside(world, at, false, rng), Some(at)));
        }
    }
    all
}

/// Somewhere to stand to one side of a spot, and never in front of it, where a giant would hide it.
fn beside(world: &worldbox_core::World, spot: Vec2, left: bool, rng: &mut u64) -> Vec2 {
    let solid = world.solid_within(20);
    let side = if left { -1.0 } else { 1.0 };
    let mut p = spot;
    for _ in 0..60 {
        p = spot + Vec2::new(side * (5.0 + unit(rng) * 7.0), -unit(rng) * 6.0);
        p = p.clamp(Vec2::new(6.0, 10.0), Vec2::new(WORLD_W as f32 - 6.0, WORLD_H as f32 - 3.0));
        let t = world.tile(p.x as usize, p.y as usize);
        if t.is_land_walkable() && t != TileKind::Road && !solid.at(p.x, p.y) {
            break;
        }
    }
    p
}

fn spawn_giant(commands: &mut Commands, pos: Vec2, doing: Doing, prowls: bool, mut rng: u64) -> Entity {
    let stay = 50.0 + unit(&mut rng) * 70.0;
    commands
        .spawn((
            Sprite::default(),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Giant { pos, goal: pos, doing, stay, rng, facing_left: unit(&mut rng) < 0.5, step: 0.0, prowls, keeps: None },
        ))
        .id()
}

/// Somewhere on the snow within `reach` of `from`, away from the others in `taken`, that can be
/// walked to (`walk`) without going through a building or down a cliff.
fn resort_goal(world: &worldbox_core::World, from: Vec2, reach: f32, taken: &[Vec2], walk: bool, rng: &mut u64) -> Vec2 {
    let solid = world.solid_within(20);
    let clear = |p: Vec2| {
        let t = world.tile(p.x as usize, p.y as usize);
        t.is_land_walkable() && t != TileKind::Mountain && !by_a_building(world, p.x, p.y, 1.1)
    };
    for n in 0..70 {
        let a = unit(rng) * std::f32::consts::TAU;
        let r = if walk { 5.0 } else { 0.0 } + unit(rng) * (reach + if walk { 0.0 } else { n as f32 * 0.5 });
        let p = from + Vec2::new(a.cos(), a.sin() * 0.8) * r;
        let on_map = p.x > 6.0 && p.y > 10.0 && p.x < WORLD_W as f32 - 6.0 && p.y < WORLD_H as f32 - 4.0;
        if !on_map || taken.iter().any(|t| t.distance(p) < 6.0) {
            continue;
        }
        // Out in the open, where they can be seen.
        if n < 40 && world.tile(p.x as usize, p.y as usize) == TileKind::Forest {
            continue;
        }
        let steps = if walk { (p.distance(from) / 0.7).ceil() as i32 } else { 0 };
        if clear(p) && !solid.at(p.x, p.y) && (0..steps).all(|i| i < 2 || clear(from.lerp(p, i as f32 / steps as f32))) {
            return p;
        }
    }
    from
}

/// A spot on the land round the crater for a giant to walk to, from where it is.
fn wander_goal(world: &worldbox_core::World, g: &mut Giant) -> Vec2 {
    let solid = world.solid_within(20);
    for _ in 0..12 {
        let a = unit(&mut g.rng) * std::f32::consts::TAU;
        let r = 8.0 + unit(&mut g.rng) * 22.0;
        let p = g.pos + Vec2::new(a.cos(), a.sin() * 0.75) * r;
        let d = crater_depth(p.x, p.y);
        let on_map = p.x > 6.0 && p.y > 10.0 && p.x < WORLD_W as f32 - 6.0 && p.y < WORLD_H as f32 - 3.0;
        // Keep to the gulch round the crater, out of it and off the water.
        if on_map && d > RIM_OUTER && d < 2.9 && world.tile(p.x as usize, p.y as usize).is_land_walkable() && !solid.at(p.x, p.y) {
            return p;
        }
    }
    // Head back toward the crater.
    let to = Vec2::new(CRATER_X, CRATER_Y) - g.pos;
    g.pos + to.normalize_or_zero() * 10.0
}

/// Somewhere in the deep woods within `reach` of `from`: now and then a glade, if one is near.
fn woods_goal(world: &worldbox_core::World, glades: &[Glade], from: Vec2, reach: f32, rng: &mut u64) -> Vec2 {
    let solid = world.solid_within(20);
    let to_glade = unit(rng) < 0.4;
    for _ in 0..40 {
        let a = unit(rng) * std::f32::consts::TAU;
        let r = 6.0 + unit(rng) * reach;
        let p = from + Vec2::new(a.cos(), a.sin() * 0.8) * r;
        let on_map = p.x > 6.0 && p.y > 10.0 && p.x < WORLD_W as f32 - 6.0 && p.y < WORLD_H as f32 - 3.0;
        if !on_map || (to_glade && glade_depth(glades, p.x, p.y) > 0.8) {
            continue;
        }
        // They don't stop on the road.
        let t = world.tile(p.x as usize, p.y as usize);
        if t.is_land_walkable() && t != TileKind::Road && !solid.at(p.x, p.y) {
            return p;
        }
    }
    // No glade near (or cornered): head for the big one.
    let to = Vec2::new(glades[0].0, glades[0].1) - from;
    from + to.normalize_or_zero() * to.length().min(12.0)
}

/// Where the ones in the logging town like to be: the lanes, the doors, the yard, the stumps.
const HAUNTS: [(f32, f32); 15] = [
    (118.0, 81.0),
    (145.0, 79.0),
    (100.0, 77.0),
    (112.0, 93.0),
    (160.0, 73.0),
    (131.0, 63.0),
    (138.0, 100.0),
    (78.0, 74.0),
    (110.0, 58.0),
    (168.0, 90.0),
    (98.0, 97.0),
    (150.0, 58.0),
    (122.0, 111.0),
    (72.0, 92.0),
    (150.0, 88.0),
];

/// Somewhere in the logging town within `reach` of `from`, away from the others in `taken`, that
/// can be walked to (`walk`) without going through a building.
fn camp_goal(world: &worldbox_core::World, from: Vec2, reach: f32, taken: &[Vec2], walk: bool, rng: &mut u64) -> Vec2 {
    let solid = world.solid_within(20);
    let clear = |p: Vec2| !by_a_building(world, p.x, p.y, 1.1);
    for n in 0..60 {
        // Now and then across town to one of their haunts.
        let p = if walk && n < 8 && unit(rng) < 0.3 {
            let h = HAUNTS[(next(rng) % HAUNTS.len() as u64) as usize];
            Vec2::new(h.0, h.1) + Vec2::new(unit(rng) - 0.5, unit(rng) - 0.5) * 5.0
        } else {
            let a = unit(rng) * std::f32::consts::TAU;
            from + Vec2::new(a.cos(), a.sin() * 0.8) * (if walk { 5.0 } else { 0.0 } + unit(rng) * reach)
        };
        if p.x < 62.0 || p.x > 180.0 || p.y < 50.0 || p.y > 116.0 || taken.iter().any(|t| t.distance(p) < 5.5) {
            continue;
        }
        let steps = if walk { (p.distance(from) / 0.7).ceil() as i32 } else { 0 };
        if clear(p) && !solid.at(p.x, p.y) && (0..steps).all(|i| clear(from.lerp(p, i as f32 / steps as f32)) || i < 2) {
            return p;
        }
    }
    from
}

/// Where the ones in the deserted town like to be: Main Street, the square, the churchyard, the
/// houses, the road up to the falls.
const TOWN_HAUNTS: [(f32, f32); IN_TOWN] = [
    (84.0, 79.0),
    (97.0, 76.5),
    (107.0, 79.0),
    (120.0, 74.5),
    (130.0, 78.5),
    (147.0, 76.0),
    (158.0, 81.0),
    (92.0, 85.0),
    (106.0, 87.0),
    (120.0, 88.0),
    (138.0, 86.0),
    (148.0, 83.0),
    (93.0, 97.5),
    (110.0, 97.0),
    (131.0, 98.5),
    (152.0, 98.0),
    (110.0, 51.0),
    (119.0, 60.0),
];

/// Somewhere in the deserted town within `reach` of `from`, away from the others in `taken`, that can
/// be walked to (`walk`) without going through a building, the woods or the water.
fn town_goal(world: &worldbox_core::World, from: Vec2, reach: f32, taken: &[Vec2], walk: bool, rng: &mut u64) -> Vec2 {
    let solid = world.solid_within(20);
    let clear = |p: Vec2| {
        let t = world.tile(p.x as usize, p.y as usize);
        t.is_land_walkable() && !matches!(t, TileKind::Mountain | TileKind::Forest) && !by_a_building(world, p.x, p.y, 1.1)
    };
    for n in 0..70 {
        // Now and then across town to one of their haunts.
        let p = if walk && n < 8 && unit(rng) < 0.3 {
            let h = TOWN_HAUNTS[(next(rng) % IN_TOWN as u64) as usize];
            Vec2::new(h.0, h.1) + Vec2::new(unit(rng) - 0.5, unit(rng) - 0.5) * 5.0
        } else {
            let a = unit(rng) * std::f32::consts::TAU;
            from + Vec2::new(a.cos(), a.sin() * 0.8) * (if walk { 5.0 } else { 0.0 } + unit(rng) * reach)
        };
        if p.x < 66.0 || p.x > 170.0 || p.y < 46.5 || p.y > 108.0 || taken.iter().any(|t| t.distance(p) < 5.5) {
            continue;
        }
        let steps = if walk { (p.distance(from) / 0.7).ceil() as i32 } else { 0 };
        if clear(p) && !solid.at(p.x, p.y) && (0..steps).all(|i| i < 2 || clear(from.lerp(p, i as f32 / steps as f32))) {
            return p;
        }
    }
    from
}

/// Where on the rim a giant at `p` comes out or goes back in.
fn rim_point(p: Vec2) -> Vec2 {
    let dir = (p - Vec2::new(CRATER_X, CRATER_Y)).normalize_or(Vec2::X);
    let mut r = CRATER_R;
    while crater_depth(CRATER_X + dir.x * r, CRATER_Y + dir.y * r) < RIM_CREST + 0.04 {
        r += 0.5;
    }
    Vec2::new(CRATER_X, CRATER_Y) + dir * r
}

#[allow(clippy::too_many_arguments)]
pub fn animate_nephilim(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<NephilimBank>,
    mut scene: ResMut<CraterScene>,
    mut giants: Query<(Entity, &mut Giant, &mut Transform, &mut Sprite, &mut Visibility), Without<PitGlow>>,
    mut glow: Query<&mut Sprite, (With<PitGlow>, Without<Giant>)>,
    mut report_in: Local<f32>,
) {
    let world = &sandbox.world;
    let woods = scene.woods.is_some();
    let camp = scene.camp;
    // Places with no pit, where they live rather than come and go.
    let resort = scene.resort.is_some();
    let town = scene.town;
    let settled = woods || camp || town || resort;
    let woods_glades = glades(scene.woods.unwrap_or_default());
    if scene.entities.is_empty() || !(settled || has_crater(world)) {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let t = time.elapsed_secs();
    for mut s in &mut glow {
        s.color = Color::srgba(1.0, 1.0, 1.0, 0.42 + 0.22 * (t * 0.9).sin() * (t * 0.37).cos().abs());
    }
    let solid = world.solid_within(20);
    // Out of sight while a building's inside fills the view.
    let indoors = sandbox.selected_home.is_some();

    // Another one comes up now and then.
    let out = giants.iter().count();
    scene.next_in -= dt;
    if !settled && scene.next_in <= 0.0 {
        scene.next_in = 14.0 + unit(&mut scene.rng) * 22.0;
        if out < MOST {
            let mut rng = next(&mut scene.rng) | 1;
            // Up over the lip of the pit, on whichever side it climbs out.
            let a = unit(&mut rng) * std::f32::consts::TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            let mut r = 1.0;
            while crater_depth(CRATER_X + dir.x * r, CRATER_Y + dir.y * r) < PIT_EDGE * 0.97 {
                r += 0.25;
            }
            let p = Vec2::new(CRATER_X, CRATER_Y) + dir * r;
            let e = spawn_giant(&mut commands, p, Doing::Rising(0.0), false, rng);
            scene.entities.push(e);
        }
    }

    let everyone: Vec<Vec2> =
        if camp || town || resort { giants.iter().flat_map(|(_, g, ..)| [g.pos, g.goal]).collect() } else { Vec::new() };
    let mut report = Vec::new();
    for (e, mut g, mut tf, mut sprite, mut vis) in &mut giants {
        let centre = Vec2::new(CRATER_X, CRATER_Y);
        // Move toward the goal at a speed, turning to face the way it goes.
        let go = |g: &mut Giant, speed: f32| -> bool {
            let to = g.goal - g.pos;
            let dist = to.length();
            if dist < 0.15 {
                return true;
            }
            let stepd = (speed * dt).min(dist);
            // (Big as they are, they go round what's standing there.)
            let on = solid.stride(g.pos.into(), g.goal.into(), stepd, |x, y| world.tile(x, y).is_walkable());
            if Vec2::from(on).distance(g.pos) < 0.0001 && stepd > 0.0001 {
                return true;
            }
            g.pos = on.into();
            if to.x.abs() > 0.05 {
                g.facing_left = to.x < 0.0;
            }
            g.step += stepd;
            false
        };
        match g.doing {
            Doing::Rising(k) => {
                let k = k + dt / 4.5;
                // Facing the way it will climb.
                g.facing_left = g.pos.x < CRATER_X;
                g.doing = if k >= 1.0 {
                    g.goal = rim_point(g.pos);
                    Doing::Climbing
                } else {
                    Doing::Rising(k)
                };
            }
            Doing::Climbing => {
                if go(&mut g, 1.1) {
                    g.doing = Doing::StandingUp(0.0);
                }
            }
            Doing::StandingUp(k) => {
                let k = k + dt;
                g.doing = if k > 1.6 { Doing::Resting(1.5) } else { Doing::StandingUp(k) };
            }
            Doing::Resting(left) => {
                let left = left - dt;
                g.stay -= dt;
                if left <= 0.0 {
                    if camp {
                        let (from, mut rng) = (g.pos, g.rng);
                        let others: Vec<Vec2> = everyone.iter().copied().filter(|p| p.distance(from) > 0.01).collect();
                        g.goal = camp_goal(world, from, 20.0, &others, true, &mut rng);
                        g.rng = rng;
                        g.doing = Doing::Walking;
                    } else if town {
                        let (from, mut rng) = (g.pos, g.rng);
                        let others: Vec<Vec2> = everyone.iter().copied().filter(|p| p.distance(from) > 0.01).collect();
                        g.goal = town_goal(world, from, 20.0, &others, true, &mut rng);
                        g.rng = rng;
                        g.doing = Doing::Walking;
                    } else if resort {
                        let (from, mut rng) = (g.pos, g.rng);
                        let others: Vec<Vec2> = everyone.iter().copied().filter(|p| p.distance(from) > 0.01).collect();
                        g.goal = resort_goal(world, from, 24.0, &others, true, &mut rng);
                        g.rng = rng;
                        g.doing = Doing::Walking;
                    } else if woods {
                        let (from, mut rng) = (g.pos, g.rng);
                        g.goal = match g.keeps {
                            Some(at) => beside(world, at, from.x < at.x, &mut rng),
                            None => woods_goal(world, &woods_glades, from, 26.0, &mut rng),
                        };
                        g.rng = rng;
                        g.doing = Doing::Walking;
                    } else if g.stay <= 0.0 {
                        g.goal = rim_point(g.pos);
                        g.doing = Doing::Walking;
                        g.stay = -1.0;
                    } else {
                        g.goal = wander_goal(world, &mut g);
                        g.doing = Doing::Walking;
                    }
                } else {
                    g.doing = Doing::Resting(left);
                }
            }
            Doing::Walking => {
                g.stay -= dt;
                let speed = if g.prowls { 1.5 } else { 0.95 };
                if go(&mut g, speed) {
                    if !settled && g.stay < 0.0 && crater_depth(g.pos.x, g.pos.y) < RIM_OUTER + 0.05 {
                        // At the rim, going home: down on all fours, back to the pit.
                        let dir = (g.pos - centre).normalize_or(Vec2::X);
                        let mut r = 1.0;
                        while crater_depth(centre.x + dir.x * r, centre.y + dir.y * r) < PIT_EDGE * 0.97 {
                            r += 0.25;
                        }
                        g.goal = centre + dir * r;
                        g.doing = Doing::Descending;
                    } else {
                        let rest = 2.0 + unit(&mut g.rng) * 5.0;
                        g.doing = Doing::Resting(rest);
                    }
                }
            }
            Doing::Descending => {
                if go(&mut g, 1.1) {
                    g.doing = Doing::Sinking(0.0);
                }
            }
            Doing::Sinking(k) => {
                let k = k + dt / 4.0;
                if k >= 1.0 {
                    commands.entity(e).despawn_recursive();
                    scene.entities.retain(|&x| x != e);
                    continue;
                }
                g.doing = Doing::Sinking(k);
            }
        }

        // Which picture, and how much of it shows above the ground.
        let crawl =
            g.prowls || matches!(g.doing, Doing::Rising(_) | Doing::Climbing | Doing::Descending | Doing::Sinking(_));
        let moving = matches!(g.doing, Doing::Climbing | Doing::Walking | Doing::Descending);
        let stride = ((g.step / if crawl { 1.6 } else { 2.2 }) as i32) & 1;
        let pose = match (crawl, moving, stride) {
            (true, true, 0) => 3,
            (true, true, _) => 4,
            (true, false, _) => 3,
            (false, true, 0) => 1,
            (false, true, _) => 2,
            _ => 0,
        };
        let (img, full) = if resort { &bank.rimed } else { &bank.poses }[pose].clone();
        let shown = match g.doing {
            Doing::Rising(k) => smooth(k),
            Doing::Sinking(k) => 1.0 - smooth(k),
            _ => 1.0,
        };
        let (img_w, img_h) = match pose {
            3 | 4 => (64.0, 40.0),
            _ => (40.0, 64.0),
        };
        sprite.image = img;
        sprite.flip_x = g.facing_left;
        sprite.rect = Some(Rect::new(0.0, 0.0, img_w, (img_h * shown).max(1.0)));
        sprite.custom_size = Some(Vec2::new(full.x, (full.y * shown).max(GIANT_SCALE)));
        // Standing up: a slow rise from the crouch.
        let lift = if let Doing::StandingUp(k) = g.doing { (k / 1.6).min(1.0) } else { 1.0 };
        let at = tile_to_world(g.pos.x, g.pos.y);
        let bob = if moving && !crawl { ((g.step * 1.4).sin().abs()) * 1.2 } else { 0.0 };
        let hgt = sprite.custom_size.unwrap().y * if crawl { 1.0 } else { 0.85 + 0.15 * lift };
        let grown = if woods { WOODS_GROWTH } else { 1.0 };
        tf.translation = Vec3::new(at.x, at.y + hgt * grown * 0.5 + bob, depth(g.pos.y));
        tf.scale = Vec3::new(grown, grown * if crawl { 1.0 } else { 0.85 + 0.15 * lift }, 1.0);
        *vis = if indoors { Visibility::Hidden } else { Visibility::Visible };
        report.push(format!("{:?}@{:.0},{:.0}", g.doing, g.pos.x, g.pos.y));
    }

    *report_in -= dt;
    if *report_in <= 0.0 {
        *report_in = 1.0;
        wb_report_nephilim(&report.join(";"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crater_picture_has_a_dark_heart_and_a_see_through_edge() {
        let core = crater_pixel(CRATER_X, CRATER_Y).expect("core");
        assert!(core[0] > 240, "the core glows at the bottom");
        let dark = crater_pixel(CRATER_X + CRATER_R * 0.15, CRATER_Y).expect("shaft");
        assert!(dark[0] < 90, "deep in the shaft it's dark: {dark:?}");
        assert!(crater_pixel(CRATER_X + HALF - 0.5, CRATER_Y + HALF - 0.5).is_none());
        let wall = crater_pixel(CRATER_X, CRATER_Y + CRATER_R * 0.75).expect("wall");
        assert_eq!(wall[3], 255);
    }

    #[test]
    fn giants_are_drawn_in_every_pose() {
        for p in [Pose::Stand, Pose::WalkA, Pose::WalkB, Pose::CrawlA, Pose::CrawlB] {
            let (raw, w, h) = draw_giant(p);
            assert_eq!(raw.len(), w * h * 4);
            let solid = raw.chunks(4).filter(|c| c[3] == 255).count();
            assert!(solid > w * h / 5, "{solid} of {}", w * h);
        }
        for (k, (raw, w, h)) in [Pose::Stand, Pose::WalkA, Pose::CrawlA].map(draw_giant).into_iter().enumerate() {
            let white = rime(raw, w, h);
            assert!(white.chunks(4).filter(|c| c[3] == 255 && c[2] > 220).count() > 40, "{k}: no rime on it");
            if let Ok(dir) = std::env::var("ART_OUT") {
                std::fs::write(format!("{dir}/rimed-{k}-{w}x{h}.rgba"), white).unwrap();
            }
        }
    }

    #[test]
    fn there_are_none_where_the_forest_is_entered_and_some_by_the_tracks_in_the_next_part() {
        for seed in [1u64, 7, 31337] {
            let of = |slug: &'static str| {
                let world = worldbox_core::World::generate_area(seed, Spot::from_slug(slug).unwrap());
                let all = where_they_stand(&world, slug, &mut (seed | 1));
                (world, all)
            };
            assert!(of(FIRST).1.is_empty());
            for slug in ["silver-creek", "high-pass"] {
                assert_eq!(of(slug).1.len(), IN_WOODS);
            }
            let (world, all) = of(MET_IN);
            let story = worldbox_core::village::quest::trails(Spot::from_slug(MET_IN).unwrap(), 3);
            let trail = &story[0];
            for (spot, most) in [(trail.from, 32.0), (trail.to, 14.0)] {
                let spot = Vec2::new(spot.0 as f32, spot.1 as f32);
                let near = all.iter().filter(|(p, keeps)| keeps.is_some() && p.distance(spot) < most).count();
                assert!(near >= 2, "{near} near {spot} in {seed}: {all:?}");
            }
            // And there they stay, never in front of what's lying in the stones.
            let mut rng = seed | 1;
            let bones = Vec2::new(trail.to.0 as f32, trail.to.1 as f32);
            for i in 0..60 {
                let p = beside(&world, bones, i % 2 == 0, &mut rng);
                assert!(p.distance(bones) < 15.0 && (p.x - bones.x).abs() > 4.0 && p.y < bones.y + 1.0, "{p}");
            }
        }
    }

    #[test]
    fn they_have_the_run_of_the_deserted_town() {
        use worldbox_core::village::ghost_town::GHOST_AREA_SLUG;
        for seed in [7u64, 31337, 4242, 99] {
            let world = worldbox_core::World::generate_area(seed, Spot::from_slug(GHOST_AREA_SLUG).unwrap());
            let (mut taken, mut rng) = (Vec::new(), seed | 1);
            for &h in &TOWN_HAUNTS {
                let p = town_goal(&world, h.into(), 4.0, &taken, false, &mut rng);
                assert!(!by_a_building(&world, p.x, p.y, 0.5) && world.tile(p.x as usize, p.y as usize).is_land_walkable(), "{h:?}");
                taken.push(p);
            }
            // Left to themselves they keep going, and keep out of the water and the walls.
            let mut p = taken[3];
            let mut moved = 0;
            for _ in 0..60 {
                let to = town_goal(&world, p, 20.0, &[], true, &mut rng);
                moved += (to.distance(p) > 3.0) as i32;
                p = to;
            }
            assert!(moved > 50, "seed {seed}: only moved {moved} times");
        }
    }

    #[test]
    fn they_get_about_the_mountain_on_foot() {
        use worldbox_core::village::ski_resort::RESORT_SLUGS;
        for (slug, _) in RESORT_SLUGS {
            let world = worldbox_core::World::generate_area(7, Spot::from_slug(slug).unwrap());
            let mut rng = 7u64;
            let mut p = resort_goal(&world, Vec2::new(120.0, 75.0), 16.0, &[], false, &mut rng);
            let mut moved = 0;
            for _ in 0..60 {
                let to = resort_goal(&world, p, 24.0, &[], true, &mut rng);
                moved += (to.distance(p) > 3.0) as i32;
                p = to;
            }
            assert!(moved > 45, "{slug}: only moved {moved} times");
        }
    }
}
