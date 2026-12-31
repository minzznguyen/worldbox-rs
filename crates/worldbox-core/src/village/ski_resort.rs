//! Cold Crown, a ski resort on a mountain (ski_mountain.rs) that lies across four worlds: the
//! village and its nursery slopes in Deer Creek, the yard and the old mine in Old Mine, the halfway
//! station in Willow Marsh and the summit in Hop Fields. The guests left in a hurry some winters
//! ago. The Nephilim came up out of the mine, and like it here (the game draws them, and what's
//! left of the lifts, from what is set out here). None of the lifts will ever go again.
//!
//! Places are given on the whole mountain's map, 480 tiles by 300; [`local`] turns them into one
//! world's own tiles.

use super::ski_art::{self as art, Blinking};
use super::ski_mountain::{on_run, seen_at, snow, wooded, Grade, Quarter, Spot2, Which, BENCHES, RUNS};
use super::ways::{Edge, Spot};
use super::{clear_trees_around_roads_and_shops, paint_lane};
use crate::world::{custom_structure_tile_rect, TileKind, World, WORLD_H, WORLD_W};
use std::sync::OnceLock;

pub const RESORT_NAME: &str = "Cold Crown";
/// Who ran it, and whose name is still on everything.
pub const COMPANY: &str = "Cold Crown Resort Co.";

/// The four worlds the mountain lies across, and which part of it each has.
pub const RESORT_SLUGS: [(&str, Which); 4] =
    [("willow-marsh", (0, 0)), ("hop-fields", (1, 0)), ("deer-creek", (0, 1)), ("old-mine", (1, 1))];

/// Which part of the mountain an area is, if it's on it.
pub fn part_of(spot: Spot) -> Option<Which> {
    RESORT_SLUGS.iter().find(|s| Some(s.0) == spot.slug()).map(|s| s.1)
}

/// Which part of the mountain this world is, told by the buildings standing in it.
pub fn quarter_of(world: &World) -> Option<Which> {
    let cs = world.custom_structures.iter().find(|cs| cs.creator == COMPANY)?;
    PLACES.iter().find(|p| p.name == cs.name).map(|p| (p.x / WORLD_W, p.y / WORLD_H))
}

struct Place {
    name: &'static str,
    /// Its anchor (bottom centre) on the whole mountain, and its size.
    x: usize,
    y: usize,
    footprint: u8,
    outside: fn() -> Blinking,
    inside: fn() -> String,
}

const PLACES: [Place; 10] = [
    Place { name: "Cold Crown Lodge", x: 86, y: 257, footprint: 4, outside: art::lodge, inside: || art::wrecked_room(1) },
    Place { name: "Frosted Mug", x: 58, y: 260, footprint: 4, outside: art::mug, inside: || art::wrecked_room(2) },
    Place { name: "Ski Rental Shop", x: 105, y: 260, footprint: 4, outside: art::rental, inside: || art::wrecked_room(3) },
    Place { name: "Gondola Station", x: 164, y: 257, footprint: 4, outside: art::gondola, inside: || art::wrecked_room(4) },
    Place { name: "Ski Patrol Hut", x: 312, y: 268, footprint: 3, outside: art::patrol, inside: || art::wrecked_room(5) },
    Place { name: "Snowcat Garage", x: 372, y: 270, footprint: 4, outside: art::garage, inside: || art::wrecked_room(6) },
    Place { name: "Cold Crown Mine", x: 424, y: 245, footprint: 4, outside: art::mine, inside: || art::wrecked_room(7) },
    Place { name: "Midway Grill", x: 142, y: 114, footprint: 4, outside: art::grill, inside: || art::wrecked_room(8) },
    Place { name: "Buried Chalet", x: 62, y: 116, footprint: 4, outside: art::chalet, inside: || art::wrecked_room(9) },
    Place { name: "Summit Hut", x: 292, y: 57, footprint: 4, outside: art::summit, inside: || art::wrecked_room(10) },
];

/// What one of the buildings looks like: its picture, and any others it goes through.
pub(super) fn picture(name: &str) -> Option<(String, Vec<String>)> {
    let pic = (PLACES.iter().find(|p| p.name == name)?.outside)();
    // Eyes in the dark: a second shut, then three open.
    Some((pic.shut, vec![pic.open; 3]))
}

/// Where the ways into each world meet, in its own tiles.
pub(super) fn hub(which: Which) -> (isize, isize) {
    match which {
        (0, 0) => (160, 119),
        (1, 0) => (78, 92),
        (0, 1) => (128, 116),
        _ => (100, 124),
    }
}

/// Where a way in from the edge of the map comes to.
pub(super) fn trail_end(which: Which, _edge: Edge) -> (isize, isize) {
    hub(which)
}

/// The paths trodden from there to the doors.
fn lanes(which: Which) -> &'static [&'static [(isize, isize)]] {
    match which {
        (0, 0) => &[&[(160, 119), (150, 118), (142, 116)], &[(160, 119), (120, 124), (88, 122), (62, 118)]],
        (1, 0) => &[&[(78, 92), (70, 78), (62, 66), (52, 59)]],
        (0, 1) => &[
            &[(128, 116), (108, 114), (86, 113), (58, 114)],
            &[(128, 116), (146, 113), (164, 109)],
            &[(105, 113), (105, 111)],
            &[(86, 112), (86, 109)],
            &[(58, 114), (58, 111)],
        ],
        _ => &[
            &[(100, 124), (86, 123), (72, 120)],
            &[(100, 124), (116, 125), (132, 122)],
            &[(132, 122), (160, 118), (178, 108), (184, 97)],
        ],
    }
}

/// The skating rink in the village: its middle and half its size, on the whole mountain.
pub const RINK: (f32, f32, f32, f32) = (78.0, 276.0, 12.0, 4.6);

/// How far a place is from the middle of the rink: 1 at its boards.
pub fn on_rink(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - RINK.0) / RINK.2, (y - RINK.1) / RINK.3);
    (dx.powi(4) + dy.powi(4)).powf(0.25)
}

/// A lift: where its line runs from and to, at the foot of its towers.
pub struct Lift {
    pub name: &'static str,
    pub from: Spot2,
    pub to: Spot2,
    /// Cabins rather than open chairs.
    pub cabins: bool,
    /// Which of its towers have snapped, counting from the bottom. The cable's down either side of them.
    pub snapped: &'static [usize],
}

pub const LIFTS: [Lift; 5] = [
    Lift { name: "Cold Crown Gondola", from: (166.0, 249.0), to: (166.0, 110.0), cabins: true, snapped: &[1, 5] },
    Lift { name: "Summit Gondola", from: (172.0, 106.0), to: (285.0, 52.0), cabins: true, snapped: &[1, 4] },
    Lift { name: "Snaggletooth Chair", from: (74.0, 246.0), to: (96.0, 78.0), cabins: false, snapped: &[1, 6] },
    Lift { name: "Giants Stair Chair", from: (322.0, 256.0), to: (306.0, 70.0), cabins: false, snapped: &[1, 7] },
    Lift { name: "Broken Horn Chair", from: (392.0, 258.0), to: (416.0, 84.0), cabins: false, snapped: &[1, 6] },
];

/// Tiles between one lift tower and the next.
const TOWER_GAP: f32 = 23.0;

impl Lift {
    pub fn length(&self) -> f32 {
        ((self.to.0 - self.from.0).powi(2) + (self.to.1 - self.from.1).powi(2)).sqrt()
    }

    /// Where the line is `t` (0 to 1) of the way up.
    pub fn at(&self, t: f32) -> Spot2 {
        (self.from.0 + (self.to.0 - self.from.0) * t, self.from.1 + (self.to.1 - self.from.1) * t)
    }

    /// Where its towers stand, bottom to top.
    pub fn towers(&self) -> Vec<Spot2> {
        let n = (self.length() / TOWER_GAP).round().max(1.0) as usize;
        (0..=n).map(|i| self.at(i as f32 / n as f32)).collect()
    }

    /// Whether the cable's come down between a tower and the next one up.
    pub fn is_down(&self, span: usize) -> bool {
        self.snapped.iter().any(|&t| t == span || t == span + 1)
    }
}

/// Something standing about on the mountain, for the game to draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResortThing {
    WelcomeSign,
    /// The board at the head of a run.
    RunSign(Grade),
    /// A slalom pole with its flag.
    GateRed,
    GateBlue,
    /// Still pointed at the run, frozen solid.
    SnowGun,
    /// Skis stood in a rack, waiting for their owners.
    SkiRack,
    /// A pair of skis and one pole in the snow, going nowhere.
    LostSkis,
    Snowcat,
    /// A car in the car park, under a winter's snow.
    BuriedCar(u8),
    /// Three storeys high. No person built it.
    GiantSnowman,
    /// A person-sized one, by a person.
    Snowman,
    /// Something big, frozen where it lay.
    FrozenBones,
    SkiJump,
    /// A safety net, torn through.
    Net,
    OreCart,
    IceSpikes,
    /// A chair off one of the lifts.
    FallenChair,
    /// A gondola cabin that came down with its cable, on its side with the glass gone.
    FallenCabin,
    Sled,
    Boulder,
}

#[derive(Clone, Copy, Debug)]
pub struct ResortProp {
    pub thing: ResortThing,
    /// Where it meets the ground, on the whole mountain.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

const fn prop(thing: ResortThing, x: f32, y: f32, flip: bool) -> ResortProp {
    ResortProp { thing, x, y, flip }
}

use ResortThing::*;
const FIXED: [ResortProp; 62] = [
    // The village.
    prop(WelcomeSign, 146.0, 276.0, false),
    prop(GiantSnowman, 118.0, 279.0, false),
    prop(Snowman, 100.0, 275.0, false),
    prop(Snowman, 95.0, 282.0, true),
    prop(SkiRack, 97.0, 264.0, false),
    prop(SkiRack, 113.0, 264.0, false),
    prop(SkiRack, 72.0, 262.0, true),
    prop(LostSkis, 126.0, 261.0, false),
    prop(LostSkis, 141.0, 256.0, true),
    prop(BuriedCar(0), 38.0, 272.0, false),
    prop(BuriedCar(1), 45.0, 272.0, false),
    prop(BuriedCar(2), 52.0, 272.0, false),
    prop(BuriedCar(3), 41.0, 279.0, false),
    prop(BuriedCar(0), 55.0, 279.0, false),
    prop(FrozenBones, 134.0, 285.0, false),
    prop(FrozenBones, 32.0, 252.0, true),
    prop(Sled, 152.0, 262.0, false),
    prop(Net, 176.0, 248.0, false),
    prop(FallenCabin, 160.0, 236.0, false),
    prop(FallenCabin, 170.0, 215.0, true),
    prop(FallenChair, 72.0, 239.0, false),
    prop(FallenChair, 79.0, 212.0, true),
    // The yard at Old Mine.
    prop(Snowcat, 356.0, 278.0, false),
    prop(Snowcat, 384.0, 279.0, true),
    prop(SkiJump, 288.0, 262.0, false),
    prop(LostSkis, 300.0, 266.0, true),
    prop(Sled, 322.0, 271.0, true),
    prop(OreCart, 434.0, 249.0, false),
    prop(OreCart, 412.0, 254.0, true),
    prop(FrozenBones, 402.0, 262.0, false),
    prop(FrozenBones, 446.0, 256.0, true),
    prop(IceSpikes, 440.0, 243.0, false),
    prop(IceSpikes, 409.0, 243.0, true),
    prop(Boulder, 450.0, 266.0, false),
    prop(Boulder, 396.0, 247.0, true),
    prop(FallenChair, 313.0, 240.0, false),
    prop(FallenChair, 325.0, 224.0, true),
    prop(FallenChair, 390.0, 219.0, false),
    prop(Net, 340.0, 252.0, false),
    // Halfway up.
    prop(SkiRack, 153.0, 117.0, false),
    prop(SkiRack, 132.0, 117.0, true),
    prop(Snowman, 126.0, 121.0, false),
    prop(IceSpikes, 76.0, 118.0, false),
    prop(IceSpikes, 49.0, 118.0, true),
    prop(FrozenBones, 84.0, 128.0, false),
    prop(FrozenBones, 178.0, 126.0, true),
    prop(LostSkis, 170.0, 122.0, false),
    prop(Snowcat, 186.0, 119.0, true),
    prop(Net, 112.0, 112.0, false),
    prop(FallenCabin, 170.0, 141.0, true),
    prop(FallenCabin, 188.0, 107.0, false),
    prop(FallenChair, 99.0, 85.0, true),
    // The top.
    prop(IceSpikes, 278.0, 56.0, false),
    prop(IceSpikes, 304.0, 58.0, true),
    prop(FallenChair, 312.0, 94.0, true),
    prop(FallenChair, 304.0, 108.0, false),
    prop(FallenCabin, 253.0, 69.0, true),
    prop(FallenChair, 406.0, 117.0, false),
    prop(FrozenBones, 326.0, 104.0, false),
    prop(Boulder, 352.0, 112.0, false),
    prop(Snowcat, 336.0, 88.0, false),
    prop(LostSkis, 300.0, 64.0, false),
];

/// A run as it shows on the whole mountain's map, a point for every tile or so of its length.
pub fn run_on_map(run: usize) -> Vec<Spot2> {
    let path = RUNS[run].path;
    let mut out = Vec::new();
    let p = |i: isize| path[i.clamp(0, path.len() as isize - 1) as usize];
    for i in 0..path.len() as isize - 1 {
        let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        let n = (((c.0 - b.0).powi(2) + (c.1 - b.1).powi(2)).sqrt() / 0.8).ceil() as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            // Rounding the corners a little, as a skier would.
            let cr = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push(seen_at(cr(a.0, b.0, c.0, d.0), cr(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

/// A place on the whole mountain, in one of its worlds' own tiles, if it is in that world.
pub fn local(which: Which, x: f32, y: f32) -> Option<Spot2> {
    let (lx, ly) = (x - (which.0 * WORLD_W) as f32, y - (which.1 * WORLD_H) as f32);
    (lx > 1.0 && ly > 1.0 && lx < WORLD_W as f32 - 1.0 && ly < WORLD_H as f32 - 1.0).then_some((lx, ly))
}

/// Everything standing about in one of the worlds, in that world's own tiles.
pub fn resort_props(which: Which) -> Vec<ResortProp> {
    let mut out: Vec<ResortProp> = FIXED.to_vec();
    for (i, run) in RUNS.iter().enumerate() {
        let line = run_on_map(i);
        // A board at the top of each run, and another at the bottom.
        let (first, last) = (line[4.min(line.len() - 1)], line[line.len() - 6]);
        out.push(prop(RunSign(run.grade), first.0 + run.half + 2.0, first.1 + 1.0, false));
        out.push(prop(RunSign(run.grade), last.0 + run.half + 1.5, last.1 - 1.0, false));
        // Snow guns along one side, a net on the other here and there.
        for (k, w) in line.chunks(26).enumerate().skip(1) {
            if w.len() < 20 {
                continue;
            }
            let side = if (k + i) % 2 == 0 { 1.0 } else { -1.0 };
            out.push(prop(SnowGun, w[9].0 + side * (run.half + 1.8), w[9].1, side > 0.0));
        }
        // The race that was on when it happened, down the Giants Stair.
        if run.name == "Giants Stair" {
            for (k, w) in line.chunks(11).enumerate().skip(1) {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                out.push(prop(if k % 2 == 0 { GateRed } else { GateBlue }, w[0].0 + side * 2.4, w[0].1, side < 0.0));
            }
        }
    }
    let towers: Vec<Spot2> = LIFTS.iter().flat_map(|l| l.towers()).collect();
    out.retain(|p| {
        let fixed = FIXED.iter().any(|f| f.x == p.x && f.y == p.y);
        let in_a_lot = PLACES.iter().any(|b| {
            let f = b.footprint as f32;
            p.x > b.x as f32 - f - 1.5 && p.x < b.x as f32 + f + 1.5 && p.y > b.y as f32 - 2.0 * f && p.y < b.y as f32 + 3.0
        });
        fixed || !in_a_lot && towers.iter().all(|t| (t.0 - p.x).abs() > 3.0 || (t.1 - p.y).abs() > 3.0)
    });
    out.iter()
        .filter_map(|p| local(which, p.x, p.y).map(|(x, y)| ResortProp { x, y, ..*p }))
        .collect()
}

/// The land of each of the four worlds, a spot to the tile.
pub fn land(which: Which) -> &'static Quarter {
    static LAND: [OnceLock<Quarter>; 4] = [const { OnceLock::new() }; 4];
    LAND[which.1 * 2 + which.0].get_or_init(|| Quarter::new(which, 1))
}

/// What colour a tile is on a small map of the world, if the mountain has anything to say about it.
pub fn map_colour(which: Which, tile: TileKind, x: usize, y: usize) -> Option<[u8; 3]> {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    match tile {
        TileKind::Path => Some([206, 196, 190]),
        TileKind::Ice => Some([150, 206, 236]),
        TileKind::Forest => Some([[52, 86, 84], [70, 104, 100], [150, 178, 190]][(x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) / 7 % 3]),
        TileKind::Snow | TileKind::Mountain => Some(super::ski_mountain::colour(land(which), fx, fy, 0.5)),
        _ => None,
    }
}

/// Raises the mountain in one of its worlds, whose ways in are already laid, and builds what
/// stands on it.
pub(super) fn build_resort(world: &mut World, which: Which) {
    for lane in lanes(which) {
        paint_lane(world, TileKind::Path, lane, 1.2);
    }
    let q = land(which);
    let (ox, oy) = ((which.0 * WORLD_W) as f32, (which.1 * WORLD_H) as f32);
    let before = world.tiles.clone();
    let path = |x: isize, y: isize| {
        x >= 0 && y >= 0 && x < WORLD_W as isize && y < WORLD_H as isize && before[y as usize * WORLD_W + x as usize] == TileKind::Path
    };
    let white = |x: usize, y: usize| snow(ox + x as f32 + 0.5, oy + y as f32 + 0.5) >= 0.5;
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            if before[idx] == TileKind::Path || !white(x, y) {
                continue;
            }
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (u, v) = q.seen(fx, fy);
            let (mx, my) = (ox + fx, oy + fy);
            let levelled = BENCHES.iter().any(|b| (mx - b.x).abs() < b.rx * 1.15 && (my - b.y).abs() < b.ry + 4.0);
            // No fir on or beside a path, nor just south of one, where it would hide it.
            let (ix, iy) = (x as isize, y as isize);
            let by_a_path = (iy - 4..=iy + 1).any(|ny| (ix - 1..=ix + 1).any(|nx| path(nx, ny)));
            world.tiles[idx] = if on_rink(mx, my) < 1.0 {
                TileKind::Ice
            } else if q.cliff(u, v) && on_run(u, v).is_none() && !levelled {
                TileKind::Mountain
            } else if !by_a_path && !levelled && wooded(u, v, q.lift(u, v)) {
                TileKind::Forest
            } else {
                TileKind::Snow
            };
            world.resource_hp[idx] = world.tiles[idx].initial_resource_charges();
        }
    }
    for p in PLACES.iter().filter(|p| (p.x / WORLD_W, p.y / WORLD_H) == which) {
        let (base, frames) = picture(p.name).expect("one of them");
        world
            .place_custom_structure(
                COMPANY.to_string(),
                p.name.to_string(),
                p.x % WORLD_W,
                p.y % WORLD_H,
                p.footprint,
                base,
                frames,
                1,
                "none".to_string(),
                Some((p.inside)()),
            )
            .unwrap_or_else(|e| panic!("{}: {e}", p.name));
    }
    clear_trees_around_roads_and_shops(world);
    // Whatever was cleared is snow, not grass.
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            if white(x, y) && matches!(world.tiles[idx], TileKind::Plains) {
                world.tiles[idx] = TileKind::Snow;
            }
        }
    }
}

/// What the news says when you first come into one of its worlds.
pub(super) fn event(which: Which) -> &'static str {
    match which {
        (0, 0) => "* Halfway up Cold Crown. The gondola came down in a storm, and its cabins are lying where they fell. Something has been at the kitchen of the Midway Grill, and one of the chalets is buried to its chimney, with a light moving about inside.",
        (1, 0) => "* The top of Cold Crown, above the last of the trees. The Nephilim like it up here: they sit out the storms round the Summit Hut, and when the wind drops they walk the empty runs, looking down at the valley.",
        (0, 1) => "* Welcome to Cold Crown, the resort village at the foot of the mountain. The guests left in one night and never sent for their skis. The lifts are wrecked, their towers snapped and their cables down in the snow. The Nephilim have the lodge now, and the rink, and all of the runs.",
        _ => "* The back yard of Cold Crown, where the snowcats were kept. The resort was built over an old mine, and somebody opened it up again to see how deep it went. That is where the Nephilim came out.",
    }
}

/// Is a spot inside a building's lot, or within `room` tiles of one?
pub fn by_a_building(world: &World, x: f32, y: f32, room: f32) -> bool {
    super::logging_town::by_a_building(world, x, y, room)
}

/// The lots, for keeping things out of doorways.
pub fn lots(world: &World) -> impl Iterator<Item = (usize, usize, usize, usize)> + '_ {
    world.custom_structures.iter().filter_map(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resort_stands_on_all_four_worlds() {
        let mut built = 0;
        for (slug, which) in RESORT_SLUGS {
            let spot = Spot::from_slug(slug).expect("an area");
            assert_eq!(part_of(spot), Some(which));
            for seed in [7u64, 4242] {
                let w = World::generate_area(seed, spot);
                assert_eq!(quarter_of(&w), Some(which), "{slug}");
                let here: Vec<_> = PLACES.iter().filter(|p| (p.x / WORLD_W, p.y / WORLD_H) == which).collect();
                assert_eq!(w.custom_structures.len(), here.len(), "{slug}");
                built += here.len();
                for (p, cs) in here.iter().zip(&w.custom_structures) {
                    assert_eq!((cs.x, cs.y), (p.x % WORLD_W, p.y % WORLD_H), "seed {seed}: {} is not where it was planned", p.name);
                    // Its door gives onto open ground.
                    let (x0, _, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                    for x in x0..=x1 {
                        for y in y1 + 1..=y1 + 2 {
                            assert!(w.tile(x, y).is_land_walkable() && w.tile(x, y) != TileKind::Forest, "{}: {:?} at the door", p.name, w.tile(x, y));
                        }
                    }
                    assert!((y1 + 1..=y1 + 4).any(|y| (x0..=x1).any(|x| w.tile(x, y) == TileKind::Path)), "{}: no path to the door", p.name);
                }
                let count = |k: TileKind| w.tiles.iter().filter(|&&t| t == k).count();
                assert!(count(TileKind::Snow) > WORLD_W * WORLD_H * 35 / 100, "{slug}: only {} of snow", count(TileKind::Snow));
                assert!(count(TileKind::Forest) > WORLD_W * WORLD_H / 10, "{slug}: only {} of firs", count(TileKind::Forest));
            }
        }
        assert_eq!(built, PLACES.len() * 2);
    }

    #[test]
    fn the_things_lying_about_are_on_the_ground() {
        for (slug, which) in RESORT_SLUGS {
            let w = World::generate_area(7, Spot::from_slug(slug).unwrap());
            let props = resort_props(which);
            assert!(props.len() > 10, "{slug}: {}", props.len());
            for p in &props {
                assert!(!by_a_building(&w, p.x, p.y, -0.2), "{slug}: {p:?} is in a building");
            }
        }
        for (i, r) in RUNS.iter().enumerate() {
            let line = run_on_map(i);
            assert!(line.first().unwrap().1 + 60.0 < line.last().unwrap().1, "{} goes down", r.name);
        }
    }

    #[test]
    fn every_lift_is_broken_on_every_map_it_crosses() {
        for l in &LIFTS {
            let feet = l.towers();
            for which in RESORT_SLUGS.map(|r| r.1) {
                let here: Vec<usize> = (0..feet.len()).filter(|&i| local(which, feet[i].0, feet[i].1).is_some()).collect();
                assert!(here.len() < 2 || here.iter().any(|i| l.snapped.contains(i)), "{} stands whole in {which:?}", l.name);
            }
            // (The stations at either end are still up.)
            assert!(!l.snapped.contains(&0) && !l.snapped.contains(&(feet.len() - 1)), "{}", l.name);
            assert!((0..feet.len() - 1).any(|s| l.is_down(s)) && (0..feet.len() - 1).any(|s| !l.is_down(s)), "{}", l.name);
        }
        for (slug, which) in RESORT_SLUGS {
            let w = World::generate_area(4242, Spot::from_slug(slug).unwrap());
            let fallen: Vec<_> = resort_props(which).into_iter().filter(|p| matches!(p.thing, FallenChair | FallenCabin)).collect();
            assert!(fallen.len() >= 3, "{slug}: {}", fallen.len());
            let off: Vec<_> = fallen.iter().filter(|p| w.tile(p.x as usize, p.y as usize) != TileKind::Snow).collect();
            assert!(off.is_empty(), "{slug}: not on the snow: {off:?}");
        }
    }

    #[test]
    fn it_can_be_mapped() {
        let Ok(dir) = std::env::var("ART_OUT") else { return };
        for (slug, which) in RESORT_SLUGS {
            let w = World::generate_area(7, Spot::from_slug(slug).unwrap());
            let mut raw = Vec::new();
            for y in 0..WORLD_H {
                for x in 0..WORLD_W {
                    let t = w.tile(x, y);
                    let lot = lots(&w).any(|l| x >= l.0 && x <= l.2 && y >= l.1 && y <= l.3);
                    raw.extend(if lot { [200, 60, 50] } else { map_colour(which, t, x, y).unwrap_or([120, 160, 80]) });
                }
            }
            for p in resort_props(which) {
                let i = (p.y as usize * WORLD_W + p.x as usize) * 3;
                raw[i..i + 3].copy_from_slice(&[255, 0, 200]);
            }
            for t in LIFTS.iter().flat_map(|l| l.towers()).filter_map(|t| local(which, t.0, t.1)) {
                let i = (t.1 as usize * WORLD_W + t.0 as usize) * 3;
                raw[i..i + 3].copy_from_slice(&[0, 0, 0]);
            }
            std::fs::write(format!("{dir}/tiles-{}{}-{WORLD_W}x{WORLD_H}.rgb", which.0, which.1), raw).unwrap();
        }
    }
}
