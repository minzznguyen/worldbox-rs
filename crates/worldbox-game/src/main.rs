mod ambient;
mod barroom;
mod buildings;
mod chat;
mod coast;
mod coast_life;
mod critters;
mod dragons;
mod ghost;
mod input;
mod inspect;
mod local;
mod lots;
mod names;
mod camp;
mod camp_left;
mod summer_camp;
mod cars;
mod casino;
mod ski;
mod nephilim;
mod night;
mod persist;
mod pets;
mod pixel_art;
mod quest;
mod render;
mod smoke;
mod music;
mod walls;
mod strangers;
mod sprites;
mod ui;

use bevy::prelude::*;
use worldbox_core::{GodPower, World, WorldGenConfig};

#[derive(Debug, Clone)]
pub struct WorldTheme {
    pub config: WorldGenConfig,
    pub deep_water: [u8; 3],
    pub shallow_water: [u8; 3],
    pub sand: [u8; 3],
    pub plains: [u8; 3],
    pub forest: [u8; 3],
    pub hills: [u8; 3],
    pub mountain: [u8; 3],
    pub accent: [u8; 3],
    pub bg_clear: [u8; 3],
}

impl WorldTheme {
    pub fn classic() -> Self {
        Self {
            config: WorldGenConfig::classic(),
            // Northern California coast: cool Pacific blues, grey-tan beach sand,
            // muted coastal grass (golden in summer patches), deep redwood green
            deep_water: [22, 60, 96],
            shallow_water: [46, 106, 140],
            sand: [204, 192, 160],
            plains: [104, 152, 72],
            forest: [40, 92, 50],
            hills: [134, 128, 116],
            mountain: [108, 102, 98],
            accent: [240, 246, 252],
            bg_clear: [14, 28, 46],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerTab {
    World,
    Life,
    Disasters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraCommand {
    ZoomIn,
    ZoomOut,
    ResetZoom,
    FitWorld,
}

#[derive(Resource)]
pub struct SandboxRes {
    pub world: World,
    pub theme: WorldTheme,
    pub theme_line: String,
    pub sim_speed: u32, // 0 = paused, 1, 3, 8
    pub tick_accum: f32,
    pub show_borders: bool,
    pub active_tab: PowerTab,
    pub active_power: GodPower,
    pub brush_radius: i32,
    pub hover_tile: Option<(usize, usize)>,
    pub selected_unit: Option<u32>,
    pub selected_dragon: Option<u32>,
    pub selected_kingdom: Option<u32>,
    pub selected_tile: Option<(usize, usize)>,
    pub selected_home: Option<(usize, usize)>,
    pub peek_all_homes: bool,
    pub seed_counter: u64,
    pub paint_cooldown: f32,
    pub show_top_bar: bool,
    /// The page is showing the World Chat (and so what's being said is shown over their heads).
    pub show_chat: bool,
    pub show_inspector: bool,
    /// Whoever the character being played hasn't met yet.
    pub strangers: strangers::Strangers,
    pub show_dock: bool,
    /// The inspector was open until this very click, which was off it.
    pub inspector_clicked_off: bool,
    /// Where whoever's being played was last sent by a click, and when that was (seconds).
    pub sent_to: Option<(Vec2, f32)>,
    pub pan_mode: bool,
    pub zoom_scale: f32,
    pub pending_camera_focus: bool,
    pub pending_camera_cmd: Option<CameraCommand>,
    pub pending_focus_unit: Option<String>,
    /// Somebody the camera's locked onto: it goes along with them whenever they move.
    pub lock: Option<input::Lock>,
    /// Point the camera here (world units), to somebody in a room.
    pub pending_focus_tile: Option<Vec2>,
    /// After taking a way off the map: where to meet you in the other world (`"<area>|town"` or
    /// `"<area>|area"`), when it was asked for and when the other world first showed (seconds),
    /// and the seed of the world you left (a new seed means the other world is here).
    pub pending_arrival: Option<((usize, usize), f64, Option<f64>, u64)>,
    pub left_drag_origin: Option<Vec2>,
    pub left_drag_panning: bool,
    pub space_used_for_pan: bool,
    pub saved_outdoor_cam: Option<(f32, f32, f32)>,
    pub active_interior_home: Option<(usize, usize)>,
    /// Bumped only when full world snapshots or terrain/structure mutations occur (never on position-only UnitDeltas).
    pub terrain_revision: u64,
}

impl SandboxRes {
    /// Nobody's picked out any more, and the yellow ring goes from round them.
    pub fn let_go(&mut self) {
        self.selected_unit = None;
        self.selected_dragon = None;
    }

    #[inline]
    pub fn mark_terrain_dirty(&mut self) {
        self.terrain_revision = self.terrain_revision.wrapping_add(1);
    }
}

impl Default for SandboxRes {
    fn default() -> Self {
        let theme = WorldTheme::classic();
        Self {
            world: World::generate_empty_with_config(2026, &theme.config),
            theme,
            theme_line: String::new(),
            sim_speed: 1,
            tick_accum: 0.0,
            show_borders: true,
            active_tab: PowerTab::Life,
            active_power: GodPower::Inspect,
            brush_radius: 4,
            hover_tile: None,
            selected_unit: None,
            selected_dragon: None,
            selected_kingdom: None,
            selected_tile: None,
            selected_home: None,
            peek_all_homes: false,
            seed_counter: 2026,
            paint_cooldown: 0.0,
            show_top_bar: false,
            show_chat: true,
            show_inspector: false,
            strangers: Default::default(),
            show_dock: false,
            inspector_clicked_off: false,
            sent_to: None,
            pan_mode: false,
            zoom_scale: 0.58,
            pending_camera_focus: true,
            pending_camera_cmd: None,
            pending_focus_unit: None,
            lock: None,
            pending_focus_tile: None,
            pending_arrival: None,
            left_drag_origin: None,
            left_drag_panning: false,
            space_used_for_pan: false,
            saved_outdoor_cam: None,
            active_interior_home: None,
            terrain_revision: 1,
        }
    }
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.055, 0.11, 0.18)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "WorldBox — Rust & Bevy God Simulator".into(),
                        canvas: Some("#bevy-canvas".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_resource::<SandboxRes>()
        .init_resource::<coast::CoastScene>()
        .init_resource::<cars::Cars>()
        .init_resource::<pets::Pets>()
        .init_resource::<smoke::Smoke>()
        .init_resource::<music::Music>()
        .init_resource::<walls::Walls>()
        .init_resource::<lots::Lots>()
        .init_resource::<lots::Signs>()
        .init_resource::<summer_camp::SummerScene>()
        .init_resource::<ghost::GhostScene>()
        .init_resource::<chat::ChatRes>()
        .init_resource::<night::NightSky>()
        .init_resource::<persist::PersistRes>()
        .init_resource::<local::LocalTown>()
        .init_resource::<buildings::CustomStructurePool>()
        .init_resource::<buildings::WorldItemPool>()
        .init_resource::<buildings::WorldFxPool>()
        .init_resource::<buildings::TreeVisualPool>()
        .init_resource::<buildings::DecorVisualPool>()
        .init_resource::<buildings::ExpandedInteriorRes>()
        .init_resource::<ambient::DustTracker>()
        .init_resource::<ambient::BuildingAmbiencePool>()
        .init_resource::<ambient::IndoorAmbiencePool>()
        .init_resource::<input::TouchInputState>()
        .add_systems(
            Startup,
            (
                render::setup_world_canvas,
                buildings::setup_building_sprites,
                buildings::setup_tree_sprites,
                buildings::setup_decor_sprites,
                ambient::setup_ambient_world,
                sprites::setup_unit_sprites,
                dragons::setup_dragon_sprites,
                ui::setup_ui,
                chat::spawn_floating_bubble,
                critters::setup_critters,
                nephilim::setup_nephilim,
                night::setup_night,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    input::sync_touch_input,
                    ui::handle_ui_buttons,
                    chat::poll_world_theme,
                    persist::poll_authoritative_frame,
                    persist::poll_world_restore,
                    persist::poll_live_agent_sync,
                    input::camera_controls,
                    input::click_off_inspector,
                    input::map_pointer_input,
                    local::local_commands,
                    step_simulation,
                    local::local_step,
                    local::local_publish,
                    persist::drive_world_autosave,
                    (input::keep_to_where_they_are, strangers::see_who_is_known, chat::drive_civilian_chat).chain(),
                )
                    .chain(),
                (
                    render::update_world_texture,
                    buildings::sync_building_sprites,
                    buildings::sync_tree_sprites,
                    buildings::sync_decor_sprites,
                    ambient::animate_tree_sway,
                    buildings::sync_custom_structures,
                    ambient::sync_building_ambience,
                    buildings::sync_expanded_interior,
                    ambient::sync_indoor_ambience,
                    buildings::sync_world_items,
                    (sprites::sync_unit_sprites, cars::sync_cars, pets::sync_pets, smoke::sync_smoke, music::sync_music, walls::sync_walls, buildings::show_padlocks, names::fit_names).chain(),
                    ambient::animate_world_ambience,
                    buildings::sync_world_fx,
                    dragons::sync_dragon_sprites,
                    critters::spawn_critters,
                    critters::animate_critters,
                    (
                        nephilim::sync_crater,
                        camp::sync_camp,
                        lots::sync_lots,
                        lots::sync_signs,
                        casino::sync_casino,
                        ski::sync_ski,
                        ski::paint_mountain,
                        coast::sync_coast,
                        coast::paint_coast,
                        summer_camp::sync_summer,
                        summer_camp::paint_summer,
                        ghost::sync_ghost,
                    )
                        .chain(),
                    (
                        nephilim::animate_nephilim,
                        camp::drift_mist,
                        casino::animate_casino,
                        ski::animate_ski,
                        coast::move_the_sea,
                        coast_life::live_on_the_coast,
                        summer_camp::stir_the_camp,
                        ghost::stir_ghost,
                        night::fall_of_night,
                    )
                        .chain(),
                    render::draw_effects_and_gizmos,
                    quest::sync_quest_signs,
                )
                    .chain(),
                (
                    chat::position_floating_bubble,
                    ui::sync_hud,
                    ui::send_world_chat,
                    inspect::sync_inspector,
                    ui::sync_zoom_label,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
}

fn step_simulation(time: Res<Time>, mut sandbox: ResMut<SandboxRes>) {
    let dt = time.delta_secs().min(0.1);
    sandbox.world.advance_blasts(dt);
    if sandbox.paint_cooldown > 0.0 {
        sandbox.paint_cooldown = (sandbox.paint_cooldown - dt).max(0.0);
    }

    // Authoritative server mode: browser is a read-only live camera (no local simulation ticks)
    if !persist::is_authoritative_mode() {
        if sandbox.world.victory.is_some() {
            sandbox.sim_speed = 0;
            return;
        }

        if sandbox.sim_speed == 0 {
            return;
        }

        // 20 base ticks/sec at 1x, scaling cleanly to 3x and 8x
        let step_dt = 1.0 / (20.0 * sandbox.sim_speed as f32);
        sandbox.tick_accum += dt;
        let mut steps = 0;
        while sandbox.tick_accum >= step_dt && steps < 10 {
            sandbox.world.tick();
            sandbox.tick_accum -= step_dt;
            steps += 1;
            if sandbox.world.victory.is_some() {
                sandbox.sim_speed = 0;
                break;
            }
        }
        if steps > 0 {
            sandbox.mark_terrain_dirty();
        }
        if steps == 10 {
            sandbox.tick_accum = 0.0;
        }
    }

    // Clear stale selected unit or dragon if deceased
    if let Some(uid) = sandbox.selected_unit {
        if !sandbox.world.units.iter().any(|u| u.id == uid) {
            sandbox.selected_unit = None;
        }
    }
    if let Some(did) = sandbox.selected_dragon {
        if !sandbox.world.dragons.iter().any(|d| d.id == did) {
            sandbox.selected_dragon = None;
        }
    }
}
