//! Cars as they're drawn: whoever's out driving is shown in their car, as they look, with their name over it, and
//! the ones people keep stand in their bays at the Car Dealership, or in the garage at home, while
//! that's what's open.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use bevy::prelude::*;
use worldbox_core::village::car_art::{self, View};
use worldbox_core::village::car_lot::{self, BAY, BAYS, IN_THE_ROOM, STOCK};
use worldbox_core::village::land;
use worldbox_core::Unit;

use crate::buildings::{active_expanded_home, INTERIOR_ROOM_H, INTERIOR_ROOM_W};
use crate::sprites::{make_rgba_image, UnitVisualPool};
use crate::SandboxRes;

/// How long a car is out on the map, in world units (somebody on foot is 12.6 tall), and how many
/// pixels its picture is.
const ON_THE_ROAD: f32 = 40.0;
/// (Whoever's in it is drawn pixel for pixel, at this.)
const PIXELS: usize = 104;
/// How far under the middle of somebody their feet are.
const FEET: f32 = 6.3;

/// Somebody's car out on the road.
struct OnTheRoad {
    root: Entity,
    shell: Entity,
    name: String,
    /// Which car it is, how it's seen, whether its nose is to the left, and how whoever's in it looks.
    looks: (usize, View, bool, u64),
    was: Vec2,
    /// The way it's been going lately.
    heading: Vec2,
}

/// A car in its bay: whose it is (at home there's no need to say), which car, and the bay.
type Kept = (String, usize, (f32, f32));

/// The cars standing in whatever room's open.
fn standing(sandbox: &SandboxRes) -> Vec<Kept> {
    let world = &sandbox.world;
    if crate::barroom::cars_are_open(sandbox) {
        return car_lot::in_the_bays(world).into_iter().zip(BAYS).map(|((whose, i), bay)| (whose, i, bay)).collect();
    }
    let house = active_expanded_home(sandbox).and_then(|at| land::house_at(world, at));
    let Some((h, home)) = house.and_then(|h| Some((h, h.home.as_ref()?))) else { return Vec::new() };
    h.cars().into_iter().zip(home.plan().garage).map(|(i, bay)| (String::new(), i, *bay)).collect()
}

#[derive(Resource, Default)]
pub struct Cars {
    pictures: HashMap<(usize, View, u64), Handle<Image>>,
    out: HashMap<u32, OnTheRoad>,
    /// What's standing in the bays, and what of it is drawn.
    kept: Vec<Kept>,
    parked: Vec<Entity>,
}

/// What there is to how somebody looks, as a number.
fn look_of(u: &Unit) -> u64 {
    let mut h = DefaultHasher::new();
    (&u.name, u.race as u8, &u.avatar_art, u.worn).hash(&mut h);
    h.finish()
}

/// How a car going this way is seen. It has to turn a good way before it's seen differently, so
/// it doesn't flicker on a slant.
fn seen(heading: Vec2, was: (View, bool)) -> (View, bool) {
    if heading.length() < 0.02 {
        return was;
    }
    let (x, y) = (heading.x.abs(), heading.y.abs());
    let side = if was.0 == View::Side { x * 1.5 > y } else { x > y * 1.5 };
    match (side, heading.y > 0.0) {
        (true, _) if x < 0.01 => was,
        (true, _) => (View::Side, heading.x < 0.0),
        (false, true) => (View::Going, was.1),
        (false, false) => (View::Coming, was.1),
    }
}

/// Shows everybody who's driving in their car, in place of them on foot.
pub fn sync_cars(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    people: Res<UnitVisualPool>,
    mut images: ResMut<Assets<Image>>,
    mut cars: ResMut<Cars>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
    mut sp_q: Query<&mut Sprite>,
) {
    let cars = &mut *cars;
    let indoors = active_expanded_home(&sandbox).is_some();
    let mut seen_now = Vec::new();
    for u in &sandbox.world.units {
        let Some(i) = car_lot::at_the_wheel(u).filter(|_| u.hp > 0.0) else { continue };
        let Some(them) = people.map.get(&u.id).filter(|v| v.name == u.name) else { continue };
        seen_now.push(u.id);
        if let Ok(mut v) = vis_q.get_mut(them.root) {
            v.set_if_neq(Visibility::Hidden);
        }
        let at = Vec2::new(them.vis_wx, them.vis_wy);
        if cars.out.get(&u.id).is_some_and(|c| c.name != u.name) {
            commands.entity(cars.out.remove(&u.id).unwrap().root).despawn_recursive();
        }
        let car = cars.out.entry(u.id).or_insert_with(|| {
            let mut shell = Entity::PLACEHOLDER;
            let root = commands
                .spawn((Transform::from_xyz(at.x, at.y, 2.3), Visibility::Hidden))
                .with_children(|p| {
                    shell = p.spawn(Sprite::default()).id();
                    crate::names::tag(p, &u.name, 20.0, crate::render::NAME_LIFT);
                })
                .id();
            OnTheRoad { root, shell, name: u.name.clone(), looks: (usize::MAX, View::Side, false, 0), was: at, heading: Vec2::ZERO }
        });
        let step = at - car.was;
        car.was = at;
        // (Set down somewhere else altogether, that's no way it was going.)
        if step.length() < 40.0 {
            car.heading = car.heading.lerp(step, (time.delta_secs() * 9.0).min(1.0));
        }
        let look = look_of(u);
        let (view, left) = seen(car.heading, (car.looks.1, car.looks.2));
        let (w, h) = car_art::size(view, PIXELS);
        let size = Vec2::new(w as f32, h as f32) * (ON_THE_ROAD / PIXELS as f32);
        if car.looks != (i, view, left, look) {
            let image = cars.pictures.entry((i, view, look)).or_insert_with(|| {
                let p = car_art::picture(&STOCK[i], view, PIXELS, Some(&crate::sprites::likeness(u)));
                make_rgba_image(&mut images, p.width, p.height, p.pixels)
            });
            // (Just made, it isn't there to be changed till the next frame.)
            if let Ok(mut sp) = sp_q.get_mut(car.shell) {
                (sp.image, sp.custom_size, sp.flip_x) = (image.clone(), Some(size), view == View::Side && left);
                car.looks = (i, view, left, look);
            }
        }
        let going = car.heading.length() > 0.05;
        let jolt = if going { (time.elapsed_secs() * 21.0 + u.id as f32).sin() * 0.22 } else { 0.0 };
        if let Ok(mut tf) = tf_q.get_mut(car.root) {
            let foot = (0.5 - (at.y - 2.0) / crate::render::WORLD_SPRITE_H) * worldbox_core::WORLD_H as f32;
            tf.translation = Vec3::new(at.x, at.y, crate::render::depth(foot + 0.1));
        }
        if let Ok(mut tf) = tf_q.get_mut(car.shell) {
            tf.translation = Vec3::new(0.0, size.y / 2.0 - FEET + jolt, 0.0);
        }
        if let Ok(mut v) = vis_q.get_mut(car.root) {
            v.set_if_neq(if indoors || car.looks.0 == usize::MAX { Visibility::Hidden } else { Visibility::Visible });
        }
    }
    cars.out.retain(|id, car| {
        let stays = seen_now.contains(id);
        if !stays {
            commands.entity(car.root).despawn_recursive();
        }
        stays
    });

    // The bays, in the showroom or a garage
    let kept = standing(&sandbox);
    if kept == cars.kept {
        return;
    }
    for e in cars.parked.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    let (w, h) = car_art::size(View::Side, IN_THE_ROOM);
    let k = INTERIOR_ROOM_W / worldbox_core::INTERIOR_W as f32;
    for (whose, i, (x, y)) in &kept {
        let p = car_art::picture(&STOCK[*i], View::Side, IN_THE_ROOM, None);
        let image = make_rgba_image(&mut images, p.width, p.height, p.pixels);
        // The middle of the bay, in the room; the car stands on the front of it.
        let (mx, bottom) = ((x + BAY.0 / 2.0) * 16.0 * k - INTERIOR_ROOM_W / 2.0, INTERIOR_ROOM_H / 2.0 - (y + BAY.1 - 0.3) * 16.0 * k);
        let tall = h as f32 * k;
        let car = commands
            // (Nose to the door.)
            .spawn((Sprite { image, flip_x: whose.is_empty() && *x < 40.0, custom_size: Some(Vec2::new(w as f32 * k, tall)), ..default() }, Transform::from_xyz(mx, bottom + tall / 2.0, crate::buildings::room_depth(y.floor() + 1.0))))
            .with_children(|p| if !whose.is_empty() { crate::names::tag(p, whose, -tall / 2.0 + 4.0, 0.07) })
            .id();
        cars.parked.push(car);
    }
    cars.kept = kept;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_look_like_themselves_in_their_cars() {
        let mut w = worldbox_core::World::generate_for_world_id("norcal-town", 1);
        let id = w.spawn_unit(worldbox_core::Race::Human, 120.0, 60.0, Default::default()).unwrap();
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        w.units[ui].name = "Rowan".into();
        let drawn = |u: &Unit| car_art::picture(&STOCK[1], View::Side, PIXELS, Some(&crate::sprites::likeness(u))).pixels;
        let (plain, was) = (drawn(&w.units[ui]), look_of(&w.units[ui]));
        // (Blonde, in an orange shirt.)
        assert!(plain.contains(&[214, 174, 86, 255]) && crate::sprites::likeness(&w.units[ui]).width == 24);
        let look = worldbox_core::village::looks::Look { outfit: Some("pirate".into()), ..worldbox_core::village::looks::Look::of("Rowan") };
        worldbox_core::village::looks::dress(&mut w, ui, &look);
        assert!(look_of(&w.units[ui]) != was && drawn(&w.units[ui]) != plain);
        let was = look_of(&w.units[ui]);
        w.units[ui].race = worldbox_core::Race::Dwarf;
        w.units[ui].avatar_art = None;
        assert!(look_of(&w.units[ui]) != was && drawn(&w.units[ui]) != plain);
    }

    #[test]
    fn a_car_is_seen_the_way_its_going() {
        let on = |x: f32, y: f32, was| seen(Vec2::new(x, y), was);
        let side = (View::Side, false);
        assert_eq!(on(1.0, 0.0, side), side);
        assert_eq!(on(-1.0, 0.1, side), (View::Side, true));
        assert_eq!(on(0.0, 1.0, side), (View::Going, false));
        assert_eq!(on(0.1, -1.0, side), (View::Coming, false));
        assert_eq!(on(0.0, 0.0, (View::Going, true)), (View::Going, true), "stopped, it stays as it was");
        // On a slant, it goes on being seen as it was.
        assert_eq!(on(0.7, 0.7, side), side);
        assert_eq!(on(0.7, 0.7, (View::Going, false)).0, View::Going);
    }
}
