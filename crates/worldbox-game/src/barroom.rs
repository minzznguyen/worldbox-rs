//! The Loggers Bar and the town's shops: the menu or board on a counter can be opened by clicking or tapping it, as can the casinos' machines and tables. Also how
//! a drink goes down: a sip at a time until the glass is empty, and then it's gone.

use worldbox_core::village::{at_home, auction, bank, bar, cafe, car_lot, casino, grocer, gun_shop, hospital, land, pets, storage};
use worldbox_core::{Unit, World};

use crate::buildings::active_expanded_home;
use crate::SandboxRes;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_open_bar_menu() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenBarMenu === 'function') window.__wbOpenBarMenu();
}
export function wb_open_gun_shop() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGunShop === 'function') window.__wbOpenGunShop();
}
export function wb_open_bank() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenBank === 'function') window.__wbOpenBank();
}
export function wb_open_cars() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenCars === 'function') window.__wbOpenCars();
}
export function wb_open_cafe() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGrocer === 'function') window.__wbOpenGrocer(true);
}
export function wb_open_grocer() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGrocer === 'function') window.__wbOpenGrocer();
}
export function wb_open_auction() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenAuction === 'function') window.__wbOpenAuction();
}
export function wb_open_storage() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenStorage === 'function') window.__wbOpenStorage();
}
export function wb_open_pets() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenPets === 'function') window.__wbOpenPets();
}
export function wb_open_land(code) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenLand === 'function') window.__wbOpenLand(code);
}
export function wb_open_home(what, house) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenHome === 'function') window.__wbOpenHome(what, house);
}
export function wb_open_music(on) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenMusic === 'function') window.__wbOpenMusic(on);
}
export function wb_played_name() {
  const who = typeof window !== 'undefined' && typeof window.__wbTraveller === 'function' ? window.__wbTraveller() : null;
  return (who && who.name) || '';
}
export function wb_toast(text) {
  if (typeof window !== 'undefined' && typeof window.__wbToast === 'function') window.__wbToast(text);
}
export function wb_go(what, x, y) {
  if (typeof window !== 'undefined' && typeof window.__wbGo === 'function') window.__wbGo(what, x, y);
}
export function wb_open_casino(game) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenCasino === 'function') window.__wbOpenCasino(game);
}
"#)]
extern "C" {
    /// Has the page show Larry's menu.
    pub fn wb_open_bar_menu();
    /// And Harry's price board.
    pub fn wb_open_gun_shop();
    /// And the bank's board.
    pub fn wb_open_bank();
    /// And Dave's price board.
    pub fn wb_open_cars();
    /// And Gwen's price list.
    pub fn wb_open_grocer();
    pub fn wb_open_cafe();
    /// And what's up at the Auction House.
    pub fn wb_open_auction();
    /// And the lockers there are to rent, and what's in their own.
    pub fn wb_open_storage();
    /// And the animals Kit's finding homes for.
    pub fn wb_open_pets();
    /// And Foreman Walt's, at a lot of land (by its code; -1 for all of it).
    pub fn wb_open_land(code: i32);
    /// And what somebody clicked on in a house people built: the safe, the chest or the furniture.
    pub fn wb_open_home(what: &str, house: &str);
    /// And the songs and the keys, for the instrument that's been clicked on.
    pub fn wb_open_music(on: &str);
    /// The name of the character that's being played as, or nothing.
    pub fn wb_played_name() -> String;
    /// Puts a line up on the screen for a moment.
    pub fn wb_toast(text: &str);
    /// Has whoever's being played walk to what's been clicked on: "in" the building at a tile, "to" a
    /// tile, "across" the room to a spot on its floor, or "out" at the door.
    pub fn wb_go(what: &str, x: f32, y: f32);
    /// And the casinos' board, at a game (by its key; "" for the cage).
    pub fn wb_open_casino(game: &str);
}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_bar_menu() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_gun_shop() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_bank() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_cars() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_grocer() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_cafe() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_auction() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_storage() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_pets() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_land(_code: i32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_home(_what: &str, _house: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_music(_on: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_played_name() -> String {
    String::new()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_toast(_text: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_go(_what: &str, _x: f32, _y: f32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn wb_open_casino(_game: &str) {}

/// Whether it's the bar that's open, with this building's room filling the window.
pub fn bar_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| bar::bar_at(&sandbox.world) == Some(home))
}

/// The same of the gun shop.
pub fn shop_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| gun_shop::shop_at(&sandbox.world) == Some(home))
}

/// And of the bank.
pub fn bank_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| bank::bank_at(&sandbox.world) == Some(home))
}

/// And of the Car Dealership.
pub fn cars_are_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| car_lot::shop_at(&sandbox.world) == Some(home))
}

/// And of the General Store.
pub fn grocer_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| grocer::shop_at(&sandbox.world) == Some(home))
}

/// And of the café.
pub fn cafe_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| cafe::shop_at(&sandbox.world) == Some(home))
}

/// And of the Auction House.
pub fn auction_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| auction::shop_at(&sandbox.world) == Some(home))
}

/// And of the storage place.
pub fn storage_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| storage::shop_at(&sandbox.world) == Some(home))
}

/// And of the pet shop.
pub fn pets_are_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| pets::shop_at(&sandbox.world) == Some(home))
}

/// And of the Construction Company.
pub fn land_is_open(sandbox: &SandboxRes) -> bool {
    active_expanded_home(sandbox).is_some_and(|home| land::shop_at(&sandbox.world) == Some(home))
}

/// What there is at this spot in the house that's open, if somebody had it built: what it is, and
/// what the house is called.
pub fn home_thing_at(sandbox: &SandboxRes, room_x: f32, room_y: f32) -> Option<(&'static str, String)> {
    let home = active_expanded_home(sandbox)?;
    let thing = at_home::thing_near(&sandbox.world, home, room_x, room_y)?;
    Some((thing.what, sandbox.world.custom_house_at(home.0, home.1)?.name.clone()))
}

/// What's hung on the wall at this spot in the house that's open: its name, how it's put to whoever's
/// looking, and the house's name if it's theirs.
pub fn hung_at(sandbox: &SandboxRes, room_x: f32, room_y: f32) -> Option<(String, Option<String>)> {
    let home = active_expanded_home(sandbox)?;
    let world = &sandbox.world;
    let (_, it) = worldbox_core::village::walls::hung_near(world, home, room_x, room_y)?;
    let h = land::house_at(world, home)?;
    let played = wb_played_name();
    let me = world.units.iter().find(|u| !played.is_empty() && u.own_mind && u.name.eq_ignore_ascii_case(&played));
    let line = format!("{}, on {}'s wall. {}", it.name, h.owner_name, it.description);
    Some((line, me.filter(|u| h.is_of(u)).and(h.home.as_ref()).map(|o| o.name.clone())))
}

/// Whether there's a piano at this spot in the room that's open.
pub fn piano_at(sandbox: &SandboxRes, room_x: f32, room_y: f32) -> bool {
    let Some(home) = active_expanded_home(sandbox) else { return false };
    // (It stands behind its stool.)
    worldbox_core::village::seats::in_building(&sandbox.world, home).iter().any(|s| s.what == "piano stool" && ((s.at.0 - room_x) * 80.0).abs() < 3.2 && (-4.4..0.9).contains(&((room_y - s.at.1) * 50.0)))
}

/// Whose the house at this tile is, if it's locked to whoever's looking: there's no seeing in from
/// outside unless it's theirs, or they're in there.
pub fn locked_to_view(world: &World, at: (usize, usize), played: &str) -> Option<String> {
    let h = land::house_at(world, at).filter(|h| h.locked)?;
    let them = world.units.iter().find(|u| !played.is_empty() && u.own_mind && u.name == played);
    let theirs = them.map_or(!played.is_empty() && h.owner_name == played, |u| h.is_of(u) || u.inside_home == Some(at));
    (!theirs).then(|| h.owner_name.clone())
}

/// Whether whoever's being played is somewhere else than in this building. What goes on inside is only
/// for those who are in there to see. (With nobody being played there's nobody to keep to.)
pub fn out_of_sight(world: &World, at: (usize, usize), played: &str) -> bool {
    !played.is_empty() && !world.units.iter().any(|u| u.own_mind && u.name.eq_ignore_ascii_case(played) && u.inside_home == Some(at))
}

/// What there is to play at this spot in the casino that's open: a game's key, or "" for the cage.
pub fn casino_game_at(sandbox: &SandboxRes, room_x: f32, room_y: f32) -> Option<&'static str> {
    let (hx, hy) = active_expanded_home(sandbox)?;
    let house = sandbox.world.custom_structures.iter().find(|c| (c.x, c.y) == (hx, hy))?;
    casino::game_at(&house.name, room_x, room_y).map(|g| g.map_or("", |g| g.key()))
}

/// Where to look to see the counter, if they're in a shop with one (or their table, in a casino).
pub fn counter_in_view(world: &World, u: &Unit) -> Option<(f32, f32)> {
    if bar::in_bar(world, u) {
        Some(bar::COUNTER)
    } else if bank::in_bank(world, u) {
        Some(bank::COUNTER)
    } else if gun_shop::in_shop(world, u) {
        Some(gun_shop::COUNTER)
    } else if car_lot::in_shop(world, u) {
        Some(car_lot::COUNTER)
    } else if grocer::in_shop(world, u) {
        Some(grocer::COUNTER)
    } else if cafe::in_shop(world, u) {
        Some(cafe::COUNTER)
    } else if auction::in_shop(world, u) {
        Some(auction::COUNTER)
    } else if land::in_shop(world, u) {
        Some(land::COUNTER)
    } else if storage::in_shop(world, u) {
        Some(storage::COUNTER)
    } else if pets::in_shop(world, u) {
        Some(pets::COUNTER)
    } else if hospital::in_shop(world, u) {
        Some(hospital::COUNTER)
    } else {
        casino::in_view(world, u)
    }
}

/// How long each sip takes, how long the empty glass is held, and how long it takes to go.
const SIP_SECS: f32 = 2.0;
const EMPTY_SECS: f32 = 1.6;
const GOING_SECS: f32 = 0.35;

/// A drink in somebody's hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sip {
    /// How much is left in it ([`bar::FULL`] to 0).
    pub left: usize,
    /// How near their mouth it is, from 0 (held) to 1.
    pub lift: f32,
    /// It fades away at the end, from 1 to 0.
    pub here: f32,
}

/// What the glass is doing `t` seconds after they got it; `None` once it's gone.
pub fn sip_at(t: f32) -> Option<Sip> {
    let drinking = SIP_SECS * bar::FULL as f32;
    if t < drinking {
        let (n, p) = ((t / SIP_SECS) as usize, (t / SIP_SECS).fract());
        // Held for a bit, up to the mouth, and down again
        let lift = (((p - 0.3) / 0.6).clamp(0.0, 1.0) * std::f32::consts::PI).sin();
        return Some(Sip { left: bar::FULL - n - (p > 0.6) as usize, lift: lift.max(0.0), here: 1.0 });
    }
    let after = t - drinking - EMPTY_SECS;
    (after < GOING_SECS).then(|| Sip { left: 0, lift: 0.0, here: 1.0 - (after / GOING_SECS).clamp(0.0, 1.0) })
}

/// What's been seen of somebody's drinking, to know when they've been given another.
#[derive(Debug, Default, Clone, Copy)]
pub struct Drinking {
    /// How many they'd had when last looked at (`None` before the first look).
    had: Option<u8>,
    /// When the glass in their hand reached it.
    since: Option<f32>,
}

impl Drinking {
    /// Looks at them again at `now` (seconds). `settled`: they're where they'll drink it, not still
    /// on the way to their stool. Gives the glass in their hand, if there's one.
    pub fn look(&mut self, drinks: u8, out: bool, settled: bool, now: f32) -> Option<Sip> {
        if self.had.is_some_and(|had| drinks > had) {
            self.since = Some(now);
        }
        self.had = Some(drinks);
        if out {
            self.since = None;
        }
        let since = self.since?;
        if !settled {
            self.since = Some(now);
            return None;
        }
        let sip = sip_at(now - since);
        if sip.is_none() {
            self.since = None;
        }
        sip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whoevers_inside_can_look_round() {
        let mut world = World::generate_for_world_id("norcal-town", 2026);
        let id = world.spawn_unit(worldbox_core::Race::Human, 120.0, 60.0, Default::default()).unwrap();
        let u = world.units.iter_mut().find(|u| u.id == id).unwrap();
        (u.name, u.own_mind) = ("Ann".into(), true);
        let at = |name: &str| world.custom_structures.iter().find(|c| c.name == name).map(|c| (c.x, c.y)).unwrap();
        let (bar, bank) = (at("Loggers Bar"), at("Pioneer Bank"));
        assert!(out_of_sight(&world, bar, "Ann") && out_of_sight(&world, bank, "Ann"));
        assert!(!out_of_sight(&world, bar, ""), "nobody's being played");
        assert!(world.enter_home(id, bar.0, bar.1));
        assert!(!out_of_sight(&world, bar, "Ann") && out_of_sight(&world, bank, "Ann") && out_of_sight(&world, bar, "Bo"));
    }

    #[test]
    fn a_glass_is_drunk_and_then_gone() {
        let mut d = Drinking::default();
        assert_eq!(d.look(2, false, true, 0.0), None, "drunk before anybody was looking");
        // Another one, but they're still walking to the stool
        assert_eq!(d.look(3, false, false, 1.0), None);
        assert_eq!(d.look(3, false, false, 4.0), None);
        let seen: Vec<Option<Sip>> = (0..240).map(|i| d.look(3, false, true, 4.0 + i as f32 * 0.05)).collect();
        assert_eq!(seen[0].unwrap().left, bar::FULL);
        let left: Vec<usize> = seen.iter().flatten().map(|s| s.left).collect();
        assert!(left.windows(2).all(|p| p[0] == p[1] || p[0] == p[1] + 1), "a sip at a time");
        assert_eq!(left.last(), Some(&0));
        assert!(seen.iter().flatten().any(|s| s.lift > 0.95));
        assert_eq!(seen[239], None, "the empty's gone");
        assert_eq!(d.look(2, false, true, 20.0), None, "one wearing off isn't another drink");
        assert!(d.look(3, false, true, 21.0).is_some());
        assert_eq!(d.look(4, true, true, 21.1), None, "not lying on the floor");
        assert_eq!(d.look(0, false, true, 22.0), None);
    }
}
