//! What stands in the way. Nobody walks through a building, a tree, a lamp post, a parked car or
//! anything else that's been put down: they go round it. The game draws whoever's behind something
//! behind it, and whoever's in front in front, by where each of them meets the ground.
//!
//! It's kept a tile at a time, and worked out again whenever the land or a building changes. Every
//! scene says what it has standing about; here's how much of the ground each thing takes up.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

use super::{casino_town, coast, deep_woods, ghost_town, logging_town, ski_resort, summer_camp};
use super::scale::Scaled;
use crate::world::{CustomStructure, TileKind, World, WORLD_H, WORLD_W};

/// A stretch of ground something stands on: from and to, either side of its middle, and how many
/// tiles deep that is, back from its foot.
type Foot = (f32, f32, f32);

/// How a place's trees stand.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Stand {
    /// Evenly, as round the town.
    #[default]
    Rows,
    /// As they grew: in the Nephilim Forest, round the summer camp and along the coast.
    Wild,
    /// The ski resort's firs.
    Firs,
}

pub fn stand(world: &World) -> Stand {
    if ski_resort::quarter_of(world).is_some() {
        Stand::Firs
    } else if deep_woods::is_deep_woods(world) || summer_camp::is_camp(world) || ghost_town::is_ghost_town(world) || coast::stretch_of(world).is_some() {
        Stand::Wild
    } else {
        Stand::Rows
    }
}

/// A tree as it's drawn.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    /// The tile it grew on.
    pub tile: (usize, usize),
    /// Where its trunk comes out of the ground, in tiles.
    pub x: f32,
    pub y: f32,
    /// How big, 1 being the usual.
    pub size: f32,
    /// A number of its own, to pick its looks by.
    pub salt: u32,
}

/// The tree on a tile there's one on ([`World::tree_anchor_positions`]).
pub fn tree(world: &World, stand: Stand, (gx, gy): (usize, usize)) -> Tree {
    let salt = (gx as u32).wrapping_mul(374_761_393) ^ (gy as u32).wrapping_mul(668_265_263);
    let part = |shift: u32| (salt.wrapping_mul(0x9E37_79B1) >> shift & 0xFF) as f32 / 255.0 - 0.5;
    // (Off its spot in tenths of a tile, up the map being more.)
    let (off, size) = match stand {
        // A hair's breadth, so they aren't quite ruled.
        Stand::Rows => ((((salt >> 4) % 3) as f32 * 0.5 - 0.5, ((salt >> 8) % 3) as f32 * 0.5 - 0.5), 1.0),
        // In the wild they stand as they grew, not in rows: every other row set over by half a gap,
        // each tree well off its spot, big and small together, so the crowns close over. By a glade
        // or a way they keep nearer their own tile.
        Stand::Wild => {
            let inside = (gy.saturating_sub(2)..=(gy + 2).min(WORLD_H - 1))
                .all(|y| (gx.saturating_sub(2)..=(gx + 2).min(WORLD_W - 1)).all(|x| world.tile(x, y) == TileKind::Forest));
            let loose = if inside { 1.0 } else { 0.4 };
            let over = if (gy / 2) % 2 == 0 { 5.0 } else { -5.0 };
            (((over + part(6) * 9.0) * loose, part(14) * 11.0 * loose), 1.12 + part(20) * 0.36)
        }
        Stand::Firs => ((part(6) * 7.0, part(14) * 7.0), 0.92 + part(20) * 0.4),
    };
    Tree { tile: (gx, gy), x: gx as f32 + 0.5 + off.0 / 10.0, y: gy as f32 + 0.5 - off.1 / 10.0, size, salt }
}

pub fn trees(world: &World) -> Vec<Tree> {
    let how = stand(world);
    world.tree_anchor_positions().into_iter().map(|t| tree(world, how, t)).collect()
}

fn ghost_feet(what: ghost_town::Lying) -> &'static [Foot] {
    use ghost_town::Lying::*;
    match what {
        WelcomeSign => &[(-3.6, -3.1, 0.6), (2.9, 3.4, 0.6)],
        Barricade => &[(-1.8, 1.8, 0.7)],
        Sedan(_) | PoliceCar | FlippedCar | BurntCar => &[(-2.7, 2.7, 1.6)],
        Pickup => &[(-2.9, 2.8, 1.7)],
        SchoolBus => &[(-4.9, 4.8, 2.1)],
        Lamp | LampLit => &[(-0.8, 0.0, 0.6)],
        LampDown => &[(-2.9, 2.8, 0.7)],
        TrafficLight => &[(-2.0, -1.1, 0.6)],
        PhoneBooth => &[(-0.9, 0.9, 1.2)],
        PowerPole => &[(-0.5, 0.1, 0.6)],
        Hydrant => &[(-0.5, 0.5, 0.6)],
        Cart => &[(-0.9, 1.2, 0.9)],
        Billboard => &[(-3.9, -3.2, 0.6), (-0.4, 0.1, 0.6), (3.0, 3.5, 0.6)],
        Plinth => &[(-1.7, 1.7, 1.7)],
        FallenStatue => &[(-2.7, 2.7, 1.3)],
        Bench => &[(-1.5, 1.3, 0.8)],
        FallenTree => &[(-4.3, 4.0, 1.0)],
        Pumps => &[(-2.2, 2.2, 1.3)],
        Tyres => &[(-1.4, 1.4, 0.9)],
        Grave(_) => &[(-0.6, 0.6, 0.7)],
        OpenGrave => &[(-1.8, 1.8, 1.5)],
        Swings => &[(-2.9, 2.9, 0.8)],
        Slide => &[(-2.0, 2.4, 1.1)],
        Chimney => &[(-1.4, 1.4, 1.4)],
        Railing => &[(-2.4, 2.4, 0.6)],
        Viewer => &[(-0.6, 0.5, 0.6)],
        ParkSign => &[(-2.7, -2.2, 0.6), (2.1, 2.6, 0.6)],
        Bicycle => &[(-1.5, 1.3, 0.6)],
        Bones => &[(-1.8, 1.6, 0.7)],
        Rubble => &[(-1.8, 1.8, 1.1)],
        Sapling => &[(-0.3, 0.2, 0.5)],
        Weeds(_) => &[],
    }
}

fn casino_feet(thing: casino_town::CasinoThing) -> &'static [Foot] {
    use casino_town::CasinoThing::*;
    match thing {
        WelcomeSign => &[(-3.8, -2.2, 1.0), (2.2, 3.8, 1.0)],
        Fountain => &[(-4.2, 4.2, 3.2)],
        BearStatue => &[(-2.0, 2.0, 1.7)],
        Palm => &[(-0.7, 0.7, 0.7)],
        Car(_) => &[(-1.4, 1.4, 1.8)],
        Limo => &[(-4.0, 4.0, 1.6)],
        Lights => &[(-4.4, -4.0, 0.5), (4.0, 4.4, 0.5)],
    }
}

fn logging_feet(thing: logging_town::CampThing) -> &'static [Foot] {
    use logging_town::CampThing::*;
    match thing {
        Stump => &[(-0.6, 0.6, 0.7)],
        LogDeck => &[(-3.6, 3.4, 1.7)],
        FallenLog => &[(-4.0, 3.8, 0.9)],
        Locomotive => &[(-4.3, 4.7, 2.1)],
        LogCar => &[(-3.3, 3.3, 1.6)],
        WreckedCar => &[(-4.2, 4.0, 1.7)],
        SteamDonkey => &[(-2.9, 2.9, 1.9)],
        SawBlade => &[(-1.4, 1.4, 0.7)],
        Bones => &[(-1.8, 1.5, 0.7)],
    }
}

fn resort_feet(thing: ski_resort::ResortThing) -> &'static [Foot] {
    use ski_resort::ResortThing::*;
    match thing {
        WelcomeSign => &[(-4.2, -2.1, 0.9), (2.0, 4.3, 0.9)],
        RunSign(_) => &[(-0.7, 0.7, 0.6)],
        GateRed | GateBlue => &[(-0.9, -0.3, 0.5)],
        SnowGun => &[(-0.9, 0.9, 0.7)],
        SkiRack => &[(-2.2, 2.2, 0.7)],
        LostSkis => &[(-1.0, 1.5, 0.6)],
        Snowcat => &[(-3.6, 3.6, 1.9)],
        BuriedCar(_) => &[(-1.6, 1.6, 1.8)],
        GiantSnowman => &[(-3.7, 3.7, 2.8)],
        Snowman => &[(-0.9, 0.9, 0.8)],
        FrozenBones => &[(-2.3, 2.1, 1.0)],
        SkiJump => &[(-6.4, 4.8, 2.4)],
        Net => &[(-3.3, 3.3, 0.6)],
        OreCart => &[(-1.4, 1.5, 1.2)],
        IceSpikes => &[(-1.8, 1.8, 1.1)],
        FallenChair => &[(-1.4, 1.3, 0.9)],
        FallenCabin => &[(-1.9, 1.9, 1.3)],
        Sled => &[(-1.2, 1.4, 0.7)],
        Boulder => &[(-1.6, 1.6, 1.2)],
    }
}

fn camp_feet(what: summer_camp::Left) -> &'static [Foot] {
    use summer_camp::Left::*;
    match what {
        Arch => &[(-6.4, -4.0, 0.9), (4.3, 6.7, 0.9)],
        Bus => &[(-7.9, 7.7, 2.8)],
        Suitcases => &[(-2.4, 2.6, 1.1)],
        Flagpole => &[(-2.0, -0.9, 0.7)],
        Signpost => &[(-1.0, 0.7, 0.7)],
        Notices => &[(-3.5, 3.2, 0.8)],
        Bell => &[(-1.8, 1.7, 0.9)],
        Picnic(_) => &[(-3.0, 3.1, 1.5)],
        Swings => &[(-5.1, 5.1, 0.9)],
        Roundabout => &[(-3.5, 3.5, 2.3)],
        Tetherball => &[(-0.9, 0.3, 0.7)],
        TyreOak => &[(-2.5, 0.6, 1.3)],
        FireRing => &[(-2.3, 2.2, 1.3)],
        LogSeat(_) => &[(-2.7, 2.6, 0.9)],
        StoryChair => &[(-1.6, 1.6, 1.2)],
        Teddy => &[(-0.6, 0.6, 0.5)],
        Lamp => &[(-1.0, 0.2, 0.6)],
        CanoeRack => &[(-4.1, 4.3, 1.1)],
        Canoe(_) => &[(-3.8, 3.7, 1.2)],
        LifeguardChair => &[(-2.1, 2.2, 1.4)],
        LifeRing => &[(-0.7, 0.9, 0.6)],
        Target(_) => &[(-2.0, 1.9, 0.8)],
        BowRack => &[(-3.0, 2.7, 0.8)],
        Privy(_) => &[(-2.2, 2.0, 1.7)],
        WashingLine => &[(-6.2, -4.9, 0.6), (4.9, 6.4, 0.6)],
        Tent(_) => &[(-4.2, 4.3, 2.3)],
        Ropes => &[(-11.0, -3.7, 1.1), (5.2, 9.4, 1.1)],
        Bicycle => &[(-2.2, 2.0, 0.6)],
        Woodpile => &[(-3.3, 3.3, 1.1)],
        FallenTree => &[(-8.1, 8.0, 1.5)],
        Fort => &[(-5.1, 5.2, 2.3)],
        // Out on the water, or nothing you'd walk round.
        SunkCanoe | AdriftCanoe | Raft | Float | TurtleLog => &[],
        Towel(_) | Fern(_) | LongGrass(_) | Daisies(_) | Toadstools(_) | Reeds(_) | Lilies(_) => &[],
    }
}

fn coast_feet(thing: coast::CoastThing) -> &'static [Foot] {
    use coast::CoastThing::*;
    match thing {
        Lighthouse => &[(-2.7, 3.8, 3.1)],
        FogHorn => &[(-1.7, 1.8, 1.1)],
        Anchor => &[(-1.6, 1.7, 0.9)],
        Flag => &[(-1.6, -0.6, 0.7)],
        Cypress(_) => &[(-2.8, -1.6, 0.8)],
        Juniper(_) => &[(-1.7, 1.7, 1.0)],
        AppleTree(_) => &[(-0.6, 0.4, 0.7)],
        Ladder => &[(-1.0, 0.9, 0.6)],
        AppleCrates => &[(-1.8, 1.9, 1.1)],
        CrabPots => &[(-2.1, 2.1, 1.0)],
        BaitShack => &[(-2.7, 2.7, 2.1)],
        Lamp => &[(-0.3, 0.4, 0.5)],
        Piling => &[(-0.4, 0.4, 0.5)],
        Surfboards => &[(-2.6, 2.8, 0.8)],
        LifeguardTower => &[(-2.7, 3.7, 1.9)],
        Net => &[(-4.7, 4.7, 0.6)],
        Camper => &[(-3.8, 3.8, 2.1)],
        FireRing => &[(-2.5, 2.3, 1.2)],
        Parasol(_) => &[(-2.3, 2.5, 1.1)],
        SandCastle => &[(-1.8, 1.9, 1.2)],
        Driftwood(_) => &[(-2.4, 2.4, 0.8)],
        BigLog => &[(-5.0, 5.1, 1.3)],
        Wreck => &[(-8.3, 8.3, 2.5)],
        Bench => &[(-1.8, 1.8, 0.8)],
        Spyglass => &[(-0.7, 0.8, 0.7)],
        TrailSign(_) => &[(-1.9, 2.0, 0.7)],
        MillHouse => &[(-5.5, 6.6, 3.9)],
        FallenRedwood => &[(-7.8, 7.9, 1.9)],
        // Pulled up on the sand; the others are afloat.
        Boat(2) => &[(-2.6, 2.7, 1.3)],
        Boat(_) | Kelp(_) | Buoy => &[],
        Dunegrass(_) | TidePool(_) | Reeds(_) | Fern(_) | Poppies(_) => &[],
    }
}

/// What a lift's towers stand on.
const TOWER: &[Foot] = &[(-0.8, 0.8, 0.8)];
/// The stump of one, and its head on the ground beside it.
const SNAPPED_TOWER: &[Foot] = &[(-0.8, 3.0, 0.9)];

/// And a sign on a lot that's for sale.
const SIGN: &[Foot] = &[(-1.1, 1.1, 0.5)];

/// Something standing: where its middle and its foot are, which way round it is, how big it's shown
/// and what it stands on.
type Standing = (f32, f32, bool, f32, &'static [Foot]);

/// What a scene has standing about, for how much ground each thing takes up.
fn standing(world: &World) -> Vec<Standing> {
    let mut out: Vec<Standing> = Vec::new();
    if ghost_town::is_ghost_town(world) {
        out.extend(ghost_town::left_lying(world).iter().map(|p| (p.x, p.y, p.flip, p.what.big(), ghost_feet(p.what))));
    }
    if casino_town::is_casino_town(world) {
        out.extend(casino_town::PROPS.iter().map(|p| (p.x, p.y, p.flip, p.thing.big(), casino_feet(p.thing))));
    }
    if logging_town::is_logging_town(world) {
        out.extend(logging_town::camp_props(world).iter().map(|p| (p.x, p.y, p.flip, p.thing.big(), logging_feet(p.thing))));
    }
    if let Some(which) = ski_resort::quarter_of(world) {
        out.extend(ski_resort::resort_props(which).iter().map(|p| (p.x, p.y, p.flip, p.thing.big(), resort_feet(p.thing))));
        for l in &ski_resort::LIFTS {
            for (i, (x, y)) in l.towers().into_iter().enumerate() {
                if let Some((x, y)) = ski_resort::local(which, x, y) {
                    out.push((x, y, false, 1.0, if l.snapped.contains(&i) { SNAPPED_TOWER } else { TOWER }));
                }
            }
        }
    }
    if summer_camp::is_camp(world) {
        out.extend(summer_camp::left_behind(world).iter().map(|p| (p.x, p.y, p.flip, p.what.big(), camp_feet(p.what))));
    }
    out.extend(super::land::signs(world).iter().map(|(p, _)| {
        let (x, y) = p.sign_at();
        (x, y, false, 1.0, SIGN)
    }));
    if let Some(part) = coast::stretch_of(world) {
        out.extend(coast::coast_props(part, world).iter().map(|p| (p.x, p.y, p.flip, p.thing.big(), coast_feet(p.thing))));
    }
    out
}

/// What a tile is, to somebody on foot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Open,
    /// Behind the top of a building: there's room to walk there, out of sight or nearly.
    Behind,
    /// Something's standing on it.
    Solid,
}

/// What stands in the way in a world, a tile at a time.
pub struct Solid {
    cells: Vec<Cell>,
}

/// The one worked out last, and what it was worked out from.
#[derive(Default)]
pub(crate) struct Kept(Mutex<Option<Known>>);

struct Known {
    of: u64,
    at_tick: u64,
    solid: Arc<Solid>,
    /// Buildings' shapes, by their pictures.
    shapes: HashMap<u64, Arc<Vec<(i16, i16, Cell)>>>,
}

fn hashed(it: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    it.hash(&mut h);
    h.finish()
}

/// The size of a building's picture on the map, and how far its bottom edge is below the middle of
/// its own tile, both in tiles. (The game draws them to the same measure.)
pub fn picture_size(footprint: u8) -> (f32, f32) {
    let dim = match footprint {
        1 => 1.8,
        2 => 3.4,
        3 => 5.4,
        _ => 7.2,
    };
    (dim, dim * 0.22)
}

/// The tiles a building stands on, from its own, going by its picture. The top of it is roof: what's
/// under that is behind it. The tile before its door is left clear, to go in by.
fn shape(cs: &CustomStructure) -> Vec<(i16, i16, Cell)> {
    let Ok(art) = crate::pixel_art::parse_pixel_art(&cs.art, crate::pixel_art::MAX_STRUCT_ART_DIM) else { return Vec::new() };
    let (dim, below) = picture_size(cs.footprint);
    let (w, h) = (art.width, art.height);
    // Where a dot of the picture is, from the corner of its own tile.
    let spot = |x: usize, y: usize| (0.5 + ((x as f32 + 0.5) / w as f32 - 0.5) * dim, 0.5 + below - (1.0 - (y as f32 + 0.5) / h as f32) * dim);
    let mut painted: HashMap<(i16, i16), f32> = HashMap::new();
    let a_dot = dim * dim / (w * h) as f32;
    let (mut top, mut foot) = (f32::MAX, f32::MIN);
    for y in 0..h {
        for x in 0..w {
            if art.pixels[y * w + x][3] > 200 {
                let (sx, sy) = spot(x, y);
                *painted.entry((sx.floor() as i16, sy.floor() as i16)).or_default() += a_dot;
                (top, foot) = (top.min(sy), foot.max(sy));
            }
        }
    }
    let goes_in = !cs.interior_art.is_empty();
    let tall = (foot - top).max(0.0);
    // A house goes back a good way; a statue or a tree is all height.
    let deep = if goes_in || cs.footprint >= 3 { (tall - 2.0).max(tall * 0.6) } else { tall * 0.5 };
    let mut out: Vec<(i16, i16, Cell)> = painted
        .into_iter()
        .filter(|(_, much)| *much >= 0.42)
        .map(|((x, y), _)| (x, y, if y as f32 + 0.6 > foot - deep { Cell::Solid } else { Cell::Behind }))
        .collect();
    if goes_in {
        out.retain(|&(x, y, _)| (x, y) != (0, 1));
    } else if out.is_empty() {
        out.push((0, 0, Cell::Solid));
    }
    out
}

/// The tiles taken up by something this wide standing at a spot.
fn stood_on(x: f32, y: f32, flip: bool, &(a, b, deep): &Foot, mut put: impl FnMut(isize, isize)) {
    let (a, b) = if flip { (x - b, x - a) } else { (x + a, x + b) };
    let mid = ((a + b) / 2.0).floor() as isize;
    let foot = (y - 0.05).floor() as isize;
    let shared = |lo: f32, hi: f32, t: isize| hi.min(t as f32 + 1.0) - lo.max(t as f32);
    for ty in (y - deep).floor() as isize..=foot {
        if ty != foot && shared(y - deep, y, ty) < 0.45 {
            continue;
        }
        for tx in a.floor() as isize..=b.floor() as isize {
            if tx == mid || shared(a, b, tx) >= 0.45 {
                put(tx, ty);
            }
        }
    }
}

impl Solid {
    fn of(world: &World, shapes: &mut HashMap<u64, Arc<Vec<(i16, i16, Cell)>>>) -> Solid {
        let mut cells = vec![Cell::Open; WORLD_W * WORLD_H];
        let mut put = |x: isize, y: isize, c: Cell| {
            if (0..WORLD_W as isize).contains(&x) && (0..WORLD_H as isize).contains(&y) {
                let at = &mut cells[y as usize * WORLD_W + x as usize];
                if *at != Cell::Solid {
                    *at = c;
                }
            }
        };
        for (i, t) in world.tiles.iter().enumerate() {
            if t.is_sprite_decor() || matches!(t, TileKind::PicketFence | TileKind::Hedge) {
                let (x, y) = ((i % WORLD_W) as isize, (i / WORLD_W) as isize);
                put(x, y, Cell::Solid);
                // (Some take up more than their own tile.)
                match t {
                    TileKind::MarketStall | TileKind::Swings => (-1..=1).for_each(|dx| put(x + dx, y, Cell::Solid)),
                    TileKind::Fountain => {
                        (-2..=2).for_each(|dx| put(x + dx, y, Cell::Solid));
                        (-1..=1).for_each(|dx| put(x + dx, y - 1, Cell::Solid));
                    }
                    _ => {}
                }
            }
        }
        for t in trees(world) {
            put(t.x.floor() as isize, t.y.floor() as isize, Cell::Solid);
        }
        let mut kept = HashMap::new();
        for cs in &world.custom_structures {
            let key = hashed((&cs.art, cs.footprint, cs.interior_art.is_empty()));
            let s = shapes.remove(&key).or_else(|| kept.get(&key).cloned()).unwrap_or_else(|| Arc::new(shape(cs)));
            for &(dx, dy, c) in s.iter() {
                put(cs.x as isize + dx as isize, cs.y as isize + dy as isize, c);
            }
            kept.insert(key, s);
        }
        *shapes = kept;
        for (x, y, flip, big, feet) in standing(world) {
            for (a, b, deep) in feet {
                stood_on(x, y, flip, &(a * big, b * big, deep * big), |tx, ty| put(tx, ty, Cell::Solid));
            }
        }
        let mut solid = Solid { cells };
        solid.fill_the_nooks(world);
        solid
    }

    /// A gap with no way out of it, between things standing close together, is no place to be.
    fn fill_the_nooks(&mut self, world: &World) {
        const NOOK: usize = 24;
        let free = |cells: &[Cell], i: usize| cells[i] != Cell::Solid && world.tiles[i].is_walkable();
        let mut seen = vec![false; self.cells.len()];
        for start in 0..self.cells.len() {
            if seen[start] || !free(&self.cells, start) {
                continue;
            }
            let (mut all, mut n, mut hemmed_in) = (vec![start], 0, false);
            seen[start] = true;
            while n < all.len() {
                let i = all[n];
                n += 1;
                let (x, y) = (i % WORLD_W, i / WORLD_W);
                let next = [(x > 0, i.wrapping_sub(1)), (x + 1 < WORLD_W, i + 1), (y > 0, i.wrapping_sub(WORLD_W)), (y + 1 < WORLD_H, i + WORLD_W)];
                for (_, j) in next.into_iter().filter(|n| n.0) {
                    if free(&self.cells, j) {
                        if !seen[j] {
                            seen[j] = true;
                            all.push(j);
                        }
                    } else {
                        hemmed_in |= self.cells[j] == Cell::Solid;
                    }
                }
            }
            if all.len() < NOOK && hemmed_in {
                for i in all {
                    self.cells[i] = Cell::Solid;
                }
            }
        }
    }

    pub fn cell(&self, x: usize, y: usize) -> Cell {
        self.cells.get(y * WORLD_W + x).copied().filter(|_| x < WORLD_W).unwrap_or(Cell::Open)
    }

    /// Is something standing on this tile?
    pub fn on(&self, x: usize, y: usize) -> bool {
        self.cell(x, y) == Cell::Solid
    }

    /// The same, of a spot in tiles.
    pub fn at(&self, x: f32, y: f32) -> bool {
        self.on(x.max(0.0) as usize, y.max(0.0) as usize)
    }

    /// Is there nothing in the way in a straight line from one spot to another?
    pub fn clear(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        clear(a, b, |x, y| !self.on(x, y))
    }

    /// Which way to go from a spot to get nearer another with something in between: a spot to make
    /// straight for, on a short way round over ground that will `do`. None if they're as near as
    /// they can get.
    pub fn round(&self, from: (f32, f32), to: (f32, f32), ground: impl Fn(usize, usize) -> bool) -> Option<(f32, f32)> {
        const REACH: isize = 13;
        const SIDE: usize = 2 * REACH as usize + 1;
        let ok = |x: isize, y: isize| {
            (1..WORLD_W as isize - 1).contains(&x) && (1..WORLD_H as isize - 1).contains(&y) && !self.on(x as usize, y as usize) && ground(x as usize, y as usize)
        };
        let (fx, fy) = (from.0 as isize, from.1 as isize);
        let tile = |i: usize| (fx - REACH + (i % SIDE) as isize, fy - REACH + (i / SIDE) as isize);
        let far = |(x, y): (isize, isize)| (x as f32 + 0.5 - to.0).hypot(y as f32 + 0.5 - to.1);
        let start = REACH as usize * SIDE + REACH as usize;
        let mut back = vec![usize::MAX; SIDE * SIDE];
        back[start] = start;
        let mut all = vec![start];
        let (mut n, mut best) = (0, (far((fx, fy)) - 0.4, start));
        while n < all.len() {
            let i = all[n];
            n += 1;
            let (x, y) = tile(i);
            let d = far((x, y));
            if d < best.0 {
                best = (d, i);
                if d < 0.8 {
                    break;
                }
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if (nx - fx).abs() > REACH || (ny - fy).abs() > REACH || !ok(nx, ny) || dx != 0 && dy != 0 && !(ok(nx, y) && ok(x, ny)) {
                    continue;
                }
                let j = (ny - fy + REACH) as usize * SIDE + (nx - fx + REACH) as usize;
                if back[j] == usize::MAX {
                    back[j] = i;
                    all.push(j);
                }
            }
        }
        if best.1 == start {
            return None;
        }
        // The furthest along it that can be made straight for.
        let mid = |i: usize| (tile(i).0 as f32 + 0.5, tile(i).1 as f32 + 0.5);
        let mut i = best.1;
        while back[i] != start && !clear(from, mid(i), |x, y| ok(x as isize, y as isize)) {
            i = back[i];
        }
        Some(mid(i))
    }

    /// Where somebody gets to in one stride toward a spot, going round what's in the way over ground
    /// that will do; where they are if there's no getting any nearer.
    pub fn stride(&self, from: (f32, f32), to: (f32, f32), far: f32, ground: impl Fn(usize, usize) -> bool) -> (f32, f32) {
        let on = |to: (f32, f32)| {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let k = (far / dx.hypot(dy).max(0.0001)).min(1.0);
            (from.0 + dx * k, from.1 + dy * k)
        };
        // (Caught up in something, they get themselves out of it.)
        let free = |p: (f32, f32)| !self.at(p.0, p.1) || self.at(from.0, from.1);
        let there = on(to);
        if free(there) {
            return there;
        }
        self.round(from, to, ground).map(on).filter(|&p| free(p)).unwrap_or(from)
    }
}

fn clear(a: (f32, f32), b: (f32, f32), ok: impl Fn(usize, usize) -> bool) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = (dx.abs().max(dy.abs()) * 5.0).ceil().max(1.0) as usize;
    (1..=n).all(|k| {
        let t = k as f32 / n as f32;
        ok((a.0 + dx * t).max(0.0) as usize, (a.1 + dy * t).max(0.0) as usize)
    })
}

impl World {
    fn what_solid_goes_by(&self) -> u64 {
        // (Quick, as it's asked for often: the land eight tiles at a time.)
        let mut h = self.seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut mix = |v: u64| h = (h.rotate_left(5) ^ v).wrapping_mul(0x517C_C1B7_2722_0A95);
        for (t, b) in self.tiles.chunks(8).zip(self.buildings.chunks(8)) {
            mix(t.iter().fold(0, |a, &t| a << 8 | t as u64));
            mix(b.iter().fold(0, |a, &b| a << 8 | b as u64));
        }
        mix((self.land.here as u64) << 32 | self.land.rev as u64);
        for cs in &self.custom_structures {
            mix((cs.id as u64) << 32 | (cs.x as u64) << 16 | (cs.y as u64) << 4 | cs.footprint as u64);
            mix((cs.art.len() as u64) << 32 | cs.interior_art.len() as u64);
        }
        h
    }

    /// Takes over what another copy of this world knew of what's standing about in it, to save
    /// working it all out again.
    pub fn knows_what(&mut self, other: &World) {
        let known = other.solid.0.lock().unwrap_or_else(|e| e.into_inner()).take();
        // (Looked at afresh the next time it's asked for.)
        let long_ago = self.tick_count.wrapping_sub(1 << 40);
        *self.solid.0.get_mut().unwrap_or_else(|e| e.into_inner()) = known.map(|k| Known { at_tick: long_ago, ..k });
    }

    /// What stands in the way here, as things are.
    pub fn solid(&self) -> Arc<Solid> {
        self.solid_within(0)
    }

    /// The same, as things were no more than this many ticks ago.
    pub fn solid_within(&self, ticks: u64) -> Arc<Solid> {
        let mut kept = self.solid.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = kept.as_ref().filter(|k| ticks > 0 && self.tick_count.wrapping_sub(k.at_tick) < ticks) {
            return k.solid.clone();
        }
        let of = self.what_solid_goes_by();
        let mut shapes = HashMap::new();
        if let Some(k) = kept.as_mut() {
            if k.of == of {
                k.at_tick = self.tick_count;
                return k.solid.clone();
            }
            shapes = std::mem::take(&mut k.shapes);
        }
        let solid = Arc::new(Solid::of(self, &mut shapes));
        *kept = Some(Known { of, at_tick: self.tick_count, solid: solid.clone(), shapes });
        solid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::village::Spot;

    fn all() -> impl Iterator<Item = (Spot, World)> {
        Spot::all().into_iter().map(|s| (s, if s.is_town() { World::generate_for_world_id("norcal-town", 7) } else { World::generate_area(7, s) }))
    }

    #[test]
    fn everything_standing_is_in_the_way_and_what_lies_flat_isnt() {
        for (spot, w) in all() {
            let s = w.solid();
            for (i, t) in w.tiles.iter().enumerate().filter(|(_, t)| t.is_sprite_decor() || matches!(t, TileKind::PicketFence | TileKind::Hedge)) {
                assert!(s.on(i % WORLD_W, i / WORLD_W), "{t:?} in {}", spot.name());
            }
            for t in trees(&w).into_iter().filter(|t| t.y > 0.0 && t.x > 0.0) {
                assert!(s.at(t.x, t.y), "{t:?} in {}", spot.name());
            }
            for cs in &w.custom_structures {
                assert!(s.on(cs.x, cs.y) && s.on(cs.x, cs.y - 1) && !s.on(cs.x, cs.y + 1), "{}: solid, with a way up to its door", cs.name);
                assert!((cs.x - 3..cs.x + 3).any(|x| (cs.y - 6..cs.y).any(|y| s.cell(x, y) == Cell::Behind)), "{}: room behind it", cs.name);
            }
            for (x, y, flip, big, feet) in standing(&w).into_iter().filter(|p| p.0 > 1.0 && p.1 > 1.0) {
                for f in feet {
                    let mid = big * if flip { -(f.0 + f.1) / 2.0 } else { (f.0 + f.1) / 2.0 };
                    assert!(s.at(x + mid, y - 0.05), "{}: something at {x},{y}", spot.name());
                }
            }
            // It's all worked out again when something's put down.
            assert!(Arc::ptr_eq(&s, &w.solid()));
        }
        let mut w = World::generate_for_world_id("norcal-town", 7);
        let (x, y) = crate::village::travel::footing(&w, (120, 78));
        assert!(!w.solid().on(x, y));
        w.tiles[y * WORLD_W + x] = TileKind::Barrel;
        assert!(w.solid().on(x, y));
    }

    /// People let loose in every place never go through anything, whoever they are.
    #[test]
    fn nobody_ever_walks_through_anything() {
        for (spot, mut w) in all().filter(|(s, _)| s.is_town() || ["granite-falls", "frost-hollow", "old-orchard", "summit-pass", "deer-creek", "walnut-grove", "river-bend"].contains(&s.slug().unwrap_or(""))) {
            w.units.clear();
            let mut roll = 0x1234_5678u64;
            let mut pick = |n: usize| {
                roll = roll.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (roll >> 33) as usize % n
            };
            for i in 0..24 {
                let (x, y) = crate::village::travel::footing(&w, (70 + pick(100), 50 + pick(60)));
                let id = w.spawn_unit(crate::Race::Human, x as f32 + 0.5, y as f32 + 0.5, crate::Traits(0)).unwrap();
                let u = w.units.iter_mut().find(|u| u.id == id).unwrap();
                (u.own_mind, u.agent_controlled) = (i % 2 == 0, true);
            }
            let mut gone = 0.0;
            for tick in 0..1500 {
                if tick % 150 == 0 {
                    for u in &mut w.units {
                        (u.target_x, u.target_y) = (u.x + pick(40) as f32 - 20.0, u.y + pick(40) as f32 - 20.0);
                        (u.target_x, u.target_y) = (u.target_x.clamp(5.0, 234.0), u.target_y.clamp(5.0, 144.0));
                    }
                }
                let before: Vec<_> = w.units.iter().map(|u| (u.id, u.x, u.y)).collect();
                w.tick();
                let s = w.solid();
                // (Whoever's gone in at a door is indoors.)
                for u in w.units.iter().filter(|u| u.inside_home.is_none()) {
                    assert!(!s.at(u.x, u.y), "{}: {} at {},{} on tick {tick}", spot.name(), u.name, u.x, u.y);
                    gone += before.iter().find(|b| b.0 == u.id).map_or(0.0, |b| (b.1 - u.x).hypot(b.2 - u.y));
                }
            }
            assert!(gone / 24.0 > 60.0, "{}: they got about: {gone}", spot.name());
        }
    }
}
