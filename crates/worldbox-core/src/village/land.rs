//! Land for sale, and the houses people have built on it. Foreman Walt at the Construction Company
//! sells lots of open ground and builds houses on them, all for gems and never for coins. The lots
//! are out in the open country round the town and on the open ground at its edges: nowhere there's anything already
//! (nothing in the Nephilim Forest, the crater, the other towns, the ski resort, the camp or along
//! the coast). Somebody's land, with or without a house on it, can be put up at the Auction House
//! ([`super::auction`]), for gems too, and that keeps its 15% of what it fetches.
//!
//! A house's owner can lock it, so that nobody else gets in, and keep cars in its garage.
//!
//! Who owns what is kept with the town ([`Land::held`]); every area's world has a copy of it, and
//! [`step`] brings what stands on the ground there into line. What an owner does at a house out in
//! one of the areas (its lock, its garage) is passed on to the town from there ([`Land::news`]). As with the auctions, people are known
//! by a tag and not by their id, and the coins and gems are the caller's business.

use std::sync::OnceLock;

use super::bar::{self, plain, ROOM};
use super::land_art;
pub use super::land_art::{sign as sign_picture, Sign};
use super::walls::Hung;
use super::ways::{self, Spot, GRID_SIZE};
use crate::world::{custom_structure_tile_rect, CustomItem, CustomStructure, TileKind, Unit, World, WORLD_H, WORLD_W};

/// The company's name in the town plan, and who runs it.
pub const SHOP: &str = "Construction Company";
pub const KEEPER: &str = "Foreman Walt";

/// Who's down as having built a house on somebody's land: this, and then the plan's name.
const BUILT_BY: &str = "Walt's Homes: ";

/// What a lot costs, in gems.
const SMALL_GEMS: i64 = 3;
const LARGE_GEMS: i64 = 6;
/// The ones at the edge of town cost this much more.
const IN_TOWN_GEMS: i64 = 2;
/// How long a house takes to go up, in seconds.
pub const BUILD_SECS: i64 = 60;
const MAX_NAME: usize = 30;

/// A house that can be built.
#[derive(Debug, Clone, Copy)]
pub struct HousePlan {
    pub name: &'static str,
    /// In gems.
    pub price: i64,
    /// Whether it needs a large lot.
    pub large: bool,
    /// The bays in its garage: the left of each and the top, in tiles of the room, each
    /// [`super::car_lot::BAY`] big.
    pub garage: &'static [(f32, f32)],
    /// How many different things its chest holds ([`super::at_home`]).
    pub keeps: usize,
    pub note: &'static str,
}

pub const PLANS: [HousePlan; 5] = [
    HousePlan { name: "Log Cabin", price: 2, large: false, garage: &[(67.4, 38.8)], keeps: 24, note: "One snug room of split logs round a stone hearth, with a wash room and a shed for the car." },
    HousePlan { name: "Garden Cottage", price: 5, large: false, garage: &[(67.4, 36.6)], keeps: 32, note: "A bay window, a proper kitchen, a bedroom under the eaves and a garage among the flowers." },
    HousePlan { name: "Farmhouse", price: 18, large: false, garage: &[(67.4, 33.8), (67.4, 39.0)], keeps: 48, note: "A big kitchen with a long table, a parlour, a bedroom with two beds, and a barn for the cars." },
    HousePlan { name: "Modern House", price: 50, large: true, garage: &[(1.6, 7.6), (1.6, 12.8), (1.6, 18.0)], keeps: 64, note: "Glass from floor to ceiling, a sunken lounge, a pool, and a garage like an art gallery." },
    HousePlan { name: "Stone Manor", price: 160, large: true, garage: &[(68.2, 28.2), (68.2, 33.2), (68.2, 38.2), (68.2, 43.2)], keeps: 100, note: "A great hall with a piano and a staircase, a library, a bed with curtains, and a coach house." },
];

/// What a house can be painted, and what its roof can be: the name, and shades of it from light to dark.
pub const WALLS: [(&str, [&str; 2]); 6] = [
    ("White", ["#f4f1e8", "#d5d0c2"]),
    ("Cream", ["#f0deb0", "#d3bc86"]),
    ("Barn Red", ["#b0463a", "#8a3029"]),
    ("Sage Green", ["#9db88c", "#7c986c"]),
    ("Sky Blue", ["#8fbcd6", "#6c9ab6"]),
    ("Charcoal", ["#5c6470", "#434a55"]),
];
pub const ROOFS: [(&str, [&str; 3]); 6] = [
    ("Slate", ["#7d8a9c", "#5d6979", "#444e5c"]),
    ("Cedar", ["#a9794c", "#865b36", "#664226"]),
    ("Terracotta", ["#d07a4e", "#ad5a35", "#874227"]),
    ("Forest Green", ["#5f8f62", "#447048", "#305234"]),
    ("Navy", ["#54709e", "#3b527a", "#293b5b"]),
    ("Plum", ["#8f5a86", "#6f4068", "#522c4d"]),
];

/// A lot of land, sold or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plot {
    /// What it's known by: which world on the grid it's in, times eight, and which lot there.
    pub code: u16,
    pub spot: Spot,
    /// Its number there, from 1.
    pub n: u8,
    /// Where a house's own tile goes (its door's just below).
    pub x: usize,
    pub y: usize,
    pub large: bool,
}

impl Plot {
    /// The lot's corners, in tiles, all of it included.
    pub fn rect(&self) -> (usize, usize, usize, usize) {
        let (w, h) = self.size();
        let (x0, y1) = (self.x - w / 2, self.y + 3);
        (x0, y1 + 1 - h, x0 + w - 1, y1)
    }

    pub fn size(&self) -> (usize, usize) {
        if self.large { (14, 12) } else { (11, 10) }
    }

    /// What it costs, in gems.
    pub fn gems(&self) -> i64 {
        (if self.large { LARGE_GEMS } else { SMALL_GEMS }) + if self.spot.is_town() { IN_TOWN_GEMS } else { 0 }
    }

    /// The area it's in.
    pub fn area(&self) -> &'static str {
        if self.spot.is_town() { "the edge of town" } else { self.spot.name() }
    }

    /// "Lot 2, Oak Savanna"
    pub fn address(&self) -> String {
        format!("Lot {}, {}", self.n, if self.spot.is_town() { "Edge of Town" } else { self.spot.name() })
    }

    /// Where its sign stands: at the front corner, clear of the way to the door.
    pub fn sign_at(&self) -> (f32, f32) {
        let (x0, _, _, y1) = self.rect();
        (x0 as f32 + 1.8, y1 as f32 + 0.6)
    }

    fn footprint(&self) -> u8 {
        if self.large { 4 } else { 3 }
    }
}

/// The lots in each area: across, down, and whether it's a large one. They were picked for being
/// open ground near a way whatever the world's seed (there's a test that they are).
const LOTS: [(&str, &[(usize, usize, bool)]); 28] = [
    ("", &[(80, 76, true), (74, 54, false), (162, 78, true), (72, 126, false)]),
    ("westgate-junction", &[(165, 100, true), (162, 82, false), (149, 55, true)]),
    ("valley-crossing", &[(161, 94, true), (157, 66, false), (164, 112, true)]),
    ("west-highway", &[(80, 73, true), (72, 126, false), (77, 95, true), (100, 54, false)]),
    ("south-woods", &[(130, 71, true), (105, 76, false), (169, 82, true), (110, 47, false)]),
    ("east-meadow", &[(131, 74, true), (84, 75, false), (107, 49, true), (145, 98, false)]),
    ("pond-meadow", &[(112, 71, true), (126, 53, false), (155, 56, true), (83, 100, false)]),
    ("redwood-grove", &[(127, 67, true), (112, 85, false), (154, 61, true), (106, 48, false)]),
    ("oak-savanna", &[(137, 74, true), (108, 82, false), (169, 87, true), (113, 64, false)]),
    ("lost-valley", &[(111, 71, true), (87, 79, false), (135, 62, true), (130, 89, false)]),
    ("red-rock-canyon", &[(115, 69, true), (70, 65, false), (140, 61, true), (165, 52, false)]),
    ("heron-slough", &[(130, 71, true), (103, 82, false), (172, 82, true), (109, 49, false)]),
    ("cattle-ranch", &[(114, 68, true), (139, 75, false), (171, 85, true), (144, 98, false)]),
    ("tule-flats", &[(129, 71, true), (105, 79, false), (164, 90, true), (109, 48, false)]),
    ("rice-fields", &[(111, 71, true), (136, 74, false), (86, 77, true), (172, 86, false)]),
    ("gold-bar", &[(111, 71, true), (135, 80, false), (86, 77, true), (145, 98, false)]),
    ("wolf-ridge", &[(110, 75, true), (135, 71, false), (159, 73, true), (124, 53, false)]),
    ("bear-meadow", &[(120, 70, true), (172, 85, false), (73, 69, true), (112, 88, false)]),
    ("hawk-ridge", &[(110, 71, true), (135, 74, false), (169, 87, true), (85, 73, false)]),
    ("snowcap-ridge", &[(130, 71, true), (72, 76, false), (159, 76, true), (101, 51, false)]),
    ("timberline", &[(107, 85, true), (111, 64, false), (131, 82, true), (120, 111, false)]),
    ("lookout-peak", &[(133, 72, true), (166, 81, false), (109, 73, true), (149, 99, false)]),
    ("pine-flats", &[(129, 70, true), (105, 71, false), (72, 73, true), (130, 88, false)]),
    ("eagle-crag", &[(131, 68, true), (136, 86, false), (72, 66, true), (157, 64, false)]),
    ("spruce-basin", &[(130, 71, true), (104, 82, false), (170, 83, true), (101, 63, false)]),
    ("misty-hollow", &[(111, 71, true), (135, 71, false), (86, 78, true), (105, 107, false)]),
    ("bald-peak", &[(130, 70, true), (106, 68, false), (133, 88, true), (72, 64, false)]),
    ("cedar-hollow", &[(108, 71, true), (84, 76, false), (134, 111, true), (112, 89, false)]),
];

/// Every lot there is, sold or not.
pub fn plots() -> &'static [Plot] {
    static ALL: OnceLock<Vec<Plot>> = OnceLock::new();
    ALL.get_or_init(|| {
        LOTS.iter()
            .flat_map(|(slug, lots)| {
                let spot = Spot::from_slug(slug).unwrap_or(Spot::TOWN);
                lots.iter().enumerate().map(move |(i, &(x, y, large))| Plot { code: square_of(spot) as u16 * 8 + i as u16, spot, n: i as u8 + 1, x, y, large })
            })
            .collect()
    })
}

pub fn plot(code: u16) -> Option<&'static Plot> {
    plots().iter().find(|p| p.code == code)
}

/// The lot whose sign somebody's off to see, for saying where they're going: "Lot 2" (of the area
/// they'll be told the name of), or "Lot 2, Edge of Town".
pub fn sign_at(spot: Spot, mark: super::travel::Mark) -> Option<String> {
    let p = plots_in(spot).find(|p| mark == super::travel::Mark::At(p.x, p.y + 2))?;
    Some(if spot.is_town() { p.address() } else { format!("Lot {}", p.n) })
}

/// The lots in one place.
pub fn plots_in(spot: Spot) -> impl Iterator<Item = &'static Plot> {
    plots().iter().filter(move |p| p.spot == spot)
}

fn square_of(spot: Spot) -> u8 {
    (spot.row * GRID_SIZE + spot.col) as u8
}

/// The house on somebody's land.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    /// Which of [`PLANS`], [`WALLS`] and [`ROOFS`].
    pub plan: u8,
    pub wall: u8,
    pub roof: u8,
    pub name: String,
    /// When it's finished, in Unix seconds.
    pub ready: i64,
}

impl Home {
    pub fn plan(&self) -> &'static HousePlan {
        &PLANS[self.plan as usize % PLANS.len()]
    }

    /// Its picture.
    pub fn art(&self) -> String {
        land_art::house(self.plan as usize % PLANS.len(), self.wall as usize % WALLS.len(), self.roof as usize % ROOFS.len())
    }
}

/// Land that's been sold.
#[derive(Debug, Clone, PartialEq)]
pub struct Holding {
    pub plot: u16,
    /// Whose it is (an auction-house tag, nothing for one of the townspeople), and their name.
    pub owner: String,
    pub owner_name: String,
    pub home: Option<Home>,
    /// Whether it's up at the Auction House.
    pub up: bool,
    /// Whether the house is locked: nobody but its owner gets in.
    pub locked: bool,
    /// The cars its owner keeps in the garage: a bit each, by their place in
    /// [`super::car_lot::STOCK`].
    pub garage: u16,
    /// What's hung up on the walls, for anybody in the house to see ([`super::walls`]).
    pub hung: Vec<Hung>,
}

impl Holding {
    pub fn at(&self) -> &'static Plot {
        plot(self.plot).unwrap_or(&plots()[0])
    }

    /// What it cost, land and house, in gems.
    pub fn worth(&self) -> i64 {
        self.at().gems() + self.home.as_ref().map_or(0, |h| h.plan().price)
    }

    /// Whether it's this person's. (Somebody who isn't one of the players goes by their name.)
    pub fn is_of(&self, u: &Unit) -> bool {
        if u.who.is_empty() || self.owner.is_empty() { self.owner_name == u.name } else { self.owner == u.who }
    }

    /// Whether this car's in the garage.
    pub fn keeps_car(&self, car: usize) -> bool {
        self.garage >> car & 1 == 1
    }

    /// The cars in the garage.
    pub fn cars(&self) -> Vec<usize> {
        (0..super::car_lot::STOCK.len()).filter(|&i| self.keeps_car(i)).collect()
    }

    /// Whether there's room in the garage for one more.
    pub fn has_room(&self) -> bool {
        self.home.as_ref().is_some_and(|h| self.cars().len() < h.plan().garage.len())
    }

    /// "Rowan's Cottage (Lot 2, Oak Savanna)", or just where it is.
    pub fn what(&self) -> String {
        match &self.home {
            Some(h) => format!("{} ({})", h.name, self.at().address()),
            None => self.at().address(),
        }
    }

    /// The deed to it, for the Auction House to hold up.
    pub fn deed(&self) -> CustomItem {
        let p = self.at();
        let (w, h) = p.size();
        let ground = format!("{} lot, {w} by {h}, in {}", if p.large { "A large" } else { "A small" }, p.area());
        CustomItem {
            id: 0,
            name: self.what(),
            category: "land".to_string(),
            description: match &self.home {
                Some(home) => format!("{ground}, with a {} on it", home.plan().name),
                None => format!("{ground}, ready to build on"),
            },
            qty: 1,
            art: land_art::deed(self.home.is_some()),
            hold_style: "tool".to_string(),
            anim_frames: Vec::new(),
            anim_fps: 0,
            anim_motion: "none".to_string(),
            rarity: crate::world::ItemRarity::Common,
            abilities: Vec::new(),
        }
    }
}

/// Something an owner's done at a house out in one of the areas, for the town to hear of.
#[derive(Debug, Clone, PartialEq)]
pub struct News {
    pub plot: u16,
    pub owner: String,
    pub what: Change,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Locked(bool),
    /// This car's been put in the garage, or taken out.
    Car(usize, bool),
    /// This has been hung on this peg, or whatever's there taken down.
    Hung(u8, Option<Box<CustomItem>>),
}

impl Change {
    fn made_to(&self, h: &mut Holding) {
        match self {
            Change::Locked(yes) => h.locked = *yes,
            Change::Car(i, true) => h.garage |= 1 << i,
            Change::Car(i, false) => h.garage &= !(1 << i),
            Change::Hung(peg, what) => {
                h.hung.retain(|t| t.peg != *peg);
                h.hung.extend(what.as_ref().map(|item| Hung { peg: *peg, item: (**item).clone() }));
            }
        }
    }
}

/// Who owns what.
#[derive(Debug, Clone, Default)]
pub struct Land {
    /// Which square of the grid this world is, from 1, across and then down (0 if nobody's said:
    /// then there's no land for sale here).
    pub here: u8,
    /// Goes up every time something changes.
    pub rev: u32,
    pub held: Vec<Holding>,
    /// Lots that somebody had built something on before there was land for sale.
    pub shut: Vec<u16>,
    /// What's on the ground here goes by this `rev`, and wants looking at again then (not kept).
    laid: Option<(u32, i64)>,
    /// What the town hasn't heard of yet (not kept either).
    news: Vec<News>,
    /// How many changes have been made here (nor this).
    edits: u32,
}

impl PartialEq for Land {
    fn eq(&self, o: &Land) -> bool {
        (self.here, self.rev, &self.held, &self.shut) == (o.here, o.rev, &o.held, &o.shut)
    }
}
impl Eq for Land {}

impl Land {
    /// Which world on the grid this is.
    pub fn spot(&self) -> Option<Spot> {
        let i = self.here.checked_sub(1)? as i32;
        Some(Spot::new(i % GRID_SIZE, i / GRID_SIZE)).filter(|s| s.in_grid())
    }

    pub fn holding(&self, code: u16) -> Option<&Holding> {
        self.held.iter().find(|h| h.plot == code)
    }

    /// Whether this can be bought off Walt.
    pub fn for_sale(&self, code: u16) -> bool {
        self.holding(code).is_none() && !self.shut.contains(&code) && plot(code).is_some()
    }

    /// Takes over who owns what from another copy of this.
    pub fn take_from(&mut self, other: &Land) {
        (self.rev, self.held, self.shut) = (other.rev, other.held.clone(), other.shut.clone());
        // (What it hasn't heard of yet still stands.)
        for n in self.news.clone() {
            self.hear(&n);
        }
    }

    /// Makes a change to a house: in the town that's that, and anywhere else the town has yet to hear.
    pub(super) fn change(&mut self, code: u16, what: Change) {
        let Some(h) = self.held.iter_mut().find(|h| h.plot == code) else { return };
        what.made_to(h);
        self.edits = self.edits.wrapping_add(1);
        let news = News { plot: code, owner: h.owner.clone(), what };
        if self.spot().map_or(true, |s| s.is_town()) {
            self.changed();
        } else {
            self.news.push(news);
        }
    }

    /// Goes up with every change that's made to a house here, whether or not the town's heard.
    pub fn edits(&self) -> u32 {
        self.edits
    }

    pub fn has_news(&self) -> bool {
        !self.news.is_empty()
    }

    /// What's been done here that the town hasn't heard of, to tell it.
    pub fn tell(&mut self) -> Vec<News> {
        std::mem::take(&mut self.news)
    }

    fn hear(&mut self, n: &News) -> bool {
        let h = self.held.iter_mut().find(|h| h.plot == n.plot && h.owner == n.owner);
        h.map(|h| n.what.made_to(h)).is_some()
    }

    /// Tells the town what's been done at a house (unless it's changed hands since).
    pub fn hear_news(&mut self, all: &[News]) {
        for n in all {
            if self.hear(n) {
                self.changed();
            }
        }
    }

    /// Where this person keeps this car, if it's in the garage of one of their houses.
    pub fn garage_of(&self, u: &Unit, car: usize) -> Option<&Holding> {
        self.held.iter().find(|h| h.keeps_car(car) && h.is_of(u))
    }

    pub fn changed(&mut self) {
        self.rev = self.rev.wrapping_add(1);
    }

    /// Marks a lot as not for sale.
    pub fn shut(&mut self, code: u16) {
        if !self.shut.contains(&code) {
            self.shut.push(code);
            self.changed();
        }
    }

    /// It's gone up at the Auction House, or come down.
    pub(super) fn put_up(&mut self, code: u16, up: bool) {
        if let Some(h) = self.held.iter_mut().find(|h| h.plot == code && h.up != up) {
            h.up = up;
            self.changed();
        }
    }

    /// The deed's somebody else's now.
    pub(super) fn hand_over(&mut self, code: u16, owner: &str, owner_name: &str) {
        if let Some(h) = self.held.iter_mut().find(|h| h.plot == code) {
            (h.owner, h.owner_name) = (owner.to_string(), owner_name.to_string());
            // (The new owner gets the key, and the old one's cars are back at the dealership.)
            (h.locked, h.garage) = (false, 0);
            h.hung.clear();
            self.changed();
        }
    }
}

/// Says which world on the grid this is, so that its lots are laid out. (The town's only go with the
/// Construction Company.)
pub fn put_on_the_map(world: &mut World, spot: Spot) {
    world.land.here = if spot.is_town() && shop_at(world).is_none() { 0 } else { square_of(spot) + 1 };
}

// ── What's on the ground ────────────────────────────────────────────────────────────────────

/// The plan a house was built to, if Walt built it: its rooms go by that and not by its name.
pub fn plan_of(cs: &CustomStructure) -> Option<&'static HousePlan> {
    let name = cs.creator.strip_prefix(BUILT_BY)?;
    PLANS.iter().find(|p| p.name == name)
}

/// The lot a house of Walt's stands on.
pub fn lot_of(world: &World, cs: &CustomStructure) -> Option<&'static Plot> {
    plan_of(cs)?;
    let spot = world.land.spot()?;
    plots_in(spot).find(|p| (p.x, p.y) == (cs.x, cs.y))
}

/// The signs on this world's lots, and where each stands: on those for sale, on those that have been
/// sold and not built on, and on any that are up for auction.
pub fn signs(world: &World) -> Vec<(&'static Plot, Sign)> {
    let Some(spot) = world.land.spot() else { return Vec::new() };
    plots_in(spot)
        .filter_map(|p| match world.land.holding(p.code) {
            Some(h) if h.up => Some((p, Sign::Auction)),
            Some(h) if h.home.is_none() => Some((p, Sign::Sold)),
            Some(_) => None,
            None => world.land.for_sale(p.code).then_some((p, Sign::ForSale)),
        })
        .collect()
}

/// The lot whose sign is at this spot on the ground, give or take.
pub fn sign_near(world: &World, x: f32, y: f32) -> Option<&'static Plot> {
    signs(world).into_iter().map(|(p, _)| p).find(|p| {
        let (sx, sy) = p.sign_at();
        (x - sx).abs() < 1.7 && y > sy - 2.4 && y < sy + 0.4
    })
}

/// Whether anything's to be built here by anybody but Walt: not on a lot.
pub(crate) fn keeps_off(world: &World, x: usize, y: usize) -> bool {
    world.land.spot().is_some_and(|s| {
        plots_in(s).any(|p| {
            let (x0, y0, x1, y1) = p.rect();
            (x0..=x1).contains(&x) && (y0..=y1).contains(&y) && !world.land.shut.contains(&p.code)
        })
    })
}

/// Whether there's something standing on a lot of this world's that Walt didn't build.
pub fn built_on(world: &World, p: &Plot) -> bool {
    let (x0, y0, x1, y1) = p.rect();
    world.custom_structures.iter().filter(|cs| plan_of(cs).is_none()).any(|cs| {
        custom_structure_tile_rect(cs.x, cs.y, cs.footprint).is_some_and(|(a, b, c, d)| a <= x1 && c >= x0 && b <= y1 && d >= y0)
    }) || (y0..=y1).any(|y| (x0..=x1).any(|x| world.buildings[y * WORLD_W + x] != crate::world::BuildingKind::None))
}

/// Shuts the lots here that have been built on.
pub fn look_over(world: &mut World) {
    let Some(spot) = world.land.spot() else { return };
    for p in plots_in(spot) {
        if world.land.for_sale(p.code) && built_on(world, p) {
            world.land.shut(p.code);
        }
    }
}

/// Brings what stands on the lots here into line with who owns what: clears land that's been
/// bought, puts up the scaffolding for a house that's been ordered, and the house once it's done.
pub fn step(world: &mut World, now: i64) {
    if world.land.laid.is_some_and(|(rev, next)| rev == world.land.rev && now < next) {
        return;
    }
    let Some(spot) = world.land.spot() else { return };
    let mut next = i64::MAX;
    for h in world.land.held.clone() {
        let p = h.at();
        if p.spot != spot || h.plot != p.code {
            continue;
        }
        let (x0, y0, x1, y1) = p.rect();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = y * WORLD_W + x;
                if world.tiles[i] == TileKind::Forest || world.tiles[i].is_decor() {
                    (world.tiles[i], world.resource_hp[i], world.fire[i]) = (TileKind::Plains, 0, 0);
                }
            }
        }
        let Some(home) = &h.home else { continue };
        let done = now >= home.ready;
        if !done {
            next = next.min(home.ready);
        }
        put_up(world, p, home, done);
    }
    world.land.laid = Some((world.land.rev, next));
}

fn put_up(world: &mut World, p: &Plot, home: &Home, done: bool) {
    let plan = home.plan as usize % PLANS.len();
    let (art, rooms) = if done { (home.art(), land_art::rooms(plan)) } else { (land_art::building_site(p.large), String::new()) };
    let cs = CustomStructure {
        id: 0,
        name: home.name.clone(),
        creator: format!("{BUILT_BY}{}", home.plan().name),
        x: p.x,
        y: p.y,
        footprint: p.footprint(),
        art,
        anim_frames: Vec::new(),
        anim_fps: 0,
        anim_motion: "none".to_string(),
        interior_art: rooms,
    };
    let was = world.custom_structures.iter().position(|s| (s.x, s.y) == (p.x, p.y));
    let id = match was {
        Some(i) => world.custom_structures[i].id,
        None => {
            world.next_custom_id = world.next_custom_id.saturating_add(1);
            world.next_custom_id - 1
        }
    };
    let cs = CustomStructure { id, ..cs };
    if was.is_some_and(|i| world.custom_structures[i] == cs) {
        return;
    }
    if done {
        world.push_event(format!("* {} is finished, at {}.", home.name, p.address()));
    } else {
        // (Everybody out, and off the site.)
        let inside: Vec<u32> = world.units.iter().filter(|u| u.inside_home == Some((p.x, p.y))).map(|u| u.id).collect();
        for id in inside {
            if let Some(ui) = world.units.iter().position(|u| u.id == id) {
                super::seats::get_down(world, ui);
            }
            world.exit_home(id);
        }
        world.push_event(format!("* Walt's crew started on {}, at {}.", home.name, p.address()));
    }
    match was {
        Some(i) => world.custom_structures[i] = cs,
        None => world.custom_structures.push(cs),
    }
    if let Some((x0, y0, x1, y1)) = custom_structure_tile_rect(p.x, p.y, p.footprint()) {
        let front = (y1 as f32 + 2.5).min(WORLD_H as f32 - 2.0);
        for u in world.units.iter_mut().filter(|u| u.inside_home.is_none()) {
            if u.x >= x0 as f32 && u.x < x1 as f32 + 1.0 && u.y >= y0 as f32 && u.y < y1 as f32 + 1.0 {
                (u.y, u.target_y) = (front, front);
            }
        }
    }
}

// ── Locks and garages ───────────────────────────────────────────────────────────────────────

/// The house of somebody's that's at this tile, if there's one on a lot here.
pub fn house_at(world: &World, (x, y): (usize, usize)) -> Option<&Holding> {
    let spot = world.land.spot()?;
    let p = plots_in(spot).find(|p| (p.x, p.y) == (x, y))?;
    world.land.holding(p.code).filter(|h| h.home.is_some())
}

/// Whether the house at this tile is locked to somebody: it is to everybody but its owner.
pub fn locked_to(world: &World, u: &Unit, at: (usize, usize)) -> bool {
    house_at(world, at).is_some_and(|h| h.locked && !h.is_of(u))
}

/// The house by this name, if it's locked to whoever `who` is, and what they're told.
pub fn locked_out(world: &World, who: &str, house: &str) -> Option<String> {
    let h = world.land.held.iter().find(|h| h.locked && h.home.as_ref().is_some_and(|o| o.name == house))?;
    (who.is_empty() || h.owner != who).then(|| format!("{house} is locked. Only {} can go in.", h.owner_name))
}

const PULLING_IN: &str = "Pulling into the garage";

/// What there is to add about their car when somebody's got to a house of theirs.
pub fn about_the_car(world: &World, u: &Unit) -> &'static str {
    let own = u.inside_home.and_then(|at| house_at(world, at)).is_some_and(|h| h.is_of(u));
    match super::car_lot::driving(u) {
        None if own && u.home_activity == PULLING_IN => " The car's in the garage.",
        Some(_) if own => " There's no room in the garage, so the car's by the door.",
        _ => "",
    }
}

/// Puts a car away in the garage of the house its owner's just come into, if there's room there.
pub(crate) fn pull_in(world: &mut World, ui: usize) -> Option<usize> {
    let u = &world.units[ui];
    let car = super::car_lot::driving(u)?;
    let h = house_at(world, u.inside_home?).filter(|h| h.is_of(u) && h.has_room())?;
    let code = h.plot;
    world.land.change(code, Change::Car(car, true));
    (world.units[ui].driving, world.units[ui].home_activity) = (0, PULLING_IN);
    Some(car)
}

// ── The Construction Company ────────────────────────────────────────────────────────────────

/// The counter, in tiles of the 80 x 50 room: its left end, its top and how long it is.
pub const COUNTER_TILES: (isize, isize, isize) = (30, 11, 20);
/// The floor between the wall of plans and the counter, in tiles: Walt's never anywhere else.
const BEHIND: (f32, f32, f32, f32) = (30.7, 7.0, 49.3, 10.92);
pub(super) const AT_COUNTER: f32 = 10.9;
/// Where customers stand.
const IN_FRONT: f32 = 13.7;
/// The board on the counter that says what's for sale, in pixels of the room's picture: left, top,
/// width and height.
pub const LAND_BOARD: (isize, isize, isize, isize) = (690, 146, 60, 38);
/// The middle of the counter, as a room position: where to look to see it.
pub const COUNTER: (f32, f32) = (40.0 / ROOM.0, 12.5 / ROOM.1);
/// The table with the model of the valley on it: left, top, width and height, in tiles.
pub const MODEL_TABLE: (isize, isize, isize, isize) = (33, 20, 14, 7);

/// Whether this room position is on the board, or on the model of the valley (give or take a fingertip).
pub fn on_land_board(room_x: f32, room_y: f32) -> bool {
    let (px, py) = (room_x * ROOM.0 * 16.0, room_y * ROOM.1 * 16.0);
    let on = |(x, y, w, h): (isize, isize, isize, isize)| px >= x as f32 - 5.0 && px <= (x + w) as f32 + 5.0 && py >= y as f32 - 5.0 && py <= (y + h) as f32 + 5.0;
    let (x, y, w, h) = MODEL_TABLE;
    on(LAND_BOARD) || on((x * 16, y * 16, w * 16, h * 16))
}

/// Where the company is in this world, if it has one.
pub fn shop_at(world: &World) -> Option<(usize, usize)> {
    bar::place_of(world, SHOP)
}

pub fn in_shop(world: &World, u: &Unit) -> bool {
    u.inside_home.is_some() && u.inside_home == shop_at(world)
}

/// Whether this is Walt, in his own office.
pub fn keeps_shop(world: &World, u: &Unit) -> bool {
    u.name == KEEPER && in_shop(world, u)
}

/// Whether a room position is behind the counter.
pub fn behind(x: f32, y: f32) -> bool {
    let (tx, ty) = (x * ROOM.0, y * ROOM.1);
    tx >= BEHIND.0 && ty >= BEHIND.1 && tx <= BEHIND.2 && ty <= BEHIND.3
}

/// Puts Walt behind the counter if he's anywhere else, and heading nowhere else.
pub fn mind_the_office(u: &mut Unit) {
    if !behind(u.home_room_x, u.home_room_y) {
        (u.home_room_x, u.home_room_y) = (40.0 / ROOM.0, AT_COUNTER / ROOM.1);
    }
    if !behind(u.home_target_x, u.home_target_y) {
        (u.home_target_x, u.home_target_y) = (u.home_room_x, u.home_room_y);
        u.home_activity = "Going over the plans";
    }
}

/// The nearest place along the counter where nothing standing on it hides him.
fn in_view(x: f32) -> f32 {
    x.clamp(31.0, 42.6)
}

const DEALING: &str = "Stamping a deed";

/// One tick of Walt about his work.
pub(crate) fn step_keeper(world: &mut World, ui: usize) {
    let (u, rng) = (&mut world.units[ui], &mut world.rng);
    mind_the_office(u);
    if !bar::done_there(u, rng, u.home_activity == DEALING) {
        return;
    }
    bar::next_errand(u, rng, BEHIND, "Going over the plans", |rng| {
        let anywhere = BEHIND.0 + 0.6 + rng.next_f32() * (BEHIND.2 - BEHIND.0 - 1.2);
        match rng.range_usize(10) {
            0..=2 => (anywhere, BEHIND.1 + 0.3 + rng.next_f32() * 0.4, "Looking something up in the plans"),
            3 => (32.4, AT_COUNTER, "Sharpening a pencil"),
            4 => (46.6, AT_COUNTER, "On the phone to the lumber yard"),
            5 => (anywhere, 8.6 + rng.next_f32(), "Measuring the wall, twice"),
            _ => (in_view(anywhere), AT_COUNTER, "Going over the plans"),
        }
    });
}

fn walt_says(world: &mut World, to: &str, line: String) {
    if let Some(wi) = world.units.iter().position(|u| keeps_shop(world, u)) {
        let w = &mut world.units[wi];
        (w.home_target_x, w.home_target_y, w.home_activity) = (40.0 / ROOM.0, AT_COUNTER / ROOM.1, DEALING);
        let _ = world.push_chat_message(wi, Some(to), &line);
    }
}

/// Goes to the company if they aren't there already, and up to the counter.
pub fn go(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    let text = bar::go_to(world, unit_id, SHOP, now)?;
    let taken: Vec<f32> = world.units.iter().filter(|u| u.id != unit_id && u.name != KEEPER && in_shop(world, u)).map(|u| u.home_target_x * ROOM.0).collect();
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && u.seat.is_none()) {
        let (tx, ty) = (u.home_target_x * ROOM.0, u.home_target_y * ROOM.1);
        if !((IN_FRONT - 0.7..IN_FRONT + 0.7).contains(&ty) && (BEHIND.0..BEHIND.2).contains(&tx)) {
            let x = [39.0, 41.0, 37.0, 43.0, 35.0].into_iter().find(|x| !taken.iter().any(|p| (p - x).abs() < 1.6)).unwrap_or(39.0);
            (u.home_target_x, u.home_target_y) = (x / ROOM.0, IN_FRONT / ROOM.1);
            u.home_activity = "Looking over the plans";
        }
    }
    Ok(text)
}

/// Out of the company, to its doorstep.
pub fn leave(world: &mut World, unit_id: u32, now: i64) -> Result<String, String> {
    bar::leave_shop(world, unit_id, SHOP, now)
}

// ── Which lot, and which house ──────────────────────────────────────────────────────────────

/// The lots these words could mean, of `among`: by number and area ("Lot 2, Oak Savanna",
/// "oak-savanna-2"), an area, the edge of town, a size, a house's name, or (for nothing in
/// particular) all of them.
fn meant<'a>(world: &World, text: &str, among: impl Iterator<Item = &'a Plot>) -> Vec<&'a Plot> {
    let all: Vec<&Plot> = among.collect();
    if let Some(code) = text.trim().strip_prefix('#').and_then(|n| n.parse::<u16>().ok()) {
        return all.into_iter().filter(|p| p.code == code).collect();
    }
    let line = format!(" {} ", plain(text));
    // A house by its name
    let called: Vec<&Plot> = all
        .iter()
        .copied()
        .filter(|p| world.land.holding(p.code).and_then(|h| h.home.as_ref()).is_some_and(|h| line.contains(&format!(" {} ", plain(&h.name)))))
        .collect();
    if !called.is_empty() {
        return called;
    }
    let spot = area_in(&line);
    let words: Vec<&str> = line.split_whitespace().collect();
    let n = words.iter().find_map(|w| w.parse::<u8>().ok()).filter(|_| spot.is_some() || line.contains(" lot "));
    let (large, small) = (["large", "big", "biggest", "largest"].iter().any(|w| words.contains(w)), ["small", "smallest", "little"].iter().any(|w| words.contains(w)));
    // ("My cabin")
    let kind = plan_in(&line);
    let of_kind: Vec<&Plot> = all.iter().copied().filter(|p| kind.is_some() && world.land.holding(p.code).and_then(|h| h.home.as_ref()).map(|h| h.plan as usize) == kind).collect();
    let by_kind = !of_kind.is_empty();
    let all = if by_kind { of_kind } else { all };
    if spot.is_none() && n.is_none() && !large && !small && !by_kind && !just_any(&words) {
        return Vec::new();
    }
    all.into_iter().filter(|p| spot.map_or(true, |s| p.spot == s) && n.map_or(true, |n| p.n == n) && !(large && !p.large) && !(small && p.large)).collect()
}

/// Whether these words don't say which lot at all.
fn just_any(words: &[&str]) -> bool {
    const LOOSE: [&str; 33] = [
        "a", "an", "any", "the", "my", "your", "some", "of", "open", "lot", "lots", "plot", "plots", "land", "house", "home", "property", "deed", "place", "ground", "empty", "piece", "parcel", "one", "it", "acre", "cheapest", "cheap",
        "and", "this", "that", "patch", "bit",
    ];
    words.iter().all(|w| LOOSE.contains(w))
}

/// The area a line names, if it's one with land in it (or any on the map).
pub fn area_in(line: &str) -> Option<Spot> {
    let line = format!(" {} ", plain(&line.replace('-', " ")));
    if ["edge of town", "in town", "the town", "near town", "by town"].iter().any(|t| line.contains(&format!(" {t} "))) {
        return Some(Spot::TOWN);
    }
    Spot::areas().find(|s| line.contains(&format!(" {} ", plain(s.name()))))
}

/// The lot for sale that somebody means (the cheapest that fits; of those, the one nearest town).
pub fn choose(world: &World, text: &str) -> Result<&'static Plot, String> {
    let open = plots().iter().filter(|p| world.land.for_sale(p.code));
    let of = meant(world, text, open);
    if let Some(p) = of.into_iter().min_by_key(|p| (p.gems(), p.spot.is_town(), p.spot.col + p.spot.row, p.code)) {
        return Ok(p);
    }
    let said = text.trim();
    if let Some(p) = meant(world, text, plots().iter()).first().filter(|_| !said.is_empty()) {
        return Err(match world.land.holding(p.code) {
            Some(h) if area_in(said).is_some() => format!("{} belongs to {} now. Pick another lot off Walt's list.", p.address(), h.owner_name),
            _ => format!("There's nothing for sale at {}. Pick another lot off Walt's list.", p.area()),
        });
    }
    Err(match area_in(said) {
        Some(s) => format!("There's no land for sale in {}: {}. Walt only sells open ground with nothing on it.", s.name(), ways::about(s).replace(", with nothing built on it yet", "")),
        None => format!("Walt doesn't know of any '{said}' for sale. Name an area, or a lot off his list."),
    })
}

/// The land of theirs that somebody means.
pub fn choose_own<'a>(world: &'a World, who: &str, text: &str) -> Result<&'a Holding, String> {
    let mine: Vec<&Holding> = world.land.held.iter().filter(|h| h.owner == who && !who.is_empty()).collect();
    if mine.is_empty() {
        return Err("They don't own any land yet. Walt at the Construction Company sells it, for gems.".to_string());
    }
    let of = meant(world, text, mine.iter().map(|h| h.at()));
    match of.as_slice() {
        [one] => Ok(world.land.holding(one.code).unwrap_or(mine[0])),
        [] => Err(format!("None of their land is '{}'. They own {}.", text.trim(), list_of(&mine))),
        _ => Err(format!("Say which: they own {}.", list_of(&mine))),
    }
}

fn list_of(all: &[&Holding]) -> String {
    all.iter().map(|h| h.what()).collect::<Vec<_>>().join("; ")
}

/// The plan these words name.
pub fn plan_in(text: &str) -> Option<usize> {
    let line = format!(" {} ", plain(text));
    let has = |w: &str| line.contains(&format!(" {w} "));
    PLANS.iter().position(|p| has(&plain(p.name))).or_else(|| {
        [("cabin", 0), ("cottage", 1), ("farmhouse", 2), ("farm", 2), ("modern", 3), ("manor", 4), ("mansion", 4), ("stone", 4), ("log", 0)].iter().find(|(w, _)| has(w)).map(|&(_, i)| i)
    })
}

fn shade_in(names: impl Iterator<Item = &'static str>, text: &str) -> Option<usize> {
    let line = format!(" {} ", plain(text));
    let all: Vec<String> = names.map(plain).collect();
    all.iter().position(|n| line.contains(&format!(" {n} "))).or_else(|| all.iter().position(|n| n.split(' ').any(|w| w != "barn" && line.contains(&format!(" {w} ")))))
}

/// The wall colour, and the roof, that these words name.
pub fn wall_in(text: &str) -> Option<usize> {
    shade_in(WALLS.iter().map(|w| w.0), text)
}

pub fn roof_in(text: &str) -> Option<usize> {
    shade_in(ROOFS.iter().map(|w| w.0), text)
}

// ── Doing business ──────────────────────────────────────────────────────────────────────────

/// What something came to: coins, gems, and what happened.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deal {
    pub coins: i64,
    pub gems: i64,
    pub text: String,
}

/// Buys a lot for `who` with their `gems`, going to the company first.
pub fn buy(world: &mut World, unit_id: u32, who: &str, text: &str, gems: i64, now: i64) -> Result<Deal, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Construction Company in this world.".to_string());
    }
    let name = world.units[ui].name.clone();
    let p = choose(world, text)?;
    if p.gems() > gems {
        return Err(format!("{} is {} gems, and {name} has {gems}.", p.address(), p.gems()));
    }
    go(world, unit_id, now)?;
    world.land.held.push(Holding { plot: p.code, owner: who.to_string(), owner_name: name.clone(), home: None, up: false, locked: false, garage: 0, hung: Vec::new() });
    world.land.changed();
    walt_says(world, &name, format!("{}, {} gems. Sign here, and here. It's all yours, {name}.", p.address(), p.gems()));
    let fits = if p.large { "It's big enough for any house Walt builds." } else { "There's room on it for a cabin, a cottage or a farmhouse." };
    Ok(Deal { coins: 0, gems: p.gems(), text: format!("{name} bought {} for {} gems. {fits}", p.address(), p.gems()) })
}

/// What a house is called if nobody says.
fn usual_name(world: &World, owner: &str, plan: usize) -> String {
    let short: String = owner.chars().take(14).collect();
    let base = format!("{}'s {}", short.trim(), PLANS[plan].name.split(' ').last().unwrap_or("House"));
    (1..).map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") }).find(|n| !name_taken(world, n, None)).unwrap_or(base)
}

fn name_taken(world: &World, name: &str, but: Option<u16>) -> bool {
    let same = |n: &str| plain(n) == plain(name);
    world.land.held.iter().any(|h| Some(h.plot) != but && h.home.as_ref().is_some_and(|h| same(&h.name))) || world.custom_structures.iter().any(|cs| plan_of(cs).is_none() && same(&cs.name)) || Spot::all().iter().any(|s| same(s.name()))
}

/// What somebody wants built.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wanted {
    pub plan: usize,
    /// Which of [`WALLS`] and [`ROOFS`] (as it was, or the first, if they don't say).
    pub wall: Option<usize>,
    pub roof: Option<usize>,
    pub name: String,
}

/// Has a house built on land of theirs, for `gems`: over whatever house is there already.
#[allow(clippy::too_many_arguments)]
pub fn build(world: &mut World, unit_id: u32, who: &str, text: &str, want: &Wanted, gems: i64, now: i64) -> Result<Deal, String> {
    let ui = bar::awake(world, unit_id, now)?;
    if shop_at(world).is_none() {
        return Err("There's no Construction Company in this world.".to_string());
    }
    let name = world.units[ui].name.clone();
    let plan = PLANS.get(want.plan).ok_or_else(|| "Walt has no plans for one of those.".to_string())?;
    let fits = |h: &&Holding| !plan.large || h.at().large;
    // (If they don't say which, it's the one it fits on that has nothing on it.)
    let words = plain(text);
    let loose = just_any(&words.split_whitespace().collect::<Vec<_>>());
    let bare = world.land.held.iter().filter(|h| h.owner == who && h.home.is_none()).filter(fits).min_by_key(|h| h.at().large != plan.large);
    let h = match bare {
        Some(h) if loose && !who.is_empty() => h,
        // (And no house comes down unless they've said which.)
        None if loose && world.land.held.iter().any(|h| h.owner == who && !who.is_empty() && (h.home.is_some() || !fits(&h))) => {
            let size = if plan.large { "a large lot" } else { "a lot" };
            return Err(format!("{name} has no empty land that a {} would fit on. It needs {size}: buy one off Walt, or say which house is to come down for it.", plan.name));
        }
        _ => choose_own(world, who, text)?,
    };
    let (code, p, old, cars, hung) = (h.plot, h.at(), h.home.clone(), h.garage != 0, h.hung.len());
    if !fits(&h) {
        return Err(format!("A {} needs a large lot, and {} is a small one.", plan.name, p.address()));
    }
    if up_for_auction(world, code) {
        return Err(format!("{} is up for auction. Take it down first.", world.land.holding(code).map(Holding::what).unwrap_or_default()));
    }
    if old.as_ref().is_some_and(|o| now < o.ready) {
        return Err(format!("Walt's crew is still busy at {}.", p.address()));
    }
    // (A coat of paint leaves things where they are. A new house has other walls.)
    if let Some(o) = old.as_ref().filter(|o| hung > 0 && o.plan as usize != want.plan) {
        return Err(format!("There {} still on the walls of {}. Take {} down first, or it'd go with the house.", if hung == 1 { "is something".to_string() } else { format!("are {hung} things") }, o.name, if hung == 1 { "it" } else { "them" }));
    }
    if plan.price > gems {
        return Err(format!("A {} is {} gems, and {name} has {gems}.", plan.name, plan.price));
    }
    let called: String = want.name.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NAME).collect();
    let called = match called.trim() {
        "" => usual_name(world, &name, want.plan),
        said if plain(said).is_empty() => return Err("Call it something with letters in it.".to_string()),
        said if name_taken(world, said, Some(code)) => return Err(format!("There's a {said} already. Call it something else.")),
        said => said.to_string(),
    };
    go(world, unit_id, now)?;
    let was = |f: fn(&Home) -> u8| old.as_ref().map_or(0, f);
    let home = Home {
        plan: want.plan as u8,
        wall: want.wall.filter(|&w| w < WALLS.len()).map_or(was(|h| h.wall), |w| w as u8),
        roof: want.roof.filter(|&w| w < ROOFS.len()).map_or(was(|h| h.roof), |w| w as u8),
        name: called.clone(),
        ready: now + BUILD_SECS,
    };
    if let Some(h) = world.land.held.iter_mut().find(|h| h.plot == code) {
        h.home = Some(home);
        (h.locked, h.garage) = (false, 0);
    }
    world.land.changed();
    walt_says(world, &name, format!("One {}, coming up at {}. The crew's on its way. Give them a minute.", plan.name, p.address()));
    let over = old.map_or(String::new(), |o| format!(" {} is coming down to make room for it{}.", o.name, if cars { ", and what was in its garage is back at the Car Dealership" } else { "" }));
    Ok(Deal { coins: 0, gems: plan.price, text: format!("{name} is having a {} built at {} for {} gems, to be called {called}.{over} It'll be finished in about a minute.", plan.name, p.address(), plan.price) })
}

/// Whether somebody's land is up at the Auction House.
pub fn up_for_auction(world: &World, code: u16) -> bool {
    world.land.holding(code).is_some_and(|h| h.up)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::{auction, residents};
    use crate::world::{Race, Traits};
    use crate::AgentScheduler;

    const NOW: i64 = 1_700_000_000;

    fn world_at(spot: Spot, seed: u64) -> World {
        if spot.is_town() { World::generate_for_world_id("norcal-town", seed) } else { World::generate_area(seed, spot) }
    }

    fn town() -> (World, u32) {
        let mut world = world_at(Spot::TOWN, 7);
        world.auction.restock_at = i64::MAX;
        let mut sched = AgentScheduler::new();
        let id = sched.register_character(&mut world, "ann".into(), "p".into(), "Ann".into(), Race::Human, String::new(), None, vec![]).unwrap().unit_id;
        world.units.iter_mut().find(|u| u.id == id).unwrap().traits = Traits(Traits::IMMORTAL);
        (world, id)
    }

    #[test]
    fn every_lot_is_open_ground_with_nothing_on_it() {
        assert_eq!(plots().len(), LOTS.iter().map(|l| l.1.len()).sum::<usize>());
        for spot in Spot::all() {
            let mine: Vec<&Plot> = plots_in(spot).collect();
            let open = ways::about(spot).starts_with("open country") && spot.slug() != Some(super::super::crater::CRATER_AREA_SLUG);
            assert!(mine.is_empty() || open || spot.is_town(), "land for sale in {}", spot.name());
            if mine.is_empty() {
                continue;
            }
            for seed in [7, 1, 99, 2024] {
                let mut w = world_at(spot, seed);
                assert_eq!(w.land.spot(), Some(spot));
                let solid = w.solid();
                for p in &mine {
                    assert!(!built_on(&w, p), "{} is built on", p.address());
                    let (x0, y0, x1, y1) = p.rect();
                    for y in y0..=y1 {
                        for x in x0..=x1 {
                            let t = w.tile(x, y);
                            assert!(t == TileKind::Forest || t.is_land_walkable() && !matches!(t, TileKind::Road | TileKind::Path), "{t:?} at {x} {y} of {}", p.address());
                        }
                    }
                    let (sx, sy) = p.sign_at();
                    assert!(solid.on(sx as usize, sy as usize), "the sign's nothing at {}", p.address());
                    for q in mine.iter().filter(|q| q.code != p.code) {
                        let r = q.rect();
                        assert!(r.0 > x1 + 1 || r.2 + 1 < x0 || r.1 > y1 + 1 || r.3 + 1 < y0, "{} and {}", p.address(), q.address());
                    }
                }
                // And there's a way to each of their doors, once they're all built on
                w.land.held = mine.iter().map(|p| Holding { plot: p.code, owner: "A".into(), owner_name: "Ann".into(), home: Some(Home { plan: if p.large { 4 } else { 0 }, wall: 1, roof: 1, name: format!("House {}", p.n), ready: 0 }), up: false, locked: false, garage: 0, hung: Vec::new() }).collect();
                w.land.changed();
                step(&mut w, NOW);
                let solid = w.solid();
                let from = if spot.is_town() { w.village_square_tile() } else { w.tiles.iter().position(|t| *t == TileKind::Path).map(|i| (i % WORLD_W, i / WORLD_W)).unwrap() };
                let mut seen = vec![false; WORLD_W * WORLD_H];
                let mut all = vec![from];
                seen[from.1 * WORLD_W + from.0] = true;
                while let Some((x, y)) = all.pop() {
                    for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                        if nx < WORLD_W && ny < WORLD_H && !seen[ny * WORLD_W + nx] && w.tile(nx, ny).is_walkable() && !solid.on(nx, ny) {
                            seen[ny * WORLD_W + nx] = true;
                            all.push((nx, ny));
                        }
                    }
                }
                for p in &mine {
                    assert!(seen[(p.y + 1) * WORLD_W + p.x], "no way to the door of {} (seed {seed})", p.address());
                    assert!(w.custom_house_at(p.x, p.y).is_some_and(|cs| cs.has_detailed_rooms()), "{}", p.address());
                }
            }
        }
    }

    #[test]
    fn land_is_bought_and_built_on_with_gems() {
        let (mut w, ann) = town();
        assert!(buy(&mut w, ann, "A", "the crater in dry gulch", 100, NOW).unwrap_err().contains("no land for sale"));
        assert!(buy(&mut w, ann, "A", "high pass", 100, NOW).unwrap_err().contains("no land for sale"));
        assert!(buy(&mut w, ann, "A", "atlantis", 100, NOW).unwrap_err().contains("doesn't know"));
        assert!(buy(&mut w, ann, "A", "a small lot in oak savanna", 2, NOW).unwrap_err().contains("3 gems, and Ann has 2"));
        let got = buy(&mut w, ann, "A", "a small lot in oak savanna", 10, NOW).unwrap();
        assert_eq!((got.gems, got.coins), (3, 0));
        assert!(in_shop(&w, w.units.iter().find(|u| u.id == ann).unwrap()));
        let code = w.land.held[0].plot;
        assert!(buy(&mut w, ann, "B", &format!("#{code}"), 100, NOW).unwrap_err().contains("nothing for sale"));
        // Building
        let want = |plan: usize, name: &str| Wanted { plan, name: name.into(), wall: Some(4), roof: None };
        assert!(build(&mut w, ann, "B", "", &want(0, ""), 9999, NOW).unwrap_err().contains("don't own any land"));
        assert!(build(&mut w, ann, "A", "", &want(4, ""), 9999, NOW).unwrap_err().contains("needs a large lot"));
        assert!(build(&mut w, ann, "A", "", &want(1, ""), 4, NOW).unwrap_err().contains("5 gems, and Ann has 4"));
        let got = build(&mut w, ann, "A", "", &want(1, ""), 300, NOW).unwrap();
        assert_eq!((got.coins, got.gems), (0, 5));
        assert!(build(&mut w, ann, "A", "oak savanna", &want(1, ""), 300, NOW).unwrap_err().contains("still busy"));
        // It goes up where the land is
        let spot = Spot::from_slug("oak-savanna").unwrap();
        let mut area = world_at(spot, 7);
        area.land.take_from(&w.land);
        step(&mut area, NOW);
        let p = plot(code).unwrap();
        assert!(area.custom_house_at(p.x, p.y).is_none() && area.custom_structures.iter().any(|cs| cs.name == "Ann's Cottage"), "a building site isn't a house yet");
        step(&mut area, NOW + BUILD_SECS);
        assert!(area.custom_house_at(p.x, p.y).is_some_and(|cs| cs.name == "Ann's Cottage"));
        assert_eq!(area.custom_structures.len(), 1);
        // Something bigger in its place, with a name of its own
        assert!(build(&mut w, ann, "A", "oak savanna", &want(2, "Town Hall"), 2000, NOW + 100).unwrap_err().contains("already"));
        build(&mut w, ann, "A", "my cottage in oak savanna", &want(2, "  The   Larches "), 2000, NOW + 100).unwrap();
        area.land.take_from(&w.land);
        step(&mut area, NOW + 100 + BUILD_SECS);
        assert_eq!((area.custom_structures.len(), area.custom_structures[0].name.as_str()), (1, "The Larches"));
        // Nobody else can build on a lot
        let next = plots_in(spot).find(|q| q.code != code).unwrap();
        let art = land_art::building_site(false);
        let id = area.place_custom_structure("Bob".into(), "Big Statue".into(), next.x, next.y, 3, art, vec![], 0, "none".into(), None).unwrap();
        let cs = area.custom_structures.iter().find(|c| c.id == id).unwrap();
        assert!(!built_on(&area, next), "{} {}", cs.x, cs.y);
    }

    #[test]
    fn land_and_houses_go_to_auction_with_fifteen_percent_to_the_house() {
        let (mut w, ann) = town();
        buy(&mut w, ann, "A", "large lot in cattle ranch", 10, NOW).unwrap();
        build(&mut w, ann, "A", "", &Wanted { plan: 3, name: "Glass Box".into(), ..Default::default() }, 9000, NOW).unwrap();
        let code = w.land.held[0].plot;
        assert!(auction::list_land(&mut w, ann, "B", "glass box", 100, 3600, NOW).unwrap_err().contains("don't own"));
        let text = auction::list_land(&mut w, ann, "A", "glass box", 1000, 3600, NOW).unwrap();
        assert!(text.contains("15%"), "{text}");
        assert!(auction::list_land(&mut w, ann, "A", "glass box", 1000, 3600, NOW).unwrap_err().contains("already"));
        assert!(build(&mut w, ann, "A", "glass box", &Wanted::default(), 9000, NOW + 90).unwrap_err().contains("up for auction"));
        // A bidder gets the deed, and Ann 85% of it
        w.auction.lots[0].plan.clear();
        auction::bid(&mut w, ann, "B", "glass box", Some(2000), (0, 5000), NOW).unwrap();
        assert!(auction::cancel(&mut w, ann, "A", "glass box", NOW).is_err());
        auction::step(&mut w, NOW + 3600);
        assert_eq!((w.land.held[0].owner.as_str(), w.land.held[0].plot), ("B", code));
        let due = auction::settle(&mut w, "A", Some(ann));
        assert_eq!((due.gems, due.coins), (1700, 0));
        let won = auction::settle(&mut w, "B", Some(ann));
        assert!(won.gems == 0 && won.notes[0].contains("deed"), "{won:?}");
        assert!(w.units.iter().all(|u| !u.custom_items.iter().any(|i| i.category == "land")));
        // One that doesn't sell stays theirs, and so does one that's taken down
        auction::list_land(&mut w, ann, "B", "", 1_000_000, 60, NOW + 4000).unwrap();
        auction::step(&mut w, NOW + 4060);
        assert_eq!((w.land.held[0].owner.as_str(), w.auction.lots.len()), ("B", 0));
        auction::list_land(&mut w, ann, "B", "", 1_000_000, 60, NOW + 4100).unwrap();
        auction::cancel(&mut w, ann, "B", "", NOW + 4110).unwrap();
        assert_eq!((w.land.held[0].owner.as_str(), w.auction.lots.len()), ("B", 0));
        // It keeps
        auction::list_land(&mut w, ann, "B", "", 500, 600, NOW + 4200).unwrap();
        let back = World::from_snapshot_bytes(&w.to_snapshot_bytes()).unwrap();
        assert!(back.land == w.land && back.auction == w.auction);
        let mut other = world_at(Spot::from_slug("cattle-ranch").unwrap(), 7);
        let here = other.land.here;
        other.set_auction_bytes(&w.auction_bytes()).unwrap();
        assert!(other.land.held == w.land.held && other.land.here == here && other.auction == w.auction);
    }

    #[test]
    fn land_thats_up_for_coins_from_before_comes_down() {
        let (mut w, ann) = town();
        buy(&mut w, ann, "A", "large lot in cattle ranch", 10, NOW).unwrap();
        auction::list_land(&mut w, ann, "A", "", 5, 3600, NOW).unwrap();
        let l = &mut w.auction.lots[0];
        (l.gems, l.top, l.bids, l.bidder, l.bidder_name) = (false, 300, 1, "B".into(), "Bob".into());
        auction::step(&mut w, NOW + 1);
        assert!(w.auction.lots.is_empty() && !w.land.held[0].up && w.land.held[0].owner == "A");
        let (ann_s, bobs) = (auction::settle(&mut w, "A", None), auction::settle(&mut w, "B", None));
        assert_eq!((ann_s.coins, bobs.coins, bobs.gems), (0, 300, 0));
        assert!(ann_s.notes[0].contains("still yours") && bobs.notes[0].contains("came back"));
        // And then it can go up for gems
        assert!(auction::list_land(&mut w, ann, "A", "", 5, 3600, NOW + 2).unwrap().contains("5 gems"));
    }

    #[test]
    fn townspeople_buy_land_for_less_than_it_cost() {
        let (mut w, ann) = town();
        let (mut sold, mut took) = (0, 0);
        for i in 0..30 {
            let now = NOW + i * 10_000;
            if !w.land.held.iter().any(|h| h.owner == "A") {
                w.land.held.clear();
                buy(&mut w, ann, "A", "small lot in oak savanna", 10, now).unwrap();
                build(&mut w, ann, "A", "", &Wanted { plan: 2, ..Default::default() }, 9000, now).unwrap();
            }
            auction::list_land(&mut w, ann, "A", "", 8, 1800, now).unwrap();
            auction::step(&mut w, now + 1800);
            let paid = auction::settle(&mut w, "A", None).gems;
            if paid > 0 {
                (sold, took) = (sold + 1, took + paid);
                assert!(paid < 21 && w.land.held[0].owner.is_empty() && !w.land.held[0].owner_name.is_empty());
            }
        }
        assert!(sold >= 25 && took / sold > 9, "{sold} sold, {took} in all");
        // And now and then they put theirs back up
        w.auction.restock_at = 0;
        w.land.held[0].owner.clear();
        let up = (0..200).any(|i| {
            auction::step(&mut w, NOW + 1_000_000 + i * 2000);
            w.auction.lots.iter().any(|l| l.plot.is_some() && l.seller.is_empty())
        });
        assert!(up);
    }

    #[test]
    fn walt_is_always_behind_the_counter() {
        let (mut w, ann) = town();
        let mut sched = AgentScheduler::new();
        let wi = residents::resident_index(KEEPER).unwrap();
        let home = residents::home_step(&w, wi).unwrap();
        let walt = sched.register_character(&mut w, "walt".into(), residents::RESIDENT_USER_ID.into(), KEEPER.into(), Race::Human, String::new(), Some(home), vec![]).unwrap().unit_id;
        sched.set_routine("walt", residents::routine(wi)).unwrap();
        residents::move_in(&mut w, walt, wi);
        let (sx, sy) = shop_at(&w).unwrap();
        let plane = w.interior_plane(sx, sy).unwrap();
        for i in 0..=20 {
            for k in 0..=10 {
                let (x, y) = (BEHIND.0 + (BEHIND.2 - BEHIND.0) * i as f32 / 20.0, BEHIND.1 + (BEHIND.3 - BEHIND.1) * k as f32 / 10.0);
                assert!(plane.is_ground_norm(x / ROOM.0, y / ROOM.1), "{x} {y}");
            }
        }
        go(&mut w, ann, NOW).unwrap();
        w.units.iter_mut().find(|u| u.id == ann).unwrap().own_mind = true;
        let mut been = std::collections::BTreeSet::new();
        for i in 0..5000 {
            sched.step(&mut w, NOW + i / 10, 600);
            w.tick();
            let u = w.units.iter().find(|u| u.id == walt).unwrap();
            assert!(in_shop(&w, u) && behind(u.home_room_x, u.home_room_y));
            been.insert(u.home_activity);
        }
        assert!(been.len() >= 4, "{been:?}");
        let a = w.units.iter().find(|u| u.id == ann).unwrap();
        assert!((a.home_room_y * ROOM.1 - IN_FRONT).abs() < 1.0);
    }

    #[test]
    fn a_town_from_before_gets_its_company() {
        let (mut w, _) = town();
        let at = shop_at(&w).unwrap();
        w.custom_structures.retain(|c| c.name != SHOP);
        w.land = Land::default();
        assert_eq!(w.land.spot(), None);
        super::super::add_construction_company(&mut w);
        put_on_the_map(&mut w, Spot::TOWN);
        assert_eq!((shop_at(&w), w.land.spot()), (Some(at), Some(Spot::TOWN)));
    }

    #[test]
    fn words_find_lots_plans_and_colours() {
        let (w, _) = town();
        for (said, want) in [("Lot 2, Oak Savanna", "Lot 2, Oak Savanna"), ("oak-savanna-3", "Lot 3, Oak Savanna"), ("a large lot in bear meadow", "Lot 1, Bear Meadow"), ("lot 2 at the edge of town", "Lot 2, Edge of Town")] {
            assert_eq!(choose(&w, said).unwrap().address(), want, "{said}");
        }
        assert!(!choose(&w, "some land").unwrap().large);
        assert_eq!((plan_in("a nice log cabin"), plan_in("a manor"), plan_in("a boat")), (Some(0), Some(4), None));
        assert_eq!((wall_in("sky blue"), wall_in("red"), roof_in("green"), roof_in("pink")), (Some(4), Some(2), Some(3), None));
    }
}
