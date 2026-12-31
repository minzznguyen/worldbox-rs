//! Playing an instrument as the page and an AI see it: what a character has to play, what it's
//! playing, and what a line typed to it asks for. Shared with the game's server-free mode (local.rs),
//! like `grocer_view`, which sells the instruments and does what's made out here.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::{bar, grocer, music};
use worldbox_core::{Unit, World};

use super::grocer_view::Ask;

/// Said when the board with the songs and the keys is put up.
pub const BOARD_LINE: &str = "Here you go. Pick a song for me to play, or play it yourself on the keys.";

/// What Gwen has of them, for the list of what she sells.
pub fn stock() -> Vec<Value> {
    music::STOCK
        .iter()
        .enumerate()
        .map(|(i, s)| json!({ "name": s.name, "kind": music::KIND, "price": s.price, "note": s.note, "heals": 0, "drunk": false, "smoked": false, "plays": true, "comes": 1, "cafe": false, "icon": super::icons::icon_data_url(music::art(i)) }))
        .collect()
}

/// What somebody has to play, what they're playing, and what they know.
pub fn view(world: &World, u: &Unit) -> Value {
    json!({
        "instruments": music::carried(u).iter().map(|&(i, v)| { let it = &u.custom_items[i]; json!({ "id": it.id, "name": it.name, "voice": music::VOICES[v as usize], "icon": super::icons::icon_data_url(&it.art), "held": u.held_item_id == Some(it.id) }) }).collect::<Vec<_>>(),
        "piano": music::piano_here(world, u),
        "playing": u.playing.as_ref().map(|p| json!({ "on": p.on, "title": p.title, "until": p.until })),
        "songs": music::SONGS.iter().map(|s| s.title).collect::<Vec<_>>(),
    })
}

/// What a line typed to a character wants of an instrument.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The songs and the keys, for the player to play.
    Board,
    /// What Gwen has.
    Stock,
    /// What one of them costs.
    Price(usize),
    Do(Ask),
}

/// What the page is told to put up for that: the kind of instrument they named, or just that it's wanted.
pub fn board_for(said: &str) -> Value {
    music::voice_of(said).map_or(json!(true), |v| json!(music::VOICES[v as usize]))
}

/// Whether a line might be about playing something at all (before it's looked up what they have).
pub fn might_be(said: &str) -> bool {
    hear(said, true, true).is_some()
}

/// Makes out what a line typed to a character wants of an instrument ("play the guitar", "play Ode to
/// Joy", "buy a banjo", "let me play the piano", "stop playing"), if anything. `has` is for somebody
/// with an instrument on them, and `piano` for one with a piano in the room.
pub fn hear(said: &str, has: bool, piano: bool) -> Option<Heard> {
    let line = format!(" {} ", bar::plain(said));
    let any = |all: &[&str]| all.iter().any(|w| line.contains(&format!(" {w} ")));
    let words: Vec<&str> = line.split_whitespace().collect();
    let which = music::named_in(said);
    let voice = music::voice_of(said);
    let song = music::song_in(said);
    if words.is_empty() || words.len() > 24 || any(&["dont", "do not", "never", "auction", "bid", "hang", "mount", "wall", "chest", "locker", "slots", "blackjack", "poker", "roulette", "craps", "dice", "cards", "bet", "record", "gramophone", "tv", "game", "fetch"]) || any(&["sell"]) && !any(&["what", "which", "does", "gwen"]) {
        return None;
    }
    let ours = which.is_some() || any(&["instrument", "instruments", "musical instrument", "musical instruments"]);
    // Gwen's
    if ours && !any(&["your", "my", "carrying", "you have", "you got"]) {
        if let Some(i) = which.filter(|_| any(&["how much", "price of", "cost", "costs", "how many coins"])) {
            return Some(Heard::Price(i));
        }
        if which.is_none() && any(&["what", "which", "whats", "show me", "sell", "sells", "for sale", "list", "see", "look at", "buy", "get", "want"]) {
            return Some(Heard::Stock);
        }
    }
    if let Some(i) = which.filter(|_| any(&["buy", "purchase", "get", "grab", "pick up", "want", "order", "id like"]) && !any(&["out", "off", "down", "from the chest", "why", "how", "who", "play", "your"])) {
        return Some(Heard::Do(Ask { what: "buy".to_string(), item: music::STOCK[i].name.to_string(), qty: 1, ..Default::default() }));
    }
    let playing = any(&["play", "playing", "strum", "strumming", "jam", "jam out", "perform", "serenade", "toot", "blow", "bang on", "beat on", "busk", "improvise", "drum"]) || words[0] == "drum";
    if any(&["stop", "quit", "enough", "finish", "end"]) && (playing || any(&["music", "song", "that racket", "that noise", "the noise"])) && words.len() <= 9 {
        return Some(Heard::Do(Ask { what: "stop".to_string(), ..Default::default() }));
    }
    if !playing || any(&["who", "why", "when", "where", "did", "was", "were", "is", "are", "how", "what", "say", "tell", "ask"]) && !any(&["what songs", "show me"]) {
        return None;
    }
    let tune = any(&["music", "song", "songs", "tune", "tunes", "melody", "something", "anything", "jam", "improvise", "for me", "for us", "for everybody", "for everyone"]) || line.trim() == "play";
    // (A piano they aren't at is for home: "play the piano" sends them there.)
    if voice == Some(9) && !piano && !has {
        return None;
    }
    let instrument = voice.is_some() || any(&["instrument"]);
    if !(instrument || song.is_some() || tune && (has || piano)) {
        // ("Play Happy Birthday": it's something with a name, for somebody who has something to play it on.)
        if !(has || piano) || words[0] != "play" || any(&["with", "outside", "along", "dead", "dumb", "nice", "fair", "around", "fetch", "a round", "hide", "tag", "baseball", "golf"]) || words.len() > 9 {
            return None;
        }
    }
    // The player's own go at it
    if any(&["let me", "can i", "could i", "may i", "i want to play", "i want to", "id like to", "ill play", "i wanna", "let me play", "myself", "my turn", "give me the keys", "show me"]) {
        return Some(Heard::Board);
    }
    let on = match voice {
        Some(9) => "piano".to_string(),
        Some(v) => music::STOCK.get(v as usize).map_or(String::new(), |_| words.iter().find(|w| music::voice_of(w) == Some(v)).map_or_else(|| "guitar".to_string(), |w| w.to_string())),
        None => String::new(),
    };
    Some(Heard::Do(Ask { what: "play".to_string(), item: song.map_or_else(|| tune_in(&words), |s| s.title.to_string()), on, qty: 1, ..Default::default() }))
}

/// What's to be played, out of a line's words, when it's no song that's known: "" for anything.
fn tune_in(words: &[&str]) -> String {
    let at = words.iter().position(|w| matches!(*w, "play" | "perform" | "strum" | "jam" | "improvise")).unwrap_or(0);
    if words.iter().any(|w| matches!(*w, "improvise" | "jam")) || words.join(" ").contains("make something up") || words.join(" ").contains("your own") {
        return "make something up".to_string();
    }
    let rest: Vec<&str> = words[at + 1..].iter().copied().take_while(|w| !["on", "for", "please", "and", "then", "with", "at", "to", "in", "now", "again"].contains(w)).filter(|w| music::voice_of(w).is_none()).collect();
    rest.join(" ")
}

/// What's said of a price that's been asked.
pub fn price_line(i: usize) -> String {
    let s = &music::STOCK[i];
    format!("{} wants {} coins for the {}. {}", grocer::KEEPER.trim_start_matches("Grocer "), s.price, s.name, s.note)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let play = |on: &str, item: &str| Some(Heard::Do(Ask { what: "play".into(), item: item.into(), on: on.into(), qty: 1, ..Default::default() }));
        let buy = |item: &str| Some(Heard::Do(Ask { what: "buy".into(), item: item.into(), qty: 1, ..Default::default() }));
        let stop = Some(Heard::Do(Ask { what: "stop".into(), ..Default::default() }));
        for (said, want) in [
            ("play the guitar", play("guitar", "the")),
            ("Play your guitar for me", play("guitar", "your")),
            ("play Ode to Joy", play("", "Ode to Joy")),
            ("play Oh! Susanna on the banjo", play("banjo", "Oh! Susanna")),
            ("play some music", play("", "some music")),
            ("play me a song", play("", "me a song")),
            ("play something sad on the fiddle", play("fiddle", "something sad")),
            ("make something up on the harmonica and play it", play("harmonica", "make something up")),
            ("strum your ukulele", play("ukulele", "your")),
            ("play Happy Birthday", play("", "happy birthday")),
            ("improvise something on the trumpet", play("trumpet", "make something up")),
            ("play the piano", play("piano", "the")),
            ("play für elise on the piano", play("piano", "Für Elise")),
            ("let me play the guitar", Some(Heard::Board)),
            ("can I play the piano?", Some(Heard::Board)),
            ("I want to play it myself on my banjo", Some(Heard::Board)),
            ("stop playing", stop.clone()),
            ("stop the music", stop.clone()),
            ("buy a guitar", buy("Acoustic Guitar")),
            ("go to the general store and buy a violin", buy("Country Fiddle")),
            ("get me a drum", buy("Hand Drum")),
            ("what instruments does Gwen sell?", Some(Heard::Stock)),
            ("show me the musical instruments", Some(Heard::Stock)),
            ("how much is the trumpet?", Some(Heard::Price(6))),
        ] {
            assert_eq!(hear(said, true, true), want, "{said}");
        }
        for said in [
            "play the slots", "play blackjack", "play a record", "play with the dog", "how are you?", "don't play the guitar", "hang the guitar on the wall", "sell your guitar", "auction the banjo", "go to the park", "buy a car", "who is playing that music?", "stop", "play fetch", "play roulette", "say play me a song",
            "put the drum in the chest", "take the guitar out of the chest", "get to the harbor",
        ] {
            assert_eq!(hear(said, true, true), None, "{said}");
        }
        // With nothing to play, it's only about an instrument if one's named.
        assert_eq!(hear("play some music", false, false), None);
        assert_eq!(hear("play the piano", false, false), None);
        assert_eq!(hear("play Happy Birthday", false, false), None);
        assert_eq!(hear("play the guitar", false, false), play("guitar", "the"));
        assert_eq!(stock().len(), music::STOCK.len());
        assert!(stock().iter().all(|s| s["icon"].as_str().unwrap().starts_with("data:image/png;base64,")));
    }
}
