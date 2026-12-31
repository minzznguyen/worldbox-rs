//! Redwood Coffee: Lovely Linda stands behind the bar and sells coffee, cakes and lunch for coins.
//! What's on her menu is kept with the General Store's food ([`super::grocer::STOCK`], everything
//! from [`super::grocer::GROCERIES`] on), and is bought, carried and eaten the same way. This is
//! what's hers alone: where she stands, what she says, what people call things, and the pictures.

use super::bar::{self, plain, ROOM};
use super::{seats, Canvas};
use crate::world::{Unit, World};

/// The café's name in the town plan.
pub const SHOP: &str = "Redwood Coffee";
/// Who keeps it.
pub const KEEPER: &str = "Lovely Linda";

/// The bar, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (24, 9, 32);
/// The floor between the shelves and the bar, in tiles: Linda's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (24.7, 6.6, 55.3, 8.92);
pub(super) const AT_COUNTER: f32 = 8.9;
/// Where customers stand to be served: between the bar and its stools.
const IN_FRONT: f32 = 12.3;
/// The two chalkboards over the bar, and the pastry case on it, in pixels of the room's picture:
/// left, top, width and height.
pub const CHALKBOARDS: [(isize, isize, isize, isize); 2] = [(484, 2, 56, 50), (744, 2, 100, 50)];
const PASTRY_CASE: (isize, isize, isize, isize) = (672, 144, 128, 16);
/// The middle of the bar, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (39.5 / ROOM.0, 10.0 / ROOM.1);

/// Whether this room position is on something that says what she sells: a chalkboard, or the
/// pastries (give or take a fingertip).
pub fn on_the_menu(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    CHALKBOARDS.into_iter().chain([PASTRY_CASE]).any(|(x, y, w, h)| {
        px >= x as f32 - 5.0 && px <= (x + w) as f32 + 5.0 && py >= y as f32 - 5.0 && py <= (y + h) as f32 + 5.0
    })
}

/// Where the café is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Linda, in her own café.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

// ── Asking for it ───────────────────────────────────────────────────────────────────────────

/// What people call the place, and her.
const PLACE: [&str; 12] =
    ["redwood coffee", "redwood cafe", "coffee shop", "coffee house", "coffeeshop", "coffee bar", "coffee place", "cafe", "café", "barista", "lindas", "linda"];

/// Whether what's said is about the café.
pub fn meant(said: &str) -> bool {
    let line = format!(" {} ", plain(said));
    PLACE.iter().any(|p| line.contains(&format!(" {} ", p)))
}

/// What people call things on her menu for short, the longer ones first.
pub(super) const CALLED: [(&str, &str); 28] = [
    ("lindas pick", "Lavender Oat Latte"), ("lavender", "Lavender Oat Latte"), ("oat latte", "Lavender Oat Latte"), ("oat milk latte", "Lavender Oat Latte"),
    ("latte", "Velvet Latte"), ("cappuccino", "Velvet Latte"), ("flat white", "Velvet Latte"), ("mocha", "Redwood Mocha"), ("iced coffee", "Cold Brew"),
    ("coldbrew", "Cold Brew"), ("espresso", "Double Espresso"), ("hot chocolate", "Hot Cocoa"), ("cocoa", "Hot Cocoa"), ("cup of joe", "Drip Coffee"), ("americano", "Drip Coffee"),
    ("coffee", "Drip Coffee"), ("tea", "Garden Tea"), ("muffin", "Blueberry Muffin"), ("scone", "Lemon Scone"), ("brownie", "Fudge Brownie"), ("avocado", "Avocado Toast"),
    ("avo toast", "Avocado Toast"), ("toast", "Avocado Toast"), ("toastie", "Grilled Cheese"), ("cheese sandwich", "Grilled Cheese"), ("soup", "Tomato Soup"),
    ("burrito", "Breakfast Burrito"), ("almond", "Almond Croissant"),
];

/// And what means one thing at the General Store and another here.
pub(super) const CALLED_HERE: [(&str, &str); 5] =
    [("croissant", "Almond Croissant"), ("bread", "Banana Bread"), ("banana", "Banana Bread"), ("sandwich", "Grilled Cheese"), ("cheese", "Grilled Cheese")];

pub(super) const BREWED: &str = "Coffee, tea and cocoa";
pub(super) const OVEN: &str = "Out of the oven";
pub(super) const LUNCH: &str = "Breakfast and lunch";

/// What people ask for here when they don't mind which, and the part of the menu it's under.
pub(super) const ANY: [(&str, &str); 11] = [
    ("drink", BREWED), ("pastry", OVEN), ("pastrie", OVEN), ("cake", OVEN), ("treat", OVEN), ("snack", OVEN), ("dessert", OVEN), ("lunch", LUNCH), ("breakfast", LUNCH),
    ("meal", LUNCH), ("food", LUNCH),
];

/// A line with the café's own name taken out: nobody going "to the coffee shop" is after a coffee.
pub(super) fn without_the_place(line: &str) -> String {
    PLACE.iter().filter(|p| p.contains("coffee")).fold(line.to_string(), |l, p| l.replace(&format!(" {} ", p), " "))
}

// ── Linda ───────────────────────────────────────────────────────────────────────────────────

/// Whether a room position is behind the bar.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Linda behind the bar if she's anywhere else, and heading nowhere else.
pub fn mind_the_cafe(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (38.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the counter";
    }
}

/// The nearest place along the bar where nothing standing on it hides her.
fn in_view(x: f32) -> f32 {
    x.clamp(BEHIND.0, BEHIND.2)
}

/// How far along the bar (in tiles) each customer at it is, on a stool or on their feet.
fn at_the_counter(world: &World) -> Vec<f32> {
    let here = |u: &&Unit| u.hp > 0.0 && u.name != KEEPER && in_shop(world, u);
    let at = world.units.iter().filter(here).map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1));
    at.filter(|&(x, y)| y > COUNTER_TILES.1 as f32 && y < IN_FRONT + 2.5 && x > BEHIND.0 && x < BEHIND.2).map(|(x, _)| x).collect()
}

const SERVE: &str = "Making somebody's order";

/// One tick of Linda about her work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let guests = at_the_counter(world);
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_cafe(u);
    if !bar::done_there(u, rng, u.home_activity == SERVE) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Drawing hearts in the foam", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=3 if !guests.is_empty() => (in_view(guests[rng.range_usize(guests.len())]), AT_COUNTER, "Explaining the means of production"),
            0..=1 => (25.4 + rng.next_f32() * 4.0, BEHIND.1 + rng.next_f32() * 0.4, "Choosing the beans"),
            2 => (28.2, AT_COUNTER, "Pulling a shot"),
            3 => (33.2, AT_COUNTER, "Steaming the oat milk"),
            4 => (46.0, AT_COUNTER, "Filling the pastry case"),
            5 => (53.8, AT_COUNTER, "Counting the tip jar"),
            6 => (in_view(anywhere), 8.0 + rng.next_f32() * 0.8, "Wiping down the bar"),
            _ => (in_view(anywhere), AT_COUNTER, "Drawing hearts in the foam"),
        }
    });
}

/// She says it across the bar, and gets on with the order.
pub(super) fn linda_says(world: &mut World, to: &str, line: String) {
    if let Some(li) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let l = &mut world.units[li];
        (l.home_target_x, l.home_target_y, l.home_activity) = (38.0 / ROOM.0, AT_COUNTER / ROOM.1, SERVE);
        let _ = world.push_chat_message(li, Some(to), &line);
    }
}

pub(super) const PATTER: [&str; 5] = [
    "Tip jar's for the workers. I am the workers.",
    "I drew a heart in it. Ironically.",
    "That's surplus value you're holding.",
    "Careful, it's hot. Like the class struggle.",
    "No, my thesis isn't out yet.",
];

/// Goes to the café if they aren't there already, and up to the bar (or stays sitting down, if
/// they are: she'll bring it over).
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?.replace(" the Redwood", " Redwood");
    // (Where the others are off to, not where they've got to: two can come in together.)
    let others = world.units.iter().filter(|u| u.id != unit_id && u.name != KEEPER && in_shop(world, u));
    let places: Vec<f32> = others.map(|u| (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1)).filter(|p| (p.1 - IN_FRONT).abs() < 0.6).map(|p| p.0).collect();
    let sat = world.units.iter().any(|u| u.id == unit_id && seats::seat_of(world, u).is_some());
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && !sat) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.5..IN_FRONT + 0.4).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = STAND.into_iter().find(|x| !places.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(STAND[0]);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Ordering at the bar";
        }
    }
    Ok(text)
}

/// Places to stand at the bar, clear of the stools.
const STAND: [f32; 6] = [39.5, 35.5, 51.5, 43.5, 47.5, 31.5];

// ── Pictures ────────────────────────────────────────────────────────────────────────────────

/// A 16 x 16 picture of something on the menu, as pixel art.
pub(super) fn draw(name: &str) -> String {
    // 1 outline, 2 the thing itself, 3 its light side, 4 its dark side, 5 leaf, 6 crust, 7 white,
    // 8 and 9 whatever else
    let look = |colors: [&'static str; 5]| Canvas::new(16, 16, &["#1c1418", colors[0], colors[1], colors[2], "#5f9e3f", "#7a4a26", "#fff8e8", colors[3], colors[4]]);
    // (A mug with a handle, and what's in it.)
    let mug = |c: &mut Canvas, inside: u8| {
        c.rect(11, 7, 3, 5, 2);
        c.rect(11, 8, 2, 3, 0);
        c.rect(3, 5, 8, 9, 2);
        c.vline(4, 6, 12, 3);
        c.vline(10, 6, 13, 4);
        c.hline(4, 9, 13, 4);
        c.hline(3, 10, 5, 3);
        c.hline(4, 9, 6, inside);
    };
    let steam = |c: &mut Canvas, xs: [isize; 2]| {
        for x in xs {
            c.vline(x, 2, 3, 7);
            c.set(x + 1, 1, 7);
        }
    };
    // (A tall glass, with ice or cream on top.)
    let glass = |c: &mut Canvas| {
        c.rect(4, 4, 8, 11, 8);
        c.rect(5, 5, 6, 9, 2);
        c.vline(5, 6, 13, 3);
        c.vline(10, 6, 13, 4);
    };
    let mut c;
    match name {
        "Drip Coffee" => {
            c = look(["#efe6d4", "#ffffff", "#c4b496", "#4a2a18", "#2f7a52"]);
            mug(&mut c, 8);
            c.rect(5, 8, 4, 4, 9);
            c.vline(7, 8, 11, 7);
            steam(&mut c, [5, 8]);
        }
        "Double Espresso" => {
            c = look(["#a85ac8", "#d79af0", "#74348e", "#3a1f12", "#d89a4e"]);
            c.rect(10, 8, 3, 3, 2);
            c.set(11, 9, 0);
            c.rect(4, 7, 6, 5, 2);
            c.vline(4, 7, 10, 3);
            c.vline(9, 8, 11, 4);
            c.hline(4, 9, 7, 9);
            c.hline(5, 8, 7, 8);
            c.hline(1, 13, 13, 7);
            c.hline(3, 11, 14, 4);
            c.set(12, 12, 6);
            steam(&mut c, [5, 7]);
        }
        "Velvet Latte" => {
            // Seen from above, with her heart in the foam
            c = look(["#d2945a", "#edbd84", "#a4683a", "#f7ead2", "#8a55a8"]);
            c.circle(7.0, 8.2, 6.2, 6.0, 9);
            c.rect(12, 7, 3, 3, 9);
            c.circle(7.0, 8.0, 4.9, 4.7, 4);
            c.circle(7.0, 8.0, 4.4, 4.2, 2);
            c.rect(4, 6, 3, 3, 8);
            c.rect(8, 6, 3, 3, 8);
            c.hline(5, 9, 8, 8);
            c.hline(5, 9, 9, 8);
            c.hline(6, 8, 10, 8);
            c.set(7, 11, 8);
            c.set(7, 6, 2);
            c.set(7, 7, 8);
        }
        "Redwood Mocha" => {
            c = look(["#6b3a20", "#94583a", "#43220f", "#c9dde4", "#a33a34"]);
            glass(&mut c);
            c.rect(5, 6, 6, 2, 3);
            c.circle(7.5, 3.6, 3.6, 2.2, 7);
            c.circle(8.0, 1.8, 1.8, 1.4, 7);
            for (x, y) in [(5, 4), (7, 2), (9, 3), (8, 4)] {
                c.set(x, y, 4);
            }
            c.set(8, 0, 9);
        }
        "Cold Brew" => {
            c = look(["#3c2014", "#6a4028", "#241009", "#c9dde4", "#3f8f62"]);
            glass(&mut c);
            c.vline(10, 0, 5, 9);
            c.rect(6, 5, 2, 2, 8);
            c.rect(8, 7, 2, 2, 8);
            c.rect(6, 9, 2, 2, 3);
            c.hline(5, 9, 4, 3);
        }
        "Lavender Oat Latte" => {
            // To go, with a sprig in it
            c = look(["#f1e6d0", "#ffffff", "#c8b491", "#a878d8", "#7a4cae"]);
            for (k, x) in [(0isize, 4isize), (1, 4), (2, 5)] {
                c.rect(x, 5 + k * 3, 8 - k.min(1) - k / 2 * 2, 4, 2);
            }
            c.hline(3, 12, 4, 7);
            c.hline(3, 12, 5, 4);
            c.rect(4, 7, 8, 5, 8);
            c.vline(11, 7, 11, 9);
            c.rect(7, 8, 2, 2, 7);
            c.line(11, 4, 13, 1, 5);
            for (x, y) in [(12, 0), (13, 0), (14, 1), (12, 2), (14, 3)] {
                c.set(x, y, 8);
            }
        }
        "Hot Cocoa" => {
            c = look(["#c8372f", "#ee6f5c", "#8e2220", "#5a3018", "#ffe9ef"]);
            mug(&mut c, 8);
            c.rect(4, 4, 3, 3, 7);
            c.rect(7, 4, 3, 2, 9);
            c.vline(5, 1, 2, 7);
            c.set(6, 0, 7);
            c.rect(6, 9, 3, 2, 7);
        }
        "Garden Tea" => {
            c = look(["#8fc3a4", "#c4e6d0", "#5e9478", "#c98a34", "#f3d36a"]);
            mug(&mut c, 8);
            c.vline(8, 6, 8, 7);
            c.rect(7, 9, 3, 3, 9);
            c.set(8, 10, 5);
            steam(&mut c, [4, 7]);
        }
        "Blueberry Muffin" => {
            c = look(["#e0ac5e", "#f7d694", "#b57c34", "#4a5bb0", "#8ab4d8"]);
            c.circle(7.5, 6.0, 6.0, 4.2, 2);
            c.circle(6.0, 4.6, 3.0, 1.8, 3);
            c.hline(2, 13, 8, 4);
            for (k, y) in (9..14isize).enumerate() {
                let k = k as isize / 2;
                c.hline(3 + k, 12 - k, y, 9);
            }
            for x in [5, 7, 10] {
                c.vline(x, 9, 13, 7);
            }
            for (x, y) in [(4, 6), (8, 3), (10, 6), (7, 6)] {
                c.rect(x, y, 2, 2, 8);
            }
        }
        "Banana Bread" => {
            c = look(["#dba657", "#f2cd88", "#a56b28", "#f8e9a8", "#6b3d1c"]);
            c.rect(2, 5, 12, 9, 6);
            c.circle(7.5, 5.0, 6.2, 2.8, 6);
            c.rect(3, 5, 10, 8, 2);
            c.circle(7.5, 5.4, 5.0, 2.0, 2);
            c.circle(7.5, 8.6, 2.8, 2.6, 8);
            c.circle(7.5, 8.6, 1.4, 1.3, 3);
            for (x, y) in [(4, 6), (11, 6), (4, 11), (11, 11), (7, 8)] {
                c.set(x, y, 9);
            }
        }
        "Lemon Scone" => {
            c = look(["#e6bd76", "#f9e0aa", "#b98540", "#fff2b0", "#f2d23a"]);
            for k in 0..9isize {
                let half = 2 + k * 5 / 8;
                c.hline(7 - half, 8 + half, 3 + k, 2);
            }
            c.rect(1, 11, 14, 3, 4);
            c.hline(2, 13, 11, 2);
            for (x0, x1, y) in [(5, 10, 4), (4, 9, 6), (6, 12, 8), (3, 7, 9)] {
                c.hline(x0, x1, y, 7);
            }
            for (x, y) in [(7, 5), (10, 7), (5, 8), (9, 10)] {
                c.set(x, y, 9);
            }
        }
        "Almond Croissant" => {
            c = look(["#cf8a3a", "#f1be72", "#925420", "#f6e4c2", "#fff8e8"]);
            c.circle(7.6, 9.0, 6.6, 5.0, 2);
            c.circle(7.6, 12.6, 3.8, 3.6, 0);
            for (x, y0, y1) in [(4, 6, 9), (7, 4, 8), (10, 5, 8), (13, 8, 11)] {
                c.vline(x, y0, y1, 4);
            }
            for (x, y) in [(5, 5), (8, 5), (11, 6), (2, 9), (6, 8), (9, 7)] {
                c.hline(x, x + 1, y, 8);
            }
            for (x, y) in [(3, 7), (6, 4), (9, 4), (12, 7)] {
                c.set(x, y, 7);
            }
        }
        "Fudge Brownie" => {
            c = look(["#5c3018", "#8a5230", "#341708", "#d7a868", "#2a120a"]);
            c.rect(2, 6, 12, 8, 4);
            c.rect(2, 4, 12, 6, 2);
            c.hline(2, 13, 4, 3);
            for (x, y) in [(4, 6), (8, 5), (11, 7), (6, 8)] {
                c.hline(x, x + 1, y, 8);
            }
            for (x, y) in [(3, 8), (7, 7), (10, 5), (12, 9)] {
                c.set(x, y, 3);
            }
            c.hline(4, 6, 12, 2);
            c.hline(9, 11, 11, 2);
        }
        "Avocado Toast" => {
            c = look(["#8fbf4a", "#c4e07c", "#5f8f2e", "#d9a050", "#d23a30"]);
            c.rect(2, 3, 12, 11, 6);
            c.rect(3, 4, 10, 9, 8);
            c.circle(7.5, 8.2, 4.4, 4.0, 2);
            c.circle(6.0, 6.8, 2.0, 1.6, 3);
            for (x, y) in [(9, 6), (6, 10), (10, 9)] {
                c.rect(x, y, 2, 2, 9);
            }
            for (x, y) in [(5, 8), (8, 8), (8, 11), (11, 7)] {
                c.set(x, y, 7);
            }
        }
        "Grilled Cheese" => {
            // Cut corner to corner, and pulled apart
            c = look(["#dc9e48", "#f3c67e", "#a2662a", "#ffb52e", "#ffd970"]);
            for k in 0..9isize {
                c.hline(1, 1 + k, 3 + k, 2);
                c.hline(14 - k, 14, 12 - k, 2);
            }
            for k in 0..8isize {
                c.set(2 + k, 4 + k, 6);
                c.set(13 - k, 11 - k, 6);
            }
            for (x, y) in [(2, 7), (3, 9), (5, 10), (12, 5), (10, 4), (12, 8)] {
                c.set(x, y, 4);
            }
            c.rect(1, 12, 9, 2, 8);
            c.rect(6, 13, 9, 2, 8);
            c.hline(2, 8, 12, 9);
            c.hline(8, 13, 13, 9);
        }
        "Tomato Soup" => {
            c = look(["#e4532e", "#ff8a58", "#b03418", "#7a4c9a", "#a878c8"]);
            c.circle(7.5, 7.4, 6.6, 3.2, 9);
            c.circle(7.5, 7.4, 5.4, 2.2, 2);
            c.hline(5, 8, 6, 3);
            for (k, y) in (9..14isize).enumerate() {
                let k = k as isize;
                c.hline(1 + k, 14 - k, y, 8);
            }
            c.hline(2, 5, 10, 9);
            c.hline(4, 11, 14, 8);
            c.rect(8, 7, 2, 1, 5);
            c.set(9, 6, 5);
            c.hline(5, 6, 8, 7);
            steam(&mut c, [5, 9]);
        }
        _ => {
            // Breakfast Burrito, in foil, with a bite's worth showing
            c = look(["#ecd2a0", "#fbeccb", "#c49a5c", "#c3ccd4", "#f3bf3a"]);
            for k in 0..9isize {
                c.rect(8 - k * 2 / 3, 2 + k, 6, 4, if k < 4 { 2 } else { 8 });
            }
            c.hline(9, 13, 2, 9);
            c.hline(8, 13, 3, 9);
            for (x, y, v) in [(9, 2, 5), (11, 3, 6), (12, 2, 5), (10, 3, 7)] {
                c.set(x, y, v);
            }
            for (x, y) in [(8, 5), (7, 6), (9, 4)] {
                c.set(x, y, 3);
            }
            for (x, y) in [(5, 9), (4, 11), (7, 10), (6, 12)] {
                c.set(x, y, 7);
            }
            for (x, y) in [(12, 5), (11, 6)] {
                c.set(x, y, 4);
            }
        }
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

#[cfg(test)]
mod tests {
    use super::super::grocer;
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    /// The town with Linda moved in, and a customer.
    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let li = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, li).unwrap();
        let linda = sched.register_character(&mut world, "linda".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![]).unwrap().unit_id;
        sched.set_routine("linda", residents::routine(li)).unwrap();
        residents::move_in(&mut world, linda, li);
        let guest = sched.register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, linda, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    fn has(world: &World, id: u32) -> Vec<(&'static str, u16)> {
        grocer::carried(unit(world, id)).into_iter().map(|(i, n)| (grocer::STOCK[i].name, n)).collect()
    }

    #[test]
    fn linda_is_always_behind_the_bar() {
        let (mut world, mut sched, linda, guest) = town();
        let (sx, sy) = shop_at(&world).unwrap();
        let plane = world.interior_plane(sx, sy).unwrap();
        for i in 0..=30 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 30.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "{x} {y}");
            }
        }
        for x in STAND {
            assert!(plane.is_ground_norm(x / ROOM.0, IN_FRONT / ROOM.1), "{x}");
        }
        go(&mut world, guest, NOW).unwrap();
        let mut been = std::collections::BTreeSet::new();
        for i in 0..6000 {
            sched.step(&mut world, NOW + i / 10, 600);
            world.tick();
            let u = unit(&world, linda);
            assert!(in_shop(&world, u) && behind(u.home_room_x, u.home_room_y), "{} {}", u.home_room_x, u.home_room_y);
            been.insert(u.home_activity);
        }
        assert!(been.len() >= 4, "{been:?}");
        let g = unit(&world, guest);
        assert!((g.home_room_y * ROOM.1 - IN_FRONT).abs() < 1.0, "the customer's at {} {}", g.home_room_x * ROOM.0, g.home_room_y * ROOM.1);
    }

    #[test]
    fn whats_on_the_menu_is_bought_carried_and_drunk() {
        let (mut world, _, _, guest) = town();
        assert!(grocer::buy(&mut world, guest, "a mocha", 2, 9, NOW).unwrap_err().contains("That's 10 coins"));
        let got = grocer::buy(&mut world, guest, "a latte please", 2, 50, NOW).unwrap();
        assert_eq!((got.cost, has(&world, guest)), (8, vec![("Velvet Latte", 2)]), "{}", got.text);
        assert!(in_shop(&world, unit(&world, guest)));
        // In here, a croissant's one of hers, and so is a bite to eat; but an apple's still Gwen's.
        assert!(grocer::buy(&mut world, guest, "a croissant", 1, 50, NOW).unwrap().text.contains("Almond Croissant"));
        let i = grocer::carried(unit(&world, guest)).len();
        grocer::buy(&mut world, guest, "food", 1, 50, NOW).unwrap();
        assert!(grocer::carried(unit(&world, guest))[i].0 >= grocer::GROCERIES && in_shop(&world, unit(&world, guest)));
        assert!(grocer::buy(&mut world, guest, "a gold bar", 1, 50, NOW).unwrap_err().contains("Linda doesn't"));
        // It does them good, wherever they are
        let u = world.units.iter_mut().find(|u| u.id == guest).unwrap();
        u.hp = u.max_hp - 50.0;
        let text = grocer::eat(&mut world, guest, "latte", NOW).unwrap();
        assert!(text.contains("drank the Velvet Latte. 10 health back. 1 left."), "{text}");
        // (They only have the one kind of croissant, so that's the one.)
        assert!(grocer::eat(&mut world, guest, "Butter Croissant", NOW).unwrap().contains("ate the Almond Croissant"));
        grocer::buy(&mut world, guest, "an apple", 1, 50, NOW).unwrap();
        assert!(grocer::in_shop(&world, unit(&world, guest)));
        assert!(grocer::buy(&mut world, guest, "a croissant", 1, 50, NOW).unwrap().text.contains("Butter Croissant"));
        assert!(grocer::buy(&mut world, guest, "a croissant from the cafe", 1, 50, NOW).unwrap().text.contains("Almond Croissant"));
    }

    #[test]
    fn two_who_come_in_together_dont_stand_on_each_other() {
        let (mut world, mut sched, _, guest) = town();
        let other = sched.register_character(&mut world, "other".into(), "player-2".into(), "Other".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        for id in [guest, other] {
            assert!(go(&mut world, id, NOW).unwrap().contains("went into Redwood Coffee"));
        }
        assert!((unit(&world, guest).home_target_x - unit(&world, other).home_target_x).abs() * ROOM.0 > 1.5);
    }

    #[test]
    fn somebody_sitting_down_is_served_where_they_are() {
        let (mut world, _, _, guest) = town();
        go(&mut world, guest, NOW).unwrap();
        seats::take_any(&mut world, guest, "stool").unwrap();
        let seat = unit(&world, guest).seat;
        grocer::buy(&mut world, guest, "coffee", 1, 50, NOW).unwrap();
        assert!(seat.is_some() && unit(&world, guest).seat == seat);
    }

    #[test]
    fn the_chalkboards_tell_the_truth() {
        let price = |name: &str| grocer::STOCK.iter().find(|f| f.name == name).unwrap().price;
        // (As they're chalked up in `build_redwood_coffee`.)
        for (name, coins) in [("Velvet Latte", 4), ("Redwood Mocha", 5), ("Hot Cocoa", 3), ("Garden Tea", 2), ("Lavender Oat Latte", 6)] {
            assert_eq!(price(name), coins, "{name}");
        }
        for (called, name) in CALLED {
            assert_eq!(grocer::named_in(called).map(|i| grocer::STOCK[i].name), Some(name), "{called}");
        }
        for (called, name) in CALLED_HERE {
            assert_eq!(grocer::named_here(called, true).map(|i| grocer::STOCK[i].name), Some(name), "{called}");
        }
        assert!(meant("the café, please") && meant("the cafe, please"));
        assert!(grocer::named_in("walk to the coffee shop").is_none() && !meant("buy a coffee"));
        assert!(on_the_menu(500.0 / 1280.0, 20.0 / 800.0) && on_the_menu(700.0 / 1280.0, 150.0 / 800.0) && !on_the_menu(0.5, 0.5));
    }
}
