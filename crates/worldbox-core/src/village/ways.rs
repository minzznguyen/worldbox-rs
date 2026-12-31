//! Ways off the map, Stardew-style. The town is the north-west corner of a seven-by-seven grid of
//! worlds; every world is joined to each of its neighbours by a road or trail that runs right off
//! the shared edge, at the same row or column on both sides, so you come out where you went in.
//! Clicking where one leaves the map takes you through to the world on the other side: an empty
//! version of this one, with the same kind of land and nothing built on it.
//!
//! The highway runs east–west along the top row of the grid: from the town east to East
//! Highway, the only way into the Nephilim Forest ([`super::deep_woods`]), which has swallowed the
//! next stretch, and on again from Westgate Junction on the far side. Every other way is a dirt trail. The empty worlds are ordinary worlds on the server, with ids made from the town's id
//! and the area's slug joined by `__` (`village-t592__west-highway`); [`Spot::area_from_world_id`]
//! reads them back.

use super::{
    clear_town_meadow, clear_trees_around_roads_and_shops, paint_lane, plant_town_redwoods,
    scatter_meadow_decor, HIGHWAY_DY,
};
use super::deep_woods::{self, grow_deep_woods, in_forest, FOREST_NAME};
use crate::world::{TileKind, World, WORLD_H, WORLD_W};

/// How far into the forest the highway goes before it gives out into a trail (tiles).
const ROAD_INTO_FOREST: usize = 60;

/// Joins a town's world id to an area's slug to make the area's world id.
pub const WORLD_ID_JOIN: &str = "__";

/// How many worlds across and down the grid is. The town, at (0, 0), is its north-west corner:
/// columns and rows both run from 0 to `GRID_SIZE - 1`.
pub const GRID_SIZE: i32 = 7;

/// How far short of the edge the highway stops where the forest on the other side shuts it (tiles).
const ROAD_CUT_SHORT: usize = 40;

/// How far in from the edge (in tiles) a click on a way off the map counts, and how far either
/// side of the road or trail.
const CLICK_DEPTH: usize = 8;
const CLICK_SPREAD: usize = 4;

/// The areas round the town: (column, row, slug, name), the town being (0, 0), east and south
/// positive.
const AREAS: [(i32, i32, &str, &str); 48] = [
    // Row 0: the top row, with the town at its left-hand end.
    (1, 0, "east-highway", "East Highway"),
    (2, 0, "summit-pass", "Summit Pass"),
    (3, 0, "high-pass", "High Pass"),
    (4, 0, "westgate-junction", "Westgate Junction"),
    (5, 0, "valley-crossing", "Valley Crossing"),
    (6, 0, "west-highway", "West Highway"),
    // Row 1.
    (0, 1, "south-woods", "South Woods"),
    (1, 1, "east-meadow", "East Meadow"),
    (2, 1, "quarry-hill", "Quarry Hill"),
    (3, 1, "silver-creek", "Silver Creek"),
    (4, 1, "pond-meadow", "Pond Meadow"),
    (5, 1, "willow-marsh", "Willow Marsh"),
    (6, 1, "hop-fields", "Hop Fields"),
    // Row 2.
    (0, 2, "redwood-grove", "Redwood Grove"),
    (1, 2, "oak-savanna", "Oak Savanna"),
    (2, 2, "lost-valley", "Lost Valley"),
    (3, 2, "red-rock-canyon", "Red Rock Canyon"),
    (4, 2, "heron-slough", "Heron Slough"),
    (5, 2, "deer-creek", "Deer Creek"),
    (6, 2, "old-mine", "Old Mine"),
    // Row 3.
    (0, 3, "river-bend", "River Bend"),
    (1, 3, "walnut-grove", "Walnut Grove"),
    (2, 3, "cattle-ranch", "Cattle Ranch"),
    (3, 3, "dry-gulch", "Dry Gulch"),
    (4, 3, "tule-flats", "Tule Flats"),
    (5, 3, "rice-fields", "Rice Fields"),
    (6, 3, "gold-bar", "Gold Bar"),
    // Row 4.
    (0, 4, "wolf-ridge", "Wolf Ridge"),
    (1, 4, "bear-meadow", "Bear Meadow"),
    (2, 4, "hawk-ridge", "Hawk Ridge"),
    (3, 4, "frost-hollow", "Frost Hollow"),
    (4, 4, "snowcap-ridge", "Snowcap Ridge"),
    (5, 4, "granite-falls", "Granite Falls"),
    (6, 4, "timberline", "Timberline"),
    // Row 5.
    (0, 5, "lookout-peak", "Lookout Peak"),
    (1, 5, "pine-flats", "Pine Flats"),
    (2, 5, "eagle-crag", "Eagle Crag"),
    (3, 5, "spruce-basin", "Spruce Basin"),
    (4, 5, "misty-hollow", "Misty Hollow"),
    (5, 5, "bald-peak", "Bald Peak"),
    (6, 5, "cedar-hollow", "Cedar Hollow"),
    // Row 6: the bottom row.
    (0, 6, "north-ridge", "North Ridge"),
    (1, 6, "old-orchard", "Old Orchard"),
    (2, 6, "sunny-bluffs", "Sunny Bluffs"),
    (3, 6, "juniper-flats", "Juniper Flats"),
    (4, 6, "elk-prairie", "Elk Prairie"),
    (5, 6, "mill-creek", "Mill Creek"),
    (6, 6, "fern-canyon", "Fern Canyon"),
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

/// The highway's first row (it is two wide): the same in town and all along the top row.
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
        (0..GRID_SIZE).contains(&self.col) && (0..GRID_SIZE).contains(&self.row)
    }

    /// The place next to this one across an edge (it may be off the grid).
    fn next(self, edge: Edge) -> Spot {
        match edge {
            Edge::North => Spot::new(self.col, self.row - 1),
            Edge::South => Spot::new(self.col, self.row + 1),
            Edge::East => Spot::new(self.col + 1, self.row),
            Edge::West => Spot::new(self.col - 1, self.row),
        }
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

    /// Where this world was when the town sat in the middle of the grid. The trails are scattered
    /// by it, so moving the town to the corner left every area's own land and trails as they were.
    fn first_place(self) -> (i32, i32) {
        // Two pairs changed places in the move, to keep the forest in one piece.
        let (col, row) = match (self.col, self.row) {
            (c @ (2 | 3), 1) => (c, 6),
            (c @ (2 | 3), 6) => (c, 1),
            other => other,
        };
        let half = GRID_SIZE / 2;
        (if col > half { col - GRID_SIZE } else { col }, if row > half { row - GRID_SIZE } else { row })
    }

    /// Does the highway run through this world? It gives out where it comes into the forest.
    fn is_highway(self) -> bool {
        self.row == 0 && (!in_forest(self) || self == Spot::from_slug("summit-pass").unwrap_or(self))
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
fn scatter(spot: Spot, salt: u32) -> u32 {
    let (col, row) = spot.first_place();
    let mut h = (col as u32 & 0xff)
        .wrapping_mul(0x9e37_79b1)
        ^ (row as u32 & 0xff).wrapping_mul(0x85eb_ca6b)
        ^ salt.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h
}

/// Is there no way between these two neighbours? (The Nephilim Forest, Dry Gulch and the
/// logging town in Walnut Grove have one way in each.)
fn shut(a: Spot, b: Spot) -> bool {
    deep_woods::shut(a, b) || super::crater::shut(a, b) || super::logging_town::shut(a, b)
}

/// Every way on the grid: one between each pair of neighbours (the highway along the top row,
/// trails elsewhere), except round the places with a single way in (see [`shut`]),
/// plus the second way out of town to the east, the trail past the stadium.
pub fn links() -> Vec<Link> {
    let (vx, _) = square();
    let mut out = Vec::new();
    for row in 0..GRID_SIZE {
        for col in 0..GRID_SIZE {
            let a = Spot::new(col, row);
            let b = Spot::new(col + 1, row);
            if b.in_grid() {
                out.push(if row == 0 {
                    Link { a, b, along: highway_row(), road: !(in_forest(a) && in_forest(b)) }
                } else {
                    Link { a, b, along: 30 + (scatter(a, 1) % 90) as usize, road: false }
                });
                if a.is_town() {
                    out.push(Link { a, b, along: 103, road: false });
                }
            }
            let b = Spot::new(col, row + 1);
            if b.in_grid() {
                let along =
                    if a.is_town() { (vx - 61) as usize } else { 40 + (scatter(a, 2) % 160) as usize };
                out.push(Link { a, b, along, road: false });
            }
        }
    }
    out.retain(|l| !shut(l.a, l.b));
    out
}

/// The tile where a way meets the given edge of the map.
pub(super) fn crossing(edge: Edge, along: usize) -> (usize, usize) {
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
    // The highway goes on west past the end of the map.
    lay_to_edge(world, Edge::West, highway_row(), 4, TileKind::Road);
}

/// What sort of a place an area is, in a few words.
pub fn about(spot: Spot) -> String {
    let is = |slug: &str| spot.slug() == Some(slug);
    if in_forest(spot) {
        format!("deep in the {FOREST_NAME}, with nothing built on it yet")
    } else if is(super::logging_town::LOGGING_AREA_SLUG) {
        "an abandoned logging town in a field of stumps".to_string()
    } else if is(super::ghost_town::GHOST_AREA_SLUG) {
        "a deserted town under a waterfall, with the Nephilim living in it".to_string()
    } else if is(super::casino_town::CASINO_AREA_SLUG) {
        format!("where the lights of {} never go out", super::casino_town::TOWN_NAME)
    } else if super::ski_resort::part_of(spot).is_some() {
        format!("on the snows of {}, an abandoned ski resort", super::ski_resort::RESORT_NAME)
    } else if super::coast::part_of(spot).is_some() {
        format!("on the coast, looking out over the {}", super::coast::OCEAN_NAME)
    } else if is(super::summer_camp::CAMP_AREA_SLUG) {
        format!("home of {}, an abandoned summer camp", super::summer_camp::CAMP_NAME)
    } else {
        "open country, with nothing built on it yet".to_string()
    }
}

/// Makes the empty world for the area at `spot`: the same land as the town's (a meadow ragged
/// at the edges in the redwoods, groves, wildflowers, boulders), with nothing built on it (but the
/// abandoned logging town in Walnut Grove, the deserted town at Granite Falls, the casino town in River Bend, the ski resort on Cold
/// Crown, the abandoned summer camp in Frost Hollow and the lighthouse on the coast) and no one in it. Every way out of it runs off its edges, and the trails all meet: in the middle of
/// the meadow, or on the highway along the top row.
pub fn seed_area(world: &mut World, spot: Spot) {
    let (vx, vy) = square();
    clear_town_meadow(world, vx, vy);
    let hw = highway_row() as isize;

    let forest = in_forest(spot);
    if spot.is_highway() && forest {
        // The end of the highway: it comes in from the west and gives out among the trees.
        lay_to_edge(world, Edge::West, highway_row(), ROAD_INTO_FOREST, TileKind::Road);
    } else if spot.is_highway() {
        // The highway runs right across this world, edge to edge (and on off the map's eastern
        // end), but for where the forest to the west has swallowed it.
        let west = spot.next(Edge::West);
        let cut = if west.in_grid() && shut(west, spot) { ROAD_CUT_SHORT } else { 0 };
        lay_to_edge(world, Edge::East, highway_row(), WORLD_W - cut, TileKind::Road);
    }
    let ways = ways_from(spot);
    let casino = spot.slug() == Some(super::casino_town::CASINO_AREA_SLUG);
    let resort = super::ski_resort::part_of(spot);
    let coast = super::coast::part_of(spot);
    let camp = spot.slug() == Some(super::summer_camp::CAMP_AREA_SLUG);
    let ghost = spot.slug() == Some(super::ghost_town::GHOST_AREA_SLUG);
    for &(edge, along, _, road) in &ways {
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
        let end = if spot.is_highway() && forest {
            (ROAD_INTO_FOREST as isize - 1, hw)
        } else if spot.is_highway() {
            // Onto the highway, beside the road on whichever side the trail comes from.
            let side_y = if start.1 < hw { hw - 1 } else { hw + 2 };
            let x = match edge {
                Edge::West => start.0 + 45,
                Edge::East => start.0 - 45,
                _ => start.0 + if start.0 < vx { 14 } else { -14 },
            };
            (x, side_y)
        } else if ghost {
            super::ghost_town::trail_end(edge)
        } else if casino {
            super::casino_town::trail_end(edge)
        } else if let Some(which) = resort {
            super::ski_resort::trail_end(which, edge)
        } else if let Some(part) = coast {
            super::coast::hub(part)
        } else {
            (vx, vy)
        };
        if camp {
            paint_lane(world, TileKind::Path, &super::summer_camp::trail(edge, start), 1.3);
            continue;
        }
        // The bend goes by the side the trail leaves on, so it is the same whatever is off the grid.
        let n = [Edge::North, Edge::West, Edge::East, Edge::South]
            .into_iter()
            .take_while(|&e| e != edge)
            .filter(|&e| !shut(spot, spot.next(e)))
            .count() as u32;
        let wob = |salt: u32| (scatter(spot, 10 + n * 2 + salt) % 17) as isize - 8;
        let mid = match coast {
            // Not over the cliffs.
            Some(part) => super::coast::bend(part, start, end, (wob(0), wob(1))),
            None => ((start.0 + end.0) / 2 + wob(0), (start.1 + end.1) / 2 + wob(1)),
        };
        paint_lane(world, TileKind::Path, &[start, mid, end], 1.3);
    }

    clear_trees_around_roads_and_shops(world);
    plant_town_redwoods(world, vx, vy);
    scatter_meadow_decor(world, vx, vy);
    let crater = spot.slug() == Some(super::crater::CRATER_AREA_SLUG);
    if crater {
        super::crater::dig_crater(world);
    }
    if forest {
        grow_deep_woods(world, spot.slug().unwrap_or_default());
    }
    let logging = spot.slug() == Some(super::logging_town::LOGGING_AREA_SLUG);
    if logging {
        super::logging_town::build_logging_town(world);
    }
    if ghost {
        super::ghost_town::build_ghost_town(world);
    }
    if casino {
        super::casino_town::build_casino_town(world);
    }
    if let Some(which) = resort {
        super::ski_resort::build_resort(world, which);
    }
    if let Some(part) = coast {
        super::coast::build_coast(world, part);
    }
    if camp {
        super::summer_camp::build_camp(world);
    }

    world.events.clear();
    let exits = ways
        .iter()
        .map(|&(edge, _, to, _)| format!("{} to {}", edge.word(), to.name()))
        .collect::<Vec<_>>()
        .join(", ");
    world.push_event(format!(
        "* {} — {}. Ways out: {}.",
        spot.name(),
        about(spot),
        exits,
    ));
    if !forest && ways.iter().any(|w| in_forest(w.2)) {
        world.push_event(format!(
            "* The highway east of here goes into the {FOREST_NAME}. It is the only way in, and the only way out."
        ));
    }
    if forest {
        let who = if spot.slug() == Some(super::deep_woods::FIRST) {
            "It is very quiet, and nothing moves between the trunks. What walks in this forest keeps farther in."
        } else {
            "The ancient Nephilim walk among them, head and shoulders above the trees."
        };
        world.push_event(format!("* The redwoods stand so thick here that little light reaches the ground. {who}"));
    }
    if logging {
        world.push_event(
            "* The Deadfall Lumber Co. cut the whole grove down, and then one night everyone was gone. The saws have rusted where they stopped. The ancient Nephilim have moved in: they prowl the lanes, sleep in the bunkhouses, and watch from the dark behind the broken walls.".to_string(),
        );
    }
    if casino {
        world.push_event(
            "* Welcome to Lucky Bend! The Golden Bear pays out around the clock, the cards are warm at the High Roller, the Starlight has two shows nightly, and the Lucky Otter rides at her dock where the river bends. The house always wins, but the buffet is good.".to_string(),
        );
    }
    if let Some(which) = resort {
        world.push_event(super::ski_resort::event(which).to_string());
    }
    if let Some(part) = coast {
        world.push_event(super::coast::event(part).to_string());
    }
    if camp {
        world.push_event(super::summer_camp::EVENT.to_string());
    }
    if ghost {
        world.push_event(super::ghost_town::EVENT.to_string());
    }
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
        assert_eq!(Spot::area_from_world_id("village-t592__west-highway"), Some(Spot::new(6, 0)));
        assert_eq!(Spot::area_from_world_id("my_town__north-ridge"), Some(Spot::new(0, 6)));
        assert_eq!(Spot::area_from_world_id("my_town__east-meadow"), Some(Spot::new(1, 1)));
        assert_eq!(Spot::area_from_world_id("village-t592"), None);
        assert_eq!(Spot::area_from_world_id("village-t592__nowhere"), None);
        assert_eq!(Spot::from_world_id("village-t592"), Spot::TOWN);
        let n = GRID_SIZE as usize;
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
                assert_eq!(joined, there.in_grid() && !shut(here, there), "{:?} -> {:?}", here, there);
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
    fn the_town_is_the_north_west_corner_and_everywhere_can_be_walked_to() {
        assert!(Spot::all().iter().all(|s| s.col >= Spot::TOWN.col && s.row >= Spot::TOWN.row));
        let out: Vec<_> = ways_from(Spot::TOWN).iter().map(|w| (w.0, w.2.name())).collect();
        assert_eq!(out, [(Edge::East, "East Highway"), (Edge::East, "East Highway"), (Edge::South, "South Woods")]);
        let mut seen = vec![Spot::TOWN];
        let mut next = 0;
        while next < seen.len() {
            for (_, _, to, _) in ways_from(seen[next]) {
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            next += 1;
        }
        assert_eq!(seen.len(), Spot::all().len());
        // The move left the trails where they were: the logging town is laid out round this one.
        let walnut = Spot::from_slug("walnut-grove").unwrap();
        assert_eq!(ways_from(walnut)[0].1, 93);
    }

    #[test]
    fn no_road_or_trail_runs_to_an_edge_that_leads_nowhere() {
        for spot in Spot::all() {
            let w = if spot.is_town() {
                World::generate_empty_with_config(42, &crate::world::WorldGenConfig::classic())
            } else {
                World::generate_area(7, spot)
            };
            let ways = ways_from(spot);
            for (edge, len) in
                [(Edge::North, WORLD_W), (Edge::South, WORLD_W), (Edge::West, WORLD_H), (Edge::East, WORLD_H)]
            {
                // The highway runs on past both ends of the map.
                let off_the_map = (edge == Edge::West && spot.is_town())
                    || (edge == Edge::East && spot.slug() == Some("west-highway"));
                for along in 0..len {
                    let (x, y) = crossing(edge, along);
                    let expected = ways.iter().any(|w| w.0 == edge && (w.1..=w.1 + 1).contains(&along))
                        || off_the_map && (highway_row()..=highway_row() + 1).contains(&along);
                    assert_eq!(laid(&w, x, y), expected, "{} {:?} edge at {along}", spot.name(), edge);
                }
            }
        }
    }

    #[test]
    fn town_roads_run_off_the_map_at_every_way() {
        let w = World::generate_empty_with_config(42, &crate::world::WorldGenConfig::classic());
        for (edge, along, to, _) in ways_from(Spot::TOWN) {
            let (x, y) = crossing(edge, along);
            assert!(laid(&w, x, y), "the way to {} must reach the edge", to.name());
        }
        assert_eq!(w.custom_structures.len(), 24, "no signs: the road itself is the way");
    }

    #[test]
    fn each_area_is_empty_land_with_all_its_ways_joined_up() {
        for seed in [7u64, 31337] {
            for spot in Spot::areas() {
                let w = World::generate_area(seed, spot);
                assert!(w.units.is_empty(), "{:?}: no one lives out here", spot);
                let logging = spot.slug() == Some(crate::village::logging_town::LOGGING_AREA_SLUG);
                let casino = spot.slug() == Some(crate::village::casino_town::CASINO_AREA_SLUG);
                let resort = crate::village::ski_resort::part_of(spot).is_some();
                let camp = spot.slug() == Some(crate::village::summer_camp::CAMP_AREA_SLUG);
                let ghost = spot.slug() == Some(crate::village::ghost_town::GHOST_AREA_SLUG);
                let coast = crate::village::coast::part_of(spot);
                let lighthouse = coast == Some(crate::village::coast::NORTH_RIDGE);
                assert!(
                    (logging || ghost || casino || resort || camp || lighthouse) != w.custom_structures.is_empty(),
                    "{:?}: nothing built but the three towns, the resort, the camp and the lighthouse",
                    spot
                );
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
                // The coast is as much sea and sand as meadow, and has fewer trees the nearer the sea.
                let (meadow, woods) = if coast.is_some() { (WORLD_W * WORLD_H / 15, 0) } else { (WORLD_W * WORLD_H / 5, WORLD_W * WORLD_H / 10) };
                assert!(in_forest(spot) || resort || plains > meadow, "{:?}: meadow too small ({})", spot, plains);
                assert!(forest >= woods, "{:?}: woods too thin ({})", spot, forest);
            }
        }
    }
}
