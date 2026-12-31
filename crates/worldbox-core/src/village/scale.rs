//! How big things are beside the people. A character's [`PERSON`] units tall out of doors, and
//! everything put down has to look right standing next to one: a bench comes up to the hip, a hydrant
//! to the knee, a door's a bit taller than whoever's going through it.
//!
//! The scenery's drawn at whatever size suits the picture; here's how big each picture's shown, for
//! both the game that draws it and [`super::solid`], which keeps people from walking through it.
//! Anything new gets a line here (a test in the game stands it beside a person).

use super::{casino_town::CasinoThing, coast::CoastThing, ghost_town::Lying, logging_town::CampThing, ski_resort::ResortThing, summer_camp::Left};
use crate::world::TileKind;

/// How tall a character is out of doors, in units (ten to a tile).
pub const PERSON: f32 = 13.6;

/// How big a pixel of what the main quest has people find is, lying on the ground. (A dog's bones are
/// as long as a dog; its collar's bigger than life, or nobody'd ever see it.)
pub const KEEPSAKE: f32 = 0.38;
/// And their picture, in pixels: indoors it's shown a pixel to a pixel of the room's, so that the
/// furniture's drawn for somebody this tall.
pub const PERSON_PX: f32 = 32.0;
/// Units to a pixel of a picture of the areas' scenery, before [`Scaled::big`].
pub const THING_PER_PX: f32 = 0.9;

pub trait Scaled {
    /// How big it's shown: 1 is [`THING_PER_PX`] units to a pixel.
    fn big(&self) -> f32;

    /// Units to a pixel of its picture.
    fn per_px(&self) -> f32 {
        THING_PER_PX * self.big()
    }
}

impl Scaled for CoastThing {
    fn big(&self) -> f32 {
        use CoastThing::*;
        match self {
            Cypress(_) | Kelp(_) | Wreck | FallenRedwood | FogHorn | Flag => 1.0,
            Boat(1) => 0.9,
            Lighthouse => 0.85,
            Boat(0) => 0.8,
            Juniper(_) => 0.8,
            AppleTree(_) | TidePool(_) => 0.75,
            BaitShack => 0.7,
            MillHouse | LifeguardTower | Lamp => 0.65,
            BigLog | Driftwood(_) | Reeds(_) | Buoy | Ladder | Net | Piling => 0.6,
            Boat(_) | Anchor | Fern(_) => 0.55,
            Camper | Parasol(_) | TrailSign(_) | Dunegrass(_) => 0.5,
            AppleCrates | CrabPots | FireRing | Surfboards | Poppies(_) => 0.45,
            Bench | Spyglass => 0.42,
            SandCastle => 0.28,
        }
    }
}

impl Scaled for Left {
    fn big(&self) -> f32 {
        use Left::*;
        match self {
            FallenTree => 0.8,
            Ropes => 0.75,
            TyreOak | Flagpole => 0.7,
            Arch => 0.65,
            Fort | Reeds(_) | TurtleLog => 0.6,
            Raft | LogSeat(_) | Bell | Fern(_) => 0.55,
            Bus | AdriftCanoe | SunkCanoe | Canoe(_) | CanoeRack | BowRack | Lamp | LifeRing | LifeguardChair | Lilies(_) => 0.5,
            LongGrass(_) | Notices | Roundabout | Signpost | StoryChair | Swings | Tent(_) | Tetherball | WashingLine | Woodpile => 0.5,
            FireRing | Privy(_) | Towel(_) | Daisies(_) => 0.45,
            Picnic(_) | Target(_) => 0.42,
            Suitcases | Float => 0.4,
            Bicycle | Toadstools(_) => 0.36,
            Teddy => 0.3,
        }
    }
}

impl Scaled for Lying {
    fn big(&self) -> f32 {
        use Lying::*;
        match self {
            PowerPole | Sapling => 1.0,
            FallenTree | Chimney | Billboard => 0.9,
            FallenStatue | SchoolBus => 0.8,
            Lamp | LampLit | LampDown | TrafficLight => 0.75,
            Plinth | Rubble | Weeds(_) => 0.7,
            Sedan(_) | PoliceCar | FlippedCar | BurntCar | Pickup => 0.68,
            WelcomeSign | Slide => 0.65,
            OpenGrave | ParkSign | Swings | Railing => 0.6,
            Barricade | Bench | Bicycle | Cart | Grave(_) | PhoneBooth | Pumps | Tyres | Viewer => 0.5,
            Bones | Hydrant => 0.44,
        }
    }
}

impl Scaled for CasinoThing {
    fn big(&self) -> f32 {
        use CasinoThing::*;
        match self {
            Palm => 0.9,
            Fountain | Lights => 0.85,
            WelcomeSign | BearStatue => 0.75,
            Limo => 0.7,
            Car(_) => 0.62,
        }
    }
}

impl Scaled for CampThing {
    fn big(&self) -> f32 {
        use CampThing::*;
        match self {
            FallenLog => 0.8,
            Locomotive | LogCar | WreckedCar | LogDeck | Stump => 0.75,
            SteamDonkey => 0.65,
            SawBlade => 0.6,
            Bones => 0.44,
        }
    }
}

impl Scaled for ResortThing {
    fn big(&self) -> f32 {
        use ResortThing::*;
        match self {
            SkiJump => 1.0,
            GiantSnowman | IceSpikes | Boulder => 0.8,
            Snowcat | FallenChair | FallenCabin => 0.75,
            WelcomeSign | Net => 0.7,
            RunSign(_) => 0.65,
            BuriedCar(_) => 0.62,
            GateRed | GateBlue | LostSkis | SnowGun => 0.6,
            OreCart | Snowman => 0.55,
            SkiRack | Sled | FrozenBones => 0.5,
        }
    }
}

/// How big one of the town's own pieces is shown: 1 is [`super::decor::DECOR_UNITS_PER_PX`].
pub fn decor(kind: TileKind) -> f32 {
    match kind {
        TileKind::Boulder => 0.85,
        TileKind::StreetClock | TileKind::WelcomeSign => 0.85,
        TileKind::StreetSign => 0.75,
        TileKind::Bush | TileKind::Woodpile => 0.7,
        TileKind::BikeRack | TileKind::Swings => 0.75,
        TileKind::PicnicTable | TileKind::MarketStall | TileKind::Scarecrow => 0.66,
        TileKind::Mailbox => 0.62,
        TileKind::Barrel | TileKind::Planter => 0.6,
        TileKind::Bench => 0.62,
        TileKind::TrashCan => 0.56,
        TileKind::Hydrant => 0.5,
        _ => 1.0,
    }
}

/// How big a thing that's carried about is, by how it's held: how much of its owner's height. (Never as
/// small as a watch or a mug really is, so that it can still be seen and clicked.)
pub fn carried(hold_style: &str) -> f32 {
    match hold_style {
        "sword" => 0.62,
        "tool" => 0.56,
        "shield" => 0.5,
        "torch" => 0.46,
        "wear_hat" => 0.42,
        _ => 0.4,
    }
}
