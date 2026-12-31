//! How the people of the place get about indoors when nobody's telling them to: along sensible ways
//! round the furniture and through the doorways, at their own pace, to anywhere in the building
//! that can be walked to. They stop at things for a while, sit down, and go over to one another.
//!
//! Shopkeepers have their counters to see to instead ([`super::bar::next_errand`]),
//! and people's own characters only go where they've decided to (`Unit::own_mind`).

use super::bar::ROOM;
use super::residents::{resident_index, RESIDENTS};
use super::seats;
use crate::rng::Rng;
use crate::world::{PlaneGrid, Unit, World};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type Spot = (f32, f32);

/// What somebody who's getting about by themselves has in mind. It isn't saved: they think of
/// something else to do.
#[derive(Clone, Debug, Default)]
pub struct Stroll {
    /// The corners still to go round, the last of them where they're going. In tiles.
    way: Vec<Spot>,
    /// Ticks until they next do something.
    pause: u16,
    /// How fast they're going, in tiles a tick.
    pace: f32,
    /// They sat down of their own accord, so they'll get up of it too.
    sat: bool,
    /// They're on their way up off a seat.
    rising: bool,
}

impl Stroll {
    /// How briskly a shopkeeper's going this time, beside their usual.
    pub(super) fn gait(&self) -> f32 {
        if self.pace > 0.0 { self.pace } else { 1.0 }
    }

    /// Whether a shopkeeper's been long enough at what they're doing, a tick at a time. (A few
    /// seconds, and now and then a good while.)
    pub(super) fn waited(&mut self, rng: &mut Rng) -> bool {
        if self.pause > 0 {
            self.pause -= 1;
            return false;
        }
        self.pause = match rng.range_usize(10) {
            0..=2 => a_while(rng, 6, 20),
            3..=8 => a_while(rng, 20, 60),
            _ => a_while(rng, 70, 140),
        };
        self.pace = 0.8 + rng.next_f32() * 0.35;
        true
    }
}

fn gap(a: Spot, b: Spot) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn tile(p: Spot) -> (usize, usize) {
    (p.0.max(0.0) as usize, p.1.max(0.0) as usize)
}

/// Whether there's floor all the way from `a` to `b`, with room for somebody's shoulders.
fn clear(room: &PlaneGrid, a: Spot, b: Spot) -> bool {
    let far = gap(a, b);
    let (nx, ny) = if far < 0.01 { (0.0, 0.0) } else { ((b.1 - a.1) / far * 0.3, (a.0 - b.0) / far * 0.3) };
    let n = (far / 0.2).ceil().max(1.0) as usize;
    (0..=n).all(|k| {
        let t = k as f32 / n as f32;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        // (Where they are to begin with, and where they've been asked to end up, will do as they are.)
        let side = if k == 0 || k == n { 0.0 } else { 1.0 };
        [-side, 0.0, side].iter().all(|s| x >= 0.0 && y >= 0.0 && room.is_ground((x + nx * s) as usize, (y + ny * s) as usize))
    })
}

/// The way from one spot in a room to another (in tiles): the corners to go round and then the spot
/// itself, or `None` if it can't be walked to. It keeps off the walls and the furniture where
/// there's room to, and goes round whoever's standing about (`folk`).
pub fn way(room: &PlaneGrid, from: Spot, to: Spot, folk: &[Spot]) -> Option<Vec<Spot>> {
    let (w, h) = (room.width, room.height);
    let (start, goal) = (tile(from), tile(to));
    if !room.is_ground(goal.0, goal.1) || start.0 >= w || start.1 >= h {
        return None;
    }
    let in_the_way = |a: Spot, b: Spot| {
        folk.iter().any(|&f| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((f.0 - a.0) * dx + (f.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            // (They can't help being near somebody they set out beside, or are going up to.)
            gap((a.0 + dx * t, a.1 + dy * t), f) < 1.2_f32.min(gap(f, from) - 0.1).min(gap(f, to) - 0.1)
        })
    };
    if clear(room, from, to) && !in_the_way(from, to) {
        return Some(vec![to]);
    }
    // How much each tile is worth going round
    let toll = |x: usize, y: usize| -> u32 {
        let tight = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)].iter().any(|&(x, y)| !room.is_ground(x, y));
        let mid = (x as f32 + 0.5, y as f32 + 0.5);
        let near = folk.iter().any(|&f| gap(f, mid) < 1.3);
        (if tight { 6 } else { 0 }) + (if near { 60 } else { 0 })
    };
    let (si, gi) = (start.1 * w + start.0, goal.1 * w + goal.0);
    let mut cost = vec![u32::MAX; w * h];
    let mut came = vec![usize::MAX; w * h];
    let ahead = |i: usize| {
        let (dx, dy) = ((i % w).abs_diff(goal.0) as u32, (i / w).abs_diff(goal.1) as u32);
        10 * dx.max(dy) + 4 * dx.min(dy)
    };
    let mut open = BinaryHeap::from([Reverse((ahead(si), si))]);
    cost[si] = 0;
    while let Some(Reverse((_, i))) = open.pop() {
        if i == gi {
            break;
        }
        let (x, y) = (i % w, i / w);
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
            // (Never across the corner of something.)
            if !room.is_ground(nx, ny) || (dx != 0 && dy != 0 && !(room.is_ground(nx, y) && room.is_ground(x, ny))) {
                continue;
            }
            let n = ny * w + nx;
            let c = cost[i] + if dx != 0 && dy != 0 { 14 } else { 10 } + toll(nx, ny);
            if c < cost[n] {
                (cost[n], came[n]) = (c, i);
                open.push(Reverse((c + ahead(n), n)));
            }
        }
    }
    if cost[gi] == u32::MAX {
        return None;
    }
    let mut cells = vec![to];
    let mut i = came[gi];
    while i != usize::MAX && i != si {
        cells.push(((i % w) as f32 + 0.5, (i / w) as f32 + 0.5));
        i = came[i];
    }
    cells.push(from);
    cells.reverse();
    // Straight on to the furthest that can be seen from each corner, and no further.
    let mut out = Vec::new();
    let mut at = 0;
    while at + 1 < cells.len() {
        let next = (at + 1..cells.len()).rev().find(|&j| j == at + 1 || (clear(room, cells[at], cells[j]) && !in_the_way(cells[at], cells[j]))).unwrap_or(at + 1);
        out.push(cells[next]);
        at = next;
    }
    Some(out)
}

/// The floor that can be walked to from somewhere, as the middles of its tiles.
fn within_reach(room: &PlaneGrid, from: Spot) -> Vec<Spot> {
    let (w, h) = (room.width, room.height);
    let start = tile(from);
    if !room.is_ground(start.0, start.1) {
        return Vec::new();
    }
    let mut seen = vec![false; w * h];
    seen[start.1 * w + start.0] = true;
    let mut queue = vec![start];
    let mut k = 0;
    while k < queue.len() {
        let (x, y) = queue[k];
        k += 1;
        for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
            if room.is_ground(nx, ny) && !seen[ny * w + nx] {
                seen[ny * w + nx] = true;
                queue.push((nx, ny));
            }
        }
    }
    queue.into_iter().map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect()
}

/// Somewhere to stop: not in a doorway or a narrow gap, nor on the mat inside the front door.
fn out_of_the_way(room: &PlaneGrid, (x, y): Spot) -> bool {
    let (x, y) = tile((x, y));
    let free = |dx: isize, dy: isize| room.is_ground(x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
    let mat = y + 5 > room.height && x.abs_diff(room.width / 2) < 4;
    !mat && (free(-1, 0) || free(1, 0)) && (free(0, -1) || free(0, 1)) && (free(-1, 0) && free(1, 0) || free(0, -1) && free(0, 1))
        && !(!free(-2, 0) && !free(2, 0) && !(free(-1, 0) && free(1, 0)))
}

/// Everywhere in a room there is to stop that can be walked to from somewhere, in tiles.
pub fn stops(room: &PlaneGrid, from: Spot) -> Vec<Spot> {
    within_reach(room, from).into_iter().filter(|&p| out_of_the_way(room, p)).collect()
}

/// One tick along the way they're going, starting off and stopping gently. `false` once there.
fn walk(u: &mut Unit) -> bool {
    let (mut x, mut y) = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
    let Some(&next) = u.stroll.way.first() else { return false };
    let left = gap((x, y), next) + u.stroll.way.windows(2).map(|p| gap(p[0], p[1])).sum::<f32>();
    let mut step = u.stroll.pace.min(0.05 + left * 0.3).min(left);
    while step > 0.0 {
        let Some(&(nx, ny)) = u.stroll.way.first() else { break };
        let far = gap((x, y), (nx, ny));
        if far > step {
            (x, y) = (x + (nx - x) / far * step, y + (ny - y) / far * step);
            break;
        }
        step -= far;
        (x, y) = (nx, ny);
        u.stroll.way.remove(0);
    }
    (u.home_room_x, u.home_room_y) = (x / ROOM.0, y / ROOM.1);
    !u.stroll.way.is_empty()
}

/// Whether it's this resident's bedtime, by the town's clock.
pub fn bedtime(world: &World, u: &Unit) -> bool {
    let Some(r) = resident_index(&u.name).map(|i| &RESIDENTS[i]) else { return false };
    let at = |t: &str| crate::agent::parse_hhmm(t).unwrap_or(0) % 1440;
    let (now, up, down) = (world.clock_minute_of_day(), at(r.wakes), at(r.sleeps));
    if up < down { now < up || now >= down } else { now >= down && now < up }
}

/// How quickly each of them walks, in tiles a tick: children fastest.
fn pace_of(u: &Unit) -> f32 {
    match u.name.as_str() {
        "Timmy" | "Bratty Sally" => 0.3,
        _ => 0.19 + (u.id.wrapping_mul(2_654_435_761) >> 24) as f32 / 255.0 * 0.06,
    }
}

/// Somebody's off somewhere, if it can be walked to.
fn set_off(world: &mut World, ui: usize, room: &PlaneGrid, to: Spot, folk: &[Spot], act: &'static str) -> bool {
    let u = &mut world.units[ui];
    let from = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
    let Some(way) = way(room, from, to, folk) else { return false };
    u.stroll.way = way;
    u.stroll.pace = pace_of(u) * (0.85 + world.rng.next_f32() * 0.35);
    (u.home_target_x, u.home_target_y, u.home_activity) = (to.0 / ROOM.0, to.1 / ROOM.1, act);
    true
}

/// Ticks of doing something: `least` of them, and up to as many more as `most`.
fn a_while(rng: &mut Rng, least: usize, most: usize) -> u16 {
    (least + rng.range_usize(most - least + 1)) as u16
}

const COMFY: [&str; 9] = ["bed", "sofa", "armchair", "booth", "hammock", "sun lounger", "lawn chair", "pew", "bench"];

/// Goes and sits somewhere free: anywhere near by, or for the night on the softest thing there is.
fn sit(world: &mut World, ui: usize, room: &PlaneGrid, at: (usize, usize), folk: &[Spot], night: bool) -> bool {
    let me = &world.units[ui];
    let from = (me.home_room_x * ROOM.0, me.home_room_y * ROOM.1);
    let id = me.id;
    let taken: Vec<u16> = world.units.iter().filter(|u| u.id != id && u.hp > 0.0 && u.inside_home == Some(at)).filter_map(|u| u.seat).collect();
    let mut free: Vec<(f32, u16)> = seats::in_building(world, at)
        .iter()
        .enumerate()
        .filter(|(i, s)| !taken.contains(&(*i as u16)) && (night || s.what != "bed"))
        .map(|(i, s)| {
            let far = gap(from, (s.floor.0 * ROOM.0, s.floor.1 * ROOM.1));
            let soft = COMFY.iter().position(|c| *c == s.what).unwrap_or(COMFY.len());
            (if night { far + soft as f32 * 100.0 } else { far }, i as u16)
        })
        .collect();
    free.sort_by(|a, b| a.0.total_cmp(&b.0));
    if free.is_empty() {
        return false;
    }
    let n = if night { 0 } else { world.rng.range_usize(free.len().min(12)) };
    let s = &seats::in_building(world, at)[free[n].1 as usize];
    if !set_off(world, ui, room, (s.floor.0 * ROOM.0, s.floor.1 * ROOM.1), folk, seats::doing(s.what)) {
        return false;
    }
    let pause = a_while(&mut world.rng, 150, 600);
    let u = &mut world.units[ui];
    if night {
        u.home_activity = "Sleeping soundly";
    }
    u.stroll.way.push((s.at.0 * ROOM.0, s.at.1 * ROOM.1));
    (u.home_target_x, u.home_target_y) = s.at;
    (u.seat, u.stroll.sat, u.stroll.pause) = (Some(free[n].1), true, pause);
    true
}

/// Whether somebody goes about by themselves in there: the residents who haven't a shop to mind,
/// and anybody else who isn't a person's own character.
pub(crate) fn wanders(u: &Unit) -> bool {
    !u.own_mind && u.home_activity != LEAVING
}

/// What somebody's doing on their way out.
pub(crate) const LEAVING: &str = "Heading to the front door";

/// One tick of somebody at a loose end in the building they're in.
pub(crate) fn step(world: &mut World, ui: usize, room: &PlaneGrid, at: (usize, usize)) {
    // Sitting, or on the way to it
    if let Some(s) = seats::seat_of(world, &world.units[ui]) {
        let night = bedtime(world, &world.units[ui]);
        // (Nobody spends the night in a chair with a bed to go to.)
        let to_bed = night && s.what != "bed" && {
            let taken = |i: usize| world.units.iter().any(|o| o.hp > 0.0 && o.inside_home == Some(at) && o.seat == Some(i as u16));
            seats::in_building(world, at).iter().enumerate().any(|(i, b)| b.what == "bed" && !taken(i))
        };
        let u = &mut world.units[ui];
        if !u.stroll.way.is_empty() {
            walk(u);
            return;
        }
        if u.stroll.rising {
            // Up off it, and on the floor in front.
            (u.stroll.rising, u.stroll.sat, u.stroll.pause, u.seat) = (false, false, 8, None);
            (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
            return;
        }
        let (here, seat, floor) = ((u.home_room_x * ROOM.0, u.home_room_y * ROOM.1), (s.at.0 * ROOM.0, s.at.1 * ROOM.1), (s.floor.0 * ROOM.0, s.floor.1 * ROOM.1));
        if gap(here, seat) > 0.02 {
            // Told to sit there, or part of the way down when the world was saved
            let mut round = if gap(here, seat) < 2.0 { Vec::new() } else { way(room, here, floor, &[]).unwrap_or_default() };
            round.push(seat);
            (u.stroll.way, u.stroll.pace) = (round, pace_of(u));
            (u.home_target_x, u.home_target_y) = s.at;
            return;
        }
        (u.home_room_x, u.home_room_y) = s.at;
        if night && !to_bed {
            u.home_activity = "Sleeping soundly";
            u.stroll.pause = 40;
        } else if u.stroll.pause > 0 && !to_bed {
            u.stroll.pause -= 1;
        } else if u.stroll.sat || resident_index(&u.name).is_some() {
            (u.stroll.way, u.stroll.pace, u.stroll.rising) = (vec![floor], pace_of(u), true);
            u.home_activity = LOOKING;
        }
        return;
    }

    let u = &world.units[ui];
    let here = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
    let folk: Vec<Spot> = world
        .units
        .iter()
        .enumerate()
        .filter(|(j, o)| *j != ui && o.hp > 0.0 && o.inside_home == Some(at) && o.seat.is_none() && o.stroll.way.is_empty())
        .map(|(_, o)| (o.home_room_x * ROOM.0, o.home_room_y * ROOM.1))
        .collect();
    let u = &mut world.units[ui];
    // Told to go somewhere else than they were going
    let told = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
    if gap(told, u.stroll.way.last().copied().unwrap_or(here)) > 0.6 {
        (u.stroll.way, u.stroll.pause, u.stroll.pace) = (way(room, here, told, &folk).unwrap_or_default(), 200, pace_of(u));
        if u.stroll.way.is_empty() {
            (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        }
    }
    if !u.stroll.way.is_empty() {
        // Somebody's stopped right in front of them: round they go.
        let next = u.stroll.way[0];
        let ahead = |f: &Spot| gap(*f, here) < 1.6 && gap(*f, here) > 0.5 && ((f.0 - here.0) * (next.0 - here.0) + (f.1 - here.1) * (next.1 - here.1)) > 0.8 * gap(*f, here) * gap(next, here);
        if gap(next, here) > 1.0 && folk.iter().any(ahead) {
            let to = *u.stroll.way.last().unwrap();
            if let Some(round) = way(room, here, to, &folk) {
                u.stroll.way = round;
            }
        }
        if !walk(u) {
            (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        }
        return;
    }
    if u.stroll.pause > 0 {
        u.stroll.pause -= 1;
        return;
    }
    think_of_something(world, ui, room, at, here, &folk);
}

/// Stops where they are for a while, for somebody who's on their way over to them.
pub(crate) fn wait_there(u: &mut Unit) {
    if u.seat.is_none() {
        u.stroll.way.clear();
        u.stroll.pause = 240;
        (u.home_target_x, u.home_target_y, u.home_activity) = (u.home_room_x, u.home_room_y, CHATTING);
    }
}

/// Up off whatever they're sat or lying on, for somebody who's come to talk to them.
pub(crate) fn get_up(world: &mut World, ui: usize) {
    let Some(floor) = seats::seat_of(world, &world.units[ui]).map(|s| s.floor) else { return };
    let u = &mut world.units[ui];
    if u.stroll.way.is_empty() {
        (u.stroll.way, u.stroll.pace, u.stroll.rising) = (vec![(floor.0 * ROOM.0, floor.1 * ROOM.1)], pace_of(u), true);
        u.home_activity = CHATTING;
    }
}

/// Goes over to somebody in the same room to say something to them, if they're up and about.
pub(crate) fn go_over_to(world: &mut World, ui: usize, to: usize) {
    let (me, them) = (&world.units[ui], &world.units[to]);
    let (Some(at), at_ease) = (me.inside_home, me.seat.is_none() && resident_index(&me.name).is_some_and(|i| !super::residents::minds_a_shop(i))) else { return };
    if !at_ease || me.own_mind || them.inside_home != Some(at) {
        return;
    }
    let Some(room) = world.interior_plane(at.0, at.1).filter(|r| r.width >= 60) else { return };
    let place = |u: &Unit| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
    let (here, there) = (place(me), place(them));
    if gap(here, there) < 4.0 {
        return;
    }
    let beside = stops(&room, here).into_iter().filter(|p| (1.8..3.0).contains(&gap(*p, there))).min_by(|a, b| gap(*a, here).total_cmp(&gap(*b, here)));
    if let Some((x, y)) = beside {
        let u = &mut world.units[ui];
        (u.home_target_x, u.home_target_y, u.home_activity) = (x / ROOM.0, y / ROOM.1, CHATTING);
    }
}

const LOOKING: &str = "Having a look round";
const CHATTING: &str = "Having a word";

fn think_of_something(world: &mut World, ui: usize, room: &PlaneGrid, at: (usize, usize), here: Spot, folk: &[Spot]) {
    if bedtime(world, &world.units[ui]) {
        // (With nothing to sit on they nod off standing up, like horses.)
        if !sit(world, ui, room, at, folk, true) {
            (world.units[ui].stroll.pause, world.units[ui].home_activity) = (100, "Sleeping soundly");
        }
        return;
    }
    // Somebody's own character has come up to them: they don't walk off on them, as a rule.
    let company = world.units.iter().any(|o| o.own_mind && o.hp > 0.0 && o.inside_home == Some(at) && gap((o.home_room_x * ROOM.0, o.home_room_y * ROOM.1), here) < 3.2);
    if company && world.rng.chance(0.75) {
        (world.units[ui].stroll.pause, world.units[ui].home_activity) = (a_while(&mut world.rng, 40, 110), CHATTING);
        return;
    }
    let floor = within_reach(room, here);
    let spots = world.home_spots_for(at.0, at.1);
    let near_spot = |p: Spot| {
        spots.iter().map(|s| (gap(p, (s.0 * ROOM.0, s.1 * ROOM.1)), s.2)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|s| s.0 < 5.0).map(|s| s.1)
    };
    let alone = |p: &Spot, by: f32| folk.iter().all(|f| gap(*f, *p) >= by);
    for _ in 0..12 {
        let roll = world.rng.range_usize(100);
        let rng = &mut world.rng;
        // Within so far of somewhere
        let mut pick = |mid: Spot, least: f32, most: f32, by: f32| -> Option<Spot> {
            let some: Vec<Spot> = floor.iter().copied().filter(|p| (least..=most).contains(&gap(*p, mid)) && out_of_the_way(room, *p) && alone(p, by)).collect();
            (!some.is_empty()).then(|| some[rng.range_usize(some.len())])
        };
        let (to, act, stay) = match roll {
            // A step or two, to look at something else
            0..=17 => (pick(here, 0.9, 2.6, 1.4), None, (15, 70)),
            // Over to one of the things there are to do
            18..=39 => {
                let s = spots[(roll * 7 + ui + world.tick_count as usize) % spots.len()];
                let mid = (s.0 * ROOM.0, s.1 * ROOM.1);
                (if gap(mid, here) < 5.0 { None } else { pick(mid, 0.0, 3.0, 1.4) }, Some(s.2), (60, 220))
            }
            // Over to somebody
            40..=53 if !folk.is_empty() => (pick(folk[roll % folk.len()], 1.7, 2.8, 1.6), Some(CHATTING), (50, 180)),
            // A sit down
            54..=65 => {
                if sit(world, ui, room, at, folk, false) {
                    return;
                }
                continue;
            }
            // About the room they're in, or right across the building
            66..=84 => (pick(here, 4.0, 16.0, 1.6), None, (25, 130)),
            _ => (pick(here, 12.0, 200.0, 1.6), None, (25, 130)),
        };
        let Some(to) = to else { continue };
        // (Not all dead centre on their tiles.)
        let to = (to.0 + (world.rng.next_f32() - 0.5) * 0.7, to.1 + (world.rng.next_f32() - 0.5) * 0.5);
        if set_off(world, ui, room, to, folk, act.or(near_spot(to)).unwrap_or(LOOKING)) {
            world.units[ui].stroll.pause = a_while(&mut world.rng, stay.0, stay.1);
            return;
        }
    }
    world.units[ui].stroll.pause = 30;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{home_building, minds_a_shop, tests::{move_everyone_in, town}, RESIDENTS};
    use std::collections::HashSet;

    /// Where somebody's been over a while, and how they got about.
    #[derive(Default)]
    struct Been {
        cells: HashSet<(i32, i32)>,
        stops: HashSet<(i32, i32)>,
        moving: usize,
        far: f32,
        top: f32,
        corners: usize,
        sat: usize,
        touching: usize,
        solid: usize,
    }

    fn watch(world: &mut World, ids: &[u32], ticks: usize, minute: impl Fn(usize) -> u16, sched: &mut crate::AgentScheduler) -> Vec<Been> {
        let mut been: Vec<Been> = ids.iter().map(|_| Been::default()).collect();
        let at = |w: &World, id: u32| w.units.iter().find(|u| u.id == id).map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1, u.seat.is_some(), u.inside_home)).unwrap();
        let mut last: Vec<_> = ids.iter().map(|&id| (at(world, id), (0.0f32, 0.0f32))).collect();
        for t in 0..ticks {
            if t % 10 == 0 {
                sched.step(world, 1_700_000_000 + t as i64 / 10, minute(t));
            }
            world.tick();
            let now: Vec<_> = ids.iter().map(|&id| at(world, id)).collect();
            for (i, b) in been.iter_mut().enumerate() {
                let ((x0, y0, ..), (px, py)) = last[i];
                let (x, y, sat, home) = now[i];
                let (dx, dy) = (x - x0, y - y0);
                let d = dx.hypot(dy);
                b.solid += (!sat && home.and_then(|(hx, hy)| world.interior_plane(hx, hy)).is_some_and(|r| !r.is_ground_norm(x / ROOM.0, y / ROOM.1))) as usize;
                b.sat += sat as usize;
                b.cells.insert((x as i32, y as i32));
                if d > 0.004 {
                    b.moving += 1;
                    b.far += d;
                    b.top = b.top.max(d);
                    let turn = (dx * px + dy * py) / (d * px.hypot(py)).max(1e-6);
                    if px.hypot(py) > 0.004 && turn < 0.76 {
                        b.corners += 1;
                    }
                } else {
                    b.stops.insert((x as i32 / 2, y as i32 / 2));
                }
                if now.iter().enumerate().any(|(j, o)| j != i && o.3 == home && (o.0 - x).hypot(o.1 - y) < 0.8) {
                    b.touching += 1;
                }
                last[i] = (now[i], (dx, dy));
            }
        }
        been
    }

    #[test]
    fn everybody_gets_about_and_nobody_gets_stuck() {
        let mut world = town();
        let (mut sched, ids) = move_everyone_in(&mut world);
        let ticks = 24_000;
        let been = watch(&mut world, &ids, ticks, |_| 13 * 60, &mut sched);
        for (i, b) in been.iter().enumerate() {
            let name = RESIDENTS[i].name;
            assert!(b.top < 0.5, "{name} goes too fast to be walking: {} tiles in a tick", b.top);
            assert!((25..=80).contains(&(b.moving * 100 / ticks)), "{name} walks {}% of the time", b.moving * 100 / ticks);
            assert!(b.corners as f32 / b.far < 0.08, "{name} turns {} times in {} tiles", b.corners, b.far);
            assert!(b.touching * 100 / ticks < 3, "{name} stands in somebody {}% of the time", b.touching * 100 / ticks);
            if minds_a_shop(i) {
                assert!(b.stops.len() >= 12, "{name} only stands in {} places", b.stops.len());
                continue;
            }
            let (hx, hy) = home_building(&world, i).unwrap();
            let room = world.interior_plane(hx, hy).unwrap();
            let open = stops(&room, (40.5, 45.5));
            let near = open.iter().filter(|p| b.cells.iter().any(|c| (c.0 as f32 + 0.5 - p.0).abs() < 2.2 && (c.1 as f32 + 0.5 - p.1).abs() < 2.2)).count();
            assert!(near * 100 / open.len() >= 65, "{name} only gets to {}% of the {}", near * 100 / open.len(), RESIDENTS[i].home);
            assert!(b.stops.len() >= 40, "{name} only stands in {} places", b.stops.len());
            assert!(b.sat > 0, "{name} never sits down");
            assert!(b.solid == 0, "{name} walked through the furniture");
        }
    }

    #[test]
    fn they_settle_down_for_the_night_and_get_up_in_the_morning() {
        let mut world = town();
        let (mut sched, ids) = move_everyone_in(&mut world);
        watch(&mut world, &ids, 1_500, |_| 13 * 60, &mut sched);
        watch(&mut world, &ids, 3_000, |_| 4 * 60, &mut sched);
        let night = watch(&mut world, &ids, 600, |_| 4 * 60, &mut sched);
        for (i, b) in night.iter().enumerate().filter(|(i, _)| !minds_a_shop(*i)) {
            assert_eq!((b.moving, b.sat), (0, 600), "{} is up and about at four in the morning", RESIDENTS[i].name);
        }
        let asleep = |who: &str| crate::village::at_home::asleep(&world, world.units.iter().find(|u| u.name == who).unwrap());
        for who in ["Alex", "Ashley", "Money Bags Mel", "Pretentious Pete", "Robert"] {
            assert!(asleep(who), "{who} has a bed to go to");
        }
        let day = watch(&mut world, &ids, 3_000, |_| 13 * 60, &mut sched);
        for (i, b) in day.iter().enumerate() {
            assert!(b.moving > 300, "{} never got up", RESIDENTS[i].name);
        }
    }

    #[test]
    fn a_way_goes_round_things_and_not_through_them() {
        let room = crate::village_interiors::village_interior_plane("Elementary School").unwrap();
        let open = stops(room, (40.5, 45.5));
        for k in 0..300 {
            let (a, b) = (open[k * 37 % open.len()], open[k * 101 % open.len()]);
            let mut at = a;
            for p in way(room, a, b, &[]).expect("everywhere there is to stop can be got to") {
                let n = (gap(at, p) / 0.1).ceil().max(1.0) as usize;
                for j in 0..=n {
                    let t = j as f32 / n as f32;
                    let q = tile((at.0 + (p.0 - at.0) * t, at.1 + (p.1 - at.1) * t));
                    assert!(room.is_ground(q.0, q.1), "through something at {q:?}, from {a:?} to {b:?}");
                }
                at = p;
            }
            assert_eq!(at, b);
        }
        assert!(way(room, open[0], (0.5, 0.5), &[]).is_none());
    }

    #[test]
    #[ignore = "prints how everybody gets about, for looking at"]
    fn preview_wandering() {
        let mut world = town();
        let (mut sched, ids) = move_everyone_in(&mut world);
        let ticks = 18_000;
        let been = watch(&mut world, &ids, ticks, |_| 13 * 60, &mut sched);
        println!("{:<18}{:>7}{:>7}{:>8}{:>7}{:>7}{:>9}{:>6}{:>7}", "half an hour", "floor", "stops", "moving", "speed", "top", "corners", "sat", "touch");
        for (i, b) in been.iter().enumerate() {
            let (hx, hy) = home_building(&world, i).unwrap();
            let room = world.interior_plane(hx, hy).unwrap();
            let open: Vec<_> = (0..room.width * room.height).map(|c| (c % room.width, c / room.width)).filter(|&(x, y)| room.is_ground(x, y)).collect();
            let near = open.iter().filter(|&&(x, y)| b.cells.iter().any(|c| (c.0 - x as i32).abs() <= 1 && (c.1 - y as i32).abs() <= 1)).count();
            println!(
                "{:<18}{:>6}%{:>7}{:>7}%{:>7.2}{:>7.2}{:>9.1}{:>5}%{:>6}%",
                RESIDENTS[i].name, near * 100 / open.len(), b.stops.len(), b.moving * 100 / ticks, b.far / b.moving.max(1) as f32, b.top,
                b.corners as f32 * 100.0 / b.far.max(1.0), b.sat * 100 / ticks, b.touching * 100 / ticks
            );
        }
    }

    /// How much of somebody's top half can be seen, stood in a room, out of a hundred.
    fn in_sight(fronts: &[crate::village_interiors::RoomFront], (x, y): (f32, f32)) -> usize {
        let (x0, y0) = ((x * 16.0) as usize - 6, (y * 16.0) as usize - 27);
        let hid = (0..12 * 22)
            .filter(|i| {
                let (px, py) = (x0 + i % 12, y0 + i / 12);
                fronts.iter().any(|f| {
                    f.row > y as usize && px >= f.at.0 && py >= f.at.1 && px < f.at.0 + f.size.0 && py < f.at.1 + f.size.1
                        && f.px[(py - f.at.1) * f.size.0 + px - f.at.0][3] > 100
                })
            })
            .count();
        100 - hid * 100 / (12 * 22)
    }

    #[test]
    #[ignore = "prints where each shopkeeper can be seen behind the counter, for looking at"]
    fn preview_in_sight() {
        for (shop, (x0, y0, x1, y1)) in [
            ("Loggers Bar", (5.6, 5.6, 28.4, 8.92)), ("Auction House", (31.7, 8.0, 48.3, 11.92)), ("Pioneer Bank", (24.2, 5.6, 53.9, 8.92)),
            ("Redwood Coffee", (24.7, 6.6, 55.3, 8.92)), ("Car Dealership", (33.6, 9.0, 46.4, 13.92)), ("General Store", (25.7, 6.6, 41.3, 9.92)),
            ("Gun Shop", (22.7, 5.6, 54.3, 8.92)), ("Construction Company", (30.7, 7.0, 49.3, 10.92)), ("Stowaway Storage", (30.7, 7.0, 49.3, 10.92)),
            ("The Muddy Paw", (31.7, 7.2, 48.3, 10.92)), ("Mercy Hospital", (31.7, 7.2, 48.3, 10.92)),
        ] {
            let (_, _, _, fronts) = crate::village_interiors::village_room_and_fronts(shop).unwrap();
            println!("{shop}: from {x0}, a mark every half tile of standing at the counter");
            let mut y: f32 = y1 - 0.02;
            while y > y0 {
                let row: String = (0..((x1 - x0) * 2.0) as usize).map(|k| match in_sight(&fronts, (x0 + k as f32 * 0.5, y)) { 95.. => '#', 75.. => '+', 40.. => '-', _ => '.' }).collect();
                println!("  {y:>5.1} {row}");
                y -= 1.0;
            }
        }
    }
}
