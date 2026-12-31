//! Camp Frost Hollow: the abandoned summer camp in Frost Hollow. A mess hall, four cabins and the
//! rest of it round a playing field, above a lake with a dock, left exactly as it was the night the
//! head count came out one too many. The forest has been coming back in ever since. No one is here
//! but the animals. The game (its own summer_camp.rs) paints the lake and draws what was left lying
//! about, whose places [`left_behind`] gives.

use super::camp_art::{self as art, Blinking};
use super::ways::Edge;
use super::{clear_trees_around_roads_and_shops, paint_lane, paint_rect};
use super::scale::Scaled;
use crate::world::{custom_structure_tile_rect, fbm, TileKind, World, WORLD_H, WORLD_W};

/// The area world it stands in.
pub const CAMP_AREA_SLUG: &str = "frost-hollow";
/// Who put the buildings up, and what the place was called.
pub const CAMP_NAME: &str = "Camp Frost Hollow";

struct Hut {
    name: &'static str,
    /// Its anchor (bottom centre) and size.
    x: usize,
    y: usize,
    footprint: u8,
    outside: fn() -> Blinking,
}

const HUTS: [Hut; 10] = [
    Hut { name: "Mess Hall", x: 112, y: 64, footprint: 4, outside: art::mess_hall },
    Hut { name: "Camp Office", x: 90, y: 66, footprint: 4, outside: art::office },
    Hut { name: "Camp Canteen", x: 134, y: 66, footprint: 4, outside: art::canteen },
    Hut { name: "Infirmary", x: 74, y: 79, footprint: 4, outside: art::infirmary },
    Hut { name: "Craft Hut", x: 155, y: 73, footprint: 4, outside: art::craft_hut },
    Hut { name: "Owl Cabin", x: 81, y: 47, footprint: 4, outside: art::owl_cabin },
    Hut { name: "Fox Cabin", x: 102, y: 43, footprint: 4, outside: art::fox_cabin },
    Hut { name: "Bear Cabin", x: 125, y: 45, footprint: 4, outside: art::bear_cabin },
    Hut { name: "Otter Cabin", x: 194, y: 107, footprint: 4, outside: art::otter_cabin },
    Hut { name: "Boathouse", x: 127, y: 97, footprint: 4, outside: art::boathouse },
];

/// What one of the buildings looks like: its picture, and any others it goes through.
pub(super) fn picture(name: &str) -> Option<(String, Vec<String>)> {
    let pic = (HUTS.iter().find(|h| h.name == name)?.outside)();
    // A second with its lamp out or its eyes shut, then three with them open.
    let frames = if pic.open == pic.shut { Vec::new() } else { vec![pic.open; 3] };
    Some((pic.shut, frames))
}

/// Where the ways in all meet: the middle of the field.
pub(super) const HUB: (isize, isize) = (112, 80);

/// The trail in from an edge, from where it starts to the field.
pub(super) fn trail(edge: Edge, start: (isize, isize)) -> Vec<(isize, isize)> {
    let mut way = vec![start];
    way.extend(match edge {
        Edge::West => vec![(44, 114), (66, 109), (80, 104), (80, 96), (92, 86)],
        Edge::South => vec![(77, 122), (80, 104), (80, 96), (92, 86)],
        _ => vec![(206, 90), (180, 85), (150, 84), (130, 83)],
    });
    way.push(HUB);
    way
}

/// The paths trodden between the buildings, and down to the lake.
const LANES: [&[(isize, isize)]; 14] = [
    &[HUB, (112, 72), (112, 66)],
    &[(112, 73), (101, 71), (90, 68)],
    &[(112, 73), (123, 71), (134, 68)],
    &[(92, 86), (82, 83), (74, 81)],
    &[(130, 83), (145, 79), (155, 75)],
    // Up the hill to the cabins.
    &[(101, 71), (101, 60), (101, 52), (102, 45)],
    &[(101, 53), (91, 51), (81, 49)],
    &[(101, 53), (114, 51), (125, 47)],
    // The boathouse, the dock and the last cabin.
    &[(122, 83), (118, 90), (118, 98), (127, 99)],
    &[(150, 84), (150, 92)],
    &[(190, 87), (203, 97), (203, 106), (197, 109)],
    // The fire circle, the archery range, and the privies.
    &[(80, 102), (91, 104), (101, 106)],
    &[(58, 111), (52, 104), (48, 97)],
    &[(90, 68), (79, 68), (66, 67)],
];

/// Out to the ropes in the trees, and to where the tents were.
const FAR_LANES: [&[(isize, isize)]; 2] = [&[(155, 75), (161, 75), (168, 71), (173, 69)], &[(206, 90), (211, 84), (212, 77)]];

/// One that isn't on the camp's own map: a narrow way through the trees from behind the cabins.
const SECRET_LANE: [(isize, isize); 6] = [(125, 47), (134, 49), (143, 41), (147, 31), (156, 24), (161, 18)];

/// The lake: its middle and half its size.
pub const LAKE: (f32, f32, f32, f32) = (152.0, 112.0, 36.0, 19.0);

/// The dock: its first and last columns, and the rows it runs from and to; and the wider end of it.
pub const DOCK: (f32, f32, f32, f32) = (149.0, 152.0, 91.0, 105.0);
pub const DOCK_HEAD: (f32, f32, f32, f32) = (143.0, 158.0, 102.0, 106.0);
/// The boards in front of the boathouse.
pub const JETTY: (f32, f32, f32, f32) = (121.0, 133.0, 98.0, 102.0);

/// Is a spot on boards over the water?
pub fn on_boards(x: f32, y: f32) -> bool {
    [DOCK, DOCK_HEAD, JETTY].iter().any(|b| x >= b.0 && x < b.1 && y >= b.2 && y < b.3)
}

/// How far out of the lake a spot is: below 0 in it, and near enough in tiles from its shore.
pub fn off_lake(x: f32, y: f32) -> f32 {
    let rough = (fbm(x * 0.11, y * 0.11, 0x1A7E) - 0.5) * 0.24;
    let round = |cx: f32, cy: f32, rx: f32, ry: f32, wavy: f32| {
        let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
        let (d, a) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
        let shape = 1.0 + wavy * (0.07 * (a * 3.0 + 0.8).sin() + 0.05 * (a * 5.0 + 2.2).sin()) + rough;
        // Stretched the way the oval is.
        let slack = 1.0 + (rx / ry - 1.0) * dx.abs() / d.max(0.01);
        (d - shape) * ry * slack
    };
    let lake = round(LAKE.0, LAKE.1, LAKE.2, LAKE.3, 1.0);
    // One spring it came up round the last cabin, and never went back down.
    let flood = round(193.0, 110.5, 9.5, 5.6, 0.4);
    // Smoothly into one another.
    let k = (0.5 + (flood - lake) / 6.0).clamp(0.0, 1.0);
    flood + (lake - flood) * k - 1.5 * k * (1.0 - k)
}

/// The bathing beach, on the lake's north shore: how much of a spot's ground is sand (0 to 1).
pub fn on_beach(x: f32, y: f32) -> f32 {
    let d = off_lake(x, y);
    if y > LAKE.1 - 6.0 || d > 6.5 {
        return 0.0;
    }
    let across = 1.0 - ((x - 152.0).abs() - 17.0).max(0.0) / 5.0;
    let up = 1.0 - (d - 3.4 - (fbm(x * 0.2, 4.0, 0xBEAC) - 0.5) * 3.0).max(0.0) / 1.2;
    across.min(up).clamp(0.0, 1.0)
}

/// The open ground: each clearing's middle and half its size.
const CLEARINGS: [(f32, f32, f32, f32); 19] = [
    // The field, and the row of buildings along the top of it.
    (112.0, 80.0, 34.0, 12.0),
    (112.0, 66.0, 36.0, 8.0),
    (74.0, 78.0, 10.0, 9.0),
    (155.0, 73.0, 11.0, 9.0),
    // The cabins.
    (81.0, 45.0, 9.0, 8.0),
    (102.0, 42.0, 9.0, 8.0),
    (125.0, 44.0, 9.0, 8.0),
    (102.0, 53.0, 24.0, 5.0),
    (196.0, 104.0, 12.0, 9.0),
    // The playground and the fire circle.
    (102.0, 94.0, 15.0, 6.0),
    (102.0, 107.0, 11.0, 8.0),
    (127.0, 92.0, 12.0, 8.0),
    // The beach.
    (152.0, 90.0, 26.0, 8.0),
    // The archery range.
    (48.0, 90.0, 14.0, 11.0),
    // The bus, the privies, the ropes, the tents.
    (56.0, 118.0, 14.0, 7.0),
    (64.0, 65.0, 9.0, 6.0),
    (178.0, 61.0, 17.0, 9.0),
    (212.0, 76.0, 15.0, 10.0),
    // And one nobody was told about.
    (163.0, 14.0, 10.0, 7.0),
];

/// How far into a clearing a spot is: above 1 in the open, below it among the trees.
pub fn open_ground(x: f32, y: f32) -> f32 {
    let mut open = 0.0f32;
    for (cx, cy, rx, ry) in CLEARINGS {
        let (dx, dy) = (((x - cx) / rx).abs(), ((y - cy) / ry).abs());
        // Rounded boxes.
        let d = (dx.powf(2.6) + dy.powf(2.6)).powf(1.0 / 2.6);
        open = open.max(1.0 / d.max(0.05));
    }
    let ragged = 1.0 + (fbm(x * 0.16, y * 0.16, 0xCA3F) - 0.5) * 0.5;
    open * ragged
}

/// Something left behind, for the game to draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Left {
    /// Over the way in, a letter or two gone.
    Arch,
    Bus,
    Suitcases,
    Flagpole,
    Signpost,
    /// Today's programme.
    Notices,
    /// The dinner bell.
    Bell,
    Picnic(u8),
    /// Three swings. One of them is going.
    Swings,
    Roundabout,
    Tetherball,
    /// The big oak with a tyre on a rope.
    TyreOak,
    FireRing,
    LogSeat(u8),
    /// Where whoever was telling the story sat.
    StoryChair,
    Teddy,
    /// The one lamp that still comes on.
    Lamp,
    CanoeRack,
    /// Pulled up on the sand.
    Canoe(u8),
    SunkCanoe,
    /// Out on the water by itself.
    AdriftCanoe,
    Raft,
    LifeguardChair,
    LifeRing,
    /// The floats on the rope round the bathing place.
    Float,
    Towel(u8),
    Target(u8),
    BowRack,
    Privy(u8),
    /// Somebody's whole week's socks.
    WashingLine,
    Tent(u8),
    Ropes,
    Bicycle,
    Woodpile,
    FallenTree,
    /// A log lying in the lake, for the turtles.
    TurtleLog,
    /// A den of branches, out where nobody was meant to go. Somebody keeps its lantern lit.
    Fort,
    Fern(u8),
    LongGrass(u8),
    Daisies(u8),
    Toadstools(u8),
    Reeds(u8),
    /// Flat on the water.
    Lilies(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Leaving {
    pub what: Left,
    /// Where it meets the ground, in tiles.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

const fn put(what: Left, x: f32, y: f32, flip: bool) -> Leaving {
    Leaving { what, x, y, flip }
}

use Left::*;
const FIXED: [Leaving; 63] = [
    put(Arch, 81.0, 101.6, false),
    put(Bus, 54.0, 121.6, false),
    put(Suitcases, 65.5, 119.6, false),
    put(Signpost, 98.4, 87.6, false),
    put(Notices, 121.6, 79.4, false),
    put(Flagpole, 106.4, 77.4, false),
    put(Bell, 119.6, 66.8, false),
    put(Picnic(0), 96.5, 76.6, false),
    put(Picnic(1), 128.0, 76.0, false),
    put(Picnic(0), 141.6, 74.6, true),
    put(Picnic(1), 84.4, 74.6, true),
    // The playground.
    put(Swings, 98.0, 95.4, false),
    put(Roundabout, 109.6, 95.6, false),
    put(Tetherball, 116.0, 87.4, false),
    put(TyreOak, 168.0, 81.4, false),
    // The fire circle.
    put(FireRing, 102.6, 109.0, false),
    put(LogSeat(0), 95.4, 107.6, false),
    put(LogSeat(1), 96.6, 111.6, false),
    put(LogSeat(1), 108.4, 111.8, true),
    put(LogSeat(0), 109.8, 107.8, true),
    put(StoryChair, 102.6, 103.6, false),
    put(Teddy, 96.8, 110.9, false),
    put(Lamp, 107.4, 103.4, false),
    put(Woodpile, 112.4, 104.6, false),
    // The water front.
    put(CanoeRack, 136.6, 91.6, false),
    put(Canoe(0), 143.6, 90.6, false),
    put(Canoe(1), 113.6, 100.6, true),
    put(SunkCanoe, 136.0, 104.6, false),
    put(AdriftCanoe, 166.0, 117.0, false),
    put(Raft, 166.4, 104.4, false),
    put(LifeguardChair, 158.6, 90.4, false),
    put(LifeRing, 147.0, 89.6, false),
    put(Towel(0), 163.6, 90.4, false),
    put(Towel(1), 167.0, 92.0, true),
    put(Towel(2), 154.6, 89.4, false),
    // The archery range.
    put(Target(0), 41.0, 84.6, false),
    put(Target(1), 48.0, 83.4, false),
    put(Target(2), 55.0, 84.6, false),
    put(BowRack, 58.0, 97.0, false),
    // The privies.
    put(Privy(0), 61.0, 65.6, false),
    put(Privy(1), 66.4, 65.0, false),
    // The cabins' own bits and pieces.
    put(WashingLine, 91.6, 47.4, false),
    put(Bicycle, 80.6, 66.0, false),
    put(Bicycle, 143.4, 67.0, true),
    // The tents, down where they were pitched.
    put(Tent(0), 204.6, 76.0, false),
    put(Tent(1), 213.6, 71.4, false),
    put(Tent(2), 221.0, 77.0, true),
    put(FireRing, 217.0, 82.2, false),
    put(LogSeat(1), 221.0, 84.4, true),
    put(Ropes, 178.0, 64.4, false),
    // Fallen since.
    put(FallenTree, 134.0, 55.4, false),
    put(FallenTree, 63.0, 91.4, true),
    put(TurtleLog, 129.0, 121.0, false),
    put(Fort, 163.0, 15.6, false),
    // The rope round the bathing place.
    put(Float, 139.6, 97.4, false),
    put(Float, 139.0, 101.4, false),
    put(Float, 139.4, 105.4, false),
    put(Float, 141.6, 109.0, false),
    put(Float, 159.4, 109.4, false),
    put(Float, 161.8, 106.0, false),
    put(Float, 162.4, 102.0, false),
    put(Float, 162.2, 98.4, false),
    put(Float, 150.4, 110.2, false),
];

/// Is this world the camp?
pub fn is_camp(world: &World) -> bool {
    world.custom_structures.iter().any(|cs| cs.creator == CAMP_NAME)
}

/// Is a spot inside a building's lot, or within `room` tiles of one?
fn by_a_building(world: &World, x: f32, y: f32, room: f32) -> bool {
    super::logging_town::by_a_building(world, x, y, room)
}

/// How much room each fixed thing takes up on the ground: half its width, and rows up from its foot.
fn room_for(what: Left) -> (f32, f32) {
    match what {
        Bus => (9.0, 5.0),
        Swings | Fort => (6.5, 1.5),
        Ropes => (11.0, 2.0),
        Arch => (6.0, 1.5),
        FallenTree => (9.0, 2.0),
        TyreOak => (5.0, 3.0),
        CanoeRack | WashingLine | Picnic(_) | LogSeat(_) => (4.0, 1.5),
        Float | Towel(_) | Teddy => (1.5, 1.0),
        Tent(_) | Canoe(_) | AdriftCanoe | SunkCanoe | Raft | TurtleLog => (4.5, 2.0),
        _ => (2.4, 1.4),
    }
}

/// Everything left lying about the camp, and what has grown up round it.
pub fn left_behind(world: &World) -> Vec<Leaving> {
    let mut out = FIXED.to_vec();
    let mut state = 0xF05_7A11u64;
    let mut roll = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    let tile = |x: f32, y: f32| world.tile((x.max(0.0) as usize).min(WORLD_W - 1), (y.max(0.0) as usize).min(WORLD_H - 1));
    let clear = |x: f32, y: f32| {
        !by_a_building(world, x, y, 0.8)
            && FIXED.iter().all(|f| {
                let (half, up) = room_for(f.what);
                let (half, up) = (half * f.what.big(), up * f.what.big().max(0.7));
                (f.x - x).abs() > half + 0.8 || y > f.y + 1.2 || y < f.y - up
            })
    };
    let third = |r: f32| (r * 2.999) as u8;
    // Long grass, ferns and flowers on a loose grid, thickest where the trees begin.
    let mut y = 8.0;
    while y < 142.0 {
        let mut x = 28.0;
        while x < 226.0 {
            let (px, py) = (x + roll() * 3.0, y + roll() * 2.2);
            let (which, kind, keep, flip) = (roll(), roll(), roll(), roll() < 0.5);
            x += 3.4;
            let open = open_ground(px, py);
            let bare = |ox: f32, oy: f32| matches!(tile(px + ox, py + oy), TileKind::Plains | TileKind::Wildflowers);
            if open < 0.94 || off_lake(px, py) < 1.6 || !(bare(-1.2, 0.0) && bare(1.2, 0.0) && bare(0.0, -0.8) && bare(0.0, 0.6)) || !clear(px, py) {
                continue;
            }
            // How near the trees: 1 at the edge of a clearing, 0 out in the middle of one.
            let edge = ((1.9 - open) / 0.9).clamp(0.0, 1.0);
            if keep > 0.2 + edge * 0.62 {
                continue;
            }
            let what = if kind < 0.14 + edge * 0.5 {
                Fern(third(which))
            } else if kind < 0.68 + edge * 0.2 {
                LongGrass(third(which))
            } else if kind < 0.94 {
                Daisies(third(which))
            } else {
                Toadstools(third(which))
            };
            out.push(put(what, px, py, flip));
        }
        y += 2.6;
    }
    // Reeds round the lake, but for the beach and the boards, and lilies out from them.
    for _ in 0..1500 {
        let (px, py, which, flip) = (108.0 + roll() * 98.0, 88.0 + roll() * 46.0, roll(), roll() < 0.5);
        let d = off_lake(px, py);
        let near = |what: fn(u8) -> Left, r: f32, all: &[Leaving]| all.iter().any(|p| p.what == what(0) || p.what == what(1) || p.what == what(2)).then(|| all.iter().any(|p| matches!(p.what, Reeds(_) | Lilies(_)) && (p.x - px).abs() < r && (p.y - py).abs() < r * 0.6)).unwrap_or(false);
        let by_boards = [DOCK, DOCK_HEAD, JETTY].iter().any(|b| px > b.0 - 2.0 && px < b.1 + 2.0 && py > b.2 - 2.0 && py < b.3 + 2.5);
        let clear = !by_boards && on_beach(px, py) <= 0.0 && clear(px, py) && tile(px, py) != TileKind::Path;
        if (-0.6..0.9).contains(&d) && clear && (px < 131.0 || px > 174.0 || py > 112.0) && !near(Reeds, 1.9, &out) {
            out.push(put(Reeds(third(which)), px, py, flip));
        } else if (-4.6..-1.3).contains(&d) && clear && (px < 137.0 || px > 172.0 || py > 118.0) && fbm(px * 0.12, py * 0.16, 0x1117) > 0.53 && !near(Lilies, 3.4, &out) {
            out.push(put(Lilies(third(which)), px, py, flip));
        }
    }
    out
}

/// What colour a tile is on a small map of the camp, if it has anything to say about it.
pub fn map_colour(tile: TileKind, x: usize, y: usize) -> Option<[u8; 3]> {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    match tile {
        TileKind::ShallowWater => Some([104, 158, 148]),
        TileKind::DeepOcean => Some(if off_lake(fx, fy) < -9.0 { [38, 92, 96] } else { [58, 118, 116] }),
        TileKind::Sand => Some([214, 198, 156]),
        TileKind::Path if on_boards(fx, fy) => Some([150, 122, 92]),
        _ => None,
    }
}

/// Lets the forest back in round the clearings, digs the lake and puts up what is left of the camp.
/// The ways in are laid already (see [`trail`]).
pub(super) fn build_camp(world: &mut World) {
    for lane in LANES.iter().chain(&FAR_LANES) {
        paint_lane(world, TileKind::Path, lane, 1.1);
    }
    paint_lane(world, TileKind::Path, &SECRET_LANE, 0.6);
    let laid: Vec<bool> = world.tiles.iter().map(|&t| t == TileKind::Path).collect();
    let path = |x: isize, y: isize| x >= 0 && y >= 0 && x < WORLD_W as isize && y < WORLD_H as isize && laid[y as usize * WORLD_W + x as usize];
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            if laid[idx] {
                continue;
            }
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (ix, iy) = (x as isize, y as isize);
            let open = open_ground(fx, fy);
            // No tree on or beside a path, nor just south of one, where it would hide it.
            let by_a_path = (iy - 4..=iy + 1).any(|ny| (ix - 1..=ix + 1).any(|nx| path(nx, ny)));
            let woods = fbm(fx * 0.07, fy * 0.07, world.seed ^ 0xCA4B) * 0.65 + fbm(fx * 0.21, fy * 0.21, world.seed ^ 0xCA4C) * 0.35;
            // Coming back: a few already out on the open ground.
            let sapling = open < 1.35 && fbm(fx * 0.5, fy * 0.5, 0x5A91) > 0.7;
            let was = world.tiles[idx];
            world.tiles[idx] = if !by_a_path && off_lake(fx, fy) > 2.6 && (open < 1.0 && woods > 0.36 || sapling) {
                TileKind::Forest
            } else if matches!(was, TileKind::Wildflowers) || was.is_decor() && open > 1.6 {
                was
            } else {
                TileKind::Plains
            };
            world.resource_hp[idx] = world.tiles[idx].initial_resource_charges();
        }
    }
    // Nothing growing where it would hide what was left.
    for f in FIXED {
        let (half, up) = room_for(f.what);
        for y in (f.y - up - 3.0) as usize..=((f.y + 6.0) as usize).min(WORLD_H - 1) {
            for x in (f.x - half - 3.0) as usize..=((f.x + half + 3.0) as usize).min(WORLD_W - 1) {
                let idx = y * WORLD_W + x;
                let (dx, dy) = ((x as f32 + 0.5 - f.x) / (half + 2.0), (y as f32 + 0.5 - f.y - 1.5) / (up * 0.5 + 4.0));
                if dx * dx + dy * dy > 0.85 + fbm(x as f32 * 0.3, y as f32 * 0.3, 0x5EE) * 0.5 {
                    continue;
                }
                if world.tiles[idx] == TileKind::Forest || world.tiles[idx].is_decor() {
                    world.tiles[idx] = TileKind::Plains;
                    world.resource_hp[idx] = TileKind::Plains.initial_resource_charges();
                }
            }
        }
    }
    for (k, h) in HUTS.iter().enumerate() {
        let (base, frames) = picture(h.name).expect("one of them");
        world
            .place_custom_structure(
                CAMP_NAME.to_string(),
                h.name.to_string(),
                h.x,
                h.y,
                h.footprint,
                base,
                frames,
                1,
                "none".to_string(),
                Some(art::wild_room(k as u32 + 1)),
            )
            .unwrap_or_else(|e| panic!("{}: {e}", h.name));
    }
    clear_trees_around_roads_and_shops(world);
    // The boards go down before the water, and the water goes round them.
    for (x0, x1, y0, y1) in [DOCK, DOCK_HEAD, JETTY] {
        paint_rect(world, x0 as isize, y0 as isize, x1 as isize - 1, y1 as isize - 1, TileKind::Path);
    }
    let lots: Vec<_> = world.custom_structures.iter().filter_map(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint)).collect();
    for y in 80..WORLD_H {
        for x in 100..WORLD_W {
            let idx = y * WORLD_W + x;
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = off_lake(fx, fy);
            let kept = world.tiles[idx] == TileKind::Path && (on_boards(fx, fy) || d > -0.6);
            if kept || lots.iter().any(|&(x0, y0, x1, y1)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y)) {
                continue;
            }
            // Shelving gently off the beach, and round the drowned cabin.
            let shelf = if fy < LAKE.1 - 4.0 && (133.0..171.0).contains(&fx) { 6.0 } else if fx > 184.0 { 99.0 } else { 2.6 };
            let new = if d < -shelf {
                TileKind::DeepOcean
            } else if d < 0.0 {
                TileKind::ShallowWater
            } else if on_beach(fx, fy) > 0.5 {
                TileKind::Sand
            } else {
                continue;
            };
            world.tiles[idx] = new;
            world.resource_hp[idx] = new.initial_resource_charges();
        }
    }
}

/// What the news says when you first come here.
pub(super) const EVENT: &str = "* Camp Frost Hollow closed the night the head count came out one too many. The tables are still laid, the beds are still made, and one canoe never came back in. The owls, foxes, otters and one very large bear have each moved into the cabin with their name on it, and there is a swing by the fire circle that goes by itself.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;

    #[test]
    fn the_camp_stands_round_its_field_above_the_lake() {
        let spot = Spot::from_slug(CAMP_AREA_SLUG).expect("an area");
        for seed in [7u64, 31337, 4242, 99] {
            let w = World::generate_area(seed, spot);
            assert!(is_camp(&w));
            assert!(w.units.is_empty(), "nobody is here");
            assert_eq!(w.custom_structures.len(), HUTS.len());
            let mut bad = Vec::new();
            for (h, cs) in HUTS.iter().zip(&w.custom_structures) {
                assert_eq!((cs.name.as_str(), cs.x, cs.y), (h.name, h.x, h.y), "seed {seed}: built where it was planned");
                assert!(!cs.interior_art.is_empty() && cs.has_detailed_rooms(), "{}: can be gone into", h.name);
                assert!(crate::village_interiors::village_interior_plane(h.name).is_some(), "{} has rooms", h.name);
                let (x0, y0, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                for y in y0..=(y1 + 3) {
                    for x in x0..=x1 {
                        let t = w.tile(x, y);
                        if t == TileKind::Forest || y <= y1 && (!t.is_land_walkable() || t == TileKind::Path) {
                            bad.push((h.name, x, y, t));
                        }
                    }
                }
                // There is a way to its door: along the paths, or wading.
                let door = (x0..=x1).any(|x| matches!(w.tile(x, y1 + 1), TileKind::Path | TileKind::ShallowWater) || matches!(w.tile(x, y1 + 2), TileKind::Path | TileKind::ShallowWater));
                assert!(door, "seed {seed}: no way to the door of the {}", h.name);
            }
            assert!(bad.is_empty(), "seed {seed}: under the buildings: {bad:?}");
            let count = |k: TileKind| w.tiles.iter().filter(|&&t| t == k).count();
            assert!((900..3200).contains(&count(TileKind::DeepOcean)), "{} of lake", count(TileKind::DeepOcean));
            assert!(count(TileKind::Sand) > 60, "{} of beach", count(TileKind::Sand));
            // The dock can be walked to the end of.
            for y in DOCK.2 as usize..DOCK.3 as usize {
                assert_eq!(w.tile(150, y), TileKind::Path, "the dock at row {y}");
            }
            assert_eq!(crate::village::coast::stretch_of(&w), None, "it's a lake, not the sea");
        }
    }

    #[test]
    fn what_was_left_lies_where_it_should() {
        let w = World::generate_area(7, Spot::from_slug(CAMP_AREA_SLUG).unwrap());
        let all = left_behind(&w);
        let count = |f: fn(&Left) -> bool| all.iter().filter(|p| f(&p.what)).count();
        assert!((60..500).contains(&count(|w| matches!(w, LongGrass(_) | Fern(_) | Daisies(_)))), "{}", count(|w| matches!(w, LongGrass(_) | Fern(_) | Daisies(_))));
        assert!(count(|w| matches!(w, Reeds(_))) > 30, "{} reeds", count(|w| matches!(w, Reeds(_))));
        assert!(count(|w| matches!(w, Lilies(_))) > 8, "{} lilies", count(|w| matches!(w, Lilies(_))));
        if let Ok(dir) = std::env::var("ART_OUT") {
            let raw: Vec<u8> = (0..WORLD_W * WORLD_H)
                .flat_map(|i| {
                    let (x, y) = (i % WORLD_W, i / WORLD_W);
                    let t = w.tiles[i];
                    let near = all.iter().find(|p| (p.x as usize, p.y as usize) == (x, y));
                    if let Some(p) = near {
                        return if FIXED.iter().any(|f| f.what == p.what) { [255, 60, 200] } else { [90, 170, 80] };
                    }
                    if w.custom_structures.iter().any(|cs| custom_structure_tile_rect(cs.x, cs.y, cs.footprint).is_some_and(|(x0, y0, x1, y1)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))) {
                        return [140, 90, 60];
                    }
                    map_colour(t, x, y).unwrap_or(match t {
                        TileKind::Forest => [40, 74, 44],
                        TileKind::Path => [190, 150, 100],
                        TileKind::Plains => [120, 158, 84],
                        _ => [150, 176, 110],
                    })
                })
                .collect();
            std::fs::write(format!("{dir}/campmap-240x150.rgb"), raw).unwrap();
        }
        let mut bad = Vec::new();
        for p in &all {
            let t = w.tile(p.x as usize, p.y as usize);
            let afloat = matches!(p.what, Float | Raft | AdriftCanoe | SunkCanoe | TurtleLog | Lilies(_));
            let wet = matches!(t, TileKind::DeepOcean | TileKind::ShallowWater);
            // Nothing in anybody's way, but what is meant to be walked under.
            let in_the_way = t == TileKind::Path && p.what != Arch;
            if by_a_building(&w, p.x, p.y, 0.0) || afloat != wet && !matches!(p.what, Reeds(_)) || t == TileKind::Forest || in_the_way {
                bad.push((p.what, p.x, p.y, t));
            }
        }
        assert!(bad.is_empty(), "in the wrong place: {bad:#?}");
    }
}
