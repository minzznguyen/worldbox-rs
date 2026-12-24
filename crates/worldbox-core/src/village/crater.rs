//! The great crater in Dry Gulch: a funnel a little over fifty tiles across, sunk into the open
//! country in the south-east of the world. Its terraced walls fall to a shaft that goes straight
//! down to the centre of the earth, whose molten core glows far below; up out of that shaft the
//! ancient Nephilim crawl (the game draws them).
//!
//! The ground here only says what is where (rim, floor, pit), so walking and the map are right;
//! the game paints the crater itself as one picture over it from [`crater_depth`].

use crate::world::{TileKind, World, WORLD_H, WORLD_W};

/// The area world the crater is in.
pub const CRATER_AREA_SLUG: &str = "dry-gulch";

/// Centre of the crater (tiles) and its radius to the crest of the rim.
pub const CRATER_X: f32 = 176.0;
pub const CRATER_Y: f32 = 106.0;
pub const CRATER_R: f32 = 26.0;

/// Where the ground gives way to the shaft, in [`crater_depth`] terms.
pub const PIT_EDGE: f32 = 0.4;
/// The ledge round the mouth of the shaft, where the Nephilim come up.
pub const FLOOR_EDGE: f32 = 0.46;
pub const RIM_CREST: f32 = 1.0;
/// How far out the rim and the thrown-out rock reach.
pub const RIM_OUTER: f32 = 1.12;
pub const EJECTA_OUTER: f32 = 1.45;

/// How far a spot (tiles, fractional) is from the crater's centre, as a share of its radius:
/// 0 at the middle, 1 on the crest of the rim. The rim is not a perfect circle; it bulges and
/// dips a little, the same way for everyone.
pub fn crater_depth(x: f32, y: f32) -> f32 {
    let (dx, dy) = (x - CRATER_X, y - CRATER_Y);
    let a = dy.atan2(dx);
    let wobble = 1.0 + 0.055 * (3.0 * a + 0.7).sin() + 0.035 * (5.0 * a + 2.1).sin() + 0.02 * (11.0 * a).sin();
    (dx * dx + dy * dy).sqrt() / (CRATER_R * wobble)
}

/// The tile a spot of the crater is, if it's in the crater at all.
pub fn crater_tile(d: f32) -> Option<TileKind> {
    if d < PIT_EDGE {
        Some(TileKind::Abyss)
    } else if d < RIM_CREST - 0.06 {
        Some(TileKind::CraterFloor)
    } else if d < RIM_OUTER {
        Some(TileKind::CraterRim)
    } else {
        None
    }
}

/// Digs the crater: pit, floor and walls, rim; clears trees and decor off it and off the rock
/// thrown out round it (and redwoods just south of it, whose crowns would hide the rim), and
/// leaves a few boulders on the thrown-out rock.
pub fn dig_crater(world: &mut World) {
    let reach = (CRATER_R * EJECTA_OUTER * 1.12) as isize + 2;
    let (cx, cy) = (CRATER_X as isize, CRATER_Y as isize);
    for y in (cy - reach).max(1)..(cy + reach + 6).min(WORLD_H as isize - 1) {
        for x in (cx - reach).max(1)..(cx + reach).min(WORLD_W as isize - 1) {
            let idx = y as usize * WORLD_W + x as usize;
            let d = crater_depth(x as f32 + 0.5, y as f32 + 0.5);
            let t = world.tiles[idx];
            if matches!(t, TileKind::Road | TileKind::Path) {
                continue;
            }
            if let Some(kind) = crater_tile(d) {
                world.tiles[idx] = kind;
                world.resource_hp[idx] = 0;
                world.fire[idx] = 0;
                continue;
            }
            let clear = d < EJECTA_OUTER * 0.92
                || (t == TileKind::Forest && crater_depth(x as f32 + 0.5, y as f32 - 5.0) < RIM_OUTER);
            if clear && (t == TileKind::Forest || t.is_decor()) {
                world.tiles[idx] = TileKind::Plains;
                world.resource_hp[idx] = 0;
            }
        }
    }
    // Boulders flung out onto the grass round the rim.
    let mut placed = 0;
    let mut h: u32 = 0x9E37_79B9;
    for i in 0..400u32 {
        h = (h ^ i.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35);
        h ^= h >> 15;
        let a = (h % 6283) as f32 / 1000.0;
        let r = CRATER_R * (RIM_OUTER + 0.04 + ((h >> 13) % 1000) as f32 / 1000.0 * 0.3);
        let (x, y) = ((CRATER_X + a.cos() * r) as usize, (CRATER_Y + a.sin() * r) as usize);
        if x < 2 || y < 2 || x >= WORLD_W - 2 || y >= WORLD_H - 2 {
            continue;
        }
        let idx = y * WORLD_W + x;
        if world.tiles[idx] == TileKind::Plains {
            world.tiles[idx] = TileKind::Boulder;
            placed += 1;
            if placed >= 14 {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;

    #[test]
    fn dry_gulch_has_the_crater_and_its_trails_still_reach_the_middle() {
        let spot = Spot::all().into_iter().find(|s| s.slug() == Some(CRATER_AREA_SLUG)).expect("Dry Gulch");
        let world = World::generate_area(4242, spot);
        let count = |k: TileKind| world.tiles.iter().filter(|&&t| t == k).count();
        assert!(count(TileKind::Abyss) > 250, "a shaft");
        assert!(count(TileKind::CraterFloor) > 1000, "a floor");
        assert!(count(TileKind::CraterRim) > 100, "a rim");
        // The trails in from the west and north aren't cut by it.
        assert!(count(TileKind::Path) > 150, "trails");
        let (cx, cy) = (CRATER_X as usize, CRATER_Y as usize);
        assert_eq!(world.tile(cx, cy), TileKind::Abyss);
        assert!(!TileKind::Abyss.is_walkable());
        assert!(TileKind::CraterFloor.is_walkable() && TileKind::CraterRim.is_walkable());
        // No redwood stands in the crater.
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                if crater_depth(x as f32 + 0.5, y as f32 + 0.5) < RIM_OUTER {
                    assert_ne!(world.tile(x, y), TileKind::Forest, "tree at {x},{y}");
                }
            }
        }
        // Other areas don't get one.
        let other = Spot::all().into_iter().find(|s| s.slug() == Some("cattle-ranch")).unwrap();
        let w2 = World::generate_area(4242, other);
        assert!(!w2.tiles.iter().any(|&t| t == TileKind::Abyss));
    }

    #[test]
    fn the_crater_stays_on_the_map() {
        let reach = CRATER_R * 1.1 * EJECTA_OUTER;
        assert!(CRATER_X - reach > 0.0 && CRATER_X + reach < WORLD_W as f32);
        assert!(CRATER_Y - CRATER_R * 1.2 > 0.0 && CRATER_Y + CRATER_R * 1.2 < WORLD_H as f32);
    }
}
