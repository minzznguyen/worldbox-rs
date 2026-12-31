//! What's up at the Auction House, each on its own stand with what's bid on it, while the room's open;
//! and out of doors, the signs on the lots of land.

use bevy::prelude::*;
use worldbox_core::village::{auction::STANDS, land};

use crate::buildings::{INTERIOR_ROOM_H, INTERIOR_ROOM_W};
use crate::sprites::make_rgba_image;
use crate::SandboxRes;

/// How big a thing's shown, in pixels of the room's picture, and how far down the stand's top it sits.
const SIZE: f32 = 30.0;
const SITS: f32 = 5.0;

#[derive(Resource, Default)]
pub struct Lots {
    /// What's on the stands (the lot, and what's to be paid for it so far), and what of it is drawn.
    shown: Vec<(u32, i64)>,
    drawn: Vec<Entity>,
}

pub fn sync_lots(mut commands: Commands, sandbox: Res<SandboxRes>, mut images: ResMut<Assets<Image>>, mut lots: ResMut<Lots>) {
    let up: Vec<_> = if crate::barroom::auction_is_open(&sandbox) { sandbox.world.auction.lots.iter().take(STANDS.len()).collect() } else { Vec::new() };
    let now: Vec<(u32, i64)> = up.iter().map(|l| (l.id, l.top.max(l.start))).collect();
    if now == lots.shown {
        return;
    }
    for e in lots.drawn.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    let k = INTERIOR_ROOM_W / worldbox_core::INTERIOR_W as f32;
    for (lot, (x, y)) in up.iter().zip(STANDS) {
        let Ok(p) = worldbox_core::parse_pixel_art(&lot.item.art, worldbox_core::MAX_STRUCT_ART_DIM) else { continue };
        let scale = SIZE / p.width.max(p.height).max(1) as f32 * k;
        let size = Vec2::new(p.width as f32, p.height as f32) * scale;
        let at = Vec2::new(x * 16.0 * k - INTERIOR_ROOM_W / 2.0, INTERIOR_ROOM_H / 2.0 - (y * 16.0 + SITS) * k + size.y / 2.0);
        let image = make_rgba_image(&mut images, p.width, p.height, p.pixels);
        let shown = commands
            .spawn((Sprite { image, custom_size: Some(size), ..default() }, Transform::from_xyz(at.x, at.y, crate::buildings::room_depth(y))))
            .with_children(|c| crate::names::tag(c, &format!("{} coins", lot.top.max(lot.start)), -size.y / 2.0 - 17.0 * k, 0.07))
            .id();
        lots.drawn.push(shown);
    }
    lots.shown = now;
}

/// How wide a sign is, in tiles.
const SIGN_WIDE: f32 = 2.8;

#[derive(Resource, Default)]
pub struct Signs {
    /// Which lots have one, and which it is.
    shown: Vec<(u16, land::Sign)>,
    drawn: Vec<Entity>,
    pictures: Vec<(land::Sign, Handle<Image>, Vec2)>,
}

/// The signs on this world's lots: for sale, sold or up for auction.
pub fn sync_signs(mut commands: Commands, sandbox: Res<SandboxRes>, mut images: ResMut<Assets<Image>>, mut signs: ResMut<Signs>) {
    let all = land::signs(&sandbox.world);
    if all.len() == signs.shown.len() && all.iter().zip(&signs.shown).all(|((p, s), was)| (p.code, *s) == *was) {
        return;
    }
    for e in signs.drawn.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    for (p, sign) in &all {
        if !signs.pictures.iter().any(|x| x.0 == *sign) {
            let (w, h, px) = land::sign_picture(*sign);
            let image = make_rgba_image(&mut images, w, h, px);
            signs.pictures.push((*sign, image, Vec2::new(w as f32, h as f32) * (SIGN_WIDE * 10.0 / w as f32)));
        }
        let Some((_, image, size)) = signs.pictures.iter().find(|x| x.0 == *sign).cloned() else { continue };
        let (x, y) = p.sign_at();
        let at = crate::buildings::tile_to_world_pos(x, y);
        let e = commands.spawn((Sprite { image, custom_size: Some(size), ..default() }, Transform::from_xyz(at.x, at.y + size.y / 2.0, crate::render::depth(y)))).id();
        signs.drawn.push(e);
    }
    signs.shown = all.into_iter().map(|(p, s)| (p.code, s)).collect();
}
