//! The grocer at the General Store: Gwen stands behind the counter and sells things to eat and drink
//! (nothing stronger than lemonade) for coins. What's bought goes in the inventory, and can be eaten
//! anywhere; it does some good (health back).
//!
//! What Lovely Linda sells at Redwood Coffee ([`super::cafe`]) is food like any other, so it's kept
//! here with the rest, and bought and eaten the same way. So are the cigarettes Gwen keeps behind the
//! counter, except that they're smoked ([`super::smokes`]).
//!
//! The coins are the caller's business, as at the bar ([`super::bar`]).

use std::sync::OnceLock;

use super::bar::{self, plain, Order, ROOM};
use super::{cafe, smokes, Canvas};
use crate::world::{ItemRarity, Unit, World};

/// The store's name in the town plan.
pub const SHOP: &str = "General Store";
/// Who keeps it.
pub const KEEPER: &str = "Grocer Gwen";

/// The most of one thing sold in one go, and the most of one that can be carried.
pub const MAX_BOUGHT: u16 = 12;
const MAX_CARRIED: u16 = 64;

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (25, 10, 17);
/// The floor between the shelves and the counter, in tiles: Gwen's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (25.7, 6.6, 41.3, 9.92);
pub(super) const AT_COUNTER: f32 = 9.9;
/// Where customers stand to be served.
const IN_FRONT: f32 = 12.7;
/// The till, in tiles from the left.
pub const TILL: isize = 40;
/// The price board standing on the counter, in pixels of the room's picture: left, top, width and
/// height.
pub const PRICE_BOARD: (isize, isize, isize, isize) = (590, 133, 48, 35);
/// The middle of the counter, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (33.5 / ROOM.0, 11.0 / ROOM.1);

/// Whether this room position is on the price board (give or take a fingertip).
pub fn on_price_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    let (x, y, w, h) = (PRICE_BOARD.0 as f32, PRICE_BOARD.1 as f32, PRICE_BOARD.2 as f32, PRICE_BOARD.3 as f32);
    px >= x - 5.0 && px <= x + w + 5.0 && py >= y - 5.0 && py <= y + h + 5.0
}

/// Or on the baskets of fruit and vegetables, or the shelves behind her.
pub fn on_the_shelves(room_x: f32, room_y: f32) -> bool {
    let (x, y) = (room_x * ROOM.0, room_y * ROOM.1);
    (2.5..19.5).contains(&x) && (8.0..17.5).contains(&y) || (2.0..47.0).contains(&x) && (0.5..5.5).contains(&y)
}

#[derive(Debug, Clone, Copy)]
pub struct Food {
    pub name: &'static str,
    /// The part of the list it's under.
    pub kind: &'static str,
    /// In coins.
    pub price: i64,
    /// How much health it puts back.
    pub heals: u8,
    pub note: &'static str,
    /// Whether it's drunk and not eaten.
    pub drunk: bool,
    /// Or smoked, and neither.
    pub smoked: bool,
    /// How many there are for the price.
    pub comes: u16,
}

const fn food(kind: &'static str, name: &'static str, price: i64, heals: u8, note: &'static str) -> Food {
    Food { name, kind, price, heals, note, drunk: false, smoked: false, comes: 1 }
}

const fn sip(kind: &'static str, name: &'static str, price: i64, heals: u8, note: &'static str) -> Food {
    Food { name, kind, price, heals, note, drunk: true, smoked: false, comes: 1 }
}

const FRESH: &str = "Fruit and vegetables";
const BAKED: &str = "Fresh bread and cakes";
const DELI: &str = "Meat, eggs and dairy";
const SHELF: &str = "Pantry and treats";

/// How many of the things below are Gwen's: the rest are on Linda's menu.
pub const GROCERIES: usize = 25;

/// Whether it's the café that sells this.
pub fn from_the_cafe(idx: usize) -> bool {
    idx >= GROCERIES
}

/// Who sells it, and where.
pub fn seller(idx: usize) -> (&'static str, &'static str) {
    if from_the_cafe(idx) { ("Linda", cafe::SHOP) } else { ("Gwen", SHOP) }
}

pub const STOCK: [Food; GROCERIES + 17] = [
    food(FRESH, "Orchard Apple", 2, 6, "Crisp. Keeps doctors at a distance."),
    food(FRESH, "Sunset Orange", 2, 6, "Peels itself, nearly."),
    food(FRESH, "Bunch of Bananas", 3, 8, "Best before Thursday."),
    food(FRESH, "Wild Strawberries", 4, 10, "Picked this morning, if the birds left any."),
    food(FRESH, "Garden Carrot", 1, 4, "Still has its hair on."),
    food(FRESH, "Buttered Corn", 3, 8, "Eat it like a typewriter."),
    food(BAKED, "Sourdough Loaf", 5, 14, "The starter is older than the store."),
    food(BAKED, "Cinnamon Bun", 4, 10, "Sticky fingers guaranteed."),
    food(BAKED, "Blackberry Pie", 9, 22, "A whole one. Nobody's counting slices."),
    food(BAKED, "Pink Doughnut", 3, 7, "The hole is free."),
    food(BAKED, "Butter Croissant", 3, 7, "Mostly butter. Some croissant."),
    food(BAKED, "Salted Pretzel", 3, 7, "Tied by hand, and never the same way twice."),
    food(DELI, "Cheddar Wedge", 6, 15, "Sharp enough to answer back."),
    food(DELI, "Boiled Eggs", 4, 11, "Two of them. They come as a pair."),
    food(DELI, "Smoked Ham", 14, 32, "Hung over the counter since spring."),
    food(DELI, "Camp Sausages", 8, 20, "Good over a fire. Good cold, too."),
    food(DELI, "Crab Sandwich", 11, 26, "Straight up from the coast."),
    sip(DELI, "Bottle of Milk", 3, 9, "From the cows at Cattle Ranch."),
    food(SHELF, "Tin of Beans", 3, 9, "Feeds one. Warns everybody."),
    food(SHELF, "Wildflower Honey", 7, 16, "The bees were asked this time."),
    food(SHELF, "Trail Mix", 4, 11, "Nuts, raisins, and one thing nobody can name."),
    food(SHELF, "Peppered Jerky", 6, 15, "Chews back."),
    food(SHELF, "Dark Chocolate", 4, 9, "Half of it never makes it out of the store."),
    sip(SHELF, "Fresh Lemonade", 3, 8, "Sour, then sweet, then gone."),
    Food { name: smokes::NAME, kind: "Kept behind the counter", price: 10, heals: 0, note: "Ten to a pack. Each one costs a little health.", drunk: false, smoked: true, comes: 10 },
    // Linda's, at Redwood Coffee (some of it's chalked up over her bar)
    sip(cafe::BREWED, "Drip Coffee", 2, 5, "Black, honest, and refilled without asking."),
    sip(cafe::BREWED, "Double Espresso", 3, 8, "Two sips. You'll hear colors."),
    sip(cafe::BREWED, "Velvet Latte", 4, 10, "Comes with a heart in the foam. Ironically."),
    sip(cafe::BREWED, "Redwood Mocha", 5, 13, "As tall as the trees, nearly."),
    sip(cafe::BREWED, "Cold Brew", 4, 10, "Steeped overnight, like a grudge."),
    sip(cafe::BREWED, "Lavender Oat Latte", 6, 15, "Linda's pick. Oat on oat, with oat."),
    sip(cafe::BREWED, "Hot Cocoa", 3, 8, "Two marshmallows. Three if you ask nicely."),
    sip(cafe::BREWED, "Garden Tea", 2, 6, "Mint from the pot by the door."),
    food(cafe::OVEN, "Blueberry Muffin", 4, 10, "The top's the best part. Everyone knows."),
    food(cafe::OVEN, "Banana Bread", 4, 11, "How old bananas get a second chance."),
    food(cafe::OVEN, "Lemon Scone", 3, 8, "Crumbles if you look at it wrong."),
    food(cafe::OVEN, "Almond Croissant", 5, 13, "Twice baked, and once photographed."),
    food(cafe::OVEN, "Fudge Brownie", 4, 10, "The corner pieces belong to the people."),
    food(cafe::LUNCH, "Avocado Toast", 8, 20, "This is why you can't afford a house."),
    food(cafe::LUNCH, "Grilled Cheese", 7, 18, "Cut corner to corner, as is right."),
    food(cafe::LUNCH, "Tomato Soup", 6, 15, "For dipping the grilled cheese in."),
    food(cafe::LUNCH, "Breakfast Burrito", 9, 23, "Her master's degree, wrapped in foil."),
];

// ── Pictures ────────────────────────────────────────────────────────────────────────────────

/// A 16 x 16 picture of something for sale, as pixel art.
pub fn food_art(idx: usize) -> &'static str {
    static ART: OnceLock<Vec<String>> = OnceLock::new();
    &ART.get_or_init(|| (0..STOCK.len()).map(|i| if from_the_cafe(i) { cafe::draw(STOCK[i].name) } else if STOCK[i].smoked { smokes::draw() } else { draw(i) }).collect())[idx.min(STOCK.len() - 1)]
}

fn draw(idx: usize) -> String {
    // 1 outline, 2 the thing itself, 3 its light side, 4 its dark side, 5 leaf, 6 stalk and crust,
    // 7 white, 8 and 9 whatever else
    let look = |colors: [&'static str; 5]| Canvas::new(16, 16, &["#1c1418", colors[0], colors[1], colors[2], "#5f9e3f", "#7a4a26", "#fff8e8", colors[3], colors[4]]);
    let mut c;
    match STOCK[idx].name {
        "Orchard Apple" => {
            c = look(["#d23a30", "#f07a5e", "#9c2024", "#fff8e8", "#fff8e8"]);
            c.circle(5.8, 9.0, 3.9, 4.6, 2);
            c.circle(9.4, 9.0, 3.9, 4.6, 2);
            c.circle(9.8, 10.4, 2.8, 3.0, 4);
            c.circle(7.8, 9.2, 3.2, 3.6, 2);
            c.rect(4, 6, 2, 3, 3);
            c.vline(7, 2, 5, 6);
            c.rect(8, 2, 4, 2, 5);
        }
        "Sunset Orange" => {
            c = look(["#f08a24", "#ffb859", "#c8641a", "#ffe0a0", "#fff8e8"]);
            c.circle(7.6, 8.6, 5.6, 5.4, 4);
            c.circle(7.1, 8.1, 5.0, 4.8, 2);
            c.circle(5.4, 6.4, 1.7, 1.5, 3);
            for (x, y) in [(9, 6), (8, 10), (11, 9), (5, 11)] {
                c.set(x, y, 4);
            }
            c.rect(7, 2, 2, 2, 6);
            c.rect(9, 1, 3, 2, 5);
        }
        "Bunch of Bananas" => {
            c = look(["#f4cf3e", "#ffec86", "#c99a1e", "#6b4a1c", "#fff8e8"]);
            for (k, x0) in [(0isize, 9isize), (1, 6), (2, 3)] {
                for y in 3..14isize {
                    let bend = ((y - 8) * (y - 8)) / 9;
                    let x = x0 + bend - k / 2;
                    c.hline(x, x + 2, y, 2);
                    c.set(x, y, 4);
                    c.set(x + 1, y, 3);
                }
                c.hline(x0 + 4 - k / 2, x0 + 5 - k / 2, 13, 8);
            }
            c.rect(6, 1, 6, 3, 6);
        }
        "Wild Strawberries" => {
            c = look(["#dc2f3c", "#f56a68", "#a11c30", "#ffe28a", "#fff8e8"]);
            for (x0, y0) in [(1isize, 2isize), (8, 6)] {
                for (k, w) in [(0isize, 6isize), (1, 6), (2, 6), (3, 5), (4, 4), (5, 2)] {
                    c.hline(x0 + (6 - w) / 2, x0 + (6 - w) / 2 + w - 1, y0 + 1 + k, 2);
                }
                c.vline(x0 + 4, y0 + 2, y0 + 4, 4);
                c.set(x0 + 1, y0 + 2, 3);
                for (x, y) in [(2, 2), (1, 4), (3, 4), (4, 3), (3, 6)] {
                    c.set(x0 + x, y0 + y, 8);
                }
                c.hline(x0, x0 + 5, y0, 5);
                c.set(x0 + 1, y0 + 1, 5);
                c.set(x0 + 4, y0 + 1, 5);
                c.set(x0 + 3, y0 - 1, 5);
            }
        }
        "Garden Carrot" => {
            c = look(["#ee7c22", "#ffa85a", "#bd5514", "#fff8e8", "#fff8e8"]);
            for k in 0..9isize {
                let w = (9 - k) / 2 + 1;
                c.hline(10 - k - w / 2, 10 - k + w / 2, 5 + k, 2);
                c.set(10 - k - w / 2, 5 + k, 3);
            }
            for (x, y) in [(9, 6), (7, 8), (6, 10)] {
                c.hline(x, x + 1, y, 4);
            }
            for (x, y) in [(10, 4), (11, 3), (12, 2), (9, 3), (9, 2), (12, 4), (13, 4), (13, 1), (8, 1), (14, 3)] {
                c.rect(x, y, 1, 2, 5);
            }
        }
        "Buttered Corn" => {
            c = look(["#f3c22e", "#ffe77c", "#c78f16", "#fff3c0", "#fff8e8"]);
            c.circle(8.0, 6.6, 3.4, 5.6, 2);
            for y in 2..12isize {
                for x in 5..11isize {
                    if (x + y) % 2 == 0 && c.px[y as usize * 16 + x as usize] == 2 {
                        c.set(x, y, if x < 8 { 3 } else { 4 });
                    }
                }
            }
            for k in 0..5isize {
                c.hline(3 + k / 2, 5 + k / 2, 7 + k, 5);
                c.hline(11 - k / 2, 13 - k / 2, 7 + k, 5);
            }
            c.rect(6, 12, 5, 2, 5);
            c.rect(6, 4, 3, 2, 8);
        }
        "Sourdough Loaf" => {
            c = look(["#c98842", "#e6b26a", "#94581f", "#f6dca8", "#fff8e8"]);
            c.circle(7.7, 9.0, 6.6, 4.4, 4);
            c.circle(7.4, 8.4, 6.0, 3.8, 2);
            c.hline(4, 9, 5, 3);
            for x in [4, 7, 10] {
                c.line(x, 9, x + 2, 6, 8);
            }
        }
        "Cinnamon Bun" => {
            c = look(["#d99a54", "#f0c184", "#9a5c28", "#6f3a18", "#fff8e8"]);
            c.circle(7.6, 8.6, 6.0, 5.2, 4);
            c.circle(7.4, 8.0, 5.6, 4.8, 2);
            c.circle(7.5, 8.0, 3.9, 3.2, 8);
            c.circle(7.5, 8.0, 3.0, 2.3, 3);
            c.circle(7.8, 8.0, 1.6, 1.1, 8);
            c.set(8, 8, 3);
            for (x, y, w) in [(3, 5, 4), (8, 4, 3), (4, 11, 3), (10, 9, 2)] {
                c.hline(x, x + w - 1, y, 7);
            }
        }
        "Blackberry Pie" => {
            c = look(["#d9a050", "#f2ca84", "#a56a28", "#4a2350", "#8a8f98"]);
            c.circle(7.5, 7.6, 6.6, 4.0, 2);
            c.circle(7.5, 7.4, 5.2, 2.9, 8);
            for k in [-3isize, 0, 3] {
                c.line(5 + k, 10, 9 + k, 5, 3);
            }
            c.hline(3, 12, 7, 3);
            c.hline(2, 13, 11, 9);
            c.hline(3, 12, 12, 9);
            c.hline(1, 14, 10, 4);
        }
        "Pink Doughnut" => {
            c = look(["#d99a54", "#f294b4", "#a8662a", "#ffd24a", "#7fd0e8"]);
            c.circle(7.6, 8.4, 6.2, 5.2, 4);
            c.circle(7.5, 8.0, 5.9, 4.9, 2);
            c.circle(7.5, 7.2, 5.4, 4.0, 3);
            c.circle(7.5, 7.6, 1.9, 1.5, 4);
            c.circle(7.5, 7.8, 1.4, 1.0, 1);
            for (x, y, v) in [(4, 5, 7), (7, 4, 8), (10, 5, 9), (3, 8, 8), (11, 8, 7), (5, 10, 9), (9, 10, 8), (12, 6, 9)] {
                c.set(x, y, v);
            }
        }
        "Butter Croissant" => {
            c = look(["#dca04c", "#f6cc84", "#a86a26", "#fff8e8", "#fff8e8"]);
            c.circle(7.6, 9.4, 6.6, 5.2, 2);
            c.circle(7.6, 12.6, 3.6, 3.6, 0);
            for (x, y0, y1) in [(5, 5, 8), (8, 4, 8), (11, 6, 9), (3, 8, 11)] {
                c.vline(x, y0, y1, 4);
                c.vline(x + 1, y0, y1 - 1, 3);
            }
        }
        "Salted Pretzel" => {
            c = look(["#a9612a", "#d08a48", "#7a3f16", "#fff8e8", "#fff8e8"]);
            c.circle(4.6, 6.6, 3.8, 3.8, 2);
            c.circle(10.6, 6.6, 3.8, 3.8, 2);
            c.circle(4.6, 6.6, 1.9, 1.9, 0);
            c.circle(10.6, 6.6, 1.9, 1.9, 0);
            c.line(4, 13, 10, 8, 2);
            c.line(5, 13, 11, 8, 2);
            c.line(11, 13, 5, 8, 2);
            c.line(10, 13, 4, 8, 2);
            c.hline(4, 11, 11, 2);
            for (x, y) in [(3, 4), (1, 7), (10, 3), (13, 6), (7, 10), (5, 12), (10, 12)] {
                c.set(x, y, 7);
            }
        }
        "Cheddar Wedge" => {
            c = look(["#f2b632", "#ffd96a", "#c9831a", "#e29a22", "#fff8e8"]);
            for k in 0..5isize {
                c.hline(12 - k * 2, 14, 3 + k, 3);
            }
            c.rect(2, 8, 13, 6, 2);
            c.hline(2, 14, 13, 4);
            for (x, y, r) in [(5.0, 10.6, 1.4), (10.4, 10.0, 1.7), (8.0, 12.4, 0.9)] {
                c.circle(x, y, r, r, 4);
            }
            c.set(11, 6, 8);
            c.set(12, 6, 8);
        }
        "Boiled Eggs" => {
            c = look(["#f8efe0", "#ffffff", "#d9c8b0", "#f6b93a", "#ffd97a"]);
            c.circle(5.4, 7.4, 3.8, 4.8, 4);
            c.circle(5.0, 7.0, 3.4, 4.4, 2);
            c.rect(3, 4, 2, 3, 3);
            c.circle(10.8, 9.8, 3.6, 4.2, 4);
            c.circle(10.6, 9.6, 3.2, 3.8, 3);
            c.circle(10.6, 10.4, 1.9, 1.9, 8);
            c.set(10, 9, 9);
        }
        "Smoked Ham" => {
            c = look(["#c4594a", "#e58a72", "#8c342c", "#f4d8c0", "#fff8e8"]);
            c.circle(6.6, 9.0, 5.6, 4.8, 4);
            c.circle(6.2, 8.6, 5.0, 4.2, 2);
            c.circle(4.8, 9.2, 2.6, 2.6, 8);
            c.circle(4.8, 9.2, 1.7, 1.7, 3);
            c.rect(4, 9, 2, 1, 7);
            c.line(10, 6, 13, 3, 7);
            c.line(11, 6, 13, 4, 7);
            c.rect(13, 1, 2, 2, 7);
            c.rect(14, 3, 1, 2, 7);
            c.hline(6, 9, 5, 3);
        }
        "Camp Sausages" => {
            c = look(["#a8482c", "#d87a50", "#75291a", "#fff8e8", "#fff8e8"]);
            for (k, y) in [2isize, 6, 10].into_iter().enumerate() {
                let x = 1 + k as isize;
                c.rect(x + 1, y, 10, 4, 2);
                c.rect(x, y + 1, 12, 2, 2);
                c.hline(x + 2, x + 9, y, 3);
                c.hline(x + 1, x + 10, y + 3, 4);
                for s in [3, 6, 9] {
                    c.vline(x + s, y + 1, y + 2, 4);
                }
            }
        }
        "Crab Sandwich" => {
            c = look(["#e4b264", "#f7d694", "#b07a34", "#e8603c", "#f8a884"]);
            c.circle(7.5, 6.0, 6.4, 3.8, 2);
            c.rect(1, 6, 14, 2, 2);
            for (x, y) in [(4, 4), (7, 3), (10, 4), (6, 5), (12, 5)] {
                c.set(x, y, 7);
            }
            c.hline(1, 14, 8, 5);
            for x in 1..15 {
                c.set(x, 9, if x % 3 == 0 { 9 } else { 8 });
                c.set(x, 7, if x % 2 == 0 { 5 } else { 2 });
            }
            c.rect(2, 10, 12, 3, 2);
            c.hline(2, 13, 12, 4);
        }
        "Bottle of Milk" => {
            c = look(["#f4f7fa", "#ffffff", "#cddbe6", "#c5dce6", "#3f7fc8"]);
            c.rect(6, 1, 4, 2, 9);
            c.rect(6, 3, 4, 2, 8);
            c.rect(5, 5, 6, 2, 8);
            c.rect(4, 6, 8, 8, 2);
            c.vline(5, 7, 12, 3);
            c.vline(11, 7, 13, 4);
            c.rect(6, 8, 4, 3, 9);
            c.set(7, 9, 7);
            c.set(8, 9, 7);
        }
        "Tin of Beans" => {
            c = look(["#b8c0c8", "#e2e8ec", "#848e98", "#c8402e", "#f3c13e"]);
            c.rect(3, 3, 10, 11, 2);
            c.rect(4, 2, 8, 2, 3);
            c.hline(3, 12, 13, 4);
            c.rect(3, 5, 10, 7, 8);
            c.rect(5, 6, 6, 5, 9);
            c.rect(6, 7, 2, 1, 6);
            c.rect(8, 9, 2, 1, 6);
            c.vline(12, 3, 13, 4);
        }
        "Wildflower Honey" => {
            c = look(["#e8961c", "#ffc84a", "#b56a10", "#c5dce6", "#c94f3a"]);
            c.rect(4, 2, 8, 2, 9);
            c.rect(3, 4, 10, 10, 2);
            c.vline(4, 5, 12, 3);
            c.vline(12, 5, 13, 4);
            c.hline(3, 12, 13, 4);
            c.rect(5, 7, 6, 4, 7);
            c.rect(7, 8, 2, 2, 3);
            c.set(6, 8, 1);
            c.set(9, 9, 1);
            c.hline(4, 11, 4, 8);
        }
        "Trail Mix" => {
            c = look(["#b98a4e", "#d9b27a", "#8a6030", "#d23a30", "#5b2f6a"]);
            c.rect(3, 5, 10, 9, 2);
            c.hline(3, 12, 13, 4);
            c.vline(12, 5, 13, 4);
            c.vline(4, 6, 12, 3);
            c.rect(4, 2, 8, 4, 6);
            for (x, y, v) in [(4, 3, 3), (6, 2, 8), (7, 4, 9), (9, 3, 3), (10, 2, 9), (11, 4, 8), (5, 4, 7), (8, 2, 7)] {
                c.set(x, y, v);
            }
            c.rect(5, 7, 6, 4, 7);
            c.hline(6, 9, 8, 5);
            c.hline(6, 8, 9, 5);
        }
        "Peppered Jerky" => {
            c = look(["#7a2e20", "#a84e34", "#4c1a14", "#e8d0b0", "#fff8e8"]);
            for (k, (x, y)) in [(2isize, 2isize), (6, 3), (10, 1)].into_iter().enumerate() {
                for j in 0..12isize {
                    let wob = [0, 0, 1, 1, 0, 0, -1, 0, 0, 1, 1, 0][(j as usize + k * 3) % 12];
                    c.hline(x + wob, x + wob + 2, y + j, 2);
                    c.set(x + wob, y + j, 3);
                    if j % 4 == 2 {
                        c.set(x + wob + 1, y + j, 4);
                    }
                    if j % 5 == 3 {
                        c.set(x + wob + 2, y + j, 8);
                    }
                }
            }
        }
        "Dark Chocolate" => {
            c = look(["#5a3018", "#85502c", "#3a1c0e", "#7c3a8c", "#e8c25a"]);
            c.rect(3, 1, 10, 8, 2);
            for y in [1, 4, 7] {
                for x in [3, 6, 10] {
                    c.rect(x, y, 2, 2, 3);
                }
            }
            c.vline(5, 1, 8, 4);
            c.vline(9, 1, 8, 4);
            c.hline(3, 12, 3, 4);
            c.rect(2, 8, 12, 6, 8);
            c.hline(2, 13, 8, 9);
            c.hline(4, 11, 11, 9);
        }
        _ => {
            // Fresh Lemonade
            c = look(["#f6df5c", "#fff3a8", "#d8b52e", "#c5dce6", "#e2574a"]);
            c.vline(10, 0, 4, 9);
            c.rect(4, 3, 8, 11, 8);
            c.rect(5, 5, 6, 8, 2);
            c.hline(5, 10, 5, 3);
            c.vline(5, 6, 11, 3);
            c.rect(7, 7, 2, 2, 7);
            c.rect(6, 10, 2, 2, 7);
            c.circle(4.0, 3.4, 2.4, 2.2, 2);
            c.circle(4.0, 3.4, 1.3, 1.2, 3);
        }
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

// ── Asking for it ───────────────────────────────────────────────────────────────────────────

/// What people call things for short, the longer ones first.
const CALLED: [(&str, &str); 35] = [
    ("apple", "Orchard Apple"), ("orange", "Sunset Orange"), ("banana", "Bunch of Bananas"), ("strawberry", "Wild Strawberries"), ("strawberrie", "Wild Strawberries"),
    ("berries", "Wild Strawberries"), ("carrot", "Garden Carrot"), ("corn", "Buttered Corn"), ("sourdough", "Sourdough Loaf"), ("bread", "Sourdough Loaf"),
    ("loaf", "Sourdough Loaf"), ("cinnamon roll", "Cinnamon Bun"), ("bun", "Cinnamon Bun"), ("blackberry pie", "Blackberry Pie"), ("pie", "Blackberry Pie"),
    ("doughnut", "Pink Doughnut"), ("donut", "Pink Doughnut"), ("croissant", "Butter Croissant"), ("pretzel", "Salted Pretzel"), ("cheddar", "Cheddar Wedge"),
    ("cheese", "Cheddar Wedge"), ("egg", "Boiled Eggs"), ("ham", "Smoked Ham"), ("sausage", "Camp Sausages"), ("sandwich", "Crab Sandwich"), ("sandwiche", "Crab Sandwich"),
    ("milk", "Bottle of Milk"), ("bean", "Tin of Beans"), ("honey", "Wildflower Honey"), ("trail mix", "Trail Mix"), ("nut", "Trail Mix"), ("jerky", "Peppered Jerky"),
    ("chocolate", "Dark Chocolate"), ("lemonade", "Fresh Lemonade"), ("crab", "Crab Sandwich"),
];

/// What people ask for when they don't mind which, and the part of the list it's under ("" for any).
const ANY: [(&str, &str); 14] = [
    ("fruit", FRESH), ("vegetable", FRESH), ("veggie", FRESH), ("produce", FRESH), ("cake", BAKED), ("pastry", BAKED), ("pastrie", BAKED), ("meat", DELI),
    ("snack", ""), ("treat", SHELF), ("food", ""), ("grocery", ""), ("grocerie", ""), ("meal", ""),
];

/// The thing that's named somewhere in what's said, in full or for short ("three apples please").
pub fn named_in(said: &str) -> Option<usize> {
    named_here(said, false)
}

/// The same for somebody who's at the café, or talking about it: a croissant's one of Linda's then.
pub fn named_here(said: &str, at_cafe: bool) -> Option<usize> {
    let line = format!(" {} ", plain(said));
    if smokes::named_in(said) {
        return STOCK.iter().position(|f| f.smoked);
    }
    let says = |line: &str, name: &str| line.contains(&format!(" {} ", name)) || line.contains(&format!(" {}s ", name));
    if let Some(i) = STOCK.iter().position(|f| says(&line, &plain(f.name))) {
        return Some(i);
    }
    let hers = cafe::without_the_place(&line);
    let here: &[(&str, &str)] = if at_cafe || cafe::meant(said) { &cafe::CALLED_HERE } else { &[] };
    let short = cafe::CALLED.iter().chain(here).find(|(called, _)| says(&hers, called)).or_else(|| CALLED.iter().find(|(called, _)| says(&line, called)))?.1;
    STOCK.iter().position(|f| f.name == short)
}

/// The sort of thing this asks for, if it doesn't name one.
fn sort_in(text: &str, at_cafe: bool) -> Option<&'static str> {
    let any: &[(&str, &'static str)] = if at_cafe || cafe::meant(text) { &cafe::ANY } else { &ANY };
    plain(text).split(' ').find_map(|w| {
        let w = w.strip_suffix('s').unwrap_or(w);
        any.iter().find(|(called, _)| *called == w).map(|a| a.1)
    })
}

fn is_sort(i: usize, sort: &str) -> bool {
    !STOCK[i].smoked && (sort.is_empty() || STOCK[i].kind == sort)
}

/// Whether this asks for something she might sell, by name or by sort.
pub fn asks_for(text: &str) -> bool {
    asks_here(text, false)
}

/// The same for somebody who's at the café.
pub fn asks_here(text: &str, at_cafe: bool) -> bool {
    named_here(text, at_cafe).is_some() || sort_in(text, at_cafe).is_some()
}

fn find(text: &str, at_cafe: bool) -> Option<usize> {
    let want = plain(text);
    if want.is_empty() {
        return None;
    }
    STOCK.iter().position(|f| plain(f.name) == want).or_else(|| named_here(text, at_cafe))
}

/// What this is out of the things Gwen and Linda sell, if it's one of them.
pub fn stock_of(name: &str) -> Option<usize> {
    STOCK.iter().position(|f| f.name.eq_ignore_ascii_case(name.trim()))
}

/// Where the store is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Gwen, in her own store.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

// ── Gwen ────────────────────────────────────────────────────────────────────────────────────

/// Whether a room position is behind the counter.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Gwen behind the counter if she's anywhere else, and heading nowhere else.
pub fn mind_the_store(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (34.5 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the store";
    }
}

/// The nearest place along the counter where nothing standing on it hides her.
fn in_view(x: f32) -> f32 {
    // (Over the candy jars, or between the scales and the price list.)
    if x < 30.6 { x.clamp(26.2, 29.2) } else { x.clamp(32.2, 36.4) }
}

/// How far along the counter (in tiles) each customer standing at it is.
fn at_the_counter(world: &World) -> Vec<f32> {
    world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.name != KEEPER && in_shop(world, u))
        .map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1))
        .filter(|&(x, y)| y > COUNTER_TILES.1 as f32 && y < IN_FRONT + 3.0 && x > BEHIND.0 && x < BEHIND.2)
        .map(|(x, _)| x)
        .collect()
}

const SERVE: &str = "Ringing up some groceries";

/// One tick of Gwen about her work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let guests = at_the_counter(world);
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_store(u);
    if !bar::done_there(u, rng, u.home_activity == SERVE) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Minding the store", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=3 if !guests.is_empty() => (in_view(guests[rng.range_usize(guests.len())]), AT_COUNTER, "Recommending the pie"),
            0..=2 => (anywhere, BEHIND.1 + rng.next_f32() * 0.4, "Stacking tins on the shelves"),
            3 => (32.4, AT_COUNTER, "Weighing out the potatoes"),
            4 => (40.6, AT_COUNTER, "Counting the store's takings"),
            5 => (in_view(anywhere), 8.0 + rng.next_f32(), "Sweeping up behind the counter"),
            6 => (28.0, AT_COUNTER, "Topping up the candy jars"),
            _ => (in_view(anywhere), AT_COUNTER, "Minding the store"),
        }
    });
}

pub(super) fn gwen_says(world: &mut World, to: &str, line: String) {
    if let Some(gi) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let g = &mut world.units[gi];
        (g.home_target_x, g.home_target_y, g.home_activity) = (34.5 / ROOM.0, AT_COUNTER / ROOM.1, SERVE);
        let _ = world.push_chat_message(gi, Some(to), &line);
    }
}

// ── What customers do ───────────────────────────────────────────────────────────────────────

/// Goes to the store if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let places = at_the_counter(world);
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [35.0, 33.0, 37.0, 31.0, 39.0, 29.0].into_iter().find(|x| !places.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(35.0);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Doing the shopping";
        }
    }
    Ok(text)
}

/// Out of the store, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now)
}

fn wrong(text: &str, at_cafe: bool) -> String {
    if at_cafe {
        format!("Linda doesn't make '{}'. Pick something off her menu by its name.", text.trim())
    } else if text.trim().is_empty() {
        "Say what to buy: Gwen has a price list.".to_string()
    } else {
        format!("Gwen doesn't sell '{}'. Pick something off her list by its name.", text.trim())
    }
}

/// Buys `qty` of something from Gwen (or from Linda, if it's one of hers) with the customer's `gold`: it goes in their inventory. They
/// go to the store first if they aren't in it. `text` is its name, or just a sort ("some fruit").
pub fn buy(world: &mut World, unit_id: u32, text: &str, qty: u16, gold: i64, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let at_cafe = cafe::in_shop(world, &world.units[ui]) || cafe::meant(text);
    let qty = qty.max(1);
    let idx = match (find(text, at_cafe), sort_in(text, at_cafe)) {
        (Some(i), _) => i,
        (None, Some(sort)) => {
            let all: Vec<usize> = (0..STOCK.len()).filter(|&i| from_the_cafe(i) == at_cafe && is_sort(i, sort)).collect();
            let afford: Vec<usize> = all.iter().copied().filter(|&i| STOCK[i].price * qty as i64 <= gold).collect();
            let from = if afford.is_empty() { &all } else { &afford };
            from[world.tick_count as usize / 7 % from.len()]
        }
        (None, None) => return Err(wrong(text, at_cafe && !text.trim().is_empty())),
    };
    let f = STOCK[idx];
    let (who, shop) = seller(idx);
    if bar::place_of(world, shop).is_none() {
        return Err(format!("There's no {shop} in this world."));
    }
    let name = world.units[ui].name.clone();
    if qty > MAX_BOUGHT {
        return Err(format!("{who} sells {MAX_BOUGHT} of one thing at a time at most."));
    }
    let cost = f.price * qty as i64;
    if cost > gold {
        return Err(format!("That's {} coins, and {} has {}.", cost, name, gold));
    }
    if from_the_cafe(idx) { cafe::go(world, unit_id, now)? } else { go(world, unit_id, now)? };
    pack(world, ui, idx, qty * f.comes)?;
    let lots = lots(idx, qty);
    let patter = ["Fresh in this morning.", "Mind how you go.", "You'll want a bag for that.", "Say hello to your mother.", "Good choice, love."];
    if from_the_cafe(idx) {
        cafe::linda_says(world, &name, format!("{}, {} coins. {}", lots, cost, bar::picked(world, &cafe::PATTER)));
    } else {
        gwen_says(world, &name, format!("{}, {} coins. {}", lots, cost, bar::picked(world, &patter)));
    }
    Ok(Order { cost, text: format!("{} bought {} for {} coins. {} in the inventory.", name, lots, cost, if qty > 1 || f.comes > 1 { "They're" } else { "It's" }) })
}

fn lots(idx: usize, qty: u16) -> String {
    if STOCK[idx].smoked {
        return if qty > 1 { format!("{} packs of {}", qty, STOCK[idx].name) } else { format!("a pack of {}", STOCK[idx].name) };
    }
    if qty > 1 { format!("{} x {}", qty, STOCK[idx].name) } else { STOCK[idx].name.to_string() }
}

/// The groceries they're carrying: (which one, how many).
pub fn carried(u: &Unit) -> Vec<(usize, u16)> {
    u.custom_items.iter().filter_map(|it| stock_of(&it.name).map(|i| (i, it.qty))).collect()
}

/// What's said of it in an inventory.
pub fn about(idx: usize) -> String {
    let f = &STOCK[idx];
    if f.smoked { f.note.to_string() } else { format!("+{} health. {}", f.heals, f.note) }
}

/// What one of them's worth, as Gwen or Linda sells it.
pub fn worth(idx: usize) -> i64 {
    STOCK[idx].price / STOCK[idx].comes as i64
}

/// Puts groceries in their inventory.
pub fn pack(world: &mut World, ui: usize, idx: usize, qty: u16) -> Result<(), String> {
    let f = STOCK[idx];
    let has: u16 = carried(&world.units[ui]).iter().filter(|c| c.0 == idx).map(|c| c.1).sum();
    if has + qty > MAX_CARRIED {
        return Err(format!("{} can't carry that many.", world.units[ui].name));
    }
    let held = world.units[ui].held_item_id;
    world.give_custom_item_with_rarity(
        ui,
        f.name.to_string(),
        "food".to_string(),
        about(idx),
        qty,
        food_art(idx).to_string(),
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

/// One they're carrying that this names or asks for; any of them, if it's nothing in particular.
pub fn carrying(u: &Unit, text: &str) -> Option<usize> {
    let has = carried(u);
    if text.trim().is_empty() {
        return has.iter().map(|c| c.0).find(|&i| !STOCK[i].smoked);
    }
    if let Some(i) = find(text, false) {
        // (Whichever croissant they have is the one that's meant.)
        let last = |i: usize| STOCK[i].name.rsplit(' ').next();
        return has.iter().find(|c| c.0 == i).or_else(|| has.iter().find(|c| last(c.0) == last(i))).map(|c| c.0);
    }
    let of = |sort: &str| has.iter().map(|c| c.0).find(|&i| is_sort(i, sort));
    sort_in(text, false).and_then(of).or_else(|| sort_in(text, true).and_then(of))
}

/// One less of something they're carrying: how many that leaves.
pub(super) fn use_up(u: &mut Unit, idx: usize) -> Result<u16, String> {
    let at = u.custom_items.iter().position(|it| stock_of(&it.name) == Some(idx) && it.qty > 0).ok_or("It's gone.")?;
    u.custom_items[at].qty -= 1;
    let left = u.custom_items[at].qty;
    if left == 0 {
        let gone = u.custom_items.remove(at).id;
        if u.held_item_id == Some(gone) {
            u.held_item_id = None;
        }
    }
    Ok(left)
}

/// Eats (or drinks) one they're carrying, wherever they are.
pub fn eat(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    let Some(idx) = carrying(u, text) else {
        return Err(match find(text, false) {
            Some(i) => format!("{} isn't carrying any {}. {} sells it at {}{}.", u.name, STOCK[i].name, seller(i).0, if from_the_cafe(i) { "" } else { "the " }, seller(i).1),
            None => format!("{} isn't carrying anything like that to eat. Gwen sells groceries at the General Store, and there's lunch at Redwood Coffee.", u.name),
        });
    };
    let f = STOCK[idx];
    if f.smoked {
        return smokes::smoke(world, unit_id, now);
    }
    let left = use_up(u, idx)?;
    let was = u.hp;
    u.hp = (u.hp + f.heals as f32).min(u.max_hp.max(u.hp));
    let gained = (u.hp - was).round() as i32;
    let good = if gained > 0 { format!("{gained} health back.") } else { "Feeling as good as can be already.".to_string() };
    let left = if left > 0 { format!(" {left} left.") } else { String::new() };
    Ok(format!("{} {} the {}. {}{}", u.name, if f.drunk { "drank" } else { "ate" }, f.name, good, left))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    /// The town with Gwen moved in, and a customer.
    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let gi = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, gi).unwrap();
        let gwen = sched.register_character(&mut world, "gwen".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![]).unwrap().unit_id;
        sched.set_routine("gwen", residents::routine(gi)).unwrap();
        residents::move_in(&mut world, gwen, gi);
        let guest = sched.register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, gwen, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn gwen_is_always_behind_the_counter() {
        let (mut world, mut sched, gwen, guest) = town();
        let (sx, sy) = shop_at(&world).unwrap();
        let plane = world.interior_plane(sx, sy).unwrap();
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "{x} {y}");
            }
        }
        for x in [35.0, 33.0, 37.0, 31.0, 39.0, 29.0] {
            assert!(plane.is_ground_norm(x / ROOM.0, IN_FRONT / ROOM.1), "{x}");
        }
        go(&mut world, guest, NOW).unwrap();
        let mut been = std::collections::BTreeSet::new();
        for i in 0..6000 {
            sched.step(&mut world, NOW + i / 10, 600);
            world.tick();
            let u = unit(&world, gwen);
            assert!(in_shop(&world, u) && behind(u.home_room_x, u.home_room_y), "{} {}", u.home_room_x, u.home_room_y);
            been.insert(u.home_activity);
        }
        assert!(been.len() >= 4, "{been:?}");
        let g = unit(&world, guest);
        assert!((g.home_room_y * ROOM.1 - IN_FRONT).abs() < 1.0, "the customer's at {} {}", g.home_room_x * ROOM.0, g.home_room_y * ROOM.1);
    }

    #[test]
    fn groceries_are_bought_carried_and_eaten() {
        let (mut world, _, _, guest) = town();
        assert!(buy(&mut world, guest, "apples", 3, 5, NOW).unwrap_err().contains("That's 6 coins"));
        assert!(carried(unit(&world, guest)).is_empty());
        let got = buy(&mut world, guest, "three apples please", 3, 50, NOW).unwrap();
        assert_eq!((got.cost, carried(unit(&world, guest))), (6, vec![(0, 3)]), "{}", got.text);
        assert!(in_shop(&world, unit(&world, guest)));
        assert_eq!(unit(&world, guest).held_item_id, None);
        assert!(buy(&mut world, guest, "ham", 13, 5000, NOW).is_err());
        assert!(buy(&mut world, guest, "a tractor", 1, 5000, NOW).unwrap_err().contains("doesn't sell"));
        assert!(buy(&mut world, guest, "some fruit", 1, 50, NOW).unwrap().cost <= 4);
        // Does them good, up to being well
        let u = world.units.iter_mut().find(|u| u.id == guest).unwrap();
        u.hp = u.max_hp - 8.0;
        let text = eat(&mut world, guest, "an apple", NOW).unwrap();
        assert!(text.contains("ate the Orchard Apple. 6 health back. 3 left."), "{text}");
        assert!(eat(&mut world, guest, "apple", NOW).unwrap().contains("2 health back"));
        for _ in 0..2 {
            assert!(eat(&mut world, guest, "apple", NOW).unwrap().contains("as good as can be"));
        }
        assert!(eat(&mut world, guest, "apple", NOW).unwrap_err().contains("isn't carrying any Orchard Apple"));
    }

    #[test]
    fn everything_has_a_picture_and_can_be_asked_for() {
        let mut arts = std::collections::HashSet::new();
        for (i, f) in STOCK.iter().enumerate() {
            let art = food_art(i);
            assert!(crate::pixel_art::parse_pixel_art(art, 16).is_ok(), "{}", f.name);
            assert!(arts.insert(art), "{} looks like something else", f.name);
            assert_eq!(named_in(f.name), Some(i), "{}", f.name);
            assert!(f.price > 0 && (f.heals > 0) != f.smoked && worth(i) > 0 && f.note.len() < 60 && f.name.chars().count() <= 24);
            assert!(bar::named_in(f.name).is_none(), "{} is a drink at the bar", f.name);
        }
        for (called, name) in CALLED {
            assert_eq!(named_in(called).map(|i| STOCK[i].name), Some(name), "{called}");
        }
        assert!(asks_for("some groceries") && asks_for("a pastry") && !asks_for("a car"));
    }
}
