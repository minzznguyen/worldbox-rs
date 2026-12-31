//! The Loggers Bar: Larry stands behind the counter and sells drinks for coins, there are stools
//! to sit on, and drinking has its effects. Three drinks and you're tipsy drunk, six and you're
//! drunk, and the ninth puts you on the floor for a town day. Drinks can be had at the bar or
//! taken away and drunk anywhere.
//!
//! What's been drunk is kept on the [`Unit`] (so it's saved with the world and everyone watching
//! sees it); the coins are the caller's business (the server keeps them on the character's
//! sheet): [`order`] is told how many the customer has and says what it came to.

use std::sync::OnceLock;

use super::{health, seats, Canvas};
use crate::daytime;
use crate::world::{ItemRarity, Unit, World};

/// The bar's name in the town plan.
pub const BAR: &str = "Loggers Bar";
/// Who keeps it.
pub const KEEPER: &str = "Larry";

/// Drinks it takes to be tipsy drunk, and to be drunk; past `LIMIT` you pass out.
pub const TIPSY: u8 = 3;
pub const DRUNK: u8 = 6;
pub const LIMIT: u8 = 8;
/// How long passing out lasts, in real seconds: a town day.
pub const OUT_SECS: i64 = 1440 * daytime::MS_PER_MINUTE / 1000;
/// With nothing more to drink, one drink wears off this often (four town hours).
pub const WEARS_OFF_SECS: i64 = 240 * daytime::MS_PER_MINUTE / 1000;
/// The most of one drink sold in one go, and the most of one that can be carried.
pub const MAX_BOUGHT: u16 = 12;
const MAX_CARRIED: u16 = 64;

/// The inside is 80 x 50 tiles; these are the stools along the counter, left to right.
pub(super) const ROOM: (f32, f32) = (80.0, 50.0);
pub const STOOLS: [(usize, usize); 6] = [(7, 12), (11, 12), (15, 12), (19, 12), (23, 12), (27, 12)];

/// The floor behind the counter, in tiles, from the bottle shelf to the counter: Larry's never
/// anywhere else.
const BEHIND: (f32, f32, f32, f32) = (5.6, 5.6, 28.4, 8.92);
/// Right up against the counter, which hides his legs, and at the shelf behind him.
pub(super) const AT_COUNTER: f32 = 8.9;
const AT_SHELF: f32 = 5.7;
/// How far he walks a tick, in tiles: an amble, and a bit quicker with somebody waiting.
const AMBLE: f32 = 0.2;
const SERVING: f32 = 0.34;
/// Anything in the bar nearer the back wall than this (as a room position) is behind the counter.
pub const COUNTER_BACK: f32 = 9.1 / ROOM.1;

/// The menu board standing on the counter, in pixels of the room's picture: left, top, width and
/// height.
pub const MENU_BOARD: (isize, isize, isize, isize) = (320, 120, 48, 31);

/// Whether this room position is on the menu board (give or take a fingertip).
pub fn on_menu_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * 1280.0, room_y * 800.0);
    let (x, y, w, h) = (MENU_BOARD.0 as f32, MENU_BOARD.1 as f32, MENU_BOARD.2 as f32, MENU_BOARD.3 as f32);
    px >= x - 5.0 && px <= x + w + 5.0 && py >= y - 5.0 && py <= y + h + 5.0
}

/// The middle of the counter, as a room position: where to look to see the bar.
pub const COUNTER: (f32, f32) = (17.0 / ROOM.0, 10.5 / ROOM.1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Glass {
    Mug,
    Pint,
    Wine,
    Flute,
    Tumbler,
    Martini,
    Tall,
    Jug,
}

#[derive(Debug, Clone, Copy)]
pub struct Drink {
    pub name: &'static str,
    /// The part of the menu it's under.
    pub kind: &'static str,
    /// In coins.
    pub price: i64,
    pub note: &'static str,
    glass: Glass,
    color: &'static str,
    light: &'static str,
    garnish: &'static str,
}

const fn drink(
    kind: &'static str,
    name: &'static str,
    price: i64,
    note: &'static str,
    glass: Glass,
    colors: [&'static str; 3],
) -> Drink {
    Drink { name, kind, price, note, glass, color: colors[0], light: colors[1], garnish: colors[2] }
}

use Glass::*;

pub const MENU: [Drink; 28] = [
    drink("On tap", "Loggers Lager", 3, "Cold, plain and gone before you know it.", Mug, ["#e0a02c", "#f7c950", "#f7c950"]),
    drink("On tap", "Cattle Ranch Cream Ale", 4, "Smooth as a Sunday on the ranch.", Mug, ["#e6b85a", "#f8dc8e", "#f8dc8e"]),
    drink("On tap", "Hop Fields Pale", 4, "Hops from just up the road.", Mug, ["#d08a2a", "#f0b34a", "#f0b34a"]),
    drink("On tap", "Redwood Red Ale", 4, "Malty, and as red as the trees.", Mug, ["#a63f22", "#cf6436", "#cf6436"]),
    drink("On tap", "Foghorn IPA", 5, "Bitter enough to wake a lighthouse.", Mug, ["#c9761c", "#eda23a", "#eda23a"]),
    drink("On tap", "Quarry Stout", 5, "Black as the bottom of the quarry.", Mug, ["#2c1a16", "#4a2e24", "#4a2e24"]),
    drink("Cider and mead", "Orchard Hard Cider", 4, "Last autumn's apples, still arguing.", Pint, ["#d99a2e", "#f5c557", "#c8372f"]),
    drink("Cider and mead", "Deer Creek Pear Cider", 5, "Light, sharp, and sneaky.", Pint, ["#c9c65a", "#e9e98e", "#8fae3c"]),
    drink("Cider and mead", "Beekeeper's Mead", 6, "Honey wine. The bees weren't asked.", Pint, ["#e0951c", "#ffc83d", "#ffe28a"]),
    drink("Wine", "Coastline Blush", 6, "Pink as the sky over the water.", Wine, ["#e2788a", "#f6a9b0", "#f6a9b0"]),
    drink("Wine", "Willow Marsh White", 6, "Crisp, with a hint of heron.", Wine, ["#e3d27a", "#f7eda8", "#f7eda8"]),
    drink("Wine", "River Bend Red", 7, "The casino's favourite. Big and bold.", Wine, ["#7c1a33", "#a8304a", "#a8304a"]),
    drink("Wine", "Town Hall Bubbly", 12, "For weddings, elections and Tuesdays.", Flute, ["#eed27e", "#fff2bd", "#fff2bd"]),
    drink("Spirits", "Cold Crown Vodka", 6, "Filtered through a ski mountain.", Tumbler, ["#b9dbe8", "#e4f6fc", "#ffffff"]),
    drink("Spirits", "Juniper Gin", 7, "Tastes like a walk in the pines.", Tumbler, ["#a9d3bf", "#d8f2e3", "#4d9a5b"]),
    drink("Spirits", "Dry Gulch Tequila", 7, "Goes down like a cactus.", Tumbler, ["#e2bf5c", "#f8e29a", "#7fc04a"]),
    drink("Spirits", "Shipwreck Rum", 7, "Found on the beach. Probably fine.", Tumbler, ["#8a3f18", "#b9642a", "#ffe28a"]),
    drink("Spirits", "Old Stump Bourbon", 8, "Aged in a barrel older than Larry.", Tumbler, ["#b05a1c", "#dd8a34", "#ffd98a"]),
    drink("Spirits", "Sawmill Rye", 8, "Spicy, with a little sawdust.", Tumbler, ["#96481a", "#c77430", "#ffd98a"]),
    drink("Spirits", "Peat Bog Scotch", 10, "Smoke, moss and regret.", Tumbler, ["#7c4716", "#ad6d28", "#d9b06a"]),
    drink("Cocktails", "Northern Mule", 10, "Ginger, lime and a good kick.", Tall, ["#d8b86a", "#f3e0a4", "#6fbf4a"]),
    drink("Cocktails", "Sunset Spritz", 10, "Orange and bubbly, like seven o'clock.", Tall, ["#ee6a2c", "#ffb04a", "#ffd24a"]),
    drink("Cocktails", "Crater Colada", 11, "Coconut, pineapple, and a deep hole.", Tall, ["#f3e8c4", "#fffbe6", "#ffcf3d"]),
    drink("Cocktails", "Foggy Margarita", 11, "Salt on the rim, fog in the head.", Martini, ["#a9cf5a", "#d9f09a", "#6fbf4a"]),
    drink("Cocktails", "Lucky Bend Old Fashioned", 12, "The house always wins this one.", Tumbler, ["#bb5a1e", "#e48b3a", "#c8372f"]),
    drink("Cocktails", "Midnight Martini", 12, "Very dry. Very dark. Very sorry.", Martini, ["#33406e", "#6273b0", "#9ac04a"]),
    drink("Cocktails", "Nephilim Negroni", 13, "Red, bitter, and from below.", Tumbler, ["#a3141f", "#dc3a34", "#ff9a3d"]),
    drink("Cocktails", "Larry's Mystery Jug", 15, "He won't say. Nobody's asked twice.", Jug, ["#8a5a34", "#b98352", "#e9d9ae"]),
];

/// A full glass; it's drunk a sip at a time, down to 0.
pub const FULL: usize = 4;

/// A 16 x 16 picture of a drink, as pixel art.
pub fn drink_art(idx: usize) -> &'static str {
    drink_art_at(idx, FULL)
}

/// The same with some of it gone: `left` from [`FULL`] down to 0, an empty glass.
pub fn drink_art_at(idx: usize, left: usize) -> &'static str {
    static ART: OnceLock<Vec<String>> = OnceLock::new();
    let art = ART.get_or_init(|| (0..MENU.len()).flat_map(|i| (0..=FULL).map(move |l| draw(i, l))).collect());
    &art[idx.min(MENU.len() - 1) * (FULL + 1) + left.min(FULL)]
}

/// Takes the drink in a glass down to `left` sips: what's above the line is clear glass.
fn sip(c: &mut Canvas, left: usize, head: bool) {
    let w = c.w;
    let wet = |v: u8| v == 4 || v == 5;
    let rows: Vec<usize> = (0..c.h).filter(|y| c.px[y * w..(y + 1) * w].iter().any(|&v| wet(v))).collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return };
    // The first row that's still wet
    let line = bottom + 1 - ((bottom + 1 - top) * left).div_ceil(FULL);
    for y in 0..c.h {
        for v in &mut c.px[y * w..(y + 1) * w] {
            if y < line && (wet(*v) || (head && *v == 6)) {
                *v = 9;
            } else if y == line && wet(*v) {
                *v = if head { 6 } else { 5 };
            }
        }
    }
}

fn draw(idx: usize, left: usize) -> String {
    let d = &MENU[idx];
    let mut c = Canvas::new(
        16,
        16,
        &["#1c1418", "#c5dce6", "#f4fbff", d.color, d.light, "#fff3d6", d.garnish, "#6b4226", "#d9e9ef"],
    );
    let foot = |c: &mut Canvas, from: isize| {
        c.vline(7, from, 12, 2);
        c.vline(8, from, 12, 3);
        c.hline(5, 10, 13, 2);
        c.hline(6, 9, 13, 3);
    };
    match d.glass {
        Mug => {
            c.stroke_rect(10, 6, 4, 6, 2);
            c.rect(3, 4, 8, 10, 2);
            c.rect(4, 5, 6, 8, 4);
            c.vline(5, 7, 12, 5);
            c.vline(8, 7, 12, 5);
            c.rect(3, 3, 8, 2, 6);
            c.hline(4, 8, 2, 6);
            c.set(4, 5, 6);
            c.set(8, 5, 6);
            c.set(9, 5, 6);
        }
        Pint => {
            c.rect(4, 2, 8, 6, 2);
            c.rect(5, 8, 6, 6, 2);
            c.rect(5, 4, 6, 4, 4);
            c.rect(6, 8, 4, 5, 4);
            c.vline(6, 5, 11, 5);
            c.hline(5, 10, 3, 5);
            c.set(8, 7, 5);
            c.set(9, 10, 5);
            c.rect(10, 1, 3, 3, 7);
        }
        Wine => {
            c.rect(4, 1, 8, 6, 2);
            c.hline(5, 10, 7, 2);
            c.hline(6, 9, 8, 2);
            c.rect(5, 4, 6, 3, 4);
            c.hline(6, 9, 7, 4);
            c.hline(5, 10, 3, 5);
            c.vline(5, 1, 2, 3);
            c.set(6, 5, 5);
            foot(&mut c, 9);
        }
        Flute => {
            c.rect(5, 0, 6, 8, 2);
            c.hline(6, 9, 8, 2);
            c.rect(6, 2, 4, 6, 4);
            c.set(7, 6, 5);
            c.set(8, 4, 5);
            c.set(6, 3, 5);
            c.set(9, 5, 3);
            foot(&mut c, 9);
        }
        Tumbler => {
            c.rect(3, 5, 10, 9, 2);
            c.rect(4, 7, 8, 6, 4);
            c.hline(4, 11, 7, 5);
            c.rect(5, 8, 3, 3, 9);
            c.set(5, 8, 3);
            c.rect(9, 9, 2, 3, 9);
            c.set(9, 9, 3);
            c.vline(3, 5, 12, 3);
            c.rect(10, 3, 3, 3, 7);
        }
        Martini => {
            for (i, y) in (2..8).enumerate() {
                let i = i as isize;
                c.hline(2 + i, 13 - i, y, 2);
                if y > 2 && i < 5 {
                    c.hline(3 + i, 12 - i, y, 4);
                }
            }
            c.hline(4, 11, 3, 5);
            c.vline(10, 0, 4, 8);
            c.rect(9, 3, 2, 2, 7);
            foot(&mut c, 8);
        }
        Tall => {
            c.vline(10, 0, 4, 3);
            c.rect(4, 3, 8, 11, 2);
            c.rect(5, 5, 6, 8, 4);
            c.hline(5, 10, 5, 5);
            c.rect(6, 7, 2, 2, 9);
            c.rect(8, 10, 2, 2, 9);
            c.vline(5, 6, 11, 5);
            c.rect(3, 1, 3, 3, 7);
        }
        Jug => {
            c.rect(6, 1, 4, 3, 8);
            c.rect(6, 3, 4, 3, 4);
            c.circle(7.5, 9.5, 5.4, 4.6, 4);
            c.circle(6.0, 8.0, 2.2, 1.8, 5);
            c.stroke_rect(10, 3, 4, 4, 4);
            c.rect(4, 9, 8, 3, 7);
            for x in [5, 8] {
                c.set(x, 9, 1);
                c.set(x + 1, 10, 1);
                c.set(x, 11, 1);
                c.set(x + 2, 9, 1);
                c.set(x + 2, 11, 1);
            }
        }
    }
    // (There's no seeing into the jug.)
    if left < FULL && d.glass != Jug {
        sip(&mut c, left, d.glass == Mug);
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

/// Lower case and no punctuation, for comparing what people say.
pub fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A drink by its name, or by enough of it to be the only one meant ("stout").
pub fn find_drink(text: &str) -> Option<usize> {
    let want = plain(text);
    if want.is_empty() {
        return None;
    }
    if let Some(i) = MENU.iter().position(|d| plain(d.name) == want) {
        return Some(i);
    }
    let mut like = (0..MENU.len()).filter(|&i| plain(MENU[i].name).contains(&want));
    match (like.next(), like.next()) {
        (Some(i), None) => Some(i),
        _ => None,
    }
}

/// What people call the drinks for short.
const CALLED: [(&str, &str); 31] = [
    ("lager", "Loggers Lager"), ("cream ale", "Cattle Ranch Cream Ale"), ("pale ale", "Hop Fields Pale"),
    ("red ale", "Redwood Red Ale"), ("ipa", "Foghorn IPA"), ("stout", "Quarry Stout"), ("apple cider", "Orchard Hard Cider"),
    ("hard cider", "Orchard Hard Cider"), ("pear cider", "Deer Creek Pear Cider"), ("mead", "Beekeeper's Mead"),
    ("blush", "Coastline Blush"), ("rose wine", "Coastline Blush"), ("white wine", "Willow Marsh White"), ("red wine", "River Bend Red"),
    ("bubbly", "Town Hall Bubbly"), ("champagne", "Town Hall Bubbly"), ("vodka", "Cold Crown Vodka"), ("gin", "Juniper Gin"),
    ("tequila", "Dry Gulch Tequila"), ("rum", "Shipwreck Rum"), ("bourbon", "Old Stump Bourbon"), ("rye", "Sawmill Rye"),
    ("scotch", "Peat Bog Scotch"), ("mule", "Northern Mule"), ("spritz", "Sunset Spritz"), ("colada", "Crater Colada"),
    ("margarita", "Foggy Margarita"), ("old fashioned", "Lucky Bend Old Fashioned"), ("martini", "Midnight Martini"),
    ("negroni", "Nephilim Negroni"), ("jug", "Larry's Mystery Jug"),
];

/// The drink that's named somewhere in what's said, in full or for short ("three lagers please").
pub fn named_in(said: &str) -> Option<usize> {
    let line = format!(" {} ", plain(said));
    let says = |name: &str| line.contains(&format!(" {} ", name)) || line.contains(&format!(" {}s ", name));
    if let Some(i) = MENU.iter().position(|d| says(&plain(d.name))) {
        return Some(i);
    }
    let short = CALLED.iter().find(|(called, _)| says(called))?.1;
    MENU.iter().position(|d| d.name == short)
}

/// What people call for when they don't mind which, and the parts of the menu it might be.
const ANY: [(&str, &str); 19] = [
    ("beer", "On tap"), ("pint", "On tap"), ("ale", "On tap"), ("brew", "On tap"),
    ("cider", "Cider and mead"), ("wine", "Wine"),
    ("spirit", "Spirits"), ("liquor", "Spirits"), ("shot", "Spirits"), ("whiskey", "Spirits"), ("whisky", "Spirits"),
    ("cocktail", "Cocktails"), ("drink", ""), ("booze", ""), ("alcohol", ""), ("anything", ""), ("something", ""),
    ("whatever", ""), ("surprise", ""),
];

/// The sort of drink this calls for, if it doesn't name one.
fn sort_in(text: &str) -> Option<(&'static str, &'static str)> {
    plain(text).split(' ').find_map(|w| {
        let w = w.strip_suffix('s').unwrap_or(w);
        ANY.iter().find(|(called, _)| *called == w).copied()
    })
}

fn is_sort(i: usize, sort: (&str, &str)) -> bool {
    match sort.0 {
        "whiskey" | "whisky" => ["Old Stump Bourbon", "Sawmill Rye", "Peat Bog Scotch"].contains(&MENU[i].name),
        "ale" => MENU[i].name.ends_with(" Ale"),
        "cider" => MENU[i].name.ends_with(" Cider"),
        _ => sort.1.is_empty() || MENU[i].kind == sort.1,
    }
}

/// The drink this names, or one that would do if it only names a sort ("a beer"), within `gold`
/// if there is one.
pub fn choose(world: &World, text: &str, gold: i64) -> Option<usize> {
    if let Some(i) = find_drink(text).or_else(|| named_in(text)) {
        return Some(i);
    }
    let sort = sort_in(text)?;
    let all: Vec<usize> = (0..MENU.len()).filter(|&i| is_sort(i, sort)).collect();
    let afford: Vec<usize> = all.iter().copied().filter(|&i| MENU[i].price <= gold).collect();
    let from = if afford.is_empty() { &all } else { &afford };
    from.get(world.tick_count as usize / 7 % from.len().max(1)).copied()
}

fn wanted(text: &str) -> Result<usize, String> {
    find_drink(text).or_else(|| named_in(text)).ok_or_else(|| {
        if text.trim().is_empty() {
            "Say which drink: Larry has a menu.".to_string()
        } else {
            format!("Larry doesn't have one drink called '{}'. Pick one off the menu by its name.", text.trim())
        }
    })
}

/// "sober", "a little merry", "tipsy drunk", "drunk" or "passed out".
pub fn state(u: &Unit) -> &'static str {
    match u.drinks {
        _ if u.out_until != 0 => "passed out",
        0 => "sober",
        n if n < TIPSY => "a little merry",
        n if n < DRUNK => "tipsy drunk",
        _ => "drunk",
    }
}

/// Where the bar is in this world, if it has one.
pub fn bar_at(world: &World) -> Option<(usize, usize)> {
    place_of(world, BAR)
}

/// Where a building is, by its name in the town plan.
pub(crate) fn place_of(world: &World, name: &str) -> Option<(usize, usize)> {
    world.custom_structures.iter().find(|s| s.name == name).map(|s| (s.x, s.y))
}

pub fn in_bar(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == bar_at(world)
}

/// Whether this is Larry, in his own bar.
pub fn keeps_bar(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_bar(world, u)
}

fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Larry behind the counter if he's anywhere else, and heading nowhere else.
pub fn mind_the_bar(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (15.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Tending the bar";
    }
}

/// The nearest place along the counter where nothing standing on it (taps, menu) hides him.
fn in_view(x: f32) -> f32 {
    const HIDDEN: [(f32, f32); 4] = [(9.9, 11.5), (16.9, 18.5), (19.4, 23.6), (23.9, 25.5)];
    let near = |(lo, hi): (f32, f32)| if x - lo < hi - x { lo } else { hi };
    let x = HIDDEN.into_iter().find(|&(lo, hi)| x > lo && x < hi).map_or(x, near);
    x.clamp(BEHIND.0, BEHIND.2)
}

/// Where Larry goes next, and what for: along the counter to whoever's sitting there or to the
/// taps, back to the shelf for a bottle, or over to the till. In tiles.
fn next_job(rng: &mut crate::rng::Rng, taken: &[bool]) -> (f32, f32, &'static str) {
    let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
    let guests: Vec<usize> = (0..taken.len()).filter(|&i| taken[i]).collect();
    if !guests.is_empty() && rng.chance(0.4) {
        let x = STOOLS[guests[rng.range_usize(guests.len())]].0 as f32;
        return (in_view(x + rng.next_f32()), AT_COUNTER, "Chatting over the bar");
    }
    match rng.range_usize(10) {
        0..=2 => (anywhere, AT_SHELF + rng.next_f32() * 0.4, "Fetching a bottle at the bar"),
        3..=4 => ([11.5, 16.8, 25.5][rng.range_usize(3)], AT_COUNTER, "Pouring at the bar taps"),
        5 => (27.4, AT_COUNTER, "Counting the bar's takings"),
        6 => (anywhere, 7.0 + rng.next_f32(), "Polishing glasses at the bar"),
        7..=8 => (in_view(anywhere), AT_COUNTER, "Wiping down the bar"),
        _ => (in_view(anywhere), AT_COUNTER, "Tending the bar"),
    }
}

/// One tick of a shopkeeper's walk to wherever they're off to, quicker if there's somebody to
/// serve; `false` once they're there.
pub(super) fn amble(u: &mut Unit, serving: bool) -> bool {
    let (dx, dy) = ((u.home_target_x - u.home_room_x) * ROOM.0, (u.home_target_y - u.home_room_y) * ROOM.1);
    let far = (dx * dx + dy * dy).sqrt();
    if far <= 0.02 {
        return false;
    }
    // Easing off as they get there
    let pace = if serving { SERVING } else { AMBLE * u.stroll.gait() };
    let step = pace.min(0.05 + far * 0.35).min(far);
    u.home_room_x += dx / far * step / ROOM.0;
    u.home_room_y += dy / far * step / ROOM.1;
    true
}

/// One tick of a shopkeeper about their work: whether they've got to where they were off to, and
/// spent long enough there. How long that is differs, and so does how fast they walk to the next.
pub(super) fn done_there(u: &mut Unit, rng: &mut crate::rng::Rng, serving: bool) -> bool {
    !amble(u, serving) && u.stroll.waited(rng)
}

/// What a shopkeeper does next: `job` thinks of something that's to be done, and now and then they
/// just stretch their legs behind the counter instead (`strip`), anywhere on the floor there. It's
/// never the spot they're on already.
pub(super) fn next_errand(
    u: &mut Unit,
    rng: &mut crate::rng::Rng,
    strip: (f32, f32, f32, f32),
    minding: &'static str,
    mut job: impl FnMut(&mut crate::rng::Rng) -> (f32, f32, &'static str),
) {
    for _ in 0..4 {
        let (x, y, doing) = if rng.chance(0.35) {
            // (Back from the counter, where nothing on it hides them.)
            let up_to = |rng: &mut crate::rng::Rng, a: f32, b: f32| a + rng.next_f32() * (b - a);
            (up_to(rng, strip.0 + 0.3, strip.2 - 0.3), up_to(rng, strip.1 + 0.1, strip.3 - 1.3), minding)
        } else {
            job(rng)
        };
        let far = (x - u.home_room_x * ROOM.0).hypot(y - u.home_room_y * ROOM.1);
        (u.home_target_x, u.home_target_y, u.home_activity) = (x / ROOM.0, y / ROOM.1, doing);
        if far > 0.8 {
            return;
        }
    }
}

/// One tick of Larry about his work: an unhurried walk to each thing, and a while spent at it.
pub(crate) fn step_keeper(u: &mut Unit, rng: &mut crate::rng::Rng, taken: &[bool]) {
    mind_the_bar(u);
    if done_there(u, rng, u.home_activity == SERVE) {
        next_errand(u, rng, BEHIND, "Tending the bar", |rng| next_job(rng, taken));
    }
}

const SERVE: &str = "Serving at the bar";

/// The middle of a stool, and of the floor just in front of it, as room positions.
pub fn stool_spot(stool: u16) -> ((f32, f32), (f32, f32)) {
    let (x, y) = STOOLS[(stool as usize).min(STOOLS.len() - 1)];
    let at = |ty: usize| ((x as f32 + 0.5) / ROOM.0, (ty as f32 + 0.5) / ROOM.1);
    (at(y), at(y + 1))
}

/// Which stools somebody's on (or on their way to).
pub fn stools_taken(world: &World) -> [bool; STOOLS.len()] {
    let mut taken = [false; STOOLS.len()];
    for u in world.units.iter().filter(|u| u.hp > 0.0 && in_bar(world, u)) {
        if let Some(t) = u.seat.and_then(|s| taken.get_mut(s as usize)) {
            *t = true;
        }
    }
    taken
}

fn unit_index(world: &World, unit_id: u32) -> Result<usize, String> {
    world
        .units
        .iter()
        .position(|u| u.id == unit_id && u.hp > 0.0)
        .ok_or_else(|| "They aren't in the world right now.".to_string())
}

/// How long until they come round, in words: "about 6 town hours".
pub fn wakes_in(u: &Unit, now: i64) -> String {
    let minutes = (u.out_until - now).max(0) * 1000 / daytime::MS_PER_MINUTE;
    match minutes {
        0..=59 => "less than a town hour".to_string(),
        60..=119 => "about a town hour".to_string(),
        m => format!("about {} town hours", (m + 30) / 60),
    }
}

/// The reason they can't do anything, if they've passed out.
pub fn cant_move(u: &Unit, now: i64) -> Option<String> {
    if u.is_down() {
        return Some(format!("{} is out of health and on the way to {}.", u.name, super::hospital::SHOP));
    }
    u.is_out().then(|| {
        format!("{} has passed out drunk and can't do anything until they wake, in {}.", u.name, wakes_in(u, now))
    })
}

pub(crate) fn awake(world: &World, unit_id: u32, now: i64) -> Result<usize, String> {
    let ui = unit_index(world, unit_id)?;
    match cant_move(&world.units[ui], now) {
        Some(why) => Err(why),
        None => Ok(ui),
    }
}

/// Goes to the bar, if they aren't there already.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    go_to(world, unit_id, BAR, now)
}

/// Goes to a shop by its name in the town plan, if they aren't there already.
pub(super) fn go_to(world: &mut World, unit_id: u32, shop: &str, now: i64) -> Result<String, String> {
    let ui = awake(world, unit_id, now)?;
    let Some((x, y)) = place_of(world, shop) else {
        return Err(format!("There's no {} in this world.", shop));
    };
    let name = world.units[ui].name.clone();
    if world.units[ui].inside_home == Some((x, y)) {
        return Ok(format!("{} is at the {}.", name, shop));
    }
    // (Somebody's own character gets there on foot, or by car: whoever asked sees to that.)
    if world.units[ui].own_mind {
        return Err(super::travel::not_there(shop));
    }
    if !world.enter_home(unit_id, x, y) {
        return Err(format!("The {} is shut.", shop));
    }
    world.units[ui].home_timer = u16::MAX;
    Ok(format!("{} went into the {}.", name, shop))
}

/// Out of the bar, to its doorstep: where to from there is up to them.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    leave_shop(world, unit_id, BAR, now)
}

/// The same, for any shop by its name in the town plan.
pub(super) fn leave_shop(world: &mut World, unit_id: u32, shop: &str, now: i64) -> Result<String, String> {
    let ui = awake(world, unit_id, now)?;
    let name = world.units[ui].name.clone();
    if place_of(world, shop).is_none() || world.units[ui].inside_home != place_of(world, shop) {
        return Err(format!("{} isn't in the {}.", name, shop));
    }
    seats::get_down(world, ui);
    let quiet = world.events.len();
    world.exit_home(unit_id);
    world.events.truncate(quiet);
    Ok(format!("{} left the {} and is standing outside.", name, shop))
}

/// Takes a stool at the counter (`stool` from 0, or the nearest free one), going to the bar first
/// if need be. Returns what happened.
pub fn sit(world: &mut World, unit_id: u32, stool: Option<usize>, now: i64) -> Result<String, String> {
    go(world, unit_id, now)?;
    let ui = unit_index(world, unit_id)?;
    let mine = world.units[ui].seat.filter(|&s| (s as usize) < STOOLS.len());
    let taken = stools_taken(world);
    let free = |s: usize| !taken[s] || mine == Some(s as u16);
    let pick = match stool {
        Some(s) if s >= STOOLS.len() => return Err(format!("The bar has {} stools.", STOOLS.len())),
        Some(s) if !free(s) => return Err("Somebody's on that stool.".to_string()),
        Some(s) => s,
        None if mine.is_some() => mine.unwrap_or(0) as usize,
        None => {
            let x = world.units[ui].home_room_x;
            (0..STOOLS.len())
                .filter(|&s| free(s))
                .min_by(|&a, &b| {
                    let d = |s: usize| (stool_spot(s as u16).0 .0 - x).abs();
                    d(a).total_cmp(&d(b))
                })
                .ok_or_else(|| "Every stool's taken.".to_string())?
        }
    };
    if mine != Some(pick as u16) {
        seats::get_down(world, ui);
    }
    let u = &mut world.units[ui];
    u.seat = Some(pick as u16);
    u.home_activity = "Sitting at the bar";
    Ok(format!("{} took stool {} at the bar.", u.name, pick + 1))
}

pub fn stand(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    seats::stand(world, unit_id, now)
}

/// What an order came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub cost: i64,
    /// What happened, for whoever ordered.
    pub text: String,
}

fn larry_says(world: &mut World, to: &str, line: String) {
    if let Some(li) = world.units.iter().position(|u| keeps_bar(world, u)) {
        let _ = world.push_chat_message(li, Some(to), &line);
    }
}

pub(super) fn picked<'a>(world: &World, lines: &[&'a str]) -> &'a str {
    lines[(world.tick_count as usize / 7) % lines.len()]
}

/// Buys a drink from Larry with the customer's `gold`: to `keep` (`qty` of them, put in their
/// inventory to drink there or anywhere), or drunk there and then (on a stool, if there's one
/// free). They go to the bar first if they aren't in it. Nothing's bought unless it all can be.
pub fn order(
    world: &mut World,
    unit_id: u32,
    drink: &str,
    qty: u16,
    keep: bool,
    gold: i64,
    now: i64,
) -> Result<Order, String> {
    let ui = awake(world, unit_id, now)?;
    let idx = match choose(world, drink, gold) {
        Some(i) => i,
        None => wanted(drink)?,
    };
    let d = MENU[idx];
    let qty = if keep { qty.max(1) } else { 1 };
    if qty > MAX_BOUGHT {
        return Err(format!("Larry sells {} of one drink at a time at most.", MAX_BOUGHT));
    }
    let cost = d.price * qty as i64;
    if cost > gold {
        return Err(format!("That's {} coins, and {} has {}.", cost, world.units[ui].name, gold));
    }
    let name = world.units[ui].name.clone();
    if keep {
        go(world, unit_id, now)?;
    } else if !(world.units[ui].seat.is_some() && in_bar(world, &world.units[ui])) && sit(world, unit_id, None, now).is_err() {
        // Every stool taken: they'll have it standing up.
        go(world, unit_id, now)?;
    }
    // Larry comes over to serve them.
    let x = match world.units[ui].seat {
        Some(s) if (s as usize) < STOOLS.len() => stool_spot(s).0 .0,
        _ => world.units[ui].home_room_x,
    };
    let x = in_view(x * ROOM.0) / ROOM.0;
    if let Some(li) = world.units.iter().position(|u| keeps_bar(world, u)) {
        let l = &mut world.units[li];
        (l.home_target_x, l.home_target_y, l.home_activity) = (x, AT_COUNTER / ROOM.1, SERVE);
    }
    if keep {
        pack(world, ui, idx, qty)?;
        let lots = if qty > 1 { format!("{} x {}", qty, d.name) } else { d.name.to_string() };
        let line = format!("{}, {} coins. {}", lots, cost, picked(world, &["Enjoy.", "There you go.", "Bring back the empties."]));
        larry_says(world, &name, line);
        return Ok(Order { cost, text: format!("{} bought {} for {} coins. {} in the inventory.", name, lots, cost, if qty > 1 { "They're" } else { "It's" }) });
    }
    let after = swallow(world, ui, idx, now);
    let line = match world.units[ui].drinks {
        _ if world.units[ui].is_out() => "And down they go. Somebody mind their head.".to_string(),
        TIPSY => format!("{}. You're getting a wobble on, friend.", d.name),
        DRUNK => format!("{}. That's six. You sure?", d.name),
        LIMIT => format!("{}. One more and you're sleeping here.", d.name),
        _ => format!("{} {}", d.name, picked(world, &["coming right up.", "for my favourite customer.", "poured with love.", "- good choice."])),
    };
    larry_says(world, &name, line);
    Ok(Order { cost, text: format!("{} drank one {} for {} coins. {}", name, d.name, cost, after) })
}

/// One they're carrying that this names or calls for; any of them, if it's nothing in particular.
pub fn carrying(u: &Unit, text: &str) -> Option<usize> {
    let has = carried(u);
    if text.trim().is_empty() {
        return has.first().map(|c| c.0);
    }
    if let Some(i) = find_drink(text).or_else(|| named_in(text)) {
        return has.iter().any(|c| c.0 == i).then_some(i);
    }
    let sort = sort_in(text)?;
    has.iter().map(|c| c.0).find(|&i| is_sort(i, sort))
}

/// Drinks one they're carrying, wherever they are (on a stool in the bar, if there's one free).
pub fn drink_carried(world: &mut World, unit_id: u32, drink: &str, now: i64) -> Result<String, String> {
    let ui = awake(world, unit_id, now)?;
    let Some(idx) = carrying(&world.units[ui], drink) else {
        let sort = drink.trim().is_empty() || sort_in(drink).is_some();
        let named = find_drink(drink).or_else(|| named_in(drink));
        return Err(match named {
            Some(i) => format!("{} isn't carrying any {}.", world.units[ui].name, MENU[i].name),
            None if sort => format!("{} isn't carrying a drink like that.", world.units[ui].name),
            None => wanted(drink).unwrap_err(),
        });
    };
    if in_bar(world, &world.units[ui]) && world.units[ui].seat.is_none() {
        let _ = sit(world, unit_id, None, now);
    }
    let d = MENU[idx];
    let u = &mut world.units[ui];
    let Some(at) = u.custom_items.iter().position(|it| it.name.eq_ignore_ascii_case(d.name) && it.qty > 0) else {
        return Err(format!("{} isn't carrying any {}.", u.name, d.name));
    };
    u.custom_items[at].qty -= 1;
    if u.custom_items[at].qty == 0 {
        let gone = u.custom_items.remove(at).id;
        if u.held_item_id == Some(gone) {
            u.held_item_id = None;
        }
    }
    let name = u.name.clone();
    let after = swallow(world, ui, idx, now);
    Ok(format!("{} drank one {}. {}", name, d.name, after))
}

/// The drinks they're carrying: (which one on the menu, how many).
pub fn carried(u: &Unit) -> Vec<(usize, u16)> {
    u.custom_items
        .iter()
        .filter_map(|it| MENU.iter().position(|d| d.name.eq_ignore_ascii_case(&it.name)).map(|i| (i, it.qty)))
        .collect()
}

/// Puts drinks in their inventory.
pub fn pack(world: &mut World, ui: usize, idx: usize, qty: u16) -> Result<(), String> {
    let d = MENU[idx];
    let has: u16 = carried(&world.units[ui]).iter().filter(|c| c.0 == idx).map(|c| c.1).sum();
    if has + qty > MAX_CARRIED {
        return Err(format!("{} can't carry that many.", world.units[ui].name));
    }
    let held = world.units[ui].held_item_id;
    world.give_custom_item_with_rarity(
        ui,
        d.name.to_string(),
        "food".to_string(),
        format!("{} From the Loggers Bar.", d.note),
        qty,
        drink_art(idx).to_string(),
        "tool".to_string(),
        false,
        Vec::new(),
        0,
        "none".to_string(),
        Some(ItemRarity::Common),
    )?;
    world.units[ui].held_item_id = held;
    Ok(())
}

fn swallow(world: &mut World, ui: usize, idx: usize, now: i64) -> String {
    let u = &mut world.units[ui];
    u.drinks = u.drinks.saturating_add(1);
    u.drink_at = now;
    u.last_drink = idx as u8 + 1;
    let name = u.name.clone();
    // (It's hard on anybody who's had this much already.)
    let taken = if u.drinks > LIMIT { health::PASSING_OUT_COSTS } else if u.drinks > DRUNK { health::DRUNK_COSTS } else { 0.0 };
    health::wear(u, taken);
    let taken = if taken > 0.0 { format!(" It took {taken} health out of them.") } else { String::new() };
    if u.drinks > LIMIT {
        seats::get_down(world, ui);
        let u = &mut world.units[ui];
        u.out_until = now + OUT_SECS;
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        (u.target_x, u.target_y) = (u.x, u.y);
        u.active_anim = None;
        world.push_event(format!("* {} drank too much and passed out.", name));
        return format!("That was one too many: {} passed out and won't move for a town day.{taken}", name);
    }
    match u.drinks {
        TIPSY => world.push_event(format!("* {} is tipsy drunk.", name)),
        DRUNK => world.push_event(format!("* {} is drunk.", name)),
        _ => {}
    }
    let u = &world.units[ui];
    format!("That's {} so far: {} is {}.{taken}", u.drinks, name, state(u))
}

/// Drinks wearing off with time, and people coming round. Called as the town's clock goes.
pub fn sober_up(world: &mut World, now: i64) {
    let mut woke = Vec::new();
    for u in world.units.iter_mut().filter(|u| u.drinks > 0 || u.out_until != 0) {
        if u.out_until != 0 {
            if now < u.out_until {
                continue;
            }
            (u.out_until, u.drinks) = (0, 0);
            woke.push(u.name.clone());
        }
        while u.drinks > 0 && now - u.drink_at >= WEARS_OFF_SECS {
            u.drinks -= 1;
            u.drink_at += WEARS_OFF_SECS;
        }
        if u.drinks == 0 {
            (u.drink_at, u.last_drink) = (0, 0);
        }
    }
    for name in woke {
        world.push_event(format!("* {} woke up with a sore head.", name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits, World};
    use crate::{AgentAction, AgentActionKind, AgentScheduler, ActionTarget, AdhocTask, AdhocTaskStatus};

    const NOW: i64 = 1_700_000_000;

    /// The town with Larry moved in, and a customer standing on the square.
    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let li = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, li).unwrap();
        let larry = sched
            .register_character(&mut world, "larry".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![])
            .unwrap()
            .unit_id;
        sched.set_routine("larry", residents::routine(li)).unwrap();
        residents::move_in(&mut world, larry, li);
        let guest = sched
            .register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![])
            .unwrap()
            .unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, larry, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn the_menu_is_long_and_every_drink_can_be_carried_and_drawn() {
        assert!(MENU.len() >= 24);
        let (mut world, _, _, guest) = town();
        let mut pictures = std::collections::HashSet::new();
        for (i, d) in MENU.iter().enumerate() {
            assert!((1..=100).contains(&d.price), "{}", d.name);
            assert_eq!(find_drink(d.name), Some(i));
            assert!(pictures.insert(drink_art(i)), "{} looks like another drink", d.name);
            let ui = world.units.iter().position(|u| u.id == guest).unwrap();
            world.units[ui].custom_items.clear();
            pack(&mut world, ui, i, 2).unwrap_or_else(|e| panic!("{}: {}", d.name, e));
            assert_eq!(carried(&world.units[ui]), [(i, 2)], "{}", d.name);
        }
        assert_eq!(find_drink("stout").map(|i| MENU[i].name), Some("Quarry Stout"));
        assert_eq!(find_drink("cider"), None, "two ciders");
        assert_eq!(find_drink(""), None);
    }

    #[test]
    fn three_is_tipsy_six_is_drunk_and_nine_is_the_floor() {
        let (mut world, mut sched, _, guest) = town();
        assert!(order(&mut world, guest, "Loggers Lager", 1, false, 2, NOW).is_err(), "not enough coins");
        assert_eq!((unit(&world, guest).inside_home, unit(&world, guest).seat), (None, None), "and no trip for nothing");
        let mut spent = 0;
        for n in 1..=9u8 {
            let got = order(&mut world, guest, "Loggers Lager", 1, false, 100 - spent, NOW + n as i64).unwrap();
            assert!(in_bar(&world, unit(&world, guest)), "ordering takes them there");
            assert_eq!(unit(&world, guest).seat.is_some(), n < 9, "and onto a stool, until they fall off it");
            spent += got.cost;
            let want = match n {
                1..=2 => "a little merry",
                3..=5 => "tipsy drunk",
                6..=8 => "drunk",
                _ => "passed out",
            };
            assert_eq!(state(unit(&world, guest)), want, "after {}", n);
        }
        assert_eq!(spent, 27);
        assert_eq!(unit(&world, guest).seat, None, "off the stool");

        // On the floor for a town day: no buying, no sitting, no going anywhere.
        let down = (NOW + 9, unit(&world, guest).home_room_x, unit(&world, guest).home_room_y);
        assert!(order(&mut world, guest, "Loggers Lager", 1, false, 100, NOW + 20).is_err());
        assert!(sit(&mut world, guest, None, NOW + 20).is_err());
        assert!(stand(&mut world, guest, NOW + 20).is_err());
        assert!(!world.exit_home(guest) && !world.enter_home(guest, 0, 0));
        sched
            .schedule_adhoc(AdhocTask {
                id: "leave".into(),
                character_id: "guest".into(),
                execute_at_epoch_secs: NOW + 20,
                ttl_seconds: 100_000,
                action: AgentAction {
                    kind: AgentActionKind::MoveTo,
                    target: Some(ActionTarget::Poi("General Store".into())),
                    message: None,
                    topic: None,
                },
                status: AdhocTaskStatus::Pending,
                created_at_epoch_secs: NOW + 20,
            })
            .unwrap();
        for s in (20..OUT_SECS).step_by(30) {
            sched.step(&mut world, NOW + s, 600);
            for _ in 0..5 {
                world.tick();
            }
            let u = unit(&world, guest);
            assert!(u.is_out() && in_bar(&world, u));
            assert_eq!((u.home_room_x, u.home_room_y), (down.1, down.2), "moved after {}s", s);
        }
        // Then they wake, sober, and what they'd been told to do can happen.
        sched.step(&mut world, down.0 + OUT_SECS, 600);
        assert_eq!((state(unit(&world, guest)), unit(&world, guest).drinks), ("sober", 0));
        let store = world.custom_structures.iter().find(|s| s.name == "General Store").map(|s| (s.x, s.y));
        for i in 0..900 {
            sched.step(&mut world, down.0 + OUT_SECS + 1 + i / 10, 600);
            world.tick();
            world.tick();
            // (On their own two feet.)
            assert!(i > 20 || unit(&world, guest).inside_home != store);
        }
        assert_eq!(unit(&world, guest).inside_home, store);
    }

    #[test]
    fn drinks_wear_off_only_once_the_drinking_stops() {
        let (mut world, _, _, guest) = town();
        go(&mut world, guest, NOW).unwrap();
        for n in 0..3 {
            let now = NOW + n * (WEARS_OFF_SECS - 1);
            sober_up(&mut world, now);
            order(&mut world, guest, "stout", 1, false, 100, now).unwrap();
        }
        let last = NOW + 2 * (WEARS_OFF_SECS - 1);
        assert_eq!(state(unit(&world, guest)), "tipsy drunk", "slowly still counts");
        sober_up(&mut world, last + WEARS_OFF_SECS);
        assert_eq!(unit(&world, guest).drinks, 2);
        sober_up(&mut world, last + 3 * WEARS_OFF_SECS);
        assert_eq!((unit(&world, guest).drinks, unit(&world, guest).last_drink), (0, 0));
    }

    #[test]
    fn coins_are_needed_and_drinks_bought_go_in_the_inventory() {
        let (mut world, _, _, guest) = town();
        go(&mut world, guest, NOW).unwrap();
        let no = order(&mut world, guest, "Town Hall Bubbly", 1, false, 11, NOW).unwrap_err();
        assert!(no.contains("12 coins"), "{}", no);
        assert!(order(&mut world, guest, "Town Hall Bubbly", 2, true, 23, NOW).is_err());
        assert!(order(&mut world, guest, "milk", 1, false, 50, NOW).is_err());
        assert!(order(&mut world, guest, "stout", MAX_BOUGHT + 1, true, 10_000, NOW).is_err());
        assert_eq!((unit(&world, guest).drinks, unit(&world, guest).custom_items.len()), (0, 0), "nothing had, nothing carried");

        assert_eq!(order(&mut world, guest, "stout", 2, true, 50, NOW).unwrap().cost, 10);
        assert_eq!(order(&mut world, guest, "Quarry Stout", 1, true, 50, NOW).unwrap().cost, 5);
        assert_eq!(unit(&world, guest).drinks, 0);
        assert_eq!(carried(unit(&world, guest)), [(find_drink("stout").unwrap(), 3)]);
        assert!(carrying(unit(&world, guest), "a beer").is_some() && carrying(unit(&world, guest), "").is_some());
        assert!(carrying(unit(&world, guest), "wine").is_none() && drink_carried(&mut world, guest, "a wine", NOW).is_err());
        // Drunk somewhere else entirely
        let store = world.custom_structures.iter().find(|s| s.name == "General Store").map(|s| (s.x, s.y)).unwrap();
        world.enter_home(guest, store.0, store.1);
        for left in [2usize, 1, 0] {
            drink_carried(&mut world, guest, "stout", NOW).unwrap();
            assert_eq!(carried(unit(&world, guest)).iter().map(|c| c.1 as usize).sum::<usize>(), left);
        }
        assert_eq!(state(unit(&world, guest)), "tipsy drunk");
        assert!(drink_carried(&mut world, guest, "stout", NOW).is_err());
        assert!(drink_carried(&mut world, guest, "", NOW).is_err());
    }

    #[test]
    fn stools_hold_one_each_and_people_stay_on_them() {
        let (mut world, mut sched, _, guest) = town();
        assert!(sit(&mut world, guest, Some(9), NOW).is_err());
        sit(&mut world, guest, Some(3), NOW).unwrap();
        let mut others = Vec::new();
        for n in 0..5 {
            let id = world.spawn_unit(Race::Human, 100.5, 70.5, Traits(Traits::IMMORTAL)).unwrap();
            let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
            u.name = format!("Other {}", n);
            u.agent_controlled = true;
            assert_eq!(sit(&mut world, id, Some(3), NOW), Err("Somebody's on that stool.".to_string()));
            sit(&mut world, id, None, NOW).unwrap();
            others.push(id);
        }
        assert_eq!(stools_taken(&world), [true; 6]);
        let late = world.spawn_unit(Race::Human, 100.5, 70.5, Traits(0)).unwrap();
        world.units.iter_mut().find(|u| u.id == late).unwrap().name = "Late".into();
        assert!(sit(&mut world, late, None, NOW).is_err());

        for _ in 0..600 {
            world.tick();
        }
        for id in others.iter().chain([&guest]) {
            let u = unit(&world, *id);
            assert_eq!((u.home_room_x, u.home_room_y), stool_spot(u.seat.unwrap()).0, "{} isn't on their stool", u.name);
        }
        // Up again, onto the floor, and free to wander off
        stand(&mut world, guest, NOW).unwrap();
        let (bx, by) = bar_at(&world).unwrap();
        let plane = world.interior_plane(bx, by).unwrap();
        for _ in 0..200 {
            let u = unit(&world, guest);
            assert!(plane.is_ground_norm(u.home_room_x, u.home_room_y));
            world.tick();
        }
        assert!(!stools_taken(&world)[3]);
        // Going somewhere else gives the stool up
        sched.step(&mut world, NOW, 600);
        let store = world.custom_structures.iter().find(|s| s.name == "General Store").map(|s| (s.x, s.y)).unwrap();
        world.enter_home(others[0], store.0, store.1);
        assert_eq!(unit(&world, others[0]).seat, None);
    }

    #[test]
    fn larry_is_always_behind_the_counter() {
        let (mut world, mut sched, larry, guest) = town();
        let (bx, by) = bar_at(&world).unwrap();
        let plane = world.interior_plane(bx, by).unwrap();
        // Every bit of the floor he can be on is floor
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "no floor at {},{}", x, y);
            }
        }
        for (s, _) in STOOLS.iter().enumerate() {
            let (seat, floor) = stool_spot(s as u16);
            assert!(!plane.is_ground_norm(seat.0, seat.1) && plane.is_ground_norm(floor.0, floor.1));
        }
        let (mut seen, mut rows) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        let (mut still, mut was) = (0, (0.0, 0.0));
        for minute in (0..1440u16).step_by(4) {
            sched.step(&mut world, NOW + minute as i64, minute);
            if minute == 720 {
                world.enter_home(guest, bx, by);
                sit(&mut world, guest, Some(0), NOW + 720).unwrap();
                order(&mut world, guest, "stout", 1, false, 50, NOW + 720).unwrap();
            }
            for t in 0..20 {
                world.tick();
                let u = unit(&world, larry);
                let at = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
                assert!(in_bar(&world, u) && behind(u.home_room_x, u.home_room_y), "Larry's at {:?}", at);
                let step = ((at.0 - was.0).powi(2) + (at.1 - was.1).powi(2)).sqrt();
                assert!((minute == 0 && t == 0) || step <= SERVING + 0.01, "he went {} tiles in a tick", step);
                still += (step < 0.001) as usize;
                was = at;
                seen.insert(at.0 as usize);
                rows.insert(at.1 as usize);
            }
        }
        assert!(seen.len() > 15 && rows.len() == 4, "he gets about: {:?} {:?}", seen, rows);
        assert!((1500..6000).contains(&still), "and stops to do things: {} of 7200", still);
        // Wherever he's put (as after a restart), he's back on the next step
        let u = world.units.iter_mut().find(|u| u.id == larry).unwrap();
        (u.home_room_x, u.home_room_y, u.home_target_x, u.home_target_y) = (0.5, 0.5, 0.5, 0.5);
        sched.step(&mut world, NOW, 180);
        assert_eq!((unit(&world, larry).home_room_y * ROOM.1) as usize, 8);
        // And whoever opens the page sees him where he is
        let back = World::from_snapshot_b64_with_speed(&world.to_snapshot_b64_with_speed(1)).unwrap().0;
        let (a, b) = (unit(&world, larry), unit(&back, larry));
        assert_eq!((a.home_room_x, a.home_room_y), (b.home_room_x, b.home_room_y));
    }

    #[test]
    fn a_glass_empties_a_sip_at_a_time() {
        for (i, d) in MENU.iter().enumerate() {
            assert_eq!(drink_art_at(i, FULL), drink_art(i));
            let wet = |left: usize| -> usize {
                // The liquid's colours and the foam's, in the picture itself
                let art = crate::pixel_art::parse_pixel_art(drink_art_at(i, left), 32).unwrap();
                let hex = |c: &str| [1, 3, 5].map(|n| u8::from_str_radix(&c[n..n + 2], 16).unwrap());
                let wet = [hex(d.color), hex(d.light), hex("#fff3d6")];
                art.pixels.iter().filter(|p| p[3] > 0 && wet.contains(&[p[0], p[1], p[2]])).count()
            };
            let all: Vec<usize> = (0..=FULL).map(wet).collect();
            if d.glass == Jug {
                continue;
            }
            assert!(all.windows(2).all(|p| p[0] < p[1]), "{}: {:?}", d.name, all);
            assert!(all[0] <= 9, "{} isn't empty: {:?}", d.name, all); // (a garnish can be its colour)
        }
    }

    #[test]
    fn any_beer_will_do() {
        let (world, _, _, _) = town();
        for (said, kind) in [("a beer", "On tap"), ("some wine", "Wine"), ("cocktails", "Cocktails"), ("whiskey", "Spirits"), ("two ciders", "Cider and mead")] {
            assert_eq!(MENU[choose(&world, said, 100).unwrap()].kind, kind, "{}", said);
        }
        assert_eq!(MENU[choose(&world, "stout", 100).unwrap()].name, "Quarry Stout");
        assert!(MENU[choose(&world, "a drink", 4).unwrap()].price <= 4);
        assert_eq!(choose(&world, "milk", 100), None);
    }

    #[test]
    fn what_was_drunk_is_saved_with_the_world() {
        let (mut world, _, _, guest) = town();
        sit(&mut world, guest, Some(2), NOW).unwrap();
        for _ in 0..4 {
            order(&mut world, guest, "stout", 1, false, 50, NOW).unwrap();
        }
        let back = World::from_snapshot_b64_with_speed(&world.to_snapshot_b64_with_speed(1)).unwrap().0;
        let (a, b) = (unit(&world, guest), unit(&back, guest));
        assert_eq!((a.seat, a.drinks, a.drink_at, a.out_until, a.last_drink), (b.seat, b.drinks, b.drink_at, b.out_until, b.last_drink));
        assert_eq!((b.seat, b.drinks), (Some(2), 4));
    }
}
