use crate::rng::Rng;

pub const WORLD_W: usize = 240;
pub const WORLD_H: usize = 150;
pub const MAX_UNITS: usize = 550;
pub const MAX_DRAGONS: usize = 8;
pub const TICKS_PER_YEAR: u64 = 60;
pub const BOAT_WOOD_COST: u8 = 4;
pub const BUILDING_WOOD_COST: u8 = 0;
pub const BUILDING_STONE_COST: u8 = 0;
pub const WALL_STONE_COST: u8 = 0;
pub const MAX_CUSTOM_ITEMS_PER_UNIT: usize = 16;
pub const MAX_CUSTOM_STRUCTURES: usize = 128;

const DRAGON_NAMES: &[&str] = &[
    "Ignis",
    "Pyroth",
    "Cinderwing",
    "Aurex",
    "Drakon",
    "Blazefang",
    "Vaelor",
    "Smaugor",
    "Emberclaw",
    "Scorch",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    // 10 Minecraft-inspired elements
    CoalOre = 10,
    IronOre = 11,
    DiamondOre = 12,
    RedstoneOre = 13,
    Obsidian = 14,
    TNT = 15,
    Ice = 16,
    Clay = 17,
    Netherrack = 18,
    Glowstone = 19,
    /// Paved asphalt street (the highway, dealership forecourt).
    Road = 20,
    /// Packed-dirt footpath: the town square, the lanes and walks, the track out to the trailer.
    Path = 21,
    // Town decor. All of it is grass underneath and can be walked over; the game draws the flat
    // kinds (flower beds, fences, wildflowers) into the ground and the rest as standing sprites.
    /// Cast-iron street lamp.
    LampPost = 23,
    /// Wooden park bench.
    Bench = 24,
    /// Edged bed of garden flowers.
    FlowerBed = 25,
    /// White picket fence (joins up with its neighbours).
    PicketFence = 26,
    /// Half-barrel planter of flowers.
    Planter = 27,
    /// Oak barrel.
    Barrel = 28,
    /// Round garden shrub (some flowering).
    Bush = 29,
    /// Rural mailbox on a post.
    Mailbox = 30,
    /// The town's wooden welcome sign.
    WelcomeSign = 31,
    /// Patch of California poppies and lupine.
    Wildflowers = 32,
    /// Granite boulder.
    Boulder = 33,
    /// Wooden picnic table.
    PicnicTable = 34,
    /// Stacked firewood.
    Woodpile = 35,
    /// Flagpole with the Stars and Stripes.
    Flagpole = 36,
    /// Straw scarecrow.
    Scarecrow = 37,
    // The great crater in Dry Gulch (village/crater.rs); the game paints the crater over these.
    /// The raised, rocky lip round the crater.
    CraterRim = 38,
    /// The crater's walls and its cracked floor.
    CraterFloor = 39,
    /// The black pit at the crater's heart. Nobody walks here.
    Abyss = 40,
    /// Deep snow, on the mountain Cold Crown stands on (village/ski_resort.rs).
    Snow = 41,
    // The town's streets (village/streets.rs).
    /// Pale concrete pavement down the sides of the streets.
    Sidewalk = 42,
    /// A street's asphalt with a zebra crossing painted on it.
    Crosswalk = 43,
    // More town decor, like the above.
    /// Clipped box hedge (joins up with its neighbours).
    Hedge = 44,
    /// Fire hydrant.
    Hydrant = 45,
    /// Slatted litter bin.
    TrashCan = 46,
    /// Street-name sign on a corner.
    StreetSign = 47,
    /// Farmers' market stall under a striped awning.
    MarketStall = 48,
    /// Set of swings.
    Swings = 49,
    /// Bicycle rack, with bicycles.
    BikeRack = 50,
    /// Stone fountain, five tiles across.
    Fountain = 51,
    /// Cast-iron street clock.
    StreetClock = 52,
    /// Small broad-leaved tree, of the kind that lines streets.
    StreetTree = 53,
}

impl TileKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::DeepOcean => "Deep Ocean",
            Self::ShallowWater => "Shallow Water",
            Self::Sand => "Sand",
            Self::Plains => "Plains",
            Self::Forest => "Forest",
            Self::Hills => "Hills",
            Self::Mountain => "Mountain",
            Self::Lava => "Lava",
            Self::Scorched => "Scorched Earth",
            Self::Farmland => "Farmland",
            Self::CoalOre => "Coal Ore",
            Self::IronOre => "Iron Ore",
            Self::DiamondOre => "Diamond Ore",
            Self::RedstoneOre => "Redstone Ore",
            Self::Obsidian => "Obsidian",
            Self::TNT => "TNT Block",
            Self::Ice => "Ice",
            Self::Clay => "Clay",
            Self::Netherrack => "Netherrack",
            Self::Glowstone => "Glowstone",
            Self::Road => "Road",
            Self::Path => "Dirt Path",
            Self::LampPost => "Lamp Post",
            Self::Bench => "Bench",
            Self::FlowerBed => "Flower Bed",
            Self::PicketFence => "Picket Fence",
            Self::Planter => "Planter",
            Self::Barrel => "Barrel",
            Self::Bush => "Bush",
            Self::Mailbox => "Mailbox",
            Self::WelcomeSign => "Welcome Sign",
            Self::Wildflowers => "Wildflowers",
            Self::Boulder => "Boulder",
            Self::PicnicTable => "Picnic Table",
            Self::Woodpile => "Woodpile",
            Self::Flagpole => "Flagpole",
            Self::Scarecrow => "Scarecrow",
            Self::CraterRim => "Crater Rim",
            Self::CraterFloor => "Crater Floor",
            Self::Abyss => "The Abyss",
            Self::Snow => "Snow",
            Self::Sidewalk => "Sidewalk",
            Self::Crosswalk => "Crosswalk",
            Self::Hedge => "Hedge",
            Self::Hydrant => "Fire Hydrant",
            Self::TrashCan => "Trash Can",
            Self::StreetSign => "Street Sign",
            Self::MarketStall => "Market Stall",
            Self::Swings => "Swings",
            Self::BikeRack => "Bike Rack",
            Self::Fountain => "Fountain",
            Self::StreetClock => "Street Clock",
            Self::StreetTree => "Street Tree",
        }
    }

    /// Town decor: grass underneath, walkable, drawn by the game on top of the ground.
    pub fn is_decor(self) -> bool {
        let code = self as u8;
        (Self::LampPost as u8..=Self::Scarecrow as u8).contains(&code) || code >= Self::Hedge as u8
    }

    /// Asphalt, with or without a crossing painted on it.
    pub fn is_road(self) -> bool {
        matches!(self, Self::Road | Self::Crosswalk)
    }

    /// Anything laid to walk or drive on.
    pub fn is_paved(self) -> bool {
        matches!(self, Self::Road | Self::Crosswalk | Self::Sidewalk | Self::Path)
    }

    /// Decor the game draws as a standing, depth-sorted sprite (the rest is painted into the ground).
    pub fn is_sprite_decor(self) -> bool {
        self.is_decor() && !matches!(self, Self::FlowerBed | Self::PicketFence | Self::Wildflowers | Self::Hedge)
    }

    /// Every decor kind, in tile-code order.
    pub const DECOR: [TileKind; 25] = [
        Self::LampPost,
        Self::Bench,
        Self::FlowerBed,
        Self::PicketFence,
        Self::Planter,
        Self::Barrel,
        Self::Bush,
        Self::Mailbox,
        Self::WelcomeSign,
        Self::Wildflowers,
        Self::Boulder,
        Self::PicnicTable,
        Self::Woodpile,
        Self::Flagpole,
        Self::Scarecrow,
        Self::Hedge,
        Self::Hydrant,
        Self::TrashCan,
        Self::StreetSign,
        Self::MarketStall,
        Self::Swings,
        Self::BikeRack,
        Self::Fountain,
        Self::StreetClock,
        Self::StreetTree,
    ];

    pub fn is_walkable(self) -> bool {
        !matches!(self, Self::DeepOcean | Self::Mountain | Self::Lava | Self::Abyss)
    }

    /// Dry land tile that characters can walk on without needing a boat.
    pub fn is_land_walkable(self) -> bool {
        self.is_walkable() && !self.is_water()
    }

    pub fn is_buildable(self) -> bool {
        matches!(self, Self::Plains | Self::Sand | Self::Farmland | Self::Clay)
    }

    pub fn is_flammable(self) -> bool {
        matches!(
            self,
            Self::Plains | Self::Forest | Self::Farmland | Self::TNT | Self::Netherrack
        )
    }

    pub fn is_water(self) -> bool {
        matches!(self, Self::DeepOcean | Self::ShallowWater)
    }

    pub fn is_blast_resistant(self) -> bool {
        matches!(self, Self::Obsidian | Self::DeepOcean | Self::Mountain)
    }

    pub fn initial_resource_charges(self) -> u8 {
        match self {
            Self::CoalOre | Self::IronOre | Self::Clay => 5,
            Self::RedstoneOre | Self::Obsidian => 4,
            Self::DiamondOre | Self::Glowstone => 3,
            Self::Forest | Self::Hills => 6,
            _ => 0,
        }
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
    Forge = 5,
    // Kingdom Rush Barracks Branch (Attack / Melee)
    Barracks = 6,
    HolyOrder = 14,
    BarbarianHall = 15,
    // Kingdom Rush Artillery Branch (Attack / AoE)
    CannonTower = 7,
    BigBertha = 18,
    TeslaTower = 19,
    // Kingdom Rush Mage Branch (Attack / Magic)
    WizardTower = 8,
    ArcaneWizard = 16,
    SorcererMage = 17,
    // Kingdom Rush Archer & Fortification Branch (Defense)
    Wall = 9,
    ArcherTower = 10,
    HealingShrine = 11,
    RangersHideout = 12,
    MusketeerGarrison = 13,
}

impl BuildingKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::TownHall => "Town Hall",
            Self::House => "House",
            Self::Watchtower => "Watchtower",
            Self::OreDeposit => "Gold Ore Deposit",
            Self::Forge => "Forge",
            Self::Barracks => "Barracks",
            Self::HolyOrder => "Holy Order",
            Self::BarbarianHall => "Barbarian Hall",
            Self::CannonTower => "Cannon Tower",
            Self::BigBertha => "500mm Big Bertha",
            Self::TeslaTower => "Tesla x104",
            Self::WizardTower => "Wizard Tower",
            Self::ArcaneWizard => "Arcane Wizard",
            Self::SorcererMage => "Sorcerer Mage",
            Self::Wall => "Stone Wall",
            Self::ArcherTower => "Archer Tower",
            Self::HealingShrine => "Healing Shrine",
            Self::RangersHideout => "Rangers Hideout",
            Self::MusketeerGarrison => "Musketeer Garrison",
        }
    }

    pub fn llm_key(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::TownHall => "TOWN_HALL",
            Self::House => "HOUSE",
            Self::Watchtower => "WATCHTOWER",
            Self::OreDeposit => "ORE_DEPOSIT",
            Self::Forge => "FORGE",
            Self::Barracks => "BARRACKS",
            Self::HolyOrder => "HOLY_ORDER",
            Self::BarbarianHall => "BARBARIAN_HALL",
            Self::CannonTower => "CANNON_TOWER",
            Self::BigBertha => "BIG_BERTHA",
            Self::TeslaTower => "TESLA_X104",
            Self::WizardTower => "WIZARD_TOWER",
            Self::ArcaneWizard => "ARCANE_WIZARD",
            Self::SorcererMage => "SORCERER_MAGE",
            Self::Wall => "STONE_WALL",
            Self::ArcherTower => "ARCHER_TOWER",
            Self::HealingShrine => "HEALING_SHRINE",
            Self::RangersHideout => "RANGERS_HIDEOUT",
            Self::MusketeerGarrison => "MUSKETEER_GARRISON",
        }
    }

    pub fn from_llm_key(raw: &str) -> Option<Self> {
        let norm = raw.trim().to_ascii_uppercase().replace([' ', '-'], "_");
        let candidates = [
            ("RANGERS_HIDEOUT", Self::RangersHideout),
            ("RANGER", Self::RangersHideout),
            ("MUSKETEER_GARRISON", Self::MusketeerGarrison),
            ("MUSKETEER", Self::MusketeerGarrison),
            ("HOLY_ORDER", Self::HolyOrder),
            ("PALADIN", Self::HolyOrder),
            ("BARBARIAN_HALL", Self::BarbarianHall),
            ("BARBARIAN", Self::BarbarianHall),
            ("ARCANE_WIZARD", Self::ArcaneWizard),
            ("ARCANE", Self::ArcaneWizard),
            ("SORCERER_MAGE", Self::SorcererMage),
            ("SORCERER", Self::SorcererMage),
            ("BIG_BERTHA", Self::BigBertha),
            ("BERTHA", Self::BigBertha),
            ("TESLA_X104", Self::TeslaTower),
            ("TESLA", Self::TeslaTower),
            ("ARCHER_TOWER", Self::ArcherTower),
            ("ARCHER", Self::ArcherTower),
            ("BARRACKS", Self::Barracks),
            ("WIZARD_TOWER", Self::WizardTower),
            ("WIZARD", Self::WizardTower),
            ("CANNON_TOWER", Self::CannonTower),
            ("CANNON", Self::CannonTower),
            ("STONE_WALL", Self::Wall),
            ("WALL", Self::Wall),
            ("HEALING_SHRINE", Self::HealingShrine),
            ("SHRINE", Self::HealingShrine),
            ("WATCHTOWER", Self::Watchtower),
            ("FORGE", Self::Forge),
            ("HOUSE", Self::House),
        ];
        for (pat, kind) in candidates {
            if norm.contains(pat) {
                return Some(kind);
            }
        }
        None
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::Barracks
            | Self::HolyOrder
            | Self::BarbarianHall
            | Self::CannonTower
            | Self::BigBertha
            | Self::TeslaTower
            | Self::WizardTower
            | Self::ArcaneWizard
            | Self::SorcererMage => "Attack",
            Self::Wall
            | Self::Watchtower
            | Self::ArcherTower
            | Self::HealingShrine
            | Self::RangersHideout
            | Self::MusketeerGarrison => "Defense",
            Self::TownHall | Self::House | Self::Forge | Self::OreDeposit => "Economy",
            Self::None => "",
        }
    }

    pub fn is_attack(self) -> bool {
        self.category() == "Attack"
    }

    pub fn is_defense(self) -> bool {
        self.category() == "Defense"
    }

    pub fn is_enterable(self) -> bool {
        matches!(self, Self::House | Self::TownHall)
    }

    pub fn is_large_building(self) -> bool {
        !matches!(self, Self::None | Self::Wall | Self::OreDeposit)
    }

    /// Closed exterior sprite dimensions in tile units (1 tile = 10 world units).
    #[inline]
    pub fn visual_tile_size(self) -> (f32, f32) {
        match self {
            Self::TownHall => (4.4, 4.4),
            Self::House => (3.8, 3.8),
            Self::None | Self::Wall | Self::OreDeposit => (1.0, 1.0),
            _ => (3.4, 3.7),
        }
    }

    /// Cutaway open interior dimensions in tile units for enterable buildings.
    #[inline]
    pub fn open_home_tile_size(self) -> (f32, f32) {
        match self {
            Self::TownHall => (4.6, 4.6),
            Self::House => (4.2, 4.2),
            _ => self.visual_tile_size(),
        }
    }

    /// Visual bounding box in tile coordinates `(x_min, x_max, y_min, y_max)` covering both
    /// closed exterior and open cutaway interior sprites (with a small outline margin).
    #[inline]
    pub fn visual_tile_bounds(self, gx: usize, gy: usize) -> Option<(f32, f32, f32, f32)> {
        if !self.is_large_building() {
            return None;
        }
        let (cw, ch) = self.visual_tile_size();
        let (ow, oh) = self.open_home_tile_size();
        let max_w = cw.max(ow);
        let max_h = ch.max(oh);
        let cx = gx as f32 + 0.5;
        let cy = gy as f32 + 0.5 - ch * 0.24;
        let pad = 0.15;
        Some((
            cx - max_w * 0.5 - pad,
            cx + max_w * 0.5 + pad,
            cy - max_h * 0.5 - pad,
            cy + max_h * 0.5 + pad,
        ))
    }

    /// Discrete tile footprint `(dx_min, dx_max, dy_min, dy_max)` locked when this building is built
    /// so no other building can ever be constructed overlapping its exterior, interior, or badge.
    #[inline]
    pub fn footprint_offsets(self) -> Option<(isize, isize, isize, isize)> {
        match self {
            Self::TownHall => Some((-2, 2, -4, 1)),
            b if b.is_large_building() => Some((-2, 2, -3, 1)),
            _ => None,
        }
    }

    pub fn prefers_border(self) -> bool {
        matches!(
            self,
            Self::Wall
                | Self::Watchtower
                | Self::ArcherTower
                | Self::RangersHideout
                | Self::MusketeerGarrison
                | Self::CannonTower
                | Self::BigBertha
                | Self::TeslaTower
                | Self::WizardTower
                | Self::ArcaneWizard
                | Self::SorcererMage
        )
    }

    pub fn max_hp(self) -> u8 {
        match self {
            Self::None | Self::OreDeposit => 0,
            Self::House => 80,
            Self::Watchtower => 110,
            Self::Forge => 120,
            Self::WizardTower => 130,
            Self::ArcherTower | Self::HealingShrine => 140,
            Self::Barracks | Self::CannonTower => 150,
            Self::ArcaneWizard | Self::SorcererMage => 160,
            Self::RangersHideout | Self::MusketeerGarrison => 165,
            Self::Wall => 180,
            Self::HolyOrder | Self::BarbarianHall => 185,
            Self::BigBertha | Self::TeslaTower => 190,
            Self::TownHall => 250,
        }
    }
}

/// 20 Minecraft-inspired items that civilians can craft, equip, and actively use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ItemKind {
    // Weapons (5)
    WoodenSword = 0,
    StoneSword = 1,
    IronSword = 2,
    DiamondSword = 3,
    Bow = 4,
    // Tools (4)
    WoodenPickaxe = 5,
    IronPickaxe = 6,
    DiamondPickaxe = 7,
    IronAxe = 8,
    // Armor & Offhand (4)
    LeatherArmor = 9,
    IronArmor = 10,
    DiamondArmor = 11,
    Shield = 12,
    // Utility Gear (3)
    Torch = 13,
    WaterBucket = 14,
    Compass = 15,
    // Consumables & Active Relics (4)
    Bread = 16,
    GoldenApple = 17,
    HealingPotion = 18,
    EnderPearl = 19,
}

impl ItemKind {
    pub const ALL: [ItemKind; 20] = [
        Self::WoodenSword,
        Self::StoneSword,
        Self::IronSword,
        Self::DiamondSword,
        Self::Bow,
        Self::WoodenPickaxe,
        Self::IronPickaxe,
        Self::DiamondPickaxe,
        Self::IronAxe,
        Self::LeatherArmor,
        Self::IronArmor,
        Self::DiamondArmor,
        Self::Shield,
        Self::Torch,
        Self::WaterBucket,
        Self::Compass,
        Self::Bread,
        Self::GoldenApple,
        Self::HealingPotion,
        Self::EnderPearl,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::WoodenSword => "Wooden Sword",
            Self::StoneSword => "Stone Sword",
            Self::IronSword => "Iron Sword",
            Self::DiamondSword => "Diamond Sword",
            Self::Bow => "Bow",
            Self::WoodenPickaxe => "Wooden Pickaxe",
            Self::IronPickaxe => "Iron Pickaxe",
            Self::DiamondPickaxe => "Diamond Pickaxe",
            Self::IronAxe => "Iron Axe",
            Self::LeatherArmor => "Leather Armor",
            Self::IronArmor => "Iron Armor",
            Self::DiamondArmor => "Diamond Armor",
            Self::Shield => "Shield",
            Self::Torch => "Torch",
            Self::WaterBucket => "Water Bucket",
            Self::Compass => "Compass",
            Self::Bread => "Bread",
            Self::GoldenApple => "Golden Apple",
            Self::HealingPotion => "Healing Potion",
            Self::EnderPearl => "Ender Pearl",
        }
    }

    pub fn tier(self) -> u8 {
        match self {
            Self::WoodenSword | Self::WoodenPickaxe | Self::LeatherArmor | Self::Torch | Self::Bread => 1,
            Self::StoneSword | Self::IronAxe | Self::WaterBucket | Self::HealingPotion => 2,
            Self::IronSword | Self::Bow | Self::IronPickaxe | Self::IronArmor | Self::Shield | Self::Compass | Self::EnderPearl => 3,
            Self::DiamondSword | Self::DiamondPickaxe | Self::DiamondArmor | Self::GoldenApple => 4,
        }
    }

    pub fn attack_bonus(self) -> f32 {
        match self {
            Self::WoodenSword => 4.0,
            Self::StoneSword => 8.0,
            Self::Bow => 11.0,
            Self::IronSword => 14.0,
            Self::DiamondSword => 24.0,
            Self::IronAxe => 6.0,
            _ => 0.0,
        }
    }

    pub fn defense_reduction(self) -> f32 {
        match self {
            Self::LeatherArmor => 0.15,
            Self::IronArmor => 0.32,
            Self::DiamondArmor => 0.50,
            _ => 0.0,
        }
    }

    pub fn mining_multiplier(self) -> f32 {
        match self {
            Self::WoodenPickaxe => 1.5,
            Self::IronPickaxe => 2.2,
            Self::DiamondPickaxe => 3.2,
            _ => 1.0,
        }
    }

    pub fn wood_multiplier(self) -> f32 {
        match self {
            Self::IronAxe => 2.5,
            Self::DiamondPickaxe => 1.3,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Inventory {
    pub weapon: Option<ItemKind>,
    pub tool: Option<ItemKind>,
    pub armor: Option<ItemKind>,
    pub offhand: Option<ItemKind>,
    pub utility: Option<ItemKind>,
    pub consumable: Option<ItemKind>,
}

impl Inventory {
    pub fn equip(&mut self, item: ItemKind) -> bool {
        let slot = match item {
            ItemKind::WoodenSword
            | ItemKind::StoneSword
            | ItemKind::IronSword
            | ItemKind::DiamondSword
            | ItemKind::Bow => &mut self.weapon,
            ItemKind::WoodenPickaxe
            | ItemKind::IronPickaxe
            | ItemKind::DiamondPickaxe
            | ItemKind::IronAxe => &mut self.tool,
            ItemKind::LeatherArmor | ItemKind::IronArmor | ItemKind::DiamondArmor => {
                &mut self.armor
            }
            ItemKind::Shield => &mut self.offhand,
            ItemKind::Torch | ItemKind::WaterBucket | ItemKind::Compass => &mut self.utility,
            ItemKind::Bread
            | ItemKind::GoldenApple
            | ItemKind::HealingPotion
            | ItemKind::EnderPearl => &mut self.consumable,
        };

        let should_equip = match *slot {
            None => true,
            Some(existing) => item.tier() > existing.tier(),
        };
        if should_equip {
            *slot = Some(item);
            true
        } else {
            false
        }
    }

    pub fn item_count(&self) -> usize {
        [
            self.weapon,
            self.tool,
            self.armor,
            self.offhand,
            self.utility,
            self.consumable,
        ]
        .iter()
        .filter(|s| s.is_some())
        .count()
    }

    pub fn pickaxe_tier(&self) -> u8 {
        match self.tool {
            Some(ItemKind::WoodenPickaxe) => 1,
            Some(ItemKind::IronPickaxe) => 2,
            Some(ItemKind::DiamondPickaxe) => 3,
            _ => 0,
        }
    }

    pub fn has_bow(&self) -> bool {
        self.weapon == Some(ItemKind::Bow)
    }

    pub fn has_shield(&self) -> bool {
        self.offhand == Some(ItemKind::Shield)
    }

    pub fn has_torch(&self) -> bool {
        self.utility == Some(ItemKind::Torch)
    }

    pub fn has_water_bucket(&self) -> bool {
        self.utility == Some(ItemKind::WaterBucket)
    }

    pub fn has_compass(&self) -> bool {
        self.utility == Some(ItemKind::Compass)
    }

    pub fn has_fire_resist(&self) -> bool {
        self.armor == Some(ItemKind::DiamondArmor)
    }

    pub fn has_diamond_gear(&self) -> bool {
        matches!(self.weapon, Some(ItemKind::DiamondSword))
            || matches!(self.tool, Some(ItemKind::DiamondPickaxe))
            || matches!(self.armor, Some(ItemKind::DiamondArmor))
    }

    pub fn has_iron_gear(&self) -> bool {
        matches!(self.weapon, Some(ItemKind::IronSword))
            || matches!(self.tool, Some(ItemKind::IronPickaxe | ItemKind::IronAxe))
            || matches!(self.armor, Some(ItemKind::IronArmor))
    }

    pub fn summary(&self) -> String {
        let items: Vec<&'static str> = [
            self.weapon,
            self.tool,
            self.armor,
            self.offhand,
            self.utility,
            self.consumable,
        ]
        .into_iter()
        .flatten()
        .map(ItemKind::name)
        .collect();
        if items.is_empty() {
            "None".to_string()
        } else {
            items.join(", ")
        }
    }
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

/// Item rarity tiers with server-authoritative drop probabilities and aura colors:
/// - Common: Blue (`#409cff`) — 50%
/// - Uncommon: Green (`#38da72`) — 39%
/// - Epic: Purple (`#ba55ff`) — 10%
/// - Legendary: Bright Yellow (`#ffe830`) — 1%
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItemRarity {
    #[default]
    Common,
    Uncommon,
    Epic,
    Legendary,
}

impl ItemRarity {
    pub fn roll(rng: &mut crate::rng::Rng) -> Self {
        match rng.range_usize(100) {
            0..50 => Self::Common,
            50..89 => Self::Uncommon,
            89..99 => Self::Epic,
            _ => Self::Legendary,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Epic => "Epic",
            Self::Legendary => "Legendary",
        }
    }

    pub fn from_str_loose(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "common" => Some(Self::Common),
            "uncommon" => Some(Self::Uncommon),
            "epic" => Some(Self::Epic),
            "legendary" => Some(Self::Legendary),
            _ => None,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            Self::Common => 0,
            Self::Uncommon => 1,
            Self::Epic => 2,
            Self::Legendary => 3,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Uncommon,
            2 => Self::Epic,
            3 => Self::Legendary,
            _ => Self::Common,
        }
    }

    pub fn aura_rgb(self) -> [u8; 3] {
        match self {
            Self::Common => [64, 156, 255],
            Self::Uncommon => [56, 218, 114],
            Self::Epic => [186, 85, 255],
            Self::Legendary => [255, 232, 48],
        }
    }

    pub fn aura_hex(self) -> &'static str {
        match self {
            Self::Common => "#409cff",
            Self::Uncommon => "#38da72",
            Self::Epic => "#ba55ff",
            Self::Legendary => "#ffe830",
        }
    }
}

/// Returns true if an item is considered a weapon by category, hold style, or name keywords.
pub fn is_weapon_item(category: &str, hold_style: &str, name: &str) -> bool {
    if category.trim().eq_ignore_ascii_case("weapon")
        || hold_style.trim().eq_ignore_ascii_case("sword")
    {
        return true;
    }
    const WEAPON_WORDS: &[&str] = &[
        "sword",
        "blade",
        "dagger",
        "knife",
        "axe",
        "katana",
        "spear",
        "lance",
        "mace",
        "bow",
        "crossbow",
        "gun",
        "rifle",
        "pistol",
        "revolver",
        "shotgun",
        "staff",
        "wand",
        "halberd",
        "scythe",
        "greatsword",
        "claymore",
        "sabre",
        "saber",
        "rapier",
        "flail",
        "blaster",
        "warhammer",
        "morningstar",
        "cutlass",
    ];
    let lower = name.to_ascii_lowercase();
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .any(|w| WEAPON_WORDS.contains(&w))
}

/// Strips a single leading rarity prefix (`"common "`, `"uncommon "`, `"epic "`, `"legendary "`), case-insensitively.
pub fn strip_rarity_prefix(name: &str) -> &str {
    let trimmed = name.trim();
    let lower = trimmed.to_ascii_lowercase();
    for prefix in ["legendary ", "uncommon ", "common ", "epic "] {
        if lower.starts_with(prefix) && trimmed.is_char_boundary(prefix.len()) {
            return trimmed[prefix.len()..].trim();
        }
    }
    trimmed
}

/// Formats an item name with its rarity prefix when it is a weapon (never double-prefixing).
pub fn format_item_name_with_rarity(
    name: &str,
    category: &str,
    hold_style: &str,
    rarity: ItemRarity,
) -> String {
    let trimmed = name.trim();
    if is_weapon_item(category, hold_style, trimmed) {
        let stripped = strip_rarity_prefix(trimmed);
        let base_src = if stripped.is_empty() { trimmed } else { stripped };
        let base: String = base_src.chars().take(32).collect();
        format!("{} {}", rarity.label(), base)
    } else {
        trimmed.chars().take(32).collect()
    }
}

/// Matches a stored item name against a query either exactly or after stripping a single leading rarity prefix.
pub fn item_name_matches(stored: &str, query: &str) -> bool {
    let s = stored.trim();
    let q = query.trim();
    if s.eq_ignore_ascii_case(q) {
        return true;
    }
    strip_rarity_prefix(s).eq_ignore_ascii_case(strip_rarity_prefix(q))
}

#[derive(Debug, Clone, PartialEq)]
pub struct CustomItem {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub description: String,
    pub qty: u16,
    pub art: String,
    /// Strict hand-hold pose: "sword" | "tool" | "torch" | "mascot" | "shield" | "wear_hat"
    pub hold_style: String,
    /// Optional 1..=3 extra keyframes (same WxH as `art`) for living/energetic items (cats, fire sticks)
    pub anim_frames: Vec<String>,
    /// Keyframe playback rate (0 = static, 1..=8 FPS)
    pub anim_fps: u8,
    /// Procedural 60 FPS motion: "none" | "bob" | "flicker" | "sway" | "hop" | "spin"
    pub anim_motion: String,
    /// Server-rolled rarity tier controlling item aura color and weapon name prefix
    pub rarity: ItemRarity,
    /// Backend-only 4 secret core weapon abilities (empty for non-weapons; never serialized to frontend)
    pub abilities: Vec<crate::combat::WeaponAbility>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomStructure {
    pub id: u32,
    pub name: String,
    pub creator: String,
    pub x: usize,
    pub y: usize,
    pub footprint: u8,
    pub art: String,
    /// Optional 1..=3 extra keyframes (same WxH as `art`)
    pub anim_frames: Vec<String>,
    /// Keyframe playback rate (0 = static, 1..=8 FPS)
    pub anim_fps: u8,
    /// Procedural 60 FPS motion: "none" | "bob" | "flicker" | "sway" | "hop" | "spin"
    pub anim_motion: String,
    /// Optional cutaway interior pixel-art expression (empty = non-enterable prop/pet; non-empty = clickable enterable house!)
    pub interior_art: String,
}

impl CustomStructure {
    /// Is this one of the town's buildings, or the logging town's, the deserted town's, the casino town's, the ski
    /// resort's, the summer camp's or the lighthouse keeper's? Those have big rooms drawn by
    /// `village_interiors`; everyone else's show their own `interior_art`.
    pub fn has_detailed_rooms(&self) -> bool {
        self.creator.eq_ignore_ascii_case("Village")
            || self.creator == crate::village::logging_town::COMPANY
            || self.creator == crate::village::ghost_town::TOWNSFOLK
            || self.creator == crate::village::casino_town::OWNER
            || self.creator == crate::village::ski_resort::COMPANY
            || self.creator == crate::village::summer_camp::CAMP_NAME
            || self.creator == crate::village::coast::KEEPERS
            || crate::village::land::plan_of(self).is_some()
    }

    /// What its big rooms go by: its name, or the plan it was built to if it's a house on
    /// somebody's own land (those are called whatever their owners like).
    pub fn rooms(&self) -> &str {
        crate::village::land::plan_of(self).map_or(&self.name, |p| p.name)
    }
}

pub const MAX_WORLD_ITEMS: usize = 256;

/// An item dropped/placed outdoors on the map OR placed inside an enterable house's cutaway room.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldItem {
    pub id: u32,
    pub item: CustomItem,
    /// World tile X (or host house tile X when `inside_home` is Some)
    pub x: f32,
    pub y: f32,
    /// None = outdoors on the map; Some((hx, hy, room_x, room_y)) = placed inside house at (hx, hy)
    pub inside_home: Option<(usize, usize, f32, f32)>,
}

pub const MAX_CHAT_MESSAGES: usize = 100;

/// Authoritative, persisted world chat message sent by an AI agent character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub id: u32,
    pub speaker_id: u32,
    pub speaker_name: String,
    /// Empty string = world broadcast; non-empty = directed at another character
    pub target_name: String,
    pub text: String,
    pub clock_hhmm: String,
    /// World tick when sent (used deterministically to drive floating speech bubble expiry across reloads)
    pub created_tick: u64,
}

pub const MAX_WORLD_FX: usize = 24;
pub const MAX_INTERACTIONS: usize = 30;

/// Ephemeral on-the-spot pixel-art VFX animation spawned during an agent interaction
/// (e.g. high-five spark burst, clinking coffee mugs, floating hearts, sword clash, or tossed orb).
/// Automatically despawns after `remaining_ticks` reaches 0.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldFx {
    pub id: u32,
    pub actor_id: u32,
    pub target_id: Option<u32>,
    pub x: f32,
    pub y: f32,
    pub to_x: f32,
    pub to_y: f32,
    /// Present when the interaction happened inside an enterable house
    pub inside_home: Option<(usize, usize)>,
    /// "between" | "above_me" | "above_target" | "throw_to_target" | "on_me" | "on_target"
    pub placement: String,
    /// "none" | "burst" | "float_up" | "bob" | "flicker" | "sway" | "spin"
    pub motion: String,
    pub art: String,
    pub anim_frames: Vec<String>,
    pub anim_fps: u8,
    pub total_ticks: u16,
    pub remaining_ticks: u16,
}

/// Persisted social interaction log entry so nearby AI agents can see who interacted with them and respond freely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractionEvent {
    pub id: u32,
    pub created_tick: u64,
    pub from_name: String,
    pub to_name: String,
    pub action: String,
    pub text: String,
    pub gave_item: String,
}

/// Unified 2-state spatial cell used on BOTH the World Plane (outdoors)
/// and every House Interior Plane (indoors).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    /// Walkable & buildable open space (grass/sand outdoors, floor/mat/doorway indoors).
    Ground,
    /// Solid space — nothing can be built on top and characters cannot walk through.
    Occupied,
}

/// 2D Grid of `Ground` vs `Occupied` cells representing either the World Plane or a House Interior Plane.
#[derive(Debug, Clone)]
pub struct PlaneGrid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<CellState>,
}

impl PlaneGrid {
    #[inline]
    pub fn cell(&self, x: usize, y: usize) -> CellState {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x]
        } else {
            CellState::Occupied
        }
    }

    #[inline]
    pub fn is_ground(&self, x: usize, y: usize) -> bool {
        self.cell(x, y) == CellState::Ground
    }

    /// Returns the nearest `Ground` cell `(gx, gy)` to `(x, y)` using expanding Chebyshev rings.
    pub fn nearest_ground(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let cx = x.min(self.width.saturating_sub(1));
        let cy = y.min(self.height.saturating_sub(1));
        if self.is_ground(cx, cy) {
            return Some((cx, cy));
        }
        let max_r = self.width.max(self.height) as isize;
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx >= 0
                        && ny >= 0
                        && (nx as usize) < self.width
                        && (ny as usize) < self.height
                        && self.is_ground(nx as usize, ny as usize)
                    {
                        return Some((nx as usize, ny as usize));
                    }
                }
            }
        }
        None
    }

    /// Checks whether normalized room coords `(rx, ry)` in `0.0..=1.0` land on a `Ground` cell.
    pub fn is_ground_norm(&self, rx: f32, ry: f32) -> bool {
        if self.width == 0 || self.height == 0 {
            return true;
        }
        let gx = ((rx.clamp(0.0, 0.999)) * self.width as f32) as usize;
        let gy = ((ry.clamp(0.0, 0.999)) * self.height as f32) as usize;
        self.is_ground(gx, gy)
    }

    /// Snaps normalized room coords `(rx, ry)` to the nearest `Ground` cell center.
    pub fn nearest_ground_norm(&self, rx: f32, ry: f32) -> (f32, f32) {
        if self.width == 0 || self.height == 0 {
            return (rx.clamp(0.15, 0.85), ry.clamp(0.15, 0.85));
        }
        let gx = ((rx.clamp(0.0, 0.999)) * self.width as f32) as usize;
        let gy = ((ry.clamp(0.0, 0.999)) * self.height as f32) as usize;
        let (x_lo, x_hi, y_lo, y_hi) = if self.width >= 60 {
            (0.03, 0.97, 0.05, 0.96)
        } else {
            (0.14, 0.86, 0.16, 0.86)
        };
        if let Some((nx, ny)) = self.nearest_ground(gx, gy) {
            (
                ((nx as f32 + 0.5) / self.width as f32).clamp(x_lo, x_hi),
                ((ny as f32 + 0.5) / self.height as f32).clamp(y_lo, y_hi),
            )
        } else {
            (0.50, 0.65)
        }
    }

    /// The open floor nearest to normalized `(rx, ry)` that can be walked to from the front door,
    /// as the middle of its cell.
    pub fn nearest_walkable_norm(&self, rx: f32, ry: f32) -> Option<(f32, f32)> {
        let (w, h) = (self.width, self.height);
        if w == 0 || h == 0 {
            return None;
        }
        let door = self.nearest_ground(w / 2, h * 9 / 10)?;
        let mut open = vec![false; w * h];
        open[door.1 * w + door.0] = true;
        let mut queue = std::collections::VecDeque::from([door]);
        let (px, py) = (rx * w as f32, ry * h as f32);
        let mut best: Option<(f32, usize, usize)> = None;
        while let Some((x, y)) = queue.pop_front() {
            let d = (x as f32 + 0.5 - px).powi(2) + (y as f32 + 0.5 - py).powi(2);
            if best.map_or(true, |b| d < b.0) {
                best = Some((d, x, y));
            }
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if self.is_ground(nx, ny) && !open[ny * w + nx] {
                    open[ny * w + nx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        best.map(|(_, x, y)| ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32))
    }

    /// Reverse BFS on `self.width x self.height` returning the best 4-connected `Ground`
    /// neighbor of `(sx, sy)` moving toward `(tx, ty)` (routes cleanly through doorways!).
    pub fn next_step_toward(
        &self,
        sx: usize,
        sy: usize,
        tx: usize,
        ty: usize,
    ) -> Option<(usize, usize)> {
        let w = self.width;
        let h = self.height;
        if w == 0 || h == 0 || sx >= w || sy >= h || tx >= w || ty >= h {
            return None;
        }
        if (sx, sy) == (tx, ty) {
            return Some((tx, ty));
        }
        let goal = if self.is_ground(tx, ty) {
            (tx, ty)
        } else {
            self.nearest_ground(tx, ty)?
        };
        if (sx, sy) == goal {
            return Some(goal);
        }
        let start_idx = sy * w + sx;
        let goal_idx = goal.1 * w + goal.0;
        let mut dist = vec![u32::MAX; w * h];
        let mut queue = std::collections::VecDeque::new();
        dist[goal_idx] = 0;
        queue.push_back(goal);
        while let Some((cx, cy)) = queue.pop_front() {
            let cidx = cy * w + cx;
            if cidx == start_idx {
                break;
            }
            let nd = dist[cidx] + 1;
            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                    continue;
                }
                let (ux, uy) = (nx as usize, ny as usize);
                let nidx = uy * w + ux;
                if dist[nidx] == u32::MAX && (self.cells[nidx] == CellState::Ground || nidx == start_idx) {
                    dist[nidx] = nd;
                    queue.push_back((ux, uy));
                }
            }
        }
        let mut best: Option<(usize, usize, u32)> = None;
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nx = sx as isize + dx;
            let ny = sy as isize + dy;
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let (ux, uy) = (nx as usize, ny as usize);
            let d = dist[uy * w + ux];
            if d < u32::MAX && self.cells[uy * w + ux] == CellState::Ground {
                if best.map(|b| d < b.2).unwrap_or(true) {
                    best = Some((ux, uy, d));
                }
            }
        }
        best.map(|(x, y, _)| (x, y))
    }
}

/// Exact inclusive World-Plane tile rectangle `(x0, y0, x1, y1)` marked `Occupied` by a custom structure
/// anchored at `(x, y)` with `footprint` in `1..=4`.
/// Guarantees strictly zero visual overlap between any two structures (`2x2`, `4x4`, `6x6`, `8x8` tiles).
#[inline]
pub fn custom_structure_tile_rect(
    x: usize,
    y: usize,
    footprint: u8,
) -> Option<(usize, usize, usize, usize)> {
    let fp = footprint.clamp(1, 4) as isize;
    let x0 = x as isize - fp;
    let x1 = x as isize + fp - 1;
    let y0 = y as isize - (2 * fp - 1);
    let y1 = y as isize;
    if x0 < 2 || y0 < 2 || x1 >= (WORLD_W as isize - 2) || y1 >= (WORLD_H as isize - 2) {
        return None;
    }
    Some((x0 as usize, y0 as usize, x1 as usize, y1 as usize))
}

/// Active procedural emote/pose/interaction animation on a character
/// (dance, jump, yoga, wave, spin, high_five, hug, bow, toast, spar, cheer, or custom).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitAnim {
    pub name: String,
    /// "dance" | "jump" | "yoga" | "wave" | "spin" | "high_five" | "hug" | "bow" | "toast" | "spar" | "cheer" | "custom"
    pub style: String,
    /// Cycle speed 1..=10
    pub speed: u8,
    /// Vertical hop/lift amplitude in world px (0..=12)
    pub amp_y: u8,
    /// Max tilt/sway angle in degrees (0..=45)
    pub tilt_deg: u8,
    /// Squash & stretch percentage (0..=30)
    pub squash: u8,
    /// Forward horizontal lunge/lean toward facing/target in world px (0..=12)
    pub lunge_x: u8,
    /// Optional partner unit ID to face & lunge toward during paired interactions
    pub target_unit_id: Option<u32>,
    /// Remaining simulation ticks (u16::MAX = loop until STOP)
    pub remaining_ticks: u16,
}

impl UnitAnim {
    #[allow(clippy::too_many_arguments)]
    pub fn from_params(
        style_raw: &str,
        name_opt: Option<&str>,
        speed_opt: Option<u8>,
        amp_y_opt: Option<u8>,
        tilt_opt: Option<u8>,
        squash_opt: Option<u8>,
        duration_secs: Option<u16>,
        loop_forever: bool,
    ) -> Result<Option<Self>, String> {
        let style = style_raw.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        if style.is_empty() || style == "stop" || style == "none" || style == "idle" {
            return Ok(None);
        }
        // (speed, amp_y, tilt_deg, squash, lunge_x)
        let (def_speed, def_amp, def_tilt, def_squash, def_lunge) = match style.as_str() {
            "dance" => (6u8, 3u8, 16u8, 14u8, 0u8),
            "jump" => (5, 9, 6, 20, 0),
            "yoga" => (2, 4, 8, 6, 0),
            "wave" => (7, 2, 22, 8, 0),
            "spin" => (6, 3, 45, 10, 0),
            "high_five" => (7, 6, 15, 16, 5),
            "hug" => (3, 2, 10, 12, 6),
            "bow" => (3, 0, 28, 6, 3),
            "toast" => (5, 3, 14, 8, 4),
            "spar" => (9, 4, 24, 14, 8),
            "cheer" => (8, 7, 14, 18, 1),
            "custom" => (4, 4, 12, 10, 0),
            other => {
                return Err(format!(
                    "Invalid character animation style '{}'. Allowed: dance, jump, yoga, wave, spin, high_five, hug, bow, toast, spar, cheer, custom, stop",
                    other
                ));
            }
        };
        let speed = speed_opt.unwrap_or(def_speed);
        let amp_y = amp_y_opt.unwrap_or(def_amp);
        let tilt_deg = tilt_opt.unwrap_or(def_tilt);
        let squash = squash_opt.unwrap_or(def_squash);
        if !(1..=10).contains(&speed) {
            return Err(format!("Animation speed {} out of range 1..=10", speed));
        }
        if amp_y > 12 {
            return Err(format!("Animation amp_y {} out of range 0..=12", amp_y));
        }
        if tilt_deg > 45 {
            return Err(format!("Animation tilt_deg {} out of range 0..=45", tilt_deg));
        }
        if squash > 30 {
            return Err(format!("Animation squash {} out of range 0..=30", squash));
        }
        let remaining_ticks = if loop_forever {
            u16::MAX
        } else {
            let secs = duration_secs.unwrap_or(10).clamp(1, 120);
            secs.saturating_mul(20) // 20 ticks/sec at 1x
        };
        let clean_name: String = name_opt
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&style)
            .chars()
            .take(28)
            .collect();
        Ok(Some(Self {
            name: clean_name,
            style,
            speed,
            amp_y,
            tilt_deg,
            squash,
            lunge_x: def_lunge,
            target_unit_id: None,
            remaining_ticks,
        }))
    }

    pub fn with_lunge(
        mut self,
        lunge_x_opt: Option<u8>,
        target_unit_id: Option<u32>,
    ) -> Result<Self, String> {
        if let Some(lx) = lunge_x_opt {
            if lx > 12 {
                return Err(format!("Animation lunge_x {} out of range 0..=12", lx));
            }
            self.lunge_x = lx;
        }
        self.target_unit_id = target_unit_id;
        Ok(self)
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
    pub inventory: Inventory,
    pub action_cooldown: u16,
    pub attack_flash: u8,
    pub stuck_ticks: u8,
    pub detour_ticks: u8,
    /// Remaining ticks of an explicit ChopWood command; trees are NEVER chopped unless chop_ticks > 0.
    pub chop_ticks: u16,
    pub inside_home: Option<(usize, usize)>,
    pub home_room_x: f32,
    pub home_room_y: f32,
    pub home_target_x: f32,
    pub home_target_y: f32,
    pub home_timer: u16,
    pub home_activity: &'static str,
    pub wood: u8,
    pub stone: u8,
    pub has_boat: bool,
    pub hold_ticks: u16,
    pub chill_mode: bool,
    pub agent_controlled: bool,
    /// Somebody's own character: they go where they've decided to and nowhere else, and get about at
    /// `village::travel::PACE`, on foot or by car.
    pub own_mind: bool,
    /// Whose they are, for somebody's own character: their tag (`village::auction::tag`), which is
    /// what land and houses go by.
    pub who: String,
    pub custom_items: Vec<CustomItem>,
    pub held_item_id: Option<u32>,
    /// What they have on out of `custom_items` (ids, 0 for nothing): on the body, on the head, and
    /// the shield on their other arm (`village::gun_shop`).
    pub worn: [u32; 3],
    /// Which of Dave's cars are theirs, a bit for each, and the one they've got out (its place in
    /// the stock and one more, 0 for none): the rest are kept at the dealership (`village::car_lot`).
    pub cars: u16,
    pub driving: u8,
    /// The pets they've had off Critter Kit, and the one that's out with them (its place in the list and
    /// one more, 0 for none): the rest are at home, or at the shop (`village::pets`).
    pub pets: Vec<crate::village::pets::Pet>,
    pub pet_out: u8,
    pub active_anim: Option<UnitAnim>,
    /// Current facial expression / mood: "happy" | "excited" | "chill" | "love" | "proud" | "sleepy" | "focused" | "surprised" | "sad" | "angry"
    pub emotion: String,
    /// Optional AI-ported custom character avatar pixel-art math expression (e.g. Muse avatar, mascot, or persona sprite)
    pub avatar_art: Option<String>,
    /// Optional extra avatar frames (`0..=3`): walk cycle when `avatar_fps == 0`, or continuous animation when `avatar_fps in 1..=8`
    pub avatar_frames: Vec<String>,
    /// 0 = walk-cycle frames; 1..=8 = continuous FPS animation
    pub avatar_fps: u8,
    /// The Loggers Bar stool they're on, or walking to (`village::bar`).
    pub seat: Option<u16>,
    /// Drinks in them, and when the count last changed (Unix seconds).
    pub drinks: u8,
    pub drink_at: i64,
    /// Passed out until then (Unix seconds); 0 if they aren't.
    pub out_until: i64,
    /// The last thing they drank: its place on the menu plus one, 0 for nothing lately.
    pub last_drink: u8,
    /// The cigarette they lit last burns until then (Unix seconds); 0 for none (`village::smokes`).
    pub smoke_until: i64,
    /// What they're playing, and on what (`village::music`).
    pub playing: Option<crate::village::music::Playing>,
    /// Which of the townspeople they've met, and what they've found out about them.
    pub journal: Vec<crate::village::journal::Known>,
    /// Where they're off to indoors and how long they'll stay, if they get about by themselves
    /// (`village::wander`). Not saved.
    pub stroll: crate::village::wander::Stroll,
}

const HOME_SPOTS: [(f32, f32, &str); 5] = [
    (0.50, 0.28, "Warming up by the fireplace"),
    (0.22, 0.36, "Resting on the cozy bed"),
    (0.78, 0.32, "Reading ancient history books"),
    (0.52, 0.56, "Smelling butterscotch pie"),
    (0.22, 0.68, "Peeking out the window"),
];

impl Unit {
    /// Passed out drunk (`village::bar`) or out of health (`village::health`): they don't move or do
    /// anything until they come round.
    pub fn is_out(&self) -> bool {
        self.out_until != 0 || self.is_down()
    }

    pub fn age_years(&self) -> u32 {
        16 + self.age_ticks / (TICKS_PER_YEAR as u32)
    }

    /// Characters without a boat can only walk on dry land. With a boat they can also sail across water.
    pub fn can_traverse(&self, tile: TileKind) -> bool {
        if self.has_boat {
            tile.is_walkable() || tile.is_water()
        } else {
            tile.is_land_walkable()
        }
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
        if self.inventory.has_compass() {
            sp *= 1.20;
        }
        if self.chill_mode {
            sp *= 0.65;
        }
        sp
    }

    pub fn attack_damage(&self, tech_level: u32) -> f32 {
        let weapon_bonus = self.inventory.weapon.map(ItemKind::attack_bonus).unwrap_or(0.0);
        let tool_bonus = self.inventory.tool.map(ItemKind::attack_bonus).unwrap_or(0.0);
        let mut dmg = self.race.base_atk() + (tech_level as f32) * 3.0 + weapon_bonus + tool_bonus
            + crate::village::gun_shop::attack_of(self);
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

    pub fn attack_range(&self) -> f32 {
        let held = crate::village::gun_shop::range_of(self);
        if self.inventory.has_bow() {
            held.max(7.5)
        } else {
            held.max(2.4)
        }
    }

    pub fn damage_multiplier(&self) -> f32 {
        let reduction = self
            .inventory
            .armor
            .map(ItemKind::defense_reduction)
            .unwrap_or(0.0)
            + crate::village::gun_shop::guard_of(self);
        (1.0 - reduction).max(0.25)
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
        if self.inventory.has_torch() {
            rate *= 1.25;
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
    pub coal: f32,
    pub iron: f32,
    pub diamond: f32,
    pub redstone: f32,
    pub obsidian: f32,
    pub clay: f32,
    pub glowstone: f32,
    pub items_crafted: u32,
    pub tech_level: u32,
    pub tech_xp: f32,
    pub at_war_with: Vec<u32>,
    pub planned_building: Option<BuildingKind>,
    pub build_plan_reason: String,
    pub build_decision_age: u16,
    pub expansion_budget: f32,
    pub alive: bool,
}

impl Kingdom {
    pub fn is_at_war_with(&self, other: u32) -> bool {
        self.at_war_with.contains(&other)
    }
}

#[derive(Debug, Clone)]
pub struct VictoryInfo {
    pub kingdom_id: u32,
    pub kingdom_name: String,
    pub race: Race,
    pub year: u64,
    pub map_percent: f32,
    pub population: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragonScale {
    Crimson,
    Obsidian,
    Gold,
}

impl DragonScale {
    pub fn name(self) -> &'static str {
        match self {
            Self::Crimson => "Crimson",
            Self::Obsidian => "Obsidian",
            Self::Gold => "Gold",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragonState {
    Soaring,
    Swooping,
    BreathingFire,
    Sleeping,
}

impl DragonState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Soaring => "Soaring",
            Self::Swooping => "Swooping",
            Self::BreathingFire => "Breathing Fire",
            Self::Sleeping => "Sleeping",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Dragon {
    pub id: u32,
    pub name: String,
    pub scale: DragonScale,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub altitude: f32, // 0.0 = landed/sleeping, 1.0 = high soaring
    pub target_x: f32,
    pub target_y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub kills: u32,
    pub age_ticks: u32,
    pub state: DragonState,
    pub state_timer: u16,
    pub breath_cooldown: u16,
    pub hurt_flash: u8,
}

impl Dragon {
    pub fn age_years(&self) -> u32 {
        1 + self.age_ticks / (TICKS_PER_YEAR as u32)
    }

    pub fn visual_y(&self) -> f32 {
        self.y - self.altitude * 1.5
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackAnimKind {
    SwordSlash,
    Arrow,
    SniperTracer,
    Cannonball,
    ArcaneBeam,
    ChainLightning,
    ThrowingAxe,
    DragonFire,
}

#[derive(Debug, Clone)]
pub struct AttackAnim {
    pub from_x: f32,
    pub from_y: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub age: f32,
    pub duration: f32,
    pub color: [u8; 3],
    pub kind: AttackAnimKind,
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

/// Request sent to the local LLM so a civilian can choose what building their community needs next.
#[derive(Debug, Clone)]
pub struct BuildDecisionRequest {
    pub kingdom_id: u32,
    pub kingdom_name: String,
    pub race: Race,
    pub builder_id: u32,
    pub builder_name: String,
    pub pop: usize,
    pub at_war: bool,
    pub tech_level: u32,
    pub wood: u32,
    pub stone: u32,
    pub iron: u32,
    pub gold: u32,
    pub diamond: u32,
    pub redstone: u32,
    pub glowstone: u32,
    pub atk_buildings: usize,
    pub def_buildings: usize,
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
    // Minecraft Elements (10 elements + Supply Crate)
    CoalOre,
    IronOre,
    DiamondOre,
    RedstoneOre,
    Obsidian,
    TNT,
    Ice,
    Clay,
    Netherrack,
    Glowstone,
    SupplyCrate,
    // Civilizations & traits
    BlessGenius,
    CurseIdiot,
    SpiteWar,
    // Nature & disasters
    Rain,
    Fire,
    Lightning,
    Meteor,
    SpawnDragon,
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
            Self::OreDeposit => "Gold Ore",
            Self::CoalOre => "Coal Ore",
            Self::IronOre => "Iron Ore",
            Self::DiamondOre => "Diamond",
            Self::RedstoneOre => "Redstone",
            Self::Obsidian => "Obsidian",
            Self::TNT => "TNT",
            Self::Ice => "Ice",
            Self::Clay => "Clay",
            Self::Netherrack => "Netherrack",
            Self::Glowstone => "Glowstone",
            Self::SupplyCrate => "Item Chest",
            Self::BlessGenius => "Bless+Genius",
            Self::CurseIdiot => "Curse+Idiot",
            Self::SpiteWar => "War!",
            Self::Rain => "Rain",
            Self::Fire => "Fire",
            Self::Lightning => "Lightning",
            Self::Meteor => "Meteor",
            Self::SpawnDragon => "Dragon",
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
    // American
    "Liam", "Noah", "Emma", "Olivia", "Mason", "Ethan", "Hannah", "Jack", "Grace", "Caleb",
    "Chloe", "Ryan",
    // French
    "Leo", "Louis", "Camille", "Claire", "Hugo", "Manon", "Jules", "Sophie", "Theo", "Lucie",
    "Arthur", "Mathilde",
    // Indian
    "Aarav", "Priya", "Rohan", "Ananya", "Vikram", "Meera", "Arjun", "Diya", "Kabir", "Neha",
    "Dev", "Kavya",
    // Vietnamese
    "Minh", "Linh", "Huy", "Trang", "Nam", "Mai", "Khang", "Thao", "Tuan", "Vy", "Duc", "Nhi",
    // Chinese
    "Wei", "Mei", "Jun", "Lin", "Hao", "Yue", "Chen", "Jing", "Ming", "Xin", "Bo", "Lan",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldLayout {
    Continents,
    Archipelago,
    Pangaea,
    Ring,
    FloatingIslands,
}

impl WorldLayout {
    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "archipelago" | "islands_many" => Self::Archipelago,
            "pangaea" | "supercontinent" | "single" => Self::Pangaea,
            "ring" | "atoll" | "caldera" | "crater" => Self::Ring,
            "floating" | "floating_islands" | "sky_islands" | "islands" => Self::FloatingIslands,
            _ => Self::Continents,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Continents => "Continents",
            Self::Archipelago => "Archipelago",
            Self::Pangaea => "Pangaea",
            Self::Ring => "Ring Atoll",
            Self::FloatingIslands => "Floating Islands",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorldGenConfig {
    pub theme_name: String,
    pub layout: WorldLayout,
    pub water_level: f32,
    pub forest_density: f32,
    pub mountain_scale: f32,
    pub lava_chance: f32,
    pub ice_chance: f32,
    pub glowstone_chance: f32,
    pub netherrack_chance: f32,
}

impl WorldGenConfig {
    pub fn classic() -> Self {
        Self {
            theme_name: "Classic".to_string(),
            layout: WorldLayout::Continents,
            water_level: 0.39,
            forest_density: 0.47,
            mountain_scale: 1.0,
            lava_chance: 0.0,
            ice_chance: 0.0,
            glowstone_chance: 0.0,
            netherrack_chance: 0.0,
        }
    }
}

pub struct World {
    pub width: usize,
    pub height: usize,
    pub seed: u64,
    pub tiles: Vec<TileKind>,
    pub buildings: Vec<BuildingKind>,
    pub building_hp: Vec<u8>,
    pub building_lock: Vec<u32>, // 0 = unlocked, else (anchor_idx + 1) of locking large building
    pub resource_hp: Vec<u8>,
    pub owner: Vec<u32>, // 0 = unclaimed, otherwise kingdom id
    pub fire: Vec<u8>,   // 0 = no fire, 1..=255 burning intensity
    pub units: Vec<Unit>,
    pub dragons: Vec<Dragon>,
    pub kingdoms: Vec<Kingdom>,
    pub blasts: Vec<BlastEffect>,
    pub attack_anims: Vec<AttackAnim>,
    pub events: Vec<WorldEvent>,
    pub custom_structures: Vec<CustomStructure>,
    pub world_items: Vec<WorldItem>,
    pub chat_messages: Vec<ChatMessage>,
    pub world_fx: Vec<WorldFx>,
    pub interactions: Vec<InteractionEvent>,
    pub battles: Vec<crate::combat::BattleState>,
    pub victory: Option<VictoryInfo>,
    pub tick_count: u64,
    /// The town clock (`daytime`), as whoever runs this world last told it. Not saved.
    pub town_minute: Option<u16>,
    pub(crate) next_unit_id: u32,
    pub(crate) next_dragon_id: u32,
    pub(crate) next_kingdom_id: u32,
    pub(crate) next_custom_id: u32,
    pub(crate) next_battle_id: u32,
    /// What's up at the Auction House, and what it owes people (`village::auction`).
    pub auction: crate::village::auction::House,
    /// The storage lockers people rent, and what's in them (`village::storage`).
    pub storage: crate::village::storage::Storage,
    /// Who owns what land in and round the town, and the houses on it (`village::land`).
    pub land: crate::village::land::Land,
    pub(crate) rng: Rng,
    /// What stands in the way (`village::solid`), as last worked out. Not saved.
    pub(crate) solid: crate::village::solid::Kept,
}

impl World {
    pub fn generate(seed: u64) -> Self {
        Self::generate_with_config(seed, &WorldGenConfig::classic())
    }

    pub fn generate_with_config(seed: u64, cfg: &WorldGenConfig) -> Self {
        let mut rng = Rng::new(seed);
        let len = WORLD_W * WORLD_H;
        let mut tiles = vec![TileKind::DeepOcean; len];
        let mut buildings = vec![BuildingKind::None; len];
        let building_hp = vec![0u8; len];
        let mut resource_hp = vec![0u8; len];

        let ox = rng.next_f32() * 100.0;
        let oy = rng.next_f32() * 100.0;
        let mx = rng.next_f32() * 100.0;
        let my = rng.next_f32() * 100.0;

        let water_lvl = cfg.water_level.clamp(0.22, 0.50);
        let deep_lvl = (water_lvl - 0.08).max(0.14);
        let sand_lvl = (water_lvl + 0.04).min(0.60);
        let mtn_scale = cfg.mountain_scale.clamp(0.65, 1.35);
        let hills_lvl = (0.71 / mtn_scale).clamp(0.58, 0.78);
        let mtn_lvl = (0.80 / mtn_scale).clamp(hills_lvl + 0.06, 0.88);
        let forest_thresh = (1.0 - cfg.forest_density.clamp(0.05, 0.92)).clamp(0.12, 0.90);

        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let nx = (x as f32 / WORLD_W as f32) * 2.0 - 1.0;
                let ny = (y as f32 / WORLD_H as f32) * 2.0 - 1.0;

                let (noise_freq, island_mask) = match cfg.layout {
                    WorldLayout::Continents => {
                        let d1 = ((nx + 0.36).powi(2) * 1.15 + (ny * 1.15).powi(2)).sqrt();
                        let d2 = ((nx - 0.36).powi(2) * 1.15 + (ny * 1.15).powi(2)).sqrt();
                        (0.045, (1.0 - d1.min(d2) * 1.05).clamp(-0.3, 1.0))
                    }
                    WorldLayout::Archipelago => {
                        let edge = (1.0 - (nx.powi(2) + ny.powi(2)).sqrt() * 0.78).clamp(-0.25, 0.75);
                        (0.082, edge)
                    }
                    WorldLayout::Pangaea => {
                        let d = (nx.powi(2) * 0.78 + ny.powi(2) * 0.95).sqrt();
                        (0.040, (1.12 - d * 1.08).clamp(-0.3, 1.0))
                    }
                    WorldLayout::Ring => {
                        let r = (nx.powi(2) * 0.92 + ny.powi(2) * 1.05).sqrt();
                        let ring_band = 1.0 - (r - 0.56).abs() * 2.35;
                        (0.052, ring_band.clamp(-0.35, 0.95))
                    }
                    WorldLayout::FloatingIslands => {
                        let centers = [
                            (-0.56f32, -0.34f32),
                            (0.0, -0.40),
                            (0.56, -0.30),
                            (-0.48, 0.36),
                            (0.04, 0.34),
                            (0.54, 0.32),
                        ];
                        let mut min_d = 9.0f32;
                        for (cx, cy) in centers {
                            let d = ((nx - cx).powi(2) * 2.4 + (ny - cy).powi(2) * 2.6).sqrt();
                            if d < min_d {
                                min_d = d;
                            }
                        }
                        (0.060, (0.98 - min_d * 1.45).clamp(-0.35, 0.95))
                    }
                };

                let elev = fbm(x as f32 * noise_freq + ox, y as f32 * noise_freq + oy, seed) * 0.62
                    + island_mask * 0.38;
                let moist = fbm(x as f32 * 0.07 + mx, y as f32 * 0.07 + my, seed ^ 0x55AA);

                let idx = y * WORLD_W + x;
                let polar = ny.abs() > 0.78;
                let tile = if elev < deep_lvl {
                    TileKind::DeepOcean
                } else if elev < water_lvl {
                    if cfg.lava_chance > 0.12 && rng.chance(cfg.lava_chance * 0.55) {
                        TileKind::Lava
                    } else if (polar && rng.chance(0.45)) || (cfg.ice_chance > 0.1 && rng.chance(cfg.ice_chance * 0.5)) {
                        TileKind::Ice
                    } else {
                        TileKind::ShallowWater
                    }
                } else if elev < sand_lvl {
                    if (polar && cfg.lava_chance < 0.05) || (cfg.ice_chance > 0.25 && rng.chance(cfg.ice_chance * 0.65)) {
                        TileKind::Ice
                    } else if moist > 0.62 && rng.chance(0.42) {
                        TileKind::Clay
                    } else {
                        TileKind::Sand
                    }
                } else if elev < hills_lvl {
                    if cfg.lava_chance > 0.0 && moist < 0.28 && rng.chance(cfg.lava_chance * 0.35) {
                        TileKind::Lava
                    } else if cfg.netherrack_chance > 0.0 && rng.chance(cfg.netherrack_chance) {
                        TileKind::Netherrack
                    } else if cfg.glowstone_chance > 0.0 && rng.chance(cfg.glowstone_chance) {
                        TileKind::Glowstone
                    } else if (polar && cfg.lava_chance < 0.05 && rng.chance(0.28))
                        || (cfg.ice_chance > 0.0 && rng.chance(cfg.ice_chance * 0.55))
                    {
                        TileKind::Ice
                    } else if moist > forest_thresh {
                        TileKind::Forest
                    } else if rng.chance(0.012) {
                        if rng.chance(0.55) {
                            TileKind::CoalOre
                        } else {
                            TileKind::IronOre
                        }
                    } else {
                        TileKind::Plains
                    }
                } else if elev < mtn_lvl {
                    if cfg.netherrack_chance > 0.15 && rng.chance(0.22) {
                        TileKind::Obsidian
                    } else if rng.chance(0.14) {
                        TileKind::CoalOre
                    } else if rng.chance(0.12) {
                        TileKind::IronOre
                    } else if rng.chance(0.05) {
                        TileKind::RedstoneOre
                    } else if rng.chance(0.03) {
                        TileKind::DiamondOre
                    } else if rng.chance(0.02 + cfg.glowstone_chance * 0.5) {
                        TileKind::Glowstone
                    } else if rng.chance(0.015) {
                        TileKind::Obsidian
                    } else {
                        TileKind::Hills
                    }
                } else {
                    TileKind::Mountain
                };
                tiles[idx] = tile;
                resource_hp[idx] = tile.initial_resource_charges();

                if tile == TileKind::Hills && rng.chance(0.07) {
                    buildings[idx] = BuildingKind::OreDeposit;
                    resource_hp[idx] = 5;
                }
            }
        }

        let mut world = Self {
            width: WORLD_W,
            height: WORLD_H,
            seed,
            tiles,
            buildings,
            building_hp,
            building_lock: vec![0; len],
            resource_hp,
            owner: vec![0; len],
            fire: vec![0; len],
            units: Vec::new(),
            dragons: Vec::new(),
            kingdoms: Vec::new(),
            blasts: Vec::new(),
            attack_anims: Vec::new(),
            events: Vec::new(),
            custom_structures: Vec::new(),
            world_items: Vec::new(),
            chat_messages: Vec::new(),
            world_fx: Vec::new(),
            interactions: Vec::new(),
            battles: Vec::new(),
            victory: None,
            tick_count: 0,
            town_minute: None,
            next_unit_id: 1,
            next_dragon_id: 1,
            next_kingdom_id: 1,
            next_custom_id: 1,
            next_battle_id: 1,
            auction: Default::default(),
            storage: Default::default(),
            land: Default::default(),
            solid: Default::default(),
            rng,
        };

        let intro = if cfg.theme_name.eq_ignore_ascii_case("Classic") {
            "A new world awakens. One lone character stands at the dawn of civilization."
                .to_string()
        } else {
            format!(
                "A new {} world ({}) awakens!",
                cfg.theme_name,
                cfg.layout.name()
            )
        };
        world.push_event(intro);
        world.seed_starter_civilizations();
        world
    }

    /// Generate a fresh Classic Village world with Population 0 (no NPCs): a small inland
    /// Northern California town of 16 handcrafted enterable buildings among redwoods and golden grass.
    pub fn generate_empty_with_config(seed: u64, _cfg: &WorldGenConfig) -> Self {
        let mut world = Self::generate_with_config(seed, &WorldGenConfig::classic());
        world.units.clear();
        world.kingdoms.clear();
        world.dragons.clear();
        world.buildings.fill(BuildingKind::None);
        world.building_hp.fill(0);
        world.building_lock.fill(0);
        world.owner.fill(0);
        crate::norcal::make_town_terrain(&mut world);
        crate::village::seed_classic_village(&mut world);
        world
    }

    /// An empty world off one edge of the town map (see [`crate::village::ways`]): the same
    /// kind of land as the town, with nothing built on it and no one in it, and the road or
    /// trail from town coming in from the edge of the map it leads back through.
    pub fn generate_area(seed: u64, area: crate::village::Spot) -> Self {
        let mut world = Self::generate_with_config(seed, &WorldGenConfig::classic());
        world.units.clear();
        world.kingdoms.clear();
        world.dragons.clear();
        world.buildings.fill(BuildingKind::None);
        world.building_hp.fill(0);
        world.building_lock.fill(0);
        world.owner.fill(0);
        crate::norcal::make_town_terrain(&mut world);
        crate::village::ways::seed_area(&mut world, area);
        crate::village::land::put_on_the_map(&mut world, area);
        world
    }

    /// The world for a server world id: an empty area for ids naming one
    /// (`<town>__west-highway` and so on), otherwise the Classic Village.
    pub fn generate_for_world_id(world_id: &str, seed: u64) -> Self {
        match crate::village::Spot::area_from_world_id(world_id) {
            Some(area) => Self::generate_area(seed, area),
            None => Self::generate_empty_with_config(seed, &WorldGenConfig::classic()),
        }
    }

    /// Returns a walkable Ground tile on the Town Square (in front of Town Park gate, or beside
    /// Village Fountain in legacy worlds), falling back to the average of village buildings or map center.
    pub fn village_square_tile(&self) -> (usize, usize) {
        let park = self
            .custom_structures
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case("Town Park"));
        let fountain = self
            .custom_structures
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case("Village Fountain"));
        let preferred = if let Some(p) = park {
            (p.x, (p.y + 1).min(WORLD_H - 3))
        } else if let Some(f) = fountain {
            (f.x, (f.y + 2).min(WORLD_H - 3))
        } else {
            let inland: Vec<&CustomStructure> = self
                .custom_structures
                .iter()
                .filter(|s| {
                    s.creator.eq_ignore_ascii_case("Village")
                        && !s.name.eq_ignore_ascii_case("Boatwright Shop")
                        && !s.name.eq_ignore_ascii_case("Village Fountain")
                })
                .collect();
            if !inland.is_empty() {
                let sx: usize = inland.iter().map(|s| s.x).sum();
                let sy: usize = inland.iter().map(|s| s.y).sum();
                (sx / inland.len(), sy / inland.len())
            } else if !self.custom_structures.is_empty() {
                let sx: usize = self.custom_structures.iter().map(|s| s.x).sum();
                let sy: usize = self.custom_structures.iter().map(|s| s.y).sum();
                (
                    sx / self.custom_structures.len(),
                    sy / self.custom_structures.len(),
                )
            } else {
                (WORLD_W / 2, WORLD_H / 2)
            }
        };
        if self.world_plane_cell(preferred.0, preferred.1, None) == CellState::Ground {
            return preferred;
        }
        // Spiral outward to the closest unobstructed Ground tile right around the square/fountain
        for r in 1..=8isize {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = preferred.0 as isize + dx;
                    let ny = preferred.1 as isize + dy;
                    if nx >= 2
                        && ny >= 2
                        && (nx as usize) < WORLD_W - 2
                        && (ny as usize) < WORLD_H - 2
                        && self.world_plane_cell(nx as usize, ny as usize, None)
                            == CellState::Ground
                    {
                        return (nx as usize, ny as usize);
                    }
                }
            }
        }
        crate::agent::find_walkable_tile(self, preferred).unwrap_or(preferred)
    }

    /// The time of day (0..1440): the town clock, or a count of ticks from 08:00 where nobody has
    /// told this world the time.
    pub fn clock_minute_of_day(&self) -> u16 {
        self.town_minute.unwrap_or(((self.tick_count + 480) % 1440) as u16)
    }

    fn seed_starter_civilizations(&mut self) {
        // Start with a single lone character on the best landmass spot and a cozy starter Home beside them.
        let spot = self
            .find_spawn_spot(15..WORLD_W - 15, 15..WORLD_H - 15)
            .or_else(|| self.find_spawn_spot(4..WORLD_W - 4, 4..WORLD_H - 4));
        if let Some((sx, sy)) = spot {
            let traits = Traits(Traits::GENIUS | Traits::IMMORTAL);
            if let Some(uid) = self.spawn_unit(Race::Human, sx as f32, sy as f32, traits) {
                if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                    u.home_timer = 55;
                }
            }
            for (ox, oy) in [
                (0isize, -3isize),
                (0, -2),
                (-3, 0),
                (3, 0),
                (0, 3),
                (-2, -2),
                (2, -2),
            ] {
                let hx = sx as isize + ox;
                let hy = sy as isize + oy;
                if hx >= 3 && hy >= 4 && hx < (WORLD_W - 3) as isize && hy < (WORLD_H - 3) as isize
                {
                    let hxu = hx as usize;
                    let hyu = hy as usize;
                    let t = self.tile(hxu, hyu);
                    if t.is_walkable() && !t.is_water() {
                        let hidx = self.idx(hxu, hyu);
                        if self.try_place_building(hidx, BuildingKind::House) {
                            self.tiles[hidx] = TileKind::Plains;
                            break;
                        }
                    }
                }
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
                if t.is_walkable() && !t.is_water() {
                    let mut land_score = 0usize;
                    for dy in -3isize..=3 {
                        for dx in -3isize..=3 {
                            let nx = (x as isize + dx).clamp(0, WORLD_W as isize - 1) as usize;
                            let ny = (y as isize + dy).clamp(0, WORLD_H as isize - 1) as usize;
                            let nt = self.tile(nx, ny);
                            if nt.is_walkable() && !nt.is_water() {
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

    /// Formats a world tick count (1 tick = 1 in-game minute, starting at 01/01/01 08:00)
    /// as `YY/MM/DD HH:MM` (30-day months, 12-month years).
    pub fn format_datetime(ticks: u64) -> String {
        let total_mins = 480u64.saturating_add(ticks);
        let minute = total_mins % 60;
        let hour = (total_mins / 60) % 24;
        let total_days = total_mins / 1440;
        let day = 1 + (total_days % 30);
        let month = 1 + ((total_days / 30) % 12);
        let year = 1 + (total_days / 360);
        format!(
            "{:02}/{:02}/{:02} {:02}:{:02}",
            year, month, day, hour, minute
        )
    }

    /// Formats a world tick count as 24h `HH:MM` (starting at 08:00).
    pub fn format_hhmm(ticks: u64) -> String {
        let total_mins = 480u64.saturating_add(ticks);
        let minute = total_mins % 60;
        let hour = (total_mins / 60) % 24;
        format!("{:02}:{:02}", hour, minute)
    }

    pub fn clock_datetime(&self) -> String {
        Self::format_datetime(self.tick_count)
    }

    pub fn clock_hhmm(&self) -> String {
        Self::format_hhmm(self.tick_count)
    }

    pub fn push_event(&mut self, text: impl Into<String>) {
        let ev = WorldEvent {
            year: self.tick_count,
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

    pub fn conquerable_tile_count(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_walkable()).count()
    }

    pub fn kingdom_area(&self, id: u32) -> usize {
        self.owner.iter().filter(|&&o| o == id).count()
    }

    pub fn kingdom_map_percent(&self, id: u32) -> f32 {
        let total = self.conquerable_tile_count().max(1);
        (self.kingdom_area(id) as f32 / total as f32) * 100.0
    }

    pub fn leading_kingdom(&self) -> Option<(u32, String, f32)> {
        let total = self.conquerable_tile_count().max(1) as f32;
        let mut best: Option<(u32, String, usize)> = None;
        for k in &self.kingdoms {
            if !k.alive {
                continue;
            }
            let area = self.kingdom_area(k.id);
            if best.as_ref().map(|b| area > b.2).unwrap_or(true) {
                best = Some((k.id, k.name.clone(), area));
            }
        }
        best.map(|(id, name, area)| (id, name, (area as f32 / total) * 100.0))
    }

    pub fn kingdom_building_counts(&self, id: u32) -> (usize, usize) {
        let mut atk = 0usize;
        let mut def = 0usize;
        for (idx, &b) in self.buildings.iter().enumerate() {
            if self.owner[idx] == id {
                if b.is_attack() {
                    atk += 1;
                } else if b.is_defense() {
                    def += 1;
                }
            }
        }
        (atk, def)
    }

    #[inline]
    fn lock_footprint_raw(building_lock: &mut [u32], idx: usize, kind: BuildingKind) {
        let Some((dx0, dx1, dy0, dy1)) = kind.footprint_offsets() else {
            return;
        };
        let gx = (idx % WORLD_W) as isize;
        let gy = (idx / WORLD_W) as isize;
        let token = (idx as u32) + 1;
        for dy in dy0..=dy1 {
            let ny = gy + dy;
            if ny < 0 || ny >= WORLD_H as isize {
                continue;
            }
            let row = (ny as usize) * WORLD_W;
            for dx in dx0..=dx1 {
                let nx = gx + dx;
                if nx < 0 || nx >= WORLD_W as isize {
                    continue;
                }
                building_lock[row + nx as usize] = token;
            }
        }
    }

    #[inline]
    fn unlock_footprint_raw(building_lock: &mut [u32], idx: usize, kind: BuildingKind) {
        let Some((dx0, dx1, dy0, dy1)) = kind.footprint_offsets() else {
            return;
        };
        let gx = (idx % WORLD_W) as isize;
        let gy = (idx / WORLD_W) as isize;
        let token = (idx as u32) + 1;
        for dy in dy0..=dy1 {
            let ny = gy + dy;
            if ny < 0 || ny >= WORLD_H as isize {
                continue;
            }
            let row = (ny as usize) * WORLD_W;
            for dx in dx0..=dx1 {
                let nx = gx + dx;
                if nx < 0 || nx >= WORLD_W as isize {
                    continue;
                }
                let tidx = row + nx as usize;
                if building_lock[tidx] == token {
                    building_lock[tidx] = 0;
                }
            }
        }
    }

    /// Returns the anchor tile index locking `tidx`, if a live large building currently locks it.
    #[inline]
    pub fn tile_lock_anchor(
        buildings: &[BuildingKind],
        building_lock: &[u32],
        tidx: usize,
    ) -> Option<usize> {
        let raw = building_lock[tidx];
        if raw == 0 {
            return None;
        }
        let anchor = (raw - 1) as usize;
        if anchor < buildings.len() && buildings[anchor].is_large_building() {
            Some(anchor)
        } else {
            None
        }
    }

    /// True if `tidx` is currently locked by any standing large building's footprint.
    #[inline]
    pub fn is_tile_locked_by_building(&self, tidx: usize) -> bool {
        Self::tile_lock_anchor(&self.buildings, &self.building_lock, tidx).is_some()
    }

    /// Checks whether `kind` can be placed at `(gx, gy)` without colliding with any existing
    /// building or any tile locked by another building's footprint.
    pub fn can_place_building_at(
        buildings: &[BuildingKind],
        building_lock: &[u32],
        gx: usize,
        gy: usize,
        kind: BuildingKind,
    ) -> bool {
        if gx >= WORLD_W || gy >= WORLD_H || kind == BuildingKind::None {
            return false;
        }
        let idx = gy * WORLD_W + gx;
        let occupied = if kind == BuildingKind::Wall {
            !matches!(buildings[idx], BuildingKind::None | BuildingKind::OreDeposit)
        } else {
            buildings[idx] != BuildingKind::None
        };
        if occupied {
            return false;
        }
        if Self::tile_lock_anchor(buildings, building_lock, idx).is_some() {
            return false;
        }
        if let Some((dx0, dx1, dy0, dy1)) = kind.footprint_offsets() {
            for dy in dy0..=dy1 {
                let ny = gy as isize + dy;
                if ny < 0 || ny >= WORLD_H as isize {
                    return false;
                }
                let row = (ny as usize) * WORLD_W;
                for dx in dx0..=dx1 {
                    let nx = gx as isize + dx;
                    if nx < 0 || nx >= WORLD_W as isize {
                        return false;
                    }
                    let tidx = row + nx as usize;
                    if Self::tile_lock_anchor(buildings, building_lock, tidx).is_some() {
                        return false;
                    }
                    let existing = buildings[tidx];
                    if existing.is_large_building() {
                        return false;
                    }
                }
            }
            if Self::buildings_overlap_at(buildings, gx, gy, kind) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn can_place_building(&self, gx: usize, gy: usize, kind: BuildingKind) -> bool {
        Self::can_place_building_at(&self.buildings, &self.building_lock, gx, gy, kind)
    }

    #[inline]
    fn place_building_raw(
        buildings: &mut [BuildingKind],
        building_hp: &mut [u8],
        building_lock: &mut [u32],
        idx: usize,
        kind: BuildingKind,
    ) {
        let prev = buildings[idx];
        if prev.is_large_building() {
            Self::unlock_footprint_raw(building_lock, idx, prev);
        }
        buildings[idx] = kind;
        building_hp[idx] = kind.max_hp();
        Self::lock_footprint_raw(building_lock, idx, kind);
    }

    #[inline]
    pub fn place_building(&mut self, idx: usize, kind: BuildingKind) {
        Self::place_building_raw(
            &mut self.buildings,
            &mut self.building_hp,
            &mut self.building_lock,
            idx,
            kind,
        );
    }

    /// Places `kind` at `idx` and locks its footprint ONLY if the site and footprint are completely free.
    #[inline]
    pub fn try_place_building(&mut self, idx: usize, kind: BuildingKind) -> bool {
        let gx = idx % WORLD_W;
        let gy = idx / WORLD_W;
        if !self.can_place_building(gx, gy, kind) {
            return false;
        }
        self.place_building(idx, kind);
        true
    }

    #[inline]
    pub fn clear_building(&mut self, idx: usize) {
        let prev = self.buildings[idx];
        self.buildings[idx] = BuildingKind::None;
        self.building_hp[idx] = 0;
        if prev.is_large_building() {
            Self::unlock_footprint_raw(&mut self.building_lock, idx, prev);
        }
    }

    /// Reconstructs `building_lock` from all standing large buildings (e.g. after restoring a snapshot).
    pub fn rebuild_building_locks(&mut self) {
        self.building_lock.resize(self.buildings.len(), 0);
        self.building_lock.fill(0);
        for (idx, &kind) in self.buildings.iter().enumerate() {
            if kind.is_large_building() {
                Self::lock_footprint_raw(&mut self.building_lock, idx, kind);
            }
        }
    }

    /// Detects any legacy overlapping large buildings (e.g. from older saved snapshots),
    /// keeps higher-priority structures (`TownHall`, then `House`, then specialty buildings)
    /// in place, and relocates overlapping buildings to the nearest valid unlocked tile
    /// (updating unit `inside_home` and kingdom `capital` references). Returns the number
    /// of buildings relocated or cleared.
    pub fn sanitize_overlapping_buildings(&mut self) -> usize {
        let mut entries: Vec<(u8, usize, BuildingKind, u8, u32)> = Vec::new();
        for (idx, &kind) in self.buildings.iter().enumerate() {
            if kind.is_large_building() {
                let prio = match kind {
                    BuildingKind::TownHall => 0,
                    BuildingKind::House => 1,
                    _ => 2,
                };
                entries.push((prio, idx, kind, self.building_hp[idx], self.owner[idx]));
            }
        }
        if entries.is_empty() {
            self.rebuild_building_locks();
            return 0;
        }
        entries.sort_by_key(|&(prio, idx, _, _, _)| (prio, idx));

        for &(_, idx, _, _, _) in &entries {
            self.buildings[idx] = BuildingKind::None;
            self.building_hp[idx] = 0;
        }
        self.building_lock.resize(self.buildings.len(), 0);
        self.building_lock.fill(0);

        let mut fixed = 0usize;
        for (_, old_idx, kind, hp, owner_id) in entries {
            let old_x = old_idx % WORLD_W;
            let old_y = old_idx / WORLD_W;
            if self.can_place_building(old_x, old_y, kind) {
                self.place_building(old_idx, kind);
                self.building_hp[old_idx] = hp.max(1);
                continue;
            }

            // Relocate to the nearest valid unlocked tile (preferring same kingdom's flat dry land)
            fixed += 1;
            let mut relocated: Option<(usize, usize)> = None;
            'search: for pass in 0..3 {
                for r in 1isize..=24 {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx.abs() != r && dy.abs() != r {
                                continue;
                            }
                            let nx = old_x as isize + dx;
                            let ny = old_y as isize + dy;
                            if nx < 2
                                || ny < 4
                                || nx >= (WORLD_W - 2) as isize
                                || ny >= (WORLD_H - 2) as isize
                            {
                                continue;
                            }
                            let ux = nx as usize;
                            let uy = ny as usize;
                            let nidx = uy * WORLD_W + ux;
                            let t = self.tiles[nidx];
                            if !t.is_walkable() || t.is_water() {
                                continue;
                            }
                            let ok_pass = match pass {
                                0 => {
                                    (owner_id == 0 || self.owner[nidx] == owner_id)
                                        && matches!(t, TileKind::Plains | TileKind::Clay)
                                }
                                1 => owner_id == 0 || self.owner[nidx] == owner_id,
                                _ => true,
                            };
                            if ok_pass && self.can_place_building(ux, uy, kind) {
                                relocated = Some((ux, uy));
                                break 'search;
                            }
                        }
                    }
                }
            }

            if let Some((nx, ny)) = relocated {
                let nidx = ny * WORLD_W + nx;
                if matches!(self.tiles[nidx], TileKind::Forest | TileKind::Sand) {
                    self.tiles[nidx] = TileKind::Plains;
                }
                self.place_building(nidx, kind);
                self.building_hp[nidx] = hp.max(1);
                if owner_id != 0 && self.owner[nidx] == 0 {
                    self.owner[nidx] = owner_id;
                }
                for u in &mut self.units {
                    if u.inside_home == Some((old_x, old_y)) {
                        u.inside_home = Some((nx, ny));
                    }
                }
                if kind == BuildingKind::TownHall {
                    for k in &mut self.kingdoms {
                        if k.capital == (old_x, old_y) {
                            k.capital = (nx, ny);
                        }
                    }
                }
            } else {
                for u in &mut self.units {
                    if u.inside_home == Some((old_x, old_y)) {
                        u.inside_home = None;
                    }
                }
            }
        }

        // Remove any walls sitting directly inside a locked large-building footprint
        for idx in 0..self.buildings.len() {
            if self.buildings[idx] == BuildingKind::Wall && self.is_tile_locked_by_building(idx) {
                self.buildings[idx] = BuildingKind::None;
                self.building_hp[idx] = 0;
            }
        }

        // Separate any legacy overlapping AI-created custom structures onto clean Ground rectangles
        let snapshot_cs = self.custom_structures.clone();
        self.custom_structures.clear();
        for mut cs in snapshot_cs {
            if !self.is_world_rect_ground(cs.x, cs.y, cs.footprint, None) {
                let cx = cs.x.clamp(2 + cs.footprint as usize, WORLD_W - 3 - cs.footprint as usize);
                let cy = cs.y.clamp(2 + (2 * cs.footprint as usize), WORLD_H - 3);
                if let Some((nx, ny)) = self.find_nearest_ground_rect(cx, cy, cs.footprint, None, 32) {
                    let (old_x, old_y) = (cs.x, cs.y);
                    cs.x = nx;
                    cs.y = ny;
                    fixed += 1;
                    for u in &mut self.units {
                        if u.inside_home == Some((old_x, old_y)) {
                            u.inside_home = Some((nx, ny));
                        }
                    }
                    for wi in &mut self.world_items {
                        if let Some((hx, hy, rx, ry)) = wi.inside_home {
                            if (hx, hy) == (old_x, old_y) {
                                wi.inside_home = Some((nx, ny, rx, ry));
                                wi.x = nx as f32 + 0.5;
                                wi.y = ny as f32 + 0.5;
                            }
                        }
                    }
                }
            }
            self.custom_structures.push(cs);
        }

        fixed
    }

    /// Returns true if placing a large building `kind` at `(gx, gy)` would visually overlap
    /// any existing large building in `buildings`.
    pub fn buildings_overlap_at(
        buildings: &[BuildingKind],
        gx: usize,
        gy: usize,
        kind: BuildingKind,
    ) -> bool {
        let Some((ax0, ax1, ay0, ay1)) = kind.visual_tile_bounds(gx, gy) else {
            return false;
        };
        let search_r = 6isize;
        let y0 = (gy as isize - search_r).max(0) as usize;
        let y1 = (gy as isize + search_r).min(WORLD_H as isize - 1) as usize;
        let x0 = (gx as isize - search_r).max(0) as usize;
        let x1 = (gx as isize + search_r).min(WORLD_W as isize - 1) as usize;
        for sy in y0..=y1 {
            let row = sy * WORLD_W;
            for sx in x0..=x1 {
                if sx == gx && sy == gy {
                    continue;
                }
                let other = buildings[row + sx];
                if let Some((bx0, bx1, by0, by1)) = other.visual_tile_bounds(sx, sy) {
                    if ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1 {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Returns true if placing `kind` at `(gx, gy)` would visually overlap any existing large building.
    #[inline]
    pub fn large_building_overlaps(&self, gx: usize, gy: usize, kind: BuildingKind) -> bool {
        Self::buildings_overlap_at(&self.buildings, gx, gy, kind)
    }

    /// True if owned tile `(x, y)` lies on the 8-connected perimeter of kingdom `kid`
    /// (at least one of its 8 cardinal/diagonal neighbors is out-of-bounds or not owned by `kid`).
    /// Using 8-connectivity ensures perimeter walls form a continuous 4-connected closed loop
    /// with no diagonal gaps around corners.
    #[inline]
    pub fn is_kingdom_border_tile(owner: &[u32], x: usize, y: usize, kid: u32) -> bool {
        if kid == 0 || owner[y * WORLD_W + x] != kid {
            return false;
        }
        if x == 0 || x + 1 >= WORLD_W || y == 0 || y + 1 >= WORLD_H {
            return true;
        }
        for dy in -1isize..=1 {
            let ny = (y as isize + dy) as usize;
            let row = ny * WORLD_W;
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = (x as isize + dx) as usize;
                if owner[row + nx] != kid {
                    return true;
                }
            }
        }
        false
    }

    /// True when a border tile is sealed by a standing Stone Wall, a large fortified building
    /// (including tiles locked by its footprint), or impassable natural terrain.
    #[inline]
    fn is_border_tile_sealed(&self, idx: usize) -> bool {
        let b = self.buildings[idx];
        (b == BuildingKind::Wall && self.building_hp[idx] > 0)
            || b.is_large_building()
            || self.is_tile_locked_by_building(idx)
            || !self.tiles[idx].is_walkable()
    }

    /// Returns true if kingdom `kid` owns at least one tile AND every tile on its 8-connected
    /// perimeter is sealed. Territory is highlighted in the kingdom's color only once enclosed.
    pub fn is_kingdom_border_enclosed(&self, kid: u32) -> bool {
        if kid == 0 {
            return false;
        }
        let mut has_tiles = false;
        for y in 0..WORLD_H {
            let row = y * WORLD_W;
            for x in 0..WORLD_W {
                let idx = row + x;
                if self.owner[idx] != kid {
                    continue;
                }
                has_tiles = true;
                if Self::is_kingdom_border_tile(&self.owner, x, y, kid)
                    && !self.is_border_tile_sealed(idx)
                {
                    return false;
                }
            }
        }
        has_tiles
    }

    /// Computes for every kingdom ID (indexed by `kid as usize`) whether its border is fully
    /// enclosed in a single pass over the map.
    pub fn enclosed_kingdoms(&self) -> Vec<bool> {
        let max_id = self
            .kingdoms
            .iter()
            .map(|k| k.id as usize)
            .max()
            .unwrap_or(0)
            .max(31);
        let len = max_id + 1;
        let mut has_tiles = vec![false; len];
        let mut has_gap = vec![false; len];
        for y in 0..WORLD_H {
            let row = y * WORLD_W;
            for x in 0..WORLD_W {
                let idx = row + x;
                let kid = self.owner[idx];
                if kid == 0 {
                    continue;
                }
                let ki = kid as usize;
                if ki >= len {
                    continue;
                }
                has_tiles[ki] = true;
                if !has_gap[ki]
                    && Self::is_kingdom_border_tile(&self.owner, x, y, kid)
                    && !self.is_border_tile_sealed(idx)
                {
                    has_gap[ki] = true;
                }
            }
        }
        let mut enclosed = vec![false; len];
        for i in 1..len {
            enclosed[i] = has_tiles[i] && !has_gap[i];
        }
        enclosed
    }

    pub(crate) fn find_nearest_open_land(&self, cx: usize, cy: usize, max_r: isize) -> Option<(usize, usize)> {
        let solid = self.solid_within(20);
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx >= 1
                        && ny >= 1
                        && (nx as usize) < WORLD_W - 1
                        && (ny as usize) < WORLD_H - 1
                    {
                        let ux = nx as usize;
                        let uy = ny as usize;
                        if self.tile(ux, uy).is_land_walkable() && !solid.on(ux, uy) {
                            return Some((ux, uy));
                        }
                    }
                }
            }
        }
        None
    }

    pub(crate) fn find_nearest_forest(&self, cx: usize, cy: usize, max_r: isize) -> Option<(usize, usize)> {
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx >= 1
                        && ny >= 1
                        && (nx as usize) < WORLD_W - 1
                        && (ny as usize) < WORLD_H - 1
                    {
                        let ux = nx as usize;
                        let uy = ny as usize;
                        if self.tile(ux, uy) == TileKind::Forest {
                            return Some((ux, uy));
                        }
                    }
                }
            }
        }
        None
    }

    pub(crate) fn find_nearest_stone(&self, cx: usize, cy: usize, max_r: isize) -> Option<(usize, usize)> {
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx >= 1
                        && ny >= 1
                        && (nx as usize) < WORLD_W - 1
                        && (ny as usize) < WORLD_H - 1
                    {
                        let ux = nx as usize;
                        let uy = ny as usize;
                        if matches!(
                            self.tile(ux, uy),
                            TileKind::Hills
                                | TileKind::CoalOre
                                | TileKind::IronOre
                                | TileKind::DiamondOre
                                | TileKind::RedstoneOre
                                | TileKind::Obsidian
                                | TileKind::Clay
                        ) {
                            return Some((ux, uy));
                        }
                    }
                }
            }
        }
        None
    }

    fn evict_units_from_unwalkable(&mut self) {
        for i in 0..self.units.len() {
            let gx = (self.units[i].x as usize).clamp(0, WORLD_W - 1);
            let gy = (self.units[i].y as usize).clamp(0, WORLD_H - 1);
            if !self.units[i].can_traverse(self.tile(gx, gy)) {
                if let Some((wx, wy)) = self.find_nearest_open_land(gx, gy, 12) {
                    self.units[i].x = wx as f32 + 0.5;
                    self.units[i].y = wy as f32 + 0.5;
                    self.units[i].target_x = wx as f32 + 0.5;
                    self.units[i].target_y = wy as f32 + 0.5;
                    self.units[i].stuck_ticks = 0;
                    self.units[i].detour_ticks = 0;
                }
            }
        }
    }

    /// Takes somebody out of this world, with all they have on them, to go to another.
    pub fn take_out(&mut self, unit_id: u32) -> Option<Unit> {
        let at = self.units.iter().position(|u| u.id == unit_id)?;
        Some(self.units.remove(at))
    }

    /// Puts somebody who's come from another world in this one near `(x, y)`, with all they have on
    /// them. (Ids are each world's own, so they and their things are given new ones.)
    pub fn bring_in(&mut self, mut unit: Unit, x: usize, y: usize) -> Option<u32> {
        if self.units.len() >= MAX_UNITS {
            return None;
        }
        let (gx, gy) = crate::agent::find_walkable_tile(self, (x, y))?;
        let mut new_id = |old: u32, ids: &mut Vec<(u32, u32)>| {
            let id = self.next_custom_id;
            self.next_custom_id = self.next_custom_id.saturating_add(1);
            ids.push((old, id));
            id
        };
        let mut ids = Vec::new();
        for it in &mut unit.custom_items {
            it.id = new_id(it.id, &mut ids);
        }
        let now = |old: u32| ids.iter().find(|i| i.0 == old).map(|i| i.1);
        unit.held_item_id = unit.held_item_id.and_then(now);
        unit.worn = unit.worn.map(|id| now(id).unwrap_or(0));
        unit.id = self.next_unit_id;
        self.next_unit_id += 1;
        (unit.x, unit.y) = (gx as f32 + 0.5, gy as f32 + 0.5);
        (unit.target_x, unit.target_y) = (unit.x, unit.y);
        (unit.inside_home, unit.seat, unit.kingdom_id, unit.active_anim) = (None, None, None, None);
        (unit.home_activity, unit.home_timer) = ("", 0);
        (unit.chop_ticks, unit.hold_ticks, unit.stuck_ticks, unit.detour_ticks) = (0, 0, 0, 0);
        let id = unit.id;
        self.units.push(unit);
        Some(id)
    }

    pub fn spawn_unit(&mut self, race: Race, x: f32, y: f32, mut traits: Traits) -> Option<u32> {
        if self.units.len() >= MAX_UNITS {
            return None;
        }
        let gx = x.clamp(1.0, (WORLD_W - 2) as f32) as usize;
        let gy = y.clamp(1.0, (WORLD_H - 2) as f32) as usize;
        if !self.tile(gx, gy).is_land_walkable() {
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
            inventory: Inventory::default(),
            action_cooldown: 10,
            attack_flash: 0,
            stuck_ticks: 0,
            detour_ticks: 0,
            chop_ticks: 0,
            inside_home: None,
            home_room_x: 0.50,
            home_room_y: 0.80,
            home_target_x: 0.50,
            home_target_y: 0.56,
            home_timer: 140,
            home_activity: "",
            wood: 0,
            stone: 0,
            has_boat: false,
            hold_ticks: 0,
            chill_mode: false,
            agent_controlled: false,
            own_mind: false,
            who: String::new(),
            custom_items: Vec::new(),
            held_item_id: None,
            worn: [0; 3],
            cars: 0,
            driving: 0,
            pets: Vec::new(),
            pet_out: 0,
            active_anim: None,
            emotion: "happy".to_string(),
            avatar_art: None,
            avatar_frames: Vec::new(),
            avatar_fps: 0,
            seat: None,
            drinks: 0,
            drink_at: 0,
            out_until: 0,
            last_drink: 0,
            smoke_until: 0,
            playing: None,
            journal: Vec::new(),
            stroll: Default::default(),
        });
        Some(id)
    }

    pub fn validate_hold_style(raw: &str, category: &str) -> Result<String, String> {
        let trimmed = raw.trim().to_ascii_lowercase();
        if trimmed.is_empty() {
            return Ok(match category {
                "weapon" => "sword",
                "tool" => "tool",
                "armor" => "wear_hat",
                _ => "mascot",
            }
            .to_string());
        }
        match trimmed.as_str() {
            "sword" | "tool" | "torch" | "mascot" | "shield" | "wear_hat" => Ok(trimmed),
            other => Err(format!(
                "Invalid hold_style '{}'. Allowed: sword, tool, torch, mascot, shield, wear_hat",
                other
            )),
        }
    }

    /// Crafts or stacks an AI-designed pixel-art custom item into a unit's Minecraft-style inventory grid,
    /// optionally equipping it immediately into the unit's 1 active hand slot, with optional Dragon-grade animation.
    /// Automatically rolls a rarity tier (Common 50%, Uncommon 39%, Epic 10%, Legendary 1%) and prefixes weapon names.
    #[allow(clippy::too_many_arguments)]
    pub fn give_custom_item(
        &mut self,
        unit_idx: usize,
        name: String,
        category: String,
        description: String,
        qty: u16,
        art: String,
        hold_style: String,
        equip: bool,
        anim_frames: Vec<String>,
        anim_fps: u8,
        anim_motion: String,
    ) -> Result<u32, String> {
        self.give_custom_item_with_rarity(
            unit_idx,
            name,
            category,
            description,
            qty,
            art,
            hold_style,
            equip,
            anim_frames,
            anim_fps,
            anim_motion,
            None,
        )
    }

    /// Same as `give_custom_item`, optionally preserving a specific `ItemRarity` instead of rolling a new one.
    #[allow(clippy::too_many_arguments)]
    pub fn give_custom_item_with_rarity(
        &mut self,
        unit_idx: usize,
        name: String,
        category: String,
        description: String,
        qty: u16,
        art: String,
        hold_style: String,
        equip: bool,
        anim_frames: Vec<String>,
        anim_fps: u8,
        anim_motion: String,
        fixed_rarity: Option<ItemRarity>,
    ) -> Result<u32, String> {
        let clean_name: String = name.trim().chars().take(32).collect();
        if clean_name.is_empty() {
            return Err("Custom item requires a non-empty 'name'".to_string());
        }
        let raw_cat = category.trim().to_ascii_lowercase();
        let building_cats = [
            "building", "house", "structure", "villa", "castle", "tower", "mansion", "barn",
            "cottage", "hall", "shop",
        ];
        if building_cats.contains(&raw_cat.as_str()) {
            return Err(
                "Buildings cannot be placed in inventory — build them on the map with kind: 'structure' (footprint 2..=4, with exterior art + interior_art)!"
                    .to_string(),
            );
        }
        let name_lower = clean_name.to_ascii_lowercase();
        let name_words: Vec<&str> = name_lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let building_words = [
            "house", "cottage", "mansion", "castle", "villa", "building", "barn", "fortress",
            "palace", "cabin", "shack", "tower", "tavern", "inn", "warehouse", "temple",
        ];
        let handheld_qualifiers = [
            "mini", "tiny", "toy", "model", "blueprint", "key", "plush", "plushie", "card",
            "scroll", "painting", "charm", "figurine", "doll", "map", "plan", "badge", "ring",
            "book", "sign", "lamp", "lantern", "mug", "cup",
        ];
        if name_words.iter().any(|w| building_words.contains(w))
            && !name_words.iter().any(|w| handheld_qualifiers.contains(w))
        {
            return Err(format!(
                "'{}' is a building and cannot be placed in inventory — build it on the map with kind: 'structure' (footprint 2..=4, with exterior art + interior_art)!",
                clean_name
            ));
        }
        let clean_cat: String = {
            match raw_cat.as_str() {
                "tool" | "weapon" | "armor" | "food" | "decor" | "artifact" | "mascot" => raw_cat,
                _ => "artifact".to_string(),
            }
        };
        let clean_hold = Self::validate_hold_style(&hold_style, &clean_cat)?;
        let clean_desc: String = description.trim().chars().take(120).collect();
        let clean_art = art.trim().to_string();
        let (clean_frames, clean_fps) =
            crate::pixel_art::validate_animation_frames(&clean_art, &anim_frames, anim_fps, false)?;
        let clean_motion = crate::pixel_art::validate_anim_motion(&anim_motion)?;
        let add_qty = qty.clamp(1, 64);

        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }

        let rarity = fixed_rarity.unwrap_or_else(|| ItemRarity::roll(&mut self.rng));
        let final_name =
            format_item_name_with_rarity(&clean_name, &clean_cat, &clean_hold, rarity);
        // (Things with a price in town aren't to be made out of nothing: they can be auctioned.)
        if fixed_rarity.is_none() && crate::village::auction::has_a_price(&clean_name) && crate::village::auction::shop_at(self).is_some() {
            return Err(format!("'{}' is something that's sold in town: buy one there, or give yours a name of its own.", clean_name));
        }
        if fixed_rarity.is_none()
            && crate::village::gun_shop::is_his(&final_name)
            && crate::village::gun_shop::shop_at(self).is_some()
        {
            return Err(format!(
                "'{}' is one of the things Hillbilly Harry sells: buy it at the Gun Shop, or give yours a name of its own.",
                clean_name
            ));
        }

        if let Some(existing) = self.units[unit_idx]
            .custom_items
            .iter_mut()
            .find(|it| it.name.eq_ignore_ascii_case(&final_name) && it.rarity == rarity)
        {
            existing.qty = existing.qty.saturating_add(add_qty).min(64);
            existing.art = clean_art;
            existing.hold_style = clean_hold;
            existing.anim_frames = clean_frames;
            existing.anim_fps = clean_fps;
            existing.anim_motion = clean_motion;
            if !clean_desc.is_empty() {
                existing.description = clean_desc;
            }
            existing.category = clean_cat.clone();
            existing.abilities = crate::combat::assign_weapon_abilities(
                &existing.name,
                &existing.category,
                &existing.hold_style,
                existing.rarity,
                existing.id as u64,
            );
            let eid = existing.id;
            if equip {
                self.units[unit_idx].held_item_id = Some(eid);
            }
            return Ok(eid);
        }

        if self.units[unit_idx].custom_items.len() >= MAX_CUSTOM_ITEMS_PER_UNIT {
            return Err(format!(
                "Inventory full (max {} custom item slots)",
                MAX_CUSTOM_ITEMS_PER_UNIT
            ));
        }

        let id = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);
        let abilities = crate::combat::assign_weapon_abilities(
            &final_name,
            &clean_cat,
            &clean_hold,
            rarity,
            id as u64,
        );
        self.units[unit_idx].custom_items.push(CustomItem {
            id,
            name: final_name,
            category: clean_cat,
            description: clean_desc,
            qty: add_qty,
            art: clean_art,
            hold_style: clean_hold,
            anim_frames: clean_frames,
            anim_fps: clean_fps,
            anim_motion: clean_motion,
            rarity,
            abilities,
        });
        if equip || self.units[unit_idx].held_item_id.is_none() {
            self.units[unit_idx].held_item_id = Some(id);
        }
        Ok(id)
    }

    /// Equips (or unequips when `item_name` is None/empty) a custom item from the unit's inventory
    /// into their single active hand slot.
    pub fn equip_custom_item(
        &mut self,
        unit_idx: usize,
        item_name: Option<&str>,
    ) -> Result<Option<u32>, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let Some(name) = item_name.map(str::trim).filter(|s| !s.is_empty()) else {
            self.units[unit_idx].held_item_id = None;
            return Ok(None);
        };
        let found = self.units[unit_idx]
            .custom_items
            .iter()
            .find(|it| it.name.eq_ignore_ascii_case(name))
            .or_else(|| {
                self.units[unit_idx]
                    .custom_items
                    .iter()
                    .find(|it| item_name_matches(&it.name, name))
            })
            .map(|it| it.id)
            .ok_or_else(|| format!("Item '{}' not found in inventory", name))?;
        // Armour is put on, not held.
        if crate::village::gun_shop::wear(&mut self.units[unit_idx], found) {
            return Ok(Some(found));
        }
        self.units[unit_idx].held_item_id = Some(found);
        Ok(Some(found))
    }

    /// Sets or stops a character's active emote/pose animation (`dance`, `jump`, `yoga`, `wave`, `spin`, `high_five`, `hug`, `bow`, `toast`, `spar`, `cheer`, `custom`, `stop`).
    #[allow(clippy::too_many_arguments)]
    pub fn set_unit_animation(
        &mut self,
        unit_idx: usize,
        style: &str,
        name: Option<&str>,
        speed: Option<u8>,
        amp_y: Option<u8>,
        tilt_deg: Option<u8>,
        squash: Option<u8>,
        duration_secs: Option<u16>,
        loop_forever: bool,
    ) -> Result<Option<UnitAnim>, String> {
        self.set_unit_animation_ex(
            unit_idx,
            style,
            name,
            speed,
            amp_y,
            tilt_deg,
            squash,
            None,
            None,
            duration_secs,
            loop_forever,
        )
    }

    /// Extended animation setter supporting forward `lunge_x` (0..=12 px) and optional `target_unit_id`
    /// so paired agent interactions lean/bump smoothly toward each other.
    #[allow(clippy::too_many_arguments)]
    pub fn set_unit_animation_ex(
        &mut self,
        unit_idx: usize,
        style: &str,
        name: Option<&str>,
        speed: Option<u8>,
        amp_y: Option<u8>,
        tilt_deg: Option<u8>,
        squash: Option<u8>,
        lunge_x: Option<u8>,
        target_unit_id: Option<u32>,
        duration_secs: Option<u16>,
        loop_forever: bool,
    ) -> Result<Option<UnitAnim>, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let anim = match UnitAnim::from_params(
            style,
            name,
            speed,
            amp_y,
            tilt_deg,
            squash,
            duration_secs,
            loop_forever,
        )? {
            Some(a) => Some(a.with_lunge(lunge_x, target_unit_id)?),
            None => None,
        };
        self.units[unit_idx].active_anim = anim.clone();
        if let Some(ref a) = anim {
            self.units[unit_idx].emotion = match a.style.as_str() {
                "dance" | "jump" | "spin" | "high_five" | "cheer" | "toast" => "excited".to_string(),
                "hug" => "love".to_string(),
                "yoga" => "chill".to_string(),
                "wave" | "bow" => "happy".to_string(),
                "spar" => "focused".to_string(),
                _ => self.units[unit_idx].emotion.clone(),
            };
        }
        Ok(anim)
    }

    /// Validates a character's emotion/expression string.
    pub fn validate_emotion(raw: &str) -> Result<String, String> {
        let e = raw.trim().to_ascii_lowercase();
        if e.is_empty() || e == "neutral" {
            return Ok("happy".to_string());
        }
        match e.as_str() {
            "happy" | "excited" | "chill" | "love" | "proud" | "sleepy" | "focused"
            | "surprised" | "sad" | "angry" => Ok(e),
            other => Err(format!(
                "Invalid emotion '{}'. Allowed: happy, excited, chill, love, proud, sleepy, focused, surprised, sad, angry",
                other
            )),
        }
    }

    /// Sets a character's visible facial expression & floating emote badge.
    pub fn set_unit_emotion(&mut self, unit_idx: usize, emotion: &str) -> Result<String, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let clean = Self::validate_emotion(emotion)?;
        self.units[unit_idx].emotion = clean.clone();
        Ok(clean)
    }

    /// Ports or updates an AI character's custom pixel-art avatar (replacing the generic random preset).
    /// Passing `None`, `""`, `"default"`, or `"reset"` clears back to the standard race sprite.
    pub fn set_unit_avatar(
        &mut self,
        unit_idx: usize,
        art: Option<&str>,
        extra_frames: &[String],
        fps: u8,
    ) -> Result<Option<(usize, usize, usize, u8)>, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let trimmed = art.map(str::trim).unwrap_or("");
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("default")
            || trimmed.eq_ignore_ascii_case("reset")
            || trimmed.eq_ignore_ascii_case("none")
        {
            self.units[unit_idx].avatar_art = None;
            self.units[unit_idx].avatar_frames.clear();
            self.units[unit_idx].avatar_fps = 0;
            return Ok(None);
        }
        let (parsed, clean_frames, clean_fps) =
            crate::pixel_art::validate_avatar_art(trimmed, extra_frames, fps)?;
        let total_frames = 1 + clean_frames.len();
        let u_name = self.units[unit_idx].name.clone();
        let u_x = self.units[unit_idx].x;
        let u_y = self.units[unit_idx].y;
        self.units[unit_idx].avatar_art = Some(trimmed.to_string());
        self.units[unit_idx].avatar_frames = clean_frames;
        self.units[unit_idx].avatar_fps = clean_fps;
        self.push_event(format!(
            "* {} ported a custom {}x{} avatar!",
            u_name, parsed.width, parsed.height
        ));
        self.blasts.push(BlastEffect {
            x: u_x,
            y: u_y,
            max_radius: 2.0,
            age: 0.0,
            duration: 0.30,
            color: [164, 224, 255],
        });
        Ok(Some((parsed.width, parsed.height, total_frames, clean_fps)))
    }

    /// Pushes an authoritative chat message from an AI agent character into the persistent world chat log.
    pub fn push_chat_message(
        &mut self,
        unit_idx: usize,
        target_name: Option<&str>,
        raw_text: &str,
    ) -> Result<ChatMessage, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let clean_text: String = raw_text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(crate::agent::MAX_SAY_LENGTH)
            .collect();
        if clean_text.is_empty() {
            return Err("Chat message text cannot be empty".to_string());
        }
        let clean_target: String = target_name
            .map(str::trim)
            .unwrap_or("")
            .chars()
            .take(32)
            .collect();
        let speaker_id = self.units[unit_idx].id;
        let speaker_name = self.units[unit_idx].name.clone();
        let id = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);
        let clock_hhmm = crate::agent::format_hhmm(self.clock_minute_of_day());
        let msg = ChatMessage {
            id,
            speaker_id,
            speaker_name: speaker_name.clone(),
            target_name: clean_target.clone(),
            text: clean_text.clone(),
            clock_hhmm,
            created_tick: self.tick_count,
        };
        self.chat_messages.push(msg.clone());
        if self.chat_messages.len() > MAX_CHAT_MESSAGES {
            let excess = self.chat_messages.len() - MAX_CHAT_MESSAGES;
            self.chat_messages.drain(0..excess);
        }
        if clean_target.is_empty() {
            self.push_event(format!("{} says: \"{}\"", speaker_name, clean_text));
        } else {
            self.push_event(format!(
                "{} -> {}: \"{}\"",
                speaker_name, clean_target, clean_text
            ));
        }
        Ok(msg)
    }

    /// Transfers 1 unit of a custom item directly from `from_idx`'s inventory to `to_idx`'s 4x4 inventory.
    pub fn transfer_item(
        &mut self,
        from_idx: usize,
        to_idx: usize,
        item_name: &str,
    ) -> Result<String, String> {
        if from_idx >= self.units.len() || to_idx >= self.units.len() {
            return Err("Character not found".to_string());
        }
        if from_idx == to_idx {
            return Err("Cannot give an item to yourself".to_string());
        }
        let wanted = item_name.trim();
        if wanted.is_empty() {
            return Err("Item name cannot be empty".to_string());
        }
        let pos = self.units[from_idx]
            .custom_items
            .iter()
            .position(|it| it.name.eq_ignore_ascii_case(wanted))
            .or_else(|| {
                self.units[from_idx]
                    .custom_items
                    .iter()
                    .position(|it| item_name_matches(&it.name, wanted))
            })
            .ok_or_else(|| format!("Item '{}' not found in sender's inventory", wanted))?;

        let sample = self.units[from_idx].custom_items[pos].clone();
        // Check recipient space before mutating sender
        let target_existing = self.units[to_idx]
            .custom_items
            .iter()
            .position(|it| it.name.eq_ignore_ascii_case(&sample.name) && it.rarity == sample.rarity);
        if target_existing.is_none()
            && self.units[to_idx].custom_items.len() >= MAX_CUSTOM_ITEMS_PER_UNIT
        {
            return Err(format!(
                "{}'s 4x4 inventory is full (max {} slots)",
                self.units[to_idx].name, MAX_CUSTOM_ITEMS_PER_UNIT
            ));
        }

        // Decrement/remove from sender
        let removed_id = sample.id;
        if self.units[from_idx].custom_items[pos].qty > 1 {
            self.units[from_idx].custom_items[pos].qty -= 1;
        } else {
            self.units[from_idx].custom_items.remove(pos);
            if self.units[from_idx].held_item_id == Some(removed_id) {
                self.units[from_idx].held_item_id = None;
            }
        }

        // Stack or insert into recipient
        if let Some(ti) = target_existing {
            let slot = &mut self.units[to_idx].custom_items[ti];
            slot.qty = slot.qty.saturating_add(1).min(64);
        } else {
            let new_id = self.next_custom_id;
            self.next_custom_id = self.next_custom_id.saturating_add(1);
            let mut copy = sample.clone();
            copy.id = new_id;
            copy.qty = 1;
            self.units[to_idx].custom_items.push(copy);
        }
        Ok(sample.name)
    }

    /// Spawns an ephemeral on-the-spot animated pixel-art VFX (`8x8`–`16x16` recommended, 1..=15s).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_world_fx(
        &mut self,
        actor_idx: usize,
        target_idx: Option<usize>,
        placement_raw: &str,
        motion_raw: &str,
        art_expr: &str,
        extra_frames: &[String],
        fps: u8,
        duration_secs: Option<u16>,
    ) -> Result<WorldFx, String> {
        if actor_idx >= self.units.len() {
            return Err("Actor character not found".to_string());
        }
        let placement = crate::pixel_art::validate_vfx_placement(placement_raw)?;
        let motion = crate::pixel_art::validate_vfx_motion(motion_raw, &placement)?;
        let (_base, clean_frames, clean_fps) =
            crate::pixel_art::validate_vfx_art(art_expr, extra_frames, fps)?;

        let actor = &self.units[actor_idx];
        let target = target_idx.and_then(|ti| self.units.get(ti));
        let (x, y) = if actor.inside_home.is_some() {
            (actor.home_room_x, actor.home_room_y)
        } else {
            (actor.x, actor.y)
        };
        let (to_x, to_y) = if let Some(t) = target {
            if actor.inside_home.is_some() && t.inside_home == actor.inside_home {
                (t.home_room_x, t.home_room_y)
            } else if actor.inside_home.is_none() && t.inside_home.is_none() {
                (t.x, t.y)
            } else {
                (x, y)
            }
        } else {
            (x, y)
        };

        let secs = duration_secs.unwrap_or(4).clamp(1, 15);
        let total_ticks = secs.saturating_mul(20); // 20 ticks/sec at 1x
        let id = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);

        let fx = WorldFx {
            id,
            actor_id: actor.id,
            target_id: target.map(|t| t.id),
            x,
            y,
            to_x,
            to_y,
            inside_home: actor.inside_home,
            placement,
            motion,
            art: art_expr.trim().to_string(),
            anim_frames: clean_frames,
            anim_fps: clean_fps,
            total_ticks,
            remaining_ticks: total_ticks,
        };
        self.world_fx.push(fx.clone());
        if self.world_fx.len() > MAX_WORLD_FX {
            let excess = self.world_fx.len() - MAX_WORLD_FX;
            self.world_fx.drain(0..excess);
        }
        Ok(fx)
    }

    /// Records a structured agent-to-agent interaction in the persistent social feed (`GET /social`).
    pub fn record_interaction(
        &mut self,
        from_name: &str,
        to_name: &str,
        action: &str,
        text: &str,
        gave_item: &str,
    ) -> InteractionEvent {
        let id = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);
        let ev = InteractionEvent {
            id,
            created_tick: self.tick_count,
            from_name: from_name.trim().chars().take(32).collect(),
            to_name: to_name.trim().chars().take(32).collect(),
            action: action.trim().chars().take(32).collect(),
            text: text.trim().chars().take(crate::agent::MAX_SAY_LENGTH).collect(),
            gave_item: gave_item.trim().chars().take(32).collect(),
        };
        self.interactions.push(ev.clone());
        if self.interactions.len() > MAX_INTERACTIONS {
            let excess = self.interactions.len() - MAX_INTERACTIONS;
            self.interactions.drain(0..excess);
        }
        let summary = if !ev.gave_item.is_empty() && !ev.to_name.is_empty() {
            format!("{} gave {} to {} ({})", ev.from_name, ev.gave_item, ev.to_name, ev.action)
        } else if !ev.to_name.is_empty() {
            format!("{} did '{}' with {}", ev.from_name, ev.action, ev.to_name)
        } else {
            format!("{} performed '{}'", ev.from_name, ev.action)
        };
        self.push_event(summary);
        ev
    }

    /// Returns the enterable custom house (with non-empty `interior_art`) at tile `(x, y)`, if any.
    pub fn custom_house_at(&self, x: usize, y: usize) -> Option<&CustomStructure> {
        self.custom_structures
            .iter()
            .rev()
            .find(|s| s.x == x && s.y == y && !s.interior_art.is_empty())
    }

    /// Returns redwood tree anchor tiles matching Edward's `2x2`-cell layout (no central village
    /// exclusion ellipse, since `village.rs` places the 4 square corner redwoods and interior
    /// groves intentionally and keeps every tree clear of lots, streets, and standing decor).
    pub fn tree_anchor_positions(&self) -> Vec<(usize, usize)> {
        let mut anchors: Vec<(usize, usize)> = Vec::new();
        for gy in 0..WORLD_H {
            for gx in 0..WORLD_W {
                let idx = gy * WORLD_W + gx;
                if self.tiles[idx] != TileKind::Forest || self.buildings[idx] != BuildingKind::None
                {
                    continue;
                }
                let is_primary = (gx % 2 == 0) && (gy % 2 == 0);
                if !is_primary {
                    let px = gx & !1;
                    let py = gy & !1;
                    if self.tiles[py * WORLD_W + px] == TileKind::Forest {
                        continue;
                    }
                }
                let near_custom = self.custom_structures.iter().any(|cs| {
                    let rad = (cs.footprint as isize).max(2);
                    (cs.x as isize - gx as isize).abs() <= rad
                        && (cs.y as isize - gy as isize).abs() <= rad
                });
                if near_custom {
                    continue;
                }
                anchors.push((gx, gy));
            }
        }
        anchors
    }

    /// Unified 2-state occupancy check on the World Plane (Plane 0):
    /// `Ground` = dry land with no built-in building and no custom structure footprint.
    /// `Occupied` = water/mountain/lava, built-in building/lock, or another custom structure's footprint.
    pub fn world_plane_cell(
        &self,
        x: usize,
        y: usize,
        exclude_custom_id: Option<u32>,
    ) -> CellState {
        if x < 2 || y < 2 || x >= WORLD_W - 2 || y >= WORLD_H - 2 {
            return CellState::Occupied;
        }
        let idx = y * WORLD_W + x;
        if !self.tiles[idx].is_land_walkable() {
            return CellState::Occupied;
        }
        if self.buildings[idx] != BuildingKind::None || self.building_lock[idx] > 0 {
            return CellState::Occupied;
        }
        for cs in &self.custom_structures {
            if Some(cs.id) == exclude_custom_id {
                continue;
            }
            if let Some((x0, y0, x1, y1)) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint) {
                if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                    return CellState::Occupied;
                }
            }
        }
        CellState::Ground
    }

    /// True iff EVERY tile in the `(2*fp) x (2*fp)` footprint rectangle at `(x, y)` is `CellState::Ground`.
    pub fn is_world_rect_ground(
        &self,
        x: usize,
        y: usize,
        footprint: u8,
        exclude_custom_id: Option<u32>,
    ) -> bool {
        let Some((x0, y0, x1, y1)) = custom_structure_tile_rect(x, y, footprint) else {
            return false;
        };
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if self.world_plane_cell(tx, ty, exclude_custom_id) != CellState::Ground {
                    return false;
                }
                // (Nor on land that's for sale, or somebody's.)
                if crate::village::land::keeps_off(self, tx, ty) {
                    return false;
                }
            }
        }
        true
    }

    /// Finds the nearest `(nx, ny)` where the entire `(2*fp) x (2*fp)` rectangle is `CellState::Ground`.
    pub fn find_nearest_ground_rect(
        &self,
        cx: usize,
        cy: usize,
        footprint: u8,
        exclude_custom_id: Option<u32>,
        max_radius: isize,
    ) -> Option<(usize, usize)> {
        if self.is_world_rect_ground(cx, cy, footprint, exclude_custom_id) {
            return Some((cx, cy));
        }
        for r in 1..=max_radius {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx < 2 || ny < 2 || nx >= (WORLD_W as isize - 2) || ny >= (WORLD_H as isize - 2)
                    {
                        continue;
                    }
                    let (ux, uy) = (nx as usize, ny as usize);
                    if self.is_world_rect_ground(ux, uy, footprint, exclude_custom_id) {
                        return Some((ux, uy));
                    }
                }
            }
        }
        None
    }

    /// Derives the unified 2-state `Ground` vs `Occupied` plane for an enterable custom house's interior.
    /// Most things (outer walls, dark outlines, beds, fireplaces, bookshelves) are `Occupied`;
    /// only the dominant interior floor (and bottom-center doorway/mat) is `Ground`.
    pub fn interior_plane(&self, hx: usize, hy: usize) -> Option<PlaneGrid> {
        let cs = self.custom_house_at(hx, hy)?;
        if cs.has_detailed_rooms() {
            if let Some(plane) = crate::village_interiors::village_interior_plane(cs.rooms()) {
                return Some(plane.clone());
            }
        }
        let art = crate::pixel_art::parse_pixel_art(
            &cs.interior_art,
            crate::pixel_art::MAX_STRUCT_ART_DIM,
        )
        .ok()?;
        let w = art.width;
        let h = art.height;
        if w < 4 || h < 4 {
            return None;
        }

        // Find dominant interior floor color in the inner room (ignoring outer walls and near-black outlines)
        let mut color_counts: Vec<([u8; 3], usize)> = Vec::new();
        let x_lo = (w / 6).max(1);
        let x_hi = (w - x_lo).min(w - 1);
        let y_lo = (h / 6).max(1);
        let y_hi = (h - y_lo).min(h - 1);
        for py in y_lo..y_hi {
            for px in x_lo..x_hi {
                let p = art.pixels[py * w + px];
                if p[3] == 0 {
                    continue;
                }
                let luma = p[0] as u16 + p[1] as u16 + p[2] as u16;
                if luma < 110 {
                    continue; // dark walls/outlines are Occupied, never dominant floor
                }
                let rgb = [p[0], p[1], p[2]];
                if let Some(entry) = color_counts.iter_mut().find(|(c, _)| {
                    (c[0] as i16 - rgb[0] as i16).abs()
                        + (c[1] as i16 - rgb[1] as i16).abs()
                        + (c[2] as i16 - rgb[2] as i16).abs()
                        <= 18
                }) {
                    entry.1 += 1;
                } else {
                    color_counts.push((rgb, 1));
                }
            }
        }
        let floor_rgb = color_counts
            .into_iter()
            .max_by_key(|(_, cnt)| *cnt)
            .map(|(rgb, _)| rgb)
            .unwrap_or([200, 160, 110]);

        // Default everything to Occupied; only matching interior floor & open doorway are Ground
        let mut cells = vec![CellState::Occupied; w * h];
        let door_lo = (w / 2).saturating_sub((w / 8).max(1));
        let door_hi = (w / 2 + (w / 8).max(1)).min(w - 1);
        let mut ground_count = 0usize;

        for py in 1..(h - 1) {
            for px in 1..(w - 1) {
                let p = art.pixels[py * w + px];
                if p[3] == 0 {
                    continue;
                }
                let dist = (p[0] as i16 - floor_rgb[0] as i16).abs()
                    + (p[1] as i16 - floor_rgb[1] as i16).abs()
                    + (p[2] as i16 - floor_rgb[2] as i16).abs();
                let is_floor = dist <= 42;
                let is_doorway = py >= h.saturating_sub(3)
                    && px >= door_lo
                    && px <= door_hi
                    && (p[0] as u16 + p[1] as u16 + p[2] as u16) > 110;
                if is_floor || is_doorway {
                    cells[py * w + px] = CellState::Ground;
                    ground_count += 1;
                }
            }
        }

        // Safety fallback: if stylized interior art has <12% floor, keep a small center strip Ground
        if ground_count * 100 < (w * h) * 12 {
            for py in (h / 3)..((h * 4) / 5) {
                for px in (w / 3)..((w * 2) / 3) {
                    cells[py * w + px] = CellState::Ground;
                }
            }
        }

        Some(PlaneGrid {
            width: w,
            height: h,
            cells,
        })
    }

    /// Places or updates an AI-designed pixel-art structure, house, statue, pet, or mascot on the world map.
    /// Enforces the unified `Ground` vs `Occupied` rule so buildings NEVER overlap each other.
    #[allow(clippy::too_many_arguments)]
    pub fn place_custom_structure(
        &mut self,
        creator: String,
        name: String,
        raw_x: usize,
        raw_y: usize,
        footprint: u8,
        art: String,
        anim_frames: Vec<String>,
        anim_fps: u8,
        anim_motion: String,
        interior_art: Option<String>,
    ) -> Result<u32, String> {
        let clean_name: String = name.trim().chars().take(36).collect();
        if clean_name.is_empty() {
            return Err("Custom structure requires a non-empty 'name'".to_string());
        }
        let clean_creator: String = creator.trim().chars().take(32).collect();
        let clean_art = art.trim().to_string();
        let (clean_frames, clean_fps) =
            crate::pixel_art::validate_animation_frames(&clean_art, &anim_frames, anim_fps, true)?;
        let clean_motion = crate::pixel_art::validate_anim_motion(&anim_motion)?;
        let clean_interior = match interior_art {
            Some(raw) if !raw.trim().is_empty() => {
                let trimmed = raw.trim().to_string();
                let parsed_int = crate::pixel_art::validate_creation_art(&trimmed, true)
                    .map_err(|e| format!("interior_art invalid: {}", e))?;
                if let Ok(parsed_ext) = crate::pixel_art::validate_creation_art(&clean_art, true) {
                    if parsed_int.pixels == parsed_ext.pixels
                        && parsed_int.width == parsed_ext.width
                        && parsed_int.height == parsed_ext.height
                    {
                        return Err(
                            "interior_art cannot be identical to exterior art — draw a top-down cutaway room inside (outer walls, bottom-center doorway, warm floor, and furniture)!"
                                .to_string(),
                        );
                    }
                }
                trimmed
            }
            _ => String::new(),
        };
        let fp = footprint.clamp(1, 4);

        // Strictly enforce that houses/buildings MUST design an interior_art cutaway and have footprint >= 2!
        let name_lower = clean_name.to_ascii_lowercase();
        let words: Vec<&str> = name_lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let house_words = [
            "house", "home", "cottage", "cabin", "villa", "mansion", "castle", "tower", "tavern",
            "inn", "shop", "store", "barn", "hall", "temple", "palace", "fortress", "hut", "shack",
            "lodge", "studio", "library", "bakery", "cafe", "office", "base", "hq", "shed",
            "workshop", "forge", "building", "palace", "manor", "bungalow",
        ];
        let outdoor_prop_words = [
            "statue", "monument", "fountain", "tree", "mascot", "pet", "cat", "dog", "bird",
            "slime", "dragon", "garden", "pond", "bridge", "sign", "arch", "campfire", "bench",
            "well", "rock", "crystal", "flag", "banner", "flower", "bush", "fence", "post",
            "lantern", "lamp", "torch", "mailbox", "totem", "obelisk",
        ];
        let is_house_or_building = words.iter().any(|w| house_words.contains(w))
            || (fp >= 2 && !words.iter().any(|w| outdoor_prop_words.contains(w)));
        if is_house_or_building && clean_interior.is_empty() {
            return Err(format!(
                "Building '{}' MUST include 'interior_art' (a top-down cutaway room with outer walls, bottom-center doorway, warm floor, and furniture) so players can click the house to view inside!",
                clean_name
            ));
        }
        if words.iter().any(|w| house_words.contains(w)) && fp < 2 {
            return Err(format!(
                "House/building '{}' is too small (footprint: 1). Use footprint 2 (cottage), 3 (standard house — recommended), or 4 (grand villa)!",
                clean_name
            ));
        }

        // Check if updating an existing structure owned by same creator + name (exclude its own footprint)
        let existing_id = self
            .custom_structures
            .iter()
            .find(|s| {
                s.creator.eq_ignore_ascii_case(&clean_creator)
                    && s.name.eq_ignore_ascii_case(&clean_name)
            })
            .map(|s| s.id);

        // Enforce unified Ground vs Occupied rule: every tile in the (2*fp)x(2*fp) footprint MUST be Ground!
        let cx = raw_x.clamp(2 + fp as usize, WORLD_W - 3 - fp as usize);
        let cy = raw_y.clamp(2 + (2 * fp as usize), WORLD_H - 3);
        let (x, y) = self
            .find_nearest_ground_rect(cx, cy, fp, existing_id, 30)
            .ok_or_else(|| {
                format!(
                    "No unobstructed Ground space (need {}x{} clear Ground tiles) near ({}, {})",
                    fp * 2,
                    fp * 2,
                    cx,
                    cy
                )
            })?;

        // Clear any trees and town decor inside the newly occupied footprint so nothing pokes through roofs
        if let Some((x0, y0, x1, y1)) = custom_structure_tile_rect(x, y, fp) {
            for ty in y0..=y1 {
                for tx in x0..=x1 {
                    let tidx = ty * WORLD_W + tx;
                    if self.tiles[tidx] == TileKind::Forest || self.tiles[tidx].is_decor() {
                        self.tiles[tidx] = TileKind::Plains;
                        self.resource_hp[tidx] = 0;
                    }
                }
            }
        }

        // Allow same creator to update/move their own named structure
        if let Some(eid) = existing_id {
            if let Some(existing) = self.custom_structures.iter_mut().find(|s| s.id == eid) {
                let (old_x, old_y) = (existing.x, existing.y);
                existing.x = x;
                existing.y = y;
                existing.footprint = fp;
                existing.art = clean_art;
                existing.anim_frames = clean_frames;
                existing.anim_fps = clean_fps;
                existing.anim_motion = clean_motion;
                existing.interior_art = clean_interior;
                if (old_x, old_y) != (x, y) {
                    for u in &mut self.units {
                        if u.inside_home == Some((old_x, old_y)) {
                            u.inside_home = Some((x, y));
                        }
                    }
                    for wi in &mut self.world_items {
                        if let Some((hx, hy, rx, ry)) = wi.inside_home {
                            if (hx, hy) == (old_x, old_y) {
                                wi.inside_home = Some((x, y, rx, ry));
                                wi.x = x as f32 + 0.5;
                                wi.y = y as f32 + 0.5;
                            }
                        }
                    }
                }
                return Ok(eid);
            }
        }

        if self.custom_structures.len() >= MAX_CUSTOM_STRUCTURES {
            return Err(format!(
                "World reached maximum of {} custom structures",
                MAX_CUSTOM_STRUCTURES
            ));
        }

        let id = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);
        self.custom_structures.push(CustomStructure {
            id,
            name: clean_name,
            creator: clean_creator,
            x,
            y,
            footprint: fp,
            art: clean_art,
            anim_frames: clean_frames,
            anim_fps: clean_fps,
            anim_motion: clean_motion,
            interior_art: clean_interior,
        });
        Ok(id)
    }

    /// Drops or places an item from a character's inventory into the outside world OR inside an enterable house.
    /// Uses the unified `Ground` vs `Occupied` plane so items always land on valid open `Ground` space.
    pub fn drop_or_place_item(
        &mut self,
        unit_idx: usize,
        item_name: &str,
        x_opt: Option<f32>,
        y_opt: Option<f32>,
        inside_home: Option<(usize, usize, f32, f32)>,
    ) -> Result<u32, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let target_name = item_name.trim();
        let inv_idx = if target_name.is_empty() {
            let held = self.units[unit_idx].held_item_id;
            held.and_then(|hid| {
                self.units[unit_idx]
                    .custom_items
                    .iter()
                    .position(|it| it.id == hid)
            })
            .or_else(|| {
                if self.units[unit_idx].custom_items.is_empty() {
                    None
                } else {
                    Some(0)
                }
            })
        } else {
            self.units[unit_idx]
                .custom_items
                .iter()
                .position(|it| it.name.eq_ignore_ascii_case(target_name))
                .or_else(|| {
                    self.units[unit_idx]
                        .custom_items
                        .iter()
                        .position(|it| item_name_matches(&it.name, target_name))
                })
        }
        .ok_or_else(|| {
            format!(
                "Item '{}' not found in {}'s inventory",
                target_name, self.units[unit_idx].name
            )
        })?;

        let mut dropped_item = self.units[unit_idx].custom_items[inv_idx].clone();
        dropped_item.qty = 1;

        let (wx, wy, clean_inside) = if let Some((hx, hy, rx, ry)) = inside_home {
            if hx >= WORLD_W
                || hy >= WORLD_H
                || (!self.buildings[hy * WORLD_W + hx].is_enterable()
                    && self.custom_house_at(hx, hy).is_none())
            {
                return Err(format!("No enterable house at ({}, {})", hx, hy));
            }
            let (clean_rx, clean_ry) = if let Some(plane) = self.interior_plane(hx, hy) {
                plane.nearest_ground_norm(rx, ry)
            } else {
                (rx.clamp(0.15, 0.85), ry.clamp(0.15, 0.85))
            };
            (
                hx as f32 + 0.5,
                hy as f32 + 0.5,
                Some((hx, hy, clean_rx, clean_ry)),
            )
        } else {
            let ux = x_opt
                .unwrap_or(self.units[unit_idx].x + 0.8)
                .clamp(2.0, WORLD_W as f32 - 3.0);
            let uy = y_opt
                .unwrap_or(self.units[unit_idx].y + 0.4)
                .clamp(2.0, WORLD_H as f32 - 3.0);
            let (tx, ty) = (ux as usize, uy as usize);
            let (fx, fy) = if self.world_plane_cell(tx, ty, None) == CellState::Ground {
                (ux, uy)
            } else if let Some((gx, gy)) = self.find_nearest_ground_rect(tx, ty, 1, None, 10) {
                (gx as f32 + 0.5, gy as f32 + 0.5)
            } else {
                (ux, uy)
            };
            (fx, fy, None)
        };

        if self.world_items.len() >= MAX_WORLD_ITEMS {
            return Err(format!(
                "World reached maximum of {} placed/dropped items",
                MAX_WORLD_ITEMS
            ));
        }

        // Deduct 1 from inventory (removing stack & clearing held_item_id if depleted)
        let removed_id = self.units[unit_idx].custom_items[inv_idx].id;
        if self.units[unit_idx].custom_items[inv_idx].qty > 1 {
            self.units[unit_idx].custom_items[inv_idx].qty -= 1;
        } else {
            self.units[unit_idx].custom_items.remove(inv_idx);
            if self.units[unit_idx].held_item_id == Some(removed_id) {
                self.units[unit_idx].held_item_id = None;
            }
        }

        let wid = self.next_custom_id;
        self.next_custom_id = self.next_custom_id.saturating_add(1);
        dropped_item.id = wid;
        let uname = self.units[unit_idx].name.clone();
        let iname = dropped_item.name.clone();
        self.world_items.push(WorldItem {
            id: wid,
            item: dropped_item,
            x: wx,
            y: wy,
            inside_home: clean_inside,
        });
        if clean_inside.is_some() {
            self.push_event(format!("{} placed '{}' inside the house.", uname, iname));
        } else {
            self.push_event(format!(
                "{} dropped '{}' outdoors at ({:.0},{:.0}).",
                uname, iname, wx, wy
            ));
        }
        Ok(wid)
    }

    /// Picks up a dropped/placed WorldItem (outdoors or inside a house) into a character's inventory.
    pub fn pickup_world_item(
        &mut self,
        unit_idx: usize,
        item_name: &str,
    ) -> Result<u32, String> {
        if unit_idx >= self.units.len() {
            return Err("Unit not found".to_string());
        }
        let target_name = item_name.trim();
        let ux = self.units[unit_idx].x;
        let uy = self.units[unit_idx].y;
        let wi_idx = self
            .world_items
            .iter()
            .enumerate()
            .filter(|(_, wi)| {
                target_name.is_empty() || wi.item.name.eq_ignore_ascii_case(target_name)
            })
            .min_by(|(_, a), (_, b)| {
                let da = (a.x - ux).powi(2) + (a.y - uy).powi(2);
                let db = (b.x - ux).powi(2) + (b.y - uy).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .or_else(|| {
                if target_name.is_empty() {
                    return None;
                }
                self.world_items
                    .iter()
                    .enumerate()
                    .filter(|(_, wi)| item_name_matches(&wi.item.name, target_name))
                    .min_by(|(_, a), (_, b)| {
                        let da = (a.x - ux).powi(2) + (a.y - uy).powi(2);
                        let db = (b.x - ux).powi(2) + (b.y - uy).powi(2);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
            })
            .map(|(i, _)| i)
            .ok_or_else(|| format!("No placed/dropped item '{}' found in the world", target_name))?;

        let wi = self.world_items[wi_idx].clone();
        let id = self.give_custom_item_with_rarity(
            unit_idx,
            wi.item.name.clone(),
            wi.item.category.clone(),
            wi.item.description.clone(),
            wi.item.qty.max(1),
            wi.item.art.clone(),
            wi.item.hold_style.clone(),
            false,
            wi.item.anim_frames.clone(),
            wi.item.anim_fps,
            wi.item.anim_motion.clone(),
            Some(wi.item.rarity),
        )?;
        self.world_items.remove(wi_idx);
        let uname = self.units[unit_idx].name.clone();
        self.push_event(format!("{} picked up '{}'.", uname, wi.item.name));
        Ok(id)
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
            | GodPower::CoalOre
            | GodPower::IronOre
            | GodPower::DiamondOre
            | GodPower::RedstoneOre
            | GodPower::Obsidian
            | GodPower::TNT
            | GodPower::Ice
            | GodPower::Clay
            | GodPower::Netherrack
            | GodPower::Glowstone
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
                                self.resource_hp[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::LowerOcean => {
                                self.tiles[idx] = if dx * dx + dy * dy <= (r2 / 2).max(1) {
                                    TileKind::DeepOcean
                                } else {
                                    TileKind::ShallowWater
                                };
                                self.clear_building(idx);
                                self.resource_hp[idx] = 0;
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
                                    self.clear_building(idx);
                                    self.owner[idx] = 0;
                                }
                                self.resource_hp[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::Sand => {
                                self.tiles[idx] = TileKind::Sand;
                                self.resource_hp[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::ForestSeeds => {
                                if matches!(self.tiles[idx], TileKind::Plains | TileKind::Scorched)
                                    && self.buildings[idx] == BuildingKind::None
                                    && self.rng.chance(0.55)
                                {
                                    self.tiles[idx] = TileKind::Forest;
                                    self.resource_hp[idx] =
                                        TileKind::Forest.initial_resource_charges();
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
                                    self.place_building(idx, BuildingKind::OreDeposit);
                                    self.resource_hp[idx] = 5;
                                }
                            }
                            GodPower::CoalOre => {
                                self.tiles[idx] = TileKind::CoalOre;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::CoalOre.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::IronOre => {
                                self.tiles[idx] = TileKind::IronOre;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::IronOre.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::DiamondOre => {
                                self.tiles[idx] = TileKind::DiamondOre;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::DiamondOre.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::RedstoneOre => {
                                self.tiles[idx] = TileKind::RedstoneOre;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::RedstoneOre.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::Obsidian => {
                                self.tiles[idx] = TileKind::Obsidian;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::Obsidian.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::TNT => {
                                self.tiles[idx] = TileKind::TNT;
                                self.clear_building(idx);
                                self.resource_hp[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::Ice => {
                                self.tiles[idx] = TileKind::Ice;
                                self.resource_hp[idx] = 0;
                                self.fire[idx] = 0;
                            }
                            GodPower::Clay => {
                                self.tiles[idx] = TileKind::Clay;
                                self.resource_hp[idx] = TileKind::Clay.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::Netherrack => {
                                self.tiles[idx] = TileKind::Netherrack;
                                self.clear_building(idx);
                                self.resource_hp[idx] = 0;
                            }
                            GodPower::Glowstone => {
                                self.tiles[idx] = TileKind::Glowstone;
                                self.clear_building(idx);
                                self.resource_hp[idx] =
                                    TileKind::Glowstone.initial_resource_charges();
                                self.fire[idx] = 0;
                            }
                            GodPower::Rain => {
                                self.fire[idx] = 0;
                                if self.tiles[idx] == TileKind::Lava {
                                    // Minecraft physics: water/rain turns Lava into Obsidian!
                                    self.tiles[idx] = TileKind::Obsidian;
                                    self.resource_hp[idx] =
                                        TileKind::Obsidian.initial_resource_charges();
                                } else if self.tiles[idx] == TileKind::Scorched
                                    && self.rng.chance(0.45)
                                {
                                    self.tiles[idx] = TileKind::Plains;
                                } else if self.tiles[idx] == TileKind::Plains
                                    && self.buildings[idx] == BuildingKind::None
                                    && self.rng.chance(0.10)
                                {
                                    self.tiles[idx] = TileKind::Forest;
                                    self.resource_hp[idx] =
                                        TileKind::Forest.initial_resource_charges();
                                }
                            }
                            GodPower::Fire => {
                                if !self.tiles[idx].is_water() && self.rng.chance(0.65) {
                                    if self.tiles[idx] == TileKind::Ice {
                                        self.tiles[idx] = TileKind::ShallowWater;
                                        self.fire[idx] = 0;
                                    } else {
                                        self.fire[idx] = 200;
                                    }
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
                } else if power == GodPower::Glowstone {
                    self.blasts.push(BlastEffect {
                        x: cx as f32,
                        y: cy as f32,
                        max_radius: (r as f32) + 1.5,
                        age: 0.0,
                        duration: 0.32,
                        color: [255, 218, 96],
                    });
                } else if matches!(power, GodPower::LowerOcean | GodPower::Mountain) {
                    self.evict_units_from_unwalkable();
                }
            }
            GodPower::SupplyCrate => {
                // Drop a Minecraft Supply Chest that equips nearby civilians with upgraded gear & items!
                let rf = (r as f32 + 3.0).powi(2);
                let mut equipped_count = 0usize;
                for i in 0..self.units.len() {
                    let d2 =
                        (self.units[i].x - cx as f32).powi(2) + (self.units[i].y - cy as f32).powi(2);
                    if d2 <= rf {
                        let pool = [
                            ItemKind::DiamondSword,
                            ItemKind::IronSword,
                            ItemKind::Bow,
                            ItemKind::DiamondPickaxe,
                            ItemKind::IronPickaxe,
                            ItemKind::IronAxe,
                            ItemKind::DiamondArmor,
                            ItemKind::IronArmor,
                            ItemKind::Shield,
                            ItemKind::Torch,
                            ItemKind::WaterBucket,
                            ItemKind::Compass,
                            ItemKind::GoldenApple,
                            ItemKind::HealingPotion,
                            ItemKind::EnderPearl,
                            ItemKind::Bread,
                        ];
                        for _ in 0..3 {
                            let item = pool[self.rng.range_usize(pool.len())];
                            if self.units[i].inventory.equip(item) {
                                equipped_count += 1;
                            }
                        }
                    }
                }
                self.blasts.push(BlastEffect {
                    x: cx as f32,
                    y: cy as f32,
                    max_radius: r as f32 + 3.0,
                    age: 0.0,
                    duration: 0.45,
                    color: [88, 240, 245],
                });
                if equipped_count > 0 {
                    self.push_event(format!(
                        "Minecraft Supply Chest equipped {} item(s)!",
                        equipped_count
                    ));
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
                for d in &mut self.dragons {
                    let d2 = (d.x - cx as f32).powi(2) + (d.y - cy as f32).powi(2);
                    if d2 <= rf {
                        d.hp = (d.hp + 150.0).min(d.max_hp);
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
                                if self.tiles[idx] == TileKind::TNT {
                                    self.fire[idx] = 255;
                                } else if self.tiles[idx] == TileKind::Ice {
                                    self.tiles[idx] = TileKind::ShallowWater;
                                    self.fire[idx] = 0;
                                } else if !self.tiles[idx].is_blast_resistant() {
                                    if self.tiles[idx] != TileKind::Netherrack {
                                        self.tiles[idx] = TileKind::Scorched;
                                    }
                                    self.fire[idx] = 220;
                                    if dx * dx + dy * dy <= 2 {
                                        self.clear_building(idx);
                                    }
                                }
                            }
                        }
                    }
                }
                let dmg_r2 = (lr as f32 + 2.0).powi(2);
                for u in &mut self.units {
                    let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
                    if d2 <= dmg_r2 {
                        u.hp -= 75.0 * u.damage_multiplier();
                        u.attack_flash = 8;
                    }
                }
                for d in &mut self.dragons {
                    let d2 = (d.x - cx as f32).powi(2) + (d.y - cy as f32).powi(2);
                    if d2 <= dmg_r2 {
                        d.hp -= 95.0;
                        d.hurt_flash = 10;
                        if d.state == DragonState::Sleeping {
                            d.state = DragonState::Soaring;
                            d.state_timer = 45;
                        }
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
                        if self.tiles[idx] == TileKind::Obsidian && d2 > inner2 / 2 {
                            // Obsidian resists outer meteor shockwaves!
                            continue;
                        }
                        if self.tiles[idx] == TileKind::TNT {
                            self.fire[idx] = 255;
                            continue;
                        }
                        self.clear_building(idx);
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
                for d in &mut self.dragons {
                    let d2 = (d.x - cx as f32).powi(2) + (d.y - cy as f32).powi(2);
                    if d2 <= kill_r2 {
                        d.hp -= 240.0;
                        d.hurt_flash = 12;
                        if d.state == DragonState::Sleeping {
                            d.state = DragonState::Soaring;
                            d.state_timer = 50;
                        }
                    }
                }
                self.evict_units_from_unwalkable();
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
            GodPower::SpawnDragon => {
                self.spawn_dragon(cx as f32 + 0.5, cy as f32 + 0.5);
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

    /// Spawn a fire-breathing Dragon near `(x, y)` (can spawn over land or sea).
    pub fn spawn_dragon(&mut self, x: f32, y: f32) -> Option<u32> {
        if self.dragons.len() >= MAX_DRAGONS {
            return None;
        }
        let px = x.clamp(3.0, (WORLD_W - 4) as f32);
        let py = y.clamp(3.0, (WORLD_H - 4) as f32);
        let id = self.next_dragon_id;
        self.next_dragon_id += 1;
        let scale = match (id - 1) % 3 {
            0 => DragonScale::Crimson,
            1 => DragonScale::Obsidian,
            _ => DragonScale::Gold,
        };
        let max_hp = match scale {
            DragonScale::Crimson => 620.0,
            DragonScale::Obsidian => 720.0,
            DragonScale::Gold => 680.0,
        };
        let name = DRAGON_NAMES[((id as usize - 1) + self.rng.range_usize(DRAGON_NAMES.len()))
            % DRAGON_NAMES.len()]
        .to_string();
        let dir = if id % 2 == 1 { 1.0f32 } else { -1.0f32 };
        let tx = (px + dir * 10.0).clamp(4.0, (WORLD_W - 5) as f32);
        let ty = (py + (self.rng.next_f32() - 0.5) * 6.0).clamp(4.0, (WORLD_H - 5) as f32);

        self.dragons.push(Dragon {
            id,
            name: name.clone(),
            scale,
            x: px,
            y: py,
            vx: dir * 0.48,
            vy: 0.0,
            altitude: 0.85,
            target_x: tx,
            target_y: ty,
            hp: max_hp,
            max_hp,
            kills: 0,
            age_ticks: 0,
            state: DragonState::Soaring,
            state_timer: 8,
            breath_cooldown: 4,
            hurt_flash: 0,
        });
        self.blasts.push(BlastEffect {
            x: px,
            y: py,
            max_radius: 4.5,
            age: 0.0,
            duration: 0.55,
            color: [255, 118, 42],
        });
        self.push_event(format!(
            "* {} the {} Dragon descended from the skies!",
            name,
            scale.name()
        ));
        Some(id)
    }

    /// Find the closest dragon to tile coordinates `(x, y)` (checking both sky sprite and ground position).
    pub fn find_dragon_near(&self, x: f32, y: f32, max_dist: f32) -> Option<u32> {
        let max_d2 = max_dist * max_dist;
        let mut best: Option<(u32, f32)> = None;
        for d in &self.dragons {
            let d2_vis = (d.x - x).powi(2) + (d.visual_y() - y).powi(2);
            let d2_gnd = (d.x - x).powi(2) + (d.y - y).powi(2);
            let d2 = d2_vis.min(d2_gnd);
            if d2 <= max_d2 && best.map(|b| d2 < b.1).unwrap_or(true) {
                best = Some((d.id, d2));
            }
        }
        best.map(|(id, _)| id)
    }

    /// Return IDs of all units currently inside the building at `(hx, hy)`.
    pub fn units_in_home(&self, hx: usize, hy: usize) -> Vec<u32> {
        self.units
            .iter()
            .filter(|u| u.inside_home == Some((hx, hy)))
            .map(|u| u.id)
            .collect()
    }

    /// Find the closest non-wall/non-ore large building to `(x, y)` within `max_dist` tiles.
    pub fn find_building_near(&self, x: f32, y: f32, max_dist: f32) -> Option<(usize, usize, BuildingKind)> {
        let r = max_dist.ceil() as isize;
        let cx = x.floor() as isize;
        let cy = y.floor() as isize;
        let max_d2 = max_dist * max_dist;
        let mut best: Option<(usize, usize, BuildingKind, f32)> = None;
        for ny in (cy - r).max(0)..=(cy + r).min(WORLD_H as isize - 1) {
            for nx in (cx - r).max(0)..=(cx + r).min(WORLD_W as isize - 1) {
                let ux = nx as usize;
                let uy = ny as usize;
                let b = self.buildings[uy * WORLD_W + ux];
                if !b.is_large_building() {
                    continue;
                }
                let d2 = ((ux as f32 + 0.5) - x).powi(2) + ((uy as f32 + 0.5) - y).powi(2);
                if d2 <= max_d2 && best.map(|prev| d2 < prev.3).unwrap_or(true) {
                    best = Some((ux, uy, b, d2));
                }
            }
        }
        best.map(|(bx, by, b, _)| (bx, by, b))
    }

    /// Find the nearest enterable home (AI custom house, built-in `House`, or `TownHall`) for a unit.
    pub fn find_nearest_home_for_unit(&self, unit_id: u32) -> Option<(usize, usize)> {
        let u = self.units.iter().find(|u| u.id == unit_id)?;
        let kid = u.kingdom_id;
        let mut best_house: Option<(usize, usize, f32)> = None;
        let mut best_hall: Option<(usize, usize, f32)> = None;
        for cs in &self.custom_structures {
            if cs.interior_art.is_empty() {
                continue;
            }
            let d2 = (cs.x as f32 + 0.5 - u.x).powi(2) + (cs.y as f32 + 0.5 - u.y).powi(2);
            if best_house.map(|p| d2 < p.2).unwrap_or(true) {
                best_house = Some((cs.x, cs.y, d2));
            }
        }
        for (idx, &b) in self.buildings.iter().enumerate() {
            if !b.is_enterable() {
                continue;
            }
            let bx = idx % WORLD_W;
            let by = idx / WORLD_W;
            let owner = self.owner[idx];
            if let Some(uk) = kid {
                if owner != uk && owner != 0 {
                    continue;
                }
            }
            let d2 = (bx as f32 + 0.5 - u.x).powi(2) + (by as f32 + 0.5 - u.y).powi(2);
            if kid.is_none() && d2 > 24.0 * 24.0 {
                continue;
            }
            if b == BuildingKind::House {
                if best_house.map(|p| d2 < p.2).unwrap_or(true) {
                    best_house = Some((bx, by, d2));
                }
            } else if best_hall.map(|p| d2 < p.2).unwrap_or(true) {
                best_hall = Some((bx, by, d2));
            }
        }
        best_house
            .or(best_hall)
            .map(|(bx, by, _)| (bx, by))
    }

    /// Returns building-specific 5-room waypoints for Classic Village interiors, or `HOME_SPOTS` fallback.
    pub fn home_spots_for(&self, hx: usize, hy: usize) -> &'static [(f32, f32, &'static str)] {
        if let Some(cs) = self.custom_house_at(hx, hy) {
            if cs.has_detailed_rooms() {
                let spots = crate::village_interiors::village_interior_spots(cs.rooms());
                if !spots.is_empty() {
                    return spots;
                }
            }
        }
        &HOME_SPOTS
    }

    /// Send a unit inside the enterable building or custom house at `(hx, hy)`.
    pub fn enter_home(&mut self, unit_id: u32, hx: usize, hy: usize) -> bool {
        if hx >= WORLD_W || hy >= WORLD_H || self.units.iter().any(|u| u.id == unit_id && u.is_out()) {
            return false;
        }
        let b = self.buildings[hy * WORLD_W + hx];
        let custom_label = self.custom_house_at(hx, hy).map(|s| s.name.clone());
        if !b.is_enterable() && custom_label.is_none() {
            return false;
        }
        // (A house that's locked opens for nobody but its owner.)
        if self.units.iter().any(|u| u.id == unit_id && crate::village::land::locked_to(self, u, (hx, hy))) {
            return false;
        }
        let spots = self.home_spots_for(hx, hy);
        let spot_idx = self.rng.range_usize(spots.len());
        let (raw_tx, raw_ty, act) = spots[spot_idx];
        let (start_rx, start_ry, tx, ty) = if let Some(plane) = self.interior_plane(hx, hy) {
            let entry_y = if plane.width >= 60 { 0.90 } else { 0.80 };
            let (sx, sy) = plane.nearest_ground_norm(0.50, entry_y);
            let (gx, gy) = plane.nearest_ground_norm(raw_tx, raw_ty);
            (sx, sy, gx, gy)
        } else {
            (0.50, 0.80, raw_tx, raw_ty)
        };
        let mut entered_name: Option<String> = None;
        let car_lot = crate::village::car_lot::shop_at(self).is_some();
        if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
            u.x = hx as f32 + 0.5;
            u.y = hy as f32 + 0.5;
            u.target_x = u.x;
            u.target_y = u.y;
            u.inside_home = Some((hx, hy));
            u.seat = None;
            u.home_room_x = start_rx;
            u.home_room_y = start_ry;
            u.home_target_x = tx;
            u.home_target_y = ty;
            // Agent-controlled characters stay inside until commanded to exit (u16::MAX = no auto-evict)
            u.home_timer = if u.agent_controlled || u.own_mind { u16::MAX } else { 260 };
            u.home_activity = act;
            // (In at the door, and where to from there is up to them.)
            if u.own_mind {
                (u.home_target_x, u.home_target_y, u.home_activity) = (start_rx, start_ry, crate::village::indoors::STANDING);
            }
            entered_name = Some(u.name.clone());
        }
        // What they came in goes in the garage, if it's their own house and there's room. If not, in
        // town it goes back to the dealership, and anywhere else it's left at the door.
        if let Some(ui) = self.units.iter().position(|u| u.id == unit_id) {
            if crate::village::land::pull_in(self, ui).is_none() && car_lot {
                self.units[ui].driving = 0;
            }
        }
        if let Some(name) = entered_name {
            let building_label = if let Some(cl) = custom_label {
                cl
            } else if b == BuildingKind::House {
                "Home".to_string()
            } else {
                "Town Hall".to_string()
            };
            self.push_event(format!("* {} went inside {}.", name, building_label));
            true
        } else {
            false
        }
    }

    /// Bring a unit back outside onto the front porch of their home.
    pub fn exit_home(&mut self, unit_id: u32) -> bool {
        let Some(idx) = self.units.iter().position(|u| u.id == unit_id) else {
            return false;
        };
        let Some((hx, hy)) = self.units[idx].inside_home else {
            return false;
        };
        if self.units[idx].is_out() {
            return false;
        }
        let px = hx as f32 + 0.5;
        let py_porch = (hy as f32 + 1.5).min(WORLD_H as f32 - 2.0);
        let porch_walkable = self.tile(hx, (hy + 1).min(WORLD_H - 1)).is_walkable();
        let py = if porch_walkable {
            py_porch
        } else {
            hy as f32 + 0.5
        };
        self.units[idx].inside_home = None;
        self.units[idx].home_activity = "";
        self.units[idx].home_timer = 220;
        self.units[idx].x = px;
        self.units[idx].y = py;
        self.units[idx].target_x = px;
        self.units[idx].target_y = py;
        let name = self.units[idx].name.clone();
        self.push_event(format!("* {} stepped outside.", name));
        true
    }

    /// Pick a random alive civilian who has a neighbor nearby to chat with (one-sentence LLM chat).
    pub fn find_chat_pair(&mut self) -> Option<ChatPair> {
        if self.units.len() < 2 {
            return None;
        }
        let start = self.rng.range_usize(self.units.len());
        let topics = [
            "the harvest and freshly baked bread",
            "building new houses and a forge",
            "mining iron and coal ore in the hills",
            "searching for rare diamond ore veins",
            "crafting redstone compasses and shields",
            "watching out for TNT blocks and lava",
            "glowstone lanterns lighting up the village",
            "trading golden apples and ender pearls",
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

                let nearby_dragon = self.dragons.iter().any(|d| {
                    (d.x - speaker.x).powi(2) + (d.y - speaker.y).powi(2) <= 24.0 * 24.0
                });
                let nearby_fire = nearby_fire || nearby_dragon;

                let topic = if nearby_dragon {
                    "a giant fire-breathing dragon in the sky"
                } else if nearby_fire {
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

        for a in &mut self.attack_anims {
            a.age += dt;
        }
        self.attack_anims.retain(|a| a.age < a.duration);
    }

    fn push_attack_anim(&mut self, anim: AttackAnim) {
        if self.attack_anims.len() >= 160 {
            self.attack_anims.remove(0);
        }
        self.attack_anims.push(anim);
    }

    /// Pick an alive kingdom without a current LLM building plan and a civilian spokesperson to decide what to build next.
    pub fn find_build_decision_request(&mut self) -> Option<BuildDecisionRequest> {
        let candidates: Vec<u32> = self
            .kingdoms
            .iter()
            .filter(|k| {
                k.alive
                    && k.planned_building.is_none()
                    && self.units.iter().any(|u| u.kingdom_id == Some(k.id))
            })
            .map(|k| k.id)
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let kid = candidates[self.rng.range_usize(candidates.len())];
        let citizens: Vec<(u32, String)> = self
            .units
            .iter()
            .filter(|u| u.kingdom_id == Some(kid))
            .map(|u| (u.id, u.name.clone()))
            .collect();
        if citizens.is_empty() {
            return None;
        }
        let (builder_id, builder_name) = citizens[self.rng.range_usize(citizens.len())].clone();
        let pop = citizens.len();
        let (atk_buildings, def_buildings) = self.kingdom_building_counts(kid);
        let k = self.kingdom_by_id(kid)?;

        Some(BuildDecisionRequest {
            kingdom_id: k.id,
            kingdom_name: k.name.clone(),
            race: k.race,
            builder_id,
            builder_name,
            pop,
            at_war: !k.at_war_with.is_empty(),
            tech_level: k.tech_level,
            wood: k.wood as u32,
            stone: k.stone as u32,
            iron: k.iron as u32,
            gold: k.gold as u32,
            diamond: k.diamond as u32,
            redstone: k.redstone as u32,
            glowstone: k.glowstone as u32,
            atk_buildings,
            def_buildings,
        })
    }

    /// Apply a building choice decided by the local LLM to a kingdom so its civilians construct it.
    pub fn apply_build_decision(
        &mut self,
        kingdom_id: u32,
        kind: BuildingKind,
        reason: String,
    ) -> bool {
        if matches!(
            kind,
            BuildingKind::None | BuildingKind::TownHall | BuildingKind::OreDeposit
        ) {
            return false;
        }
        let mut kname = None;
        for k in &mut self.kingdoms {
            if k.id == kingdom_id && k.alive {
                k.planned_building = Some(kind);
                k.build_plan_reason = reason.clone();
                k.build_decision_age = 0;
                kname = Some(k.name.clone());
                break;
            }
        }
        if let Some(name) = kname {
            if reason.is_empty() {
                self.push_event(format!("{} plans to build {}", name, kind.name()));
            } else {
                self.push_event(format!(
                    "{} plans to build {} ({})",
                    name,
                    kind.name(),
                    reason
                ));
            }
            true
        } else {
            false
        }
    }

    /// Advance the entire WorldBox sandbox by one simulation tick.
    pub fn tick(&mut self) {
        if self.victory.is_some() {
            return;
        }
        self.tick_count += 1;

        self.step_environment();
        self.step_buildings();
        self.step_units();
        self.step_dragons();
        self.step_kingdoms();

        if !self.world_fx.is_empty() {
            for fx in &mut self.world_fx {
                fx.remaining_ticks = fx.remaining_ticks.saturating_sub(1);
            }
            self.world_fx.retain(|fx| fx.remaining_ticks > 0);
        }
    }

    fn detonate_tnt(&mut self, cx: usize, cy: usize) {
        let r: isize = 4;
        let r2 = r * r;
        let cidx = self.idx(cx, cy);
        self.tiles[cidx] = TileKind::Scorched;
        self.fire[cidx] = 200;
        self.clear_building(cidx);

        for dy in -r..=r {
            for dx in -r..=r {
                let d2 = dx * dx + dy * dy;
                if d2 > r2 {
                    continue;
                }
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                    continue;
                }
                let idx = self.idx(nx as usize, ny as usize);
                if self.tiles[idx] == TileKind::TNT {
                    // Chain-react adjacent TNT on the next tick!
                    self.fire[idx] = 255;
                    continue;
                }
                if self.tiles[idx].is_blast_resistant() {
                    // Obsidian & Mountains withstand TNT explosions!
                    continue;
                }
                if self.buildings[idx] == BuildingKind::Wall {
                    // Stone Walls resist TNT blasts, taking partial structural damage
                    self.building_hp[idx] = self.building_hp[idx].saturating_sub(55);
                    if self.building_hp[idx] == 0 {
                        self.clear_building(idx);
                    }
                    continue;
                }
                self.clear_building(idx);
                if d2 <= 4 && !self.tiles[idx].is_water() {
                    if self.tiles[idx] == TileKind::Ice {
                        self.tiles[idx] = TileKind::ShallowWater;
                        self.fire[idx] = 0;
                    } else if self.tiles[idx] != TileKind::Netherrack {
                        self.tiles[idx] = TileKind::Scorched;
                        self.fire[idx] = 190;
                    } else {
                        self.fire[idx] = 240;
                    }
                } else if self.tiles[idx].is_flammable() && self.rng.chance(0.55) {
                    self.fire[idx] = 175;
                }
            }
        }

        let dmg_r2 = 5.5f32 * 5.5f32;
        for u in &mut self.units {
            let d2 = (u.x - cx as f32).powi(2) + (u.y - cy as f32).powi(2);
            if d2 <= dmg_r2 {
                let falloff = 1.0 - (d2.sqrt() / 6.0).min(0.8);
                u.hp -= 65.0 * falloff * u.damage_multiplier();
                u.attack_flash = 8;
            }
        }

        self.blasts.push(BlastEffect {
            x: cx as f32,
            y: cy as f32,
            max_radius: 5.5,
            age: 0.0,
            duration: 0.48,
            color: [255, 196, 68],
        });
    }

    fn step_environment(&mut self) {
        let len = WORLD_W * WORLD_H;

        // 1. Update burning tiles, fire spread, TNT chain-detonations, Obsidian cooling, Ice melting, and eternal Netherrack
        let mut new_fires: Vec<usize> = Vec::new();
        let mut tnt_explosions: Vec<(usize, usize)> = Vec::new();
        for y in 1..(WORLD_H - 1) {
            for x in 1..(WORLD_W - 1) {
                let idx = y * WORLD_W + x;
                let tile = self.tiles[idx];
                let intensity = self.fire[idx];

                // TNT ignited by fire or adjacent lava detonates!
                if tile == TileKind::TNT {
                    let neighbors = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W];
                    if intensity > 0
                        || neighbors
                            .iter()
                            .any(|&n| self.tiles[n] == TileKind::Lava || self.fire[n] > 0)
                    {
                        if tnt_explosions.len() < 16 {
                            tnt_explosions.push((x, y));
                        } else {
                            self.fire[idx] = 255;
                        }
                    }
                    continue;
                }

                // Ice melts into ShallowWater when touching fire or lava
                if tile == TileKind::Ice {
                    let neighbors = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W];
                    if intensity > 0
                        || (self.rng.chance(0.08)
                            && neighbors
                                .iter()
                                .any(|&n| self.tiles[n] == TileKind::Lava || self.fire[n] > 0))
                    {
                        self.tiles[idx] = TileKind::ShallowWater;
                        self.fire[idx] = 0;
                    }
                    continue;
                }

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

                    // Netherrack burns forever until extinguished by Rain or a Water Bucket!
                    if tile == TileKind::Netherrack {
                        self.fire[idx] = intensity.max(180);
                        continue;
                    }

                    // Burn down tile / building
                    let decay = if tile == TileKind::Lava { 1 } else { 4 };
                    if intensity <= decay {
                        self.fire[idx] = 0;
                        if tile != TileKind::Lava
                            && !tile.is_water()
                            && !tile.is_blast_resistant()
                            && self.buildings[idx] != BuildingKind::Wall
                        {
                            self.tiles[idx] = TileKind::Scorched;
                            if matches!(
                                self.buildings[idx],
                                BuildingKind::House | BuildingKind::Watchtower
                            ) {
                                self.clear_building(idx);
                            }
                        }
                    } else {
                        self.fire[idx] = intensity - decay;
                    }
                } else if tile == TileKind::Lava && self.rng.chance(0.03) {
                    // Minecraft physics: Lava cools near water into Obsidian, or ignites adjacent land!
                    let neighbors = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W];
                    if neighbors.iter().any(|&n| self.tiles[n].is_water()) {
                        self.tiles[idx] = TileKind::Obsidian;
                        self.resource_hp[idx] = TileKind::Obsidian.initial_resource_charges();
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
        for (tx, ty) in tnt_explosions {
            if self.tile(tx, ty) == TileKind::TNT {
                self.detonate_tnt(tx, ty);
            }
        }

        // 2. Scorched soil recovers (sampled for speed). Forests no longer creep onto grass: the
        //    trees stay where the map put them.
        for _ in 0..40 {
            let idx = self.rng.range_usize(len);
            let x = idx % WORLD_W;
            let y = idx / WORLD_W;
            if x == 0 || y == 0 || x >= WORLD_W - 1 || y >= WORLD_H - 1 {
                continue;
            }
            if self.tiles[idx] == TileKind::Scorched && self.fire[idx] == 0 && self.rng.chance(0.18) {
                self.tiles[idx] = TileKind::Plains;
            }
        }

        // 3. Random natural resource spawning (auto-spawns ores & Minecraft blocks across Hills, Plains & Sand)
        if self.tick_count % 20 == 0 {
            let ore_count = self
                .tiles
                .iter()
                .enumerate()
                .filter(|&(i, t)| {
                    matches!(
                        t,
                        TileKind::CoalOre
                            | TileKind::IronOre
                            | TileKind::DiamondOre
                            | TileKind::RedstoneOre
                            | TileKind::Glowstone
                            | TileKind::Obsidian
                    ) || self.buildings[i] == BuildingKind::OreDeposit
                })
                .count();
            if ore_count < 420 {
                for _ in 0..14 {
                    let x = 1 + self.rng.range_usize(WORLD_W - 2);
                    let y = 1 + self.rng.range_usize(WORLD_H - 2);
                    let idx = y * WORLD_W + x;
                    let can_spawn_ore = self.buildings[idx] == BuildingKind::None
                        && self.fire[idx] == 0
                        && self.tiles[idx] == TileKind::Hills
                        && self.rng.chance(0.045);
                    if can_spawn_ore {
                        let r = self.rng.next_f32();
                        if r < 0.28 {
                            self.tiles[idx] = TileKind::CoalOre;
                            self.resource_hp[idx] = TileKind::CoalOre.initial_resource_charges();
                        } else if r < 0.54 {
                            self.tiles[idx] = TileKind::IronOre;
                            self.resource_hp[idx] = TileKind::IronOre.initial_resource_charges();
                        } else if r < 0.68 {
                            self.tiles[idx] = TileKind::RedstoneOre;
                            self.resource_hp[idx] =
                                TileKind::RedstoneOre.initial_resource_charges();
                        } else if r < 0.78 {
                            self.tiles[idx] = TileKind::DiamondOre;
                            self.resource_hp[idx] =
                                TileKind::DiamondOre.initial_resource_charges();
                        } else if r < 0.86 {
                            self.tiles[idx] = TileKind::Glowstone;
                            self.resource_hp[idx] = TileKind::Glowstone.initial_resource_charges();
                        } else if r < 0.92 {
                            self.tiles[idx] = TileKind::Obsidian;
                            self.resource_hp[idx] = TileKind::Obsidian.initial_resource_charges();
                        } else if self.tiles[idx] == TileKind::Hills {
                            self.place_building(idx, BuildingKind::OreDeposit);
                            self.resource_hp[idx] = 5;
                        } else {
                            self.tiles[idx] = TileKind::IronOre;
                            self.resource_hp[idx] = TileKind::IronOre.initial_resource_charges();
                        }
                    } else if self.tiles[idx] == TileKind::Sand
                        && self.buildings[idx] == BuildingKind::None
                        && self.rng.chance(0.03)
                    {
                        let near_shallow = [idx - 1, idx + 1, idx - WORLD_W, idx + WORLD_W]
                            .iter()
                            .any(|&n| self.tiles[n] == TileKind::ShallowWater);
                        if near_shallow {
                            self.tiles[idx] = TileKind::Clay;
                            self.resource_hp[idx] = TileKind::Clay.initial_resource_charges();
                        }
                    }
                }
            }
        }
    }

    fn unit_defense_multiplier(&self, u: &Unit) -> f32 {
        let mut mult = u.damage_multiplier();
        if let Some(kid) = u.kingdom_id {
            let gx = (u.x as isize).clamp(0, WORLD_W as isize - 1);
            let gy = (u.y as isize).clamp(0, WORLD_H as isize - 1);
            let tidx = (gy as usize) * WORLD_W + (gx as usize);
            if self.buildings[tidx] == BuildingKind::Wall && self.owner[tidx] == kid {
                return (mult * 0.75).max(0.2);
            }
            for dy in -6isize..=6 {
                for dx in -6isize..=6 {
                    if dx * dx + dy * dy > 36 {
                        continue;
                    }
                    let nx = gx + dx;
                    let ny = gy + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < WORLD_W && (ny as usize) < WORLD_H {
                        let idx = (ny as usize) * WORLD_W + (nx as usize);
                        if self.buildings[idx] == BuildingKind::HealingShrine
                            && self.owner[idx] == kid
                        {
                            mult *= 0.75;
                            return mult.max(0.2);
                        }
                    }
                }
            }
        }
        mult
    }

    fn step_buildings(&mut self) {
        let unit_snap: Vec<(usize, Option<u32>, f32, f32)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.hp > 0.0)
            .map(|(i, u)| (i, u.kingdom_id, u.x, u.y))
            .collect();

        for idx in 0..self.buildings.len() {
            let b = self.buildings[idx];
            if matches!(
                b,
                BuildingKind::None
                    | BuildingKind::TownHall
                    | BuildingKind::House
                    | BuildingKind::OreDeposit
                    | BuildingKind::Forge
                    | BuildingKind::Wall
            ) {
                continue;
            }
            let kid = self.owner[idx];
            if kid == 0 {
                continue;
            }
            let Some(k_idx) = self.kingdoms.iter().position(|k| k.id == kid && k.alive) else {
                continue;
            };
            let bx = (idx % WORLD_W) as f32 + 0.5;
            let by = (idx / WORLD_W) as f32 + 0.5;
            let phase = self.tick_count + idx as u64;

            match b {
                BuildingKind::Barracks if phase % 35 == 0 => {
                    let tech = self.kingdoms[k_idx].tech_level;
                    let mut trained = 0usize;
                    for &(ui, uk, ux, uy) in &unit_snap {
                        if uk == Some(kid) && trained < 2 {
                            let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                            if d2 <= 36.0 {
                                let u = &mut self.units[ui];
                                if tech >= 4 {
                                    u.inventory.equip(ItemKind::DiamondSword);
                                } else {
                                    u.inventory.equip(ItemKind::IronSword);
                                }
                                u.inventory.equip(ItemKind::Shield);
                                u.traits.add(Traits::STRONG);
                                u.hp = (u.hp + 12.0).min(u.max_hp);
                                trained += 1;
                            }
                        }
                    }
                }
                BuildingKind::HolyOrder if phase % 32 == 0 => {
                    let mut trained = 0usize;
                    for &(ui, uk, ux, uy) in &unit_snap {
                        if uk == Some(kid) && trained < 2 {
                            let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                            if d2 <= 42.0 {
                                let u = &mut self.units[ui];
                                u.inventory.equip(ItemKind::DiamondArmor);
                                u.inventory.equip(ItemKind::Shield);
                                u.traits.add(Traits::BLESSED);
                                u.traits.remove(Traits::CURSED);
                                u.hp = (u.hp + 22.0).min(u.max_hp);
                                trained += 1;
                            }
                        }
                    }
                    if trained > 0 {
                        self.blasts.push(BlastEffect {
                            x: bx,
                            y: by,
                            max_radius: 2.5,
                            age: 0.0,
                            duration: 0.34,
                            color: [255, 236, 124],
                        });
                    }
                }
                BuildingKind::BarbarianHall if phase % 22 == 0 => {
                    let mut trained = 0usize;
                    for &(ui, uk, ux, uy) in &unit_snap {
                        if uk == Some(kid) && trained < 2 {
                            let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                            if d2 <= 36.0 {
                                let u = &mut self.units[ui];
                                if u.inventory.weapon.map(ItemKind::tier).unwrap_or(0) < 3 {
                                    u.inventory.equip(ItemKind::IronSword);
                                }
                                u.inventory.equip(ItemKind::IronAxe);
                                u.traits.add(Traits::STRONG);
                                u.traits.add(Traits::FAST);
                                trained += 1;
                            }
                        }
                    }
                    // Barbarians hurl throwing axes at nearby enemies!
                    let mut best: Option<(usize, f32, f32, f32)> = None;
                    for &(ui, ok, ux, uy) in &unit_snap {
                        if let Some(enemy_k) = ok {
                            if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                                if d2 <= 8.5 * 8.5 && best.map(|b| d2 < b.3).unwrap_or(true) {
                                    best = Some((ui, ux, uy, d2));
                                }
                            }
                        }
                    }
                    if let Some((ui, tx, ty, _)) = best {
                        let mult = self.unit_defense_multiplier(&self.units[ui]);
                        self.units[ui].hp -= 24.0 * mult;
                        self.units[ui].attack_flash = 6;
                        self.push_attack_anim(AttackAnim {
                            from_x: bx,
                            from_y: by,
                            to_x: tx,
                            to_y: ty,
                            age: 0.0,
                            duration: 0.28,
                            color: [226, 92, 74],
                            kind: AttackAnimKind::ThrowingAxe,
                        });
                    } else if let Some((di, dx, dy)) = self.find_dragon_in_range(bx, by, 8.5 + 4.0)
                    {
                        self.dragons[di].hp -= 28.0;
                        self.dragons[di].hurt_flash = 7;
                        if self.dragons[di].state == DragonState::Sleeping {
                            self.dragons[di].state = DragonState::Soaring;
                            self.dragons[di].state_timer = 45;
                        }
                        self.push_attack_anim(AttackAnim {
                            from_x: bx,
                            from_y: by,
                            to_x: dx,
                            to_y: dy,
                            age: 0.0,
                            duration: 0.28,
                            color: [226, 92, 74],
                            kind: AttackAnimKind::ThrowingAxe,
                        });
                    }
                }
                BuildingKind::CannonTower | BuildingKind::BigBertha => {
                    let is_bertha = b == BuildingKind::BigBertha;
                    let (cadence, range, splash_r, dmg, col) = if is_bertha {
                        (38u64, 16.0f32, 3.5f32, 44.0f32, [255, 76, 32])
                    } else {
                        (24u64, 13.0f32, 2.5f32, 28.0f32, [255, 132, 48])
                    };
                    if phase % cadence == 0 {
                        let mut best: Option<(f32, f32, f32)> = None;
                        for &(_, ok, ux, uy) in &unit_snap {
                            if let Some(enemy_k) = ok {
                                if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                    let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                                    if d2 <= range * range
                                        && best.map(|b| d2 < b.2).unwrap_or(true)
                                    {
                                        best = Some((ux, uy, d2));
                                    }
                                }
                            }
                        }
                        if let Some((tx, ty, _)) = best {
                            for &(ui, ok, ux, uy) in &unit_snap {
                                if let Some(enemy_k) = ok {
                                    if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                        let sd2 = (ux - tx).powi(2) + (uy - ty).powi(2);
                                        if sd2 <= splash_r * splash_r {
                                            let mult = self.unit_defense_multiplier(&self.units[ui]);
                                            self.units[ui].hp -= dmg * mult;
                                            self.units[ui].attack_flash = 7;
                                        }
                                    }
                                }
                            }
                            if is_bertha {
                                let tidx = (ty as usize).clamp(0, WORLD_H - 1) * WORLD_W
                                    + (tx as usize).clamp(0, WORLD_W - 1);
                                if self.tiles[tidx].is_flammable() {
                                    self.fire[tidx] = 140;
                                }
                            }
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: tx,
                                to_y: ty,
                                age: 0.0,
                                duration: 0.34,
                                color: col,
                                kind: AttackAnimKind::Cannonball,
                            });
                            self.blasts.push(BlastEffect {
                                x: tx,
                                y: ty,
                                max_radius: if is_bertha { 4.0 } else { 2.8 },
                                age: 0.0,
                                duration: if is_bertha { 0.42 } else { 0.34 },
                                color: col,
                            });
                        } else if let Some((di, dx, dy)) =
                            self.find_dragon_in_range(bx, by, range + 4.0)
                        {
                            let d_dmg = if is_bertha { 52.0 } else { 32.0 };
                            self.dragons[di].hp -= d_dmg;
                            self.dragons[di].hurt_flash = 8;
                            if self.dragons[di].state == DragonState::Sleeping {
                                self.dragons[di].state = DragonState::Soaring;
                                self.dragons[di].state_timer = 45;
                            }
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: dx,
                                to_y: dy,
                                age: 0.0,
                                duration: 0.34,
                                color: col,
                                kind: AttackAnimKind::Cannonball,
                            });
                            self.blasts.push(BlastEffect {
                                x: dx,
                                y: dy,
                                max_radius: if is_bertha { 4.0 } else { 2.8 },
                                age: 0.0,
                                duration: if is_bertha { 0.42 } else { 0.34 },
                                color: col,
                            });
                        }
                    }
                }
                BuildingKind::TeslaTower if phase % 24 == 0 => {
                    // Chain lightning across up to 4 hostile units!
                    let mut chained: Vec<(usize, f32, f32)> = Vec::new();
                    let mut origin_x = bx;
                    let mut origin_y = by;
                    for hop in 0..4 {
                        let max_r2 = if hop == 0 { 13.5 * 13.5 } else { 6.5 * 6.5 };
                        let mut best: Option<(usize, f32, f32, f32)> = None;
                        for &(ui, ok, ux, uy) in &unit_snap {
                            if chained.iter().any(|c| c.0 == ui) {
                                continue;
                            }
                            if let Some(enemy_k) = ok {
                                if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                    let d2 = (ux - origin_x).powi(2) + (uy - origin_y).powi(2);
                                    if d2 <= max_r2 && best.map(|b| d2 < b.3).unwrap_or(true) {
                                        best = Some((ui, ux, uy, d2));
                                    }
                                }
                            }
                        }
                        if let Some((ui, tx, ty, _)) = best {
                            let mult = self.unit_defense_multiplier(&self.units[ui]);
                            self.units[ui].hp -= 24.0 * mult;
                            self.units[ui].attack_flash = 8;
                            self.push_attack_anim(AttackAnim {
                                from_x: origin_x,
                                from_y: origin_y,
                                to_x: tx,
                                to_y: ty,
                                age: 0.0,
                                duration: 0.28,
                                color: [120, 238, 255],
                                kind: AttackAnimKind::ChainLightning,
                            });
                            chained.push((ui, tx, ty));
                            origin_x = tx;
                            origin_y = ty;
                        } else {
                            break;
                        }
                    }
                    if !chained.is_empty() {
                        self.blasts.push(BlastEffect {
                            x: bx,
                            y: by,
                            max_radius: 2.0,
                            age: 0.0,
                            duration: 0.24,
                            color: [130, 242, 255],
                        });
                    } else if let Some((di, dx, dy)) = self.find_dragon_in_range(bx, by, 13.5 + 4.0)
                    {
                        self.dragons[di].hp -= 30.0;
                        self.dragons[di].hurt_flash = 8;
                        if self.dragons[di].state == DragonState::Sleeping {
                            self.dragons[di].state = DragonState::Soaring;
                            self.dragons[di].state_timer = 45;
                        }
                        self.push_attack_anim(AttackAnim {
                            from_x: bx,
                            from_y: by,
                            to_x: dx,
                            to_y: dy,
                            age: 0.0,
                            duration: 0.28,
                            color: [120, 238, 255],
                            kind: AttackAnimKind::ChainLightning,
                        });
                        self.blasts.push(BlastEffect {
                            x: dx,
                            y: dy,
                            max_radius: 2.2,
                            age: 0.0,
                            duration: 0.24,
                            color: [130, 242, 255],
                        });
                    }
                }
                BuildingKind::WizardTower | BuildingKind::ArcaneWizard | BuildingKind::SorcererMage => {
                    let (cadence, range) = match b {
                        BuildingKind::ArcaneWizard => (34u64, 15.5f32),
                        BuildingKind::SorcererMage => (30u64, 14.5f32),
                        _ => (28u64, 14.0f32),
                    };
                    if phase % cadence == 0 {
                        let mut best: Option<(usize, f32, f32, f32)> = None;
                        for &(ui, ok, ux, uy) in &unit_snap {
                            if let Some(enemy_k) = ok {
                                if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                    let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                                    if d2 <= range * range
                                        && best.map(|b| d2 < b.3).unwrap_or(true)
                                    {
                                        best = Some((ui, ux, uy, d2));
                                    }
                                }
                            }
                        }
                        if let Some((ui, tx, ty, _)) = best {
                            let beam_col = match b {
                                BuildingKind::ArcaneWizard => {
                                    // True armor-piercing death ray + occasional teleport back!
                                    self.units[ui].hp -= 38.0;
                                    if self.rng.chance(0.35) {
                                        let push_x = (tx + (tx - bx).signum() * 5.0)
                                            .clamp(2.0, (WORLD_W - 3) as f32);
                                        let push_y = (ty + (ty - by).signum() * 5.0)
                                            .clamp(2.0, (WORLD_H - 3) as f32);
                                        if self.tile(push_x as usize, push_y as usize).is_walkable() {
                                            self.units[ui].x = push_x;
                                            self.units[ui].y = push_y;
                                        }
                                    }
                                    [218, 72, 255]
                                }
                                BuildingKind::SorcererMage => {
                                    let mult = self.unit_defense_multiplier(&self.units[ui]);
                                    self.units[ui].hp -= 26.0 * mult;
                                    self.units[ui].traits.add(Traits::CURSED);
                                    [255, 168, 52]
                                }
                                _ => {
                                    let mult = self.unit_defense_multiplier(&self.units[ui]);
                                    self.units[ui].hp -= 22.0 * mult;
                                    if !self.units[ui].inventory.has_torch()
                                        && !self.units[ui].traits.has(Traits::BLESSED)
                                    {
                                        self.units[ui].traits.add(Traits::CURSED);
                                    }
                                    [168, 96, 255]
                                }
                            };
                            self.units[ui].attack_flash = 7;
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: tx,
                                to_y: ty,
                                age: 0.0,
                                duration: 0.30,
                                color: beam_col,
                                kind: AttackAnimKind::ArcaneBeam,
                            });
                            self.blasts.push(BlastEffect {
                                x: tx,
                                y: ty,
                                max_radius: 2.2,
                                age: 0.0,
                                duration: 0.32,
                                color: beam_col,
                            });
                        } else if let Some((di, dx, dy)) =
                            self.find_dragon_in_range(bx, by, range + 4.0)
                        {
                            let (d_dmg, beam_col) = match b {
                                BuildingKind::ArcaneWizard => (44.0, [218, 72, 255]),
                                BuildingKind::SorcererMage => (30.0, [255, 168, 52]),
                                _ => (26.0, [168, 96, 255]),
                            };
                            self.dragons[di].hp -= d_dmg;
                            self.dragons[di].hurt_flash = 8;
                            if self.dragons[di].state == DragonState::Sleeping {
                                self.dragons[di].state = DragonState::Soaring;
                                self.dragons[di].state_timer = 45;
                            }
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: dx,
                                to_y: dy,
                                age: 0.0,
                                duration: 0.30,
                                color: beam_col,
                                kind: AttackAnimKind::ArcaneBeam,
                            });
                            self.blasts.push(BlastEffect {
                                x: dx,
                                y: dy,
                                max_radius: 2.4,
                                age: 0.0,
                                duration: 0.32,
                                color: beam_col,
                            });
                        }
                    }
                }
                BuildingKind::ArcherTower
                | BuildingKind::Watchtower
                | BuildingKind::RangersHideout
                | BuildingKind::MusketeerGarrison => {
                    let (cadence, range, dmg, col, anim_kind) = match b {
                        BuildingKind::RangersHideout => (
                            14u64,
                            12.5f32,
                            19.0f32,
                            [92, 238, 128],
                            AttackAnimKind::Arrow,
                        ),
                        BuildingKind::MusketeerGarrison => (
                            32u64,
                            18.0f32,
                            36.0f32,
                            [255, 242, 146],
                            AttackAnimKind::SniperTracer,
                        ),
                        BuildingKind::ArcherTower => (
                            18u64,
                            11.0f32,
                            16.0f32,
                            [248, 226, 132],
                            AttackAnimKind::Arrow,
                        ),
                        _ => (
                            26u64,
                            9.0f32,
                            11.0f32,
                            [248, 226, 132],
                            AttackAnimKind::Arrow,
                        ),
                    };
                    if phase % cadence == 0 {
                        let mut best: Option<(usize, f32, f32, f32)> = None;
                        for &(ui, ok, ux, uy) in &unit_snap {
                            if let Some(enemy_k) = ok {
                                if self.kingdoms[k_idx].is_at_war_with(enemy_k) {
                                    let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                                    if d2 <= range * range
                                        && best.map(|b| d2 < b.3).unwrap_or(true)
                                    {
                                        best = Some((ui, ux, uy, d2));
                                    }
                                }
                            }
                        }
                        if let Some((ui, tx, ty, _)) = best {
                            if b == BuildingKind::MusketeerGarrison {
                                // Sniper shot pierces half of armor and cannot be shield-blocked!
                                let mult = (self.unit_defense_multiplier(&self.units[ui]) + 1.0) * 0.5;
                                self.units[ui].hp -= dmg * mult;
                                self.units[ui].attack_flash = 7;
                            } else if !self.units[ui].inventory.has_shield()
                                || self.rng.chance(0.75)
                            {
                                let mult = self.unit_defense_multiplier(&self.units[ui]);
                                self.units[ui].hp -= dmg * mult;
                                self.units[ui].attack_flash = 5;
                                if b == BuildingKind::RangersHideout {
                                    // Wrath of the Forest vine snare!
                                    self.units[ui].action_cooldown =
                                        self.units[ui].action_cooldown.max(12);
                                }
                            }
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: tx,
                                to_y: ty,
                                age: 0.0,
                                duration: if b == BuildingKind::MusketeerGarrison {
                                    0.22
                                } else {
                                    0.26
                                },
                                color: col,
                                kind: anim_kind,
                            });
                            self.blasts.push(BlastEffect {
                                x: tx,
                                y: ty,
                                max_radius: 1.5,
                                age: 0.0,
                                duration: 0.20,
                                color: col,
                            });
                        } else if let Some((di, dx, dy)) =
                            self.find_dragon_in_range(bx, by, range + 4.0)
                        {
                            let d_dmg = match b {
                                BuildingKind::MusketeerGarrison => 42.0,
                                BuildingKind::RangersHideout => 22.0,
                                BuildingKind::ArcherTower => 18.0,
                                _ => 13.0,
                            };
                            self.dragons[di].hp -= d_dmg;
                            self.dragons[di].hurt_flash = 6;
                            if self.dragons[di].state == DragonState::Sleeping {
                                self.dragons[di].state = DragonState::Soaring;
                                self.dragons[di].state_timer = 45;
                            }
                            self.push_attack_anim(AttackAnim {
                                from_x: bx,
                                from_y: by,
                                to_x: dx,
                                to_y: dy,
                                age: 0.0,
                                duration: if b == BuildingKind::MusketeerGarrison {
                                    0.22
                                } else {
                                    0.26
                                },
                                color: col,
                                kind: anim_kind,
                            });
                            self.blasts.push(BlastEffect {
                                x: dx,
                                y: dy,
                                max_radius: 1.8,
                                age: 0.0,
                                duration: 0.22,
                                color: col,
                            });
                        }
                    }
                }
                BuildingKind::HealingShrine if phase % 15 == 0 => {
                    let mut healed_any = false;
                    for &(ui, uk, ux, uy) in &unit_snap {
                        if uk == Some(kid) {
                            let d2 = (ux - bx).powi(2) + (uy - by).powi(2);
                            if d2 <= 64.0 {
                                let u = &mut self.units[ui];
                                if u.hp < u.max_hp || u.traits.has(Traits::CURSED) {
                                    u.hp = (u.hp + 5.0).min(u.max_hp);
                                    u.traits.remove(Traits::CURSED);
                                    healed_any = true;
                                }
                            }
                        }
                    }
                    // Extinguish fire within 3 tiles of the shrine
                    let cx = (idx % WORLD_W) as isize;
                    let cy = (idx / WORLD_W) as isize;
                    for dy in -3isize..=3 {
                        for dx in -3isize..=3 {
                            let nx = cx + dx;
                            let ny = cy + dy;
                            if nx >= 0
                                && ny >= 0
                                && (nx as usize) < WORLD_W
                                && (ny as usize) < WORLD_H
                            {
                                let fidx = (ny as usize) * WORLD_W + (nx as usize);
                                self.fire[fidx] = 0;
                            }
                        }
                    }
                    if healed_any {
                        self.blasts.push(BlastEffect {
                            x: bx,
                            y: by,
                            max_radius: 2.6,
                            age: 0.0,
                            duration: 0.35,
                            color: [72, 242, 178],
                        });
                    }
                }
                _ => {}
            }
        }
    }

    fn step_units(&mut self) {
        let mut found_requests: Vec<(usize, Race, usize, usize)> = Vec::new();

        // Snapshot unit positions & kingdoms for fast combat/enemy lookup
        let unit_snap: Vec<(u32, Option<u32>, f32, f32)> = self
            .units
            .iter()
            .map(|u| (u.id, u.kingdom_id, u.x, u.y))
            .collect();

        let mut damage_queue: Vec<(usize, f32, Option<usize>)> = Vec::new();

        // What's standing about, for those who are out of doors to go round.
        let solid = self.solid_within(20);

        for i in 0..self.units.len() {
            let u_id = self.units[i].id;
            let race = self.units[i].race;
            let mut kid = self.units[i].kingdom_id;

            self.units[i].age_ticks += 1;
            if self.units[i].attack_flash > 0 {
                self.units[i].attack_flash -= 1;
            }

            // Old age check (unless Immortal, or somebody's own character)
            let max_age_years = match race {
                Race::Elf => 140,
                Race::Dwarf => 110,
                Race::Human => 78,
                Race::Orc => 65,
            };
            if !self.units[i].traits.has(Traits::IMMORTAL)
                && !self.units[i].own_mind
                && self.units[i].age_years() > max_age_years
                && self.rng.chance(0.008)
            {
                self.units[i].hp = -1.0;
                continue;
            }

            // Indoor home simulation when inside an enterable House/TownHall or Custom House
            if let Some((hx, hy)) = self.units[i].inside_home {
                let b_valid = hx < WORLD_W
                    && hy < WORLD_H
                    && (self.buildings[hy * WORLD_W + hx].is_enterable()
                        || self.custom_house_at(hx, hy).is_some());
                if !b_valid {
                    self.units[i].inside_home = None;
                    self.units[i].home_activity = "";
                    self.units[i].home_timer = 120;
                } else {
                    self.units[i].x = hx as f32 + 0.5;
                    self.units[i].y = hy as f32 + 0.5;
                    let mends = crate::village::health::mends(self, &self.units[i], 0.35);
                    self.units[i].hp = (self.units[i].hp + mends).min(self.units[i].max_hp);

                    // Out cold: where they fell is where they stay.
                    if self.units[i].is_out() {
                        continue;
                    }
                    crate::village::journal::step(self, i);
                    let strolls = crate::village::wander::wanders(&self.units[i]);
                    if self.units[i].seat.is_some() {
                        match (self.interior_plane(hx, hy), crate::village::seats::seat_of(self, &self.units[i])) {
                            (Some(_), Some(_)) if strolls => {}
                            (Some(room), Some(seat)) => {
                                crate::village::seats::step_seated(&mut self.units[i], seat, &room);
                                continue;
                            }
                            _ => self.units[i].seat = None,
                        }
                    }

                    // Larry has the bar to see to.
                    if crate::village::bar::keeps_bar(self, &self.units[i]) {
                        let taken = crate::village::bar::stools_taken(self);
                        crate::village::bar::step_keeper(&mut self.units[i], &mut self.rng, &taken);
                        continue;
                    }

                    // And Harry the gun shop.
                    if crate::village::gun_shop::keeps_shop(self, &self.units[i]) {
                        let guests = crate::village::gun_shop::at_the_counter(self);
                        crate::village::gun_shop::step_keeper(&mut self.units[i], &mut self.rng, &guests);
                        continue;
                    }

                    // And Bill the bank.
                    if crate::village::bank::keeps_bank(self, &self.units[i]) {
                        let guests = crate::village::bank::at_the_counter(self);
                        crate::village::bank::step_keeper(&mut self.units[i], &mut self.rng, &guests);
                        continue;
                    }

                    // And Dave the car dealership.
                    if crate::village::car_lot::keeps_shop(self, &self.units[i]) {
                        crate::village::car_lot::step_keeper(self, i);
                        continue;
                    }

                    // And Gwen the groceries, and Abe the auctions.
                    if crate::village::grocer::keeps_shop(self, &self.units[i]) {
                        crate::village::grocer::step_keeper(self, i);
                        continue;
                    }
                    // And Linda the coffee.
                    if crate::village::cafe::keeps_shop(self, &self.units[i]) {
                        crate::village::cafe::step_keeper(self, i);
                        continue;
                    }
                    if crate::village::auction::keeps_shop(self, &self.units[i]) {
                        crate::village::auction::step_keeper(self, i);
                        continue;
                    }
                    // And Walt the plans.
                    if crate::village::land::keeps_shop(self, &self.units[i]) {
                        crate::village::land::step_keeper(self, i);
                        continue;
                    }
                    // And Kit the animals.
                    if crate::village::pets::keeps_shop(self, &self.units[i]) {
                        crate::village::pets::step_keeper(self, i);
                        continue;
                    }
                    // And Jojo everybody.
                    if crate::village::hospital::keeps_shop(self, &self.units[i]) {
                        crate::village::hospital::step_keeper(self, i);
                        continue;
                    }
                    // And Lou the lockers.
                    if crate::village::storage::keeps_shop(self, &self.units[i]) {
                        crate::village::storage::step_keeper(self, i);
                        continue;
                    }

                    let room_plane = self.interior_plane(hx, hy);
                    // A saved spot can have furniture on it since the room was last redone.
                    if let Some(ref plane) = room_plane.as_ref().filter(|_| self.units[i].seat.is_none()) {
                        let u = &mut self.units[i];
                        if !plane.is_ground_norm(u.home_room_x, u.home_room_y) {
                            if let Some((fx, fy)) = plane.nearest_walkable_norm(u.home_room_x, u.home_room_y) {
                                (u.home_room_x, u.home_room_y) = (fx, fy);
                                (u.home_target_x, u.home_target_y) = (fx, fy);
                            }
                        }
                    }
                    let spots: &'static [(f32, f32, &'static str)] = self.home_spots_for(hx, hy);
                    let own = self.units[i].own_mind;
                    if own {
                        self.units[i].home_timer = u16::MAX;
                    }
                    let (x_lo, x_hi, y_lo, y_hi) = if let Some(p) = room_plane.as_ref().filter(|p| own && p.width >= 60) {
                        // (Wherever there's floor: a way round can go right along the wall.)
                        let (x, y) = (0.5 / p.width as f32, 0.5 / p.height as f32);
                        (x, 1.0 - x, y, 1.0 - y)
                    } else if room_plane.as_ref().map(|p| p.width >= 60).unwrap_or(false) {
                        (0.03, 0.97, 0.05, 0.96)
                    } else {
                        (0.14, 0.86, 0.16, 0.86)
                    };
                    let rdx = self.units[i].home_target_x - self.units[i].home_room_x;
                    let rdy = self.units[i].home_target_y - self.units[i].home_room_y;
                    let rdist = (rdx * rdx + rdy * rdy).sqrt();
                    if let Some(room) = room_plane.as_ref().filter(|p| strolls && p.width >= 60) {
                        // Whoever's at a loose end gets about by themselves.
                        crate::village::wander::step(self, i, room, (hx, hy));
                        if self.units[i].seat.is_some() {
                            continue;
                        }
                    } else if rdist > 0.01 {
                        let max_step = if room_plane.as_ref().map(|p| p.width >= 60).unwrap_or(false) {
                            if own { 0.0045 } else { 0.0085 }
                        } else {
                            0.026
                        };
                        let step = rdist.min(max_step);
                        let nx = (self.units[i].home_room_x + rdx / rdist * step).clamp(x_lo, x_hi);
                        let ny = (self.units[i].home_room_y + rdy / rdist * step).clamp(y_lo, y_hi);
                        if let Some(ref plane) = room_plane {
                            // (Somebody walking where they've chosen to gets there: the short way if
                            // there's nothing between, and otherwise round it.)
                            let (ax, ay) = (self.units[i].home_room_x, self.units[i].home_room_y);
                            let round = own && !(1..=(rdist / 0.0008) as usize).all(|k| {
                                let t = k as f32 * 0.0008 / rdist;
                                plane.is_ground_norm(ax + rdx * t, ay + rdy * t)
                            });
                            if !round && plane.is_ground_norm(nx, ny) {
                                self.units[i].home_room_x = nx;
                                self.units[i].home_room_y = ny;
                            } else if !round && plane.is_ground_norm(nx, self.units[i].home_room_y) {
                                self.units[i].home_room_x = nx;
                            } else if !round && plane.is_ground_norm(self.units[i].home_room_x, ny) {
                                self.units[i].home_room_y = ny;
                            } else {
                                // Route smoothly around interior partition walls & furniture via BFS
                                let sx = ((self.units[i].home_room_x.clamp(0.0, 0.999)) * plane.width as f32) as usize;
                                let sy = ((self.units[i].home_room_y.clamp(0.0, 0.999)) * plane.height as f32) as usize;
                                let tx = ((self.units[i].home_target_x.clamp(0.0, 0.999)) * plane.width as f32) as usize;
                                let ty = ((self.units[i].home_target_y.clamp(0.0, 0.999)) * plane.height as f32) as usize;
                                if let Some((bx, by)) = plane.next_step_toward(sx, sy, tx, ty) {
                                    let bwx = (bx as f32 + 0.5) / plane.width as f32;
                                    let bwy = (by as f32 + 0.5) / plane.height as f32;
                                    let sdx = bwx - self.units[i].home_room_x;
                                    let sdy = bwy - self.units[i].home_room_y;
                                    let sd = (sdx * sdx + sdy * sdy).sqrt().max(0.0001);
                                    let bstep = sd.min(max_step);
                                    let mx = (self.units[i].home_room_x + sdx / sd * bstep).clamp(x_lo, x_hi);
                                    let my = (self.units[i].home_room_y + sdy / sd * bstep).clamp(y_lo, y_hi);
                                    if plane.is_ground_norm(mx, my) {
                                        self.units[i].home_room_x = mx;
                                        self.units[i].home_room_y = my;
                                    } else {
                                        self.units[i].home_room_x = bwx.clamp(x_lo, x_hi);
                                        self.units[i].home_room_y = bwy.clamp(y_lo, y_hi);
                                    }
                                } else if own {
                                    // No way there: they stay where they are.
                                    let u = &mut self.units[i];
                                    (u.home_target_x, u.home_target_y, u.home_activity) = (u.home_room_x, u.home_room_y, crate::village::indoors::STANDING);
                                } else {
                                    // Unreachable spot — pick a new Ground target inside this building
                                    let sidx = self.rng.range_usize(spots.len());
                                    let (raw_tx, raw_ty, nact) = spots[sidx];
                                    let (gx, gy) = plane.nearest_ground_norm(raw_tx, raw_ty);
                                    self.units[i].home_target_x = gx;
                                    self.units[i].home_target_y = gy;
                                    self.units[i].home_activity = nact;
                                }
                            }
                        } else {
                            self.units[i].home_room_x = nx;
                            self.units[i].home_room_y = ny;
                        }
                    } else if !own
                        && self.units[i].home_timer > 25
                        && self.rng.chance(if room_plane
                            .as_ref()
                            .map(|p| p.width >= 60)
                            .unwrap_or(false)
                        {
                            0.006
                        } else {
                            0.05
                        })
                    {
                        let sidx = self.rng.range_usize(spots.len());
                        let (raw_tx, raw_ty, nact) = spots[sidx];
                        let (ntx, nty) = if let Some(ref plane) = room_plane {
                            plane.nearest_ground_norm(raw_tx, raw_ty)
                        } else {
                            (raw_tx, raw_ty)
                        };
                        self.units[i].home_target_x = ntx;
                        self.units[i].home_target_y = nty;
                        self.units[i].home_activity = nact;
                    }

                    if self.units[i].home_timer != u16::MAX {
                        self.units[i].home_timer = self.units[i].home_timer.saturating_sub(1);
                    }
                    let t_left = self.units[i].home_timer;
                    if t_left > 0 && t_left <= 25 {
                        self.units[i].home_target_x = 0.50;
                        self.units[i].home_target_y = if room_plane.as_ref().map(|p| p.width >= 60).unwrap_or(false) {
                            0.90
                        } else {
                            0.82
                        };
                        self.units[i].home_activity = crate::village::wander::LEAVING;
                    } else if t_left == 0 {
                        let px = hx as f32 + 0.5;
                        let py_porch = (hy as f32 + 1.5).min(WORLD_H as f32 - 2.0);
                        let porch_ok = self.units[i]
                            .can_traverse(self.tile(hx, (hy + 1).min(WORLD_H - 1)));
                        let py = if porch_ok { py_porch } else { hy as f32 + 0.5 };
                        self.units[i].inside_home = None;
                        self.units[i].home_activity = "";
                        self.units[i].home_timer = 220;
                        self.units[i].x = px;
                        self.units[i].y = py;
                        self.units[i].target_x = px;
                        self.units[i].target_y = py;
                        let name = self.units[i].name.clone();
                        self.push_event(format!("* {} stepped outside.", name));
                    }
                    continue;
                }
            }

            if self.units[i].is_out() {
                continue;
            }

            // (Somebody's own character never wanders off by itself.)
            if self.units[i].own_mind {
                self.units[i].agent_controlled = true;
                self.units[i].home_timer = self.units[i].home_timer.max(1);
            }

            // Outdoor unit periodically visits a nearby peaceful home (skipped for agent-controlled unless REST sets home_timer = 0)
            if !self.units[i].agent_controlled {
                self.units[i].home_timer = self.units[i].home_timer.saturating_sub(1);
            }
            if self.units[i].home_timer == 0 {
                let at_peace = kid
                    .and_then(|mk| self.kingdoms.iter().find(|k| k.id == mk))
                    .map(|k| k.at_war_with.is_empty())
                    .unwrap_or(true);
                if at_peace {
                    let ux = self.units[i].x;
                    let uy = self.units[i].y;
                    let mut nearby_home: Option<(usize, usize)> = None;
                    let cx = ux.floor() as isize;
                    let cy = uy.floor() as isize;
                    let mut best_d2 = 2.4f32 * 2.4f32;
                    for ny in (cy - 3).max(0)..=(cy + 3).min(WORLD_H as isize - 1) {
                        for nx in (cx - 3).max(0)..=(cx + 3).min(WORLD_W as isize - 1) {
                            let bidx = (ny as usize) * WORLD_W + (nx as usize);
                            if !self.buildings[bidx].is_enterable() {
                                continue;
                            }
                            let owner = self.owner[bidx];
                            let owner_ok = match kid {
                                Some(mk) => owner == mk || owner == 0,
                                None => owner == 0,
                            };
                            if !owner_ok {
                                continue;
                            }
                            let d2 = (nx as f32 + 0.5 - ux).powi(2) + (ny as f32 + 0.5 - uy).powi(2);
                            if d2 <= best_d2 {
                                best_d2 = d2;
                                nearby_home = Some((nx as usize, ny as usize));
                            }
                        }
                    }
                    if let Some((hx, hy)) = nearby_home.filter(|&at| !crate::village::land::locked_to(self, &self.units[i], at)) {
                        let sidx = self.rng.range_usize(HOME_SPOTS.len());
                        let (tx, ty, act) = HOME_SPOTS[sidx];
                        self.units[i].x = hx as f32 + 0.5;
                        self.units[i].y = hy as f32 + 0.5;
                        self.units[i].target_x = self.units[i].x;
                        self.units[i].target_y = self.units[i].y;
                        self.units[i].inside_home = Some((hx, hy));
                        self.units[i].home_room_x = 0.50;
                        self.units[i].home_room_y = 0.80;
                        self.units[i].home_target_x = tx;
                        self.units[i].home_target_y = ty;
                        self.units[i].home_timer = 240;
                        self.units[i].home_activity = act;
                        let name = self.units[i].name.clone();
                        self.push_event(format!("* {} went inside their Home.", name));
                        continue;
                    }
                }
            }

            // Fire / drowning damage (with Water Bucket firefighting & Diamond Armor fire resistance!)
            let gx = (self.units[i].x as usize).clamp(0, WORLD_W - 1);
            let gy = (self.units[i].y as usize).clamp(0, WORLD_H - 1);
            let tidx = gy * WORLD_W + gx;

            // Active Water Bucket usage: extinguish fire around the civilian and cool lava to Obsidian!
            // Decoupled from action_cooldown so firefighting never freezes wandering or detouring.
            if self.units[i].inventory.has_water_bucket()
                && ((self.tick_count + u_id as u64) % 4 == 0
                    || self.units[i].action_cooldown == 0)
            {
                let near_fire = self.fire[tidx] > 0
                    || (gx > 0 && self.fire[tidx - 1] > 0)
                    || (gx + 1 < WORLD_W && self.fire[tidx + 1] > 0)
                    || (gy > 0 && self.fire[tidx - WORLD_W] > 0)
                    || (gy + 1 < WORLD_H && self.fire[tidx + WORLD_W] > 0);
                if near_fire {
                    for dy in -2isize..=2 {
                        for dx in -2isize..=2 {
                            let nx = gx as isize + dx;
                            let ny = gy as isize + dy;
                            if nx >= 0 && ny >= 0 && nx < WORLD_W as isize && ny < WORLD_H as isize
                            {
                                let nidx = self.idx(nx as usize, ny as usize);
                                self.fire[nidx] = 0;
                                if self.tiles[nidx] == TileKind::Lava {
                                    self.tiles[nidx] = TileKind::Obsidian;
                                }
                            }
                        }
                    }
                    // Nudge target away from lingering lava/fire so civilian doesn't camp there
                    let tx = (self.units[i].x + (self.rng.next_f32() - 0.5) * 14.0)
                        .clamp(2.0, (WORLD_W - 3) as f32);
                    let ty = (self.units[i].y + (self.rng.next_f32() - 0.5) * 14.0)
                        .clamp(2.0, (WORLD_H - 3) as f32);
                    if self.units[i].can_traverse(self.tile(tx as usize, ty as usize)) {
                        self.units[i].target_x = tx;
                        self.units[i].target_y = ty;
                    }
                    self.blasts.push(BlastEffect {
                        x: self.units[i].x,
                        y: self.units[i].y,
                        max_radius: 2.8,
                        age: 0.0,
                        duration: 0.3,
                        color: [72, 188, 255],
                    });
                }
            }

            if self.fire[tidx] > 0 || self.tiles[tidx] == TileKind::Lava {
                let fire_dmg = if self.units[i].inventory.has_fire_resist() {
                    1.8
                } else {
                    6.0
                };
                self.units[i].hp -= fire_dmg;
                self.units[i].attack_flash = 4;
            }
            if self.tiles[tidx] == TileKind::DeepOcean && !self.units[i].has_boat {
                self.units[i].hp -= 3.5;
            }
            if self.units[i].hp <= 0.0 {
                continue;
            }

            // Torch & Glowstone healing / curse-warding aura
            if self.units[i].inventory.has_torch() && self.units[i].traits.has(Traits::CURSED) {
                self.units[i].traits.remove(Traits::CURSED);
            }
            if self.tiles[tidx] == TileKind::Glowstone {
                self.units[i].traits.remove(Traits::CURSED);
                if self.units[i].hp < self.units[i].max_hp {
                    self.units[i].hp = (self.units[i].hp + 1.4).min(self.units[i].max_hp);
                }
            }

            // Active consumable usage (Bread, Healing Potion, Golden Apple)
            if let Some(cons) = self.units[i].inventory.consumable {
                let hp_ratio = self.units[i].hp / self.units[i].max_hp.max(1.0);
                match cons {
                    ItemKind::Bread if hp_ratio < 0.65 => {
                        self.units[i].hp = (self.units[i].hp + 35.0).min(self.units[i].max_hp);
                        self.units[i].inventory.consumable = None;
                    }
                    ItemKind::HealingPotion if hp_ratio < 0.55 => {
                        self.units[i].hp = (self.units[i].hp + 60.0).min(self.units[i].max_hp);
                        self.units[i].traits.remove(Traits::CURSED);
                        self.units[i].inventory.consumable = None;
                        self.blasts.push(BlastEffect {
                            x: self.units[i].x,
                            y: self.units[i].y,
                            max_radius: 2.0,
                            age: 0.0,
                            duration: 0.28,
                            color: [255, 92, 168],
                        });
                    }
                    ItemKind::GoldenApple if hp_ratio < 0.45 => {
                        self.units[i].max_hp = (self.units[i].max_hp + 20.0).min(300.0);
                        self.units[i].hp = (self.units[i].hp + 80.0).min(self.units[i].max_hp);
                        self.units[i].traits.add(Traits::BLESSED);
                        self.units[i].traits.remove(Traits::CURSED);
                        self.units[i].inventory.consumable = None;
                        self.blasts.push(BlastEffect {
                            x: self.units[i].x,
                            y: self.units[i].y,
                            max_radius: 2.6,
                            age: 0.0,
                            duration: 0.36,
                            color: [255, 224, 72],
                        });
                    }
                    _ => {}
                }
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
                } else if !self.units[i].agent_controlled
                    && !self.units[i].traits.has(Traits::IMMORTAL)
                    && self.tiles[tidx].is_buildable()
                    && self.can_place_building(gx, gy, BuildingKind::TownHall)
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

            // Check for nearby enemy unit if kingdom is at war (Compass extends detection range!)
            let mut enemy_target: Option<(usize, f32, f32, f32)> = None;
            if let Some(my_k) = kid {
                if let Some(k_ref) = self.kingdoms.iter().find(|k| k.id == my_k && k.alive) {
                    if !k_ref.at_war_with.is_empty() {
                        let detect_r = if self.units[i].inventory.has_compass() {
                            52.0f32
                        } else {
                            34.0f32
                        };
                        let mut best_d2 = detect_r * detect_r;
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

            if self.units[i].detour_ticks > 0 {
                self.units[i].detour_ticks -= 1;
            }
            if self.units[i].chop_ticks > 0 {
                self.units[i].chop_ticks -= 1;
            }

            // Combat or marching/gathering
            if let Some((enemy_idx, ex, ey, d2)) = enemy_target {
                let atk_range = self.units[i].attack_range();
                let in_range = d2 <= atk_range * atk_range;
                // Preserve active obstacle detour until it expires or enemy is within attack range
                if self.units[i].detour_ticks == 0 || in_range {
                    // Active Ender Pearl teleportation: escape at low HP or blink onto distant enemy!
                    if self.units[i].inventory.consumable == Some(ItemKind::EnderPearl) {
                        let low_hp = self.units[i].hp < self.units[i].max_hp * 0.35;
                        let blink_in = !low_hp && d2 > 9.0 * 9.0 && d2 < 26.0 * 26.0;
                        if low_hp || blink_in {
                            let dest = if low_hp {
                                kid.and_then(|k| self.kingdoms.iter().find(|kd| kd.id == k))
                                    .map(|kd| (kd.capital.0 as f32 + 0.5, kd.capital.1 as f32 + 0.5))
                            } else {
                                let tx = (ex - 1.0).clamp(2.0, (WORLD_W - 3) as f32);
                                let ty = (ey - 1.0).clamp(2.0, (WORLD_H - 3) as f32);
                                Some((tx, ty))
                            };
                            if let Some((tx, ty)) = dest {
                                if self.units[i].can_traverse(self.tile(tx as usize, ty as usize)) {
                                    self.units[i].x = tx;
                                    self.units[i].y = ty;
                                    self.units[i].inventory.consumable = None;
                                    self.blasts.push(BlastEffect {
                                        x: tx,
                                        y: ty,
                                        max_radius: 2.5,
                                        age: 0.0,
                                        duration: 0.34,
                                        color: [188, 72, 245],
                                    });
                                }
                            }
                        }
                    }

                    self.units[i].target_x = ex;
                    self.units[i].target_y = ey;
                }
                if in_range && self.units[i].action_cooldown == 0 {
                    let tech = kid
                        .and_then(|k| self.kingdoms.iter().find(|kd| kd.id == k))
                        .map(|kd| kd.tech_level)
                        .unwrap_or(1);
                    let dmg = self.units[i].attack_damage(tech);
                    damage_queue.push((enemy_idx, dmg, Some(i)));
                    self.units[i].action_cooldown = 16;
                    self.units[i].attack_flash = 5;
                    let ux = self.units[i].x;
                    let uy = self.units[i].y;
                    if self.units[i].inventory.has_bow() {
                        self.push_attack_anim(AttackAnim {
                            from_x: ux,
                            from_y: uy,
                            to_x: ex,
                            to_y: ey,
                            age: 0.0,
                            duration: 0.24,
                            color: [248, 232, 162],
                            kind: AttackAnimKind::Arrow,
                        });
                        if d2 > 2.5 * 2.5 {
                            self.blasts.push(BlastEffect {
                                x: ex,
                                y: ey,
                                max_radius: 1.4,
                                age: 0.0,
                                duration: 0.18,
                                color: [248, 232, 162],
                            });
                        }
                    } else {
                        let slash_col = if self.units[i].inventory.has_diamond_gear() {
                            [84, 244, 252]
                        } else if self.units[i].traits.has(Traits::BLESSED) {
                            [255, 224, 96]
                        } else {
                            [232, 240, 248]
                        };
                        self.push_attack_anim(AttackAnim {
                            from_x: ux,
                            from_y: uy,
                            to_x: ex,
                            to_y: ey,
                            age: 0.0,
                            duration: 0.22,
                            color: slash_col,
                            kind: AttackAnimKind::SwordSlash,
                        });
                    }
                }
            } else {
                // Intentional woodcutting ONLY when explicitly tasked with ChopWood (chop_ticks > 0):
                // Never auto-chop trees during MoveTo, Explore, Follow, or obstacle detours!
                // Duration to fell one tree is 2x slower (% 8 == 0) with visible swing + wood-chip animation.
                if self.units[i].chop_ticks > 0 && (self.tick_count + u_id as u64) % 8 == 0 {
                    let mut forest_tile: Option<usize> = None;
                    if self.tiles[tidx] == TileKind::Forest {
                        forest_tile = Some(tidx);
                    } else {
                        for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                            let nx = gx as isize + dx;
                            let ny = gy as isize + dy;
                            if nx >= 0
                                && ny >= 0
                                && (nx as usize) < WORLD_W
                                && (ny as usize) < WORLD_H
                            {
                                let nidx = (ny as usize) * WORLD_W + (nx as usize);
                                if self.tiles[nidx] == TileKind::Forest {
                                    forest_tile = Some(nidx);
                                    break;
                                }
                            }
                        }
                    }

                    if let Some(fidx) = forest_tile {
                        let fx = fidx % WORLD_W;
                        let fy = fidx / WORLD_W;
                        let has_axe = self.units[i].inventory.tool == Some(ItemKind::IronAxe);
                        let chop_dmg = if has_axe { 3u8 } else { 2u8 };
                        if self.resource_hp[fidx] == 0 {
                            self.resource_hp[fidx] = TileKind::Forest.initial_resource_charges();
                        }
                        self.resource_hp[fidx] = self.resource_hp[fidx].saturating_sub(chop_dmg);
                        // Drive 60 FPS chopping swing animation on character + held tool
                        self.units[i].attack_flash = 6;
                        self.push_attack_anim(AttackAnim {
                            from_x: self.units[i].x,
                            from_y: self.units[i].y,
                            to_x: fx as f32 + 0.5,
                            to_y: fy as f32 + 0.5,
                            age: 0.0,
                            duration: 0.24,
                            color: [224, 178, 108],
                            kind: AttackAnimKind::SwordSlash,
                        });
                        // Wood-chip spark burst on every chop hit
                        self.blasts.push(BlastEffect {
                            x: fx as f32 + 0.5,
                            y: fy as f32 + 0.5,
                            max_radius: 0.75,
                            age: 0.0,
                            duration: 0.18,
                            color: [196, 152, 92],
                        });
                        if self.resource_hp[fidx] == 0 {
                            self.tiles[fidx] = TileKind::Plains;
                            let wood_gain = if has_axe { 3u8 } else { 2u8 };
                            self.units[i].wood = self.units[i].wood.saturating_add(wood_gain);
                            if let Some(my_k) = kid {
                                if let Some(k_mut) =
                                    self.kingdoms.iter_mut().find(|kd| kd.id == my_k && kd.alive)
                                {
                                    k_mut.wood += wood_gain as f32;
                                }
                            }
                            // Tree-fall leafy canopy + timber burst
                            self.blasts.push(BlastEffect {
                                x: fx as f32 + 0.5,
                                y: fy as f32 + 0.5,
                                max_radius: 1.55,
                                age: 0.0,
                                duration: 0.30,
                                color: [122, 176, 78],
                            });
                            self.blasts.push(BlastEffect {
                                x: fx as f32 + 0.5,
                                y: fy as f32 + 0.5,
                                max_radius: 1.15,
                                age: 0.0,
                                duration: 0.24,
                                color: [164, 118, 66],
                            });
                            if !self.units[i].has_boat && self.units[i].wood >= BOAT_WOOD_COST {
                                self.units[i].wood -= BOAT_WOOD_COST;
                                self.units[i].has_boat = true;
                                self.units[i].detour_ticks = 0;
                                self.units[i].chop_ticks = 0;
                                let uname = self.units[i].name.clone();
                                self.push_event(format!(
                                    "* {} felled trees and built a Wooden Boat!",
                                    uname
                                ));
                                self.blasts.push(BlastEffect {
                                    x: self.units[i].x,
                                    y: self.units[i].y,
                                    max_radius: 2.0,
                                    age: 0.0,
                                    duration: 0.30,
                                    color: [212, 162, 86],
                                });
                            } else if self.units[i].chop_ticks > 0 {
                                if let Some((nfx, nfy)) = self.find_nearest_forest(gx, gy, 24) {
                                    self.units[i].target_x = nfx as f32 + 0.5;
                                    self.units[i].target_y = nfy as f32 + 0.5;
                                    self.units[i].detour_ticks = 45;
                                    self.units[i].chop_ticks = self.units[i].chop_ticks.max(45);
                                }
                            }
                        }
                    }
                }

                // Universal stone mining: quarry Hills/Ore tiles for personal stone (1 stone -> Wall, 10 stone -> Building)
                if (!self.units[i].agent_controlled || self.units[i].detour_ticks > 0)
                    && ((self.tick_count + u_id as u64) % 4 == 2
                        || self.units[i].action_cooldown == 0)
                {
                    let is_stone_tile = |t: TileKind| {
                        matches!(
                            t,
                            TileKind::Hills
                                | TileKind::CoalOre
                                | TileKind::IronOre
                                | TileKind::DiamondOre
                                | TileKind::RedstoneOre
                                | TileKind::Obsidian
                                | TileKind::Clay
                        )
                    };
                    let mut stone_tile: Option<usize> = None;
                    if is_stone_tile(self.tiles[tidx]) {
                        stone_tile = Some(tidx);
                    } else {
                        for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                            let nx = gx as isize + dx;
                            let ny = gy as isize + dy;
                            if nx >= 0
                                && ny >= 0
                                && (nx as usize) < WORLD_W
                                && (ny as usize) < WORLD_H
                            {
                                let nidx = (ny as usize) * WORLD_W + (nx as usize);
                                if is_stone_tile(self.tiles[nidx]) {
                                    stone_tile = Some(nidx);
                                    break;
                                }
                            }
                        }
                    }
                    if let Some(sidx) = stone_tile {
                        let sx = sidx % WORLD_W;
                        let sy = sidx / WORLD_W;
                        let has_pick = self.units[i].inventory.pickaxe_tier() > 0;
                        let mine_dmg = if has_pick { 3u8 } else { 2u8 };
                        if self.resource_hp[sidx] == 0 {
                            self.resource_hp[sidx] = 2;
                        }
                        self.resource_hp[sidx] = self.resource_hp[sidx].saturating_sub(mine_dmg);
                        self.push_attack_anim(AttackAnim {
                            from_x: self.units[i].x,
                            from_y: self.units[i].y,
                            to_x: sx as f32 + 0.5,
                            to_y: sy as f32 + 0.5,
                            age: 0.0,
                            duration: 0.18,
                            color: [190, 194, 202],
                            kind: AttackAnimKind::SwordSlash,
                        });
                        if self.resource_hp[sidx] == 0 {
                            self.tiles[sidx] = if self.tiles[sidx] == TileKind::Clay {
                                TileKind::Sand
                            } else {
                                TileKind::Plains
                            };
                            let stone_gain = if has_pick { 3u8 } else { 2u8 };
                            self.units[i].stone = self.units[i].stone.saturating_add(stone_gain);
                            if let Some(my_k) = kid {
                                if let Some(k_mut) =
                                    self.kingdoms.iter_mut().find(|kd| kd.id == my_k && kd.alive)
                                {
                                    k_mut.stone += stone_gain as f32;
                                }
                            }
                            self.blasts.push(BlastEffect {
                                x: sx as f32 + 0.5,
                                y: sy as f32 + 0.5,
                                max_radius: 1.2,
                                age: 0.0,
                                duration: 0.22,
                                color: [184, 186, 192],
                            });
                            if self.units[i].detour_ticks > 0 && self.units[i].stone < BUILDING_STONE_COST {
                                if let Some((nsx, nsy)) = self.find_nearest_stone(gx, gy, 24) {
                                    self.units[i].target_x = nsx as f32 + 0.5;
                                    self.units[i].target_y = nsy as f32 + 0.5;
                                    self.units[i].detour_ticks = 45;
                                }
                            }
                        }
                    }
                }

                // Peaceful work: mine Minecraft ores, gather resources, craft items, farm, build, or patrol
                if self.units[i].action_cooldown == 0 {
                    if let Some(my_k) = kid {
                        let tech_contrib = self.units[i].tech_contribution();
                        let mining_mult = self.units[i]
                            .inventory
                            .tool
                            .map(ItemKind::mining_multiplier)
                            .unwrap_or(1.0);
                        let wood_mult = self.units[i]
                            .inventory
                            .tool
                            .map(ItemKind::wood_multiplier)
                            .unwrap_or(1.0);
                        let pick_tier = self.units[i].inventory.pickaxe_tier();

                        if let Some(k_mut) =
                            self.kingdoms.iter_mut().find(|kd| kd.id == my_k && kd.alive)
                        {
                            k_mut.tech_xp += tech_contrib * 0.65;
                            match self.tiles[tidx] {
                                TileKind::Farmland => k_mut.food += 2.8,
                                TileKind::Plains => k_mut.food += 1.0,
                                TileKind::Forest => {
                                    k_mut.wood += 2.2 * wood_mult;
                                    k_mut.food += 0.4;
                                }
                                TileKind::Hills => {
                                    k_mut.stone += 1.6 * mining_mult;
                                    k_mut.coal += 0.45 * mining_mult;
                                    k_mut.iron += 0.35 * mining_mult;
                                    if self.buildings[tidx] == BuildingKind::OreDeposit {
                                        k_mut.gold += 3.0 * mining_mult;
                                    }
                                }
                                TileKind::CoalOre => {
                                    k_mut.coal += 2.8 * mining_mult;
                                    k_mut.stone += 0.6 * mining_mult;
                                }
                                TileKind::IronOre => {
                                    k_mut.iron += 2.5 * mining_mult;
                                    k_mut.stone += 0.6 * mining_mult;
                                }
                                TileKind::DiamondOre => {
                                    let gain = if pick_tier >= 2 { 1.8 } else { 0.45 };
                                    k_mut.diamond += gain * mining_mult;
                                    k_mut.tech_xp += 0.8;
                                }
                                TileKind::RedstoneOre => {
                                    k_mut.redstone += 2.4 * mining_mult;
                                    k_mut.tech_xp += 1.8;
                                }
                                TileKind::Obsidian => {
                                    let gain = if pick_tier >= 3 { 1.8 } else { 0.4 };
                                    k_mut.obsidian += gain * mining_mult;
                                }
                                TileKind::Clay => {
                                    k_mut.clay += 2.5 * mining_mult;
                                    k_mut.stone += 1.2 * mining_mult;
                                }
                                TileKind::Glowstone => {
                                    k_mut.glowstone += 2.2 * mining_mult;
                                    k_mut.tech_xp += 1.4;
                                }
                                TileKind::Netherrack => {
                                    k_mut.coal += 1.2 * mining_mult;
                                    k_mut.stone += 0.9 * mining_mult;
                                }
                                TileKind::Ice => {
                                    k_mut.food += 0.7;
                                }
                                _ => {}
                            }

                            // Deplete mineable ores, hills, deposits & clay after harvesting (never auto-chop Forest just by walking through!)
                            let is_harvestable = matches!(
                                self.tiles[tidx],
                                TileKind::CoalOre
                                    | TileKind::IronOre
                                    | TileKind::DiamondOre
                                    | TileKind::RedstoneOre
                                    | TileKind::Obsidian
                                    | TileKind::Clay
                                    | TileKind::Glowstone
                                    | TileKind::Hills
                            ) || self.buildings[tidx] == BuildingKind::OreDeposit;
                            if is_harvestable {
                                let deplete = if pick_tier >= 2
                                    || self.units[i].inventory.tool == Some(ItemKind::IronAxe)
                                {
                                    2u8
                                } else {
                                    1u8
                                };
                                if self.resource_hp[tidx] == 0 {
                                    self.resource_hp[tidx] = 1;
                                }
                                self.resource_hp[tidx] =
                                    self.resource_hp[tidx].saturating_sub(deplete);
                                if self.resource_hp[tidx] == 0 {
                                    if self.buildings[tidx] == BuildingKind::OreDeposit {
                                        self.buildings[tidx] = BuildingKind::None;
                                        self.building_hp[tidx] = 0;
                                        self.tiles[tidx] = TileKind::Plains;
                                        self.blasts.push(BlastEffect {
                                            x: gx as f32 + 0.5,
                                            y: gy as f32 + 0.5,
                                            max_radius: 1.2,
                                            age: 0.0,
                                            duration: 0.22,
                                            color: [190, 186, 178],
                                        });
                                    } else {
                                        match self.tiles[tidx] {
                                            TileKind::CoalOre
                                            | TileKind::IronOre
                                            | TileKind::DiamondOre
                                            | TileKind::RedstoneOre
                                            | TileKind::Obsidian
                                            | TileKind::Glowstone
                                            | TileKind::Hills => {
                                                self.tiles[tidx] = TileKind::Plains;
                                                self.blasts.push(BlastEffect {
                                                    x: gx as f32 + 0.5,
                                                    y: gy as f32 + 0.5,
                                                    max_radius: 1.2,
                                                    age: 0.0,
                                                    duration: 0.22,
                                                    color: [190, 186, 178],
                                                });
                                            }
                                            TileKind::Clay => {
                                                self.tiles[tidx] = TileKind::Sand;
                                            }
                                            TileKind::Forest => {
                                                self.tiles[tidx] = TileKind::Plains;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }

                            // Autonomous civilian construction driven by local LLM decision (prioritized before crafting)
                            if self.owner[tidx] == my_k
                                && matches!(
                                    self.buildings[tidx],
                                    BuildingKind::None | BuildingKind::OreDeposit
                                )
                            {
                                let on_border =
                                    Self::is_kingdom_border_tile(&self.owner, gx, gy, my_k);
                                let flat_land =
                                    matches!(self.tiles[tidx], TileKind::Plains | TileKind::Clay);
                                let mut built_here = false;

                                if flat_land {
                                    if let Some(planned) = k_mut.planned_building {
                                        if Self::can_place_building_at(
                                            &self.buildings,
                                            &self.building_lock,
                                            gx,
                                            gy,
                                            planned,
                                        ) {
                                            let site_chance = if planned.prefers_border() {
                                                if on_border { 0.85 } else { 0.50 }
                                            } else {
                                                0.65
                                            };
                                            if self.rng.chance(site_chance)
                                                && try_pay_building_cost(
                                                    planned,
                                                    k_mut,
                                                    k_mut.build_decision_age >= 3,
                                                )
                                            {
                                                Self::place_building_raw(
                                                    &mut self.buildings,
                                                    &mut self.building_hp,
                                                    &mut self.building_lock,
                                                    tidx,
                                                    planned,
                                                );
                                                k_mut.planned_building = None;
                                                k_mut.build_decision_age = 0;
                                                built_here = true;
                                                self.blasts.push(BlastEffect {
                                                    x: gx as f32 + 0.5,
                                                    y: gy as f32 + 0.5,
                                                    max_radius: 2.0,
                                                    age: 0.0,
                                                    duration: 0.30,
                                                    color: [255, 224, 96],
                                                });
                                            }
                                        }
                                    }
                                }

                                // Civilians actively fortify their kingdom's entire 8-connected perimeter with a continuous Stone Wall
                                // (Disabled for AI agent characters — they only build what the AI explicitly creates)
                                if !built_here
                                    && !self.units[i].agent_controlled
                                    && !self.units[i].traits.has(Traits::IMMORTAL)
                                    && on_border
                                    && self.tiles[tidx].is_walkable()
                                    && Self::can_place_building_at(
                                        &self.buildings,
                                        &self.building_lock,
                                        gx,
                                        gy,
                                        BuildingKind::Wall,
                                    )
                                    && (k_mut.stone >= 1.5
                                        || k_mut.clay >= 1.5
                                        || k_mut.wood >= 2.0)
                                {
                                    let wall_chance = if !k_mut.at_war_with.is_empty() {
                                        0.85
                                    } else {
                                        0.75
                                    };
                                    if self.rng.chance(wall_chance) {
                                        if k_mut.stone >= 1.5 {
                                            k_mut.stone -= 1.5;
                                        } else if k_mut.clay >= 1.5 {
                                            k_mut.clay -= 1.5;
                                        } else {
                                            k_mut.wood -= 2.0;
                                        }
                                        Self::place_building_raw(
                                            &mut self.buildings,
                                            &mut self.building_hp,
                                            &mut self.building_lock,
                                            tidx,
                                            BuildingKind::Wall,
                                        );
                                        built_here = true;
                                        // Extend wall segment onto up to 2 adjacent empty border tiles (including corners) for a fully enclosed perimeter
                                        let mut laid_extra = 0usize;
                                        for (dx, dy) in [
                                            (-1isize, 0isize),
                                            (1, 0),
                                            (0, -1),
                                            (0, 1),
                                            (-1, -1),
                                            (1, -1),
                                            (-1, 1),
                                            (1, 1),
                                        ] {
                                            if laid_extra >= 2 {
                                                break;
                                            }
                                            let nx = gx as isize + dx;
                                            let ny = gy as isize + dy;
                                            if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                                                continue;
                                            }
                                            let ux = nx as usize;
                                            let uy = ny as usize;
                                            let nidx = uy * WORLD_W + ux;
                                            if self.owner[nidx] != my_k
                                                || !self.tiles[nidx].is_walkable()
                                                || !Self::can_place_building_at(
                                                    &self.buildings,
                                                    &self.building_lock,
                                                    ux,
                                                    uy,
                                                    BuildingKind::Wall,
                                                )
                                            {
                                                continue;
                                            }
                                            let n_border = Self::is_kingdom_border_tile(
                                                &self.owner,
                                                ux,
                                                uy,
                                                my_k,
                                            );
                                            if n_border && (k_mut.stone >= 1.0 || k_mut.clay >= 1.0 || k_mut.wood >= 1.5) {
                                                if k_mut.stone >= 1.0 {
                                                    k_mut.stone -= 1.0;
                                                } else if k_mut.clay >= 1.0 {
                                                    k_mut.clay -= 1.0;
                                                } else {
                                                    k_mut.wood -= 1.5;
                                                }
                                                Self::place_building_raw(
                                                    &mut self.buildings,
                                                    &mut self.building_hp,
                                                    &mut self.building_lock,
                                                    nidx,
                                                    BuildingKind::Wall,
                                                );
                                                laid_extra += 1;
                                            }
                                        }
                                        self.blasts.push(BlastEffect {
                                            x: gx as f32 + 0.5,
                                            y: gy as f32 + 0.5,
                                            max_radius: 1.3,
                                            age: 0.0,
                                            duration: 0.22,
                                            color: [198, 202, 210],
                                        });
                                    }
                                }

                                if !built_here
                                    && !self.units[i].agent_controlled
                                    && !self.units[i].traits.has(Traits::IMMORTAL)
                                    && !on_border
                                    && flat_land
                                    && k_mut.planned_building.is_none()
                                {
                                    if k_mut.stone >= 12.0
                                        && k_mut.iron >= 5.0
                                        && Self::can_place_building_at(
                                            &self.buildings,
                                            &self.building_lock,
                                            gx,
                                            gy,
                                            BuildingKind::Forge,
                                        )
                                        && self.rng.chance(0.06)
                                    {
                                        k_mut.stone -= 12.0;
                                        k_mut.iron -= 5.0;
                                        Self::place_building_raw(
                                            &mut self.buildings,
                                            &mut self.building_hp,
                                            &mut self.building_lock,
                                            tidx,
                                            BuildingKind::Forge,
                                        );
                                    } else if (k_mut.wood >= 14.0 || k_mut.clay >= 10.0)
                                        && self.rng.chance(0.07)
                                    {
                                        let want_watchtower =
                                            k_mut.stone >= 10.0 && self.rng.chance(0.22);
                                        let bkind = if want_watchtower {
                                            BuildingKind::Watchtower
                                        } else {
                                            BuildingKind::House
                                        };
                                        if Self::can_place_building_at(
                                            &self.buildings,
                                            &self.building_lock,
                                            gx,
                                            gy,
                                            bkind,
                                        ) {
                                            if k_mut.clay >= 10.0 {
                                                k_mut.clay -= 10.0;
                                            } else {
                                                k_mut.wood -= 14.0;
                                            }
                                            if want_watchtower {
                                                k_mut.stone -= 10.0;
                                            }
                                            Self::place_building_raw(
                                                &mut self.buildings,
                                                &mut self.building_hp,
                                                &mut self.building_lock,
                                                tidx,
                                                bkind,
                                            );
                                        } else if self.tiles[tidx] == TileKind::Plains
                                            && self.rng.chance(0.06)
                                        {
                                            self.tiles[tidx] = TileKind::Farmland;
                                        }
                                    } else if self.tiles[tidx] == TileKind::Plains
                                        && self.rng.chance(0.06)
                                    {
                                        self.tiles[tidx] = TileKind::Farmland;
                                    }
                                }
                            }

                            // Autonomously craft & equip one of the 20 Minecraft items once no building plan is waiting for ores
                            if k_mut.planned_building.is_none() {
                                try_craft_item(&mut self.units[i], k_mut, &mut self.rng);
                            }
                        }
                    }

                    // Pick next wander/patrol destination (45% chance pioneers roam from current position toward the frontier!)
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
                            } else if k_ref.expansion_budget >= 1.0 && self.rng.chance(0.55) {
                                // Walk to an expandable border tile to remove old wall, push frontier, and lay new stone wall
                                let war_list = &k_ref.at_war_with;
                                let mut found_frontier: Option<(f32, f32)> = None;
                                for _ in 0..24 {
                                    let sx = (gx as isize + self.rng.range_usize(33) as isize - 16)
                                        .clamp(1, (WORLD_W - 2) as isize)
                                        as usize;
                                    let sy = (gy as isize + self.rng.range_usize(33) as isize - 16)
                                        .clamp(1, (WORLD_H - 2) as isize)
                                        as usize;
                                    let sidx = sy * WORLD_W + sx;
                                    if self.owner[sidx] != my_k || !self.tiles[sidx].is_walkable() {
                                        continue;
                                    }
                                    let can_push = [sidx - 1, sidx + 1, sidx - WORLD_W, sidx + WORLD_W]
                                        .iter()
                                        .any(|&nidx| {
                                            let o = self.owner[nidx];
                                            self.tiles[nidx].is_walkable()
                                                && (o == 0 || (o != my_k && war_list.contains(&o)))
                                        });
                                    if can_push {
                                        found_frontier = Some((sx as f32 + 0.5, sy as f32 + 0.5));
                                        break;
                                    }
                                }
                                if let Some((bx, by)) = found_frontier {
                                    (bx, by, 0.3)
                                } else {
                                    (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 14.0)
                                }
                            } else if let Some(planned) = k_ref.planned_building.filter(|_| self.rng.chance(0.55)) {
                                // Seek an unlocked flat owned tile where the planned building fits without overlapping
                                let ux = self.units[i].x;
                                let uy = self.units[i].y;
                                let mut best_build: Option<(f32, f32, f32)> = None;
                                let r_scan = 18isize;
                                let y0 = (gy as isize - r_scan).max(0) as usize;
                                let y1 = (gy as isize + r_scan).min(WORLD_H as isize - 1) as usize;
                                let x0 = (gx as isize - r_scan).max(0) as usize;
                                let x1 = (gx as isize + r_scan).min(WORLD_W as isize - 1) as usize;
                                for sy in y0..=y1 {
                                    let row = sy * WORLD_W;
                                    for sx in x0..=x1 {
                                        let sidx = row + sx;
                                        if self.owner[sidx] != my_k
                                            || !matches!(
                                                self.tiles[sidx],
                                                TileKind::Plains | TileKind::Clay
                                            )
                                            || !self.can_place_building(sx, sy, planned)
                                        {
                                            continue;
                                        }
                                        let fx = sx as f32 + 0.5;
                                        let fy = sy as f32 + 0.5;
                                        let d2 = (fx - ux).powi(2) + (fy - uy).powi(2);
                                        if best_build.map(|b| d2 < b.2).unwrap_or(true) {
                                            best_build = Some((fx, fy, d2));
                                        }
                                    }
                                }
                                if let Some((bx, by, _)) = best_build {
                                    (bx, by, 0.2)
                                } else {
                                    (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 14.0)
                                }
                            } else if self.rng.chance(0.55)
                                && (k_ref.stone >= 1.5 || k_ref.clay >= 1.5 || k_ref.wood >= 2.0)
                            {
                                // Seek the nearest unfortified 8-connected border gap (including corners & shallow water)
                                // or an obsolete interior wall so the border becomes fully enclosed
                                let ux = self.units[i].x;
                                let uy = self.units[i].y;
                                let mut best_site: Option<(f32, f32, f32)> = None;
                                for sy in 0..WORLD_H {
                                    let row = sy * WORLD_W;
                                    for sx in 0..WORLD_W {
                                        let sidx = row + sx;
                                        if self.owner[sidx] != my_k
                                            || !self.tiles[sidx].is_walkable()
                                        {
                                            continue;
                                        }
                                        let is_border = Self::is_kingdom_border_tile(
                                            &self.owner,
                                            sx,
                                            sy,
                                            my_k,
                                        );
                                        if (is_border && !self.is_border_tile_sealed(sidx))
                                            || (!is_border
                                                && self.buildings[sidx] == BuildingKind::Wall)
                                        {
                                            let fx = sx as f32 + 0.5;
                                            let fy = sy as f32 + 0.5;
                                            let d2 = (fx - ux).powi(2) + (fy - uy).powi(2);
                                            if best_site.map(|b| d2 < b.2).unwrap_or(true) {
                                                best_site = Some((fx, fy, d2));
                                            }
                                        }
                                    }
                                }
                                if let Some((bx, by, _)) = best_site {
                                    (bx, by, 0.2)
                                } else {
                                    (self.units[i].x, self.units[i].y, 16.0)
                                }
                            } else if self.units[i].home_timer == 0
                                && k_ref.at_war_with.is_empty()
                                && self.rng.chance(0.35)
                            {
                                let ux = self.units[i].x;
                                let uy = self.units[i].y;
                                let mut nearest_door: Option<(f32, f32, f32)> = None;
                                for (bidx, &bk) in self.buildings.iter().enumerate() {
                                    if !bk.is_enterable() {
                                        continue;
                                    }
                                    let bo = self.owner[bidx];
                                    if bo != my_k && bo != 0 {
                                        continue;
                                    }
                                    let bx = (bidx % WORLD_W) as f32 + 0.5;
                                    let by = ((bidx / WORLD_W) as f32 + 1.4).min(WORLD_H as f32 - 2.0);
                                    let d2 = (bx - ux).powi(2) + (by - uy).powi(2);
                                    if nearest_door.map(|p| d2 < p.2).unwrap_or(true) {
                                        nearest_door = Some((bx, by, d2));
                                    }
                                }
                                if let Some((hx, hy, _)) = nearest_door {
                                    (hx, hy, 0.4)
                                } else {
                                    (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 16.0)
                                }
                            } else if self.rng.chance(0.45) {
                                (self.units[i].x, self.units[i].y, 18.0)
                            } else {
                                (k_ref.capital.0 as f32, k_ref.capital.1 as f32, 16.0)
                            }
                        } else {
                            (self.units[i].x, self.units[i].y, 10.0)
                        }
                    } else {
                        (self.units[i].x, self.units[i].y, 12.0)
                    };

                    if self.units[i].hold_ticks > 0 {
                        self.units[i].target_x = self.units[i].x;
                        self.units[i].target_y = self.units[i].y;
                    } else if self.units[i].agent_controlled {
                        // Agent-controlled characters only move when given an ad-hoc command.
                        // If they just walked onto an enterable house's tile, step inside onto the interior floor plane!
                        let tx = (self.units[i].target_x as usize).min(WORLD_W - 1);
                        let ty = (self.units[i].target_y as usize).min(WORLD_H - 1);
                        let at_target = (self.units[i].x - self.units[i].target_x).powi(2)
                            + (self.units[i].y - self.units[i].target_y).powi(2)
                            <= 1.35 * 1.35;
                        if at_target
                            && (self.custom_house_at(tx, ty).is_some()
                                || self.buildings[ty * WORLD_W + tx].is_enterable())
                        {
                            let uid = self.units[i].id;
                            self.enter_home(uid, tx, ty);
                        }
                    } else if self.units[i].detour_ticks == 0 {
                        let eff_spread: f32 = if self.units[i].chill_mode {
                            (spread as f32).min(4.5)
                        } else {
                            spread
                        };
                        let mut picked_x = (anchor_x + (self.rng.next_f32() - 0.5) * 2.0 * eff_spread)
                            .clamp(2.0, (WORLD_W - 3) as f32);
                        let mut picked_y = (anchor_y + (self.rng.next_f32() - 0.5) * 2.0 * eff_spread)
                            .clamp(2.0, (WORLD_H - 3) as f32);
                        if !self.units[i].can_traverse(self.tile(picked_x as usize, picked_y as usize)) || solid.at(picked_x, picked_y) {
                            for _ in 0..6 {
                                let cx = (anchor_x + (self.rng.next_f32() - 0.5) * 2.0 * eff_spread)
                                    .clamp(2.0, (WORLD_W - 3) as f32);
                                let cy = (anchor_y + (self.rng.next_f32() - 0.5) * 2.0 * eff_spread)
                                    .clamp(2.0, (WORLD_H - 3) as f32);
                                if self.units[i].can_traverse(self.tile(cx as usize, cy as usize)) && !solid.at(cx, cy) {
                                    picked_x = cx;
                                    picked_y = cy;
                                    break;
                                }
                            }
                        }
                        self.units[i].target_x = picked_x;
                        self.units[i].target_y = picked_y;
                    }
                    self.units[i].action_cooldown = if self.units[i].chill_mode {
                        120 + self.rng.range_usize(100) as u16
                    } else {
                        28 + self.rng.range_usize(26) as u16
                    };
                }
            }

            if self.units[i].action_cooldown > 0 {
                self.units[i].action_cooldown -= 1;
            }

            // Border wall maintenance & siege:
            // 1. Current civilians dismantle their own old interior walls when the border expands past them.
            // 2. Enemy civilians at war attack & destroy border walls / buildings (standing on or adjacent).
            if let Some(my_k) = kid {
                if (self.tick_count + u_id as u64) % 8 == 0 || self.units[i].action_cooldown == 0 {
                    let mut check_tiles = [tidx; 5];
                    let mut check_len = 1usize;
                    if gx > 0 {
                        check_tiles[check_len] = tidx - 1;
                        check_len += 1;
                    }
                    if gx + 1 < WORLD_W {
                        check_tiles[check_len] = tidx + 1;
                        check_len += 1;
                    }
                    if gy > 0 {
                        check_tiles[check_len] = tidx - WORLD_W;
                        check_len += 1;
                    }
                    if gy + 1 < WORLD_H {
                        check_tiles[check_len] = tidx + WORLD_W;
                        check_len += 1;
                    }

                    // (A) Dismantle own obsolete interior walls (no longer on the kingdom border)
                    let mut did_wall_action = false;
                    for &cidx in &check_tiles[..check_len] {
                        if self.owner[cidx] == my_k && self.buildings[cidx] == BuildingKind::Wall {
                            let cx = cidx % WORLD_W;
                            let cy = cidx / WORLD_W;
                            let still_on_border =
                                Self::is_kingdom_border_tile(&self.owner, cx, cy, my_k);
                            if !still_on_border {
                                self.building_hp[cidx] = self.building_hp[cidx].saturating_sub(45);
                                self.units[i].action_cooldown = 10;
                                self.units[i].attack_flash = 3;
                                self.push_attack_anim(AttackAnim {
                                    from_x: self.units[i].x,
                                    from_y: self.units[i].y,
                                    to_x: cx as f32 + 0.5,
                                    to_y: cy as f32 + 0.5,
                                    age: 0.0,
                                    duration: 0.20,
                                    color: [216, 212, 198],
                                    kind: AttackAnimKind::SwordSlash,
                                });
                                if self.building_hp[cidx] == 0 {
                                    self.clear_building(cidx);
                                    if let Some(k_mut) =
                                        self.kingdoms.iter_mut().find(|k| k.id == my_k)
                                    {
                                        k_mut.stone += 3.0;
                                    }
                                    self.blasts.push(BlastEffect {
                                        x: cx as f32 + 0.5,
                                        y: cy as f32 + 0.5,
                                        max_radius: 1.5,
                                        age: 0.0,
                                        duration: 0.24,
                                        color: [190, 186, 178],
                                    });
                                }
                                did_wall_action = true;
                                break;
                            }
                        }
                    }

                    // (A2) Civilian border expansion work: remove old border wall -> claim outer tile -> build new Stone Wall (~2%/yr budget)
                    if !did_wall_action {
                        let can_expand_budget = self
                            .kingdoms
                            .iter()
                            .find(|k| k.id == my_k && k.alive)
                            .map(|k| (k.expansion_budget >= 1.0, k.at_war_with.clone()))
                            .unwrap_or((false, Vec::new()));
                        if can_expand_budget.0 {
                            let war_list = &can_expand_budget.1;
                            for &bidx in &check_tiles[..check_len] {
                                if self.owner[bidx] != my_k {
                                    continue;
                                }
                                let bx = bidx % WORLD_W;
                                let by = bidx / WORLD_W;
                                if bx == 0 || bx + 1 >= WORLD_W || by == 0 || by + 1 >= WORLD_H {
                                    continue;
                                }
                                let neighbors = [bidx - 1, bidx + 1, bidx - WORLD_W, bidx + WORLD_W];
                                let outer_target = neighbors.iter().copied().find(|&nidx| {
                                    let o = self.owner[nidx];
                                    self.tiles[nidx].is_walkable()
                                        && !self.tiles[nidx].is_water()
                                        && (o == 0
                                            || (o != my_k
                                                && war_list.contains(&o)
                                                && !(self.buildings[nidx] == BuildingKind::Wall
                                                    && self.building_hp[nidx] > 0)))
                                }).or_else(|| {
                                    neighbors.iter().copied().find(|&nidx| {
                                        let o = self.owner[nidx];
                                        self.tiles[nidx].is_walkable()
                                            && (o == 0
                                                || (o != my_k
                                                    && war_list.contains(&o)
                                                    && !(self.buildings[nidx] == BuildingKind::Wall
                                                        && self.building_hp[nidx] > 0)))
                                    })
                                });

                                if let Some(nidx) = outer_target {
                                    if self.buildings[bidx] == BuildingKind::Wall {
                                        // Step 1: Remove the old border wall first so the border can advance
                                        self.building_hp[bidx] =
                                            self.building_hp[bidx].saturating_sub(60);
                                        self.units[i].attack_flash = 3;
                                        self.push_attack_anim(AttackAnim {
                                            from_x: self.units[i].x,
                                            from_y: self.units[i].y,
                                            to_x: bx as f32 + 0.5,
                                            to_y: by as f32 + 0.5,
                                            age: 0.0,
                                            duration: 0.20,
                                            color: [216, 212, 198],
                                            kind: AttackAnimKind::SwordSlash,
                                        });
                                        if self.building_hp[bidx] == 0 {
                                            self.clear_building(bidx);
                                            self.blasts.push(BlastEffect {
                                                x: bx as f32 + 0.5,
                                                y: by as f32 + 0.5,
                                                max_radius: 1.4,
                                                age: 0.0,
                                                duration: 0.22,
                                                color: [190, 186, 178],
                                            });
                                        }
                                    } else {
                                        // Step 2: Claim the new outer tile & build the new Stone Wall on the expanded border
                                        let nx = nidx % WORLD_W;
                                        let ny = nidx / WORLD_W;
                                        self.owner[nidx] = my_k;
                                        if self.buildings[nidx] == BuildingKind::Wall {
                                            self.clear_building(nidx);
                                        }
                                        if self.tiles[nidx].is_walkable() {
                                            self.try_place_building(nidx, BuildingKind::Wall);
                                        }
                                        if let Some(km) =
                                            self.kingdoms.iter_mut().find(|k| k.id == my_k)
                                        {
                                            km.expansion_budget =
                                                (km.expansion_budget - 1.0).max(0.0);
                                        }
                                        self.units[i].attack_flash = 3;
                                        self.push_attack_anim(AttackAnim {
                                            from_x: self.units[i].x,
                                            from_y: self.units[i].y,
                                            to_x: nx as f32 + 0.5,
                                            to_y: ny as f32 + 0.5,
                                            age: 0.0,
                                            duration: 0.20,
                                            color: [224, 228, 236],
                                            kind: AttackAnimKind::SwordSlash,
                                        });
                                        self.blasts.push(BlastEffect {
                                            x: nx as f32 + 0.5,
                                            y: ny as f32 + 0.5,
                                            max_radius: 1.5,
                                            age: 0.0,
                                            duration: 0.24,
                                            color: [210, 214, 222],
                                        });
                                    }
                                    did_wall_action = true;
                                    break;
                                }
                            }
                        }
                    }

                    // (A3) Seal any adjacent open 8-connected border tile with a Stone Wall so borders fully enclose
                    if !did_wall_action
                        && !self.units[i].agent_controlled
                        && !self.units[i].traits.has(Traits::IMMORTAL)
                    {
                        let planned_non_wall = self
                            .kingdoms
                            .iter()
                            .find(|k| k.id == my_k && k.alive)
                            .and_then(|k| k.planned_building)
                            .filter(|&b| b != BuildingKind::Wall);
                        for &cidx in &check_tiles[..check_len] {
                            let cx = cidx % WORLD_W;
                            let cy = cidx / WORLD_W;
                            if self.owner[cidx] == my_k
                                && self.tiles[cidx].is_walkable()
                                && self.can_place_building(cx, cy, BuildingKind::Wall)
                                && Self::is_kingdom_border_tile(&self.owner, cx, cy, my_k)
                            {
                                if let Some(planned) = planned_non_wall {
                                    if matches!(self.tiles[cidx], TileKind::Plains | TileKind::Clay)
                                        && self.can_place_building(cx, cy, planned)
                                    {
                                        continue;
                                    }
                                }
                                let paid = if let Some(k_mut) =
                                    self.kingdoms.iter_mut().find(|k| k.id == my_k && k.alive)
                                {
                                    if k_mut.stone >= 1.5 {
                                        k_mut.stone -= 1.5;
                                        true
                                    } else if k_mut.clay >= 1.5 {
                                        k_mut.clay -= 1.5;
                                        true
                                    } else if k_mut.wood >= 2.0 {
                                        k_mut.wood -= 2.0;
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                };
                                if paid {
                                    self.buildings[cidx] = BuildingKind::Wall;
                                    self.building_hp[cidx] = BuildingKind::Wall.max_hp();
                                    self.units[i].attack_flash = 3;
                                    self.blasts.push(BlastEffect {
                                        x: cx as f32 + 0.5,
                                        y: cy as f32 + 0.5,
                                        max_radius: 1.3,
                                        age: 0.0,
                                        duration: 0.22,
                                        color: [198, 202, 210],
                                    });
                                    did_wall_action = true;
                                    break;
                                }
                            }
                        }
                    }

                    // (B) Enemy siege on hostile border walls & buildings during war
                    if !did_wall_action {
                        let war_target = check_tiles[..check_len].iter().copied().find(|&cidx| {
                            let b = self.buildings[cidx];
                            let tk = self.owner[cidx];
                            tk != 0
                                && tk != my_k
                                && b != BuildingKind::None
                                && b != BuildingKind::OreDeposit
                                && self
                                    .kingdoms
                                    .iter()
                                    .find(|k| k.id == my_k)
                                    .map(|k| k.is_at_war_with(tk))
                                    .unwrap_or(false)
                        });
                        if let Some(cidx) = war_target {
                            let standing_b = self.buildings[cidx];
                            let cx = cidx % WORLD_W;
                            let cy = cidx / WORLD_W;
                            if standing_b == BuildingKind::Wall {
                                self.units[i].hp -= 1.2;
                            }
                            let tech = self
                                .kingdoms
                                .iter()
                                .find(|k| k.id == my_k)
                                .map(|k| k.tech_level)
                                .unwrap_or(1);
                            let siege =
                                (self.units[i].attack_damage(tech) * 0.85).clamp(10.0, 65.0) as u8;
                            self.building_hp[cidx] = self.building_hp[cidx].saturating_sub(siege);
                            self.units[i].action_cooldown = 12;
                            self.units[i].attack_flash = 4;
                            let anim_kind = if self.units[i].inventory.has_bow() {
                                AttackAnimKind::Arrow
                            } else {
                                AttackAnimKind::SwordSlash
                            };
                            self.push_attack_anim(AttackAnim {
                                from_x: self.units[i].x,
                                from_y: self.units[i].y,
                                to_x: cx as f32 + 0.5,
                                to_y: cy as f32 + 0.5,
                                age: 0.0,
                                duration: 0.22,
                                color: [248, 198, 120],
                                kind: anim_kind,
                            });
                            if self.building_hp[cidx] == 0 {
                                self.clear_building(cidx);
                                self.blasts.push(BlastEffect {
                                    x: cx as f32 + 0.5,
                                    y: cy as f32 + 0.5,
                                    max_radius: 1.9,
                                    age: 0.0,
                                    duration: 0.28,
                                    color: [184, 178, 170],
                                });
                            } else {
                                self.blasts.push(BlastEffect {
                                    x: cx as f32 + 0.5,
                                    y: cy as f32 + 0.5,
                                    max_radius: 1.0,
                                    age: 0.0,
                                    duration: 0.16,
                                    color: [204, 196, 184],
                                });
                            }
                        }
                    }
                }
            }

            // (Somebody felling trees goes in among them; anybody else goes round, and round whatever
            // else is standing there. On a bench is where they're meant to be.)
            let felling = self.units[i].chop_ticks > 0;
            let caught = !felling && self.units[i].seat.is_none() && solid.at(self.units[i].x, self.units[i].y);

            // Movement step with unwalkable-tile ejection, hold/stop state, axis-sliding, water/boat rules, and stuck-detour escape
            if let Some(ref mut anim) = self.units[i].active_anim {
                if anim.remaining_ticks != u16::MAX {
                    anim.remaining_ticks = anim.remaining_ticks.saturating_sub(1);
                    if anim.remaining_ticks == 0 {
                        self.units[i].active_anim = None;
                    }
                }
            }
            if self.units[i].hold_ticks > 0 {
                self.units[i].hold_ticks = self.units[i].hold_ticks.saturating_sub(1);
                self.units[i].target_x = self.units[i].x;
                self.units[i].target_y = self.units[i].y;
                self.units[i].stuck_ticks = 0;
            } else if caught || !self.units[i].can_traverse(self.tile(gx, gy)) {
                if let Some((wx, wy)) = self.find_nearest_open_land(gx, gy, 12) {
                    let tx = wx as f32 + 0.5;
                    let ty = wy as f32 + 0.5;
                    let edx = tx - self.units[i].x;
                    let edy = ty - self.units[i].y;
                    let edist = (edx * edx + edy * edy).sqrt();
                    let sp = if self.units[i].own_mind { crate::village::travel::PACE } else { self.units[i].move_speed().max(0.35) };
                    if edist <= sp * 1.6 {
                        self.units[i].x = tx;
                        self.units[i].y = ty;
                    } else {
                        self.units[i].x = (self.units[i].x + (edx / edist) * sp)
                            .clamp(1.0, (WORLD_W - 2) as f32);
                        self.units[i].y = (self.units[i].y + (edy / edist) * sp)
                            .clamp(1.0, (WORLD_H - 2) as f32);
                    }
                    self.units[i].target_x = tx;
                    self.units[i].target_y = ty;
                    self.units[i].stuck_ticks = 0;
                }
            } else {
                let prev_x = self.units[i].x;
                let prev_y = self.units[i].y;
                let dx = self.units[i].target_x - prev_x;
                let dy = self.units[i].target_y - prev_y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > 0.35 {
                    let mut sp = self.units[i].move_speed();
                    if self.tiles[tidx].is_water() && self.units[i].has_boat {
                        sp *= 1.15;
                    } else if self.tiles[tidx] == TileKind::Ice {
                        sp *= 1.45;
                    }
                    if let Some(my_k) = kid {
                        if self.buildings[tidx] == BuildingKind::Wall
                            && self.owner[tidx] != 0
                            && self.owner[tidx] != my_k
                        {
                            sp *= 0.40;
                        }
                    }

                    // Somebody's own character: the one pace, walking or driving, and stopping where
                    // they mean to.
                    if self.units[i].own_mind {
                        sp = crate::village::travel::PACE.min(dist);
                    }

                    let mut sx = (dx / dist) * sp;
                    let mut sy = (dy / dist) * sp;
                    // Something in the way: round it, or no further if there's no way round.
                    let mut at_a_stand = false;
                    if !felling && solid.at(prev_x + sx, prev_y + sy) {
                        let u = &self.units[i];
                        match solid.round((prev_x, prev_y), (u.target_x, u.target_y), |x, y| u.can_traverse(self.tile(x, y))) {
                            Some((ax, ay)) => {
                                let far = (ax - prev_x).hypot(ay - prev_y).max(0.001);
                                let step = sp.min(far);
                                (sx, sy) = ((ax - prev_x) / far * step, (ay - prev_y) / far * step);
                            }
                            None => at_a_stand = true,
                        }
                    }
                    let sign = if (u_id + self.units[i].stuck_ticks as u32) % 2 == 0 {
                        1.0f32
                    } else {
                        -1.0f32
                    };

                    let direct_nx = (prev_x + sx).clamp(1.0, (WORLD_W - 2) as f32);
                    let direct_ny = (prev_y + sy).clamp(1.0, (WORLD_H - 2) as f32);
                    let blocked_by_water = !self.units[i].has_boat
                        && self.tile(direct_nx as usize, direct_ny as usize).is_water();

                    let candidates = [
                        (prev_x + sx, prev_y + sy),
                        (prev_x + sx, prev_y),
                        (prev_x, prev_y + sy),
                        (prev_x - sy * sign, prev_y + sx * sign),
                        (prev_x + sy * sign, prev_y - sx * sign),
                    ];

                    let mut moved = false;
                    for (cx_try, cy_try) in candidates {
                        let nx = cx_try.clamp(1.0, (WORLD_W - 2) as f32);
                        let ny = cy_try.clamp(1.0, (WORLD_H - 2) as f32);
                        if at_a_stand {
                            break;
                        }
                        if self.units[i].can_traverse(self.tile(nx as usize, ny as usize)) && (felling || !solid.at(nx, ny)) {
                            let step_d2 = (nx - prev_x).powi(2) + (ny - prev_y).powi(2);
                            if step_d2 >= 0.002 {
                                self.units[i].x = nx;
                                self.units[i].y = ny;
                                moved = true;

                                // Wartime territory capture (peaceful expansion is done via civilian border wall work)
                                if let Some(my_k) = kid {
                                    let ux = nx as usize;
                                    let uy = ny as usize;
                                    let nidx = uy * WORLD_W + ux;
                                    let tile_k = self.owner[nidx];
                                    if tile_k != 0 && tile_k != my_k {
                                        let at_war = self
                                            .kingdoms
                                            .iter()
                                            .find(|k| k.id == my_k)
                                            .map(|k| k.is_at_war_with(tile_k))
                                            .unwrap_or(false);
                                        if at_war && self.rng.chance(0.06) {
                                            self.owner[nidx] = my_k;
                                        }
                                    }
                                }
                                break;
                            }
                        }
                    }

                    let actual_move = ((self.units[i].x - prev_x).powi(2)
                        + (self.units[i].y - prev_y).powi(2))
                    .sqrt();
                    if moved && actual_move >= 0.06 || at_a_stand && self.units[i].agent_controlled {
                        self.units[i].stuck_ticks = 0;
                    } else {
                        self.units[i].stuck_ticks = self.units[i].stuck_ticks.saturating_add(1);
                    }

                    // If blocked by water without a boat, non-agent units detour to chop wood;
                    // AI agents never randomly chop trees unless explicitly tasked with CHOP_WOOD!
                    if blocked_by_water
                        && !self.units[i].agent_controlled
                        && !self.units[i].traits.has(Traits::IMMORTAL)
                        && (self.units[i].stuck_ticks >= 2 || self.units[i].detour_ticks == 0)
                    {
                        if self.units[i].wood >= BOAT_WOOD_COST {
                            self.units[i].wood -= BOAT_WOOD_COST;
                            self.units[i].has_boat = true;
                            self.units[i].stuck_ticks = 0;
                            self.units[i].detour_ticks = 0;
                            self.units[i].chop_ticks = 0;
                            let uname = self.units[i].name.clone();
                            self.push_event(format!("* {} built a Wooden Boat at the shore!", uname));
                            self.blasts.push(BlastEffect {
                                x: self.units[i].x,
                                y: self.units[i].y,
                                max_radius: 2.0,
                                age: 0.0,
                                duration: 0.30,
                                color: [212, 162, 86],
                            });
                        } else if self.units[i].detour_ticks == 0 {
                            if let Some((fx, fy)) = self.find_nearest_forest(gx, gy, 28) {
                                self.units[i].target_x = fx as f32 + 0.5;
                                self.units[i].target_y = fy as f32 + 0.5;
                                self.units[i].detour_ticks = 50;
                                self.units[i].chop_ticks = 50;
                                self.units[i].stuck_ticks = 0;
                            }
                        }
                    }

                    if self.units[i].stuck_ticks >= 5 {
                        // Sample traversable detour targets around the obstacle (avoiding blocked vector)
                        let mut found_detour = false;
                        for attempt in 0..10 {
                            let angle = (attempt as f32 / 10.0) * std::f32::consts::TAU
                                + self.rng.next_f32() * 0.6;
                            let rad = 5.0 + self.rng.next_f32() * 7.0;
                            let tx =
                                (prev_x + angle.cos() * rad).clamp(2.0, (WORLD_W - 3) as f32);
                            let ty =
                                (prev_y + angle.sin() * rad).clamp(2.0, (WORLD_H - 3) as f32);
                            if self.units[i].can_traverse(self.tile(tx as usize, ty as usize)) && !solid.at(tx, ty) {
                                self.units[i].target_x = tx;
                                self.units[i].target_y = ty;
                                self.units[i].detour_ticks = 28;
                                self.units[i].stuck_ticks = 0;
                                found_detour = true;
                                break;
                            }
                        }
                        if !found_detour {
                            if let Some((wx, wy)) = self.find_nearest_open_land(gx, gy, 12) {
                                self.units[i].x = wx as f32 + 0.5;
                                self.units[i].y = wy as f32 + 0.5;
                                self.units[i].target_x = wx as f32 + 0.5;
                                self.units[i].target_y = wy as f32 + 0.5;
                                self.units[i].detour_ticks = 20;
                                self.units[i].stuck_ticks = 0;
                            }
                        }
                    }
                } else {
                    self.units[i].stuck_ticks = 0;
                }
            }

            // Gentle passive HP regen outside fire
            if self.fire[tidx] == 0 && self.units[i].hp < self.units[i].max_hp {
                let mends = crate::village::health::mends(self, &self.units[i], 0.15);
                self.units[i].hp = (self.units[i].hp + mends).min(self.units[i].max_hp);
            }
        }

        // Apply combat damage (with Armor reduction, Defense Auras & Shield blocking!) & record kills
        for (victim_idx, dmg, attacker_opt) in damage_queue {
            let def_mult = self
                .units
                .get(victim_idx)
                .map(|v| self.unit_defense_multiplier(v))
                .unwrap_or(1.0);
            if let Some(v) = self.units.get_mut(victim_idx) {
                if v.inventory.has_shield() && self.rng.chance(0.25) {
                    // Shield blocked the strike!
                    v.attack_flash = 2;
                    continue;
                }
                let mitigated = dmg * def_mult;
                let was_alive = v.hp > 0.0;
                v.hp -= mitigated;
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
                && self.can_place_building(gx, gy, BuildingKind::TownHall)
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
        crate::village::health::bury(self);
    }

    fn find_dragon_in_range(&self, bx: f32, by: f32, range: f32) -> Option<(usize, f32, f32)> {
        let max_d2 = range * range;
        let mut best: Option<(usize, f32, f32, f32)> = None;
        for (di, d) in self.dragons.iter().enumerate() {
            if d.hp <= 0.0 {
                continue;
            }
            let d2 = (d.x - bx).powi(2) + (d.y - by).powi(2);
            if d2 <= max_d2 && best.map(|b| d2 < b.3).unwrap_or(true) {
                best = Some((di, d.x, d.visual_y(), d2));
            }
        }
        best.map(|(di, x, vy, _)| (di, x, vy))
    }

    fn step_dragons(&mut self) {
        if self.dragons.is_empty() {
            return;
        }

        // Process dragon deaths from towers, lightning, or meteors
        let mut dead_indices: Vec<usize> = Vec::new();
        for (di, d) in self.dragons.iter().enumerate() {
            if d.hp <= 0.0 {
                dead_indices.push(di);
            }
        }
        if !dead_indices.is_empty() {
            for &di in &dead_indices {
                let d = &self.dragons[di];
                let dx = d.x;
                let dvy = d.visual_y();
                let gx = (d.x as isize).clamp(0, WORLD_W as isize - 1) as usize;
                let gy = (d.y as isize).clamp(0, WORLD_H as isize - 1) as usize;
                let tidx = gy * WORLD_W + gx;
                if !self.tiles[tidx].is_water() && !self.tiles[tidx].is_blast_resistant() {
                    self.fire[tidx] = 220;
                }
                self.blasts.push(BlastEffect {
                    x: dx,
                    y: dvy,
                    max_radius: 5.5,
                    age: 0.0,
                    duration: 0.65,
                    color: [255, 118, 42],
                });
                self.push_event(format!(
                    "* {} the {} Dragon was slain!",
                    d.name,
                    d.scale.name()
                ));
            }
            self.dragons.retain(|d| d.hp > 0.0);
        }
        if self.dragons.is_empty() {
            return;
        }

        // Snapshot outdoor units for fast dragon targeting
        let outdoor_units: Vec<(usize, f32, f32)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.hp > 0.0 && u.inside_home.is_none())
            .map(|(i, u)| (i, u.x, u.y))
            .collect();

        for di in 0..self.dragons.len() {
            self.dragons[di].age_ticks += 1;
            self.dragons[di].hurt_flash = self.dragons[di].hurt_flash.saturating_sub(1);
            self.dragons[di].breath_cooldown = self.dragons[di].breath_cooldown.saturating_sub(1);
            self.dragons[di].state_timer = self.dragons[di].state_timer.saturating_sub(1);

            if self.dragons[di].hurt_flash > 0 && self.dragons[di].state == DragonState::Sleeping
            {
                self.dragons[di].state = DragonState::Soaring;
                self.dragons[di].state_timer = 40;
            }

            let dx = self.dragons[di].x;
            let dy = self.dragons[di].y;
            let state = self.dragons[di].state;

            match state {
                DragonState::Sleeping => {
                    self.dragons[di].altitude = (self.dragons[di].altitude - 0.08).max(0.0);
                    self.dragons[di].vx *= 0.82;
                    self.dragons[di].vy *= 0.82;
                    let max_hp = self.dragons[di].max_hp;
                    self.dragons[di].hp = (self.dragons[di].hp + 0.65).min(max_hp);
                    if self.dragons[di].state_timer == 0 {
                        self.dragons[di].state = DragonState::Soaring;
                        self.dragons[di].state_timer = 50 + self.rng.range_usize(35) as u16;
                        let px = (self.rng.next_f32() * (WORLD_W - 16) as f32 + 8.0)
                            .clamp(6.0, (WORLD_W - 7) as f32);
                        let py = (self.rng.next_f32() * (WORLD_H - 16) as f32 + 8.0)
                            .clamp(6.0, (WORLD_H - 7) as f32);
                        self.dragons[di].target_x = px;
                        self.dragons[di].target_y = py;
                    }
                }
                DragonState::Soaring => {
                    self.dragons[di].altitude =
                        (self.dragons[di].altitude + (1.0 - self.dragons[di].altitude) * 0.14)
                            .min(1.0);

                    // Steer smoothly toward target_x, target_y
                    let to_tx = self.dragons[di].target_x - dx;
                    let to_ty = self.dragons[di].target_y - dy;
                    let tdist = (to_tx * to_tx + to_ty * to_ty).sqrt();
                    let speed = 0.56f32;
                    if tdist > 0.5 {
                        let dvx = (to_tx / tdist) * speed;
                        let dvy = (to_ty / tdist) * speed;
                        self.dragons[di].vx = self.dragons[di].vx * 0.82 + dvx * 0.18;
                        self.dragons[di].vy = self.dragons[di].vy * 0.82 + dvy * 0.18;
                    } else {
                        let px = (self.rng.next_f32() * (WORLD_W - 16) as f32 + 8.0)
                            .clamp(6.0, (WORLD_W - 7) as f32);
                        let py = (self.rng.next_f32() * (WORLD_H - 16) as f32 + 8.0)
                            .clamp(6.0, (WORLD_H - 7) as f32);
                        self.dragons[di].target_x = px;
                        self.dragons[di].target_y = py;
                    }

                    self.dragons[di].x =
                        (self.dragons[di].x + self.dragons[di].vx).clamp(3.0, (WORLD_W - 4) as f32);
                    self.dragons[di].y =
                        (self.dragons[di].y + self.dragons[di].vy).clamp(3.0, (WORLD_H - 4) as f32);

                    if self.dragons[di].breath_cooldown == 0 {
                        // Look for nearby units or kingdom buildings to swoop on
                        let mut best_target: Option<(f32, f32, f32)> = None;
                        for &(_, ux, uy) in &outdoor_units {
                            let d2 = (ux - dx).powi(2) + (uy - dy).powi(2);
                            if d2 <= 26.0 * 26.0 && best_target.map(|b| d2 < b.2).unwrap_or(true) {
                                best_target = Some((ux, uy, d2));
                            }
                        }
                        if best_target.is_none() {
                            let r = 20isize;
                            let cx = dx as isize;
                            let cy = dy as isize;
                            for ny in (cy - r).max(2)..=(cy + r).min(WORLD_H as isize - 3) {
                                for nx in (cx - r).max(2)..=(cx + r).min(WORLD_W as isize - 3) {
                                    let tidx = (ny as usize) * WORLD_W + (nx as usize);
                                    let b = self.buildings[tidx];
                                    if !matches!(
                                        b,
                                        BuildingKind::None
                                            | BuildingKind::OreDeposit
                                            | BuildingKind::Wall
                                    ) {
                                        let fx = nx as f32 + 0.5;
                                        let fy = ny as f32 + 0.5;
                                        let d2 = (fx - dx).powi(2) + (fy - dy).powi(2);
                                        if best_target.map(|p| d2 < p.2).unwrap_or(true) {
                                            best_target = Some((fx, fy, d2));
                                        }
                                    }
                                }
                            }
                        }
                        // Fallback: swoop on nearest forest/land tile so wild dragons still breathe fire
                        if best_target.is_none() && self.dragons[di].state_timer <= 8 {
                            let angle = self.rng.next_f32() * std::f32::consts::TAU;
                            let rad = 6.0 + self.rng.next_f32() * 7.0;
                            let fx = (dx + angle.cos() * rad).clamp(4.0, (WORLD_W - 5) as f32);
                            let fy = (dy + angle.sin() * rad).clamp(4.0, (WORLD_H - 5) as f32);
                            best_target = Some((fx, fy, rad * rad));
                        }

                        if let Some((tx, ty, _)) = best_target {
                            self.dragons[di].target_x = tx;
                            self.dragons[di].target_y = ty;
                            self.dragons[di].state = DragonState::Swooping;
                            self.dragons[di].state_timer = 32;
                        }
                    }

                    if self.dragons[di].state == DragonState::Soaring
                        && self.dragons[di].state_timer == 0
                    {
                        let gx = (self.dragons[di].x as usize).clamp(0, WORLD_W - 1);
                        let gy = (self.dragons[di].y as usize).clamp(0, WORLD_H - 1);
                        if self.dragons[di].hurt_flash == 0
                            && self.dragons[di].hp < self.dragons[di].max_hp * 0.65
                            && self.tile(gx, gy).is_walkable()
                            && !self.tiles[gy * WORLD_W + gx].is_water()
                        {
                            self.dragons[di].state = DragonState::Sleeping;
                            self.dragons[di].state_timer = 55;
                        } else {
                            let px = (self.rng.next_f32() * (WORLD_W - 16) as f32 + 8.0)
                                .clamp(6.0, (WORLD_W - 7) as f32);
                            let py = (self.rng.next_f32() * (WORLD_H - 16) as f32 + 8.0)
                                .clamp(6.0, (WORLD_H - 7) as f32);
                            self.dragons[di].target_x = px;
                            self.dragons[di].target_y = py;
                            self.dragons[di].state_timer = 55;
                        }
                    }
                }
                DragonState::Swooping => {
                    self.dragons[di].altitude =
                        self.dragons[di].altitude + (0.55 - self.dragons[di].altitude) * 0.18;

                    let tx = self.dragons[di].target_x;
                    let ty = self.dragons[di].target_y;
                    let to_tx = tx - dx;
                    let to_ty = ty - dy;
                    let tdist = (to_tx * to_tx + to_ty * to_ty).sqrt();
                    let speed = 0.72f32;
                    if tdist > 0.4 {
                        let dvx = (to_tx / tdist) * speed;
                        let dvy = (to_ty / tdist) * speed;
                        self.dragons[di].vx = self.dragons[di].vx * 0.72 + dvx * 0.28;
                        self.dragons[di].vy = self.dragons[di].vy * 0.72 + dvy * 0.28;
                    }
                    self.dragons[di].x =
                        (self.dragons[di].x + self.dragons[di].vx).clamp(3.0, (WORLD_W - 4) as f32);
                    self.dragons[di].y =
                        (self.dragons[di].y + self.dragons[di].vy).clamp(3.0, (WORLD_H - 4) as f32);

                    if tdist <= 7.5 && self.dragons[di].breath_cooldown == 0 {
                        self.dragons[di].state = DragonState::BreathingFire;
                        self.dragons[di].state_timer = 14;
                    } else if self.dragons[di].state_timer == 0 {
                        self.dragons[di].state = DragonState::Soaring;
                        self.dragons[di].state_timer = 45;
                    }
                }
                DragonState::BreathingFire => {
                    self.dragons[di].altitude =
                        self.dragons[di].altitude + (0.55 - self.dragons[di].altitude) * 0.2;

                    let tx = self.dragons[di].target_x;
                    let ty = self.dragons[di].target_y;
                    let ax = tx - self.dragons[di].x;
                    let ay = ty - self.dragons[di].y;
                    let alen = (ax * ax + ay * ay).sqrt();
                    let (dir_x, dir_y) = if alen > 0.25 {
                        (ax / alen, ay / alen)
                    } else {
                        let vlen =
                            (self.dragons[di].vx.powi(2) + self.dragons[di].vy.powi(2)).sqrt();
                        if vlen > 0.05 {
                            (self.dragons[di].vx / vlen, self.dragons[di].vy / vlen)
                        } else {
                            (1.0, 0.0)
                        }
                    };

                    // Slow glide while breathing fire
                    self.dragons[di].vx = dir_x * 0.22;
                    self.dragons[di].vy = dir_y * 0.22;
                    self.dragons[di].x =
                        (self.dragons[di].x + self.dragons[di].vx).clamp(3.0, (WORLD_W - 4) as f32);
                    self.dragons[di].y =
                        (self.dragons[di].y + self.dragons[di].vy).clamp(3.0, (WORLD_H - 4) as f32);

                    let from_x = self.dragons[di].x;
                    let from_vy = self.dragons[di].visual_y();
                    let cone_x = (self.dragons[di].x + dir_x * 4.5).clamp(2.0, (WORLD_W - 3) as f32);
                    let cone_y = (self.dragons[di].y + dir_y * 4.5).clamp(2.0, (WORLD_H - 3) as f32);

                    let timer = self.dragons[di].state_timer;
                    if timer >= 12 || timer % 2 == 0 {
                        self.push_attack_anim(AttackAnim {
                            from_x,
                            from_y: from_vy,
                            to_x: cone_x,
                            to_y: cone_y,
                            age: 0.0,
                            duration: 0.30,
                            color: [255, 138, 42],
                            kind: AttackAnimKind::DragonFire,
                        });
                    }

                    if timer == 13 || timer % 4 == 0 {
                        self.blasts.push(BlastEffect {
                            x: cone_x,
                            y: cone_y,
                            max_radius: 3.4,
                            age: 0.0,
                            duration: 0.34,
                            color: [255, 124, 36],
                        });

                        let cx = cone_x as isize;
                        let cy = cone_y as isize;
                        for fdy in -2isize..=2 {
                            for fdx in -2isize..=2 {
                                if fdx * fdx + fdy * fdy > 5 {
                                    continue;
                                }
                                let nx = cx + fdx;
                                let ny = cy + fdy;
                                if nx < 0
                                    || ny < 0
                                    || nx >= WORLD_W as isize
                                    || ny >= WORLD_H as isize
                                {
                                    continue;
                                }
                                let ux = nx as usize;
                                let uy = ny as usize;
                                let tidx = uy * WORLD_W + ux;
                                if self.tiles[tidx] == TileKind::TNT {
                                    self.fire[tidx] = 255;
                                } else if self.tiles[tidx] == TileKind::Ice {
                                    self.tiles[tidx] = TileKind::ShallowWater;
                                    self.fire[tidx] = 0;
                                } else if !self.tiles[tidx].is_water()
                                    && !self.tiles[tidx].is_blast_resistant()
                                {
                                    self.fire[tidx] = self.fire[tidx].max(220);
                                    if matches!(
                                        self.tiles[tidx],
                                        TileKind::Plains
                                            | TileKind::Forest
                                            | TileKind::Farmland
                                            | TileKind::Sand
                                    ) && self.rng.chance(0.45)
                                    {
                                        self.tiles[tidx] = TileKind::Scorched;
                                    }
                                }

                                let b = self.buildings[tidx];
                                if !matches!(b, BuildingKind::None | BuildingKind::OreDeposit) {
                                    self.building_hp[tidx] = self.building_hp[tidx].saturating_sub(42);
                                    if self.building_hp[tidx] == 0 {
                                        let was_enterable = b.is_enterable();
                                        self.clear_building(tidx);
                                        if was_enterable {
                                            for u in &mut self.units {
                                                if u.inside_home == Some((ux, uy)) {
                                                    u.inside_home = None;
                                                    u.home_activity = "";
                                                    u.home_timer = 140;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Burn outdoor units caught inside the flame cone
                        let flame_r2 = 3.2f32 * 3.2f32;
                        for ui in 0..self.units.len() {
                            if self.units[ui].hp <= 0.0 || self.units[ui].inside_home.is_some() {
                                continue;
                            }
                            let u = &self.units[ui];
                            let d2 = (u.x - cone_x).powi(2) + (u.y - cone_y).powi(2);
                            if d2 <= flame_r2 {
                                let fire_mult = if u.inventory.has_fire_resist() {
                                    0.35
                                } else {
                                    self.unit_defense_multiplier(u)
                                };
                                let was_alive = self.units[ui].hp > 0.0;
                                self.units[ui].hp -= 44.0 * fire_mult;
                                self.units[ui].attack_flash = 8;
                                if was_alive && self.units[ui].hp <= 0.0 {
                                    self.dragons[di].kills += 1;
                                }
                            }
                        }
                    }

                    if self.dragons[di].state_timer == 0 {
                        self.dragons[di].state = DragonState::Soaring;
                        self.dragons[di].breath_cooldown = 40;
                        self.dragons[di].state_timer = 45 + self.rng.range_usize(30) as u16;
                        let px = (self.dragons[di].x + dir_x * 9.0
                            + (self.rng.next_f32() - 0.5) * 12.0)
                            .clamp(6.0, (WORLD_W - 7) as f32);
                        let py = (self.dragons[di].y + dir_y * 9.0
                            + (self.rng.next_f32() - 0.5) * 12.0)
                            .clamp(6.0, (WORLD_H - 7) as f32);
                        self.dragons[di].target_x = px;
                        self.dragons[di].target_y = py;
                    }
                }
            }
        }

        // Remove any units incinerated this tick
        crate::village::health::bury(self);
    }

    fn found_kingdom(&mut self, race: Race, gx: usize, gy: usize) -> u32 {
        let id = self.next_kingdom_id;
        self.next_kingdom_id += 1;
        let color = KINGDOM_PALETTE[(id as usize - 1) % KINGDOM_PALETTE.len()];
        let mut name = String::new();
        for _ in 0..24 {
            let prefix = KINGDOM_PREFIXES[self.rng.range_usize(KINGDOM_PREFIXES.len())];
            let suffix = KINGDOM_SUFFIXES[self.rng.range_usize(KINGDOM_SUFFIXES.len())];
            let candidate = format!("{}{}", prefix, suffix);
            if !self.kingdoms.iter().any(|k| k.name == candidate) {
                name = candidate;
                break;
            }
        }
        if name.is_empty() {
            name = format!("Kingdom {}", id);
        }

        let idx = self.idx(gx, gy);
        self.place_building(idx, BuildingKind::TownHall);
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
            coal: 4.0,
            iron: 4.0,
            diamond: 0.0,
            redstone: 0.0,
            obsidian: 0.0,
            clay: 4.0,
            glowstone: 0.0,
            items_crafted: 0,
            tech_level: 1,
            tech_xp: 0.0,
            at_war_with: Vec::new(),
            planned_building: None,
            build_plan_reason: String::new(),
            build_decision_age: 0,
            expansion_budget: 0.0,
            alive: true,
        });

        self.push_event(format!("{} founded by {}s!", name, race.name()));
        id
    }

    fn claim_radius(&mut self, kingdom_id: u32, cx: usize, cy: usize, radius: i32) {
        let r2 = radius * radius;
        let start = self.idx(cx, cy);
        if self.owner[start] == 0 && self.tiles[start].is_walkable() {
            self.owner[start] = kingdom_id;
        }
        let mut queue = std::collections::VecDeque::new();
        let mut visited = vec![false; WORLD_W * WORLD_H];
        visited[start] = true;
        queue.push_back((cx, cy));
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || ny < 0 || nx >= WORLD_W as isize || ny >= WORLD_H as isize {
                    continue;
                }
                let rx = nx - cx as isize;
                let ry = ny - cy as isize;
                if (rx * rx + ry * ry) as i32 > r2 {
                    continue;
                }
                let ux = nx as usize;
                let uy = ny as usize;
                let idx = uy * WORLD_W + ux;
                if visited[idx] {
                    continue;
                }
                visited[idx] = true;
                if !self.tiles[idx].is_walkable() {
                    continue;
                }
                if self.owner[idx] == 0 {
                    self.owner[idx] = kingdom_id;
                }
                if self.owner[idx] == kingdom_id {
                    queue.push_back((ux, uy));
                }
            }
        }
    }

    fn has_land_frontier(&self, kid: u32) -> bool {
        let war_list = self
            .kingdoms
            .iter()
            .find(|k| k.id == kid && k.alive)
            .map(|k| k.at_war_with.as_slice())
            .unwrap_or(&[]);
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let idx = y * WORLD_W + x;
                if self.owner[idx] == kid || !self.tiles[idx].is_walkable() {
                    continue;
                }
                let o = self.owner[idx];
                if o != 0 && !war_list.contains(&o) {
                    continue;
                }
                let adj = (x > 0 && self.owner[idx - 1] == kid)
                    || (x + 1 < WORLD_W && self.owner[idx + 1] == kid)
                    || (y > 0 && self.owner[idx - WORLD_W] == kid)
                    || (y + 1 < WORLD_H && self.owner[idx + WORLD_W] == kid);
                if adj {
                    return true;
                }
            }
        }
        false
    }

    fn expand_kingdom_frontier(&mut self, kid: u32, max_tiles: usize) -> usize {
        if max_tiles == 0 {
            return 0;
        }
        let Some((k_name, war_list)) = self
            .kingdoms
            .iter()
            .find(|k| k.id == kid && k.alive)
            .map(|k| (k.name.clone(), k.at_war_with.clone()))
        else {
            return 0;
        };

        let unit_pts: Vec<(f32, f32)> = self
            .units
            .iter()
            .filter(|u| u.kingdom_id == Some(kid))
            .map(|u| (u.x, u.y))
            .collect();

        let mut candidates: Vec<(usize, f32)> = Vec::new();
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let idx = y * WORLD_W + x;
                if self.owner[idx] == kid || !self.tiles[idx].is_walkable() {
                    continue;
                }
                let cur_owner = self.owner[idx];
                if cur_owner != 0 && !war_list.contains(&cur_owner) {
                    continue;
                }

                let mut adj_owned = 0i32;
                if x > 0 && self.owner[idx - 1] == kid {
                    adj_owned += 1;
                }
                if x + 1 < WORLD_W && self.owner[idx + 1] == kid {
                    adj_owned += 1;
                }
                if y > 0 && self.owner[idx - WORLD_W] == kid {
                    adj_owned += 1;
                }
                if y + 1 < WORLD_H && self.owner[idx + WORLD_W] == kid {
                    adj_owned += 1;
                }
                if adj_owned == 0 {
                    continue;
                }

                let mut score = adj_owned as f32;
                let tx = x as f32 + 0.5;
                let ty = y as f32 + 0.5;
                if unit_pts
                    .iter()
                    .any(|&(ux, uy)| (ux - tx).powi(2) + (uy - ty).powi(2) <= 25.0)
                {
                    score += 5.0;
                }
                if self.tiles[idx].is_water() {
                    score -= 2.0;
                } else {
                    score += 1.0;
                }
                if cur_owner != 0
                    && self.buildings[idx] == BuildingKind::Wall
                    && self.building_hp[idx] > 0
                {
                    score -= 3.0;
                }
                score += self.rng.next_f32() * 0.4;
                candidates.push((idx, score));
            }
        }

        if !candidates.is_empty() {
            candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
            let mut claimed = 0usize;
            for (idx, _) in candidates.into_iter().take(max_tiles) {
                self.owner[idx] = kid;
                if self.buildings[idx] == BuildingKind::Wall {
                    self.clear_building(idx);
                }
                claimed += 1;
            }
            return claimed;
        }

        // Cross-ocean beachhead fallback when landmass is conquered and kingdom hits DeepOcean
        if max_tiles >= 2 {
            let owned_samples: Vec<(usize, usize)> = (0..(WORLD_W * WORLD_H))
                .step_by(3)
                .filter(|&i| self.owner[i] == kid)
                .map(|i| (i % WORLD_W, i / WORLD_W))
                .collect();
            if !owned_samples.is_empty() {
                let mut best: Option<(usize, usize, usize, usize)> = None;
                for y in (1..(WORLD_H - 1)).step_by(2) {
                    for x in (1..(WORLD_W - 1)).step_by(2) {
                        let idx = y * WORLD_W + x;
                        let o = self.owner[idx];
                        if o == kid || !self.tiles[idx].is_walkable() || self.tiles[idx].is_water() {
                            continue;
                        }
                        if o != 0 && !war_list.contains(&o) {
                            continue;
                        }
                        let mut min_d2 = usize::MAX;
                        for &(ox, oy) in &owned_samples {
                            let dx = ox.abs_diff(x);
                            let dy = oy.abs_diff(y);
                            let d2 = dx * dx + dy * dy;
                            if d2 < min_d2 {
                                min_d2 = d2;
                            }
                        }
                        if best.map(|b| min_d2 < b.3).unwrap_or(true) {
                            best = Some((idx, x, y, min_d2));
                        }
                    }
                }
                if let Some((bidx, bx, by, _)) = best {
                    self.owner[bidx] = kid;
                    let mut moved_pioneers = 0usize;
                    for u in &mut self.units {
                        if u.kingdom_id == Some(kid) && moved_pioneers < 2 {
                            u.x = bx as f32 + 0.5;
                            u.y = by as f32 + 0.5;
                            u.target_x = u.x;
                            u.target_y = u.y;
                            moved_pioneers += 1;
                        }
                    }
                    self.blasts.push(BlastEffect {
                        x: bx as f32 + 0.5,
                        y: by as f32 + 0.5,
                        max_radius: 3.0,
                        age: 0.0,
                        duration: 0.45,
                        color: [84, 196, 255],
                    });
                    self.push_event(format!("{} expanded across the sea!", k_name));
                    return 2;
                }
            }
        }

        0
    }

    fn step_kingdoms(&mut self) {
        // Every 30 ticks (twice per 60-tick year), update tech, slow 2%/yr border expansion, 90% victory, and diplomacy
        if self.tick_count % 30 != 0 {
            return;
        }

        let conquerable = self.conquerable_tile_count().max(1);
        let mut fallen_ids: Vec<(u32, String)> = Vec::new();
        let mut frontier_jobs: Vec<(u32, usize)> = Vec::new();
        let mut tech_events: Vec<String> = Vec::new();
        let mut winner: Option<VictoryInfo> = None;

        // Precompute area per kingdom before mutating kingdoms
        let areas: Vec<(u32, usize)> = self
            .kingdoms
            .iter()
            .filter(|k| k.alive)
            .map(|k| (k.id, self.kingdom_area(k.id)))
            .collect();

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

            let area = areas
                .iter()
                .find(|(id, _)| *id == k.id)
                .map(|(_, a)| *a)
                .unwrap_or(0);
            let frac = area as f32 / conquerable as f32;
            if conquerable >= 100 && frac >= 0.90 && winner.is_none() {
                winner = Some(VictoryInfo {
                    kingdom_id: k.id,
                    kingdom_name: k.name.clone(),
                    race: k.race,
                    year: 1 + self.tick_count / TICKS_PER_YEAR,
                    map_percent: frac * 100.0,
                    population: pop,
                });
                continue;
            }

            // Tech level progression
            let needed = (k.tech_level as f32) * 35.0;
            if k.tech_xp >= needed && k.tech_level < 12 {
                k.tech_xp -= needed;
                k.tech_level += 1;
                tech_events.push(format!("{} reached Tech Level {}!", k.name, k.tech_level));
            }

            if k.planned_building.is_some() {
                k.build_decision_age = k.build_decision_age.saturating_add(1);
                if k.build_decision_age >= 8 {
                    k.planned_building = None;
                    k.build_decision_age = 0;
                }
            }

            // Slow border expansion: +1% of current area per 30 ticks = 2% per 60-tick year!
            let half_year_gain = (area.max(1) as f32) * 0.01;
            let cap = (area.max(10) as f32) * 0.05;
            k.expansion_budget = (k.expansion_budget + half_year_gain).min(cap);
            if k.expansion_budget >= 1.0 {
                frontier_jobs.push((k.id, k.expansion_budget.floor() as usize));
            }
        }

        if let Some(v) = winner {
            let dt_str = self.clock_datetime();
            self.push_event(format!(
                "VICTORY! {} ({}s) conquered {:.1}% of the map on {}!",
                v.kingdom_name,
                v.race.name(),
                v.map_percent,
                dt_str
            ));
            self.victory = Some(v);
            return;
        }

        // Land border expansion is now performed physically by civilians working at the border
        // (removing old stone walls & laying new ones using expansion_budget).
        // Only trigger cross-ocean beachhead expansion when a kingdom has zero land frontier left.
        let mut boxed_in = false;
        for (kid, budget_tiles) in frontier_jobs {
            if !self.has_land_frontier(kid) {
                let claimed = if budget_tiles >= 2 {
                    self.expand_kingdom_frontier(kid, budget_tiles)
                } else {
                    0
                };
                if claimed == 0 {
                    boxed_in = true;
                } else if let Some(km) = self.kingdoms.iter_mut().find(|k| k.id == kid) {
                    km.expansion_budget = (km.expansion_budget - claimed as f32).max(0.0);
                }
            }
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

        // Occasional organic war declaration (boosted if boxed in and seeking 90% world conquest)
        let alive_ids: Vec<u32> = self
            .kingdoms
            .iter()
            .filter(|k| k.alive)
            .map(|k| k.id)
            .collect();
        let war_chance = if boxed_in { 0.12 } else { 0.025 };
        if alive_ids.len() >= 2 && self.rng.chance(war_chance) {
            let a = alive_ids[self.rng.range_usize(alive_ids.len())];
            let b = alive_ids[self.rng.range_usize(alive_ids.len())];
            if a != b {
                self.declare_war(a, b);
            }
        }
    }
}

fn try_pay_building_cost(kind: BuildingKind, k: &mut Kingdom, _discount: bool) -> bool {
    match kind {
        BuildingKind::Wall => {
            if k.stone >= WALL_STONE_COST as f32 {
                k.stone -= WALL_STONE_COST as f32;
                true
            } else {
                false
            }
        }
        BuildingKind::None | BuildingKind::OreDeposit => false,
        _ => {
            if k.wood >= BUILDING_WOOD_COST as f32 && k.stone >= BUILDING_STONE_COST as f32 {
                k.wood -= BUILDING_WOOD_COST as f32;
                k.stone -= BUILDING_STONE_COST as f32;
                true
            } else {
                false
            }
        }
    }
}

// ---- Autonomous Minecraft-Style Civilian Crafting (All 20 Items) ----

fn try_craft_item(unit: &mut Unit, k: &mut Kingdom, rng: &mut Rng) -> Option<ItemKind> {
    if !rng.chance(0.45) {
        return None;
    }

    // 1. Weapons (WoodenSword, StoneSword, IronSword, DiamondSword, Bow)
    let cur_w = unit.inventory.weapon.map(ItemKind::tier).unwrap_or(0);
    if cur_w < 4 && k.diamond >= 6.0 && k.iron >= 3.0 {
        k.diamond -= 6.0;
        k.iron -= 3.0;
        if unit.inventory.equip(ItemKind::DiamondSword) {
            k.items_crafted += 1;
            return Some(ItemKind::DiamondSword);
        }
    }
    if cur_w < 3 {
        let prefer_bow = unit.race == Race::Elf || rng.chance(0.30);
        if prefer_bow && k.wood >= 10.0 && (k.redstone >= 2.0 || unit.race == Race::Elf) {
            k.wood -= 10.0;
            k.redstone = (k.redstone - 2.0).max(0.0);
            if unit.inventory.equip(ItemKind::Bow) {
                k.items_crafted += 1;
                return Some(ItemKind::Bow);
            }
        }
        if k.iron >= 6.0 && k.coal >= 2.0 {
            k.iron -= 6.0;
            k.coal -= 2.0;
            if unit.inventory.equip(ItemKind::IronSword) {
                k.items_crafted += 1;
                return Some(ItemKind::IronSword);
            }
        }
    }
    if cur_w < 2 && k.stone >= 6.0 && k.wood >= 3.0 {
        k.stone -= 6.0;
        k.wood -= 3.0;
        if unit.inventory.equip(ItemKind::StoneSword) {
            k.items_crafted += 1;
            return Some(ItemKind::StoneSword);
        }
    }
    if cur_w == 0 && k.wood >= 6.0 {
        k.wood -= 6.0;
        if unit.inventory.equip(ItemKind::WoodenSword) {
            k.items_crafted += 1;
            return Some(ItemKind::WoodenSword);
        }
    }

    // 2. Tools (WoodenPickaxe, IronPickaxe, DiamondPickaxe, IronAxe)
    let cur_t = unit.inventory.tool.map(ItemKind::tier).unwrap_or(0);
    if cur_t < 4 && k.diamond >= 7.0 && k.wood >= 3.0 {
        k.diamond -= 7.0;
        k.wood -= 3.0;
        if unit.inventory.equip(ItemKind::DiamondPickaxe) {
            k.items_crafted += 1;
            return Some(ItemKind::DiamondPickaxe);
        }
    }
    if cur_t < 3 && k.iron >= 6.0 && k.wood >= 3.0 {
        k.iron -= 6.0;
        k.wood -= 3.0;
        if unit.inventory.equip(ItemKind::IronPickaxe) {
            k.items_crafted += 1;
            return Some(ItemKind::IronPickaxe);
        }
    }
    if cur_t < 2 && k.iron >= 5.0 && k.wood >= 4.0 && rng.chance(0.5) {
        k.iron -= 5.0;
        k.wood -= 4.0;
        if unit.inventory.equip(ItemKind::IronAxe) {
            k.items_crafted += 1;
            return Some(ItemKind::IronAxe);
        }
    }
    if cur_t == 0 && k.wood >= 6.0 {
        k.wood -= 6.0;
        if unit.inventory.equip(ItemKind::WoodenPickaxe) {
            k.items_crafted += 1;
            return Some(ItemKind::WoodenPickaxe);
        }
    }

    // 3. Armor & Offhand (LeatherArmor, IronArmor, DiamondArmor, Shield)
    let cur_a = unit.inventory.armor.map(ItemKind::tier).unwrap_or(0);
    if cur_a < 4 && k.diamond >= 9.0 && k.iron >= 4.0 {
        k.diamond -= 9.0;
        k.iron -= 4.0;
        if unit.inventory.equip(ItemKind::DiamondArmor) {
            k.items_crafted += 1;
            return Some(ItemKind::DiamondArmor);
        }
    }
    if cur_a < 3 && k.iron >= 8.0 && k.coal >= 3.0 {
        k.iron -= 8.0;
        k.coal -= 3.0;
        if unit.inventory.equip(ItemKind::IronArmor) {
            k.items_crafted += 1;
            return Some(ItemKind::IronArmor);
        }
    }
    if unit.inventory.offhand.is_none() && k.wood >= 6.0 && k.iron >= 4.0 {
        k.wood -= 6.0;
        k.iron -= 4.0;
        if unit.inventory.equip(ItemKind::Shield) {
            k.items_crafted += 1;
            return Some(ItemKind::Shield);
        }
    }
    if cur_a == 0 && k.food >= 12.0 {
        k.food -= 12.0;
        if unit.inventory.equip(ItemKind::LeatherArmor) {
            k.items_crafted += 1;
            return Some(ItemKind::LeatherArmor);
        }
    }

    // 4. Utility Gear (Torch, WaterBucket, Compass)
    let cur_u = unit.inventory.utility.map(ItemKind::tier).unwrap_or(0);
    if cur_u < 3 && k.iron >= 5.0 && k.redstone >= 4.0 {
        k.iron -= 5.0;
        k.redstone -= 4.0;
        if unit.inventory.equip(ItemKind::Compass) {
            k.items_crafted += 1;
            return Some(ItemKind::Compass);
        }
    }
    if cur_u < 2 && k.iron >= 6.0 {
        k.iron -= 6.0;
        if unit.inventory.equip(ItemKind::WaterBucket) {
            k.items_crafted += 1;
            return Some(ItemKind::WaterBucket);
        }
    }
    if cur_u == 0 && k.coal >= 3.0 && k.wood >= 3.0 {
        k.coal -= 3.0;
        k.wood -= 3.0;
        if unit.inventory.equip(ItemKind::Torch) {
            k.items_crafted += 1;
            return Some(ItemKind::Torch);
        }
    }

    // 5. Consumables & Relics (Bread, HealingPotion, EnderPearl, GoldenApple)
    if unit.inventory.consumable.is_none() {
        if k.gold >= 6.0 && k.food >= 8.0 {
            k.gold -= 6.0;
            k.food -= 8.0;
            if unit.inventory.equip(ItemKind::GoldenApple) {
                k.items_crafted += 1;
                return Some(ItemKind::GoldenApple);
            }
        }
        if k.obsidian >= 4.0 && k.redstone >= 4.0 {
            k.obsidian -= 4.0;
            k.redstone -= 4.0;
            if unit.inventory.equip(ItemKind::EnderPearl) {
                k.items_crafted += 1;
                return Some(ItemKind::EnderPearl);
            }
        }
        if k.glowstone >= 4.0 && k.food >= 6.0 {
            k.glowstone -= 4.0;
            k.food -= 6.0;
            if unit.inventory.equip(ItemKind::HealingPotion) {
                k.items_crafted += 1;
                return Some(ItemKind::HealingPotion);
            }
        }
        if k.food >= 10.0 {
            k.food -= 10.0;
            if unit.inventory.equip(ItemKind::Bread) {
                k.items_crafted += 1;
                return Some(ItemKind::Bread);
            }
        }
    }

    None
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

pub(crate) fn fbm(mut x: f32, mut y: f32, seed: u64) -> f32 {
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
        assert_eq!(
            world.units.len(),
            1,
            "world should start with exactly one starter character"
        );
    }

    #[test]
    fn single_character_does_not_auto_multiply() {
        let mut world = World::generate(42);
        assert_eq!(world.units.len(), 1);
        for _ in 0..300 {
            world.tick();
        }
        assert_eq!(
            world.units.len(),
            1,
            "single character must not auto-multiply without player action"
        );
    }

    #[test]
    fn kingdoms_found_and_genius_advances_tech_faster() {
        let mut world = World::generate(77);
        // Run 250 ticks — characters must NOT randomly found kingdoms or claim borders on their own
        for _ in 0..250 {
            world.tick();
        }
        assert!(
            world.kingdoms.is_empty(),
            "characters must not randomly found kingdoms or borders on their own"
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
        world.apply_power(GodPower::RaiseLand, 80, 50, 20);
        let ka = world.found_kingdom(Race::Human, 68, 50);
        let kb = world.found_kingdom(Race::Orc, 92, 50);
        if let Some(uid) = world.spawn_unit(Race::Human, 68.0, 50.0, Traits(Traits::IMMORTAL)) {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.kingdom_id = Some(ka);
            }
        }
        if let Some(uid) = world.spawn_unit(Race::Orc, 92.0, 50.0, Traits(Traits::IMMORTAL)) {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.kingdom_id = Some(kb);
            }
        }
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

    #[test]
    fn minecraft_elements_tnt_obsidian_netherrack_and_ice_physics() {
        let mut world = World::generate(314);
        world.apply_power(GodPower::RaiseLand, 60, 50, 10);

        // 1. Rain on Lava produces Obsidian
        let lava_idx = world.idx(55, 50);
        world.tiles[lava_idx] = TileKind::Lava;
        world.apply_power(GodPower::Rain, 55, 50, 2);
        assert_eq!(world.tile(55, 50), TileKind::Obsidian);

        // 2. TNT explodes when ignited while adjacent Obsidian resists the blast
        world.apply_power(GodPower::Obsidian, 62, 50, 1);
        world.apply_power(GodPower::TNT, 60, 50, 1);
        let tnt_idx = world.idx(60, 50);
        world.fire[tnt_idx] = 255;
        world.tick();
        assert_eq!(world.tile(60, 50), TileKind::Scorched);
        assert_eq!(
            world.tile(62, 50),
            TileKind::Obsidian,
            "Obsidian must resist TNT blasts"
        );

        // 3. Netherrack burns indefinitely until Rain extinguishes it
        let nr_idx = world.idx(70, 50);
        world.tiles[nr_idx] = TileKind::Netherrack;
        world.fire[nr_idx] = 200;
        for _ in 0..80 {
            world.tick();
        }
        assert!(
            world.fire[nr_idx] > 0,
            "Netherrack should keep burning eternally"
        );
        world.apply_power(GodPower::Rain, 70, 50, 2);
        assert_eq!(world.fire[nr_idx], 0);

        // 4. Ice melts into ShallowWater when touched by Fire
        let ice_idx = world.idx(75, 50);
        world.tiles[ice_idx] = TileKind::Ice;
        world.fire[ice_idx] = 180;
        world.tick();
        assert_eq!(world.tile(75, 50), TileKind::ShallowWater);
    }

    #[test]
    fn twenty_minecraft_items_equip_and_activate() {
        assert_eq!(ItemKind::ALL.len(), 20);

        let mut world = World::generate(555);
        world.apply_power(GodPower::RaiseLand, 80, 50, 8);
        let uid = world
            .spawn_unit(Race::Human, 80.0, 50.0, Traits::default())
            .expect("unit should spawn");

        // Verify tier progression & combat stats
        let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
        let base_atk = u.attack_damage(1);
        assert!(u.inventory.equip(ItemKind::WoodenSword));
        assert!(u.inventory.equip(ItemKind::DiamondSword));
        assert!(u.attack_damage(1) >= base_atk + 24.0);
        assert!(u.inventory.equip(ItemKind::DiamondArmor));
        assert!((u.damage_multiplier() - 0.5).abs() < 0.01);
        assert!(u.inventory.equip(ItemKind::WaterBucket));
        assert!(u.inventory.equip(ItemKind::GoldenApple));

        // Verify Golden Apple activates when HP is low & Water Bucket extinguishes fire
        u.hp = u.max_hp * 0.3;
        u.action_cooldown = 0;
        let fidx = world.idx(80, 50);
        world.fire[fidx] = 200;
        world.tick();

        let u_after = world.units.iter().find(|u| u.id == uid).unwrap();
        assert_eq!(world.fire[fidx], 0, "Water Bucket must extinguish fire");
        assert!(
            u_after.traits.has(Traits::BLESSED),
            "Golden Apple must bless and heal injured unit"
        );
        assert!(u_after.inventory.consumable.is_none());
    }

    #[test]
    fn civilians_never_get_stuck_on_mountain_or_metal_ores() {
        let mut world = World::generate(707);
        world.apply_power(GodPower::RaiseLand, 80, 50, 16);

        // 1. Painting Mountain directly over a civilian evicts them to a walkable tile
        let uid = world
            .spawn_unit(Race::Human, 80.0, 50.0, Traits::default())
            .expect("unit should spawn");
        world.apply_power(GodPower::Mountain, 80, 50, 2);
        for _ in 0..5 {
            world.tick();
        }
        let u = world.units.iter().find(|u| u.id == uid).unwrap();
        assert!(
            world.tile(u.x as usize, u.y as usize).is_walkable(),
            "unit must be evicted off Mountain onto walkable tile"
        );

        // 2. Warring units separated by a Mountain + IronOre + Obsidian ridge detour around and never freeze
        let mut world2 = World::generate(808);
        world2.apply_power(GodPower::RaiseLand, 80, 50, 22);
        let ka = world2.found_kingdom(Race::Human, 66, 50);
        let kb = world2.found_kingdom(Race::Orc, 94, 50);
        world2.declare_war(ka, kb);

        // Build an impassable Mountain barrier flanked by IronOre & Obsidian
        for y in 40..60 {
            let m_idx = world2.idx(80, y);
            world2.tiles[m_idx] = TileKind::Mountain;
            let o_idx = world2.idx(79, y);
            world2.tiles[o_idx] = TileKind::IronOre;
            let ob_idx = world2.idx(81, y);
            world2.tiles[ob_idx] = TileKind::Obsidian;
        }

        let runner_id = world2
            .spawn_unit(Race::Human, 78.0, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(r) = world2.units.iter_mut().find(|u| u.id == runner_id) {
            r.kingdom_id = Some(ka);
            r.target_x = 94.0;
            r.target_y = 50.0;
            r.action_cooldown = 120;
        }

        let mut last_pos = (0.0f32, 0.0f32);
        let mut same_ticks = 0usize;
        let mut max_same_ticks = 0usize;
        for _ in 0..120 {
            world2.tick();
            if let Some(r) = world2.units.iter().find(|u| u.id == runner_id) {
                // (Resting where they were going isn't freezing.)
                let there = (r.x - r.target_x).hypot(r.y - r.target_y) < 0.35;
                if !there && (r.x - last_pos.0).abs() < 0.02 && (r.y - last_pos.1).abs() < 0.02 {
                    same_ticks += 1;
                    max_same_ticks = max_same_ticks.max(same_ticks);
                } else {
                    same_ticks = 0;
                }
                last_pos = (r.x, r.y);
            }
        }
        assert!(
            max_same_ticks < 15,
            "civilian must detour instead of freezing for {} ticks",
            max_same_ticks
        );

        // 3. WaterBucket civilian next to burning Netherrack extinguishes fire and keeps moving
        let mut world3 = World::generate(909);
        world3.apply_power(GodPower::RaiseLand, 80, 50, 10);
        let nr_idx = world3.idx(81, 50);
        world3.tiles[nr_idx] = TileKind::Netherrack;
        world3.fire[nr_idx] = 200;
        let wb_id = world3
            .spawn_unit(Race::Human, 80.0, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world3.units.iter_mut().find(|u| u.id == wb_id) {
            u.inventory.equip(ItemKind::WaterBucket);
            u.action_cooldown = 0;
            u.target_x = 85.0;
            u.target_y = 50.0;
        }
        for _ in 0..25 {
            world3.tick();
        }
        let wb_u = world3.units.iter().find(|u| u.id == wb_id).unwrap();
        assert_eq!(world3.fire[nr_idx], 0, "WaterBucket must extinguish fire");
        assert!(
            (wb_u.x - 80.5).abs() > 0.8 || (wb_u.y - 50.5).abs() > 0.8,
            "WaterBucket unit must keep moving instead of getting stuck"
        );
    }

    #[test]
    fn attack_and_defense_buildings_operate_and_breach() {
        let mut world = World::generate(1010);
        world.apply_power(GodPower::RaiseLand, 80, 50, 20);
        let ka = world.found_kingdom(Race::Human, 70, 50);
        let kb = world.found_kingdom(Race::Orc, 92, 50);
        world.declare_war(ka, kb);

        // Place Attack & Defense buildings for Kingdom A
        let cannon_idx = world.idx(75, 50);
        world.owner[cannon_idx] = ka;
        world.place_building(cannon_idx, BuildingKind::CannonTower);

        let wiz_idx = world.idx(75, 52);
        world.owner[wiz_idx] = ka;
        world.place_building(wiz_idx, BuildingKind::WizardTower);

        let arch_idx = world.idx(75, 48);
        world.owner[arch_idx] = ka;
        world.place_building(arch_idx, BuildingKind::ArcherTower);

        let bar_idx = world.idx(72, 50);
        world.owner[bar_idx] = ka;
        world.place_building(bar_idx, BuildingKind::Barracks);

        let shrine_idx = world.idx(72, 52);
        world.owner[shrine_idx] = ka;
        world.place_building(shrine_idx, BuildingKind::HealingShrine);

        let wall_idx = world.idx(78, 50);
        world.owner[wall_idx] = ka;
        world.place_building(wall_idx, BuildingKind::Wall);
        let initial_wall_hp = world.building_hp[wall_idx];
        assert!(initial_wall_hp > 100);

        // Friendly unit near Barracks & HealingShrine (cursed & injured)
        let ally_id = world
            .spawn_unit(Race::Human, 72.0, 51.0, Traits(Traits::CURSED))
            .unwrap();
        if let Some(a) = world.units.iter_mut().find(|u| u.id == ally_id) {
            a.kingdom_id = Some(ka);
            a.hp = 40.0;
        }

        // Enemy Orc standing on the Wall within tower range
        let foe_id = world
            .spawn_unit(Race::Orc, 78.5, 50.5, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(f) = world.units.iter_mut().find(|u| u.id == foe_id) {
            f.kingdom_id = Some(kb);
            f.max_hp = 500.0;
            f.hp = 500.0;
            f.action_cooldown = 0;
            f.target_x = 78.5;
            f.target_y = 50.5;
        }

        let (atk_count, def_count) = world.kingdom_building_counts(ka);
        assert!(atk_count >= 3 && def_count >= 3);

        for _ in 0..70 {
            world.tick();
        }

        let ally = world.units.iter().find(|u| u.id == ally_id).unwrap();
        assert!(
            ally.inventory.weapon.is_some() && ally.traits.has(Traits::STRONG),
            "Barracks must train and equip nearby friendly unit"
        );
        assert!(
            !ally.traits.has(Traits::CURSED) && ally.hp > 40.0,
            "HealingShrine must un-curse and heal nearby friendly unit"
        );

        let foe_damaged = world
            .units
            .iter()
            .find(|u| u.id == foe_id)
            .map(|f| f.hp < 490.0)
            .unwrap_or(true);
        assert!(foe_damaged, "Attack/Defense towers must damage hostile units");
        assert!(
            world.building_hp[wall_idx] < initial_wall_hp,
            "Hostile unit sieging a Wall must reduce its structural HP"
        );
    }

    #[test]
    fn llm_build_decision_and_kingdom_rush_towers() {
        let mut world = World::generate(1212);
        world.apply_power(GodPower::RaiseLand, 80, 50, 22);
        let ka = world.found_kingdom(Race::Human, 68, 50);

        // Give Kingdom A resources and spawn builders on open flat owned tiles around the Town Hall
        for (bx, by) in [
            (66.0, 50.0),
            (70.0, 50.0),
            (68.0, 48.0),
            (68.0, 52.0),
            (67.0, 49.0),
            (69.0, 51.0),
        ] {
            let uid = world
                .spawn_unit(Race::Human, bx, by, Traits::default())
                .unwrap();
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.kingdom_id = Some(ka);
                u.action_cooldown = 0;
            }
        }
        if let Some(k) = world.kingdoms.iter_mut().find(|k| k.id == ka) {
            k.wood = 80.0;
            k.stone = 80.0;
            k.iron = 40.0;
            k.redstone = 20.0;
            k.gold = 20.0;
            k.glowstone = 20.0;
        }

        // Request an LLM build decision and apply TeslaTower plan
        let req = world
            .find_build_decision_request()
            .expect("kingdom should produce a build decision request");
        assert!(world.apply_build_decision(
            req.kingdom_id,
            BuildingKind::TeslaTower,
            "shock invaders".to_string()
        ));

        for _ in 0..160 {
            world.tick();
        }

        let built_tesla = world
            .buildings
            .iter()
            .enumerate()
            .any(|(idx, &b)| world.owner[idx] == req.kingdom_id && b == BuildingKind::TeslaTower);
        assert!(
            built_tesla,
            "civilians must autonomously construct the LLM-planned TeslaTower"
        );

        // Found rival kingdom & declare war right before placing all 8 Kingdom Rush Tier-4 towers
        let kb = world.found_kingdom(Race::Orc, 92, 50);
        world.declare_war(ka, kb);

        let kr_towers = [
            (74, 48, BuildingKind::TeslaTower),
            (74, 50, BuildingKind::BigBertha),
            (74, 52, BuildingKind::MusketeerGarrison),
            (72, 48, BuildingKind::RangersHideout),
            (72, 50, BuildingKind::ArcaneWizard),
            (72, 52, BuildingKind::SorcererMage),
            (70, 48, BuildingKind::HolyOrder),
            (73, 52, BuildingKind::BarbarianHall),
        ];
        for (tx, ty, bkind) in kr_towers {
            let idx = world.idx(tx, ty);
            world.owner[idx] = ka;
            world.place_building(idx, bkind);
        }

        // Spawn tough enemy Orcs within range of all towers
        for oy in [48.5, 50.5, 52.5] {
            let fid = world
                .spawn_unit(Race::Orc, 79.5, oy, Traits(Traits::IMMORTAL))
                .unwrap();
            if let Some(f) = world.units.iter_mut().find(|u| u.id == fid) {
                f.kingdom_id = Some(kb);
                f.max_hp = 600.0;
                f.hp = 600.0;
                f.target_x = 79.5;
                f.target_y = oy;
            }
        }

        let mut seen_kinds = Vec::new();
        for _ in 0..50 {
            world.tick();
            for a in &world.attack_anims {
                if !seen_kinds.contains(&a.kind) {
                    seen_kinds.push(a.kind);
                }
            }
        }
        assert!(
            seen_kinds.contains(&AttackAnimKind::ChainLightning)
                && seen_kinds.contains(&AttackAnimKind::Cannonball)
                && seen_kinds.contains(&AttackAnimKind::SniperTracer)
                && seen_kinds.contains(&AttackAnimKind::ArcaneBeam)
                && seen_kinds.contains(&AttackAnimKind::Arrow)
                && seen_kinds.contains(&AttackAnimKind::ThrowingAxe),
            "expected all Kingdom Rush tower attack animations, saw {:?}",
            seen_kinds
        );

        world.advance_blasts(1.0);
        assert!(
            world.attack_anims.is_empty(),
            "advance_blasts must expire finished attack animations"
        );
    }

    #[test]
    fn war_melee_and_bow_emit_attack_animations() {
        let mut world = World::generate(1313);
        world.apply_power(GodPower::RaiseLand, 80, 50, 12);
        let ka = world.found_kingdom(Race::Human, 74, 50);
        let kb = world.found_kingdom(Race::Orc, 86, 50);
        world.declare_war(ka, kb);

        let melee_id = world
            .spawn_unit(Race::Human, 74.0, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == melee_id) {
            u.kingdom_id = Some(ka);
            u.inventory.equip(ItemKind::DiamondSword);
            u.action_cooldown = 0;
        }

        let melee_foe_id = world
            .spawn_unit(Race::Orc, 75.5, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == melee_foe_id) {
            u.kingdom_id = Some(kb);
            u.action_cooldown = 50;
        }

        let bow_id = world
            .spawn_unit(Race::Orc, 86.0, 56.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == bow_id) {
            u.kingdom_id = Some(kb);
            u.inventory.equip(ItemKind::Bow);
            u.action_cooldown = 0;
        }

        let target_id = world
            .spawn_unit(Race::Human, 86.0, 50.5, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == target_id) {
            u.kingdom_id = Some(ka);
            u.action_cooldown = 50;
        }

        let mut saw_slash = false;
        let mut saw_arrow = false;
        for _ in 0..20 {
            world.tick();
            for a in &world.attack_anims {
                if a.kind == AttackAnimKind::SwordSlash {
                    saw_slash = true;
                }
                if a.kind == AttackAnimKind::Arrow {
                    saw_arrow = true;
                }
            }
        }
        assert!(saw_slash, "melee combat must emit SwordSlash animation");
        assert!(saw_arrow, "ranged bow combat must emit Arrow animation");
    }

    #[test]
    fn border_expansion_grows_at_two_percent_per_year() {
        let mut world = World::generate(1414);
        world.apply_power(GodPower::RaiseLand, 80, 50, 30);
        // Remove other starter units so only one kingdom expands cleanly
        world.units.clear();
        world.kingdoms.clear();
        world.owner.fill(0);

        let ka = world.found_kingdom(Race::Human, 80, 50);
        for dx in -2..=2 {
            let uid = world
                .spawn_unit(Race::Human, 80.0 + dx as f32, 50.0, Traits(Traits::IMMORTAL))
                .unwrap();
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.kingdom_id = Some(ka);
            }
        }

        let area_start = world.kingdom_area(ka);
        // Run 10 years (600 ticks)
        for _ in 0..(10 * TICKS_PER_YEAR) {
            world.tick();
        }
        let area_end = world.kingdom_area(ka);
        assert!(
            area_end > area_start,
            "border must expand over 10 years (start={}, end={})",
            area_start,
            area_end
        );
        assert!(
            area_end <= ((area_start as f32) * 1.55) as usize,
            "border expansion must remain slow (~2%/yr), got start={}, end={}",
            area_start,
            area_end
        );
    }

    #[test]
    fn conquering_ninety_percent_wins_and_ends_game() {
        let mut world = World::generate(1515);
        world.apply_power(GodPower::RaiseLand, 80, 50, 12);
        let ka = world.found_kingdom(Race::Human, 80, 50);
        let uid = world
            .spawn_unit(Race::Human, 80.0, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
            u.kingdom_id = Some(ka);
        }

        let walkable_total = world.conquerable_tile_count();
        let target = ((walkable_total as f32) * 0.91).ceil() as usize;
        let mut owned = 0usize;
        for idx in 0..world.tiles.len() {
            if world.tiles[idx].is_walkable() && owned < target {
                world.owner[idx] = ka;
                owned += 1;
            }
        }

        for _ in 0..35 {
            world.tick();
            if world.victory.is_some() {
                break;
            }
        }

        let v = world
            .victory
            .as_ref()
            .expect("90%+ conquest must trigger Victory");
        assert_eq!(v.kingdom_id, ka);
        assert!(v.map_percent >= 90.0);

        let frozen_tick = world.tick_count;
        for _ in 0..5 {
            world.tick();
        }
        assert_eq!(
            world.tick_count, frozen_tick,
            "simulation must freeze after Victory"
        );
    }

    #[test]
    fn resources_deplete_when_mined_and_respawn_randomly() {
        // 1. World generation must not produce a massive gray Mountain/Hills core
        let fresh = World::generate(2026);
        let total = fresh.tiles.len();
        let mountains = fresh
            .tiles
            .iter()
            .filter(|&&t| t == TileKind::Mountain)
            .count();
        let hills_and_mountains = fresh
            .tiles
            .iter()
            .filter(|&&t| matches!(t, TileKind::Mountain | TileKind::Hills))
            .count();
        assert!(
            mountains * 100 < total * 10,
            "Mountains should be compact peaks (<10% of map), got {}/{}",
            mountains,
            total
        );
        assert!(
            hills_and_mountains * 100 < total * 25,
            "Hills+Mountains should not form a giant 40% gray core, got {}/{}",
            hills_and_mountains,
            total
        );

        // 2. Mining IronOre depletes resource_hp until the tile visibly clears into green Plains
        let mut world = World::generate(1616);
        world.apply_power(GodPower::RaiseLand, 80, 50, 10);
        let ka = world.found_kingdom(Race::Human, 75, 50);
        let ore_idx = world.idx(80, 50);
        world.owner[ore_idx] = ka;
        world.tiles[ore_idx] = TileKind::IronOre;
        world.resource_hp[ore_idx] = TileKind::IronOre.initial_resource_charges();
        assert!(world.resource_hp[ore_idx] > 0);

        let miner_id = world
            .spawn_unit(Race::Human, 80.0, 50.0, Traits(Traits::IMMORTAL))
            .unwrap();
        for _ in 0..8 {
            if let Some(m) = world.units.iter_mut().find(|u| u.id == miner_id) {
                m.kingdom_id = Some(ka);
                m.x = 80.5;
                m.y = 50.5;
                m.target_x = 80.5;
                m.target_y = 50.5;
                m.action_cooldown = 0;
            }
            world.tick();
            if world.tiles[ore_idx] == TileKind::Plains {
                break;
            }
        }
        assert_eq!(
            world.tiles[ore_idx],
            TileKind::Plains,
            "mined IronOre must deplete and visibly clear into green Plains"
        );
        assert_eq!(world.resource_hp[ore_idx], 0);

        // 3. World auto-spawns fresh ore veins naturally in hill country (never on open grass)
        let mut world2 = World::generate(1717);
        world2.units.clear();
        world2.kingdoms.clear();
        world2.buildings.fill(BuildingKind::None);
        world2.resource_hp.fill(0);
        for y in 1..(WORLD_H - 1) {
            for x in 1..(WORLD_W - 1) {
                let idx = world2.idx(x, y);
                world2.tiles[idx] = TileKind::Hills;
            }
        }
        for _ in 0..600 {
            world2.tick();
        }
        let spawned_ores = world2
            .tiles
            .iter()
            .enumerate()
            .filter(|&(i, t)| {
                matches!(
                    t,
                    TileKind::CoalOre
                        | TileKind::IronOre
                        | TileKind::DiamondOre
                        | TileKind::RedstoneOre
                        | TileKind::Glowstone
                        | TileKind::Obsidian
                ) || world2.buildings[i] == BuildingKind::OreDeposit
            })
            .count();
        assert!(
            spawned_ores > 0,
            "random resource spawner must auto-spawn fresh ore veins naturally"
        );

        // 4. Verify modern diverse name pools are present
        assert!(UNIT_NAMES.contains(&"Liam") && UNIT_NAMES.contains(&"Camille"));
        assert!(UNIT_NAMES.contains(&"Aarav") && UNIT_NAMES.contains(&"Minh"));
        assert!(UNIT_NAMES.contains(&"Wei"));
    }

    #[test]
    fn civilians_build_border_walls_and_both_sides_can_destroy_them() {
        let mut world = World::generate(1818);
        world.apply_power(GodPower::RaiseLand, 80, 50, 14);
        let ka = world.found_kingdom(Race::Human, 74, 50);
        let kb = world.found_kingdom(Race::Orc, 90, 50);
        world.declare_war(ka, kb);

        // Give kingdom A stone to build border walls
        if let Some(k) = world.kingdoms.iter_mut().find(|k| k.id == ka) {
            k.stone = 60.0;
            k.planned_building = None;
        }

        // 1. Place a civilian on kingdom A's border tile -> must build BuildingKind::Wall
        let border_x = 80usize;
        let border_y = 50usize;
        let bidx = world.idx(border_x, border_y);
        world.owner[bidx] = ka;
        let outside_idx = world.idx(border_x + 1, border_y);
        world.owner[outside_idx] = 0; // outer unowned neighbor => on_border
        world.tiles[bidx] = TileKind::Plains;
        world.clear_building(bidx);

        let builder_id = world
            .spawn_unit(
                Race::Human,
                border_x as f32 + 0.5,
                border_y as f32 + 0.5,
                Traits(Traits::IMMORTAL),
            )
            .unwrap();
        for _ in 0..25 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == builder_id) {
                u.kingdom_id = Some(ka);
                u.x = border_x as f32 + 0.5;
                u.y = border_y as f32 + 0.5;
                u.target_x = u.x;
                u.target_y = u.y;
                u.action_cooldown = 0;
            }
            world.tick();
        }
        assert_eq!(
            world.buildings[bidx],
            BuildingKind::None,
            "agents must NOT randomly build border walls on their own"
        );
        // Explicitly place a border wall to verify wartime destruction mechanics still work
        world.place_building(bidx, BuildingKind::Wall);

        // 2. Enemy civilian at war adjacent to the border wall attacks & destroys it
        // Move builder away so enemy sieges the wall rather than dueling the immortal builder
        if let Some(u) = world.units.iter_mut().find(|u| u.id == builder_id) {
            u.x = 74.5;
            u.y = 50.5;
            u.target_x = 74.5;
            u.target_y = 50.5;
        }
        let enemy_id = world
            .spawn_unit(
                Race::Orc,
                (border_x + 1) as f32 + 0.5,
                border_y as f32 + 0.5,
                Traits(Traits::IMMORTAL),
            )
            .unwrap();
        let mut saw_anim = false;
        for _ in 0..160 {
            if let Some(e) = world.units.iter_mut().find(|u| u.id == enemy_id) {
                e.kingdom_id = Some(kb);
                e.x = (border_x + 1) as f32 + 0.5;
                e.y = border_y as f32 + 0.5;
                e.target_x = e.x;
                e.target_y = e.y;
            }
            world.tick();
            if !world.attack_anims.is_empty() {
                saw_anim = true;
            }
            if world.buildings[bidx] == BuildingKind::None {
                break;
            }
        }
        assert_eq!(
            world.buildings[bidx],
            BuildingKind::None,
            "enemy civilian at war must destroy border wall"
        );
        assert!(saw_anim, "sieging border wall must emit an attack animation");

        // 3. When kingdom A expands past an existing wall (making it interior), A's own civilian dismantles it
        world.units.retain(|u| u.id == builder_id);
        world.place_building(bidx, BuildingKind::Wall);
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let nidx = world.idx(
                    (border_x as isize + dx) as usize,
                    (border_y as isize + dy) as usize,
                );
                world.owner[nidx] = ka;
            }
        }
        for _ in 0..60 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == builder_id) {
                u.kingdom_id = Some(ka);
                u.x = border_x as f32 + 0.5;
                u.y = border_y as f32 + 0.5;
                u.target_x = u.x;
                u.target_y = u.y;
            }
            world.tick();
            if world.buildings[bidx] == BuildingKind::None {
                break;
            }
        }
        assert_eq!(
            world.buildings[bidx],
            BuildingKind::None,
            "current kingdom's civilian must dismantle obsolete interior wall when border expands"
        );
    }

    #[test]
    fn civilian_border_work_removes_old_wall_expands_and_builds_new_wall() {
        let mut world = World::generate(1919);
        world.apply_power(GodPower::RaiseLand, 80, 50, 16);
        world.units.clear();
        world.kingdoms.clear();
        world.owner.fill(0);
        world.buildings.fill(BuildingKind::None);

        let ka = world.found_kingdom(Race::Human, 73, 50);
        // Set up exact border tile (80, 50) owned by ka with an old Stone Wall, next to unowned (81, 50)
        let bidx = world.idx(80, 50);
        let outer_idx = world.idx(81, 50);
        world.owner[bidx] = ka;
        world.tiles[bidx] = TileKind::Plains;
        world.place_building(bidx, BuildingKind::Wall);
        world.owner[outer_idx] = 0;
        world.tiles[outer_idx] = TileKind::Plains;
        // Make sure all other neighbors of bidx are owned by ka so outer_idx is the unique outer target
        for (dx, dy) in [(-1isize, 0isize), (0, -1), (0, 1)] {
            let nidx = world.idx((80isize + dx) as usize, (50isize + dy) as usize);
            world.owner[nidx] = ka;
        }

        // Spawn one civilian pinned at capital (far from border) -> border must NOT expand passively!
        let worker_id = world
            .spawn_unit(Race::Human, 73.5, 50.5, Traits(Traits::IMMORTAL))
            .unwrap();
        if let Some(k) = world.kingdoms.iter_mut().find(|k| k.id == ka) {
            k.expansion_budget = 1.5;
        }
        let area_before = world.kingdom_area(ka);
        for _ in 0..40 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == worker_id) {
                u.kingdom_id = Some(ka);
                u.x = 73.5;
                u.y = 50.5;
                u.target_x = 73.5;
                u.target_y = 50.5;
            }
            world.tick();
        }
        assert_eq!(
            world.kingdom_area(ka),
            area_before,
            "border must not expand passively when no civilian is working at the border"
        );
        assert_eq!(world.buildings[bidx], BuildingKind::Wall);

        // Now send the civilian to work at the border tile (80, 50):
        // Must remove old wall on (80, 50), claim (81, 50), and build new Stone Wall on (81, 50)!
        if let Some(k) = world.kingdoms.iter_mut().find(|k| k.id == ka) {
            k.expansion_budget = 1.5;
        }
        for _ in 0..80 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == worker_id) {
                u.kingdom_id = Some(ka);
                u.x = 80.5;
                u.y = 50.5;
                u.target_x = 80.5;
                u.target_y = 50.5;
            }
            world.tick();
            if world.owner[outer_idx] == ka && world.buildings[outer_idx] == BuildingKind::Wall {
                break;
            }
        }
        assert_eq!(
            world.buildings[bidx],
            BuildingKind::None,
            "civilian must remove old border wall before expanding"
        );
        assert_eq!(
            world.owner[outer_idx], ka,
            "civilian working at border must claim the outer tile"
        );
        assert_eq!(
            world.buildings[outer_idx],
            BuildingKind::Wall,
            "civilian must place a new Stone Wall on the expanded border tile"
        );
    }

    #[test]
    fn custom_world_themes_generate_distinct_structures_and_biomes() {
        let hell_cfg = WorldGenConfig {
            theme_name: "Hell".to_string(),
            layout: WorldLayout::Ring,
            water_level: 0.34,
            forest_density: 0.25,
            mountain_scale: 1.15,
            lava_chance: 0.26,
            ice_chance: 0.0,
            glowstone_chance: 0.03,
            netherrack_chance: 0.26,
        };
        let hell = World::generate_with_config(3001, &hell_cfg);
        assert!(
            hell.tiles.iter().any(|&t| t == TileKind::Lava)
                && hell.tiles.iter().any(|&t| t == TileKind::Netherrack),
            "Hell theme must generate Lava and Netherrack terrain"
        );
        assert!(!hell.units.is_empty(), "Hell world must spawn starter civilians");

        let heaven_cfg = WorldGenConfig {
            theme_name: "Heaven".to_string(),
            layout: WorldLayout::FloatingIslands,
            water_level: 0.42,
            forest_density: 0.42,
            mountain_scale: 0.85,
            lava_chance: 0.0,
            ice_chance: 0.14,
            glowstone_chance: 0.06,
            netherrack_chance: 0.0,
        };
        let heaven = World::generate_with_config(3002, &heaven_cfg);
        assert!(
            heaven.tiles.iter().any(|&t| t == TileKind::Glowstone),
            "Heaven theme must generate Glowstone accents"
        );
        assert!(
            !heaven.units.is_empty(),
            "Heaven floating islands must spawn starter civilians"
        );

        let nature_cfg = WorldGenConfig {
            theme_name: "Nature".to_string(),
            layout: WorldLayout::Pangaea,
            water_level: 0.33,
            forest_density: 0.78,
            mountain_scale: 0.85,
            lava_chance: 0.0,
            ice_chance: 0.0,
            glowstone_chance: 0.01,
            netherrack_chance: 0.0,
        };
        let nature = World::generate_with_config(3003, &nature_cfg);
        let forest_count = nature
            .tiles
            .iter()
            .filter(|&&t| t == TileKind::Forest)
            .count();
        assert!(
            forest_count > 2500,
            "Nature Pangaea world must have lush dense forests (got {})",
            forest_count
        );
    }

    #[test]
    fn unit_can_enter_and_exit_home_and_be_queried_inside() {
        let mut world = World::generate(42);
        assert_eq!(world.units.len(), 1);
        let uid = world.units[0].id;
        let home_pos = world
            .buildings
            .iter()
            .enumerate()
            .find(|(_, &b)| b == BuildingKind::House)
            .map(|(idx, _)| (idx % WORLD_W, idx / WORLD_W))
            .expect("starter world must place a cozy House beside the lone character");

        assert!(world.enter_home(uid, home_pos.0, home_pos.1));
        assert_eq!(world.units_in_home(home_pos.0, home_pos.1), vec![uid]);
        let start_room = (world.units[0].home_room_x, world.units[0].home_room_y);
        for _ in 0..10 {
            world.tick();
        }
        assert_eq!(world.units.len(), 1);
        let after_room = (world.units[0].home_room_x, world.units[0].home_room_y);
        assert!(
            (after_room.0 - start_room.0).abs() > 0.001
                || (after_room.1 - start_room.1).abs() > 0.001,
            "unit inside home should walk smoothly between room furniture"
        );
        assert!(world.exit_home(uid));
        assert!(world.units_in_home(home_pos.0, home_pos.1).is_empty());
        assert!(world.units[0].inside_home.is_none());
    }

    #[test]
    fn dragon_spawns_flies_breathes_fire_and_burns_targets() {
        let mut world = World::generate(101);
        for y in 42..=58 {
            for x in 72..=92 {
                let idx = world.idx(x, y);
                world.tiles[idx] = TileKind::Plains;
                world.fire[idx] = 0;
                world.clear_building(idx);
            }
        }
        let house_idx = world.idx(83, 50);
        world.place_building(house_idx, BuildingKind::House);
        let u1 = world.spawn_unit(Race::Human, 83.5, 51.5, Traits::default());
        let u2 = world.spawn_unit(Race::Human, 84.5, 51.5, Traits::default());
        assert!(u1.is_some() && u2.is_some());

        world.apply_power(GodPower::SpawnDragon, 76, 50, 1);
        assert_eq!(world.dragons.len(), 1);
        let d_id = world.dragons[0].id;
        assert_eq!(world.dragons[0].scale, DragonScale::Crimson);
        assert_eq!(world.find_dragon_near(76.5, 50.5, 4.0), Some(d_id));

        // Chat pair near the dragon recognizes the dragon danger
        if let Some(chat) = world.find_chat_pair() {
            let any_close = world.units.iter().any(|u| {
                u.id == chat.speaker_id
                    && (u.x - world.dragons[0].x).powi(2) + (u.y - world.dragons[0].y).powi(2)
                        <= 24.0 * 24.0
            });
            if any_close {
                assert!(chat.nearby_fire);
                assert_eq!(chat.topic, "a giant fire-breathing dragon in the sky");
            }
        }

        let start_x = world.dragons[0].x;
        let start_y = world.dragons[0].y;
        let mut saw_fire_breath = false;
        let mut saw_moved = false;

        for _ in 0..90 {
            world.tick();
            if let Some(d) = world.dragons.first() {
                if (d.x - start_x).abs() > 0.25 || (d.y - start_y).abs() > 0.25 {
                    saw_moved = true;
                }
                if d.state == DragonState::BreathingFire {
                    saw_fire_breath = true;
                }
            }
            if world
                .attack_anims
                .iter()
                .any(|a| a.kind == AttackAnimKind::DragonFire)
            {
                saw_fire_breath = true;
            }
        }

        assert!(saw_moved, "dragon should actively fly across the map");
        assert!(
            saw_fire_breath,
            "dragon should swoop and breathe AttackAnimKind::DragonFire"
        );
        let saw_fire_or_scorch = (40..=62).any(|y| {
            (70..=96).any(|x| {
                let idx = world.idx(x, y);
                world.fire[idx] > 0 || world.tiles[idx] == TileKind::Scorched
            })
        });
        assert!(
            saw_fire_or_scorch || world.buildings[house_idx] == BuildingKind::None,
            "dragonfire should scorch/ignite terrain or destroy targeted buildings"
        );

        // Verify Lightning, BlessGenius, Meteor, and scale cycling
        let d2 = world.spawn_dragon(50.0, 50.0).unwrap();
        let d3 = world.spawn_dragon(55.0, 50.0).unwrap();
        assert_eq!(
            world.dragons.iter().find(|d| d.id == d2).unwrap().scale,
            DragonScale::Obsidian
        );
        assert_eq!(
            world.dragons.iter().find(|d| d.id == d3).unwrap().scale,
            DragonScale::Gold
        );

        if let Some(d) = world.dragons.iter_mut().find(|d| d.id == d2) {
            d.state = DragonState::Sleeping;
            d.hp = 400.0;
        }
        world.apply_power(GodPower::Lightning, 50, 50, 2);
        let after_lightning = world.dragons.iter().find(|d| d.id == d2).unwrap();
        assert!(after_lightning.hp < 310.0);
        assert_ne!(after_lightning.state, DragonState::Sleeping);

        let pre_heal = after_lightning.hp;
        world.apply_power(GodPower::BlessGenius, 50, 50, 2);
        let after_heal = world.dragons.iter().find(|d| d.id == d2).unwrap();
        assert!(after_heal.hp > pre_heal);

        let pre_meteor = after_heal.hp;
        world.apply_power(GodPower::Meteor, 50, 50, 2);
        let after_meteor = world.dragons.iter().find(|d| d.id == d2).unwrap();
        assert!(after_meteor.hp < pre_meteor - 200.0);
    }

    #[test]
    fn towers_defend_against_dragon_and_can_slay_it() {
        let mut world = World::generate(202);
        world.units.clear();
        world.kingdoms.clear();
        for y in 40..=60 {
            for x in 60..=80 {
                let idx = world.idx(x, y);
                world.tiles[idx] = TileKind::Plains;
                world.fire[idx] = 0;
                world.clear_building(idx);
                world.owner[idx] = 0;
            }
        }

        let kid = world.found_kingdom(Race::Human, 70, 50);
        for y in 10..=14 {
            for x in 10..=14 {
                let idx = world.idx(x, y);
                world.tiles[idx] = TileKind::Plains;
                world.fire[idx] = 0;
                world.clear_building(idx);
                world.owner[idx] = kid;
            }
        }
        let guard_id = world
            .spawn_unit(Race::Human, 12.5, 12.5, Traits(Traits::IMMORTAL))
            .expect("guard should spawn on Plains");
        if let Some(u) = world.units.iter_mut().find(|u| u.id == guard_id) {
            u.kingdom_id = Some(kid);
        }

        for y in 44..=56 {
            for x in 64..=76 {
                let idx = world.idx(x, y);
                world.owner[idx] = kid;
            }
        }
        let battery = [
            (67, 48, BuildingKind::MusketeerGarrison),
            (73, 48, BuildingKind::BigBertha),
            (67, 52, BuildingKind::TeslaTower),
            (73, 52, BuildingKind::ArcaneWizard),
            (70, 46, BuildingKind::CannonTower),
            (70, 54, BuildingKind::ArcherTower),
        ];
        for (tx, ty, kind) in battery {
            let idx = world.idx(tx, ty);
            world.place_building(idx, kind);
        }

        let d_id = world.spawn_dragon(70.5, 50.5).unwrap();
        let initial_hp = world.dragons[0].hp;
        let mut took_damage = false;
        let mut tower_fired = false;

        for _ in 0..420 {
            world.tick();
            if world.attack_anims.iter().any(|a| {
                matches!(
                    a.kind,
                    AttackAnimKind::Arrow
                        | AttackAnimKind::Cannonball
                        | AttackAnimKind::ChainLightning
                        | AttackAnimKind::ArcaneBeam
                        | AttackAnimKind::SniperTracer
                )
            }) {
                tower_fired = true;
            }
            if let Some(d) = world.dragons.iter().find(|d| d.id == d_id) {
                if d.hp < initial_hp {
                    took_damage = true;
                }
            } else {
                took_damage = true;
                break;
            }
        }

        assert!(tower_fired, "defense towers should fire at the nearby dragon");
        assert!(took_damage, "dragon should take damage from tower fire");
        assert!(
            world.dragons.is_empty(),
            "concentrated defense tower battery should be able to slay the dragon"
        );
        assert!(
            world
                .events
                .iter()
                .any(|e| e.text.contains("Dragon was slain!")),
            "slaying a dragon should emit a world event"
        );
    }

    #[test]
    fn buildings_never_overlap_visually() {
        let mut world = World::generate(2026);
        world.apply_power(GodPower::RaiseLand, 80, 50, 28);
        world.buildings.fill(BuildingKind::None);

        let ka = world.found_kingdom(Race::Human, 80, 50);
        world.claim_radius(ka, 80, 50, 14);

        // TownHall at (80, 50) must lock its 5x6 tile footprint [-2..=2, -4..=1]
        for dy in -4isize..=1 {
            for dx in -2isize..=2 {
                let tidx = world.idx((80 + dx) as usize, (50 + dy) as usize);
                assert!(
                    world.is_tile_locked_by_building(tidx),
                    "TownHall must lock tile ({}, {})",
                    80 + dx,
                    50 + dy
                );
            }
        }
        // Locked footprint blocks overlapping buildings AND walls on top of it
        assert!(!world.can_place_building(82, 50, BuildingKind::Barracks));
        assert!(!world.can_place_building(84, 50, BuildingKind::House));
        assert!(!world.can_place_building(81, 50, BuildingKind::Wall));
        assert!(!world.can_place_building(80, 47, BuildingKind::RangersHideout));
        // Clear site outside locked footprint succeeds, locks its own footprint, and unlocks on clear
        assert!(world.can_place_building(85, 50, BuildingKind::House));
        let temp_idx = world.idx(85, 50);
        assert!(world.try_place_building(temp_idx, BuildingKind::House));
        assert!(world.is_tile_locked_by_building(world.idx(86, 49)));
        assert!(!world.try_place_building(world.idx(87, 50), BuildingKind::Barracks));
        world.clear_building(temp_idx);
        assert!(!world.is_tile_locked_by_building(world.idx(86, 49)));
        assert!(world.can_place_building(85, 50, BuildingKind::House));

        // Spawn many builders and stock resources so both planned & autonomous buildings get built
        for dy in [-6.0, -3.0, 0.0, 3.0, 6.0] {
            for dx in [-6.0, -3.0, 3.0, 6.0] {
                if let Some(uid) = world.spawn_unit(
                    Race::Human,
                    80.0 + dx,
                    50.0 + dy,
                    Traits(Traits::IMMORTAL),
                ) {
                    if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                        u.kingdom_id = Some(ka);
                        u.action_cooldown = 0;
                    }
                }
            }
        }

        let plan_queue = [
            BuildingKind::Barracks,
            BuildingKind::HolyOrder,
            BuildingKind::ArcherTower,
            BuildingKind::Forge,
            BuildingKind::House,
            BuildingKind::WizardTower,
            BuildingKind::HealingShrine,
            BuildingKind::CannonTower,
        ];
        let mut plan_idx = 0usize;

        for tick in 0..450 {
            if let Some(k) = world.kingdoms.iter_mut().find(|k| k.id == ka) {
                k.wood = 200.0;
                k.stone = 200.0;
                k.iron = 100.0;
                k.gold = 100.0;
                k.clay = 100.0;
                k.redstone = 50.0;
                k.glowstone = 50.0;
                k.obsidian = 50.0;
                if tick % 25 == 0 && k.planned_building.is_none() && plan_idx < plan_queue.len() {
                    k.planned_building = Some(plan_queue[plan_idx]);
                    plan_idx += 1;
                }
            }
            world.tick();
        }

        let large_buildings: Vec<(usize, usize, BuildingKind)> = world
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, &b)| b.is_large_building())
            .map(|(idx, &b)| (idx % WORLD_W, idx / WORLD_W, b))
            .collect();

        assert!(
            large_buildings.len() >= 5,
            "expected multiple large buildings to be constructed, found {}",
            large_buildings.len()
        );

        for i in 0..large_buildings.len() {
            let (ax, ay, ak) = large_buildings[i];
            let (ax0, ax1, ay0, ay1) = ak.visual_tile_bounds(ax, ay).unwrap();
            for &(bx, by, bk) in &large_buildings[(i + 1)..] {
                let (bx0, bx1, by0, by1) = bk.visual_tile_bounds(bx, by).unwrap();
                let overlaps = ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1;
                assert!(
                    !overlaps,
                    "large buildings {:?} at ({}, {}) and {:?} at ({}, {}) visually overlap",
                    ak, ax, ay, bk, bx, by
                );
            }
        }
    }

    #[test]
    fn border_walls_enclose_kingdom_and_highlight_when_sealed() {
        let mut world = World::generate(2027);
        world.apply_power(GodPower::RaiseLand, 80, 50, 20);
        world.units.clear();
        world.kingdoms.clear();
        world.owner.fill(0);
        world.buildings.fill(BuildingKind::None);

        let ka = world.found_kingdom(Race::Human, 80, 50);

        // Freshly founded kingdom has open borders -> must NOT be enclosed/highlighted yet
        assert!(
            !world.is_kingdom_border_enclosed(ka),
            "freshly founded kingdom with open borders must not be enclosed"
        );
        assert!(
            !world.enclosed_kingdoms()[ka as usize],
            "enclosed_kingdoms must report false while border is open"
        );

        // Include a shallow water patch along the border to ensure water border tiles can be sealed too
        for wy in 48..=52 {
            let widx = world.idx(86, wy);
            if world.owner[widx] == ka {
                world.tiles[widx] = TileKind::ShallowWater;
            }
        }

        // Explicitly place walls along every border tile of kingdom A to test enclosure & breach detection
        for gy in 0..WORLD_H {
            for gx in 0..WORLD_W {
                let idx = gy * WORLD_W + gx;
                if world.owner[idx] == ka
                    && World::is_kingdom_border_tile(&world.owner, gx, gy, ka)
                    && world.buildings[idx] == BuildingKind::None
                {
                    world.place_building(idx, BuildingKind::Wall);
                }
            }
        }

        assert!(
            world.is_kingdom_border_enclosed(ka),
            "fully walled border must report enclosed"
        );
        assert!(
            world.enclosed_kingdoms()[ka as usize],
            "enclosed_kingdoms must report true once the border is fully enclosed"
        );

        // Breaching a single border wall tile must immediately un-highlight (open) the border
        let wall_idx = world
            .buildings
            .iter()
            .enumerate()
            .find(|&(idx, &b)| world.owner[idx] == ka && b == BuildingKind::Wall)
            .map(|(idx, _)| idx)
            .expect("enclosed kingdom should have border walls");
        world.clear_building(wall_idx);
        assert!(
            !world.is_kingdom_border_enclosed(ka),
            "breaching one border wall tile must open the border again"
        );
        assert!(!world.enclosed_kingdoms()[ka as usize]);
    }

    #[test]
    fn snapshot_restore_separates_legacy_overlapping_buildings() {
        let mut world = World::generate(3030);
        world.apply_power(GodPower::RaiseLand, 80, 50, 24);
        world.buildings.fill(BuildingKind::None);
        world.building_lock.fill(0);

        let ka = world.found_kingdom(Race::Human, 80, 50);
        world.claim_radius(ka, 80, 50, 14);

        // Simulate a legacy saved world with 4 stacked overlapping buildings right on top of each other
        for (x, y, kind) in [
            (80, 48, BuildingKind::House),
            (80, 49, BuildingKind::BarbarianHall),
            (80, 51, BuildingKind::SorcererMage),
        ] {
            let idx = world.idx(x, y);
            world.buildings[idx] = kind;
            world.building_hp[idx] = kind.max_hp();
        }

        // Round-trip through snapshot serialization (what happens on page load/refresh)
        let b64 = world.to_snapshot_b64_with_speed(1);
        let (restored, _) = World::from_snapshot_b64_with_speed(&b64).unwrap();

        let large: Vec<(usize, usize, BuildingKind)> = restored
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, &b)| b.is_large_building())
            .map(|(idx, &b)| (idx % WORLD_W, idx / WORLD_W, b))
            .collect();

        assert_eq!(
            large.len(),
            4,
            "all 4 buildings should be preserved after de-overlapping"
        );
        // TownHall should stay anchored at capital (80, 50)
        assert_eq!(restored.buildings[restored.idx(80, 50)], BuildingKind::TownHall);

        // Verify ZERO visual overlap between any pair of restored buildings
        for i in 0..large.len() {
            let (ax, ay, ak) = large[i];
            let (ax0, ax1, ay0, ay1) = ak.visual_tile_bounds(ax, ay).unwrap();
            for &(bx, by, bk) in &large[(i + 1)..] {
                let (bx0, bx1, by0, by1) = bk.visual_tile_bounds(bx, by).unwrap();
                let overlaps = ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1;
                assert!(
                    !overlaps,
                    "restored buildings {:?} at ({},{}) and {:?} at ({},{}) must not overlap",
                    ak, ax, ay, bk, bx, by
                );
            }
        }
    }

    #[test]
    fn boatless_character_cannot_enter_water() {
        let mut world = World::generate(77);
        world.units.clear();
        world.kingdoms.clear();
        world.dragons.clear();
        world.tiles.fill(TileKind::Plains);
        world.buildings.fill(BuildingKind::None);
        world.owner.fill(0);

        // Make eastern half water (ShallowWater shoreline + DeepOcean beyond)
        for y in 0..WORLD_H {
            for x in 80..WORLD_W {
                let idx = y * WORLD_W + x;
                world.tiles[idx] = if x < 84 {
                    TileKind::ShallowWater
                } else {
                    TileKind::DeepOcean
                };
            }
        }

        // Spawning directly on water must fail
        assert!(world.spawn_unit(Race::Human, 81.5, 50.5, Traits(0)).is_none());

        // Spawn on dry land near shoreline and steer across the water
        let uid = world
            .spawn_unit(Race::Human, 78.5, 50.5, Traits(Traits::IMMORTAL))
            .expect("should spawn on dry land");

        for _ in 0..50 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.target_x = 92.5;
                u.target_y = 50.5;
            }
            world.tick();
            let u = world.units.iter().find(|u| u.id == uid).unwrap();
            assert!(!u.has_boat, "character with no trees should not have a boat");
            assert!(
                !world.tile(u.x as usize, u.y as usize).is_water(),
                "boatless character must never enter water (was at {}, {})",
                u.x,
                u.y
            );
        }
    }

    #[test]
    fn character_chops_trees_for_wood_builds_boat_and_sails_water() {
        let mut world = World::generate(88);
        world.units.clear();
        world.kingdoms.clear();
        world.dragons.clear();
        world.tiles.fill(TileKind::Plains);
        world.buildings.fill(BuildingKind::None);
        world.owner.fill(0);
        world.resource_hp.fill(0);

        // Forest grove just west of shoreline
        let mut initial_trees = 0usize;
        for y in 47..=53 {
            for x in 72..=77 {
                let idx = y * WORLD_W + x;
                world.tiles[idx] = TileKind::Forest;
                world.resource_hp[idx] = TileKind::Forest.initial_resource_charges();
                initial_trees += 1;
            }
        }
        // Water to the east
        for y in 0..WORLD_H {
            for x in 80..WORLD_W {
                let idx = y * WORLD_W + x;
                world.tiles[idx] = if x < 84 {
                    TileKind::ShallowWater
                } else {
                    TileKind::DeepOcean
                };
            }
        }

        let uid = world
            .spawn_unit(Race::Human, 78.5, 50.5, Traits(Traits::IMMORTAL))
            .expect("should spawn on dry land");

        // Explicitly task the character to chop wood in the forest until they build a boat, then sail water
        let mut built_boat = false;
        let mut sailed_on_water = false;
        for _ in 0..320 {
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                if u.has_boat {
                    built_boat = true;
                    u.target_x = 92.5;
                    u.target_y = 50.5;
                } else if u.chop_ticks == 0 {
                    u.target_x = 76.5;
                    u.target_y = 50.5;
                    u.detour_ticks = 220;
                    u.chop_ticks = 220;
                }
            }
            world.tick();
            let u = world.units.iter().find(|u| u.id == uid).unwrap();
            let on_water = world.tile(u.x as usize, u.y as usize).is_water();
            if on_water {
                assert!(u.has_boat, "character must have a boat whenever on water");
                sailed_on_water = true;
                break;
            }
        }

        let remaining_trees = world
            .tiles
            .iter()
            .filter(|&&t| t == TileKind::Forest)
            .count();
        assert!(
            remaining_trees < initial_trees,
            "character must take down trees to gather wood"
        );
        assert!(built_boat, "character should build a Wooden Boat after chopping trees");
        assert!(sailed_on_water, "character should sail onto water once boat is built");

        // Verify snapshot v3 round-trips wood & has_boat
        let b64 = world.to_snapshot_b64_with_speed(1);
        let (restored, _) = World::from_snapshot_b64_with_speed(&b64).unwrap();
        let ru = restored.units.iter().find(|u| u.id == uid).unwrap();
        assert!(ru.has_boat, "snapshot v3 must preserve has_boat");
    }

    #[test]
    fn walking_through_forest_does_not_auto_chop_and_explicit_chop_takes_2x_time() {
        let mut world = World::generate_empty_with_config(55, &WorldGenConfig::classic());
        world.tiles.fill(TileKind::Plains);
        world.resource_hp.fill(0);
        // Place a forest patch across (40..=55, 45..=55)
        for y in 45..=55 {
            for x in 40..=55 {
                let idx = world.idx(x, y);
                world.tiles[idx] = TileKind::Forest;
                world.resource_hp[idx] = TileKind::Forest.initial_resource_charges();
            }
        }
        let initial_trees = world.tiles.iter().filter(|&&t| t == TileKind::Forest).count();

        let uid = world
            .spawn_unit(Race::Human, 42.5, 50.5, Traits::default())
            .expect("spawned unit");
        {
            let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
            u.agent_controlled = true;
            u.has_boat = false;
            // Even with detour_ticks > 0 (MoveTo / Explore / Follow / obstacle detour),
            // trees must NEVER be chopped unless chop_ticks > 0!
            u.detour_ticks = 120;
            u.chop_ticks = 0;
            u.target_x = 54.5;
            u.target_y = 50.5;
        }

        // Walk right through the forest for 80 ticks — ZERO trees should be chopped!
        for _ in 0..80 {
            world.tick();
        }
        let trees_after_walk = world.tiles.iter().filter(|&&t| t == TileKind::Forest).count();
        assert!(
            trees_after_walk >= initial_trees,
            "walking through a forest without ChopWood must NEVER auto-chop trees"
        );
        for x in 42..=54 {
            assert_eq!(
                world.tile(x, 50),
                TileKind::Forest,
                "tree at ({}, 50) along walk path must remain intact",
                x
            );
        }
        assert_eq!(
            world.units.iter().find(|u| u.id == uid).unwrap().wood,
            0,
            "walking through forest must not passively harvest wood"
        );

        // Now explicitly task ChopWood (chop_ticks > 0) standing on a single tree
        let tree_x = 50;
        let tree_y = 50;
        let tree_idx = world.idx(tree_x, tree_y);
        {
            let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
            u.x = tree_x as f32 + 0.5;
            u.y = tree_y as f32 + 0.5;
            u.target_x = u.x;
            u.target_y = u.y;
            u.detour_ticks = 120;
            u.chop_ticks = 120;
        }

        // After 10 ticks (old duration was ~12), the tree must still be standing and chop animation triggered
        let mut saw_chop_flash = false;
        for _ in 0..10 {
            world.tick();
            if world.units.iter().find(|u| u.id == uid).unwrap().attack_flash > 0 {
                saw_chop_flash = true;
            }
        }
        assert!(saw_chop_flash, "chopping a tree must trigger attack_flash swing animation");
        assert_eq!(
            world.tiles[tree_idx],
            TileKind::Forest,
            "tree should not fall in <=10 ticks at 2x chopping duration"
        );

        // After 25 more ticks (~35 total), the tree should be felled
        for _ in 0..25 {
            world.tick();
        }
        assert_eq!(
            world.tiles[tree_idx],
            TileKind::Plains,
            "tree should be felled after ~24 ticks of explicit chopping"
        );
    }

    #[test]
    fn unified_ground_occupied_planes_prevent_overlap_outdoors_and_indoors() {
        let mut world = World::generate_empty_with_config(61, &WorldGenConfig::classic());
        world.tiles.fill(TileKind::Plains);
        world.resource_hp.fill(0);

        let exterior = "16x16|#1a1c24,#b84a39,#e06d53,#d9b99b,#8b5a2b,#ffe066|symx:0*7 1/0*6 1 2/0*5 1 2 3/0*4 1 2 3 3/0*3 1 2 3*2 2/0*2 1 2 3*3 2/0 1 2 3*4 2/1 1*7/0 1 4*6/0 1 4 1 6 1 4*2/0 1 4 1 6 1 4*2/0 1 4 1*3 4 1/0 1 4*4 1 5/0 1 4*4 1 5/0 1 4*4 1 5/0 1*7";
        let interior = "16x16|#1a1c24,#5c4033,#c99a6b,#a67c52,#cc4444,#f5f5f5,#4a7c59,#ffe066|1*16/1 2*14 1/1 2 1 5 5 5 1 3*4 1 8 8 1 1/1 2 1 6 6 5 1 3*4 1 2 2 1 1/1 2 1 5 5 5 1 3*4 1*4 1/1 2 1*5 3*8 1/1 2 3*4 7*4 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7*4 3*4 1/1 2 3*12 1/1 2 1*3 3*6 1*3 2 1/1 2 1 4 1 3*6 1 4 1 2 1/1 2 1*3 3*6 1*3 2 1/1 2*5 4*4 2*5 1/1*6 4*4 1*6";

        // 1. Place two footprint-3 houses requesting the EXACT same coordinates (60, 50)
        let id_a = world
            .place_custom_structure(
                "Bob".to_string(),
                "Bob House".to_string(),
                60,
                50,
                3,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .expect("first house");
        let id_b = world
            .place_custom_structure(
                "Alice".to_string(),
                "Alice House".to_string(),
                60,
                50,
                3,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .expect("second house auto-nudged to clear Ground rect");

        let a = world.custom_structures.iter().find(|s| s.id == id_a).unwrap().clone();
        let b = world.custom_structures.iter().find(|s| s.id == id_b).unwrap().clone();
        let ra = custom_structure_tile_rect(a.x, a.y, a.footprint).unwrap();
        let rb = custom_structure_tile_rect(b.x, b.y, b.footprint).unwrap();
        let rects_overlap = ra.0 <= rb.2 && rb.0 <= ra.2 && ra.1 <= rb.3 && rb.1 <= ra.3;
        assert!(
            !rects_overlap,
            "two houses must NEVER share any Occupied tile: {:?} vs {:?}",
            ra, rb
        );
        assert_eq!(world.world_plane_cell(a.x, a.y, None), CellState::Occupied);

        // 2. Interior Plane classifies outer walls & furniture as Occupied and floor as Ground
        let plane = world.interior_plane(a.x, a.y).expect("interior plane");
        assert_eq!(plane.cell(0, 0), CellState::Occupied, "outer wall must be Occupied");
        assert_eq!(plane.cell(3, 3), CellState::Occupied, "red bed furniture must be Occupied");
        assert_eq!(plane.cell(8, 10), CellState::Ground, "warm wood floor must be Ground");

        // 3. Placing an item on the outer wall (0.02, 0.02) snaps cleanly onto Ground floor!
        let uid = world
            .spawn_unit(Race::Human, 60.5, 52.5, Traits::default())
            .expect("unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world
            .give_custom_item(
                ui,
                "Lantern".to_string(),
                "decor".to_string(),
                "".to_string(),
                1,
                crate::pixel_art::ART_TORCH.to_string(),
                "torch".to_string(),
                false,
                Vec::new(),
                0,
                "none".to_string(),
            )
            .expect("lantern");
        let wid = world
            .drop_or_place_item(ui, "Lantern", None, None, Some((a.x, a.y, 0.02, 0.02)))
            .expect("place inside house");
        let wi = world.world_items.iter().find(|w| w.id == wid).unwrap();
        let (_, _, rx, ry) = wi.inside_home.unwrap();
        assert!(
            plane.is_ground_norm(rx, ry),
            "placed indoor item must snap onto a Ground floor cell, got ({}, {})",
            rx, ry
        );

        // 4. Character entering house starts on Ground and stays on Ground while walking indoors
        assert!(world.enter_home(uid, a.x, a.y));
        for _ in 0..40 {
            world.tick();
            let u = world.units.iter().find(|u| u.id == uid).unwrap();
            assert!(
                plane.is_ground_norm(u.home_room_x, u.home_room_y),
                "character inside house must remain on Ground floor cells"
            );
        }
    }

    #[test]
    fn authoritative_world_chat_persists_in_snapshot_v12() {
        let mut world = World::generate_empty_with_config(999, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 40.5, 40.5, Traits::default())
            .expect("unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world.units[ui].name = "Muse".to_string();

        // Empty message is rejected
        assert!(world.push_chat_message(ui, None, "   ").is_err());
        assert!(world.chat_messages.is_empty());

        // Broadcast + addressed messages
        let m1 = world
            .push_chat_message(ui, None, "Hello everyone! Welcome to the valley!")
            .expect("m1");
        assert_eq!(m1.speaker_id, uid);
        assert_eq!(m1.speaker_name, "Muse");
        assert!(m1.target_name.is_empty());
        assert_eq!(m1.text, "Hello everyone! Welcome to the valley!");

        let m2 = world
            .push_chat_message(ui, Some("Bob"), "Want to build a dock by the coast?")
            .expect("m2");
        assert_eq!(m2.target_name, "Bob");
        assert_eq!(world.chat_messages.len(), 2);

        // Ring buffer cap at MAX_CHAT_MESSAGES
        for idx in 0..(MAX_CHAT_MESSAGES + 5) {
            world
                .push_chat_message(ui, None, &format!("msg-{idx}"))
                .expect("push ring-buffer msg");
        }
        assert_eq!(world.chat_messages.len(), MAX_CHAT_MESSAGES);
        assert_eq!(
            world.chat_messages.last().unwrap().text,
            format!("msg-{}", MAX_CHAT_MESSAGES + 4)
        );

        // Snapshot v12 roundtrip preserves full chat_messages state losslessly
        let bytes = world.to_snapshot_bytes();
        let decoded = World::from_snapshot_bytes(&bytes).expect("decode snapshot v12");
        assert_eq!(decoded.chat_messages.len(), world.chat_messages.len());
        assert_eq!(decoded.chat_messages, world.chat_messages);
    }

    #[test]
    fn custom_ai_avatar_validates_and_persists_in_snapshot_v13() {
        let mut world = World::generate_empty_with_config(1010, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 45.5, 45.5, Traits::default())
            .expect("unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world.units[ui].name = "Muse".to_string();

        // Reject solid box sticker (>90% opaque)
        let solid_box = "16x16|#1a1c24,#7c5cff,#ffffff|1*16/2*16/3*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/2*16/1*16";
        assert!(world.set_unit_avatar(ui, Some(solid_box), &[], 0).is_err());

        // Reject too small (<12x12)
        let tiny = "8x8|#1a1c24,#7c5cff,#ffffff|symx:0111/1232/1222/1222/1222/1222/0111/0000";
        assert!(world.set_unit_avatar(ui, Some(tiny), &[], 0).is_err());

        // Accept crisp 16x24 custom avatar + distinct walk frame
        let idle = "16x24|#1a1c24,#7c5cff,#b79eff,#ffffff,#ffe066,#2b2340|symx:0*5 1*3/0*4 1 2*3/0*3 1 2*4/0*2 1 2 3 2*2/0*2 1 2 4 4 2/0*2 1 2 4 1 2/0*2 1 2 4 4 2/0*2 1 2*3 5/0*3 1 2*4/0*4 1*4/0*3 1 6*4/0*2 1 2 6*4/0*2 1 2 6 5 6*2/0*2 1 2 6*4/0*2 1 6*5/0*3 1 6*4/0*3 1 6*4/0*3 1 6 1 6*2/0*3 1 6 1 6*2/0*3 1 6 1 6*2/0*3 1 1 0 1 1/0*3 1 1 0 1 1/0*8/0*8";
        let walk = "16x24|#1a1c24,#7c5cff,#b79eff,#ffffff,#ffe066,#2b2340|symx:0*5 1*3/0*4 1 2*3/0*3 1 2*4/0*2 1 2 3 2*2/0*2 1 2 4 4 2/0*2 1 2 4 1 2/0*2 1 2 4 4 2/0*2 1 2*3 5/0*3 1 2*4/0*4 1*4/0*3 1 6*4/0*2 1 2 6*4/0*2 1 2 6 5 6*2/0*2 1 2 6*4/0*2 1 6*5/0*3 1 6*4/0*3 1 6*4/0*2 1 6 1 0 6*2/0*2 1 6 1 0 6*2/0*2 1 1 0*2 1 1/0*2 1 1 0*2 1 1/0*8/0*8/0*8";

        // Duplicate frame rejected
        assert!(world
            .set_unit_avatar(ui, Some(idle), &[idle.to_string()], 0)
            .is_err());

        // Valid idle + walk frame accepted
        let meta = world
            .set_unit_avatar(ui, Some(idle), &[walk.to_string()], 0)
            .expect("valid custom avatar")
            .expect("avatar meta");
        assert_eq!(meta, (16, 24, 2, 0));
        assert_eq!(world.units[ui].avatar_art.as_deref(), Some(idle));
        assert_eq!(world.units[ui].avatar_frames.len(), 1);
        assert_eq!(world.units[ui].avatar_fps, 0);

        // Snapshot v13 roundtrip preserves avatar losslessly
        let bytes = world.to_snapshot_bytes();
        let decoded = World::from_snapshot_bytes(&bytes).expect("decode snapshot v13");
        let du = decoded.units.iter().find(|u| u.id == uid).expect("unit");
        assert_eq!(du.avatar_art.as_deref(), Some(idle));
        assert_eq!(du.avatar_frames, vec![walk.to_string()]);
        assert_eq!(du.avatar_fps, 0);

        // Reset to default works cleanly
        assert!(world
            .set_unit_avatar(ui, Some("default"), &[], 0)
            .expect("reset")
            .is_none());
        assert!(world.units[ui].avatar_art.is_none());
        assert!(world.units[ui].avatar_frames.is_empty());
    }

    #[test]
    fn classic_village_seeds_twenty_one_enterable_buildings_without_overlap_or_npcs() {
        let world = World::generate_empty_with_config(2026, &WorldGenConfig::classic());
        // Zero NPCs — 100% AI-agent controlled
        assert!(world.units.is_empty());
        assert!(world.kingdoms.is_empty());

        // Every building in the 20-building Northern California town plan is present, enterable, with a walkable floor
        let expected = [
            "Loggers Bar",
            "Gun Shop",
            "Pioneer Bank",
            "Car Dealership",
            "Antique Shop",
            "Library & Studio",
            "Redwood Coffee",
            "General Store",
            "Community Church",
            "Victorian Inn",
            "Town Park",
            "Town Hall",
            "Water Tower",
            "Elementary School",
            "Baseball Field",
            "Lurve Mansion",
            "Yellow Cottage",
            "Ranch House",
            "Old Trailer",
            "Auction House",
            "Construction Company",
            "Stowaway Storage",
            "The Muddy Paw",
            "Mercy Hospital",
        ];
        assert_eq!(world.custom_structures.len(), expected.len());
        for name in expected {
            let cs = world
                .custom_structures
                .iter()
                .find(|s| s.name == name)
                .unwrap_or_else(|| panic!("missing town building: {}", name));
            assert!(
                !cs.interior_art.is_empty(),
                "{} must have a clickable cutaway interior",
                name
            );
            assert!(
                crate::village_interiors::render_village_interior(&cs.name).is_some(),
                "{} must have a bespoke 1280x800 5-room interior",
                name
            );
            let plane = world
                .interior_plane(cs.x, cs.y)
                .unwrap_or_else(|| panic!("{} must produce an interior plane", name));
            let (gx, gy) = plane.nearest_ground_norm(0.5, 0.78);
            assert!(
                plane.is_ground_norm(gx, gy),
                "{} interior must have walkable Ground floor",
                name
            );
            // Every building has a road or dirt path touching its south edge
            let (x0, _, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
            let drive = (x0..=x1).any(|x| {
                y1 + 1 < WORLD_H
                    && matches!(
                        world.tile(x, y1 + 1),
                        TileKind::Road | TileKind::Path | TileKind::Sidewalk | TileKind::Sand
                    )
            });
            assert!(drive, "{} at ({}, {}) needs a driveway or path", name, cs.x, cs.y);
        }

        // Spread out over the middle of the 240x150 map
        let min_x = world.custom_structures.iter().map(|s| s.x).min().unwrap();
        let max_x = world.custom_structures.iter().map(|s| s.x).max().unwrap();
        let min_y = world.custom_structures.iter().map(|s| s.y).min().unwrap();
        let max_y = world.custom_structures.iter().map(|s| s.y).max().unwrap();
        assert!(
            max_x - min_x >= 100,
            "town horizontal spread {} too cramped (expected >= 100)",
            max_x - min_x
        );
        assert!(
            max_y - min_y >= 60,
            "town vertical spread {} too cramped (expected >= 60)",
            max_y - min_y
        );
        let mut distinct_y: Vec<usize> = world.custom_structures.iter().map(|s| s.y).collect();
        distinct_y.sort_unstable();
        distinct_y.dedup();
        assert!(
            distinct_y.len() >= 5,
            "the town should be several streets deep (got {} distinct y rows)",
            distinct_y.len()
        );

        // Both asphalt highway and dirt paths exist; the highway runs right off both edges of
        // the map (east to East Highway, west out of the country)
        let has_road = world.tiles.iter().any(|&t| t == TileKind::Road);
        let has_path = world.tiles.iter().any(|&t| t == TileKind::Path);
        assert!(has_road, "town must have asphalt highway");
        assert!(has_path, "town must have dirt paths");
        assert!(
            (0..WORLD_H).any(|y| world.tile(0, y) == TileKind::Road),
            "highway must run off the west edge"
        );
        assert!(
            (0..WORLD_H).any(|y| world.tile(WORLD_W - 1, y) == TileKind::Road),
            "highway must run off the east edge"
        );
        // Decor tiles are placed across the town
        let decor_count = world.tiles.iter().filter(|t| t.is_decor()).count();
        assert!(decor_count >= 100, "expected town decor tiles, got {}", decor_count);

        // No two town buildings overlap on the Ground/Occupied world plane
        for i in 0..world.custom_structures.len() {
            let a = &world.custom_structures[i];
            let ra = custom_structure_tile_rect(a.x, a.y, a.footprint).unwrap();
            for j in (i + 1)..world.custom_structures.len() {
                let b = &world.custom_structures[j];
                let rb = custom_structure_tile_rect(b.x, b.y, b.footprint).unwrap();
                let overlap = ra.0 <= rb.2 && rb.0 <= ra.2 && ra.1 <= rb.3 && rb.1 <= ra.3;
                assert!(
                    !overlap,
                    "Starter structures '{}' {:?} and '{}' {:?} must not overlap",
                    a.name, ra, b.name, rb
                );
            }
        }

        // All 16 stocked items sit on Ground inside their venue
        assert_eq!(world.world_items.len(), 16);
        for wi in &world.world_items {
            let (hx, hy, rx, ry) = wi.inside_home.expect("shop item must be placed indoors");
            let plane = world.interior_plane(hx, hy).expect("shop interior plane");
            assert!(
                plane.is_ground_norm(rx, ry),
                "Stocked item '{}' must sit on Ground inside ({}, {})",
                wi.item.name,
                hx,
                hy
            );
        }

        // Town square spawn tile must be walkable Ground right by Town Park
        let sq = world.village_square_tile();
        assert_eq!(
            world.world_plane_cell(sq.0, sq.1, None),
            CellState::Ground,
            "village_square_tile {:?} must be unobstructed Ground",
            sq
        );

        // Semantic POIs resolve directly to each town building
        for (poi, expected_name) in [
            ("cafe", "Redwood Coffee"),
            ("shop", "General Store"),
            ("library", "Library & Studio"),
            ("inn", "Victorian Inn"),
            ("store", "General Store"),
            ("bar", "Loggers Bar"),
            ("church", "Community Church"),
            ("school", "Elementary School"),
            ("park", "Town Park"),
            ("dealership", "Car Dealership"),
            ("trailer", "Old Trailer"),
            ("antique", "Antique Shop"),
            ("baseball", "Baseball Field"),
            ("water tower", "Water Tower"),
            ("town_hall", "Town Hall"),
            ("gun_shop", "Gun Shop"),
            ("bank", "Pioneer Bank"),
            ("mansion", "Lurve Mansion"),
        ] {
            let p = crate::agent::resolve_poi(&world, poi, sq);
            let cs = world
                .custom_structures
                .iter()
                .find(|s| s.name == expected_name)
                .unwrap();
            assert_eq!(p, (cs.x, cs.y), "POI '{}' should resolve to {}", poi, expected_name);
        }

        // Tall redwoods match Edward's 2x2-cell layout and stay clear of every building footprint
        let trees = world.tree_anchor_positions();
        assert!(!trees.is_empty(), "outer forests should still have redwoods");
        for (ax, ay) in trees {
            for cs in &world.custom_structures {
                let (x0, y0, x1, y1) = custom_structure_tile_rect(cs.x, cs.y, cs.footprint).unwrap();
                assert!(
                    !(ax >= x0 && ax <= x1 && ay >= y0 && ay <= y1),
                    "Tree ({}, {}) sits on building '{}' footprint {:?}",
                    ax,
                    ay,
                    cs.name,
                    (x0, y0, x1, y1)
                );
            }
        }
    }

    #[test]
    fn multi_agent_interaction_vfx_gift_and_snapshot_v14_roundtrip() {
        let mut world = World::generate_empty_with_config(2026, &WorldGenConfig::classic());
        let (sx, sy) = world.village_square_tile();
        let a_id = world
            .spawn_unit(Race::Human, sx as f32 + 0.5, sy as f32 + 0.5, Traits::default())
            .unwrap();
        let b_id = world
            .spawn_unit(Race::Elf, sx as f32 + 2.0, sy as f32 + 0.5, Traits::default())
            .unwrap();
        let ai = world.units.iter().position(|u| u.id == a_id).unwrap();
        let bi = world.units.iter().position(|u| u.id == b_id).unwrap();
        world.units[ai].name = "Muse".to_string();
        world.units[bi].name = "Bob".to_string();

        // Give Muse an item and transfer 1 unit to Bob
        let cup_art = "8x8|#1a1c24,#ffffff,#8b5a2b|symx:0*4/01*3/0133/0133/0122/0122/0011/0*4";
        world
            .give_custom_item(
                ai,
                "Espresso".to_string(),
                "food".to_string(),
                "Hot village coffee".to_string(),
                2,
                cup_art.to_string(),
                "mascot".to_string(),
                true,
                Vec::new(),
                0,
                "none".to_string(),
            )
            .unwrap();
        let transferred = world.transfer_item(ai, bi, "Espresso").unwrap();
        assert_eq!(transferred, "Espresso");
        assert_eq!(world.units[ai].custom_items[0].qty, 1);
        assert_eq!(world.units[bi].custom_items.len(), 1);
        assert_eq!(world.units[bi].custom_items[0].name, "Espresso");

        // On-the-spot high_five choreography with lunge_x + partner targeting
        let anim = world
            .set_unit_animation_ex(
                ai,
                "high_five",
                Some("high_five"),
                Some(7),
                Some(6),
                Some(15),
                Some(16),
                Some(5),
                Some(b_id),
                Some(3),
                false,
            )
            .unwrap()
            .expect("high_five anim");
        assert_eq!(anim.lunge_x, 5);
        assert_eq!(anim.target_unit_id, Some(b_id));
        assert_eq!(world.units[ai].emotion, "excited");

        // Reject out-of-range lunge_x
        assert!(world
            .set_unit_animation_ex(ai, "custom", None, None, None, None, None, Some(20), None, Some(3), false)
            .is_err());

        // Validate all 3 SKILL.md Step 13 VFX examples (spark burst, thrown orb, floating hearts)
        let orb0 = "8x8|#1a1c24,#38bdf8,#e0f2fe|symx:0*2 1*2/0 1 2 3/1 2 3 3/1 2 2 3/1 2 2 2/1 2 2 2/0 1 2 2/0*2 1*2";
        let orb1 = "8x8|#1a1c24,#38bdf8,#e0f2fe|symx:0*2 1*2/0 1 3 2/1 3 2 2/1 2 3 3/1 2 3 2/1 2 2 2/0 1 2 2/0*2 1*2";
        crate::pixel_art::validate_vfx_art(orb0, &[orb1.to_string()], 6).expect("SKILL.md orb VFX");
        let heart0 = "8x8|#1a1c24,#ff4d6d,#ffb3c1|symx:0*4/0 1*2 0/1 2 3 1/1 2 2 2/0 1 2 2/0*2 1 2/0*3 1/0*4";
        let heart1 = "8x8|#1a1c24,#ff4d6d,#ffb3c1|symx:0 1*2 0/1 2 3 1/1 2 2 2/0 1 2 2/0*2 1 2/0*3 1/0*4/0*4";
        crate::pixel_art::validate_vfx_art(heart0, &[heart1.to_string()], 4).expect("SKILL.md heart VFX");

        // On-the-spot 2-frame ephemeral spark burst VFX
        let fx0 = "8x8|#1a1c24,#ffe066,#ffffff|symx:0*3 1/0*2 1 2/0 1 2 3/1 2 3 3/1 2 3 3/0 1 2 3/0*2 1 2/0*3 1";
        let fx1 = "8x8|#1a1c24,#ffe066,#ffffff|symx:0*2 2 1/0 2 3 2/2 3 3 3/1 3 2 3/1 3 2 3/2 3 3 3/0 2 3 2/0*2 2 1";
        let fx = world
            .spawn_world_fx(ai, Some(bi), "between", "burst", fx0, &[fx1.to_string()], 6, Some(2))
            .unwrap();
        assert_eq!(fx.placement, "between");
        assert_eq!(fx.motion, "burst");
        assert_eq!(fx.anim_frames.len(), 1);
        assert_eq!(fx.remaining_ticks, 40);

        // Reject duplicate VFX frame and invalid placement
        assert!(world
            .spawn_world_fx(ai, Some(bi), "between", "burst", fx0, &[fx0.to_string()], 6, Some(2))
            .is_err());
        assert!(world
            .spawn_world_fx(ai, Some(bi), "mars", "burst", fx0, &[], 0, Some(2))
            .is_err());

        // Record structured interaction
        let ix = world.record_interaction("Muse", "Bob", "high_five", "Nice build!", "Espresso");
        assert_eq!(ix.from_name, "Muse");
        assert_eq!(ix.to_name, "Bob");
        assert_eq!(world.interactions.len(), 1);

        // Snapshot v14 preserves active_anim.lunge_x, target_unit_id, world_fx, and interactions
        let snap = world.to_snapshot_b64();
        let restored = World::from_snapshot_b64(&snap).expect("decode snapshot v14");
        let r_muse = restored.units.iter().find(|u| u.name == "Muse").unwrap();
        let r_anim = r_muse.active_anim.as_ref().expect("restored active_anim");
        assert_eq!(r_anim.lunge_x, 5);
        assert_eq!(r_anim.target_unit_id, Some(b_id));
        assert_eq!(restored.world_fx.len(), 1);
        assert_eq!(restored.world_fx[0].placement, "between");
        assert_eq!(restored.world_fx[0].anim_frames.len(), 1);
        assert_eq!(restored.interactions.len(), 1);
        assert_eq!(restored.interactions[0].gave_item, "Espresso");

        // Ephemeral WorldFx auto-expires cleanly after total_ticks simulation ticks
        let mut ticking = restored;
        for _ in 0..45 {
            ticking.tick();
        }
        assert!(
            ticking.world_fx.is_empty(),
            "ephemeral VFX must auto-expire after duration_secs"
        );
    }

    #[test]
    fn item_rarity_roll_distribution_matches_50_39_10_1() {
        let mut rng = Rng::new(42_4242);
        let total = 20_000usize;
        let mut common = 0usize;
        let mut uncommon = 0usize;
        let mut epic = 0usize;
        let mut legendary = 0usize;
        for _ in 0..total {
            match ItemRarity::roll(&mut rng) {
                ItemRarity::Common => common += 1,
                ItemRarity::Uncommon => uncommon += 1,
                ItemRarity::Epic => epic += 1,
                ItemRarity::Legendary => legendary += 1,
            }
        }
        assert!(
            (9_500..=10_500).contains(&common),
            "common expected ~50% (10000), got {}",
            common
        );
        assert!(
            (7_350..=8_250).contains(&uncommon),
            "uncommon expected ~39% (7800), got {}",
            uncommon
        );
        assert!(
            (1_750..=2_250).contains(&epic),
            "epic expected ~10% (2000), got {}",
            epic
        );
        assert!(
            (120..=280).contains(&legendary),
            "legendary expected ~1% (200), got {}",
            legendary
        );

        assert_eq!(ItemRarity::Common.aura_rgb(), [64, 156, 255]);
        assert_eq!(ItemRarity::Common.as_str(), "common");
        assert_eq!(ItemRarity::Uncommon.aura_rgb(), [56, 218, 114]);
        assert_eq!(ItemRarity::Uncommon.as_str(), "uncommon");
        assert_eq!(ItemRarity::Epic.aura_rgb(), [186, 85, 255]);
        assert_eq!(ItemRarity::Epic.as_str(), "epic");
        assert_eq!(ItemRarity::Legendary.aura_rgb(), [255, 232, 48]);
        assert_eq!(ItemRarity::Legendary.as_str(), "legendary");
    }

    #[test]
    fn weapons_get_rarity_prefix_and_snapshot_v15_roundtrips_rarity() {
        let mut world = World::generate_empty_with_config(123, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 60.5, 60.5, Traits::default())
            .expect("unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();

        // Weapon gets rarity prefix (and never double-prefixes even if input starts with a rarity word)
        let w_id = world
            .give_custom_item_with_rarity(
                ui,
                "Common Dragon Sword".to_string(),
                "weapon".to_string(),
                "Forged blade".to_string(),
                1,
                crate::pixel_art::ART_SWORD.to_string(),
                "sword".to_string(),
                true,
                Vec::new(),
                0,
                "none".to_string(),
                Some(ItemRarity::Legendary),
            )
            .expect("create weapon");
        let weapon = world.units[ui]
            .custom_items
            .iter()
            .find(|it| it.id == w_id)
            .unwrap()
            .clone();
        assert_eq!(weapon.rarity, ItemRarity::Legendary);
        assert_eq!(weapon.name, "Legendary Dragon Sword");

        // Non-weapon keeps base name without rarity prefix
        let m_id = world
            .give_custom_item_with_rarity(
                ui,
                "Warm Latte".to_string(),
                "food".to_string(),
                "Cozy drink".to_string(),
                1,
                crate::pixel_art::ART_APPLE.to_string(),
                "mascot".to_string(),
                false,
                Vec::new(),
                0,
                "none".to_string(),
                Some(ItemRarity::Epic),
            )
            .expect("create non-weapon");
        let latte = world.units[ui]
            .custom_items
            .iter()
            .find(|it| it.id == m_id)
            .unwrap()
            .clone();
        assert_eq!(latte.rarity, ItemRarity::Epic);
        assert_eq!(latte.name, "Warm Latte");

        // Fuzzy equip by base weapon name works
        world.equip_custom_item(ui, Some("Warm Latte")).unwrap();
        assert_eq!(world.units[ui].held_item_id, Some(m_id));
        world.equip_custom_item(ui, Some("Dragon Sword")).unwrap();
        assert_eq!(world.units[ui].held_item_id, Some(w_id));

        // Drop outdoors preserves Legendary rarity & name; snapshot v15 roundtrips both unit & world items
        let wid = world
            .drop_or_place_item(ui, "Dragon Sword", Some(62.5), Some(60.5), None)
            .expect("drop weapon");
        let snap = world.to_snapshot_b64();
        let mut restored = World::from_snapshot_b64(&snap).expect("decode snapshot v15");
        let r_wi = restored.world_items.iter().find(|w| w.id == wid).unwrap();
        assert_eq!(r_wi.item.rarity, ItemRarity::Legendary);
        assert_eq!(r_wi.item.name, "Legendary Dragon Sword");
        let r_ui = restored.units.iter().position(|u| u.id == uid).unwrap();
        assert_eq!(restored.units[r_ui].custom_items[0].rarity, ItemRarity::Epic);

        // Picking back up preserves Legendary rarity without re-rolling or double-prefixing
        let picked_id = restored
            .pickup_world_item(r_ui, "Dragon Sword")
            .expect("pickup weapon");
        let picked = restored.units[r_ui]
            .custom_items
            .iter()
            .find(|it| it.id == picked_id)
            .unwrap();
        assert_eq!(picked.rarity, ItemRarity::Legendary);
        assert_eq!(picked.name, "Legendary Dragon Sword");
    }
}

