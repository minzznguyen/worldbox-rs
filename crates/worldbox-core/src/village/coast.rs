//! The Pacific coast: the bottom row of the map, North Ridge to Fern Canyon, is one shoreline that
//! runs on from each world into the next, with the ocean along the south of all seven. Each stretch
//! has something of its own: a lighthouse on the point, an old orchard above a cove and its pier, a
//! surfing beach under golden bluffs, dunes with a wreck in them, a prairie full of elk, a mill on
//! a creek, and a canyon walled with ferns.
//!
//! The shore is the same for everyone, whatever a world's seed. It is worked out along the whole
//! coast, 0..1680 tiles from west to east; the game (its own coast.rs) paints it and moves the sea.

use super::ways::Spot;
use super::{clear_trees_around_roads_and_shops, coast_art, paint_lane};
use crate::world::{fbm, TileKind, World, WORLD_H, WORLD_W};

const W: f32 = WORLD_W as f32;

pub const OCEAN_NAME: &str = "Pacific Ocean";
/// Who built the light, and the only buildings on the coast.
pub const KEEPERS: &str = "North Ridge Light Station";

/// The seven worlds on it, west to east.
pub const COAST_SLUGS: [&str; 7] =
    ["north-ridge", "old-orchard", "sunny-bluffs", "juniper-flats", "elk-prairie", "mill-creek", "fern-canyon"];

pub const NORTH_RIDGE: usize = 0;
pub const OLD_ORCHARD: usize = 1;
pub const SUNNY_BLUFFS: usize = 2;
pub const JUNIPER_FLATS: usize = 3;
pub const ELK_PRAIRIE: usize = 4;
pub const MILL_CREEK: usize = 5;
pub const FERN_CANYON: usize = 6;

/// Which stretch of the coast an area is, if it's on it.
pub fn part_of(spot: Spot) -> Option<usize> {
    COAST_SLUGS.iter().position(|s| Some(*s) == spot.slug())
}

// ---------------------------------------------------------------------------
// The lie of the land
// ---------------------------------------------------------------------------

/// The shore, point by point along the whole coast: where; the row the sea comes up to; how high
/// the bluff stands behind it; and how wide the beach between them is (all in tiles). Where the
/// bluff has no height the grass just gives out into sand.
const LINE: [(f32, f32, f32, f32); 50] = [
    // North Ridge: a rocky point, the sea round its west side as well, and one small cove.
    (-10.0, 44.0, 6.0, 0.0),
    (12.0, 66.0, 7.0, 0.0),
    (40.0, 94.0, 8.0, 0.0),
    (78.0, 113.0, 9.0, 0.0),
    (108.0, 114.0, 9.0, 0.0),
    (140.0, 100.0, 7.0, 1.0),
    (166.0, 91.0, 6.0, 5.0),
    (192.0, 91.0, 6.0, 6.0),
    (216.0, 100.0, 7.0, 2.0),
    (240.0, 108.0, 7.0, 1.0),
    // Old Orchard: in to a sheltered cove.
    (264.0, 105.0, 7.0, 1.0),
    (296.0, 91.0, 4.0, 6.0),
    (336.0, 85.0, 3.0, 9.0),
    (384.0, 85.0, 3.0, 9.0),
    (424.0, 90.0, 4.0, 7.0),
    (456.0, 99.0, 6.0, 4.0),
    (480.0, 105.0, 8.0, 1.0),
    // Sunny Bluffs: a long beach under high golden cliffs.
    (502.0, 103.0, 9.0, 2.0),
    (526.0, 95.0, 9.0, 6.0),
    (560.0, 89.0, 9.0, 10.0),
    (604.0, 89.0, 9.0, 11.0),
    (648.0, 95.0, 9.0, 8.0),
    (684.0, 111.0, 9.0, 2.0),
    (704.0, 121.0, 9.0, 0.0),
    (728.0, 122.0, 9.0, 0.0),
    // Juniper Flats: round the head, and the bluffs run down into dunes.
    (748.0, 110.0, 6.0, 4.0),
    (772.0, 98.0, 0.0, 12.0),
    (820.0, 92.0, 0.0, 19.0),
    (880.0, 94.0, 0.0, 20.0),
    (930.0, 90.0, 0.0, 13.0),
    (960.0, 86.0, 1.6, 9.0),
    // Elk Prairie: low bluffs, a wide beach.
    (1006.0, 86.0, 3.0, 9.0),
    (1070.0, 93.0, 3.0, 13.0),
    (1120.0, 94.0, 4.0, 12.0),
    (1160.0, 99.0, 6.0, 4.0),
    (1184.0, 97.0, 6.0, 3.0),
    (1206.0, 91.0, 5.0, 5.0),
    // Mill Creek: a bar across the creek's mouth, then a rocky point and its stacks.
    (1236.0, 90.0, 5.0, 6.0),
    (1266.0, 93.0, 2.0, 10.0),
    (1290.0, 95.0, 0.0, 16.0),
    (1334.0, 96.0, 0.0, 16.0),
    (1360.0, 95.0, 3.0, 9.0),
    (1392.0, 103.0, 8.0, 1.0),
    (1420.0, 102.0, 8.0, 0.6),
    (1444.0, 93.0, 7.0, 4.0),
    // Fern Canyon: high wooded bluffs either side of the canyon's mouth.
    (1484.0, 91.0, 5.0, 7.0),
    (1524.0, 94.0, 0.0, 13.0),
    (1566.0, 97.0, 7.0, 7.0),
    (1610.0, 108.0, 9.0, 0.6),
    (1690.0, 96.0, 8.0, 5.0),
];

/// One of the four columns of [`LINE`] at a place along the coast, curved through its points.
fn along(which: fn(&(f32, f32, f32, f32)) -> f32, x: f32) -> f32 {
    let n = LINE.len();
    let i = LINE.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(n - 2);
    let at = |k: usize| (LINE[k].0, which(&LINE[k]));
    let slope = |k: usize| {
        let (a, b) = (at(k.saturating_sub(1)), at((k + 1).min(n - 1)));
        (b.1 - a.1) / (b.0 - a.0)
    };
    let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
    let h = x1 - x0;
    let t = ((x - x0) / h).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    y0 * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(i) * h * (t3 - 2.0 * t2 + t) + y1 * (3.0 * t2 - 2.0 * t3) + slope(i + 1) * h * (t3 - t2)
}

/// The shore over one column.
#[derive(Clone, Copy, Debug)]
pub struct Shore {
    /// The row the sea comes up to, between one wave and the next.
    pub water: f32,
    /// The foot of the bluff, where the beach begins.
    pub foot: f32,
    /// The top of the bluff, where the grass ends.
    pub edge: f32,
    /// 0 for sand, 1 where the sea breaks on bare rock.
    pub rocky: f32,
}

impl Shore {
    pub fn rise(&self) -> f32 {
        self.foot - self.edge
    }
    pub fn beach(&self) -> f32 {
        self.water - self.foot
    }
}

/// The shore at a place along the whole coast.
pub fn shore(x: f32) -> Shore {
    let rough = |f: f32, salt: f32| fbm(x * f + 60.0, salt * 31.0 + 5.0, 0xC0A5_7A11) - 0.5;
    let rise = along(|p| p.2, x).max(0.0);
    let beach = along(|p| p.3, x).max(0.0);
    let rocky = (1.0 - beach / 3.0).clamp(0.0, 1.0);
    let water = along(|p| p.1, x) + rough(0.055, 1.0) * 5.0 + rough(0.2, 2.0) * (1.4 + 4.0 * rocky);
    let beach = (beach + rough(0.12, 3.0) * 5.0 * (beach / 5.0).min(1.0)).max(0.0);
    let foot = water - beach;
    let rise = if rise < 1.0 { 0.0 } else { (rise * (1.0 + rough(0.13, 4.0) * 0.7)).max(1.2) };
    // Notches worn back into the top of it.
    let notch = (rough(0.31, 5.0) - 0.1).max(0.0) * 7.0 * (rise / 7.0).min(1.0);
    Shore { water, foot, edge: foot - rise - notch, rocky }
}

/// A creek in one of the worlds: its middle, from inland down to the sea, in that world's own tiles.
pub struct Creek {
    pub path: &'static [(f32, f32)],
    pub half: f32,
}

const MILL_CREEK_PATH: Creek = Creek {
    path: &[(188.0, -8.0), (184.0, 10.0), (173.0, 26.0), (177.0, 42.0), (165.0, 54.0), (150.0, 62.0), (138.0, 74.0), (128.0, 80.0)],
    half: 2.1,
};
/// The race that turns the mill's wheel, out of the creek and back into it.
const MILL_RACE: Creek = Creek { path: &[(172.6, 26.6), (176.6, 28.0), (179.2, 30.4), (179.4, 34.0), (176.6, 38.6)], half: 0.85 };
/// Where the mill's wheel stands in its race: column, and the row of its foot.
pub const MILL_WHEEL: (f32, f32) = (179.6, 33.2);
/// What gets across the bar, from the lagoon to the sea.
const MILL_MOUTH: Creek = Creek { path: &[(88.0, 82.0), (79.0, 87.0), (74.0, 92.0), (72.0, 101.0)], half: 1.5 };
/// The lagoon behind the bar: its middle, and half its size.
pub const LAGOON: (f32, f32, f32, f32) = (108.0, 82.5, 25.0, 5.6);

const CANYON_CREEK: Creek = Creek {
    path: &[
        (207.0, 57.0), (203.0, 60.0), (192.0, 62.4), (178.0, 60.6), (164.0, 61.0), (150.0, 65.4), (136.0, 67.4), (122.0, 71.6), (108.0, 73.8),
        (95.0, 79.0), (84.0, 84.0), (76.0, 90.0), (72.0, 101.0),
    ],
    half: 0.85,
};

/// The creeks of a stretch.
pub fn creeks(part: usize) -> &'static [Creek] {
    match part {
        MILL_CREEK => const { &[MILL_CREEK_PATH, MILL_RACE, MILL_MOUTH] },
        FERN_CANYON => const { &[CANYON_CREEK] },
        _ => &[],
    }
}

/// How far a spot is from a line of points, and how far along it that is.
pub fn off_line(path: &[(f32, f32)], x: f32, y: f32) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let mut along = 0.0;
    for w in path.windows(2) {
        let ((ax, ay), (bx, by)) = (w[0], w[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let t = (((x - ax) * dx + (y - ay) * dy) / (len * len)).clamp(0.0, 1.0);
        let d = ((x - ax - dx * t).powi(2) + (y - ay - dy * t).powi(2)).sqrt();
        if d < best.0 {
            best = (d, along + len * t);
        }
        along += len;
    }
    best
}

/// How far out of the fresh water a spot of a world is: below 0 in it, and in tiles from its bank.
pub fn off_fresh_water(part: usize, x: f32, y: f32) -> f32 {
    let mut d = f32::MAX;
    for c in creeks(part) {
        let (off, along) = off_line(c.path, x, y);
        d = d.min(off - c.half - (along * 0.31).sin() * 0.3 - (along * 0.83 + 2.0).sin() * 0.18);
    }
    if part == MILL_CREEK {
        let (dx, dy) = ((x - LAGOON.0) / LAGOON.2, (y - LAGOON.1) / LAGOON.3);
        let round = (dx * dx + dy * dy).sqrt();
        d = d.min((round - 1.0 + (fbm(x * 0.13, y * 0.13, 0x1A60) - 0.5) * 0.3) * LAGOON.3);
    }
    d
}

/// The canyon over one column of Fern Canyon's own tiles: the top of its ferny north wall, the foot
/// of that wall, and the near edge of its floor, where the south rim hides the rest.
#[derive(Clone, Copy, Debug)]
pub struct Canyon {
    pub rim: f32,
    pub foot: f32,
    pub near: f32,
}

/// Where the canyon runs, mouth to head: the middle of its floor, half the floor's width and the
/// height of the wall.
const CANYON: [(f32, f32, f32, f32); 8] = [
    (76.0, 86.5, 5.6, 0.2),
    (90.0, 81.5, 5.0, 3.6),
    (108.0, 74.6, 3.8, 6.4),
    (130.0, 69.5, 3.0, 8.2),
    (152.0, 65.0, 3.1, 9.2),
    (174.0, 61.5, 3.0, 9.6),
    (194.0, 61.5, 3.4, 10.4),
    (212.0, 60.0, 2.6, 10.0),
];

pub fn canyon(part: usize, x: f32) -> Option<Canyon> {
    if part != FERN_CANYON || x < CANYON[0].0 || x > CANYON[7].0 {
        return None;
    }
    let i = CANYON.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(6);
    let (a, b) = (CANYON[i], CANYON[i + 1]);
    let t = (x - a.0) / (b.0 - a.0);
    let s = t * t * (3.0 - 2.0 * t);
    let (mid, half, high) = (a.1 + (b.1 - a.1) * s, a.2 + (b.2 - a.2) * t, a.3 + (b.3 - a.3) * t);
    let rough = |f: f32, salt: f32| fbm(x * f + 9.0, salt * 17.0, 0xFE2A) - 0.5;
    // Rounded off at its head.
    let shut = ((212.0 - x) / 7.0).clamp(0.0, 1.0).sqrt();
    let foot = mid - half * shut + rough(0.21, 1.0) * 1.6;
    Some(Canyon { rim: foot - high * shut * (1.0 + rough(0.16, 2.0) * 0.5), foot, near: (mid + half * shut + rough(0.19, 3.0) * 1.6).max(foot + 0.4) })
}

/// The canyon's head, where the creek comes over the wall: column, and the row it lands at.
pub const WATERFALL: (f32, f32) = (205.0, 57.6);

/// What the ground is at a spot, before any path is laid on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    /// The top of the bluff: grass and trees.
    Land,
    /// Too steep to stand on.
    Cliff,
    Sand,
    /// Wading depth.
    Shallow,
    Deep,
    /// A creek or a lagoon.
    Creek,
    FernWall,
    CanyonFloor,
}

/// The ground at a spot of a world's own tiles, given the shore over that column.
pub fn ground(part: usize, s: &Shore, x: f32, y: f32) -> Ground {
    let wx = part as f32 * W + x;
    if y >= s.water {
        // Deeper sooner off the rocks.
        let shelf = 3.6 - 2.2 * s.rocky + (fbm(wx * 0.14, y * 0.14, 0x5EA) - 0.5) * 2.0;
        return if y < s.water + shelf { Ground::Shallow } else { Ground::Deep };
    }
    if !creeks(part).is_empty() && off_fresh_water(part, x, y) < 0.0 {
        return Ground::Creek;
    }
    if let Some(c) = canyon(part, x) {
        if y >= c.rim && y < c.foot {
            return Ground::FernWall;
        }
        if y >= c.foot && y < c.near {
            return Ground::CanyonFloor;
        }
    }
    if y >= s.foot {
        Ground::Sand
    } else if y >= s.edge {
        if s.rise() < 1.0 { Ground::Sand } else { Ground::Cliff }
    } else {
        Ground::Land
    }
}

/// A rock standing in the sea: where on the whole coast its foot is, half its width and depth at the
/// waterline, how tall it stands, and what sort it is.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub x: f32,
    pub y: f32,
    pub rx: f32,
    pub ry: f32,
    pub tall: f32,
    pub sort: RockSort,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RockSort {
    /// Sheer, with grass on its head.
    Stack,
    /// The same, white with birds.
    Roost,
    /// A stack with a hole worn through it.
    Arch,
    /// A bare fang.
    Tooth,
    /// Low and flat: somewhere to haul out.
    Shelf,
}

impl Rock {
    /// What of it stands in the water: middle, half its width and half its depth. An arch has two
    /// feet; anything else has the one, twice over.
    pub fn feet(&self) -> [(f32, f32, f32, f32); 2] {
        match self.sort {
            Arch => [(-0.745, 0.255), (0.6, 0.4)].map(|(mid, half)| (self.x + mid * self.rx, self.y, half * self.rx, self.ry * 0.8)),
            _ => [(self.x, self.y, self.rx, self.ry); 2],
        }
    }
}

use RockSort::*;
pub const ROCKS: [Rock; 34] = [
    Rock { x: 14.0, y: 84.0, rx: 2.0, ry: 1.1, tall: 5.0, sort: Tooth },
    Rock { x: 26.0, y: 97.0, rx: 4.6, ry: 2.2, tall: 10.0, sort: Stack },
    Rock { x: 38.0, y: 108.0, rx: 1.7, ry: 0.9, tall: 3.6, sort: Tooth },
    Rock { x: 62.0, y: 121.0, rx: 4.0, ry: 2.0, tall: 8.6, sort: Roost },
    Rock { x: 97.0, y: 124.5, rx: 1.8, ry: 1.0, tall: 4.2, sort: Tooth },
    Rock { x: 122.0, y: 119.0, rx: 5.4, ry: 2.5, tall: 11.5, sort: Stack },
    Rock { x: 134.0, y: 113.0, rx: 1.6, ry: 0.9, tall: 3.4, sort: Tooth },
    Rock { x: 152.0, y: 112.0, rx: 6.4, ry: 2.3, tall: 1.7, sort: Shelf },
    Rock { x: 222.0, y: 110.0, rx: 1.8, ry: 1.0, tall: 4.0, sort: Tooth },
    Rock { x: 246.0, y: 117.0, rx: 4.2, ry: 2.1, tall: 8.4, sort: Stack },
    Rock { x: 258.0, y: 113.0, rx: 1.6, ry: 0.9, tall: 3.2, sort: Tooth },
    Rock { x: 284.0, y: 109.0, rx: 3.4, ry: 1.8, tall: 6.4, sort: Roost },
    Rock { x: 452.0, y: 111.0, rx: 2.0, ry: 1.1, tall: 4.4, sort: Tooth },
    Rock { x: 465.0, y: 117.0, rx: 4.4, ry: 2.1, tall: 9.0, sort: Stack },
    Rock { x: 624.0, y: 110.0, rx: 9.5, ry: 3.0, tall: 11.0, sort: Arch },
    Rock { x: 640.0, y: 115.0, rx: 1.8, ry: 1.0, tall: 4.6, sort: Tooth },
    Rock { x: 676.0, y: 118.0, rx: 3.0, ry: 1.6, tall: 7.0, sort: Roost },
    Rock { x: 700.0, y: 131.0, rx: 4.8, ry: 2.2, tall: 9.6, sort: Stack },
    Rock { x: 736.0, y: 128.0, rx: 2.0, ry: 1.1, tall: 4.4, sort: Tooth },
    Rock { x: 1166.0, y: 111.0, rx: 4.0, ry: 2.0, tall: 7.6, sort: Stack },
    Rock { x: 1178.0, y: 108.0, rx: 1.6, ry: 0.9, tall: 3.2, sort: Tooth },
    Rock { x: 1376.0, y: 108.0, rx: 2.0, ry: 1.1, tall: 4.4, sort: Tooth },
    Rock { x: 1396.0, y: 116.0, rx: 5.0, ry: 2.3, tall: 10.6, sort: Stack },
    Rock { x: 1408.0, y: 111.0, rx: 1.7, ry: 0.9, tall: 3.6, sort: Tooth },
    Rock { x: 1420.0, y: 121.0, rx: 3.4, ry: 1.7, tall: 7.0, sort: Roost },
    Rock { x: 1433.0, y: 109.0, rx: 5.4, ry: 2.0, tall: 1.6, sort: Shelf },
    Rock { x: 1470.0, y: 110.0, rx: 3.6, ry: 1.9, tall: 7.2, sort: Stack },
    Rock { x: 1584.0, y: 112.0, rx: 2.0, ry: 1.0, tall: 4.2, sort: Tooth },
    Rock { x: 1598.0, y: 121.0, rx: 5.2, ry: 2.4, tall: 11.6, sort: Stack },
    Rock { x: 1612.0, y: 116.0, rx: 1.6, ry: 0.9, tall: 3.2, sort: Tooth },
    Rock { x: 1644.0, y: 119.0, rx: 4.0, ry: 2.0, tall: 8.8, sort: Roost },
    Rock { x: 1656.0, y: 114.0, rx: 1.7, ry: 0.9, tall: 3.8, sort: Tooth },
    Rock { x: 1238.0, y: 104.0, rx: 1.8, ry: 1.0, tall: 3.8, sort: Tooth },
    Rock { x: 560.0, y: 116.0, rx: 2.6, ry: 1.4, tall: 5.6, sort: Tooth },
];

/// The rocks off a stretch, in its own tiles (those that would hang over its edges left out).
pub fn rocks(part: usize) -> impl Iterator<Item = Rock> {
    let x0 = part as f32 * W;
    ROCKS.iter().filter(move |r| r.x - r.rx > x0 + 1.0 && r.x + r.rx < x0 + W - 1.0).map(move |r| Rock { x: r.x - x0, ..*r })
}

// ---------------------------------------------------------------------------
// The ways in, and the paths down
// ---------------------------------------------------------------------------

/// Where the ways into a stretch meet, up on the bluff.
pub fn hub(part: usize) -> (isize, isize) {
    match part {
        NORTH_RIDGE => (140, 70),
        OLD_ORCHARD => (118, 58),
        SUNNY_BLUFFS => (134, 58),
        JUNIPER_FLATS => (104, 58),
        ELK_PRAIRIE => (112, 58),
        MILL_CREEK => (112, 52),
        _ => (94, 42),
    }
}

/// The bend halfway along a way in, kept well back from the edge of the bluff.
pub(super) fn bend(part: usize, start: (isize, isize), end: (isize, isize), wob: (isize, isize)) -> (isize, isize) {
    let (x, y) = ((start.0 + end.0) / 2 + wob.0, (start.1 + end.1) / 2 + wob.1);
    let lip = (x - 14..=x + 14).step_by(4).map(|k| shore(part as f32 * W + k as f32).edge).fold(f32::MAX, f32::min);
    (x, y.min(lip as isize - 5))
}

/// Straight down the bluff at a column, from the lane that comes to its top to the sand.
fn steps(part: usize, x: isize) -> Vec<(isize, isize)> {
    let s = shore(part as f32 * W + x as f32 + 0.5);
    vec![(x, s.edge as isize - 3), (x, s.foot as isize + 2)]
}

/// The pier at Old Orchard: its column, and the rows it runs from and to.
pub const PIER: (f32, f32, f32) = (112.0, 81.0, 119.0);
/// The wider deck at the end of it: first and last columns and rows of tiles.
pub const PIER_HEAD: (usize, usize, usize, usize) = (105, 114, 113, 119);

/// Is a spot of Old Orchard's on the pier's boards?
pub fn on_pier(x: f32, y: f32) -> bool {
    let (x0, y0, x1, y1) = PIER_HEAD;
    let walk = x >= PIER.0 - 1.0 && x < PIER.0 + 2.0 && y >= PIER.1 && y < PIER.2 + 1.0;
    walk || x >= x0 as f32 && x < x1 as f32 + 1.0 && y >= y0 as f32 && y < y1 as f32 + 1.0
}
/// Where the steps go down the bluff in each stretch that has them (own tiles).
pub const STEPS: [&[isize]; 7] = [&[178], &[112], &[104], &[], &[104], &[52], &[56]];

/// The paths trodden from where the ways meet to the things worth seeing.
fn lanes(part: usize) -> Vec<Vec<(isize, isize)>> {
    let h = hub(part);
    let top = |x: isize| shore(part as f32 * W + x as f32 + 0.5).edge as isize - 3;
    // Out onto the sand, a way along it.
    let sand = |x: isize, t: f32| {
        let s = shore(part as f32 * W + x as f32 + 0.5);
        (s.foot + (s.water - s.foot) * t) as isize
    };
    let mut out: Vec<Vec<(isize, isize)>> = STEPS[part].iter().map(|&x| steps(part, x)).collect();
    match part {
        NORTH_RIDGE => {
            out.push(vec![h, (122, 82), (104, 94), (93, 101)]);
            out.push(vec![h, (158, 74), (172, 74), (178, top(178))]);
        }
        OLD_ORCHARD => {
            out.push(vec![h, (108, 64), (112, top(112))]);
            out.push(vec![(112, sand(112, 0.0)), (112, PIER.2 as isize - 1)]);
        }
        SUNNY_BLUFFS => {
            out.push(vec![h, (114, 62), (104, top(104))]);
        }
        JUNIPER_FLATS => {
            out.push(vec![h, (112, 64), (108, 72), (116, 80), (112, sand(112, 0.62))]);
        }
        ELK_PRAIRIE => {
            out.push(vec![h, (100, 64), (104, top(104))]);
        }
        MILL_CREEK => {
            out.push(vec![h, (84, 58), (60, 64), (52, top(52))]);
            // Over the bridge to the mill.
            out.push(vec![h, (130, 46), (152, 38), (176, 34), (192, 40)]);
        }
        _ => {
            out.push(vec![h, (74, 52), (58, 64), (56, top(56))]);
            // Along the sand, in at the mouth and up the canyon to the falls.
            let mut up = vec![(56, sand(56, 0.25)), (66, 87), (80, 87)];
            up.extend([92, 108, 124, 140, 156, 172, 188, 200].map(|x| {
                let c = canyon(FERN_CANYON, x as f32 + 0.5).expect("in the canyon");
                (x, (c.near - 1.5) as isize)
            }));
            out.push(up);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// What stands about
// ---------------------------------------------------------------------------

/// Something standing about on the coast, for the game to draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoastThing {
    /// The light itself, beside the keeper's house.
    Lighthouse,
    FogHorn,
    Anchor,
    Flag,
    /// Bent over by the wind off the sea.
    Cypress(u8),
    Juniper(u8),
    AppleTree(u8),
    Ladder,
    AppleCrates,
    CrabPots,
    /// Tied up at the pier.
    Boat(u8),
    BaitShack,
    /// A lamp on a post at the edge of the boards.
    Lamp,
    /// The post with a gull on it.
    Piling,
    Surfboards,
    LifeguardTower,
    Net,
    Camper,
    FireRing,
    Parasol(u8),
    SandCastle,
    Driftwood(u8),
    BigLog,
    /// What the sea has left of a ship.
    Wreck,
    Dunegrass(u8),
    Bench,
    /// Rock with the sea left behind in it, and what lives there.
    TidePool(u8),
    /// Put a coin in and look out to sea.
    Spyglass,
    TrailSign(u8),
    MillHouse,
    Reeds(u8),
    Fern(u8),
    FallenRedwood,
    Kelp(u8),
    Buoy,
    Poppies(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct CoastProp {
    pub thing: CoastThing,
    /// Where it meets the ground, in the world's own tiles.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

/// Where up or down the shore something is put, whatever the shore does there.
#[derive(Clone, Copy)]
enum At {
    /// This many tiles back from the edge of the bluff.
    Top(f32),
    /// On the sand: 0 at the foot of the bluff, 1 at the water.
    Beach(f32),
    /// This many tiles out from the water's edge.
    Out(f32),
    Row(f32),
}

use At::*;
use CoastThing::*;
const PLACED: [(usize, CoastThing, f32, At, bool); 102] = [
    // North Ridge.
    (0, Lighthouse, 80.0, Row(99.6), false),
    (0, FogHorn, 106.0, Top(3.0), false),
    (0, Flag, 101.0, Row(98.0), false),
    (0, Anchor, 98.0, Row(103.4), false),
    (0, Bench, 118.0, Top(3.4), false),
    (0, Spyglass, 123.0, Top(2.4), false),
    (0, TrailSign(0), 143.0, Row(73.5), false),
    (0, Cypress(0), 56.0, Top(5.0), false),
    (0, Cypress(1), 40.0, Top(4.0), false),
    (0, Cypress(2), 148.0, Top(4.0), false),
    (0, Cypress(0), 212.0, Top(5.0), true),
    (0, Cypress(1), 226.0, Top(4.0), false),
    (0, Cypress(2), 24.0, Top(5.0), false),
    (0, Driftwood(0), 186.0, Beach(0.5), false),
    (0, Driftwood(1), 170.0, Beach(0.4), true),
    (0, Boat(2), 192.0, Beach(0.35), false),
    (0, Kelp(0), 196.0, Out(12.0), false),
    (0, Kelp(1), 180.0, Out(16.0), false),
    (0, Buoy, 206.0, Out(24.0), false),
    // Old Orchard.
    (1, Ladder, 86.0, Row(45.0), false),
    (1, AppleCrates, 92.0, Row(50.5), false),
    (1, AppleCrates, 71.0, Row(40.5), true),
    (1, TrailSign(1), 121.0, Row(61.5), false),
    (1, BaitShack, 107.4, Row(117.2), false),
    (1, CrabPots, 106.4, Row(119.4), false),
    (1, Lamp, 113.6, Row(119.2), false),
    (1, Lamp, 111.4, Row(100.0), true),
    (1, CrabPots, 100.0, Beach(0.25), true),
    (1, Boat(0), 117.8, Row(108.0), false),
    (1, Boat(1), 118.9, Row(117.0), false),
    (1, Boat(2), 90.0, Beach(0.55), false),
    (1, Boat(2), 82.0, Beach(0.4), true),
    (1, Piling, 104.0, Row(110.0), false),
    (1, Bench, 136.0, Top(3.0), false),
    (1, Cypress(1), 28.0, Top(4.0), false),
    (1, Cypress(0), 212.0, Top(5.0), false),
    (1, Cypress(2), 226.0, Top(4.0), true),
    (1, Driftwood(1), 146.0, Beach(0.6), false),
    (1, Driftwood(0), 66.0, Beach(0.5), true),
    (1, Kelp(0), 60.0, Out(15.0), false),
    (1, Kelp(1), 160.0, Out(20.0), false),
    (1, Buoy, 142.0, Out(26.0), false),
    // Sunny Bluffs.
    (2, Camper, 146.0, Top(3.6), false),
    (2, Bench, 92.0, Top(3.0), false),
    (2, Spyglass, 112.0, Top(2.4), false),
    (2, TrailSign(2), 137.0, Row(61.5), false),
    (2, LifeguardTower, 128.0, Beach(0.5), false),
    (2, Surfboards, 112.0, Beach(0.42), false),
    (2, Net, 82.0, Beach(0.42), false),
    (2, FireRing, 66.0, Beach(0.36), false),
    (2, Parasol(0), 142.0, Beach(0.62), false),
    (2, Parasol(1), 150.0, Beach(0.5), true),
    (2, Parasol(2), 95.0, Beach(0.66), false),
    (2, SandCastle, 147.0, Beach(0.78), false),
    (2, Driftwood(0), 48.0, Beach(0.5), false),
    (2, Driftwood(1), 164.0, Beach(0.4), true),
    (2, Cypress(0), 30.0, Top(5.0), false),
    (2, Cypress(2), 200.0, Top(5.0), true),
    (2, Kelp(1), 40.0, Out(18.0), false),
    (2, Kelp(0), 174.0, Out(22.0), false),
    // Juniper Flats.
    (3, Wreck, 142.0, Beach(0.66), false),
    (3, TrailSign(3), 107.0, Row(61.5), false),
    (3, BigLog, 84.0, Beach(0.7), false),
    (3, Driftwood(0), 120.0, Beach(0.72), true),
    (3, Driftwood(1), 170.0, Beach(0.7), false),
    (3, Driftwood(0), 62.0, Beach(0.76), false),
    (3, Bench, 98.0, Beach(0.12), false),
    (3, Kelp(0), 100.0, Out(22.0), false),
    // Elk Prairie.
    (4, TrailSign(4), 115.0, Row(61.5), false),
    (4, BigLog, 146.0, Beach(0.5), true),
    (4, Driftwood(1), 90.0, Beach(0.6), false),
    (4, Driftwood(0), 60.0, Beach(0.5), true),
    (4, Driftwood(1), 182.0, Beach(0.5), true),
    (4, Bench, 112.0, Top(3.0), false),
    (4, Kelp(1), 70.0, Out(20.0), false),
    (4, Cypress(1), 204.0, Top(4.0), false),
    // Mill Creek.
    (5, MillHouse, 185.4, Row(32.6), false),
    (5, TrailSign(5), 115.0, Row(55.5), false),
    (5, Bench, 126.0, Row(74.0), false),
    (5, Driftwood(0), 96.0, Beach(0.86), false),
    (5, Driftwood(1), 118.0, Beach(0.9), true),
    (5, BigLog, 60.0, Beach(0.5), false),
    (5, Cypress(2), 178.0, Top(5.0), false),
    (5, Cypress(0), 216.0, Top(5.0), true),
    (5, Spyglass, 170.0, Top(2.4), false),
    (5, Kelp(0), 150.0, Out(20.0), false),
    (5, TidePool(0), 170.0, Beach(0.76), false),
    (5, TidePool(1), 178.0, Beach(0.6), false),
    (5, TidePool(2), 226.0, Beach(0.7), true),
    // Fern Canyon.
    (6, TrailSign(6), 97.0, Row(45.5), false),
    (6, FallenRedwood, 146.0, Row(64.4), false),
    (6, BigLog, 40.0, Beach(0.5), false),
    (6, Driftwood(0), 96.0, Beach(0.5), true),
    (6, Driftwood(1), 60.0, Beach(0.7), false),
    (6, Driftwood(0), 150.0, Beach(0.5), false),
    (6, Bench, 120.0, Top(3.0), false),
    (6, Cypress(1), 170.0, Top(4.0), false),
    (6, Cypress(0), 206.0, Top(4.0), false),
    (6, Kelp(1), 110.0, Out(20.0), false),
    (6, Kelp(0), 196.0, Out(16.0), false),
    (6, Buoy, 170.0, Out(30.0), false),
    (3, Buoy, 176.0, Out(28.0), false),
];

/// The row something is put at.
fn row_of(part: usize, x: f32, at: At) -> f32 {
    let s = shore(part as f32 * W + x);
    match at {
        Top(k) => s.edge - k,
        Beach(t) => s.foot + (s.water - s.foot) * t,
        Out(k) => s.water + k,
        Row(y) => y,
    }
}

/// A steady scatter of numbers between 0 and 1.
fn rolls(salt: u64) -> impl FnMut() -> f32 {
    let mut state = salt ^ 0x5EA_5EED;
    move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The rows of the old orchard: where its trees are, some long gone.
pub const ORCHARD: (f32, f32, f32, f32) = (44.0, 24.0, 100.0, 60.0);

/// Everything standing about in a stretch, in its own tiles.
pub fn coast_props(part: usize, world: &World) -> Vec<CoastProp> {
    let x0 = part as f32 * W;
    let mut out: Vec<CoastProp> =
        PLACED.iter().filter(|p| p.0 == part).map(|&(_, thing, x, at, flip)| CoastProp { thing, x, y: row_of(part, x, at), flip }).collect();
    let fixed = out.clone();
    let mut roll = rolls(part as u64 * 977 + 13);
    let near = |x: f32, y: f32, r: f32, all: &[CoastProp]| all.iter().any(|p| (p.x - x).abs() < r && (p.y - y).abs() < r * 0.8);
    let tile = |x: f32, y: f32| world.tile((x.max(0.0) as usize).min(WORLD_W - 1), (y.max(0.0) as usize).min(WORLD_H - 1));
    let by_path = |x: f32, y: f32, r: i32| {
        (-r..=r).any(|oy| (-r..=r).any(|ox| tile(x + ox as f32, y + oy as f32) == TileKind::Path))
    };
    // Each kind that grows here in numbers, scattered on ground that suits it.
    let mut strew = |out: &mut Vec<CoastProp>, n: usize, gap: f32, make: &dyn Fn(f32) -> CoastThing, pick: &mut dyn FnMut(&mut dyn FnMut() -> f32) -> Option<(f32, f32)>| {
        let mut left = n;
        for _ in 0..n * 12 {
            if left == 0 {
                break;
            }
            let Some((x, y)) = pick(&mut roll) else { continue };
            let (which, flip) = (roll(), roll() < 0.5);
            if x < 3.0 || y < 3.0 || x > W - 3.0 || y > WORLD_H as f32 - 3.0 || by_path(x, y, 1) || near(x, y, gap, out) || near(x, y, 3.2, &fixed) {
                continue;
            }
            out.push(CoastProp { thing: make(which), x, y, flip });
            left -= 1;
        }
    };
    let third = |r: f32| (r * 2.999) as u8;
    let bare = |x: f32, y: f32| matches!(tile(x, y), TileKind::Plains | TileKind::Wildflowers);
    // Poppies and lupin along the top of every bluff.
    strew(&mut out, 16, 5.0, &|r| Poppies(third(r)), &mut |roll| {
        let x = 4.0 + roll() * 232.0;
        let s = shore(x0 + x);
        let y = s.edge - 1.6 - roll() * 9.0;
        (s.rise() >= 1.0 && bare(x, y)).then_some((x, y))
    });
    match part {
        OLD_ORCHARD => {
            // In rows, as they were planted; a few gaps.
            let (ox0, oy0, ox1, oy1) = ORCHARD;
            let mut y = oy0;
            let mut n = 0;
            while y <= oy1 {
                let mut x = ox0;
                while x <= ox1 {
                    n += 1;
                    let keep = fbm(x * 0.21, y * 0.27, 0xA991E) > 0.4;
                    if keep && bare(x, y) && !by_path(x, y, 2) && !near(x, y, 3.4, &fixed) {
                        out.push(CoastProp { thing: AppleTree((n * 7 % 3) as u8), x: x + (n % 3) as f32 * 0.24, y, flip: n % 2 == 0 });
                    }
                    x += 7.0;
                }
                y += 6.0;
            }
        }
        JUNIPER_FLATS => {
            strew(&mut out, 60, 3.4, &|r| Dunegrass(third(r)), &mut |roll| {
                let x = 40.0 + roll() * 196.0;
                let s = shore(x0 + x);
                let y = s.foot - 3.0 + roll() * (s.water - s.foot) * 0.66;
                (tile(x, y) == TileKind::Sand || bare(x, y)).then_some((x, y))
            });
            strew(&mut out, 26, 7.0, &|r| Juniper(third(r)), &mut |roll| {
                let x = 8.0 + roll() * 224.0;
                let s = shore(x0 + x);
                let y = s.edge - 1.0 - roll() * 34.0;
                bare(x, y).then_some((x, y))
            });
        }
        MILL_CREEK => {
            strew(&mut out, 30, 2.4, &|r| Reeds(third(r)), &mut |roll| {
                let (a, d) = (roll() * std::f32::consts::TAU, 1.0 + roll() * 0.16);
                let (x, y) = (LAGOON.0 + a.cos() * LAGOON.2 * d, LAGOON.1 + a.sin() * LAGOON.3 * d);
                let off = off_fresh_water(part, x, y);
                ((-1.2..1.2).contains(&off) && y < LAGOON.1 + 3.0).then_some((x, y))
            });
        }
        FERN_CANYON => {
            strew(&mut out, 34, 2.6, &|r| Fern(third(r)), &mut |roll| {
                let x = 80.0 + roll() * 128.0;
                let c = canyon(part, x)?;
                let y = c.foot + 0.6 + roll() * 0.8;
                (off_fresh_water(part, x, y) > 0.5).then_some((x, y))
            });
        }
        _ => {}
    }
    out
}

/// Are there trees at a spot this far back from the edge of the bluff?
fn wooded(part: usize, x: f32, y: f32, back: f32) -> bool {
    let wx = part as f32 * W + x;
    // How far back they begin, and how thickly they stand behind that, in the middle of each
    // stretch; from one to the next it changes little by little.
    const AT: [(f32, f32); 7] = [(24.0, 0.52), (20.0, 0.5), (26.0, 0.48), (40.0, 0.44), (44.0, 0.48), (18.0, 0.53), (9.0, 0.6)];
    let k = (wx / W - 0.5).clamp(0.0, 5.999);
    let (a, b, t) = (AT[k as usize], AT[k as usize + 1], k.fract());
    let (from, thick) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let ragged = (fbm(wx * 0.17, y * 0.17, 0xF04E59) - 0.5) * 9.0;
    if part == OLD_ORCHARD {
        let (x0, y0, x1, y1) = ORCHARD;
        if x > x0 - 5.0 + ragged && x < x1 + 5.0 + ragged && y > y0 - 7.0 + ragged && y < y1 + 6.0 {
            return false;
        }
    }
    let n = fbm(wx * 0.055, y * 0.055, 0xF04E57) * 0.7 + fbm(wx * 0.19, y * 0.19, 0xF04E58) * 0.3;
    // Always thick along the north, where the rest of the country is.
    let north = (1.0 - y / 16.0).max(0.0) * 0.34;
    let deep = ((back - from) / 22.0).clamp(-1.0, 1.0);
    n + north + deep * 0.2 > 1.0 - thick
}

/// Which stretch of the coast this world is, told by where its sea lies.
pub fn stretch_of(world: &World) -> Option<usize> {
    let wet = |x: usize, y: usize| matches!(world.tile(x, y), TileKind::DeepOcean | TileKind::ShallowWater);
    // Nowhere else has the sea all along the bottom of it.
    if (4..WORLD_W).step_by(24).any(|x| !wet(x, WORLD_H - 4)) {
        return None;
    }
    let lines = edges_of_the_sea();
    (0..COAST_SLUGS.len()).find(|&p| {
        let right = lines[p].iter().enumerate().filter(|&(i, &row)| {
            let x = i * 6 + 3;
            wet(x, row + 2) && !wet(x, row - 3)
        });
        right.count() * 10 >= lines[p].len() * 8
    })
}

/// The first row of the sea at every sixth column of each stretch.
fn edges_of_the_sea() -> &'static [Vec<usize>; 7] {
    static ROWS: std::sync::OnceLock<[Vec<usize>; 7]> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        std::array::from_fn(|p| (3..WORLD_W).step_by(6).map(|x| shore(p as f32 * W + x as f32 + 0.5).water.ceil() as usize).collect())
    })
}

/// What colour a tile is on a small map of the world, if the coast has anything to say about it.
pub fn map_colour(part: usize, tile: TileKind, x: usize, y: usize) -> Option<[u8; 3]> {
    let s = shore(part as f32 * W + x as f32 + 0.5);
    let gold = goldness(part as f32 * W + x as f32);
    let fy = y as f32 + 0.5;
    match tile {
        TileKind::ShallowWater if fy >= s.water => Some(if fy < s.water + 1.2 { [222, 236, 232] } else { [84, 152, 166] }),
        TileKind::DeepOcean => Some(if fy < s.water + 12.0 { [44, 108, 142] } else { [32, 82, 122] }),
        TileKind::Mountain if part == FERN_CANYON && canyon(part, x as f32 + 0.5).is_some_and(|c| fy < c.near) => Some([58, 104, 58]),
        TileKind::Mountain => Some([110.0 + 72.0 * gold, 98.0 + 46.0 * gold, 88.0 + 2.0 * gold].map(|v: f32| v as u8)),
        TileKind::Sand => Some([226, 208, 164]),
        _ => None,
    }
}

/// How golden the rock is along the coast: 0 for the dark rock of North Ridge, 1 for Sunny Bluffs.
pub fn goldness(x: f32) -> f32 {
    const AT: [(f32, f32); 8] = [
        (0.0, 0.0), (200.0, 0.08), (440.0, 0.5), (540.0, 1.0), (760.0, 0.95), (1180.0, 0.7), (1360.0, 0.3), (1680.0, 0.4),
    ];
    let i = AT.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(AT.len() - 2);
    let (a, b) = (AT[i], AT[i + 1]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// What nobody can walk through, in own tiles, first and last columns and rows: the foot of the
/// light, the shack on the pier, the van, the mill.
fn solid(part: usize) -> Option<(usize, usize, usize, usize)> {
    match part {
        NORTH_RIDGE => Some((78, 97, 81, 98)),
        OLD_ORCHARD => Some((105, 115, 109, 116)),
        SUNNY_BLUFFS => {
            let y = (shore(SUNNY_BLUFFS as f32 * W + 146.0).edge - 3.6) as usize;
            Some((144, y - 1, 147, y - 1))
        }
        MILL_CREEK => Some((182, 29, 188, 31)),
        _ => None,
    }
}

/// Lets the sea into one of its worlds, whose ways in are already laid, and lays the paths down to it.
pub(super) fn build_coast(world: &mut World, part: usize) {
    for lane in lanes(part) {
        paint_lane(world, TileKind::Path, &lane, 1.2);
    }
    if part == OLD_ORCHARD {
        let (x0, y0, x1, y1) = PIER_HEAD;
        super::paint_rect(world, x0 as isize, y0 as isize, x1 as isize, y1 as isize, TileKind::Path);
    }
    let before = world.tiles.clone();
    let path = |x: isize, y: isize| {
        x >= 0 && y >= 0 && x < WORLD_W as isize && y < WORLD_H as isize && before[y as usize * WORLD_W + x as usize] == TileKind::Path
    };
    let rocks: Vec<Rock> = rocks(part).collect();
    for x in 0..WORLD_W {
        let fx = x as f32 + 0.5;
        let s = shore(part as f32 * W + fx);
        for y in 0..WORLD_H {
            let idx = y * WORLD_W + x;
            if before[idx] == TileKind::Path {
                continue;
            }
            let fy = y as f32 + 0.5;
            let (ix, iy) = (x as isize, y as isize);
            world.tiles[idx] = match ground(part, &s, fx, fy) {
                Ground::Deep if rocks.iter().any(|r| ((fx - r.x) / r.rx).powi(2) + ((fy - r.y) / r.ry).powi(2) < 1.0) => TileKind::Mountain,
                Ground::Deep => TileKind::DeepOcean,
                Ground::Shallow | Ground::Creek => TileKind::ShallowWater,
                Ground::Sand | Ground::CanyonFloor => TileKind::Sand,
                Ground::Cliff | Ground::FernWall => TileKind::Mountain,
                Ground::Land => {
                    let back = s.edge - fy;
                    let canyon_near = canyon(part, fx).is_some_and(|c| fy < c.rim && fy > c.rim - 1.6 || fy >= c.near && fy < c.near + 6.5);
                    // No tree on or beside a path, nor just south of one, where it would hide it; nor
                    // in the way of the view.
                    let by_a_path = (iy - 5..=iy + 1).any(|ny| (ix - 1..=ix + 1).any(|nx| path(nx, ny)));
                    let wet = off_fresh_water(part, fx, fy) < 1.6;
                    if !by_a_path && !wet && !canyon_near && back > 3.0 && wooded(part, fx, fy, back) {
                        TileKind::Forest
                    } else if before[idx].is_decor() && back > 5.0 && !wet && !canyon_near {
                        before[idx]
                    } else {
                        TileKind::Plains
                    }
                }
            };
            world.resource_hp[idx] = world.tiles[idx].initial_resource_charges();
        }
    }
    // No trees where they would hide what stands about.
    for &(_, thing, x, at, _) in PLACED.iter().filter(|p| p.0 == part && matches!(p.3, Top(_) | Row(_))) {
        let (wide, up, down) = match thing {
            MillHouse => (9, 13, 7),
            Cypress(_) => (6, 1, 5),
            _ => (4, 1, 4),
        };
        let (cx, cy) = (x as isize, row_of(part, x, at) as isize);
        for y in (cy - up).max(0)..=(cy + down).min(WORLD_H as isize - 1) {
            for x in (cx - wide).max(0)..=(cx + wide).min(WORLD_W as isize - 1) {
                let idx = y as usize * WORLD_W + x as usize;
                if world.tiles[idx] == TileKind::Forest {
                    world.tiles[idx] = TileKind::Plains;
                    world.resource_hp[idx] = TileKind::Plains.initial_resource_charges();
                }
            }
        }
    }
    if let Some((x0, y0, x1, y1)) = solid(part) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                world.tiles[y * WORLD_W + x] = TileKind::Mountain;
            }
        }
    }
    if part == NORTH_RIDGE {
        world
            .place_custom_structure(
                KEEPERS.to_string(),
                "Lighthouse Keeper's House".to_string(),
                91,
                99,
                4,
                coast_art::keepers_house(),
                Vec::new(),
                1,
                "none".to_string(),
                Some(coast_art::keepers_room()),
            )
            .unwrap_or_else(|e| panic!("the keeper's house: {e}"));
        clear_trees_around_roads_and_shops(world);
    }
}

/// What the news says when you first come to each stretch.
pub(super) fn event(part: usize) -> &'static str {
    match part {
        NORTH_RIDGE => "* The end of the land. The old light on the point still turns every night, though the last keeper went home years ago. Sea lions have the rocks, and the pelicans go by in a line.",
        OLD_ORCHARD => "* Somebody planted apples here a hundred years ago, right up to the edge of the sea, and they still fruit. A pier runs out from the cove below, with the boats tied up and the crab pots stacked.",
        SUNNY_BLUFFS => "* Golden bluffs, and under them the best beach on the whole coast. There are boards stood in the sand, and the waves come in clean past the arch.",
        JUNIPER_FLATS => "* The bluffs run down into dunes here, held together with grass and juniper. The ribs of an old ship stick up out of the beach, and nobody remembers her name.",
        ELK_PRAIRIE => "* The elk own this prairie. They graze it in the fog, and when the flies are bad they walk down and stand on the beach.",
        MILL_CREEK => "* The creek comes down past what is left of the mill, slows into a lagoon full of herons, and finds its way out across the bar to the sea. There are tide pools on the rocks at low water.",
        _ => "* The creek has cut a canyon to the sea here, and ferns have grown over every inch of its walls. Follow it up from the beach, under the redwoods, to the waterfall at its head.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::ways_from;

    fn world(part: usize, seed: u64) -> World {
        World::generate_area(seed, Spot::from_slug(COAST_SLUGS[part]).expect("an area"))
    }

    #[test]
    fn one_shore_runs_through_all_seven_worlds() {
        for (part, slug) in COAST_SLUGS.iter().enumerate() {
            let spot = Spot::from_slug(slug).expect("an area");
            assert_eq!((spot.col, spot.row), (part as i32, 6), "{slug} is on the bottom row");
            assert_eq!(part_of(spot), Some(part));
            for seed in [7u64, 4242] {
                let w = world(part, seed);
                assert_eq!(stretch_of(&w), Some(part), "{slug}");
                let count = |k: TileKind| w.tiles.iter().filter(|&&t| t == k).count();
                let all = WORLD_W * WORLD_H;
                assert!(count(TileKind::DeepOcean) > all / 5, "{slug}: only {} of sea", count(TileKind::DeepOcean));
                assert!(count(TileKind::Forest) > all / 14, "{slug}: only {} of trees", count(TileKind::Forest));
                assert!(count(TileKind::Plains) > all / 12, "{slug}: only {} of grass", count(TileKind::Plains));
                // The sea all along the bottom, and none of it up at the top.
                for x in 0..WORLD_W {
                    assert!(matches!(w.tile(x, WORLD_H - 1), TileKind::DeepOcean), "{slug}: {x}");
                    assert_ne!(w.tile(x, 0), TileKind::DeepOcean);
                }
            }
        }
        // It meets itself where one world gives on to the next.
        for k in 1..7 {
            let (a, b) = (shore(k as f32 * W - 0.5), shore(k as f32 * W + 0.5));
            assert!((a.water - b.water).abs() < 1.5 && (a.edge - b.edge).abs() < 1.8, "{k}: {a:?} {b:?}");
        }
        assert_eq!(part_of(Spot::from_slug("frost-hollow").unwrap()), None);
        for slug in ["wolf-ridge", "river-bend", "deer-creek", "walnut-grove"] {
            assert_eq!(stretch_of(&World::generate_area(7, Spot::from_slug(slug).unwrap())), None, "{slug}");
        }
    }

    #[test]
    fn the_paths_keep_off_the_cliffs_but_for_the_steps() {
        for part in 0..7 {
            let spot = Spot::from_slug(COAST_SLUGS[part]).unwrap();
            let w = world(part, 7);
            for x in 0..WORLD_W {
                let fx = x as f32 + 0.5;
                let s = shore(part as f32 * W + fx);
                for y in 0..WORLD_H {
                    if w.tile(x, y) != TileKind::Path {
                        continue;
                    }
                    let g = ground(part, &s, fx, y as f32 + 0.5);
                    let on_steps = STEPS[part].iter().any(|&k| (x as isize - k).abs() <= 2);
                    let ok = match g {
                        Ground::Cliff => on_steps,
                        Ground::Shallow | Ground::Deep => part == OLD_ORCHARD && on_pier(fx, y as f32 + 0.5),
                        Ground::FernWall => false,
                        _ => true,
                    };
                    assert!(ok, "{}: a path at {x},{y} on {g:?}", COAST_SLUGS[part]);
                }
            }
            // Each flight of steps comes out on the sand.
            for &k in STEPS[part] {
                let s = shore(part as f32 * W + k as f32 + 0.5);
                assert!(s.beach() > 2.5, "{}: no beach at the foot of the steps ({s:?})", COAST_SLUGS[part]);
                for y in (s.edge as usize - 2)..=(s.foot as usize + 1) {
                    assert_eq!(w.tile(k as usize, y), TileKind::Path, "{}: the steps at {k} are broken at {y}", COAST_SLUGS[part]);
                }
            }
            assert!(!ways_from(spot).is_empty());
        }
    }

    #[test]
    fn the_light_stands_on_the_point_and_everything_else_on_its_own_ground() {
        let w = world(NORTH_RIDGE, 7);
        assert_eq!(w.custom_structures.len(), 1);
        assert_eq!((w.custom_structures[0].x, w.custom_structures[0].y), (91, 99));
        for part in 0..7 {
            let w = world(part, 7);
            assert_eq!(w.custom_structures.is_empty(), part != NORTH_RIDGE);
            let props = coast_props(part, &w);
            assert!(props.len() > 20, "{}: {}", COAST_SLUGS[part], props.len());
            for p in &props {
                let s = shore(part as f32 * W + p.x);
                let g = ground(part, &s, p.x, p.y);
                let ok = match p.thing {
                    Kelp(_) | Buoy | Piling | Boat(0 | 1) => matches!(g, Ground::Deep | Ground::Shallow),
                    BaitShack | Lamp => on_pier(p.x, p.y),
                    CrabPots => on_pier(p.x, p.y) || g == Ground::Sand,
                    TidePool(_) => g == Ground::Sand,
                    Boat(_) | Wreck | Parasol(_) | SandCastle | Surfboards | LifeguardTower | Net | FireRing | BigLog | Driftwood(_) => g == Ground::Sand,
                    Reeds(_) => matches!(g, Ground::Creek | Ground::Sand | Ground::Land),
                    Fern(_) | FallenRedwood => g == Ground::CanyonFloor,
                    Dunegrass(_) => matches!(g, Ground::Sand | Ground::Land),
                    Bench if part == JUNIPER_FLATS => g == Ground::Sand,
                    _ => g == Ground::Land,
                };
                assert!(ok, "{}: {:?} stands on {g:?}", COAST_SLUGS[part], p);
            }
            for r in rocks(part) {
                let s = shore(part as f32 * W + r.x);
                assert!(r.y - r.ry > s.water + 0.5, "{}: {r:?} is ashore ({s:?})", COAST_SLUGS[part]);
            }
        }
    }

    #[test]
    fn it_can_be_mapped() {
        let Ok(dir) = std::env::var("ART_OUT") else { return };
        for part in 0..7 {
            let w = world(part, 7);
            let mut raw = Vec::new();
            for y in 0..WORLD_H {
                for x in 0..WORLD_W {
                    let lot = w.custom_structures.iter().filter_map(|c| crate::world::custom_structure_tile_rect(c.x, c.y, c.footprint)).any(|l| x >= l.0 && x <= l.2 && y >= l.1 && y <= l.3);
                    raw.extend(if lot {
                        [200, 60, 50]
                    } else {
                        map_colour(part, w.tile(x, y), x, y).unwrap_or(match w.tile(x, y) {
                            TileKind::Forest => [46, 86, 52],
                            TileKind::Path => [186, 142, 98],
                            TileKind::Plains => [134, 164, 84],
                            TileKind::ShallowWater => [96, 160, 176],
                            _ => [200, 160, 200],
                        })
                    });
                }
            }
            for p in coast_props(part, &w) {
                let i = ((p.y as usize).min(WORLD_H - 1) * WORLD_W + p.x as usize) * 3;
                raw[i..i + 3].copy_from_slice(&[255, 0, 200]);
            }
            std::fs::write(format!("{dir}/coast-{part}-{WORLD_W}x{WORLD_H}.rgb"), raw).unwrap();
        }
    }
}
