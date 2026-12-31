//! The Gun Shop: Hillbilly Harry stands behind the counter, under a wall of guns, and sells
//! weapons and armour for coins. What's bought goes in the inventory; a weapon does its work when
//! it's held and armour when it's worn, up to one thing on the body, one on the head and a shield
//! at once.
//!
//! What they have on is kept on the [`Unit`] (so it's saved with the world and everyone watching
//! sees it); the coins are the caller's business, as at the bar ([`super::bar`]).

use std::sync::OnceLock;

use super::bar::{self, plain, Order, ROOM};
use super::Canvas;
use crate::pixel_art::{parse_pixel_art, PixelArt};
use crate::world::{item_name_matches, strip_rarity_prefix, CustomItem, ItemRarity, Unit, World};

/// The shop's name in the town plan.
pub const SHOP: &str = "Gun Shop";
/// Who keeps it.
pub const KEEPER: &str = "Hillbilly Harry";

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (22, 9, 33);
/// The floor between the gun wall and the counter, in tiles: Harry's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (22.7, 5.6, 54.3, 8.92);
/// Right up against the counter, which hides his legs, and at the wall behind him.
pub(super) const AT_COUNTER: f32 = 8.9;
const AT_WALL: f32 = 5.7;
/// Anything in the shop nearer the back wall than this (as a room position) is behind the counter.
pub const COUNTER_BACK: f32 = 9.1 / ROOM.1;
/// Where customers stand to be served.
const IN_FRONT: f32 = 11.6;
/// The till, in tiles from the left.
pub const TILL: isize = 50;

/// The price board standing on the counter, and the wall of guns behind it, in pixels of the
/// room's picture: left, top, width and height.
pub const PRICE_BOARD: (isize, isize, isize, isize) = (616, 118, 48, 33);
pub const GUN_WALL: (isize, isize, isize, isize) = (360, 3, 560, 77);

/// The middle of the counter, as a room position: where to look to see the shop.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 10.5 / ROOM.1);

fn on(rect: (isize, isize, isize, isize), room_x: f32, room_y: f32, give: f32) -> bool {
    let (px, py) = (room_x * 1280.0, room_y * 800.0);
    let (x, y, w, h) = (rect.0 as f32, rect.1 as f32, rect.2 as f32, rect.3 as f32);
    px >= x - give && px <= x + w + give && py >= y - give && py <= y + h + give
}

/// Whether this room position is on the price board (give or take a fingertip).
pub fn on_price_board(room_x: f32, room_y: f32) -> bool {
    on(PRICE_BOARD, room_x, room_y, 5.0)
}

pub fn on_gun_wall(room_x: f32, room_y: f32) -> bool {
    on(GUN_WALL, room_x, room_y, 0.0)
}

/// Where a thing goes when it's in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Hand,
    Body,
    Head,
    Shield,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Derringer,
    Revolver,
    Peacekeeper,
    Pistol,
    Lever,
    Double,
    Bolt,
    Pump,
    Blunderbuss,
    Slayer,
    Knife,
    Hatchet,
    Bow,
    Crossbow,
    HuntingVest,
    Duster,
    Bulletproof,
    Plate,
    Cap,
    HardHat,
    Helmet,
    Skull,
    Lid,
    Riot,
}

#[derive(Debug, Clone, Copy)]
pub struct Gear {
    pub name: &'static str,
    /// The part of the price list it's under.
    pub kind: &'static str,
    /// In coins.
    pub price: i64,
    pub note: &'static str,
    pub rarity: ItemRarity,
    pub slot: Slot,
    /// What a weapon adds to an attack.
    pub attack: f32,
    /// How far a weapon reaches, in tiles of the town.
    pub range: f32,
    /// How much of a blow armour takes, in hundredths.
    pub guard: u8,
    look: Look,
}

const fn arm(kind: &'static str, look: Look, name: &'static str, price: i64, attack: f32, range: f32, rarity: ItemRarity, note: &'static str) -> Gear {
    Gear { name, kind, price, note, rarity, slot: Slot::Hand, attack, range, guard: 0, look }
}

const fn cover(look: Look, slot: Slot, name: &'static str, price: i64, guard: u8, rarity: ItemRarity, note: &'static str) -> Gear {
    Gear { name, kind: "Armour", price, note, rarity, slot, attack: 0.0, range: 0.0, guard, look }
}

use ItemRarity::*;

const HANDGUNS: &str = "Handguns";
const LONG_GUNS: &str = "Rifles and shotguns";
const BLADES: &str = "Blades and bows";
pub const ARMOUR: &str = "Armour";

pub const STOCK: [Gear; 24] = [
    arm(HANDGUNS, Look::Derringer, "Pocket Derringer", 12, 5.0, 5.0, Common, "Fits in a boot. Harry keeps one in each."),
    arm(HANDGUNS, Look::Revolver, "Six-Shot Revolver", 22, 9.0, 6.0, Common, "Six tries to make your point."),
    arm(HANDGUNS, Look::Pistol, "Deputy's Pistol", 30, 12.0, 6.5, Common, "The deputy wants it back. Finders keepers."),
    arm(HANDGUNS, Look::Peacekeeper, "Dry Gulch Peacekeeper", 42, 15.0, 7.0, Uncommon, "Long barrel, gold trim, no patience."),
    arm(LONG_GUNS, Look::Lever, "Ranch Hand Rifle", 35, 14.0, 8.0, Common, "Work the lever and look like you mean it."),
    arm(LONG_GUNS, Look::Double, "Sawmill Shotgun", 40, 17.0, 5.0, Common, "Two barrels, both of them loud."),
    arm(LONG_GUNS, Look::Bolt, "Deer Creek Hunter", 55, 21.0, 10.0, Uncommon, "Scope's so good you can read the deer's mail."),
    arm(LONG_GUNS, Look::Pump, "Quarry Pump Shotgun", 60, 24.0, 5.5, Uncommon, "That noise ends most arguments."),
    arm(LONG_GUNS, Look::Blunderbuss, "Foghorn Blunderbuss", 75, 30.0, 4.5, Epic, "Loads with whatever's in your pockets."),
    arm(LONG_GUNS, Look::Slayer, "Nephilim Slayer", 150, 45.0, 11.0, Legendary, "Forged from crater iron. It hums at night."),
    arm(BLADES, Look::Knife, "Trail Knife", 8, 4.0, 2.4, Common, "For rope, sausage and bears, in that order."),
    arm(BLADES, Look::Hatchet, "Camp Hatchet", 10, 6.0, 2.4, Common, "Splits kindling and awkward silences."),
    arm(BLADES, Look::Bow, "Redwood Longbow", 25, 10.0, 7.5, Common, "Quiet. Harry don't see the appeal."),
    arm(BLADES, Look::Crossbow, "Cold Crown Crossbow", 48, 18.0, 8.0, Uncommon, "A bow for folks who like triggers."),
    cover(Look::HuntingVest, Slot::Body, "Orange Hunting Vest", 10, 6, Common, "So you don't get mistook for a deer."),
    cover(Look::Duster, Slot::Body, "Leather Duster", 24, 12, Common, "Turns a knife, and turns heads."),
    cover(Look::Bulletproof, Slot::Body, "Bulletproof Vest", 45, 22, Uncommon, "Tested by Harry's cousin. He's fine."),
    cover(Look::Plate, Slot::Body, "Quarry Plate Armour", 85, 34, Epic, "Hammered out of an old rock crusher."),
    cover(Look::Cap, Slot::Head, "Camo Trucker Cap", 6, 2, Common, "Nobody'll see your head. That's the idea."),
    cover(Look::HardHat, Slot::Head, "Quarry Hard Hat", 12, 5, Common, "Keeps the sky off your skull."),
    cover(Look::Helmet, Slot::Head, "Steel Helmet", 28, 10, Uncommon, "Army surplus. Which army, nobody knows."),
    cover(Look::Skull, Slot::Head, "Nephilim Skull Helm", 95, 18, Legendary, "Found at the crater. Fits a little big."),
    cover(Look::Lid, Slot::Shield, "Barrel Lid Shield", 9, 5, Common, "Was a barrel. Now it's a career."),
    cover(Look::Riot, Slot::Shield, "Riot Shield", 40, 15, Uncommon, "See 'em coming, and stay put."),
];

// ── How it all looks ────────────────────────────────────────────────────────────────────────

/// Wood, its light side and its dark one, then an accent and its light side.
type Finish = [&'static str; 5];
const WALNUT: Finish = ["#8a4f28", "#b87440", "#5c3118", "#d9a93c", "#ffe08a"];
const CHERRY: Finish = ["#7c2f1e", "#a8492e", "#521c12", "#d9a93c", "#ffe08a"];
const HONEY: Finish = ["#b27a3a", "#d9a45c", "#7e5222", "#c9882e", "#f7cf74"];
const BLACK: Finish = ["#33383f", "#565e69", "#20242a", "#d2552e", "#ff9a5c"];
const OLIVE: Finish = ["#5b6338", "#7f8a50", "#3c4224", "#d9a93c", "#ffe08a"];
const BRASS: Finish = ["#6a3a1e", "#96562e", "#42220f", "#c8902a", "#ffd76a"];
const BONE: Finish = ["#e2d3b0", "#fbf1d6", "#a8946a", "#7fe8ff", "#e4fbff"];

fn canvas(w: usize, h: usize, f: Finish) -> Canvas {
    Canvas::new(
        w,
        h,
        &["#1c1418", f[0], f[1], f[2], "#646f7c", "#a9b6c2", "#3a424c", f[3], f[4], "#6b4226", "#f4fbff", "#c5dce6"],
    )
}
const OUTLINE: u8 = 1;
const WOOD: u8 = 2;
const WOOD_HI: u8 = 3;
const WOOD_DK: u8 = 4;
const STEEL: u8 = 5;
const STEEL_HI: u8 = 6;
const STEEL_DK: u8 = 7;
const TRIM: u8 = 8;
const TRIM_HI: u8 = 9;
const LEATHER: u8 = 10;
const WHITE: u8 = 11;
const GLASS: u8 = 12;

/// Draws a long gun laid out 44 x 14 at any size, with its left end and top at `(x, y)`.
struct Pen<'a> {
    c: &'a mut Canvas,
    x: f32,
    y: f32,
    k: f32,
}

impl Pen<'_> {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u8) {
        let (x0, y0) = ((self.x + x * self.k).round() as isize, (self.y + y * self.k).round() as isize);
        let (x1, y1) = ((self.x + (x + w) * self.k).round() as isize, (self.y + (y + h) * self.k).round() as isize);
        self.c.rect(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1), col);
    }

    /// The shape between a left edge and a right one: `(x, top, bottom)` each.
    fn taper(&mut self, a: (f32, f32, f32), b: (f32, f32, f32), col: u8) {
        let (x0, x1) = ((self.x + a.0 * self.k).round() as isize, (self.x + b.0 * self.k).round() as isize);
        for x in x0..x1 {
            let t = (x - x0) as f32 / (x1 - x0 - 1).max(1) as f32;
            let at = |p: f32, q: f32| (self.y + (p + (q - p) * t) * self.k).round() as isize;
            let (top, bottom) = (at(a.1, b.1), at(a.2, b.2));
            self.c.vline(x, top, bottom.max(top + 1) - 1, col);
        }
    }

    /// The butt of the gun, up to the action.
    fn stock(&mut self, plate: u8) {
        self.taper((1.0, 5.5, 13.0), (14.0, 4.5, 9.0), WOOD);
        self.taper((1.0, 11.0, 13.0), (14.0, 8.0, 9.0), WOOD_DK);
        self.taper((2.0, 5.5, 6.5), (13.0, 4.5, 5.5), WOOD_HI);
        self.rect(0.0, 5.5, 1.6, 7.6, plate);
    }

    fn guard(&mut self, x: f32) {
        self.rect(x, 9.0, 1.0, 2.6, STEEL_DK);
        self.rect(x, 11.0, 5.0, 1.0, STEEL_DK);
        self.rect(x + 4.0, 9.0, 1.0, 2.6, STEEL_DK);
    }

    fn barrel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x, y, w, h, STEEL);
        self.rect(x, y, w, 1.0, STEEL_HI);
    }

    fn gun(&mut self, look: Look) {
        match look {
            Look::Lever => {
                self.barrel(22.0, 4.0, 21.0, 2.0);
                self.rect(33.0, 6.2, 8.0, 1.2, STEEL_DK);
                self.rect(40.5, 2.6, 1.4, 1.4, STEEL_DK);
                self.stock(STEEL_DK);
                self.rect(13.0, 3.6, 10.0, 5.6, TRIM);
                self.rect(13.0, 3.6, 10.0, 1.0, TRIM_HI);
                self.rect(17.0, 5.6, 3.0, 1.6, STEEL_DK);
                self.guard(14.0);
                self.guard(17.0);
                self.rect(23.0, 6.0, 11.0, 3.0, WOOD);
                self.rect(23.0, 6.0, 11.0, 1.0, WOOD_HI);
                self.rect(31.0, 3.8, 1.2, 5.0, STEEL_DK);
            }
            Look::Double => {
                self.barrel(20.0, 3.0, 23.0, 2.2);
                self.rect(20.0, 5.2, 23.0, 2.0, STEEL_DK);
                self.rect(20.0, 5.2, 23.0, 0.9, STEEL);
                self.stock(STEEL_DK);
                self.rect(13.0, 3.4, 8.0, 5.6, STEEL);
                self.rect(13.0, 3.4, 8.0, 1.0, STEEL_HI);
                self.rect(15.0, 5.4, 4.0, 2.0, TRIM);
                self.rect(13.6, 1.8, 2.2, 1.8, STEEL_DK);
                self.guard(14.6);
                self.rect(21.0, 7.0, 11.0, 2.2, WOOD);
                self.rect(21.0, 7.0, 11.0, 0.9, WOOD_HI);
                self.rect(42.0, 2.0, 1.0, 1.2, TRIM_HI);
            }
            Look::Bolt => {
                self.barrel(24.0, 4.4, 19.0, 1.8);
                self.stock(LEATHER);
                self.rect(13.0, 6.0, 20.0, 3.2, WOOD);
                self.rect(13.0, 6.0, 20.0, 1.0, WOOD_HI);
                self.rect(13.0, 4.4, 12.0, 2.0, STEEL);
                self.rect(16.0, 3.4, 1.4, 1.4, STEEL_DK);
                self.rect(23.0, 3.4, 1.4, 1.4, STEEL_DK);
                self.rect(12.0, 1.0, 16.0, 2.4, STEEL_DK);
                self.rect(11.0, 0.2, 3.4, 4.0, STEEL_DK);
                self.rect(26.0, 0.0, 4.0, 4.4, STEEL_DK);
                self.rect(28.8, 0.8, 1.2, 2.6, GLASS);
                self.rect(15.0, 1.0, 10.0, 0.8, STEEL);
                self.rect(18.0, 5.4, 1.4, 3.4, STEEL_HI);
                self.guard(14.6);
            }
            Look::Pump => {
                self.barrel(22.0, 3.6, 21.0, 2.2);
                self.rect(22.0, 6.0, 18.0, 1.8, STEEL_DK);
                self.stock(TRIM);
                self.rect(13.0, 3.4, 11.0, 5.6, STEEL_DK);
                self.rect(13.0, 3.4, 11.0, 1.0, STEEL);
                self.rect(17.0, 5.2, 4.0, 1.8, STEEL_HI);
                self.guard(14.6);
                self.rect(26.0, 5.4, 10.0, 3.8, WOOD);
                for x in [27.0, 29.6, 32.2, 34.6] {
                    self.rect(x, 5.6, 1.0, 3.4, WOOD_HI);
                }
                self.rect(42.0, 2.6, 1.0, 1.2, TRIM_HI);
            }
            Look::Blunderbuss => {
                self.rect(16.0, 3.6, 18.0, 4.0, TRIM);
                self.rect(16.0, 3.6, 18.0, 1.2, TRIM_HI);
                self.taper((33.0, 3.6, 7.6), (42.0, 0.0, 11.0), TRIM);
                self.taper((33.0, 3.6, 4.8), (42.0, 0.0, 1.8), TRIM_HI);
                self.rect(42.0, 0.0, 1.6, 11.0, STEEL_DK);
                self.stock(TRIM);
                self.rect(13.0, 7.0, 19.0, 2.4, WOOD);
                self.rect(13.0, 7.0, 19.0, 0.9, WOOD_HI);
                self.rect(14.0, 3.4, 6.0, 4.4, STEEL);
                self.rect(14.0, 1.6, 2.6, 2.4, STEEL_DK);
                self.rect(25.0, 3.4, 1.4, 6.0, STEEL_DK);
                self.guard(15.0);
            }
            _ => {
                // The Slayer: bone and black iron, with something alight in it.
                self.barrel(22.0, 3.6, 19.0, 2.8);
                self.taper((24.0, 6.4, 9.6), (43.6, 6.4, 7.0), STEEL_HI);
                self.stock(STEEL_DK);
                self.rect(3.0, 7.0, 7.0, 2.0, TRIM);
                self.rect(4.0, 7.2, 4.0, 1.0, TRIM_HI);
                self.rect(13.0, 2.8, 11.0, 6.4, STEEL_DK);
                self.rect(13.0, 2.8, 11.0, 1.0, STEEL);
                self.rect(15.6, 4.4, 5.6, 2.8, TRIM);
                self.rect(17.0, 4.8, 2.6, 1.6, TRIM_HI);
                for x in [26.0, 30.0, 34.0, 38.0] {
                    self.rect(x, 4.2, 1.8, 1.4, TRIM);
                }
                self.rect(41.0, 2.6, 2.6, 4.4, TRIM);
                self.rect(41.6, 3.4, 1.4, 2.6, TRIM_HI);
                self.guard(14.6);
            }
        }
    }
}

fn finish(look: Look) -> Finish {
    match look {
        Look::Lever | Look::Knife | Look::Crossbow => WALNUT,
        Look::Double | Look::Revolver | Look::Lid => CHERRY,
        Look::Bolt | Look::Hatchet | Look::Bow => HONEY,
        Look::Pump | Look::Pistol | Look::Bulletproof => BLACK,
        Look::Blunderbuss | Look::Peacekeeper | Look::Duster => BRASS,
        Look::Slayer | Look::Skull => BONE,
        Look::Cap | Look::Helmet => OLIVE,
        Look::Plate => ["#646f7c", "#a9b6c2", "#3a424c", "#c8902a", "#ffd76a"],
        Look::Derringer => ["#d8ccb0", "#f4ecd8", "#a39678", "#c8902a", "#ffd76a"],
        Look::HuntingVest => ["#e8641c", "#ff9540", "#a83f0c", "#f2e23a", "#fff9a0"],
        Look::HardHat => ["#e8b41c", "#ffdc5c", "#a87a0c", "#8c97a3", "#dfe7ee"],
        Look::Riot => ["#2f3a48", "#53647a", "#1e2630", "#8fd0ec", "#d8f3ff"],
    }
}

fn is_long(look: Look) -> bool {
    matches!(look, Look::Lever | Look::Double | Look::Bolt | Look::Pump | Look::Blunderbuss | Look::Slayer)
}

/// The things that aren't long guns, 24 x 24.
fn small(c: &mut Canvas, look: Look) {
    match look {
        Look::Derringer => {
            c.rect(8, 7, 12, 3, STEEL);
            c.hline(8, 19, 7, STEEL_HI);
            c.rect(8, 10, 12, 2, STEEL_DK);
            c.rect(5, 8, 5, 5, TRIM);
            c.hline(5, 9, 8, TRIM_HI);
            c.rect(4, 6, 2, 3, STEEL_DK);
            for i in 0..6 {
                c.rect(5 - i / 2, 12 + i, 4, 1, WOOD);
                c.set(5 - i / 2, 12 + i, WOOD_HI);
                c.set(8 - i / 2, 12 + i, WOOD_DK);
            }
            c.vline(10, 12, 14, STEEL_DK);
            c.set(9, 15, STEEL_DK);
        }
        Look::Revolver | Look::Peacekeeper => {
            let long = look == Look::Peacekeeper;
            let end = if long { 22 } else { 20 };
            c.rect(12, 6, end - 11, 3, STEEL);
            c.hline(12, end, 6, STEEL_HI);
            c.hline(12, end - 2, 9, STEEL_DK);
            c.set(end, 5, if long { TRIM_HI } else { STEEL_DK });
            c.rect(5, 6, 8, 6, if long { TRIM } else { STEEL });
            c.hline(5, 12, 6, if long { TRIM_HI } else { STEEL_HI });
            // The cylinder
            c.rect(7, 7, 5, 5, STEEL_HI);
            c.hline(7, 11, 9, STEEL_DK);
            c.hline(7, 11, 11, STEEL);
            c.rect(3, 4, 2, 3, STEEL_DK);
            c.set(4, 7, STEEL_DK);
            for i in 0..8 {
                let x = 4 - i / 3;
                c.rect(x, 12 + i, 4, 1, WOOD);
                c.set(x, 12 + i, WOOD_HI);
                c.set(x + 3, 12 + i, WOOD_DK);
            }
            c.set(4, 15, TRIM_HI);
            c.vline(12, 12, 14, STEEL_DK);
            c.hline(9, 11, 15, STEEL_DK);
            c.set(9, 13, STEEL_HI);
        }
        Look::Pistol => {
            c.rect(3, 6, 18, 4, STEEL);
            c.hline(3, 20, 6, STEEL_HI);
            for x in [4, 6, 8] {
                c.vline(x, 7, 9, STEEL_DK);
            }
            c.rect(12, 7, 4, 1, STEEL_DK);
            c.rect(4, 10, 15, 2, STEEL_DK);
            c.set(20, 5, TRIM_HI);
            c.set(3, 5, STEEL_DK);
            for i in 0..8 {
                let x = 5 - i / 3;
                c.rect(x, 12 + i, 5, 1, WOOD);
                c.set(x + 1 + i % 2, 12 + i, WOOD_HI);
                c.set(x + 4, 12 + i, WOOD_DK);
            }
            c.vline(13, 12, 14, STEEL_DK);
            c.hline(10, 12, 15, STEEL_DK);
            c.set(11, 13, STEEL_HI);
        }
        Look::Knife => {
            for i in 0..10 {
                c.set(10 + i, 13 - i, STEEL_HI);
                c.set(11 + i, 13 - i, WHITE);
                c.set(11 + i, 14 - i, STEEL);
                if i < 8 {
                    c.set(12 + i, 14 - i, STEEL);
                }
            }
            c.line(7, 11, 12, 16, TRIM);
            c.line(8, 11, 13, 16, TRIM_HI);
            for i in 0..5 {
                c.rect(4 + i, 18 - i, 3, 2, WOOD);
                c.set(4 + i, 18 - i, WOOD_HI);
            }
            c.rect(3, 19, 2, 2, TRIM);
        }
        Look::Hatchet => {
            for i in 0..15 {
                c.rect(4 + i * 4 / 5, 19 - i, 2, 2, WOOD);
                c.set(4 + i * 4 / 5, 19 - i, WOOD_HI);
            }
            c.rect(4, 17, 3, 3, LEATHER);
            c.rect(12, 4, 5, 5, STEEL_DK);
            for i in 0..5 {
                c.vline(16 + i, 4 - i / 2, 9 + i, if i > 2 { STEEL_HI } else { STEEL });
            }
            c.vline(20, 3, 12, WHITE);
        }
        Look::Bow => {
            for i in 0..=40 {
                let a = (i as f32 / 40.0 - 0.5) * 2.5;
                let (x, y) = (6.0 + a.cos() * 10.0, 11.5 + a.sin() * 10.4);
                c.rect(x.round() as isize, y.round() as isize, 2, 1, if i < 20 { WOOD_HI } else { WOOD });
            }
            c.rect(15, 9, 3, 5, LEATHER);
            c.line(9, 2, 9, 21, WHITE);
            c.hline(4, 19, 11, WOOD_DK);
            c.rect(19, 10, 3, 3, STEEL_HI);
            c.rect(3, 10, 3, 3, TRIM);
            c.set(3, 11, TRIM_HI);
        }
        Look::Crossbow => {
            c.rect(2, 11, 17, 3, WOOD);
            c.hline(2, 18, 11, WOOD_HI);
            c.rect(1, 11, 4, 6, WOOD);
            c.vline(1, 11, 16, WOOD_DK);
            for i in 0..=20 {
                let a = (i as f32 / 20.0 - 0.5) * 2.6;
                c.rect((11.0 + a.cos() * 8.0).round() as isize, (12.0 + a.sin() * 9.0).round() as isize, 2, 1, STEEL);
            }
            c.line(12, 4, 8, 12, WHITE);
            c.line(12, 20, 8, 12, WHITE);
            c.hline(8, 21, 10, TRIM);
            c.set(22, 10, STEEL_HI);
            c.vline(9, 14, 17, STEEL_DK);
            c.rect(18, 10, 2, 5, STEEL_DK);
        }
        Look::HuntingVest | Look::Bulletproof | Look::Plate => {
            c.rect(5, 3, 14, 18, WOOD);
            c.rect(3, 4, 4, 4, WOOD);
            c.rect(17, 4, 4, 4, WOOD);
            c.vline(5, 6, 20, WOOD_HI);
            c.vline(18, 6, 20, WOOD_DK);
            // The neck, and the arm holes
            for i in 0..5 {
                c.hline(9 + i / 2, 14 - i / 2, 2 + i, 0);
            }
            c.rect(2, 8, 3, 6, 0);
            c.rect(19, 8, 3, 6, 0);
            match look {
                Look::HuntingVest => {
                    c.vline(12, 7, 20, WOOD_DK);
                    c.rect(7, 4, 2, 17, TRIM);
                    c.rect(15, 4, 2, 17, TRIM);
                    c.rect(5, 15, 14, 2, TRIM_HI);
                    c.set(12, 10, STEEL_HI);
                    c.set(12, 13, STEEL_HI);
                }
                Look::Bulletproof => {
                    c.rect(7, 8, 10, 6, WOOD_HI);
                    c.hline(7, 16, 8, STEEL_HI);
                    for x in [6, 10, 14] {
                        c.rect(x, 16, 4, 4, WOOD_DK);
                        c.hline(x, x + 2, 16, WOOD_HI);
                    }
                    c.rect(9, 10, 6, 2, TRIM);
                    c.hline(9, 14, 10, TRIM_HI);
                }
                _ => {
                    c.rect(6, 4, 12, 16, STEEL);
                    c.rect(3, 4, 5, 4, STEEL_HI);
                    c.rect(16, 4, 5, 4, STEEL);
                    for i in 0..5 {
                        c.hline(9 + i / 2, 14 - i / 2, 2 + i, 0);
                    }
                    c.rect(7, 7, 4, 6, STEEL_HI);
                    c.vline(12, 7, 19, STEEL_DK);
                    for y in [14, 17] {
                        c.hline(6, 17, y, STEEL_DK);
                        c.hline(7, 16, y + 1, STEEL_HI);
                    }
                    for (x, y) in [(5, 5), (18, 5), (7, 13), (16, 13)] {
                        c.set(x, y, TRIM_HI);
                    }
                }
            }
        }
        Look::Duster => {
            c.rect(6, 3, 12, 12, WOOD);
            for y in 12..23 {
                let out = (y - 12) / 4;
                c.hline(6 - out, 17 + out, y, WOOD);
            }
            c.rect(3, 4, 4, 11, WOOD_HI);
            c.rect(17, 4, 4, 11, WOOD_DK);
            c.rect(3, 13, 4, 2, LEATHER);
            c.rect(17, 13, 4, 2, LEATHER);
            c.vline(12, 6, 22, WOOD_DK);
            for i in 0..6 {
                c.hline(8 + i / 2, 9 + i / 2, 3 + i, WOOD_HI);
                c.hline(14 - i / 2, 15 - i / 2, 3 + i, WOOD_HI);
            }
            c.rect(10, 2, 4, 3, 0);
            for y in [9, 12, 15] {
                c.set(11, y, TRIM_HI);
            }
            c.hline(7, 16, 17, LEATHER);
        }
        Look::Cap => {
            c.circle(10.5, 12.0, 7.5, 6.5, WOOD);
            c.rect(2, 14, 20, 8, 0);
            c.rect(3, 13, 16, 2, WOOD_DK);
            c.rect(16, 14, 7, 2, WOOD_DK);
            c.hline(16, 22, 14, WOOD_HI);
            for (x, y) in [(6, 8), (9, 11), (14, 7), (5, 11), (15, 11)] {
                c.rect(x, y, 2, 2, WOOD_HI);
            }
            for (x, y) in [(8, 7), (12, 10), (7, 12)] {
                c.rect(x, y, 2, 1, WOOD_DK);
            }
            c.rect(12, 8, 3, 3, WHITE);
        }
        Look::HardHat => {
            c.circle(11.5, 13.0, 8.5, 7.5, WOOD);
            c.rect(2, 15, 20, 8, 0);
            c.rect(2, 14, 20, 2, WOOD_DK);
            c.hline(2, 21, 14, WOOD_HI);
            c.rect(10, 5, 3, 9, WOOD_HI);
            c.vline(7, 7, 12, WOOD_HI);
            c.vline(16, 8, 13, WOOD_DK);
            c.rect(9, 9, 5, 4, TRIM);
            c.rect(10, 10, 3, 2, TRIM_HI);
        }
        Look::Helmet => {
            c.circle(11.5, 13.0, 9.0, 8.5, WOOD);
            c.rect(1, 16, 22, 8, 0);
            c.rect(2, 14, 20, 2, WOOD_DK);
            c.circle(8.5, 9.0, 3.0, 2.4, WOOD_HI);
            c.hline(4, 19, 12, WOOD_DK);
            c.rect(4, 16, 2, 4, LEATHER);
            c.rect(18, 16, 2, 4, LEATHER);
            c.set(5, 13, TRIM_HI);
            c.set(18, 13, TRIM_HI);
        }
        Look::Skull => {
            c.circle(11.5, 11.0, 8.0, 7.5, WOOD);
            c.circle(9.5, 8.0, 3.6, 2.8, WOOD_HI);
            c.rect(6, 15, 11, 5, WOOD);
            c.rect(6, 10, 4, 4, OUTLINE);
            c.rect(13, 10, 4, 4, OUTLINE);
            c.rect(7, 11, 2, 2, TRIM);
            c.rect(14, 11, 2, 2, TRIM);
            c.set(8, 11, TRIM_HI);
            c.set(15, 11, TRIM_HI);
            c.rect(11, 14, 1, 2, OUTLINE);
            for x in [8, 10, 12, 14] {
                c.vline(x, 17, 19, WOOD_DK);
            }
            for i in 0..5 {
                c.rect(3 - i / 2, 7 - i, 2, 2, WOOD_DK);
                c.rect(18 + i / 2, 7 - i, 2, 2, WOOD_DK);
            }
        }
        Look::Lid => {
            c.circle(11.5, 11.5, 9.6, 9.6, STEEL);
            c.circle(11.5, 11.5, 8.0, 8.0, WOOD);
            for x in [7, 11, 15] {
                c.vline(x, 4, 19, WOOD_DK);
            }
            c.vline(9, 5, 18, WOOD_HI);
            c.vline(13, 5, 18, WOOD_HI);
            c.rect(4, 10, 16, 3, STEEL_DK);
            c.hline(4, 19, 10, STEEL_HI);
            c.circle(11.5, 11.5, 2.4, 2.4, TRIM);
            c.set(11, 11, TRIM_HI);
        }
        _ => {
            // The riot shield
            c.rect(5, 1, 14, 22, WOOD);
            c.rect(6, 2, 12, 20, TRIM);
            c.rect(7, 3, 10, 6, TRIM_HI);
            for i in 0..7 {
                c.set(8 + i, 9 - i, WHITE);
                c.set(9 + i, 9 - i, WHITE);
            }
            c.rect(6, 11, 12, 5, WOOD);
            c.hline(6, 17, 11, WOOD_HI);
            c.rect(9, 13, 6, 1, WHITE);
            c.rect(5, 21, 14, 2, WOOD_DK);
        }
    }
}

fn picture(i: usize) -> String {
    let look = STOCK[i].look;
    let mut c = canvas(24, 24, finish(look));
    if is_long(look) {
        Pen { c: &mut c, x: 1.0, y: 7.0, k: 0.5 }.gun(look);
    } else {
        small(&mut c, look);
    }
    c.auto_silhouette_outline(OUTLINE, 0);
    c.encode()
}

/// A 24 x 24 picture of something for sale, as pixel art.
pub fn gear_art(idx: usize) -> &'static str {
    static ART: OnceLock<Vec<String>> = OnceLock::new();
    &ART.get_or_init(|| (0..STOCK.len()).map(picture).collect())[idx.min(STOCK.len() - 1)]
}

/// How many different long guns there are to hang on a wall ([`wall_gun`]).
pub const WALL_GUNS: usize = 12;

/// A long gun as it hangs on the wall, 46 x 16: the six Harry sells, and then as many again in
/// other woods.
pub fn wall_gun(n: usize) -> &'static PixelArt {
    static ART: OnceLock<Vec<PixelArt>> = OnceLock::new();
    &ART.get_or_init(|| {
        let looks = [Look::Lever, Look::Double, Look::Bolt, Look::Pump, Look::Blunderbuss, Look::Slayer];
        let others = [HONEY, WALNUT, OLIVE, WALNUT, BRASS, BONE];
        (0..WALL_GUNS)
            .map(|i| {
                let look = if i == 11 { Look::Bolt } else { looks[i % 6] };
                let mut c = canvas(46, 16, if i < 6 { finish(look) } else { others[(i + usize::from(i == 11) * 2) % 6] });
                Pen { c: &mut c, x: 1.0, y: 1.0, k: 1.0 }.gun(look);
                c.auto_silhouette_outline(OUTLINE, 0);
                parse_pixel_art(&c.encode(), 64).expect("a gun")
            })
            .collect()
    })[n % WALL_GUNS]
}

/// The picture of something for sale, parsed for painting it into the shop.
pub fn gear_pixels(name: &str) -> PixelArt {
    let i = STOCK.iter().position(|g| g.name == name).unwrap_or(0);
    parse_pixel_art(gear_art(i), 24).expect("a picture")
}

/// What somebody has on ([`worn`]), drawn to go over them (24 x 32, the size they're drawn at);
/// `None` if it's nothing.
pub fn worn_art(on: [Option<usize>; 3]) -> Option<String> {
    if on.iter().all(Option::is_none) {
        return None;
    }
    let mut c = Canvas::new(
        24,
        32,
        &["#1c1418", "#e8641c", "#f2e23a", "#6a3a1e", "#96562e", "#33383f", "#565e69", "#7d8a98", "#c3ced8", "#5b6338", "#7f8a50", "#e8b41c", "#ffdc5c", "#e2d3b0", "#8fd0ec"],
    );
    let [body, head, shield] = on.map(|i| i.map(|i| STOCK[i].look));
    let vest = |c: &mut Canvas, main: u8, hi: u8| {
        c.rect(8, 14, 8, 8, main);
        c.vline(8, 14, 21, hi);
        c.hline(11, 12, 14, 0);
    };
    match body {
        Some(Look::HuntingVest) => {
            vest(&mut c, 2, 2);
            c.vline(9, 14, 21, 3);
            c.vline(14, 14, 21, 3);
            c.hline(8, 15, 19, 3);
        }
        Some(Look::Duster) => {
            vest(&mut c, 4, 5);
            c.rect(6, 15, 2, 6, 5);
            c.rect(16, 15, 2, 6, 4);
            c.rect(7, 21, 10, 5, 4);
            c.vline(7, 21, 25, 5);
            c.vline(12, 15, 25, 1);
        }
        Some(Look::Bulletproof) => {
            vest(&mut c, 6, 7);
            c.hline(9, 14, 16, 7);
            c.rect(9, 19, 2, 2, 7);
            c.rect(13, 19, 2, 2, 7);
        }
        Some(_) => {
            vest(&mut c, 8, 9);
            c.rect(6, 14, 3, 4, 9);
            c.rect(15, 14, 3, 4, 8);
            c.vline(12, 15, 21, 6);
            c.hline(8, 15, 19, 6);
        }
        None => {}
    }
    match head {
        Some(Look::Cap) => {
            c.rect(7, 3, 10, 4, 10);
            c.rect(9, 4, 2, 2, 11);
            c.rect(13, 3, 2, 2, 11);
            c.rect(15, 6, 5, 1, 1);
            c.rect(15, 5, 5, 1, 10);
        }
        Some(Look::HardHat) => {
            c.rect(7, 3, 10, 4, 12);
            c.rect(9, 2, 6, 1, 12);
            c.rect(11, 2, 2, 5, 13);
            c.rect(6, 6, 12, 1, 13);
        }
        Some(Look::Helmet) => {
            c.rect(7, 3, 10, 5, 10);
            c.rect(8, 2, 8, 1, 10);
            c.rect(8, 3, 3, 2, 11);
            c.rect(6, 7, 12, 1, 10);
        }
        Some(_) => {
            c.rect(7, 2, 10, 6, 14);
            c.rect(9, 5, 2, 2, 1);
            c.rect(13, 5, 2, 2, 1);
            c.set(9, 5, 15);
            c.set(13, 5, 15);
            c.rect(5, 1, 2, 3, 14);
            c.rect(17, 1, 2, 3, 14);
        }
        None => {}
    }
    match shield {
        Some(Look::Lid) => {
            c.circle(5.5, 19.5, 4.2, 4.2, 8);
            c.circle(5.5, 19.5, 3.2, 3.2, 5);
            c.vline(5, 17, 22, 4);
            c.hline(2, 9, 19, 6);
        }
        Some(_) => {
            c.rect(2, 13, 7, 13, 6);
            c.rect(3, 14, 5, 5, 15);
            c.rect(3, 20, 5, 5, 7);
        }
        None => {}
    }
    c.auto_silhouette_outline(1, 0);
    Some(c.encode())
}

// ── What they have, and what it does ────────────────────────────────────────────────────────

/// What this item is out of the things Harry sells, if it's one of them.
pub fn stock_of(it: &CustomItem) -> Option<usize> {
    STOCK.iter().position(|g| item_name_matches(&it.name, g.name) && (g.slot == Slot::Hand) == (it.category == "weapon"))
}

/// Whether something of this name would be taken for one of Harry's. Those are only to be had from
/// him: nobody can craft one and sell it to him.
pub fn is_his(name: &str) -> bool {
    STOCK.iter().any(|g| item_name_matches(name, g.name))
}

/// What they have out of his stock, and whether it's in use (held or worn).
pub fn owned(u: &Unit) -> Vec<(usize, bool)> {
    u.custom_items.iter().filter_map(|it| stock_of(it).map(|i| (i, u.held_item_id == Some(it.id) || u.worn.contains(&it.id)))).collect()
}

fn held(u: &Unit) -> Option<&'static Gear> {
    let id = u.held_item_id?;
    u.custom_items.iter().find(|it| it.id == id).and_then(stock_of).map(|i| &STOCK[i])
}

/// What's on their body, their head and their other arm, by its place in the stock.
pub fn worn(u: &Unit) -> [Option<usize>; 3] {
    u.worn.map(|id| {
        if id == 0 {
            return None;
        }
        u.custom_items.iter().find(|it| it.id == id).and_then(stock_of)
    })
}

/// What the weapon in their hand adds to an attack.
pub fn attack_of(u: &Unit) -> f32 {
    held(u).map_or(0.0, |g| g.attack)
}

/// How far the weapon in their hand reaches.
pub fn range_of(u: &Unit) -> f32 {
    held(u).map_or(0.0, |g| g.range)
}

/// How much of a blow their armour takes, from 0 to 1.
pub fn guard_of(u: &Unit) -> f32 {
    worn(u).iter().flatten().map(|&i| STOCK[i].guard as f32 / 100.0).sum()
}

/// Which place in [`Unit::worn`] a piece of armour goes.
fn place(slot: Slot) -> Option<usize> {
    match slot {
        Slot::Hand => None,
        Slot::Body => Some(0),
        Slot::Head => Some(1),
        Slot::Shield => Some(2),
    }
}

/// Puts a piece of armour they have on, in place of any other of its sort; `false` if this item
/// isn't armour.
pub fn wear(u: &mut Unit, item_id: u32) -> bool {
    let Some(at) = u.custom_items.iter().find(|it| it.id == item_id).and_then(stock_of).and_then(|i| place(STOCK[i].slot)) else {
        return false;
    };
    u.worn[at] = item_id;
    if u.held_item_id == Some(item_id) {
        u.held_item_id = None;
    }
    true
}

/// What they have on, by which of the slots it's in, for the notebook: body, head and shield.
pub fn worn_items(u: &Unit) -> [Option<&CustomItem>; 3] {
    u.worn.map(|id| u.custom_items.iter().find(|it| id != 0 && it.id == id && stock_of(it).is_some()))
}

// ── Asking for it ───────────────────────────────────────────────────────────────────────────

/// What people call things for short, the longer ones first.
const CALLED: [(&str, &str); 38] = [
    ("pump shotgun", "Quarry Pump Shotgun"), ("pump action", "Quarry Pump Shotgun"), ("double barrel", "Sawmill Shotgun"),
    ("shotgun", "Sawmill Shotgun"), ("hunting rifle", "Deer Creek Hunter"), ("scoped rifle", "Deer Creek Hunter"),
    ("sniper rifle", "Deer Creek Hunter"), ("sniper", "Deer Creek Hunter"), ("lever action", "Ranch Hand Rifle"),
    ("rifle", "Ranch Hand Rifle"), ("derringer", "Pocket Derringer"), ("six shooter", "Six-Shot Revolver"),
    ("revolver", "Six-Shot Revolver"), ("peacekeeper", "Dry Gulch Peacekeeper"), ("pistol", "Deputy's Pistol"),
    ("blunderbuss", "Foghorn Blunderbuss"), ("slayer", "Nephilim Slayer"), ("knife", "Trail Knife"), ("hatchet", "Camp Hatchet"),
    ("crossbow", "Cold Crown Crossbow"), ("longbow", "Redwood Longbow"), ("bow", "Redwood Longbow"),
    ("hunting vest", "Orange Hunting Vest"), ("orange vest", "Orange Hunting Vest"), ("duster", "Leather Duster"),
    ("bullet proof vest", "Bulletproof Vest"), ("body armour", "Bulletproof Vest"), ("body armor", "Bulletproof Vest"),
    ("plate armour", "Quarry Plate Armour"), ("plate armor", "Quarry Plate Armour"), ("trucker cap", "Camo Trucker Cap"),
    ("cap", "Camo Trucker Cap"), ("hard hat", "Quarry Hard Hat"), ("skull helm", "Nephilim Skull Helm"),
    ("skull helmet", "Nephilim Skull Helm"), ("barrel lid", "Barrel Lid Shield"), ("lid shield", "Barrel Lid Shield"),
    ("riot shield", "Riot Shield"),
];

/// What people ask for when they don't mind which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Gun,
    Handgun,
    Weapon,
    Armour,
    Vest,
    Helmet,
    Shield,
}

const ANY: [(&str, Sort); 14] = [
    ("gun", Sort::Gun), ("firearm", Sort::Gun), ("handgun", Sort::Handgun), ("sidearm", Sort::Handgun), ("weapon", Sort::Weapon),
    ("armour", Sort::Armour), ("armor", Sort::Armour), ("vest", Sort::Vest), ("coat", Sort::Vest), ("helmet", Sort::Helmet),
    ("helm", Sort::Helmet), ("hat", Sort::Helmet), ("headgear", Sort::Helmet), ("shield", Sort::Shield),
];

fn sort_in(text: &str) -> Option<Sort> {
    sorts_in(text).first().copied()
}

/// Every sort of thing it mentions ("all my guns and armour").
fn sorts_in(text: &str) -> Vec<Sort> {
    // ("the gun shop" isn't a gun)
    let line = format!(" {} ", plain(text)).replace(" gun shop ", " ").replace(" gun store ", " ");
    let sort = |w: &str| {
        let w = w.strip_suffix('s').unwrap_or(w);
        ANY.iter().find(|(called, _)| *called == w).map(|a| a.1)
    };
    line.split_whitespace().filter_map(sort).collect()
}

fn is_sort(i: usize, sort: Sort) -> bool {
    let g = &STOCK[i];
    match sort {
        Sort::Gun => g.kind == HANDGUNS || g.kind == LONG_GUNS,
        Sort::Handgun => g.kind == HANDGUNS,
        Sort::Weapon => g.slot == Slot::Hand,
        Sort::Armour => g.kind == ARMOUR,
        Sort::Vest => g.slot == Slot::Body,
        Sort::Helmet => g.slot == Slot::Head,
        Sort::Shield => g.slot == Slot::Shield,
    }
}

/// The thing that's named somewhere in what's said, in full or for short ("the shotgun please").
pub fn named_in(said: &str) -> Option<usize> {
    let line = format!(" {} ", plain(said));
    let says = |name: &str| line.contains(&format!(" {} ", name)) || line.contains(&format!(" {}s ", name));
    if let Some(i) = STOCK.iter().position(|g| says(&plain(g.name))) {
        return Some(i);
    }
    let short = CALLED.iter().find(|(called, _)| says(called))?.1;
    STOCK.iter().position(|g| g.name == short)
}

/// A thing by its name (with or without how rare it is), or by enough of it to be the only one
/// meant.
fn find(text: &str) -> Option<usize> {
    let want = plain(strip_rarity_prefix(text));
    if want.is_empty() {
        return None;
    }
    if let Some(i) = STOCK.iter().position(|g| plain(g.name) == want) {
        return Some(i);
    }
    named_in(text).or_else(|| {
        let mut like = (0..STOCK.len()).filter(|&i| plain(STOCK[i].name).contains(&want));
        match (like.next(), like.next()) {
            (Some(i), None) => Some(i),
            _ => None,
        }
    })
}

/// Whether this asks for something he might sell, by name or by sort.
pub fn asks_for(text: &str) -> bool {
    named_in(text).is_some() || sort_in(text).is_some()
}

/// Where the shop is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Harry, in his own shop.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

// ── Harry ───────────────────────────────────────────────────────────────────────────────────

fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Harry behind the counter if he's anywhere else, and heading nowhere else.
pub fn mind_the_shop(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (36.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Minding the gun shop";
    }
}

/// The nearest place along the counter where nothing standing on it (price board, till) hides him.
fn in_view(x: f32) -> f32 {
    const HIDDEN: [(f32, f32); 2] = [(37.7, 42.3), (49.3, 51.7)];
    let near = |(lo, hi): (f32, f32)| if x - lo < hi - x { lo } else { hi };
    HIDDEN.into_iter().find(|&(lo, hi)| x > lo && x < hi).map_or(x, near).clamp(BEHIND.0, BEHIND.2)
}

/// How far along the counter (in tiles) each customer standing at it is.
pub fn at_the_counter(world: &World) -> Vec<f32> {
    world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.name != KEEPER && in_shop(world, u))
        .map(|u| (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1))
        .filter(|&(x, y)| y < IN_FRONT + 3.0 && x > BEHIND.0 && x < BEHIND.2)
        .map(|(x, _)| x)
        .collect()
}

const SERVE: &str = "Serving a customer at the gun counter";

/// Where Harry goes next, and what for, in tiles.
fn next_job(rng: &mut crate::rng::Rng, guests: &[f32]) -> (f32, f32, &'static str) {
    let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
    if !guests.is_empty() && rng.chance(0.5) {
        let x = guests[rng.range_usize(guests.len())];
        return (in_view(x + rng.next_f32() - 0.5), AT_COUNTER, "Showing off his favorite rifle");
    }
    match rng.range_usize(10) {
        0..=2 => (anywhere, AT_WALL + rng.next_f32() * 0.4, "Straightening the guns on the wall"),
        3 => (in_view(anywhere), 7.0 + rng.next_f32(), "Sweeping up behind the gun counter"),
        4..=5 => (in_view(anywhere), AT_COUNTER, "Polishing a rifle barrel"),
        6 => (52.4, AT_COUNTER, "Counting the gun shop's takings"),
        7 => (in_view(anywhere), AT_COUNTER, "Wiping down the glass counter"),
        _ => (in_view(anywhere), AT_COUNTER, "Minding the gun shop"),
    }
}

/// One tick of Harry about his work.
pub(crate) fn step_keeper(u: &mut Unit, rng: &mut crate::rng::Rng, guests: &[f32]) {
    mind_the_shop(u);
    if bar::done_there(u, rng, u.home_activity == SERVE) {
        bar::next_errand(u, rng, BEHIND, "Minding the gun shop", |rng| next_job(rng, guests));
    }
}

// ── What customers do ───────────────────────────────────────────────────────────────────────

/// Goes to the shop if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let places: Vec<f32> = at_the_counter(world);
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            // The nearest bit of counter with nobody at it
            let x = [36.5, 43.5, 33.5, 46.5, 30.5, 48.5, 27.5]
                .into_iter()
                .find(|x| !places.iter().any(|p| (p - x).abs() < 1.6))
                .unwrap_or(36.5);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Browsing at the gun counter";
        }
    }
    Ok(text)
}

/// Out of the shop, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now)
}

fn harry_says(world: &mut World, to: &str, line: String) {
    if let Some(hi) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let _ = world.push_chat_message(hi, Some(to), &line);
    }
}

/// Buys something from Harry with the customer's `gold`: it goes in their inventory, to hold or
/// put on when they like. They go to the shop first if they aren't in it. `text` is its name, or
/// just a sort ("a gun"), when it's something of that sort they can afford and don't have.
pub fn buy(world: &mut World, unit_id: u32, text: &str, gold: i64, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Gun Shop in this world.".to_string());
    }
    let has: Vec<usize> = owned(&world.units[ui]).into_iter().map(|o| o.0).collect();
    let idx = match (find(text), sort_in(text)) {
        (Some(i), _) => i,
        (None, Some(sort)) => {
            let new: Vec<usize> = (0..STOCK.len()).filter(|i| is_sort(*i, sort) && !has.contains(i)).collect();
            let afford: Vec<usize> = new.iter().copied().filter(|&i| STOCK[i].price <= gold).collect();
            match (afford.is_empty(), new.iter().copied().min_by_key(|&i| STOCK[i].price)) {
                (false, _) => afford[world.tick_count as usize / 7 % afford.len()],
                (true, Some(cheapest)) => cheapest,
                (true, None) => return Err("Harry has nothing like that they don't have already.".to_string()),
            }
        }
        (None, None) if text.trim().is_empty() => return Err("Say what to buy: Harry has a price board.".to_string()),
        (None, None) => return Err(format!("Harry doesn't sell '{}'. Pick something off his price board by its name.", text.trim())),
    };
    let g = STOCK[idx];
    let name = world.units[ui].name.clone();
    if has.contains(&idx) {
        return Err(format!("{} already has {}.", name, a(g.name)));
    }
    if g.price > gold {
        return Err(format!("{} costs {} coins, and {} has {}.", the(g.name), g.price, name, gold));
    }
    go(world, unit_id, now)?;
    pack(world, ui, idx)?;
    serve(world, ui);
    let patter = if g.slot == Slot::Hand {
        ["She's a beaut.", "Point that end away from me.", "Now that's freedom, friend.", "Treat her right."]
    } else {
        ["Fits ya like a glove.", "Now you're dressed for town.", "Bring it back if it don't work.", "Lookin' sharp, friend."]
    };
    let line = format!("{}, {} coins. {}", g.name, g.price, bar::picked(world, &patter));
    harry_says(world, &name, line);
    let how = if g.slot == Slot::Hand { "ready to hold" } else { "ready to put on" };
    Ok(Order { cost: g.price, text: format!("{} bought {} for {} coins. It's in the inventory, {}.", name, a(g.name), g.price, how) })
}

/// What Harry gives for one of the things he sells: half its price, so there's nothing to be made
/// by buying and selling back.
pub fn gives(g: &Gear) -> i64 {
    (g.price + 1) / 2
}

/// Sells Harry something of his they're carrying, held and worn or not; they go to the shop first
/// if they aren't in it. `text` is its name or a sort ("the shield"), or "all" of a sort. The
/// order's cost is what they pay, so it's below nothing.
pub fn sell(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<Order, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Gun Shop in this world.".to_string());
    }
    let u = &world.units[ui];
    let name = u.name.clone();
    let line = format!(" {} ", plain(text));
    let every = [" all ", " everything ", " every "].iter().any(|w| line.contains(w));
    let mut going: Vec<usize> = match find(text) {
        Some(i) => owned(u).into_iter().map(|o| o.0).filter(|&o| o == i).collect(),
        None if every => {
            let sorts = sorts_in(text);
            owned(u).into_iter().map(|o| o.0).filter(|&i| sorts.is_empty() || sorts.iter().any(|&s| is_sort(i, s))).collect()
        }
        None if text.trim().is_empty() => return Err("Say what to sell.".to_string()),
        None => carried(u, text, true).into_iter().collect(),
    };
    going.sort_unstable();
    going.dedup();
    if going.is_empty() {
        let what = find(text).map_or_else(|| "anything like that from the Gun Shop".to_string(), |i| a(STOCK[i].name));
        return Err(format!("{} doesn't have {}. Harry only buys back the sort of things he sells.", name, what));
    }
    go(world, unit_id, now)?;
    serve(world, ui);
    let mut paid = 0;
    for &i in &going {
        let u = &mut world.units[ui];
        let Some(at) = u.custom_items.iter().position(|it| stock_of(it) == Some(i)) else { continue };
        paid += gives(&STOCK[i]);
        if u.custom_items[at].qty > 1 {
            u.custom_items[at].qty -= 1;
            continue;
        }
        let id = u.custom_items.remove(at).id;
        if u.held_item_id == Some(id) {
            u.held_item_id = None;
        }
        for w in &mut u.worn {
            if *w == id {
                *w = 0;
            }
        }
    }
    let sold = listed(&going.iter().map(|&i| STOCK[i].name).collect::<Vec<_>>());
    let patter = ["I'll take it off your hands.", "Somebody'll want that.", "Back on the wall she goes.", "Pleasure doin' business."];
    harry_says(world, &name, format!("{}, I'll give ya {} coins. {}", if going.len() > 1 { "The lot" } else { STOCK[going[0]].name }, paid, bar::picked(world, &patter)));
    Ok(Order { cost: -paid, text: format!("{} sold the {} to Harry for {} coins.", name, sold, paid) })
}

/// "this, that and the other".
fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [most @ .., last] => format!("{} and {}", most.join(", "), last),
    }
}

/// Harry comes over to serve them.
fn serve(world: &mut World, ui: usize) {
    let x = in_view(world.units[ui].home_target_x * ROOM.0) / ROOM.0;
    if let Some(hi) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let h = &mut world.units[hi];
        (h.home_target_x, h.home_target_y, h.home_activity) = (x, AT_COUNTER / ROOM.1, SERVE);
    }
}

fn a(name: &str) -> String {
    format!("{} {}", if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" }, name)
}

fn the(name: &str) -> String {
    format!("The {}", name)
}

/// One of the things for sale, as it is in somebody's inventory (but for its number).
pub fn item(idx: usize) -> CustomItem {
    let g = STOCK[idx];
    let does = if g.slot == Slot::Hand { format!("+{} attack", g.attack) } else { format!("+{}% defence", g.guard) };
    let (category, hold) = match g.slot {
        Slot::Hand => ("weapon", "tool"),
        Slot::Body => ("armor", "mascot"),
        Slot::Head => ("armor", "wear_hat"),
        Slot::Shield => ("armor", "shield"),
    };
    let name = crate::world::format_item_name_with_rarity(g.name, category, hold, g.rarity);
    let abilities = crate::combat::assign_weapon_abilities(&name, category, hold, g.rarity, 0);
    CustomItem {
        id: 0,
        name,
        category: category.to_string(),
        description: format!("{}. {}", does, g.note),
        qty: 1,
        art: gear_art(idx).to_string(),
        hold_style: hold.to_string(),
        anim_frames: Vec::new(),
        anim_fps: 0,
        anim_motion: "none".to_string(),
        rarity: g.rarity,
        abilities,
    }
}

/// Puts one of the things for sale in their inventory, not held or worn.
pub fn pack(world: &mut World, ui: usize, idx: usize) -> Result<u32, String> {
    let held = world.units[ui].held_item_id;
    let it = item(idx);
    let id = world.give_custom_item_with_rarity(
        ui,
        STOCK[idx].name.to_string(),
        it.category,
        it.description,
        1,
        it.art,
        it.hold_style,
        false,
        Vec::new(),
        0,
        "none".to_string(),
        Some(it.rarity),
    )?;
    world.units[ui].held_item_id = held;
    Ok(id)
}

/// One they're carrying that this names or asks for; `unused` if it should be one that isn't
/// held or worn.
fn carried(u: &Unit, text: &str, unused: bool) -> Option<usize> {
    let has = owned(u);
    if let Some(i) = find(text) {
        return has.iter().any(|h| h.0 == i).then_some(i);
    }
    let sort = sort_in(text)?;
    let like = |free: bool| has.iter().filter(move |h| !free || !h.1).map(|h| h.0).filter(|&i| is_sort(i, sort)).max_by_key(|&i| STOCK[i].price);
    if unused { like(true).or_else(|| like(false)) } else { like(false) }
}

fn item_id(u: &Unit, idx: usize) -> Option<u32> {
    u.custom_items.iter().find(|it| stock_of(it) == Some(idx)).map(|it| it.id)
}

/// Holds a weapon they're carrying, or puts on a piece of armour.
pub fn put_on(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    // "Put your armour on" is all of it.
    if find(text).is_none() && sort_in(text) == Some(Sort::Armour) {
        let mut pieces: Vec<usize> = owned(u).into_iter().map(|o| o.0).filter(|&i| STOCK[i].slot != Slot::Hand).collect();
        if pieces.is_empty() {
            return Err(format!("{} doesn't have any armour. Harry sells it at the Gun Shop.", u.name));
        }
        pieces.sort_by_key(|&i| STOCK[i].guard);
        for i in pieces {
            if let Some(id) = item_id(u, i) {
                wear(u, id);
            }
        }
        return Ok(format!("{} put on the armour: {}% defence.", u.name, (guard_of(u) * 100.0).round()));
    }
    let Some(idx) = carried(u, text, true) else {
        let what = find(text).map_or_else(|| "anything like that".to_string(), |i| a(STOCK[i].name));
        return Err(format!("{} doesn't have {}. Harry sells weapons and armour at the Gun Shop.", u.name, what));
    };
    let g = STOCK[idx];
    let id = item_id(u, idx).unwrap_or(0);
    if wear(u, id) {
        return Ok(format!("{} put on the {}: {}% defence.", u.name, g.name, (guard_of(u) * 100.0).round()));
    }
    u.held_item_id = Some(id);
    Ok(format!("{} is holding the {}: +{} attack.", u.name, g.name, g.attack))
}

/// Puts away what they're holding, or takes off what they're wearing.
pub fn take_off(world: &mut World, unit_id: u32, text: &str, now: i64) -> Result<String, String> {
    let ui = bar::awake(world, unit_id, now)?;
    let u = &mut world.units[ui];
    let using: Vec<usize> = owned(u).into_iter().filter(|o| o.1).map(|o| o.0).collect();
    let off: Vec<usize> = match (find(text), sort_in(text)) {
        (Some(i), _) => using.iter().copied().filter(|&o| o == i).collect(),
        (None, Some(sort)) => using.iter().copied().filter(|&o| is_sort(o, sort)).collect(),
        (None, None) => using,
    };
    if off.is_empty() {
        return Err(format!("{} isn't holding or wearing anything like that.", u.name));
    }
    let ids: Vec<u32> = off.iter().filter_map(|&i| item_id(u, i)).collect();
    if u.held_item_id.is_some_and(|h| ids.contains(&h)) {
        u.held_item_id = None;
    }
    for w in &mut u.worn {
        if ids.contains(w) {
            *w = 0;
        }
    }
    let names: Vec<&str> = off.iter().map(|&i| STOCK[i].name).collect();
    let all_held = off.iter().all(|&i| STOCK[i].slot == Slot::Hand);
    Ok(format!("{} {} the {}.", u.name, if all_held { "put away" } else { "took off" }, names.join(" and the ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::residents::{self, RESIDENT_USER_ID};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    /// The town with Harry moved in, and a customer standing on the square.
    fn town() -> (World, AgentScheduler, u32, u32) {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        let hi = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&world, hi).unwrap();
        let harry = sched
            .register_character(&mut world, "harry".into(), RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![])
            .unwrap()
            .unit_id;
        sched.set_routine("harry", residents::routine(hi)).unwrap();
        residents::move_in(&mut world, harry, hi);
        let guest = sched
            .register_character(&mut world, "guest".into(), "player-1".into(), "Guest".into(), Race::Human, String::new(), None, vec![])
            .unwrap()
            .unit_id;
        world.units.iter_mut().find(|u| u.id == guest).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, sched, harry, guest)
    }

    fn unit(world: &World, id: u32) -> &Unit {
        world.units.iter().find(|u| u.id == id).unwrap()
    }

    #[test]
    fn harry_is_always_behind_the_counter() {
        let (mut world, mut sched, harry, guest) = town();
        let (sx, sy) = shop_at(&world).unwrap();
        let plane = world.interior_plane(sx, sy).unwrap();
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "no floor at {},{}", x, y);
            }
        }
        for x in [27.5, 30.5, 33.5, 36.5, 43.5, 46.5, 48.5] {
            assert!(plane.is_ground_norm(x / ROOM.0, IN_FRONT / ROOM.1), "nowhere to stand at {}", x);
        }
        let mut seen = std::collections::HashSet::new();
        let (mut still, mut was) = (0, (0.0, 0.0));
        for minute in (0..1440u16).step_by(4) {
            sched.step(&mut world, NOW + minute as i64, minute);
            if minute == 720 {
                let why = buy(&mut world, guest, "Trail Knife", 50, NOW + 720).unwrap_err();
                assert_eq!(crate::village::travel::wanted_at(&why), Some(SHOP), "they've to go there first");
                world.enter_home(guest, sx, sy);
                buy(&mut world, guest, "Trail Knife", 50, NOW + 720).unwrap();
            }
            for t in 0..20 {
                world.tick();
                let u = unit(&world, harry);
                let at = (u.home_room_x * ROOM.0, u.home_room_y * ROOM.1);
                assert!(keeps_shop(&world, u) && behind(u.home_room_x, u.home_room_y), "Harry's at {:?}", at);
                let step = ((at.0 - was.0).powi(2) + (at.1 - was.1).powi(2)).sqrt();
                assert!((minute == 0 && t == 0) || step < 1.0, "he went {} tiles in a tick", step);
                still += (step < 0.001) as usize;
                // Stood still, he's never where the price board or the till hides him
                assert!(step >= 0.001 || at.1 < AT_COUNTER - 1.2 || (in_view(at.0) - at.0).abs() < 0.01, "he can't be seen at {:?}", at);
                was = at;
                seen.insert(at.0 as usize);
            }
        }
        assert!(seen.len() > 15, "he gets about: {:?}", seen);
        assert!((1500..6000).contains(&still), "and stops to do things: {} of 7200", still);
        // Wherever he's put (as after a restart), he's back on the next step
        let u = world.units.iter_mut().find(|u| u.id == harry).unwrap();
        (u.home_room_x, u.home_room_y, u.home_target_x, u.home_target_y) = (0.5, 0.5, 0.5, 0.5);
        sched.step(&mut world, NOW, 180);
        assert!(behind(unit(&world, harry).home_room_x, unit(&world, harry).home_room_y));
    }

    #[test]
    fn everything_can_be_bought_once_and_used() {
        let (mut world, _, _, guest) = town();
        let bare = (unit(&world, guest).attack_damage(0), unit(&world, guest).damage_multiplier());
        assert!(buy(&mut world, guest, "Steel Helmet", 3, NOW).is_err(), "not enough coins");
        assert!(!in_shop(&world, unit(&world, guest)) && owned(unit(&world, guest)).is_empty(), "and no trip for nothing");
        for (i, g) in STOCK.iter().enumerate() {
            assert_eq!(find(g.name), Some(i));
            let ui = world.units.iter().position(|u| u.id == guest).unwrap();
            let u = &mut world.units[ui];
            (u.held_item_id, u.worn) = (None, [0; 3]);
            u.custom_items.clear();
            let got = buy(&mut world, guest, g.name, g.price, NOW).unwrap_or_else(|e| panic!("{}: {}", g.name, e));
            assert_eq!(got.cost, g.price);
            assert_eq!(owned(unit(&world, guest)), [(i, false)], "in the inventory, not in use");
            assert!(buy(&mut world, guest, g.name, 1000, NOW).is_err(), "one's enough");
            put_on(&mut world, guest, g.name, NOW).unwrap();
            let u = unit(&world, guest);
            assert_eq!(owned(u), [(i, true)]);
            if g.slot == Slot::Hand {
                assert!(u.attack_damage(0) > bare.0, "{} does nothing", g.name);
                assert_eq!(u.damage_multiplier(), bare.1);
            } else {
                assert!(u.damage_multiplier() < bare.1, "{} does nothing", g.name);
                assert_eq!((u.attack_damage(0), u.held_item_id), (bare.0, None));
            }
            take_off(&mut world, guest, g.name, NOW).unwrap();
            assert_eq!(owned(unit(&world, guest)), [(i, false)], "still theirs");
            assert_eq!((unit(&world, guest).attack_damage(0), unit(&world, guest).damage_multiplier()), bare);
        }
    }

    #[test]
    fn harry_buys_back_what_he_sells_for_half() {
        let (mut world, _, _, guest) = town();
        for g in &STOCK {
            assert!(gives(g) >= 1 && gives(g) < g.price, "{}", g.name);
        }
        assert!(sell(&mut world, guest, "shotgun", NOW).is_err(), "nothing to sell");
        assert!(!in_shop(&world, unit(&world, guest)), "and no trip for nothing");
        for name in ["Sawmill Shotgun", "Six-Shot Revolver", "Trail Knife", "Steel Helmet", "Riot Shield"] {
            buy(&mut world, guest, name, 500, NOW).unwrap();
            put_on(&mut world, guest, name, NOW).unwrap();
        }
        put_on(&mut world, guest, "Sawmill Shotgun", NOW).unwrap();
        leave(&mut world, guest, NOW).unwrap();
        // What's in hand goes out of it, and what's worn comes off
        let got = sell(&mut world, guest, "Sawmill Shotgun", NOW).unwrap();
        assert_eq!(got.cost, -20, "{}", got.text);
        let u = unit(&world, guest);
        assert!(in_shop(&world, u) && u.held_item_id.is_none() && attack_of(u) == 0.0);
        assert_eq!(sell(&mut world, guest, "your helmet", NOW).unwrap().cost, -14);
        assert_eq!((worn(unit(&world, guest))[1], owned(unit(&world, guest)).len()), (None, 3));
        assert!(sell(&mut world, guest, "Sawmill Shotgun", NOW).is_err(), "it's gone");
        // A lot at once
        let got = sell(&mut world, guest, "sell all your weapons", NOW).unwrap();
        assert_eq!((got.cost, got.text.as_str()), (-15, "Guest sold the Six-Shot Revolver and Trail Knife to Harry for 15 coins."));
        assert_eq!(sell(&mut world, guest, "sell everything", NOW).unwrap().cost, -20);
        assert!(owned(unit(&world, guest)).is_empty() && unit(&world, guest).worn == [0; 3]);
        // And nobody can craft one of his for nothing to sell him
        let ui = world.units.iter().position(|u| u.id == guest).unwrap();
        for name in ["Nephilim Slayer", "epic nephilim slayer", "Riot Shield"] {
            let made = world.give_custom_item(ui, name.into(), "weapon".into(), "x".into(), 9, gear_art(5).into(), "tool".into(), false, vec![], 0, "none".into());
            assert!(made.is_err(), "{name}");
        }
        assert!(sell(&mut world, guest, "everything", NOW).is_err());
    }

    #[test]
    fn whats_held_and_worn_is_saved_with_the_world() {
        let (mut world, _, _, guest) = town();
        for name in ["Six-Shot Revolver", "Bulletproof Vest", "Steel Helmet", "Riot Shield"] {
            buy(&mut world, guest, name, 500, NOW).unwrap();
            put_on(&mut world, guest, name, NOW).unwrap();
        }
        // A second piece for the same place goes on instead of the first
        buy(&mut world, guest, "Camo Trucker Cap", 500, NOW).unwrap();
        put_on(&mut world, guest, "Camo Trucker Cap", NOW).unwrap();
        let back = World::from_snapshot_b64_with_speed(&world.to_snapshot_b64_with_speed(1)).unwrap().0;
        let (a, b) = (unit(&world, guest), unit(&back, guest));
        assert_eq!(owned(a).iter().filter(|o| o.1).count(), 4);
        assert_eq!((owned(a), a.worn, guard_of(a)), (owned(b), b.worn, guard_of(b)));
        assert!(worn_art(worn(b)).is_some());
    }

    #[test]
    fn everything_for_sale_is_drawn() {
        for (i, g) in STOCK.iter().enumerate() {
            let art = parse_pixel_art(gear_art(i), 24).unwrap();
            let drawn = art.pixels.iter().filter(|p| p[3] > 0).count();
            assert!(drawn > 50, "{} is hardly there: {drawn}", g.name);
            if let Ok(dir) = std::env::var("ART_OUT") {
                std::fs::write(format!("{dir}/gear-{i:02}-{}.rgba", g.name), art.pixels.concat()).unwrap();
            }
        }
        for n in 0..WALL_GUNS {
            let art = wall_gun(n);
            if let Ok(dir) = std::env::var("ART_OUT") {
                std::fs::write(format!("{dir}/wall-{n:02}.rgba"), art.pixels.concat()).unwrap();
            }
        }
    }
}
