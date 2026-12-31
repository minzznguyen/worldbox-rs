//! What people's own characters look like, and changing it by saying so ("be a cowboy", "dye your
//! hair pink and wear sunglasses").
//!
//! Somebody nobody's changed has one of six everyday looks, picked by their name ([`preset_of`]) and
//! by nothing else: it has to be the same wherever on the map they are, and whatever number they go
//! by there. What's been changed is a [`Look`], kept with the character, which is drawn on the
//! townsfolk's bodies ([`super::resident_art`]) and worn as `Unit::avatar_art` ([`dress`]). An AI may
//! draw one of its own instead ([`Look::drawn`]).

use std::collections::BTreeMap;

use super::resident_art::{self as art, body, geo, rgb, Build, Geo, Legs, Outfit, Pic, Rgba, Sleeves, Step};
use crate::world::{Race, World};

/// How many everyday looks there are.
pub const PRESETS: usize = 6;

/// Skin, hair, shirt, trousers, shoes (as `sprites.rs` draws them) and how their hair's worn.
const EVERYDAY: [([u8; 3], [u8; 3], [u8; 3], [u8; 3], [u8; 3], &str); PRESETS] = [
    ([244, 208, 174], [106, 68, 42], [74, 134, 204], [62, 92, 138], [78, 52, 36], "short"),
    ([224, 178, 138], [36, 36, 44], [92, 162, 108], [56, 60, 68], [38, 38, 44], "neat"),
    ([248, 218, 192], [214, 174, 86], [208, 104, 78], [52, 68, 108], [94, 62, 38], "swept"),
    ([212, 166, 126], [86, 52, 34], [218, 174, 72], [68, 102, 148], [44, 42, 48], "wavy"),
    ([148, 98, 66], [30, 26, 28], [114, 128, 152], [156, 134, 96], [42, 42, 46], "curly"),
    ([236, 192, 156], [156, 74, 44], [174, 74, 96], [76, 84, 98], [82, 54, 34], "wavy"),
];

/// Which of the everyday looks somebody of this name has.
pub fn preset_of(name: &str) -> usize {
    let mut h: u32 = 0x811c_9dc5;
    for b in name.trim().bytes() {
        h = (h ^ b.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193);
    }
    ((h ^ (h >> 15)).wrapping_add(3) % PRESETS as u32) as usize
}

/// A picture an AI's drawn of its character (the pixel-art grammar things are drawn in).
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub art: String,
    pub frames: Vec<String>,
    pub fps: u8,
}

/// How somebody's look has been changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// Which of the everyday looks is under it all.
    pub base: usize,
    /// One of [`OUTFITS`], by its name.
    pub outfit: Option<String>,
    /// What's been said about each part of it since: a color ("#rrggbb") or a word, by its [`KEYS`].
    pub parts: BTreeMap<String, String>,
    pub drawn: Option<Drawn>,
}

impl Look {
    pub fn of(name: &str) -> Self {
        Look { base: preset_of(name), outfit: None, parts: BTreeMap::new(), drawn: None }
    }

    /// Whether there's nothing changed about it.
    pub fn is_plain(&self) -> bool {
        self.outfit.is_none() && self.parts.is_empty() && self.drawn.is_none()
    }

    fn part(&self, key: &str) -> Option<&str> {
        if let Some(v) = self.parts.get(key) {
            return Some(v);
        }
        let parts = OUTFITS.iter().find(|o| Some(o.0) == self.outfit.as_deref())?.2;
        parts.split_whitespace().filter_map(|p| p.split_once('=')).find(|p| p.0 == key).map(|p| p.1)
    }

    fn color(&self, key: &str) -> Option<Rgba> {
        self.part(key).and_then(from_hex)
    }

    /// Keeps only what means something (what's read back from a save or a page isn't to be trusted).
    pub fn tidy(mut self) -> Self {
        self.base %= PRESETS;
        self.parts.retain(|k, v| KEYS.contains(&k.as_str()) && v.len() <= 16);
        self.outfit = self.outfit.filter(|o| OUTFITS.iter().any(|x| x.0 == o));
        self.drawn = self.drawn.filter(|d| crate::pixel_art::validate_avatar_art(&d.art, &d.frames, d.fps).is_ok());
        self
    }
}

/// The parts of a look: its colors, and what's worn or how.
const KEYS: [&str; 18] =
    ["skin", "hair", "eyes", "top", "legs", "shoes", "hatc", "facec", "neckc", "cape", "trim", "style", "beard", "hat", "wear", "bottoms", "face", NECK];
const NECK: &str = "neck";
/// Those that go when somebody changes their clothes altogether.
const CLOTHES: [&str; 13] = ["top", "legs", "shoes", "hatc", "facec", "neckc", "cape", "trim", "hat", "wear", "bottoms", "face", NECK];

/// What somebody can dress up as: its name, what else it's called, and what it's made of.
#[rustfmt::skip]
pub const OUTFITS: [(&str, &[&str], &str); 46] = [
    ("cowboy", &["cowgirl", "rancher", "gunslinger", "outlaw"], "hat=cowboy hatc=#8a5a33 wear=plaid top=#b0443a trim=#7c2c28 legs=#4a648c shoes=#6e4528 neck=bandana neckc=#e0c070"),
    ("sheriff", &["marshal", "deputy"], "hat=cowboy hatc=#5c4030 wear=vest top=#d8c8a0 trim=#5c4030 legs=#5a5040 shoes=#3c2c24 badge=star"),
    ("lumberjack", &["logger", "woodsman", "woodcutter"], "hat=beanie hatc=#3c5a48 wear=plaid top=#c03c34 trim=#3a2422 legs=#4a5c80 shoes=#6e4528 beard=beard"),
    ("farmer", &["farmhand", "farm girl", "farm boy"], "hat=straw hatc=#e2c470 wear=overalls top=#c85a48 legs=#4c70a8 shoes=#5e4434"),
    ("knight", &["paladin", "crusader"], "hat=helmet hatc=#b8c2d0 wear=armour top=#aab4c4 trim=#c03c40 legs=#8892a4 shoes=#6a7284 cape=#b02c38"),
    ("wizard", &["sorcerer", "mage", "warlock"], "hat=wizard hatc=#4438a0 wear=robe top=#5044b4 trim=#f0c850 shoes=#3c3050 beard=long hair=#e4e4ec"),
    ("witch", &["sorceress", "enchantress"], "hat=wizard hatc=#2c2834 wear=robe top=#3c3448 trim=#8a48b8 shoes=#24202c style=long"),
    ("pirate", &["buccaneer", "swashbuckler"], "hat=pirate hatc=#2a2630 wear=coat top=#8c2c34 trim=#f0e8d8 legs=#3a3440 shoes=#241c1c face=eyepatch"),
    ("ninja", &["assassin"], "hat=hood hatc=#26262e wear=long top=#2c2c36 trim=#b83038 legs=#26262e shoes=#1c1c22 face=mask facec=#26262e"),
    ("samurai", &["ronin", "shogun"], "hat=horned hatc=#8c2830 wear=armour top=#a03038 trim=#e8c050 legs=#3a3038 shoes=#2c2424"),
    ("viking", &["norseman", "barbarian"], "hat=horned hatc=#98a2b0 wear=vest top=#8a6a48 trim=#5e4632 legs=#5c5048 shoes=#4a3628 beard=long"),
    ("king", &["emperor"], "hat=crown hatc=#f4c840 wear=robe top=#a02440 trim=#f4ecdc shoes=#6c1c30 cape=#7c1c34"),
    ("queen", &["empress"], "hat=crown hatc=#f4c840 wear=dress top=#8a3ca8 trim=#f4ecdc shoes=#f0c860 cape=#6c2888 style=long"),
    ("princess", &["fairy princess"], "hat=tiara hatc=#f8dc70 wear=dress top=#f490bc trim=#fce4f0 shoes=#f8c8dc style=long"),
    ("prince", &[], "hat=crown hatc=#f0c850 wear=uniform top=#3458b0 trim=#f4d060 legs=#f0ece0 shoes=#2c2830 cape=#b02c44"),
    ("chef", &["cook", "baker"], "hat=toque hatc=#f8f8f4 wear=uniform top=#f4f4f0 trim=#a8a8b0 legs=#5c606c shoes=#26262c neck=bandana neckc=#c83c40"),
    ("police officer", &["police", "policeman", "policewoman", "cop"], "hat=police hatc=#243058 wear=uniform top=#34508c trim=#f0cc50 legs=#28345c shoes=#1c1c24 badge=star"),
    ("firefighter", &["fireman", "firewoman"], "hat=hard hatc=#d03428 wear=coat top=#c8a048 trim=#f4e858 legs=#c8a048 shoes=#26262c"),
    ("soldier", &["army", "commando", "marine"], "hat=helmet hatc=#5c6844 wear=uniform top=#6c7850 trim=#4a5438 legs=#606c48 shoes=#3a3028"),
    ("astronaut", &["spaceman", "spacewoman", "cosmonaut"], "hat=bubble hatc=#eef2f8 wear=armour top=#e8ecf4 trim=#e07030 legs=#d8dce8 shoes=#9098a8"),
    ("doctor", &["scientist", "surgeon", "vet"], "wear=coat top=#f4f6f8 trim=#78b4cc legs=#48586c shoes=#3a3a44 face=glasses"),
    ("nurse", &["medic", "paramedic"], "hat=cap hatc=#f8f8fa wear=shirt top=#70c4c8 trim=#e04848 legs=#70c4c8 shoes=#f4f4f6"),
    ("miner", &["prospector", "coal miner"], "hat=hard hatc=#f0c030 wear=overalls top=#a08868 legs=#54607c shoes=#443830 beard=beard"),
    ("builder", &["construction worker", "carpenter"], "hat=hard hatc=#f4b428 wear=vest top=#5c7ca0 trim=#f08030 legs=#6c6458 shoes=#a07840"),
    ("mechanic", &["plumber", "engineer"], "hat=cap hatc=#4c545c wear=overalls top=#d8d0bc legs=#5c6470 shoes=#3a3430 face=glasses"),
    ("hiker", &["ranger", "park ranger", "explorer", "camper"], "hat=cowboy hatc=#7c7048 wear=uniform top=#a89868 trim=#5c5030 legs=#5c6840 shoes=#6c4830"),
    ("detective", &["spy", "private eye", "secret agent"], "hat=fedora hatc=#544638 wear=coat top=#b09468 trim=#f0ece4 legs=#484450 shoes=#2c2420"),
    ("businessman", &["businesswoman", "banker", "lawyer", "boss", "gentleman"], "wear=suit top=#343c50 trim=#b83440 legs=#343c50 shoes=#1e1c22"),
    ("gangster", &["mobster", "mafia boss", "mob boss"], "hat=fedora hatc=#26242c wear=suit top=#2c2a34 trim=#e8e4dc legs=#2c2a34 shoes=#f0ece4 face=sunglasses"),
    ("rock star", &["rockstar", "rocker", "punk", "punk rocker", "biker"], "style=mohawk hair=#e83c8c wear=coat top=#26242a trim=#e8e4e0 legs=#34323c shoes=#1c1a20"),
    ("hippie", &["hippy"], "hat=headband hatc=#f0a038 wear=vest top=#f0e4c8 trim=#a05c34 legs=#5878ac shoes=#a07c50 style=long face=sunglasses facec=#a83c78"),
    ("surfer", &["beach bum", "lifeguard", "swimmer"], "wear=tank top=#38b8c8 trim=#f8e060 bottoms=shorts legs=#f07850 shoes=#e8c890 face=sunglasses"),
    ("superhero", &["super hero", "hero"], "wear=long top=#2858c8 trim=#f4d040 legs=#2858c8 shoes=#d02c38 cape=#d02c38 face=mask-eyes facec=#d02c38"),
    ("clown", &["jester", "circus clown"], "style=afro hair=#f05838 skin=#f8f4f0 wear=stripes top=#f8d848 trim=#4090e0 legs=#58b860 shoes=#e03c4c face=nose"),
    ("santa", &["santa claus", "father christmas", "saint nick"], "hat=santa hatc=#d42c34 wear=coat top=#d42c34 trim=#f8f6f2 legs=#c02830 shoes=#26222a beard=long hair=#f4f4f4"),
    ("elf helper", &["christmas elf", "santas elf"], "hat=santa hatc=#38a04c wear=long top=#38a04c trim=#d83c40 legs=#d83c40 shoes=#2c7c3c"),
    ("vampire", &["dracula"], "skin=#dcdce8 eyes=#d82030 hair=#1e1a22 style=neat wear=suit top=#26222c trim=#c02438 legs=#26222c shoes=#1a181e cape=#8c1828"),
    ("zombie", &["undead", "living dead"], "skin=#8cb070 eyes=#e8e058 hair=#4a5240 style=spiky wear=stripes top=#6c7864 trim=#565e50 legs=#54505c shoes=#3a3430"),
    ("skeleton", &["skeleton man"], "skin=#f0ece0 eyes=#26222a style=bald wear=bones top=#26242c trim=#f0ece0 legs=#26242c shoes=#e4e0d4"),
    ("ghost", &["phantom", "spirit"], "skin=#e4ecf8 eyes=#5070b8 hat=hood hatc=#f0f4fc wear=robe top=#e8f0fc trim=#d0dcf0 shoes=#d0dcf0"),
    ("robot", &["android", "cyborg", "machine"], "skin=#b4bccc eyes=#40e8f8 style=bald hat=antenna hatc=#e84848 wear=armour top=#8894a8 trim=#40d8e8 legs=#707c90 shoes=#545c70"),
    ("alien", &["martian", "extraterrestrial"], "skin=#84d86c eyes=#1c1828 style=bald hat=antenna hatc=#a0f084 wear=long top=#7c58c8 trim=#c8f070 legs=#6044a8 shoes=#443078"),
    ("angel", &["cherub"], "hat=halo hatc=#fce878 wear=robe top=#f8f8fc trim=#f4d870 shoes=#f0e8d0 cape=#e4ecfa"),
    ("devil", &["demon", "imp"], "skin=#d84840 eyes=#f8e058 hat=horns hatc=#4a1c20 hair=#2c181c wear=suit top=#4a1c24 trim=#f4a040 legs=#3c1820 shoes=#241014"),
    ("cat", &["kitty", "kitten"], "hat=cat hatc=#e8a050 eyes=#58c868 wear=hoodie top=#e8a050 trim=#fce8d0 legs=#c87c38 shoes=#fce8d0"),
    ("bunny", &["rabbit", "easter bunny"], "hat=bunny hatc=#f4f0f4 wear=hoodie top=#f4f0f4 trim=#f8b0c8 legs=#e8e0e8 shoes=#fcfcfc"),
];

fn from_hex(h: &str) -> Option<Rgba> {
    let h = h.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
    let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some(rgb(n(0)?, n(2)?, n(4)?))
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn darker(c: Rgba, k: f32) -> Rgba {
    let d = |v: u8| (v as f32 * k) as u8;
    rgb(d(c[0]), d(c[1]), d(c[2]))
}

fn lighter(c: Rgba, k: f32) -> Rgba {
    let d = |v: u8| (v as f32 + (255.0 - v as f32) * k) as u8;
    rgb(d(c[0]), d(c[1]), d(c[2]))
}

// ── Drawing it ──

fn draw(race: Race, look: &Look, step: Step) -> Pic {
    let solid = |c: [u8; 3]| rgb(c[0], c[1], c[2]);
    let (skin, hair, shirt, trousers, shoes, style) = EVERYDAY[look.base % PRESETS];
    let (mut skin, mut hair, shirt, mut trousers, shoes, mut style) = (solid(skin), solid(hair), solid(shirt), solid(trousers), solid(shoes), style);
    let mut eyes = rgb(32, 34, 42);
    let (mut beard, mut hat, mut hatc) = ("none", "none", rgb(122, 86, 56));
    match race {
        Race::Human => {}
        Race::Elf => (skin, hair, eyes, style) = (rgb(248, 226, 206), rgb(242, 214, 118), rgb(52, 160, 184), "long"),
        Race::Orc => (skin, hair, eyes, style) = (rgb(124, 188, 92), rgb(44, 52, 40), rgb(200, 48, 36), "cropped"),
        Race::Dwarf => (skin, hair, beard, hat, hatc) = (rgb(236, 184, 146), rgb(182, 86, 42), "beard", "horned", rgb(174, 184, 198)),
    }
    if race != Race::Human {
        trousers = rgb(70, 74, 92);
    }
    let skin = look.color("skin").unwrap_or(skin);
    let hair = look.color("hair").unwrap_or(hair);
    let eyes = look.color("eyes").unwrap_or(eyes);
    let top = look.color("top").unwrap_or(shirt);
    let legs = look.color("legs").unwrap_or(trousers);
    let shoes = look.color("shoes").unwrap_or(shoes);
    let style = look.part("style").unwrap_or(style);
    let beard = look.part("beard").unwrap_or(beard);
    // (Told to be a wizard, a dwarf hasn't the helmet on as well; told to be a doctor, neither.)
    let hat = look.part("hat").unwrap_or(if look.outfit.is_some() { "none" } else { hat });
    let hatc = look.color("hatc").unwrap_or(hatc);
    let wear = look.part("wear").unwrap_or("shirt");
    let trim = look.color("trim").unwrap_or_else(|| if top[0] as u32 + top[1] as u32 + top[2] as u32 > 560 { darker(top, 0.72) } else { rgb(244, 240, 232) });
    let bottoms = look.part("bottoms").unwrap_or("trousers");
    let (low, white, dark) = (darker(top, 0.78), rgb(244, 240, 232), rgb(38, 34, 42));

    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    if let Some(c) = look.color("cape") {
        // (Behind them: it shows at their sides, and between their legs.)
        for y in g.ty0..=g.shoe_y - 1 {
            let out = 1 + (y - g.ty0) / 5;
            p.row(g.tx0 - out.min(4), g.tx1 + out.min(4), y, if y % 5 == 4 { darker(c, 0.84) } else { c });
        }
    }
    let sleeves = match wear {
        "shirt" | "dress" | "overalls" | "stripes" => Sleeves::Short(3),
        "tank" => Sleeves::Bare,
        _ => Sleeves::Long,
    };
    let legs = match (wear, bottoms) {
        ("robe", _) => Legs::Skirt(top, 6, darker(top, 0.6)),
        ("dress", _) => Legs::Skirt(top, 5, skin),
        (_, "skirt") => Legs::Skirt(legs, 4, skin),
        (_, "shorts") => Legs::Shorts(legs),
        _ => Legs::Pants(legs),
    };
    let hands = body(&mut p, &g, step, &Outfit { skin, shade: darker(skin, 0.84), top, sleeves, legs, shoes });
    p.dots(&[(hx + 2, hy + 4), (hx + 2, hy + 5), (hx + 5, hy + 4), (hx + 5, hy + 5)], eyes);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], darker(rgb(skin[0], (skin[1] as f32 * 0.72) as u8, (skin[2] as f32 * 0.74) as u8), 0.8));

    // What they're wearing
    let (l, r, t, b) = (g.tx0, g.tx1, g.ty0, g.ty1);
    let steel = lighter(top, 0.4);
    match wear {
        "stripes" => (t + 1..=b).step_by(3).for_each(|y| p.row(l, r, y, trim)),
        "plaid" => {
            (t + 1..=b).step_by(3).for_each(|y| p.row(l, r, y, trim));
            [l + 1, l + 4, l + 8].into_iter().for_each(|x| p.col(x, t, b, trim));
            p.rect(l, b, r - l + 1, 1, low);
        }
        "overalls" => {
            let c = look.color("legs").unwrap_or(trousers);
            p.rect(l + 2, t + 3, r - l - 3, b - t - 2, c);
            p.rect(l + 2, t, 1, 3, c);
            p.rect(r - 2, t, 1, 3, c);
            p.dots(&[(l + 2, t + 3), (r - 2, t + 3)], rgb(240, 200, 90));
            p.row(l + 4, r - 4, t + 5, darker(c, 0.78));
        }
        "suit" => {
            p.rect(l + 3, t, 4, 4, white);
            p.dots(&[(l + 3, t + 3), (r - 3, t + 3)], top);
            p.rect(l + 4, t, 2, 5, trim);
            p.dots(&[(l + 2, t), (l + 2, t + 1), (r - 2, t), (r - 2, t + 1)], low);
            p.set(l + 5, t + 6, low);
        }
        "vest" => {
            p.rect(l, t, 3, b - t + 1, trim);
            p.rect(r - 2, t, 3, b - t + 1, trim);
            p.row(l, r, b, darker(trim, 0.7));
        }
        "coat" => {
            p.rect(l + 4, t, 2, b - t + 1, trim);
            p.dots(&[(l + 3, t), (l + 3, t + 1), (r - 3, t), (r - 3, t + 1)], low);
            p.rect(l, b + 1, 3, 3, top);
            p.rect(r - 2, b + 1, 3, 3, top);
            p.dots(&[(l + 1, b - 1), (r - 1, b - 1)], low);
        }
        "uniform" => {
            p.dots(&[(l + 5, t + 1), (l + 5, t + 3), (l + 5, t + 5)], trim);
            p.row(l, r, b, darker(top, 0.55));
            p.set(l + 5, b, trim);
            p.dots(&[(l + 3, t), (r - 3, t)], low);
        }
        "robe" | "dress" => {
            p.row(l, r, b, trim);
            p.dots(&[(l + 4, t), (l + 5, t), (l + 4, t + 1), (l + 5, t + 1)], trim);
            let hem = b + if wear == "robe" { 6 } else { 5 };
            p.row(l - 1, r + 1, hem, trim);
            p.col(l + 3, b + 1, hem - 1, low);
            p.col(r - 2, b + 1, hem - 1, low);
        }
        "armour" => {
            p.row(l + 1, l + 3, t + 1, steel);
            p.row(l, r, t + 5, low);
            p.row(l, r, b, darker(top, 0.6));
            p.rect(l + 4, t + 2, 2, 2, trim);
            p.rect(g.al - 1, g.arm_top, 3, 2, steel);
            p.rect(g.ar, g.arm_top, 3, 2, steel);
        }
        "hoodie" => {
            p.row(l + 2, r - 2, t, low);
            p.dots(&[(l + 3, t + 1), (r - 3, t + 1), (l + 3, t + 2), (r - 3, t + 2)], trim);
            p.rect(l + 3, b - 2, 4, 2, low);
        }
        "bones" => {
            p.col(l + 4, t, b, trim);
            p.col(l + 5, t, b, trim);
            [t + 1, t + 3, t + 5].into_iter().for_each(|y| p.row(l + 1, r - 1, y, trim));
            p.row(l + 2, r - 2, b, trim);
        }
        _ => {
            p.row(l + 3, r - 3, t, low);
            p.row(l, r, b, low);
        }
    }
    if look.part("badge").is_some() {
        p.rect(r - 2, t + 2, 2, 2, rgb(250, 208, 72));
    }
    let neckc = look.color("neckc").unwrap_or(rgb(204, 52, 56));
    match look.part(NECK).unwrap_or("none") {
        "bandana" => {
            p.row(l + 2, r - 2, t, neckc);
            p.row(l + 3, r - 3, t + 1, neckc);
            p.row(l + 4, r - 4, t + 2, neckc);
        }
        "scarf" => {
            p.rect(l + 1, t - 1, r - l - 1, 2, neckc);
            p.rect(r - 3, t + 1, 2, 4, neckc);
            p.row(r - 3, r - 2, t + 5, darker(neckc, 0.75));
        }
        "tie" => p.rect(l + 4, t, 2, 6, neckc),
        "bowtie" => {
            p.dots(&[(l + 3, t), (l + 3, t + 1), (r - 3, t), (r - 3, t + 1)], neckc);
            p.dots(&[(l + 4, t), (l + 5, t)], darker(neckc, 0.7));
        }
        _ => {}
    }

    // Hair, then what's on the face, then what's on the head.
    let covered = !matches!(hat, "none" | "tiara" | "halo" | "headband" | "cat" | "bunny" | "horns" | "antenna" | "crown");
    draw_hair(&mut p, &g, style, hair, covered);
    if race == Race::Elf {
        p.dots(&[(hx - 2, hy + 3), (hx - 1, hy + 4), (hx - 1, hy + 3), (hx + 9, hy + 3), (hx + 8, hy + 4), (hx + 8, hy + 3)], skin);
    }
    let whiskers = darker(hair, 0.86);
    match beard {
        "beard" => {
            p.rect(hx, hy + 5, 1, 3, whiskers);
            p.rect(hx + 7, hy + 5, 1, 3, whiskers);
            p.rect(hx + 1, hy + 6, 6, 2, whiskers);
            p.row(hx + 1, hx + 6, hy + 8, whiskers);
            p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(150, 74, 70));
        }
        "long" => {
            p.rect(hx, hy + 5, 1, 3, whiskers);
            p.rect(hx + 7, hy + 5, 1, 3, whiskers);
            p.rect(hx + 1, hy + 6, 6, 5, whiskers);
            p.row(hx + 2, hx + 5, hy + 11, whiskers);
            p.row(hx + 3, hx + 4, hy + 12, whiskers);
            p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(150, 74, 70));
        }
        "moustache" => p.row(hx + 1, hx + 6, hy + 6, whiskers),
        "goatee" => p.rect(hx + 3, hy + 7, 2, 2, whiskers),
        _ => {}
    }
    if race == Race::Orc {
        p.dots(&[(hx + 1, hy + 6), (hx + 6, hy + 6)], rgb(248, 244, 224));
    }
    let facec = look.color("facec").unwrap_or(dark);
    match look.part("face").unwrap_or("none") {
        "glasses" => {
            p.dots(&[(hx + 1, hy + 4), (hx + 3, hy + 4), (hx + 4, hy + 4), (hx + 6, hy + 4), (hx + 1, hy + 5), (hx + 3, hy + 5), (hx + 4, hy + 5), (hx + 6, hy + 5)], facec);
            p.dots(&[(hx + 2, hy + 4), (hx + 5, hy + 4)], rgb(196, 228, 244));
        }
        "sunglasses" => {
            p.row(hx, hx + 7, hy + 4, facec);
            p.dots(&[(hx + 1, hy + 5), (hx + 2, hy + 5), (hx + 5, hy + 5), (hx + 6, hy + 5)], facec);
            p.dots(&[(hx + 1, hy + 4), (hx + 5, hy + 4)], lighter(facec, 0.5));
        }
        "eyepatch" => {
            p.rect(hx + 4, hy + 4, 3, 2, facec);
            p.dots(&[(hx + 3, hy + 3), (hx + 7, hy + 3)], facec);
        }
        "mask" => p.rect(hx, hy + 6, 8, 2, facec),
        "mask-eyes" => {
            p.rect(hx, hy + 4, 8, 2, facec);
            p.dots(&[(hx + 2, hy + 4), (hx + 2, hy + 5), (hx + 5, hy + 4), (hx + 5, hy + 5)], white);
        }
        "nose" => p.rect(hx + 3, hy + 5, 2, 2, rgb(232, 44, 52)),
        _ => {}
    }
    draw_hat(&mut p, &g, hat, hatc);
    let _ = hands;
    p.outline();
    if hat == "bubble" {
        // A glass bowl round the head, seen through.
        let glass = rgb(186, 226, 246);
        p.row(hx, hx + 7, hy - 3, glass);
        p.dots(&[(hx - 1, hy - 2), (hx + 8, hy - 2), (hx - 2, hy - 1), (hx + 9, hy - 1)], glass);
        p.col(hx - 3, hy, hy + 5, glass);
        p.col(hx + 10, hy, hy + 5, glass);
        p.dots(&[(hx - 2, hy + 6), (hx + 9, hy + 6)], glass);
        p.dots(&[(hx + 7, hy - 1), (hx + 8, hy), (hx + 8, hy + 1)], white);
        p.rect(hx - 2, hy + 7, 12, 1, hatc);
    }
    p
}

fn draw_hair(p: &mut Pic, g: &Geo, style: &str, c: Rgba, covered: bool) {
    let (hx, hy) = (g.hx, g.hy);
    let cap = |p: &mut Pic| {
        p.row(hx + 1, hx + 6, hy - 1, c);
        p.row(hx, hx + 7, hy, c);
        p.row(hx, hx + 7, hy + 1, c);
    };
    let low = darker(c, 0.8);
    match style {
        "bald" => {
            if !covered {
                p.dots(&[(hx + 2, hy + 1), (hx + 3, hy + 1)], rgb(255, 238, 220));
            }
        }
        "cropped" => p.row(hx + 1, hx + 6, hy, c),
        "neat" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 7, hy + 2), (hx + 7, hy + 3), (hx, hy + 3)], c);
        }
        "swept" => {
            cap(p);
            if !covered {
                p.row(hx + 2, hx + 7, hy - 2, c);
            }
            p.dots(&[(hx + 8, hy), (hx - 1, hy + 1), (hx, hy + 2), (hx + 1, hy + 2), (hx + 2, hy + 2), (hx, hy + 3), (hx + 7, hy + 2)], c);
        }
        "wavy" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 6, hy + 2), (hx + 7, hy + 2)], c);
            for y in hy + 1..=hy + 6 {
                p.set(hx - 1, y, c);
                if y < hy + 5 {
                    p.set(hx + 8, y, c);
                }
            }
            p.dots(&[(hx - 1, hy + 4), (hx + 8, hy + 3)], low);
        }
        "long" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 7, hy + 2)], c);
            for y in hy..hy + 11 {
                p.dots(&[(hx - 1, y), (hx + 8, y)], c);
                if y > hy + 5 {
                    p.dots(&[(hx - 2, y), (hx + 9, y)], if y > hy + 9 { low } else { c });
                }
            }
        }
        "curly" | "afro" => {
            let big = style == "afro";
            cap(p);
            if !covered {
                p.row(hx, hx + 7, hy - 2, c);
                p.row(hx - 1, hx + 8, hy - 1, c);
                if big {
                    p.row(hx, hx + 7, hy - 4, c);
                    p.rect(hx - 2, hy - 3, 12, 3, c);
                }
            }
            p.rect(hx - if big { 3 } else { 1 }, hy, if big { 3 } else { 1 }, if big { 6 } else { 4 }, c);
            p.rect(hx + 8, hy, if big { 3 } else { 1 }, if big { 6 } else { 4 }, c);
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx + 3, hy + 2)], c);
            p.dots(&[(hx + 1, hy), (hx + 4, hy + 1), (hx + 6, hy), (hx + 8, hy + 2), (hx - 1, hy + 1)], low);
        }
        "ponytail" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2)], c);
            p.rect(hx - 3, hy + 1, 3, 2, c);
            p.rect(hx - 4, hy + 3, 2, 6, c);
            p.dots(&[(hx - 1, hy + 2)], rgb(224, 72, 88));
        }
        "pigtails" | "braids" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 6, hy + 2), (hx + 7, hy + 2)], c);
            let long = if style == "braids" { 10 } else { 6 };
            for (x, tie) in [(hx - 2, hx - 1), (hx + 8, hx + 8)] {
                p.rect(x, hy + 3, 2, long - 2, c);
                p.set(tie, hy + 3, rgb(240, 110, 150));
                if style == "braids" {
                    (hy + 4..hy + long).step_by(2).for_each(|y| p.set(x, y, low));
                }
            }
        }
        "bun" => {
            cap(p);
            if !covered {
                p.rect(hx + 2, hy - 4, 4, 3, c);
                p.row(hx + 2, hx + 5, hy - 2, low);
            }
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2)], c);
        }
        "mohawk" => {
            if !covered {
                p.rect(hx + 3, hy - 4, 3, 6, c);
                p.set(hx + 3, hy - 4, low);
            }
        }
        "spiky" => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 3, hy + 2), (hx + 7, hy + 2)], c);
            if !covered {
                p.dots(&[(hx, hy - 2), (hx + 1, hy - 2), (hx + 3, hy - 2), (hx + 4, hy - 2), (hx + 6, hy - 2), (hx + 7, hy - 2), (hx + 1, hy - 3), (hx + 4, hy - 3), (hx + 7, hy - 3), (hx - 1, hy - 1), (hx, hy - 1), (hx + 7, hy - 1), (hx + 8, hy - 1)], c);
            }
        }
        _ => {
            cap(p);
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3)], c);
        }
    }
}

fn draw_hat(p: &mut Pic, g: &Geo, hat: &str, c: Rgba) {
    let (hx, hy) = (g.hx, g.hy);
    let (low, high) = (darker(c, 0.7), lighter(c, 0.35));
    let gold = rgb(246, 206, 84);
    // The top of the head under a hat that comes down to the brow.
    let crown = |p: &mut Pic, up: i32| {
        p.row(hx + 1, hx + 6, hy - up, c);
        p.rect(hx, hy - up + 1, 8, up + 1, c);
    };
    match hat {
        "cowboy" | "fedora" => {
            crown(p, 4);
            p.dots(&[(hx + 3, hy - 4), (hx + 4, hy - 4)], low);
            p.row(hx, hx + 7, hy, low);
            let out = if hat == "cowboy" { 3 } else { 1 };
            p.row(hx - out, hx + 7 + out, hy + 1, c);
            if hat == "cowboy" {
                p.dots(&[(hx - 4, hy), (hx - 3, hy), (hx + 10, hy), (hx + 11, hy)], c);
            }
        }
        "straw" => {
            crown(p, 3);
            p.row(hx, hx + 7, hy, rgb(190, 74, 60));
            p.row(hx - 4, hx + 11, hy + 1, c);
            p.dots(&[(hx + 2, hy - 2), (hx + 5, hy - 1), (hx - 2, hy + 1), (hx + 9, hy + 1)], low);
        }
        "cap" => {
            crown(p, 2);
            p.row(hx + 2, hx + 10, hy + 1, low);
            p.dots(&[(hx + 3, hy - 1), (hx + 4, hy - 1), (hx + 3, hy), (hx + 4, hy)], high);
        }
        "police" => {
            p.rect(hx - 1, hy - 3, 10, 2, c);
            p.rect(hx, hy - 1, 8, 2, low);
            p.row(hx, hx + 8, hy + 1, rgb(28, 26, 34));
            p.rect(hx + 3, hy - 2, 2, 2, gold);
        }
        "beanie" => {
            crown(p, 3);
            p.rect(hx - 1, hy, 10, 2, high);
            (hx..hx + 8).step_by(2).for_each(|x| p.set(x, hy + 1, c));
            p.rect(hx + 3, hy - 5, 2, 1, high);
        }
        "beret" => {
            p.row(hx - 1, hx + 6, hy - 2, c);
            p.row(hx - 2, hx + 7, hy - 1, c);
            p.row(hx - 2, hx + 7, hy, c);
            p.set(hx + 2, hy - 3, low);
        }
        "top" | "bowler" => {
            let up = if hat == "top" { 5 } else { 3 };
            p.rect(hx + if hat == "top" { 0 } else { 1 }, hy - up, if hat == "top" { 8 } else { 6 }, 1, c);
            p.rect(hx, hy - up + 1, 8, up, c);
            p.row(hx, hx + 7, hy - 1, high);
            p.row(hx - 2, hx + 9, hy, c);
        }
        "crown" => {
            p.rect(hx, hy - 2, 8, 2, c);
            p.dots(&[(hx, hy - 3), (hx + 2, hy - 3), (hx + 3, hy - 3), (hx + 5, hy - 3), (hx + 7, hy - 3), (hx, hy - 4), (hx + 3, hy - 4), (hx + 7, hy - 4)], c);
            p.dots(&[(hx + 1, hy - 1), (hx + 6, hy - 1)], rgb(74, 150, 232));
            p.rect(hx + 3, hy - 2, 2, 2, rgb(220, 52, 72));
        }
        "tiara" => {
            p.row(hx, hx + 7, hy, c);
            p.dots(&[(hx + 2, hy - 1), (hx + 3, hy - 1), (hx + 4, hy - 1), (hx + 5, hy - 1), (hx + 3, hy - 2), (hx + 4, hy - 2)], c);
            p.dots(&[(hx + 3, hy - 1), (hx + 4, hy - 1)], rgb(120, 210, 244));
        }
        "wizard" => {
            p.row(hx + 4, hx + 6, hy - 5, c);
            p.row(hx + 3, hx + 5, hy - 4, c);
            p.row(hx + 2, hx + 5, hy - 3, c);
            p.row(hx + 2, hx + 6, hy - 2, c);
            p.row(hx + 1, hx + 6, hy - 1, c);
            p.row(hx, hx + 7, hy, gold);
            p.row(hx - 3, hx + 10, hy + 1, c);
            p.dots(&[(hx + 4, hy - 2)], high);
        }
        "helmet" => {
            crown(p, 2);
            p.rect(hx - 1, hy, 1, 5, c);
            p.rect(hx + 8, hy, 1, 5, c);
            p.row(hx - 1, hx + 8, hy + 1, low);
            p.row(hx + 1, hx + 3, hy - 1, high);
        }
        "horned" => {
            crown(p, 2);
            p.row(hx, hx + 7, hy + 1, low);
            p.row(hx + 1, hx + 2, hy - 1, high);
            let horn = rgb(242, 236, 214);
            p.dots(&[(hx - 1, hy - 1), (hx - 2, hy - 1), (hx - 2, hy - 2), (hx - 3, hy - 3), (hx - 3, hy - 2), (hx + 8, hy - 1), (hx + 9, hy - 1), (hx + 9, hy - 2), (hx + 10, hy - 2), (hx + 10, hy - 3)], horn);
        }
        "hard" => {
            crown(p, 3);
            p.row(hx - 1, hx + 9, hy + 1, low);
            p.rect(hx + 3, hy - 4, 2, 4, high);
        }
        "hood" => {
            crown(p, 2);
            p.rect(hx - 1, hy - 1, 1, 10, c);
            p.rect(hx + 8, hy - 1, 1, 10, c);
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 7), (hx + 7, hy + 7)], c);
            p.row(hx + 1, hx + 6, hy + 2, low);
        }
        "headband" => {
            p.row(hx, hx + 7, hy + 2, c);
            p.dots(&[(hx - 1, hy + 2), (hx - 2, hy + 3), (hx - 2, hy + 4)], c);
        }
        "santa" => {
            crown(p, 3);
            p.row(hx + 4, hx + 9, hy - 3, c);
            p.row(hx + 8, hx + 9, hy - 2, c);
            p.rect(hx + 8, hy - 1, 3, 2, rgb(248, 246, 242));
            p.rect(hx - 1, hy, 9, 2, rgb(248, 246, 242));
        }
        "pirate" => {
            p.row(hx + 1, hx + 6, hy - 4, c);
            p.row(hx - 1, hx + 8, hy - 3, c);
            p.rect(hx - 3, hy - 2, 14, 2, c);
            p.row(hx - 1, hx + 8, hy, c);
            p.row(hx - 3, hx - 1, hy, gold);
            p.row(hx + 8, hx + 10, hy, gold);
            p.rect(hx + 3, hy - 3, 2, 2, rgb(244, 240, 232));
            p.dots(&[(hx + 2, hy - 1), (hx + 5, hy - 1)], rgb(244, 240, 232));
        }
        "toque" => {
            p.rect(hx - 1, hy - 5, 10, 4, c);
            p.rect(hx, hy - 1, 8, 2, darker(c, 0.88));
            p.dots(&[(hx + 1, hy - 3), (hx + 4, hy - 4), (hx + 6, hy - 3)], darker(c, 0.88));
        }
        "halo" => {
            p.row(hx + 1, hx + 6, hy - 5, c);
            p.dots(&[(hx, hy - 4), (hx + 7, hy - 4)], c);
            p.row(hx + 1, hx + 6, hy - 3, c);
        }
        "horns" => p.dots(&[(hx, hy - 1), (hx, hy - 2), (hx - 1, hy - 3), (hx + 1, hy - 1), (hx + 7, hy - 1), (hx + 7, hy - 2), (hx + 8, hy - 3), (hx + 6, hy - 1)], c),
        "cat" => {
            for x in [hx, hx + 5] {
                p.rect(x, hy - 2, 3, 2, c);
                p.set(x + 1, hy - 3, c);
                p.set(x + 1, hy - 1, rgb(248, 170, 180));
            }
        }
        "bunny" => {
            for x in [hx + 1, hx + 5] {
                p.rect(x, hy - 5, 2, 5, c);
                p.rect(x, hy - 4, 1, 3, rgb(248, 170, 190));
            }
        }
        "antenna" => {
            p.col(hx + 1, hy - 3, hy - 1, rgb(110, 116, 130));
            p.col(hx + 6, hy - 3, hy - 1, rgb(110, 116, 130));
            p.dots(&[(hx + 1, hy - 4), (hx + 6, hy - 4)], c);
        }
        _ => {}
    }
}

/// The grammar pictures are written in has room for so many colors: the likest go together.
fn fit(p: &mut Pic) {
    loop {
        let mut colors: Vec<(Rgba, usize)> = Vec::new();
        for &c in p.px.iter().filter(|c| c[3] > 0) {
            match colors.iter_mut().find(|q| q.0 == c) {
                Some(q) => q.1 += 1,
                None => colors.push((c, 1)),
            }
        }
        if colors.len() <= crate::pixel_art::MAX_PALETTE_COLORS {
            return;
        }
        let gap = |a: Rgba, b: Rgba| (0..3).map(|i| (a[i] as i32 - b[i] as i32).pow(2)).sum::<i32>();
        let mut near = (i32::MAX, colors[0].0, colors[1].0);
        for (i, a) in colors.iter().enumerate() {
            for b in &colors[i + 1..] {
                let (keep, go) = if a.1 >= b.1 { (a.0, b.0) } else { (b.0, a.0) };
                if gap(a.0, b.0) < near.0 {
                    near = (gap(a.0, b.0), keep, go);
                }
            }
        }
        p.px.iter_mut().filter(|c| **c == near.2).for_each(|c| *c = near.1);
    }
}

/// Somebody's picture: standing, and the two walking frames.
pub fn picture(race: Race, look: &Look) -> Drawn {
    if let Some(d) = &look.drawn {
        return d.clone();
    }
    let of = |step| {
        let mut p = draw(race, look, step);
        fit(&mut p);
        art::encode(&p).unwrap_or_default()
    };
    Drawn { art: of(Step::Stand), frames: vec![of(Step::Left), of(Step::Right)], fps: 0 }
}

/// Has somebody look the way they do. Nothing's said about it.
pub fn dress(world: &mut World, ui: usize, look: &Look) {
    let u = &mut world.units[ui];
    // (An everyday look is drawn by the game, as it always was, if it's the one that goes with the name.)
    if look.is_plain() && look.base == preset_of(&u.name) {
        (u.avatar_art, u.avatar_frames, u.avatar_fps) = (None, Vec::new(), 0);
        return;
    }
    let d = picture(u.race, look);
    (u.avatar_art, u.avatar_frames, u.avatar_fps) = (Some(d.art), d.frames, d.fps);
}

// ── Making out what's asked for ──

/// Something a phrase can mean.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Color([u8; 3]),
    /// "light", "dark": what it does to the color after it.
    Shade(f32),
    /// Something that's only a color of its own: which part, and what it's called.
    Part(&'static str),
    /// Something worn or a way it's worn: which part, what it's drawn as, and which part its color is.
    Has(&'static str, &'static str, &'static str),
    /// How hair's worn, if it's hair that's being talked about.
    Style(&'static str),
    Outfit(&'static str),
    No,
    /// Where one thing asked for ends and the next starts.
    And,
}

#[rustfmt::skip]
const COLORS: [(&str, [u8; 3]); 54] = [
    ("red", [214, 48, 52]), ("crimson", [176, 28, 48]), ("scarlet", [226, 44, 36]), ("maroon", [122, 30, 42]), ("burgundy", [128, 32, 56]),
    ("pink", [244, 128, 180]), ("hot pink", [240, 56, 144]), ("magenta", [222, 48, 170]), ("rose", [232, 110, 140]), ("orange", [238, 128, 40]),
    ("peach", [248, 188, 150]), ("coral", [240, 112, 92]), ("yellow", [248, 214, 64]), ("gold", [236, 188, 60]), ("golden", [236, 188, 60]),
    ("mustard", [218, 174, 72]), ("green", [64, 160, 76]), ("lime", [150, 220, 60]), ("lime green", [150, 220, 60]), ("olive", [122, 128, 62]), ("mint", [150, 226, 188]),
    ("emerald", [28, 150, 96]), ("forest green", [38, 96, 58]), ("teal", [36, 146, 146]), ("turquoise", [56, 200, 196]), ("cyan", [64, 214, 234]), ("aqua", [84, 212, 224]),
    ("blue", [56, 108, 212]), ("sky blue", [118, 186, 240]), ("baby blue", [150, 204, 244]), ("navy", [36, 48, 96]), ("navy blue", [36, 48, 96]), ("royal blue", [48, 84, 200]),
    ("indigo", [72, 56, 160]), ("purple", [138, 68, 190]), ("violet", [156, 92, 214]), ("lavender", [190, 164, 232]), ("lilac", [202, 168, 226]),
    ("brown", [122, 78, 46]), ("tan", [206, 160, 112]), ("beige", [222, 202, 164]), ("cream", [246, 236, 208]), ("khaki", [176, 156, 108]), ("chocolate", [88, 52, 34]),
    ("black", [40, 38, 46]), ("white", [246, 246, 244]), ("gray", [138, 142, 152]), ("grey", [138, 142, 152]), ("silver", [198, 204, 214]), ("charcoal", [66, 68, 78]),
    ("blonde", [234, 196, 102]), ("blond", [234, 196, 102]), ("ginger", [206, 98, 42]), ("auburn", [150, 70, 42]),
];

/// The colors skin comes in, for when it's skin that's meant.
#[rustfmt::skip]
const SKINS: [(&str, [u8; 3]); 14] = [
    ("pale", [252, 230, 212]), ("white", [248, 218, 192]), ("fair", [248, 218, 192]), ("light", [248, 218, 192]), ("tan", [214, 166, 122]), ("tanned", [206, 154, 108]), ("olive", [204, 164, 118]),
    ("medium", [212, 166, 126]), ("light brown", [184, 130, 90]), ("brown", [148, 98, 66]), ("dark", [104, 68, 48]), ("dark brown", [104, 68, 48]), ("black", [92, 60, 44]), ("deep brown", [92, 60, 44]),
];

#[rustfmt::skip]
const THINGS: &[(&str, Is)] = &[
    ("light", Is::Shade(0.4)), ("pale", Is::Shade(0.45)), ("bright", Is::Shade(0.12)), ("dark", Is::Shade(-0.4)), ("deep", Is::Shade(-0.3)),
    ("and", Is::And), ("with", Is::And), ("plus", Is::And), ("but", Is::And), ("then", Is::And), ("also", Is::And),
    ("no", Is::No), ("without", Is::No), ("take off", Is::No), ("remove", Is::No), ("lose", Is::No), ("get rid of", Is::No), ("ditch", Is::No), ("drop", Is::No),
    ("skin", Is::Part("skin")), ("skin color", Is::Part("skin")), ("skin colour", Is::Part("skin")), ("skin tone", Is::Part("skin")), ("complexion", Is::Part("skin")),
    ("eyes", Is::Part("eyes")), ("eye color", Is::Part("eyes")), ("eye colour", Is::Part("eyes")),
    ("hair", Is::Part("hair")), ("hairdo", Is::Part("hair")), ("hairstyle", Is::Part("hair")), ("haircut", Is::Part("hair")), ("brunette", Is::Color([92, 58, 36])), ("redhead", Is::Color([206, 98, 42])), ("rainbow", Is::Color([240, 56, 144])),
    ("shoes", Is::Part("shoes")), ("boots", Is::Part("shoes")), ("sneakers", Is::Part("shoes")), ("trainers", Is::Part("shoes")), ("sandals", Is::Part("shoes")), ("heels", Is::Part("shoes")),
    ("long", Is::Style("long")), ("short", Is::Style("short")), ("curly", Is::Style("curly")), ("curls", Is::Has("style", "curly", "hair")), ("wavy", Is::Style("wavy")), ("spiky", Is::Style("spiky")), ("straight", Is::Style("neat")), ("neat", Is::Style("neat")), ("slick", Is::Style("neat")), ("slicked back", Is::Style("neat")), ("shaved", Is::Style("bald")), ("buzzed", Is::Style("cropped")), ("shoulder length", Is::Style("wavy")),
    ("bald", Is::Has("style", "bald", "")), ("shaved head", Is::Has("style", "bald", "")), ("shave your head", Is::Has("style", "bald", "")), ("buzz cut", Is::Has("style", "cropped", "hair")), ("ponytail", Is::Has("style", "ponytail", "hair")), ("pony tail", Is::Has("style", "ponytail", "hair")), ("pigtails", Is::Has("style", "pigtails", "hair")), ("braids", Is::Has("style", "braids", "hair")), ("bun", Is::Has("style", "bun", "hair")), ("man bun", Is::Has("style", "bun", "hair")), ("mohawk", Is::Has("style", "mohawk", "hair")), ("afro", Is::Has("style", "afro", "hair")),
    ("beard", Is::Has("beard", "beard", "hair")), ("long beard", Is::Has("beard", "long", "hair")), ("big beard", Is::Has("beard", "long", "hair")), ("moustache", Is::Has("beard", "moustache", "hair")), ("mustache", Is::Has("beard", "moustache", "hair")), ("goatee", Is::Has("beard", "goatee", "hair")), ("clean shaven", Is::Has("beard", "none", "")), ("shave", Is::Has("beard", "none", "")), ("facial hair", Is::Has("beard", "beard", "hair")),
    ("hat", Is::Has("hat", "fedora", "hatc")), ("cowboy hat", Is::Has("hat", "cowboy", "hatc")), ("stetson", Is::Has("hat", "cowboy", "hatc")), ("fedora", Is::Has("hat", "fedora", "hatc")), ("cap", Is::Has("hat", "cap", "hatc")), ("baseball cap", Is::Has("hat", "cap", "hatc")), ("ball cap", Is::Has("hat", "cap", "hatc")), ("beanie", Is::Has("hat", "beanie", "hatc")), ("woolly hat", Is::Has("hat", "beanie", "hatc")), ("beret", Is::Has("hat", "beret", "hatc")), ("top hat", Is::Has("hat", "top", "hatc")), ("bowler", Is::Has("hat", "bowler", "hatc")), ("bowler hat", Is::Has("hat", "bowler", "hatc")),
    ("crown", Is::Has("hat", "crown", "hatc")), ("tiara", Is::Has("hat", "tiara", "hatc")), ("wizard hat", Is::Has("hat", "wizard", "hatc")), ("witch hat", Is::Has("hat", "wizard", "hatc")), ("witchs hat", Is::Has("hat", "wizard", "hatc")), ("helmet", Is::Has("hat", "helmet", "hatc")), ("viking helmet", Is::Has("hat", "horned", "hatc")), ("horned helmet", Is::Has("hat", "horned", "hatc")), ("space helmet", Is::Has("hat", "bubble", "hatc")), ("hard hat", Is::Has("hat", "hard", "hatc")), ("straw hat", Is::Has("hat", "straw", "hatc")), ("sun hat", Is::Has("hat", "straw", "hatc")), ("hood", Is::Has("hat", "hood", "hatc")), ("headband", Is::Has("hat", "headband", "hatc")), ("sweatband", Is::Has("hat", "headband", "hatc")),
    ("santa hat", Is::Has("hat", "santa", "hatc")), ("christmas hat", Is::Has("hat", "santa", "hatc")), ("pirate hat", Is::Has("hat", "pirate", "hatc")), ("chef hat", Is::Has("hat", "toque", "hatc")), ("chefs hat", Is::Has("hat", "toque", "hatc")), ("police hat", Is::Has("hat", "police", "hatc")), ("cat ears", Is::Has("hat", "cat", "hatc")), ("bunny ears", Is::Has("hat", "bunny", "hatc")), ("rabbit ears", Is::Has("hat", "bunny", "hatc")), ("halo", Is::Has("hat", "halo", "hatc")), ("horns", Is::Has("hat", "horns", "hatc")), ("devil horns", Is::Has("hat", "horns", "hatc")), ("antenna", Is::Has("hat", "antenna", "hatc")), ("antennae", Is::Has("hat", "antenna", "hatc")),
    ("shirt", Is::Has("wear", "shirt", "top")), ("t shirt", Is::Has("wear", "shirt", "top")), ("tshirt", Is::Has("wear", "shirt", "top")), ("tee", Is::Has("wear", "shirt", "top")), ("blouse", Is::Has("wear", "long", "top")), ("sweater", Is::Has("wear", "long", "top")), ("jumper", Is::Has("wear", "long", "top")), ("long sleeve shirt", Is::Has("wear", "long", "top")), ("plaid shirt", Is::Has("wear", "plaid", "top")), ("plaid", Is::Has("wear", "plaid", "top")), ("flannel", Is::Has("wear", "plaid", "top")), ("flannel shirt", Is::Has("wear", "plaid", "top")), ("checked shirt", Is::Has("wear", "plaid", "top")), ("striped shirt", Is::Has("wear", "stripes", "top")), ("stripy shirt", Is::Has("wear", "stripes", "top")), ("stripes", Is::Has("wear", "stripes", "top")),
    ("tank top", Is::Has("wear", "tank", "top")), ("overalls", Is::Has("wear", "overalls", "legs")), ("dungarees", Is::Has("wear", "overalls", "legs")), ("suit", Is::Has("wear", "suit", "top")), ("tuxedo", Is::Has("wear", "suit", "top")), ("tux", Is::Has("wear", "suit", "top")), ("vest", Is::Has("wear", "vest", "trim")), ("waistcoat", Is::Has("wear", "vest", "trim")), ("robe", Is::Has("wear", "robe", "top")), ("robes", Is::Has("wear", "robe", "top")), ("dress", Is::Has("wear", "dress", "top")), ("gown", Is::Has("wear", "dress", "top")), ("armour", Is::Has("wear", "armour", "top")), ("armor", Is::Has("wear", "armour", "top")), ("suit of armour", Is::Has("wear", "armour", "top")), ("suit of armor", Is::Has("wear", "armour", "top")), ("hoodie", Is::Has("wear", "hoodie", "top")), ("sweatshirt", Is::Has("wear", "hoodie", "top")), ("coat", Is::Has("wear", "coat", "top")), ("trench coat", Is::Has("wear", "coat", "top")), ("lab coat", Is::Has("wear", "coat", "top")), ("jacket", Is::Has("wear", "coat", "top")), ("leather jacket", Is::Has("wear", "coat", "top")), ("uniform", Is::Has("wear", "uniform", "top")),
    ("pants", Is::Has("bottoms", "trousers", "legs")), ("trousers", Is::Has("bottoms", "trousers", "legs")), ("jeans", Is::Has("bottoms", "trousers", "legs")), ("shorts", Is::Has("bottoms", "shorts", "legs")), ("skirt", Is::Has("bottoms", "skirt", "legs")), ("kilt", Is::Has("bottoms", "skirt", "legs")),
    ("glasses", Is::Has("face", "glasses", "facec")), ("spectacles", Is::Has("face", "glasses", "facec")), ("sunglasses", Is::Has("face", "sunglasses", "facec")), ("shades", Is::Has("face", "sunglasses", "facec")), ("eyepatch", Is::Has("face", "eyepatch", "facec")), ("eye patch", Is::Has("face", "eyepatch", "facec")), ("mask", Is::Has("face", "mask", "facec")), ("clown nose", Is::Has("face", "nose", "")), ("red nose", Is::Has("face", "nose", "")),
    ("cape", Is::Part("cape")), ("cloak", Is::Part("cape")), ("scarf", Is::Has(NECK, "scarf", "neckc")), ("bandana", Is::Has(NECK, "bandana", "neckc")), ("tie", Is::Has(NECK, "tie", "neckc")), ("necktie", Is::Has(NECK, "tie", "neckc")), ("bow tie", Is::Has(NECK, "bowtie", "neckc")), ("bowtie", Is::Has(NECK, "bowtie", "neckc")),
];

/// The words of a line, with what ends one thing asked for and starts the next standing by itself.
fn words(said: &str) -> Vec<String> {
    let spaced: String = said
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| match c {
            ',' | ';' | '.' | '&' => " and ".to_string(),
            c if c.is_alphanumeric() || c == '#' => c.to_lowercase().to_string(),
            _ => " ".to_string(),
        })
        .collect();
    spaced.split_whitespace().map(str::to_string).collect()
}

/// What a line says about looks, in order, each with the words it was said in.
fn read(said: &str) -> Vec<(Is, String)> {
    let line = words(said);
    let mut out: Vec<(Is, String)> = Vec::new();
    let mut i = 0;
    while i < line.len() {
        if let Some(c) = from_hex(&line[i]) {
            out.push((Is::Color([c[0], c[1], c[2]]), line[i].clone()));
            i += 1;
            continue;
        }
        // (The most words that mean something: "cowboy hat" before "cowboy".)
        let found = (1..=4.min(line.len() - i)).rev().find_map(|n| {
            let phrase = line[i..i + n].join(" ");
            let is = COLORS.iter().find(|c| c.0 == phrase).map(|c| Is::Color(c.1))
                .or_else(|| THINGS.iter().find(|t| t.0 == phrase).map(|t| t.1))
                .or_else(|| OUTFITS.iter().find(|o| o.0 == phrase || o.1.contains(&phrase.as_str())).map(|o| Is::Outfit(o.0)))?;
            Some((is, phrase, n))
        });
        match found {
            Some((is, phrase, n)) => {
                out.push((is, phrase));
                i += n;
            }
            None => i += 1,
        }
    }
    // ("Take your hat off")
    if line.last().is_some_and(|w| w == "off") && line.iter().any(|w| w == "take") {
        out.insert(0, (Is::No, "off".into()));
    }
    out
}

/// A color that's been asked for, by name.
type Dye = ([u8; 3], String);

fn shaded(c: [u8; 3], k: f32) -> [u8; 3] {
    c.map(|v| if k < 0.0 { (v as f32 * (1.0 + k)) as u8 } else { (v as f32 + (255.0 - v as f32) * k) as u8 })
}

/// How somebody's look comes out of being asked to change it, and what's to be said about it ("a red
/// shirt", "a cowboy").
pub fn changed(said: &str, look: &Look) -> Option<(Look, Vec<String>)> {
    let all = read(said);
    let mut new = look.clone();
    let mut told: Vec<String> = Vec::new();
    // (Skin's only their skin if there's nothing else it could be about: "change your skin to a cowboy".)
    let others = all.iter().any(|(is, _)| matches!(is, Is::Has(..) | Is::Outfit(_)) || matches!(is, Is::Part(p) if *p != "skin"));
    if let Some((Is::Outfit(name), said)) = all.iter().find(|a| matches!(a.0, Is::Outfit(_))) {
        let parts = OUTFITS.iter().find(|o| o.0 == *name)?.2;
        new.parts.retain(|k, _| !CLOTHES.contains(&k.as_str()) && !parts.contains(&format!("{k}=")));
        new.outfit = Some(name.to_string());
        new.drawn = None;
        told.push(with_article(said));
    }
    let mut last: Option<(Is, String)> = None;
    let mut no = false;
    for ask in all.split(|a| a.0 == Is::And) {
        let hair = |last: &Option<(Is, String)>| ask.iter().any(|a| a.0 == Is::Part("hair")) || !ask.iter().any(|a| matches!(a.0, Is::Part(_) | Is::Has(..))) && matches!(last, Some((Is::Part("hair"), _)));
        let about_hair = hair(&last);
        no = ask.iter().any(|a| a.0 == Is::No) || no && !ask.iter().any(|a| matches!(a.0, Is::Color(_)));
        // The colors, each with where it was said, and lighter or darker if it was.
        let mut dyes: Vec<(usize, Dye)> = Vec::new();
        for (i, (is, name)) in ask.iter().enumerate() {
            if let Is::Color(c) = is {
                let shade = i.checked_sub(1).and_then(|j| match &ask[j] {
                    (Is::Shade(k), w) => Some((*k, w)),
                    _ => None,
                });
                dyes.push((i, shade.map_or((*c, name.clone()), |(k, w)| (shaded(*c, k), format!("{w} {name}")))));
            }
        }
        let mut things: Vec<(usize, Is, String)> = ask.iter().enumerate().filter(|(_, a)| matches!(a.0, Is::Part(_) | Is::Has(..))).map(|(i, a)| (i, a.0, a.1.clone())).collect();
        if others {
            things.retain(|t| t.1 != Is::Part("skin"));
        }
        // ("Shave your beard off", and not just "shave".)
        if things.len() > 1 && things.iter().any(|t| t.2 == "shave") {
            things.retain(|t| t.2 != "shave");
            no = true;
        }
        // ("Make your hair long and pink": it's still the hair.)
        if things.is_empty() && !dyes.is_empty() {
            things.extend(last.clone().filter(|_| !ask.iter().any(|a| matches!(a.0, Is::Outfit(_)))).map(|(is, w)| (0, is, w)));
        }
        for n in 0..things.len() {
            let (at, is, word) = things[n].clone();
            let from = if n == 0 { 0 } else { things[n - 1].0 };
            // "A red shirt", or else "the shirt red".
            let dye = dyes.iter().rev().find(|d| d.0 < at && d.0 >= from).or_else(|| dyes.iter().find(|d| d.0 >= at && things.get(n + 1).map_or(true, |t| d.0 < t.0) || things.len() == 1)).map(|d| d.1.clone());
            let style = ask.iter().filter_map(|a| if let Is::Style(s) = a.0 { Some((s, a.1.clone())) } else { None }).next().filter(|_| about_hair);
            last = Some((is, word.clone()));
            match is {
                Is::Part("skin") => {
                    // (Skin has colors of its own: "dark", "tan".)
                    let line = format!(" {} ", ask.iter().map(|a| a.1.as_str()).collect::<Vec<_>>().join(" "));
                    let own = SKINS.iter().filter(|s| line.contains(&format!(" {} ", s.0))).max_by_key(|s| s.0.len());
                    let plain = dye.as_ref().map_or(true, |d| d.1 == own.map_or("", |o| o.0) || own.is_some_and(|o| o.0.ends_with(&d.1)));
                    let Some((c, name)) = own.filter(|_| plain).map(|o| (o.1, o.0.to_string())).or(dye) else { continue };
                    new.parts.insert("skin".into(), hex(c));
                    told.push(format!("{name} skin"));
                }
                Is::Part("hair") if no => {
                    new.parts.insert("style".into(), "bald".into());
                    told.push("no hair".into());
                }
                Is::Part("cape") if no => {
                    new.parts.insert("cape".into(), "none".into());
                    told.push("no cape".into());
                }
                Is::Part(_) if no => continue,
                Is::Part(part) => {
                    let mut called = Vec::new();
                    if let Some((s, w)) = style.filter(|_| part == "hair") {
                        new.parts.insert("style".into(), s.into());
                        called.push(w);
                    }
                    if let Some((c, name)) = dye.or_else(|| (part == "cape").then(|| ([196, 40, 52], "red".to_string()))) {
                        new.parts.insert(part.into(), hex(c));
                        called.push(name);
                    }
                    if called.is_empty() {
                        continue;
                    }
                    let what = format!("{} {}", called.join(" "), if part == "hair" { "hair" } else { &word });
                    told.push(if part == "cape" { with_article(&what) } else { what });
                }
                Is::Has(part, _, _) if no => {
                    let none = match part {
                        "beard" | "hat" | "face" | NECK => "none",
                        // (They keep something on.)
                        "wear" => "shirt",
                        "style" => "short",
                        _ => continue,
                    };
                    new.parts.insert(part.into(), none.into());
                    told.push(format!("no {word}"));
                }
                Is::Has(part, value, dyed) => {
                    let was = new.part(part).map(str::to_string);
                    // ("Make your shirt red" is about the one they have on, whatever that is.)
                    let same = word == "shirt" && was.as_deref().is_some_and(|w| ["shirt", "plaid", "stripes", "long"].contains(&w)) || word == "hat" && was.as_deref().is_some_and(|w| w != "none") || word == "helmet" && was.as_deref().is_some_and(|w| ["helmet", "horned", "bubble", "hard"].contains(&w));
                    if !same {
                        new.parts.insert(part.into(), value.into());
                        if part == "wear" && was.as_deref() != Some(value) {
                            // (What went with what they had on goes with it.)
                            new.parts.remove("trim");
                            if let Some(c) = of_itself(value, &word) {
                                new.parts.insert("trim".into(), c.1.into());
                                if dye.is_none() {
                                    new.parts.insert("top".into(), c.0.into());
                                }
                            }
                        }
                        if part == "hat" && dye.is_none() {
                            new.parts.insert("hatc".into(), hat_color(value).into());
                        }
                    }
                    if let Some((c, _)) = dye.as_ref().filter(|_| !dyed.is_empty()) {
                        new.parts.insert(dyed.into(), hex(*c));
                    }
                    let called = dye.map_or(word.clone(), |(_, name)| format!("{name} {word}"));
                    if !told.contains(&called) {
                        told.push(if value == "none" { "no beard".to_string() } else if part == "style" && value == "bald" { "no hair".to_string() } else { with_article(&called) });
                    }
                }
                _ => {}
            }
        }
        // ("Go blonde", "be a redhead")
        if things.is_empty() && !dyes.is_empty() && ask.iter().any(|a| ["blonde", "blond", "ginger", "redhead", "brunette", "auburn"].contains(&a.1.as_str())) {
            let (c, name) = &dyes[0].1;
            new.parts.insert("hair".into(), hex(*c));
            told.push(format!("{} hair", if name == "redhead" { "red" } else { name }));
        }
    }
    if told.is_empty() {
        return None;
    }
    new.drawn = None;
    Some((new, told))
}

/// The colors some clothes are if nobody says: themselves, and their trimmings.
fn of_itself(wear: &str, word: &str) -> Option<(&'static str, &'static str)> {
    Some(match (wear, word) {
        ("suit", _) => ("#343c50", "#b83440"),
        ("armour", _) => ("#aab4c4", "#c03c40"),
        ("coat", "lab coat") => ("#f4f6f8", "#78b4cc"),
        ("coat", "leather jacket") => ("#2c2a30", "#e8e4e0"),
        ("coat", _) => ("#8c6c48", "#f0ece4"),
        ("robe", _) => ("#5044b4", "#f0c850"),
        ("dress", _) => ("#d85080", "#fce4f0"),
        ("plaid", _) => ("#c03c34", "#3a2422"),
        ("vest", _) => ("#e8dcc4", "#5e4632"),
        ("uniform", _) => ("#34508c", "#f0cc50"),
        _ => return None,
    })
}

fn hat_color(hat: &str) -> &'static str {
    match hat {
        "crown" | "tiara" | "halo" => "#f4c840",
        "straw" => "#e2c470",
        "santa" => "#d42c34",
        "toque" | "bunny" | "bubble" => "#f4f4f0",
        "helmet" | "horned" => "#b8c2d0",
        "wizard" => "#4438a0",
        "pirate" | "top" | "bowler" => "#2a2630",
        "police" => "#243058",
        "hard" => "#f4c030",
        "cap" | "beanie" | "beret" | "headband" => "#c83c40",
        "horns" => "#7c2028",
        "cat" => "#e8a050",
        _ => "#8a5a33",
    }
}

fn with_article(what: &str) -> String {
    // ("Some" of it, or a name.)
    let bare = ["armour", "armor", "police", "army", "facial hair", "plaid", "santa", "santa claus", "dracula", "father christmas", "saint nick"];
    let last = what.rsplit(' ').next().unwrap_or(what);
    if bare.contains(&what) || ["armour", "armor", "hair"].contains(&last) || last.ends_with('s') && !last.ends_with("ss") {
        return what.to_string();
    }
    let an = what.starts_with(['a', 'e', 'i', 'o', 'u']) && !what.starts_with("uni");
    format!("{} {what}", if an { "an" } else { "a" })
}

/// What a line typed to a character has to do with how they look.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// Change it, the way this says.
    Change(String),
    /// Back to how they looked to begin with.
    Reset,
    /// Anything, so long as it's different.
    Random,
    /// What can they look like?
    List,
}

/// Makes out whether a line's about how they look: only if it says so, or if it's about something
/// that's theirs to change by looks alone (Harry's armour is another matter: that's bought).
pub fn hear(said: &str) -> Option<Heard> {
    let line = format!(" {} ", super::bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    let count = line.split_whitespace().count();
    if count > 40 || has(&["dont", "do not", "never", "stop", "how do i", "how do you", "why"]) {
        return None;
    }
    if has(&["buy", "sell", "order", "auction", "bid", "store", "stash", "locker", "chest", "safe", "pay", "tell", "say", "quest", "build", "craft"]) {
        return None;
    }
    let about = has(&["skin", "skins", "outfit", "outfits", "costume", "costumes", "your look", "new look", "your looks", "your appearance", "appearance", "your clothes", "change clothes", "new clothes", "dress up", "avatar", "disguise", "disguise yourself", "hairstyle", "haircut", "hairdo", "makeover"]);
    if has(&["what", "which", "list", "show me"]) && (has(&["skins", "outfits", "costumes"]) || about && has(&["can you", "are there", "do you have", "could you"]) || has(&["what can you look like", "who can you look like", "what can you wear"])) {
        return Some(Heard::List);
    }
    if has(&["what", "which", "where", "who"]) {
        return None;
    }
    if about && has(&["random", "surprise me", "anything", "whatever", "different"]) && read(said).iter().all(|a| !matches!(a.0, Is::Outfit(_) | Is::Has(..))) {
        return Some(Heard::Random);
    }
    if has(&["change back", "back to normal", "look normal", "yourself again", "your old self", "your normal self", "how you looked", "way you looked", "old look", "old skin", "original skin", "normal skin", "default skin", "original look", "normal look", "default look", "reset your skin", "reset your look", "normal clothes", "old clothes", "original clothes", "regular clothes"])
        || about && has(&["reset", "default", "original", "undo"])
    {
        return Some(Heard::Reset);
    }
    let all = read(said);
    let part = all.iter().any(|a| matches!(a.0, Is::Part(_) | Is::Has(..)));
    let outfit = all.iter().any(|a| matches!(a.0, Is::Outfit(_)));
    let change = || Some(Heard::Change(said.trim().chars().take(240).collect()));
    if about {
        return change();
    }
    // (Somebody else's, or something else's, looks aren't theirs to change.)
    if has(&["house", "wall", "walls", "roof", "car", "truck", "pet", "dog", "sofa", "room", "door", "bones", "collar"]) {
        return None;
    }
    if outfit && (has(&["become", "turn into", "turn yourself into", "transform into", "transform", "look like", "dress as", "dress like", "dressed as", "dress up as", "dress yourself as", "change into", "change yourself into", "make yourself", "make yourself into", "make you", "be a", "be an", "be santa"]) || line.starts_with(" be ")) {
        return change();
    }
    if !part && !(has(&["go", "become", "be a"]) && has(&["blonde", "blond", "ginger", "redhead", "brunette"])) {
        return None;
    }
    // (What Harry sells is put on and taken off as he sold it.)
    let his = |a: &(Is, String)| ["helmet", "armour", "armor", "suit of armour", "suit of armor", "vest"].contains(&a.1.as_str());
    let dyed = all.iter().any(|a| matches!(a.0, Is::Color(_)));
    if super::gun_shop::asks_for(said) && !dyed && all.iter().filter(|a| matches!(a.0, Is::Part(_) | Is::Has(..))).all(his) {
        return None;
    }
    let on = has(&["wear", "put on", "take off", "remove", "lose", "ditch", "get rid of", "grow", "shave", "dye", "color", "colour", "cut", "trim", "go", "become", "add"]) || has(&["put", "take"]) && has(&["on", "off"]);
    let yours = has(&["you", "your", "yourself", "youre", "yours", "his", "her", "their", "him", "them", "me", "my"]);
    let to = has(&["make", "change", "turn", "give", "want", "have", "get", "switch", "need", "paint", "swap", "set"]);
    (on || to && yours).then(change).flatten()
}

/// Something of everything, for somebody who'll take what comes.
pub fn any_look(look: &Look, seed: u64) -> (Look, String) {
    let n = OUTFITS.len();
    let mut i = (seed ^ (seed >> 17)) as usize % n;
    if look.outfit.as_deref() == Some(OUTFITS[i].0) {
        i = (i + 1) % n;
    }
    let new = Look { outfit: Some(OUTFITS[i].0.to_string()), parts: BTreeMap::new(), drawn: None, base: look.base };
    (new, with_article(OUTFITS[i].0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::validate_avatar_art;

    fn say(said: &str, look: &Look) -> (Look, Vec<String>) {
        assert!(matches!(hear(said), Some(Heard::Change(_))), "not heard: {said}");
        changed(said, look).unwrap_or_else(|| panic!("not understood: {said}"))
    }

    fn part(l: &Look, k: &str) -> String {
        l.part(k).unwrap_or("").to_string()
    }

    #[test]
    fn a_name_always_has_the_same_everyday_look() {
        assert_eq!(preset_of("Rowan"), 2, "blonde, in an orange shirt, as their picture has them");
        assert_eq!(preset_of("rowan "), preset_of("Rowan"));
        let mut seen = [0; PRESETS];
        for n in ["Ada", "Bo", "Cass", "Dov", "Edie", "Finn", "Gus", "Hana", "Ivo", "Jude", "Kit", "Lena", "Moss", "Nell", "Otto", "Pip", "Quin", "Rue", "Sol", "Tess", "Uma", "Vic", "Wren", "Xan", "Yara", "Zed"] {
            seen[preset_of(n)] += 1;
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    }

    #[test]
    fn everything_there_is_to_wear_can_be_drawn() {
        let mut looks: Vec<Look> = OUTFITS.iter().map(|o| Look { outfit: Some(o.0.into()), ..Look::of("Rowan") }).collect();
        for (_, is) in THINGS {
            if let Is::Has(k, v, _) = is {
                looks.push(Look { parts: [(k.to_string(), v.to_string())].into(), ..Look::of("Ada") });
            }
        }
        for race in [Race::Human, Race::Elf, Race::Orc, Race::Dwarf] {
            for l in &looks {
                let d = picture(race, l);
                validate_avatar_art(&d.art, &d.frames, d.fps).unwrap_or_else(|e| panic!("{race:?} {l:?}: {e}"));
            }
        }
        // And every word in an outfit is one that's drawn.
        for (name, _, parts) in OUTFITS {
            for p in parts.split_whitespace() {
                let (k, v) = p.split_once('=').unwrap();
                assert!(KEYS.contains(&k) || k == "badge", "{name}: {k}");
                assert!(!v.starts_with('#') || from_hex(v).is_some(), "{name}: {v}");
            }
        }
    }

    #[test]
    fn saying_it_changes_it() {
        let plain = Look::of("Rowan");
        let (l, told) = say("make your shirt red", &plain);
        assert_eq!((part(&l, "top"), told), (hex([214, 48, 52]), vec!["a red shirt".to_string()]));
        let (l, _) = say("dye your hair pink and give yourself a green cowboy hat", &l);
        assert_eq!((part(&l, "hair"), part(&l, "hat"), part(&l, "hatc"), part(&l, "top")), (hex([244, 128, 180]), "cowboy".into(), hex([64, 160, 76]), hex([214, 48, 52])));
        let (l, told) = say("take off the hat", &l);
        assert_eq!((part(&l, "hat"), told), ("none".into(), vec!["no hat".to_string()]));
        let (l, told) = say("change your skin to a pirate", &l);
        assert_eq!((l.outfit.as_deref(), part(&l, "hat"), part(&l, "hair"), told), (Some("pirate"), "pirate".into(), hex([244, 128, 180]), vec!["a pirate".to_string()]));
        assert!(!l.parts.contains_key("skin"));
        let (l, _) = say("make your hair long and purple", &l);
        assert_eq!((part(&l, "style"), part(&l, "hair")), ("long".into(), hex([138, 68, 190])));
        let (l, _) = say("change your skin to a zombie", &l);
        assert_eq!(part(&l, "skin"), "#8cb070");
        assert_eq!(part(&say("become a cowboy", &l).0, "skin"), "", "and not a zombie any more");
        assert_eq!(part(&say("change your skin color to blue", &plain).0, "skin"), hex([56, 108, 212]));
        assert_eq!(part(&say("make your skin dark brown", &plain).0, "skin"), hex([104, 68, 48]));
        assert_eq!(part(&say("give yourself tan skin", &plain).0, "skin"), hex([214, 166, 122]));
        let (l, told) = say("wear a black suit with sunglasses and a red tie", &plain);
        assert_eq!((part(&l, "wear"), part(&l, "top"), part(&l, "face"), part(&l, NECK), part(&l, "neckc")), ("suit".into(), hex([40, 38, 46]), "sunglasses".into(), "tie".into(), hex([214, 48, 52])), "{told:?}");
        let (l, told) = say("Give yourself long black hair, a blue dress, and white boots", &plain);
        assert_eq!((part(&l, "style"), part(&l, "hair"), part(&l, "wear"), part(&l, "top"), part(&l, "shoes")), ("long".into(), hex([40, 38, 46]), "dress".into(), hex([56, 108, 212]), hex([246, 246, 244])), "{told:?}");
        assert_eq!(told, ["long black hair", "a blue dress", "white boots"]);
        assert_eq!(part(&say("grow a beard", &plain).0, "beard"), "beard");
        assert_eq!(part(&say("change the color of your shirt to green", &plain).0, "top"), hex([64, 160, 76]));
        assert_eq!(part(&say("shave your beard off", &plain).0, "beard"), "none");
        assert_eq!(say("shave", &plain).1, ["no beard"]);
        assert_eq!(say("shave your head", &plain).1, ["no hair"]);
        assert_eq!(part(&say("make yourself a knight with a purple cape", &plain).0, "cape"), hex([138, 68, 190]));
        assert_eq!(part(&say("change your skin so you have light blue pants", &plain).0, "legs"), hex(shaded([56, 108, 212], 0.4)));
        // What's drawn by hand goes when it's told to be something else.
        let drawn = Look { drawn: Some(Drawn { art: "x".into(), frames: vec![], fps: 0 }), ..plain.clone() };
        assert!(say("be a wizard", &drawn).0.drawn.is_none());
        assert!(changed("change your skin to a dragon", &plain).is_none());
        // Whatever's drawn of it is different.
        assert_ne!(picture(Race::Human, &say("make your shirt red", &plain).0), picture(Race::Human, &plain));
    }

    #[test]
    fn only_what_is_about_looks_is_heard() {
        for (said, want) in [
            ("change back to normal", Heard::Reset),
            ("go back to your old skin", Heard::Reset),
            ("give yourself a random skin", Heard::Random),
            ("what skins are there?", Heard::List),
            ("what can you look like", Heard::List),
        ] {
            assert_eq!(hear(said), Some(want), "{said}");
        }
        for said in ["change your skin", "change your skin to a dragon", "change your outfit", "put on sunglasses", "wear a cowboy hat", "make yourself look like a wizard", "turn into a zombie", "go blonde", "get a haircut", "I want you to have green hair", "make your eyes blue"] {
            assert!(matches!(hear(said), Some(Heard::Change(_))), "{said}");
        }
        for said in [
            "go to the bar", "talk to Larry", "look for the dog", "look at the menu", "have a beer", "be careful", "make me a coffee", "get in the red car", "go to the ski resort", "buy a fox called Maple", "find Sheriff", "talk to the chef", "sit on the green sofa",
            "put on the helmet", "wear your armour", "take off your armour", "equip the shield", "paint the house red", "put the hat in the chest", "sell your coat", "what are you wearing", "pick up the collar", "buy some black coffee", "take the bones back to Robert", "bet 5 coins on red", "go skiing", "follow the tracks",
            "put 20 coins in the bank", "turn around", "walk to the ghost town", "go to the witch house", "say you like my hair", "lie down", "go to sleep", "change direction",
        ] {
            assert_eq!(hear(said), None, "{said}");
        }
    }

    /// Every outfit side by side, to `$ART_OUT/looks.ppm`.
    #[test]
    #[ignore]
    fn preview_looks() {
        let dir = std::env::var("ART_OUT").unwrap_or_else(|_| ".".into());
        let mut all: Vec<Pic> = (0..PRESETS).map(|b| draw(Race::Human, &Look { base: b, ..Look::of("") }, Step::Stand)).collect();
        for r in [Race::Elf, Race::Orc, Race::Dwarf] {
            all.push(draw(r, &Look::of("Ada"), Step::Stand));
        }
        for (i, o) in OUTFITS.iter().enumerate() {
            all.push(draw(Race::Human, &Look { base: i % PRESETS, outfit: Some(o.0.into()), ..Look::of("") }, if i % 3 == 1 { Step::Left } else { Step::Stand }));
        }
        for s in ["short", "neat", "swept", "wavy", "long", "curly", "afro", "ponytail", "pigtails", "braids", "bun", "mohawk", "spiky", "bald", "cropped"] {
            all.push(draw(Race::Human, &Look { base: 3, parts: [("style".into(), s.into())].into(), ..Look::of("") }, Step::Stand));
        }
        for h in ["fedora", "cap", "beanie", "beret", "top", "bowler", "headband", "horns"] {
            all.push(draw(Race::Human, &Look { base: 1, parts: [("hat".into(), h.into()), ("hatc".into(), hat_color(h).into())].into(), ..Look::of("") }, Step::Stand));
        }
        for said in ["wear glasses and a green hoodie", "wear a yellow scarf and a blue sweater", "grow a goatee and wear a bow tie", "wear a skirt and a striped shirt", "wear overalls", "make your hair long and purple"] {
            all.push(draw(Race::Human, &changed(said, &Look { base: 5, ..Look::of("") }).unwrap().0, Step::Stand));
        }
        let (s, cols) = (4usize, 15usize);
        let (cw, ch) = (art::W as usize * s, art::H as usize * s);
        let (iw, ih) = (cols * cw, all.len().div_ceil(cols) * ch);
        let mut img = vec![[118u8, 160, 92]; iw * ih];
        for (i, p) in all.iter().enumerate() {
            let (ox, oy) = (i % cols * cw, i / cols * ch);
            for y in 0..ch {
                for x in 0..cw {
                    let c = p.px[(y / s) * art::W as usize + x / s];
                    if c[3] > 0 {
                        img[(oy + y) * iw + ox + x] = [c[0], c[1], c[2]];
                    }
                }
            }
        }
        std::fs::write(format!("{dir}/looks.ppm"), [format!("P6\n{iw} {ih}\n255\n").into_bytes(), img.concat()].concat()).unwrap();
    }
}
