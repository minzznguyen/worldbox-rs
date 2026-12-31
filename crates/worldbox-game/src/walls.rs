//! What's hung on the walls of a house somebody had built ([`walls`]), each thing on a mount to suit
//! it: weapons on a plaque, clothes on a peg rail, instruments on a cord, and anything else on a
//! little shelf. A brass plate under it says how rare it is.

use bevy::prelude::*;
use worldbox_core::village::walls::{self, Sort};
use worldbox_core::{validate_creation_art, CustomItem, PixelArt};

use crate::buildings::{active_expanded_home, room_depth, INTERIOR_ROOM_H, INTERIOR_ROOM_W};
use crate::sprites::make_rgba_image;
use crate::SandboxRes;

/// How big one of the pictures is, in the room's pixels, and how many of its own there are to each.
const WIDE: usize = 38;
const TALL: usize = 32;
const FINE: usize = 2;

type Rgba = [u8; 4];

struct Paper {
    px: Vec<Rgba>,
}

impl Paper {
    fn dot(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x as usize >= WIDE * FINE || y as usize >= TALL * FINE {
            return;
        }
        let at = &mut self.px[y as usize * WIDE * FINE + x as usize];
        if c[3] == 255 || at[3] == 0 {
            *at = c;
            return;
        }
        let a = c[3] as u32;
        for k in 0..3 {
            at[k] = ((c[k] as u32 * a + at[k] as u32 * (255 - a)) / 255) as u8;
        }
        at[3] = at[3].max(c[3]);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c);
            }
        }
    }

    /// A board with an outline, a light top edge and a dark bottom one.
    fn board(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        let lift = |c: Rgba, by: i32| [(c[0] as i32 + by).clamp(0, 255) as u8, (c[1] as i32 + by).clamp(0, 255) as u8, (c[2] as i32 + by).clamp(0, 255) as u8, 255];
        self.rect(x + 1, y + 2, w, h, [16, 10, 8, 70]);
        self.rect(x + 1, y, w - 2, h, OUT);
        self.rect(x, y + 1, w, h - 2, OUT);
        self.rect(x + 2, y + 2, w - 4, h - 4, c);
        self.rect(x + 2, y + 2, w - 4, 2, lift(c, 34));
        self.rect(x + 2, y + h - 4, w - 4, 2, lift(c, -30));
    }
}

const OUT: Rgba = [30, 19, 15, 255];
const WALNUT: Rgba = [104, 62, 38, 255];
const OAK: Rgba = [160, 106, 60, 255];
const BRASS: Rgba = [226, 178, 74, 255];
const SHINE: Rgba = [255, 232, 160, 255];

/// The picture of something hung up.
fn picture(it: &CustomItem) -> Vec<Rgba> {
    let mut p = Paper { px: vec![[0; 4]; WIDE * FINE * TALL * FINE] };
    let (w, h) = ((WIDE * FINE) as i32, (TALL * FINE) as i32);
    let art = validate_creation_art(&it.art, false).unwrap_or(PixelArt { width: 1, height: 1, pixels: vec![[0; 4]] });
    // What there is of it, without the empty edges
    let solid: Vec<(usize, usize)> = (0..art.width * art.height).filter(|&i| art.pixels[i][3] > 40).map(|i| (i % art.width, i / art.width)).collect();
    let span = |v: Vec<usize>| (v.iter().copied().min().unwrap_or(0), v.iter().copied().max().unwrap_or(0));
    let ((x0, x1), (y0, y1)) = (span(solid.iter().map(|s| s.0).collect()), span(solid.iter().map(|s| s.1).collect()));
    let (iw, ih) = (x1 - x0 + 1, y1 - y0 + 1);
    let sort = walls::sort_of(it);
    let (most_w, most_h) = match sort {
        Sort::Weapon => (66.0, 40.0),
        Sort::Clothes => (46.0, 44.0),
        Sort::Instrument => (50.0, 48.0),
        Sort::Other => (46.0, 42.0),
    };
    // (Halves, so that its dots stay square.)
    let k = (((most_w / iw as f32).min(most_h / ih as f32) * 2.0).floor() / 2.0).max(0.5);
    let (sw, sh) = ((iw as f32 * k) as i32, (ih as f32 * k) as i32);
    let mid = 28;
    let top = match sort {
        Sort::Clothes => 9,
        Sort::Other => 50 - sh,
        _ => mid - sh / 2,
    }
    .max(2);
    let left = (w - sw) / 2;
    match sort {
        Sort::Weapon => {
            let (bw, bh) = ((sw + 10).clamp(44, w - 2), (sh + 10).clamp(26, 52));
            p.board((w - bw) / 2, mid - bh / 2, bw, bh, WALNUT);
        }
        Sort::Clothes => p.board(8, 4, w - 16, 8, OAK),
        Sort::Instrument => {
            // A nail, and the cord it hangs by
            for i in 0..8 {
                p.rect(w / 2 - i - 1, 3 + i, 2, 2, [92, 64, 44, 255]);
                p.rect(w / 2 + i, 3 + i, 2, 2, [92, 64, 44, 255]);
            }
        }
        Sort::Other => {}
    }
    // Its shadow on the wall, and then itself
    for (dx, dy, shade) in [(3, 4, true), (0, 0, false)] {
        for y in 0..sh {
            for x in 0..sw {
                let c = art.pixels[(y0 + (y as f32 / k) as usize).min(y1) * art.width + (x0 + (x as f32 / k) as usize).min(x1)];
                if c[3] > 40 {
                    p.dot(left + x + dx, top + y + dy, if shade { [16, 10, 8, 80] } else { [c[0], c[1], c[2], 255] });
                }
            }
        }
    }
    match sort {
        Sort::Weapon => {
            // Two brass pegs that it's resting on
            for x in [w / 2 - (sw / 4).max(8), w / 2 + (sw / 4).max(8)] {
                p.rect(x - 2, mid + sh / 5, 5, 6, OUT);
                p.rect(x - 1, mid + sh / 5 + 1, 3, 4, BRASS);
                p.dot(x - 1, mid + sh / 5 + 1, SHINE);
            }
        }
        Sort::Clothes => {
            p.rect(w / 2 - 3, 5, 6, 7, OUT);
            p.rect(w / 2 - 2, 6, 4, 5, BRASS);
            p.rect(w / 2 - 2, 6, 2, 2, SHINE);
        }
        Sort::Instrument => {
            p.rect(w / 2 - 2, 1, 5, 5, OUT);
            p.rect(w / 2 - 1, 2, 3, 3, BRASS);
        }
        Sort::Other => {
            p.board(10, 49, w - 20, 7, OAK);
            for x in [16, w - 20] {
                p.rect(x, 55, 4, 4, OUT);
            }
        }
    }
    // The plate
    let c = it.rarity.aura_rgb();
    let tint = [c[0], c[1], c[2], 255];
    p.rect(w / 2 - 9, h - 7, 18, 6, OUT);
    p.rect(w / 2 - 8, h - 6, 16, 4, BRASS);
    p.rect(w / 2 - 6, h - 5, 12, 2, tint);
    p.px
}

#[derive(Resource, Default)]
pub struct Walls {
    /// What's drawn: which peg, and what's on it.
    up: Vec<(u8, String, String)>,
    drawn: Vec<Entity>,
}

/// Puts up what's on the walls of the house that's open.
pub fn sync_walls(mut commands: Commands, sandbox: Res<SandboxRes>, mut images: ResMut<Assets<Image>>, mut all: ResMut<Walls>) {
    let hung = active_expanded_home(&sandbox).map_or(Vec::new(), |at| walls::hung_at(&sandbox.world, at));
    if hung.len() == all.up.len() && hung.iter().zip(&all.up).all(|((p, it), was)| p.no == was.0 && it.name == was.1 && it.art == was.2) {
        return;
    }
    for e in all.drawn.drain(..) {
        commands.entity(e).despawn_recursive();
    }
    let k = INTERIOR_ROOM_W / worldbox_core::INTERIOR_W as f32;
    for (peg, it) in &hung {
        let image = make_rgba_image(&mut images, WIDE * FINE, TALL * FINE, picture(it));
        // (Flat to the wall: whoever's stood below it is in front.)
        let z = room_depth(peg.at.1 * 50.0 + 1.0) - 0.0004;
        let at = Vec3::new((peg.at.0 - 0.5) * INTERIOR_ROOM_W, (0.5 - peg.at.1) * INTERIOR_ROOM_H, z);
        let e = commands.spawn((Sprite { image, custom_size: Some(Vec2::new(WIDE as f32, TALL as f32) * k), ..default() }, Transform::from_translation(at))).id();
        all.drawn.push(e);
    }
    all.up = hung.into_iter().map(|(p, it)| (p.no, it.name.clone(), it.art.clone())).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::village::{gun_shop, music};

    fn some_things() -> Vec<CustomItem> {
        let mut all: Vec<CustomItem> = (0..gun_shop::STOCK.len()).map(gun_shop::item).collect();
        for i in 0..music::STOCK.len() {
            let gun = all[0].clone();
            all.push(CustomItem { name: music::STOCK[i].name.into(), category: "instrument".into(), art: music::art(i).into(), rarity: worldbox_core::ItemRarity::Common, ..gun });
        }
        let gun = all[0].clone();
        all.push(CustomItem { name: "Moon Kite".into(), category: "tool".into(), art: "6x6|#ff0000,#00ff00|1....1/.1..1./..22../..22../.1..1./1....1".into(), hold_style: "tool".into(), ..gun });
        all
    }

    #[test]
    fn everything_hangs_within_its_place() {
        for it in some_things() {
            let px = picture(&it);
            assert_eq!(px.len(), WIDE * FINE * TALL * FINE);
            let filled = px.iter().filter(|c| c[3] == 255).count();
            assert!(filled > 350, "{}: {filled}", it.name);
            // (Its own top row's clear, or nearly: nothing's cut off.)
            assert!(px[..WIDE * FINE].iter().filter(|c| c[3] == 255).count() < 8, "{}", it.name);
        }
    }

    /// Everything hung up, to look at: `ART_OUT=<dir> cargo test -p worldbox-game preview_hung -- --ignored`.
    #[test]
    #[ignore]
    fn preview_hung() {
        let Ok(dir) = std::env::var("ART_OUT") else { return };
        let all = some_things();
        let mut out: Vec<u8> = Vec::new();
        for it in &all {
            out.extend(picture(it).into_iter().flatten());
        }
        std::fs::write(format!("{dir}/hung.rgba"), out).unwrap();
    }
}
