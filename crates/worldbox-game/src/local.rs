//! Playing with no game server (the GitHub Pages site): the page runs the town here in the
//! browser instead of watching one a server runs. This does the server's share of the work:
//! builds the world for the world id the page is on (same seed as the server would use, so the
//! same town), moves the residents in and runs their days and World Chat lines, places the
//! player's characters, and hands the page what its character sheet, quest marker, portrait and
//! map pictures need. Nothing here runs while a server is connected (authoritative mode).

use std::collections::HashMap;

use bevy::prelude::*;
use serde_json::{json, Value};
use worldbox_core::village::bank::Account;
use worldbox_core::village::casino::Table;
use worldbox_core::village::residents::{self, TownTalk, RESIDENTS, RESIDENT_USER_ID};
use worldbox_core::village::travel::{self, Go, Mark};
use worldbox_core::village::bar;
use self::travel_view::Step;
use worldbox_core::village::quest::{self, Place, Story};
use worldbox_core::village::{at_home, auction, car_lot, grocer, hospital, indoors, journal, land, looks, music, seats, storage, Spot};
use worldbox_core::{AgentScheduler, CustomItem, ItemRarity, Race, TileKind, Unit, World, WORLD_H, WORLD_W};

use crate::chat::ChatRes;
use crate::SandboxRes;

#[path = "../../worldbox-server/src/icons.rs"]
#[allow(dead_code)]
pub(crate) mod icons;
#[path = "../../worldbox-server/src/friends_view.rs"]
mod friends_view;
#[path = "../../worldbox-server/src/bar_view.rs"]
mod bar_view;
#[path = "../../worldbox-server/src/battle_view.rs"]
#[allow(dead_code)]
mod battle_view;
#[path = "../../worldbox-server/src/shop_view.rs"]
mod shop_view;
#[path = "../../worldbox-server/src/car_view.rs"]
mod car_view;
#[path = "../../worldbox-server/src/bank_view.rs"]
mod bank_view;
#[path = "../../worldbox-server/src/travel_view.rs"]
mod travel_view;
#[path = "../../worldbox-server/src/casino_view.rs"]
mod casino_view;
#[path = "../../worldbox-server/src/grocer_view.rs"]
mod grocer_view;
#[path = "../../worldbox-server/src/music_view.rs"]
mod music_view;
#[path = "../../worldbox-server/src/auction_view.rs"]
mod auction_view;
#[path = "../../worldbox-server/src/land_view.rs"]
mod land_view;
#[path = "../../worldbox-server/src/home_view.rs"]
mod home_view;
#[path = "../../worldbox-server/src/storage_view.rs"]
mod storage_view;
#[path = "../../worldbox-server/src/pet_view.rs"]
mod pet_view;
#[path = "../../worldbox-server/src/quest_view.rs"]
mod quest_view;
#[path = "../../worldbox-server/src/look_view.rs"]
mod look_view;
#[path = "../../worldbox-server/src/hospital_view.rs"]
mod hospital_view;
#[path = "../../worldbox-server/src/journal_view.rs"]
mod journal_view;
#[path = "../../worldbox-server/src/errand_view.rs"]
mod errand_view;
#[path = "../../worldbox-server/src/selfie.rs"]
#[allow(dead_code)]
pub(crate) mod selfie;

use errand_view::{Errand, Goal, Till};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_local_pop_world() {
  const q = window.__wbLocalWorldQueue;
  if (Array.isArray(q) && q.length > 0) { const id = String(q[q.length - 1] || ''); q.length = 0; return id; }
  return '';
}
export function wb_local_pop_cmd() {
  const q = window.__wbLocalCmds;
  if (Array.isArray(q) && q.length > 0) return String(q.shift() || '');
  return '';
}
export function wb_local_publish(state) {
  try { window.__wbLocalState = JSON.parse(state); } catch (e) {}
  if (typeof window.__wbOnLocalState === 'function') { try { window.__wbOnLocalState(); } catch (e) {} }
}
export function wb_local_put(kind, key, value) {
  window[kind] = window[kind] || {};
  window[kind][key] = value;
}
export function wb_local_now_ms() { return Date.now(); }
"#)]
extern "C" {
    fn wb_local_pop_world() -> String;
    fn wb_local_pop_cmd() -> String;
    fn wb_local_publish(state: &str);
    fn wb_local_put(kind: &str, key: &str, value: &str);
    fn wb_local_now_ms() -> f64;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_local_pop_world() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_pop_cmd() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_publish(_state: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_put(_kind: &str, _key: &str, _value: &str) {}
#[cfg(not(target_arch = "wasm32"))]
fn wb_local_now_ms() -> f64 {
    0.0
}

/// How often the residents' days are stepped (the server's step), and how many steps between
/// lines of town talk (the server's `TOWN_TALK_EVERY`).
const STEP_SECS: f32 = 0.1;
const TALK_EVERY: u64 = 100;

#[derive(Resource)]
pub struct LocalTown {
    world_id: String,
    sched: AgentScheduler,
    talk: TownTalk,
    accum: f32,
    steps: u64,
    publish_in: f32,
    /// Player character id -> its unit.
    players: HashMap<String, u32>,
    /// And its bank account, as the page last had it (the page keeps it).
    accounts: HashMap<String, Account>,
    /// And how it stands with the casinos, which the page keeps too.
    tables: HashMap<String, Table>,
    /// What they've put away at home.
    homes: HashMap<String, Vec<at_home::Kept>>,
    /// How far they've got with the main quest.
    stories: HashMap<String, Story>,
    /// The town whose Auction House this is. The page keeps it, and it goes along with whatever's on
    /// screen, so that the bidding goes on wherever its people are.
    house_of: String,
    house_sent: Vec<u8>,
    /// Who's going somewhere, and what for.
    trips: HashMap<String, Trip>,
    /// Who's come to the way out of here, and the place it leads to: the page takes them on.
    crossing: HashMap<String, Spot>,
    /// What came of somebody's journey, for the page to say, and what it's to have them do now.
    came: HashMap<String, Value>,
}

/// Somebody on their way somewhere (the server's `Journey`). The page keeps it with the character,
/// as it goes on in the next world.
#[derive(Clone)]
struct Trip {
    to: Spot,
    goal: Goal,
    /// What they'll do there: the page's own requests, to be made again.
    errands: Vec<Value>,
    /// How often they've been held up on this stretch.
    tries: u8,
}

impl Trip {
    fn save(&self) -> Value {
        json!({ "slug": self.to.slug().unwrap_or(""), "goal": self.goal.word(), "errands": self.errands })
    }

    fn load(v: &Value) -> Option<Trip> {
        Some(Trip {
            to: slugged(v.get("slug")?.as_str()?),
            goal: Goal::from_word(v.get("goal")?.as_str()?),
            errands: v.get("errands").and_then(Value::as_array).cloned().unwrap_or_default(),
            tries: 0,
        })
    }
}

/// The most things somebody can have to do at the end of a journey, and how many times somebody
/// who's got stuck looks for another way (as on the server).
const MOST: usize = 12;
const TRIES: u8 = 3;

impl Default for LocalTown {
    fn default() -> Self {
        Self {
            world_id: String::new(),
            sched: AgentScheduler::new(),
            talk: TownTalk::new(1),
            accum: 0.0,
            steps: 0,
            publish_in: 0.0,
            players: HashMap::new(),
            accounts: HashMap::new(),
            tables: HashMap::new(),
            homes: HashMap::new(),
            stories: HashMap::new(),
            house_of: String::new(),
            house_sent: Vec::new(),
            trips: HashMap::new(),
            crossing: HashMap::new(),
            came: HashMap::new(),
        }
    }
}

/// The server's seed for a world id (`db::deterministic_seed`), so a world looks the same here.
pub fn seed_for(world_id: &str) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for b in world_id.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    ((h % 900_000) + 1000).max(1)
}

fn parse_race(raw: &str) -> Race {
    match raw.trim().to_ascii_lowercase().as_str() {
        "elf" => Race::Elf,
        "dwarf" => Race::Dwarf,
        "orc" => Race::Orc,
        _ => Race::Human,
    }
}

/// Moves the residents into a freshly built town (the server's `seed_town_residents`).
pub(crate) fn seed_residents(world: &mut World, sched: &mut AgentScheduler) {
    for (i, r) in RESIDENTS.iter().enumerate() {
        let Some(home) = residents::home_step(world, i) else { continue };
        let key = format!("resident-{}", i);
        let made = sched
            .register_character(
                world,
                key.clone(),
                RESIDENT_USER_ID.to_string(),
                r.name.to_string(),
                Race::Human,
                r.bio.to_string(),
                Some(home),
                vec![],
            )
            .map(|a| a.unit_id);
        if let Ok(unit_id) = made {
            let _ = sched.set_routine(&key, residents::routine(i));
            residents::move_in(world, unit_id, i);
        }
    }
}

/// Everyone who isn't inside goes in (the server's `ensure_all_units_inside_building`):
/// residents to their own place, anyone else to the nearest building with an inside.
/// (Not in open country, and not whoever's been sent out.)
fn keep_everyone_inside(world: &mut World, sched: &AgentScheduler) {
    if sched.open_country {
        return;
    }
    let out = sched.out_of_doors();
    let outside: Vec<(u32, String, f32, f32)> = world
        .units
        .iter()
        // (People's own characters stay out until they decide to go in.)
        .filter(|u| u.hp > 0.0 && u.inside_home.is_none() && !u.own_mind && !out.contains(&u.id))
        .map(|u| (u.id, u.name.clone(), u.x, u.y))
        .collect();
    for (uid, name, ux, uy) in outside {
        if let Some(ri) = residents::resident_index(&name) {
            if residents::steer(world, uid, ri).is_some() {
                continue;
            }
        }
        let target = world
            .custom_structures
            .iter()
            .filter(|cs| world.interior_plane(cs.x, cs.y).is_some() && !worldbox_core::village::land::house_at(world, (cs.x, cs.y)).is_some_and(|h| h.locked))
            .min_by(|a, b| {
                let da = (a.x as f32 + 0.5 - ux).powi(2) + (a.y as f32 + 0.5 - uy).powi(2);
                let db = (b.x as f32 + 0.5 - ux).powi(2) + (b.y as f32 + 0.5 - uy).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|cs| (cs.x, cs.y));
        if let Some((hx, hy)) = target {
            let quiet = world.events.len();
            world.enter_home(uid, hx, hy);
            world.events.truncate(quiet);
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.home_timer = u16::MAX;
            }
        }
    }
}

/// The town a world's part of (its own, for one of the places on the map round it).
fn town_of(world_id: &str) -> &str {
    world_id.rsplit_once("__").map_or(world_id, |w| w.0)
}

/// Builds the world for `world_id` and makes it the one on screen.
fn switch_world(sandbox: &mut SandboxRes, chat: &mut ChatRes, town: &mut LocalTown, world_id: &str) {
    let seed = seed_for(world_id);
    let mut world = World::generate_for_world_id(world_id, seed);
    let mut sched = AgentScheduler::new();
    sched.open_country = travel::open_country(Spot::from_world_id(world_id));
    seed_residents(&mut world, &mut sched);
    keep_everyone_inside(&mut world, &sched);
    let house_of = if !town.house_of.is_empty() && town.house_of == town_of(world_id) {
        world.auction = std::mem::take(&mut sandbox.world.auction);
        world.storage = std::mem::take(&mut sandbox.world.storage);
        world.land.take_from(&sandbox.world.land);
        land::step(&mut world, (wb_local_now_ms() / 1000.0) as i64);
        std::mem::take(&mut town.house_of)
    } else {
        String::new()
    };
    sandbox.world = world;
    sandbox.mark_terrain_dirty();
    sandbox.selected_unit = None;
    sandbox.selected_dragon = None;
    sandbox.selected_kingdom = None;
    sandbox.selected_tile = None;
    sandbox.selected_home = None;
    sandbox.pending_camera_focus = true;
    chat.log.clear();
    chat.active_bubble = None;
    *town = LocalTown {
        world_id: world_id.to_string(),
        sched,
        talk: TownTalk::new(seed),
        house_of,
        ..Default::default()
    };
}

fn spawn_player(world: &mut World, town: &mut LocalTown, id: &str, name: &str, race: &str, bio: &str, n: usize) {
    if town.players.contains_key(id) {
        return;
    }
    // The same spot the server would pick: round the square, one after another.
    let angle = n as f32 * 2.399;
    let (cx, cy) = (WORLD_W as f32 / 2.0, WORLD_H as f32 / 2.0 + 1.0);
    let home = ((cx + 7.0 * angle.cos()).round().max(1.0) as usize, (cy + 5.0 * angle.sin()).round().max(1.0) as usize);
    let made = town
        .sched
        .register_character(
            world,
            id.to_string(),
            format!("player-{}", id),
            name.to_string(),
            parse_race(race),
            bio.to_string(),
            Some(home),
            vec![],
        )
        .map(|a| a.unit_id);
    if let Ok(unit_id) = made {
        town.players.insert(id.to_string(), unit_id);
        keep_everyone_inside(world, &town.sched);
        // (From here on they go where they decide to and nowhere else.)
        if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
            u.own_mind = true;
        }
    }
}

/// Where a character is as they turn up on screen: where they've been teleported to (`put`), just in
/// from the place they've come `from`, or where they were when the page last looked (`pos`).
fn stand_where_they_were(world: &mut World, town: &mut LocalTown, cmd: &Value) {
    let here = Spot::from_world_id(&town.world_id);
    let id = cmd.get("id").and_then(Value::as_str).unwrap_or("");
    let word = |k: &str| cmd.get(k).and_then(Value::as_str);
    let pos = cmd.get("pos").filter(|p| p.get("world").and_then(Value::as_str) == Some(town.world_id.as_str()));
    let two = |k: &str| {
        let v = pos?.get(k)?.as_array()?;
        let n = |i: usize| v.get(i).and_then(Value::as_f64).map(|n| n.max(0.0) as usize);
        n(0).zip(n(1)).filter(|&(x, y)| x < WORLD_W && y < WORLD_H)
    };
    let at = if let Some(goal) = word("put") {
        goal_tile(world, &town.sched, id, here, &Goal::from_word(goal))
    } else if let Some(from) = word("from") {
        travel::way_in(slugged(from), here).map(|w| w.1)
    } else {
        two("inside").or_else(|| two("at"))
    };
    if let Some(at) = at.or_else(|| travel::open_country(here).then(|| travel::middle(here))) {
        town.sched.put_down(world, id, at);
    }
}

/// Gives a character back what they'd bought at the gun shop before the page was reloaded, held
/// and worn as it was (`shop` is the `shop_view::view` the page kept).
fn armed_as_before(world: &mut World, unit_id: u32, shop: &Value) {
    use worldbox_core::village::gun_shop;
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return };
    for o in shop.get("owned").and_then(Value::as_array).into_iter().flatten() {
        let name = o.get("name").and_then(Value::as_str).unwrap_or("");
        let Some(i) = gun_shop::STOCK.iter().position(|g| g.name == name) else { continue };
        let Ok(id) = gun_shop::pack(world, ui, i) else { continue };
        if o.get("on").and_then(Value::as_bool) == Some(true) && !gun_shop::wear(&mut world.units[ui], id) {
            world.units[ui].held_item_id = Some(id);
        }
    }
}

/// Gives a character back their cars (`cars` is the `car_view::view` the page kept), and has them in
/// the one they were driving.
fn drives_as_before(world: &mut World, unit_id: u32, cars: &Value) {
    let lot = car_lot::shop_at(world).is_some();
    let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) else { return };
    let which = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|n| car_lot::STOCK.iter().position(|r| r.name == n));
    for i in cars.get("owned").and_then(Value::as_array).into_iter().flatten().filter_map(|c| which(c.get("name"))) {
        u.cars |= 1 << i;
    }
    // (Back in town and indoors, it's back at the dealership.)
    if let Some(i) = which(cars.get("driving")).filter(|_| !(lot && u.inside_home.is_some())) {
        u.driving = i as u8 + 1;
    }
}

/// Gives a character back their pets (`kept` is the `pet_view::view` the page kept), and has the one
/// that was out with them out with them.
fn walks_as_before(world: &mut World, unit_id: u32, kept: &Value) {
    use worldbox_core::village::pets::{Pet, MOST, NAME_LEN, STOCK};
    let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) else { return };
    (u.pets, u.pet_out) = (Vec::new(), 0);
    for o in kept.get("owned").and_then(Value::as_array).into_iter().flatten().take(MOST) {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        let Some(breed) = STOCK.iter().position(|b| b.name == s("breed")) else { continue };
        let name: String = s("name").chars().take(NAME_LEN).collect();
        u.pets.push(Pet { breed: breed as u8, name: if name.is_empty() { "Pal".to_string() } else { name } });
        if o.get("out").and_then(Value::as_bool) == Some(true) {
            u.pet_out = u.pets.len() as u8;
        }
    }
}

/// Gives a character back the drink in them and in their pack from before the page was reloaded
/// (`bar` is the `bar_view::view` the page kept).
fn drunk_as_before(world: &mut World, unit_id: u32, bar: &Value) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return };
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
    let u = &mut world.units[ui];
    u.drinks = n(bar, "drinks").clamp(0, 9) as u8;
    u.drink_at = n(bar, "drink_at");
    u.out_until = n(bar, "out_until");
    u.last_drink = n(bar, "last_drink").clamp(0, 255) as u8;
    for c in bar.get("carrying").and_then(Value::as_array).into_iter().flatten() {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("");
        if let Some(i) = worldbox_core::village::bar::find_drink(name) {
            let _ = worldbox_core::village::bar::pack(world, ui, i, n(c, "qty").clamp(1, 64) as u16);
        }
    }
}

/// Gives a character back the groceries they had (`food` is the `grocer_view::view` the page kept).
fn stocked_as_before(world: &mut World, unit_id: u32, food: &Value) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return };
    for c in food.get("carrying").and_then(Value::as_array).into_iter().flatten() {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("");
        if let Some(i) = grocer::stock_of(name) {
            let _ = grocer::pack(world, ui, i, c.get("qty").and_then(Value::as_i64).unwrap_or(1).clamp(1, 64) as u16);
        }
    }
}

/// Whatever else they're carrying that didn't come from one of the shops (won at auction, say), for
/// the page to keep.
fn things_of(u: &Unit) -> Value {
    use worldbox_core::village::{bar, gun_shop};
    let shops = |it: &CustomItem| gun_shop::stock_of(it).is_some() || grocer::stock_of(&it.name).is_some() || bar::MENU.iter().any(|d| d.name.eq_ignore_ascii_case(&it.name));
    json!(u
        .custom_items
        .iter()
        .filter(|it| !shops(it))
        .map(|it| json!({ "name": it.name, "category": it.category, "description": it.description, "qty": it.qty, "art": it.art, "hold": it.hold_style, "rarity": it.rarity.as_str() }))
        .collect::<Vec<_>>())
}

/// And back again.
fn owns_as_before(world: &mut World, unit_id: u32, things: &Value) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else { return };
    for v in things.as_array().into_iter().flatten() {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        if s("name").is_empty() || worldbox_core::validate_creation_art(&s("art"), false).is_err() {
            continue;
        }
        let name = s("name");
        let category = s("category");
        let hold_style = s("hold");
        let rarity = ItemRarity::from_str_loose(&s("rarity")).unwrap_or(ItemRarity::Common);
        let abilities = worldbox_core::combat::assign_weapon_abilities(&name, &category, &hold_style, rarity, 0);
        let item = CustomItem {
            id: 0,
            name,
            category,
            description: s("description"),
            qty: v.get("qty").and_then(Value::as_i64).unwrap_or(1).clamp(1, 64) as u16,
            art: s("art"),
            hold_style,
            anim_frames: Vec::new(),
            anim_fps: 0,
            anim_motion: "none".to_string(),
            rarity,
            abilities,
        };
        auction::receive(world, ui, item);
    }
}

/// What the page is told of something done, with how they stand now. The page keeps the coins, and
/// the account (`books`) and how they are with the casinos with the character.
fn done_at_the_till(world: &World, uid: u32, who: &str, till: &Till, had: i64, text: String, now: i64) -> Value {
    let u = world.units.iter().find(|u| u.id == uid);
    json!({
        "text": text,
        "cost": had - till.gold,
        "gems": till.gems,
        "bar": u.map(|u| bar_view::view(world, u, now)),
        "shop": u.map(|u| shop_view::view(world, u)),
        "bank": u.map(|u| bank_view::view(world, u, &till.account, now)),
        "books": bank_view::save(&till.account),
        "casino": u.map(|u| casino_view::view(world, u, &till.table)),
        "tables": casino_view::save(&till.table),
        "cars": u.map(|u| car_view::view(world, u)),
        "sitting": u.and_then(|u| seats::sitting(world, u)),
        "grocer": u.map(|u| grocer_view::view(world, u)),
        "auction": u.map(|u| auction_view::view(world, u, who, now)),
        "land": u.map(|u| land_view::view(world, u, who, now)),
        "home": u.map(|u| home_view::view(world, u, who, &till.home, now)),
        "storage": u.map(|u| storage_view::view(world, u, who, now)),
        "pets": u.map(|u| pet_view::view(world, u)),
        "journal": u.map(journal_view::view),
        "kept": home_view::save(&till.home),
        "told": quest_view::save(&till.story),
        "look": u.map(|u| look_view::save(&till.look, &u.name)),
        "things": u.map(things_of),
        "house": worldbox_core::b64_encode(&world.auction_bytes()),
    })
}

/// What the Auction House owes somebody handed over, and the rent that's due on their locker taken,
/// if they're in this world (`uid`) or not. What the page is told of it.
fn settled(world: &mut World, uid: Option<u32>, who: &str, mut till: Till, now: i64) -> Value {
    let had = till.gold;
    let paid = auction::settle(world, who, uid);
    till.gold += paid.coins;
    till.gems += paid.gems;
    let (rent, told) = storage::settle(world, who, till.gold, &mut till.account, now);
    till.gold -= rent;
    let mut out = done_at_the_till(world, uid.unwrap_or(u32::MAX), who, &till, had, String::new(), now);
    out["settled"] = json!(true);
    let from = |shop: &str, notes: Vec<String>| notes.into_iter().map(|n| json!({ "from": shop, "text": n })).collect::<Vec<_>>();
    out["notes"] = json!([from("the Auction House", paid.notes), from(storage::SHOP, told)].concat());
    out
}

/// Another world as it'd be if it were the one on screen, for looking into what's done there without
/// going: they're all built the same way each time, so one's as good as another.
fn world_like(world_id: &str) -> World {
    thread_local! {
        static BUILT: std::cell::RefCell<HashMap<String, String>> = std::cell::RefCell::new(HashMap::new());
    }
    let kept = BUILT.with(|b| b.borrow().get(world_id).cloned());
    if let Some(Ok((world, _))) = kept.map(|k| World::from_snapshot_b64_with_speed(&k)) {
        return world;
    }
    let mut world = World::generate_for_world_id(world_id, seed_for(world_id));
    let mut sched = AgentScheduler::new();
    seed_residents(&mut world, &mut sched);
    keep_everyone_inside(&mut world, &sched);
    BUILT.with(|b| b.borrow_mut().insert(world_id.to_string(), world.to_snapshot_b64_with_speed(1)));
    world
}

/// The names of the buildings in town, wherever it is that's on screen.
fn town_places(world_id: &str, world: &World) -> Vec<String> {
    let names = |w: &World| w.custom_structures.iter().map(|c| c.name.clone()).collect();
    match world_id.rsplit_once("__") {
        Some((id, _)) => names(&world_like(id)),
        None => names(world),
    }
}

/// The tile somebody's going to in this world (the server's `WorldRuntime::goal_tile`).
fn goal_tile(world: &World, sched: &AgentScheduler, id: &str, here: Spot, goal: &Goal) -> Option<(usize, usize)> {
    match goal {
        Goal::All => Some(travel::middle(here)),
        Goal::At(x, y) => Some((*x, *y)),
        Goal::In(b) => world.custom_structures.iter().find(|c| c.name.eq_ignore_ascii_case(b)).map(|c| (c.x, c.y)),
        Goal::Home => {
            let home = sched.characters.get(id)?.home;
            let far = |c: &worldbox_core::CustomStructure| (c.x as i32 - home.0 as i32).pow(2) + (c.y as i32 - home.1 as i32).pow(2);
            world.custom_structures.iter().filter(|c| world.interior_plane(c.x, c.y).is_some()).min_by_key(|c| far(c)).map(|c| (c.x, c.y))
        }
    }
}

fn gap(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

fn on(u: &Unit) -> (usize, usize) {
    (u.x.max(0.0) as usize, u.y.max(0.0) as usize)
}

/// Out of whatever car they're in, which goes back where it's kept. What it was, and where it is.
fn out_of_car(world: &mut World, uid: u32) -> Option<(&'static str, String)> {
    car_lot::put_away(world, uid).map(|(i, at)| (car_lot::STOCK[i].name, at))
}

/// What the page's request is to have done at one of the shops, the bank or the tables, or on a seat.
fn errand_of(cmd: &Value) -> Result<Errand, String> {
    let s = |k: &str| cmd.get(k).and_then(Value::as_str).unwrap_or("");
    let amount = cmd.get("amount").unwrap_or(&Value::Null);
    Ok(match s("op") {
        "drink" => Errand::Bar(bar_view::Ask::one(s("do"), s("drink"))?),
        "gear" => Errand::Shop(shop_view::Ask::one(s("do"), s("item"))?),
        "grocer" => Errand::Grocer(grocer_view::Ask::with(s("do"), s("item"), cmd.get("qty").and_then(Value::as_u64).unwrap_or(1).min(64) as u16, s("on"), s("notes"))?),
        "auction" => Errand::Auction(auction_view::Ask::from(s("do"), cmd)?),
        "land" => Errand::Land(land_view::Ask::from(s("do"), cmd)?),
        "home" => Errand::Home(home_view::Ask::from(s("do"), cmd)?),
        "storage" => Errand::Storage(storage_view::Ask::from(s("do"), cmd)?),
        // (Whatever part of the map they're in is where it's asked for: `Player::quest` sees to that.)
        "quest" => Errand::Quest(quest_view::Ask::one(s("do"), s("with"))?, Spot::TOWN),
        "pets" => Errand::Pet(pet_view::Ask::one(s("do"), s("item"), s("called"))?),
        "bank" => Errand::Bank(bank_view::Ask::one(s("do"), amount)?),
        "casino" => Errand::Casino(casino_view::Ask::one(s("do"), s("game"), s("on"), amount, cmd.get("in_gems").and_then(Value::as_bool).unwrap_or(false))?),
        "car" => Errand::Car(car_view::Ask::one(s("do"), s("item"), s("to"))?),
        "sit" => Errand::Sit(s("seat").to_string()),
        _ => Errand::Said(s("text").to_string()),
    })
}

/// The page's request to drive somewhere, for making again once they've got to the car.
fn drive_cmd(car: &str, go: &Go) -> Value {
    let to = match go {
        Go::Outside => String::new(),
        Go::Home => "home".to_string(),
        Go::InTown(b) | Go::House(_, b) => b.clone(),
        Go::To(spot, mark) => match mark {
            Mark::Inside(b) => b.to_string(),
            Mark::At(..) => Some(travel::called(*spot, *mark)).filter(|c| !c.is_empty()).unwrap_or_else(|| spot.name().to_string()),
            Mark::All => spot.name().to_string(),
        },
        Go::Way(edge) => edge.word().to_string(),
        Go::Explore | Go::Stop => String::new(),
    };
    json!({ "op": "car", "do": "drive", "item": car, "to": to })
}

/// Somebody the page has asked something of, and what they have to spend. This does for them what
/// the server's `journeys.rs` does: nobody's ever put anywhere, so whatever's done somewhere else
/// they go to first, and the page makes the request again (`arrived`) once they're there.
struct Player<'a> {
    world: &'a mut World,
    sched: &'a mut AgentScheduler,
    trips: &'a mut HashMap<String, Trip>,
    world_id: &'a str,
    id: String,
    name: String,
    uid: u32,
    till: Till,
    seed: u64,
    now: i64,
    /// They've gone somewhere to do this, and they're there.
    arrived: bool,
}

/// What came of it, and whether they're off somewhere.
type Done = Result<(String, bool), String>;

impl Player<'_> {
    fn here(&self) -> Spot {
        Spot::from_world_id(self.world_id)
    }

    /// Them, if they're up to going anywhere.
    fn unit(&self) -> Result<Unit, String> {
        let u = self.world.units.iter().find(|u| u.id == self.uid).cloned().ok_or_else(|| format!("{} isn't in the world right now.", self.name))?;
        bar::cant_move(&u, self.now).map_or(Ok(u), Err)
    }

    fn where_to(&self) -> String {
        let round: Vec<String> = self.world.custom_structures.iter().map(|c| c.name.clone()).collect();
        travel_view::where_to(&self.name, self.here(), &round)
    }

    fn places(&self) -> Vec<String> {
        town_places(self.world_id, self.world)
    }

    fn go(&mut self, go: &Go) -> Done {
        let unit = self.unit()?;
        let name = self.name.clone();
        let text = match go {
            // (Nobody picks for them.)
            Go::Explore => return Err(self.where_to()),
            Go::Stop => {
                let was = self.trips.remove(&self.id).is_some();
                if !self.sched.stop(self.world, &self.id) && !was {
                    return Err(format!("{name} isn't going anywhere."));
                }
                format!("{name} stopped.")
            }
            Go::Outside => {
                let (x, y) = unit.inside_home.ok_or_else(|| format!("{name} is outside already."))?;
                self.trips.remove(&self.id);
                self.sched.walk(self.world, &self.id, (x, y + 3));
                format!("{name} went outside.")
            }
            go => {
                let (to, goal) = Goal::meant(self.here(), go)?;
                return self.set_off(to, goal, None);
            }
        };
        Ok((text, true))
    }

    /// Walks to what's been clicked on (the server's `step_to`).
    fn step(&mut self, step: Step) -> Done {
        let unit = self.unit()?;
        let to = match step {
            Step::Out => return self.go(&Go::Outside),
            Step::Across(x, y) => {
                self.trips.remove(&self.id);
                return indoors::walk_to_spot(self.world, self.uid, (x, y), self.now).map(|_| (String::new(), true));
            }
            Step::In(x, y) => match Step::building(self.world, (x, y)) {
                Some(b) => return self.set_off(self.here(), Goal::In(b), None),
                None => (x, y),
            },
            Step::To(x, y) => (x, y),
        };
        self.trips.remove(&self.id);
        // (Nobody takes the wheel after a few drinks.)
        if unit.drinks >= bar::TIPSY {
            out_of_car(self.world, self.uid);
        }
        let gets_there = self.sched.walk(self.world, &self.id, to);
        Ok((Step::off(&self.name, gets_there), true))
    }

    /// Off to a house of theirs, or land, or somebody's house by its name (the server's `land_meant`).
    fn visit(&mut self, text: &str) -> Done {
        let (p, house) = land_view::find(self.world, &auction::tag(&self.id), text, self.now)?;
        self.set_off(p.spot, house.map_or(Goal::At(p.x, p.y + 2), Goal::In), None)
    }

    /// Something at home, or in the house they're in (the server's `home_act`).
    fn home(&mut self, ask: &home_view::Ask, cmd: &Value) -> Done {
        self.unit()?;
        let ask = ask.clone().at(self.world, self.uid, &auction::tag(&self.id), self.now)?;
        // (As it was asked for, if that wasn't on the board, for asking again when they've got there.)
        let mut again = cmd.clone();
        if cmd.get("op") != Some(&json!("home")) {
            again = json!({ "op": "home", "do": ask.what, "item": ask.item, "food": ask.food, "place": ask.place, "gems": ask.gems });
            match ask.what.as_str() {
                "store" | "fetch" if ask.qty > 0 => again["qty"] = json!(ask.qty),
                _ => again["amount"] = json!(ask.amount),
            }
        }
        if let Some(lot) = ask.lot {
            again["house"] = json!(format!("#{lot}"));
        }
        self.see_to(&Errand::Home(ask), &again)
    }

    /// The next of the main quest, or a word with somebody about it (the server's `quest_act`).
    fn quest(&mut self, ask: &quest_view::Ask, cmd: &Value) -> Done {
        let unit = self.unit()?;
        let here = self.here();
        if !quest::offered(self.world, here) {
            return Err("There's no such quest in this world.".to_string());
        }
        // (As it was asked for, if that was typed, for asking again when they've got there.)
        let asking = |ask: &quest_view::Ask| {
            let mut again = cmd.clone();
            (again["op"], again["do"], again["with"]) = (json!("quest"), json!(ask.what), json!(ask.with));
            again.as_object_mut().map(|o| o.remove("text"));
            again
        };
        match ask.way(self.world, &unit, here, &self.till.story)? {
            Some((place, then)) if !self.arrived => {
                let goal = match place {
                    Place::With(_, shop) => Goal::In(shop.to_string()),
                    Place::Stones(_) => place.tile().map_or(Goal::All, |(x, y)| Goal::At(x, y)),
                };
                let errand = Errand::Quest(then.clone(), place.spot());
                self.set_off(place.spot(), goal, Some((&errand, &asking(&then))))
            }
            _ => self.see_to(&Errand::Quest(ask.clone(), here), &asking(ask)),
        }
    }

    /// Does it here and now if it's done here, and otherwise has them go where it is.
    fn see_to(&mut self, errand: &Errand, cmd: &Value) -> Done {
        match errand {
            Errand::Sit(want) => {
                self.unit()?;
                return self.sched.sit(self.world, &self.id, want, None, self.now).map(|t| (t, false));
            }
            Errand::Casino(casino_view::Ask::Home) => {
                if self.here().is_town() {
                    return Err(format!("{} is in town already.", self.name));
                }
                return self.go(&Go::Home);
            }
            Errand::Casino(ask) => {
                let purse = worldbox_core::village::casino::Purse { coins: self.till.gold, gems: self.till.gems };
                ask.check(&self.name, &self.till.table, &purse)?;
            }
            _ => {}
        }
        let here = self.here();
        let away = errand.spot().filter(|s| *s != here);
        let who = auction::tag(&self.id);
        // (From somewhere else on the map it's looked into first, as on the server.)
        let said = match away {
            Some(spot) => {
                let unit = self.unit()?;
                let mut there = world_like(&world_at(self.world_id, spot));
                if spot.is_town() || matches!(errand, Errand::Home(_)) {
                    let _ = there.set_auction_bytes(&self.world.auction_bytes());
                    land::step(&mut there, self.now);
                }
                let (x, y) = travel::middle(spot);
                let uid = there.bring_in(unit, x, y).ok_or("There's no room for anybody else there.")?;
                if let Some(u) = there.units.iter_mut().find(|u| u.id == uid) {
                    u.own_mind = true;
                }
                let mut till = Till { gold: self.till.gold, gems: self.till.gems, account: self.till.account.clone(), table: self.till.table.clone(), home: self.till.home.clone(), story: self.till.story.clone(), look: self.till.look.clone() };
                match errand.act(&mut there, uid, &who, &mut till, self.seed, self.now) {
                    Ok((_, text)) => text,
                    Err(why) if why.is_empty() => return Err(why),
                    Err(why) => why,
                }
            }
            None => match errand.act(self.world, self.uid, &who, &mut self.till, self.seed, self.now) {
                Ok((cost, text)) if travel::wanted_at(&text).is_none() => {
                    self.till.gold -= cost;
                    return Ok((text, false));
                }
                Ok((_, text)) | Err(text) => text,
            },
        };
        match travel::wanted_at(&said).map(str::to_string) {
            Some(shop) if self.arrived => Err(format!("{} couldn't get into {}.", self.name, travel::the(&shop))),
            Some(shop) => self.set_off(errand.spot().unwrap_or(here), Goal::In(shop), Some((errand, cmd))),
            None if away.is_some() => Ok((said, false)),
            None => Err(said),
        }
    }

    /// Starts them off for somewhere, to do something there if there's something to do.
    fn set_off(&mut self, to: Spot, goal: Goal, errand: Option<(&Errand, &Value)>) -> Done {
        let unit = self.unit()?;
        let (name, here) = (self.name.clone(), self.here());
        let end = if here == to {
            Some(goal_tile(self.world, self.sched, &self.id, here, &goal).ok_or_else(|| format!("There's no {} here.", if let Goal::In(b) = &goal { b } else { "such place" }))?)
        } else {
            None
        };
        let what = match &goal {
            Goal::Home if here == to => self.world.custom_structures.iter().find(|c| Some((c.x, c.y)) == end).map_or(String::new(), |c| travel::the(&c.name)),
            goal => goal.called(to),
        };
        if let Some(why) = self.locked_out(&goal) {
            return Err(why);
        }
        let there = match (&goal, end) {
            (Goal::In(_) | Goal::Home, Some(door)) => unit.inside_home == Some(door),
            (Goal::All, Some(_)) => errand.is_none(),
            _ => false,
        };
        if there {
            self.trips.remove(&self.id);
            return Err(match &goal {
                Goal::In(_) => format!("{name} is in {what} already."),
                Goal::Home => format!("{name} is home already."),
                _ => format!("{name} is in {} already.", travel_view::name(to)),
            });
        }
        // (What's asked for again is just what was asked, not what they had to spend then.)
        let again = errand.map(|(_, cmd)| {
            let mut again = cmd.clone();
            if let Some(o) = again.as_object_mut() {
                for k in ["ask", "id", "name", "gold", "gems", "bank", "casino", "kept", "told", "seed", "arrived"] {
                    o.remove(k);
                }
            }
            again
        });
        let drives = |v: &Value| v.get("op") == Some(&json!("car")) && v.get("do") == Some(&json!("drive"));
        if let (Some(more), Some(trip)) = (&again, self.trips.get_mut(&self.id).filter(|t| t.to == to && t.goal == goal && !t.errands.is_empty())) {
            if more.get("op") == Some(&json!("quest")) && trip.errands.contains(more) {
                return Err(format!("{name} is on the way there already."));
            }
            if trip.errands.len() >= MOST {
                return Err(format!("{name} has enough to see to at {what} already."));
            }
            // (Driving off comes last, or the rest wouldn't be done.)
            match trip.errands.last().filter(|e| drives(e)) {
                Some(_) if drives(more) => *trip.errands.last_mut().unwrap() = more.clone(),
                Some(_) => trip.errands.insert(trip.errands.len() - 1, more.clone()),
                None => trip.errands.push(more.clone()),
            }
            let bound = goal.bound_for(to);
            return Ok((format!("{name} is on the way to {bound} already, and will do that too."), true));
        }
        // (Nobody takes the wheel after a few drinks.)
        let left = if unit.drinks >= bar::TIPSY { out_of_car(self.world, self.uid) } else { None };
        let car = car_lot::driving(&unit).filter(|_| left.is_none()).map(|i| car_lot::STOCK[i].name);
        let trip = Trip { to, goal, errands: again.into_iter().collect(), tries: 0 };
        if !next_leg(self.world, self.sched, &self.id, here, &trip) {
            self.trips.remove(&self.id);
            self.sched.stop(self.world, &self.id);
            return Err(format!("{name} couldn't find a way there."));
        }
        let mut text = travel::setting_out(&name, here, to, &what, car, travel::how_long(here, on(&unit), to, end));
        text += errand.map_or("", |e| e.0.note());
        self.trips.insert(self.id.clone(), trip);
        Ok((left.map_or(text.clone(), |(c, at)| format!("{name} has had too much to drink to drive, so the {c} is back {at}. {text}")), true))
    }

    /// Why they can't go somewhere, if it's a house that's locked to them.
    fn locked_out(&self, goal: &Goal) -> Option<String> {
        let Goal::In(house) = goal else { return None };
        land::locked_out(self.world, &auction::tag(&self.id), house)
    }

    /// The server's `WorldManager::car_act`, for putting one in the garage of a house of theirs.
    fn garage(&mut self, ask: &car_view::Ask) -> Done {
        let unit = self.unit()?;
        let (which, spot, house) = car_lot::to_garage(self.world, &unit, &auction::tag(&self.id), &ask.item, &ask.to, self.now)?;
        let door = goal_tile(self.world, self.sched, &self.id, self.here(), &Goal::In(house.clone()));
        if self.here() == spot && car_lot::driving(&unit) == Some(which) && unit.inside_home.is_some() && unit.inside_home == door {
            return car_view::act(self.world, self.uid, ask, 0, self.now).map(|(_, t)| (t, false));
        }
        self.drive(&car_view::Ask { what: "drive".to_string(), item: car_lot::STOCK[which].name.to_string(), to: house })
    }

    /// The server's `WorldManager::drive`.
    fn drive(&mut self, ask: &car_view::Ask) -> Done {
        let unit = self.unit()?;
        let here = self.here();
        let which = car_lot::could_drive(self.world, &unit, &ask.item)?;
        let out = car_lot::driving(&unit) == Some(which);
        let home = land_view::house_meant(self.world, &auction::tag(&self.id), &ask.to, self.now);
        let go = match ask.to.trim() {
            _ if home.is_some() => home.unwrap_or(Go::Home),
            // (Out of the dealership and no further: where to is for them to say.)
            "" if !out => Go::Outside,
            "" => return Err(self.where_to()),
            to => travel_view::place(to, here, &self.places())?,
        };
        let go = match go {
            // (The north of where they are now, not of where the car is.)
            Go::Way(edge) => match travel_view::way(here, edge)? {
                Spot::TOWN => Go::Home,
                spot => Go::To(spot, Mark::All),
            },
            Go::Explore => return Err(self.where_to()),
            other => other,
        };
        if out || go == Go::Stop {
            return self.go(&go);
        }
        let car = car_lot::STOCK[which].name;
        let (spot, place) = car_lot::kept_at(self.world, &unit, which);
        if here == spot {
            match car_lot::take_out(self.world, self.uid, car, self.now) {
                Ok(_) => {
                    let done = self.go(&go);
                    if done.is_err() {
                        // (Not left sitting in it in the showroom, or the garage.)
                        out_of_car(self.world, self.uid);
                    }
                    let (text, trip) = done?;
                    return Ok(if go == Go::Outside { (format!("{} has the {car} out in front of {}. {}", self.name, if place == car_lot::SHOP { travel::the(&place) } else { place.clone() }, self.where_to()), trip) } else { (text, trip) });
                }
                Err(why) if travel::wanted_at(&why).is_none() => return Err(why),
                Err(_) if self.arrived => return Err(format!("{} couldn't get into {}.", self.name, travel::the(&place))),
                Err(_) => {}
            }
        }
        let (errand, cmd) = (Errand::Drive(which, go.clone()), drive_cmd(car, &go));
        self.set_off(spot, Goal::In(place), Some((&errand, &cmd)))
    }

    /// The server's `WorldManager::sit`.
    fn sit(&mut self, want: &str, to: &str) -> Done {
        self.unit()?;
        let called = bar::plain(to);
        let called = called.strip_prefix("the ").unwrap_or(&called).to_string();
        let named = self.world.custom_structures.iter().filter(|_| !called.is_empty()).find(|c| format!(" {} ", bar::plain(&c.name)).contains(&format!(" {called} "))).map(|c| (c.x, c.y));
        if called.is_empty() || named.is_some() {
            let text = self.sched.sit(self.world, &self.id, want, named, self.now)?;
            let off = self.sched.walking(&self.id);
            if off {
                self.trips.remove(&self.id);
            }
            return Ok((text, off));
        }
        let go = travel_view::place(to, self.here(), &self.places())?;
        match Goal::meant(self.here(), &go) {
            Ok((spot, goal)) => {
                let cmd = json!({ "op": "sit", "seat": want });
                self.set_off(spot, goal, Some((&Errand::Sit(want.to_string()), &cmd)))
            }
            Err(_) => self.go(&go),
        }
    }

    /// Puts them straight down somewhere (only ever because the person playing them clicked it on the
    /// map). In another world, the page puts them there: where, and what's said.
    fn teleport(&mut self, go: &Go) -> Result<Value, String> {
        self.unit()?;
        let (to, goal) = Goal::meant(self.here(), go)?;
        if let Some(why) = self.locked_out(&goal) {
            return Err(why);
        }
        self.trips.remove(&self.id);
        let text = goal.teleported(&self.name, to);
        if to != self.here() {
            return Ok(json!({ "jump": to.slug().unwrap_or(""), "place": to.name(), "put": goal.word(), "text": text }));
        }
        let tile = goal_tile(self.world, self.sched, &self.id, to, &goal).ok_or("There's no such place there.")?;
        if !self.sched.put_down(self.world, &self.id, tile) {
            return Err(format!("There's no room for {} there.", self.name));
        }
        Ok(json!({ "text": text }))
    }
}

/// The world on the map of this one's town that's at a place (the server's sheet.rs `world_of`).
fn world_at(world_id: &str, spot: Spot) -> String {
    let town = town_of(world_id);
    spot.slug().map_or(town.to_string(), |slug| format!("{town}__{slug}"))
}

/// Sends somebody on the next stretch of a journey (the server's `WorldManager::leg`).
fn next_leg(world: &mut World, sched: &mut AgentScheduler, id: &str, here: Spot, trip: &Trip) -> bool {
    let to = if here == trip.to {
        goal_tile(world, sched, id, here, &trip.goal)
    } else {
        travel::route(here, trip.to).first().and_then(|next| travel::way_out(here, *next))
    };
    to.is_some_and(|to| sched.walk(world, id, to))
}

/// Looks to everybody's journeys (the server's `WorldManager::advance`): whoever's come to the way
/// out is the page's to take on into the next place, and whoever's there does what they came for.
fn keep_going(world: &mut World, town: &mut LocalTown, now: i64) {
    let here = Spot::from_world_id(&town.world_id);
    // Whoever's run out of health out here is taken to town, where the hospital is; and whoever's come
    // round there is told so.
    for (id, uid) in &town.players {
        if worldbox_core::village::health::out_on_the_map(world) && !town.crossing.contains_key(id) && world.units.iter().any(|u| u.id == *uid && u.is_down()) {
            town.trips.remove(id);
            town.crossing.insert(id.clone(), Spot::TOWN);
            town.publish_in = 0.0;
        }
    }
    for (id, text) in town.sched.came_round() {
        town.trips.remove(&id);
        town.came.insert(id, json!({ "at": wb_local_now_ms(), "text": text, "errands": [], "look": true }));
        town.publish_in = 0.0;
    }
    let going: Vec<String> = town.trips.keys().filter(|id| !town.sched.walking(id) && !town.crossing.contains_key(*id)).cloned().collect();
    for id in going {
        let (Some(mut trip), Some(uid)) = (town.trips.get(&id).cloned(), town.players.get(&id).copied()) else { continue };
        let Some(unit) = world.units.iter().find(|u| u.id == uid).cloned() else { continue };
        // (Passed out on the way, they go on when they wake.)
        if bar::cant_move(&unit, now).is_some() {
            continue;
        }
        let there = if here == trip.to {
            match (&trip.goal, goal_tile(world, &town.sched, &id, here, &trip.goal)) {
                (Goal::In(_) | Goal::Home, Some(door)) => unit.inside_home == Some(door),
                (_, Some(end)) => gap(on(&unit), end) <= 8,
                _ => false,
            }
        } else {
            let next = travel::route(here, trip.to).first().copied();
            if let Some(next) = next.filter(|n| travel::way_out(here, *n).is_some_and(|out| unit.inside_home.is_none() && gap(on(&unit), out) <= 8)) {
                town.crossing.insert(id, next);
                town.publish_in = 0.0;
                continue;
            }
            false
        };
        let mut errands = Vec::new();
        let text = if there {
            errands = std::mem::take(&mut trip.errands);
            let car = car_lot::driving(&unit).map(|i| car_lot::STOCK[i].name);
            match &trip.goal {
                _ if !errands.is_empty() => String::new(),
                Goal::Home => format!("{} got home.", unit.name),
                goal => travel::arrived(&unit.name, trip.to, &goal.called(trip.to), car) + land::about_the_car(world, &unit),
            }
        } else {
            trip.tries += 1;
            if trip.tries <= TRIES && next_leg(world, &mut town.sched, &id, here, &trip) {
                town.trips.insert(id, trip);
                continue;
            }
            let locked = if let Goal::In(house) = &trip.goal { land::locked_out(world, &unit.who, house) } else { None };
            locked.unwrap_or_else(|| format!("{} couldn't get any further.", unit.name))
        };
        town.trips.remove(&id);
        town.came.insert(id, json!({ "at": wb_local_now_ms(), "text": text, "errands": errands }));
        town.publish_in = 0.0;
    }
}

fn slugged(slug: &str) -> Spot {
    Spot::from_slug(slug).unwrap_or(Spot::TOWN)
}

pub(crate) fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", worldbox_core::b64_encode(png))
}

/// What they have to spend, and their accounts, as the page keeps them.
fn till_of(cmd: &Value) -> Till {
    let n = |k: &str| cmd.get(k).and_then(Value::as_i64).unwrap_or(0);
    Till { gold: n("gold"), gems: n("gems"), account: bank_view::load(cmd.get("bank").unwrap_or(&Value::Null)), table: casino_view::load(cmd.get("casino").unwrap_or(&Value::Null)), home: home_view::load(cmd.get("kept").unwrap_or(&Value::Null)), story: quest_view::load(cmd.get("told").unwrap_or(&Value::Null)), look: look_view::load(cmd.get("look").unwrap_or(&Value::Null), cmd.get("name").and_then(Value::as_str).unwrap_or("")) }
}

/// Does what's asked of a character, and says what came of it.
fn asked(world: &mut World, town: &mut LocalTown, uid: u32, cmd: &Value) -> Value {
    let s = |k: &str| cmd.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let now = (wb_local_now_ms() / 1000.0) as i64;
    let till = till_of(cmd);
    let had = till.gold;
    let LocalTown { sched, trips, world_id, .. } = &mut *town;
    let world_id: &str = world_id;
    let mut them = Player {
        world,
        sched,
        trips,
        world_id,
        id: s("id"),
        name: s("name"),
        uid,
        till,
        seed: cmd.get("seed").and_then(Value::as_u64).unwrap_or(1),
        now,
        arrived: cmd.get("arrived").and_then(Value::as_bool).unwrap_or(false),
    };
    let mut also = json!({});
    let done: Done = match s("op").as_str() {
        "talk" => {
            let (done, more) = heard(&mut them, &s("text"), cmd);
            also = more;
            // (Whatever's gone wrong is said, and nothing at all is said about what isn't the game's.)
            match done {
                None => return also,
                Some(done) => done.or_else(|why| Ok((why, false))),
            }
        }
        "go" => {
            let places = them.places();
            travel_view::place(&s("to"), them.here(), &places).and_then(|to| {
                if cmd.get("teleport").and_then(Value::as_bool) != Some(true) {
                    return them.go(&to);
                }
                also = them.teleport(&to)?;
                also["teleported"] = json!(true);
                Ok((also["text"].as_str().unwrap_or_default().to_string(), true))
            })
        }
        "step" => {
            let n = |k: &str| cmd.get(k).and_then(Value::as_f64).unwrap_or(-1.0);
            // (Clicked just as they went off somewhere else: it isn't there any more.)
            if s("world") == them.world_id { Step::from_click(&s("do"), n("x"), n("y")).and_then(|step| them.step(step)) } else { Err(String::new()) }
        }
        "sit" if !them.arrived => them.sit(&s("seat"), &s("to")),
        _ => errand_of(cmd).and_then(|errand| match &errand {
            Errand::Car(ask) if ask.what == "drive" => them.drive(ask),
            Errand::Car(ask) if ask.at_home() => them.garage(ask),
            Errand::Land(ask) if ask.what == "visit" => them.visit(&ask.lot),
            Errand::Home(ask) => them.home(ask, cmd),
            Errand::Quest(ask, _) => them.quest(ask, cmd),
            errand => them.see_to(errand, cmd),
        }),
    };
    let mut out = match done {
        Ok((text, trip)) => {
            let mut out = done_at_the_till(them.world, uid, &auction::tag(&them.id), &them.till, had, text, now);
            out["trip"] = json!(trip);
            out
        }
        Err(why) => json!({ "error": why }),
    };
    for (k, v) in also.as_object().into_iter().flatten() {
        out[k] = v.clone();
    }
    let Player { id, till, .. } = them;
    town.accounts.insert(id.clone(), till.account);
    town.tables.insert(id.clone(), till.table);
    town.homes.insert(id.clone(), till.home);
    town.stories.insert(id, till.story);
    out
}

/// Handles natural-language combat phrases for standalone play (without exposing secret ability lists).
fn local_combat_talk(
    world: &mut World,
    uid: u32,
    txt: &str,
    player_ids: &[u32],
    in_b: Option<u32>,
    now: i64,
) -> Option<Value> {
    let intent = battle_view::hear_combat(txt, in_b.is_some())?;
    let mut out = json!({});
    match (intent, in_b) {
        (worldbox_core::combat::CombatIntent::StartBattle(target), None) => {
            if let Some((tid, _)) = battle_view::resolve_unit_by_name(world, &target) {
                let b_npc = !player_ids.contains(&tid);
                match worldbox_core::combat::start_battle(world, uid, tid, false, b_npc, now) {
                    Ok(bid) => {
                        if let Some(b) = world.battles.iter().find(|b| b.id == bid) {
                            out["text"] = json!(format!("Battle started inside {}!", b.venue_name));
                            out["battle"] = battle_view::public_battle_view(b);
                        }
                    }
                    Err(e) => out["text"] = json!(e),
                }
            } else {
                out["text"] = json!(format!("Couldn't find '{}' in this world.", target));
            }
            Some(out)
        }
        (intent, Some(bid)) => {
            let resolved = if let Some(b) = world.battles.iter().find(|b| b.id == bid) {
                b.fighters
                    .iter()
                    .find(|f| f.unit_id == uid)
                    .and_then(|f| worldbox_core::combat::match_ability_intent(txt, &f.abilities))
                    .unwrap_or(intent)
            } else {
                intent
            };
            match worldbox_core::combat::execute_turn(world, bid, uid, resolved, now) {
                Ok(o) => {
                    let mut msg = o.summary;
                    if !o.battle_finished {
                        if let Some(bp) = world.battles.iter().position(|b| b.id == bid) {
                            let ni = world.battles[bp].turn_idx.min(1);
                            if world.battles[bp].fighters[ni].is_npc {
                                let nid = world.battles[bp].fighters[ni].unit_id;
                                let ai_i = worldbox_core::combat::choose_auto_intent(
                                    &world.battles[bp].fighters[ni],
                                    &world.battles[bp].fighters[1 - ni],
                                );
                                if let Ok(oo) = worldbox_core::combat::execute_turn(world, bid, nid, ai_i, now) {
                                    msg = format!("{} {}", msg, oo.summary);
                                }
                            }
                        }
                    }
                    out["text"] = json!(msg);
                }
                Err(e) => out["text"] = json!(e),
            }
            if let Some(b) = world.battles.iter().find(|b| b.id == bid) {
                out["battle"] = battle_view::public_battle_view(b);
            }
            Some(out)
        }
        _ => None,
    }
}

/// A line typed to a character, as the server's `post_talk_handler` has it with no AI about. What
/// came of it (nothing, if it isn't about anything the game sees to), and what the page is to show.
fn heard(them: &mut Player, line: &str, cmd: &Value) -> (Option<Done>, Value) {
    let here = them.here();
    let places = them.places();
    if travel::wants_fast_travel(line) {
        return (Some(Ok((travel_view::FAST_LINE.to_string(), false))), json!({ "show_map": true }));
    }
    if travel_view::wants_map(line) {
        return (Some(Ok((travel_view::MAP_LINE.to_string(), false))), json!({ "show_map": true }));
    }
    // (Who there is to be friends with, the page knows, and sees to: here it's only made out.)
    let folk: Vec<String> = cmd["folk"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    if let Some(ask) = friends_view::hear(line, &folk) {
        return (Some(Ok((friends_view::nobody(&ask.who), false))), json!({ "friend": { "do": ask.what, "who": ask.who } }));
    }
    // (The main quest first: "talk to Larry" is about nothing else.)
    if quest::offered(them.world, here) {
        if let Some(ask) = quest_view::hear(line, &them.till.story) {
            return (Some(them.quest(&ask, cmd)), json!({}));
        }
    }
    // (How they look is changed wherever they are, there and then.)
    if let Some(ask) = look_view::hear(line) {
        return (Some(them.see_to(&Errand::Look(ask), cmd)), json!({}));
    }
    // (And Jojo, who's there for anybody who asks.)
    if let Some(ask) = hospital_view::hear(line).filter(|_| places.iter().any(|p| p == hospital::SHOP)) {
        return (Some(them.see_to(&Errand::Hospital(ask), cmd)), json!({}));
    }
    // (And everybody else who lives here: "talk to the barista", "who have you met?")
    if let Some(mut ask) = journal_view::hear(line).filter(|a| !a.somebody() || !places.is_empty()) {
        let show = ask.what == "journal";
        if ask.round() {
            let Some(me) = them.world.units.iter().find(|u| u.id == them.uid) else { return (None, json!({})) };
            let next = if here.is_town() { journal::next_to_meet(them.world, me) } else { journal::next_to_meet(&world_like(town_of(&them.world_id)), me) };
            ask = match next {
                Ok(next) => journal_view::Ask::of(next),
                Err(why) => return (Some(Err(why)), json!({})),
            };
            // (It's that one they're on their way to, and not whoever's next by the time they're there.)
            let mut cmd = cmd.clone();
            cmd["text"] = json!(format!("talk to {}", ask.with));
            return (Some(them.see_to(&Errand::People(ask), &cmd)), json!({}));
        }
        return (Some(them.see_to(&Errand::People(ask), cmd)), json!({ "show_journal": show }));
    }
    // (An instrument they've got, or one of Gwen's, before the furniture and the tables: "play".)
    if music_view::might_be(line) {
        let me = them.world.units.iter().find(|u| u.id == them.uid);
        let (has, piano) = me.map_or((false, false), |u| (!music::carried(u).is_empty(), music::piano_here(them.world, u)));
        match music_view::hear(line, has, piano) {
            Some(music_view::Heard::Board) => return (Some(Ok((music_view::BOARD_LINE.to_string(), false))), json!({ "show_music": music_view::board_for(line) })),
            Some(music_view::Heard::Stock) => return (Some(Ok((grocer_view::LIST_LINE.to_string(), false))), json!({ "show_grocer": true })),
            Some(music_view::Heard::Price(i)) => return (Some(Ok((music_view::price_line(i), false))), json!({})),
            Some(music_view::Heard::Do(ask)) => {
                // (As a request to the store, for asking again when they've got there.)
                let mut again = cmd.clone();
                (again["op"], again["do"], again["item"], again["on"], again["qty"]) = (json!("grocer"), json!(ask.what), json!(ask.item), json!(ask.on), json!(ask.qty));
                again.as_object_mut().map(|o| o.remove("text"));
                return (Some(them.see_to(&Errand::Grocer(ask), &again)), json!({}));
            }
            None => {}
        }
    }
    // (At home, or about home, comes before the rest: "go to my house and put 50 coins in the safe".)
    let inside = them.world.units.iter().find(|u| u.id == them.uid).is_some_and(|u| at_home::house_in(them.world, u).is_some());
    let owns = at_home::houses(them.world, &auction::tag(&them.id), them.now).next().is_some();
    // (But a locker's a locker, and "storage" is one for somebody with no house to keep a chest in.)
    match storage_view::hear(line, owns) {
        Some(storage_view::Heard::Board) => return (Some(Ok((storage_view::BOARD_LINE.to_string(), false))), json!({ "show_storage": true })),
        Some(storage_view::Heard::Do(ask)) => return (Some(them.see_to(&Errand::Storage(ask), cmd)), json!({})),
        None => {}
    }
    let pets = them.world.units.iter().find(|u| u.id == them.uid).map_or(Vec::new(), pet_view::names);
    match pet_view::hear(line, &pets) {
        Some(pet_view::Heard::Do(ask)) => return (Some(them.see_to(&Errand::Pet(ask), cmd)), json!({})),
        Some(about) => return (Some(them.see_to(&Errand::Said(line.to_string()), cmd)), json!({ "show_pets": about == pet_view::Heard::Board })),
        None => {}
    }
    match home_view::hear(line, inside, owns) {
        Some(home_view::Heard::Board(tab)) => return (Some(Ok((home_view::board_line(tab).to_string(), false))), json!({ "show_home": tab })),
        Some(home_view::Heard::Do(ask)) => return (Some(them.home(&ask, cmd)), json!({})),
        None => {}
    }
    // (Sitting down comes first: "go to the park and sit on a bench" is both.)
    let round_here: Vec<String> = them.world.custom_structures.iter().map(|c| c.name.clone()).chain(places.iter().cloned()).collect();
    if let Some(seat) = seats::hear(line, &round_here).filter(|_| !them.arrived) {
        let done = match seat {
            seats::Heard::Up => them.see_to(&Errand::Bar(bar_view::Ask { what: "stand".to_string(), ..Default::default() }), cmd),
            seats::Heard::Sit(want, place) => {
                // ("Go to the lighthouse and sit on a bench": there, then sit.)
                let to = place.unwrap_or_else(|| match travel::hear(line, here, &places) {
                    Some(Go::To(spot, _)) if spot != here => travel_view::name(spot).to_string(),
                    _ => String::new(),
                });
                them.sit(&want, &to)
            }
        };
        return (Some(done), json!({}));
    }
    let said = Errand::Said(line.to_string());
    match land_view::hear(line, &land_view::houses(them.world)) {
        Some(land_view::Heard::Do(ask)) if ask.what == "visit" => return (Some(them.visit(&ask.lot)), json!({})),
        Some(land_view::Heard::Board { build }) => return (Some(them.see_to(&said, cmd)), json!({ "show_land": { "build": build } })),
        Some(land_view::Heard::Do(ask)) => return (Some(them.see_to(&Errand::Land(ask), cmd)), json!({})),
        None => {}
    }
    if let Some(about) = auction_view::hear(line) {
        let show = match &about {
            auction_view::Heard::Do(a) if a.what == "list" && (a.secs == 0 || a.item.is_empty()) => json!({ "sell": a.item, "qty": a.qty, "start": a.start, "secs": a.secs, "gems": a.gems }),
            auction_view::Heard::Board => json!({}),
            _ => Value::Null,
        };
        return (Some(them.see_to(&said, cmd)), json!({ "show_auction": show }));
    }
    let in_cafe = them.world.units.iter().find(|u| u.id == them.uid).is_some_and(|u| worldbox_core::village::cafe::in_shop(them.world, u));
    if let Some(about) = grocer_view::hear_at(line, in_cafe) {
        return (Some(them.see_to(&said, cmd)), json!({ "show_grocer": about.shows() }));
    }
    match car_view::hear(line) {
        Some(car_view::Heard::Do(ask)) if ask.what == "drive" => return (Some(them.drive(&ask)), json!({})),
        Some(car_view::Heard::Do(ask)) if ask.at_home() => return (Some(them.garage(&ask)), json!({})),
        Some(about) => return (Some(them.see_to(&said, cmd)), json!({ "show_cars": about == car_view::Heard::Stock })),
        None => {}
    }
    if let Some(to) = travel::hear(line, here, &places) {
        if car_view::on_foot(line) {
            out_of_car(them.world, them.uid);
        }
        return (Some(them.go(&to)), json!({}));
    }
    // (Across the room, if it's nowhere on the map: "walk over to the fireplace".)
    if let Some(walked) = indoors::hear(line).and_then(|to| indoors::walk_to(them.world, them.uid, &to, them.now)) {
        return (Some(walked.map(|t| (t, false))), json!({}));
    }
    // ("Hit" and "go home" only mean anything in the middle of a hand, or away from it.)
    let casinos = casino_view::hear(line).filter(|h| match h {
        casino_view::Heard::Do(casino_view::Ask::Home) => !here.is_town(),
        casino_view::Heard::Do(casino_view::Ask::Decide(_)) => them.till.table.hand.is_some(),
        _ => true,
    });
    match casinos {
        Some(casino_view::Heard::Board(game)) => return (Some(Ok((casino_view::board_line(game).to_string(), false))), json!({ "show_casino": game.map_or("", |g| g.key()) })),
        Some(casino_view::Heard::Do(ask)) => {
            return (Some(them.see_to(&Errand::Casino(ask), cmd)), json!({}));
        }
        None => {}
    }
    let bank = bank_view::hear(line);
    let shop = if bank.is_some() { None } else { shop_view::hear(line) };
    let menu = bank.is_none() && shop.is_none() && bar_view::hear(line) == Some(bar_view::Heard::Menu);
    let done = them.see_to(&said, cmd);
    let show = json!({ "show_shop": shop == Some(shop_view::Heard::Stock), "show_menu": menu, "show_bank": bank.is_some_and(|b| b.shows()) });
    // (Nothing at all, for something that isn't about any of them.)
    (Some(done).filter(|d| !matches!(d, Err(why) if why.is_empty())), show)
}

/// Takes the page's requests: which world to show, characters to place, pictures to draw.
pub fn local_commands(mut sandbox: ResMut<SandboxRes>, mut chat: ResMut<ChatRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() {
        return;
    }
    let want = wb_local_pop_world();
    if !want.is_empty() && want != town.world_id {
        switch_world(&mut sandbox, &mut chat, &mut town, &want);
        town.publish_in = 0.0;
    }
    // A few requests a frame; map pictures of other worlds are slow, so at most one of those.
    let mut maps_left = 1;
    for _ in 0..8 {
        let raw = wb_local_pop_cmd();
        if raw.is_empty() {
            break;
        }
        let Ok(cmd) = serde_json::from_str::<Value>(&raw) else { continue };
        let s = |k: &str| cmd.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        match s("op").as_str() {
            "spawn" => {
                if s("world") != town.world_id {
                    continue;
                }
                let n = cmd.get("n").and_then(Value::as_u64).unwrap_or(0) as usize;
                let world = &mut sandbox.world;
                // (The Auction House as the page last had it, and whose land's whose, if this is the first it's
                // been seen. That comes first: they may be in a house of somebody's.)
                if town.house_of != town_of(&town.world_id) {
                    let kept = worldbox_core::b64_decode(&s("house")).ok().filter(|b| !b.is_empty());
                    if let Some(Err(why)) = kept.map(|b| world.set_auction_bytes(&b)) {
                        warn!("couldn't open the Auction House: {why}");
                    }
                    land::step(world, (wb_local_now_ms() / 1000.0) as i64);
                    town.house_of = town_of(&town.world_id).to_string();
                }
                spawn_player(world, &mut town, &s("id"), &s("name"), &s("race"), &s("bio"), n);
                stand_where_they_were(world, &mut town, &cmd);
                if let Some(ui) = town.players.get(&s("id")).and_then(|uid| world.units.iter().position(|u| u.id == *uid)) {
                    looks::dress(world, ui, &look_view::load(cmd.get("look").unwrap_or(&Value::Null), &s("name")));
                }
                if let Some(trip) = cmd.get("trip").and_then(Trip::load) {
                    town.trips.insert(s("id"), trip);
                }
                // (As poorly as they were: opening the page again is no cure.)
                if let (Some(uid), Some(hp)) = (town.players.get(&s("id")), cmd.get("hp").and_then(Value::as_f64)) {
                    if let Some(u) = world.units.iter_mut().find(|u| u.id == *uid) {
                        u.hp = (hp as f32).clamp(worldbox_core::village::health::NONE_LEFT, u.max_hp);
                    }
                }
                if let (Some(uid), Some(bar)) = (town.players.get(&s("id")), cmd.get("bar")) {
                    drunk_as_before(world, *uid, bar);
                }
                if let (Some(uid), Some(shop)) = (town.players.get(&s("id")), cmd.get("shop")) {
                    armed_as_before(world, *uid, shop);
                }
                if let (Some(uid), Some(cars)) = (town.players.get(&s("id")), cmd.get("cars")) {
                    drives_as_before(world, *uid, cars);
                }
                if let (Some(uid), Some(kept)) = (town.players.get(&s("id")), cmd.get("pets")) {
                    walks_as_before(world, *uid, kept);
                }
                if let (Some(uid), Some(food)) = (town.players.get(&s("id")), cmd.get("grocer")) {
                    stocked_as_before(world, *uid, food);
                }
                if let (Some(uid), Some(things)) = (town.players.get(&s("id")), cmd.get("things")) {
                    owns_as_before(world, *uid, things);
                }
                town.accounts.insert(s("id"), bank_view::load(cmd.get("bank").unwrap_or(&Value::Null)));
                town.tables.insert(s("id"), casino_view::load(cmd.get("casino").unwrap_or(&Value::Null)));
                town.homes.insert(s("id"), home_view::load(cmd.get("kept").unwrap_or(&Value::Null)));
                let story = quest_view::load(cmd.get("told").unwrap_or(&Value::Null));
                if let Some(u) = town.players.get(&s("id")).and_then(|uid| world.units.iter_mut().find(|u| u.id == *uid)) {
                    journal_view::restore(u, cmd.get("journal").unwrap_or(&Value::Null));
                    quest_view::remember(u, &story);
                }
                town.stories.insert(s("id"), story);
                town.publish_in = 0.0;
            }
            "battle_list" => {
                let world = &sandbox.world;
                let player_names: Vec<String> = town
                    .players
                    .values()
                    .filter_map(|uid| world.units.iter().find(|u| u.id == *uid).map(|u| u.name.clone()))
                    .collect();
                let battles: Vec<Value> = world.battles.iter().rev().map(battle_view::public_battle_view).collect();
                let fighters = battle_view::fighters_list(world, &player_names);
                let out = json!({ "world_id": town.world_id, "battles": battles, "fighters": fighters });
                wb_local_put("__wbLocalBattle", &s("ask"), &out.to_string());
            }
            "battle_start" => {
                let now = (wb_local_now_ms() / 1000.0) as i64;
                let world = &mut sandbox.world;
                let player_ids: Vec<u32> = town.players.values().copied().collect();
                let out = match (
                    battle_view::resolve_unit_by_name(world, &s("fighter_a")),
                    battle_view::resolve_unit_by_name(world, &s("fighter_b")),
                ) {
                    (Some((aid, an)), Some((bid_u, bn))) => {
                        match worldbox_core::combat::start_battle(
                            world,
                            aid,
                            bid_u,
                            !player_ids.contains(&aid),
                            !player_ids.contains(&bid_u),
                            now,
                        ) {
                            Ok(bid) => {
                                let b = world.battles.iter().find(|b| b.id == bid).unwrap();
                                json!({ "ok": true, "text": format!("{} challenges {}!", an, bn), "battle": battle_view::public_battle_view(b) })
                            }
                            Err(e) => json!({ "error": e }),
                        }
                    }
                    _ => json!({ "error": "Could not find one of those fighters." }),
                };
                wb_local_put("__wbLocalBattle", &s("ask"), &out.to_string());
                town.publish_in = 0.0;
            }
            "battle_cmd" => {
                let now = (wb_local_now_ms() / 1000.0) as i64;
                let bid = cmd.get("battle_id").and_then(Value::as_u64).unwrap_or(0) as u32;
                let auto_opp = cmd.get("auto_opponent").and_then(Value::as_bool).unwrap_or(true);
                let actor_name = s("actor");
                let command = s("command");
                let world = &mut sandbox.world;
                let out = if let Some(b_pos) = world.battles.iter().position(|b| b.id == bid) {
                    let turn_idx = world.battles[b_pos].turn_idx.min(1);
                    let actor_id = if !actor_name.is_empty() {
                        world.battles[b_pos].fighters.iter().find(|f| f.name.eq_ignore_ascii_case(&actor_name)).map(|f| f.unit_id)
                    } else {
                        Some(world.battles[b_pos].fighters[turn_idx].unit_id)
                    };
                    if let Some(aid) = actor_id {
                        let abs = world.battles[b_pos].fighters.iter().find(|f| f.unit_id == aid).unwrap().abilities.clone();
                        match worldbox_core::combat::match_ability_intent(&command, &abs)
                            .or_else(|| worldbox_core::combat::parse_ability_arg(&command, &abs).map(worldbox_core::combat::CombatIntent::UseAbility))
                        {
                            Some(intent) => match worldbox_core::combat::execute_turn(world, bid, aid, intent, now) {
                                Ok(o) => {
                                    let mut opp_text: Option<String> = None;
                                    if !o.battle_finished && auto_opp {
                                        if let Some(bp2) = world.battles.iter().position(|b| b.id == bid) {
                                            let ni = world.battles[bp2].turn_idx.min(1);
                                            let nid = world.battles[bp2].fighters[ni].unit_id;
                                            let ai_i = worldbox_core::combat::choose_auto_intent(
                                                &world.battles[bp2].fighters[ni],
                                                &world.battles[bp2].fighters[1 - ni],
                                            );
                                            if let Ok(oo) = worldbox_core::combat::execute_turn(world, bid, nid, ai_i, now) {
                                                opp_text = Some(oo.summary);
                                            }
                                        }
                                    }
                                    let bv = world.battles.iter().find(|b| b.id == bid).map(battle_view::public_battle_view);
                                    json!({ "ok": true, "text": o.summary, "opponent_text": opp_text, "battle": bv })
                                }
                                Err(e) => json!({ "error": e }),
                            },
                            None => json!({ "error": "Try a move like 'light attack', 'big slash', 'stun', 'big ultimate', 'recharge', or 'flee'." }),
                        }
                    } else {
                        json!({ "error": "Fighter not in battle." })
                    }
                } else {
                    json!({ "error": "Battle not found." })
                };
                wb_local_put("__wbLocalBattle", &s("ask"), &out.to_string());
                town.publish_in = 0.0;
            }
            "battle_auto" => {
                let now = (wb_local_now_ms() / 1000.0) as i64;
                let bid = cmd.get("battle_id").and_then(Value::as_u64).unwrap_or(0) as u32;
                let world = &mut sandbox.world;
                let out = if let Some(bp) = world.battles.iter().position(|b| b.id == bid) {
                    let ti = world.battles[bp].turn_idx.min(1);
                    let aid = world.battles[bp].fighters[ti].unit_id;
                    let ai_i = worldbox_core::combat::choose_auto_intent(&world.battles[bp].fighters[ti], &world.battles[bp].fighters[1 - ti]);
                    match worldbox_core::combat::execute_turn(world, bid, aid, ai_i, now) {
                        Ok(o) => {
                            let bv = world.battles.iter().find(|b| b.id == bid).map(battle_view::public_battle_view);
                            json!({ "ok": true, "text": o.summary, "battle": bv })
                        }
                        Err(e) => json!({ "error": e }),
                    }
                } else {
                    json!({ "error": "Battle not found." })
                };
                wb_local_put("__wbLocalBattle", &s("ask"), &out.to_string());
                town.publish_in = 0.0;
            }
            // What the Auction House owes them, and any rent that's due on their locker (wherever they are).
            "settle" => {
                if s("town") != town.house_of {
                    wb_local_put("__wbLocalBar", &s("ask"), &json!({ "error": "Another town's on screen." }).to_string());
                    continue;
                }
                let uid = town.players.get(&s("id")).copied();
                let out = settled(&mut sandbox.world, uid, &auction::tag(&s("id")), till_of(&cmd), (wb_local_now_ms() / 1000.0) as i64);
                wb_local_put("__wbLocalBar", &s("ask"), &out.to_string());
                town.publish_in = 0.0;
            }
            // Something for a character to do: said to them, or asked for on one of the boards or the map.
            "talk" | "go" | "step" | "car" | "sit" | "casino" | "grocer" | "auction" | "storage" | "pets" | "quest" | "land" | "home" | "bank" | "drink" | "gear" => {
                let Some(uid) = town.players.get(&s("id")).copied() else {
                    wb_local_put("__wbLocalBar", &s("ask"), &json!({ "error": "They aren't in the world right now." }).to_string());
                    continue;
                };
                let mut out = if cmd.get("op").and_then(Value::as_str) == Some("talk") {
                    let now = (wb_local_now_ms() / 1000.0) as i64;
                    let txt = s("text");
                    let player_ids: Vec<u32> = town.players.values().copied().collect();
                    let in_b = worldbox_core::combat::active_battle_for_unit(&sandbox.world, uid).map(|b| b.id);
                    let combat_out = if in_b.is_some() {
                        local_combat_talk(&mut sandbox.world, uid, &txt, &player_ids, in_b, now)
                    } else {
                        None
                    };
                    if let Some(co) = combat_out {
                        co
                    } else {
                        let mut o = asked(&mut sandbox.world, &mut town, uid, &cmd);
                        if o.get("text").is_none() {
                            if let Some(co) = local_combat_talk(&mut sandbox.world, uid, &txt, &player_ids, None, now) {
                                o = co;
                            }
                        }
                        o
                    }
                } else {
                    asked(&mut sandbox.world, &mut town, uid, &cmd)
                };
                let _ = &mut out;
                wb_local_put("__wbLocalBar", &s("ask"), &out.to_string());
                town.publish_in = 0.0;
            }
            "auction_board" => {
                let now = (wb_local_now_ms() / 1000.0) as i64;
                let id = s("id");
                let mut out = auction_view::board(&sandbox.world, (!id.is_empty()).then(|| auction::tag(&id)).as_deref(), now);
                // (It's open in town, wherever they are.)
                out["open"] = json!(true);
                wb_local_put("__wbLocalBar", &s("ask"), &out.to_string());
            }
            "land_board" => {
                let id = s("id");
                let mut out = land_view::board(&sandbox.world, (!id.is_empty()).then(|| auction::tag(&id)).as_deref());
                out["open"] = json!(true);
                wb_local_put("__wbLocalBar", &s("ask"), &out.to_string());
            }
            "house_picture" => {
                let n = |k: &str| cmd.get(k).and_then(Value::as_u64).unwrap_or(0) as usize;
                wb_local_put("__wbLocalBar", &s("ask"), &json!({ "picture": land_view::house_picture(n("plan"), n("wall"), n("roof")) }).to_string());
            }
            "groceries" => {
                wb_local_put("__wbLocalBar", "groceries", &json!(grocer_view::stock()).to_string());
            }
            "car_lot" => {
                wb_local_put("__wbLocalBar", "cars", &json!(car_view::stock()).to_string());
            }
            "pet_shop" => {
                wb_local_put("__wbLocalBar", "pets", &json!(pet_view::stock()).to_string());
            }
            "casino_games" => {
                wb_local_put("__wbLocalBar", "casino", &casino_view::games().to_string());
            }
            "gun_shop" => {
                wb_local_put("__wbLocalBar", "stock", &json!(shop_view::stock()).to_string());
            }
            "bar_menu" => {
                wb_local_put("__wbLocalBar", "menu", &json!(bar_view::menu()).to_string());
            }
            "portrait" => {
                let url = match selfie::render_portrait_png(&sandbox.world, &s("name")) {
                    Ok(Some(png)) => data_url(&png),
                    _ => String::new(),
                };
                wb_local_put("__wbLocalPortraits", &s("id"), &url);
            }
            "map" => {
                let id = s("world");
                let png = if id == town.world_id {
                    selfie::render_world_map_png(&sandbox.world)
                } else {
                    if maps_left == 0 {
                        wb_local_put("__wbLocalMapsBusy", &id, "1");
                        continue;
                    }
                    maps_left -= 1;
                    selfie::render_world_map_png(&World::generate_for_world_id(&id, seed_for(&id)))
                };
                wb_local_put("__wbLocalMaps", &id, &png.map(|p| data_url(&p)).unwrap_or_default());
            }
            _ => {}
        }
    }
}

/// Runs the residents' days (and their World Chat lines) alongside the world's own ticks.
pub fn local_step(time: Res<Time>, mut sandbox: ResMut<SandboxRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() || town.world_id.is_empty() {
        return;
    }
    town.accum += time.delta_secs().min(0.5);
    let mut n = 0;
    while town.accum >= STEP_SECS && n < 5 {
        town.accum -= STEP_SECS;
        n += 1;
        let now = (wb_local_now_ms() / 1000.0) as i64;
        let minute = worldbox_core::daytime::minute_of_day(crate::night::town_ms());
        let LocalTown { sched, talk, steps, .. } = &mut *town;
        let world = &mut sandbox.world;
        sched.step(world, now, minute);
        *steps += 1;
        if *steps % TALK_EVERY == 0 {
            residents::town_talk(world, sched, talk);
        }
        keep_everyone_inside(world, sched);
        keep_going(world, &mut town, now);
    }
    if n == 5 {
        town.accum = 0.0;
    }
}

/// The buildings, for visit quests: (name, x0, y0, x1, y1).
fn places_in(world: &World) -> Vec<(String, usize, usize, usize, usize)> {
    world
        .custom_structures
        .iter()
        .filter_map(|cs| {
            worldbox_core::custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
                .map(|(x0, y0, x1, y1)| (cs.name.clone(), x0, y0, x1, y1))
        })
        .collect()
}

/// Where the gathering quests point from this character: the nearest trees and rocks.
fn gathering_targets(world: &World, u: &Unit) -> Value {
    let (ux, uy) = (u.x.max(0.0) as i64, u.y.max(0.0) as i64);
    let nearest = |want: &dyn Fn(TileKind) -> bool| -> Option<(usize, usize)> {
        let mut best: Option<(i64, usize, usize)> = None;
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                if want(world.tile(x, y)) {
                    let d = (x as i64 - ux).pow(2) + (y as i64 - uy).pow(2);
                    if best.map_or(true, |b| d < b.0) {
                        best = Some((d, x, y));
                    }
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
    };
    let spot = |name: &str, p: Option<(usize, usize)>| {
        p.map(|(x, y)| json!({ "name": name, "x": x as f64 + 0.5, "y": y as f64 + 1.0, "top": y as f64 - 1.0 }))
            .unwrap_or(Value::Null)
    };
    json!({
        "wood": spot("Trees", nearest(&|t| t == TileKind::Forest)),
        "stone": spot("Rocks", nearest(&|t| matches!(t, TileKind::Hills | TileKind::Mountain))),
    })
}

/// What the character sheet shows about a character in the world (the server's `sheet_view`
/// stats and inventory parts).
fn unit_view(world: &World, u: &Unit, who: &str, race: Race, account: &Account, table: &Table, kept: &[at_home::Kept]) -> Value {
    use icons::{icon_data_url, item_kind_art, BOAT, STONE, WOOD};
    let inv = &u.inventory;
    let custom_weapon = u.held_item_id.and_then(|hid| {
        u.custom_items
            .iter()
            .find(|c| c.id == hid && worldbox_core::is_weapon_item(&c.category, &c.hold_style, &c.name))
    });
    let [body, head, shield] = worldbox_core::village::gun_shop::worn_items(u);
    let gear: Vec<Value> = [
        ("weapon", inv.weapon),
        ("tool", inv.tool),
        ("head", None),
        ("armor", inv.armor),
        ("offhand", inv.offhand),
        ("utility", inv.utility),
        ("consumable", inv.consumable),
    ]
    .into_iter()
    .map(|(slot, k)| match k {
        Some(k) => json!({ "slot": slot, "name": k.name(), "icon": icon_data_url(item_kind_art(k)) }),
        None => match match slot {
            "weapon" => custom_weapon,
            "head" => head,
            "armor" => body,
            "offhand" => shield,
            _ => None,
        } {
            Some(c) => json!({
                "slot": slot,
                "name": c.name,
                "qty": c.qty,
                "icon": icon_data_url(&c.art),
                "description": c.description,
                "category": c.category,
                "rarity": c.rarity.as_str(),
                "rarity_label": c.rarity.label(),
                "aura_color": c.rarity.aura_hex(),
                "from_held": slot == "weapon",
            }),
            None => json!({ "slot": slot }),
        },
    })
    .collect();
    let mut pack = Vec::new();
    if u.wood > 0 {
        pack.push(json!({ "name": "Wood", "qty": u.wood, "icon": icon_data_url(WOOD), "description": "Logs for building." }));
    }
    if u.stone > 0 {
        pack.push(json!({ "name": "Stone", "qty": u.stone, "icon": icon_data_url(STONE), "description": "Stone for building." }));
    }
    if u.has_boat {
        pack.push(json!({ "name": "Boat", "qty": 1, "icon": icon_data_url(BOAT), "description": "Lets you cross water." }));
    }
    for c in &u.custom_items {
        pack.push(json!({
            "name": c.name, "qty": c.qty, "icon": icon_data_url(&c.art), "description": c.description,
            "category": c.category, "rarity": c.rarity.as_str(), "rarity_label": c.rarity.label(),
            "aura_color": c.rarity.aura_hex(), "held": u.held_item_id == Some(c.id), "worn": u.worn.contains(&c.id),
        }));
    }
    let slot = |k: Option<worldbox_core::ItemKind>| k.map(|k| k.name().to_string());
    let weapon_name = slot(inv.weapon).or_else(|| custom_weapon.map(|c| c.name.clone()));
    let items: Vec<Value> = u
        .custom_items
        .iter()
        .map(|c| json!({ "name": c.name, "qty": c.qty, "category": c.category, "rarity": c.rarity.as_str(),
            "rarity_label": c.rarity.label(), "aura_color": c.rarity.aura_hex() }))
        .collect();
    json!({
        "stats": {
            "hp": u.hp.round(), "max_hp": u.max_hp.round(),
            "attack": ((race.base_atk() + worldbox_core::village::gun_shop::attack_of(u)) as f64 * 10.0).round() / 10.0,
            "defence_pct": ((1.0 - u.damage_multiplier() as f64) * 100.0).round(),
            "speed": (travel::PACE as f64 * 100.0).round() / 100.0,
            "kills": u.kills, "age": u.age_years(), "traits": u.traits.summary(),
            "x": u.x.round(), "y": u.y.round(),
        },
        "inventory": {
            "equipped": {
                "weapon": weapon_name, "tool": slot(inv.tool), "armor": slot(inv.armor),
                "offhand": slot(inv.offhand), "utility": slot(inv.utility), "consumable": slot(inv.consumable),
            },
            "wood": u.wood, "stone": u.stone, "boat": u.has_boat, "items": items, "gear": gear, "pack": pack,
        },
        "x": u.x, "y": u.y, "wood": u.wood, "stone": u.stone, "kills": u.kills,
        "bar": bar_view::view(world, u, (wb_local_now_ms() / 1000.0) as i64),
        "shop": shop_view::view(world, u),
        "bank": bank_view::view(world, u, account, (wb_local_now_ms() / 1000.0) as i64),
        "casino": casino_view::view(world, u, table),
        "cars": car_view::view(world, u),
        "sitting": seats::sitting(world, u),
        "grocer": grocer_view::view(world, u),
        "auction": auction_view::view(world, u, who, (wb_local_now_ms() / 1000.0) as i64),
        "land": land_view::view(world, u, who, (wb_local_now_ms() / 1000.0) as i64),
        "home": home_view::view(world, u, who, kept, (wb_local_now_ms() / 1000.0) as i64),
        "pets": pet_view::view(world, u),
        "journal": journal_view::view(u),
        "storage": storage_view::view(world, u, who, (wb_local_now_ms() / 1000.0) as i64),
        "owed": auction::owes(world, who, Some(u.id)) || storage::owes(world, who, (wb_local_now_ms() / 1000.0) as i64),
        "things": things_of(u),
        "targets": gathering_targets(world, u),
    })
}

/// Tells the page, twice a second, how the player characters are doing and which are placed.
pub fn local_publish(time: Res<Time>, sandbox: Res<SandboxRes>, mut town: ResMut<LocalTown>) {
    if crate::persist::is_authoritative_mode() || town.world_id.is_empty() {
        return;
    }
    town.publish_in -= time.delta_secs();
    if town.publish_in > 0.0 {
        return;
    }
    town.publish_in = 0.5;
    let world = &sandbox.world;
    if !town.house_of.is_empty() {
        let house = world.auction_bytes();
        if house != town.house_sent {
            wb_local_put("__wbLocalHouse", &town.house_of, &worldbox_core::b64_encode(&house));
            town.house_sent = house;
        }
    }
    let mut players = serde_json::Map::new();
    for (id, uid) in &town.players {
        let Some(u) = world.units.iter().find(|u| u.id == *uid && u.hp > 0.0) else { continue };
        let race = town.sched.characters.get(id).map(|c| c.race).unwrap_or(Race::Human);
        let mut view = unit_view(world, u, &auction::tag(id), race, town.accounts.get(id).unwrap_or(&Account::default()), town.tables.get(id).unwrap_or(&Table::default()), town.homes.get(id).map_or(&[], Vec::as_slice));
        // (Where they are and where they're going, for the page to keep, and to take them on.)
        view["pos"] = json!({ "world": town.world_id, "at": [u.x, u.y], "inside": u.inside_home.map(|h| [h.0, h.1]) });
        view["story"] = quest_view::view(world, Spot::from_world_id(&town.world_id), town.stories.get(id).unwrap_or(&Story::default()));
        let trip = town.trips.get(id);
        view["trip"] = json!(trip.map(Trip::save));
        view["on_the_way"] = json!(trip.map(|t| t.goal.bound_for(t.to)));
        view["crossing"] = json!(town.crossing.get(id).map(|s| json!({ "slug": s.slug().unwrap_or(""), "place": s.name() })));
        view["came"] = town.came.get(id).cloned().unwrap_or(Value::Null);
        players.insert(id.clone(), view);
    }
    let places: Vec<Value> = places_in(world)
        .into_iter()
        .map(|(n, x0, y0, x1, y1)| json!([n, x0, y0, x1, y1]))
        .collect();
    let names: Vec<&str> = world.units.iter().filter(|u| u.hp > 0.0).map(|u| u.name.as_str()).collect();
    // (Rent's due from somebody who isn't here: the page has it seen to all the same.)
    let now = (wb_local_now_ms() / 1000.0) as i64;
    let here: Vec<String> = town.players.keys().map(|id| auction::tag(id)).collect();
    let owed_away = storage::due(world, now).iter().chain(world.storage.notes.iter().map(|n| &n.0)).any(|who| !here.contains(who));
    let state = json!({
        "world": town.world_id,
        "owed_away": owed_away,
        "names": names,
        "seed": world.seed,
        "places": places,
        "players": players,
    });
    wb_local_publish(&state.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town_with_wanda(world_id: &str) -> (World, LocalTown, u32) {
        let mut world = World::generate_for_world_id(world_id, seed_for(world_id));
        let mut town = LocalTown { world_id: world_id.to_string(), ..Default::default() };
        seed_residents(&mut world, &mut town.sched);
        keep_everyone_inside(&mut world, &town.sched);
        spawn_player(&mut world, &mut town, "w", "Wanda", "human", "", 0);
        let uid = town.players["w"];
        (world, town, uid)
    }

    fn walk(world: &mut World, town: &mut LocalTown) {
        for i in 0..6000 {
            if town.came.contains_key("w") || town.crossing.contains_key("w") {
                return;
            }
            town.sched.step(world, 0, 600);
            world.tick();
            world.tick();
            keep_everyone_inside(world, &town.sched);
            keep_going(world, town, i / 10);
        }
        panic!("still on the way");
    }

    #[test]
    fn the_main_quest_can_be_gone_on_with_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let ask = |mut cmd: Value, told: &Value| {
            (cmd["id"], cmd["name"], cmd["told"]) = (json!("w"), json!("Wanda"), told.clone());
            cmd
        };
        // Typed: off they go to the bar, and it's only told them once they're there.
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "go talk to Larry" }), &Value::Null));
        assert!(out["trip"] == json!(true) && out["text"].as_str().unwrap().contains("Loggers Bar"), "{out}");
        assert_eq!(out["told"], json!({}));
        let again = asked(&mut world, &mut town, uid, &ask(json!({ "op": "quest", "do": "next" }), &Value::Null));
        assert!(again["error"].as_str().unwrap().contains("already"), "{again}");
        walk(&mut world, &mut town);
        let came = town.came.remove("w").unwrap();
        let errand = came["errands"][0].clone();
        assert_eq!(came["errands"].as_array().unwrap().len(), 1);
        let mut cmd = ask(errand, &Value::Null);
        cmd["arrived"] = json!(true);
        let out = asked(&mut world, &mut town, uid, &cmd);
        assert_eq!(out["told"], json!({ "missing-dog": 1 }), "{out}");
        // By the button, on to Robert.
        let told = out["told"].clone();
        assert!(asked(&mut world, &mut town, uid, &ask(json!({ "op": "quest", "do": "next" }), &told))["text"].as_str().unwrap().contains("Old Trailer"));
        walk(&mut world, &mut town);
        let mut cmd = ask(town.came.remove("w").unwrap()["errands"][0].clone(), &told);
        cmd["arrived"] = json!(true);
        let out = asked(&mut world, &mut town, uid, &cmd);
        assert_eq!(out["told"], json!({ "missing-dog": 2 }), "{out}");
        assert!(out["things"].as_array().unwrap().iter().any(|t| t["name"].as_str().unwrap().contains("Buckshot Rifle")), "it's kept with them");
        // And into the forest, by the only way there is.
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "quest", "do": "next" }), &out["told"].clone()));
        assert!(out["trip"] == json!(true) && out["text"].as_str().unwrap().contains("Summit Pass"), "{out}");
        let v = quest_view::view(&world, Spot::TOWN, &town.stories["w"]);
        assert!(v["target"].is_null() && v["act"].is_null() && v["scenes"].as_array().unwrap().len() == 2, "nothing points the way: {v}");
    }

    #[test]
    fn they_walk_to_whatever_is_clicked_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let click = |world: &mut World, town: &mut LocalTown, what: &str, (x, y): (f64, f64)| asked(world, town, uid, &json!({ "op": "step", "id": "w", "name": "Wanda", "world": "norcal-town", "do": what, "x": x, "y": y }));
        let me = |w: &World| w.units.iter().find(|u| u.id == uid).cloned().unwrap();
        let bank = world.custom_structures.iter().find(|c| c.name == "Pioneer Bank").map(|c| (c.x, c.y)).unwrap();
        let door = (bank.0 as f64, bank.1 as f64);
        assert_eq!(asked(&mut world, &mut town, uid, &json!({ "op": "step", "id": "w", "name": "Wanda", "world": "norcal-town__river-bend", "do": "to", "x": 5, "y": 5 }))["error"], json!(""));
        let out = click(&mut world, &mut town, "in", door);
        assert!(out["text"].as_str().unwrap().starts_with("Wanda is walking to the Pioneer Bank"), "{out}");
        assert_ne!(me(&world).inside_home, Some(bank));
        walk(&mut world, &mut town);
        assert_eq!(me(&world).inside_home, Some(bank));
        let out = click(&mut world, &mut town, "across", (0.2, 0.8));
        assert!(out["error"].is_null() && out["text"] == json!("") && (me(&world).home_target_x - 0.2).abs() < 0.1, "{out}");
        let out = click(&mut world, &mut town, "to", (door.0 + 6.0, door.1 + 8.0));
        assert!(out["error"].is_null() && me(&world).inside_home.is_none() && town.sched.walking("w"), "{out}");
        // Out of a building at its door.
        town.came.clear();
        click(&mut world, &mut town, "in", door);
        walk(&mut world, &mut town);
        assert!(click(&mut world, &mut town, "out", (0.0, 0.0))["error"].is_null() && me(&world).inside_home.is_none());
    }

    #[test]
    fn they_walk_to_what_they_are_sent_to_do_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let ask = |mut cmd: Value| {
            cmd["id"] = json!("w");
            cmd["name"] = json!("Wanda");
            cmd["gold"] = json!(100);
            cmd
        };
        let was = on(world.units.iter().find(|u| u.id == uid).unwrap());
        // Bought off the board from somewhere else in town: they set out for it, and nothing's bought yet.
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "drink", "do": "buy", "drink": "Loggers Lager" })));
        assert!(out["error"].is_null() && out["cost"] == json!(0) && out["trip"] == json!(true), "{out}");
        assert!(out["text"].as_str().unwrap().contains("Loggers Bar"), "{}", out["text"]);
        assert!(gap(on(world.units.iter().find(|u| u.id == uid).unwrap()), was) <= 3);
        // (And another thing while they're about it.)
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "buy a Quarry Stout" })));
        assert!(out["text"].as_str().unwrap().contains("do that too"), "{out}");
        walk(&mut world, &mut town);
        let came = town.came.remove("w").unwrap();
        let errands = came["errands"].as_array().unwrap().clone();
        assert_eq!(errands.len(), 2);
        let costs: Vec<i64> = errands
            .into_iter()
            .map(|mut e| {
                e["arrived"] = json!(true);
                asked(&mut world, &mut town, uid, &ask(e))["cost"].as_i64().unwrap_or(-1)
            })
            .collect();
        assert_eq!(costs, vec![3, 5]);

        // Off across the map: to the edge, where the page takes them on; and in at the other side.
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "go to River Bend" })));
        assert_eq!(out["trip"], json!(true), "{out}");
        walk(&mut world, &mut town);
        let next = town.crossing["w"];
        let trip = town.trips["w"].save();
        let (mut world, mut town, uid) = town_with_wanda(&format!("norcal-town__{}", next.slug().unwrap()));
        stand_where_they_were(&mut world, &mut town, &json!({ "id": "w", "from": "" }));
        let u = world.units.iter().find(|u| u.id == uid).unwrap();
        assert!(gap(on(u), travel::way_in(Spot::TOWN, next).unwrap().1) <= 3);
        town.trips.insert("w".into(), Trip::load(&trip).unwrap());
        walk(&mut world, &mut town);

        // Fast travel is only for a click on the map.
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "teleport to the bank" })));
        assert_eq!((&out["jump"], &out["show_map"], &out["teleported"]), (&Value::Null, &json!(true), &Value::Null), "{out}");
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "go", "to": "the bank", "teleport": true })));
        assert_eq!((&out["jump"], &out["put"], &out["teleported"]), (&json!(""), &json!("in:Pioneer Bank"), &json!(true)), "{out}");
    }

    #[test]
    fn out_of_health_is_a_bed_in_the_hospital_without_a_server_too() {
        // Out on the map, the page is asked to take them to town, as poorly as they are.
        let (mut world, mut town, uid) = town_with_wanda("norcal-town__river-bend");
        let them = |w: &World, uid: u32| w.units.iter().find(|u| u.id == uid).unwrap().clone();
        world.units.iter_mut().find(|u| u.id == uid).unwrap().hp = 0.0;
        world.tick();
        town.sched.step(&mut world, 0, 600);
        keep_going(&mut world, &mut town, 0);
        assert_eq!(town.crossing.get("w"), Some(&Spot::TOWN));
        assert!(town.came.is_empty() && them(&world, uid).is_down());

        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        world.units.iter_mut().find(|u| u.id == uid).unwrap().hp = worldbox_core::village::health::NONE_LEFT;
        town.trips.insert("w".into(), Trip { to: Spot::TOWN, goal: Goal::In("Pioneer Bank".into()), errands: vec![], tries: 0 });
        town.sched.step(&mut world, 0, 600);
        keep_going(&mut world, &mut town, 0);
        let u = them(&world, uid);
        assert!(hospital::in_shop(&world, &u) && u.hp > 1.0 && town.trips.is_empty() && town.crossing.is_empty());
        let told = &town.came["w"];
        assert!(told["look"] == json!(true) && told["text"].as_str().unwrap().contains("Mercy Hospital"), "{told}");
    }

    #[test]
    fn pets_are_bought_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let ask = |mut cmd: Value, gems: i64| {
            cmd["id"] = json!("w");
            cmd["name"] = json!("Wanda");
            cmd["gems"] = json!(gems);
            cmd
        };
        assert_eq!(asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "show me the pets" }), 9))["show_pets"], json!(true));
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "pets", "do": "buy", "item": "Lop Rabbit" }), 9));
        assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
        walk(&mut world, &mut town);
        let mut e = town.came.remove("w").unwrap()["errands"][0].clone();
        e["arrived"] = json!(true);
        let out = asked(&mut world, &mut town, uid, &ask(e, 9));
        assert_eq!((&out["gems"], &out["pets"]["owned"][0]["breed"], &out["pets"]["owned"][0]["out"]), (&json!(7), &json!("Lop Rabbit"), &json!(true)), "{out}");
        assert_ne!(out["pets"]["with"], json!("Wanda"), "it's not called after its owner");
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "pets", "do": "rename", "item": out["pets"]["with"], "called": "Flop" }), 7));
        assert_eq!(out["pets"]["with"], json!("Flop"), "{out}");
        // The page keeps it, and it's there again on the next part of the map.
        let (mut next, _, uid) = town_with_wanda("norcal-town__oak-savanna");
        walks_as_before(&mut next, uid, &out["pets"]);
        let u = next.units.iter().find(|u| u.id == uid).unwrap();
        assert_eq!(worldbox_core::village::pets::with(u).unwrap().full(), "Flop the Lop Rabbit");
    }

    #[test]
    fn jojo_sees_to_people_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
        (u.drinks, u.drink_at) = (4, wb_local_now_ms() as i64 / 1000);
        let say = |t: &str| json!({ "op": "talk", "text": t, "id": "w", "name": "Wanda", "gold": 40 });
        let out = asked(&mut world, &mut town, uid, &say("sober up at the hospital"));
        assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
        walk(&mut world, &mut town);
        let mut e = town.came.remove("w").unwrap()["errands"][0].clone();
        for (k, v) in [("arrived", json!(true)), ("id", json!("w")), ("name", json!("Wanda")), ("gold", json!(40))] {
            e[k] = v;
        }
        let out = asked(&mut world, &mut town, uid, &e);
        assert_eq!((&out["cost"], out["text"].as_str().unwrap().contains("Nurse Jojo")), (&json!(10), true), "{}", out["text"]);
        let u = world.units.iter().find(|u| u.id == uid).unwrap();
        assert_eq!(u.drinks, 0);
        assert!(asked(&mut world, &mut town, uid, &say("talk to Jojo"))["text"].as_str().unwrap().contains("Nurse Jojo"));
    }

    #[test]
    fn people_are_met_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let say = |t: &str| json!({ "op": "talk", "text": t, "id": "w", "name": "Wanda" });
        let out = asked(&mut world, &mut town, uid, &say("open your journal"));
        assert!(out["show_journal"] == json!(true) && out["journal"]["met"] == json!([]), "{out}");
        assert_eq!(asked(&mut world, &mut town, uid, &say("go talk to the teacher"))["trip"], json!(true));
        walk(&mut world, &mut town);
        let mut e = town.came.remove("w").unwrap()["errands"][0].clone();
        for (k, v) in [("arrived", json!(true)), ("id", json!("w")), ("name", json!("Wanda"))] {
            e[k] = v;
        }
        world.town_minute = Some(12 * 60);
        let out = asked(&mut world, &mut town, uid, &e);
        assert!(out["text"].as_str().is_some_and(|t| t.starts_with("Wanda: \"") && t.contains("Rhonda: \"")), "{out}");
        asked(&mut world, &mut town, uid, &say("say hello"));
        let kept = asked(&mut world, &mut town, uid, &say("who have you met?"))["journal"].clone();
        assert!(kept["met"].as_array().unwrap().len() >= 2, "{kept}");
        // The page keeps it, and gives it back.
        let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
        let had = std::mem::take(&mut u.journal);
        journal_view::restore(u, &kept);
        assert_eq!(u.journal, had);
    }

    #[test]
    fn a_look_is_changed_by_asking_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let say = |t: &str, look: &Value| json!({ "op": "talk", "text": t, "id": "w", "name": "Wanda", "look": look });
        let art = |w: &World, id: u32| w.units.iter().find(|u| u.id == id).unwrap().avatar_art.clone();
        assert!(art(&world, uid).is_none());
        let out = asked(&mut world, &mut town, uid, &say("change your skin to a pirate", &Value::Null));
        assert_eq!(out["look"]["outfit"], json!("pirate"), "{out}");
        let pirate = art(&world, uid);
        assert!(pirate.is_some());
        // The page keeps it, and everything that's said after it leaves it alone.
        let kept = out["look"].clone();
        let out = asked(&mut world, &mut town, uid, &say("show me the pets", &kept));
        assert!(out["look"].is_null() || out["look"] == kept, "{out}");
        assert_eq!(art(&world, uid), pirate);
        // Once is all they get.
        for again in ["change back to normal", "change your skin to a wizard"] {
            let out = asked(&mut world, &mut town, uid, &say(again, &kept));
            assert!(out["look"].is_null() && out.get("look").is_none() || out["look"] == kept, "{out}");
            assert!(out.to_string().contains("once already"), "{out}");
            assert_eq!(art(&world, uid), pirate);
        }
    }

    #[test]
    fn lockers_are_rented_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let ask = |mut cmd: Value, gold: i64| {
            cmd["id"] = json!("w");
            cmd["name"] = json!("Wanda");
            cmd["gold"] = json!(gold);
            cmd
        };
        owns_as_before(&mut world, uid, &json!([{ "name": "Old Clock", "category": "tool", "description": "Stopped.", "qty": 1, "art": "6x6|#ffffff,#000000|001100/012210/122221/122221/012210/001100", "hold": "tool", "rarity": "Epic" }]));
        assert_eq!(asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "how much is a locker?" }), 40))["show_storage"], json!(true));
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "rent a small locker" }), 40));
        assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
        walk(&mut world, &mut town);
        let mut e = town.came.remove("w").unwrap()["errands"][0].clone();
        e["arrived"] = json!(true);
        let out = asked(&mut world, &mut town, uid, &ask(e, 40));
        assert_eq!((&out["cost"], &out["storage"]["locker"]["size"]), (&json!(15), &json!("Small")), "{out}");
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "storage", "do": "store", "item": "Old Clock" }), 25));
        assert_eq!((&out["storage"]["locker"]["things"][0]["name"], &out["things"]), (&json!("Old Clock"), &json!([])), "{out}");
        // It goes with them to the rest of the map, and the rent's taken wherever they are.
        let mut next = World::generate_for_world_id("norcal-town", seed_for("norcal-town"));
        next.set_auction_bytes(&worldbox_core::b64_decode(out["house"].as_str().unwrap()).unwrap()).unwrap();
        let who = auction::tag("w");
        let now = next.storage.lockers[0].until;
        assert!(storage::owes(&next, &who, now) && !storage::owes(&next, &who, now - 1));
        let till = |gold: i64| till_of(&json!({ "gold": gold }));
        let out = settled(&mut next, None, &who, till(25), now);
        assert_eq!((&out["cost"], &out["settled"], &out["bar"], &out["notes"][0]["from"]), (&json!(15), &json!(true), &Value::Null, &json!("Stowaway Storage")), "{out}");
        // And if it isn't there, what's in the locker's sold.
        let now = next.storage.lockers[0].until;
        let out = settled(&mut next, None, &who, till(10), now);
        assert_eq!((&out["cost"], next.storage.lockers.len()), (&json!(0), 0), "{}", out["notes"]);
        assert!(next.auction.lots.iter().any(|l| l.item.name == "Old Clock" && l.seller_name == storage::SHOP && !l.gems));
    }

    #[test]
    fn land_is_bought_and_built_on_without_a_server_too() {
        let (mut world, mut town, uid) = town_with_wanda("norcal-town");
        let ask = |mut cmd: Value| {
            cmd["id"] = json!("w");
            cmd["name"] = json!("Wanda");
            cmd["gold"] = json!(1000);
            cmd["gems"] = json!(9);
            cmd
        };
        let do_it = |world: &mut World, town: &mut LocalTown, cmd: Value| {
            let out = asked(world, town, uid, &ask(cmd));
            assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
            walk(world, town);
            let mut e = town.came.remove("w").unwrap()["errands"][0].clone();
            e["arrived"] = json!(true);
            asked(world, town, uid, &ask(e))
        };
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "what land is for sale" })));
        assert_eq!(out["show_land"], json!({ "build": false }), "{out}");
        let out = do_it(&mut world, &mut town, json!({ "op": "land", "do": "buy", "lot": "Lot 2, Edge of Town" }));
        assert_eq!((&out["gems"], &out["cost"], &out["land"]["owned"][0]["address"]), (&json!(4), &json!(0), &json!("Lot 2, Edge of Town")), "{out}");
        let code = out["land"]["owned"][0]["code"].clone();
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "land", "do": "build", "lot": format!("#{code}"), "plan": 0, "walls": 5, "roof": 1, "called": "" })));
        assert_eq!((&out["cost"], &out["gems"], &out["land"]["owned"][0]["house"]["name"]), (&json!(0), &json!(7), &json!("Wanda's Cabin")), "{out}");
        // It's kept with the Auction House's books, for wherever they go next.
        let mut next = World::generate_for_world_id("norcal-town", seed_for("norcal-town"));
        next.set_auction_bytes(&worldbox_core::b64_decode(out["house"].as_str().unwrap()).unwrap()).unwrap();
        land::step(&mut next, i64::MAX - 1);
        assert!(next.custom_structures.iter().any(|c| c.name == "Wanda's Cabin" && next.interior_plane(c.x, c.y).is_some()));
        world.land.held[0].home.as_mut().unwrap().ready = 0;
        world.land.changed();
        land::step(&mut world, 1);
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "go to my house" })));
        assert!(out["text"].as_str().unwrap().contains("Wanda's Cabin"), "{out}");
        walk(&mut world, &mut town);
        assert!(world.units.iter().find(|u| u.id == uid).unwrap().inside_home.is_some_and(|h| world.custom_structures.iter().any(|c| (c.x, c.y) == h && c.name == "Wanda's Cabin")));
        // The safe there keeps what's put in it, with the rest of what the page keeps of theirs.
        let home = |world: &mut World, town: &mut LocalTown, mut cmd: Value, kept: &Value| {
            cmd["op"] = json!("home");
            cmd["kept"] = kept.clone();
            asked(world, town, uid, &ask(cmd))
        };
        let out = home(&mut world, &mut town, json!({ "do": "put", "amount": 250, "currency": "coins" }), &Value::Null);
        assert_eq!((&out["cost"], &out["home"]["houses"][0]["coins"], &out["home"]["here"]["yours"]), (&json!(250), &json!(250), &json!(true)), "{out}");
        let kept = out["kept"].clone();
        let out = home(&mut world, &mut town, json!({ "do": "take", "amount": "all", "currency": "coins" }), &kept);
        assert_eq!((&out["cost"], &out["home"]["houses"][0]["coins"]), (&json!(-250), &json!(0)), "{out}");
        let out = home(&mut world, &mut town, json!({ "do": "use", "item": "bed" }), &kept);
        assert!(out["text"].as_str().unwrap().contains("sleeping soundly") && out["kept"] == kept, "{out}");
        let mut cmd = ask(json!({ "op": "talk", "text": "what's in my safe?" }));
        cmd["kept"] = kept.clone();
        assert_eq!(asked(&mut world, &mut town, uid, &cmd)["show_home"], json!("safe"));
        // The door locks, and a car's driven into the garage and out again.
        let out = home(&mut world, &mut town, json!({ "do": "lock" }), &kept);
        assert!(out["home"]["houses"][0]["locked"] == json!(true) && out["house"].is_string(), "{out}");
        assert!(world.land.held[0].locked && !land::locked_to(&world, world.units.iter().find(|u| u.id == uid).unwrap(), world.units.iter().find(|u| u.id == uid).unwrap().inside_home.unwrap()));
        world.units.iter_mut().find(|u| u.id == uid).unwrap().cars = 0b11;
        // (To the dealership for it first, and then home in it.)
        town.came.clear();
        let out = do_it(&mut world, &mut town, json!({ "op": "car", "do": "park", "item": worldbox_core::village::car_lot::STOCK[1].name, "to": format!("#{code}") }));
        assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
        walk(&mut world, &mut town);
        assert_eq!(world.land.held[0].cars(), vec![1]);
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "talk", "text": "sit down" })));
        assert_eq!((&out["cars"]["owned"][1]["at"], &out["cars"]["driving"]), (&json!("Wanda's Cabin"), &Value::Null), "{out}");
        let out = asked(&mut world, &mut town, uid, &ask(json!({ "op": "car", "do": "drive", "item": worldbox_core::village::car_lot::STOCK[1].name, "to": "cattle ranch" })));
        assert!(out["error"].is_null() && out["trip"] == json!(true), "{out}");
        assert!(world.land.held[0].cars().is_empty());
    }
}
