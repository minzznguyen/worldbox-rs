//! High-resolution `80x50`-tile (`1280x800` px at `16 px/tile`) 5-room interiors for all
//! 16 Classic Village buildings (plus the legacy Boatwright Shop fallback).
//!
//! Each interior is literally half the `160x100` outdoor world map at matching `1:1` pixel
//! density (64x more pixels than the old `160x100` single rooms!). Collision queries use
//! `village_interior_plane` which caches the compact `80x50` (`4,000`-cell) `PlaneGrid` via
//! `OnceLock` with zero RGBA pixel allocation.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::world::PlaneGrid;

mod canvas;
mod furniture;
mod rooms_civic;
mod rooms_downtown;
mod rooms_homes;

pub use canvas::{INTERIOR_H, INTERIOR_PX_PER_TILE, INTERIOR_TILES_H, INTERIOR_TILES_W, INTERIOR_W};

fn build_by_key(key: &str, render_pixels: bool) -> Option<canvas::HiResRoom> {
    let room = match key {
        "redwood coffee" | "village cafe" | "cafe" => rooms_downtown::build_redwood_coffee(render_pixels),
        "general store" => rooms_downtown::build_general_store(render_pixels),
        "loggers bar" | "bar" => rooms_downtown::build_loggers_bar(render_pixels),
        "antique shop" | "antiques" => rooms_downtown::build_antique_shop(render_pixels),
        "car dealership" | "dealership" => rooms_downtown::build_car_dealership(render_pixels),
        "gun shop" | "gun store" | "gunsmith" => rooms_downtown::build_gun_shop(render_pixels),
        "pioneer bank" | "bank" => rooms_civic::build_pioneer_bank(render_pixels),
        "library & studio" | "library" => rooms_civic::build_library_studio(render_pixels),
        "victorian inn" | "village inn" | "inn" => rooms_civic::build_victorian_inn(render_pixels),
        "town hall" | "city hall" => rooms_civic::build_town_hall(render_pixels),
        "elementary school" | "school" => rooms_civic::build_school(render_pixels),
        "community church" | "church" => rooms_civic::build_church(render_pixels),
        "water tower" => rooms_civic::build_water_tower(render_pixels),
        "town park" | "park" => rooms_civic::build_town_park(render_pixels),
        "baseball field" | "ball field" => rooms_civic::build_baseball_field(render_pixels),
        "lurve mansion" | "mansion" => rooms_homes::build_lurve_mansion(render_pixels),
        "craftsman house" => rooms_homes::build_craftsman_house(render_pixels),
        "yellow cottage" => rooms_homes::build_yellow_cottage(render_pixels),
        "ranch house" => rooms_homes::build_ranch_house(render_pixels),
        "old trailer" => rooms_homes::build_old_trailer(render_pixels),
        "boatwright shop" => rooms_homes::build_boatwright_shop(render_pixels),
        _ => return None,
    };
    Some(room)
}

fn canonical_key(name: &str) -> &'static str {
    let low = name.trim().to_ascii_lowercase();
    match low.as_str() {
        "redwood coffee" | "village cafe" | "cafe" => "redwood coffee",
        "general store" => "general store",
        "loggers bar" | "bar" => "loggers bar",
        "antique shop" | "antiques" => "antique shop",
        "car dealership" | "dealership" => "car dealership",
        "gun shop" | "gun store" | "gunsmith" => "gun shop",
        "pioneer bank" | "bank" => "pioneer bank",
        "library & studio" | "library" => "library & studio",
        "victorian inn" | "village inn" | "inn" => "victorian inn",
        "town hall" | "city hall" => "town hall",
        "elementary school" | "school" => "elementary school",
        "community church" | "church" => "community church",
        "water tower" => "water tower",
        "town park" | "park" => "town park",
        "baseball field" | "ball field" => "baseball field",
        "lurve mansion" | "mansion" => "lurve mansion",
        "craftsman house" => "craftsman house",
        "yellow cottage" => "yellow cottage",
        "ranch house" => "ranch house",
        "old trailer" => "old trailer",
        "boatwright shop" => "boatwright shop",
        _ => "",
    }
}

/// Renders the full `1280x800` RGBA texture + `80x50` `PlaneGrid` for a Classic Village building.
/// Used by the browser client (cached with an LRU cap) and the selfie renderer.
pub fn render_village_interior(name: &str) -> Option<(usize, usize, Vec<[u8; 4]>, PlaneGrid)> {
    let key = canonical_key(name);
    if key.is_empty() {
        return None;
    }
    build_by_key(key, true).map(|r| r.finish())
}

/// Returns the statically cached `80x50` `PlaneGrid` for a Classic Village building with
/// **zero RGBA texture allocation** — safe to call on every server simulation tick.
pub fn village_interior_plane(name: &str) -> Option<&'static PlaneGrid> {
    static PLANES: OnceLock<HashMap<&'static str, PlaneGrid>> = OnceLock::new();
    let map = PLANES.get_or_init(|| {
        const KEYS: [&str; 21] = [
            "redwood coffee",
            "general store",
            "loggers bar",
            "antique shop",
            "car dealership",
            "gun shop",
            "pioneer bank",
            "library & studio",
            "victorian inn",
            "town hall",
            "elementary school",
            "community church",
            "water tower",
            "town park",
            "baseball field",
            "lurve mansion",
            "craftsman house",
            "yellow cottage",
            "ranch house",
            "old trailer",
            "boatwright shop",
        ];
        let mut m = HashMap::with_capacity(KEYS.len());
        for k in KEYS {
            if let Some(room) = build_by_key(k, false) {
                m.insert(k, room.finish().3);
            }
        }
        m
    });
    let key = canonical_key(name);
    if key.is_empty() {
        None
    } else {
        map.get(key)
    }
}

/// Five room-specific indoor activity waypoints spanning all 5 wings of each building.
pub fn village_interior_spots(name: &str) -> &'static [(f32, f32, &'static str)] {
    match canonical_key(name) {
        "redwood coffee" => &rooms_downtown::COFFEE_SPOTS,
        "general store" => &rooms_downtown::GENERAL_STORE_SPOTS,
        "loggers bar" => &rooms_downtown::LOGGERS_BAR_SPOTS,
        "antique shop" => &rooms_downtown::ANTIQUE_SHOP_SPOTS,
        "car dealership" => &rooms_downtown::CAR_DEALERSHIP_SPOTS,
        "gun shop" => &rooms_downtown::GUN_SHOP_SPOTS,
        "pioneer bank" => &rooms_civic::PIONEER_BANK_SPOTS,
        "library & studio" => &rooms_civic::LIBRARY_SPOTS,
        "victorian inn" => &rooms_civic::INN_SPOTS,
        "town hall" => &rooms_civic::TOWN_HALL_SPOTS,
        "elementary school" => &rooms_civic::SCHOOL_SPOTS,
        "community church" => &rooms_civic::CHURCH_SPOTS,
        "water tower" => &rooms_civic::WATER_TOWER_SPOTS,
        "town park" => &rooms_civic::TOWN_PARK_SPOTS,
        "baseball field" => &rooms_civic::BASEBALL_SPOTS,
        "lurve mansion" => &rooms_homes::LURVE_MANSION_SPOTS,
        "craftsman house" => &rooms_homes::CRAFTSMAN_SPOTS,
        "yellow cottage" => &rooms_homes::COTTAGE_SPOTS,
        "ranch house" => &rooms_homes::RANCH_SPOTS,
        "old trailer" => &rooms_homes::TRAILER_SPOTS,
        "boatwright shop" => &rooms_homes::BOATWRIGHT_SPOTS,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::CellState;
    use std::collections::VecDeque;

    #[test]
    fn all_nineteen_village_interiors_are_hires_multi_room_and_fully_reachable() {
        let buildings = [
            "Loggers Bar",
            "Gun Shop",
            "Pioneer Bank",
            "Car Dealership",
            "Antique Shop",
            "Library & Studio",
            "Redwood Coffee",
            "General Store",
            "Community Church",
            "Victorian Inn",
            "Town Park",
            "Town Hall",
            "Water Tower",
            "Elementary School",
            "Baseball Field",
            "Lurve Mansion",
            "Yellow Cottage",
            "Ranch House",
            "Old Trailer",
        ];

        for name in buildings {
            let (w, h, px, plane) = render_village_interior(name)
                .unwrap_or_else(|| panic!("missing interior for {}", name));
            assert_eq!((w, h), (1280, 800), "{} texture dims", name);
            assert_eq!(px.len(), 1280 * 800, "{} pixel buffer size", name);
            assert_eq!((plane.width, plane.height), (80, 50), "{} plane dims", name);

            let cached = village_interior_plane(name).expect("cached plane");
            assert_eq!(cached.cells, plane.cells, "{} cached plane mismatch", name);

            // Flood-fill from front entrance foyer (40, 47)
            let (sx, sy) = plane.nearest_ground(40, 47).expect("foyer ground");
            let mut visited = vec![false; plane.width * plane.height];
            let mut q = VecDeque::new();
            visited[sy * plane.width + sx] = true;
            q.push_back((sx, sy));
            let mut reached = 0usize;
            let (mut nw, mut ne, mut sw, mut se, mut ctr) = (false, false, false, false, false);
            while let Some((x, y)) = q.pop_front() {
                reached += 1;
                if x < 32 && y < 24 { nw = true; }
                if x > 48 && y < 24 { ne = true; }
                if x < 32 && y > 26 { sw = true; }
                if x > 48 && y > 26 { se = true; }
                if (32..=48).contains(&x) && (16..=38).contains(&y) { ctr = true; }
                for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < plane.width && (ny as usize) < plane.height {
                        let (ux, uy) = (nx as usize, ny as usize);
                        let idx = uy * plane.width + ux;
                        if !visited[idx] && plane.cells[idx] == CellState::Ground {
                            visited[idx] = true;
                            q.push_back((ux, uy));
                        }
                    }
                }
            }
            let total = plane.width * plane.height;
            assert!(
                reached * 100 >= total * 35,
                "{} reachable floor too small: {}/{} tiles",
                name,
                reached,
                total
            );
            assert!(
                nw && ne && sw && se && ctr,
                "{} must connect all 4 quadrants + center (nw={} ne={} sw={} se={} ctr={})",
                name, nw, ne, sw, se, ctr
            );

            // Every activity waypoint snaps to a reachable Ground cell + BFS finds a valid step from foyer
            let spots = village_interior_spots(name);
            assert_eq!(spots.len(), 5, "{} must have 5 room waypoints", name);
            for &(rx, ry, act) in spots {
                let (gx, gy) = plane.nearest_ground_norm(rx, ry);
                let tx = ((gx * plane.width as f32) as usize).min(plane.width - 1);
                let ty = ((gy * plane.height as f32) as usize).min(plane.height - 1);
                assert!(
                    visited[ty * plane.width + tx],
                    "{} spot '{}' ({}, {}) -> ({}, {}) unreachable from foyer!",
                    name, act, rx, ry, tx, ty
                );
                if (sx, sy) != (tx, ty) {
                    assert!(
                        plane.next_step_toward(sx, sy, tx, ty).is_some(),
                        "{} BFS failed from foyer to '{}'",
                        name, act
                    );
                }
            }
        }
    }
}
