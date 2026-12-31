//! The abandoned logging town in Walnut Grove: a sawmill, its bunkhouses and store, and an engine
//! shed at the end of a rusting railway, left standing in a field of stumps. The Nephilim have
//! moved in (the game draws them, as it draws the stumps, log piles, rails and dead machines
//! whose places [`camp_props`] and [`RAILS`] give).

use super::logging_art::{self as art, Blinking};
use super::ways::Spot;
use super::{clear_trees_around_roads_and_shops, paint_lane};
use crate::world::{custom_structure_tile_rect, fbm, TileKind, World, WORLD_H, WORLD_W};

/// The area world it stands in.
pub const LOGGING_AREA_SLUG: &str = "walnut-grove";
/// The only area with a way into it.
const GATE_SLUG: &str = "oak-savanna";

/// Is there no way between these two neighbours, because one is the logging town and the other
/// isn't its one way in?
pub fn shut(a: Spot, b: Spot) -> bool {
    let closed = |x: Spot, y: Spot| x.slug() == Some(LOGGING_AREA_SLUG) && y.slug() != Some(GATE_SLUG);
    closed(a, b) || closed(b, a)
}

/// Who put the buildings up, long ago.
pub const COMPANY: &str = "Deadfall Lumber Co.";

struct Ruin {
    name: &'static str,
    /// Its anchor (bottom centre) and size.
    x: usize,
    y: usize,
    footprint: u8,
    outside: fn() -> Blinking,
    inside: fn() -> String,
}

const RUINS: [Ruin; 9] = [
    Ruin { name: "Deadfall Sawmill", x: 138, y: 73, footprint: 4, outside: art::sawmill_exterior, inside: art::sawmill_interior },
    Ruin { name: "Sawdust Burner", x: 153, y: 72, footprint: 4, outside: art::burner_exterior, inside: art::burner_interior },
    Ruin { name: "Company Store", x: 106, y: 67, footprint: 4, outside: art::store_exterior, inside: art::store_interior },
    Ruin { name: "Foreman's Office", x: 125, y: 70, footprint: 3, outside: art::office_exterior, inside: art::office_interior },
    Ruin { name: "Leaning Water Tower", x: 84, y: 63, footprint: 4, outside: art::tower_exterior, inside: art::tower_interior },
    Ruin { name: "Bunkhouse No. 1", x: 95, y: 65, footprint: 4, outside: || art::bunkhouse_exterior(false), inside: || art::bunkhouse_interior(false) },
    Ruin { name: "Bunkhouse No. 2", x: 92, y: 87, footprint: 4, outside: || art::bunkhouse_exterior(true), inside: || art::bunkhouse_interior(true) },
    Ruin { name: "Cookhouse", x: 107, y: 88, footprint: 4, outside: art::cookhouse_exterior, inside: art::cookhouse_interior },
    Ruin { name: "Engine Shed", x: 128, y: 95, footprint: 4, outside: art::engine_shed_exterior, inside: art::engine_shed_interior },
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

/// The main street, which the trail in runs down to, and the mud lanes from it to the doors.
const LANES: [&[(isize, isize)]; 7] = [
    &[(85, 66), (92, 70), (105, 75), (120, 76), (131, 80), (146, 84), (160, 85)],
    &[(105, 75), (106, 72), (106, 69)],
    &[(96, 73), (95, 70), (95, 67)],
    &[(130, 80), (136, 77), (145, 75), (153, 74)],
    &[(98, 73), (98, 82), (98, 90), (92, 90)],
    &[(98, 90), (106, 91), (114, 95), (122, 98), (128, 98)],
    &[(120, 76), (124, 74), (125, 72)],
];

/// The railway, end to end: from the shed door round to the west and away into the trees.
pub const RAILS: [(f32, f32); 8] =
    [(130.0, 96.2), (130.0, 99.5), (127.5, 102.4), (122.0, 103.6), (108.0, 104.0), (86.0, 104.6), (68.0, 106.5), (52.0, 107.5)];

/// Something left lying about, for the game to draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CampThing {
    Stump,
    /// Cut logs stacked and never hauled away.
    LogDeck,
    /// One long log on the ground.
    FallenLog,
    Locomotive,
    LogCar,
    /// A log car off the rails, its load spilled.
    WreckedCar,
    /// The steam winch that dragged logs in.
    SteamDonkey,
    SawBlade,
    Bones,
}

#[derive(Clone, Copy, Debug)]
pub struct CampProp {
    pub thing: CampThing,
    /// Where it meets the ground, in tiles.
    pub x: f32,
    pub y: f32,
    pub flip: bool,
}

const fn prop(thing: CampThing, x: f32, y: f32, flip: bool) -> CampProp {
    CampProp { thing, x, y, flip }
}

use CampThing::*;
const FIXED: [CampProp; 22] = [
    prop(Locomotive, 111.0, 104.6, true),
    prop(LogCar, 101.5, 104.8, false),
    prop(LogCar, 93.5, 105.0, false),
    prop(WreckedCar, 83.0, 107.4, false),
    prop(SteamDonkey, 164.0, 81.0, false),
    prop(LogDeck, 145.5, 63.0, false),
    prop(LogDeck, 163.0, 68.5, true),
    prop(LogDeck, 146.5, 92.0, false),
    prop(LogDeck, 154.5, 95.5, true),
    prop(LogDeck, 117.0, 109.5, false),
    prop(FallenLog, 119.0, 86.5, false),
    prop(FallenLog, 170.0, 74.0, true),
    prop(FallenLog, 143.0, 104.0, true),
    prop(FallenLog, 77.0, 81.0, false),
    prop(FallenLog, 131.0, 60.0, false),
    prop(SawBlade, 144.5, 76.0, false),
    prop(SawBlade, 131.0, 75.4, true),
    prop(Bones, 113.0, 79.0, false),
    prop(Bones, 159.5, 77.0, true),
    prop(Bones, 98.5, 94.0, false),
    prop(Bones, 135.5, 99.0, true),
    prop(Bones, 90.0, 69.5, true),
];

/// Is this world the logging town?
pub fn is_logging_town(world: &World) -> bool {
    world.custom_structures.iter().any(|cs| cs.creator == COMPANY)
}

/// Is a spot inside a building's lot, or within `room` tiles of one?
pub fn by_a_building(world: &World, x: f32, y: f32, room: f32) -> bool {
    world.custom_structures.iter().any(|cs| {
        custom_structure_tile_rect(cs.x, cs.y, cs.footprint).is_some_and(|(x0, y0, x1, y1)| {
            x > x0 as f32 - room && x < x1 as f32 + 1.0 + room && y > y0 as f32 - room && y < y1 as f32 + 1.0 + room
        })
    })
}

/// How far a spot is from the railway, and how far along it that is.
pub fn off_the_rails(x: f32, y: f32) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let mut along = 0.0;
    for w in RAILS.windows(2) {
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

/// How deep in the cut-over land a spot is: 0 in the middle of town, 1 where the trees begin.
fn cut_over(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - 122.0) / 66.0, (y - 82.0) / 42.0);
    (dx * dx + dy * dy).sqrt()
}

/// Everything lying about the town: the machines and log piles, and the stumps of the grove.
pub fn camp_props(world: &World) -> Vec<CampProp> {
    let mut out = FIXED.to_vec();
    let mut state = world.seed ^ 0x57_0935;
    let mut roll = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    // Stumps on a loose grid, thinner toward the middle of town, in patches.
    let mut y = 42.0;
    while y < 124.0 {
        let mut x = 58.0;
        while x < 188.0 {
            let (px, py) = (x + roll() * 2.6, y + roll() * 1.9);
            let (keep, flip) = (roll(), roll() < 0.5);
            x += 3.2;
            let d = cut_over(px, py);
            let patch = fbm(px * 0.11, py * 0.11, world.seed ^ 0x5709);
            if d > 1.0 || keep > (d - 0.12) * 0.75 + (patch - 0.5) * 0.9 {
                continue;
            }
            let bare = (-1..=1).all(|oy: isize| {
                (-1..=1).all(|ox: isize| {
                    let t = world.tile((px as isize + ox) as usize, (py as isize + oy) as usize);
                    t == TileKind::Plains || t == TileKind::Wildflowers
                })
            });
            let clear = bare
                && !by_a_building(world, px, py, 1.6)
                && off_the_rails(px, py).0 > 1.8
                && FIXED.iter().all(|f| (f.x - px).abs() > 7.0 || py > f.y + 2.5 || py < f.y - 6.5);
            if clear {
                out.push(prop(Stump, px, py, flip));
            }
        }
        y += 2.3;
    }
    out
}

/// Clears the grove to stumps and raises what is left of the town on it.
pub(super) fn build_logging_town(world: &mut World) {
    // The loggers took every tree near the town; a few saplings have come back at the edge.
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            let d = cut_over(x as f32, y as f32);
            let ragged = 0.92 + 0.3 * (fbm(x as f32 * 0.12, y as f32 * 0.12, world.seed ^ 0xDEAD_FA11) - 0.5);
            let t = world.tiles[idx];
            let grown = matches!(t, TileKind::Forest | TileKind::Hills) || t.is_decor();
            let on_the_line = off_the_rails(x as f32 + 0.5, y as f32 + 0.5).0 < 3.0;
            if grown && (d < ragged || on_the_line) {
                world.tiles[idx] = TileKind::Plains;
                world.resource_hp[idx] = 0;
            }
        }
    }
    for lane in LANES {
        paint_lane(world, TileKind::Path, lane, 1.1);
    }
    for r in &RUINS {
        let (base, frames) = picture(r.name).expect("one of them");
        world
            .place_custom_structure(
                COMPANY.to_string(),
                r.name.to_string(),
                r.x,
                r.y,
                r.footprint,
                base,
                frames,
                1,
                "none".to_string(),
                Some((r.inside)()),
            )
            .unwrap_or_else(|e| panic!("{}: {e}", r.name));
    }
    clear_trees_around_roads_and_shops(world);
    // Barrels and cordwood by the doors.
    for (kind, x, y) in [
        (TileKind::Barrel, 101, 68),
        (TileKind::Barrel, 111, 70),
        (TileKind::Barrel, 121, 70),
        (TileKind::Barrel, 134, 97),
        (TileKind::Barrel, 149, 74),
        (TileKind::Woodpile, 110, 90),
        (TileKind::Woodpile, 88, 67),
        (TileKind::Woodpile, 87, 89),
        (TileKind::Barrel, 100, 90),
    ] {
        let idx = y * WORLD_W + x;
        if world.tiles[idx] == TileKind::Plains && !by_a_building(world, x as f32 + 0.5, y as f32 + 0.5, 0.0) {
            world.tiles[idx] = kind;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logging_town_stands_in_a_field_of_stumps() {
        let spot = Spot::from_slug(LOGGING_AREA_SLUG).expect("an area");
        for seed in [7u64, 31337, 4242, 99] {
            let w = World::generate_area(seed, spot);
            assert!(is_logging_town(&w));
            let ways: Vec<_> = crate::village::ways_from(spot).iter().map(|w| w.2.name()).collect();
            assert_eq!(ways, ["Oak Savanna"], "one way in");
            assert_eq!(w.custom_structures.len(), RUINS.len());
            for (r, cs) in RUINS.iter().zip(&w.custom_structures) {
                assert_eq!((cs.name.as_str(), cs.x, cs.y), (r.name, r.x, r.y), "seed {seed}: built where it was planned");
                assert!(!cs.interior_art.is_empty(), "{}: can be gone into", r.name);
                // Its lot is not on a trail, and the way to its door is clear of trees.
                let (x0, y0, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                for y in y0..=(y1 + 3) {
                    for x in x0..=x1 {
                        assert_ne!(w.tile(x, y), TileKind::Forest, "{}", r.name);
                        assert!(y > y1 || w.tile(x, y) != TileKind::Path, "seed {seed}: {} is on a trail", r.name);
                    }
                }
            }
            let props = camp_props(&w);
            let stumps = props.iter().filter(|p| p.thing == Stump).count();
            assert!((60..400).contains(&stumps), "seed {seed}: {stumps} stumps");
            for p in &props {
                assert!(!by_a_building(&w, p.x, p.y, 0.0), "{:?} is in a building", p);
                assert_ne!(w.tile(p.x as usize, p.y as usize), TileKind::Forest, "{p:?}");
            }
        }
    }
}
