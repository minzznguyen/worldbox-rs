//! Who the character being played doesn't know yet. Until they've met one of the townspeople
//! (`worldbox_core::village::journal`), that one's name isn't shown anywhere in the game: not over
//! their head, in the World Chat, on the inspector or on the sign that says who's in a room. With
//! nobody being played there's nobody to be a stranger to, and everybody's name is shown.

use bevy::prelude::*;
use worldbox_core::village::journal::{self, STRANGER};
use worldbox_core::village::residents::{resident_index, RESIDENTS};
use worldbox_core::{Unit, World};

use crate::SandboxRes;

/// The residents somebody hasn't met, a bit each, in the order they're listed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Strangers {
    unmet: u32,
    /// The unit who's being played, if they're about.
    me: Option<u32>,
}

impl Strangers {
    /// Everybody `played` doesn't know. (Somebody who isn't to be seen yet knows nobody.)
    pub fn to(world: &World, played: &str) -> Self {
        if played.is_empty() {
            return Self::default();
        }
        let me = world.units.iter().find(|u| u.own_mind && u.name.eq_ignore_ascii_case(played));
        let unmet = (0..RESIDENTS.len()).filter(|&i| !me.is_some_and(|u| journal::knows(u, RESIDENTS[i].name))).map(|i| 1 << i).sum();
        Self { unmet, me: me.map(|u| u.id) }
    }

    pub fn has(self, name: &str) -> bool {
        self.unmet != 0 && resident_index(name).is_some_and(|i| self.unmet & 1 << i != 0)
    }

    /// Whoever's being played.
    pub fn played(self, world: &World) -> Option<&Unit> {
        world.units.iter().find(|u| Some(u.id) == self.me)
    }

    /// What somebody's called, as far as the character being played knows.
    pub fn name(self, name: &str) -> &str {
        if self.has(name) { STRANGER } else { name }
    }
}

/// Looks into who's a stranger, a few times a second.
pub fn see_who_is_known(time: Res<Time>, mut sandbox: ResMut<SandboxRes>, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.25;
    let now = Strangers::to(&sandbox.world, &crate::barroom::wb_played_name());
    if sandbox.strangers != now {
        sandbox.strangers = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_strangers_until_theyre_met() {
        let mut world = World::generate_for_world_id("norcal-town", 2026);
        crate::local::seed_residents(&mut world, &mut Default::default());
        assert_eq!(Strangers::to(&world, "").name("Larry"), "Larry", "nobody's being played");
        let id = world.spawn_unit(worldbox_core::Race::Human, 120.0, 60.0, Default::default()).unwrap();
        let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
        (u.name, u.own_mind) = ("Ann".into(), true);
        journal::remember(u, "Larry");
        let all = Strangers::to(&world, "Ann");
        assert_eq!((all.name("Larry"), all.name("Dave"), all.name("Ann"), all.name("Somebody Else")), ("Larry", STRANGER, "Ann", "Somebody Else"));
    }
}
