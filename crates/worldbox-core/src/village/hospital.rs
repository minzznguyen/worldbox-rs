//! Mercy Hospital: Nurse Jojo behind the desk, with something to say about everybody who comes in.
//! Jojo looks people over for nothing, puts right whatever's wrong with them for a few coins (health
//! worn down by smoking and the like, and drink), and has beds for lying down in.

use super::bar::{self, ROOM};
use super::{pets, seats, smokes};
use crate::world::{Unit, World};

/// The hospital's name in the town plan.
pub const SHOP: &str = "Mercy Hospital";
/// Who runs it.
pub const KEEPER: &str = "Nurse Jojo";

/// What it costs to be patched up, and to be sobered up, in coins.
pub const PATCHING: i64 = 10;
pub const SOBERING: i64 = 10;

/// The desk, in tiles: from the left, its row, and how wide.
pub const COUNTER_TILES: (isize, isize, isize) = (31, 11, 18);
/// The floor behind the desk, in tiles: Jojo's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (31.7, 7.2, 48.3, 10.92);
pub(super) const AT_COUNTER: f32 = 10.9;
/// Where people stand to be seen to.
const IN_FRONT: f32 = 13.7;
/// The middle of the desk, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 13.0 / ROOM.1);

const SERVING: &str = "Looking somebody up and down";
const MINDING: &str = "Running the whole hospital";

/// Where the hospital is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Jojo, at the hospital.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Jojo behind the desk if they're anywhere else, and heading nowhere else.
pub fn mind_the_desk(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (39.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = MINDING;
    }
}

/// One tick of Jojo at work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_desk(u);
    if !bar::done_there(u, rng, u.home_activity == SERVING) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, MINDING, |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=2 => (anywhere, BEHIND.1 + 0.2 + rng.next_f32() * 0.4, "Reading your chart. Out loud"),
            3..=4 => (anywhere, 8.6 + rng.next_f32(), "Rolling both eyes at a thermometer"),
            // (Where nothing standing on the desk's in the way.)
            _ => (anywhere.clamp(35.5, 44.5), AT_COUNTER, MINDING),
        }
    });
}

/// Goes to the hospital if they aren't there already, and up to the desk.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let taken: Vec<f32> = world.units.iter().filter(|u| u.id != unit_id && in_shop(world, u)).map(|u| u.home_target_x * ROOM.0).collect();
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && u.seat.is_none()) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [38.5, 41.5, 36.0, 44.0, 33.5, 46.5].into_iter().find(|x| !taken.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(38.5);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Waiting to be told off";
        }
    }
    Ok(text.replace("the Mercy", "Mercy"))
}

/// Out of the hospital, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now).map(|t| t.replace("the Mercy", "Mercy"))
}

/// Has Jojo say something to somebody out loud, over the desk; what was said, for whoever asked.
fn jojo_says(world: &mut World, to: &str, line: &str) -> String {
    if let Some(ji) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let j = &mut world.units[ji];
        (j.home_target_x, j.home_target_y, j.home_activity) = (39.0 / ROOM.0, AT_COUNTER / ROOM.1, SERVING);
        let _ = world.push_chat_message(ji, Some(to), line);
    }
    format!("{KEEPER}: \"{line}\"")
}

/// What Jojo says to somebody who's been carried in with no health left (`health::come_round`).
pub(super) fn welcome(world: &mut World, to: &str) -> String {
    let line = bar::picked(world, WAKE_UP);
    jojo_says(world, to, line)
}

const WAKE_UP: &[&str] = &[
    "Morning, sunshine. You ran yourself down to nothing. Slow clap.",
    "Oh good, you're awake. I had five coins on the other thing.",
    "They carried you in like a rolled-up rug. Lie still, rug.",
    "Zero health. ZERO. I've met rocks in better shape than you.",
    "Welcome back. No, you can't have the window bed. That's my lunch bed.",
];

/// Whether somebody's health's down enough to be worth doing anything about.
pub fn hurt(u: &Unit) -> bool {
    u.hp < u.max_hp - 0.5
}

/// What there is to put right with somebody, and what that costs.
fn bill(u: &Unit) -> i64 {
    (if hurt(u) { PATCHING } else { 0 }) + if u.drinks > 0 { SOBERING } else { 0 }
}

/// Something for Jojo to say to somebody, going by the state they've come in.
fn remark(world: &World, u: &Unit, now: i64) -> String {
    let mut all: Vec<String> = Vec::new();
    let mut add = |lines: &[&str]| all.extend(lines.iter().map(|l| l.to_string()));
    if u.drinks >= bar::TIPSY {
        add(&[
            "I can smell the Loggers Bar from here, sugar. Which one of me are you looking at?",
            "Follow my finger. No, sweetie, that's the fern.",
            "Larry pours it, I mop it up. We should split the tips.",
        ]);
    } else if smokes::smoking(u, now) {
        add(&[
            "Put that out before I put it out for you. This is a HOSPITAL.",
            "Smoking? In front of my oxygen? Bold. Stupid, but bold.",
            "Those lungs called. They'd like a transfer.",
        ]);
    } else if u.hp < u.max_hp * 0.7 {
        add(&[
            "Honey. You look like something the raccoon dragged in and then dragged back out.",
            "I've seen healthier faces on a milk carton. Sit.",
            "Did you lose a fight, or is this just what you do with your day?",
        ]);
    } else {
        add(&[
            "You walked all the way here to tell me you feel fine? Take a seat, drama.",
            "Name, date of birth, and whatever you did this time.",
            "Is it bleeding? No? Then it's a hobby, not an emergency.",
            "I've got two hands, one mop and no doctor. Speak up, buttercup.",
            "Uh-huh. Uh-huh. And have you tried NOT doing that?",
            "The doctor's been 'on the way' since spring. You get me. You're welcome.",
            "I'm not sassy, sugar, I'm accurate.",
            "You want sympathy? Aisle four, next to the cough drops. We're out.",
            "Drink some water, go to bed, and stop asking the internet.",
        ]);
        if let Some(p) = pets::with(u) {
            all.push(format!("{} can stay. You, I'm still deciding about.", p.name));
        }
        if u.own_mind && u.avatar_art.is_some() {
            all.push("Is that an outfit or a symptom?".to_string());
        }
    }
    all.swap_remove((world.tick_count as usize / 7) % all.len())
}

/// Passes the time of day with Jojo, who doesn't.
pub fn chat(world: &mut World, unit_id: u32, words: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    go(world, unit_id, now)?;
    let (who, line) = (world.units[ui].name.clone(), remark(world, &world.units[ui], now));
    super::journal::opens(world, ui, KEEPER, words);
    Ok(jojo_says(world, &who, &line))
}

/// How somebody is, in Jojo's opinion: nothing to pay.
pub fn check_up(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let said = chat(world, unit_id, "How am I looking, Jojo?", now)?;
    let u = world.units.iter().find(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
    let health = (u.hp / u.max_hp.max(1.0) * 100.0).round().clamp(1.0, 100.0) as i64;
    let todo = match bill(u) {
        0 => "nothing that needs doing".to_string(),
        n => format!("Jojo can put that right for {n} coins (\"patch me up\")"),
    };
    Ok(format!("{said} {}'s check-up: {health}% health, {}, {todo}.", u.name, bar::state(u)))
}

/// Puts right whatever's wrong with somebody, for their `gold`: what it cost, and what was said.
pub fn treat(world: &mut World, unit_id: u32, gold: i64, now: i64) -> Result<(i64, String), String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &world.units[ui];
    let (who, hurt, drunk, cost) = (u.name.clone(), hurt(u), u.drinks > 0, bill(u));
    if in_shop(world, u) && gold < cost {
        let said = jojo_says(world, &who, "This is a hospital, sugar, not a charity. The charity's next door. It's shut.");
        return Err(format!("{said} That's {cost} coins, and {who} has {gold}."));
    }
    go(world, unit_id, now)?;
    let lines: &[&str] = match (hurt, drunk) {
        (false, false) => &[
            "There's nothing wrong with you but the whining, and there's no cure for that. Shoo.",
            "Healthy as a horse. Smell like one too. No charge.",
        ],
        (true, true) => &["Bandage on the outside, black coffee on the inside. You're a full-service disaster."],
        (true, false) => &[
            "Hold still, you big baby. There. You'll live, and I'll never hear the end of it.",
            "All patched up. Try keeping the insides in this time.",
            "That's the good plaster, with the dinosaurs. You didn't earn it.",
        ],
        (false, true) => &[
            "Drink this. Don't ask what's in it. Nobody who asked was happier.",
            "One bucket, one black coffee, one good look at yourself. Sober. You're welcome.",
        ],
    };
    let line = bar::picked(world, lines);
    let said = jojo_says(world, &who, line);
    let u = &mut world.units[ui];
    if hurt {
        u.hp = u.max_hp;
    }
    if drunk {
        (u.drinks, u.last_drink, u.drink_at) = (0, 0, 0);
    }
    let did = match (hurt, drunk) {
        (false, false) => return Ok((0, format!("{said} (There was nothing to put right.)"))),
        (true, true) => "patched up and sobered up",
        (true, false) => "patched up",
        (false, true) => "sobered up",
    };
    Ok((cost, format!("{said} {who} was {did} for {cost} coins.")))
}

/// Lies down in one of the beds on the ward.
pub fn lie_down(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let who = world.units[ui].name.clone();
    if !in_shop(world, &world.units[ui]) {
        go(world, unit_id, now)?;
    }
    seats::take_any(world, unit_id, "bed").map_err(|_| "There's somebody in every bed on the ward.".to_string())?;
    let line = bar::picked(world, &["Shoes OFF my sheets.", "Ring the bell if you need me. I won't come, but ring it.", "Visiting hours are when I say they are."]);
    let said = jojo_says(world, &who, line);
    Ok(format!("{who} is lying down in a bed on the ward. {said}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::MAX_SAY_LENGTH;
    use crate::village::{bar::DRUNK, travel};
    use crate::world::{Race, Traits};

    const NOW: i64 = 1_700_000_000;

    /// The hospital with Jojo in, and a patient called Ann.
    fn ward() -> (World, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = shop_at(&world).expect("the town has a hospital");
        let mut inside = |name: &str| {
            let id = world.spawn_unit(Race::Human, x as f32, y as f32 + 1.5, Traits(Traits::IMMORTAL)).unwrap();
            world.units.iter_mut().find(|u| u.id == id).unwrap().name = name.into();
            assert!(world.enter_home(id, x, y));
            id
        };
        inside(KEEPER);
        let ann = inside("Ann");
        (world, ann)
    }

    fn unit(w: &World, id: u32) -> &Unit {
        w.units.iter().find(|u| u.id == id).unwrap()
    }

    fn unit_mut(w: &mut World, id: u32) -> &mut Unit {
        w.units.iter_mut().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn jojo_puts_people_right_for_a_few_coins_and_a_few_remarks() {
        let (mut w, ann) = ward();
        // Nothing wrong's nothing to pay.
        let (cost, said) = treat(&mut w, ann, 0, NOW).unwrap();
        assert!(cost == 0 && said.contains(KEEPER), "{said}");
        assert!(w.chat_messages.iter().any(|m| m.speaker_name.as_str() == KEEPER && m.target_name == "Ann"), "said out loud");

        unit_mut(&mut w, ann).hp = unit(&w, ann).max_hp * 0.4;
        let told = check_up(&mut w, ann, NOW).unwrap();
        assert!(told.contains("40% health, sober") && told.contains("10 coins"), "{told}");
        assert!(treat(&mut w, ann, 9, NOW).unwrap_err().contains("Ann has 9"));
        assert!(hurt(unit(&w, ann)));
        assert_eq!(treat(&mut w, ann, 50, NOW).unwrap().0, PATCHING);
        assert!(!hurt(unit(&w, ann)));

        let u = unit_mut(&mut w, ann);
        (u.drinks, u.drink_at, u.hp) = (DRUNK, NOW, u.max_hp - 5.0);
        let (cost, said) = treat(&mut w, ann, 50, NOW).unwrap();
        assert!(cost == PATCHING + SOBERING && said.contains("patched up and sobered up for 20 coins"), "{said}");
        assert_eq!(bar::state(unit(&w, ann)), "sober");
        assert!(check_up(&mut w, ann, NOW).unwrap().contains("nothing that needs doing"));
    }

    #[test]
    fn jojo_has_a_remark_for_every_state_and_it_fits() {
        let (mut w, ann) = ward();
        let mut heard = std::collections::HashSet::new();
        for state in 0..4 {
            let u = unit_mut(&mut w, ann);
            (u.drinks, u.smoke_until, u.hp) = (if state == 1 { DRUNK } else { 0 }, if state == 2 { NOW + 9 } else { 0 }, if state == 3 { u.max_hp * 0.2 } else { u.max_hp });
            for _ in 0..30 {
                w.tick_count += 7;
                let line = remark(&w, unit(&w, ann), NOW);
                assert!(line.chars().count() <= MAX_SAY_LENGTH, "{line}");
                heard.insert(line);
            }
        }
        assert!(WAKE_UP.iter().all(|l| l.chars().count() <= MAX_SAY_LENGTH));
        assert!(heard.len() >= 18, "only {} things to say", heard.len());
    }

    #[test]
    fn theres_a_bed_to_lie_down_in_and_nobody_is_carried_there() {
        let (mut w, ann) = ward();
        let said = lie_down(&mut w, ann, NOW).unwrap();
        assert!(said.contains("lying down"), "{said}");
        assert_eq!(seats::seat_of(&w, unit(&w, ann)).unwrap().what, "bed");
        for _ in 0..4000 {
            w.tick();
        }
        assert!(crate::village::at_home::asleep(&w, unit(&w, ann)), "got to the bed");
        // Somebody's own character isn't put there: they're to walk.
        leave(&mut w, ann, NOW).unwrap();
        unit_mut(&mut w, ann).own_mind = true;
        for why in [chat(&mut w, ann, "", NOW).unwrap_err(), treat(&mut w, ann, 90, NOW).unwrap_err(), lie_down(&mut w, ann, NOW).unwrap_err()] {
            assert_eq!(travel::wanted_at(&why), Some(SHOP));
        }
    }

    #[test]
    fn jojo_stays_behind_the_desk() {
        let (mut w, _) = ward();
        for _ in 0..6000 {
            w.tick();
            let j = w.units.iter().find(|u| u.name == KEEPER).unwrap();
            assert!(keeps_shop(&w, j) && behind(j.home_room_x, j.home_room_y), "Jojo's at {} {}", j.home_room_x * ROOM.0, j.home_room_y * ROOM.1);
        }
    }
}
