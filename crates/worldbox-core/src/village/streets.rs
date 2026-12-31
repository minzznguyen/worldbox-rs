//! How the town's laid out: a small main street town. Main Street comes down off the highway,
//! between two rows of shops, to the town square and its park; streets go round the square and on
//! past the church, the Town Hall and the houses, with sidewalks, crossings, trees and lamps down
//! both sides. The town's asphalt as far as the last house, and dirt from there on.
//!
//! Everything here is in the map's own tiles. The lots for sale round the edge ([`land::plots`])
//! are part of the plan, and nothing's put on them.

use super::*;
use crate::world::TileKind::*;

/// Where the park's bandstand is, in the middle of the square.
const SQUARE: (isize, isize) = (120, 76);

/// The highway, and the three streets that run alongside it (the first of each one's two rows).
const HIGHWAY: isize = SQUARE.1 + HIGHWAY_DY;
const FIRST: isize = 60;
const SECOND: isize = 84;
const THIRD: isize = 103;
/// The streets across them, west to east (the first of each one's two columns).
const MILL: isize = 69;
const WEST: isize = 100;
const MAIN: isize = 119;
const EAST: isize = 138;
const PARK: isize = 170;

/// Where each of the town's buildings goes.
pub(super) fn place_of(name: &str) -> Option<(isize, isize)> {
    Some(match name {
        // Along the highway, with their own pull-ins.
        "Loggers Bar" => (93, 40),
        "Auction House" => (112, 40),
        "Gun Shop" => (130, 40),
        "Construction Company" => (145, 40),
        "Car Dealership" => (160, 40),
        "Mercy Hospital" => (177, 40),
        // On First Street, either side of Main Street, looking out over the square.
        "Victorian Inn" => (93, 56),
        "Antique Shop" => (107, 56),
        "Redwood Coffee" => (113, 56),
        "General Store" => (126, 56),
        "Pioneer Bank" => (132, 56),
        "Library & Studio" => (146, 56),
        "The Muddy Paw" => (84, 55),
        "Water Tower" => (156, 55),
        "Stowaway Storage" => (165, 55),
        // On the square, and either side of it on Second Street.
        "Town Park" => (120, 75),
        "Community Church" => (93, 80),
        "Town Hall" => (146, 79),
        // Third Street: the houses, the school and the ball field.
        "Lurve Mansion" => (82, 95),
        "Yellow Cottage" => (93, 96),
        "Ranch House" => (128, 96),
        "Elementary School" => (148, 95),
        "Baseball Field" => (162, 95),
        "Old Trailer" => (62, 109),
        _ => return None,
    })
}

/// Where they were before the town had streets, from the middle of the square.
const BEFORE: [(&str, isize, isize); 21] = [
    ("Loggers Bar", -27, -36),
    ("Gun Shop", 10, -36),
    ("Car Dealership", 40, -36),
    ("Antique Shop", -15, -25),
    ("Library & Studio", 14, -24),
    ("Redwood Coffee", -9, -13),
    ("General Store", 9, -13),
    ("Pioneer Bank", 24, -13),
    ("Community Church", -34, -18),
    ("Victorian Inn", -27, 0),
    ("Town Park", 0, 3),
    ("Town Hall", 26, 3),
    ("Water Tower", 36, -14),
    ("Elementary School", 38, 19),
    ("Baseball Field", 58, 21),
    ("Lurve Mansion", -36, 21),
    ("Yellow Cottage", -19, 19),
    ("Ranch House", 16, 23),
    ("Old Trailer", -58, 33),
    ("Auction House", -8, -36),
    ("Construction Company", 25, -36),
];

/// Redwoods left standing (or put in) between the buildings.
const REDWOODS: [(isize, isize); 24] = [
    (89, 67), (92, 66), (96, 67), (88, 71), (90, 73), (77, 65), (75, 68),
    (145, 66), (149, 68), (152, 66), (156, 67), (161, 65), (166, 67), (153, 72),
    (74, 93), (76, 91), (89, 91), (157, 90), (167, 91), (135, 92),
    (63, 98), (66, 100), (57, 105), (174, 92),
];

/// Streets, square, yards and all, on open ground with the town's buildings standing on it.
pub(super) fn lay_out(world: &mut World) {
    let (vx, vy) = SQUARE;
    for (x, y) in REDWOODS {
        let i = y as usize * WORLD_W + x as usize;
        if world.tiles[i] == Plains {
            world.tiles[i] = Forest;
            world.resource_hp[i] = Forest.initial_resource_charges();
        }
    }
    pave(world);
    lay_walks(world);
    ways::lay_ways_out_of_town(world);
    clear_trees_around_roads_and_shops(world);
    furnish_the_streets(world);
    furnish_the_square(world);
    furnish_the_yards(world);
    plant_town_redwoods(world, vx, vy);
    scatter_meadow_decor(world, vx, vy);
}

fn pave(world: &mut World) {
    // The highway, and the gravel pull-ins off it, with a sidewalk joining them up.
    paint_road_ew(world, 3, WORLD_W as isize - 4, HIGHWAY);
    paint_rect(world, 154, HIGHWAY - 3, 166, HIGHWAY - 1, Road);
    paint_rect(world, 88, HIGHWAY - 3, 98, HIGHWAY - 1, Path);
    paint_rect(world, 125, HIGHWAY - 3, 135, HIGHWAY - 1, Path);
    ambulance_bay(world);
    auction_house_yard(world, SQUARE.0, SQUARE.1);
    construction_yard(world, SQUARE.0, SQUARE.1);
    for (x0, x1) in [(99, 105), (118, 124), (136, 138), (151, 153)] {
        paint_rect(world, x0, HIGHWAY - 2, x1, HIGHWAY - 1, Sidewalk);
    }
    paint_rect(world, WEST - 2, HIGHWAY + 2, EAST + 3, HIGHWAY + 2, Sidewalk);

    // The streets.
    for y in [FIRST, SECOND, THIRD] {
        paint_road_ew(world, MILL + 2, PARK - 1, y);
    }
    // (Dirt lanes, the ones at either end of town.)
    paint_rect(world, MILL, FIRST, MILL + 1, THIRD + 1, Path);
    paint_rect(world, PARK, FIRST, PARK + 1, THIRD + 1, Path);
    for (x, y0, y1) in [
        (WEST, HIGHWAY, THIRD),
        (MAIN, HIGHWAY, FIRST),
        (MAIN, SECOND, THIRD),
        (EAST, HIGHWAY, THIRD),
    ] {
        paint_rect(world, x, y0, x + 1, y1, Road);
    }
    // Downtown the sidewalks are wide, and come out to the kerb: round the square, down Main Street, and
    // as far as the shops go.
    let (w, e) = (WEST - 2, EAST + 3);
    for y in [FIRST, SECOND] {
        paint_rect(world, w, y - 2, e, y - 1, Sidewalk);
        paint_rect(world, w, y + 2, e, y + 3, Sidewalk);
    }
    for (x, y0, y1) in [(WEST, HIGHWAY + 2, SECOND), (MAIN, HIGHWAY + 2, FIRST), (EAST, HIGHWAY + 2, SECOND)] {
        paint_rect(world, x - 2, y0, x - 1, y1, Sidewalk);
        paint_rect(world, x + 2, y0, x + 3, y1, Sidewalk);
    }
    paint_rect(world, 104, FIRST - 3, 116, FIRST - 3, Sidewalk);
    paint_rect(world, 123, FIRST - 3, 135, FIRST - 3, Sidewalk);
    // Everywhere else there's a strip of grass with trees in it between the sidewalk and the street.
    for (x0, x1) in [(MILL + 2, w), (e, PARK - 1)] {
        for y in [FIRST - 2, FIRST + 3, SECOND - 2, SECOND + 3] {
            paint_rect(world, x0, y, x1, y, Sidewalk);
        }
    }
    paint_rect(world, MILL + 2, THIRD - 2, PARK - 1, THIRD - 2, Sidewalk);
    for x in [WEST - 2, WEST + 3, MAIN - 2, MAIN + 3, EAST - 2, EAST + 3] {
        paint_rect(world, x, SECOND + 4, x, THIRD - 2, Sidewalk);
    }
    // (Down to the kerb at the crossings.)
    for x in [WEST, MAIN, EAST] {
        for x in [x - 1, x + 2] {
            paint_rect(world, x, SECOND + 4, x, SECOND + 4, Sidewalk);
            paint_rect(world, x, THIRD - 2, x, THIRD - 1, Sidewalk);
        }
    }

    // Crossings at every corner downtown, on each street that goes on from it.
    for (x, y) in [(MAIN, HIGHWAY), (WEST, FIRST), (MAIN, FIRST), (EAST, FIRST), (WEST, SECOND), (MAIN, SECOND), (EAST, SECOND), (WEST, THIRD), (MAIN, THIRD), (EAST, THIRD)] {
        for (cx, cy, dx, dy) in [(x - 1, y, 0, 1), (x + 2, y, 0, 1), (x, y - 1, 1, 0), (x, y + 2, 1, 0)] {
            let road = |x: isize, y: isize| world.tile(x as usize, y as usize) == Road;
            if road(cx, cy) && road(cx + dx, cy + dy) {
                paint_rect(world, cx, cy, cx + dx, cy + dy, Crosswalk);
            }
        }
    }
}

/// The dirt: walks across the square, paths to front doors, the alleys behind the shops, and the
/// trails that go on where the streets stop.
fn lay_walks(world: &mut World) {
    let front = |world: &mut World, name: &str, to: isize| {
        if let Some((x, y)) = place_of(name) {
            paint_rect(world, x - 1, y + 1, x + 1, to, Path);
        }
    };
    // Shopfronts and the like come right up to the sidewalk.
    for (name, to, wide) in [
        ("Victorian Inn", FIRST - 3, 3),
        ("Library & Studio", FIRST - 3, 3),
        ("Water Tower", FIRST - 3, 4),
        ("Community Church", SECOND - 3, 3),
        ("Town Hall", SECOND - 3, 5),
    ] {
        if let Some((x, y)) = place_of(name) {
            paint_rect(world, x - wide, y + 1, x + wide - 1, to, Sidewalk);
        }
    }
    for name in ["Lurve Mansion", "Yellow Cottage", "Ranch House", "Baseball Field"] {
        front(world, name, THIRD - 3);
    }
    paint_rect(world, 145, 96, 151, THIRD - 3, Path);
    // The ranch house's drive, and the walk up from the street to the lot by the church.
    paint_rect(world, 132, 94, 133, THIRD - 3, Path);
    paint_rect(world, 80, SECOND - 4, 81, SECOND - 3, Path);

    // The square: in from each side, and round the bandstand.
    paint_rect(world, 119, FIRST + 4, 120, 67, Path);
    paint_rect(world, 119, 76, 120, SECOND - 3, Path);
    paint_rect(world, 113, 66, 126, 67, Path);
    paint_rect(world, 113, 78, 126, 79, Path);
    paint_rect(world, 113, 66, 114, 79, Path);
    paint_rect(world, 125, 66, 126, 79, Path);
    paint_rect(world, 104, 72, 112, 73, Path);
    paint_rect(world, 127, 72, 135, 73, Path);
    // The fountain's own bit of pavement, and the market ground.
    paint_rect(world, 105, 70, 111, 75, Sidewalk);
    paint_rect(world, 128, 69, 134, 76, Path);

    // Alleys behind the shops.
    paint_rect(world, 104, 48, 116, 49, Path);
    paint_rect(world, 123, 48, 135, 49, Path);
    // The community garden's paths and beds.
    paint_rect(world, 105, 88, 115, 100, Path);
    for (x0, x1) in [(106, 109), (111, 114)] {
        for y in [89, 92, 95] {
            for by in y..y + 2 {
                for bx in x0..=x1 {
                    lay_over(world, bx, by, Farmland);
                }
            }
        }
    }
    // A field on the edge of town.
    for y in 107..=119 {
        for x in 82..=99 {
            if world.tile(x, y) == Forest {
                lay_over(world, x as isize, y as isize, Plains);
            }
        }
    }
    paint_rect(world, 84, 108, 97, 114, Farmland);

    // Where the streets stop: past the trailer and on south to the edge of the map, east the same,
    // and a trail off into the trees to the west.
    paint_lane(world, Path, &[(69, 104), (67, 107), (66, 111), (62, 114), (60, 120), (64, 128), (60, 138), (60, 140)], 1.4);
    paint_walk(world, Path, &[(60, 110), (65, 110)]);
    paint_walk(world, Path, &[(59, 138), (59, 142)]);
    paint_lane(world, Path, &[(171, 103), (178, 104), (186, 101), (198, 102), (212, 103), (222, 103), (230, 103)], 1.4);
    paint_walk(world, Path, &[(228, 103), (233, 103)]);
    paint_lane(world, Path, &[(69, 60), (63, 62), (54, 61), (44, 64)], 1.1);
}

/// In front of the storage place: paved up to the sidewalk, for loading and unloading.
pub(super) fn storage_front(world: &mut World) {
    paved_front(world, storage::SHOP);
}

/// And the pet shop, with somewhere to wait outside and a tree for the dogs.
pub(super) fn pet_shop_front(world: &mut World) {
    paved_front(world, pets::SHOP);
    stand(world, Bench, &[(82, FIRST - 3)]);
    stand(world, StreetTree, &[(89, 53)]);
    stand(world, Bush, &[(89, 57)]);
}

/// The town's playground, across the road from the pet shop.
pub(super) fn playground(world: &mut World) {
    stand(world, Swings, &[(85, 66)]);
    stand(world, PicnicTable, &[(80, 67)]);
    stand(world, Bench, &[(83, 68), (87, 68)]);
}

/// The ambulance bay in front of the hospital, off the highway, and its front walk.
fn ambulance_bay(world: &mut World) {
    let Some((x, _)) = place_of(hospital::SHOP) else { return };
    paint_rect(world, x - 6, HIGHWAY - 2, x + 5, HIGHWAY - 1, Road);
    paint_rect(world, x - 6, HIGHWAY - 3, x + 5, HIGHWAY - 3, Sidewalk);
}

/// The hospital's front, with something green to look at while they wait.
pub(super) fn hospital_front(world: &mut World) {
    let Some((x, y)) = place_of(hospital::SHOP) else { return };
    ambulance_bay(world);
    stand(world, LampPost, &[(x - 7, HIGHWAY - 2), (x + 6, HIGHWAY - 2)]);
    stand(world, Bench, &[(x + 6, y - 1)]);
    stand(world, StreetTree, &[(x - 7, y - 3), (x + 7, y - 4)]);
    plant(world, FlowerBed, x - 6, y - 1, x - 6, y);
    plant(world, Hedge, x + 5, y - 5, x + 5, y - 3);
}

/// Takes up the playground there used to be by the inn, where the pet shop goes: unless somebody's built
/// something there.
pub(super) fn clear_the_playground(world: &mut World) -> bool {
    let Some((x, y)) = place_of(pets::SHOP) else { return false };
    let near = |s: &crate::world::CustomStructure| s.x.abs_diff(x as usize) < 9 && s.y.abs_diff(y as usize) < 7;
    if world.custom_structures.iter().any(near) {
        return false;
    }
    for y in 48..=57 {
        for x in 80..=89 {
            if !on_a_lot(x, y) && matches!(world.tile(x as usize, y as usize), Swings | PicnicTable | Bench | Hedge) {
                lay_over(world, x, y, Plains);
            }
        }
    }
    true
}

fn paved_front(world: &mut World, shop: &str) {
    let Some((x, y)) = place_of(shop) else { return };
    for ty in y + 1..FIRST {
        for tx in x - 4..=x + 3 {
            if ty < FIRST - 2 || (tx >= x - 3 && tx <= x + 2 && world.tile(tx as usize, ty as usize).is_decor()) {
                lay_over(world, tx, ty, Sidewalk);
            }
        }
    }
    stand(world, Planter, &[(x + 3, FIRST - 3)]);
    stand(world, LampPost, &[(x - 2, FIRST - 1)]);
}

/// Lays a tile whatever's there already.
fn lay_over(world: &mut World, x: isize, y: isize, kind: TileKind) {
    if road_can_go(world, x, y) {
        let i = y as usize * WORLD_W + x as usize;
        (world.tiles[i], world.resource_hp[i], world.fire[i]) = (kind, 0, 0);
    }
}

/// Is this on a lot that's for sale, or somebody's?
fn on_a_lot(x: isize, y: isize) -> bool {
    land::plots_in(Spot::TOWN).any(|p| {
        let (x0, y0, x1, y1) = p.rect();
        x >= x0 as isize && x <= x1 as isize && y >= y0 as isize && y <= y1 as isize
    })
}

/// Stands something on the grass, on a sidewalk or on a path, but never in the street, in a doorway or
/// on somebody's land.
fn stand(world: &mut World, kind: TileKind, spots: &[(isize, isize)]) {
    for &(x, y) in spots {
        let here = road_can_go(world, x, y).then(|| world.tile(x as usize, y as usize));
        if on_a_lot(x, y) || !matches!(here, Some(Plains | Forest | Sidewalk | Path | Wildflowers | Farmland)) {
            continue;
        }
        lay_over(world, x, y, kind);
        if kind.is_sprite_decor() {
            clear_trees_in_front(world, x, y);
        }
    }
}

/// Beds, hedges and fences: on grass only, so they leave gaps for the walks.
fn plant(world: &mut World, kind: TileKind, x0: isize, y0: isize, x1: isize, y1: isize) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !on_a_lot(x, y) {
                put_decor(world, x, y, kind);
            }
        }
    }
}

fn furnish_the_streets(world: &mut World) {
    // Trees and lamps by the kerb, turn and turn about, clear of the shop doors.
    let row = |world: &mut World, y: isize, trees: &[isize], lamps: &[isize]| {
        trees.iter().for_each(|&x| stand(world, StreetTree, &[(x, y)]));
        lamps.iter().for_each(|&x| stand(world, LampPost, &[(x, y)]));
    };
    row(world, FIRST - 1, &[75, 81, 87, 104, 110, 129, 151, 161], &[78, 90, 106, 114, 125, 133, 145, 153]);
    row(world, FIRST + 2, &[], &[79, 91, 108, 114, 125, 131, 147, 159]);
    row(world, SECOND - 1, &[74, 86, 97, 106, 111, 128, 133, 157, 165], &[78, 90, 108, 116, 123, 131, 141, 154, 162]);
    row(world, SECOND + 2, &[], &[79, 91, 109, 115, 123, 129, 135, 147, 159]);
    row(world, THIRD - 1, &[75, 87, 96, 106, 114, 125, 135, 143, 153, 158, 167], &[78, 90, 104, 110, 116, 123, 131, 141, 150, 165]);
    row(world, THIRD + 2, &[], &[79, 93, 107, 126, 141, 155]);
    // On the south side they're back behind the sidewalk, so as not to stand over the street.
    for (y, xs) in [(FIRST + 5, [76, 82, 88, 94, 144, 150, 156, 162]), (SECOND + 5, [71, 76, 88, 94, 144, 153, 159, 166]), (THIRD + 4, [72, 78, 102, 109, 144, 151, 158, 165])] {
        xs.iter().for_each(|&x| stand(world, StreetTree, &[(x, y)]));
    }
    let column = |world: &mut World, x: isize, trees: &[isize], lamps: &[isize]| {
        trees.iter().for_each(|&y| stand(world, StreetTree, &[(x, y)]));
        lamps.iter().for_each(|&y| stand(world, LampPost, &[(x, y)]));
    };
    for x in [WEST - 1, WEST + 2, EAST - 1, EAST + 2] {
        column(world, x, &[51, 66, 78, 91, 97], &[48, 55, 72, 94]);
    }
    for x in [MAIN - 1, MAIN + 2] {
        column(world, x, &[51, 91, 97], &[48, 55, 94]);
    }

    // Shopfronts.
    stand(world, Planter, &[(111, 58), (115, 58), (130, 58), (134, 58), (90, 57), (143, 57), (149, 57)]);
    stand(world, Bench, &[(116, 59), (135, 59), (148, 59), (95, 59)]);
    stand(world, Barrel, &[(104, 58), (105, 58), (123, 58), (124, 58)]);
    stand(world, BikeRack, &[(142, 57), (154, 98), (133, 80)]);
    // What there is on any corner.
    stand(world, StreetClock, &[(122, 59)]);
    stand(world, StreetSign, &[(117, 59), (103, 62), (136, 62), (103, 83), (136, 83), (117, 86), (98, 102), (141, 102), (117, 46), (72, 59), (168, 59)]);
    stand(world, Hydrant, &[(98, 59), (127, 62), (142, 86), (95, 83), (127, 102), (103, 47), (140, 83)]);
    stand(world, TrashCan, &[(117, 62), (122, 62), (112, 83), (127, 83), (127, 58), (99, 86), (147, 102)]);
    stand(world, WelcomeSign, &[(125, 47)]);

    // Along the highway.
    stand(world, Barrel, &[(97, 39), (98, 39), (134, 39)]);
    stand(world, Woodpile, &[(86, 39)]);
    stand(world, LampPost, &[(87, 42), (99, 42), (124, 42), (136, 42)]);
    stand(world, StreetTree, &[(102, 41), (121, 41), (138, 41)]);
    // Behind the shops.
    stand(world, StreetTree, &[(107, 50), (112, 50), (127, 50), (132, 50)]);
    stand(world, TrashCan, &[(109, 50), (129, 50)]);
    stand(world, Barrel, &[(104, 50), (105, 50), (124, 50)]);
    stand(world, Woodpile, &[(115, 50), (134, 50)]);
    plant(world, Hedge, 104, 47, 116, 47);
    plant(world, Hedge, 127, 47, 135, 47);
}

fn furnish_the_square(world: &mut World) {
    // Hedges round it, open where the walks come in and at the corners.
    for y in [FIRST + 4, SECOND - 3] {
        plant(world, Hedge, 106, y, 117, y);
        plant(world, Hedge, 122, y, 133, y);
    }
    for x in [104, 135] {
        plant(world, Hedge, x, 66, x, 69);
        plant(world, Hedge, x, 76, x, 79);
    }
    // The fountain, with benches looking at it.
    stand(world, Fountain, &[(108, 73)]);
    stand(world, Bench, &[(106, 70), (110, 70), (106, 76), (110, 76)]);
    stand(world, Planter, &[(105, 71), (111, 71), (105, 74), (111, 74)]);
    // Market day.
    stand(world, MarketStall, &[(129, 70), (133, 70), (131, 76)]);
    stand(world, Barrel, &[(135, 75), (128, 76)]);
    stand(world, PicnicTable, &[(133, 78), (129, 79)]);
    // Lawns: a bed in the middle of each, trees and shrubs in the corners.
    plant(world, FlowerBed, 107, 67, 110, 68);
    plant(world, FlowerBed, 129, 66, 132, 67);
    plant(world, FlowerBed, 107, 78, 110, 79);
    plant(world, FlowerBed, 116, 65, 117, 65);
    plant(world, FlowerBed, 122, 65, 123, 65);
    stand(world, StreetTree, &[(105, 65), (112, 66), (127, 66), (134, 66)]);
    stand(world, Bush, &[(116, 80), (123, 80), (112, 70), (112, 76), (127, 70), (127, 75)]);
    stand(world, LampPost, &[(118, 66), (121, 66), (118, 80), (121, 80), (112, 71), (127, 71), (112, 74), (127, 74)]);
    stand(world, Bench, &[(115, 80), (124, 80), (115, 69), (124, 69)]);
}

fn furnish_the_yards(world: &mut World) {
    // A row of trees along by the highway, and a few behind the buildings.
    for x in [83, 87, 91, 95, 144, 148, 152, 156] {
        stand(world, StreetTree, &[(x, 48)]);
    }
    stand(world, StreetTree, &[(151, 52), (144, 68), (149, 69)]);
    stand(world, PicnicTable, &[(147, 70)]);
    // The pet shop, and a little playground over the road.
    pet_shop_front(world);
    playground(world);
    // The inn's and the library's gardens.
    plant(world, FlowerBed, 97, 55, 97, 57);
    plant(world, FlowerBed, 150, 55, 151, 57);
    stand(world, Bush, &[(142, 53), (97, 53)]);
    storage_front(world);
    hospital_front(world);

    // The churchyard.
    plant(world, PicketFence, 88, 74, 88, 81);
    plant(world, PicketFence, 97, 74, 97, 81);
    plant(world, Hedge, 89, 81, 90, 81);
    plant(world, Hedge, 96, 81, 96, 81);
    plant(world, FlowerBed, 89, 79, 89, 80);
    plant(world, FlowerBed, 96, 79, 96, 80);
    // The Town Hall's lawn: flags, beds and hedges.
    stand(world, Flagpole, &[(142, 81), (151, 81)]);
    plant(world, FlowerBed, 151, 77, 152, 79);
    plant(world, Hedge, 153, 74, 153, 81);
    plant(world, Hedge, 142, 71, 153, 71);
    stand(world, Bench, &[(151, 75)]);

    // The Lurve Mansion: a clipped hedge round its grounds, lamps at the gate, beds by the steps.
    plant(world, Hedge, 73, 100, 89, 100);
    plant(world, Hedge, 73, 89, 73, 99);
    plant(world, Hedge, 89, 93, 89, 99);
    plant(world, FlowerBed, 76, 97, 79, 98);
    plant(world, FlowerBed, 85, 97, 87, 98);
    stand(world, LampPost, &[(80, 99), (84, 99)]);
    stand(world, Mailbox, &[(84, 102)]);
    // The cottage: a picket-fenced front yard.
    yard_fence(world, 90, 97, 92, 100);
    plant(world, FlowerBed, 91, 98, 91, 99);
    plant(world, FlowerBed, 95, 98, 96, 99);
    stand(world, Mailbox, &[(94, 102)]);
    // The ranch house: a lawn, shrubs by the door and firewood by the drive.
    yard_fence(world, 123, 135, 91, 100);
    stand(world, Bush, &[(125, 98), (131, 98), (124, 95)]);
    stand(world, Woodpile, &[(134, 94)]);
    stand(world, StreetTree, &[(124, 92)]);
    stand(world, Mailbox, &[(129, 102)]);
    // The community garden: fenced, with a scarecrow in the beans.
    for (x0, y0, x1, y1) in [(104, 88, 104, 100), (116, 88, 116, 100)] {
        plant(world, PicketFence, x0, y0, x1, y1);
    }
    stand(world, Scarecrow, &[(113, 92)]);
    stand(world, Barrel, &[(105, 88)]);
    stand(world, Bench, &[(107, 98), (113, 98)]);
    // The school: its flag, and swings and tables in the playground.
    stand(world, Flagpole, &[(143, 99)]);
    stand(world, Swings, &[(154, 92)]);
    stand(world, PicnicTable, &[(155, 95), (143, 96)]);
    plant(world, PicketFence, 142, 88, 157, 88);
    plant(world, PicketFence, 157, 88, 157, 100);
    plant(world, Hedge, 152, 100, 156, 100);
    // The ball field.
    stand(world, Bench, &[(159, 99), (165, 99)]);
    plant(world, Hedge, 158, 100, 168, 100);

    // The old trailer: a woodpile, a rusty barrel and a boulder.
    stand(world, Woodpile, &[(57, 108)]);
    stand(world, Barrel, &[(66, 108)]);
    stand(world, Boulder, &[(58, 112)]);
    // South of Third Street: an orchard, and the field with its fence and scarecrow.
    for y in [109, 112, 115] {
        for x in (105..=133).step_by(4) {
            stand(world, StreetTree, &[(x + (y % 2) * 2, y)]);
        }
    }
    plant(world, PicketFence, 83, 107, 98, 107);
    plant(world, PicketFence, 83, 107, 83, 115);
    plant(world, PicketFence, 98, 107, 98, 115);
    plant(world, PicketFence, 83, 115, 98, 115);
    stand(world, Scarecrow, &[(91, 111)]);
}

/// Does a building's ground go under this one's?
fn overlap(a: (usize, usize, u8), b: (usize, usize, u8)) -> bool {
    let (Some(a), Some(b)) = (custom_structure_tile_rect(a.0, a.1, a.2), custom_structure_tile_rect(b.0, b.1, b.2)) else { return false };
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}

/// Lays out again a town that was saved when its buildings stood about on a meadow with trails between
/// them. Everything in it is kept, and everyone who was in a building's still in it. (If anything's
/// been moved since, it's somebody's own town now, and it's left as it is.)
pub(crate) fn lay_out_afresh(world: &mut World) {
    let (vx, vy) = SQUARE;
    let mut moves: Vec<(u32, (usize, usize), (usize, usize))> = Vec::new();
    for (name, dx, dy) in BEFORE {
        let was = ((vx + dx) as usize, (vy + dy) as usize);
        let Some(cs) = world.custom_structures.iter().find(|s| s.name == name && (s.x, s.y) == was) else { return };
        let Some((x, y)) = place_of(name) else { return };
        moves.push((cs.id, was, (x as usize, y as usize)));
    }
    let going = |id: u32| moves.iter().find(|m| m.0 == id);

    // The ground: back to the meadow it was cleared to, but for what isn't the town's doing.
    let laid = |t: TileKind| matches!(t, Plains | Forest | Farmland) || t.is_paved() || t.is_decor();
    let before = world.tiles.clone();
    for i in 0..world.tiles.len() {
        if world.tiles[i].is_paved() || world.tiles[i] == Farmland || world.tiles[i].is_decor() {
            (world.tiles[i], world.resource_hp[i]) = (Plains, 0);
        }
    }
    let charges = world.resource_hp.clone();
    clear_town_meadow(world, vx, vy);
    for (i, &t) in before.iter().enumerate() {
        if !laid(t) {
            (world.tiles[i], world.resource_hp[i]) = (t, charges[i]);
        }
    }

    // The buildings, to where they go now.
    for cs in &mut world.custom_structures {
        if let Some(&(_, _, to)) = moves.iter().find(|m| m.0 == cs.id) {
            (cs.x, cs.y) = to;
        }
    }
    // Anything anybody's put up since makes way, if it's where one of them goes.
    let towns: Vec<(usize, usize, u8)> = world.custom_structures.iter().filter(|s| going(s.id).is_some()).map(|s| (s.x, s.y, s.footprint)).collect();
    let others: Vec<(u32, usize, usize, u8)> = world
        .custom_structures
        .iter()
        .filter(|s| going(s.id).is_none() && land::plan_of(s).is_none())
        .map(|s| (s.id, s.x, s.y, s.footprint))
        .collect();
    let mut aside = Vec::new();
    for (id, x, y, fp) in others {
        if towns.iter().any(|&t| overlap(t, (x, y, fp))) {
            if let Some(to) = world.find_nearest_ground_rect(x, y, fp, Some(id), 40) {
                if let Some(cs) = world.custom_structures.iter_mut().find(|s| s.id == id) {
                    (cs.x, cs.y) = to;
                }
                aside.push((id, (x, y), to));
            }
        }
    }
    moves.extend(aside);

    // And what and who's inside with them.
    let moved = |at: (usize, usize)| moves.iter().find(|m| m.1 == at).map(|m| m.2);
    for u in &mut world.units {
        if let Some(to) = u.inside_home.and_then(moved) {
            u.inside_home = Some(to);
            (u.x, u.y) = (to.0 as f32 + 0.5, to.1 as f32 + 0.5);
            (u.target_x, u.target_y) = (u.x, u.y);
        }
    }
    for it in &mut world.world_items {
        if let Some((hx, hy, rx, ry)) = it.inside_home {
            if let Some((x, y)) = moved((hx, hy)) {
                it.inside_home = Some((x, y, rx, ry));
                (it.x, it.y) = (x as f32 + 0.5, y as f32 + 0.5);
            }
        }
    }
    // (Whatever was going on in a room is over in a moment.)
    world.world_fx.clear();

    lay_out(world);

    // Nobody out of doors is left standing in a wall, nor anything lying under one.
    for i in 0..world.units.len() {
        let u = &world.units[i];
        if u.inside_home.is_some() {
            continue;
        }
        let at = (u.x.max(0.0) as usize, u.y.max(0.0) as usize);
        let to = travel::footing(world, at);
        if to != at {
            let u = &mut world.units[i];
            (u.x, u.y) = (to.0 as f32 + 0.5, to.1 as f32 + 0.5);
            (u.target_x, u.target_y) = (u.x, u.y);
        }
    }
    for i in 0..world.world_items.len() {
        let it = &world.world_items[i];
        if it.inside_home.is_none() {
            let at = (it.x.max(0.0) as usize, it.y.max(0.0) as usize);
            let to = travel::footing(world, at);
            if to != at {
                (world.world_items[i].x, world.world_items[i].y) = (to.0 as f32 + 0.5, to.1 as f32 + 0.5);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Race, Traits, WorldGenConfig};

    fn town(seed: u64) -> World {
        World::generate_for_world_id("norcal-town", seed)
    }

    /// Every tile somebody can get to from the bandstand without leaving the streets, sidewalks and paths.
    fn by_the_streets(world: &World) -> Vec<bool> {
        let solid = world.solid();
        let ok = |x: usize, y: usize| world.tile(x, y).is_paved() && !solid.on(x, y);
        let start = (120, 78);
        assert!(ok(start.0, start.1));
        let mut seen = vec![false; WORLD_W * WORLD_H];
        seen[start.1 * WORLD_W + start.0] = true;
        let mut left = vec![start];
        while let Some((x, y)) = left.pop() {
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if nx < WORLD_W && ny < WORLD_H && !seen[ny * WORLD_W + nx] && ok(nx, ny) {
                    seen[ny * WORLD_W + nx] = true;
                    left.push((nx, ny));
                }
            }
        }
        seen
    }

    #[test]
    fn every_door_and_every_way_out_of_town_is_on_a_street() {
        for seed in [7, 224223, 99] {
            let w = town(seed);
            let got = by_the_streets(&w);
            for cs in &w.custom_structures {
                let at = (cs.y + 1) * WORLD_W + cs.x;
                assert!(got[at], "seed {seed}: no way to the door of the {} by street", cs.name);
            }
            for (edge, along, _, _) in ways::ways_from(Spot::TOWN) {
                let (x, y) = ways::crossing(edge, along);
                assert!(got[y * WORLD_W + x], "seed {seed}: the way out {} at {along} isn't joined up", edge.word());
            }
        }
    }

    #[test]
    fn nothing_is_put_on_anybodys_land() {
        let w = town(7);
        for p in land::plots_in(Spot::TOWN) {
            let (x0, y0, x1, y1) = p.rect();
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let t = w.tile(x, y);
                    assert!(matches!(t, Plains | Forest | Wildflowers | Boulder | Bush), "{t:?} at {x} {y}, on {}", p.address());
                }
            }
        }
    }

    /// A town from before there were streets: its buildings where they were, and trails for streets.
    fn as_it_was(seed: u64) -> World {
        let mut w = World::generate_empty_with_config(seed, &WorldGenConfig::classic());
        for (name, dx, dy) in BEFORE {
            let cs = w.custom_structures.iter_mut().find(|s| s.name == name).unwrap();
            let from = (cs.x, cs.y);
            (cs.x, cs.y) = ((SQUARE.0 + dx) as usize, (SQUARE.1 + dy) as usize);
            let to = (cs.x, cs.y);
            for it in &mut w.world_items {
                if let Some((x, y, rx, ry)) = it.inside_home {
                    if (x, y) == from {
                        it.inside_home = Some((to.0 + 1000, to.1, rx, ry));
                    }
                }
            }
        }
        for it in &mut w.world_items {
            if let Some((x, y, rx, ry)) = it.inside_home {
                it.inside_home = Some((x - 1000, y, rx, ry));
            }
        }
        for t in &mut w.tiles {
            if t.is_paved() || t.is_decor() {
                *t = Plains;
            }
        }
        paint_rect(&mut w, 104, 66, 136, 67, Path);
        w
    }

    #[test]
    fn a_saved_town_gets_its_streets_and_loses_nobody() {
        let mut w = as_it_was(224223);
        let bank = (144, 63);
        assert!(w.custom_structures.iter().any(|s| s.name == "Pioneer Bank" && (s.x, s.y) == bank));
        let stocked: Vec<(String, String)> = in_rooms(&w);
        let teller = w.spawn_unit(Race::Human, 144.5, 63.5, Traits(0)).unwrap();
        let walker = w.spawn_unit(Race::Human, 107.5, 54.5, Traits(0)).unwrap();
        w.units.iter_mut().find(|u| u.id == teller).unwrap().inside_home = Some(bank);
        // Somebody's statue, just where the coffee house is going, and a pond that's nobody's doing.
        let art = "8x8|#1a1c24,#ffffff,#8b5a2b|symx:0*4/01*3/0133/0133/0122/0122/0011/0*4".to_string();
        let statue = w.place_custom_structure("Rowan".into(), "Statue of Rowan".into(), 113, 55, 2, art, Vec::new(), 0, "none".into(), None).unwrap();
        w.tiles[70 * WORLD_W + 159] = ShallowWater;

        lay_out_afresh(&mut w);

        let fresh = town(224223);
        for cs in &fresh.custom_structures {
            let ours = w.custom_structures.iter().find(|s| s.name == cs.name).unwrap();
            assert_eq!((ours.x, ours.y), (cs.x, cs.y), "{}", cs.name);
        }
        assert_eq!(in_rooms(&w), stocked, "everything's still in the room it was in");
        let teller = w.units.iter().find(|u| u.id == teller).unwrap();
        assert_eq!(teller.inside_home, Some((132, 56)));
        let walker = w.units.iter().find(|u| u.id == walker).unwrap();
        assert!(!w.solid().on(walker.x as usize, walker.y as usize), "somebody's in a wall");
        let statue = w.custom_structures.iter().find(|s| s.id == statue).unwrap();
        let at = (statue.x, statue.y, statue.footprint);
        for cs in w.custom_structures.iter().filter(|s| s.id != statue.id) {
            assert!(!overlap(at, (cs.x, cs.y, cs.footprint)), "the statue's under the {}", cs.name);
        }
        assert_eq!(w.tile(159, 70), ShallowWater);
        let streets = |w: &World| w.tiles.iter().filter(|t| t.is_road()).count();
        assert_eq!(streets(&w), streets(&fresh));
        let got = by_the_streets(&w);
        for cs in w.custom_structures.iter().filter(|s| place_of(&s.name).is_some()) {
            assert!(got[(cs.y + 1) * WORLD_W + cs.x], "{}", cs.name);
        }
        // Once is enough.
        let (tiles, homes) = (w.tiles.clone(), w.custom_structures.iter().map(|s| (s.x, s.y)).collect::<Vec<_>>());
        lay_out_afresh(&mut w);
        assert_eq!((tiles, homes), (w.tiles.clone(), w.custom_structures.iter().map(|s| (s.x, s.y)).collect::<Vec<_>>()));
    }

    #[test]
    fn a_town_thats_been_moved_about_is_left_alone() {
        let mut w = as_it_was(7);
        w.custom_structures.iter_mut().find(|s| s.name == "Town Hall").unwrap().x += 3;
        let tiles = w.tiles.clone();
        lay_out_afresh(&mut w);
        assert_eq!(tiles, w.tiles);
    }

    /// What's in which building.
    fn in_rooms(w: &World) -> Vec<(String, String)> {
        w.world_items
            .iter()
            .filter_map(|it| {
                let (x, y, ..) = it.inside_home?;
                let home = w.custom_structures.iter().find(|s| (s.x, s.y) == (x, y))?;
                Some((it.item.name.clone(), home.name.clone()))
            })
            .collect()
    }
}
