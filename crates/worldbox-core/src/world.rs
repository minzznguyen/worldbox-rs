use crate::rng::Rng;

pub const WORLD_W: usize = 160;
pub const WORLD_H: usize = 100;
pub const MAX_UNITS: usize = 550;
pub const TICKS_PER_YEAR: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TileKind {
    DeepOcean = 0,
    ShallowWater = 1,
    Sand = 2,
    Plains = 3,
    Forest = 4,
    Hills = 5,
    Mountain = 6,
    Lava = 7,
    Scorched = 8,
    Farmland = 9,
}

impl TileKind {
    pub fn is_walkable(self) -> bool {
        !matches!(self, Self::DeepOcean | Self::Mountain | Self::Lava)
    }

    pub fn is_buildable(self) -> bool {
        matches!(self, Self::Plains | Self::Sand | Self::Farmland)
    }

    pub fn is_flammable(self) -> bool {
        matches!(self, Self::Plains | Self::Forest | Self::Farmland)
    }

    pub fn is_water(self) -> bool {
        matches!(self, Self::DeepOcean | Self::ShallowWater)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BuildingKind {
    None = 0,
    TownHall = 1,
    House = 2,
    Watchtower = 3,
    OreDeposit = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Race {
    Human,
    Elf,
    Orc,
    Dwarf,
}

impl Race {
    pub fn name(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Elf => "Elf",
            Self::Orc => "Orc",
            Self::Dwarf => "Dwarf",
        }
    }

    pub fn base_hp(self) -> f32 {
        match self {
            Self::Human => 100.0,
            Self::Elf => 90.0,
            Self::Orc => 135.0,
            Self::Dwarf => 125.0,
        }
    }

    pub fn base_atk(self) -> f32 {
        match self {
            Self::Human => 11.0,
            Self::Elf => 10.0,
            Self::Orc => 16.0,
            Self::Dwarf => 13.0,
        }
    }

    pub fn base_speed(self) -> f32 {
        match self {
            Self::Human => 0.34,
            Self::Elf => 0.42,
            Self::Orc => 0.32,
            Self::Dwarf => 0.28,
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Human => [248, 224, 192],
            Self::Elf => [186, 245, 198],
            Self::Orc => [138, 206, 98],
            Self::Dwarf => [236, 178, 128],
        }
    }
}

/// Bitflag traits modeled after WorldBox's iconic unit trait system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Traits(pub u16);

impl Traits {
    pub const GENIUS: u16 = 1 << 0;
    pub const STUPID: u16 = 1 << 1;
    pub const BLESSED: u16 = 1 << 2;
    pub const STRONG: u16 = 1 << 3;
    pub const FAST: u16 = 1 << 4;
    pub const GIANT: u16 = 1 << 5;
    pub const CURSED: u16 = 1 << 6;
    pub const IMMORTAL: u16 = 1 << 7;

    pub fn has(self, flag: u16) -> bool {
        (self.0 & flag) != 0
    }

    pub fn add(&mut self, flag: u16) {
        self.0 |= flag;
    }

    pub fn remove(&mut self, flag: u16) {
        self.0 &= !flag;
    }

    pub fn summary(self) -> String {
        let mut names = Vec::new();
        if self.has(Self::GENIUS) {
            names.push("Genius");
        }
        if self.has(Self::STUPID) {
            names.push("Stupid");
        }
        if self.has(Self::BLESSED) {
            names.push("Blessed");
        }
        if self.has(Self::STRONG) {
            names.push("Strong");
        }
        if self.has(Self::FAST) {
            names.push("Fast");
        }
        if self.has(Self::GIANT) {
            names.push("Giant");
        }
        if self.has(Self::CURSED) {
            names.push("Cursed");
        }
        if self.has(Self::IMMORTAL) {
            names.push("Immortal");
        }
        if names.is_empty() {
            "Normal".to_string()
        } else {
            names.join(", ")
        }
    }
}

#[derive(Debug, Clone)]
pub struct Unit {
    pub id: u32,
    pub name: String,
    pub race: Race,
    pub kingdom_id: Option<u32>,
    pub x: f32,
    pub y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub age_ticks: u32,
    pub kills: u32,
    pub traits: Traits,
    pub action_cooldown: u16,
    pub attack_flash: u8,
}

impl Unit {
    pub fn age_years(&self) -> u32 {
        16 + self.age_ticks / (TICKS_PER_YEAR as u32)
    }

    pub fn move_speed(&self) -> f32 {
        let mut sp = self.race.base_speed();
        if self.traits.has(Traits::FAST) {
            sp *= 1.35;
        }
        if self.traits.has(Traits::BLESSED) {
            sp *= 1.15;
        }
        if self.traits.has(Traits::CURSED) {
            sp *= 0.72;
        }
        sp
    }

    pub fn attack_damage(&self, tech_level: u32) -> f32 {
        let mut dmg = self.race.base_atk() + (tech_level as f32) * 3.0;
        if self.traits.has(Traits::STRONG) {
            dmg *= 1.4;
        }
        if self.traits.has(Traits::GIANT) {
            dmg *= 1.3;
        }
        if self.traits.has(Traits::BLESSED) {
            dmg *= 1.25;
        }
        if self.traits.has(Traits::CURSED) {
            dmg *= 0.65;
        }
        dmg
    }

    pub fn tech_contribution(&self) -> f32 {
        let mut rate = 1.0;
        if self.traits.has(Traits::GENIUS) {
            rate *= 4.5;
        }
        if self.traits.has(Traits::STUPID) {
            rate *= 0.2;
        }
        if self.traits.has(Traits::BLESSED) {
            rate *= 1.35;
        }
        rate
    }
}

#[derive(Debug, Clone)]
pub struct Kingdom {
    pub id: u32,
    pub name: String,
    pub race: Race,
    pub color: [u8; 3],
    pub capital: (usize, usize),
    pub food: f32,
    pub wood: f32,
    pub stone: f32,
    pub gold: f32,
    pub tech_level: u32,
    pub tech_xp: f32,
    pub at_war_with: Vec<u32>,
    pub alive: bool,
}

impl Kingdom {
    pub fn is_at_war_with(&self, other: u32) -> bool {
        self.at_war_with.contains(&other)
    }
}

#[derive(Debug, Clone)]
pub struct BlastEffect {
    pub x: f32,
    pub y: f32,
    pub max_radius: f32,
    pub age: f32,
    pub duration: f32,
    pub color: [u8; 3],
}

#[derive(Debug, Clone)]
pub struct WorldEvent {
    pub year: u64,
    pub text: String,
}

/// Context for two nearby civilians engaging in a one-sentence LLM conversation.
#[derive(Debug, Clone)]
pub struct ChatPair {
    pub speaker_id: u32,
    pub speaker_name: String,
    pub speaker_race: Race,
    pub speaker_traits: String,
    pub listener_name: String,
    pub kingdom_name: String,
    pub at_war: bool,
    pub nearby_fire: bool,
    pub tech_level: u32,
    pub topic: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GodPower {
    Inspect,
    // World shaping
    RaiseLand,
    LowerOcean,
    Mountain,
    Sand,
    ForestSeeds,
    OreDeposit,
    // Civilizations & traits
    SpawnHuman,
    SpawnElf,
    SpawnOrc,
    SpawnDwarf,
    BlessGenius,
    CurseIdiot,
    SpiteWar,
    // Nature & disasters
    Rain,
    Fire,
    Lightning,
    Meteor,
}

impl GodPower {
    pub fn label(self) -> &'static str {
        match self {
            Self::Inspect => "Inspect",
            Self::RaiseLand => "Land",
            Self::LowerOcean => "Ocean",
            Self::Mountain => "Mountain",
            Self::Sand => "Sand",
            Self::ForestSeeds => "Forest",
            Self::OreDeposit => "Ore",
            Self::SpawnHuman => "Human",
            Self::SpawnElf => "Elf",
            Self::SpawnOrc => "Orc",
            Self::SpawnDwarf => "Dwarf",
            Self::BlessGenius => "Bless+Genius",
            Self::CurseIdiot => "Curse+Idiot",
            Self::SpiteWar => "War!",
            Self::Rain => "Rain",
            Self::Fire => "Fire",
            Self::Lightning => "Lightning",
            Self::Meteor => "Meteor",
        }
    }
}

const KINGDOM_PALETTE: [[u8; 3]; 10] = [
    [62, 148, 240],  // Azure
    [228, 72, 72],   // Crimson
    [74, 198, 112],  // Emerald
    [240, 178, 52],  // Gold
    [224, 108, 196], // Rose
    [70, 206, 214],  // Teal
    [238, 126, 62],  // Amber
    [164, 122, 240], // Indigo
    [168, 214, 72],  // Lime
    [244, 134, 152], // Coral
];

const KINGDOM_PREFIXES: &[&str] = &[
    "Val", "Eld", "Iron", "Sol", "Storm", "Oak", "Frost", "Ash", "Gold", "High", "Dawn", "Red",
    "Silver", "Grim", "Sun", "Moon",
];
const KINGDOM_SUFFIXES: &[&str] = &[
    "oria", "garde", "hold", "fang", "grove", "reach", "spire", "haven", "march", "crest", "vale",
    "heim", "crown", "ford",
];
const UNIT_NAMES: &[&str] = &[
    "Alden", "Lyra", "Grom", "Thrain", "Mira", "Kael", "Bryn", "Torg", "Sera", "Orin", "Faye",
    "Ruk", "Dain", "Elowen", "Vex", "Hilda", "Rowan", "Zug", "Bram", "Nora", "Cyrus", "Aela",
];

pub struct World {
    pub width: usize,
    pub height: usize,
    pub seed: u64,
    pub tiles: Vec<TileKind>,
    pub buildings: Vec<BuildingKind>,
    pub owner: Vec<u32>, // 0 = unclaimed, otherwise kingdom id
    pub fire: Vec<u8>,   // 0 = no fire, 1..=255 burning intensity
    pub units: Vec<Unit>,
    pub kingdoms: Vec<Kingdom>,
    pub blasts: Vec<BlastEffect>,
    pub events: Vec<WorldEvent>,
    pub tick_count: u64,
    next_unit_id: u32,
    next_kingdom_id: u32,
    rng: Rng,
}

impl World {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let len = WORLD_W * WORLD_H;
        let mut tiles = vec![TileKind::DeepOcean; len];
        let mut buildings = vec![BuildingKind::None; len];

        let ox = rng.next_f32() * 100.0;
        let oy = rng.next_f32() * 100.0;
        let mx = rng.next_f32() * 100.0;
        let my = rng.next_f32() * 100.0;

        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let nx = (x as f32 / WORLD_W as f32) * 2.0 - 1.0;
                let ny = (y as f32 / WORLD_H as f32) * 2.0 - 1.0;

                // Dual-lobe archipelago falloff so we get rich continents + bays + islands
                let d1 = ((nx + 0.36).powi(2) * 1.15 + (ny * 1.15).powi(2)).sqrt();
                let d2 = ((nx - 0.36).powi(2) * 1.15 + (ny * 1.15).powi(2)).sqrt();
                let island_mask = (1.0 - d1.min(d2) * 1.05).clamp(-0.3, 1.0);

                let elev = fbm(x as f32 * 0.045 + ox, y as f32 * 0.045 + oy, seed) * 0.72
                    + island_mask * 0.52;
                let moist = fbm(x as f32 * 0.07 + mx, y as f32 * 0.07 + my, seed ^ 0x55AA);

                let idx = y * WORLD_W + x;
                let tile = if elev < 0.35 {
                    TileKind::DeepOcean
                } else if elev < 0.44 {
                    TileKind::ShallowWater
                } else if elev < 0.485 {
                    TileKind::Sand
                } else if elev < 0.69 {
                    if moist > 0.53 {
                        TileKind::Forest
                    } else {
                        TileKind::Plains
                    }
                } else if elev < 0.79 {
                    TileKind::Hills
                } else {
                    TileKind::Mountain
                };
                tiles[idx] = tile;

                if tile == TileKind::Hills && rng.chance(0.08) {
                    buildings[idx] = BuildingKind::OreDeposit;
                }
            }
        }

        let mut world = Self {
            width: WORLD_W,
            height: WORLD_H,
            seed,
            tiles,
            buildings,
            owner: vec![0; len],
            fire: vec![0; len],
            units: Vec::new(),
            kingdoms: Vec::new(),
            blasts: Vec::new(),
            events: Vec::new(),
            tick_count: 0,
            next_unit_id: 1,
            next_kingdom_id: 1,
            rng,
        };

        world.push_event("A new world awakens. Shape land, spawn kingdoms, or unleash chaos!");
        world.seed_starter_civilizations();
        world
    }

    fn seed_starter_civilizations(&mut self) {
        // Seed a Human group on the western landmass and an Orc group on the eastern landmass
        // so the sandbox is alive immediately on load.
        if let Some((wx, wy)) = self.find_spawn_spot(15..WORLD_W / 2 - 4, 15..WORLD_H - 15) {
            for i in 0..7 {
                let mut traits = Traits::default();
                if i == 0 {
                    traits.add(Traits::GENIUS);
                }
                let ux = wx as f32 + (self.rng.next_f32() - 0.5) * 4.0;
                let uy = wy as f32 + (self.rng.next_f32() - 0.5) * 4.0;
                self.spawn_unit(Race::Human, ux, uy, traits);
            }
        }
        if let Some((ex, ey)) = self.find_spawn_spot(WORLD_W / 2 + 4..WORLD_W - 15, 15..WORLD_H - 15)
        {
            for i in 0..7 {
                let mut traits = Traits::default();
                if i == 0 {
                    traits.add(Traits::STRONG);
                }
                let ux = ex as f32 + (self.rng.next_f32() - 0.5) * 4.0;
                let uy = ey as f32 + (self.rng.next_f32() - 0.5) * 4.0;
                self.spawn_unit(Race::Orc, ux, uy, traits);
            }
        }
    }

    fn find_spawn_spot(
        &self,
        x_range: std::ops::Range<usize>,
        y_range: std::ops::Range<usize>,
    ) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize, usize)> = None;
        for y in y_range.step_by(3) {
            for x in x_range.clone().step_by(3) {
                let t = self.tile(x, y);
                if matches!(t, TileKind::Plains | TileKind::Forest) {
                    let mut land_score = 0usize;
                    for dy in -3isize..=3 {
                        for dx in -3isize..=3 {
                            let nx = (x as isize + dx).clamp(0, WORLD_W as isize - 1) as usize;
                            let ny = (y as isize + dy).clamp(0, WORLD_H as isize - 1) as usize;
                            if self.tile(nx, ny).is_buildable()
                                || self.tile(nx, ny) == TileKind::Forest
                            {
                                land_score += 1;
                            }
                        }
                    }
                    if best.map(|b| land_score > b.2).unwrap_or(true) {
                        best = Some((x, y, land_score));
                    }
                }
            }
        }
        best.map(|(x, y, _)| (x, y))
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn tile(&self, x: usize, y: usize) -> TileKind {
        self.tiles[self.idx(x, y)]
    }

    pub fn year(&self) -> u64 {
        1 + self.tick_count / TICKS_PER_YEAR
    }

    pub fn push_event(&mut self, text: impl Into<String>) {
        let ev = WorldEvent {
            year: self.year(),
            text: text.into(),
        };
        self.events.push(ev);
        if self.events.len() > 8 {
            self.events.remove(0);
        }
    }

    pub fn kingdom_by_id(&self, id: u32) -> Option<&Kingdom> {
        self.kingdoms.iter().find(|k| k.id == id && k.alive)
    }

    pub fn kingdom_population(&self, id: u32) -> usize {
        self.units.iter().filter(|u| u.kingdom_id == Some(id)).count()
    }

    pub fn spawn_unit(&mut self, race: Race, x: f32, y: f32, mut traits: Traits) -> Option<u32> {
        if self.units.len() >= MAX_UNITS {
            return None;
        }
        let gx = x.clamp(1.0, (WORLD_W - 2) as f32) as usize;
        let gy = y.clamp(1.0, (WORLD_H - 2) as f32) as usize;
        if !self.tile(gx, gy).is_walkable() {
            return None;
        }

        // Small organic chance for random birth traits if none explicitly forced
        if traits.0 == 0 {
            if self.rng.chance(0.08) {
                traits.add(Traits::GENIUS);
            } else if self.rng.chance(0.06) {
                traits.add(Traits::STUPID);
            }
            if self.rng.chance(0.09) {
                traits.add(Traits::STRONG);
            }
            if self.rng.chance(0.08) {
                traits.add(Traits::FAST);
            }
            if self.rng.chance(0.04) {
                traits.add(Traits::GIANT);
            }
        }

        let mut max_hp = race.base_hp();
        if traits.has(Traits::GIANT) {
            max_hp *= 1.45;
        }
        if traits.has(Traits::BLESSED) {
            max_hp *= 1.3;
        }
        if traits.has(Traits::CURSED) {
            max_hp *= 0.7;
        }

        // Join local same-race kingdom if standing inside its territory
        let tile_owner = self.owner[self.idx(gx, gy)];
        let kingdom_id = if tile_owner != 0 {
            self.kingdoms
                .iter()
                .find(|k| k.id == tile_owner && k.alive && k.race == race)
                .map(|k| k.id)
        } else {
            None
        };

        let id = self.next_unit_id;
        self.next_unit_id += 1;
        let name = UNIT_NAMES[self.rng.range_usize(UNIT_NAMES.len())].to_string();

        self.units.push(Unit {
            id,
            name,
            race,
            kingdom_id,
            x: gx as f32 + 0.5,
            y: gy as f32 + 0.5,
            target_x: gx as f32 + 0.5,
            target_y: gy as f32 + 0.5,
            hp: max_hp,
            max_hp,
            age_ticks: 0,
            kills: 0,
            traits,
            action_cooldown: 10,
            attack_flash: 0,
        });
        Some(id)
    }

    /// Apply any WorldBox God Power at tile coordinates (cx, cy) with given brush radius.
    pub fn apply_power(&mut self, power: GodPower, cx: usize, cy: usize, radius: i32) {
        let r = radius.max(1);
        let r2 = r * r;

        match power {
            GodPower::Inspect => {}
            GodPower::RaiseLand
            | GodPower::LowerOcean
            | GodPower::Mountain
            | GodPower::Sand
            | GodPower::ForestSeeds
            | GodPower::OreDeposit
            | GodPower::Rain
            | GodPower::Fire => {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx * dx + dy * dy > r2 {
                            continue;
                        }
                        let nx = cx as isize + dx as isize;
                        let ny = cy as isize + dy as isize;
                        if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                            continue;
                        }
                        let (ux, uy) = (nx as usize, ny as usize);
                        let idx = self.idx(ux, uy);
                        match power {
                            GodPower::RaiseLand => {
                                self.tiles[idx] = TileKind::Plains;
                                self.fire[idx] = 0;
                            }
                            GodPower::LowerOcean => {
                                self.tiles[idx] = if dx * dx + dy * dy <= (r2 / 2).max(1) {
                                    TileKind::DeepOcean
                                } else {
                                    TileKind::ShallowWater
                                };
                                self.buildings[idx] = BuildingKind::None;
                                self.owner[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::Mountain => {
                                self.tiles[idx] = if dx * dx + dy * dy <= (r2 / 2).max(1) {
                                    TileKind::Mountain
                                } else {
                                    TileKind::Hills
                                };
                                if self.tiles[idx] == TileKind::Mountain {
                                    self.buildings[idx] = BuildingKind::None;
                                    self.owner[idx] = 0;
                                }
                                self.fire[idx] = 0;
                            }
                            GodPower::Sand => {
                                self.tiles[idx] = TileKind::Sand;
                                self.fire[idx] = 0;
                            }
                            GodPower::ForestSeeds => {
                                if matches!(self.tiles[idx], TileKind::Plains | TileKind::Scorched)
                                    && self.buildings[idx] == BuildingKind::None
                                    && self.rng.chance(0.55)
                                {
                                    self.tiles[idx] = TileKind::Forest;
                                }
                            }
                            GodPower::OreDeposit => {
                                if matches!(
                                    self.tiles[idx],
                                    TileKind::Hills | TileKind::Plains | TileKind::Sand
                                ) && self.buildings[idx] == BuildingKind::None
                                    && self.rng.chance(0.35)
                                {
                                    self.tiles[idx] = TileKind::Hills;
                                    self.buildings[idx] = BuildingKind::OreDeposit;
                                }
                            }
                            GodPower::Rain => {
                                self.fire[idx] = 0;
                                if self.tiles[idx] == TileKind::Lava {
                                    self.tiles[idx] = TileKind::Hills;
                                } else if self.tiles[idx] == TileKind::Scorched
                                    && self.rng.chance(0.45)
                                {
                                    self.tiles[idx] = TileKind::Plains;
                                } else if self.tiles[idx] == TileKind::Plains
                                    && self.buildings[idx] == BuildingKind::None
                                    && self.rng.chance(0.10)
                                {
                                    self.tiles[idx] = TileKind::Forest;
                                }
                            }
                            GodPower::Fire => {
                                if !self.tiles[idx].is_water() && self.rng.chance(0.65) {
                                    self.fire[idx] = 200;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if power == GodPower::Rain {
                    self.blasts.push(BlastEffect {
                        x: cx as f32,
                        y: cy as f32,
                        max_radius: (r as f32) + 1.5,
                        age: 0.0,
                        duration: 0.35,
                        color: [105, 195, 255],
                    });
                }
            }
            GodPower::SpawnHuman | GodPower::SpawnElf | GodPower::SpawnOrc | GodPower::SpawnDwarf => {
                let race = match power {
                    GodPower::SpawnHuman => Race::Human,
                    GodPower::SpawnElf => Race::Elf,
                    GodPower::SpawnOrc => Race::Orc,
                    _ => Race::Dwarf,
                };
                let count = (r / 2).clamp(1, 5);
                for _ in 0..count {
                    let ox = (self.rng.next_f32() - 0.5) * (r as f32 * 1.4);
                    let oy = (self.rng.next_f32() - 0.5) * (r as f32 * 1.4);
                    self.spawn_unit(race, cx as f32 + ox, cy as f32 + oy, Traits::default());
                }
            }
            GodPower::BlessGenius => {
                let rf = (r as f32 + 2.0).powi(2);
                for u in &mut self.units {
                    let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
                    if d2 <= rf {
                        u.traits.remove(Traits::STUPID);
                        u.traits.remove(Traits::CURSED);
                        u.traits.add(Traits::GENIUS);
                        u.traits.add(Traits::BLESSED);
                        u.traits.add(Traits::STRONG);
                        u.max_hp = (u.max_hp * 1.25).min(320.0);
                        u.hp = u.max_hp;
                    }
                }
                self.blasts.push(BlastEffect {
                    x: cx as f32,
                    y: cy as f32,
                    max_radius: r as f32 + 2.5,
                    age: 0.0,
                    duration: 0.45,
                    color: [255, 232, 118],
                });
            }
            GodPower::CurseIdiot => {
                let rf = (r as f32 + 2.0).powi(2);
                for u in &mut self.units {
                    let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
                    if d2 <= rf {
                        u.traits.remove(Traits::GENIUS);
                        u.traits.remove(Traits::BLESSED);
                        u.traits.add(Traits::STUPID);
                        u.traits.add(Traits::CURSED);
                        u.hp = (u.hp * 0.85).max(15.0);
                    }
                }
                self.blasts.push(BlastEffect {
                    x: cx as f32,
                    y: cy as f32,
                    max_radius: r as f32 + 2.5,
                    age: 0.0,
                    duration: 0.45,
                    color: [176, 88, 224],
                });
            }
            GodPower::SpiteWar => {
                // Trigger war between the clicked kingdom (or all alive kingdoms)
                let clicked_owner = self.owner[self.idx(cx, cy)];
                let alive_ids: Vec<u32> = self
                    .kingdoms
                    .iter()
                    .filter(|k| k.alive)
                    .map(|k| k.id)
                    .collect();
                if alive_ids.len() >= 2 {
                    let mut triggered = false;
                    let target_a = if clicked_owner != 0 && alive_ids.contains(&clicked_owner) {
                        clicked_owner
                    } else {
                        alive_ids[0]
                    };
                    for &other in &alive_ids {
                        if other != target_a {
                            if self.declare_war(target_a, other) {
                                triggered = true;
                            }
                        }
                    }
                    if triggered {
                        self.blasts.push(BlastEffect {
                            x: cx as f32,
                            y: cy as f32,
                            max_radius: 10.0,
                            age: 0.0,
                            duration: 0.55,
                            color: [240, 64, 64],
                        });
                    }
                }
            }
            GodPower::Lightning => {
                let lr = (r / 2).clamp(2, 5);
                let lr2 = lr * lr;
                for dy in -lr..=lr {
                    for dx in -lr..=lr {
                        if dx * dx + dy * dy > lr2 {
                            continue;
                        }
                        let nx = cx as isize + dx as isize;
                        let ny = cy as isize + dy as isize;
                        if nx >= 0 && ny >= 0 && nx < WORLD_W as isize && ny < WORLD_H as isize {
                            let idx = self.idx(nx as usize, ny as usize);
                            if !self.tiles[idx].is_water() {
                                self.tiles[idx] = TileKind::Scorched;
                                self.fire[idx] = 220;
                                if dx * dx + dy * dy <= 2 {
                                    self.buildings[idx] = BuildingKind::None;
                                }
                            }
                        }
                    }
                }
                let dmg_r2 = (lr as f32 + 2.0).powi(2);
                for u in &mut self.units {
                    let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
                    if d2 <= dmg_r2 {
                        u.hp -= 75.0;
                        u.attack_flash = 8;
                    }
                }
                self.blasts.push(BlastEffect {
                    x: cx as f32,
                    y: cy as f32,
                    max_radius: lr as f32 + 3.5,
                    age: 0.0,
                    duration: 0.35,
                    color: [186, 232, 255],
                });
            }
            GodPower::Meteor => {
                let mr = (r + 4).clamp(5, 14);
                let mr2 = mr * mr;
                let inner2 = ((mr as f32 * 0.42) as i32).pow(2);
                for dy in -mr..=mr {
                    for dx in -mr..=mr {
                        let d2 = dx * dx + dy * dy;
                        if d2 > mr2 {
                            continue;
                        }
                        let nx = cx as isize + dx as isize;
                        let ny = cy as isize + dy as isize;
                        if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                            continue;
                        }
                        let idx = self.idx(nx as usize, ny as usize);
                        self.buildings[idx] = BuildingKind::None;
                        self.owner[idx] = 0;
                        if d2 <= inner2 {
                            self.tiles[idx] = TileKind::Lava;
                            self.fire[idx] = 240;
                        } else if !self.tiles[idx].is_water() {
                            self.tiles[idx] = TileKind::Scorched;
                            self.fire[idx] = if self.rng.chance(0.7) { 230 } else { 0 };
                        }
                    }
                }
                let kill_r2 = (mr as f32 + 2.5).powi(2);
                for u in &mut self.units {
                    let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
                    if d2 <= kill_r2 {
                        u.hp = -1.0;
                    }
                }
                self.blasts.push(BlastEffect {
                    x: cx as f32,
                    y: cy as f32,
                    max_radius: mr as f32 + 4.0,
                    age: 0.0,
                    duration: 0.75,
                    color: [255, 138, 46],
                });
                self.push_event(format!("A blazing meteor struck ({}, {})!", cx, cy));
            }
        }
    }

    pub fn declare_war(&mut self, a: u32, b: u32) -> bool {
        if a == b {
            return false;
        }
        let already = self
            .kingdoms
            .iter()
            .find(|k| k.id == a && k.alive)
            .map(|k| k.is_at_war_with(b))
            .unwrap_or(true);
        if already {
            return false;
        }
        let mut name_a = String::new();
        let mut name_b = String::new();
        for k in &mut self.kingdoms {
            if k.id == a && k.alive {
                k.at_war_with.push(b);
                name_a = k.name.clone();
            } else if k.id == b && k.alive {
                k.at_war_with.push(a);
                name_b = k.name.clone();
            }
        }
        if !name_a.is_empty() && !name_b.is_empty() {
            self.push_event(format!("War broke out: {} vs {}!", name_a, name_b));
            true
        } else {
            false
        }
    }

    /// Find the closest unit to tile coordinates (x, y) within `max_dist`.
    pub fn find_unit_near(&self, x: f32, y: f32, max_dist: f32) -> Option<u32> {
        let mut best: Option<(u32, f32)> = None;
        let max_d2 = max_dist * max_dist;
        for u in &self.units {
            let d2 = (u.x - x).powi(2) + (u.y - y).powi(2);
            if d2 <= max_d2 && best.map(|b| d2 < b.1).unwrap_or(true) {
                best = Some((u.id, d2));
            }
        }
        best.map(|(id, _)| id)
    }

    /// Pick a random alive civilian who has a neighbor nearby to chat with (one-sentence LLM chat).
    pub fn find_chat_pair(&mut self) -> Option<ChatPair> {
        if self.units.len() < 2 {
            return None;
        }
        let start = self.rng.range_usize(self.units.len());
        let topics = [
            "the harvest and food",
            "building new houses",
            "chopping wood in the forest",
            "weather and village news",
            "gold mining in the hills",
            "the kingdom and its leader",
        ];

        for offset in 0..self.units.len().min(24) {
            let i = (start + offset) % self.units.len();
            let speaker = &self.units[i];
            let mut neighbor_idx: Option<usize> = None;
            let mut best_d2 = 14.0f32 * 14.0;
            for (j, other) in self.units.iter().enumerate() {
                if j == i {
                    continue;
                }
                let d2 = (other.x - speaker.x).powi(2) + (other.y - speaker.y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    neighbor_idx = Some(j);
                }
            }
            if let Some(j) = neighbor_idx {
                let listener = &self.units[j];
                let (kingdom_name, at_war, tech_level) = speaker
                    .kingdom_id
                    .and_then(|kid| self.kingdom_by_id(kid))
                    .map(|k| (k.name.clone(), !k.at_war_with.is_empty(), k.tech_level))
                    .unwrap_or_else(|| ("the wilds".to_string(), false, 1));

                // Check for nearby fire or lava within 8 tiles
                let sx = speaker.x as isize;
                let sy = speaker.y as isize;
                let mut nearby_fire = false;
                'fire_scan: for dy in -8..=8 {
                    for dx in -8..=8 {
                        let nx = sx + dx;
                        let ny = sy + dy;
                        if nx >= 0 && ny >= 0 && (nx as usize) < WORLD_W && (ny as usize) < WORLD_H {
                            let idx = (ny as usize) * WORLD_W + (nx as usize);
                            if self.fire[idx] > 0 || self.tiles[idx] == TileKind::Lava {
                                nearby_fire = true;
                                break 'fire_scan;
                            }
                        }
                    }
                }

                let topic = if nearby_fire {
                    "fire and meteor danger nearby"
                } else if at_war {
                    "the war against rival kingdoms"
                } else {
                    topics[self.rng.range_usize(topics.len())]
                };

                return Some(ChatPair {
                    speaker_id: speaker.id,
                    speaker_name: speaker.name.clone(),
                    speaker_race: speaker.race,
                    speaker_traits: speaker.traits.summary(),
                    listener_name: listener.name.clone(),
                    kingdom_name,
                    at_war,
                    nearby_fire,
                    tech_level,
                    topic,
                });
            }
        }
        None
    }

    pub fn advance_blasts(&mut self, dt: f32) {
        for b in &mut self.blasts {
            b.age += dt;
        }
        self.blasts.retain(|b| b.age < b.duration);
    }

    /// Advance the entire WorldBox sandbox by one simulation tick.
    pub fn tick(&mut self) {
        self.tick_count += 1;

        self.step_environment();
        self.step_units();
        self.step_kingdoms();
    }

    fn step_environment(&mut self) {
        let len = WORLD_W * WORLD_H;

        // 1. Update burning tiles & fire spread
        let mut new_fires: Vec<usize> = Vec::new();
        for y in 1..(WORLD_H - 1) {
            for x in 1..(WORLD_W - 1) {
                let idx = y * WORLD_W + x;
                let intensity = self.fire[idx];
                if intensity > 0 {
                    // Spread to orthogonal flammable neighbors
                    if intensity > 50 && self.rng.chance(0.055) {
                        let dirs = [(1isize, 0), (-1, 0), (0, 1), (0, -1)];
                        let (dx, dy) = dirs[self.rng.range_usize(4)];
                        let nidx = ((y as isize + dy) as usize) * WORLD_W
                            + ((x as isize + dx) as usize);
                        if self.fire[nidx] == 0
                            && (self.tiles[nidx].is_flammable()
                                || matches!(
                                    self.buildings[nidx],
                                    BuildingKind::House | BuildingKind::TownHall
                                ))
                        {
                            new_fires.push(nidx);
                        }
                    }

                    // Burn down tile / building
                    let decay = if self.tiles[idx] == TileKind::Lava {
                        1
                    } else {
                        4
                    };
                    if intensity <= decay {
                        self.fire[idx] = 0;
                        if self.tiles[idx] != TileKind::Lava && !self.tiles[idx].is_water() {
                            self.tiles[idx] = TileKind::Scorched;
                            if matches!(
                                self.buildings[idx],
                                BuildingKind::House | BuildingKind::Watchtower
                            ) {
                                self.buildings[idx] = BuildingKind::None;
                            }
                        }
                    } else {
                        self.fire[idx] = intensity - decay;
                    }
                } else if self.tiles[idx] == TileKind::Lava && self.rng.chance(0.02) {
                    // Lava cools near water into Hills, or ignites adjacent land
                    let neighbors = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W];
                    if neighbors.iter().any(|&n| self.tiles[n].is_water()) {
                        self.tiles[idx] = TileKind::Hills;
                    } else {
                        let n = neighbors[self.rng.range_usize(4)];
                        if self.tiles[n].is_flammable() {
                            new_fires.push(n);
                        }
                    }
                }
            }
        }
        for idx in new_fires {
            self.fire[idx] = 180;
        }

        // 2. Organic forest regrowth & scorched soil recovery (sampled for speed)
        for _ in 0..40 {
            let idx = self.rng.range_usize(len);
            let x = idx % WORLD_W;
            let y = idx / WORLD_W;
            if x == 0 || y == 0 || x >= WORLD_W - 1 || y >= WORLD_H - 1 {
                continue;
            }
            match self.tiles[idx] {
                TileKind::Scorched if self.fire[idx] == 0 && self.rng.chance(0.18) => {
                    self.tiles[idx] = TileKind::Plains;
                }
                TileKind::Plains
                    if self.buildings[idx] == BuildingKind::None && self.rng.chance(0.04) =>
                {
                    let adj_forest = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W]
                        .iter()
                        .any(|&n| self.tiles[n] == TileKind::Forest);
                    if adj_forest {
                        self.tiles[idx] = TileKind::Forest;
                    }
                }
                _ => {}
            }
        }
    }

    fn step_units(&mut self) {
        let mut found_requests: Vec<(usize, Race, usize, usize)> = Vec::new();
        let mut births: Vec<(Race, f32, f32, Traits)> = Vec::new();

        // Snapshot unit positions & kingdoms for fast combat/enemy lookup
        let unit_snap: Vec<(u32, Option<u32>, f32, f32)> = self
            .units
            .iter()
            .map(|u| (u.id, u.kingdom_id, u.x, u.y))
            .collect();

        let mut damage_queue: Vec<(usize, f32, Option<usize>)> = Vec::new();

        for i in 0..self.units.len() {
            let u_id = self.units[i].id;
            let race = self.units[i].race;
            let mut kid = self.units[i].kingdom_id;

            self.units[i].age_ticks += 1;
            if self.units[i].attack_flash > 0 {
                self.units[i].attack_flash -= 1;
            }

            // Old age check (unless Immortal)
            let max_age_years = match race {
                Race::Elf => 140,
                Race::Dwarf => 110,
                Race::Human => 78,
                Race::Orc => 65,
            };
            if !self.units[i].traits.has(Traits::IMMORTAL)
                && self.units[i].age_years() > max_age_years
                && self.rng.chance(0.008)
            {
                self.units[i].hp = -1.0;
                continue;
            }

            // Fire / drowning damage
            let gx = (self.units[i].x as usize).clamp(0, WORLD_W - 1);
            let gy = (self.units[i].y as usize).clamp(0, WORLD_H - 1);
            let tidx = gy * WORLD_W + gx;
            if self.fire[tidx] > 0 || self.tiles[tidx] == TileKind::Lava {
                self.units[i].hp -= 6.0;
                self.units[i].attack_flash = 4;
            }
            if self.tiles[tidx] == TileKind::DeepOcean {
                self.units[i].hp -= 3.5;
            }
            if self.units[i].hp <= 0.0 {
                continue;
            }

            // Re-validate kingdom membership
            if let Some(k) = kid {
                if !self.kingdoms.iter().any(|kd| kd.id == k && kd.alive) {
                    self.units[i].kingdom_id = None;
                    kid = None;
                }
            }

            // Homeless unit tries to join local same-race kingdom or found a new one
            if kid.is_none() {
                let local_owner = self.owner[tidx];
                if local_owner != 0 {
                    if self
                        .kingdoms
                        .iter()
                        .any(|k| k.id == local_owner && k.alive && k.race == race)
                    {
                        self.units[i].kingdom_id = Some(local_owner);
                        kid = Some(local_owner);
                    }
                } else if self.tiles[tidx].is_buildable()
                    && self.buildings[tidx] == BuildingKind::None
                    && self.kingdoms.iter().filter(|k| k.alive).count() < 10
                {
                    // Ensure spacing from other capitals
                    let far_enough = self.kingdoms.iter().filter(|k| k.alive).all(|k| {
                        let dx = k.capital.0 as isize - gx as isize;
                        let dy = k.capital.1 as isize - gy as isize;
                        dx * dx + dy * dy > 18 * 18
                    });
                    if far_enough && self.rng.chance(0.12) {
                        found_requests.push((i, race, gx, gy));
                    }
                }
            }

            // Check for nearby enemy unit if kingdom is at war
            let mut enemy_target: Option<(usize, f32, f32, f32)> = None;
            if let Some(my_k) = kid {
                if let Some(k_ref) = self.kingdoms.iter().find(|k| k.id == my_k && k.alive) {
                    if !k_ref.at_war_with.is_empty() {
                        let mut best_d2 = 34.0f32 * 34.0;
                        let ux = self.units[i].x;
                        let uy = self.units[i].y;
                        for (j, &(other_id, other_k, ox, oy)) in unit_snap.iter().enumerate() {
                            if other_id == u_id {
                                continue;
                            }
                            if let Some(ok) = other_k {
                                if k_ref.is_at_war_with(ok) {
                                    let d2 = (ox - ux).powi(2) + (oy - uy).powi(2);
                                    if d2 < best_d2 {
                                        best_d2 = d2;
                                        enemy_target = Some((j, ox, oy, d2));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Combat or marching/gathering
            if let Some((enemy_idx, ex, ey, d2)) = enemy_target {
                self.units[i].target_x = ex;
                self.units[i].target_y = ey;
                if d2 <= 2.4 * 2.4 && self.units[i].action_cooldown == 0 {
                    let tech = kid
                        .and_then(|k| self.kingdoms.iter().find(|kd| kd.id == k))
                        .map(|kd| kd.tech_level)
                        .unwrap_or(1);
                    let dmg = self.units[i].attack_damage(tech);
                    damage_queue.push((enemy_idx, dmg, Some(i)));
                    self.units[i].action_cooldown = 16;
                    self.units[i].attack_flash = 5;
                }
            } else {
                // Peaceful work: gather resources, farm, build, or patrol near capital
                if self.units[i].action_cooldown == 0 {
                    if let Some(my_k) = kid {
                        let tech_contrib = self.units[i].tech_contribution();
                        if let Some(k_mut) =
                            self.kingdoms.iter_mut().find(|kd| kd.id == my_k && kd.alive)
                        {
                            k_mut.tech_xp += tech_contrib * 0.65;
                            match self.tiles[tidx] {
                                TileKind::Farmland => k_mut.food += 2.6,
                                TileKind::Plains => k_mut.food += 1.0,
                                TileKind::Forest => {
                                    k_mut.wood += 2.2;
                                    k_mut.food += 0.4;
                                }
                                TileKind::Hills => {
                                    k_mut.stone += 1.6;
                                    if self.buildings[tidx] == BuildingKind::OreDeposit {
                                        k_mut.gold += 3.0;
                                    }
                                }
                                _ => {}
                            }

                            // Build houses / farms inside own territory
                            if self.owner[tidx] == my_k && self.buildings[tidx] == BuildingKind::None
                            {
                                if self.tiles[tidx] == TileKind::Plains
                                    && k_mut.wood >= 14.0
                                    && self.rng.chance(0.09)
                                {
                                    k_mut.wood -= 14.0;
                                    self.buildings[tidx] = if k_mut.stone >= 10.0 && self.rng.chance(0.22)
                                    {
                                        k_mut.stone -= 10.0;
                                        BuildingKind::Watchtower
                                    } else {
                                        BuildingKind::House
                                    };
                                } else if self.tiles[tidx] == TileKind::Plains
                                    && self.rng.chance(0.06)
                                {
                                    self.tiles[tidx] = TileKind::Farmland;
                                }
                            }

                            // Natural reproduction when kingdom has food surplus
                            if k_mut.food >= 28.0
                                && self.units.len() + births.len() < MAX_UNITS
                                && self.rng.chance(0.025)
                            {
                                k_mut.food -= 22.0;
                                let mut child_traits = Traits::default();
                                // Inherit Genius/Stupid/Strong/Fast with 35% chance
                                let p_traits = self.units[i].traits;
                                for flag in [
                                    Traits::GENIUS,
                                    Traits::STUPID,
                                    Traits::STRONG,
                                    Traits::FAST,
                                ] {
                                    if p_traits.has(flag) && self.rng.chance(0.35) {
                                        child_traits.add(flag);
                                    }
                                }
                                births.push((race, self.units[i].x, self.units[i].y, child_traits));
                            }
                        }
                    }

                    // Pick next wander/patrol destination
                    let (anchor_x, anchor_y, spread) = if let Some(my_k) = kid {
                        if let Some(k_ref) = self.kingdoms.iter().find(|kd| kd.id == my_k) {
                            // If at war with a distant kingdom, some soldiers march toward enemy capital!
                            if !k_ref.at_war_with.is_empty() && self.rng.chance(0.45) {
                                let enemy_k_id =
                                    k_ref.at_war_with[self.rng.range_usize(k_ref.at_war_with.len())];
                                if let Some(ek) = self
                                    .kingdoms
                                    .iter()
                                    .find(|kd| kd.id == enemy_k_id && kd.alive)
                                {
                                    (ek.capital.0 as f32, ek.capital.1 as f32, 10.0)
                                } else {
                                    (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 16.0)
                                }
                            } else {
                                (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 16.0)
                            }
                        } else {
                            (self.units[i].x, self.units[i].y, 10.0)
                        }
                    } else {
                        (self.units[i].x, self.units[i].y, 12.0)
                    };

                    self.units[i].target_x = (anchor_x + (self.rng.next_f32() - 0.5) * 2.0 * spread)
                        .clamp(2.0, (WORLD_W - 3) as f32);
                    self.units[i].target_y = (anchor_y + (self.rng.next_f32() - 0.5) * 2.0 * spread)
                        .clamp(2.0, (WORLD_H - 3) as f32);
                    self.units[i].action_cooldown = 28 + self.rng.range_usize(26) as u16;
                }
            }

            if self.units[i].action_cooldown > 0 {
                self.units[i].action_cooldown -= 1;
            }

            // Move step toward target
            let dx = self.units[i].target_x - self.units[i].x;
            let dy = self.units[i].target_y - self.units[i].y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 0.35 {
                let mut sp = self.units[i].move_speed();
                if self.tiles[tidx] == TileKind::ShallowWater {
                    sp *= 0.45;
                }
                let nx = (self.units[i].x + (dx / dist) * sp).clamp(1.0, (WORLD_W - 2) as f32);
                let ny = (self.units[i].y + (dy / dist) * sp).clamp(1.0, (WORLD_H - 2) as f32);
                let ntile = self.tile(nx as usize, ny as usize);
                if ntile.is_walkable() {
                    self.units[i].x = nx;
                    self.units[i].y = ny;

                    // Capture enemy territory tiles while at war
                    if let Some(my_k) = kid {
                        let nidx = (ny as usize) * WORLD_W + (nx as usize);
                        let tile_k = self.owner[nidx];
                        if tile_k != 0 && tile_k != my_k {
                            let at_war = self
                                .kingdoms
                                .iter()
                                .find(|k| k.id == my_k)
                                .map(|k| k.is_at_war_with(tile_k))
                                .unwrap_or(false);
                            if at_war && self.rng.chance(0.25) {
                                self.owner[nidx] = my_k;
                            }
                        }
                    }
                } else {
                    self.units[i].action_cooldown = 0;
                }
            }

            // Gentle passive HP regen outside fire
            if self.fire[tidx] == 0 && self.units[i].hp < self.units[i].max_hp {
                self.units[i].hp = (self.units[i].hp + 0.15).min(self.units[i].max_hp);
            }
        }

        // Apply combat damage & record kills
        for (victim_idx, dmg, attacker_opt) in damage_queue {
            if let Some(v) = self.units.get_mut(victim_idx) {
                let was_alive = v.hp > 0.0;
                v.hp -= dmg;
                v.attack_flash = 6;
                if was_alive && v.hp <= 0.0 {
                    if let Some(att_idx) = attacker_opt {
                        if let Some(a) = self.units.get_mut(att_idx) {
                            a.kills += 1;
                        }
                    }
                }
            }
        }

        // Found new kingdoms requested this tick
        for (unit_idx, race, gx, gy) in found_requests {
            if unit_idx < self.units.len()
                && self.units[unit_idx].hp > 0.0
                && self.units[unit_idx].kingdom_id.is_none()
                && self.owner[self.idx(gx, gy)] == 0
            {
                let kid = self.found_kingdom(race, gx, gy);
                self.units[unit_idx].kingdom_id = Some(kid);
                // Absorb nearby homeless same-race units
                for u in &mut self.units {
                    if u.kingdom_id.is_none() && u.race == race {
                        let d2 = (u.x - gx as f32).powi(2) + (u.y - gy as f32).powi(2);
                        if d2 <= 14.0 * 14.0 {
                            u.kingdom_id = Some(kid);
                        }
                    }
                }
            }
        }

        // Remove dead units
        self.units.retain(|u| u.hp > 0.0);

        // Spawn newborns
        for (race, bx, by, traits) in births {
            self.spawn_unit(race, bx, by, traits);
        }
    }

    fn found_kingdom(&mut self, race: Race, gx: usize, gy: usize) -> u32 {
        let id = self.next_kingdom_id;
        self.next_kingdom_id += 1;
        let color = KINGDOM_PALETTE[(id as usize - 1) % KINGDOM_PALETTE.len()];
        let prefix = KINGDOM_PREFIXES[self.rng.range_usize(KINGDOM_PREFIXES.len())];
        let suffix = KINGDOM_SUFFIXES[self.rng.range_usize(KINGDOM_SUFFIXES.len())];
        let name = format!("{}{}", prefix, suffix);

        let idx = self.idx(gx, gy);
        self.buildings[idx] = BuildingKind::TownHall;
        self.tiles[idx] = TileKind::Plains;
        self.claim_radius(id, gx, gy, 7);

        self.kingdoms.push(Kingdom {
            id,
            name: name.clone(),
            race,
            color,
            capital: (gx, gy),
            food: 20.0,
            wood: 18.0,
            stone: 8.0,
            gold: 5.0,
            tech_level: 1,
            tech_xp: 0.0,
            at_war_with: Vec::new(),
            alive: true,
        });

        self.push_event(format!("{} founded by {}s!", name, race.name()));
        id
    }

    fn claim_radius(&mut self, kingdom_id: u32, cx: usize, cy: usize, radius: i32) {
        let r2 = radius * radius;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                let nx = cx as isize + dx as isize;
                let ny = cy as isize + dy as isize;
                if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                    continue;
                }
                let idx = self.idx(nx as usize, ny as usize);
                if self.owner[idx] == 0 && self.tiles[idx].is_walkable() {
                    self.owner[idx] = kingdom_id;
                }
            }
        }
    }

    fn step_kingdoms(&mut self) {
        // Every 30 ticks, update kingdom tech levels, border expansion, extinction, and spontaneous diplomacy
        if self.tick_count % 30 != 0 {
            return;
        }

        let mut fallen_ids: Vec<(u32, String)> = Vec::new();
        let mut expand_jobs: Vec<(u32, usize, usize, i32)> = Vec::new();
        let mut tech_events: Vec<String> = Vec::new();

        for k in &mut self.kingdoms {
            if !k.alive {
                continue;
            }
            let pop = self.units.iter().filter(|u| u.kingdom_id == Some(k.id)).count();
            if pop == 0 {
                k.alive = false;
                fallen_ids.push((k.id, k.name.clone()));
                continue;
            }

            // Tech level progression
            let needed = (k.tech_level as f32) * 35.0;
            if k.tech_xp >= needed && k.tech_level < 12 {
                k.tech_xp -= needed;
                k.tech_level += 1;
                tech_events.push(format!("{} reached Tech Level {}!", k.name, k.tech_level));
            }

            // Expand territory gradually with population & tech
            let target_r = (7 + (pop as i32 / 4) + k.tech_level as i32).min(18);
            expand_jobs.push((k.id, k.capital.0, k.capital.1, target_r));
        }

        for (kid, cx, cy, r) in expand_jobs {
            self.claim_radius(kid, cx, cy, r);
        }

        for ev in tech_events {
            self.push_event(ev);
        }

        for (dead_id, name) in fallen_ids {
            for tile_owner in &mut self.owner {
                if *tile_owner == dead_id {
                    *tile_owner = 0;
                }
            }
            for k in &mut self.kingdoms {
                k.at_war_with.retain(|&w| w != dead_id);
            }
            self.push_event(format!("Kingdom of {} has fallen!", name));
        }

        // Occasional organic war declaration between rival kingdoms
        let alive_ids: Vec<u32> = self
            .kingdoms
            .iter()
            .filter(|k| k.alive)
            .map(|k| k.id)
            .collect();
        if alive_ids.len() >= 2 && self.rng.chance(0.025) {
            let a = alive_ids[self.rng.range_usize(alive_ids.len())];
            let b = alive_ids[self.rng.range_usize(alive_ids.len())];
            if a != b {
                self.declare_war(a, b);
            }
        }
    }
}

// ---- Smooth Multi-Octave Value Noise for WorldGen ----

fn hash2d(x: i32, y: i32, seed: u64) -> f32 {
    let mut h = (x as u64)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u64).wrapping_mul(668_265_263))
        ^ seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn value_noise(x: f32, y: f32, seed: u64) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);

    let a = hash2d(xi, yi, seed);
    let b = hash2d(xi + 1, yi, seed);
    let c = hash2d(xi, yi + 1, seed);
    let d = hash2d(xi + 1, yi + 1, seed);

    let x1 = a + (b - a) * u;
    let x2 = c + (d - c) * u;
    x1 + (x2 - x1) * v
}

fn fbm(mut x: f32, mut y: f32, seed: u64) -> f32 {
    let mut total = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    for oct in 0..4u64 {
        total += value_noise(x, y, seed.wrapping_add(oct * 97)) * amp;
        norm += amp;
        x *= 2.05;
        y *= 2.05;
        amp *= 0.5;
    }
    total / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_generates_diverse_biomes_and_starter_units() {
        let world = World::generate(42);
        let water = world.tiles.iter().filter(|t| t.is_water()).count();
        let land = world.tiles.iter().filter(|t| t.is_walkable() && !t.is_water()).count();
        assert!(water > 2000, "world should have oceans");
        assert!(land > 2000, "world should have continents");
        assert!(world.units.len() >= 10, "starter civilizations should spawn");
    }

    #[test]
    fn kingdoms_found_and_genius_advances_tech_faster() {
        let mut world = World::generate(77);
        // Run 250 ticks (~4 years) so starter units found kingdoms and gather resources
        for _ in 0..250 {
            world.tick();
        }
        assert!(
            !world.kingdoms.is_empty(),
            "units must autonomously found kingdoms"
        );
        let genius_rate = {
            let mut u = world.units[0].clone();
            u.traits = Traits(Traits::GENIUS);
            u.tech_contribution()
        };
        let idiot_rate = {
            let mut u = world.units[0].clone();
            u.traits = Traits(Traits::STUPID);
            u.tech_contribution()
        };
        assert!(genius_rate > idiot_rate * 15.0);
    }

    #[test]
    fn fire_spreads_and_rain_extinguishes() {
        let mut world = World::generate(123);
        // Paint a forest patch
        world.apply_power(GodPower::RaiseLand, 80, 50, 8);
        for y in 44..56 {
            for x in 74..86 {
                let idx = world.idx(x, y);
                world.tiles[idx] = TileKind::Forest;
            }
        }
        world.apply_power(GodPower::Fire, 80, 50, 2);
        let initial_fire = world.fire.iter().filter(|&&f| f > 0).count();
        assert!(initial_fire > 0);

        for _ in 0..25 {
            world.tick();
        }
        world.apply_power(GodPower::Rain, 80, 50, 12);
        let remaining_fire = world.fire.iter().filter(|&&f| f > 0).count();
        assert_eq!(remaining_fire, 0, "rain must extinguish fire");
    }

    #[test]
    fn meteor_blasts_lava_crater_and_spite_starts_war() {
        let mut world = World::generate(99);
        for _ in 0..180 {
            world.tick();
        }
        // Trigger war via Spite power
        world.apply_power(GodPower::SpiteWar, 80, 50, 3);
        let any_war = world.kingdoms.iter().any(|k| !k.at_war_with.is_empty());
        assert!(any_war, "SpiteWar should ignite war between rival kingdoms");

        // Drop a meteor
        world.apply_power(GodPower::Meteor, 80, 50, 5);
        assert_eq!(world.tile(80, 50), TileKind::Lava);
        assert!(!world.blasts.is_empty());
    }
}
