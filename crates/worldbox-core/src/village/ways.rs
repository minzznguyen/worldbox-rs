//! Ways off the map, Stardew-style. The town sits in the middle of a seven-by-seven grid of
//! worlds; every world is joined to each of its neighbours by a road or trail that runs right off
//! the shared edge, at the same row or column on both sides, so you come out where you went in.
//! Clicking where one leaves the map takes you through to the world on the other side: an empty
//! version of this one, with the same kind of land and nothing built on it.
//!
//! The highway runs east–west right across the middle row of the grid. Every other way is a dirt
//! trail. The empty worlds are ordinary worlds on the server, with ids made from the town's id
//! and the area's slug joined by `__` (`village-t592__west-highway`); [`Spot::area_from_world_id`]
//! reads them back.

use super::{
    clear_town_meadow, clear_trees_around_roads_and_shops, paint_lane, plant_town_redwoods,
    scatter_meadow_decor, HIGHWAY_DY,
};
use crate::world::{TileKind, World, WORLD_H, WORLD_W};

/// Joins a town's world id to an area's slug to make the area's world id.
pub const WORLD_ID_JOIN: &str = "__";

/// How far the grid reaches from the town each way (3: a seven-by-seven grid).
pub const GRID_RADIUS: i32 = 3;

/// How far in from the edge (in tiles) a click on a way off the map counts, and how far either
/// side of the road or trail.
const CLICK_DEPTH: usize = 8;
const CLICK_SPREAD: usize = 4;

/// The areas round the town: (column, row, slug, name), the town being (0, 0), east and south
/// positive. The five first made keep their slugs, so worlds already visited stay where they are.
const AREAS: [(i32, i32, &str, &str); 48] = [
    (-2, -2, "bald-peak", "Bald Peak"),
    (-1, -2, "cedar-hollow", "Cedar Hollow"),
    (0, -2, "lookout-peak", "Lookout Peak"),
    (1, -2, "pine-flats", "Pine Flats"),
    (2, -2, "eagle-crag", "Eagle Crag"),
    (-2, -1, "mill-creek", "Mill Creek"),
    (-1, -1, "fern-canyon", "Fern Canyon"),
    (0, -1, "north-ridge", "North Ridge"),
    (1, -1, "old-orchard", "Old Orchard"),
    (2, -1, "quarry-hill", "Quarry Hill"),
    (-2, 0, "valley-crossing", "Valley Crossing"),
    (-1, 0, "west-highway", "West Highway"),
    (1, 0, "east-highway", "East Highway"),
    (2, 0, "summit-pass", "Summit Pass"),
    (-2, 1, "willow-marsh", "Willow Marsh"),
    (-1, 1, "hop-fields", "Hop Fields"),
    (0, 1, "south-woods", "South Woods"),
    (1, 1, "east-meadow", "East Meadow"),
    (2, 1, "sunny-bluffs", "Sunny Bluffs"),
    (-2, 2, "deer-creek", "Deer Creek"),
    (-1, 2, "old-mine", "Old Mine"),
    (0, 2, "redwood-grove", "Redwood Grove"),
    (1, 2, "oak-savanna", "Oak Savanna"),
    (2, 2, "lost-valley", "Lost Valley"),
    // The outer ring.
    (-3, -3, "snowcap-ridge", "Snowcap Ridge"),
    (-2, -3, "granite-falls", "Granite Falls"),
    (-1, -3, "timberline", "Timberline"),
    (0, -3, "wolf-ridge", "Wolf Ridge"),
    (1, -3, "bear-meadow", "Bear Meadow"),
    (2, -3, "hawk-ridge", "Hawk Ridge"),
    (3, -3, "frost-hollow", "Frost Hollow"),
    (-3, -2, "misty-hollow", "Misty Hollow"),
    (3, -2, "spruce-basin", "Spruce Basin"),
    (-3, -1, "elk-prairie", "Elk Prairie"),
    (3, -1, "silver-creek", "Silver Creek"),
    (-3, 0, "westgate-junction", "Westgate Junction"),
    (3, 0, "high-pass", "High Pass"),
    (-3, 1, "pond-meadow", "Pond Meadow"),
    (3, 1, "juniper-flats", "Juniper Flats"),
    (-3, 2, "heron-slough", "Heron Slough"),
    (3, 2, "red-rock-canyon", "Red Rock Canyon"),
    (-3, 3, "tule-flats", "Tule Flats"),
    (-2, 3, "rice-fields", "Rice Fields"),
    (-1, 3, "gold-bar", "Gold Bar"),
    (0, 3, "river-bend", "River Bend"),
    (1, 3, "walnut-grove", "Walnut Grove"),
    (2, 3, "cattle-ranch", "Cattle Ranch"),
    (3, 3, "dry-gulch", "Dry Gulch"),
];

/// A world on the grid: the town at (0, 0), or one of the areas round it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spot {
    pub col: i32,
    pub row: i32,
}

/// An edge of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    North,
    South,
    East,
    West,
}

impl Edge {
    pub fn opposite(self) -> Edge {
        match self {
            Edge::North => Edge::South,
            Edge::South => Edge::North,
            Edge::East => Edge::West,
            Edge::West => Edge::East,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Edge::North => "north",
            Edge::South => "south",
            Edge::East => "east",
            Edge::West => "west",
        }
    }
}

/// The square's centre, as in `seed_classic_village`.
fn square() -> (isize, isize) {
    ((WORLD_W / 2) as isize, (WORLD_H / 2) as isize + 1)
}

/// The highway's first row (it is two wide): the same in town and all along the middle row.
pub fn highway_row() -> usize {
    (square().1 + HIGHWAY_DY) as usize
}

impl Spot {
    pub const TOWN: Spot = Spot { col: 0, row: 0 };

    pub fn new(col: i32, row: i32) -> Spot {
        Spot { col, row }
    }

    pub fn is_town(self) -> bool {
        self == Spot::TOWN
    }

    pub fn in_grid(self) -> bool {
        self.col.abs() <= GRID_RADIUS && self.row.abs() <= GRID_RADIUS
    }

    /// Every world on the grid, the town first.
    pub fn all() -> Vec<Spot> {
        std::iter::once(Spot::TOWN).chain(Spot::areas()).collect()
    }

    /// Every area round the town.
    pub fn areas() -> impl Iterator<Item = Spot> {
        AREAS.iter().map(|&(c, r, _, _)| Spot::new(c, r))
    }

    fn entry(self) -> Option<&'static (i32, i32, &'static str, &'static str)> {
        AREAS.iter().find(|&&(c, r, _, _)| c == self.col && r == self.row)
    }

    /// The area's slug (`None` for the town).
    pub fn slug(self) -> Option<&'static str> {
        self.entry().map(|e| e.2)
    }

    pub fn name(self) -> &'static str {
        self.entry().map(|e| e.3).unwrap_or("Town")
    }

    pub fn from_slug(slug: &str) -> Option<Spot> {
        let slug = slug.trim();
        AREAS
            .iter()
            .find(|e| e.2 == slug)
            .map(|&(c, r, _, _)| Spot::new(c, r))
    }

    /// The area an empty world's id names (`<town>__<slug>`), if it is one.
    pub fn area_from_world_id(world_id: &str) -> Option<Spot> {
        let (_, slug) = world_id.rsplit_once(WORLD_ID_JOIN)?;
        Spot::from_slug(slug)
    }

    /// Where a world id sits on the grid: an area's, or else the town.
    pub fn from_world_id(world_id: &str) -> Spot {
        Spot::area_from_world_id(world_id).unwrap_or(Spot::TOWN)
    }

    fn is_highway(self) -> bool {
        self.row == 0
    }
}

/// A way between two neighbouring worlds: `a` is west of `b` (an east–west way crossing at row
/// `along`) or north of it (a north–south way crossing at column `along`). Two tiles wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub a: Spot,
    pub b: Spot,
    pub along: usize,
    /// The highway (asphalt) rather than a dirt trail.
    pub road: bool,
}

impl Link {
    pub fn east_west(&self) -> bool {
        self.a.row == self.b.row
    }

    /// The edge of `here` this way leaves by (`here` must be one of its two ends).
    pub fn edge_of(&self, here: Spot) -> Edge {
        match (self.east_west(), here == self.a) {
            (true, true) => Edge::East,
            (true, false) => Edge::West,
            (false, true) => Edge::South,
            (false, false) => Edge::North,
        }
    }

    pub fn other(&self, here: Spot) -> Spot {
        if here == self.a {
            self.b
        } else {
            self.a
        }
    }

    pub fn touches(&self, here: Spot) -> bool {
        self.a == here || self.b == here
    }
}

/// A steady scatter for where a trail crosses an edge, so each pair of worlds has its own.
fn scatter(col: i32, row: i32, salt: u32) -> u32 {
    let mut h = (col as u32 & 0xff)
        .wrapping_mul(0x9e37_79b1)
        ^ (row as u32 & 0xff).wrapping_mul(0x85eb_ca6b)
        ^ salt.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h
}

/// Every way on the grid: one between each pair of neighbours (the highway along the middle row,
/// trails elsewhere), plus the second way out of town to the east, the trail past the stadium.
pub fn links() -> Vec<Link> {
    let (vx, _) = square();
    let mut out = Vec::new();
    for row in -GRID_RADIUS..=GRID_RADIUS {
        for col in -GRID_RADIUS..=GRID_RADIUS {
            let a = Spot::new(col, row);
            if col < GRID_RADIUS {
                let b = Spot::new(col + 1, row);
                if row == 0 {
                    out.push(Link { a, b, along: highway_row(), road: true });
                    if a.is_town() {
                        out.push(Link { a, b, along: 103, road: false });
                    }
                } else {
                    let along = 30 + (scatter(col, row, 1) % 90) as usize;
                    out.push(Link { a, b, along, road: false });
                }
            }
            if row < GRID_RADIUS {
                let b = Spot::new(col, row + 1);
                let along = if a == Spot::new(0, -1) {
                    (vx + 9) as usize
                } else if a.is_town() {
                    (vx - 61) as usize
                } else {
                    40 + (scatter(col, row, 2) % 160) as usize
                };
                out.push(Link { a, b, along, road: false });
            }
        }
    }
    out
}

/// The tile where a way meets the given edge of the map.
fn crossing(edge: Edge, along: usize) -> (usize, usize) {
    match edge {
        Edge::West => (0, along),
        Edge::East => (WORLD_W - 1, along),
        Edge::North => (along, 0),
        Edge::South => (along, WORLD_H - 1),
    }
}

fn hits(edge: Edge, along: usize, x: usize, y: usize) -> bool {
    let near = |v: usize| v + CLICK_SPREAD >= along && v <= along + 1 + CLICK_SPREAD;
    match edge {
        Edge::West => x < CLICK_DEPTH && near(y),
        Edge::East => x + CLICK_DEPTH >= WORLD_W && near(y),
        Edge::North => y < CLICK_DEPTH && near(x),
        Edge::South => y + CLICK_DEPTH >= WORLD_H && near(x),
    }
}

/// The ways out of `here`: (the edge, the row or column, where it leads, the highway?).
pub fn ways_from(here: Spot) -> Vec<(Edge, usize, Spot, bool)> {
    links()
        .into_iter()
        .filter(|l| l.touches(here))
        .map(|l| (l.edge_of(here), l.along, l.other(here), l.road))
        .collect()
}

/// Clicking tile `(x, y)` in world `here`: if that is where a way runs off the map, the world
/// it leads to and the tile over there where you come in.
pub fn way_out(here: Spot, x: usize, y: usize) -> Option<(Spot, (usize, usize))> {
    ways_from(here)
        .into_iter()
        .find(|&(edge, along, _, _)| hits(edge, along, x, y))
        .map(|(edge, along, to, _)| (to, crossing(edge.opposite(), along)))
}

/// Lays a two-wide road or trail from the `edge` of the map `depth` tiles in, right to the map's
/// very edge (where ordinary roads stop short).
fn lay_to_edge(world: &mut World, edge: Edge, along: usize, depth: usize, kind: TileKind) {
    let depth = depth.min(WORLD_W);
    for i in 0..depth {
        for j in 0..2 {
            let (x, y) = match edge {
                Edge::West => (i, along + j),
                Edge::East => (WORLD_W.saturating_sub(1 + i), along + j),
                Edge::North => (along + j, i),
                Edge::South => (along + j, WORLD_H.saturating_sub(1 + i)),
            };
            if x < WORLD_W && y < WORLD_H && world.tile(x, y).is_land_walkable() {
                let idx = y * WORLD_W + x;
                world.tiles[idx] = kind;
                world.resource_hp[idx] = 0;
            }
        }
    }
}

/// Runs the town's ways right off the edges of its map. The town's own roads and trails are
/// laid up to here in `seed_classic_village`.
pub(super) fn lay_ways_out_of_town(world: &mut World) {
    for (edge, along, _, road) in ways_from(Spot::TOWN) {
        let (depth, kind) = if road { (4, TileKind::Road) } else { (12, TileKind::Path) };
        lay_to_edge(world, edge, along, depth, kind);
    }
}

/// Makes the empty world for the area at `spot`: the same land as the town's (a meadow ragged
/// at the edges in the redwoods, groves, wildflowers, boulders), with nothing built on it and no
/// one in it. Every way out of it runs off its edges, and the trails all meet: in the middle of
/// the meadow, or on the highway along the middle row.
pub fn seed_area(world: &mut World, spot: Spot) {
    let (vx, vy) = square();
    clear_town_meadow(world, vx, vy);
    let hw = highway_row() as isize;

    if spot.is_highway() {
        // The highway runs right across this world, edge to edge (and on off the map's ends).
        lay_to_edge(world, Edge::West, highway_row(), WORLD_W, TileKind::Road);
    }
    let ways = ways_from(spot);
    for (n, &(edge, along, _, road)) in ways.iter().enumerate() {
        if road {
            continue;
        }
        // In from the edge, then a winding trail to where the ways meet.
        lay_to_edge(world, edge, along, 12, TileKind::Path);
        let a = along as isize;
        let start = match edge {
            Edge::North => (a, 11),
            Edge::South => (a, WORLD_H as isize - 12),
            Edge::West => (11, a),
            Edge::East => (WORLD_W as isize - 12, a),
        };
        let end = if spot.is_highway() {
            // Onto the highway, beside the road on whichever side the trail comes from.
            let side_y = if start.1 < hw { hw - 1 } else { hw + 2 };
            let x = match edge {
                Edge::West => start.0 + 45,
                Edge::East => start.0 - 45,
                _ => start.0 + if start.0 < vx { 14 } else { -14 },
            };
            (x, side_y)
        } else {
            (vx, vy)
        };
        let wob = |salt: u32| (scatter(spot.col, spot.row, 10 + n as u32 * 2 + salt) % 17) as isize - 8;
        let mid = ((start.0 + end.0) / 2 + wob(0), (start.1 + end.1) / 2 + wob(1));
        paint_lane(world, TileKind::Path, &[start, mid, end], 1.3);
    }

    clear_trees_around_roads_and_shops(world);
    plant_town_redwoods(world, vx, vy);
    scatter_meadow_decor(world, vx, vy);
    let crater = spot.slug() == Some(super::crater::CRATER_AREA_SLUG);
    if crater {
        super::crater::dig_crater(world);
    }

    world.events.clear();
    let exits = ways
        .iter()
        .map(|&(edge, _, to, _)| format!("{} to {}", edge.word(), to.name()))
        .collect::<Vec<_>>()
        .join(", ");
    world.push_event(format!(
        "* {} — open country, with nothing built on it yet. Ways out: {}.",
        spot.name(),
        exits,
    ));
    if crater {
        world.push_event(
            "* A great crater gapes in the dry ground here, older than anyone can say. Its walls step down into a shaft that runs straight to the centre of the earth, where the core glows far below, and up out of it the ancient Nephilim crawl.".to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn laid(w: &World, x: usize, y: usize) -> bool {
        matches!(w.tile(x, y), TileKind::Road | TileKind::Path)
    }

    /// The laid tiles reachable from `(x, y)` along roads and trails.
    fn reach(w: &World, x: usize, y: usize) -> Vec<bool> {
        let mut seen = vec![false; WORLD_W * WORLD_H];
        let mut stack = vec![(x, y)];
        while let Some((cx, cy)) = stack.pop() {
            if seen[cy * WORLD_W + cx] || !laid(w, cx, cy) {
                continue;
            }
            seen[cy * WORLD_W + cx] = true;
            if cx > 0 {
                stack.push((cx - 1, cy));
            }
            if cy > 0 {
                stack.push((cx, cy - 1));
            }
            if cx + 1 < WORLD_W {
                stack.push((cx + 1, cy));
            }
            if cy + 1 < WORLD_H {
                stack.push((cx, cy + 1));
            }
        }
        seen
    }

    #[test]
    fn world_ids_name_their_areas() {
        assert_eq!(Spot::area_from_world_id("village-t592__west-highway"), Some(Spot::new(-1, 0)));
        assert_eq!(Spot::area_from_world_id("my_town__north-ridge"), Some(Spot::new(0, -1)));
        assert_eq!(Spot::area_from_world_id("my_town__east-meadow"), Some(Spot::new(1, 1)));
        assert_eq!(Spot::area_from_world_id("village-t592"), None);
        assert_eq!(Spot::area_from_world_id("village-t592__nowhere"), None);
        assert_eq!(Spot::from_world_id("village-t592"), Spot::TOWN);
        let n = (2 * GRID_RADIUS + 1) as usize;
        assert_eq!(Spot::all().len(), n * n);
        assert!(Spot::all().iter().all(|s| s.in_grid()));
        let mut slugs: Vec<_> = Spot::areas().map(|s| s.slug().unwrap()).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), n * n - 1);
    }

    #[test]
    fn every_neighbour_is_joined_and_the_way_back_is_where_you_came_in() {
        for here in Spot::all() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let there = Spot::new(here.col + dc, here.row + dr);
                let joined = ways_from(here).iter().any(|w| w.2 == there);
                assert_eq!(joined, there.in_grid(), "{:?} -> {:?}", here, there);
            }
            for (edge, along, to, _) in ways_from(here) {
                let (x, y) = crossing(edge, along);
                let (arrived, (ax, ay)) = way_out(here, x, y).expect("click finds the way");
                assert_eq!(arrived, to);
                // And clicking where you came in takes you straight back to the same spot.
                let (back, (bx, by)) = way_out(to, ax, ay).expect("the way back");
                assert_eq!(back, here, "{:?} -> {:?}", here, to);
                assert_eq!((bx, by), (x, y));
            }
        }
        assert!(way_out(Spot::TOWN, WORLD_W / 2, WORLD_H / 2).is_none());
    }

    #[test]
    fn town_roads_run_off_the_map_at_every_way() {
        let w = World::generate_empty_with_config(42, &crate::world::WorldGenConfig::classic());
        for (edge, along, to, _) in ways_from(Spot::TOWN) {
            let (x, y) = crossing(edge, along);
            assert!(laid(&w, x, y), "the way to {} must reach the edge", to.name());
        }
        assert_eq!(w.custom_structures.len(), 19, "no signs: the road itself is the way");
    }

    #[test]
    fn each_area_is_empty_land_with_all_its_ways_joined_up() {
        for seed in [7u64, 31337] {
            for spot in Spot::areas() {
                let w = World::generate_area(seed, spot);
                assert!(w.units.is_empty(), "{:?}: no one lives out here", spot);
                assert!(w.custom_structures.is_empty(), "{:?}: nothing built", spot);
                let ways = ways_from(spot);
                let (x0, y0) = crossing(ways[0].0, ways[0].1);
                let seen = reach(&w, x0, y0);
                for &(edge, along, to, _) in &ways {
                    let (x, y) = crossing(edge, along);
                    assert!(laid(&w, x, y), "{}: the way to {} must reach the edge", spot.name(), to.name());
                    assert!(
                        seen[y * WORLD_W + x],
                        "{} (seed {}): the way to {} must join the others",
                        spot.name(),
                        seed,
                        to.name()
                    );
                }
                let plains = w.tiles.iter().filter(|&&t| t == TileKind::Plains).count();
                let forest = w.tiles.iter().filter(|&&t| t == TileKind::Forest).count();
                assert!(plains > WORLD_W * WORLD_H / 5, "{:?}: meadow too small ({})", spot, plains);
                assert!(forest > WORLD_W * WORLD_H / 10, "{:?}: woods too thin ({})", spot, forest);
            }
        }
    }
}
