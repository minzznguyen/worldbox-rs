//! The health of people's own characters (`Unit::own_mind`): it wears down and stays down, it comes
//! back only slowly by itself, and when there's none left they aren't done for: they're carried to a
//! bed at Mercy Hospital ([`super::hospital`]) and come round there.
//!
//! Everybody else's health is the world's own business, as it always was.

use super::{at_home, bar, car_lot, hospital, seats};
use crate::world::{Unit, World};

/// What somebody with no health left has, so that they're still there to be carried.
pub const NONE_LEFT: f32 = 0.1;
/// Less than this is none: it's what's shown as 0.
const EMPTY: f32 = 0.5;
/// How much of their health they come round with.
pub const COME_ROUND: f32 = 0.5;
/// What comes back by itself, a minute: up and about, and lying in a bed.
pub const A_MINUTE: f32 = 1.0;
pub const A_MINUTE_IN_BED: f32 = 10.0;
const TICKS_A_MINUTE: f32 = 1200.0;

/// What a drink takes out of somebody who's drunk already, and what passing out does.
pub const DRUNK_COSTS: f32 = 10.0;
pub const PASSING_OUT_COSTS: f32 = 20.0;

impl Unit {
    /// Out of health, and waiting to be carried to the hospital.
    pub fn is_down(&self) -> bool {
        self.own_mind && self.hp < EMPTY
    }
}

/// How much of somebody's health comes back in a tick, where anybody else would get back `usual`.
pub(crate) fn mends(world: &World, u: &Unit, usual: f32) -> f32 {
    match u {
        u if !u.own_mind => usual,
        u if u.is_down() => 0.0,
        u if at_home::asleep(world, u) => A_MINUTE_IN_BED / TICKS_A_MINUTE,
        _ => A_MINUTE / TICKS_A_MINUTE,
    }
}

/// Takes health off somebody, down to nothing. (Only their own character can run out of it this way.)
pub(crate) fn wear(u: &mut Unit, by: f32) {
    let least = if u.own_mind { NONE_LEFT } else { by.min(u.hp) };
    u.hp = (u.hp - by).max(least);
}

/// Takes the dead out of the world. People's own characters are never among them.
pub(crate) fn bury(world: &mut World) {
    for u in world.units.iter_mut().filter(|u| u.own_mind) {
        // (`max` has NaN come out as what's left, too.)
        u.hp = u.hp.max(NONE_LEFT);
    }
    world.units.retain(|u| u.hp > 0.0);
}

/// Whether this is somewhere out on the map, with its hospital back in town: whoever's down here is
/// for whoever keeps the map to take there.
pub fn out_on_the_map(world: &World) -> bool {
    hospital::shop_at(world).is_none() && world.land.spot().is_some_and(|s| !s.is_town())
}

/// Has somebody who's run out of health come round: in a bed at the hospital, if this world has one,
/// and where they are if it hasn't. What's to be told about it.
pub fn come_round(world: &mut World, unit_id: u32) -> Option<String> {
    let ui = world.units.iter().position(|u| u.id == unit_id && u.is_down())?;
    let name = world.units[ui].name.clone();
    world.units[ui].hp = (world.units[ui].max_hp * COME_ROUND).max(1.0);
    let Some(at) = hospital::shop_at(world) else {
        world.push_event(format!("* {name} ran out of health and came round again."));
        return Some(format!("{name} ran out of health and blacked out, and has come round with half of it back. Food and a lie down bring back the rest."));
    };
    // (Their car goes back where it's kept: they came in on a stretcher.)
    seats::get_down(world, ui);
    car_lot::put_away(world, unit_id);
    let quiet = world.events.len();
    // (Drunk or not, they're carried. They sleep it off there.)
    let out = std::mem::take(&mut world.units[ui].out_until);
    let u = &mut world.units[ui];
    (u.inside_home, u.active_anim, u.hold_ticks, u.smoke_until) = (None, None, 0, 0);
    let inside = world.enter_home(unit_id, at.0, at.1);
    world.units[ui].out_until = out;
    world.events.truncate(quiet);
    world.push_event(format!("* {name} was carried into {}.", hospital::SHOP));
    if !inside {
        return Some(format!("{name} ran out of health and blacked out, and has come round with half of it back."));
    }
    let bed = seats::take_any(world, unit_id, "bed").ok().and_then(|_| seats::seat_of(world, &world.units[ui]));
    if let Some(bed) = bed {
        let u = &mut world.units[ui];
        (u.home_room_x, u.home_room_y) = bed.at;
        (u.home_target_x, u.home_target_y) = bed.at;
    }
    let said = hospital::welcome(world, &name);
    let asleep = if bar::state(&world.units[ui]) == "passed out" { " They're still out cold." } else { "" };
    Some(format!(
        "{name} ran out of health and woke up in {} at {}. {said} They have half their health back: Jojo patches up the rest for {} coins, or food and rest will.{asleep}",
        if bed.is_some() { "a bed" } else { "a chair" },
        hospital::SHOP,
        hospital::PATCHING
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::{grocer, smokes};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    fn with_guest(world: &str) -> (World, AgentScheduler, u32) {
        let mut world = World::generate_for_world_id(world, 7);
        let mut sched = AgentScheduler::new();
        let id = sched.register_character(&mut world, "g".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == id).unwrap().own_mind = true;
        (world, sched, id)
    }

    fn guest(w: &World, id: u32) -> &Unit {
        w.units.iter().find(|u| u.id == id).expect("still in the world")
    }

    fn ail(w: &mut World, id: u32, hp: f32) {
        w.units.iter_mut().find(|u| u.id == id).unwrap().hp = hp;
    }

    #[test]
    fn whoever_runs_out_wakes_up_on_the_ward() {
        let (mut w, mut sched, id) = with_guest("norcal-town");
        let far = w.custom_structures.iter().find(|c| c.name == "Pioneer Bank").map(|c| (c.x, c.y)).unwrap();
        assert!(sched.walk(&mut w, "g", far));
        w.units.iter_mut().find(|u| u.id == id).unwrap().cars = 1;
        // However hard they're hit.
        ail(&mut w, id, -40.0);
        w.tick();
        assert!(guest(&w, id).is_down() && guest(&w, id).hp > 0.0);
        assert!(bar::cant_move(guest(&w, id), NOW).unwrap().contains("out of health"));
        sched.step(&mut w, NOW, 600);
        let u = guest(&w, id);
        assert!(hospital::in_shop(&w, u) && at_home::asleep(&w, u) && !sched.walking("g"));
        assert_eq!(u.hp, u.max_hp * COME_ROUND);
        let told = sched.came_round();
        assert!(told.len() == 1 && told[0].0 == "g" && told[0].1.contains("woke up in a bed at Mercy Hospital"), "{told:?}");
        assert!(sched.came_round().is_empty());
        // And there they stay, till they're told to do something else.
        for i in 0..600 {
            sched.step(&mut w, NOW + i / 10, 600);
            w.tick();
        }
        assert!(hospital::in_shop(&w, guest(&w, id)) && sched.came_round().is_empty());
        assert!(hospital::treat(&mut w, id, 50, NOW).is_ok() && !hospital::hurt(guest(&w, id)));
        assert!(hospital::leave(&mut w, id, NOW).is_ok());
    }

    #[test]
    fn it_comes_back_slowly_and_quicker_in_bed() {
        let (mut w, _, id) = with_guest("norcal-town");
        let minute = |w: &mut World| {
            ail(w, id, 40.0);
            for _ in 0..1200 {
                w.tick();
            }
            guest(w, id).hp - 40.0
        };
        let about = minute(&mut w);
        assert!((about - A_MINUTE).abs() < 0.1, "{about}");
        ail(&mut w, id, 0.0);
        come_round(&mut w, id).unwrap();
        let lying = minute(&mut w);
        assert!((lying - A_MINUTE_IN_BED).abs() < 0.5, "{lying}");
        // Everybody else is as quick to mend as ever.
        let at = (guest(&w, id).x, guest(&w, id).y + 1.0);
        let other = w.spawn_unit(Race::Human, at.0, at.1, Traits(Traits::IMMORTAL)).unwrap();
        ail(&mut w, other, 1.0);
        for _ in 0..100 {
            w.tick();
        }
        assert!(guest(&w, other).hp > 10.0);
    }

    #[test]
    fn smoke_and_drink_can_empty_it() {
        let (mut w, mut sched, id) = with_guest("norcal-town");
        grocer::buy(&mut w, id, "cigarettes", 1, 50, NOW).unwrap_err();
        let store = w.custom_structures.iter().find(|c| c.name == "General Store").map(|c| (c.x, c.y)).unwrap();
        assert!(w.enter_home(id, store.0, store.1));
        grocer::buy(&mut w, id, "cigarettes", 1, 50, NOW).unwrap();
        ail(&mut w, id, smokes::COSTS + 0.3);
        assert!(smokes::smoke(&mut w, id, NOW).unwrap().contains("the last of their health"));
        assert!(smokes::smoke(&mut w, id, NOW + 90).is_err());
        sched.step(&mut w, NOW, 600);
        assert!(hospital::in_shop(&w, guest(&w, id)) && !smokes::smoking(guest(&w, id), NOW));

        // Passed out from it, they're carried there all the same and sleep it off.
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        bar::pack(&mut w, ui, 0, 1).unwrap();
        (w.units[ui].drinks, w.units[ui].drink_at, w.units[ui].hp) = (bar::LIMIT, NOW, 15.0);
        bar::drink_carried(&mut w, id, "", NOW).unwrap();
        assert!(w.units[ui].is_down());
        sched.step(&mut w, NOW + 1, 600);
        assert!(at_home::asleep(&w, guest(&w, id)) && bar::state(guest(&w, id)) == "passed out");
        assert!(sched.came_round().last().unwrap().1.contains("out cold"));
    }

    #[test]
    fn with_no_hospital_they_come_round_where_they_are() {
        let (mut w, mut sched, id) = with_guest("norcal-town");
        w.custom_structures.retain(|c| c.name != hospital::SHOP);
        assert!(hospital::shop_at(&w).is_none());
        ail(&mut w, id, 0.0);
        w.tick();
        sched.step(&mut w, NOW, 600);
        assert!(!guest(&w, id).is_down());
        assert!(sched.came_round()[0].1.contains("come round"));

        // Out on the map (in the casinos' town as well), they lie there till they're taken to the one in town.
        for area in ["norcal-town__river-bend", "norcal-town__silver-creek"] {
            let (mut w, mut sched, id) = with_guest(area);
            ail(&mut w, id, 0.0);
            for _ in 0..20 {
                w.tick();
                sched.step(&mut w, NOW, 600);
            }
            assert!(guest(&w, id).is_down() && sched.came_round().is_empty(), "{area}");
        }
    }
}
