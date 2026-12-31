//! Travelling as the page and an AI see it: making out where somebody's been told to go, what there
//! is to see in each place on the map, and what an AI's told about where it is. Shared with the
//! game's server-free mode (local.rs), like `casino_view`.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::travel::{self, Go, Mark};
use worldbox_core::village::ways::about;
use worldbox_core::village::{bar, ways_from, Spot};

/// Said when the map's put up on the screen.
pub const MAP_LINE: &str = "Here's the map. Click anywhere on it to fast travel there, or tell me to go and I'll walk.";
/// Said, with the map, when they're asked to be somewhere all at once: that's done on the map.
pub const FAST_LINE: &str = "Fast travel is on the map: click the place you want. Or tell me to go there, and I'll walk.";

/// Where a place's name, a side of the map, "home", "outside" or "explore" means, from `here`.
/// `town` is the names of the buildings in town.
pub fn place(to: &str, here: Spot, town: &[String]) -> Result<Go, String> {
    let said = bar::plain(&to.replace(['_', '-'], " "));
    let said = said.strip_prefix("the ").unwrap_or(&said);
    match said {
        "" => return Err("Say where to go: a place on the map, or north, south, east or west.".to_string()),
        "home" | "town" | "back" | "norcal" | "norcal town" | "house" | "back to town" => return Ok(Go::Home),
        "outside" | "out" | "outdoors" => return Ok(Go::Outside),
        "stop" | "stay" | "here" | "stop here" | "stay here" | "nowhere" => return Ok(Go::Stop),
        "explore" | "anywhere" | "around" | "somewhere" => return Ok(Go::Explore),
        "north" | "south" | "east" | "west" => return Ok(Go::Way(travel::side(said).unwrap())),
        _ => {}
    }
    let there = travel::find(said, here);
    if there.map_or(true, |t| t.0 != here && t.1 != Mark::All) {
        if let Some(name) = town.iter().find(|n| bar::plain(n) == said).or_else(|| town.iter().filter(|_| there.is_none()).find(|n| format!(" {} ", bar::plain(n)).contains(&format!(" {said} ")))) {
            return Ok(Go::InTown(name.clone()));
        }
    }
    there.map(|(spot, mark)| Go::To(spot, mark)).ok_or_else(|| format!("There's nowhere called {} on the map.", to.trim()))
}

/// Somewhere in the place they're in that's been clicked on for a character to walk to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Into the building that stands at this tile.
    In(usize, usize),
    /// To this tile.
    To(usize, usize),
    /// To this spot on the floor of the room they're in (how far across it and down it).
    Across(f32, f32),
    /// Out at the door.
    Out,
}

impl Step {
    pub fn from_click(what: &str, x: f64, y: f64) -> Result<Step, String> {
        use worldbox_core::{WORLD_H, WORLD_W};
        let tile = (0.0..WORLD_W as f64).contains(&x) && (0.0..WORLD_H as f64).contains(&y);
        let floor = (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
        match what {
            "in" if tile => Ok(Step::In(x as usize, y as usize)),
            "to" if tile => Ok(Step::To(x as usize, y as usize)),
            "across" if floor => Ok(Step::Across(x as f32, y as f32)),
            "out" => Ok(Step::Out),
            _ => Err("There's nowhere like that here.".to_string()),
        }
    }

    /// The building in that's to be gone into, by name, unless there's another before it that's called
    /// the same (it's then just walked up to and into).
    pub fn building(world: &worldbox_core::World, at: (usize, usize)) -> Option<String> {
        let b = world.custom_structures.iter().find(|c| (c.x, c.y) == at)?;
        let first = world.custom_structures.iter().find(|c| c.name.eq_ignore_ascii_case(&b.name))?;
        ((first.x, first.y) == at).then(|| b.name.clone())
    }

    /// Said once they're off across open ground: nothing at all, if they can get there.
    pub fn off(name: &str, gets_there: bool) -> String {
        if gets_there { String::new() } else { format!("{name} can't get all the way there, and is going as near as can be got.") }
    }
}

/// What somebody's told who hasn't said where: that it's for them to say, and what there is.
/// `buildings` is what's here to go into.
pub fn where_to(name: &str, here: Spot, buildings: &[String]) -> String {
    let some: Vec<&str> = buildings.iter().take(6).map(String::as_str).collect();
    let near = match some.as_slice() {
        [] => String::new(),
        all => format!(" Here there's {}.", all.join(", ")),
    };
    let mut ways: Vec<String> = ways_from(here).iter().map(|w| format!("{} to {}", w.0.word(), self::name(w.2))).collect();
    ways.dedup();
    let ways = if ways.is_empty() { String::new() } else { format!(" The ways out go {}.", ways.join(", ")) };
    format!("Where to is up to {name}: say a place.{near}{ways} Or anywhere else on the map.")
}

/// Whether a line's asking to see the map.
pub fn wants_map(said: &str) -> bool {
    let line = format!(" {} ", bar::plain(said));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {w} ")));
    has(&["show me the map", "show the map", "open the map", "pull up the map", "bring up the map", "see the map", "look at the map", "where can you go", "where can we go", "where can i go", "what places are there", "where else can you go"])
        || matches!(line.trim(), "map" | "the map" | "map please")
}

/// The way out on one side of a place, or why there isn't one.
pub fn way(here: Spot, edge: worldbox_core::village::Edge) -> Result<Spot, String> {
    let ways = ways_from(here);
    ways.iter().find(|w| w.0 == edge).map(|w| w.2).ok_or_else(|| {
        let mut out: Vec<String> = ways.iter().map(|w| format!("{} to {}", w.0.word(), name(w.2))).collect();
        out.dedup();
        format!("There's no road or trail {} from {}. The ways out go {}.", edge.word(), name(here), out.join(", "))
    })
}

pub fn name(spot: Spot) -> &'static str {
    if spot.is_town() {
        "town"
    } else {
        spot.name()
    }
}

/// Where somebody is, for the page: which world, whether that's away from town, and what it's called.
pub fn at(world_id: &str, away: bool) -> Value {
    let spot = Spot::from_world_id(world_id);
    json!({ "world": world_id, "away": away, "place": (!spot.is_town()).then(|| spot.name()), "slug": spot.slug(), "outdoors": travel::open_country(spot) })
}

/// Where an AI's character is, what's there and the ways out.
pub fn brief(world_id: &str) -> Value {
    let here = Spot::from_world_id(world_id);
    let ways: serde_json::Map<String, Value> = ways_from(here).into_iter().map(|w| (w.0.word().to_string(), json!(name(w.2)))).collect();
    json!({
        "place": if here.is_town() { "town".to_string() } else { format!("{} ({})", here.name(), about(here)) },
        "buildings_to_go_into": travel::sights(here),
        "roads_and_trails": ways,
        "note": "You can go anywhere on the map: respond with action_type TRAVEL_TO and params.target_poi set to a place (Frost Hollow, the lighthouse, town...) or a side (north, south, east, west). The travel tool lists every place. Nobody picks for you: where you walk or drive, and when, is your decision, and you stay where you are until you make one. You go there step by step (about a minute an area) and are told when you've arrived; nobody but your player can teleport you.",
    })
}

/// Everywhere on the map, for an AI.
pub fn places(world_id: &str) -> Value {
    let here = Spot::from_world_id(world_id);
    let all: Vec<Value> = Spot::all()
        .into_iter()
        .map(|s| {
            let mut v = json!({ "name": name(s), "about": if s.is_town() { "the town, with the bar, the gun shop, the bank and everybody's homes".to_string() } else { about(s) }, "stops_away": travel::route(here, s).len() });
            let sights = travel::sights(s);
            if !sights.is_empty() {
                v["buildings"] = json!(sights);
            }
            if let Some(gate) = travel::only_way_in(s) {
                v["only_way_in_is_from"] = json!(gate);
            }
            v
        })
        .collect();
    json!(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::Edge;

    #[test]
    fn places_are_found_by_name() {
        let town: Vec<String> = ["Town Hall", "Village Library & Studio", "Boatwright Shop"].map(String::from).to_vec();
        let at = |s: &str| Spot::from_slug(s).unwrap();
        let go = |s: &str| place(s, Spot::TOWN, &town);
        for s in Spot::areas() {
            assert_eq!(go(s.name()), Ok(Go::To(s, Mark::All)), "{}", s.name());
            assert_eq!(go(s.slug().unwrap()), Ok(Go::To(s, Mark::All)), "{}", s.name());
            for b in travel::sights(s) {
                assert_eq!(go(b), Ok(Go::To(s, Mark::Inside(b))), "{b}");
            }
        }
        assert_eq!(go("the town hall"), Ok(Go::InTown("Town Hall".into())));
        assert_eq!(go("library"), Ok(Go::InTown("Village Library & Studio".into())));
        assert_eq!((go("north"), go("home"), go("Outside")), (Ok(Go::Way(Edge::North)), Ok(Go::Home), Ok(Go::Outside)));
        assert!(go("atlantis").unwrap_err().contains("atlantis") && go(" ").is_err());
        assert_eq!(way(Spot::TOWN, Edge::South), Ok(at("south-woods")));
        assert!(way(at("dry-gulch"), Edge::East).unwrap_err().contains("west to Cattle Ranch"));
        assert!(where_to("Wanda", Spot::TOWN, &town).contains("up to Wanda") && where_to("Wanda", Spot::TOWN, &town).contains("south to South Woods"));
        assert!(wants_map("Can you show me the map?") && wants_map("where can you go") && !wants_map("map out a plan"));
        assert_eq!(places("norcal-town__frost-hollow").as_array().unwrap().len(), 49);
    }
}
