use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::input::touch::Touches;
use bevy::prelude::*;
use worldbox_core::{GodPower, World, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::{CameraCommand, SandboxRes};

#[derive(Debug, Clone, Copy, Default)]
enum TouchGesture {
    #[default]
    None,
    Single {
        id: u64,
        start_pos: Vec2,
        last_pos: Vec2,
        moved: bool,
        started_on_ui: bool,
    },
    Pinch {
        id_a: u64,
        id_b: u64,
        prev_dist: f32,
        prev_mid: Vec2,
    },
}

#[derive(Resource, Default)]
pub struct TouchInputState {
    pub active: Vec<(u64, Vec2)>,
    pub just_pressed: Vec<(u64, Vec2)>,
    pub ended_this_frame: Vec<(u64, Vec2)>,
    gesture: TouchGesture,
    pub pending_tap: Option<Vec2>,
    pub touch_active: bool,
    pan_velocity: Vec2,
}

impl TouchInputState {
    pub fn get_active(&self, id: u64) -> Option<Vec2> {
        self.active.iter().find(|(tid, _)| *tid == id).map(|(_, p)| *p)
    }
}

/// Asks the page to go through a way off the map to the world at `to` ("" for the town, or an
/// area's slug), from the world it's in (`from_area` says whether that is an area or the town).
/// Answers whether it went.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function wb_take_way_out(to, from_area) {
  if (typeof window !== 'undefined' && typeof window.__wbTakeWayOut === 'function') {
    return Boolean(window.__wbTakeWayOut(String(to || ''), Boolean(from_area)));
  }
  return false;
}
export function wb_pop_chat_cmd() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbChatQueue) || window.__wbChatQueue.length === 0) {
    return '';
  }
  return String(window.__wbChatQueue.shift() || '');
}
export function wb_current_world_id() {
  return (typeof window !== 'undefined' && window.__wbCurrentServerId) ? String(window.__wbCurrentServerId) : '';
}
export function wb_pop_touch_event() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbTouchEvents) || window.__wbTouchEvents.length === 0) {
    return '';
  }
  return String(window.__wbTouchEvents.shift() || '');
}
"#)]
extern "C" {
    fn wb_take_way_out(to: &str, from_area: bool) -> bool;
    pub fn wb_current_world_id() -> String;
    fn wb_pop_chat_cmd() -> String;
    fn wb_pop_touch_event() -> String;
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_take_way_out(_to: &str, _from_area: bool) -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
pub fn wb_current_world_id() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_chat_cmd() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn wb_pop_touch_event() -> String {
    String::new()
}

/// Syncs native DOM touch events (on wasm32, bypassing winit's flaky PointerEvent coalesced
/// touchmove handling on iOS Safari/WebKit) or Bevy's `Touches` (native) into `TouchInputState`.
pub fn sync_touch_input(touches: Res<Touches>, mut touch_state: ResMut<TouchInputState>) {
    touch_state.just_pressed.clear();
    touch_state.ended_this_frame.clear();

    #[cfg(target_arch = "wasm32")]
    {
        let _ = &touches;
        loop {
            let raw = wb_pop_touch_event();
            if raw.is_empty() {
                break;
            }
            if raw == "R" {
                touch_state.active.clear();
                continue;
            }
            let mut parts = raw.split('\t');
            if let (Some(phase), Some(id_s), Some(x_s), Some(y_s)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            {
                if let (Ok(id_i), Ok(x), Ok(y)) = (id_s.parse::<i64>(), x_s.parse::<f32>(), y_s.parse::<f32>()) {
                    let id = id_i as u64;
                    if !x.is_finite() || !y.is_finite() {
                        continue;
                    }
                    let pos = Vec2::new(x, y);
                    match phase {
                        "S" => {
                            touch_state.just_pressed.push((id, pos));
                            if let Some((_, existing)) = touch_state.active.iter_mut().find(|(tid, _)| *tid == id) {
                                *existing = pos;
                            } else {
                                touch_state.active.push((id, pos));
                            }
                        }
                        "M" => {
                            if let Some((_, existing)) = touch_state.active.iter_mut().find(|(tid, _)| *tid == id) {
                                *existing = pos;
                            } else {
                                touch_state.active.push((id, pos));
                            }
                        }
                        "E" => {
                            touch_state.active.retain(|(tid, _)| *tid != id);
                            touch_state.ended_this_frame.push((id, pos));
                        }
                        "C" => {
                            touch_state.active.retain(|(tid, _)| *tid != id);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        touch_state.active.clear();
        for t in touches.iter() {
            touch_state.active.push((t.id(), t.position()));
        }
        for t in touches.iter_just_pressed() {
            touch_state.just_pressed.push((t.id(), t.position()));
        }
        for t in touches.iter_just_released() {
            touch_state.ended_this_frame.push((t.id(), t.position()));
        }
    }

    touch_state.touch_active = !touch_state.active.is_empty();
}

#[inline]
fn tile_to_world_vec(tx: f32, ty: f32) -> Vec2 {
    Vec2::new(
        (tx / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W,
        (0.5 - ty / WORLD_H as f32) * WORLD_SPRITE_H,
    )
}

fn first_community_world_pos(world: &World) -> Vec2 {
    if let Some(k) = world.kingdoms.iter().find(|k| k.alive) {
        return tile_to_world_vec(k.capital.0 as f32 + 0.5, k.capital.1 as f32 + 0.5);
    }
    if !world.units.is_empty() {
        let count = world.units.len().min(7);
        let mut sx = 0.0f32;
        let mut sy = 0.0f32;
        for u in world.units.iter().take(count) {
            sx += u.x;
            sy += u.y;
        }
        return tile_to_world_vec(sx / count as f32, sy / count as f32);
    }
    if let Some((x, y)) = crate::coast::first_look(world).or_else(|| crate::summer_camp::first_look(world)).or_else(|| crate::ghost::first_look(world)) {
        return tile_to_world_vec(x, y);
    }
    if !world.custom_structures.is_empty() {
        let (vx, vy) = world.village_square_tile();
        return tile_to_world_vec(vx as f32 + 0.5, vy as f32 + 0.5);
    }
    Vec2::ZERO
}

const MIN_CAMERA_SCALE: f32 = 0.15;
const MAX_OUTDOOR_SCALE: f32 = 2.20 * (WORLD_SPRITE_W / 1600.0);

fn apply_zoom_at_cursor(
    cam_tf: &mut Transform,
    proj: &mut OrthographicProjection,
    camera: &Camera,
    bounds: Vec2,
    cursor_opt: Option<Vec2>,
    target_scale: f32,
) {
    let old_scale = proj.scale;
    let vp_opt = camera
        .logical_viewport_size()
        .filter(|v| v.x > 1.0 && v.y > 1.0);
    let max_scale = vp_opt
        .map(|vp| (bounds.x / vp.x).min(bounds.y / vp.y))
        .unwrap_or(MAX_OUTDOOR_SCALE)
        .min(MAX_OUTDOOR_SCALE)
        .max(MIN_CAMERA_SCALE);
    let new_scale = target_scale.clamp(MIN_CAMERA_SCALE, max_scale);
    if (new_scale - old_scale).abs() < f32::EPSILON {
        return;
    }
    if let (Some(cursor), Some(vp)) = (cursor_opt, vp_opt) {
        let dx = cursor.x - vp.x * 0.5;
        let dy = vp.y * 0.5 - cursor.y;
        let before_x = cam_tf.translation.x + dx * old_scale;
        let before_y = cam_tf.translation.y + dy * old_scale;
        cam_tf.translation.x = before_x - dx * new_scale;
        cam_tf.translation.y = before_y - dy * new_scale;
    }
    proj.scale = new_scale;
}

/// Somebody the camera's locked onto ("Name@lock" from the page): whenever they move it goes with
/// them, in and out of buildings too, and while they stand still it's free to look about.
#[derive(Clone, Debug, Default)]
pub struct Lock {
    pub name: String,
    /// Where they were last seen: on the map, in what building, and where in its room.
    seen: Option<(Vec2, Option<(usize, usize)>, Vec2)>,
    /// How much longer to take them for moving (seconds): they come in fits and starts.
    moving: f32,
}

impl Lock {
    pub fn on(name: &str) -> Self {
        Self { name: name.to_string(), ..Default::default() }
    }
}

/// Who's being played, if they're in the world on the screen to be sent anywhere in it.
fn played_here(world: &World) -> Option<&worldbox_core::Unit> {
    let played = crate::barroom::wb_played_name();
    world.units.iter().find(|u| !played.is_empty() && u.own_mind && u.name.eq_ignore_ascii_case(&played))
}

/// Has whoever's being played walk to what's been clicked on, and marks the spot for a moment.
fn send(sandbox: &mut SandboxRes, what: &str, (x, y): (f32, f32), clicked: (Vec2, f32)) {
    crate::barroom::wb_go(what, x, y);
    sandbox.sent_to = Some(clicked);
}

/// A building that's been clicked, with whoever's being played not in it: there's no looking in, so
/// they walk there and go in. Whether that's so.
fn sent_in(sandbox: &mut SandboxRes, at: (usize, usize), clicked: (Vec2, f32)) -> bool {
    let played = crate::barroom::wb_played_name();
    let out = crate::barroom::out_of_sight(&sandbox.world, at, &played);
    if out && played_here(&sandbox.world).is_some() {
        send(sandbox, "in", (at.0 as f32, at.1 as f32), clicked);
    } else if out {
        let place = sandbox.world.custom_house_at(at.0, at.1).map_or("That building", |c| c.name.as_str());
        crate::barroom::wb_toast(&format!("{place}: you can only see inside while {played} is in there."));
    }
    out
}

/// Once whoever's being played has left a building, it's no longer looked into: the inside of
/// anywhere is only shown while they're in it.
pub fn keep_to_where_they_are(mut sandbox: ResMut<SandboxRes>) {
    if sandbox.selected_home.is_none() && !sandbox.peek_all_homes {
        return;
    }
    let played = crate::barroom::wb_played_name();
    if played.is_empty() {
        return;
    }
    sandbox.peek_all_homes = false;
    // (If they aren't in this world at all yet, there's nowhere to say they've left.)
    let about = sandbox.world.units.iter().any(|u| u.own_mind && u.name.eq_ignore_ascii_case(&played));
    if about && sandbox.selected_home.is_some_and(|at| crate::barroom::out_of_sight(&sandbox.world, at, &played)) {
        sandbox.selected_home = None;
        sandbox.selected_unit = None;
    }
}

/// Moves the camera along with whoever it's locked onto, if they're on the move.
fn follow_locked(dt: f32, sandbox: &mut SandboxRes, at: &mut Vec3) {
    let Some(mut lock) = sandbox.lock.take() else { return };
    let seen = sandbox.world.units.iter().find(|u| u.name.eq_ignore_ascii_case(&lock.name)).map(|u| (Vec2::new(u.x, u.y), u.inside_home, Vec2::new(u.home_room_x, u.home_room_y)));
    let was = std::mem::replace(&mut lock.seen, seen);
    if let (Some(was), Some(now)) = (was, seen) {
        if was.1 != now.1 {
            // Gone in at a door, or out of one: look at them there.
            lock.moving = 0.0;
            if sandbox.pending_focus_unit.is_none() {
                sandbox.pending_focus_unit = Some(format!("{}@see", lock.name));
            }
        } else {
            let moved = if now.1.is_some() { was.2.distance(now.2) > 0.0008 } else { was.0.distance(now.0) > 0.004 };
            lock.moving = if moved { 0.6 } else { lock.moving - dt };
        }
        if lock.moving > 0.0 {
            let to = match now.1 {
                None => {
                    // (Whatever room was open isn't where they are.)
                    sandbox.selected_home = None;
                    Some(tile_to_world_vec(now.0.x, now.0.y))
                }
                // (In a room, only while it's their room that's being looked at.)
                Some((hx, hy)) if sandbox.active_interior_home == Some((hx, hy)) => Some(crate::buildings::indoor_unit_world_pos_for_sandbox(sandbox, hx, hy, now.2.x, now.2.y)),
                Some(_) => None,
            };
            if let Some(to) = to {
                let next = at.truncate().lerp(to, 1.0 - (-6.0 * dt).exp());
                (at.x, at.y) = (next.x, next.y);
            }
        }
    }
    sandbox.lock = Some(lock);
}

/// Camera controls: initial focus on first community + Excalidraw-style panning & zoom
/// (Left-drag in Hand/Inspect/Space+Drag, Right/Middle-drag anytime, 2-finger trackpad scroll,
/// pinch/Ctrl+scroll/mouse-wheel cursor-anchored zoom, touch 1-finger pan / 2-finger pinch+pan,
/// +/-/0/H/P/WASD/Arrows).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn camera_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    ui_buttons: Query<(&Interaction, &ComputedNode, &GlobalTransform, &ViewVisibility), With<Button>>,
    mut wheel: EventReader<MouseWheel>,
    mut motion: EventReader<MouseMotion>,
    mut sandbox: ResMut<SandboxRes>,
    mut touch_state: ResMut<TouchInputState>,
    mut cam_q: Query<(&mut Transform, &mut OrthographicProjection, &Camera), With<Camera2d>>,
) {
    let Ok((mut cam_tf, mut proj, camera)) = cam_q.get_single_mut() else {
        return;
    };

    let window_opt = windows.get_single().ok();
    let cursor_opt = window_opt.and_then(|w| w.cursor_position());
    let is_mobile_vp = camera
        .logical_viewport_size()
        .map(|vp| vp.x < 640.0)
        .unwrap_or(false);
    let over_button = ui_buttons
        .iter()
        .any(|(i, _, _, _)| matches!(i, Interaction::Hovered | Interaction::Pressed));
    let touch_pos_on_button = |pos: Vec2| -> bool {
        ui_buttons.iter().any(|(_, computed, gt, view_vis)| {
            if !view_vis.get() {
                return false;
            }
            let k = computed.inverse_scale_factor();
            let size = computed.size() * k;
            if size.x <= 0.5 || size.y <= 0.5 {
                return false;
            }
            let center = gt.translation().truncate() * k;
            let half = size * 0.5;
            pos.x >= center.x - half.x
                && pos.x <= center.x + half.x
                && pos.y >= center.y - half.y
                && pos.y <= center.y + half.y
        })
    };

    // Pressing Escape inside a building exits cleanly back to the outdoor village
    if keys.just_pressed(KeyCode::Escape) && sandbox.selected_home.is_some() {
        sandbox.selected_home = None;
    }

    // Smooth camera transition into / out of full-map Expanded Interior Mode
    let current_expanded = crate::buildings::active_expanded_home(&sandbox);
    if current_expanded != sandbox.active_interior_home {
        touch_state.pan_velocity = Vec2::ZERO;
        match (sandbox.active_interior_home, current_expanded) {
            (None, Some((hx, hy))) => {
                // Entering a building from outdoors: remember outdoor camera, frame the lobby & adjacent wings!
                sandbox.saved_outdoor_cam =
                    Some((cam_tf.translation.x, cam_tf.translation.y, proj.scale));
                let sz = crate::buildings::expanded_room_size(&sandbox.world, hx, hy);
                cam_tf.translation.x = 0.0;
                cam_tf.translation.y = if sz.x > 600.0 { -75.0 } else { 0.0 };
                proj.scale = if is_mobile_vp {
                    if sz.x > 600.0 { 0.70 } else { 0.72 }
                } else if sz.x > 600.0 {
                    0.44
                } else {
                    0.56
                };
            }
            (Some(_), Some((hx, hy))) => {
                // Switching directly to another room
                let sz = crate::buildings::expanded_room_size(&sandbox.world, hx, hy);
                cam_tf.translation.x = 0.0;
                cam_tf.translation.y = if sz.x > 600.0 { -75.0 } else { 0.0 };
                proj.scale = if is_mobile_vp {
                    if sz.x > 600.0 { 0.70 } else { 0.72 }
                } else if sz.x > 600.0 {
                    0.44
                } else {
                    0.56
                };
            }
            (Some(_), None) => {
                // Exiting back to the outdoor village: restore saved outdoor camera!
                if let Some((ox, oy, os)) = sandbox.saved_outdoor_cam.take() {
                    cam_tf.translation.x = ox;
                    cam_tf.translation.y = oy;
                    proj.scale = os;
                }
            }
            (None, None) => {}
        }
        sandbox.active_interior_home = current_expanded;
    }

    // The page says when it's showing the World Chat, and when it isn't ("open" / "close").
    loop {
        let cmd = wb_pop_chat_cmd();
        match cmd.as_str() {
            "open" => sandbox.show_chat = true,
            "close" => sandbox.show_chat = false,
            _ => break,
        }
    }

    // Arriving through a way off the map: once the other world is here (its seed differs from
    // the one you left), centre once on where its road or trail meets the edge, then for a few
    // seconds swallow the automatic re-centring a newly loaded world asks for (it can come more
    // than once, and late), so you stay where you came in. Your own dragging isn't fought.
    if let Some((key, asked, seen, left_seed)) = sandbox.pending_arrival.clone() {
        let now = time.elapsed_secs_f64();
        let target = Some(key);
        match (target, seen) {
            (None, _) => sandbox.pending_arrival = None,
            (Some((tx, ty)), None) if sandbox.world.seed != left_seed => {
                let pos = tile_to_world_vec(tx as f32 + 1.0, ty as f32 + 1.0);
                cam_tf.translation.x = pos.x;
                cam_tf.translation.y = pos.y;
                proj.scale = 0.6;
                touch_state.pan_velocity = Vec2::ZERO;
                sandbox.pending_camera_focus = false;
                sandbox.pending_camera_cmd = None;
                sandbox.pending_arrival = Some((key, asked, Some(now), left_seed));
            }
            (Some(_), None) => {
                if now - asked > 30.0 {
                    sandbox.pending_arrival = None;
                }
            }
            (Some(_), Some(first)) => {
                sandbox.pending_camera_focus = false;
                if matches!(sandbox.pending_camera_cmd, Some(CameraCommand::FitWorld)) {
                    sandbox.pending_camera_cmd = None;
                }
                if now - first > 4.0 {
                    sandbox.pending_arrival = None;
                }
            }
        }
    }

    // Focus slightly zoomed in on the first community whenever a new world is generated
    if sandbox.pending_camera_focus {
        let focus = first_community_world_pos(&sandbox.world);
        cam_tf.translation.x = focus.x;
        cam_tf.translation.y = focus.y;
        proj.scale = if is_mobile_vp { 0.78 } else { 0.58 };
        touch_state.pan_velocity = Vec2::ZERO;
        sandbox.pending_camera_focus = false;
    }

    let bounds = match crate::buildings::active_expanded_home(&sandbox) {
        Some((hx, hy)) => crate::buildings::expanded_room_size(&sandbox.world, hx, hy),
        None => Vec2::new(WORLD_SPRITE_W, WORLD_SPRITE_H),
    };

    // UI toolbar camera commands (- / % / + / Fit)
    if let Some(cmd) = sandbox.pending_camera_cmd.take() {
        let cur_scale = proj.scale;
        match cmd {
            CameraCommand::ZoomIn => {
                apply_zoom_at_cursor(&mut cam_tf, &mut proj, camera, bounds, None, cur_scale * 0.80);
            }
            CameraCommand::ZoomOut => {
                apply_zoom_at_cursor(&mut cam_tf, &mut proj, camera, bounds, None, cur_scale * 1.25);
            }
            CameraCommand::ResetZoom => {
                apply_zoom_at_cursor(&mut cam_tf, &mut proj, camera, bounds, None, 1.0);
            }
            CameraCommand::FitWorld => {
                cam_tf.translation.x = 0.0;
                cam_tf.translation.y = 0.0;
                proj.scale = if sandbox.active_interior_home.is_some() { 0.72 } else { 1.48 };
            }
        }
    }

    // To a spot in particular, close enough to see it.
    if let Some(p) = sandbox.pending_focus_tile.take() {
        cam_tf.translation.x = p.x;
        cam_tf.translation.y = p.y;
        proj.scale = proj.scale.min(0.5);
        touch_state.pan_velocity = Vec2::ZERO;
    }

    // Locate-on-Map camera focus for any AI agent clicked in the Agent Town drawer
    if let Some(asked) = sandbox.pending_focus_unit.take() {
        // "Name@in" / "Name@out" waits until they've got into the bar, or out of it, and
        // "Name@gunsin" / "Name@gunsout" and "Name@bankin" / "Name@bankout" the same for the gun
        // shop and the bank ("carsin" and "carsout" for the Car Dealership, "grocerin", "auctionin", "landin", "storagein" and "petsin" for Gwen's, Abe's, Walt's, Lou's and Kit's), and "Name@casinoin" for a casino (or
        // "Name@casinoout", home from Lucky Bend). "Name@at:<world id>" waits until that's the world
        // on screen, and "Name@see" is the camera's own (`follow_locked`). Somebody on their way in from another map is waited for.
        type Inside = fn(&worldbox_core::World, &worldbox_core::Unit) -> bool;
        const BAR: Inside = worldbox_core::village::bar::in_bar;
        const GUNS: Inside = worldbox_core::village::gun_shop::in_shop;
        const BANK: Inside = worldbox_core::village::bank::in_bank;
        const CARS: Inside = worldbox_core::village::car_lot::in_shop;
        const GROCER: Inside = worldbox_core::village::grocer::in_shop;
        const AUCTION: Inside = worldbox_core::village::auction::in_shop;
        const LAND: Inside = worldbox_core::village::land::in_shop;
        const STORAGE: Inside = worldbox_core::village::storage::in_shop;
        const PETS: Inside = worldbox_core::village::pets::in_shop;
        // (Home from there: in a world without it.)
        const NOT_LUCKY_BEND: Inside = |w, _| !w.custom_structures.iter().any(|c| c.name == worldbox_core::village::casino::HOUSES[0].name);
        const CASINO: Inside = |w, u| worldbox_core::village::casino::casino_of(w, u).is_some();
        let trip = asked.rsplit_once("@at:").map(|(name, world)| (name.to_string(), world.to_string()));
        let (target_name, there) = match asked.rsplit_once('@') {
            _ if trip.is_some() => (trip.as_ref().map(|t| t.0.clone()).unwrap_or_default(), None),
            Some((name, "in")) => (name.to_string(), Some((true, BAR))),
            Some((name, "out")) => (name.to_string(), Some((false, BAR))),
            Some((name, "gunsin")) => (name.to_string(), Some((true, GUNS))),
            Some((name, "gunsout")) => (name.to_string(), Some((false, GUNS))),
            Some((name, "bankin")) => (name.to_string(), Some((true, BANK))),
            Some((name, "bankout")) => (name.to_string(), Some((false, BANK))),
            Some((name, "carsin")) => (name.to_string(), Some((true, CARS))),
            Some((name, "carsout")) => (name.to_string(), Some((false, CARS))),
            Some((name, "grocerin")) => (name.to_string(), Some((true, GROCER))),
            Some((name, "grocerout")) => (name.to_string(), Some((false, GROCER))),
            Some((name, "auctionin")) => (name.to_string(), Some((true, AUCTION))),
            Some((name, "auctionout")) => (name.to_string(), Some((false, AUCTION))),
            Some((name, "landin")) => (name.to_string(), Some((true, LAND))),
            Some((name, "landout")) => (name.to_string(), Some((false, LAND))),
            Some((name, "storagein")) => (name.to_string(), Some((true, STORAGE))),
            Some((name, "storageout")) => (name.to_string(), Some((false, STORAGE))),
            Some((name, "petsin")) => (name.to_string(), Some((true, PETS))),
            Some((name, "petsout")) => (name.to_string(), Some((false, PETS))),
            Some((name, "casinoin")) => (name.to_string(), Some((true, CASINO))),
            Some((name, "casinoout")) => (name.to_string(), Some((true, NOT_LUCKY_BEND))),
            Some((name, "see")) => (name.to_string(), None),
            _ => (asked.clone(), None),
        };
        // (Going along with somebody doesn't put their card up, or change who's picked.)
        let quiet = asked.ends_with("@see") || trip.is_some();
        let who = sandbox.world.units.iter().find(|u| u.name.eq_ignore_ascii_case(&target_name));
        let wait = match &trip {
            Some((_, world)) => who.is_none() || sandbox.world.seed != crate::local::seed_for(world),
            None => there.is_some_and(|(want, inside)| who.map_or(want, |u| inside(&sandbox.world, u) != want)),
        };
        let found = sandbox
            .world
            .units
            .iter()
            .find(|u| !wait && u.name.eq_ignore_ascii_case(&target_name))
            .map(|u| {
                // (Somebody sitting down is looked at where they are, or are off to sit; but on a stool at
                // the bar it's the bar that's looked at.)
                let sat = worldbox_core::village::seats::seat_of(&sandbox.world, u).map(|s| s.at);
                let stool = u.seat.filter(|&s| BAR(&sandbox.world, u) && (s as usize) < worldbox_core::village::bar::STOOLS.len()).map(|s| worldbox_core::village::bar::stool_spot(s).0);
                let counter = if sat.is_some() && stool.is_none() { sat } else { crate::barroom::counter_in_view(&sandbox.world, u) };
                (u.x, u.y, u.id, u.kingdom_id, u.inside_home, (u.home_room_x, u.home_room_y), counter, stool)
            });
        if wait {
            sandbox.pending_focus_unit = Some(asked);
        }
        if let Some((ux, uy, uid, kid, inside, room, counter, stool)) = found {
            let pos = tile_to_world_vec(ux, uy);
            cam_tf.translation.x = pos.x;
            cam_tf.translation.y = pos.y;
            proj.scale = 0.45;
            if !quiet {
                sandbox.selected_unit = Some(uid);
            }
            // Indoors, open the building up and look at them (or at the counter, in the bar or the
            // gun shop; on a phone, at their stool).
            let played = crate::barroom::wb_played_name();
            // (Not if whoever's being played isn't in there: then it's the building that's looked at.)
            if let Some((hx, hy)) = inside.filter(|&at| !crate::barroom::out_of_sight(&sandbox.world, at, &played)) {
                sandbox.selected_home = inside;
                let (mut rx, ry) = counter.unwrap_or(room);
                if let (true, Some((x, _))) = (is_mobile_vp, stool) {
                    let menu = (worldbox_core::village::bar::MENU_BOARD.0 + 24) as f32 / 1280.0;
                    rx = x + (menu - x).clamp(-0.04, 0.04);
                }
                let p = crate::buildings::indoor_unit_world_pos_for_sandbox(&sandbox, hx, hy, rx, ry);
                sandbox.pending_focus_tile = Some(p);
            } else {
                // (Out of doors: whatever room was open isn't where they are.)
                sandbox.selected_home = None;
            }
            if !quiet {
                sandbox.selected_dragon = None;
                sandbox.selected_kingdom = kid;
                sandbox.show_inspector = true;
            }
        }
    }

    // Keyboard shortcuts
    if keys.just_pressed(KeyCode::KeyH) {
        sandbox.pan_mode = !sandbox.pan_mode;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        sandbox.sim_speed = if sandbox.sim_speed == 0 { 1 } else { 0 };
    }
    if keys.just_pressed(KeyCode::Space) {
        sandbox.space_used_for_pan = false;
    }
    if keys.just_released(KeyCode::Space) {
        if !sandbox.space_used_for_pan {
            sandbox.sim_speed = if sandbox.sim_speed == 0 { 1 } else { 0 };
        }
        sandbox.space_used_for_pan = false;
    }
    if keys.just_pressed(KeyCode::Digit0) {
        cam_tf.translation.x = 0.0;
        cam_tf.translation.y = 0.0;
        proj.scale = 1.48;
    }
    if keys.just_pressed(KeyCode::Digit1) {
        sandbox.sim_speed = 1;
    }
    if keys.just_pressed(KeyCode::Digit2) {
        sandbox.sim_speed = 3;
    }
    if keys.just_pressed(KeyCode::Digit3) {
        sandbox.sim_speed = 8;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        sandbox.show_borders = !sandbox.show_borders;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        sandbox.seed_counter = sandbox.seed_counter.wrapping_add(137);
        sandbox.world = World::generate_empty_with_config(sandbox.seed_counter, &sandbox.theme.config);
        sandbox.mark_terrain_dirty();
        sandbox.sim_speed = 1;
        sandbox.selected_unit = None;
        sandbox.selected_dragon = None;
        sandbox.selected_kingdom = None;
        sandbox.selected_tile = None;
        sandbox.selected_home = None;
        sandbox.pending_camera_focus = true;
    }

    // Wheel & Trackpad gestures (2-finger scroll pans; pinch/Ctrl+scroll or mouse wheel zooms at cursor)
    let ctrl_or_cmd = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight)
        || keys.pressed(KeyCode::SuperLeft)
        || keys.pressed(KeyCode::SuperRight);

    let mut wheel_zoom_mul = 1.0f32;
    let mut wheel_pan = Vec2::ZERO;
    for ev in wheel.read() {
        match ev.unit {
            MouseScrollUnit::Line => {
                wheel_zoom_mul *= (1.0 - ev.y * 0.14).clamp(0.75, 1.35);
            }
            MouseScrollUnit::Pixel => {
                if ctrl_or_cmd {
                    wheel_zoom_mul *= (1.0 - ev.y * 0.012).clamp(0.75, 1.35);
                } else {
                    wheel_pan += Vec2::new(-ev.x, ev.y);
                }
            }
        }
    }
    if wheel_pan != Vec2::ZERO {
        touch_state.pan_velocity = Vec2::ZERO;
        cam_tf.translation.x += wheel_pan.x * proj.scale * 1.1;
        cam_tf.translation.y += wheel_pan.y * proj.scale * 1.1;
    }

    // + / - keyboard zoom (both snappy tap and smooth hold)
    let mut key_zoom_mul = 1.0f32;
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        key_zoom_mul *= 0.84;
    } else if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        key_zoom_mul *= (1.0 - time.delta_secs() * 1.5).clamp(0.75, 1.0);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        key_zoom_mul *= 1.19;
    } else if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        key_zoom_mul *= (1.0 + time.delta_secs() * 1.5).clamp(1.0, 1.35);
    }

    // Native MacBook two-finger pinch-to-zoom events bridged from DOM wheel/gesture events
    let mut pinch_mul = 1.0f32;
    let mut pinch_cursor: Option<Vec2> = None;
    loop {
        let raw = crate::chat::wb_pop_pinch_zoom();
        if raw.is_empty() {
            break;
        }
        let mut parts = raw.split('\t');
        if let (Some(m_str), Some(x_str), Some(y_str)) =
            (parts.next(), parts.next(), parts.next())
        {
            if let Ok(m) = m_str.parse::<f32>() {
                if m.is_finite() {
                    pinch_mul *= m.clamp(0.25, 4.0);
                }
            }
            if let (Ok(cx), Ok(cy)) = (x_str.parse::<f32>(), y_str.parse::<f32>()) {
                if cx.is_finite() && cy.is_finite() {
                    pinch_cursor = Some(Vec2::new(cx, cy));
                }
            }
        }
    }

    let total_zoom_mul = wheel_zoom_mul * key_zoom_mul * pinch_mul;
    if (total_zoom_mul - 1.0).abs() > 0.0005 {
        touch_state.pan_velocity = Vec2::ZERO;
        let cur_scale = proj.scale;
        let target = cur_scale * total_zoom_mul;
        apply_zoom_at_cursor(
            &mut cam_tf,
            &mut proj,
            camera,
            bounds,
            pinch_cursor.or(cursor_opt),
            target,
        );
    }

    // Pan with WASD / Arrows
    let mut pan = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        pan.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        pan.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        pan.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        pan.x += 1.0;
    }
    if pan != Vec2::ZERO {
        touch_state.pan_velocity = Vec2::ZERO;
        let speed = 560.0 * proj.scale * time.delta_secs();
        cam_tf.translation.x += pan.normalize().x * speed;
        cam_tf.translation.y += pan.normalize().y * speed;
    }

    // Mobile / touchscreen gestures (Google Maps style):
    // - 2 fingers: simultaneous pinch-to-zoom + 2-finger pan locked to the finger midpoint
    // - 1 finger: drag to pan (with gentle inertia on release)
    // - 1 finger short tap: inspect unit / open or exit building
    let dt = time.delta_secs().max(1e-4);
    let active_touches = touch_state.active.clone();
    touch_state.touch_active = !active_touches.is_empty();
    if active_touches.len() >= 2 {
        touch_state.pending_tap = None;
        touch_state.pan_velocity = Vec2::ZERO;
        sandbox.left_drag_origin = None;
        sandbox.left_drag_panning = false;

        let pair = match touch_state.gesture {
            TouchGesture::Pinch { id_a, id_b, prev_dist, prev_mid } => {
                match (touch_state.get_active(id_a), touch_state.get_active(id_b)) {
                    (Some(pa), Some(pb)) => Some(((id_a, pa), (id_b, pb), Some((prev_dist, prev_mid)))),
                    _ => None,
                }
            }
            _ => None,
        };
        let ((id_a, pos_a), (id_b, pos_b), prev_opt) = match pair {
            Some(p) => p,
            None => (active_touches[0], active_touches[1], None),
        };
        let cur_mid = (pos_a + pos_b) * 0.5;
        let cur_dist = pos_a.distance(pos_b).max(1.0);
        if let Some((prev_dist, prev_mid)) = prev_opt {
            let zoom_mul = (prev_dist / cur_dist).clamp(0.5, 2.0);
            if let Some(vp) = camera.logical_viewport_size().filter(|v| v.x > 1.0 && v.y > 1.0) {
                let old_scale = proj.scale;
                let max_scale = (bounds.x / vp.x)
                    .min(bounds.y / vp.y)
                    .min(MAX_OUTDOOR_SCALE)
                    .max(MIN_CAMERA_SCALE);
                let new_scale = (old_scale * zoom_mul).clamp(MIN_CAMERA_SCALE, max_scale);
                // Keep the world point that was under `prev_mid` locked directly under `cur_mid`
                let anchor_x = cam_tf.translation.x + (prev_mid.x - vp.x * 0.5) * old_scale;
                let anchor_y = cam_tf.translation.y + (vp.y * 0.5 - prev_mid.y) * old_scale;
                cam_tf.translation.x = anchor_x - (cur_mid.x - vp.x * 0.5) * new_scale;
                cam_tf.translation.y = anchor_y - (vp.y * 0.5 - cur_mid.y) * new_scale;
                proj.scale = new_scale;
            } else {
                let mid_delta = cur_mid - prev_mid;
                cam_tf.translation.x -= mid_delta.x * proj.scale;
                cam_tf.translation.y += mid_delta.y * proj.scale;
            }
        }
        touch_state.gesture = TouchGesture::Pinch {
            id_a,
            id_b,
            prev_dist: cur_dist,
            prev_mid: cur_mid,
        };
    } else if active_touches.len() == 1 {
        let (id, cur_pos) = active_touches[0];
        match touch_state.gesture {
            TouchGesture::Single {
                id: prev_id,
                start_pos,
                last_pos,
                moved,
                started_on_ui,
            } if prev_id == id => {
                let moved = moved || cur_pos.distance(start_pos) >= 8.0;
                if !started_on_ui {
                    let delta = cur_pos - last_pos;
                    if delta != Vec2::ZERO {
                        cam_tf.translation.x -= delta.x * proj.scale;
                        cam_tf.translation.y += delta.y * proj.scale;
                        let inst_vel = Vec2::new(-delta.x * proj.scale / dt, delta.y * proj.scale / dt);
                        let max_vel = 2200.0 * proj.scale;
                        let next_vel = touch_state.pan_velocity.lerp(inst_vel, 0.45);
                        touch_state.pan_velocity = if next_vel.length() > max_vel {
                            next_vel.normalize() * max_vel
                        } else {
                            next_vel
                        };
                    }
                }
                touch_state.gesture = TouchGesture::Single {
                    id,
                    start_pos,
                    last_pos: cur_pos,
                    moved,
                    started_on_ui,
                };
            }
            TouchGesture::Pinch { .. } => {
                // Lifting from 2 -> 1 finger: treat remaining finger as already moved so releasing won't fire a tap
                touch_state.pan_velocity = Vec2::ZERO;
                touch_state.gesture = TouchGesture::Single {
                    id,
                    start_pos: cur_pos,
                    last_pos: cur_pos,
                    moved: true,
                    started_on_ui: false,
                };
            }
            _ => {
                // Fresh 0 -> 1 press: use exact rect hit-testing (never stale hover flags)
                touch_state.pan_velocity = Vec2::ZERO;
                let start_pos = touch_state
                    .just_pressed
                    .iter()
                    .find(|(tid, _)| *tid == id)
                    .map(|(_, p)| *p)
                    .unwrap_or(cur_pos);
                let started_on_ui = touch_pos_on_button(start_pos);
                let moved = cur_pos.distance(start_pos) >= 8.0;
                if !started_on_ui && cur_pos != start_pos {
                    let delta = cur_pos - start_pos;
                    cam_tf.translation.x -= delta.x * proj.scale;
                    cam_tf.translation.y += delta.y * proj.scale;
                }
                touch_state.gesture = TouchGesture::Single {
                    id,
                    start_pos,
                    last_pos: cur_pos,
                    moved,
                    started_on_ui,
                };
            }
        }
    } else {
        match touch_state.gesture {
            TouchGesture::Single {
                moved: false,
                started_on_ui: false,
                last_pos,
                ..
            } => {
                touch_state.pending_tap = Some(last_pos);
                touch_state.pan_velocity = Vec2::ZERO;
            }
            TouchGesture::None if touch_state.just_pressed.len() == 1 => {
                let (id, start_pos) = touch_state.just_pressed[0];
                if let Some((_, end_pos)) = touch_state.ended_this_frame.iter().find(|(tid, _)| *tid == id) {
                    if end_pos.distance(start_pos) < 12.0
                        && !touch_pos_on_button(start_pos)
                    {
                        touch_state.pending_tap = Some(*end_pos);
                        touch_state.pan_velocity = Vec2::ZERO;
                    }
                }
            }
            _ => {}
        }
        touch_state.gesture = TouchGesture::None;
        if touch_state.pan_velocity.length_squared() > 4.0 {
            cam_tf.translation.x += touch_state.pan_velocity.x * dt;
            cam_tf.translation.y += touch_state.pan_velocity.y * dt;
            let decay = (-9.0 * dt).exp();
            touch_state.pan_velocity *= decay;
        } else {
            touch_state.pan_velocity = Vec2::ZERO;
        }
    }

    // Mouse drag panning (Right/Middle anywhere, or Left-drag in Hand / Space+Drag / Inspect drag)
    let mut drag = Vec2::ZERO;
    for ev in motion.read() {
        drag += ev.delta;
    }

    if !touch_state.touch_active {
        if mouse.just_pressed(MouseButton::Left) && !over_button {
            sandbox.left_drag_origin = cursor_opt;
            sandbox.left_drag_panning = sandbox.pan_mode || keys.pressed(KeyCode::Space);
        }
        if mouse.pressed(MouseButton::Left) && sandbox.left_drag_origin.is_some() {
            if sandbox.pan_mode || keys.pressed(KeyCode::Space) {
                sandbox.left_drag_panning = true;
                if keys.pressed(KeyCode::Space) {
                    sandbox.space_used_for_pan = true;
                }
            } else if sandbox.active_power == GodPower::Inspect && !sandbox.left_drag_panning {
                if let (Some(orig), Some(cur)) = (sandbox.left_drag_origin, cursor_opt) {
                    if orig.distance(cur) >= 6.0 {
                        sandbox.left_drag_panning = true;
                    }
                }
            }
        }

        let left_panning = mouse.pressed(MouseButton::Left) && sandbox.left_drag_panning;
        let right_mid_panning = mouse.pressed(MouseButton::Right) || mouse.pressed(MouseButton::Middle);
        if (left_panning || right_mid_panning) && drag != Vec2::ZERO {
            touch_state.pan_velocity = Vec2::ZERO;
            cam_tf.translation.x -= drag.x * proj.scale;
            cam_tf.translation.y += drag.y * proj.scale;
        }
    }

    follow_locked(time.delta_secs(), &mut sandbox, &mut cam_tf.translation);

    // Never show past the edge of what is on screen (the map outdoors, the room inside a
    // building): zoomed out no further than it filling the window, and the view kept on it, so
    // no blue shows round the outside when dragging (re-checked every frame, so resizing holds)
    if let Some(view) = camera.logical_viewport_size().filter(|v| v.x > 0.0 && v.y > 0.0) {
        proj.scale = proj.scale.min((bounds.x / view.x).min(bounds.y / view.y));
        let half = view * proj.scale * 0.5;
        let max_x = (bounds.x * 0.5 - half.x).max(0.0);
        let max_y = (bounds.y * 0.5 - half.y).max(0.0);
        cam_tf.translation.x = cam_tf.translation.x.clamp(-max_x, max_x);
        // (On a phone the top of a room can come down from under the chat and the bar up there.)
        // Elsewhere, just as far as the bar and the room's sign reach, so what's on the wall behind
        // a counter can be seen.
        let room = crate::buildings::active_expanded_home(&sandbox).is_some();
        let down = if !room { 0.0 } else if is_mobile_vp { half.y * 0.5 } else { 112.0 * proj.scale };
        cam_tf.translation.y = cam_tf.translation.y.clamp(-max_y, max_y + down);
    } else {
        cam_tf.translation.x = cam_tf.translation.x.clamp(-bounds.x * 0.5, bounds.x * 0.5);
        cam_tf.translation.y = cam_tf.translation.y.clamp(-bounds.y * 0.5, bounds.y * 0.5);
    }
    sandbox.zoom_scale = proj.scale;
}

/// How far a press can stray and still be a click, in pixels.
const CLICK_SLOP: f32 = 8.0;

/// Clicking or tapping anywhere off the inspector puts it away. (If the click is on somebody,
/// `map_pointer_input`, which runs next, brings it back to show them.)
pub fn click_off_inspector(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    touch_state: Res<TouchInputState>,
    mut sandbox: ResMut<SandboxRes>,
    mut was_open: Local<bool>,
    // Where a press off the open inspector began, and whose finger it was (none for the mouse)
    mut press: Local<Option<(Option<u64>, Vec2)>>,
) {
    sandbox.inspector_clicked_off = false;
    let cursor = windows.get_single().ok().and_then(|w| w.cursor_position());

    let began = match touch_state.just_pressed.first() {
        Some(&(id, pos)) => Some((Some(id), pos)),
        None if mouse.just_pressed(MouseButton::Left) => cursor.map(|pos| (None, pos)),
        None => None,
    };
    if let Some((who, pos)) = began {
        // (Open before the press, so whatever opens it doesn't shut it again. What's pressed on the
        // inspector itself never comes here: it's the page's, in front of the map.)
        // And whoever has the yellow ring round them loses it, with the inspector open or not.
        *press = was_open.then_some((who, pos));
    }
    // A second finger makes it a pinch
    if touch_state.active.len() > 1 {
        *press = None;
    }
    if let Some((who, from)) = *press {
        let ended = match who {
            Some(id) => touch_state.ended_this_frame.iter().find(|(tid, _)| *tid == id).map(|(_, pos)| *pos),
            None if mouse.just_released(MouseButton::Left) => cursor.or(Some(from)),
            None => None,
        };
        let strayed = match who {
            Some(id) => touch_state.get_active(id),
            None => cursor,
        }
        .is_some_and(|pos| pos.distance(from) >= CLICK_SLOP);
        if strayed {
            *press = None;
        } else if let Some(to) = ended {
            *press = None;
            if to.distance(from) < CLICK_SLOP {
                sandbox.let_go();
                if sandbox.show_inspector {
                    sandbox.show_inspector = false;
                    sandbox.inspector_clicked_off = true;
                }
            }
        }
    }
    *was_open = sandbox.show_inspector || sandbox.selected_unit.is_some() || sandbox.selected_dragon.is_some();
}

/// Maps mouse clicks/drags and touch taps on the open world to GodPower painting or Unit/Kingdom inspection.
pub fn map_pointer_input(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    ui_buttons: Query<&Interaction, With<Button>>,
    mut sandbox: ResMut<SandboxRes>,
    mut touch_state: ResMut<TouchInputState>,
) {
    let over_ui = ui_buttons
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));

    let touch_tap = touch_state.pending_tap.take();
    let is_touch_tap = touch_tap.is_some();

    let clear_drag_if_released = |sandbox: &mut SandboxRes| {
        if !mouse.pressed(MouseButton::Left) {
            sandbox.left_drag_origin = None;
            sandbox.left_drag_panning = false;
        }
    };

    if !is_touch_tap
        && (sandbox.pan_mode
            || keys.pressed(KeyCode::Space)
            || sandbox.left_drag_panning
            || touch_state.touch_active)
    {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    }

    let (Ok(window), Ok((camera, cam_tf))) = (windows.get_single(), camera_q.get_single()) else {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    };

    let Some(cursor) = touch_tap.or_else(|| window.cursor_position()) else {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    };

    // Keep clicks off the toolbars only while they're shown: with them hidden the map runs to
    // the window's edges, and the ways off the map are right at its top and bottom edges.
    let top_guard = if sandbox.show_top_bar { 76.0 } else { 0.0 };
    let bot_guard = if sandbox.show_dock { 126.0 } else { 0.0 };
    if (!is_touch_tap && over_ui)
        || cursor.y < top_guard
        || cursor.y > window.height() - bot_guard
    {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    }

    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    };

    let norm_x = (world_pos.x + WORLD_SPRITE_W * 0.5) / WORLD_SPRITE_W;
    let norm_y = (WORLD_SPRITE_H * 0.5 - world_pos.y) / WORLD_SPRITE_H;
    if !(0.0..1.0).contains(&norm_x) || !(0.0..1.0).contains(&norm_y) {
        sandbox.hover_tile = None;
        clear_drag_if_released(&mut sandbox);
        return;
    }

    let world_x = norm_x * WORLD_W as f32;
    let world_y = norm_y * WORLD_H as f32;
    let gx = (world_x as usize).min(WORLD_W - 1);
    let gy = (world_y as usize).min(WORLD_H - 1);
    sandbox.hover_tile = Some((gx, gy));

    let power = sandbox.active_power;
    if power == GodPower::Inspect {
        // Trigger inspect on clean short click release or touch tap (so drags pan smoothly without inspecting)
        let clean_click = is_touch_tap
            || (mouse.just_released(MouseButton::Left)
                && sandbox.left_drag_origin.is_some()
                && !sandbox.left_drag_panning);
        if clean_click {
            let clicked = (world_pos, time.elapsed_secs());
            // (Whoever's being played is only picked out by a click right on them: beside them is
            // somewhere to go.)
            let me = played_here(&sandbox.world).map(|u| u.id);
            // 0a. Expanded Interior Mode: interact with the full-map room (click residents, or doorway/outside to exit)
            if let Some((ehx, ehy)) = crate::buildings::active_expanded_home(&sandbox) {
                let sz = crate::buildings::expanded_room_size(&sandbox.world, ehx, ehy);
                let half = sz * 0.5;
                // The menu standing on the bar
                if crate::barroom::bar_is_open(&sandbox)
                    && worldbox_core::village::bar::on_menu_board(world_pos.x / sz.x + 0.5, 0.5 - world_pos.y / sz.y)
                {
                    crate::barroom::wb_open_bar_menu();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let guns = crate::barroom::shop_is_open(&sandbox);
                let (rx, ry) = (world_pos.x / sz.x + 0.5, 0.5 - world_pos.y / sz.y);
                if guns && worldbox_core::village::gun_shop::on_price_board(rx, ry) {
                    crate::barroom::wb_open_gun_shop();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let bank = crate::barroom::bank_is_open(&sandbox);
                if bank && worldbox_core::village::bank::on_accounts_board(rx, ry) {
                    crate::barroom::wb_open_bank();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let cars = crate::barroom::cars_are_open(&sandbox);
                if cars && worldbox_core::village::car_lot::on_price_board(rx, ry) {
                    crate::barroom::wb_open_cars();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let grocer = crate::barroom::grocer_is_open(&sandbox);
                if grocer && worldbox_core::village::grocer::on_price_board(rx, ry) {
                    crate::barroom::wb_open_grocer();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if crate::barroom::cafe_is_open(&sandbox) && worldbox_core::village::cafe::on_the_menu(rx, ry) {
                    crate::barroom::wb_open_cafe();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let auction = crate::barroom::auction_is_open(&sandbox);
                if auction && worldbox_core::village::auction::on_lots_board(rx, ry) {
                    crate::barroom::wb_open_auction();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if crate::barroom::land_is_open(&sandbox) && worldbox_core::village::land::on_land_board(rx, ry) {
                    crate::barroom::wb_open_land(-1);
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let lockers = crate::barroom::storage_is_open(&sandbox);
                if lockers && worldbox_core::village::storage::on_rents_board(rx, ry) {
                    crate::barroom::wb_open_storage();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let animals = crate::barroom::pets_are_open(&sandbox);
                if animals && worldbox_core::village::pets::on_price_board(rx, ry) {
                    crate::barroom::wb_open_pets();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // The safe and the chest at home
                let at_home = crate::barroom::home_thing_at(&sandbox, rx, ry);
                if let Some((what @ ("safe" | "chest" | "garage"), house)) = &at_home {
                    crate::barroom::wb_open_home(what, house);
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // Check indoor residents inside this room first
                let mut hit_indoor: Option<(u32, Option<u32>)> = None;
                let mut best_in_d2 = 16.0f32 * 16.0f32;
                for u in &sandbox.world.units {
                    if u.inside_home == Some((ehx, ehy)) {
                        let pos = crate::buildings::indoor_unit_world_pos_for_sandbox(
                            &sandbox,
                            ehx,
                            ehy,
                            u.home_room_x,
                            u.home_room_y,
                        );
                        let d2 = pos.distance_squared(world_pos);
                        if d2 <= best_in_d2 && (me != Some(u.id) || d2 <= 10.0 * 10.0) {
                            best_in_d2 = d2;
                            hit_indoor = Some((u.id, u.kingdom_id));
                        }
                    }
                }
                if let Some((uid, uk)) = hit_indoor {
                    sandbox.selected_dragon = None;
                    sandbox.selected_unit = Some(uid);
                    sandbox.selected_home = Some((ehx, ehy));
                    sandbox.selected_tile = Some((ehx, ehy));
                    sandbox.selected_kingdom = uk;
                    sandbox.show_inspector = true;
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // What's up on the wall at home, and a piano, for whoever's being played to play
                if let Some((line, theirs)) = crate::barroom::hung_at(&sandbox, rx, ry) {
                    match theirs {
                        Some(house) => crate::barroom::wb_open_home("walls", &house),
                        None => crate::barroom::wb_toast(&line),
                    }
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if me.is_some() && crate::barroom::piano_at(&sandbox, rx, ry) {
                    crate::barroom::wb_open_music("piano");
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // The guns on the wall are for sale too
                if guns && worldbox_core::village::gun_shop::on_gun_wall(rx, ry) {
                    crate::barroom::wb_open_gun_shop();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // And the vault door says what's kept behind it
                if bank && worldbox_core::village::bank::on_vault(rx, ry) {
                    crate::barroom::wb_open_bank();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // The cars in the showroom are what Dave's selling
                if cars && worldbox_core::village::car_lot::on_a_car(rx, ry) {
                    crate::barroom::wb_open_cars();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // The shelves are full of what Gwen sells, and what's up for auction is on the stands
                if grocer && worldbox_core::village::grocer::on_the_shelves(rx, ry) {
                    crate::barroom::wb_open_grocer();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if auction && worldbox_core::village::auction::on_a_stand(rx, ry) {
                    crate::barroom::wb_open_auction();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if lockers && worldbox_core::village::storage::on_a_locker(rx, ry) {
                    crate::barroom::wb_open_storage();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                if animals && worldbox_core::village::pets::on_a_pen(rx, ry) {
                    crate::barroom::wb_open_pets();
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // At home, the furniture's there to be used
                if let Some((what, house)) = &at_home {
                    crate::barroom::wb_open_home(what, house);
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                // At the casinos, the machines and tables are there to be played
                if let Some(game) = crate::barroom::casino_game_at(&sandbox, rx, ry) {
                    crate::barroom::wb_open_casino(game);
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                let outside_room = world_pos.x.abs() > half.x || world_pos.y.abs() > half.y;
                let room_x = world_pos.x / sz.x + 0.5;
                let room_y = 0.5 - world_pos.y / sz.y;
                let clicked_doorway = room_y >= 0.92 && (room_x - 0.5).abs() <= 0.08;
                if me.is_some() && clicked_doorway && !outside_room {
                    send(&mut sandbox, "out", (0.0, 0.0), clicked);
                } else if outside_room || clicked_doorway {
                    sandbox.selected_home = None;
                } else if me.is_some() && !sandbox.inspector_clicked_off {
                    // Anywhere else on the floor, they walk over to it. (A click that's put the
                    // inspector away has done what it was for.)
                    send(&mut sandbox, "across", (room_x, room_y), clicked);
                }
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 0. Check flying or sleeping dragons first
            if let Some(did) = sandbox.world.find_dragon_near(world_x, world_y, 3.8) {
                sandbox.selected_dragon = Some(did);
                sandbox.selected_unit = None;
                sandbox.selected_home = None;
                sandbox.selected_kingdom = None;
                sandbox.selected_tile = None;
                sandbox.show_inspector = true;
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 1. Check if clicking a resident currently visible inside an open cutaway home
            let mut hit_indoor: Option<(u32, (usize, usize), Option<u32>)> = None;
            let mut best_in_d2 = 8.5f32 * 8.5f32;
            for u in &sandbox.world.units {
                if let Some((hx, hy)) = u.inside_home {
                    if crate::buildings::is_home_open(&sandbox, hx, hy) {
                        let pos = crate::buildings::indoor_unit_world_pos_for_world(
                            &sandbox.world,
                            hx,
                            hy,
                            u.home_room_x,
                            u.home_room_y,
                        );
                        let d2 = pos.distance_squared(world_pos);
                        if d2 <= best_in_d2 {
                            best_in_d2 = d2;
                            hit_indoor = Some((u.id, (hx, hy), u.kingdom_id));
                        }
                    }
                }
            }

            if let Some((uid, (hx, hy), uk)) = hit_indoor {
                sandbox.selected_dragon = None;
                sandbox.selected_unit = Some(uid);
                sandbox.selected_home = Some((hx, hy));
                sandbox.selected_tile = Some((hx, hy));
                let owner = sandbox.world.owner[sandbox.world.idx(hx, hy)];
                sandbox.selected_kingdom = if owner != 0 { Some(owner) } else { uk };
                sandbox.show_inspector |= sandbox.inspector_clicked_off;
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 2. Check outdoor units
            let mut hit_outdoor: Option<(u32, Option<u32>)> = None;
            let mut best_out_d2 = 2.8f32 * 2.8f32;
            for u in &sandbox.world.units {
                if u.inside_home.is_some() {
                    continue;
                }
                let d2 = (u.x - world_x).powi(2) + (u.y - world_y).powi(2);
                if d2 <= best_out_d2 && (me != Some(u.id) || d2 <= 1.1 * 1.1) {
                    best_out_d2 = d2;
                    hit_outdoor = Some((u.id, u.kingdom_id));
                }
            }

            if let Some((uid, uk)) = hit_outdoor {
                sandbox.selected_dragon = None;
                sandbox.selected_unit = Some(uid);
                sandbox.selected_home = None;
                sandbox.selected_tile = Some((gx, gy));
                let owner = sandbox.world.owner[sandbox.world.idx(gx, gy)];
                sandbox.selected_kingdom = if owner != 0 { Some(owner) } else { uk };
                sandbox.show_inspector |= sandbox.inspector_clicked_off;
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 2a. Where the highway or a trail runs off the edge of the map: clicking there goes
            //     through to the world on the other side (an empty one off that edge of town,
            //     or back to town from one).
            let here = worldbox_core::village::Spot::from_world_id(&wb_current_world_id());
            if let Some((to, meet)) = worldbox_core::village::way_out(here, gx, gy) {
                if wb_take_way_out(to.slug().unwrap_or(""), !here.is_town()) {
                    sandbox.selected_home = None;
                    sandbox.selected_unit = None;
                    sandbox.selected_dragon = None;
                    sandbox.selected_tile = None;
                    let left_seed = sandbox.world.seed;
                    sandbox.pending_arrival = Some((meet, time.elapsed_secs_f64(), None, left_seed));
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
            }

            // 2a'. The sign on a lot of land: Walt's board, at that lot.
            if let Some(p) = worldbox_core::village::land::sign_near(&sandbox.world, world_x, world_y) {
                crate::barroom::wb_open_land(p.code as i32);
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 2b. Check clickable AI-created Custom Houses (with cutaway interior_art)
            let mut hit_custom_house: Option<(usize, usize)> = None;
            let mut best_ch_d2 = f32::MAX;
            for cs in &sandbox.world.custom_structures {
                if cs.interior_art.is_empty() {
                    continue;
                }
                let is_open = crate::buildings::is_home_open(&sandbox, cs.x, cs.y);
                let (center, sz) = crate::buildings::custom_structure_world_bounds(cs, is_open);
                let half = sz * 0.54;
                if (world_pos.x - center.x).abs() <= half.x
                    && (world_pos.y - center.y).abs() <= half.y
                {
                    let d2 = world_pos.distance_squared(center);
                    if d2 < best_ch_d2 {
                        best_ch_d2 = d2;
                        hit_custom_house = Some((cs.x, cs.y));
                    }
                }
            }

            if let Some((hx, hy)) = hit_custom_house {
                // Locked, there's no seeing in
                if sandbox.selected_home != Some((hx, hy)) {
                    if let Some(whose) = crate::barroom::locked_to_view(&sandbox.world, (hx, hy), &crate::barroom::wb_played_name()) {
                        let name = sandbox.world.custom_house_at(hx, hy).map_or("It".to_string(), |c| c.name.clone());
                        crate::barroom::wb_toast(&format!("{name} is locked. Only {whose} can open it."));
                        clear_drag_if_released(&mut sandbox);
                        return;
                    }
                    if sent_in(&mut sandbox, (hx, hy), clicked) {
                        clear_drag_if_released(&mut sandbox);
                        return;
                    }
                }
                sandbox.selected_dragon = None;
                sandbox.selected_tile = Some((hx, hy));
                if sandbox.selected_home == Some((hx, hy)) {
                    // Clicking an already-open custom house closes its roof back to exterior
                    sandbox.selected_home = None;
                    sandbox.selected_unit = None;
                } else {
                    sandbox.selected_home = Some((hx, hy));
                    // (Nobody in there's been picked out yet.)
                    sandbox.selected_unit = None;
                }
                let owner = sandbox.world.owner[sandbox.world.idx(hx, hy)];
                sandbox.selected_kingdom = if owner != 0 { Some(owner) } else { None };
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 3. Check giant 10x buildings (pixel bounds around building_world_center)
            let mut hit_building: Option<(usize, usize, worldbox_core::BuildingKind)> = None;
            let mut best_bd2 = f32::MAX;
            for ny in (gy as isize - 5).max(0)..=(gy as isize + 5).min(WORLD_H as isize - 1) {
                for nx in (gx as isize - 5).max(0)..=(gx as isize + 5).min(WORLD_W as isize - 1) {
                    let bx = nx as usize;
                    let by = ny as usize;
                    let bkind = sandbox.world.buildings[by * WORLD_W + bx];
                    if !bkind.is_large_building() {
                        continue;
                    }
                    let center = crate::buildings::building_world_center(bx, by, bkind);
                    let half = crate::buildings::building_world_size(bkind) * 0.54;
                    if (world_pos.x - center.x).abs() <= half.x
                        && (world_pos.y - center.y).abs() <= half.y
                    {
                        let d2 = world_pos.distance_squared(center);
                        if d2 < best_bd2 {
                            best_bd2 = d2;
                            hit_building = Some((bx, by, bkind));
                        }
                    }
                }
            }

            if let Some((bx, by, bkind)) = hit_building {
                if bkind.is_enterable() && sent_in(&mut sandbox, (bx, by), clicked) {
                    clear_drag_if_released(&mut sandbox);
                    return;
                }
                sandbox.selected_dragon = None;
                sandbox.selected_tile = Some((bx, by));
                let owner = sandbox.world.owner[sandbox.world.idx(bx, by)];
                if bkind.is_enterable() {
                    sandbox.selected_home = Some((bx, by));
                    let residents = sandbox.world.units_in_home(bx, by);
                    let first_uid = residents.first().copied();
                    sandbox.selected_unit = None;
                    sandbox.selected_kingdom = if owner != 0 {
                        Some(owner)
                    } else {
                        first_uid.and_then(|id| {
                            sandbox
                                .world
                                .units
                                .iter()
                                .find(|u| u.id == id)
                                .and_then(|u| u.kingdom_id)
                        })
                    };
                } else {
                    sandbox.selected_home = None;
                    sandbox.selected_unit = None;
                    sandbox.selected_kingdom = (owner != 0).then_some(owner);
                }
                clear_drag_if_released(&mut sandbox);
                return;
            }

            // 4. Plain terrain tile
            sandbox.selected_dragon = None;
            sandbox.selected_unit = None;
            sandbox.selected_home = None;
            sandbox.selected_tile = Some((gx, gy));
            let owner = sandbox.world.owner[sandbox.world.idx(gx, gy)];
            sandbox.selected_kingdom = (owner != 0).then_some(owner);
            // Whoever's being played walks there.
            if me.is_some() && !sandbox.inspector_clicked_off {
                send(&mut sandbox, "to", (world_x, world_y), clicked);
            }
        }
        clear_drag_if_released(&mut sandbox);
        return;
    }

    let is_single_click_power = matches!(
        power,
        GodPower::Meteor
            | GodPower::Lightning
            | GodPower::SpiteWar
            | GodPower::SupplyCrate
            | GodPower::SpawnDragon
    );

    let trigger = if is_single_click_power {
        mouse.just_pressed(MouseButton::Left)
    } else {
        mouse.just_pressed(MouseButton::Left)
            || (mouse.pressed(MouseButton::Left) && sandbox.paint_cooldown <= 0.0)
    };

    if trigger {
        let radius = sandbox.brush_radius;
        sandbox.world.apply_power(power, gx, gy, radius);
        sandbox.mark_terrain_dirty();
        sandbox.paint_cooldown = 0.04;
    }

    clear_drag_if_released(&mut sandbox);
}
