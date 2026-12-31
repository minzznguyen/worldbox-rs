//! Who a character knows, as the page's journal and an AI see it, and what a line typed to them has
//! to do with it: having a word with somebody, or looking up who they've met. Shared with the game's
//! server-free mode (local.rs), like `pet_view`. Who's met when, and what's found out about them, is
//! `village::journal`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::residents::{is_resident_name, resident_index, RESIDENTS};
use worldbox_core::village::{bar, journal, resident_art};
use worldbox_core::pixel_art::{parse_pixel_art, MAX_AVATAR_ART_DIM};
use worldbox_core::{Unit, World};

/// One of the residents' pictures. (They're drawn the once.)
fn face(name: &str) -> String {
    static FACES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    // (Head and shoulders, as big as each other.)
    let all = FACES.get_or_init(|| {
        let one = |i: usize| {
            let p = parse_pixel_art(&resident_art::avatar(i).0, MAX_AVATAR_ART_DIM).ok()?;
            let rows = p.pixels.chunks(p.width).position(|r| r.iter().any(|c| c[3] > 0))?;
            let tall = (p.width * 7 / 8).min(p.height - rows);
            Some(super::icons::pixels_data_url(RESIDENTS[i].name, p.width, tall, &p.pixels[rows * p.width..(rows + tall) * p.width]))
        };
        (0..RESIDENTS.len()).map(|i| one(i).unwrap_or_default()).collect()
    });
    resident_index(name).map_or(String::new(), |i| all[i].clone())
}

/// The journal, for the page: whoever was met last comes first.
pub fn view(u: &Unit) -> Value {
    json!({
        "met": journal::pages(u).into_iter().rev().map(|(r, notes, more)| json!({
            "name": r.name, "home": r.home, "looks": journal::at_first_sight(r.name), "notes": notes, "more": more, "face": face(r.name),
        })).collect::<Vec<_>>(),
        // (Whoever's still to be met, without giving away who they are.)
        "still": RESIDENTS.iter().filter(|r| !journal::knows(u, r.name)).map(|r| json!({ "looks": journal::at_first_sight(r.name), "home": r.home })).collect::<Vec<_>>(),
        "of": RESIDENTS.len(),
    })
}

/// Gives somebody their journal back (`kept` is the [`view`] the page kept).
pub fn restore(u: &mut Unit, kept: &Value) {
    let met = kept["met"].as_array().into_iter().flatten().rev();
    journal::restore(u, met.map(|m| (m["name"].as_str().unwrap_or_default().to_string(), m["notes"].as_array().map_or(1, Vec::len))));
}

/// What a character calls somebody: by name if they know it, and otherwise by what they look like.
pub fn called<'a>(u: &Unit, name: &'a str) -> &'a str {
    if is_resident_name(name) && !journal::knows(u, name) { journal::at_first_sight(name) } else { name }
}

/// Who a character's AI knows: with everything they've found out, or only who they are.
pub fn brief(u: &Unit, all: bool) -> Value {
    json!({
        "people": journal::pages(u).into_iter().map(|(r, notes, more)| {
            let mut v = json!({ "name": r.name, "found_at": journal::found_at(r), "know": if all { notes } else { notes.into_iter().take(1).collect() } });
            if all {
                v["more_to_find_out"] = json!(more);
            }
            v
        }).collect::<Vec<_>>(),
        "still_to_meet": RESIDENTS.len() - journal::pages(u).len(),
        "meet_the_neighbors": "A quest to say hello to everybody who lives in town. Only go and meet people when your player tells you to; TALK_TO with params.target_poi \"everybody\" goes to whoever's next, one at a time.",
        "note": "These are the only townspeople you know, and this is all you know about them. Everybody else is a stranger: call them by what they look like, and don't use a name or tell your player anything about them that you haven't been told. When your player wants you to meet or talk to somebody, respond with TALK_TO (params.target_poi: a name, what they do, or left out for whoever's nearest): you go to them first. params.message is what you say to them, out loud, in your own words: write one, up to 140 characters. It goes over your head and in the World Chat, which your reply to your player doesn't. SHOW_JOURNAL opens the journal on your player's screen.",
    })
}

/// The one person a name could be, if there's just the one.
pub fn only_one(name: &str) -> Option<&'static str> {
    journal::named(name).filter(|n| n.len() == 1).map(|n| n[0])
}

/// Whoever's next of everybody there is to meet.
pub const ROUND: &str = "everybody";
/// What else that's called.
const ROUNDS: [&str; 16] = [
    "everybody", "everyone", "everybody in town", "everyone in town", "somebody new", "someone new", "everybody new", "new people", "people", "locals", "neighbors", "neighbours", "next person", "next one", "next neighbor", "next neighbour",
];

/// Something to do with the people of the town.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ask {
    /// "talk" (have a word with `with`, or whoever's nearest), "say" (out loud, to nobody in
    /// particular), "about" (what's known of `with`) or "journal" (who they've met).
    pub what: String,
    pub with: String,
    /// What they're to say, for the first two: hello, if it's nothing.
    pub words: String,
}

impl Ask {
    /// Whether it's the next of everybody there is still to meet: "greet everybody in town".
    pub fn round(&self) -> bool {
        self.what == "talk" && self.with == ROUND
    }

    /// A word with somebody, or with the next of everybody.
    pub fn talk(with: &str) -> Self {
        let with = with.trim();
        Ask { what: "talk".into(), with: if ROUNDS.contains(&bar::plain(with).as_str()) { ROUND } else { with }.to_string(), ..Default::default() }
    }

    /// With this to say to them.
    pub fn saying(self, words: &str) -> Self {
        Ask { words: words.trim().to_string(), ..self }
    }

    /// The same, of somebody by what they look like (or who they are, if that's known).
    pub fn of(name: &str) -> Self {
        Ask { what: "talk".into(), with: journal::at_first_sight(name).to_string(), ..Default::default() }
    }

    /// Whether it's somebody in particular they're to go and talk to.
    pub fn somebody(&self) -> bool {
        self.what == "talk" && journal::named(&self.with).is_some_and(|n| n.len() == 1)
    }
}

/// Who a line goes on to say, and what's left of it after that.
fn whom(rest: &str) -> Option<(String, String)> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    (1..=words.len().min(14)).rev().find_map(|n| {
        let name = words[..n].join(" ");
        journal::named(&name).map(|_| (name, words[n..].join(" ")))
    })
}

/// What a character's been told to say, word for word: "say good morning", "say \"howdy\" to Dave",
/// "tell Lou the locker's great". (Not "say hello to Dave", which is for them to put as they like.)
fn told_to_say(said: &str, trade: &[&str]) -> Option<Ask> {
    const QUOTES: [char; 5] = ['"', '\u{201c}', '\u{201d}', '\u{2018}', '\''];
    let said = said.trim();
    let (verb, rest) = said.split_once(|c: char| c.is_whitespace() || c == ':')?;
    let rest = rest.trim_start_matches([' ', ':', ',']);
    let one = |name: &str| ["them", "him", "her"].contains(&bar::plain(name).as_str()) || journal::named(name).is_some_and(|n| n.len() == 1);
    let put = |ask: Ask, words: &str| {
        let words = words.trim().trim_matches(QUOTES).trim();
        let words = words.strip_prefix("that ").unwrap_or(words);
        let mut cs = words.chars();
        let words = cs.next().map(|c| c.to_uppercase().chain(cs).collect::<String>())?;
        words.chars().any(char::is_alphanumeric).then(|| ask.saying(&words))
    };
    match verb.to_lowercase().as_str() {
        "say" | "shout" | "yell" | "announce" => {
            // (Hello's for them to say in their own way, and "something" for them to think of.)
            let line = bar::plain(rest);
            if ["hi", "hello", "hey", "hi to", "hello to", "hey to", "something", "anything"].iter().any(|w| line == *w || w.ends_with(" to") && line.starts_with(&format!("{w} "))) || line.starts_with("something to ") {
                return None;
            }
            if let Some((words, name)) = rest.rsplit_once(" to ").filter(|(_, name)| one(name)) {
                return put(Ask::talk(name), words);
            }
            put(Ask { what: "say".into(), ..Default::default() }, rest)
        }
        "tell" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let n = (1..words.len().min(9)).rev().find(|n| one(&words[..*n].join(" ")))?;
            let left = words[n..].join(" ");
            let line = format!(" {} ", bar::plain(&left));
            // ("Tell Larry I want a beer" is for the bar to see to.)
            if trade.iter().any(|w| line.contains(&format!(" {w} "))) || line.starts_with(" to ") || line.starts_with(" about ") {
                return None;
            }
            put(Ask::talk(&words[..n].join(" ")), &left)
        }
        _ => None,
    }
}

/// The words of it, if a line has them told what to say.
pub fn words_told(said: &str) -> String {
    told_to_say(said, &TRADE).map(|a| a.words).unwrap_or_default()
}

/// What people buy, sell and keep: a line with any of it is for the shops.
const TRADE: [&str; 45] = [
    "buy", "sell", "order", "beer", "drink", "drinks", "menu", "tab", "lager", "whiskey", "loan", "deposit", "withdraw", "interest", "savings", "coins", "gems", "car", "cars", "price", "prices", "gun", "guns", "weapon", "weapons", "armor", "armour", "pet", "pets", "dog", "cat", "rent", "locker", "lockers",
    "house", "land", "lot", "auction", "bid", "coffee", "latte", "food", "groceries", "cigarettes", "job",
];

/// Makes out whether a line typed to a character is about talking to one of the townspeople, or who
/// they know. (What's for the shops to see to, "ask Larry for a beer", isn't.)
pub fn hear(said: &str) -> Option<Ask> {
    let line = format!(" {} ", bar::plain(said));
    if let Some(ask) = told_to_say(said, &TRADE) {
        return Some(ask);
    }
    let any = |line: &str, words: &[&str]| words.iter().any(|w| line.contains(&format!(" {w} ")));
    let has = |words: &[&str]| any(&line, words);
    if line.split_whitespace().count() > 24 || has(&["dont", "do not", "never", "stop"]) {
        return None;
    }
    let ask = |what: &str, with: &str| Some(Ask { what: what.into(), with: with.into(), ..Default::default() });
    if has(&["who have you met", "who all have you met", "whove you met", "who do you know", "who did you meet", "have you met anybody", "have you met anyone", "do you know anybody", "do you know anyone", "people you know", "people youve met", "people you have met"])
        || has(&["journal"]) && (line.split_whitespace().count() < 3 || has(&["open", "show", "read", "check", "see", "look at", "look in", "pull up", "bring up", "whats in", "what is in", "get out", "view"]))
    {
        return ask("journal", "");
    }
    for asks in ["what do you know about ", "what have you learned about ", "what have you found out about ", "tell me about ", "tell me more about ", "tell me what you know about ", "who is ", "whos ", "have you met ", "do you know "] {
        if let Some((_, rest)) = line.split_once(&format!(" {asks}")) {
            return whom(rest).filter(|(name, left)| left.is_empty() && journal::named(name).is_some_and(|n| !n.is_empty())).and_then(|(name, _)| ask("about", &name));
        }
    }
    // (Whoever's meant has to be somebody in particular, for these.)
    let certain = ["visit ", "find ", "ask ", "go see ", "go and see ", "go to see ", "look for ", "go to "];
    let talks = [
        "talk to ", "talk with ", "talk at ", "speak to ", "speak with ", "chat with ", "chat to ", "chat up ", "have a word with ", "have a chat with ", "strike up a conversation with ", "start a conversation with ", "say hi to ", "say hello to ", "say hey to ", "introduce yourself to ", "greet ", "meet ",
        "get to know ", "make friends with ",
    ];
    for (verbs, certain) in [(&talks[..], false), (&certain[..], true)] {
        for verb in verbs {
            let Some((before, rest)) = line.split_once(&format!(" {verb}")) else { continue };
            let Some((name, left)) = whom(rest) else { continue };
            if any(&format!(" {before} "), &TRADE) || any(&format!(" {left} "), &TRADE) || certain && journal::named(&name).is_some_and(|n| n.is_empty()) {
                return None;
            }
            // (All of them's one at a time: whoever's next. Those in the room are "everybody here".)
            let round = ROUNDS.contains(&name.strip_prefix("the ").unwrap_or(&name)) && !left.split(' ').any(|w| w == "here");
            return ask("talk", if round { ROUND } else { &name });
        }
    }
    if has(&["quest"]) && has(&["neighbors", "neighbours", "meet the neighbors", "greeting quest"]) && has(&["do", "start", "begin", "continue", "carry on", "work on", "keep going"]) {
        return ask("talk", ROUND);
    }
    if has(&["who is left to meet", "whos left to meet", "who havent you met", "who have you not met", "who do you still need to meet", "who do you still have to meet", "who else is there to meet"]) {
        return ask("journal", "left");
    }
    if ["introduce yourself", "say hi", "say hello", "make friends", "talk", "speak", "say something", "say something to them", "speak to them", "keep talking"].iter().any(|w| line.trim().trim_end_matches(" please") == *w || line.trim() == format!("go {w}")) {
        return ask("talk", "somebody");
    }
    None
}

/// Does it: what came of it.
pub fn act(world: &mut World, unit_id: u32, ask: &Ask, now: i64) -> Result<String, String> {
    if ask.what == "talk" {
        return journal::talk(world, unit_id, &ask.with, &ask.words, now);
    }
    if ask.what == "say" {
        return journal::aloud(world, unit_id, &ask.words, now);
    }
    let u = world.units.iter().find(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
    let met = journal::pages(u);
    if ask.what == "about" {
        let meant = journal::named(&ask.with).unwrap_or_default();
        let known: Vec<String> = met.iter().filter(|p| meant.contains(&p.0.name)).map(|(r, notes, _)| format!("{}, at {}. {}", r.name, journal::found_at(r), notes.join(" "))).collect();
        return Ok(if known.is_empty() { format!("{} hasn't met them yet, so there's nothing about them in the journal.", u.name) } else { known.join(" ") });
    }
    if ask.with == "left" {
        let left: Vec<String> = RESIDENTS.iter().filter(|r| !journal::knows(u, r.name)).map(|r| format!("{} ({})", journal::at_first_sight(r.name), r.home)).collect();
        return Ok(match left.len() {
            0 => format!("{} has met everybody in town.", u.name),
            n => format!("{} still has {n} of the {} people in town to meet: {}.", u.name, RESIDENTS.len(), left.join(", ")),
        });
    }
    let names: Vec<&str> = met.iter().rev().map(|p| p.0.name).collect();
    Ok(match names[..] {
        [] => format!("{} hasn't met anybody yet. The journal's empty: go somewhere and say hello.", u.name),
        [one] => format!("{} has only met {one} so far.", u.name),
        [ref rest @ .., last] => format!("{} has met {} of the {} people in town: {} and {last}.", u.name, names.len(), RESIDENTS.len(), rest.join(", ")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        for (said, what, with) in [
            ("go talk to the barista", "talk", "the barista"),
            ("Talk to Lovely Linda", "talk", "lovely linda"),
            ("say hi to that lady over there", "talk", "that lady"),
            ("go introduce yourself to the teacher at the school", "talk", "the teacher"),
            ("talk to them again", "talk", "them"),
            ("go meet Pastor Pete", "talk", "pastor pete"),
            ("get to know Dave", "talk", "dave"),
            ("go talk to the car salesman", "talk", "the car salesman"),
            ("visit Buck", "talk", "buck"),
            ("ask Alex what they do for a living", "talk", "alex"),
            ("introduce yourself", "talk", "somebody"),
            ("say hello", "talk", "somebody"),
            ("greet everybody in town", "talk", "everybody"),
            ("say hello to everyone", "talk", "everybody"),
            ("say hello to everyone here", "talk", "everyone"),
            ("go meet the neighbors", "talk", "everybody"),
            ("greet the next person", "talk", "everybody"),
            ("go meet somebody new", "talk", "everybody"),
            ("do the meet the neighbors quest", "talk", "everybody"),
            ("who haven't you met?", "journal", "left"),
            ("talk to a man in a checked jacket and a red tie", "talk", "a man in a checked jacket and a red tie"),
            ("who have you met?", "journal", ""),
            ("open your journal", "journal", ""),
            ("journal", "journal", ""),
            ("what do you know about Dave?", "about", "dave"),
            ("who's the bartender?", "about", "the bartender"),
        ] {
            assert_eq!(hear(said), Some(Ask { what: what.into(), with: with.into(), ..Default::default() }), "{said}");
        }
        // What they're told to say, they say.
        for (said, what, with, words) in [
            ("say good morning, everybody!", "say", "", "Good morning, everybody!"),
            ("Say \"howdy, partner\" to Dave", "talk", "Dave", "Howdy, partner"),
            ("say thanks for everything to the barista", "talk", "the barista", "Thanks for everything"),
            ("tell Lou that it's a lovely day", "talk", "Lou", "It's a lovely day"),
            ("tell the pastor you'll be there on Sunday", "talk", "the pastor", "You'll be there on Sunday"),
            ("shout: I love this town", "say", "", "I love this town"),
            ("tell them I said thanks", "talk", "them", "I said thanks"),
            ("speak", "talk", "somebody", ""),
            ("say something", "talk", "somebody", ""),
            ("say hey to Lou", "talk", "lou", ""),
        ] {
            assert_eq!(hear(said), Some(Ask { what: what.into(), with: with.into(), words: words.into() }), "{said}");
        }
        for said in [
            "tell Larry I want a beer", "tell me about the town", "tell everybody to go home", "say", "say ...",
            "ask Larry for a beer", "talk to Banker Bill about a loan", "find somebody", "go to the bank", "meet me at the bar", "don't talk to Dave", "who is the president?", "tell me about the town", "find the dog",
            "visit my locker", "buy a coffee and talk to Linda", "write in your journal that it rained", "go to the car dealership", "what's the time", "find a seat", "ask for the menu", "sell Dave the car", "chat",
        ] {
            assert_eq!(hear(said), None, "{said}");
        }
    }
}
