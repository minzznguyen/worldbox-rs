mod buildings;
mod chat;
mod dragons;
mod input;
mod persist;
mod pixel_art;
mod render;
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
            deep_water: [20, 68, 118],
            shallow_water: [44, 128, 184],
            sand: [232, 208, 136],
            plains: [94, 168, 68],
            forest: [54, 126, 52],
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
    pub show_chat: bool,
    pub show_inspector: bool,
    pub show_dock: bool,
    pub pan_mode: bool,
    pub zoom_scale: f32,
    pub pending_camera_focus: bool,
    pub pending_camera_cmd: Option<CameraCommand>,
    pub pending_focus_unit: Option<String>,
    pub left_drag_origin: Option<Vec2>,
    pub left_drag_panning: bool,
    pub space_used_for_pan: bool,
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
            show_top_bar: true,
            show_chat: true,
            show_inspector: true,
            show_dock: true,
            pan_mode: false,
            zoom_scale: 0.58,
            pending_camera_focus: true,
            pending_camera_cmd: None,
            pending_focus_unit: None,
            left_drag_origin: None,
            left_drag_panning: false,
            space_used_for_pan: false,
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
        .init_resource::<chat::ChatRes>()
        .init_resource::<persist::PersistRes>()
        .init_resource::<buildings::CustomStructurePool>()
        .init_resource::<buildings::WorldItemPool>()
        .init_resource::<ui::InventoryUiRes>()
        .add_systems(
            Startup,
            (
                render::setup_world_canvas,
                buildings::setup_building_sprites,
                sprites::setup_unit_sprites,
                dragons::setup_dragon_sprites,
                ui::setup_ui,
                chat::spawn_floating_bubble,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    ui::handle_ui_buttons,
                    chat::poll_world_theme,
                    persist::poll_authoritative_frame,
                    persist::poll_world_restore,
                    persist::poll_live_agent_sync,
                    input::camera_controls,
                    input::map_pointer_input,
                    step_simulation,
                    persist::drive_world_autosave,
                    chat::drive_civilian_chat,
                )
                    .chain(),
                (
                    render::update_world_texture,
                    buildings::sync_building_sprites,
                    buildings::sync_custom_structures,
                    buildings::sync_world_items,
                    sprites::sync_unit_sprites,
                    dragons::sync_dragon_sprites,
                    render::draw_effects_and_gizmos,
                    chat::position_floating_bubble,
                    ui::sync_hud,
                    ui::sync_minecraft_inventory,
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
