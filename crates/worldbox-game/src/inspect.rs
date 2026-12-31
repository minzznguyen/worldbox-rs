//! The inspector: who (or what) has been clicked on. The page draws it, as a redwood board
//! (`#pc-look` in `web/agent-town.js`); this says what's to go on it, in plain words, whenever that
//! changes, and does what's clicked there.

use bevy::prelude::*;
use serde_json::{json, Value};
use worldbox_core::village::{at_home, car_lot, journal, land, pets, residents, seats};
use worldbox_core::{BuildingKind, CustomItem, Unit, World, WORLD_H, WORLD_W};

use crate::local::{icons, selfie};
use crate::strangers::Strangers;
use crate::SandboxRes;

/// How often it's looked at again while it's open, in seconds.
const EVERY: f32 = 0.25;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_look(what) {
  if (typeof window === 'undefined') return;
  window.__wbLook = what;
  if (typeof window.__wbLookNew === 'function') window.__wbLookNew();
}
export function wb_look_face(id, url) {
  if (typeof window === 'undefined') return;
  window.__wbLookFace = { id, url };
  if (typeof window.__wbLookNew === 'function') window.__wbLookNew();
}
export function wb_pop_look() {
  const q = typeof window !== 'undefined' && window.__wbLookQueue;
  return Array.isArray(q) && q.length ? String(q.shift() || '') : '';
}
"#)]
extern "C" {
    /// Gives the page what's on the inspector (JSON), or nothing to put it away.
    fn wb_look(what: &str);
    /// And a picture of whoever's on it.
    fn wb_look_face(id: u32, url: &str);
    fn wb_pop_look() -> String;
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_look(_what: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_look_face(_id: u32, _url: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_look() -> String {
    String::new()
}

/// What decides how somebody looks in their picture, and where it's taken: it's only drawn again
/// when this changes.
type Look = (u32, Option<(usize, usize)>, Option<u32>, [u32; 3], u8, Option<String>);

fn look_of(u: &Unit) -> Look {
    (u.id, u.inside_home, u.held_item_id, u.worn, u.driving, u.avatar_art.clone())
}

#[derive(Default)]
pub struct Shown {
    wait: f32,
    what: String,
    face: Option<Look>,
}

/// Keeps the page's inspector up to date, and does what's been clicked on it.
pub fn sync_inspector(time: Res<Time>, mut sandbox: ResMut<SandboxRes>, mut shown: Local<Shown>) {
    let mut clicked = false;
    loop {
        let cmd = wb_pop_look();
        if cmd.is_empty() {
            break;
        }
        clicked = true;
        clicked_on(&mut sandbox, &cmd);
    }
    shown.wait -= time.delta_secs();
    let open = sandbox.show_inspector;
    if !clicked && shown.wait > 0.0 && open != shown.what.is_empty() {
        return;
    }
    shown.wait = EVERY;
    let what = if open { whats_on_it(&sandbox) } else { None };
    let what = what.map(|v| v.to_string()).unwrap_or_default();
    if what != shown.what {
        wb_look(&what);
        shown.what = what;
    }
    let them = sandbox.selected_unit.filter(|_| open).and_then(|id| unit(&sandbox.world, id));
    if let Some(u) = them {
        let now = look_of(u);
        if shown.face.as_ref() != Some(&now) {
            let url = selfie::render_portrait_png(&sandbox.world, &u.name).ok().flatten().map(|png| crate::local::data_url(&png));
            wb_look_face(u.id, &url.unwrap_or_default());
            shown.face = Some(now);
        }
    }
}

fn unit(world: &World, id: u32) -> Option<&Unit> {
    world.units.iter().find(|u| u.id == id)
}

/// What's been clicked on the inspector: "close", "outside" (out of the building that's being
/// looked in), "unit:<id>" (one of the people in it), "hold:<item>" or "stow".
fn clicked_on(sandbox: &mut SandboxRes, cmd: &str) {
    let (what, n) = cmd.split_once(':').unwrap_or((cmd, ""));
    let n = n.parse::<u32>().ok();
    match (what, n) {
        ("close", _) => {
            sandbox.let_go();
            sandbox.show_inspector = false;
        }
        ("outside", _) => {
            sandbox.let_go();
            sandbox.selected_home = None;
            sandbox.show_inspector = false;
        }
        ("unit", Some(id)) if unit(&sandbox.world, id).is_some() => {
            sandbox.selected_dragon = None;
            sandbox.selected_unit = Some(id);
        }
        ("hold", Some(item)) => hold(sandbox, Some(item)),
        ("stow", _) => hold(sandbox, None),
        _ => {}
    }
}

/// Has whoever's on the inspector take something of theirs in their hand, or put it away.
fn hold(sandbox: &mut SandboxRes, item: Option<u32>) {
    let Some(id) = sandbox.selected_unit else { return };
    let Some(u) = sandbox.world.units.iter_mut().find(|u| u.id == id) else { return };
    let name = match item {
        Some(item) => match u.custom_items.iter().find(|it| it.id == item) {
            Some(it) => it.name.clone(),
            None => return,
        },
        None => String::new(),
    };
    u.held_item_id = item;
    crate::persist::send_auth_equip(id, &name);
}

/// Everything there is to put on it, or nothing if there's nothing picked out.
fn whats_on_it(sandbox: &SandboxRes) -> Option<Value> {
    let world = &sandbox.world;
    let who = sandbox.selected_unit.and_then(|id| unit(world, id)).map(|u| person(world, u, sandbox.strangers));
    let dragon = sandbox.selected_dragon.and_then(|id| world.dragons.iter().find(|d| d.id == id)).map(|d| {
        json!({ "name": d.name, "kind": format!("{} Dragon", d.scale.name()), "doing": d.state.label(), "hp": d.hp.ceil(), "max_hp": d.max_hp, "beaten": d.kills })
    });
    let place = sandbox.selected_home.and_then(|at| building(world, at, sandbox.strangers));
    let realm = sandbox.selected_kingdom.and_then(|id| kingdom(world, id));
    // The ground's only worth a word when there's nothing else to talk about.
    let ground = sandbox.selected_tile.filter(|_| who.is_none() && dragon.is_none() && place.is_none()).map(|(x, y)| ground(world, x, y));
    if who.is_none() && dragon.is_none() && place.is_none() && realm.is_none() && ground.is_none() {
        return None;
    }
    Some(json!({ "who": who, "dragon": dragon, "place": place, "realm": realm, "ground": ground }))
}

fn name_of(world: &World, (x, y): (usize, usize)) -> String {
    world.custom_house_at(x, y).map_or_else(|| world.buildings[y * WORLD_W + x].name().to_string(), |cs| cs.name.clone())
}

/// Where somebody is, and what they're doing there.
fn whereabouts(world: &World, u: &Unit) -> (String, String) {
    let asleep = !u.own_mind && seats::settled(world, u) && worldbox_core::village::wander::bedtime(world, u);
    let sat = seats::sitting(world, u).map(|on| format!("{} {on}", if asleep { "Fast asleep" } else { "Sitting" }));
    let tune = u.playing.as_ref().map(|p| if p.title.is_empty() { format!("Playing the {}", p.on) } else { format!("Playing {} on the {}", p.title, p.on) });
    if let Some(at) = u.inside_home {
        return (name_of(world, at), tune.or(at_home::doing(world, u).map(str::to_string)).or(sat).unwrap_or_else(|| busy_with(world, u, at)));
    }
    if let Some(tune) = tune {
        return ("Outdoors".to_string(), tune);
    }
    let (x, y) = ((u.x as usize).min(WORLD_W - 1), (u.y as usize).min(WORLD_H - 1));
    let doing = if u.has_boat && world.tile(x, y).is_water() {
        "Out in the boat".to_string()
    } else if let Some(i) = car_lot::at_the_wheel(u) {
        format!("Driving the {}", car_lot::STOCK[i].name)
    } else {
        sat.unwrap_or_else(|| "Out and about".to_string())
    };
    ("Outdoors".to_string(), doing)
}

/// What somebody indoors is up to: what they've been put to, or else what there is to do where
/// they're stood, as they're drawn.
fn busy_with(world: &World, u: &Unit, (x, y): (usize, usize)) -> String {
    if !matches!(u.home_activity, "" | "Resting at home") {
        return u.home_activity.to_string();
    }
    if u.own_mind {
        return "Looking around".to_string();
    }
    if residents::resident_index(&u.name).is_some_and(residents::minds_a_shop) {
        return "Behind the counter".to_string();
    }
    let far = |s: &&(f32, f32, &str)| (s.0 - u.home_room_x).powi(2) + (s.1 - u.home_room_y).powi(2);
    world.home_spots_for(x, y).iter().min_by(|a, b| far(a).total_cmp(&far(b))).map_or("At home", |s| s.2).to_string()
}

/// What the character being played knows about somebody, if there is one.
fn known_to(world: &World, strangers: Strangers, name: &str) -> Option<Vec<String>> {
    let played = strangers.played(world)?;
    journal::known_of(played, name)
}

fn person(world: &World, u: &Unit, strangers: Strangers) -> Value {
    let (at, doing) = whereabouts(world, u);
    let lives = residents::resident_index(&u.name).filter(|_| !u.own_mind).map(|i| &residents::RESIDENTS[i]);
    // (Somebody being played goes by what they've been told, and that's what's in their journal.)
    let about = lives.map(|r| match known_to(world, strangers, r.name) {
        _ if strangers.has(r.name) => format!("You haven't met yet: {}.", journal::at_first_sight(r.name)),
        Some(notes) => notes.join(" "),
        None => r.bio.to_string(),
    });
    let said = world.chat_messages.iter().rev().find(|m| m.speaker_id == u.id).map(|m| &m.text);
    // (Everybody in the towns is made so they can't be killed, so that's nothing to remark on.)
    let traits = u.traits.summary();
    let traits: Vec<&str> = traits
        .split(", ")
        .filter(|t| !matches!(*t, "Normal" | "Immortal"))
        .map(|t| match t {
            "Genius" => "clever",
            "Stupid" => "not the brightest",
            "Blessed" => "lucky",
            "Strong" => "strong",
            "Fast" => "quick on their feet",
            "Giant" => "very tall",
            "Cursed" => "cursed",
            t => t,
        })
        .collect();
    json!({
        "id": u.id,
        "name": strangers.name(&u.name),
        "kind": u.race.name(),
        "about": about,
        "traits": traits.join(", "),
        "at": at,
        "doing": doing,
        "hp": u.hp.ceil(),
        "max_hp": u.max_hp,
        "beaten": u.kills,
        "pet": pets::with(u).map(|p| p.full()),
        "said": said,
        "holds": u.held_item_id.filter(|id| u.custom_items.iter().any(|it| it.id == *id)),
        "things": things(u),
    })
}

/// What they've got on them, as it goes in the slots. (Only what's in `custom_items`, which have an
/// `id`, can be taken in the hand.)
fn things(u: &Unit) -> Vec<Value> {
    let plain = |name: &str, note: &str, qty: u16, art: &str| json!({ "name": name, "note": note, "qty": qty, "icon": icons::icon_data_url(art) });
    let mut all = Vec::new();
    if u.wood > 0 {
        all.push(plain("Wood", "Chopped timber.", u.wood as u16, icons::WOOD));
    }
    if u.stone > 0 {
        all.push(plain("Stone", "Out of the ground.", u.stone as u16, icons::STONE));
    }
    if u.has_boat {
        all.push(plain("Wooden Boat", "Good for shallow water and deep.", 1, icons::BOAT));
    }
    let v = &u.inventory;
    for kind in [v.weapon, v.armor, v.tool, v.offhand, v.utility, v.consumable].into_iter().flatten() {
        all.push(plain(kind.name(), "", 1, icons::item_kind_art(kind)));
    }
    all.extend(u.custom_items.iter().map(|it| thing(u, it)));
    all
}

fn thing(u: &Unit, it: &CustomItem) -> Value {
    json!({
        "id": it.id,
        "name": it.name,
        "note": it.description,
        "qty": it.qty,
        "icon": icons::icon_data_url(&it.art),
        "rarity": it.rarity.label(),
        "colour": it.rarity.aura_hex(),
        "worn": u.worn.contains(&it.id),
    })
}

/// The building that's being looked in: whose it is, and who's there.
fn building(world: &World, at: (usize, usize), strangers: Strangers) -> Option<Value> {
    if world.custom_house_at(at.0, at.1).is_none() && !world.buildings[at.1 * WORLD_W + at.0].is_enterable() {
        return None;
    }
    let name = name_of(world, at);
    let staff = world.custom_house_at(at.0, at.1).map_or(0, |cs| worldbox_core::village_interiors::casino_people(&cs.name).len());
    let people: Vec<Value> = world
        .units_in_home(at.0, at.1)
        .into_iter()
        .filter_map(|id| unit(world, id))
        .map(|u| json!({ "id": u.id, "name": strangers.name(&u.name), "doing": whereabouts(world, u).1 }))
        .collect();
    let house = land::house_at(world, at);
    Some(json!({ "name": name, "owner": house.map(|h| &h.owner_name), "locked": house.is_some_and(|h| h.locked), "people": people, "staff": staff }))
}

fn kingdom(world: &World, id: u32) -> Option<Value> {
    let k = world.kingdom_by_id(id)?;
    let (strong, safe) = world.kingdom_building_counts(id);
    let building = k.planned_building.map(|b| b.name());
    Some(json!({
        "name": k.name,
        "kind": k.race.name(),
        "rows": [
            ["People", world.kingdom_population(id).to_string()],
            ["Land", format!("{:.1}% of the map", world.kingdom_map_percent(id))],
            ["Know-how", format!("Level {}", k.tech_level)],
            ["Buildings", format!("{strong} for war, {safe} for defence")],
            ["Building next", building.unwrap_or("Still deciding").to_string()],
            ["Stores", format!("{:.0} food, {:.0} wood, {:.0} stone", k.food, k.wood, k.stone)],
            ["Metals", format!("{:.0} coal, {:.0} iron, {:.0} gold", k.coal, k.iron, k.gold)],
            ["Neighbors", if k.at_war_with.is_empty() { "At peace".to_string() } else { format!("At war with {}", k.at_war_with.len()) }],
        ],
    }))
}

fn ground(world: &World, x: usize, y: usize) -> Value {
    let i = world.idx(x, y);
    let b = world.buildings[i];
    json!({
        "name": world.tile(x, y).name(),
        "left": Some(world.resource_hp[i]).filter(|n| *n > 0),
        "building": (b != BuildingKind::None).then(|| b.name()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The town, with everybody moved in.
    fn town() -> SandboxRes {
        let mut world = World::generate_for_world_id("norcal-town", 2026);
        crate::local::seed_residents(&mut world, &mut Default::default());
        SandboxRes { world, ..default() }
    }

    #[test]
    fn it_says_who_somebody_is_in_plain_words() {
        let mut s = town();
        assert!(whats_on_it(&s).is_none(), "nothing's been picked out");
        let larry = s.world.units.iter().find(|u| u.name == "Larry").unwrap();
        let (id, at) = (larry.id, larry.inside_home);
        s.selected_unit = Some(id);
        s.selected_home = at;
        s.selected_tile = at;
        let v = whats_on_it(&s).unwrap();
        assert_eq!((v["who"]["name"].as_str(), v["who"]["at"].as_str()), (Some("Larry"), Some("Loggers Bar")));
        assert!(v["who"]["about"].as_str().is_some_and(|a| a.len() > 20) && !v["who"]["doing"].as_str().unwrap().is_empty());
        assert_eq!(v["place"]["name"], "Loggers Bar");
        assert!(v["place"]["people"].as_array().unwrap().iter().any(|p| p["id"] == id));
        let u = s.world.units.iter_mut().find(|u| u.id == id).unwrap();
        u.traits = Default::default();
        assert!(v["ground"].is_null() && person(&s.world, unit(&s.world, id).unwrap(), s.strangers)["traits"] == "");
        // Out of doors
        let u = s.world.units.iter_mut().find(|u| u.name == "Dave").unwrap();
        u.inside_home = None;
        u.seat = None;
        let u = s.world.units.iter().find(|u| u.name == "Dave").unwrap();
        assert_eq!(whereabouts(&s.world, u), ("Outdoors".to_string(), "Out and about".to_string()));
        // One of the others in there, or nobody at all
        clicked_on(&mut s, "unit:99999");
        assert_eq!(s.selected_unit, Some(id));
        s.show_inspector = true;
        clicked_on(&mut s, "outside");
        assert!(s.selected_home.is_none() && !s.show_inspector);
        // Shut, there's nobody picked out any more, and so no ring round them
        assert!(s.selected_unit.is_none());
        (s.selected_unit, s.show_inspector) = (Some(id), true);
        clicked_on(&mut s, "close");
        assert!(s.selected_unit.is_none() && !s.show_inspector);
    }

    #[test]
    fn it_gives_nobody_away_who_hasnt_been_met() {
        let mut s = town();
        let larry = s.world.units.iter().find(|u| u.name == "Larry").unwrap();
        (s.selected_unit, s.selected_home) = (Some(larry.id), larry.inside_home);
        let id = s.world.spawn_unit(worldbox_core::Race::Human, 120.0, 60.0, Default::default()).unwrap();
        let ui = s.world.units.iter().position(|u| u.id == id).unwrap();
        (s.world.units[ui].name, s.world.units[ui].own_mind) = ("Ann".into(), true);
        s.strangers = Strangers::to(&s.world, "Ann");
        let mut v = whats_on_it(&s).unwrap();
        // (What people say of themselves is their own affair.)
        v["who"]["said"] = Value::Null;
        assert_eq!((v["who"]["name"].as_str(), v["place"]["people"][0]["name"].as_str()), (Some("Stranger"), Some("Stranger")));
        assert!(v["who"]["about"].as_str().unwrap().contains("a balding man") && !v.to_string().contains("Larry"), "{v}");
        // Met, there's what's in the journal and no more.
        journal::remember(&mut s.world.units[ui], "Larry");
        s.strangers = Strangers::to(&s.world, "Ann");
        let v = whats_on_it(&s).unwrap();
        assert_eq!(v["who"]["name"], "Larry");
        assert_eq!(v["who"]["about"], journal::known_of(&s.world.units[ui], "Larry").unwrap()[0].as_str());
    }

    #[test]
    fn things_can_be_held_and_put_away() {
        let mut s = town();
        let ui = s.world.units.iter().position(|u| u.name == "Larry").unwrap();
        s.selected_unit = Some(s.world.units[ui].id);
        s.world.units[ui].wood = 3;
        s.world.units[ui].custom_items = vec![CustomItem {
            id: 7,
            name: "Common Lantern".into(),
            category: "light".into(),
            description: "Still warm.".into(),
            qty: 2,
            art: String::new(),
            hold_style: "torch".into(),
            anim_frames: Vec::new(),
            anim_fps: 0,
            anim_motion: "none".into(),
            rarity: Default::default(),
            abilities: Vec::new(),
        }];
        let v = person(&s.world, &s.world.units[ui], s.strangers);
        assert_eq!((v["things"][0]["name"].as_str(), v["things"][0]["qty"].as_u64()), (Some("Wood"), Some(3)));
        assert_eq!((v["things"][1]["id"].as_u64(), v["things"][1]["colour"].as_str()), (Some(7), Some("#409cff")));
        assert!(v["things"][0]["id"].is_null() && v["holds"].is_null());
        clicked_on(&mut s, "hold:8");
        assert_eq!(s.world.units[ui].held_item_id, None, "they haven't got one");
        clicked_on(&mut s, "hold:7");
        assert_eq!(person(&s.world, &s.world.units[ui], s.strangers)["holds"], 7);
        clicked_on(&mut s, "stow");
        assert_eq!(s.world.units[ui].held_item_id, None);
    }

    #[test]
    fn their_picture_is_only_taken_again_when_they_look_different() {
        let mut s = town();
        let before = look_of(&s.world.units[0]);
        s.world.units[0].x += 5.0;
        assert!(look_of(&s.world.units[0]) == before);
        s.world.units[0].held_item_id = Some(3);
        assert!(look_of(&s.world.units[0]) != before);
    }
}
