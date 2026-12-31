//! Cigarettes as they're drawn: the one at somebody's lips, its end glowing when they take a drag,
//! and the smoke, which stays where it was breathed out and drifts up as they walk on.
//!
//! Who has one lit is the world's business ([`smokes`]): the rest's only ever made up here.

use std::collections::HashMap;

use bevy::prelude::*;
use worldbox_core::village::{at_home, smokes};

use crate::buildings::active_expanded_home;
use crate::render::THIN;
use crate::sprites::{make_rgba_image, UnitVisualPool, INDOORS_SCALE};
use crate::SandboxRes;

/// From one drag to the next, and how much of that's the drag itself, in seconds.
const EVERY: f32 = 5.5;
const DRAG: f32 = 1.1;
/// Where their lips are from the middle of them, as far as they stick out to the side.
const LIPS: Vec2 = Vec2::new(2.7, 1.7);
/// One dot of the pictures, in a character's units.
const DOT: f32 = 0.43;
const MOST_PUFFS: usize = 60;

/// What's been seen of somebody's smoking, to know when they've lit another.
#[derive(Debug, Default, Clone, Copy)]
struct Smoking {
    /// When the last one they lit is out (`None` before the first look).
    until: Option<i64>,
    /// When this one was lit, by the page's clock.
    since: Option<f32>,
}

impl Smoking {
    /// Looks at them again at `now` (seconds): how long they've been at it, if they are.
    fn look(&mut self, until: i64, now: f32) -> Option<f32> {
        if self.until.is_some_and(|was| until > was) {
            self.since = Some(now);
        } else if self.until.is_some_and(|was| until < was) {
            self.since = None;
        }
        self.until = Some(until);
        let t = now - self.since?;
        if t >= smokes::BURNS_SECS as f32 {
            self.since = None;
            return None;
        }
        Some(t)
    }
}

/// Whether they're drawing on it `t` seconds after lighting it.
fn dragging(t: f32) -> bool {
    t % EVERY < DRAG
}

struct Smoker {
    name: String,
    seen: Smoking,
    /// The cigarette, and what's on show of it: glowing, and to the left.
    stick: Option<(Entity, bool, bool)>,
    was_dragging: bool,
    /// Puffs still to come of this breath, and when the next is.
    breath: u8,
    next: f32,
    wisp: f32,
}

struct Puff {
    e: Entity,
    at: Vec2,
    drift: Vec2,
    z: f32,
    age: f32,
    lasts: f32,
    size: f32,
    room: Option<(usize, usize)>,
}

#[derive(Resource, Default)]
pub struct Smoke {
    who: HashMap<u32, Smoker>,
    puffs: Vec<Puff>,
    /// The cigarette, glowing and not, and a puff of smoke.
    pictures: Option<([Handle<Image>; 2], Handle<Image>)>,
}

fn pictures(images: &mut Assets<Image>) -> ([Handle<Image>; 2], Handle<Image>) {
    let mut stick = |ember: [u8; 4], tip: [u8; 4]| {
        let (o, f, w) = ([44, 26, 24, 255], [214, 146, 74, 255], [255, 252, 244, 255]);
        make_rgba_image(images, 7, 3, vec![o, o, o, o, o, o, [0; 4], f, w, w, w, ember, tip, o, o, o, o, o, o, o, [0; 4]])
    };
    let sticks = [stick([200, 82, 40, 255], [96, 84, 80, 255]), stick([255, 196, 72, 255], [255, 92, 32, 255])];
    // A round puff, a little darker underneath
    let mut px = vec![[0u8; 4]; 49];
    for y in 0..7i32 {
        for x in 0..7i32 {
            let far = (x - 3).pow(2) + (y - 3).pow(2);
            if far <= 10 {
                px[(y * 7 + x) as usize] = if y >= 4 && far >= 4 { [176, 178, 190, 235] } else { [238, 240, 246, 255] };
            }
        }
    }
    (sticks, make_rgba_image(images, 7, 7, px))
}

/// Draws whoever's smoking at it. (After the people: it goes by where those are.)
pub fn sync_smoke(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    people: Res<UnitVisualPool>,
    mut images: ResMut<Assets<Image>>,
    mut all: ResMut<Smoke>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
    mut sp_q: Query<&mut Sprite>,
) {
    let all = &mut *all;
    let world = &sandbox.world;
    let (dt, now) = (time.delta_secs().min(0.1), time.elapsed_secs());
    let open = active_expanded_home(&sandbox);
    let (sticks, cloud) = all.pictures.get_or_insert_with(|| pictures(&mut images)).clone();

    for u in world.units.iter() {
        // (Most people never do.)
        if u.smoke_until == 0 && !all.who.contains_key(&u.id) && !u.own_mind {
            continue;
        }
        let s = all.who.entry(u.id).or_insert_with(|| Smoker { name: u.name.clone(), seen: Smoking::default(), stick: None, was_dragging: false, breath: 0, next: 0.0, wisp: 0.0 });
        if s.name != u.name {
            (s.name, s.seen) = (u.name.clone(), Smoking::default());
        }
        let lit = s.seen.look(u.smoke_until, now);
        let them = people.map.get(&u.id).filter(|v| v.name == u.name);
        let (Some(t), Some(them), false) = (lit, them, u.is_out() || u.hp <= 0.0 || at_home::asleep(world, u)) else {
            if let Some((e, ..)) = s.stick.take() {
                commands.entity(e).despawn_recursive();
            }
            continue;
        };
        let indoors = u.inside_home.is_some();
        let seen = vis_q.get(them.root).is_ok_and(|v| *v != Visibility::Hidden) && if indoors { open == u.inside_home } else { open.is_none() };
        let grown = if indoors { INDOORS_SCALE } else { 1.0 };
        let Ok(at) = tf_q.get(them.root).map(|t| t.translation) else { continue };
        let bob = tf_q.get(them.body).map_or(0.0, |t| t.translation.y);
        let (left, drag) = (them.facing_left, dragging(t));
        let dir = if left { -1.0 } else { 1.0 };
        let lips = at.truncate() + Vec2::new(dir * LIPS.x, LIPS.y + bob) * grown;

        let size = Vec2::new(7.0, 3.0) * DOT * grown;
        let place = lips.extend(at.z + 0.06 * THIN);
        match &mut s.stick {
            Some((e, glows, was_left)) => {
                if (*glows, *was_left) != (drag, left) {
                    if let Ok(mut sp) = sp_q.get_mut(*e) {
                        (sp.image, sp.flip_x) = (sticks[drag as usize].clone(), left);
                        (*glows, *was_left) = (drag, left);
                    }
                }
                if let Ok(mut sp) = sp_q.get_mut(*e) {
                    sp.custom_size = Some(size);
                }
                if let Ok(mut tf) = tf_q.get_mut(*e) {
                    tf.translation = place;
                }
                if let Ok(mut v) = vis_q.get_mut(*e) {
                    v.set_if_neq(if seen { Visibility::Visible } else { Visibility::Hidden });
                }
            }
            None => {
                let sprite = Sprite { image: sticks[drag as usize].clone(), custom_size: Some(size), flip_x: left, ..default() };
                s.stick = Some((commands.spawn((sprite, Transform::from_translation(place), Visibility::Hidden)).id(), drag, left));
                (s.breath, s.was_dragging, s.wisp) = (0, false, now);
            }
        }

        // A breath out after every drag, and a wisp off the end in between
        if s.was_dragging && !drag {
            (s.breath, s.next) = (5, now);
        }
        s.was_dragging = drag;
        if !seen {
            continue;
        }
        let wobble = ((now * 7.3 + u.id as f32).sin(), (now * 4.1).cos());
        let mut puff = |from: Vec2, drift: Vec2, lasts: f32, size: f32| {
            if all.puffs.len() < MOST_PUFFS {
                let z = at.z + 0.09 * THIN;
                let sprite = Sprite { image: cloud.clone(), custom_size: Some(Vec2::splat(size * grown)), color: Color::srgba(1.0, 1.0, 1.0, 0.0), ..default() };
                let e = commands.spawn((sprite, Transform::from_translation(from.extend(z)))).id();
                all.puffs.push(Puff { e, at: from, drift: drift * grown, z, age: 0.0, lasts, size: size * grown, room: u.inside_home });
            }
        };
        if s.breath > 0 && now >= s.next {
            (s.breath, s.next) = (s.breath - 1, now + 0.13);
            puff(lips + Vec2::new(dir * 1.2, 0.0) * grown, Vec2::new(dir * (3.4 + wobble.0), 2.6 + wobble.1), 2.4, 2.4);
        } else if !drag && now >= s.wisp {
            s.wisp = now + 0.7;
            puff(lips + Vec2::new(dir * 1.8, 0.6) * grown, Vec2::new(wobble.0 * 0.8, 4.2), 1.5, 1.0);
        }
    }
    all.who.retain(|id, s| {
        let here = world.units.iter().any(|u| u.id == *id);
        if let (false, Some((e, ..))) = (here, s.stick) {
            commands.entity(e).despawn_recursive();
        }
        here
    });

    all.puffs.retain_mut(|p| {
        p.age += dt;
        let k = p.age / p.lasts;
        if k >= 1.0 || p.room != open {
            commands.entity(p.e).despawn_recursive();
            return false;
        }
        // (Slowing as it goes, except upward)
        p.at += Vec2::new(p.drift.x * (1.0 - k), p.drift.y) * dt;
        if let Ok(mut tf) = tf_q.get_mut(p.e) {
            tf.translation = p.at.extend(p.z);
        }
        if let Ok(mut sp) = sp_q.get_mut(p.e) {
            sp.custom_size = Some(Vec2::splat(p.size * (0.7 + 1.1 * k)));
            sp.color = Color::srgba(1.0, 1.0, 1.0, 0.72 * (1.0 - k) * (p.age / 0.12).min(1.0));
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_burns_down_and_another_can_be_lit() {
        let mut s = Smoking::default();
        assert_eq!(s.look(500, 1.0), None, "lit before anybody was looking");
        assert_eq!(s.look(560, 2.0), Some(0.0));
        assert!(s.look(560, 30.0).is_some());
        assert_eq!(s.look(560, 2.0 + smokes::BURNS_SECS as f32), None);
        assert_eq!(s.look(700, 60.0), Some(0.0));
        assert_eq!(s.look(0, 61.0), None, "put out");
        assert_eq!(s.look(0, 62.0), None);
        let drags = (0..450).filter(|i| dragging(*i as f32 * 0.1) && !dragging((*i as f32 - 1.0).max(0.0) * 0.1 + if *i == 0 { DRAG } else { 0.0 })).count();
        assert!((6..=10).contains(&drags), "{drags}");
    }
}
