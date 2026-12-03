use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use worldbox_core::{GodPower, World, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

/// Camera pan (WASD / Arrows / Right-drag / Middle-drag), zoom (Mouse wheel / +/-),
/// and quick hotkeys (Space = pause, 1/2/3 = speed, B = borders, G = new world).
pub fn camera_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: EventReader<MouseWheel>,
    mut motion: EventReader<MouseMotion>,
    mut sandbox: ResMut<SandboxRes>,
    mut cam_q: Query<(&mut Transform, &mut OrthographicProjection), With<Camera2d>>,
) {
    let Ok((mut cam_tf, mut proj)) = cam_q.get_single_mut() else {
        return;
    };

    // Keyboard shortcuts
    if keys.just_pressed(KeyCode::Space) {
        sandbox.sim_speed = if sandbox.sim_speed == 0 { 1 } else { 0 };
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
        sandbox.world = World::generate(sandbox.seed_counter);
        sandbox.selected_unit = None;
        sandbox.selected_kingdom = None;
        sandbox.selected_tile = None;
    }

    // Zoom with wheel or +/-
    let mut zoom_delta = 0.0f32;
    for ev in wheel.read() {
        zoom_delta -= ev.y.signum() * 0.12;
    }
    if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        zoom_delta -= time.delta_secs() * 1.4;
    }
    if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        zoom_delta += time.delta_secs() * 1.4;
    }
    if zoom_delta != 0.0 {
        proj.scale = (proj.scale * (1.0 + zoom_delta)).clamp(0.24, 1.45);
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
        let speed = 420.0 * proj.scale * time.delta_secs();
        cam_tf.translation.x += pan.normalize().x * speed;
        cam_tf.translation.y += pan.normalize().y * speed;
    }

    // Pan with Right or Middle mouse drag
    let mut drag = Vec2::ZERO;
    for ev in motion.read() {
        drag += ev.delta;
    }
    if (mouse.pressed(MouseButton::Right) || mouse.pressed(MouseButton::Middle)) && drag != Vec2::ZERO
    {
        cam_tf.translation.x -= drag.x * proj.scale;
        cam_tf.translation.y += drag.y * proj.scale;
    }

    // Keep camera reasonably anchored near the world
    cam_tf.translation.x = cam_tf.translation.x.clamp(-WORLD_SPRITE_W * 0.55, WORLD_SPRITE_W * 0.55);
    cam_tf.translation.y = cam_tf.translation.y.clamp(-WORLD_SPRITE_H * 0.55, WORLD_SPRITE_H * 0.55);
}

/// Maps mouse clicks/drags on the open world to GodPower painting or Unit/Kingdom inspection.
pub fn map_pointer_input(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    ui_interactions: Query<&Interaction, With<Node>>,
    mut sandbox: ResMut<SandboxRes>,
) {
    // Ignore pointer over any interactive UI button/panel
    let over_ui = ui_interactions
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));

    let (Ok(window), Ok((camera, cam_tf))) = (windows.get_single(), camera_q.get_single()) else {
        sandbox.hover_tile = None;
        return;
    };

    let Some(cursor) = window.cursor_position() else {
        sandbox.hover_tile = None;
        return;
    };

    // Guard top HUD & bottom dock safe zones so clicking dock never paints terrain underneath
    if over_ui || cursor.y < 60.0 || cursor.y > window.height() - 130.0 {
        sandbox.hover_tile = None;
        return;
    }

    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else {
        sandbox.hover_tile = None;
        return;
    };

    let norm_x = (world_pos.x + WORLD_SPRITE_W * 0.5) / WORLD_SPRITE_W;
    let norm_y = (WORLD_SPRITE_H * 0.5 - world_pos.y) / WORLD_SPRITE_H;
    if !(0.0..1.0).contains(&norm_x) || !(0.0..1.0).contains(&norm_y) {
        sandbox.hover_tile = None;
        return;
    }

    let gx = ((norm_x * WORLD_W as f32) as usize).min(WORLD_W - 1);
    let gy = ((norm_y * WORLD_H as f32) as usize).min(WORLD_H - 1);
    sandbox.hover_tile = Some((gx, gy));

    let power = sandbox.active_power;
    let is_single_click_power = matches!(
        power,
        GodPower::Inspect
            | GodPower::Meteor
            | GodPower::Lightning
            | GodPower::SpiteWar
            | GodPower::SupplyCrate
            | GodPower::BuildBarracks
            | GodPower::BuildCannonTower
            | GodPower::BuildWizardTower
            | GodPower::BuildArcherTower
            | GodPower::BuildHealingShrine
    );

    let trigger = if is_single_click_power {
        mouse.just_pressed(MouseButton::Left)
    } else {
        mouse.just_pressed(MouseButton::Left)
            || (mouse.pressed(MouseButton::Left) && sandbox.paint_cooldown <= 0.0)
    };

    if !trigger {
        return;
    }

    if power == GodPower::Inspect {
        let uid = sandbox.world.find_unit_near(gx as f32 + 0.5, gy as f32 + 0.5, 4.0);
        sandbox.selected_unit = uid;
        sandbox.selected_tile = Some((gx, gy));
        let owner = sandbox.world.owner[sandbox.world.idx(gx, gy)];
        sandbox.selected_kingdom = if owner != 0 {
            Some(owner)
        } else {
            uid.and_then(|id| {
                sandbox
                    .world
                    .units
                    .iter()
                    .find(|u| u.id == id)
                    .and_then(|u| u.kingdom_id)
            })
        };
        return;
    }

    let radius = sandbox.brush_radius;
    sandbox.world.apply_power(power, gx, gy, radius);
    sandbox.paint_cooldown = match power {
        GodPower::SpawnHuman
        | GodPower::SpawnElf
        | GodPower::SpawnOrc
        | GodPower::SpawnDwarf => 0.16,
        _ => 0.04,
    };
}
