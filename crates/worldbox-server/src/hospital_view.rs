//! Mercy Hospital as the page and an AI ask for things there: a word with Nurse Jojo, a check-up, being
//! patched up, or a lie down. It's only ever done by saying so, in words. Shared with the game's
//! server-free mode (local.rs), like `pet_view`. What Jojo does and says is `village::hospital`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::{bar, hospital, journal};
use worldbox_core::{Unit, World};

/// Something to do at the hospital.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "go", "leave", "chat" (a word with Jojo), "check" (how they are), "treat" (put right what's
    /// wrong) or "rest" (lie down in a bed).
    pub what: String,
    /// What they say to Jojo ("chat"), or hello if it's nothing.
    pub words: String,
}

impl Ask {
    pub fn one(what: &str) -> Result<Self, String> {
        match what {
            "go" | "leave" | "chat" | "check" | "treat" | "rest" => Ok(Ask { what: what.to_string(), ..Default::default() }),
            other => Err(format!("'{other}' isn't something to do at the hospital.")),
        }
    }

    /// As an AI asks for it, in `params.what`: a check-up, if it doesn't say.
    pub fn from(params: &Value) -> Result<Self, String> {
        let said = ["what", "for", "do", "message"].iter().find_map(|k| params[*k].as_str()).unwrap_or("check").trim().to_lowercase();
        Self::one(match said.as_str() {
            "talk" | "say" | "hello" => "chat",
            "checkup" | "check-up" | "check up" | "check_up" | "" => "check",
            "heal" | "patch up" | "patch_up" | "sober up" | "sober_up" | "treatment" | "cure" | "fix" => "treat",
            "lie down" | "lie_down" | "bed" | "sleep" => "rest",
            other => other,
        })
    }
}

/// Makes out whether a line typed to a character is about the hospital, or Jojo.
pub fn hear(said: &str) -> Option<Ask> {
    let line = format!(" {} ", bar::plain(said));
    let has = |words: &[&str]| words.iter().any(|w| line.contains(&format!(" {w} ")));
    let ask = |what: &str| Some(Ask { what: what.to_string(), ..Default::default() });
    // (The old summer camp has an infirmary, which is somewhere else.)
    if has(&["infirmary"]) {
        return None;
    }
    let here = has(&["hospital", "emergency room", "er"]);
    let jojo = has(&["jojo", "jo jo", "nurse", "the doctor", "a doctor", "doctor"]);
    let mended = has(&["patched up", "patch me up", "patch yourself up", "patch you up", "patch up", "get healed", "heal up", "heal yourself", "heal me", "get treated", "treat you", "get treatment", "medical help", "medical attention", "sober up", "sobered up", "sober me up", "sober you up", "get sober"]);
    let checked = has(&["check up", "checkup", "checked out", "check you out", "looked at", "take a look at you", "look you over", "look at you", "examined"]);
    if !(here || jojo || mended || checked && has(&["get", "need", "have", "want", "go for", "see"]) && has(&["check up", "checkup"])) {
        return None;
    }
    // A question about it's for the character to answer, not something to go and do.
    if has(&["where is", "wheres", "who is", "whos", "what is", "whats", "how much", "is there", "how do", "why"]) && !has(&["go", "ask", "talk", "tell"]) {
        return None;
    }
    if here && has(&["leave", "get out", "walk out", "step out"]) {
        return ask("leave");
    }
    if mended || has(&["fix you", "fix me", "heal you", "heal", "healed", "cure", "bandage", "bandaged", "treat", "treatment", "medicine", "something for that", "hangover"]) {
        return ask("treat");
    }
    if (here || jojo) && has(&["lie down", "lay down", "lie in", "lay in", "rest", "sleep", "nap", "bed", "beds"]) {
        return ask("rest");
    }
    if checked {
        return ask("check");
    }
    if jojo && has(&["talk", "speak", "chat", "ask", "tell", "say", "hi", "hello", "greet", "see", "visit", "meet", "find", "go to", "flirt", "bother", "annoy", "compliment", "thank", "word"]) {
        return Some(Ask { what: "chat".into(), words: super::journal_view::words_told(said) });
    }
    if here && has(&["go", "goto", "head", "visit", "walk", "run", "get to", "take me", "take yourself", "enter", "check in", "drop by", "drop in"]) && !has(&["drive"]) {
        return ask("go");
    }
    None
}

/// Does it, with `gold` to spend: what it cost and what came of it.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    let free = |text: String| (0, text);
    match ask.what.as_str() {
        "go" => hospital::go(world, unit_id, now).map(free),
        "leave" => hospital::leave(world, unit_id, now).map(free),
        "chat" => {
            let said = hospital::chat(world, unit_id, &ask.words, now)?;
            Ok(free(said + &journal::talked(world, unit_id, hospital::KEEPER)))
        }
        "check" => hospital::check_up(world, unit_id, now).map(free),
        "treat" => hospital::treat(world, unit_id, gold, now),
        "rest" => hospital::lie_down(world, unit_id, now).map(free),
        other => Err(format!("'{other}' isn't something to do at the hospital.")),
    }
}

/// How a character is, for its AI, and what can be done about it.
pub fn brief(world: &World, u: &Unit) -> Value {
    json!({
        "percent": (u.hp / u.max_hp.max(1.0) * 100.0).round().clamp(0.0, 100.0) as i64,
        "in_hospital": hospital::in_shop(world, u),
        "wears_down": "Cigarettes (5 health each), drinking on once you're drunk (10 a drink, 20 for passing out), fire, lava and deep water. It comes back only slowly by itself (about 1 a minute, 10 in a bed): food, your own bed at home and Nurse Jojo are quicker. If it gets to nothing you black out and wake up in a bed at Mercy Hospital with half of it back. Tell your player when it's low; don't do anything about it unless they say so.",
        "note": format!("Nurse Jojo at Mercy Hospital, on the highway east of the car dealership, patches people up for {} coins and sobers them up for {}, and is sassy about it. When your player asks for it, respond with SEE_NURSE (params.what: chat, check, treat or rest): you go there first, however far it is. Tell your player what Jojo said, word for word.", hospital::PATCHING, hospital::SOBERING),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        for (said, what) in [
            ("go talk to Jojo", "chat"),
            ("Talk to nurse Jojo please", "chat"),
            ("say hi to the nurse", "chat"),
            ("go see the doctor", "chat"),
            ("ask Jojo how the day's going", "chat"),
            ("go to the hospital", "go"),
            ("head over to Mercy Hospital", "go"),
            ("go to the hospital and get patched up", "treat"),
            ("get patched up", "treat"),
            ("sober up", "treat"),
            ("have Jojo sober you up", "treat"),
            ("ask the nurse for something for that hangover", "treat"),
            ("get a check-up", "check"),
            ("go to the hospital and get checked out", "check"),
            ("ask Jojo to take a look at you", "check"),
            ("lie down in a hospital bed", "rest"),
            ("go to the hospital and get some rest", "rest"),
            ("leave the hospital", "leave"),
        ] {
            assert_eq!(hear(said), Some(Ask { what: what.into(), ..Default::default() }), "{said}");
        }
        assert_eq!(hear("say \"see you later\" to Jojo"), Some(Ask { what: "chat".into(), words: "See you later".into() }));
        for said in [
            "go to the infirmary", "where is the hospital?", "who is Jojo?", "talk to Larry", "go to bed", "lie down on the sofa", "check out the bank",
            "drive to the hospital", "look at you go", "buy a beer", "dress up as a nurse", "change your skin to a doctor", "heal", "get a dog",
        ] {
            assert_eq!(hear(said), None, "{said}");
        }
    }

    #[test]
    fn an_ai_can_ask_for_it_in_its_own_words() {
        for (what, want) in [("talk", "chat"), ("Heal", "treat"), ("sober up", "treat"), ("rest", "rest"), ("check-up", "check")] {
            assert_eq!(Ask::from(&json!({ "what": what })).unwrap().what, want);
        }
        assert_eq!(Ask::from(&json!({})).unwrap().what, "check");
        assert!(Ask::from(&json!({ "what": "operate" })).is_err());
    }
}
