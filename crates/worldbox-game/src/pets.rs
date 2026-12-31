//! Pets as they're drawn: the one that's out with somebody trots along where they've walked, a few
//! steps behind; the ones Kit's finding homes for potter about their pens at The Muddy Paw; and the
//! ones that are staying somewhere are in the yard there, or about their owner's house, with their
//! names over them.
//!
//! Which pets there are, whose, and where they stay is the world's business ([`pets`]). Where one is
//! from one moment to the next is only ever made up here, so nothing's sent or saved for it.

use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use worldbox_core::village::pets::{self, Gait, FRAMES, STOCK};
use worldbox_core::{PlaneGrid, WORLD_H, WORLD_W};

use crate::buildings::{active_expanded_home, room_depth, INTERIOR_ROOM_H, INTERIOR_ROOM_W};
use crate::render::{depth, WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::sprites::{make_rgba_image, UnitVisualPool, INDOORS_SCALE};
use crate::SandboxRes;

/// How far behind a pet keeps, as far as somebody's own height does out of doors.
const GAP: f32 = 10.5;
/// Further than this in one go, and its owner hasn't walked there.
const LEAP: f32 = 45.0;
/// A room's tile, in world units.
const TILE: f32 = 10.0;
/// How long it stands about before it settles, in seconds.
const SETTLES: f32 = 2.6;
/// How far up a flier flies.
const ALOFT: f32 = 6.5;

/// How far below where somebody is their feet are drawn, out of doors and in a room.
fn feet(indoors: bool) -> f32 {
    if indoors { 5.0 + 1.3 * INDOORS_SCALE } else { 4.3 }
}

/// How something's moving: enough to say what it looks like.
#[derive(Debug, Clone, Copy, Default)]
struct Motion {
    /// How far it's come, all told.
    gone: f32,
    /// How long it's been standing still.
    still: f32,
    /// Its nose is to the left.
    left: bool,
    /// How far off the ground it is.
    up: f32,
}

impl Motion {
    fn moved(&mut self, by: Vec2, gait: Gait, dt: f32) {
        let far = by.length();
        // (Easing up to a stop isn't walking.)
        if far > 1.2 * dt {
            self.gone += far;
            self.still = 0.0;
            if by.x.abs() > 0.35 * far {
                self.left = by.x < 0.0;
            }
        } else {
            self.still += dt;
        }
        let aloft = gait == Gait::Flies && self.still < SETTLES;
        self.up += ((if aloft { ALOFT } else { 0.0 }) - self.up) * (dt * 4.0).min(1.0);
    }

    /// Which of its pictures it is just now, and how far it's off the ground.
    fn looks(&self, gait: Gait, t: f32, seed: f32) -> (usize, f32) {
        let walking = self.still < 0.12;
        match gait {
            Gait::Flies if self.up > 0.6 => (1 + (t * 7.0 + seed) as usize % 2, self.up + (t * 3.1 + seed).sin() * 0.8),
            Gait::Hops if walking => {
                let hop = (self.gone / 9.0).fract();
                (if hop < 0.7 { 1 } else { 2 }, (hop.min(0.8) / 0.8 * std::f32::consts::PI).sin() * 2.6)
            }
            Gait::Rolls if walking => (1 + (self.gone / 8.0) as usize % 2, 0.0),
            _ if walking => ([1, 0, 2, 0][(self.gone / 2.6) as usize % 4], 0.0),
            // Settled, but for a look up now and then
            _ if self.still > SETTLES && (t * 0.23 + seed * 0.37).fract() > 0.16 => (3, 0.0),
            _ => (0, 0.0),
        }
    }
}

/// One that's out with somebody, and the way they've been going.
#[derive(Debug, Clone)]
struct Heel {
    at: Vec2,
    /// Where its owner's been since it was where it is, the oldest first.
    trail: VecDeque<Vec2>,
    owner: Vec2,
    /// The room it's in, if it's in one.
    room: Option<(usize, usize)>,
    motion: Motion,
}

impl Heel {
    fn new(at: Vec2, owner: Vec2, room: Option<(usize, usize)>) -> Self {
        Heel { at, trail: VecDeque::new(), owner, room, motion: Motion { left: owner.x < at.x, ..default() } }
    }

    /// Follows its owner to here, by the way they came, keeping `gap` behind.
    fn follow(&mut self, owner: Vec2, gap: f32, gait: Gait, dt: f32) {
        if self.trail.back().is_none_or(|p| p.distance(owner) > 0.9) {
            self.trail.push_back(owner);
        }
        self.owner = owner;
        let mut way = self.at.distance(self.trail[0]);
        way += self.trail.iter().zip(self.trail.iter().skip(1)).map(|(a, b)| a.distance(*b)).sum::<f32>();
        way += self.trail[self.trail.len() - 1].distance(owner);
        let behind = way - gap;
        let from = self.at;
        if behind > 0.0 {
            let mut go = behind.min((behind * 5.0).max(3.0) * dt);
            while let Some(&next) = self.trail.front() {
                let d = self.at.distance(next);
                if d > go {
                    self.at += (next - self.at) / d * go;
                    break;
                }
                go -= d;
                self.at = next;
                if self.trail.len() == 1 {
                    break;
                }
                self.trail.pop_front();
            }
        }
        self.motion.moved(self.at - from, gait, dt);
        // Standing about, it looks at whoever it's with.
        if self.motion.still > 0.5 && (owner.x - self.at.x).abs() > 2.0 {
            self.motion.left = owner.x < self.at.x;
        }
    }
}

/// One that's staying somewhere, or for sale, and what of the room it has to itself.
#[derive(Debug, Clone)]
struct Resident {
    /// Where it is, in the room's tiles (where a person standing there would be).
    at: Vec2,
    to: Vec2,
    wait: f32,
    motion: Motion,
    /// The corners of what it potters about in; nothing for the whole house.
    pen: Option<(Vec2, Vec2)>,
    /// It stays put, on something that's this much further back than it's to be drawn.
    perched: Option<f32>,
}

/// What a pet's drawn with.
struct Drawn {
    root: Entity,
    shadow: Entity,
    body: Entity,
    breed: usize,
    /// Which picture's up, and which way round.
    looks: (usize, bool),
}

/// Who's in the room that's open: which breed, and its name if it's somebody's.
type Guest = (usize, String);

#[derive(Resource, Default)]
pub struct Pets {
    pictures: HashMap<(usize, usize), (Handle<Image>, Vec2)>,
    shadow: Option<Handle<Image>>,
    out: HashMap<u32, (String, Heel, Drawn)>,
    room: Option<(usize, usize)>,
    guests: Vec<Guest>,
    residents: Vec<(Resident, Drawn)>,
    floor: Option<PlaneGrid>,
    dice: u32,
}

impl Pets {
    fn roll(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Where the ones for sale are, in their pens: the owl's on its perch, and the dragonling's on what
/// it's got.
fn in_its_pen(i: usize) -> Resident {
    let (x, y) = (pets::PENS[i].0 as f32, pets::PENS[i].1 as f32);
    let (from, to) = (Vec2::new(x + 1.5, y + 3.3), Vec2::new(x + 7.4, y + 4.8));
    let (at, perched) = match STOCK[i].name {
        "Barn Owl" => (Vec2::new(x + 4.6, y + 2.95), Some(1.5)),
        "Redwood Dragonling" => (Vec2::new(x + 4.6, y + 3.6), Some(0.8)),
        _ => (from.lerp(to, ((i * 7 + 3) % 10) as f32 / 10.0), None),
    };
    // (The slug keeps off its ramp, which it can't get down from.)
    let to = if STOCK[i].gait == Gait::Rolls { Vec2::new(x + 5.0, to.y) } else { to };
    Resident { at, to: at, wait: 0.6 + (i % 5) as f32, motion: Motion { still: i as f32, left: i % 2 == 0, ..default() }, pen: Some((from, to)), perched }
}

/// The yard, and the pond in it, in the room's tiles.
const YARD: (Vec2, Vec2) = (Vec2::new(3.6, 30.6), Vec2::new(19.4, 41.0));
const POND: (Vec2, Vec2) = (Vec2::new(12.2, 36.0), Vec2::new(20.0, 40.6));

fn crosses(a: Vec2, b: Vec2, r: (Vec2, Vec2)) -> bool {
    (0..=24).any(|i| {
        let p = a.lerp(b, i as f32 / 24.0);
        p.x > r.0.x && p.x < r.1.x && p.y > r.0.y && p.y < r.1.y
    })
}

/// Whether there's a clear way over the floor between two spots in a room.
fn open_way(floor: &PlaneGrid, a: Vec2, b: Vec2) -> bool {
    let n = (a.distance(b) * 2.5).ceil().max(1.0) as usize;
    (0..=n).all(|i| {
        let p = a.lerp(b, i as f32 / n as f32);
        floor.is_ground_norm(p.x / 80.0, p.y / 50.0)
    })
}

/// Somewhere beside its owner for a pet to be when they've just turned up, that isn't in something.
fn beside(sandbox: &SandboxRes, room: Option<(usize, usize)>, owner: Vec2, gap: f32) -> Vec2 {
    let world = &sandbox.world;
    let floor = room.and_then(|(x, y)| world.interior_plane(x, y));
    let solid = room.is_none().then(|| world.solid());
    let free = |p: Vec2| match (&floor, &solid) {
        (Some(f), _) => f.is_ground_norm(p.x / INTERIOR_ROOM_W + 0.5, 0.5 - p.y / INTERIOR_ROOM_H),
        (None, Some(s)) => {
            let (x, y) = ((p.x / WORLD_SPRITE_W + 0.5) * WORLD_W as f32, (0.5 - p.y / WORLD_SPRITE_H) * WORLD_H as f32);
            !s.at(x, y) && !world.tile((x.max(0.0) as usize).min(WORLD_W - 1), (y.max(0.0) as usize).min(WORLD_H - 1)).is_water()
        }
        _ => true,
    };
    [(-1.0, -0.15), (1.0, -0.15), (-0.7, 0.7), (0.7, 0.7), (-0.7, -0.7), (0.7, -0.7), (0.0, 1.0), (0.0, -1.0)]
        .into_iter()
        .map(|(x, y)| owner + Vec2::new(x, y) * gap)
        .find(|p| free(*p) && free(owner.lerp(*p, 0.5)))
        .unwrap_or(owner + Vec2::new(-0.4, 0.1) * gap)
}

fn draw(commands: &mut Commands, pets: &mut Pets, images: &mut Assets<Image>, breed: usize, name: &str) -> Drawn {
    let shadow = pets
        .shadow
        .get_or_insert_with(|| {
            let px = (0..60).map(|i| {
                let (x, y) = ((i % 12) as f32 - 5.5, ((i / 12) as f32 - 2.0) * 2.3);
                if x * x + y * y <= 30.0 { [12, 16, 20, 92] } else { [0; 4] }
            });
            make_rgba_image(images, 12, 5, px.collect())
        })
        .clone();
    let (mut shade, mut body) = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    let root = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|p| {
            shade = p.spawn((Sprite { image: shadow, ..default() }, Transform::default())).id();
            body = p.spawn((Sprite::default(), Transform::default())).id();
            if !name.is_empty() {
                crate::names::tag(p, name, -6.5, 0.07);
            }
        })
        .id();
    Drawn { root, shadow: shade, body, breed, looks: (usize::MAX, false) }
}

/// Puts one where it is (its feet at `foot`, drawn at `z`), looking as it does.
#[allow(clippy::too_many_arguments)]
fn put(
    images: &mut Assets<Image>,
    (tf_q, vis_q, sp_q): (&mut Query<&mut Transform>, &mut Query<&mut Visibility>, &mut Query<&mut Sprite>),
    pictures: &mut HashMap<(usize, usize), (Handle<Image>, Vec2)>,
    d: &mut Drawn,
    foot: Vec2,
    z: f32,
    (frame, up): (usize, f32),
    left: bool,
    grown: f32,
    seen: bool,
) {
    let b = &STOCK[d.breed];
    let (image, px) = pictures
        .entry((d.breed, frame.min(FRAMES - 1)))
        .or_insert_with(|| {
            let p = b.frame(frame);
            let size = Vec2::new(p.width as f32, p.height as f32);
            (make_rgba_image(images, p.width, p.height, p.pixels), size)
        })
        .clone();
    let size = px * b.per_px * grown;
    if d.looks != (frame, left) {
        // (Just made, it isn't there to be changed till the next frame.)
        if let Ok(mut sp) = sp_q.get_mut(d.body) {
            (sp.image, sp.custom_size, sp.flip_x) = (image, Some(size), left);
            d.looks = (frame, left);
        }
        if let Ok(mut sp) = sp_q.get_mut(d.shadow) {
            sp.custom_size = Some(Vec2::new(size.x * 0.84, (size.x * 0.27).max(2.0)));
        }
    }
    if let Ok(mut tf) = tf_q.get_mut(d.root) {
        tf.translation = foot.extend(z);
    }
    if let Ok(mut tf) = tf_q.get_mut(d.body) {
        tf.translation = Vec3::new(0.0, size.y / 2.0 + up * grown, 0.0006);
    }
    if let Ok(mut v) = vis_q.get_mut(d.root) {
        v.set_if_neq(if seen && d.looks.0 != usize::MAX { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// Moves everybody's pets along, and draws them. (After the people: they go by where those are.)
#[allow(clippy::too_many_arguments)]
pub fn sync_pets(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    people: Res<UnitVisualPool>,
    mut images: ResMut<Assets<Image>>,
    mut all: ResMut<Pets>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
    mut sp_q: Query<&mut Sprite>,
) {
    let all = &mut *all;
    let world = &sandbox.world;
    let (dt, t) = (time.delta_secs().min(0.1), time.elapsed_secs());
    let open = active_expanded_home(&sandbox);

    // The ones out with somebody
    let mut here = Vec::new();
    for u in world.units.iter().filter(|u| u.pet_out != 0 && u.hp > 0.0) {
        let Some(pet) = pets::with(u) else { continue };
        let Some(them) = people.map.get(&u.id).filter(|v| v.name == u.name) else { continue };
        here.push(u.id);
        let breed = pet.breed as usize % STOCK.len();
        let gait = STOCK[breed].gait;
        let indoors = u.inside_home.is_some();
        // (Only in a room that fills the window: there's no room for it in a little one.)
        let seen = vis_q.get(them.root).is_ok_and(|v| *v != Visibility::Hidden) && if indoors { open == u.inside_home } else { open.is_none() };
        let grown = if indoors { INDOORS_SCALE } else { 1.0 };
        let lift = match (indoors, u.seat.is_some()) {
            (true, true) => 0.0,
            (true, false) => (INDOORS_SCALE - 1.0) * 5.0,
            _ => 2.0,
        };
        let owner = Vec2::new(them.vis_wx, them.vis_wy - lift);
        let gap = GAP * grown;
        if all.out.get(&u.id).is_some_and(|o| o.0 != u.name || o.2.breed != breed) {
            commands.entity(all.out.remove(&u.id).unwrap().2.root).despawn_recursive();
        }
        if !all.out.contains_key(&u.id) {
            let d = draw(&mut commands, all, &mut images, breed, "");
            all.out.insert(u.id, (u.name.clone(), Heel::new(beside(&sandbox, u.inside_home, owner, gap), owner, u.inside_home), d));
        }
        let Some((_, heel, drawn)) = all.out.get_mut(&u.id) else { continue };
        if heel.room != u.inside_home || heel.owner.distance(owner) > LEAP * grown || (seen && vis_q.get(drawn.root).is_ok_and(|v| *v == Visibility::Hidden)) {
            *heel = Heel::new(beside(&sandbox, u.inside_home, owner, gap), owner, u.inside_home);
        }
        heel.follow(owner, gap, gait, dt);
        let z = if indoors {
            room_depth((INTERIOR_ROOM_H / 2.0 - heel.at.y) / TILE)
        } else {
            depth((0.5 - heel.at.y / WORLD_SPRITE_H) * WORLD_H as f32)
        };
        let looks = heel.motion.looks(gait, t, u.id as f32);
        let foot = heel.at - Vec2::new(0.0, feet(indoors));
        put(&mut images, (&mut tf_q, &mut vis_q, &mut sp_q), &mut all.pictures, drawn, foot, z, looks, heel.motion.left, grown, seen);
    }
    all.out.retain(|id, o| {
        let stays = here.contains(id);
        if !stays {
            commands.entity(o.2.root).despawn_recursive();
        }
        stays
    });

    // And the ones in the room that's open
    let shop = open.is_some() && open == pets::shop_at(world);
    let staying: Vec<Guest> = open.map_or(Vec::new(), |at| pets::staying(world, at)).into_iter().map(|(_, p)| (p.breed as usize % STOCK.len(), p.name)).collect();
    let guests: Vec<Guest> = if shop { (0..STOCK.len()).map(|i| (i, String::new())).chain(staying).collect() } else { staying };
    if all.room != open || all.guests != guests {
        // (Those that were there already stay where they've got to.)
        let mut were: Vec<(Guest, (Resident, Drawn))> = if all.room == open { all.guests.drain(..).zip(all.residents.drain(..)).collect() } else { Vec::new() };
        for (_, d) in all.residents.drain(..) {
            commands.entity(d.root).despawn_recursive();
        }
        if all.room != open {
            all.floor = open.filter(|_| !guests.is_empty()).and_then(|(x, y)| world.interior_plane(x, y));
        } else if all.floor.is_none() && !guests.is_empty() {
            all.floor = open.and_then(|(x, y)| world.interior_plane(x, y));
        }
        for (n, g) in guests.iter().enumerate() {
            if let Some(i) = were.iter().position(|w| w.0 == *g) {
                all.residents.push(were.swap_remove(i).1);
                continue;
            }
            let r = if shop && n < STOCK.len() {
                in_its_pen(n)
            } else {
                let (from, to) = if shop { YARD } else { (Vec2::new(8.0, 14.0), Vec2::new(72.0, 44.0)) };
                let mut at = Vec2::new(from.x + all.roll() * (to.x - from.x), from.y + all.roll() * (to.y - from.y));
                match &all.floor {
                    Some(f) if !shop => {
                        if let Some((x, y)) = f.nearest_walkable_norm(at.x / 80.0, at.y / 50.0) {
                            at = Vec2::new(x * 80.0, y * 50.0);
                        }
                    }
                    _ if crosses(at, at, POND) => at.y = YARD.0.y + 1.0,
                    _ => {}
                }
                Resident { at, to: at, wait: all.roll() * 4.0, motion: Motion { still: all.roll() * 4.0, ..default() }, pen: shop.then_some(YARD), perched: None }
            };
            let d = draw(&mut commands, all, &mut images, g.0, &g.1);
            all.residents.push((r, d));
        }
        for (_, (_, d)) in were {
            commands.entity(d.root).despawn_recursive();
        }
        (all.room, all.guests) = (open, guests);
    }
    let mut residents = std::mem::take(&mut all.residents);
    for (n, (r, d)) in residents.iter_mut().enumerate() {
        let gait = STOCK[d.breed].gait;
        let from = r.at;
        let way = r.to - r.at;
        if way.length() > 0.05 {
            // (About as fast as it'd stroll, in the room's tiles.)
            let pace = if gait == Gait::Hops { 3.0 } else { 2.2 };
            r.at += way.clamp_length_max(pace * dt);
        } else if r.perched.is_none() {
            r.wait -= dt;
            if r.wait <= 0.0 {
                r.wait = 1.5 + all.roll() * 6.5;
                for _ in 0..6 {
                    let to = match r.pen {
                        Some((a, b)) => Vec2::new(a.x + all.roll() * (b.x - a.x), a.y + all.roll() * (b.y - a.y)),
                        None => r.at + Vec2::new(all.roll() * 24.0 - 12.0, all.roll() * 16.0 - 8.0),
                    };
                    let clear = match (r.pen, &all.floor) {
                        (Some(pen), _) => pen != YARD || !crosses(r.at, to, POND),
                        (None, Some(f)) => (2.0..78.0).contains(&to.x) && (4.0..47.0).contains(&to.y) && open_way(f, r.at, to),
                        _ => false,
                    };
                    if clear {
                        r.to = to;
                        break;
                    }
                }
            }
        }
        let by = Vec2::new(r.at.x - from.x, from.y - r.at.y) * TILE;
        r.motion.moved(by, gait, dt);
        let z = room_depth(r.at.y + r.perched.unwrap_or(0.0));
        let foot = Vec2::new(r.at.x * TILE - INTERIOR_ROOM_W / 2.0, INTERIOR_ROOM_H / 2.0 - r.at.y * TILE - feet(true));
        if r.perched.is_some() {
            r.motion.up = 0.0;
        }
        let looks = r.motion.looks(gait, t, n as f32 * 2.7);
        put(&mut images, (&mut tf_q, &mut vis_q, &mut sp_q), &mut all.pictures, d, foot, z, looks, r.motion.left, INDOORS_SCALE, true);
    }
    all.residents = residents;
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_pet_goes_where_its_owner_went_and_not_through_things() {
        let mut o = Vec2::ZERO;
        let mut h = Heel::new(Vec2::new(-GAP, 0.0), o, None);
        // Along, and then round a corner
        for i in 0..600 {
            o += if i < 300 { Vec2::new(0.4, 0.0) } else { Vec2::new(0.0, 0.4) };
            h.follow(o, GAP, Gait::Trots, DT);
            let on_the_way = h.at.y.abs() < 0.01 || (h.at.x - 120.0).abs() < 0.91;
            assert!(on_the_way, "cut the corner: {:?}", h.at);
            assert!(h.at.distance(o) < GAP + 8.0, "left behind: {:?} {o:?}", h.at);
        }
        assert!(h.at.y > 90.0 && h.motion.still == 0.0);
        // Stopped, it comes up to a little way off and settles.
        for _ in 0..400 {
            h.follow(o, GAP, Gait::Trots, DT);
        }
        assert!((h.at.distance(o) - GAP).abs() < 1.2, "{}", h.at.distance(o));
        assert!(h.motion.still > SETTLES && h.trail.len() < 20);
        let seen: Vec<usize> = (0..60).map(|i| h.motion.looks(Gait::Trots, i as f32 * 0.2, 0.0).0).collect();
        assert!(seen.contains(&3) && seen.contains(&0) && !seen.contains(&1));
    }

    #[test]
    fn fliers_fly_and_come_down() {
        let mut m = Motion::default();
        for _ in 0..60 {
            m.moved(Vec2::new(-0.5, 0.0), Gait::Flies, DT);
        }
        assert!(m.up > 5.0 && m.left && (1..3).contains(&m.looks(Gait::Flies, 1.0, 0.0).0));
        for _ in 0..400 {
            m.moved(Vec2::ZERO, Gait::Flies, DT);
        }
        assert!(m.up < 0.1 && m.looks(Gait::Flies, 1.0, 0.0).1 == 0.0);
    }

    #[test]
    fn the_ones_for_sale_keep_to_their_pens() {
        for i in 0..STOCK.len() {
            let r = in_its_pen(i);
            let (x, y) = (pets::PENS[i].0 as f32, pets::PENS[i].1 as f32);
            let (a, b) = r.pen.unwrap();
            for p in [r.at, a, b] {
                assert!(p.x > x + 0.8 && p.x < x + pets::PEN.0 as f32 - 0.8 && p.y > y + 1.0 && p.y < y + pets::PEN.1 as f32 - 1.0, "{}", STOCK[i].name);
            }
        }
        let (x, y, w, h) = (pets::YARD.0 as f32, pets::YARD.1 as f32, pets::YARD.2 as f32, pets::YARD.3 as f32);
        assert!(YARD.0.x > x && YARD.0.y > y && YARD.1.x < x + w && YARD.1.y < y + h - 1.0);
        assert!(crosses(Vec2::new(4.0, 38.0), Vec2::new(19.0, 38.0), POND) && !crosses(Vec2::new(4.0, 32.0), Vec2::new(19.0, 32.0), POND));
    }
}
