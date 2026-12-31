//! Cigarettes: Gwen keeps them behind the counter at the General Store, ten to a pack, and they're
//! bought and carried like anything else she sells ([`super::grocer`]). One's lit anywhere, indoors
//! or out, and burns for a while as they go about; each costs some health.
//!
//! How one looks from moment to moment (the drags, the smoke) is only made up by the drawing.

use super::bar::{self, plain};
use super::{at_home, grocer, Canvas};
use crate::world::{Unit, World};

/// What's on the pack.
pub const NAME: &str = "Old Stump Cigarettes";
/// How long one lasts, in seconds.
pub const BURNS_SECS: i64 = 45;
/// What one costs whoever smokes it, in health. (For somebody's own character it can be the last of
/// it: see [`super::health`].)
pub const COSTS: f32 = 5.0;

/// Whether what's said has cigarettes in it, by any of their names and however they're spelled.
pub fn named_in(said: &str) -> bool {
    let line = plain(said);
    let mut words = line.split_whitespace();
    line.contains("old stump") || words.any(|w| matches!(w, "smoke" | "smokes" | "tobacco") || ["ciga", "cigg", "cigs", "cige", "cigi"].iter().any(|c| w.starts_with(c)) || w == "cig")
}

/// Whether they've one lit.
pub fn smoking(u: &Unit, now: i64) -> bool {
    u.smoke_until > now
}

/// Lights one they're carrying, wherever they are.
pub fn smoke(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let idx = grocer::stock_of(NAME).ok_or("There aren't any.")?;
    if at_home::asleep(world, &world.units[ui]) {
        return Err(format!("{} is in bed. Have them get up first.", world.units[ui].name));
    }
    let u = &mut world.units[ui];
    if !grocer::carried(u).iter().any(|c| c.0 == idx) {
        return Err(format!("{} doesn't have any cigarettes. Gwen sells them at the General Store, {} coins a pack.", u.name, grocer::STOCK[idx].price));
    }
    if smoking(u, now) {
        return Err(format!("{} still has one lit.", u.name));
    }
    let left = grocer::use_up(u, idx)?;
    u.smoke_until = now + BURNS_SECS;
    super::health::wear(u, COSTS);
    let last = if u.is_down() { format!(" That was the last of their health: {} keels over.", u.name) } else { String::new() };
    Ok(format!("{} lit a cigarette. {}{last}", u.name, if left > 0 { format!("{left} left.") } else { "That was the last one.".to_string() }))
}

/// Puts out the one they've lit.
pub fn put_out(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    if !smoking(u, now) {
        return Err(format!("{} isn't smoking.", u.name));
    }
    u.smoke_until = 0;
    Ok(format!("{} put the cigarette out.", u.name))
}

/// A pack with a few standing out of the top, and a tree stump on the front.
pub(super) fn draw() -> String {
    // 1 outline, 2 pack, 3 its light side, 4 its dark side, 5 paper, 6 filter, 7 label, 8 stump, 9 rings
    let mut c = Canvas::new(16, 16, &["#1c1418", "#a83427", "#cf5a42", "#7a2019", "#fff8e8", "#d99a4e", "#f3e2b8", "#7a4a26", "#c98d52"]);
    for (x, top) in [(5, 2), (7, 1), (9, 3)] {
        c.rect(x, top, 2, 6, 6);
        c.vline(x, top, top + 4, 9);
    }
    c.rect(3, 5, 10, 10, 2);
    c.vline(3, 5, 14, 3);
    c.vline(12, 5, 14, 4);
    c.hline(3, 12, 5, 5);
    c.rect(4, 7, 8, 6, 7);
    c.rect(6, 9, 4, 3, 8);
    c.hline(5, 10, 12, 8);
    c.hline(6, 9, 9, 9);
    c.hline(7, 8, 8, 9);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    #[test]
    fn a_pack_is_bought_and_smoked_one_at_a_time() {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let id = sched.register_character(&mut world, "g".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        let at = world.units.iter().position(|u| u.id == id).unwrap();
        world.units[at].traits = Traits(Traits::IMMORTAL);
        assert!(smoke(&mut world, id, NOW).unwrap_err().contains("Gwen sells them"));
        assert!(grocer::buy(&mut world, id, "cigarettes", 1, 9, NOW).unwrap_err().contains("10 coins"));
        let got = grocer::buy(&mut world, id, "some ciggaretes", 1, 50, NOW).unwrap();
        assert_eq!((got.cost, got.text.contains("a pack of Old Stump Cigarettes")), (10, true), "{}", got.text);
        let has = |w: &World| grocer::carried(&w.units[at]).first().map_or(0, |c| c.1);
        assert_eq!(has(&world), 10);
        // They aren't food, whatever else there is
        assert!(grocer::carrying(&world.units[at], "").is_none() && grocer::carrying(&world.units[at], "a snack").is_none());
        let hp = world.units[at].hp;
        assert!(smoke(&mut world, id, NOW).unwrap().contains("9 left"));
        assert!(smoking(&world.units[at], NOW) && world.units[at].hp == hp - COSTS);
        assert!(smoke(&mut world, id, NOW + 5).unwrap_err().contains("still has one lit"));
        let again = World::from_snapshot_bytes(&world.to_snapshot_bytes()).unwrap();
        assert_eq!(again.units[at].smoke_until, NOW + BURNS_SECS);
        assert!(!smoking(&world.units[at], NOW + BURNS_SECS));
        // Never the end of them
        world.units[at].hp = 2.0;
        assert!(grocer::eat(&mut world, id, "a cig", NOW + 60).unwrap().contains("lit a cigarette"));
        assert_eq!((world.units[at].hp, has(&world)), (2.0, 8));
        assert!(put_out(&mut world, id, NOW + 61).is_ok() && put_out(&mut world, id, NOW + 61).is_err());
        for i in 0..8 {
            smoke(&mut world, id, NOW + 200 + i * 60).unwrap();
        }
        assert_eq!(has(&world), 0);
        assert!(named_in("have a smoke") && named_in("CIGARETTES") && !named_in("smoked ham") && !named_in("a cat called Smokey"));
    }
}
