//! The main quest: what somebody new to town is told is going on in it, and by whom. There's one
//! chapter so far, "The Missing Dog". Larry at the Loggers Bar says why the town's as empty as it
//! is, and what the loggers said was climbing out of the ground; Robert at the Old Trailer believes
//! every word of it, and his dog's gone into the Nephilim Forest after one of them.
//!
//! How far somebody's got is kept with their character ([`Story`]), like what they have in the bank,
//! so the world has nothing to remember. A step's done where it's done and nowhere else: somebody's
//! told what's what by standing in front of whoever's telling them. There's no fighting in it (yet).

use std::collections::BTreeMap;

use super::ways::Spot;
use super::{bar, deep_woods, indoors, travel};
use crate::world::{ItemRarity, Unit, World};

/// The first chapter.
pub const DOG: &str = "missing-dog";
pub const LARRY: &str = "Larry";
pub const LARRYS: &str = bar::BAR;
pub const ROBERT: &str = "Robert";
pub const ROBERTS: &str = "Old Trailer";
/// Whose bones they are.
pub const DOGS_NAME: &str = "Sawdust";

/// How far somebody's got with each chapter: how many of its steps they've done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Story(pub BTreeMap<String, u8>);

impl Story {
    pub fn done(&self, chapter: &str) -> usize {
        (self.0.get(chapter).copied().unwrap_or(0) as usize).min(STEPS.len())
    }

    fn on(&mut self, chapter: &str) {
        let n = self.done(chapter) + 1;
        self.0.insert(chapter.to_string(), n.min(STEPS.len()) as u8);
    }
}

/// Where a step's done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Indoors in town, with somebody.
    With(&'static str, &'static str),
    /// Inside the ring of great stones in this part of the Nephilim Forest.
    Stones(&'static str),
}

/// Something that's said, or seen (`who` is nobody). [`YOU`] is whoever's quest it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub who: &'static str,
    pub text: &'static str,
}

pub const YOU: &str = "you";
const SEEN: &str = "";

pub struct Step {
    pub place: Place,
    /// What there is to do, for the notebook and an AI.
    pub todo: &'static str,
    /// The same in a word or two, for an AI.
    pub act: &'static str,
    /// What the conversation, or what they find, is called.
    pub title: &'static str,
    pub scene: &'static [Line],
    /// What they've got by the end of it, if anything.
    pub got: &'static str,
    /// What's said in the chat once it's done, after their name.
    pub came: &'static str,
}

const fn says(who: &'static str, text: &'static str) -> Line {
    Line { who, text }
}

/// The steps of "The Missing Dog", in order.
pub const STEPS: [Step; 5] = [
    Step {
        place: Place::With(LARRY, LARRYS),
        todo: "Larry runs the Loggers Bar and hears everything. Ask him what's been going on in this town.",
        act: "Talk to Larry",
        title: "Larry at the Loggers Bar",
        scene: &[
            says(LARRY, "Well, a new face! Sit down, sit down. I'm Larry. I put my life savings into this bar, and I'd do it all over again."),
            says(YOU, "It's quiet in here. Where are all the loggers?"),
            says(LARRY, "Gone. This was a timber town once. Everything Timber, old Don Lurve's outfit, cut these hills for longer than I've been alive. Then the crews stopped coming in for their beer."),
            says(LARRY, "They walked off the job at Walnut Grove and left the saws in the logs. The camp at Frost Hollow emptied out. So did Granite Falls, and the ski place up on the mountain. The mill never opened again."),
            says(YOU, "What made them all leave?"),
            says(LARRY, "Well, there's a hole out at Dry Gulch. A big crater, deeper than anybody has rope for. The last crew out swore there was something climbing up out of it. Giants. Nephilim, they called them, crawling out of the earth and off into the trees."),
            says(YOU, "Do you believe that?"),
            says(LARRY, "I believe they drank me out of whiskey that night! I'd say it was bears, and bad nerves. Mind you, nobody's gone back for the saws."),
            says(LARRY, "If you want somebody who believes every word, go and see Robert at the Old Trailer. Folks say he's cracked. But he worked those woods for twenty-two years, and lately he's been hollering about giants day and night. Tell him Larry sent you."),
        ],
        got: "",
        came: "heard from Larry why the loggers left, and what they said was crawling out of the earth at Dry Gulch. Larry doesn't believe it. He says to go and see Robert at the Old Trailer.",
    },
    Step {
        place: Place::With(ROBERT, ROBERTS),
        todo: "Everybody says Robert at the Old Trailer is a kook. Larry says to ask him about the giants all the same.",
        act: "Talk to Robert",
        title: "Robert at the Old Trailer",
        scene: &[
            says(ROBERT, "If it's about my bar tab, I'm good for it Tuesday. If it's about the giants, you can go and laugh outside."),
            says(YOU, "Larry sent me. I'm not laughing. What's out there?"),
            says(ROBERT, "Nephilim. They were here before the trees were. Somebody put them under the ground a long, long time ago, and they were supposed to stay there."),
            says(ROBERT, "But we cut too much. Those big roots go down a long way, and they were holding something shut. One night Dry Gulch fell in, and by morning they were climbing out. I saw a hand come up over the edge. It was longer than this trailer."),
            says(ROBERT, "First they had the Gulch, then Walnut Grove. Now they've got the whole forest past East Highway. I told everybody in town. They told me to go and sleep it off."),
            says(YOU, "So you've been keeping watch all by yourself?"),
            says(ROBERT, "Me and Sawdust. My dog. An old yellow hound, and the best friend I've got. Three nights ago something big walked right by this trailer, and he went after it. Barked all the way up the highway and into the trees."),
            says(ROBERT, "He hasn't come home. The Nephilim got him, I know they did. My back won't carry me that far, and nobody else will go and look. Will you? Will you go and find my dog?"),
            says(YOU, "I'll find him."),
            says(ROBERT, "Then take my old buckshot rifle. It won't bring down one of them, but nobody should walk in there with empty hands. There's only the one way in: follow East Highway until the road gives out, at Summit Pass. Look for his tracks. And if the ground starts to shake, you stand very, very still."),
        ],
        got: RIFLE_NAME,
        came: "heard the whole story from Robert: the Nephilim, the crater, and Sawdust, the dog that chased one of them into the forest. Robert handed over an old buckshot rifle. The way in is past East Highway, at Summit Pass.",
    },
    Step {
        place: Place::Stones(deep_woods::FIRST),
        todo: "Sawdust chased something into the Nephilim Forest. Go in at Summit Pass, past East Highway, and look for tracks.",
        act: "Pick up the collar",
        title: "Summit Pass",
        scene: &[
            says(SEEN, "The paw prints stop at a ring of great stones. The grass inside it has been pressed flat by something heavy. Whatever it was has gone, and there isn't a sound in the trees."),
            says(SEEN, "There's a dog's collar lying in the middle, chewed nearly through. The tag says SAWDUST."),
            says(YOU, "He was here. And something was here with him."),
            says(SEEN, "The prints go on from the stones, down toward Quarry Hill. There are other prints beside them now. Each one is as long as a car."),
        ],
        got: COLLAR_NAME,
        came: "found Sawdust's collar inside the ring of stones at Summit Pass, chewed nearly through. The tracks go on to Quarry Hill.",
    },
    Step {
        place: Place::Stones("quarry-hill"),
        todo: "You found Sawdust's collar, and nothing else in Summit Pass. Follow the tracks deeper into the forest, to Quarry Hill.",
        act: "Pick up the bones",
        title: "Quarry Hill",
        scene: &[
            says(SEEN, "They're all round the clearing. Nephilim: grey giants, taller than the redwoods, standing so still that you took their legs for trees."),
            says(YOU, "Robert was right. Every word of it."),
            says(SEEN, "The tracks end between the stones. There are bones in the grass, and a tuft of yellow fur. They've been laid out side by side, neatly, from the biggest to the smallest. No animal did that."),
            says(YOU, "Oh, Sawdust. I'm sorry, boy. Come on. Let's get you home."),
            says(SEEN, "The ground shakes. The nearest one has turned its head to look at you. You stand very, very still, the way Robert said to, until it looks away."),
        ],
        got: BONES_NAME,
        came: "found what's left of Sawdust at Quarry Hill, with the Nephilim standing all round, and picked up the bones. Robert has to be told.",
    },
    Step {
        place: Place::With(ROBERT, ROBERTS),
        todo: "Sawdust is dead, and the Nephilim are real: you've seen them. Take the bones back to Robert at the Old Trailer, and tell him what happened.",
        act: "Give Robert the bones",
        title: "Back at the Old Trailer",
        scene: &[
            says(YOU, "Robert. I found him."),
            says(ROBERT, "Is that... oh. Oh, no. Sawdust. You good old boy."),
            says(YOU, "He was at Quarry Hill, inside a ring of stones. The bones were laid out in a row, biggest to smallest. And I saw them, Robert. The Nephilim. They were standing all round me."),
            says(ROBERT, "You saw them. Twenty-two years, and somebody finally saw them. I knew I wasn't cracked."),
            says(ROBERT, "But in a row? Then they weren't hungry. They're not eating what they catch. They're counting it."),
            says(ROBERT, "You walked in there and you walked back out. Nobody else in this town can say that. I'll bury him out back, where he can see the road. He'd like that."),
            says(YOU, "What happens now?"),
            says(ROBERT, "Now there's two of us who know. Keep the rifle. You're going to need it before this is over. And tell Larry he owes me an apology."),
        ],
        got: "",
        came: "brought Sawdust home and told Robert what happened. Robert says to keep the rifle. There's more coming.",
    },
];

/// What Larry or Robert has to say when there's nothing to be told or handed over just now.
fn small_talk(who: &str, done: usize) -> &'static str {
    match (who, done) {
        (LARRY, 1) => "Robert's at the Old Trailer. Go easy on him. It's been a rough week.",
        (LARRY, 2) => "He gave you the rifle? Well, now. You be careful out there.",
        (LARRY, 3 | 4) => "That's Sawdust's collar. I used to save that dog the end of the sausage. You go and find him.",
        (LARRY, _) => "In a row, you say? Laid out in a row. I think I owe Robert an apology. And a beer.",
        (_, 0) => "I've got nothing to say to somebody who hasn't even heard about it. Go and ask Larry what the loggers saw.",
        (_, 2) => "East Highway, till the road gives out. That's Summit Pass. Find my dog.",
        (_, 3) => "That's his collar, all right. Then he's in there somewhere. Keep following the tracks, please.",
        _ => "I put him out back, where he can see the road. You keep that rifle close. They're not done.",
    }
}

/// Whether the quest's to be had in this world: in a town with Larry and Robert's places in it, or
/// anywhere on the map round one.
pub fn offered(world: &World, here: Spot) -> bool {
    !here.is_town() || bar::place_of(world, LARRYS).is_some() && bar::place_of(world, ROBERTS).is_some()
}

/// The step somebody's on, unless they've done them all.
pub fn step(story: &Story) -> Option<&'static Step> {
    STEPS.get(story.done(DOG))
}

/// The middle of the ring of stones in a part of the forest.
fn in_the_ring(slug: &str) -> (usize, usize) {
    let (x, y, ..) = deep_woods::glades(slug)[0];
    (x as usize, y as usize - 1)
}

impl Place {
    /// The part of the map it's in.
    pub fn spot(&self) -> Spot {
        match self {
            Place::With(..) => Spot::TOWN,
            Place::Stones(slug) => Spot::from_slug(slug).unwrap_or(Spot::TOWN),
        }
    }

    /// The tile it's on, if it's out of doors.
    pub fn tile(&self) -> Option<(usize, usize)> {
        match self {
            Place::With(..) => None,
            Place::Stones(slug) => Some(in_the_ring(slug)),
        }
    }
}

/// How near something somebody has to be to pick it up, in tiles; and how far off they may be if
/// there's no getting nearer.
pub const IN_REACH: f32 = 2.5;
const NEAR_ENOUGH: f32 = 8.0;

/// How far somebody is from where a step's done, if they're in that part of the map. (Indoors,
/// they're there or they aren't.)
pub fn how_far(world: &World, u: &Unit, here: Spot, place: Place) -> Option<f32> {
    if here != place.spot() {
        return None;
    }
    match place {
        Place::With(_, shop) => (u.inside_home.is_some() && u.inside_home == bar::place_of(world, shop)).then_some(0.0),
        Place::Stones(_) => {
            let (x, y) = place.tile()?;
            u.inside_home.is_none().then(|| (u.x - x as f32 - 0.5).hypot(u.y - y as f32 - 0.5))
        }
    }
}

const RIFLE_NAME: &str = "Old Buckshot Rifle";
const COLLAR_NAME: &str = "Sawdust's Collar";
const BONES_NAME: &str = "Sawdust's Bones";

/// Whether this is one of the quest's things, which aren't anybody's to sell.
pub fn keepsake(name: &str) -> bool {
    [RIFLE_NAME, COLLAR_NAME, BONES_NAME].iter().any(|n| name.ends_with(n))
}

fn give(world: &mut World, ui: usize, name: &str, category: &str, note: &str, art: &str, hold: &str) {
    if world.units[ui].custom_items.iter().any(|it| it.name.ends_with(name)) {
        return;
    }
    let held = world.units[ui].held_item_id;
    let got = world.give_custom_item_with_rarity(ui, name.into(), category.into(), note.into(), 1, art.into(), hold.into(), false, Vec::new(), 0, "none".into(), Some(ItemRarity::Common));
    // (What they've in their hand stays there; the rifle's handed to them.)
    world.units[ui].held_item_id = held.or(got.ok().filter(|_| name == RIFLE_NAME));
}

fn take(u: &mut Unit, name: &str) {
    let gone: Vec<u32> = u.custom_items.iter().filter(|it| it.name.ends_with(name)).map(|it| it.id).collect();
    u.custom_items.retain(|it| !gone.contains(&it.id));
    if u.held_item_id.is_some_and(|id| gone.contains(&id)) {
        u.held_item_id = None;
    }
}

/// Over to whoever they've come to talk to, who gets up for them if they were lying down.
fn face_to_face(world: &mut World, unit_id: u32, who: &str, now: i64) {
    if who == LARRY {
        let _ = bar::sit(world, unit_id, None, now);
        return;
    }
    if let Some(ni) = world.units.iter().position(|u| u.name == who && !u.own_mind) {
        super::wander::get_up(world, ni);
    }
    let _ = indoors::walk_to(world, unit_id, who, now);
}

/// Said out loud, so it's over their head and in the World Chat.
fn aloud(world: &mut World, who: &str, to: &str, text: &str) {
    if let Some(ni) = world.units.iter().position(|u| u.name == who && !u.own_mind) {
        let _ = world.push_chat_message(ni, Some(to), text);
    }
}

/// Does the step somebody's on, if they're where it's done: what came of it.
pub fn next(world: &mut World, unit_id: u32, here: Spot, story: &mut Story, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    let Some(step) = step(story) else { return Err(format!("{name} has done all there is to do for now. There's more of the story to come.")) };
    let far = how_far(world, &world.units[ui], here, step.place);
    if !far.is_some_and(|d| d <= NEAR_ENOUGH) {
        return Err(match step.place {
            Place::With(who, shop) => format!("{name} has to be with {who}, at {}, for that.", travel::the(shop)),
            Place::Stones(_) => format!("There's nothing of Sawdust's here. {}", step.todo),
        });
    }
    if let Place::With(who, _) = step.place {
        face_to_face(world, unit_id, who, now);
        let word = match story.done(DOG) {
            0 => "Go and see Robert at the Old Trailer. Tell him Larry sent you.",
            1 => "Find my dog. Please. And take the rifle.",
            _ => "You did right by him. Keep the rifle.",
        };
        // (Whoever's come to see them has the first word, as it goes in the notebook.)
        let first = step.scene.iter().find(|l| l.who == YOU).map_or("", |l| l.text);
        super::journal::opens(world, ui, who, first);
        aloud(world, who, &name, word);
    }
    match story.done(DOG) {
        1 => give(world, ui, RIFLE_NAME, "weapon", "Robert's, from his logging days. The stock's held together with tape.", RIFLE, "tool"),
        2 => give(world, ui, COLLAR_NAME, "artifact", "Red leather, chewed nearly through. The tag says SAWDUST.", COLLAR, "mascot"),
        3 => give(world, ui, BONES_NAME, "artifact", "All that's left of Robert's dog. He'll want them back.", BONES, "mascot"),
        4 => {
            take(&mut world.units[ui], BONES_NAME);
            take(&mut world.units[ui], COLLAR_NAME);
        }
        _ => {}
    }
    story.on(DOG);
    Ok(format!("{name} {}", step.came))
}

/// A word with Larry or Robert, when what's next isn't with them.
pub fn chat(world: &mut World, unit_id: u32, who: &'static str, words: &str, story: &Story, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    let shop = if who == LARRY { LARRYS } else { ROBERTS };
    if bar::place_of(world, shop).is_none() || world.units[ui].inside_home != bar::place_of(world, shop) {
        return Err(format!("{name} has to be with {who}, at {}, for that.", travel::the(shop)));
    }
    face_to_face(world, unit_id, who, now);
    super::journal::opens(world, ui, who, words);
    let said = small_talk(who, story.done(DOG));
    aloud(world, who, &name, said);
    Ok(format!("{who} says: \"{said}\""))
}

/// What there is to see of the quest out of doors, for somebody who's done this many of its steps:
/// a trail of paw prints in this part of the forest, from one tile to another, and what's lying at
/// the end of it (its picture), if it's still there.
pub struct Trail {
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub lies: Option<&'static str>,
}

pub fn trails(here: Spot, done: usize) -> Vec<Trail> {
    let first = Spot::from_slug(deep_woods::FIRST).unwrap_or(Spot::TOWN);
    let second = STEPS[3].place.spot();
    let highway = super::ways::ways_from(first).into_iter().map(|w| w.2).find(|s| !deep_woods::in_forest(*s));
    let (collar, bones) = (in_the_ring(deep_woods::FIRST), in_the_ring("quarry-hill"));
    let mut all = Vec::new();
    if here == first && (2..=4).contains(&done) {
        if let Some(from) = highway.and_then(|h| travel::way_out(first, h)) {
            all.push(Trail { from, to: collar, lies: (done == 2).then_some(COLLAR_LYING) });
        }
        if let Some(to) = travel::way_out(first, second).filter(|_| done >= 3) {
            all.push(Trail { from: collar, to, lies: None });
        }
    }
    if here == second && (3..=4).contains(&done) {
        if let Some(from) = travel::way_out(second, first) {
            all.push(Trail { from, to: bones, lies: (done == 3).then_some(BONES_LYING) });
        }
    }
    all
}

// ── What it all looks like ──

pub const RIFLE: &str = "16x16|#1d1410,#9aa3ad,#5b636e,#8a5a33,#b57c49,#5e3a20,#cfc7b2|0*14 1 0/0*13 1 2 1/0*12 1 2 3 1/0*11 1 2 3 1 0/0*10 1 2 3 1 0*2/0*9 1 2 3 1 0*3/0*8 1 2 3 1 0*4/0*7 1 4*2 1 0*5/0*6 1 4*2 6 1 0*5/0*4 1*2 4*2 6 1 0*6/0*2 1*2 5 4 6*2 1 0*7/0 1 5 7*2 6 1 2*2 1 0*6/1 5 4*2 7 1 0 1*2 0*7/1 4*2 6 1 0*11/1 4 6 1 0*12/0 1*2 0*13";
pub const COLLAR: &str = "16x16|#7d2f22,#b0482f,#4a1a12,#cfd3d8,#9a6c1c,#f2c94c,#fff0b0|0*16/0*16/0*4 1*7 0*5/0*2 1*2 2*7 1*2 0*3/0 1 2*2 0*7 2*2 1 0*2/0 1 2 0*9 2 1 0*2/1 2 0*11 2 1 0/1 2 0*11 2 3 0/1 2 0*14/0 1 2 0*9 3 0*3/0 1 2*2 0*7 2 1 3 0*2/0*2 1*2 2*3 4*2 2*2 1*2 0*3/0*4 1*3 5*2 1*2 0*5/0*6 5 6*2 7 0*6/0*6 5 6*2 5 0*6/0*7 5*2 0*7";
pub const BONES: &str = "16x16|#cbbf9f,#f4ecd6,#a89873,#b98a35,#e2b85a|0*16/0*2 1*2 0*12/0 1 2*2 1 0*5 1*2 0 1*2 0/0 1 2*3 1 0*3 1 2*4 1 0/0*2 1 2*3 1 0*3 1 2*2 1 0*2/0*3 1 2*3 1 0 1 2*2 3 0*3/0*4 1 2*3 1 2*2 3 0*4/0*5 1 2*4 3 0*5/0*6 1 2*3 1 0*5/0*5 1 2*2 3 2*2 1 0 4*2 0/0*4 1 2*2 3 0 1 2*2 1 4 5 0/0*2 1*2 2*2 3 0*3 1 2*3 1 0/0 1 2*3 3 0*5 1 2*3 1/0 1 2*3 1 0 4*2 0*2 1 2*2 3 0/0*2 1 3 1*2 0 4 5 4 0*2 3*2 0*2/0*16";
pub const COLLAR_LYING: &str = "16x10|#7d2f22,#b0482f,#4a1a12,#cfd3d8,#9a6c1c,#f2c94c,#fff0b0|0*16/0*3 1*8 0*5/0 1*2 2*8 1*2 0*3/1 2*2 0*8 2*2 1 0*2/1 2 0*10 2 3 0*2/1 2*2 0*11 3 0/0 1*2 2*3 4*2 2*3 1 3 0*3/0*3 1*3 5*2 1*3 0*5/0*5 5 6*2 7 0*7/0*6 5*2 0*8";
pub const BONES_LYING: &str = "28x14|#cbbf9f,#f4ecd6,#a89873,#b98a35,#e2b85a,#4a3a28|0*28/0*3 1*6 0*19/0*2 1 2*6 1 0*18/0*2 1 2*6 1 0*2 1*2 0*3 1*2 0*3 1*2 0*4/0*2 1 6*2 2*2 6*2 1 0 1 2*2 1 0 1 2*2 1 0 1 2*2 1 0*3/0*2 1 6*2 2*2 6*2 1 0 1 2*2 1 0 1 2*2 1 0 1 2*2 1 0*3/0*2 1 2*6 1 0*2 2*2 0*3 2*2 0*3 2*2 0*4/0*3 1 2*4 1 0*3 2*2 0*3 2*2 0*3 2*2 0 4*2 0/0*3 3 2*4 3 0*3 2*2 0*3 2*2 0*3 2*2 4 5*2 4/0*4 2*4 0*4 2*2 0*3 2*2 0*3 2*2 0 4 5 4/0*4 2 6*2 2 0*3 1 2*2 1 0 1 2*2 1 0 1 2*2 1 0 4 0/0*4 3 2*2 3 0*3 1 2*2 1 0 1 2*2 1 0 1 2*2 1 0*3/0*5 3*2 0*5 3*2 0*3 3*2 0*3 3*2 0*4/0*28";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::RESIDENTS;

    const NOW: i64 = 1_800_000_000;

    /// The town with Larry and Robert in it, and somebody new, who goes nowhere unless they're put.
    fn town() -> (World, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        for who in [LARRY, ROBERT] {
            let home = RESIDENTS.iter().find(|r| r.name == who).unwrap().home;
            let (x, y) = bar::place_of(&world, home).unwrap();
            let id = world.spawn_unit(crate::Race::Human, x as f32, y as f32 + 3.0, Default::default()).unwrap();
            world.units.iter_mut().find(|u| u.id == id).unwrap().name = who.into();
            assert!(world.enter_home(id, x, y));
        }
        let id = world.spawn_unit(crate::Race::Human, 120.0, 90.0, Default::default()).unwrap();
        let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
        (u.name, u.own_mind) = ("Wanda".into(), true);
        (world, id)
    }

    fn put(world: &mut World, id: u32, shop: &str) {
        world.exit_home(id);
        let (x, y) = bar::place_of(world, shop).unwrap();
        assert!(world.enter_home(id, x, y));
    }

    fn has(world: &World, id: u32, name: &str) -> bool {
        world.units.iter().find(|u| u.id == id).unwrap().custom_items.iter().any(|it| it.name.ends_with(name))
    }

    #[test]
    fn the_whole_of_it_can_be_done_where_each_step_is_and_nowhere_else() {
        let (mut world, id) = town();
        let mut story = Story::default();
        assert!(offered(&world, Spot::TOWN));
        assert!(next(&mut world, id, Spot::TOWN, &mut story, NOW).is_err(), "out in the street");
        put(&mut world, id, ROBERTS);
        assert!(next(&mut world, id, Spot::TOWN, &mut story, NOW).is_err(), "Larry's first");
        assert!(chat(&mut world, id, ROBERT, "", &story, NOW).unwrap().contains("ask Larry"));
        put(&mut world, id, LARRYS);
        assert!(next(&mut world, id, Spot::TOWN, &mut story, NOW).unwrap().contains("Dry Gulch"));
        assert!(world.units.iter().find(|u| u.id == id).unwrap().seat.is_some(), "they've sat down at the bar to hear it");
        assert!(world.chat_messages.last().unwrap().text.contains("Robert"));
        assert!(next(&mut world, id, Spot::TOWN, &mut story, NOW).is_err(), "Robert's next");
        put(&mut world, id, ROBERTS);
        next(&mut world, id, Spot::TOWN, &mut story, NOW).unwrap();
        assert!(has(&world, id, RIFLE_NAME));
        let u = world.units.iter().find(|u| u.id == id).unwrap().clone();
        assert!(u.held_item_id.is_some(), "it's handed to them");
        // Into the forest
        for (slug, thing) in [("summit-pass", COLLAR_NAME), ("quarry-hill", BONES_NAME)] {
            let spot = Spot::from_slug(slug).unwrap();
            let mut woods = World::generate_area(3, spot);
            let uid = woods.bring_in(world.units.iter().find(|u| u.id == id).unwrap().clone(), 20, 75).unwrap();
            assert!(offered(&woods, spot));
            assert!(next(&mut woods, uid, spot, &mut story, NOW).is_err(), "not from the edge of it");
            let (x, y) = in_the_ring(slug);
            let u = woods.units.iter_mut().find(|u| u.id == uid).unwrap();
            (u.x, u.y) = (x as f32 + 0.5, y as f32 + 0.5);
            next(&mut woods, uid, spot, &mut story, NOW).unwrap();
            assert!(has(&woods, uid, thing));
            world.units.iter_mut().find(|u| u.id == id).unwrap().custom_items = woods.units.iter().find(|u| u.id == uid).unwrap().custom_items.clone();
        }
        // And home again
        next(&mut world, id, Spot::TOWN, &mut story, NOW).unwrap();
        assert!(step(&story).is_none() && !has(&world, id, BONES_NAME) && !has(&world, id, COLLAR_NAME) && has(&world, id, RIFLE_NAME));
        assert!(next(&mut world, id, Spot::TOWN, &mut story, NOW).is_err(), "that's all there is so far");
        assert!(chat(&mut world, id, ROBERT, "", &story, NOW).unwrap().contains("out back"));
        assert_eq!(world.units.iter().find(|u| u.id == id).unwrap().custom_items.len(), 1, "one rifle");
    }

    #[test]
    fn what_there_is_to_find_can_be_walked_to_from_the_way_in() {
        for done in 2..=4 {
            for slug in ["summit-pass", "quarry-hill"] {
                let spot = Spot::from_slug(slug).unwrap();
                for seed in [1u64, 99, 31337] {
                    let world = World::generate_area(seed, spot);
                    for t in trails(spot, done) {
                        let end = travel::path(&world, t.from, t.to).last().copied().unwrap();
                        assert!(end.0.abs_diff(t.to.0).max(end.1.abs_diff(t.to.1)) <= 1, "{slug} {done}: {:?} to {:?} stops at {end:?}", t.from, t.to);
                    }
                }
            }
        }
        let lying = |slug: &str, done| trails(Spot::from_slug(slug).unwrap(), done).iter().any(|t| t.lies.is_some());
        assert!(lying("summit-pass", 2) && !lying("summit-pass", 3) && lying("quarry-hill", 3) && !lying("quarry-hill", 4) && !lying("quarry-hill", 2));
        assert!(trails(Spot::from_slug("high-pass").unwrap(), 3).is_empty() && trails(Spot::TOWN, 3).is_empty());
    }

    #[test]
    fn everything_in_it_can_be_drawn_and_is_said_by_somebody_who_lives_there() {
        for art in [RIFLE, COLLAR, BONES] {
            crate::validate_creation_art(art, false).unwrap();
        }
        for art in [COLLAR_LYING, BONES_LYING] {
            crate::pixel_art::parse_pixel_art(art, 32).unwrap();
        }
        for s in &STEPS {
            for l in s.scene {
                assert!([YOU, SEEN].contains(&l.who) || RESIDENTS.iter().any(|r| r.name == l.who));
                assert!(l.text.len() < 330, "too much to say at once: {}", l.text);
            }
            if let Place::With(who, shop) = s.place {
                assert!(RESIDENTS.iter().any(|r| r.name == who && r.home == shop));
            }
        }
        for name in [RIFLE_NAME, COLLAR_NAME, BONES_NAME] {
            assert!(keepsake(name) && keepsake(&format!("Common {name}")));
        }
        assert!(!keepsake("Common Sawmill Shotgun"));
    }
}
