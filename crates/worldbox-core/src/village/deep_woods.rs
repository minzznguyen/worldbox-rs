//! The Nephilim Forest: four areas of old-growth redwoods packed trunk to trunk from edge to edge
//! of the map, broken only by the trails and a few small glades. The Nephilim walk here too (the
//! game draws them): they stand taller than the trees, so their heads and shoulders show over the
//! crowns. All but the first of the four, Summit Pass, has them in it: that's where it's entered, and
//! there's nothing to be seen of them there but tracks.
//!
//! There is one way in: the highway east from East Highway, which gives out in Summit Pass. The
//! four are joined to each other by trails, and to nothing else ([`shut`] is what closes the rest).

use super::ways::Spot;
use crate::world::{fbm, TileKind, World, WORLD_H, WORLD_W};

pub const FOREST_NAME: &str = "Nephilim Forest";

/// The area worlds that make up the forest.
pub const FOREST_SLUGS: [&str; 4] = ["quarry-hill", "silver-creek", "summit-pass", "high-pass"];

/// Where you come in: from the first of these to the second.
const GATE: (&str, &str) = ("east-highway", "summit-pass");
pub const FIRST: &str = GATE.1;

/// Is this area part of the forest?
pub fn in_forest(spot: Spot) -> bool {
    spot.slug().map_or(false, |s| FOREST_SLUGS.contains(&s))
}

/// Is there no way between these two neighbours, because one is in the forest and the other isn't?
pub fn shut(a: Spot, b: Spot) -> bool {
    let gate = |x: Spot, y: Spot| x.slug() == Some(GATE.0) && y.slug() == Some(GATE.1);
    in_forest(a) != in_forest(b) && !gate(a, b) && !gate(b, a)
}

/// A glade: centre and half-size, in tiles.
pub type Glade = (f32, f32, f32, f32);

/// The glades of an area of the forest, the same five turned about so no two areas match. The
/// first is the big one, by the middle of the map. They are deeper than they look: the crowns on
/// a glade's south side hide its last few rows.
pub fn glades(slug: &str) -> [Glade; 5] {
    let (flip_x, flip_y) = match slug {
        "quarry-hill" => (false, true),
        "silver-creek" => (true, true),
        "summit-pass" => (true, false),
        _ => (false, false),
    };
    GLADES.map(|(x, y, rx, ry)| {
        (
            if flip_x { WORLD_W as f32 - x } else { x },
            if flip_y { WORLD_H as f32 - y } else { y },
            rx,
            ry,
        )
    })
}

const GLADES: [Glade; 5] = [
    (104.0, 78.0, 13.0, 9.0),
    (44.0, 104.0, 10.0, 7.0),
    (196.0, 96.0, 11.0, 7.5),
    (58.0, 22.0, 9.0, 6.5),
    (190.0, 22.0, 10.0, 6.5),
];

/// How far a spot is from the middle of the nearest glade: 1 at its ragged edge.
pub fn glade_depth(glades: &[Glade], x: f32, y: f32) -> f32 {
    glades
        .iter()
        .map(|&(cx, cy, rx, ry)| {
            let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
            let a = dy.atan2(dx);
            let wobble = 1.0 + 0.10 * (3.0 * a + cx).sin() + 0.06 * (5.0 * a + cy).sin();
            (dx * dx + dy * dy).sqrt() / wobble
        })
        .fold(f32::MAX, f32::min)
}

/// Is this world a part of the forest? It goes by the ring of great stones in the big glade.
pub fn is_deep_woods(world: &World) -> bool {
    world.custom_structures.is_empty()
        && FOREST_SLUGS.iter().any(|slug| the_stones(glades(slug)[0]).filter(|&(x, y)| world.tile(x, y) == TileKind::Boulder).count() >= 6)
}

/// Where the great stones stand in a glade.
fn the_stones((cx, cy, _, _): Glade) -> impl Iterator<Item = (usize, usize)> {
    (0..9).map(move |i| {
        let a = i as f32 / 9.0 * std::f32::consts::TAU + 0.35;
        ((cx + a.cos() * 7.0) as usize, (cy - 1.5 + a.sin() * 4.0) as usize)
    })
}

/// Fills the land with redwoods, leaving the ways through and the glades open.
pub fn grow_deep_woods(world: &mut World, slug: &str) {
    let glades = glades(slug);
    let seed = world.seed;
    let before = world.tiles.clone();
    let at = |x: isize, y: isize| -> Option<TileKind> {
        (x >= 0 && y >= 0 && x < WORLD_W as isize && y < WORLD_H as isize)
            .then(|| before[y as usize * WORLD_W + x as usize])
    };
    // No trunk on or beside a way, nor just south of one, where its crown would hide it.
    let by_a_way = |x: isize, y: isize| -> bool {
        (y - 5..=y + 1).any(|ny| {
            (x - 1..=x + 1).any(|nx| match at(nx, ny) {
                Some(TileKind::Road) => true,
                Some(TileKind::Path) => ny >= y - 3,
                _ => false,
            })
        })
    };
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let idx = y * WORLD_W + x;
            let t = before[idx];
            if matches!(t, TileKind::Road | TileKind::Path) || !t.is_land_walkable() && !t.is_decor() {
                continue;
            }
            let d = glade_depth(&glades, x as f32 + 0.5, y as f32 + 0.5);
            let new = if by_a_way(x as isize, y as isize) {
                TileKind::Plains
            } else if d >= 1.0 {
                TileKind::Forest
            } else if d < 0.8 && fbm(x as f32 * 0.35, y as f32 * 0.35, seed ^ 0xFE_12) > 0.66 {
                TileKind::Wildflowers
            } else {
                TileKind::Plains
            };
            world.tiles[idx] = new;
            world.resource_hp[idx] = new.initial_resource_charges();
        }
    }
    // A ring of great stones in the big glade, where the giants gather.
    for (x, y) in the_stones(glades[0]) {
        let idx = y * WORLD_W + x;
        if matches!(world.tiles[idx], TileKind::Plains | TileKind::Wildflowers) {
            world.tiles[idx] = TileKind::Boulder;
            world.resource_hp[idx] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;

    #[test]
    fn the_forest_is_nearly_all_redwoods_with_the_ways_and_glades_open() {
        for (slug, seed) in FOREST_SLUGS.into_iter().zip([7u64, 4242, 31337, 99]) {
            let spot = Spot::from_slug(slug).expect("an area");
            let w = World::generate_area(seed, spot);
            let woods = w.tiles.iter().filter(|&&t| t == TileKind::Forest).count();
            assert!(woods * 10 > WORLD_W * WORLD_H * 8, "seed {seed}: only {woods} tiles of forest");
            assert!(w.tiles.iter().any(|&t| t == TileKind::Boulder), "the ring of stones");
            for (cx, cy, _, _) in glades(slug) {
                assert_ne!(w.tile(cx as usize, cy as usize), TileKind::Forest, "the glade at {cx},{cy}");
            }
            for y in 0..WORLD_H - 1 {
                for x in 0..WORLD_W {
                    if w.tile(x, y) == TileKind::Road {
                        assert_ne!(w.tile(x, y + 1), TileKind::Forest, "a tree on the highway's edge");
                    }
                }
            }
            // Trees right along the edges but where a way crosses: nothing looks like a way out.
            let bare = (0..WORLD_W).filter(|&x| w.tile(x, 0) == TileKind::Road || w.tile(x, 0) == TileKind::Path);
            let north = crate::village::ways_from(spot).iter().filter(|w| w.0 == crate::village::Edge::North).count();
            assert_eq!(bare.count(), north * 2, "{slug}: trails off the north edge");
        }
    }

    #[test]
    fn the_only_way_into_the_forest_is_from_east_highway() {
        let ways_in: Vec<_> =
            crate::village::links().into_iter().filter(|l| in_forest(l.a) != in_forest(l.b)).collect();
        assert_eq!(ways_in.len(), 1, "{ways_in:?}");
        assert_eq!((ways_in[0].a.name(), ways_in[0].b.name()), ("East Highway", "Summit Pass"));
        // And every part of it can be walked to from there.
        let inside = crate::village::links().into_iter().filter(|l| in_forest(l.a) && in_forest(l.b)).count();
        assert_eq!(inside, 4, "the four are joined in a ring");
    }
}
