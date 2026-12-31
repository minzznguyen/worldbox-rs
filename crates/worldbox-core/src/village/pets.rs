//! The Muddy Paw: Critter Kit behind the counter finds homes for animals, for gems. A pet that's been
//! taken home goes about with its owner, one at a time, wherever they go; the rest stay at a house of
//! theirs, or in the play yard at the shop if they haven't one.
//!
//! Whose is whose is kept on the [`Unit`], like the cars ([`super::car_lot`]), so it's saved with the
//! world and seen by everybody watching. The gems are the caller's business. Where a pet is from one
//! moment to the next is up to whatever draws it: at its owner's heel, or pottering about.

use super::bar::{self, plain, ROOM};
use super::land::Deal;
use super::pet_art::{self, Look};
use crate::pixel_art::PixelArt;
use crate::world::{Unit, World};

/// The shop's name in the town plan.
pub const SHOP: &str = "The Muddy Paw";
/// Who minds it.
pub const KEEPER: &str = "Critter Kit";

/// The most pets anybody can have.
pub const MOST: usize = 12;
/// The longest a pet's name can be.
pub const NAME_LEN: usize = 16;

/// How something gets about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gait {
    Trots,
    Hops,
    Rolls,
    Flies,
}

pub struct Breed {
    pub name: &'static str,
    /// The part of the price board it's under.
    pub kind: &'static str,
    /// In gems.
    pub price: i64,
    pub gait: Gait,
    /// How big it's shown out of doors: units to a pixel of its picture. (A person's 13.6 units tall.)
    pub per_px: f32,
    pub note: &'static str,
    /// What it does when it's made a fuss of ("{}" is its name).
    pub likes: &'static str,
    /// What it's called if nobody says otherwise.
    names: [&'static str; 3],
    look: &'static Look,
}

const TAME: &str = "Friends for the hearthrug";
const WILD: &str = "Out of the woods";
const RARE: &str = "You'd better sit down";

#[allow(clippy::too_many_arguments)]
const fn breed(kind: &'static str, name: &'static str, price: i64, gait: Gait, per_px: f32, look: &'static Look, names: [&'static str; 3], note: &'static str, likes: &'static str) -> Breed {
    Breed { name, kind, price, gait, per_px, note, likes, names, look }
}

pub static STOCK: [Breed; 12] = [
    breed(TAME, "Rusty Hen", 1, Gait::Trots, 0.5, &pet_art::HEN, ["Henrietta", "Nugget", "Dumpling"], "Lays when she feels like it. She never feels like it.", "{} fluffs up to twice the size and mutters."),
    breed(TAME, "Lop Rabbit", 2, Gait::Hops, 0.5, &pet_art::RABBIT, ["Clover", "Marshmallow", "Thump"], "All ears, and not one of them listening.", "{} flops over sideways, overcome."),
    breed(TAME, "Ginger Tabby", 2, Gait::Trots, 0.52, &pet_art::CAT, ["Marmalade", "Biscuit", "Pumpkin"], "You don't choose her. Kit's seen people try.", "{} purrs, then bites, then purrs."),
    breed(TAME, "Porch Hound", 3, Gait::Trots, 0.56, &pet_art::DOG, ["Waffles", "Buddy", "Banjo"], "Has never met a stranger, or a closed bag of chips.", "{} wags the whole back half."),
    breed(WILD, "Skateboard Slug", 1, Gait::Rolls, 0.46, &pet_art::SLUG, ["Zoom", "Banana", "Gary"], "A banana slug. Without the board it'd never keep up.", "{} waves one eye, and then the other."),
    breed(WILD, "Pygmy Goat", 4, Gait::Trots, 0.58, &pet_art::GOAT, ["Trouble", "Button", "Gus"], "Will eat the receipt.", "{} headbutts back, fondly."),
    breed(WILD, "Masked Raccoon", 5, Gait::Trots, 0.54, &pet_art::RACCOON, ["Bandit", "Pockets", "Rascal"], "Pays its own way. Don't ask with what.", "{} goes through every pocket while it's there."),
    breed(WILD, "Red Fox", 6, Gait::Trots, 0.54, &pet_art::FOX, ["Rusty", "Ember", "Maple"], "House-trained, says the fox.", "{} makes a noise nobody knew foxes made."),
    breed(WILD, "Barn Owl", 8, Gait::Flies, 0.52, &pet_art::OWL, ["Moonpie", "Professor", "Hootenanny"], "Judges silently, and in the round.", "{} closes both eyes, which is a lot from an owl."),
    breed(RARE, "Bear Cub", 12, Gait::Trots, 0.62, &pet_art::BEAR, ["Honey", "Bumble", "Moose"], "It's only little. Kit won't say for how long.", "{} hugs back. Ribs are only a suggestion."),
    breed(RARE, "Jackalope", 20, Gait::Hops, 0.52, &pet_art::JACKALOPE, ["Tex", "Tumbleweed", "Antsy"], "Doesn't exist. Comes with papers to prove it.", "{} thumps a foot and gores nobody at all."),
    breed(RARE, "Redwood Dragonling", 50, Gait::Flies, 0.62, &pet_art::DRAGON, ["Cinder", "Smudge", "Toast"], "Hatched behind the boiler. Toasts bread, and curtains.", "{} hiccups a smoke ring."),
];

impl Breed {
    /// One of its pictures: standing, a step, the other step, waiting about ([`pet_art::FRAMES`]).
    pub fn frame(&self, n: usize) -> PixelArt {
        pet_art::frame(self.look, n)
    }
}

pub use super::pet_art::FRAMES;

/// Somebody's pet.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pet {
    /// Which of [`STOCK`].
    pub breed: u8,
    pub name: String,
}

impl Pet {
    pub fn breed(&self) -> &'static Breed {
        &STOCK[self.breed as usize % STOCK.len()]
    }

    /// "Biscuit the Ginger Tabby"
    pub fn full(&self) -> String {
        format!("{} the {}", self.name, self.breed().name)
    }
}

/// The one that's out with them, if one is.
pub fn with(u: &Unit) -> Option<&Pet> {
    u.pets.get((u.pet_out as usize).checked_sub(1)?)
}

/// The house the ones that aren't out with somebody are at, if they've one: its lot and its name.
pub fn house_of<'a>(world: &'a World, u: &Unit) -> Option<(u16, &'a str)> {
    let best = world.land.held.iter().filter(|h| h.is_of(u)).filter_map(|h| h.home.as_ref().map(|o| (h.plot, o.name.as_str(), o.plan)));
    best.max_by_key(|h| (h.2, h.0)).map(|h| (h.0, h.1))
}

/// Where they're kept, in words.
pub fn kept_at(world: &World, u: &Unit) -> String {
    house_of(world, u).map_or_else(|| SHOP.to_string(), |h| h.1.to_string())
}

/// The pets that are staying in a building, and whose they are: at the shop, those whose owners have
/// nowhere else for them; at somebody's house, theirs.
pub fn staying(world: &World, at: (usize, usize)) -> Vec<(String, Pet)> {
    let shop = shop_at(world) == Some(at);
    let house = super::land::house_at(world, at).map(|h| h.plot);
    if !shop && house.is_none() {
        return Vec::new();
    }
    let mut all: Vec<(String, Pet)> = Vec::new();
    for u in world.units.iter().filter(|u| !u.pets.is_empty() && u.hp > 0.0) {
        let home = house_of(world, u).map(|h| h.0);
        if home != house {
            continue;
        }
        let out = (u.pet_out as usize).wrapping_sub(1);
        all.extend(u.pets.iter().enumerate().filter(|(i, _)| *i != out).map(|(_, p)| (u.name.clone(), p.clone())));
    }
    all.truncate(24);
    all
}

// ── Saying which ────────────────────────────────────────────────────────────────────────────

/// What people call them for short, the longer ones first.
const CALLED: [(&str, &str); 40] = [
    ("skateboarding slug", "Skateboard Slug"), ("banana slug", "Skateboard Slug"), ("slug", "Skateboard Slug"), ("chicken to keep", "Rusty Hen"), ("pet chicken", "Rusty Hen"), ("hen", "Rusty Hen"),
    ("bunny rabbit", "Lop Rabbit"), ("bunny", "Lop Rabbit"), ("rabbit", "Lop Rabbit"), ("ginger cat", "Ginger Tabby"), ("orange cat", "Ginger Tabby"), ("tabby", "Ginger Tabby"),
    ("kitten", "Ginger Tabby"), ("kitty", "Ginger Tabby"), ("cat", "Ginger Tabby"), ("puppy", "Porch Hound"), ("doggy", "Porch Hound"), ("doggie", "Porch Hound"), ("pup", "Porch Hound"),
    ("hound", "Porch Hound"), ("dog", "Porch Hound"), ("billy goat", "Pygmy Goat"), ("goat", "Pygmy Goat"), ("trash panda", "Masked Raccoon"), ("racoon", "Masked Raccoon"),
    ("raccoon", "Masked Raccoon"), ("fox", "Red Fox"), ("owl", "Barn Owl"), ("black bear", "Bear Cub"), ("baby bear", "Bear Cub"), ("bear cub", "Bear Cub"), ("bear", "Bear Cub"),
    ("cub", "Bear Cub"), ("jackelope", "Jackalope"), ("jackrabbit", "Jackalope"), ("baby dragon", "Redwood Dragonling"), ("pet dragon", "Redwood Dragonling"), ("dragonling", "Redwood Dragonling"),
    ("dragon", "Redwood Dragonling"), ("puppy dog", "Porch Hound"),
];

/// Things that have an animal in their names and aren't one.
const NOT_ONE: [&str; 24] = [
    "bear cabin", "fox cabin", "owl cabin",
    "hot dog", "hot dogs", "corn dog", "corn dogs", "bear claw", "bear claws", "bear meadow", "golden bear", "goat cheese", "cat burglar", "dog house", "dog tired", "cat nap", "bear hug", "owl creek", "foxes den",
    "shotgun slug", "bear trap", "bear spray", "fox hollow", "dog tag",
];

/// Plain words with a space at each end, and nothing in them that only sounds like an animal.
fn line_of(said: &str) -> String {
    NOT_ONE.iter().fold(format!(" {} ", plain(said)), |s, w| s.replace(&format!(" {w} "), " - "))
}

/// The animal that's named somewhere in what's said, in full or for short, and the words that do.
pub fn breed_in(said: &str) -> Option<(usize, String)> {
    let line = line_of(said);
    for (i, b) in STOCK.iter().enumerate() {
        let name = plain(b.name);
        if line.contains(&format!(" {name} ")) {
            return Some((i, name));
        }
    }
    let many = |w: &str| if w.ends_with('y') { format!("{}ies", &w[..w.len() - 1]) } else if w.ends_with('x') { format!("{w}es") } else { format!("{w}s") };
    let (word, name) = CALLED.iter().filter_map(|(w, n)| [w.to_string(), many(w)].into_iter().find(|w| line.contains(&format!(" {w} "))).map(|w| (w, n))).max_by_key(|f| f.0.len())?;
    Some((STOCK.iter().position(|b| b.name == *name)?, word))
}

/// Which of theirs is meant: by its name, by what it is, or, if they don't say, the one that's out
/// with them or the only one they've got.
pub fn which(u: &Unit, text: &str) -> Result<usize, String> {
    if u.pets.is_empty() {
        return Err(format!("{} doesn't have a pet. {KEEPER} finds homes for them at {SHOP}.", u.name));
    }
    let line = format!(" {} ", plain(text));
    let named = u.pets.iter().enumerate().filter(|(_, p)| line.contains(&format!(" {} ", plain(&p.name)))).max_by_key(|(_, p)| p.name.len());
    if let Some((i, _)) = named {
        return Ok(i);
    }
    let out = (u.pet_out as usize).checked_sub(1).filter(|&i| i < u.pets.len());
    let of = breed_in(text).map(|b| b.0);
    let mut like = (0..u.pets.len()).filter(|&i| of.is_none_or(|b| u.pets[i].breed as usize == b));
    let first = like.next();
    if let (Some(b), None) = (of, first) {
        return Err(format!("{} doesn't have a {}.", u.name, STOCK[b].name));
    }
    let vague = of.is_some() || line.trim().is_empty() || [" pet ", " pets ", " it ", " them ", " animal ", " one "].iter().any(|w| line.contains(w));
    if !vague {
        return Err(format!("{} doesn't have a pet called '{}'.", u.name, text.trim()));
    }
    if let Some(i) = out.filter(|&i| of.is_none_or(|b| u.pets[i].breed as usize == b)) {
        return Ok(i);
    }
    match (first, like.next()) {
        (Some(i), None) => Ok(i),
        _ => {
            let all: Vec<String> = u.pets.iter().map(Pet::full).collect();
            Err(format!("{} has {} pets: {}. Say which.", u.name, all.len(), all.join(", ")))
        }
    }
}

/// A name for a pet as it'll be kept: letters, numbers, spaces and the odd mark, and not too long.
fn tidy(name: &str) -> Result<String, String> {
    let name: String = name.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '.' | '&')).collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || !name.chars().any(char::is_alphanumeric) {
        return Err("Say what to call it.".to_string());
    }
    if name.chars().count() > NAME_LEN {
        return Err(format!("That's a lot to shout across a field. {NAME_LEN} letters at most."));
    }
    let mut cs = name.chars();
    Ok(cs.next().map(|c| c.to_uppercase().chain(cs).collect()).unwrap_or_default())
}

fn taken(u: &Unit, name: &str) -> bool {
    u.pets.iter().any(|p| plain(&p.name) == plain(name))
}

// ── The shop, and Kit ───────────────────────────────────────────────────────────────────────

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (31, 11, 18);
/// The floor behind the counter, in tiles: Kit's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (31.7, 7.2, 48.3, 10.92);
pub(super) const AT_COUNTER: f32 = 10.9;
/// Where people stand to be served.
const IN_FRONT: f32 = 13.7;
/// The board on the counter with the prices, in pixels of the room's picture: left, top, width and height.
pub const PRICE_BOARD: (isize, isize, isize, isize) = (690, 144, 60, 40);
/// The middle of the counter, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 13.0 / ROOM.1);
/// The pens, one to each of [`STOCK`] in order: the left and top of each, in tiles, and how big they are.
pub const PENS: [(isize, isize); 12] = [(2, 5), (12, 5), (2, 15), (12, 15), (59, 5), (69, 5), (59, 15), (69, 15), (59, 25), (69, 25), (59, 35), (69, 35)];
pub const PEN: (isize, isize) = (9, 7);
/// The yard where people's own pets stay, in tiles: left, top, width and height.
pub const YARD: (isize, isize, isize, isize) = (2, 26, 19, 18);

/// Whether this room position is on the price board (give or take a fingertip).
pub fn on_price_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    let (x, y, w, h) = (PRICE_BOARD.0 as f32, PRICE_BOARD.1 as f32, PRICE_BOARD.2 as f32, PRICE_BOARD.3 as f32);
    px >= x - 5.0 && px <= x + w + 5.0 && py >= y - 5.0 && py <= y + h + 5.0
}

/// Or on one of the pens, or the yard.
pub fn on_a_pen(room_x: f32, room_y: f32) -> bool {
    let (tx, ty) = (room_x * ROOM.0, room_y * ROOM.1);
    let on = |x: isize, y: isize, w: isize, h: isize| tx >= x as f32 && tx <= (x + w) as f32 && ty >= y as f32 && ty <= (y + h) as f32;
    PENS.iter().any(|&(x, y)| on(x, y, PEN.0, PEN.1)) || on(YARD.0, YARD.1, YARD.2, YARD.3)
}

pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Kit, in the shop.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

/// Whether a room position is behind the counter.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Kit behind the counter if that isn't where Kit is, or is heading.
pub fn mind_the_animals(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (39.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the animals";
    }
}

const SERVING: &str = "Making the introductions";

/// One tick of Kit at work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_animals(u);
    if !bar::done_there(u, rng, u.home_activity == SERVING) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Minding the animals", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=2 => (anywhere, BEHIND.1 + 0.2 + rng.next_f32() * 0.4, "Weighing out breakfasts"),
            3 => (34.6, AT_COUNTER, "Counting fingers, all still there"),
            4..=5 => (anywhere, 8.6 + rng.next_f32(), "Asking who's a good one"),
            // (Where nothing standing on the counter's in the way.)
            _ => (anywhere.clamp(32.0, 42.6), AT_COUNTER, "Minding the animals"),
        }
    });
}

fn kit_says(world: &mut World, to: &str, lines: &[&str]) {
    if let Some(ki) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let k = &mut world.units[ki];
        (k.home_target_x, k.home_target_y, k.home_activity) = (39.0 / ROOM.0, AT_COUNTER / ROOM.1, SERVING);
        let line = bar::picked(world, lines).to_string();
        let _ = world.push_chat_message(ki, Some(to), &line);
    }
}

/// Goes to the shop if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let taken: Vec<f32> = world.units.iter().filter(|u| u.id != unit_id && in_shop(world, u)).map(|u| u.home_target_x * ROOM.0).collect();
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && u.seat.is_none()) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [38.5, 41.5, 36.0, 44.0, 33.5, 46.5].into_iter().find(|x| !taken.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(38.5);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Being looked over by the animals";
        }
    }
    Ok(text.replace("the The", "The"))
}

/// Out of the shop, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now).map(|t| t.replace("the The", "The"))
}

/// "1 gem", "8 gems"
fn gems_of(n: i64) -> String {
    super::auction::sum(n, true)
}

/// Buys a pet with their `gems`, called `called` (or whatever Kit's been calling it): it goes along
/// with them from there. `text` is what it is, or just "a pet", for the best one they can afford.
pub fn buy(world: &mut World, unit_id: u32, text: &str, called: &str, gems: i64, now: i64) -> Result<Deal, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no pet shop in this world.".to_string());
    }
    let u = &world.units[ui];
    let who = u.name.clone();
    let any = plain(text).split(' ').any(|w| matches!(w, "pet" | "animal" | "pets" | "animals"));
    let i = match breed_in(text) {
        Some((i, _)) => i,
        None if any => (0..STOCK.len()).filter(|&i| STOCK[i].price <= gems).max_by_key(|&i| STOCK[i].price).unwrap_or(0),
        None if text.trim().is_empty() => return Err("Say which animal: Kit has a price board.".to_string()),
        None => return Err(format!("Kit doesn't have a '{}'. Pick one off the price board.", text.trim())),
    };
    let b = &STOCK[i];
    if u.pets.len() >= MOST {
        return Err(format!("{who} has {MOST} pets already, and Kit draws the line there."));
    }
    if gems < b.price {
        return Err(format!("The {} costs {}, and {who} has {}.", b.name, gems_of(b.price), gems_of(gems)));
    }
    let name = if called.trim().is_empty() {
        let n = world.tick_count as usize / 7;
        let given = (0..b.names.len()).map(|k| b.names[(n + k) % b.names.len()]).find(|name| !taken(u, name));
        given.map_or_else(|| (2..).map(|k| format!("{} {k}", b.names[0])).find(|name| !taken(u, name)).unwrap_or_default(), str::to_string)
    } else {
        let name = tidy(called)?;
        if taken(u, &name) {
            return Err(format!("{who} has a pet called {name} already."));
        }
        name
    };
    go(world, unit_id, now)?;
    let u = &mut world.units[ui];
    u.pets.push(Pet { breed: i as u8, name: name.clone() });
    u.pet_out = u.pets.len() as u8;
    let line = [
        format!("Look at that. {name}'s picked you. Took one look."),
        format!("Be good to {name}. I'll know. The others tell me things."),
        format!("Off you go, {name}. No, I'm not crying, it's the hay."),
    ];
    kit_says(world, &who, &line.each_ref().map(String::as_str));
    Ok(Deal { coins: 0, gems: b.price, text: format!("{who} took {name} the {} home for {}. {name} goes wherever {who} goes now.", b.name, gems_of(b.price)) })
}

/// What Kit gives back when one's brought in for good: half what it cost.
pub fn gives(b: &Breed) -> i64 {
    b.price / 2
}

/// Gives one of theirs back to Kit, to find it another home.
pub fn rehome(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<Deal, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no pet shop in this world.".to_string());
    }
    let u = &world.units[ui];
    let (who, i) = (u.name.clone(), which(u, text)?);
    // (Not one or another of them by accident.)
    let sure = u.pets.len() == 1 || breed_in(text).is_some() || format!(" {} ", plain(text)).contains(&format!(" {} ", plain(&u.pets[i].name)));
    if !sure {
        return Err(format!("Say which of {who}'s pets to give back."));
    }
    go(world, unit_id, now)?;
    let u = &mut world.units[ui];
    let pet = u.pets.remove(i);
    let out = u.pet_out as usize;
    u.pet_out = if out == i + 1 { 0 } else if out > i + 1 { out as u8 - 1 } else { out as u8 };
    kit_says(world, &who, &["I'll find somebody. I always do. Sometimes it's me.", "There's a nice couple out on the highway been asking.", "That's alright. Not everybody clicks."]);
    let back = gives(pet.breed());
    let paid = if back > 0 { format!("{who} got {} back.", gems_of(back)) } else { "There's nothing back on one of those.".to_string() };
    Ok(Deal { coins: 0, gems: -back, text: format!("{who} gave {} back to Kit, to find another home. {paid}", pet.full()) })
}

/// Has one of theirs come along with them. (Whichever was out goes back.)
pub fn bring(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let at = kept_at(world, &world.units[ui]);
    let u = &mut world.units[ui];
    let i = which(u, text)?;
    let (pet, who) = (u.pets[i].clone(), u.name.clone());
    if u.pet_out as usize == i + 1 {
        return Ok(format!("{} is right here with {who}.", pet.name));
    }
    let before = with(u).map(|p| p.name.clone());
    u.pet_out = i as u8 + 1;
    let swap = before.map_or(String::new(), |b| format!(" {b} heads back to {at}."));
    Ok(format!("{} comes running and falls in beside {who}.{swap}", pet.full()))
}

/// Sends the one that's with them back to where it stays.
pub fn send_back(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let at = kept_at(world, &world.units[ui]);
    let u = &mut world.units[ui];
    let i = which(u, text)?;
    let (name, who) = (u.pets[i].name.clone(), &u.name);
    if u.pet_out as usize != i + 1 {
        return Err(format!("{name} isn't out with {who}: {name}'s at {at}."));
    }
    u.pet_out = 0;
    Ok(format!("{name} trots off back to {at}, to wait for {}.", u.name))
}

/// Calls one of theirs something else.
pub fn rename(world: &mut World, unit_id: u32, text: &str, called: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    let i = which(u, text)?;
    let name = tidy(called)?;
    let was = u.pets[i].name.clone();
    if plain(&was) != plain(&name) && taken(u, &name) {
        return Err(format!("{} has a pet called {name} already.", u.name));
    }
    u.pets[i].name = name.clone();
    Ok(format!("{was} answers to {name} now. Mostly at mealtimes."))
}

const HEART: &str = "7x6|#e2425c,#ff8fa0|0110110/1211111/1111111/0111110/0011100/0001000";

/// Makes a fuss of one of theirs: the one that's with them, or one that's staying where they are.
pub fn fuss(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &world.units[ui];
    let i = which(u, text)?;
    let pet = u.pets[i].clone();
    let here = u.pet_out as usize == i + 1 || u.inside_home.is_some_and(|at| staying(world, at).iter().any(|(whose, p)| *whose == u.name && p.name == pet.name));
    if !here {
        return Err(format!("{} isn't here: {}'s at {}.", pet.name, pet.name, kept_at(world, u)));
    }
    let u = &mut world.units[ui];
    if u.seat.is_none() && u.inside_home.is_some() {
        u.home_activity = "Making a fuss of a pet";
    }
    let text = format!("{} makes a fuss of {}. {}", u.name, pet.name, pet.breed().likes.replace("{}", &pet.name));
    // (A heart, for a moment. What mood they're in is their own affair.)
    let _ = world.spawn_world_fx(ui, None, "above_me", "float_up", HEART, &[], 0, Some(3));
    Ok(text)
}

/// Whether a line's about going to the pet shop, or something there: what it's called.
pub fn means_shop(line: &str) -> bool {
    ["pet store", "pet shop", "pets store", "pets shop", "muddy paw", "animal shop", "animal store", "critter kit", "kits shop", "to kits", "animal shelter"].iter().any(|w| line.contains(&format!(" {w} ")))
}

#[cfg(test)]
mod tests {
    use super::super::Spot;
    use super::*;
    use crate::world::{Race, Traits};

    const NOW: i64 = 1_790_000_000;

    fn town() -> (World, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = shop_at(&world).unwrap();
        let inside = |world: &mut World, name: &str| {
            let id = world.spawn_unit(Race::Human, x as f32 + 0.5, y as f32 + 3.5, Traits(0)).unwrap();
            let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
            u.name = name.to_string();
            u.inside_home = Some((x, y));
            (u.home_room_x, u.home_room_y) = (0.5, 0.7);
            id
        };
        inside(&mut world, KEEPER);
        let id = inside(&mut world, "Ann");
        (world, id)
    }

    fn unit(w: &World, id: u32) -> &Unit {
        w.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn a_pets_bought_with_gems_and_comes_along() {
        let (mut w, ann) = town();
        assert!(buy(&mut w, ann, "red fox", "", 5, NOW).unwrap_err().contains("costs 6 gems, and Ann has 5 gems"));
        let deal = buy(&mut w, ann, "a fox", "maple syrup", 9, NOW).unwrap();
        assert_eq!((deal.gems, deal.coins), (6, 0));
        assert_eq!(with(unit(&w, ann)).map(Pet::full).as_deref(), Some("Maple syrup the Red Fox"));
        assert!(buy(&mut w, ann, "cat", "Maple Syrup", 9, NOW).unwrap_err().contains("already"));
        // "A pet" is the best there is for the money.
        buy(&mut w, ann, "a pet", "", 3, NOW).unwrap();
        assert_eq!(with(unit(&w, ann)).unwrap().breed().name, "Porch Hound");
        assert!(w.chat_messages.iter().any(|m| m.speaker_name.as_str() == KEEPER), "Kit had something to say");
        // The one that isn't out is at the shop.
        let there = staying(&w, shop_at(&w).unwrap());
        assert_eq!((there.len(), there[0].0.as_str(), there[0].1.name.as_str()), (1, "Ann", "Maple syrup"));
        assert!(bring(&mut w, ann, "maple syrup", NOW).unwrap().contains("comes running"));
        assert_eq!(with(unit(&w, ann)).unwrap().name, "Maple syrup");
        assert!(send_back(&mut w, ann, "the fox", NOW).unwrap().contains(SHOP));
        assert!(with(unit(&w, ann)).is_none());
        assert!(send_back(&mut w, ann, "the fox", NOW).is_err());
    }

    #[test]
    fn theyre_named_and_made_a_fuss_of_and_given_back() {
        let (mut w, ann) = town();
        assert!(fuss(&mut w, ann, "", NOW).unwrap_err().contains("doesn't have a pet"));
        buy(&mut w, ann, "cat", "Biscuit", 50, NOW).unwrap();
        buy(&mut w, ann, "cat", "Gravy", 50, NOW).unwrap();
        buy(&mut w, ann, "goat", "", 50, NOW).unwrap();
        assert!(rename(&mut w, ann, "goat", "Biscuit", NOW).is_err());
        assert!(rename(&mut w, ann, "goat", "", NOW).is_err() && rename(&mut w, ann, "goat", "An extremely long name for a goat", NOW).is_err());
        assert!(rename(&mut w, ann, "goat", "sir eats-a-lot!", NOW).unwrap().contains("Sir eats-a-lot now"));
        assert!(fuss(&mut w, ann, "goat", NOW).unwrap().contains("headbutts"));
        assert_eq!(w.world_fx.len(), 1, "a heart goes up");
        // Which of two cats?
        assert!(bring(&mut w, ann, "the cat", NOW).unwrap_err().contains("Say which"));
        assert!(rehome(&mut w, ann, "pet", NOW).is_err());
        bring(&mut w, ann, "gravy", NOW).unwrap();
        let deal = rehome(&mut w, ann, "Biscuit", NOW).unwrap();
        assert_eq!(deal.gems, -1);
        assert_eq!(with(unit(&w, ann)).unwrap().name, "Gravy", "the one that's out is still out");
        assert_eq!(rehome(&mut w, ann, "gravy", NOW).unwrap().gems, -1);
        assert!(with(unit(&w, ann)).is_none() && unit(&w, ann).pets.len() == 1);
    }

    #[test]
    fn theyre_saved_with_the_world() {
        let (mut w, ann) = town();
        buy(&mut w, ann, "slug", "Zip", 50, NOW).unwrap();
        buy(&mut w, ann, "dragon", "Toast", 50, NOW).unwrap();
        bring(&mut w, ann, "zip", NOW).unwrap();
        let (back, _) = World::from_snapshot_b64_with_speed(&w.to_snapshot_b64_with_speed(1)).unwrap();
        assert_eq!((&unit(&back, ann).pets, unit(&back, ann).pet_out), (&unit(&w, ann).pets, 1));
    }

    #[test]
    fn animals_are_known_by_what_people_call_them() {
        for (said, want) in [
            ("buy a kitten", Some("Ginger Tabby")), ("I'd like two foxes", Some("Red Fox")), ("the baby dragon", Some("Redwood Dragonling")), ("a banana slug please", Some("Skateboard Slug")),
            ("puppies", Some("Porch Hound")), ("Bear Cub", Some("Bear Cub")), ("a hot dog", None), ("drive to Bear Meadow", None), ("buy the golden bear roadster", None), ("a bear claw", None), ("nice day", None),
        ] {
            assert_eq!(breed_in(said).map(|b| STOCK[b.0].name), want, "{said}");
        }
    }

    #[test]
    fn the_board_and_the_pens_are_where_they_say() {
        assert_eq!(STOCK.len(), PENS.len());
        assert!(on_price_board((PRICE_BOARD.0 as f32 + 20.0) / 1280.0, (PRICE_BOARD.1 as f32 + 20.0) / 800.0));
        assert!(!on_price_board(0.5, 0.9) && on_a_pen(4.0 / 80.0, 8.0 / 50.0) && !on_a_pen(0.5, 0.5));
        for (i, a) in PENS.iter().enumerate() {
            for b in &PENS[i + 1..] {
                assert!((a.0 - b.0).abs() >= PEN.0 || (a.1 - b.1).abs() >= PEN.1);
            }
        }
        // Everything's smaller than whoever's buying it.
        for b in &STOCK {
            for n in 0..FRAMES {
                let p = b.frame(n);
                assert!(p.height as f32 * b.per_px < 0.9 * super::super::scale::PERSON, "{}", b.name);
            }
        }
    }

    #[test]
    fn a_pet_waits_at_its_owners_house_if_theres_one() {
        use super::super::land::{Holding, Home};
        let (mut w, ann) = town();
        buy(&mut w, ann, "cat", "Biscuit", 50, NOW).unwrap();
        let lot = super::super::land::plots_in(Spot::TOWN).next().unwrap();
        let home = Home { plan: 0, wall: 0, roof: 0, name: "Ann's Place".into(), ready: NOW };
        w.land.held.push(Holding { plot: lot.code, owner: "ann".into(), owner_name: "Ann".into(), home: Some(home), up: false, locked: false, garage: 0, hung: Vec::new() });
        w.units.iter_mut().find(|u| u.id == ann).unwrap().who = "ann".into();
        assert_eq!(kept_at(&w, unit(&w, ann)), "Ann's Place");
        assert!(send_back(&mut w, ann, "biscuit", NOW).unwrap().contains("Ann's Place"));
        assert!(staying(&w, shop_at(&w).unwrap()).is_empty());
        assert_eq!(staying(&w, (lot.x, lot.y)).len(), 1);
    }
}
