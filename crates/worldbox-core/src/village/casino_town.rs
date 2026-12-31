//! Lucky Bend, the casino town in River Bend: a paved strip with a casino, a hotel, a poker club
//! and a show on it, a buffet, a chapel and a pawn shop round it, and a riverboat tied up where
//! the river bends in from the west. The game draws what stands about in it ([`PROPS`]) and the ground it is laid out on.

use super::casino_art::{self as art, House};
use super::ways::Edge;
use super::{clear_trees_around_roads_and_shops, paint_lane, paint_road_ew, put_decor};
use crate::world::{custom_structure_tile_rect, fbm, TileKind, World, WORLD_H, WORLD_W};

/// The area world it stands in.
pub const CASINO_AREA_SLUG: &str = "river-bend";
pub const TOWN_NAME: &str = "Lucky Bend";
/// Who put the buildings up.
pub const OWNER: &str = "Lucky Bend Gaming Co.";

struct Lot {
    name: &'static str,
    /// Its anchor (bottom centre) and size.
    x: usize,
    y: usize,
    footprint: u8,
    house: House,
}

const LOTS: [Lot; 8] = [
    Lot { name: "Golden Bear Casino", x: 113, y: 74, footprint: 4, house: House::GoldenBear },
    Lot { name: "Royal Flush Hotel", x: 99, y: 74, footprint: 4, house: House::Hotel },
    Lot { name: "I Do Chapel", x: 87, y: 74, footprint: 3, house: House::Chapel },
    Lot { name: "Starlight Theater", x: 145, y: 74, footprint: 4, house: House::Theater },
    Lot { name: "High Roller Poker Club", x: 159, y: 74, footprint: 4, house: House::Club },
    Lot { name: "All-Night Buffet", x: 105, y: 96, footprint: 4, house: House::Buffet },
    Lot { name: "Last Chance Pawn", x: 151, y: 96, footprint: 3, house: House::Pawn },
    Lot { name: "Lucky Otter Riverboat", x: 74, y: 111, footprint: 4, house: House::Riverboat },
];

/// What one of the buildings looks like: its picture, and any others it goes through.
pub(super) fn picture(name: &str) -> Option<(String, Vec<String>)> {
    let mut frames = art::exterior(LOTS.iter().find(|l| l.name == name)?.house);
    Some((frames.remove(0), frames))
}

/// The strip: its first row (it is two wide), and its two ends.
pub const STRIP_ROW: usize = 79;
pub const STRIP: (usize, usize) = (80, 170);
/// The plaza in the middle of town: centre and radii.
pub const PLAZA: (f32, f32, f32, f32) = (128.0, 91.0, 11.0, 6.6);
/// The parking lot, west of the pawn shop: left, top, right, bottom.
pub const PARKING: (f32, f32, f32, f32) = (155.5, 85.0, 172.5, 96.0);
/// The dock the riverboat ties up at: left, top, right, bottom (last tiles).
pub const DOCK: (usize, usize, usize, usize) = (68, 112, 84, 113);

/// The back lane from the strip past the buffet, the plaza and the pawn shop, and the way down
/// to the dock.
const LANES: [&[(isize, isize)]; 4] = [
    &[(81, 80), (83, 88), (88, 96), (96, 99), (108, 99), (120, 99), (134, 99), (150, 99), (164, 99), (169, 92), (169, 81)],
    &[(88, 96), (85, 104), (85, 112)],
    &[(127, 81), (127, 85)],
    &[(127, 97), (127, 99)],
];

/// The middle of the river: in from the west, round the bend, and out to the west again.
pub const RIVER: [(f32, f32); 9] = [
    (-8.0, 62.0), (16.0, 68.0), (40.0, 78.0), (59.0, 91.0), (71.0, 107.0), (67.0, 124.0), (48.0, 136.0), (22.0, 139.0), (-8.0, 137.0),
];

/// How far a spot is from the middle of the river, and how far along it that is.
pub fn off_the_river(x: f32, y: f32) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let mut along = 0.0;
    for w in RIVER.windows(2) {
        let ((ax, ay), (bx, by)) = (w[0], w[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let len = (dx * dx + dy * dy).sqrt();
        let t = (((x - ax) * dx + (y - ay) * dy) / (len * len)).clamp(0.0, 1.0);
        let d = ((x - ax - dx * t).powi(2) + (y - ay - dy * t).powi(2)).sqrt();
        if d < best.0 {
            best = (d, along + len * t);
        }
        along += len;
    }
    best
}

/// How far the water reaches either side of the river's middle, `along` it.
pub fn river_half_width(along: f32) -> f32 {
    6.8 + (along * 0.09).sin() * 0.9 + (along * 0.23 + 1.0).sin() * 0.4
}

/// Something standing about, for the game to draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CasinoThing {
    /// The sign you come in under: LUCKY BEND in lights.
    WelcomeSign,
    Fountain,
    /// The Golden Bear himself, on a plinth.
    BearStatue,
    Palm,
    /// A parked car, in one of a few paints.
    Car(u8),
    Limo,
    /// A string of bulbs between two posts, over the lane.
    Lights,
}

#[derive(Clone, Copy, Debug)]
pub struct CasinoProp {
    pub thing: CasinoThing,
    /// Where it meets the ground, in tiles.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

const fn prop(thing: CasinoThing, x: f32, y: f32, flip: bool) -> CasinoProp {
    CasinoProp { thing, x, y, flip }
}

use CasinoThing::*;
pub const PROPS: [CasinoProp; 31] = [
    prop(WelcomeSign, 124.5, 66.0, false),
    prop(Fountain, 128.0, 92.6, false),
    prop(BearStatue, 113.0, 86.5, false),
    prop(Palm, 81.5, 76.6, false),
    prop(Palm, 92.8, 76.4, true),
    prop(Palm, 105.9, 76.4, false),
    prop(Palm, 120.4, 76.4, true),
    prop(Palm, 137.6, 76.4, false),
    prop(Palm, 152.0, 76.4, true),
    prop(Palm, 166.4, 76.4, false),
    prop(Palm, 117.5, 88.0, false),
    prop(Palm, 138.5, 88.0, true),
    prop(Palm, 118.5, 97.0, true),
    prop(Palm, 137.5, 97.0, false),
    prop(Palm, 91.0, 92.0, false),
    prop(Palm, 97.0, 86.0, true),
    prop(Limo, 101.0, 82.6, false),
    prop(Limo, 146.5, 82.6, true),
    prop(Car(0), 158.2, 89.0, false),
    prop(Car(1), 161.6, 89.0, false),
    prop(Car(2), 165.0, 89.0, false),
    prop(Car(3), 158.2, 95.0, false),
    prop(Car(4), 165.0, 95.0, false),
    prop(Car(1), 168.4, 95.0, false),
    prop(Car(5), 161.6, 95.0, false),
    prop(Lights, 92.0, 98.0, false),
    prop(Lights, 113.5, 98.4, false),
    prop(Lights, 142.0, 98.4, false),
    prop(Lights, 81.0, 111.2, false),
    prop(Palm, 90.5, 107.0, true),
    prop(Palm, 174.0, 80.0, false),
];

/// Is this world the casino town?
pub fn is_casino_town(world: &World) -> bool {
    world.custom_structures.iter().any(|cs| cs.creator == OWNER)
}

/// Where a trail in from `edge` meets the strip.
pub(super) fn trail_end(edge: Edge) -> (isize, isize) {
    match edge {
        Edge::South => (169, 81),
        _ => (131, STRIP_ROW as isize - 1),
    }
}

/// Lets the river in, lays out the strip and puts the town up on it.
pub(super) fn build_casino_town(world: &mut World) {
    // Ground cleared for the town, and the river with its sandy banks.
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let ragged = 0.9 + 0.3 * fbm(fx * 0.12, fy * 0.12, world.seed ^ 0x1CE_B0A7);
            let (dx, dy) = ((fx - 126.0) / 56.0, (fy - 88.0) / 34.0);
            let t = world.tiles[idx];
            if (t == TileKind::Forest || t.is_decor()) && dx * dx * dx * dx + dy * dy * dy * dy < ragged {
                world.tiles[idx] = TileKind::Plains;
                world.resource_hp[idx] = 0;
            }
            let (d, along) = off_the_river(fx, fy);
            let half = river_half_width(along);
            let wet = if d < half * 0.5 {
                TileKind::DeepOcean
            } else if d < half {
                TileKind::ShallowWater
            } else if d < half + 1.4 {
                TileKind::Sand
            } else {
                continue;
            };
            world.tiles[idx] = wet;
            world.resource_hp[idx] = 0;
        }
    }
    // The dock runs out over the water, and the boat's berth is made up as land just long enough
    // to put her on it.
    let set = |world: &mut World, x0: usize, y0: usize, x1: usize, y1: usize, kind: TileKind| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                world.tiles[y * WORLD_W + x] = kind;
                world.resource_hp[y * WORLD_W + x] = 0;
            }
        }
    };
    set(world, DOCK.0, DOCK.1, DOCK.2, DOCK.3, TileKind::Path);
    let boat = LOTS.iter().find(|l| l.house == House::Riverboat).expect("a riverboat");
    let berth = custom_structure_tile_rect(boat.x, boat.y, boat.footprint).expect("on the map");
    let was: Vec<TileKind> = world.tiles.clone();
    set(world, berth.0, berth.1, berth.2, berth.3, TileKind::Plains);

    paint_road_ew(world, STRIP.0 as isize, STRIP.1 as isize, STRIP_ROW as isize);
    for lane in LANES {
        paint_lane(world, TileKind::Path, lane, 1.2);
    }
    for l in &LOTS {
        let (first, frames) = picture(l.name).expect("one of them");
        world
            .place_custom_structure(
                OWNER.to_string(),
                l.name.to_string(),
                l.x,
                l.y,
                l.footprint,
                first,
                frames,
                4,
                "none".to_string(),
                Some(art::interior(l.house)),
            )
            .unwrap_or_else(|e| panic!("{}: {e}", l.name));
    }
    for y in berth.1..=berth.3 {
        for x in berth.0..=berth.2 {
            world.tiles[y * WORLD_W + x] = was[y * WORLD_W + x];
        }
    }
    clear_trees_around_roads_and_shops(world);

    // Lamps down both sides of the strip and along the lane, and flowers wherever they'll go.
    for x in (84..=168).step_by(7) {
        if !(127..=135).contains(&x) {
            put_decor(world, x, 77, TileKind::LampPost);
        }
        put_decor(world, x + 3, 82, TileKind::LampPost);
    }
    for (kind, x, y) in [
        (TileKind::LampPost, 116, 93),
        (TileKind::LampPost, 140, 93),
        (TileKind::LampPost, 88, 101),
        (TileKind::LampPost, 100, 102),
        (TileKind::LampPost, 122, 102),
        (TileKind::LampPost, 146, 102),
        (TileKind::LampPost, 82, 106),
        (TileKind::Bench, 120, 86),
        (TileKind::Bench, 135, 86),
        (TileKind::Bench, 120, 96),
        (TileKind::Bench, 135, 96),
        (TileKind::Planter, 109, 77),
        (TileKind::Planter, 117, 77),
        (TileKind::Planter, 95, 77),
        (TileKind::Planter, 103, 77),
        (TileKind::Planter, 141, 77),
        (TileKind::Planter, 149, 77),
        (TileKind::Planter, 100, 98),
        (TileKind::Planter, 110, 98),
        (TileKind::Barrel, 86, 110),
        (TileKind::Barrel, 87, 111),
        (TileKind::Bush, 82, 70),
        (TileKind::Bush, 92, 71),
        (TileKind::Bush, 147, 97),
        (TileKind::PicnicTable, 96, 104),
        (TileKind::PicnicTable, 93, 107),
    ] {
        put_decor(world, x, y, kind);
    }
    for (x0, x1, y) in [(83, 85, 75), (89, 91, 75)] {
        for x in x0..=x1 {
            put_decor(world, x, y, TileKind::FlowerBed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::{logging_town::by_a_building, ways::Spot};

    #[test]
    fn the_casino_town_stands_by_the_river() {
        let spot = Spot::from_slug(CASINO_AREA_SLUG).expect("an area");
        for seed in [7u64, 31337, 4242, 99] {
            let w = World::generate_area(seed, spot);
            assert!(is_casino_town(&w));
            assert_eq!(w.custom_structures.len(), LOTS.len());
            for (l, cs) in LOTS.iter().zip(&w.custom_structures) {
                assert_eq!((cs.name.as_str(), cs.x, cs.y), (l.name, l.x, l.y), "seed {seed}: built where it was planned");
                assert!(!cs.interior_art.is_empty() && cs.has_detailed_rooms(), "{}: can be gone into", l.name);
                assert!(crate::village_interiors::village_interior_plane(l.name).is_some(), "{}: has rooms", l.name);
                let (x0, y0, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                for y in y0..=(y1 + 3) {
                    for x in x0..=x1 {
                        let t = w.tile(x, y);
                        assert_ne!(t, TileKind::Forest, "{}", l.name);
                        assert!(y > y1 || !matches!(t, TileKind::Path | TileKind::Road), "seed {seed}: {} is on a trail", l.name);
                    }
                }
                // Somebody at the door can walk off down the street.
                assert!(w.tile(cs.x, y1 + 1).is_land_walkable(), "{}: a way in", l.name);
            }
            // The river bends through it, the boat is on the water, and the dock reaches her.
            let water = w.tiles.iter().filter(|t| t.is_water()).count();
            assert!((1500..6000).contains(&water), "seed {seed}: {water} tiles of river");
            assert!(w.tile(74, 108).is_water());
            assert_eq!(w.tile(74, DOCK.1), TileKind::Path);
            for p in &PROPS {
                assert!(!by_a_building(&w, p.x, p.y, 0.0), "{p:?} is in a building");
                assert!(!w.tile(p.x as usize, p.y as usize).is_water(), "{p:?} is in the river");
            }
        }
    }
}
