//! Who somebody knows, and what they've found out about them. Nobody who comes to town knows the
//! townspeople: until they've met one, all they can say is what that person looks like. They meet by
//! being face to face indoors, when whoever it is says who they are, and what's learned about them
//! goes in the journal a line at a time: something to begin with, and something more each time they
//! talk.
//!
//! It's kept on the [`Unit`], like the pets ([`super::pets`]), so it's saved with the world and goes
//! wherever they go. Only somebody's own character has one, and only the town's residents go in it.

use super::bar::{self, plain, ROOM};
use super::residents::{self, resident_index, Resident, RESIDENTS, VISITOR};
use super::{travel, wander};
use crate::agent::parse_hhmm;
use crate::daytime::twelve_hour;
use crate::world::{Unit, World};

/// Somebody who's been met: their place in [`RESIDENTS`] (so new ones go on the end), and how many
/// of the things there are to know about them ([`facts`]) have been found out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Known {
    pub who: u8,
    pub notes: u8,
}

/// What somebody who hasn't been met is called.
pub const STRANGER: &str = "Stranger";
/// How near somebody has to be to be met without a word being asked for, in tiles.
const FACE_TO_FACE: f32 = 6.0;
/// How often that's looked into, in ticks, and so the least there is between two introductions.
const EVERY: u64 = 40;

/// What each of them looks like to somebody who doesn't know them, and what they say when they're
/// met, in the order of [`RESIDENTS`].
const FIRST_SIGHT: [(&str, &str); 21] = [
    ("a ginger-haired woman with a cigarette", "I'm Rhonda. I teach here, allegedly. You're not a parent, are you?"),
    ("a kid in a blue baseball cap", "Hi! I'm Timmy! Do you play baseball? I play baseball!"),
    ("a girl with a big pink bow", "I'm Sally. You can tell people you met me. I have a pony."),
    ("a kid with a rat tail and ripped jeans", "Name's Buck. I'm not supposed to be up here. You didn't see nothing."),
    ("a glamorous woman in a hot pink dress", "Mel. Money Bags Mel, to the help. Don't touch the drapes, darling."),
    ("a man with a yellow sweater round his shoulders", "Pete. As in the Lurve fortune. You may have heard of my grandfather. You will."),
    ("a man in a checked jacket and a red tie", "Dave! FOUR-time best seller of the North Region! And you look like a convertible person."),
    ("a balding man in a black waistcoat, holding a beer", "New in town? I'm Larry. This is my bar, and that's your stool."),
    ("a man in glasses and a gray hoodie", "Hey there, I'm Alex. I work in the skateboard space. Sorry, one sec, I'm on mute."),
    ("a woman wearing headphones", "Hi, I'm Ashley. I've got four minutes before my next meeting. Nice to meet you!"),
    ("a white-haired man in a black robe", "Welcome, friend. I'm Pastor Pete. The good Pete, some say. I'd never say it."),
    ("a scruffy man in a stained vest", "Robert. Whatever they told you about me, the giants are real."),
    ("a barista with purple hair and a red beret", "I'm Linda. Lovely Linda, on the tip jar. This cafe is a site of struggle. Latte?"),
    ("a bearded man in camouflage and a red cap", "Howdy! Harry's the name, Hillbilly Harry if you're a friend, and you look like a friend!"),
    ("a man in a dark suit and a green visor", "Good day. William, though everybody says Banker Bill. Your money's safe with me."),
    ("a gray-haired woman in a striped apron", "Hello, love. I'm Gwen, this is my shop, and you haven't been eating properly, have you?"),
    ("a man in a top hat, holding a gavel", "Abe's the name, auctions are the game! Going once, going twice, pleased to meet you!"),
    ("a man in a hard hat and an orange vest", "Walt. Foreman. I built that wall, and that one. Mind the third one, it's setting."),
    ("somebody in teal overalls with a great bunch of keys", "I'm Lou! Locker Lou. I look after what folks can't fit at home. Whatcha hiding?"),
    ("somebody with messy red hair and a paw-print apron", "Oh, hello. Sorry, I was talking to the goat. I'm Kit. Everybody here needs a home."),
    ("a nurse in pink scrubs", "Nurse Jojo. New face, same old whining, I bet. What did you do to yourself, sugar?"),
];

fn who_is(name: &str) -> Option<(usize, &'static Resident)> {
    resident_index(name).map(|i| (i, &RESIDENTS[i]))
}

/// What somebody looks like, for whoever doesn't know them: "a nurse in pink scrubs".
pub fn at_first_sight(name: &str) -> &'static str {
    who_is(name).map_or("somebody", |(i, _)| FIRST_SIGHT[i].0)
}

/// Everything there is to find out about one of them, in the order it comes out: who they are, then
/// what they're like.
pub fn facts(r: &Resident) -> Vec<String> {
    let sentences = |text: &str| -> Vec<String> {
        let mut out = vec![String::new()];
        for w in text.split_whitespace() {
            let last = out.last_mut().unwrap();
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(w);
            if w.ends_with(['.', '!', '?']) {
                out.push(String::new());
            }
        }
        out.retain(|s| !s.is_empty());
        out
    };
    let at = |t: &str| {
        let m = parse_hhmm(t).unwrap_or(0) % 1440;
        twelve_hour(&format!("{:02}:{:02}", m / 60, m % 60))
    };
    let mut all = sentences(r.bio);
    all.extend(sentences(r.personality));
    all.push(format!("Up at {}, and in bed by {}.", at(r.wakes), at(r.sleeps)));
    all
}

/// Whether somebody knows one of the residents, by name.
pub fn knows(u: &Unit, name: &str) -> bool {
    who_is(name).is_some_and(|(i, _)| u.journal.iter().any(|k| k.who as usize == i))
}

/// Everybody somebody's met, in the order they met them, with what they've found out about each.
pub fn pages(u: &Unit) -> Vec<(&'static Resident, Vec<String>, bool)> {
    u.journal
        .iter()
        .filter_map(|k| {
            let r = RESIDENTS.get(k.who as usize)?;
            let mut all = facts(r);
            let more = all.len() > k.notes as usize;
            all.truncate(k.notes as usize);
            Some((r, all, more))
        })
        .collect()
}

/// What somebody's found out about one of the residents, if they've met them.
pub fn known_of(u: &Unit, name: &str) -> Option<Vec<String>> {
    pages(u).into_iter().find(|p| p.0.name.eq_ignore_ascii_case(name)).map(|p| p.1)
}

/// Puts somebody in the journal, if they aren't in it: whether they're new to it.
pub fn remember(u: &mut Unit, name: &str) -> bool {
    let Some((i, _)) = who_is(name).filter(|_| u.own_mind) else { return false };
    let new = !knows(u, name);
    if new {
        u.journal.push(Known { who: i as u8, notes: 1 });
    }
    new
}

/// Puts one more thing in the journal about somebody who's in it. What it was, if there was any more
/// to find out.
pub fn learn(u: &mut Unit, name: &str) -> Option<String> {
    let (i, r) = who_is(name)?;
    let k = u.journal.iter_mut().find(|k| k.who as usize == i)?;
    let more = facts(r).into_iter().nth(k.notes as usize)?;
    k.notes += 1;
    Some(more)
}

/// Gives somebody their journal back as it was kept: names, and how much was known of each.
pub fn restore(u: &mut Unit, kept: impl Iterator<Item = (String, usize)>) {
    u.journal.clear();
    for (name, notes) in kept {
        if let Some((i, r)) = who_is(&name).filter(|_| !knows(u, &name)) {
            u.journal.push(Known { who: i as u8, notes: notes.clamp(1, facts(r).len()) as u8 });
        }
    }
}

/// What came of having had a word with somebody: who they are, if they'd not met, or something more
/// about them. As it's said to whoever's playing, with a space before it, or nothing.
pub fn talked(world: &mut World, unit_id: u32, name: &str) -> String {
    let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) else { return String::new() };
    if remember(u, name) {
        return format!(" ({name} is in the journal now: {} of {}.)", u.journal.len(), RESIDENTS.len());
    }
    learn(u, name).map_or(String::new(), |more| format!(" (In the journal: {more})"))
}

fn place(u: &Unit) -> (f32, f32) {
    (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1)
}

fn apart(a: &Unit, b: &Unit) -> f32 {
    let (a, b) = (place(a), place(b));
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Whether one of the residents is up, and could be talked to.
fn about(world: &World, o: &Unit) -> bool {
    who_is(&o.name).is_some_and(|(i, _)| residents::minds_a_shop(i)) || !wander::bedtime(world, o)
}

/// The residents in the room with somebody, nearest first.
fn company(world: &World, ui: usize) -> Vec<usize> {
    let me = &world.units[ui];
    let mut all: Vec<usize> = (0..world.units.len())
        .filter(|&j| {
            let o = &world.units[j];
            j != ui && !o.own_mind && o.hp > 0.0 && me.inside_home.is_some() && o.inside_home == me.inside_home && who_is(&o.name).is_some()
        })
        .collect();
    all.sort_by(|a, b| apart(me, &world.units[*a]).total_cmp(&apart(me, &world.units[*b])));
    all
}

/// One of the residents says something to somebody, out loud.
fn says(world: &mut World, oi: usize, to: usize, line: &str) {
    let name = world.units[to].name.clone();
    if who_is(&world.units[oi].name).is_some_and(|(i, _)| !residents::minds_a_shop(i)) {
        // (It's whoever's come to see them who does the walking.)
        wander::wait_there(&mut world.units[oi]);
        wander::get_up(world, oi);
    }
    let _ = world.push_chat_message(oi, Some(&name), line);
}

/// How somebody's own character starts on a stranger, if nobody's told them what to say.
const TO_A_STRANGER: [&str; 3] = ["Hi there! I'm {me}. Who are you?", "Hello! I don't think we've met. I'm {me}.", "Hey, I'm {me}. I'm new around here."];
/// And on somebody they know.
const TO_A_FRIEND: [&str; 4] = ["Hey {them}, how's it going?", "Hi again, {them}. What's new?", "{them}! Have you got a minute?", "How are you doing today, {them}?"];

/// What somebody's own character says to one of the residents, out loud, before they're answered:
/// `words`, or hello if there aren't any. What it was.
pub(super) fn opens(world: &mut World, ui: usize, them: &str, words: &str) -> String {
    let me = world.units[ui].name.clone();
    let line = if words.trim().is_empty() {
        let all: &[&str] = if knows(&world.units[ui], them) { &TO_A_FRIEND } else { &TO_A_STRANGER };
        let short = them.split(' ').last().unwrap_or(them);
        all[(world.tick_count as usize / 7 + world.chat_messages.len() / 2) % all.len()].replace("{me}", &me).replace("{them}", short)
    } else {
        words.to_string()
    };
    world.push_chat_message(ui, Some(them), &line).map_or(line, |m| m.text)
}

/// Says something out loud, to nobody in particular, wherever they are.
pub fn aloud(world: &mut World, unit_id: u32, words: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let said = world.push_chat_message(ui, None, words)?;
    Ok(format!("{} says: \"{}\"", said.speaker_name, said.text))
}

/// Whether the one resident a name could be is in the room with somebody.
pub fn with_them(world: &World, unit_id: u32, name: &str) -> bool {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return false };
    named(name).is_some_and(|n| n.len() == 1 && company(world, ui).into_iter().any(|j| world.units[j].name == n[0]))
}

/// How far down the room a shopkeeper stands at their counter: customers keep to the other side of it.
fn counter_of(name: &str) -> f32 {
    match name {
        "Larry" => bar::AT_COUNTER,
        "Banker Bill" => super::bank::AT_COUNTER,
        "Lovely Linda" => super::cafe::AT_COUNTER,
        "Hillbilly Harry" => super::gun_shop::AT_COUNTER,
        "Grocer Gwen" => super::grocer::AT_COUNTER,
        "Auctioneer Abe" => super::auction::AT_COUNTER,
        "Dave" => super::car_lot::AT_COUNTER,
        "Foreman Walt" => super::land::AT_COUNTER,
        "Locker Lou" => super::storage::AT_COUNTER,
        "Critter Kit" => super::pets::AT_COUNTER,
        "Nurse Jojo" => super::hospital::AT_COUNTER,
        _ => 0.0,
    }
}

/// Up to somebody in the same room, to talk to them: beside them, or across the counter from them.
fn go_up_to(world: &mut World, ui: usize, oi: usize) {
    if apart(&world.units[ui], &world.units[oi]) < 4.0 {
        return;
    }
    let Some(room) = world.units[ui].inside_home.and_then(|(x, y)| world.interior_plane(x, y)) else { return };
    let (here, there) = (place(&world.units[ui]), place(&world.units[oi]));
    let gap = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    // (Wherever behind it they've got to, nobody goes round there after them.)
    let counter = who_is(&world.units[oi].name).filter(|(i, _)| residents::minds_a_shop(*i)).map(|(_, r)| counter_of(r.name).max(there.1));
    let spot = wander::stops(&room, here)
        .into_iter()
        .filter(|p| gap(*p, there) >= 1.8 && counter.is_none_or(|c| p.1 > c + 2.0))
        .min_by(|a, b| (gap(*a, there) + gap(*a, here) * 0.05).total_cmp(&(gap(*b, there) + gap(*b, here) * 0.05)));
    if let Some((x, y)) = spot {
        super::seats::get_down(world, ui);
        let u = &mut world.units[ui];
        (u.home_target_x, u.home_target_y, u.home_activity) = (x / ROOM.0, y / ROOM.1, "Talking with somebody");
    }
}

/// Whether two people in a room are really face to face, and not either side of a wall.
fn no_wall_between(world: &World, ui: usize, oi: usize) -> bool {
    let (a, b) = (&world.units[ui], &world.units[oi]);
    if who_is(&b.name).is_some_and(|(i, _)| residents::minds_a_shop(i)) {
        return true;
    }
    let Some(room) = a.inside_home.and_then(|(x, y)| world.interior_plane(x, y)) else { return false };
    let Some(way) = wander::way(&room, place(a), place(b), &[]) else { return b.seat.is_some() };
    let mut at = place(a);
    let far: f32 = way.iter().map(|p| { let d = (p.0 - at.0).hypot(p.1 - at.1); at = *p; d }).sum();
    far < FACE_TO_FACE * 1.7
}

/// Now and then: whether somebody's own character has come face to face with one of the residents
/// they don't know, who says who they are.
pub(crate) fn step(world: &mut World, ui: usize) {
    if world.tick_count % EVERY != 0 || !world.units[ui].own_mind || world.units[ui].inside_home.is_none() {
        return;
    }
    let met = company(world, ui).into_iter().find(|&j| {
        let (me, o) = (&world.units[ui], &world.units[j]);
        apart(me, o) < FACE_TO_FACE && !knows(me, &o.name) && about(world, o) && no_wall_between(world, ui, j)
    });
    let Some(oi) = met else { return };
    let them = world.units[oi].name.clone();
    remember(&mut world.units[ui], &them);
    if let Some((i, _)) = who_is(&them) {
        says(world, oi, ui, FIRST_SIGHT[i].1);
    }
}

/// Other things the residents go by, to somebody who doesn't know what they're called.
const CALLED: [(&str, &[&str]); 16] = [
    ("Rhonda", &["teacher", "schoolteacher"]),
    ("Dave", &["car salesman", "car dealer", "salesman", "car guy"]),
    ("Larry", &["bartender", "barkeep", "barman", "bar owner"]),
    ("Pastor Pete", &["pastor", "preacher", "priest", "reverend"]),
    ("Robert", &["trailer park guy", "crazy trailer park guy", "crazy old man", "old man", "kook"]),
    ("Lovely Linda", &["barista"]),
    ("Hillbilly Harry", &["gun guy", "gun shop guy", "gunsmith", "gun shop owner", "gun seller"]),
    ("Banker Bill", &["banker", "bank teller", "teller", "bank manager"]),
    ("Grocer Gwen", &["grocer", "shopkeeper", "storekeeper"]),
    ("Auctioneer Abe", &["auctioneer"]),
    ("Foreman Walt", &["foreman", "builder", "construction guy", "construction worker"]),
    ("Locker Lou", &["storage guy", "locker guy", "storage person"]),
    ("Critter Kit", &["pet shop owner", "pet store owner", "pet shop keeper"]),
    ("Nurse Jojo", &["nurse", "doctor"]),
    ("Pretentious Pete", &["rich guy", "rich man"]),
    ("Money Bags Mel", &["rich lady", "rich woman"]),
];
/// Whoever's there.
const ANYBODY: [&str; 38] = [
    "somebody new", "someone new", "new people", "neighbors", "neighbours", "next person", "next one", "next neighbor", "next neighbour", "everybody in town", "everyone in town", "everybody new",
    "stranger", "strangers", "somebody", "someone", "anybody", "anyone", "everybody", "everyone", "people", "them", "him", "her", "person", "owner", "guy", "man", "woman", "lady", "kid", "kids",
    "boy", "girl", "locals", "whoever is here", "whos here", "whoevers here",
];

/// Who a name typed by somebody could be: nobody in particular (nothing), one of the residents, or
/// two with a name between them. `None` if it's nobody who lives here.
pub fn named(text: &str) -> Option<Vec<&'static str>> {
    let line = plain(text);
    let line = ["the ", "that ", "this ", "a ", "an ", "mr ", "mrs ", "ms ", "miss ", "some ", "local "].iter().fold(line.as_str(), |l, w| l.strip_prefix(w).unwrap_or(l));
    if line.is_empty() || ANYBODY.contains(&line) {
        return Some(Vec::new());
    }
    // (By what they look like, as it's put to somebody who doesn't know them.)
    if let Some(i) = FIRST_SIGHT.iter().position(|(looks, _)| plain(looks).split_once(' ').is_some_and(|(_, l)| l == line) || plain(looks) == line) {
        return Some(vec![RESIDENTS[i].name]);
    }
    if let Some((name, _)) = CALLED.iter().find(|(_, by)| by.contains(&line)) {
        return Some(vec![name]);
    }
    let all: Vec<&'static str> = RESIDENTS.iter().map(|r| r.name).filter(|n| plain(n) == line || plain(n).split(' ').any(|w| w == line && !["money", "bags", "locker", "critter", "lovely"].contains(&w))).collect();
    let whole: Vec<&'static str> = all.iter().copied().filter(|n| plain(n) == line).collect();
    Some(if whole.is_empty() { all } else { whole }).filter(|a| !a.is_empty())
}

/// Whoever there is still to meet who's up, nearest first: in the room with them, or failing that in
/// the building nearest to where they are in town.
pub fn next_to_meet(town: &World, u: &Unit) -> Result<&'static str, String> {
    let new: Vec<&'static Resident> = RESIDENTS.iter().filter(|r| !knows(u, r.name)).collect();
    if new.is_empty() {
        return Err(format!("{} has met everybody in town.", u.name));
    }
    let here = town.units.iter().any(|o| o.id == u.id && o.name == u.name);
    let far = |o: &Unit| {
        let at = u.inside_home.map_or((u.x, u.y), |(x, y)| (x as f32, y as f32));
        match o.inside_home {
            Some(_) if here && o.inside_home == u.inside_home => apart(u, o) * 0.01,
            Some((x, y)) if here => 1.0 + (x as f32 - at.0).hypot(y as f32 - at.1),
            _ => 0.0,
        }
    };
    let up = new.iter().filter_map(|r| town.units.iter().find(|o| !o.own_mind && o.name == r.name && o.hp > 0.0).filter(|o| about(town, o)).map(|o| (far(o), r.name)));
    up.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1).ok_or_else(|| format!("Everybody {} hasn't met yet is fast asleep. Try again in the morning.", u.name))
}

/// Has a word with one of the residents: with whoever's nearest if `with` is nobody in particular
/// (somebody they don't know first), and otherwise wherever that one is. What was said, and what
/// they found out. Theirs is `words`, or hello if there aren't any.
pub fn talk(world: &mut World, unit_id: u32, with: &str, words: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let me = world.units[ui].name.clone();
    let meant = named(with).ok_or_else(|| format!("{me} doesn't know anybody called {}.", with.trim()))?;
    let here = company(world, ui);
    // ("Talk to them again": whoever it was who last said something to them.)
    let same = ["them", "him", "her"].contains(&plain(with).as_str()).then(|| {
        let last = world.chat_messages.iter().rev().find(|m| m.target_name == me)?;
        here.iter().copied().find(|&j| world.units[j].id == last.speaker_id)
    });
    let oi = if let Some(Some(j)) = same {
        j
    } else if meant.is_empty() {
        let up: Vec<usize> = here.iter().copied().filter(|&j| about(world, &world.units[j])).collect();
        let new = up.iter().copied().find(|&j| !knows(&world.units[ui], &world.units[j].name));
        new.or(up.first().copied()).ok_or_else(|| if here.is_empty() { format!("There's nobody here for {me} to talk to.") } else { "Everybody here is fast asleep.".to_string() })?
    } else if let Some(&j) = here.iter().find(|&&j| meant.contains(&world.units[j].name.as_str())) {
        j
    } else if let [a, b] = meant[..] {
        return Err(format!("Which one: {a}, or {b}?"));
    } else {
        // (They're always in the one place, so that's where to go.)
        let (_, r) = who_is(meant[0]).ok_or("They don't live here.")?;
        bar::go_to(world, unit_id, r.home, now)?;
        company(world, ui).into_iter().find(|&j| world.units[j].name == r.name).ok_or_else(|| format!("{} isn't in just now.", if knows(&world.units[ui], r.name) { r.name } else { "Whoever that is" }))?
    };
    let (i, r) = who_is(&world.units[oi].name).ok_or("They don't live here.")?;
    let new = !knows(&world.units[ui], r.name);
    if !about(world, &world.units[oi]) {
        let who = if new { "Whoever that is" } else { r.name };
        return Err(format!("{who} is fast asleep. Try again in the morning."));
    }
    go_up_to(world, ui, oi);
    let hello = opens(world, ui, r.name, words);
    let line = if new {
        FIRST_SIGHT[i].1
    } else {
        let mut lines: Vec<&str> = r.to.iter().filter(|t| t.0 == VISITOR).map(|t| t.1).collect();
        lines.extend(r.lines);
        // (On to the next of them each time, by how much has been found out as well as by the clock.)
        lines[(world.tick_count as usize / 7 + world.chat_messages.len()) % lines.len()]
    };
    says(world, oi, ui, line);
    let found = talked(world, unit_id, r.name);
    Ok(format!("{me}: \"{hello}\" {}: \"{line}\"{found}", r.name))
}

/// Where one of the residents is to be found.
pub fn found_at(r: &Resident) -> String {
    travel::the(r.home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::MAX_SAY_LENGTH;
    use crate::village::residents::tests::move_everyone_in;
    use crate::world::{Race, Traits};

    const NOW: i64 = 1_700_000_000;

    /// The town with everybody in, at noon or whatever time it is, and somebody's own character outside.
    fn town() -> (World, crate::AgentScheduler, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let (sched, _) = move_everyone_in(&mut world);
        let id = world.spawn_unit(Race::Human, 120.0, 60.0, Traits(Traits::IMMORTAL)).unwrap();
        let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
        (u.name, u.own_mind) = ("Ann".into(), true);
        world.town_minute = Some(12 * 60);
        (world, sched, id)
    }

    fn unit(w: &World, id: u32) -> &Unit {
        w.units.iter().find(|u| u.id == id).unwrap()
    }

    fn unit_mut(w: &mut World, id: u32) -> &mut Unit {
        w.units.iter_mut().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn everybody_has_something_to_find_out_and_a_way_of_saying_hello() {
        for (r, (looks, hello)) in RESIDENTS.iter().zip(FIRST_SIGHT) {
            let all = facts(r);
            assert!((4..=9).contains(&all.len()), "{}: {all:#?}", r.name);
            assert!(all.iter().all(|f| f.len() > 5 && f.ends_with(['.', '!', '?'])), "{}: {all:#?}", r.name);
            assert!(hello.chars().count() <= MAX_SAY_LENGTH, "{hello}");
            // What's seen of somebody doesn't give their name away; what they say does.
            let short = r.name.split(' ').last().unwrap();
            assert!(!looks.contains(short), "{looks}");
            assert!(hello.contains(short), "{hello}");
            assert_eq!(named(r.name), Some(vec![r.name]));
        }
        assert_eq!(named("the bartender"), Some(vec!["Larry"]));
        assert_eq!(named("a nurse in pink scrubs"), Some(vec!["Nurse Jojo"]));
        assert_eq!(named("Gwen"), Some(vec!["Grocer Gwen"]));
        assert_eq!(named("that stranger"), Some(vec![]));
        assert_eq!(named("Pete").unwrap().len(), 2);
        assert_eq!(named("Zebedee"), None);
    }

    #[test]
    fn nobody_is_known_until_theyre_met_and_then_more_comes_out() {
        let (mut w, _, ann) = town();
        assert!(unit(&w, ann).journal.is_empty());
        // Being told to talk to somebody sends them there first.
        assert_eq!(travel::wanted_at(&talk(&mut w, ann, "the barista", "", NOW).unwrap_err()), Some("Redwood Coffee"));
        assert!(talk(&mut w, ann, "somebody", "", NOW).unwrap_err().contains("nobody here"));
        let (x, y) = bar::place_of(&w, "Redwood Coffee").unwrap();
        assert!(w.enter_home(ann, x, y));
        let said = talk(&mut w, ann, "Linda", "", NOW).unwrap();
        assert!(said.contains("I'm Linda") && said.contains("in the journal now"), "{said}");
        assert!(knows(unit(&w, ann), "Lovely Linda") && !knows(unit(&w, ann), "Larry"));
        // Every word after that turns up something else, until there's nothing left.
        let all = facts(who_is("Lovely Linda").unwrap().1);
        for n in 1..all.len() {
            assert_eq!(known_of(unit(&w, ann), "Lovely Linda").unwrap(), all[..n]);
            let said = talk(&mut w, ann, "Linda", "", NOW).unwrap();
            assert!(said.ends_with(&format!("(In the journal: {})", all[n])), "{said}");
        }
        assert!(!talk(&mut w, ann, "Linda", "", NOW).unwrap().contains("journal"));
        assert!(!pages(unit(&w, ann))[0].2);
    }

    #[test]
    fn nobody_goes_behind_a_counter_to_talk() {
        let (mut w, _, ann) = town();
        for (i, r) in RESIDENTS.iter().enumerate().filter(|(i, _)| residents::minds_a_shop(*i)) {
            assert!(counter_of(r.name) > 5.0, "{}", r.name);
            let (x, y) = bar::place_of(&w, r.home).unwrap();
            assert!(w.enter_home(ann, x, y), "{}", r.home);
            let u = unit_mut(&mut w, ann);
            (u.home_room_x, u.home_room_y) = (0.5, 0.9);
            // (Right at the back, as far from the counter as they get.)
            let oi = w.units.iter().position(|o| o.name == r.name).unwrap();
            w.units[oi].home_room_y = (counter_of(r.name) - 3.0) / ROOM.1;
            talk(&mut w, ann, r.name, "", NOW).unwrap();
            let u = unit(&w, ann);
            assert_eq!(u.home_activity, "Talking with somebody", "{i}");
            assert!(u.home_target_y * ROOM.1 > counter_of(r.name) + 2.0, "{}: {}", r.name, u.home_target_y * ROOM.1);
            assert!((u.home_target_x - w.units[oi].home_room_x).abs() * ROOM.0 < 12.0, "{} is a long way off", r.name);
        }
    }

    #[test]
    fn both_sides_of_a_talk_are_said_out_loud() {
        let (mut w, _, ann) = town();
        let (x, y) = bar::place_of(&w, "Stowaway Storage").unwrap();
        assert!(w.enter_home(ann, x, y));
        w.chat_messages.clear();
        let said = talk(&mut w, ann, "the storage person", "", NOW).unwrap();
        let heard: Vec<_> = w.chat_messages.iter().map(|m| (m.speaker_name.as_str(), m.target_name.as_str())).collect();
        assert_eq!(heard, [("Ann", "Locker Lou"), ("Locker Lou", "Ann")]);
        // (She says who she is, and doesn't know who Lou is yet.)
        assert!(w.chat_messages[0].text.contains("I'm Ann") && !w.chat_messages[0].text.contains("Lou"), "{said}");
        assert!(said.contains(&w.chat_messages[0].text) && said.contains(&w.chat_messages[1].text), "{said}");
        // What she's told to say is what she says, and it's Lou who answers "them".
        talk(&mut w, ann, "them", "How's the locker business?", NOW).unwrap();
        assert_eq!(w.chat_messages[2].text, "How's the locker business?");
        assert_eq!((w.chat_messages[3].speaker_name.as_str(), w.chat_messages.len()), ("Locker Lou", 4));
        assert!(with_them(&w, ann, "Lou") && !with_them(&w, ann, "Larry") && !with_them(&w, ann, "somebody"));
        // And to nobody in particular.
        aloud(&mut w, ann, "Nice place!", NOW).unwrap();
        let last = w.chat_messages.last().unwrap();
        assert_eq!((last.speaker_name.as_str(), last.target_name.as_str(), last.text.as_str()), ("Ann", "", "Nice place!"));
        for r in RESIDENTS {
            for t in TO_A_STRANGER.iter().chain(&TO_A_FRIEND) {
                assert!(t.replace("{me}", &"x".repeat(32)).replace("{them}", r.name).chars().count() <= MAX_SAY_LENGTH);
            }
        }
    }

    #[test]
    fn people_introduce_themselves_face_to_face_and_only_then() {
        let (mut w, mut sched, ann) = town();
        let (x, y) = bar::place_of(&w, "Mercy Hospital").unwrap();
        assert!(w.enter_home(ann, x, y));
        let mut go = |w: &mut World, n: i64| {
            for i in 0..n {
                sched.step(w, NOW + i / 10, 720);
                w.tick();
            }
        };
        // (Stood just inside the door, she hasn't met anybody.)
        let u = w.units.iter_mut().find(|u| u.id == ann).unwrap();
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        go(&mut w, 400);
        assert!(unit(&w, ann).journal.is_empty());
        super::super::hospital::go(&mut w, ann, NOW).unwrap();
        go(&mut w, 1500);
        assert!(knows(unit(&w, ann), "Nurse Jojo"));
        assert_eq!(w.chat_messages.iter().filter(|m| m.target_name == "Ann" && m.text.starts_with("Nurse Jojo.")).count(), 1, "once is enough");
        // It isn't something the residents do among themselves.
        assert!(w.units.iter().filter(|u| u.id != ann).all(|u| u.journal.is_empty()));
    }

    #[test]
    fn talking_to_them_again_is_talking_to_the_same_person() {
        let (mut w, _, ann) = town();
        let (x, y) = bar::place_of(&w, "Elementary School").unwrap();
        assert!(w.enter_home(ann, x, y));
        for _ in 0..3 {
            let who = talk(&mut w, ann, "somebody", "", NOW).unwrap().split(':').next().unwrap().to_string();
            // They stay where they are to be talked to, so nobody goes past anybody.
            let o = w.units.iter().find(|u| u.name == who).unwrap();
            assert!(o.seat.is_some() || (o.home_target_x, o.home_target_y) == (o.home_room_x, o.home_room_y), "{who}'s off somewhere");
            assert!(talk(&mut w, ann, "them", "", NOW).unwrap().starts_with(&format!("{who}: ")));
        }
        assert_eq!(unit(&w, ann).journal.len(), 3, "somebody new each time");
    }

    #[test]
    fn everybody_can_be_met_one_after_another() {
        let (mut w, _, ann) = town();
        let mut order = Vec::new();
        while unit(&w, ann).journal.len() < RESIDENTS.len() {
            let who = next_to_meet(&w, unit(&w, ann)).unwrap();
            if let Err(why) = talk(&mut w, ann, who, "", NOW) {
                let (x, y) = bar::place_of(&w, travel::wanted_at(&why).unwrap()).unwrap();
                w.exit_home(ann);
                assert!(w.enter_home(ann, x, y));
                talk(&mut w, ann, who, "", NOW).unwrap();
            }
            order.push(who);
        }
        assert_eq!(order.len(), RESIDENTS.len());
        // Everybody in a building's met before they go on to another.
        let homes: Vec<&str> = order.iter().map(|n| who_is(n).unwrap().1.home).collect();
        assert_eq!(homes.windows(2).filter(|h| h[0] != h[1]).count() + 1, homes.iter().collect::<std::collections::HashSet<_>>().len(), "{homes:?}");
        assert!(next_to_meet(&w, unit(&w, ann)).unwrap_err().contains("met everybody"));
        // In the dead of night there are still the shopkeepers.
        unit_mut(&mut w, ann).journal.clear();
        w.town_minute = Some(3 * 60);
        assert!(residents::minds_a_shop(who_is(next_to_meet(&w, unit(&w, ann)).unwrap()).unwrap().0));
    }

    #[test]
    fn a_journal_is_saved_and_given_back() {
        let (mut w, _, ann) = town();
        let ui = w.units.iter().position(|u| u.id == ann).unwrap();
        assert!(remember(&mut w.units[ui], "Larry") && !remember(&mut w.units[ui], "Larry"));
        remember(&mut w.units[ui], "Dave");
        learn(&mut w.units[ui], "Dave").unwrap();
        let was = w.units[ui].journal.clone();
        let back = World::from_snapshot_b64_with_speed(&w.to_snapshot_b64_with_speed(1)).unwrap().0;
        assert_eq!(unit(&back, ann).journal, was);
        let kept: Vec<(String, usize)> = pages(&w.units[ui]).iter().map(|p| (p.0.name.to_string(), p.1.len())).collect();
        restore(&mut w.units[ui], kept.into_iter().chain([("Nobody".to_string(), 3), ("Larry".to_string(), 90)]));
        assert_eq!(w.units[ui].journal, was);
    }
}
