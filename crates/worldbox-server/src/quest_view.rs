//! The main quest as the page and an AI see it: what's next, what's been said so far, and what a line
//! typed to a character has to do with it. It's only ever gone on with because somebody said so in words. Shared with the
//! game's server-free mode (local.rs), like `pet_view`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::quest::{self, Place, Step, Story, DOG, LARRY, LARRYS, ROBERT, ROBERTS, STEPS};
use worldbox_core::village::{bar, journal, travel, Spot};
use worldbox_core::{Unit, World};

pub const TITLE: &str = "The Missing Dog";

/// How it's written down with the character, and read back.
pub fn save(story: &Story) -> Value {
    json!(story.0)
}

pub fn load(v: &Value) -> Story {
    Story(v.as_object().into_iter().flatten().filter_map(|(k, n)| Some((k.clone(), n.as_u64()?.min(STEPS.len() as u64) as u8))).collect())
}

/// What there is to do next, whatever part of the map they're in.
pub fn todo(story: &Story) -> &'static str {
    quest::step(story).map_or("You found Sawdust, and brought him home to Robert. There's more of this story to come.", |s| s.todo)
}

/// Puts whoever they've met by getting this far in their journal.
pub fn remember(u: &mut Unit, story: &Story) {
    for (who, _) in [(LARRY, 1), (ROBERT, 2)].into_iter().filter(|(_, n)| story.done(DOG) >= *n) {
        journal::remember(u, who);
    }
}

/// Everything that's been said or found so far, a conversation at a time.
fn scenes(story: &Story) -> Vec<Value> {
    STEPS[..story.done(DOG)].iter().map(scene).collect()
}

fn scene(s: &Step) -> Value {
    json!({ "title": s.title, "got": s.got, "lines": s.scene.iter().map(|l| json!({ "who": l.who, "text": l.text })).collect::<Vec<_>>() })
}

/// Everything about it for the page, or nothing where there's no such quest.
pub fn view(world: &World, here: Spot, story: &Story) -> Value {
    if !quest::offered(world, here) {
        return Value::Null;
    }
    let done = story.done(DOG);
    json!({
        "id": DOG,
        "step": done,
        "steps": STEPS.len(),
        "detail": todo(story),
        "scenes": scenes(story),
    })
}

/// What a character's AI is told: only what they'd know by now.
pub fn brief(story: &Story) -> Value {
    let step = quest::step(story);
    let last = story.done(DOG).checked_sub(1).map(|i| scene(&STEPS[i]));
    json!({
        "title": TITLE,
        "goal": todo(story),
        "place": step.map(|s| match s.place { Place::With(who, shop) => format!("{who}, at {}", travel::the(shop)), Place::Stones(_) => s.place.spot().name().to_string() }),
        "how": step.map(|s| format!("respond with DO_QUEST ({}): you go there, however far it is, and once you're there it's done, or DO_QUEST again picks up what you find. TALK_TO (params.target_poi Larry or Robert) has a word with them.", s.act)),
        "last_scene": last,
    })
}

/// Something to do about it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "next" (get on with it: go to where the next step is, or do it if they're there), "take" (go
    /// there and do it), "look" (see what's there) or "talk" (have a word with `with`).
    pub what: String,
    pub with: String,
    /// What they say to them, when there's nothing of the quest's to say; hello if it's nothing.
    pub words: String,
}

impl Ask {
    pub fn one(what: &str, with: &str) -> Result<Self, String> {
        let who = [LARRY, ROBERT].into_iter().find(|n| n.eq_ignore_ascii_case(with.trim()));
        match what {
            "talk" if who.is_none() => Err(format!("Only {LARRY} and {ROBERT} know anything about it.")),
            "next" | "take" | "look" | "talk" => Ok(Ask { what: what.to_string(), with: who.unwrap_or_default().to_string(), ..Default::default() }),
            other => Err(format!("'{other}' isn't something to do about a quest.")),
        }
    }

    /// Where somebody has to go to do it, how far along they are, and what they'll do when they get
    /// there; or nothing, if they're there already.
    pub fn way(&self, world: &World, u: &Unit, here: Spot, story: &Story) -> Result<Option<(Place, Ask)>, String> {
        let place = self.place(story).ok_or_else(|| format!("{} has done all there is to do for now. There's more of the story to come.", u.name))?;
        // (Not on top of what they're after, but beside it, is there already.)
        if quest::how_far(world, u, here, place).is_some_and(|d| d <= quest::IN_REACH) {
            return Ok(None);
        }
        let then = match (self.what.as_str(), place) {
            // Sent to look, that's what they do: whether they pick it up is for them to say.
            ("next", Place::Stones(_)) => Ask { what: "look".into(), ..Default::default() },
            // (By the time they're there it's whoever they went to see that matters.)
            ("next", Place::With(who, _)) => Ask { what: "talk".into(), with: who.into(), words: self.words.clone() },
            _ => self.clone(),
        };
        Ok(Some((place, then)))
    }

    fn place(&self, story: &Story) -> Option<Place> {
        let step = quest::step(story);
        match self.who() {
            Some(who) => Some(Place::With(who, if who == LARRY { LARRYS } else { ROBERTS })),
            None => step.map(|s| s.place),
        }
    }

    fn who(&self) -> Option<&'static str> {
        [LARRY, ROBERT].into_iter().find(|n| *n == self.with)
    }
}

/// Does it, for somebody who's there: what came of it.
pub fn act(world: &mut World, unit_id: u32, here: Spot, story: &mut Story, ask: &Ask, now: i64) -> Result<String, String> {
    // (Whoever they've been to see goes in their journal, or has more written about them there.)
    let with = ask.who().or(match quest::step(story).map(|s| s.place) {
        Some(Place::With(who, _)) if ask.what != "look" => Some(who),
        _ => None,
    });
    let said = get_on(world, unit_id, here, story, ask, now)?;
    Ok(said + &with.map_or(String::new(), |who| journal::talked(world, unit_id, who)))
}

fn get_on(world: &mut World, unit_id: u32, here: Spot, story: &mut Story, ask: &Ask, now: i64) -> Result<String, String> {
    if let Some(who) = ask.who() {
        let theirs = quest::step(story).is_some_and(|s| matches!(s.place, Place::With(w, _) if w == who));
        if !theirs {
            return quest::chat(world, unit_id, who, &ask.words, story, now);
        }
    }
    if ask.what == "look" {
        let u = world.units.iter().find(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
        return Ok(match story.done(DOG) {
            2 => format!("{} followed the paw prints into a ring of great stones. There's nobody about, and not a sound. There's a dog's collar lying in the grass.", u.name),
            3 => format!("{} followed the tracks into Quarry Hill, and stopped dead. Nephilim! Giants, taller than the trees, standing all round another ring of stones. There are bones lying in the grass between them.", u.name),
            _ => return Err(format!("There's nothing there for {} to find.", u.name)),
        });
    }
    quest::next(world, unit_id, here, story, now)
}

/// Makes out whether a line typed to a character is about the quest ("talk to Larry", "look for the
/// dog", "pick up the bones"), going by how far along they are: the same words mean other things
/// when they aren't looking for a dog.
pub fn hear(said: &str, story: &Story) -> Option<Ask> {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    if has(&["dont", "do not", "never", "auction", "bid", "buy", "sell", "how do i"]) || line.split_whitespace().count() > 20 {
        return None;
    }
    let ask = |what: &str, with: &str| Some(Ask { what: what.into(), with: with.into(), ..Default::default() });
    let done = story.done(DOG);
    let step = quest::step(story);
    if step.is_some() && has(&["quest", "main quest", "next step"]) && has(&["do", "start", "begin", "continue", "carry on", "get on", "go on", "next", "work on", "keep going", "finish"]) && !has(&["what", "whats", "which", "stop"]) {
        return ask("next", "");
    }
    let dog = has(&["dog", "sawdust", "hound", "roberts dog"]);
    let tracks = has(&["tracks", "prints", "paw prints", "pawprints", "footprints", "trail"]);
    let after = has(&["find", "look for", "looking for", "search for", "search", "track", "track down", "rescue", "save"]);
    let picks = has(&["pick up", "pick", "take", "get", "grab", "collect"]);
    match done {
        2 | 3 if (dog || tracks || done == 3 && has(&["bones"])) && after || has(&["follow"]) && tracks => return ask("look", ""),
        2 if has(&["collar"]) && picks || has(&["pick it up"]) => return ask("take", ""),
        3 if has(&["bones", "bone", "remains"]) && picks || has(&["pick it up", "pick them up"]) => return ask("take", ""),
        4 if has(&["bones", "sawdust", "remains", "collar"]) && has(&["give", "bring", "take", "deliver", "return", "hand", "show", "carry"]) => return ask("next", ""),
        4 if has(&["robert"]) && has(&["tell", "tell him"]) => return ask("next", ""),
        _ => {}
    }
    let talks = has(&["talk to", "talk with", "speak to", "speak with", "chat with", "chat to", "have a word with", "go and see", "go see", "go to see", "ask", "visit", "meet", "find", "question", "go to"]);
    // ("Ask Larry for a beer" is what the bar's for.)
    let other = has(&["for a", "for another", "for some", "menu", "drink", "drinks", "beer", "tab", "lager", "stout", "whiskey"]) && !has(&["nephilim", "giants", "loggers", "town"]);
    // (Nobody's told them about Robert till Larry has.)
    let who = if has(&["larry", "bartender", "barkeeper", "barkeep", "barman"]) {
        LARRY
    } else if has(&["robert"]) || done > 0 && has(&["kook", "trailer guy", "trailer park guy", "crazy guy", "crazy old guy", "crazy old man", "old man", "old guy"]) {
        ROBERT
    } else {
        return None;
    };
    if talks && !other {
        return ask("talk", who);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(n: u8) -> Story {
        Story([(DOG.to_string(), n)].into())
    }

    #[test]
    fn plain_words_are_understood_when_they_fit() {
        for (n, said, what, with) in [
            (0, "go talk to Larry", "talk", "Larry"),
            (0, "Ask Larry what's going on in this town", "talk", "Larry"),
            (0, "start the quest", "next", ""),
            (1, "go and see Robert", "talk", "Robert"),
            (1, "talk to robert about the nephilim", "talk", "Robert"),
            (2, "find the dog", "look", ""),
            (2, "Look for Sawdust in the forest", "look", ""),
            (2, "follow the tracks", "look", ""),
            (0, "ask the bartender what's been happening", "talk", "Larry"),
            (1, "go talk to the crazy trailer park guy", "talk", "Robert"),
            (2, "look for tracks", "look", ""),
            (2, "pick up the collar", "take", ""),
            (2, "pick it up", "take", ""),
            (3, "find the bones", "look", ""),
            (3, "follow the paw prints", "look", ""),
            (3, "pick up the bones", "take", ""),
            (4, "take the bones back to Robert", "next", ""),
            (4, "tell Robert what happened", "next", ""),
            (4, "continue the quest", "next", ""),
        ] {
            assert_eq!(hear(said, &at(n)), Some(Ask { what: what.into(), with: with.into(), ..Default::default() }), "{said}");
        }
        for (n, said) in [
            (0, "find the dog"), (0, "talk to the old man"), (0, "pick it up"), (0, "pick up the bones"), (5, "find the dog"), (5, "do the quest"), (0, "ask Larry for a beer"), (0, "go to the bar"), (1, "bring the dog"), (2, "walk the dog"),
            (2, "what's the quest?"), (0, "buy Larry a drink"), (3, "follow Dave"), (2, "go home"), (0, "say hi to Larry"), (4, "take a seat"),
        ] {
            assert_eq!(hear(said, &at(n)), None, "{said}");
        }
    }

    #[test]
    fn it_is_written_down_and_read_back() {
        assert_eq!(load(&save(&at(3))), at(3));
        assert_eq!(load(&Value::Null), Story::default());
        assert_eq!(load(&json!({ "missing-dog": 200 })).done(DOG), STEPS.len());
        for n in 0..=5 {
            let b = brief(&at(n));
            assert_eq!(b["how"].is_null(), n == 5);
            assert_eq!(b["last_scene"].is_null(), n == 0);
        }
    }
}
