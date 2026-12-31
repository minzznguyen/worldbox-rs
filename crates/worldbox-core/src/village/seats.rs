//! Sitting down, on anything there is to sit on: the chairs, sofas, pews, booths and stools in
//! every building ([`crate::village_interior_seats`]), and the benches and logs out of doors.
//!
//! Which seat somebody has is kept on the [`Unit`]: its number in the building they're in, or
//! [`OUTSIDE`]. Getting to one out of doors, or in another building, is the scheduler's
//! (`AgentScheduler::sit`).

use super::bar::{self, plain, ROOM};
use super::land::locked_to;
use super::{coast, ghost_town, ski_resort, summer_camp};
use crate::village_interiors::{village_interior_seats, RoomSeat};
use crate::world::{PlaneGrid, TileKind, Unit, World, WORLD_H, WORLD_W};

/// `Unit::seat` of somebody sitting out of doors, just where they are.
pub const OUTSIDE: u16 = u16::MAX - 1;

/// Somewhere to sit out of doors, in tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    pub what: &'static str,
    pub x: f32,
    pub y: f32,
}

/// Everything there is to sit on in a building.
pub fn in_building(world: &World, at: (usize, usize)) -> &'static [RoomSeat] {
    world.custom_house_at(at.0, at.1).filter(|c| c.has_detailed_rooms()).map_or(&[], |c| village_interior_seats(c.rooms()))
}

/// The seat somebody indoors is on, or on their way to.
pub fn seat_of(world: &World, u: &Unit) -> Option<&'static RoomSeat> {
    in_building(world, u.inside_home?).get(u.seat? as usize)
}

/// Whether somebody's sat down, and not still getting there.
pub fn settled(world: &World, u: &Unit) -> bool {
    match seat_of(world, u) {
        Some(s) => near((u.home_room_x, u.home_room_y), s.at),
        None => u.inside_home.is_none() && u.seat == Some(OUTSIDE),
    }
}

/// "on the sofa", for somebody who's sitting there or about to be.
pub fn sitting(world: &World, u: &Unit) -> Option<&'static str> {
    if u.inside_home.is_some() {
        return seat_of(world, u).map(|s| on(s.what));
    }
    if u.seat != Some(OUTSIDE) {
        return None;
    }
    let b = benches(world).into_iter().min_by(|a, b| (a.x - u.x).hypot(a.y - u.y).total_cmp(&(b.x - u.x).hypot(b.y - u.y)));
    b.map(|b| on(b.what))
}

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.004 && (a.1 - b.1).abs() < 0.004
}

/// Everything to sit on out of doors in this world.
pub fn benches(world: &World) -> Vec<Bench> {
    let mut out = Vec::new();
    for (i, t) in world.tiles.iter().enumerate() {
        let what = match t {
            TileKind::Bench => "bench",
            TileKind::PicnicTable => "picnic table",
            _ => continue,
        };
        out.push(Bench { what, x: (i % WORLD_W) as f32 + 0.5, y: (i / WORLD_W) as f32 + 0.6 });
    }
    let mut put = |what, x: f32, y: f32| out.push(Bench { what, x, y: y + 0.05 });
    if let Some(part) = coast::stretch_of(world) {
        for p in coast::coast_props(part, world) {
            match p.thing {
                coast::CoastThing::Bench => put("bench", p.x, p.y),
                coast::CoastThing::BigLog => put("log", p.x, p.y),
                _ => {}
            }
        }
    }
    if summer_camp::is_camp(world) {
        use summer_camp::Left::*;
        for l in summer_camp::left_behind(world) {
            match l.what {
                Picnic(_) => put("picnic table", l.x, l.y),
                Swings => put("swing", l.x, l.y),
                LogSeat(_) => put("log", l.x, l.y),
                StoryChair => put("storyteller's chair", l.x, l.y),
                Roundabout => put("roundabout", l.x, l.y),
                _ => {}
            }
        }
    }
    if ghost_town::is_ghost_town(world) {
        for l in ghost_town::left_lying(world) {
            match l.what {
                ghost_town::Lying::Bench => put("bench", l.x, l.y),
                ghost_town::Lying::Swings => put("swing", l.x, l.y),
                _ => {}
            }
        }
    }
    if let Some(which) = ski_resort::quarter_of(world) {
        for p in ski_resort::resort_props(which) {
            if matches!(p.thing, ski_resort::ResortThing::FallenChair) {
                put("fallen ski lift chair", p.x, p.y);
            }
        }
    }
    out.retain(|b| b.x > 1.0 && b.y > 1.0 && b.x < WORLD_W as f32 - 1.0 && b.y < WORLD_H as f32 - 1.0);
    out
}

/// "on the sofa", "in a booth": how you'd say where somebody's sitting.
pub fn on(what: &str) -> &'static str {
    match what {
        "sofa" => "on the sofa",
        "armchair" => "in an armchair",
        "chair" => "on a chair",
        "wheelchair" => "in a wheelchair",
        "stool" => "on a stool",
        "booth" => "in a booth",
        "pew" => "in a pew",
        "bench" => "on a bench",
        "desk chair" => "at the desk",
        "school chair" => "at a school desk",
        "lawn chair" => "in a lawn chair",
        "theater seat" => "in a theater seat",
        "sun lounger" => "on a sun lounger",
        "poker chair" => "at the poker table",
        "piano stool" => "at the piano",
        "librarian's chair" => "in the librarian's chair",
        "council chair" => "in a council chair",
        "hammock" => "in the hammock",
        "bed" => "in bed",
        "seat in the stands" => "in the stands",
        "picnic table" => "at a picnic table",
        "log" => "on a log",
        "swing" => "on a swing",
        "storyteller's chair" => "in the storyteller's chair",
        "roundabout" => "on the roundabout",
        "fallen ski lift chair" => "on a fallen ski lift chair",
        _ => "down",
    }
}

/// The same, as what they're doing.
pub(super) fn doing(what: &str) -> &'static str {
    match what {
        "sofa" => "Sitting on the sofa",
        "armchair" => "Sitting in an armchair",
        "stool" => "Sitting on a stool",
        "booth" => "Sitting in a booth",
        "pew" => "Sitting in a pew",
        "bench" => "Sitting on a bench",
        "desk chair" => "Sitting at the desk",
        "school chair" => "Sitting at a school desk",
        "theater seat" => "Watching from a good seat",
        "sun lounger" => "Lying on a sun lounger",
        "poker chair" => "Sitting at the poker table",
        "piano stool" => "Sitting at the piano",
        "hammock" => "Lying in the hammock",
        "bed" => "Sleeping soundly",
        "seat in the stands" => "Sitting in the stands",
        _ => "Sitting down",
    }
}

/// What people call seats, and the seats it could mean (any whose name has one of these words).
const CALLED: [(&[&str], &[&str]); 23] = [
    (&["wheelchair", "wheel chair"], &["wheelchair"]),
    (&["bed", "beds"], &["bed"]),
    (&["sofa", "couch", "settee", "loveseat", "sofas", "couches"], &["sofa"]),
    (&["armchair", "easy chair", "comfy chair", "arm chair"], &["armchair"]),
    (&["lawn chair", "garden chair", "deck chair"], &["lawn chair", "sun lounger"]),
    (&["desk chair", "office chair", "desk"], &["desk chair", "school chair"]),
    (&["school chair", "school desk"], &["school chair"]),
    (&["council chair", "council seat"], &["council chair"]),
    (&["poker chair", "poker table"], &["poker chair"]),
    (&["storytellers chair", "story chair"], &["storyteller's chair"]),
    (&["ski lift", "lift chair", "chairlift"], &["fallen ski lift chair"]),
    (&["stool", "stools", "bar stool", "barstool"], &["stool"]),
    (&["piano", "piano stool", "piano bench"], &["piano stool"]),
    (&["booth", "booths"], &["booth"]),
    (&["pew", "pews"], &["pew"]),
    (&["picnic table", "picnic bench"], &["picnic table"]),
    (&["bench", "benches", "park bench"], &["bench"]),
    (&["log", "logs"], &["log"]),
    (&["swing", "swings"], &["swing"]),
    (&["roundabout", "merry go round"], &["roundabout"]),
    (&["lounger", "sun lounger", "sunbed"], &["sun lounger"]),
    (&["hammock"], &["hammock"]),
    (&["stands", "bleachers", "grandstand"], &["seat in the stands"]),
];

/// The kinds of seat some words ask for: empty for any at all.
fn kinds(want: &str) -> &'static [&'static str] {
    let line = format!(" {} ", plain(want));
    let has = |w: &str| line.contains(&format!(" {w} "));
    if let Some((_, k)) = CALLED.iter().filter(|(c, _)| c.iter().any(|w| has(w))).max_by_key(|(c, _)| c.iter().filter(|w| has(w)).map(|w| w.len()).max()) {
        return k;
    }
    if has("theater") || has("theatre") {
        return &["theater seat"];
    }
    if has("chair") || has("chairs") || has("table") {
        return &["chair", "armchair", "poker chair", "desk chair", "school chair", "lawn chair", "storyteller's chair", "librarian's chair", "picnic table"];
    }
    &[]
}

fn fits(want: &[&str], what: &str) -> bool {
    // (Just "sit down" is never on somebody's bed.)
    if want.is_empty() { what != "bed" } else { want.contains(&what) }
}

/// Where somebody's going to sit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    /// On a seat in the room they're in.
    Here(u16),
    /// In another building.
    In((usize, usize)),
    Out(Bench),
}

/// The best free seat in a building for somebody at a spot in it.
fn free_in(world: &World, building: (usize, usize), want: &[&str], who: u32, from: (f32, f32)) -> Option<u16> {
    let taken: Vec<u16> = world.units.iter().filter(|u| u.hp > 0.0 && u.id != who && u.inside_home == Some(building)).filter_map(|u| u.seat).collect();
    in_building(world, building)
        .iter()
        .enumerate()
        .filter(|(i, s)| fits(want, s.what) && !taken.contains(&(*i as u16)))
        .min_by(|a, b| {
            let gap = |s: &RoomSeat| ((s.floor.0 - from.0) * ROOM.0).hypot((s.floor.1 - from.1) * ROOM.1);
            gap(a.1).total_cmp(&gap(b.1))
        })
        .map(|(i, _)| i as u16)
}

/// Picks a seat: `want` is the kind of thing asked for ("the sofa", "a bench", or nothing in
/// particular), and `place` the building it's to be in, if that was said.
pub fn choose(world: &World, u: &Unit, want: &str, place: Option<(usize, usize)>) -> Result<Choice, String> {
    let outside = [" outside ", " outdoors "].iter().any(|w| format!(" {} ", plain(want)).contains(w));
    let want = kinds(want);
    let named = want.first().map_or("seat", |w| w);
    if let Some(b) = u.inside_home.filter(|&b| !outside && place.map_or(true, |p| p == b)) {
        if let Some(n) = free_in(world, b, want, u.id, (u.home_room_x, u.home_room_y)) {
            return Ok(Choice::Here(n));
        }
    }
    if let Some(p) = place {
        if locked_to(world, u, p) {
            return Err("That house is locked.".to_string());
        }
        return match free_in(world, p, want, u.id, (0.5, 0.9)) {
            Some(_) if u.inside_home != Some(p) => Ok(Choice::In(p)),
            _ => Err(format!("There's no free {named} there.")),
        };
    }
    // The nearest there is, out of doors for choice if that's where they are.
    let gap = |x: f32, y: f32| (x - u.x).hypot(y - u.y);
    let indoors = u.inside_home.is_some();
    let taken = |b: &Bench| world.units.iter().any(|o| o.id != u.id && o.hp > 0.0 && o.seat == Some(OUTSIDE) && (o.x - b.x).hypot(o.y - b.y) < 0.6);
    let bench = benches(world)
        .into_iter()
        .filter(|b| fits(want, b.what) && !taken(b))
        .min_by(|a, b| gap(a.x, a.y).total_cmp(&gap(b.x, b.y)))
        .map(|b| (gap(b.x, b.y) + if indoors && !outside { 20.0 } else { 0.0 }, Choice::Out(b)));
    let house = world
        .custom_structures
        .iter()
        // (Nobody goes across town to get into somebody else's bed.)
        .filter(|c| !want.contains(&"bed") || super::land::house_at(world, (c.x, c.y)).is_some())
        .filter(|c| !outside && Some((c.x, c.y)) != u.inside_home && !locked_to(world, u, (c.x, c.y)) && free_in(world, (c.x, c.y), want, u.id, (0.5, 0.9)).is_some())
        .map(|c| (gap(c.x as f32, c.y as f32) + if indoors { 0.0 } else { 20.0 }, Choice::In((c.x, c.y))))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    bench.into_iter().chain(house).min_by(|a, b| a.0.total_cmp(&b.0)).map(|c| c.1).ok_or_else(|| match named {
        "seat" => "There's nowhere to sit around here.".to_string(),
        n => format!("There's no free {n} around here."),
    })
}

/// Takes a seat in the building they're in: they walk over to it and sit.
pub fn take(world: &mut World, unit_id: u32, seat: u16) -> Result<String, String> {
    let ui = world.units.iter().position(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
    let what = world.units[ui].inside_home.and_then(|b| in_building(world, b).get(seat as usize)).ok_or("There's no such seat.")?.what;
    if world.units[ui].seat != Some(seat) {
        get_down(world, ui);
    }
    let u = &mut world.units[ui];
    (u.seat, u.home_activity) = (Some(seat), doing(what));
    Ok(format!("{} sat down {}.", u.name, on(what)))
}

/// Takes the best free seat of a kind in the building they've just come into.
pub fn take_any(world: &mut World, unit_id: u32, want: &str) -> Result<String, String> {
    let u = world.units.iter().find(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
    let b = u.inside_home.ok_or("They're out of doors.")?;
    let seat = free_in(world, b, kinds(want), unit_id, (u.home_room_x, u.home_room_y)).ok_or("There's no free seat like that there.")?;
    take(world, unit_id, seat)
}

/// Sits somebody down on a bench they've walked up to.
pub(crate) fn settle_on(u: &mut Unit, bench: Bench) {
    (u.x, u.y, u.target_x, u.target_y) = (bench.x, bench.y, bench.x, bench.y);
    u.seat = Some(OUTSIDE);
}

/// Off a seat, and onto the floor in front of it if they'd got as far as sitting.
pub(super) fn get_down(world: &mut World, ui: usize) {
    let seat = seat_of(world, &world.units[ui]);
    let u = &mut world.units[ui];
    u.seat = None;
    if let Some(s) = seat {
        if near((u.home_room_x, u.home_room_y), s.at) {
            (u.home_room_x, u.home_room_y) = s.floor;
        }
    }
    (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
}

/// Gets up.
pub fn stand(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if world.units[ui].seat.is_none() {
        return Err(format!("{} isn't sitting down.", world.units[ui].name));
    }
    get_down(world, ui);
    world.units[ui].home_activity = "Stretching their legs";
    Ok(format!("{} got up.", world.units[ui].name))
}

/// How far they walk a tick, in tiles.
const STRIDE: f32 = 0.5;

/// One tick of getting to a seat, by the way round the furniture, and sitting on it.
pub(crate) fn step_seated(u: &mut Unit, seat: &RoomSeat, room: &PlaneGrid) {
    let here = (u.home_room_x, u.home_room_y);
    if near(here, seat.at) || near(here, seat.floor) {
        (u.home_room_x, u.home_room_y) = seat.at;
        (u.home_target_x, u.home_target_y) = seat.at;
        return;
    }
    (u.home_target_x, u.home_target_y) = seat.floor;
    let tile = |p: (f32, f32)| ((p.0 * ROOM.0) as usize, (p.1 * ROOM.1) as usize);
    let (from, to) = (tile(here), tile(seat.floor));
    let next = room.next_step_toward(from.0, from.1, to.0, to.1).unwrap_or(to);
    // In tiles, towards the middle of the next one
    let (dx, dy) = (next.0 as f32 + 0.5 - here.0 * ROOM.0, next.1 as f32 + 0.5 - here.1 * ROOM.1);
    let k = (STRIDE / (dx * dx + dy * dy).sqrt().max(0.001)).min(1.0);
    u.home_room_x += dx * k / ROOM.0;
    u.home_room_y += dy * k / ROOM.1;
}

/// What a line typed to a character wants of sitting down.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The kind of seat asked for (or nothing in particular), and the building it's to be in.
    Sit(String, Option<String>),
    Up,
}

/// Makes out whether a line asks a character to sit down somewhere, or to get up. `buildings` is
/// what the buildings here are called. (Sitting at the bar is the bar's: `bar_view`.)
pub fn hear(said: &str, buildings: &[String]) -> Option<Heard> {
    let line = format!(" {} ", plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    if has(&["dont", "do not", "never", "how", "why", "what", "who", "where", "buy", "sell", "drink", "order"]) {
        return None;
    }
    if has(&["get up", "stand up", "on your feet", "get off the sofa", "get off the couch"]) {
        return Some(Heard::Up);
    }
    let sits = has(&["sit", "sit down", "take a seat", "have a seat", "grab a seat", "find a seat", "be seated", "seat yourself", "take a load off", "lounge", "sitting"])
        || (has(&["lie", "lay", "lie down", "relax", "rest", "get", "hop"]) && has(&["hammock", "lounger", "sofa", "couch", "swing", "swings", "roundabout"]));
    // (The stools along Larry's counter are for the bar to see to.)
    if !sits || has(&["bar", "counter", "bar stool", "barstool"]) || (has(&["stool"]) && line.chars().any(|c| c.is_ascii_digit())) || line.split_whitespace().count() > 16 {
        return None;
    }
    // "in the library", "at the church and sit...": a building's name after a little word
    let mut place = None;
    for before in [" in ", " at ", " inside ", " into ", " to ", " over at "] {
        for (i, _) in line.match_indices(before) {
            let rest = line[i + before.len()..].trim_start_matches("the ").trim_start_matches("a ");
            let end = [" and ", " then ", " please ", " on ", " in ", " at ", " now "].iter().filter_map(|w| rest.find(w)).min().unwrap_or(rest.len());
            let called = rest[..end].trim();
            if called.len() < 3 || !kinds(called).is_empty() || called == "seat" {
                continue;
            }
            let named = |n: &&String| {
                let n = format!(" {} ", plain(n));
                n.contains(&format!(" {called} ")) || called.split(' ').any(|w| w.len() > 4 && !matches!(w, "house" | "store" | "building") && n.contains(&format!(" {w} ")))
            };
            place = place.or_else(|| buildings.iter().find(named).cloned());
        }
    }
    let mut want = kinds(&line).first().map_or(String::new(), |w| w.to_string());
    if has(&["chair", "chairs"]) && kinds(&line).len() > 2 {
        want = "chair".to_string();
    }
    if has(&["outside", "outdoors"]) {
        want = format!("{want} outside").trim().to_string();
    }
    Some(Heard::Sit(want, place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    fn visitor(world: &mut World, open: bool) -> (AgentScheduler, u32) {
        let mut sched = AgentScheduler::new();
        sched.open_country = open;
        let id = sched.register_character(world, "guest".into(), "p".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == id).unwrap().traits = Traits(Traits::IMMORTAL);
        (sched, id)
    }

    fn run(sched: &mut AgentScheduler, world: &mut World, secs: usize, done: impl Fn(&World) -> bool) -> bool {
        for i in 0..secs * 10 {
            sched.step(world, NOW + i as i64 / 10, 600);
            world.tick();
            world.tick();
            if done(world) {
                return true;
            }
        }
        false
    }

    #[test]
    fn every_seat_in_every_building_can_be_sat_on() {
        let (mut rooms, mut seats) = (0, 0);
        // (Everywhere there's a building to go into)
        for spot in Spot::all().into_iter().filter(|s| s.is_town() || !crate::village::travel::sights(*s).is_empty()) {
            let mut world = if spot.is_town() { World::generate_for_world_id("norcal-town", 7) } else { World::generate_area(7, spot) };
            let id = visitor(&mut world, true).1;
            let all: Vec<_> = world.custom_structures.iter().map(|c| (c.x, c.y, c.name.clone())).collect();
            for (x, y, name) in all {
                let list = in_building(&world, (x, y));
                if list.is_empty() {
                    continue;
                }
                rooms += 1;
                seats += list.len();
                let plane = world.interior_plane(x, y).unwrap();
                for s in list {
                    assert!(plane.is_ground_norm(s.floor.0, s.floor.1) && s.at.0 > 0.0 && s.at.0 < 1.0 && s.at.1 > 0.0 && s.at.1 < 1.0, "{name}: {s:?}");
                    assert_ne!(on(s.what), "down", "{}", s.what);
                    let gap = ((s.at.0 - s.floor.0) * ROOM.0).hypot((s.at.1 - s.floor.1) * ROOM.1);
                    assert!(gap < 6.0, "{name}: {gap} tiles from the floor to {s:?}");
                }
                // Over to the farthest of them, and up again
                assert!(world.enter_home(id, x, y));
                let far = (0..list.len()).max_by(|&a, &b| { let d = |i: usize| (list[i].at.0 - 0.5).hypot(list[i].at.1 - 0.9); d(a).total_cmp(&d(b)) }).unwrap();
                take(&mut world, id, far as u16).unwrap();
                let ui = world.units.iter().position(|u| u.id == id).unwrap();
                for _ in 0..600 {
                    step_seated(&mut world.units[ui], &list[far], &plane);
                }
                assert!(settled(&world, unit(&world, id)), "{name}: never got to {:?}", list[far]);
                stand(&mut world, id, NOW).unwrap();
                assert!(plane.is_ground_norm(unit(&world, id).home_room_x, unit(&world, id).home_room_y));
            }
        }
        assert!(rooms >= 34 && seats > 1500, "{rooms} rooms, {seats} seats");
    }

    #[test]
    fn the_bars_stools_come_first() {
        let list = village_interior_seats(bar::BAR);
        for (i, &(x, y)) in bar::STOOLS.iter().enumerate() {
            assert_eq!(list[i].what, "stool");
            assert!(near(list[i].at, ((x as f32 + 0.5) / ROOM.0, (y as f32 + 0.5) / ROOM.1)));
        }
    }

    #[test]
    fn people_sit_where_they_are_asked_to_in_town() {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let (mut sched, id) = visitor(&mut world, false);
        let lib = bar::place_of(&world, "Pioneer Bank").unwrap();
        sched.step(&mut world, NOW, 600);
        let bar = bar::bar_at(&world).unwrap();
        world.enter_home(id, bar.0, bar.1);
        let text = sched.sit(&mut world, "guest", "sofa", Some(lib), NOW).unwrap();
        assert!(text.contains("on the way into the Pioneer Bank to sit down"), "{text}");
        assert!(run(&mut sched, &mut world, 240, |w| settled(w, unit(w, id))) && unit(&world, id).inside_home == Some(lib));
        // No pews in a bank: off to where there are some
        let text = sched.sit(&mut world, "guest", "pew", None, NOW).unwrap();
        assert!(text.contains("on the way") && unit(&world, id).inside_home != Some(lib), "{text}");
        assert!(run(&mut sched, &mut world, 240, |w| settled(w, unit(w, id)) && unit(w, id).inside_home.is_some()));
        // Out to a bench, and there they stay
        sched.sit(&mut world, "guest", "bench outside", None, NOW).unwrap();
        assert!(run(&mut sched, &mut world, 480, |w| settled(w, unit(w, id)) && unit(w, id).inside_home.is_none()), "{:?}", unit(&world, id).seat);
        let at = (unit(&world, id).x, unit(&world, id).y);
        assert!(benches(&world).iter().any(|b| (b.x, b.y) == at));
        assert!(!run(&mut sched, &mut world, 30, |w| (unit(w, id).x, unit(w, id).y) != at), "wandered off");
        assert!(sched.out_of_doors().contains(&id));
        stand(&mut world, id, NOW).unwrap();
        // Up, and a step away from it: nobody stands on a bench. Then there they stay.
        assert!(unit(&world, id).seat.is_none());
        assert!(run(&mut sched, &mut world, 10, |w| !w.solid().at(unit(w, id).x, unit(w, id).y)), "stood on the bench");
        run(&mut sched, &mut world, 2, |_| false);
        let by = (unit(&world, id).x, unit(&world, id).y);
        assert!((by.0 - at.0).hypot(by.1 - at.1) < 3.0, "{at:?} to {by:?}");
        assert!(!run(&mut sched, &mut world, 30, |w| (unit(w, id).x, unit(w, id).y) != by), "wandered off");
    }

    #[test]
    fn there_are_seats_out_in_the_country_too() {
        for (slug, want, what) in [("frost-hollow", "log", "log"), ("frost-hollow", "", "")] {
            let mut world = World::generate_area(7, Spot::from_slug(slug).unwrap());
            let (mut sched, id) = visitor(&mut world, true);
            sched.sit(&mut world, "guest", want, None, NOW).unwrap();
            assert!(run(&mut sched, &mut world, 600, |w| settled(w, unit(w, id))), "{slug} {want}");
            let u = unit(&world, id);
            assert!(u.inside_home.is_some() || benches(&world).iter().any(|b| b.x == u.x && (what.is_empty() || b.what == what)));
        }
        let coast: usize = super::coast::COAST_SLUGS.iter().map(|s| benches(&World::generate_area(7, Spot::from_slug(s).unwrap())).len()).sum();
        assert!(coast >= 7, "{coast}");
    }

    #[test]
    fn asking_somebody_to_sit() {
        let town: Vec<String> = ["Community Church", "Library & Studio", "Town Park", "Redwood Coffee", "Loggers Bar"].map(String::from).to_vec();
        let sit = |want: &str, place: Option<&str>| Some(Heard::Sit(want.into(), place.map(String::from)));
        for (said, heard) in [
            ("sit down", sit("", None)),
            ("Take a seat", sit("", None)),
            ("sit on the couch", sit("sofa", None)),
            ("go sit on a bench outside", sit("bench outside", None)),
            ("sit in the church", sit("", Some("Community Church"))),
            ("go to the library and sit in an armchair", sit("armchair", Some("Library & Studio"))),
            ("sit on a bench in the park", sit("bench", Some("Town Park"))),
            ("sit in a booth", sit("booth", None)),
            ("sit on a chair please", sit("chair", None)),
            ("lie in the hammock", sit("hammock", None)),
            ("get up", Some(Heard::Up)),
            ("Stand up!", Some(Heard::Up)),
            ("sit at the bar", None),
            ("sit on stool 3", None),
            ("don't sit there", None),
            ("go to the park", None),
            ("take the car to the beach", None),
            ("have a seat at the coffee shop", sit("", Some("Redwood Coffee"))),
        ] {
            assert_eq!(hear(said, &town), heard, "{said}");
        }
    }
}
