//! Musical instruments that really play. Gwen sells them at the General Store for coins; anything
//! somebody's made or found that's an instrument by its name plays too, and so does any piano, for
//! whoever sits down at it.
//!
//! What's being played ([`Unit::playing`]) is written out as notes, which everybody near enough to
//! hear it has sounded by their own page (`web/music.js`). Here it's only who's playing what, till
//! when. The notes are: a tempo to begin with if you like (`t120`, beats a minute), then each note as
//! its letter, a sharp or flat and its octave (`C4`, `F#3`, `Bb4`), with `:2` for one that's two beats
//! long; `+` between notes struck together (`C4+E4+G4:2`), `-` for a rest, and bars (`|`) wherever you
//! like. For a drum, the lower the note the bigger the thump.

use std::sync::OnceLock;

use super::bar::{self, plain, Order, ROOM};
use super::{at_home, auction, car_lot, grocer, music_art, seats};
use crate::world::{CustomItem, ItemRarity, Unit, World};

/// The ways an instrument can sound, by number. (Saves know them by it: new ones go on the end.)
pub const VOICES: [&str; 10] = ["guitar", "ukulele", "banjo", "fiddle", "harmonica", "flute", "trumpet", "squeezebox", "drum", "piano"];
const PIANO: u8 = 9;

/// What's being played, and by the clock from when till when (Unix seconds).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Playing {
    /// Which of [`VOICES`].
    pub voice: u8,
    /// What it's called: "Acoustic Guitar", or "piano".
    pub on: String,
    /// The name of the tune; nothing for somebody playing it by hand, a bit at a time.
    pub title: String,
    pub notes: String,
    pub since: i64,
    pub until: i64,
}

/// An instrument Gwen sells. It sounds like the one of [`VOICES`] at the same place.
#[derive(Debug, Clone, Copy)]
pub struct Instrument {
    pub name: &'static str,
    pub price: i64,
    pub note: &'static str,
    /// Other things it's called.
    words: &'static [&'static str],
}

/// The part of Gwen's list they're under.
pub const KIND: &str = "Musical instruments";

const fn made(name: &'static str, price: i64, note: &'static str, words: &'static [&'static str]) -> Instrument {
    Instrument { name, price, note, words }
}

pub const STOCK: [Instrument; 9] = [
    made("Acoustic Guitar", 60, "Six strings, and somebody's initials.", &["guitar", "guitars"]),
    made("Redwood Ukulele", 30, "Nobody has ever been sad holding one.", &["ukulele", "ukuleles", "uke"]),
    made("Porch Banjo", 45, "Plays faster than you do.", &["banjo", "banjos"]),
    made("Country Fiddle", 70, "It's a violin until somebody dances.", &["fiddle", "violin", "fiddles", "violins", "viola", "cello"]),
    made("Pocket Harmonica", 12, "For campfires, and for sulking.", &["harmonica", "harmonicas", "mouth organ", "blues harp"]),
    made("Wooden Flute", 20, "Carved from one branch. The birds answer.", &["flute", "flutes", "recorder", "whistle", "ocarina", "pan pipes", "panpipes", "pipes", "clarinet"]),
    made("Brass Trumpet", 80, "Your neighbours will know you bought it.", &["trumpet", "trumpets", "bugle", "horn", "trombone", "cornet", "tuba", "saxophone", "sax"]),
    made("Squeezebox", 90, "It breathes. That's how you know it's working.", &["squeezebox", "accordion", "concertina", "accordions", "bagpipes"]),
    made("Hand Drum", 25, "Hit it. It likes it.", &["drum", "drums", "bongo", "bongos", "tambourine", "djembe", "conga"]),
];

/// A tune everybody knows.
pub struct Song {
    pub title: &'static str,
    words: &'static [&'static str],
    pub notes: &'static str,
}

const fn song(title: &'static str, words: &'static [&'static str], notes: &'static str) -> Song {
    Song { title, words, notes }
}

/// What can be asked for by name. The old ones are nobody's, and the last two are the town's own.
pub const SONGS: [Song; 11] = [
    song("Oh! Susanna", &["susanna", "oh susanna", "susannah"],
        "t220 C4:.5 D4:.5 | E4 G4 G4:1.5 A4:.5 | G4 E4 C4:1.5 D4:.5 | E4 E4 D4 C4 | D4:3 C4:.5 D4:.5 | E4 G4 G4:1.5 A4:.5 | G4 E4 C4:1.5 D4:.5 | E4 E4 D4 D4 | C4:4 | F4:2 F4:2 | A4 A4:2 A4 | G4 G4 E4 C4 | D4:3 C4:.5 D4:.5 | E4 G4 G4:1.5 A4:.5 | G4 E4 C4:1.5 D4:.5 | E4 E4 D4 D4 | C4:4"),
    song("When the Saints Go Marching In", &["saints", "marching in", "when the saints"],
        "t176 - C4 E4 F4 | G4:4 | - C4 E4 F4 | G4:4 | - C4 E4 F4 | G4:2 E4:2 | C4:2 E4:2 | D4:4 | - E4 E4 D4 | C4:3 C4 | E4:2 G4 G4 | F4:4 | - E4 F4:2 | G4:2 E4:2 | C4:2 D4:2 | C4:4"),
    song("Home on the Range", &["home on the range", "the range", "range"],
        "t132 D4 D4 | G4 A4 B4:3 G4:.5 F#4:.5 | E4:1.5 C5:.5 C5 C5:2 C5:.5 C5:.5 | B4:2 G4 G4 F#4 G4 | A4:4 D4 D4 | G4 A4 B4:3 G4:.5 F#4:.5 | E4:1.5 C5:.5 C5 C5:2 C5:.5 C5:.5 | B4:2 A4 G4 F#4 A4 | G4:5 -"),
    song("Camptown Races", &["camptown", "camptown races", "doo dah"],
        "t200 G4 G4 E4 G4 | A4 G4 E4:2 | E4 D4:3 | E4 D4:3 | G4 G4 E4 G4 | A4 G4 E4:2 | D4:2 E4 D4 | C4:4 | C4:1.5 C4:.5 E4 G4 | C5:4 | A4:1.5 A4:.5 C5 A4 | G4:4 | G4 G4 E4:.5 E4:.5 G4 | A4 G4 E4:2 | D4 E4:.5 F4:.5 E4 D4 | C4:4"),
    song("Amazing Grace", &["amazing grace", "grace"],
        "t96 D4 | G4:2 B4:.5 G4:.5 | B4:2 A4 | G4:2 E4 | D4:2 D4 | G4:2 B4:.5 G4:.5 | B4:2 A4 | D5:5 B4 | D5:2 B4:.5 G4:.5 | B4:2 A4 | G4:2 E4 | D4:2 D4 | G4:2 B4:.5 G4:.5 | B4:2 A4 | G4:5"),
    song("Ode to Joy", &["ode to joy", "joy", "beethoven"],
        "t138 E4 E4 F4 G4 | G4 F4 E4 D4 | C4 C4 D4 E4 | E4:1.5 D4:.5 D4:2 | E4 E4 F4 G4 | G4 F4 E4 D4 | C4 C4 D4 E4 | D4:1.5 C4:.5 C4:2 | D4 D4 E4 C4 | D4 E4:.5 F4:.5 E4 C4 | D4 E4:.5 F4:.5 E4 D4 | C4 D4 G3:2 | E4 E4 F4 G4 | G4 F4 E4 D4 | C4 C4 D4 E4 | D4:1.5 C4:.5 C4:2"),
    song("Greensleeves", &["greensleeves", "green sleeves", "what child is this"],
        "t170 A4 | C5:2 D5 E5:1.5 F5:.5 E5 | D5:2 B4 G4:1.5 A4:.5 B4 | C5:2 A4 A4:1.5 G#4:.5 A4 | B4:2 G#4 E4:2 A4 | C5:2 D5 E5:1.5 F5:.5 E5 | D5:2 B4 G4:1.5 A4:.5 B4 | C5:1.5 B4:.5 A4 G#4:1.5 F#4:.5 G#4 | A4:6 | G5:3 G5:1.5 F#5:.5 E5 | D5:2 B4 G4:1.5 A4:.5 B4 | C5:2 A4 A4:1.5 G#4:.5 A4 | B4:2 G#4 E4:3 | G5:3 G5:1.5 F#5:.5 E5 | D5:2 B4 G4:1.5 A4:.5 B4 | C5:1.5 B4:.5 A4 G#4:1.5 F#4:.5 G#4 | A4:6"),
    song("Scarborough Fair", &["scarborough fair", "scarborough", "parsley sage"],
        "t140 D4:2 D4 | A4:2 A4 | E4:1.5 F4:.5 E4 | D4:3 | - A4 C5 | D5:2 C5 | A4 B4 G4 | A4:6 | D5:3 | D5:2 D5 | C5:2 A4 | A4 G4 F4 | E4 C4:5 | D4:2 A4 | G4:3 | F4:2 E4 | D4:2 C4 | D4:6"),
    song("Für Elise", &["fur elise", "fuer elise", "für elise", "elise"],
        "t300 E5 D#5 E5 D#5 E5 B4 D5 C5 | A4+A2:1 E3 A3 C4 E4 A4 | B4+E2:1 E3 G#3 E4 G#4 B4 | C5+A2:1 E3 A3 E4 E5 D#5 E5 D#5 E5 B4 D5 C5 | A4+A2:1 E3 A3 C4 E4 A4 | B4+E2:1 E3 G#3 E4 C5 B4 | A4+A2:6"),
    song("Norcal Morning", &["norcal morning", "norcal", "morning song", "the town song"],
        "t168 G4 B4 D5 B4 | C5:2 B4 A4 | G4 A4 B4 G4 | A4:3 D4 | G4 B4 D5 B4 | E5:2 D5 B4 | A4 B4 A4 F#4 | G4:4 | E4 G4 C5 B4 | A4:2 G4 E4 | D4 G4 B4 A4 | A4:3 D4 | E4 G4 C5 B4 | D5:2 B4 G4 | A4 B4 A4 F#4 | G4+B4+D5:4"),
    song("Nephilim Blues", &["nephilim blues", "blues", "the blues", "a blues"],
        "t150 A3:2 C4 D4 | D#4 D4 C4 A3 | E4:2 G4 E4 | A3:3 - | A3:2 C4 D4 | D#4 D4 C4 A3 | D4:2 F4 D4 | A3:3 - | E4:1.5 G4:.5 E4 D4 | C4 D4 D#4 D4 | C4 A3 G3 G#3 | A3+E4:4"),
];

/// The most notes there can be to a tune, how long it can be as it's written, and how long one goes
/// on for, in seconds.
const MAX_NOTES: usize = 500;
const MAX_WRITTEN: usize = 3000;
const PLAYS_FOR: f64 = 50.0;
const AT_MOST: f64 = 120.0;

/// Looks some written notes over: how they're kept, and how many seconds they take.
pub fn read(notes: &str) -> Result<(String, f64), String> {
    const HOW: &str = "Write notes like: t120 C4 E4 G4:2 C4+E4+G4:4 - A3:.5 (t is beats a minute, :2 is two beats, + is together, - is a rest).";
    if notes.len() > MAX_WRITTEN {
        return Err("That's too long a tune. Keep it to a couple of minutes.".to_string());
    }
    let clean = notes.replace(['♯'], "#").replace(['♭'], "b").replace([',', ';', '|', '\n', '\r', '\t'], " ");
    let (mut tempo, mut out, mut secs, mut n) = (120.0f64, Vec::new(), 0.0f64, 0);
    for word in clean.split_whitespace() {
        if let Some(t) = word.strip_prefix(['t', 'T']).and_then(|t| t.trim_start_matches('=').parse::<f64>().ok()) {
            tempo = t.clamp(30.0, 480.0);
            out.push(format!("t{}", tempo.round()));
            continue;
        }
        let (what, long) = word.split_once([':', '*']).unwrap_or((word, "1"));
        let long: f64 = long.parse().ok().filter(|l: &f64| l.is_finite() && *l > 0.0).ok_or_else(|| format!("'{word}' isn't a note. {HOW}"))?;
        let long = long.clamp(0.0625, 16.0);
        if !matches!(what, "-" | "R" | "r" | "_") {
            let pitches: Vec<&str> = what.split('+').collect();
            if pitches.len() > 6 || !pitches.iter().all(|p| pitch(p).is_some()) {
                return Err(format!("'{word}' isn't a note. {HOW}"));
            }
            n += pitches.len();
        }
        secs += long * 60.0 / tempo;
        out.push(format!("{}:{long}", if matches!(what, "R" | "r" | "_") { "-" } else { what }));
    }
    if n == 0 {
        return Err(format!("There are no notes in that. {HOW}"));
    }
    if n > MAX_NOTES || secs > AT_MOST {
        return Err("That's too long a tune. Keep it to a couple of minutes.".to_string());
    }
    Ok((out.join(" "), secs))
}

/// How high a note is, as a piano would number it (`A4` is 69).
pub fn pitch(note: &str) -> Option<i32> {
    let mut c = note.chars();
    let base = match c.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = c.as_str();
    let (sharp, oct) = match rest.chars().next() {
        Some('#') => (1, &rest[1..]),
        Some('b') => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let oct: i32 = if oct.is_empty() { 4 } else { oct.parse().ok()? };
    (1..=7).contains(&oct).then_some(12 * (oct + 1) + base + sharp)
}

/// Which of [`VOICES`] something by this name has, if it's an instrument.
pub fn voice_of(name: &str) -> Option<u8> {
    let line = format!(" {} ", plain(name));
    // ("Shoe Horn" and "Drum of Oil" aren't.)
    if ["shoe", "oil", "ear", "drumstick", "chicken", "amp", "case", "poster", "picture", "tune", "train", "dog"].iter().any(|w| line.contains(&format!(" {w} "))) {
        return None;
    }
    if [" keyboard ", " synth ", " piano ", " synthesizer "].iter().any(|w| line.contains(w)) {
        return Some(PIANO);
    }
    let other: [(u8, &[&str]); 1] = [(0, &["lute", "harp", "lyre", "bass", "mandolin", "sitar"])];
    STOCK
        .iter()
        .enumerate()
        .map(|(i, s)| (i as u8, s.words))
        .chain(other)
        .find(|(_, words)| words.iter().any(|w| line.contains(&format!(" {w} "))))
        .map(|w| w.0)
}

pub fn art(idx: usize) -> &'static str {
    static ALL: OnceLock<Vec<String>> = OnceLock::new();
    &ALL.get_or_init(|| (0..STOCK.len()).map(music_art::art).collect())[idx]
}

/// Which of Gwen's instruments some words mean.
pub fn named_in(said: &str) -> Option<usize> {
    let line = format!(" {} ", plain(said));
    STOCK.iter().position(|s| s.words.iter().any(|w| line.contains(&format!(" {w} "))))
}

/// Which song some words mean.
pub fn song_in(said: &str) -> Option<&'static Song> {
    let line = format!(" {} ", plain(said));
    let has = |w: &str| line.contains(&format!(" {} ", plain(w)));
    SONGS.iter().filter_map(|s| s.words.iter().copied().chain([s.title]).filter(|w| has(w)).map(str::len).max().map(|n| (n, s))).max_by_key(|s| s.0).map(|s| s.1)
}

/// The instruments somebody's carrying: by their place in the inventory, with how each sounds.
pub fn carried(u: &Unit) -> Vec<(usize, u8)> {
    u.custom_items.iter().enumerate().filter_map(|(i, it)| voice_of(&it.name).map(|v| (i, v))).collect()
}

/// Whether there's a piano in the room somebody's in.
pub fn piano_here(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some_and(|at| seats::in_building(world, at).iter().any(|s| s.what == "piano stool"))
}

/// Whether somebody's playing something this minute.
pub fn playing(u: &Unit, now: i64) -> Option<&Playing> {
    u.playing.as_ref().filter(|p| now < p.until)
}

// ── Gwen's instruments ──────────────────────────────────────────────────────────────────────

/// Buys one off Gwen with `gold` coins, going to the General Store first.
pub fn buy(world: &mut World, unit_id: u32, text: &str, gold: i64, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let idx = named_in(text).ok_or_else(|| format!("Gwen doesn't have one of those. She has: {}.", STOCK.iter().map(|s| s.name).collect::<Vec<_>>().join(", ")))?;
    let s = &STOCK[idx];
    if grocer::shop_at(world).is_none() {
        return Err("There's no General Store in this world.".to_string());
    }
    let name = world.units[ui].name.clone();
    if s.price > gold {
        return Err(format!("The {} is {} coins, and {name} has {gold}.", s.name, s.price));
    }
    grocer::go(world, unit_id, now)?;
    let item = CustomItem {
        id: 0,
        name: s.name.to_string(),
        category: "instrument".to_string(),
        description: s.note.to_string(),
        qty: 1,
        art: art(idx).to_string(),
        hold_style: "tool".to_string(),
        anim_frames: Vec::new(),
        anim_fps: 0,
        anim_motion: "none".to_string(),
        rarity: ItemRarity::Common,
        abilities: Vec::new(),
    };
    if !auction::receive(world, ui, item) {
        return Err(format!("{name} has no room in the inventory for that."));
    }
    grocer::gwen_says(world, &name, format!("One {}, {} coins. {}", s.name, s.price, bar::picked(world, &["Play me something.", "Mind the neighbours.", "Don't practise in here, love.", "That one's got a few songs left in it."])));
    Ok(Order { cost: s.price, text: format!("{name} bought the {} for {} coins. It's in the inventory: say what to play.", s.name, s.price) })
}

// ── Playing ─────────────────────────────────────────────────────────────────────────────────

/// What to play it on: what they've said (or what's in their hand, or whatever they've got): the item
/// (`None` for the piano), its voice and its name.
fn to_play_on(world: &World, u: &Unit, on: &str) -> Result<(Option<usize>, u8, String), String> {
    let has = carried(u);
    let piano = piano_here(world, u);
    let want = voice_of(on);
    let of = |i: usize, v: u8| (Some(i), v, u.custom_items[i].name.clone());
    let at_piano = || (None, PIANO, "piano".to_string());
    if want == Some(PIANO) && piano {
        return Ok(at_piano());
    }
    if !on.trim().is_empty() && want.is_some() || on.trim().starts_with('#') {
        let exact = auction::carrying(u, on).and_then(|i| has.iter().find(|h| h.0 == i));
        if let Some(&(i, v)) = exact.or_else(|| has.iter().find(|h| Some(h.1) == want)) {
            return Ok(of(i, v));
        }
        return Err(match want {
            Some(PIANO) => format!("There's no piano here. There's one in any Stone Manor, and one at the {}.", "Community Church"),
            Some(v) if (v as usize) < STOCK.len() => format!("{} doesn't have one of those. Gwen sells a {} at the General Store for {} coins.", u.name, STOCK[v as usize].name, STOCK[v as usize].price),
            _ => format!("{} doesn't have one of those.", u.name),
        });
    }
    let seated = piano && seats::seat_of(world, u).is_some_and(|s| s.what == "piano stool");
    let held = has.iter().find(|h| u.held_item_id == Some(u.custom_items[h.0].id));
    match (held, has.first()) {
        _ if seated => Ok(at_piano()),
        (Some(&(i, v)), _) | (None, Some(&(i, v))) => Ok(of(i, v)),
        _ if piano => Ok(at_piano()),
        _ => Err(format!("{} doesn't have anything to play. Gwen sells guitars, fiddles, trumpets and more at the General Store.", u.name)),
    }
}

/// Makes a tune up: a wander about a five-note scale that comes home at the end.
fn made_up(world: &mut World) -> String {
    const SCALE: [&str; 9] = ["G3", "A3", "C4", "D4", "E4", "G4", "A4", "C5", "D5"];
    let mut at = 4i32;
    let mut out = vec![format!("t{}", 130 + world.rng.range_usize(60))];
    for bar in 0..8 {
        for long in [["1", "1", "1", "1"], ["2", "", "1", "1"], ["1.5", ".5", "1", "1"], ["1", ".5", ".5", "2"]][world.rng.range_usize(4)] {
            if long.is_empty() {
                continue;
            }
            at = (at + world.rng.range_usize(5) as i32 - 2).clamp(0, SCALE.len() as i32 - 1);
            out.push(format!("{}:{long}", SCALE[at as usize]));
        }
        if bar == 3 || bar == 7 {
            at = 2;
            out.push("C4:3 -".to_string());
        }
    }
    out.join(" ")
}

/// Has somebody play: `on` an instrument they're carrying or the piano that's here (whichever's
/// handy, if they don't say), the song that `what` names or else these `notes`, which `what` is then
/// the name of. With neither, whatever comes to mind.
pub fn play(world: &mut World, unit_id: u32, on: &str, what: &str, notes: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if at_home::asleep(world, &world.units[ui]) {
        return Err(format!("{name} is in bed. Have them get up first."));
    }
    if car_lot::at_the_wheel(&world.units[ui]).is_some() {
        return Err(format!("{name} is driving. Both hands on the wheel."));
    }
    let (item, voice, called) = to_play_on(world, &world.units[ui], on)?;
    let (title, notes) = if !notes.trim().is_empty() {
        let title: String = what.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(40).collect();
        (if title.is_empty() { "a tune of their own".to_string() } else { title }, notes.to_string())
    } else if let Some(s) = song_in(what) {
        (s.title.to_string(), s.notes.to_string())
    } else if ["make something up", "made up", "make it up", "improvise", "your own", "something new", "own"].iter().any(|w| format!(" {} ", plain(what)).contains(&format!(" {w} "))) {
        ("something made up on the spot".to_string(), made_up(world))
    } else if just_anything(what) {
        // (Not the one they've just played.)
        let last = world.units[ui].playing.as_ref().map(|p| p.title.clone());
        let mut i = world.rng.range_usize(SONGS.len());
        if last.as_deref() == Some(SONGS[i].title) {
            i = (i + 1) % SONGS.len();
        }
        (SONGS[i].title.to_string(), SONGS[i].notes.to_string())
    } else {
        return Err(format!("{name} doesn't know '{}'. What {name} can play: {}, or something made up.", what.trim(), SONGS.iter().map(|s| s.title).collect::<Vec<_>>().join(", ")));
    };
    let (notes, secs) = read(&notes)?;
    let starts = take_up(world, ui, item)?;
    // (Round again till it's gone on for a bit.)
    let times = (PLAYS_FOR / secs).floor().max(1.0);
    let since = now + starts;
    let first = playing(&world.units[ui], now).is_none();
    world.units[ui].playing = Some(Playing { voice, on: called.clone(), title: title.clone(), notes, since, until: since + (times * secs).ceil() as i64 });
    if first {
        world.push_event(format!("* {name} is playing {title} on the {called}."));
    }
    Ok(format!("{name} is playing {title} on the {called}."))
}

/// Whether these words don't name anything to play.
fn just_anything(what: &str) -> bool {
    const LOOSE: [&str; 28] = [
        "", "a", "an", "some", "something", "anything", "song", "songs", "tune", "tunes", "music", "me", "us", "for", "nice", "the", "your", "my", "it", "please", "good", "another", "one", "on", "everyone", "everybody", "fun", "different",
    ];
    let line = plain(what);
    let words: Vec<&str> = line.split(' ').collect();
    // ("Something sad", "a happy song": whichever.)
    if words.len() <= 5 && (words.iter().any(|w| matches!(*w, "something" | "anything")) || matches!(words.last(), Some(&("song" | "tune" | "music" | "melody")))) {
        return true;
    }
    words.into_iter().all(|w| LOOSE.contains(&w) || voice_of(w).is_some())
}

/// Gets the instrument in their hands, or them onto the piano stool: how many seconds that takes.
fn take_up(world: &mut World, ui: usize, item: Option<usize>) -> Result<i64, String> {
    if let Some(i) = item {
        world.units[ui].held_item_id = Some(world.units[ui].custom_items[i].id);
        return Ok(0);
    }
    // (It takes both hands: whatever they had in them is put away.)
    world.units[ui].held_item_id = None;
    let u = &world.units[ui];
    let (id, name) = (u.id, u.name.clone());
    if seats::seat_of(world, u).is_some_and(|s| s.what == "piano stool") {
        return Ok(0);
    }
    let from = (u.home_room_x, u.home_room_y);
    seats::take_any(world, id, "piano").map_err(|_| format!("There's somebody at the piano already, {name}."))?;
    let to = seats::seat_of(world, &world.units[ui]).map_or(from, |s| s.at);
    Ok((((from.0 - to.0) * ROOM.0).hypot((from.1 - to.1) * ROOM.1) / 7.0).ceil() as i64)
}

/// A few notes that somebody's player is playing by hand, as they come: `on` as in [`play`].
pub fn jam(world: &mut World, unit_id: u32, on: &str, notes: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &world.units[ui];
    if at_home::asleep(world, u) || car_lot::at_the_wheel(u).is_some() {
        return Err(format!("{} can't play just now.", u.name));
    }
    let (item, voice, called) = to_play_on(world, u, on)?;
    let (notes, secs) = read(notes)?;
    if secs > 15.0 {
        return Err("A few seconds at a time.".to_string());
    }
    let wait = take_up(world, ui, item)?;
    let u = &mut world.units[ui];
    let since = (now + wait).max(u.playing.as_ref().filter(|p| p.title.is_empty()).map_or(0, |p| p.since + 1));
    // (They stay at it a little after each bit, till the next.)
    u.playing = Some(Playing { voice, on: called.clone(), title: String::new(), notes, since, until: since + secs.ceil() as i64 + 5 });
    Ok(format!("{} is playing the {called}.", u.name))
}

/// Stops playing.
pub fn stop(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    match u.playing.take().filter(|p| now < p.until) {
        Some(p) => Ok(format!("{} stopped playing the {}.", u.name, p.on)),
        None => Err(format!("{} isn't playing anything.", u.name)),
    }
}

/// Brings playing to an end: when the tune's over, or they can't go on with it (they've put the
/// instrument away, got up from the piano, gone to bed or driven off).
pub fn step(world: &mut World, now: i64) {
    for ui in 0..world.units.len() {
        let u = &world.units[ui];
        let Some(p) = &u.playing else { continue };
        let there = if p.voice == PIANO && p.on == "piano" {
            seats::seat_of(world, u).is_some_and(|s| s.what == "piano stool")
        } else {
            u.held_item_id.is_some_and(|id| u.custom_items.iter().any(|it| it.id == id && it.name == p.on))
        };
        if now >= p.until || !there || u.is_out() || u.hp <= 0.0 || car_lot::at_the_wheel(u).is_some() || at_home::asleep(world, u) {
            world.units[ui].playing = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    #[test]
    fn every_song_can_be_read_and_asked_for() {
        for s in &SONGS {
            let (kept, secs) = read(s.notes).unwrap_or_else(|e| panic!("{}: {e}", s.title));
            assert!((10.0..60.0).contains(&secs), "{} takes {secs}", s.title);
            assert_eq!(read(&kept).unwrap(), (kept.clone(), secs), "{}", s.title);
            assert_eq!(song_in(&format!("play {} please", s.title)).unwrap().title, s.title);
        }
        assert_eq!((pitch("A4"), pitch("C4"), pitch("Bb3"), pitch("H2"), pitch("C9")), (Some(69), Some(60), Some(58), None, None));
        for bad in ["", "hello there", "C4:0", "C4:x", "- - -", "C4+D4+E4+F4+G4+A4+B4"] {
            assert!(read(bad).is_err(), "{bad}");
        }
        assert!(read(&"C4:16 ".repeat(30)).is_err());
        assert_eq!(read("t90 c4 | F#3:.5, r Bb4*2").unwrap().0, "t90 c4:1 F#3:0.5 -:1 Bb4:2");
    }

    #[test]
    fn instruments_are_known_by_name() {
        for (i, s) in STOCK.iter().enumerate() {
            assert_eq!((voice_of(s.name), named_in(s.name)), (Some(i as u8), Some(i)), "{}", s.name);
            assert!(crate::validate_creation_art(art(i), false).is_ok(), "{}", s.name);
        }
        for (name, v) in [("Epic Violin of Storms", Some(3)), ("Bongos", Some(8)), ("Toy Piano", Some(9)), ("Hunting Horn", Some(6)), ("Shoe Horn", None), ("Smoked Ham", None), ("Harpoon", None), ("Crossbow", None)] {
            assert_eq!(voice_of(name), v, "{name}");
        }
    }

    #[test]
    fn one_is_bought_and_played() {
        let mut w = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = grocer::shop_at(&w).unwrap();
        let id = AgentScheduler::new().register_character(&mut w, "ann".into(), "p".into(), "Ann".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        w.units[ui].traits = Traits(Traits::IMMORTAL);
        w.units[ui].own_mind = true;
        w.enter_home(id, x, y);
        assert!(play(&mut w, id, "", "", "", NOW).unwrap_err().contains("Gwen sells"));
        assert!(play(&mut w, id, "guitar", "", "", NOW).unwrap_err().contains("60 coins"));
        assert!(buy(&mut w, id, "a guitar", 59, NOW).is_err());
        assert_eq!(buy(&mut w, id, "a guitar", 100, NOW).unwrap().cost, 60);
        buy(&mut w, id, "harmonica", 100, NOW).unwrap();
        assert!(play(&mut w, id, "", "Some Song From The Radio", "", NOW).unwrap_err().contains("Oh! Susanna"));
        assert!(play(&mut w, id, "", "the saints", "", NOW).unwrap().contains("Acoustic Guitar"));
        let p = w.units[ui].playing.clone().unwrap();
        assert!(p.voice == 0 && p.until - p.since >= 20 && w.units[ui].held_item_id.is_some());
        // It's kept, and it's over when it's over.
        assert_eq!(World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap().units[ui].playing, Some(p.clone()));
        step(&mut w, p.until - 1);
        assert!(w.units[ui].playing.is_some());
        step(&mut w, p.until);
        assert!(w.units[ui].playing.is_none());
        // One they've been given the notes of, on the other
        assert!(play(&mut w, id, "harmonica", "Rain Song", "t100 C4 E4 G4:2", NOW).unwrap().contains("Rain Song on the Pocket Harmonica"));
        assert!(play(&mut w, id, "", "Rain Song", "do re mi", NOW).unwrap_err().contains("isn't a note"));
        play(&mut w, id, "", "make something up", "", NOW).unwrap();
        play(&mut w, id, "", "something nice", "", NOW).unwrap();
        assert!(stop(&mut w, id, NOW).is_ok() && stop(&mut w, id, NOW).is_err());
        // By hand: each bit's a new one.
        jam(&mut w, id, "guitar", "t120 C4 E4", NOW).unwrap();
        let first = w.units[ui].playing.clone().unwrap();
        jam(&mut w, id, "guitar", "t120 C4 E4", NOW).unwrap();
        assert!(w.units[ui].playing.as_ref().unwrap().since > first.since && first.title.is_empty());
        // With it put away, that's that.
        w.units[ui].held_item_id = None;
        step(&mut w, NOW + 1);
        assert!(w.units[ui].playing.is_none());
        assert!(play(&mut w, id, "piano", "", "", NOW).unwrap_err().contains("no piano"));
    }

    fn drum() -> CustomItem {
        CustomItem { id: 0, name: "Hand Drum".into(), category: "instrument".into(), description: String::new(), qty: 1, art: art(8).to_string(), hold_style: "tool".into(), anim_frames: Vec::new(), anim_fps: 0, anim_motion: "none".into(), rarity: ItemRarity::Common, abilities: Vec::new() }
    }

    #[test]
    fn anybody_can_sit_down_at_a_piano() {
        let mut w = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = w.custom_structures.iter().map(|c| (c.x, c.y)).find(|&at| seats::in_building(&w, at).iter().any(|s| s.what == "piano stool")).unwrap();
        let id = AgentScheduler::new().register_character(&mut w, "ann".into(), "p".into(), "Ann".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        let ui = w.units.iter().position(|u| u.id == id).unwrap();
        w.units[ui].traits = Traits(Traits::IMMORTAL);
        w.units[ui].own_mind = true;
        w.enter_home(id, x, y);
        play(&mut w, id, "", "für elise", "", NOW).unwrap();
        let p = w.units[ui].playing.clone().unwrap();
        assert!(p.voice == PIANO && p.since >= NOW && p.on == "piano", "{p:?}");
        // (With both hands: an instrument they'd been playing is put away for it.)
        assert!(super::super::auction::receive(&mut w, ui, drum()));
        play(&mut w, id, "drum", "", "", NOW).unwrap();
        assert!(w.units[ui].held_item_id.is_some());
        play(&mut w, id, "piano", "für elise", "", NOW).unwrap();
        assert!(w.units[ui].held_item_id.is_none());
        step(&mut w, NOW + 1);
        assert!(w.units[ui].playing.is_some());
        seats::stand(&mut w, id, NOW + 1).unwrap();
        step(&mut w, NOW + 2);
        assert!(w.units[ui].playing.is_none());
    }

    /// The instruments, big enough to look at: `ART_OUT=<dir> cargo test -p worldbox-core preview_instruments -- --ignored`.
    #[test]
    #[ignore]
    fn preview_instruments() {
        let Ok(dir) = std::env::var("ART_OUT") else { return };
        for (i, s) in STOCK.iter().enumerate() {
            std::fs::write(format!("{dir}/instrument-{i}-{}.txt", s.name.replace(' ', "-")), art(i)).unwrap();
        }
    }
}
