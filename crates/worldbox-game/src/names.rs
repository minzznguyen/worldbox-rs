//! The names over people's heads, and under their pets and cars: a steady, readable size on the
//! screen however close the view is, indoors and out, and never bigger beside whoever's it is than
//! they are out on the street from further off.

use bevy::prelude::*;

/// How tall the letters are on the screen, up close. (They're drawn this big too, so they're crisp.)
const TEXT_PX: f32 = 12.0;
/// The most of the world a name takes up: how big its letters' pixels are beside somebody drawn at
/// their size out of doors.
const MOST: f32 = 0.5625;
/// How tall the dark strip behind a name is, and how much of it there is to a letter, at its biggest.
const STRIP: f32 = 9.5;
const LETTER: f32 = 4.4;

/// A name, and where it stays put against whoever's it is: the bottom of one that's overhead, the
/// top of one that's underneath.
#[derive(Component)]
pub struct NameTag {
    edge: f32,
    overhead: bool,
}

/// Puts a name on something, with the middle of it at `y` when it's at its biggest.
pub fn tag(parent: &mut ChildBuilder, name: &str, y: f32, lift: f32) {
    let wide = (name.chars().count().max(2) as f32 * LETTER + 6.0).max(20.0);
    let overhead = y > 0.0;
    let edge = if overhead { y - STRIP / 2.0 } else { y + STRIP / 2.0 };
    parent.spawn((NameTag { edge, overhead }, Transform::from_xyz(0.0, y, lift), Visibility::Inherited)).with_children(|t| {
        t.spawn((Sprite { color: Color::srgba(0.11, 0.12, 0.15, 0.82), custom_size: Some(Vec2::new(wide, STRIP)), ..default() }, Transform::default()));
        t.spawn((
            Text2d::new(name.to_string()),
            TextFont { font_size: TEXT_PX, ..default() },
            TextColor(Color::srgb(0.99, 0.96, 0.86)),
            // (Just over the strip, however thin whoever's it is has been pressed.)
            Transform::from_xyz(0.0, 0.2, 0.02).with_scale(Vec3::splat(MOST)),
        ));
    });
}

/// How much of its biggest a name's shown at, on something drawn at `size` with `zoom` of the world
/// to each of the screen's pixels.
fn shown_at(size: f32, zoom: f32) -> f32 {
    (zoom / (MOST * size.max(0.01))).min(1.0)
}

/// Keeps every name the same size on the screen as the view goes in and out.
pub fn fit_names(
    camera: Query<&OrthographicProjection, With<Camera2d>>,
    whose: Query<&Transform, Without<NameTag>>,
    mut tags: Query<(&NameTag, &Parent, &mut Transform)>,
) {
    let Ok(view) = camera.get_single() else { return };
    for (tag, parent, mut at) in &mut tags {
        let Ok(on) = whose.get(parent.get()) else { continue };
        let k = shown_at(on.scale.x.abs(), view.scale);
        let half = STRIP / 2.0 * k;
        let (scale, y) = (Vec3::new(k, k, 1.0), if tag.overhead { tag.edge + half } else { tag.edge - half });
        if at.scale != scale || at.translation.y != y {
            at.scale = scale;
            at.translation.y = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_no_bigger_on_the_screen_indoors_than_out() {
        let letters = |size: f32, zoom: f32| TEXT_PX * MOST * size * shown_at(size, zoom) / zoom;
        let indoors = crate::sprites::INDOORS_SCALE;
        // In a room, on a computer and on a phone, and close up in the street: all the same.
        for (size, zoom) in [(indoors, 0.44), (indoors, 0.56), (indoors, 0.72), (indoors, 0.1), (1.0, 0.5), (1.0, 0.2)] {
            assert!((letters(size, zoom) - TEXT_PX).abs() < 0.01, "{} at {zoom}", letters(size, zoom));
        }
        // From further off they shrink along with everybody.
        assert!(letters(1.0, 1.48) < TEXT_PX / 2.0);
        assert_eq!(shown_at(1.0, 1.48), 1.0);
    }
}
