//! The deserted town at Granite Falls: a main street under a granite cliff and its waterfall, left
//! one night with the cars still at the kerb. The Nephilim have the run of it (the game draws them,
//! as it draws the cliff, the falls, the broken streets, and everything [`left_lying`] about).

use super::ghost_art as art;
use super::logging_art::{plain_ruin, Blinking};
use super::logging_town::by_a_building;
use super::ways::Edge;
use super::{clear_trees_around_roads_and_shops, paint_lane};
use crate::world::{fbm, TileKind, World, WORLD_H, WORLD_W};

/// The area world it stands in.
pub const GHOST_AREA_SLUG: &str = "granite-falls";
/// Who put the buildings up, when there was anybody.
pub const TOWNSFOLK: &str = "Town of Granite Falls";
/// What's told to whoever turns up.
pub const EVENT: &str = "* This was the town of Granite Falls, population 412. One night every one of them was gone, with supper on the tables and the cars still at the kerb. Only the waterfall kept on. The ancient Nephilim came down off the granite after that: they stoop along Main Street, they sleep in the pews and the picture house, and something looks back out of nearly every window.";

struct Ruin {
    name: &'static str,
    /// Its anchor (bottom centre) and size.
    x: usize,
    y: usize,
    footprint: u8,
    outside: fn() -> Blinking,
}

const RUINS: [Ruin; 11] = [
    // Main Street, west to east
    Ruin { name: "Sheriff's Office", x: 80, y: 71, footprint: 3, outside: art::sheriff },
    Ruin { name: "Falls Mercantile", x: 91, y: 71, footprint: 4, outside: art::mercantile },
    Ruin { name: "Bijou Cinema", x: 101, y: 71, footprint: 4, outside: art::cinema },
    Ruin { name: "Silver Spoon Diner", x: 111, y: 71, footprint: 4, outside: art::diner },
    Ruin { name: "Falls Courthouse", x: 129, y: 71, footprint: 4, outside: art::courthouse },
    Ruin { name: "Pine Rest Motel", x: 141, y: 71, footprint: 4, outside: art::motel },
    Ruin { name: "Last Drop Gas", x: 153, y: 71, footprint: 4, outside: art::gas_station },
    // Quarry Street, a block south
    Ruin { name: "Number 9 Quarry Street", x: 86, y: 93, footprint: 4, outside: art::number_nine },
    Ruin { name: "Number 12 Quarry Street", x: 99, y: 93, footprint: 4, outside: art::number_twelve },
    Ruin { name: "Church of the Falls", x: 128, y: 93, footprint: 4, outside: art::church },
    Ruin { name: "Falls Schoolhouse", x: 148, y: 93, footprint: 4, outside: art::school },
];

/// What one of the buildings looks like: its picture, and any others it goes through.
pub(super) fn picture(name: &str) -> Option<(String, Vec<String>)> {
    let pic = (RUINS.iter().find(|r| r.name == name)?.outside)();
    // Eyes in the dark: a second shut, then three open.
    Some(match pic.shut {
        Some(shut) => (shut, vec![pic.open; 3]),
        None => (pic.open, Vec::new()),
    })
}

/// The streets, in tiles: left, top, right and bottom. Main Street, Falls Road and Quarry Street.
pub const STREETS: [(usize, usize, usize, usize); 3] = [(72, 74, 165, 77), (118, 48, 121, 98), (79, 96, 161, 98)];

/// Where the trail in from one side of the map comes to the streets.
pub(super) fn trail_end(edge: Edge) -> (isize, isize) {
    match edge {
        Edge::North => (160, 74),
        Edge::East => (164, 76),
        Edge::West => (73, 76),
        Edge::South => (119, 99),
    }
}

// ---------------------------------------------------------------------------
// The cliff, the falls and the creek
// ---------------------------------------------------------------------------

/// The middle of the falls, and half as wide as they are.
pub const FALLS_X: f32 = 104.5;
pub const FALLS_HALF: f32 = 3.4;
/// The pool they've worn: its middle, how wide and how deep.
pub const POOL: (f32, f32, f32, f32) = (104.5, 39.5, 10.0, 5.2);
const CLIFF_X: (f32, f32) = (62.0, 150.0);

/// The cliff at a column: the row its top edge is at and the row of its foot. None where there isn't one.
pub fn cliff(x: f32) -> Option<(f32, f32)> {
    let end = ((x - CLIFF_X.0).min(CLIFF_X.1 - x) / 22.0).clamp(0.0, 1.0);
    if end <= 0.0 {
        return None;
    }
    let foot = 34.0 + 1.5 * (x * 0.13).sin() + 0.8 * (x * 0.37 + 1.0).sin() + if (x - FALLS_X).abs() < 9.0 { 0.0 } else { 1.0 };
    let tall = 20.0 * (end * (2.0 - end)).sqrt() + 1.3 * (x * 0.21 + 2.0).sin() * end;
    Some((foot - tall, foot))
}

/// The creek, from the pool away to the west: its middle, step by step.
const CREEK: [(isize, isize); 8] = [(100, 41), (92, 46), (78, 49), (62, 46), (46, 49), (30, 56), (14, 54), (0, 55)];

/// The stream that feeds the falls, from off the north edge.
const STREAM: [(isize, isize); 4] = [(98, 0), (103, 5), (105, 10), (104, 15)];

/// How far a spot is from the middle of a line of water.
fn off(line: &[(isize, isize)], x: f32, y: f32) -> f32 {
    line.windows(2)
        .map(|w| {
            let ((ax, ay), (bx, by)) = ((w[0].0 as f32, w[0].1 as f32), (w[1].0 as f32, w[1].1 as f32));
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            ((x - ax - dx * t).powi(2) + (y - ay - dy * t).powi(2)).sqrt()
        })
        .fold(f32::MAX, f32::min)
}

/// Is a spot in the stream above the falls, the pool below them or the creek?
fn in_the_water(x: f32, y: f32) -> bool {
    let wander = 0.5 * (x * 0.31 + y * 0.12).sin();
    ((x - POOL.0) / POOL.2).powi(2) + ((y - POOL.1) / POOL.3).powi(2) < 1.0 || off(&CREEK, x, y + wander) < 1.7 || off(&STREAM, x, y) < 2.4
}

fn raise_the_cliff(world: &mut World) {
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (top, foot) = cliff(fx).unwrap_or((f32::MAX, f32::MAX));
            let kind = if fy >= top && fy < foot {
                TileKind::Mountain
            } else if in_the_water(fx, fy) {
                TileKind::ShallowWater
            } else if (fy >= foot && fy < foot + 3.5 || fy < top && fy > top - 2.5) && top < f32::MAX && world.tiles[idx] == TileKind::Forest {
                TileKind::Plains
            } else {
                continue;
            };
            world.tiles[idx] = kind;
            world.resource_hp[idx] = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// What was left lying about
// ---------------------------------------------------------------------------

/// Something left lying about, for the game to draw. The numbers pick among a few of a kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lying {
    Sedan(u8),
    PoliceCar,
    SchoolBus,
    Pickup,
    /// On its roof, wheels to the sky.
    FlippedCar,
    BurntCar,
    /// A street lamp, dead and leaning.
    Lamp,
    /// The one that still comes on.
    LampLit,
    LampDown,
    TrafficLight,
    PhoneBooth,
    PowerPole,
    Hydrant,
    Cart,
    WelcomeSign,
    Billboard,
    Barricade,
    /// The founder's statue: the boots are still on the plinth...
    Plinth,
    /// ...and the rest of it is in the grass.
    FallenStatue,
    Bench,
    FallenTree,
    Pumps,
    Tyres,
    Grave(u8),
    OpenGrave,
    Swings,
    Slide,
    /// All that's left standing of a house that burned.
    Chimney,
    Railing,
    /// A coin telescope, looking at the falls.
    Viewer,
    ParkSign,
    Bicycle,
    Bones,
    Rubble,
    Weeds(u8),
    Sapling,
}

#[derive(Clone, Copy, Debug)]
pub struct Left {
    pub what: Lying,
    /// Where it meets the ground, in tiles.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

const fn at(what: Lying, x: f32, y: f32, flip: bool) -> Left {
    Left { what, x, y, flip }
}

use Lying::*;
/// The one lamp that still comes on after dark.
pub const LIT_LAMP: (f32, f32) = (105.9, 73.5);
const FIXED: [Left; 90] = [
    // In from the west
    at(WelcomeSign, 70.5, 80.6, false),
    at(Barricade, 74.6, 75.9, false),
    at(Barricade, 75.4, 77.9, true),
    // Main Street
    at(PoliceCar, 82.0, 75.8, false),
    at(SchoolBus, 91.5, 77.9, false),
    at(Sedan(0), 102.0, 77.9, true),
    at(Sedan(1), 111.5, 75.7, false),
    at(FlippedCar, 125.8, 76.9, false),
    at(Sedan(2), 134.0, 75.7, false),
    at(BurntCar, 142.0, 77.8, true),
    at(Pickup, 152.5, 77.7, false),
    at(Sedan(3), 161.6, 76.6, true),
    at(Lamp, 85.0, 73.4, false),
    at(Lamp, 96.0, 73.5, true),
    at(LampLit, LIT_LAMP.0, LIT_LAMP.1, false),
    at(LampDown, 135.2, 73.6, false),
    at(Lamp, 147.0, 73.4, true),
    at(Lamp, 123.4, 73.4, false),
    at(TrafficLight, 116.8, 78.8, false),
    at(PhoneBooth, 116.4, 72.8, false),
    at(Hydrant, 98.0, 73.6, false),
    at(Hydrant, 144.5, 73.5, false),
    at(Cart, 94.6, 73.5, false),
    at(Cart, 88.0, 80.4, true),
    at(Rubble, 104.4, 73.4, false),
    at(Rubble, 132.6, 73.5, true),
    at(Bones, 107.5, 77.4, false),
    at(Bones, 87.0, 73.8, true),
    at(PowerPole, 79.5, 79.8, false),
    at(PowerPole, 100.0, 79.8, true),
    at(PowerPole, 137.5, 79.8, false),
    at(PowerPole, 158.0, 79.8, true),
    // The gas station
    at(Pumps, 157.0, 73.9, false),
    at(Tyres, 159.0, 71.6, false),
    at(Tyres, 148.2, 71.4, true),
    // Between the streets
    at(Billboard, 85.0, 84.6, false),
    at(FallenTree, 101.0, 83.8, false),
    at(Bones, 111.0, 82.0, false),
    at(Sedan(1), 113.4, 85.6, true),
    at(Plinth, 128.0, 83.4, false),
    at(FallenStatue, 134.5, 84.4, false),
    at(Bench, 123.8, 82.0, false),
    at(Bench, 140.0, 82.6, true),
    at(Bones, 146.5, 82.0, true),
    at(FallenTree, 153.5, 84.0, true),
    // Falls Road, up to the overlook
    at(Lamp, 117.2, 66.4, false),
    at(LampDown, 124.8, 58.6, true),
    at(Sedan(3), 120.4, 62.4, false),
    at(Pickup, 125.8, 50.9, true),
    at(Railing, 106.7, 47.0, false),
    at(Railing, 109.6, 47.0, false),
    at(Railing, 112.5, 47.0, false),
    at(Railing, 115.4, 47.0, false),
    at(Viewer, 111.0, 47.8, false),
    at(ParkSign, 115.6, 50.8, false),
    at(Bench, 106.0, 49.6, false),
    at(Bones, 112.4, 53.0, false),
    at(Bicycle, 122.4, 55.0, false),
    // Quarry Street
    at(Sedan(2), 92.6, 92.8, false),
    at(Sedan(0), 108.0, 98.4, false),
    at(BurntCar, 137.0, 98.2, false),
    at(Lamp, 91.6, 95.8, true),
    at(LampDown, 113.8, 95.8, false),
    at(Lamp, 142.6, 95.6, false),
    at(PowerPole, 80.4, 100.6, true),
    at(PowerPole, 104.5, 100.6, false),
    at(PowerPole, 134.0, 100.6, true),
    at(PowerPole, 156.0, 100.6, false),
    at(Chimney, 110.0, 91.6, false),
    at(Rubble, 112.8, 92.4, false),
    at(Hydrant, 104.4, 95.6, false),
    at(Cart, 116.2, 94.0, true),
    at(Barricade, 160.8, 97.6, false),
    // The churchyard
    at(Grave(0), 134.4, 87.6, false),
    at(Grave(1), 136.9, 87.4, false),
    at(Grave(2), 139.4, 87.7, false),
    at(Grave(2), 134.6, 90.2, true),
    at(OpenGrave, 137.2, 90.4, false),
    at(Grave(0), 140.0, 90.1, true),
    at(Grave(1), 134.3, 92.9, true),
    at(Grave(3), 136.9, 93.0, false),
    at(Grave(0), 139.6, 92.8, false),
    // The school playground
    at(Swings, 156.6, 89.6, false),
    at(Slide, 162.0, 92.8, false),
    at(Bicycle, 153.8, 94.4, true),
    at(Bones, 157.6, 94.6, false),
    // Down the road out
    at(SchoolBus, 127.4, 104.0, false),
    at(Bones, 98.6, 101.6, true),
    at(Rubble, 124.2, 72.9, false),
    at(Bones, 149.0, 101.8, false),
];

/// Is this world the deserted town?
pub fn is_ghost_town(world: &World) -> bool {
    world.custom_structures.iter().any(|cs| cs.creator == TOWNSFOLK)
}

/// Is a spot on one of the streets, or within `room` tiles of one?
pub fn on_a_street(x: f32, y: f32, room: f32) -> bool {
    STREETS.iter().any(|&(x0, y0, x1, y1)| {
        x > x0 as f32 - room && x < x1 as f32 + 1.0 + room && y > y0 as f32 - room && y < y1 as f32 + 1.0 + room
    })
}

/// Everything lying about the town, and the weeds that have come up through it.
pub fn left_lying(world: &World) -> Vec<Left> {
    let mut out = FIXED.to_vec();
    let mut state = world.seed ^ 0x6E0_57A3;
    let mut roll = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut y = 50.0;
    while y < 106.0 {
        let mut x = 72.0;
        while x < 166.0 {
            let (px, py) = (x + roll() * 2.4, y + roll() * 1.8);
            let (keep, kind, flip) = (roll(), roll(), roll() < 0.5);
            x += 2.6;
            let patch = fbm(px * 0.14, py * 0.14, world.seed ^ 0x3EED);
            let street = on_a_street(px, py, 0.2);
            // Thickest along the kerbs and walls, thin out in the road.
            let wanted = if street { 0.13 } else if on_a_street(px, py, 2.4) || by_a_building(world, px, py, 2.6) { 0.5 } else { 0.2 };
            if keep > wanted + (patch - 0.5) * 0.5 {
                continue;
            }
            let t = world.tile(px as usize, py as usize);
            let grows = matches!(t, TileKind::Plains | TileKind::Wildflowers | TileKind::Road);
            // (Nor over anything standing just behind it.)
            let clear = grows
                && !by_a_building(world, px, py, 0.25)
                && FIXED.iter().all(|f| (f.x - px).abs() > 2.6 || py > f.y + 1.6 || py < f.y - 3.0);
            if clear {
                let what = if !street && kind > 0.9 && !by_a_building(world, px, py, 2.0) { Sapling } else { Weeds((kind * 3.4) as u8) };
                out.push(at(what, px, py, flip));
            }
        }
        y += 2.0;
    }
    out
}

/// Raises the cliff and what's left of the town below it.
pub(super) fn build_ghost_town(world: &mut World) {
    raise_the_cliff(world);
    for &(x0, y0, x1, y1) in &STREETS {
        for y in y0..=y1 {
            for x in x0..=x1 {
                let idx = y * WORLD_W + x;
                world.tiles[idx] = TileKind::Road;
                world.resource_hp[idx] = 0;
            }
        }
    }
    // From the overlook down to the water.
    paint_lane(world, TileKind::Path, &[(118, 49), (113, 49), (108, 48)], 1.1);
    for r in &RUINS {
        let (base, frames) = picture(r.name).expect("one of them");
        let inside = plain_ruin((r.x * 31 + r.y) as u32);
        world
            .place_custom_structure(TOWNSFOLK.into(), r.name.into(), r.x, r.y, r.footprint, base, frames, 1, "none".into(), Some(inside))
            .unwrap_or_else(|e| panic!("{}: {e}", r.name));
    }
    clear_trees_around_roads_and_shops(world);
    // Nothing planted by the meadow stands where something lies, or on a lot.
    for f in &FIXED {
        for y in (f.y as isize - 4)..=(f.y as isize) {
            for x in (f.x as isize - 3)..=(f.x as isize + 2) {
                let idx = y as usize * WORLD_W + x as usize;
                if world.tiles[idx].is_decor() || world.tiles[idx] == TileKind::Forest {
                    world.tiles[idx] = TileKind::Plains;
                    world.resource_hp[idx] = 0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;
    use crate::world::custom_structure_tile_rect;

    #[test]
    fn the_deserted_town_stands_below_the_falls() {
        let spot = Spot::from_slug(GHOST_AREA_SLUG).expect("an area");
        for seed in [7u64, 31337, 4242, 99] {
            let w = World::generate_area(seed, spot);
            assert!(is_ghost_town(&w) && w.units.is_empty());
            assert_eq!(crate::village::ways_from(spot).len(), 4, "open on every side");
            assert_eq!(w.custom_structures.len(), RUINS.len());
            for (r, cs) in RUINS.iter().zip(&w.custom_structures) {
                assert_eq!((cs.name.as_str(), cs.x, cs.y), (r.name, r.x, r.y), "seed {seed}: built where it was planned");
                assert!(!cs.interior_art.is_empty(), "{}: can be gone into", r.name);
                let (x0, y0, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                for y in y0..=(y1 + 2) {
                    for x in x0..=x1 {
                        assert_ne!(w.tile(x, y), TileKind::Forest, "{}", r.name);
                        assert!(y > y1 || !matches!(w.tile(x, y), TileKind::Path | TileKind::Road), "seed {seed}: {} is on a road", r.name);
                    }
                }
            }
            // The falls come down the cliff into the pool, and nobody can walk up it.
            let (top, foot) = cliff(FALLS_X).unwrap();
            assert!(foot - top > 15.0);
            assert_eq!(w.tile(FALLS_X as usize, 24), TileKind::Mountain);
            assert_eq!(w.tile(POOL.0 as usize, POOL.1 as usize), TileKind::ShallowWater);
            assert_eq!(w.tile(1, 55), TileKind::ShallowWater, "the creek runs off the map");
            assert_eq!(crate::village::seats::benches(&w).iter().filter(|b| ["bench", "swing"].contains(&b.what)).count(), 4, "seed {seed}: somewhere to sit");
            let left = left_lying(&w);
            let weeds = left.iter().filter(|p| matches!(p.what, Weeds(_) | Sapling)).count();
            assert!((80..600).contains(&weeds), "seed {seed}: {weeds} weeds");
            for p in &left {
                assert!(!by_a_building(&w, p.x, p.y, 0.0), "{p:?} is in a building");
                let t = w.tile(p.x as usize, p.y as usize);
                assert!(t != TileKind::Forest && t.is_land_walkable(), "seed {seed}: {p:?} is on {t:?}");
            }
        }
    }
}
