use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::village::{bar, gun_shop, scale};
use worldbox_core::{ItemKind, ItemRarity, Race, Traits, WORLD_H, WORLD_W};

use crate::chat::ChatRes;
use crate::persist::PersistRes;
use crate::render::{NAME_LIFT, THIN, WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

/// How tall a character's own picture stands, in world units, and how much bigger everybody is
/// drawn in a room that fills the view.
pub(crate) const AVATAR_TALL: f32 = scale::PERSON;
pub(crate) const INDOORS_SCALE: f32 = scale::PERSON_PX * crate::buildings::INTERIOR_ROOM_W / worldbox_core::INTERIOR_W as f32 / AVATAR_TALL;

pub const UNIT_W: usize = 12;
pub const UNIT_H: usize = 16;

#[derive(Resource)]
pub struct UnitSpriteBank {
    /// 4 races (Human fallback, Elf, Orc, Dwarf) x 3 frames (idle, walk_a, walk_b)
    pub bodies: [[Handle<Image>; 3]; 4],
    /// 6 randomized standard everyday Human appearances x 3 frames
    pub human_variants: [[Handle<Image>; 3]; 6],
    /// Grayscale-shaded everyday shirt overlay (tinted by kingdom or casual wardrobe) x 3 frames
    pub tunics: [Handle<Image>; 3],
    pub weapon_diamond: Handle<Image>,
    pub weapon_iron: Handle<Image>,
    pub weapon_wood: Handle<Image>,
    pub weapon_bow: Handle<Image>,
    pub shield: Handle<Image>,
    pub torch: Handle<Image>,
    pub crown_genius: Handle<Image>,
    pub halo_cursed: Handle<Image>,
    pub chat_dot: Handle<Image>,
    pub shadow: Handle<Image>,
    pub boat: Handle<Image>,
    /// Soft radial glow texture tinted by `ItemRarity` behind held & dropped custom items
    pub rarity_aura: Handle<Image>,
    /// 2x pixel-density (24x32) expressive facial overlays keyed by emotion name
    pub face_overlays: HashMap<String, Handle<Image>>,
    /// Floating 10x10 pixel emote badges keyed by emotion name
    pub emote_badges: HashMap<String, Handle<Image>>,
}

pub struct UnitVisual {
    /// Whose it is: in another world, the same number is somebody else.
    pub name: String,
    /// What it says over their head.
    pub label: String,
    pub root: Entity,
    pub shadow: Entity,
    pub boat: Entity,
    pub body: Entity,
    pub tunic: Entity,
    pub face_overlay: Entity,
    pub emote_badge: Entity,
    pub weapon: Entity,
    pub shield: Entity,
    pub utility: Entity,
    pub badge: Entity,
    pub chat_dot: Entity,
    pub held_custom: Entity,
    pub held_custom_aura: Entity,
    pub worn: Entity,
    pub last_x: f32,
    pub last_y: f32,
    pub vis_wx: f32,
    pub vis_wy: f32,
    pub move_hold: f32,
    pub facing_left: bool,
    pub walk_phase: f32,
    pub drinking: crate::barroom::Drinking,
}

#[derive(Resource, Default)]
pub struct UnitVisualPool {
    pub map: HashMap<u32, UnitVisual>,
    pub custom_item_cache: HashMap<String, Handle<Image>>,
    pub custom_avatar_cache: HashMap<String, (Handle<Image>, Vec2)>,
    /// Armour as it's worn (`gun_shop::worn_art`), by what's on the body, the head and the arm.
    pub worn_cache: HashMap<[Option<usize>; 3], Handle<Image>>,
}

pub(crate) fn make_rgba_image(
    images: &mut Assets<Image>,
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>,
) -> Handle<Image> {
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in pixels {
        raw.extend_from_slice(&p);
    }
    let mut img = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

/// Builds a crisp 32x32 soft radial aura halo texture tinted by `ItemRarity`.
pub fn build_rarity_aura_texture(images: &mut Assets<Image>) -> Handle<Image> {
    const DIM: usize = 32;
    let mut raw = Vec::with_capacity(DIM * DIM * 4);
    let c = (DIM as f32 - 1.0) * 0.5;
    for y in 0..DIM {
        for x in 0..DIM {
            let dx = (x as f32 - c) / c;
            let dy = (y as f32 - c) / c;
            let r = (dx * dx + dy * dy).sqrt();
            let falloff = if r >= 1.0 {
                0.0
            } else {
                let core = (1.0 - r).powf(1.8);
                let ring = (-(r - 0.52).powi(2) / 0.03).exp() * 0.28;
                (core + ring).clamp(0.0, 1.0)
            };
            let a = (falloff * 235.0).round() as u8;
            raw.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    images.add(img)
}

/// Converts an `ItemRarity` into a Bevy `Color` with the requested alpha.
pub fn rarity_aura_color(rarity: ItemRarity, alpha: f32) -> Color {
    let [r, g, b] = rarity.aura_rgb();
    Color::srgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, alpha)
}

#[inline]
fn spx(buf: &mut [[u8; 4]], w: usize, h: usize, x: i32, y: i32, c: [u8; 4]) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        buf[(y as usize) * w + (x as usize)] = c;
    }
}

fn srect(buf: &mut [[u8; 4]], w: usize, h: usize, x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
    for y in y0..(y0 + rh) {
        for x in x0..(x0 + rw) {
            spx(buf, w, h, x, y, c);
        }
    }
}

fn outline_opaque(buf: &mut [[u8; 4]], w: usize, h: usize) {
    let orig = buf.to_vec();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let idx = (y as usize) * w + (x as usize);
            if orig[idx][3] > 0 {
                continue;
            }
            let mut near = false;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                    if orig[(ny as usize) * w + (nx as usize)][3] > 0 {
                        near = true;
                        break;
                    }
                }
            }
            if near {
                buf[idx] = [24, 22, 26, 235];
            }
        }
    }
}

fn build_race_frame(race: Race, frame: usize) -> Vec<[u8; 4]> {
    let mut px = vec![[0u8; 4]; UNIT_W * UNIT_H];
    let bob = if frame == 1 { -1 } else { 0 };

    let skin = match race {
        Race::Human => [244, 208, 174, 255],
        Race::Elf => [248, 226, 206, 255],
        Race::Orc => [124, 188, 92, 255],
        Race::Dwarf => [236, 184, 146, 255],
    };
    let skin_shade = match race {
        Race::Human => [208, 168, 134, 255],
        Race::Elf => [212, 186, 168, 255],
        Race::Orc => [88, 146, 66, 255],
        Race::Dwarf => [198, 146, 108, 255],
    };
    let eye = match race {
        Race::Orc => [246, 72, 48, 255],
        Race::Elf => [72, 208, 232, 255],
        _ => [32, 34, 42, 255],
    };
    let boot = [76, 52, 34, 255];

    // Boots & legs (with walk stride alternation across frames)
    let (l_leg_y, r_leg_y) = match frame {
        1 => (12, 13),
        2 => (13, 12),
        _ => (13, 13),
    };
    srect(&mut px, UNIT_W, UNIT_H, 4, l_leg_y, 2, 2, boot);
    srect(&mut px, UNIT_W, UNIT_H, 6, r_leg_y, 2, 2, boot);

    // Arms & hands (swinging with walk frame)
    let (l_arm_y, r_arm_y) = match frame {
        1 => (8, 10),
        2 => (10, 8),
        _ => (9, 9),
    };
    let arm_w = if race == Race::Orc { 2 } else { 1 };
    srect(&mut px, UNIT_W, UNIT_H, 3 - (arm_w - 1), l_arm_y + bob, arm_w, 3, skin_shade);
    srect(&mut px, UNIT_W, UNIT_H, 8, r_arm_y + bob, arm_w, 3, skin);
    spx(&mut px, UNIT_W, UNIT_H, 8, r_arm_y + 2 + bob, skin);

    // Head base (facing right by default)
    let hy = 3 + bob;
    let hw = if race == Race::Orc { 5 } else { 4 };
    let hx = 4;
    srect(&mut px, UNIT_W, UNIT_H, hx, hy, hw, 4, skin);
    srect(&mut px, UNIT_W, UNIT_H, hx, hy + 3, hw, 1, skin_shade);

    // Eyes
    spx(&mut px, UNIT_W, UNIT_H, hx + 1, hy + 2, eye);
    spx(&mut px, UNIT_W, UNIT_H, hx + 3, hy + 2, eye);

    // Racial silhouette details
    match race {
        Race::Human => {
            let hair = [118, 76, 46, 255];
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy + 1, hair);
        }
        Race::Elf => {
            let hair = [242, 214, 118, 255];
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            srect(&mut px, UNIT_W, UNIT_H, 3, hy, 1, 4, hair); // flowing hair
            spx(&mut px, UNIT_W, UNIT_H, 2, hy + 1, skin); // pointed ear!
            spx(&mut px, UNIT_W, UNIT_H, 8, hy + 1, skin);
        }
        Race::Orc => {
            let hair = [44, 52, 40, 255];
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 5, 1, hair);
            // Ivory tusks jutting from jaw
            spx(&mut px, UNIT_W, UNIT_H, 5, hy + 3, [248, 244, 224, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy + 3, [248, 244, 224, 255]);
        }
        Race::Dwarf => {
            // Iron helmet with gold/horn wings + thick braided auburn beard above tunic
            let helm = [174, 184, 198, 255];
            let beard = [182, 86, 42, 255];
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, helm);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy - 2, [242, 236, 214, 255]); // horn L
            spx(&mut px, UNIT_W, UNIT_H, 8, hy - 2, [242, 236, 214, 255]); // horn R
            srect(&mut px, UNIT_W, UNIT_H, 4, hy + 3, 4, 2, beard);
        }
    }

    outline_opaque(&mut px, UNIT_W, UNIT_H);
    px
}

fn build_human_variant_frame(variant: usize, frame: usize) -> Vec<[u8; 4]> {
    // 6 everyday human presets: (skin, skin_shade, hair, hair_style, pants, shoes)
    const PRESETS: [([u8; 4], [u8; 4], [u8; 4], u8, [u8; 4], [u8; 4]); 6] = [
        (
            [244, 208, 174, 255],
            [208, 168, 134, 255],
            [106, 68, 42, 255],
            0, // short casual hair
            [62, 92, 138, 255], // blue jeans
            [78, 52, 36, 255],
        ),
        (
            [224, 178, 138, 255],
            [188, 142, 106, 255],
            [36, 36, 44, 255],
            1, // neat side-part
            [56, 60, 68, 255], // dark charcoal trousers
            [38, 38, 44, 255],
        ),
        (
            [248, 218, 192, 255],
            [214, 178, 152, 255],
            [214, 174, 86, 255],
            2, // swept blonde hair
            [52, 68, 108, 255], // navy pants
            [94, 62, 38, 255],
        ),
        (
            [212, 166, 126, 255],
            [176, 132, 96, 255],
            [86, 52, 34, 255],
            3, // medium layered hair
            [68, 102, 148, 255], // denim jeans
            [44, 42, 48, 255],
        ),
        (
            [148, 98, 66, 255],
            [116, 74, 48, 255],
            [30, 26, 28, 255],
            4, // short textured curls
            [156, 134, 96, 255], // khaki trousers
            [42, 42, 46, 255],
        ),
        (
            [236, 192, 156, 255],
            [198, 152, 118, 255],
            [156, 74, 44, 255],
            5, // auburn casual waves
            [76, 84, 98, 255], // slate trousers
            [82, 54, 34, 255],
        ),
    ];

    let (skin, skin_shade, hair, style, pants, shoes) = PRESETS[variant % PRESETS.len()];
    let mut px = vec![[0u8; 4]; UNIT_W * UNIT_H];
    let bob = if frame == 1 { -1 } else { 0 };
    let eye = [32, 34, 42, 255];

    // Everyday pants & shoes (animated 2-step walk stride)
    let (l_leg_y, r_leg_y) = match frame {
        1 => (12, 13),
        2 => (13, 12),
        _ => (13, 13),
    };
    srect(&mut px, UNIT_W, UNIT_H, 4, l_leg_y - 1, 2, 2, pants);
    srect(&mut px, UNIT_W, UNIT_H, 6, r_leg_y - 1, 2, 2, pants);
    srect(&mut px, UNIT_W, UNIT_H, 4, l_leg_y + 1, 2, 1, shoes);
    srect(&mut px, UNIT_W, UNIT_H, 6, r_leg_y + 1, 2, 1, shoes);

    // Arms & hands
    let (l_arm_y, r_arm_y) = match frame {
        1 => (8, 10),
        2 => (10, 8),
        _ => (9, 9),
    };
    srect(&mut px, UNIT_W, UNIT_H, 3, l_arm_y + bob, 1, 3, skin_shade);
    srect(&mut px, UNIT_W, UNIT_H, 8, r_arm_y + bob, 1, 3, skin);
    spx(&mut px, UNIT_W, UNIT_H, 8, r_arm_y + 2 + bob, skin);

    // Standard rounded head + dark eyes
    let hy = 3 + bob;
    srect(&mut px, UNIT_W, UNIT_H, 4, hy, 4, 4, skin);
    srect(&mut px, UNIT_W, UNIT_H, 4, hy + 3, 4, 1, skin_shade);
    spx(&mut px, UNIT_W, UNIT_H, 5, hy + 2, eye);
    spx(&mut px, UNIT_W, UNIT_H, 7, hy + 2, eye);

    // Everyday hairstyles
    match style {
        0 => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy, hair);
        }
        1 => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            spx(&mut px, UNIT_W, UNIT_H, 4, hy + 1, hair);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy, hair);
        }
        2 => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 5, 2, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy + 1, hair);
        }
        3 => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            srect(&mut px, UNIT_W, UNIT_H, 3, hy, 1, 4, hair);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy, hair);
        }
        4 => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy - 1, hair);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy - 1, hair);
            spx(&mut px, UNIT_W, UNIT_H, 3, hy, hair);
        }
        _ => {
            srect(&mut px, UNIT_W, UNIT_H, 4, hy - 1, 4, 2, hair);
            srect(&mut px, UNIT_W, UNIT_H, 3, hy, 1, 3, hair);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy, hair);
            spx(&mut px, UNIT_W, UNIT_H, 8, hy + 1, hair);
        }
    }

    outline_opaque(&mut px, UNIT_W, UNIT_H);
    px
}

fn build_tunic_frame(frame: usize) -> Vec<[u8; 4]> {
    let mut px = vec![[0u8; 4]; UNIT_W * UNIT_H];
    let bob = if frame == 1 { -1 } else { 0 };
    // Clean everyday t-shirt / shirt (tinted by kingdom color or casual wardrobe)
    srect(&mut px, UNIT_W, UNIT_H, 4, 8 + bob, 4, 4, [242, 244, 248, 255]);
    srect(&mut px, UNIT_W, UNIT_H, 3, 8 + bob, 1, 2, [212, 214, 222, 255]);
    srect(&mut px, UNIT_W, UNIT_H, 8, 8 + bob, 1, 2, [212, 214, 222, 255]);
    // Subtle collar & shirt hem shadow
    srect(&mut px, UNIT_W, UNIT_H, 5, 8 + bob, 2, 1, [202, 206, 216, 255]);
    srect(&mut px, UNIT_W, UNIT_H, 4, 11 + bob, 4, 1, [196, 198, 206, 255]);
    px
}

fn build_overlay(kind: &str) -> Vec<[u8; 4]> {
    let mut px = vec![[0u8; 4]; UNIT_W * UNIT_H];
    match kind {
        "diamond" => {
            // Diagonal Diamond Sword/Pick held in right hand
            spx(&mut px, UNIT_W, UNIT_H, 9, 9, [138, 88, 44, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 8, [236, 208, 92, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 7, [64, 238, 248, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 6, [128, 250, 255, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 11, 5, [224, 255, 255, 255]);
        }
        "iron" => {
            spx(&mut px, UNIT_W, UNIT_H, 9, 9, [138, 88, 44, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 8, [164, 168, 178, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 7, [212, 220, 232, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 6, [242, 246, 255, 255]);
        }
        "wood" => {
            spx(&mut px, UNIT_W, UNIT_H, 9, 9, [118, 76, 38, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 8, [176, 126, 72, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 7, [198, 146, 88, 255]);
        }
        "bow" => {
            spx(&mut px, UNIT_W, UNIT_H, 9, 6, [156, 104, 52, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 7, [156, 104, 52, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 8, [156, 104, 52, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 10, 9, [156, 104, 52, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 10, [156, 104, 52, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 7, [232, 232, 224, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 8, [232, 232, 224, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 9, 9, [232, 232, 224, 255]);
        }
        "shield" => {
            srect(&mut px, UNIT_W, UNIT_H, 1, 8, 2, 4, [166, 114, 62, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 1, 9, [212, 220, 232, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 2, 10, [212, 220, 232, 255]);
        }
        "torch" => {
            spx(&mut px, UNIT_W, UNIT_H, 2, 7, [142, 92, 46, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 2, 6, [255, 168, 38, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 2, 5, [255, 242, 112, 255]);
        }
        "crown" => {
            spx(&mut px, UNIT_W, UNIT_H, 4, 1, [255, 214, 64, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 5, 0, [255, 238, 118, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 6, 1, [255, 214, 64, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 7, 0, [255, 238, 118, 255]);
        }
        "cursed" => {
            spx(&mut px, UNIT_W, UNIT_H, 4, 1, [196, 88, 252, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 5, 0, [224, 134, 255, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 6, 0, [224, 134, 255, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 7, 1, [196, 88, 252, 255]);
        }
        "chat" => {
            srect(&mut px, UNIT_W, UNIT_H, 3, 0, 6, 3, [255, 255, 245, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 5, 3, [255, 255, 245, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 4, 1, [54, 64, 82, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 6, 1, [54, 64, 82, 255]);
            spx(&mut px, UNIT_W, UNIT_H, 8, 1, [54, 64, 82, 255]);
        }
        _ => {}
    }
    px
}

fn build_shadow() -> Vec<[u8; 4]> {
    let w = 12i32;
    let h = 6i32;
    let mut px = vec![[0u8; 4]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - 5.5;
            let dy = (y as f32 - 2.5) * 1.9;
            if dx * dx + dy * dy <= 24.0 {
                px[(y * w + x) as usize] = [12, 16, 20, 125];
            }
        }
    }
    px
}

fn build_boat() -> Vec<[u8; 4]> {
    let w = 18usize;
    let h = 10usize;
    let mut px = vec![[0u8; 4]; w * h];
    let rim = [184, 130, 74, 255];
    let hull_mid = [148, 96, 48, 255];
    let hull_dk = [104, 64, 30, 255];
    let inner = [116, 74, 36, 255];
    let foam = [226, 244, 255, 195];

    // Inner deck
    srect(&mut px, w, h, 3, 2, 12, 2, inner);
    // Upper wooden rim (slightly tapered bow & stern)
    srect(&mut px, w, h, 2, 3, 14, 1, rim);
    spx(&mut px, w, h, 1, 2, rim);
    spx(&mut px, w, h, 16, 2, rim);
    // Mid hull planks
    srect(&mut px, w, h, 2, 4, 14, 2, hull_mid);
    // Lower tapered hull
    srect(&mut px, w, h, 3, 6, 12, 1, hull_dk);
    srect(&mut px, w, h, 5, 7, 8, 1, hull_dk);
    // Plank seam highlights
    spx(&mut px, w, h, 6, 4, hull_dk);
    spx(&mut px, w, h, 11, 4, hull_dk);
    spx(&mut px, w, h, 8, 5, rim);

    outline_opaque(&mut px, w, h);

    // Gentle white water wake ripples beneath the hull
    srect(&mut px, w, h, 3, 8, 4, 1, foam);
    srect(&mut px, w, h, 9, 8, 5, 1, foam);
    srect(&mut px, w, h, 6, 9, 6, 1, [200, 232, 255, 130]);
    px
}

pub fn setup_unit_sprites(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let races = [Race::Human, Race::Elf, Race::Orc, Race::Dwarf];
    let bodies: [[Handle<Image>; 3]; 4] = std::array::from_fn(|ri| {
        std::array::from_fn(|fi| make_rgba_image(&mut images, UNIT_W, UNIT_H, build_race_frame(races[ri], fi)))
    });
    let human_variants: [[Handle<Image>; 3]; 6] = std::array::from_fn(|vi| {
        std::array::from_fn(|fi| {
            make_rgba_image(&mut images, UNIT_W, UNIT_H, build_human_variant_frame(vi, fi))
        })
    });
    let tunics: [Handle<Image>; 3] = std::array::from_fn(|fi| {
        make_rgba_image(&mut images, UNIT_W, UNIT_H, build_tunic_frame(fi))
    });

    let bank = UnitSpriteBank {
        bodies,
        human_variants,
        tunics,
        weapon_diamond: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("diamond")),
        weapon_iron: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("iron")),
        weapon_wood: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("wood")),
        weapon_bow: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("bow")),
        shield: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("shield")),
        torch: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("torch")),
        crown_genius: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("crown")),
        halo_cursed: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("cursed")),
        chat_dot: make_rgba_image(&mut images, UNIT_W, UNIT_H, build_overlay("chat")),
        shadow: make_rgba_image(&mut images, 12, 6, build_shadow()),
        boat: make_rgba_image(&mut images, 18, 10, build_boat()),
        rarity_aura: build_rarity_aura_texture(&mut images),
        face_overlays: {
            let mut map = HashMap::new();
            for emo in [
                "happy", "excited", "chill", "love", "proud", "sleepy", "focused", "surprised",
                "sad", "angry", "tipsy", "drunk",
            ] {
                map.insert(emo.to_string(), make_rgba_image(&mut images, 24, 32, face_overlay(emo)));
            }
            map
        },
        emote_badges: {
            let mut map = HashMap::new();
            for emo in [
                "happy", "excited", "chill", "love", "proud", "sleepy", "focused", "surprised",
                "sad", "angry", "tipsy", "drunk", "task_brew", "task_read", "task_music", "task_work",
                "task_science", "task_aim", "task_pray", "task_eat", "task_chat", "task_chalk",
            ] {
                map.insert(emo.to_string(), build_emote_badge_10x10(&mut images, emo));
            }
            map
        },
    };

    commands.insert_resource(bank);
    commands.insert_resource(UnitVisualPool::default());
}

/// The face (and badge) of somebody who's been drinking, whatever their mood.
fn drunk_face(u: &worldbox_core::Unit) -> Option<&'static str> {
    match u.drinks {
        _ if u.is_out() => Some("sleepy"),
        n if n >= bar::DRUNK => Some("drunk"),
        n if n >= bar::TIPSY => Some("tipsy"),
        _ => None,
    }
}

/// Builds a crisp 2x pixel-density (24x32) facial expression overlay aligned onto the unit's face.
/// Face region in 24x32 space: x = 8..=15, y = 6..=13 (right-facing default).
fn face_overlay(emotion: &str) -> Vec<[u8; 4]> {
    const W: usize = 24;
    const H: usize = 32;
    let mut px = vec![[0u8; 4]; W * H];
    let dark = [28, 26, 36, 255];
    let white = [255, 255, 255, 255];
    let blush = [255, 130, 148, 215];
    let pink = [255, 72, 126, 255];
    let gold = [255, 214, 56, 255];
    let tear = [86, 206, 255, 255];
    let mouth_dark = [110, 44, 48, 255];
    let shades = [22, 26, 38, 255];
    let shades_glint = [132, 224, 255, 255];

    match emotion {
        "happy" => {
            // Mildly happy: gentle, subtle 3px smile (clean normal default)
            spx(&mut px, W, H, 11, 12, mouth_dark);
            spx(&mut px, W, H, 12, 12, mouth_dark);
            spx(&mut px, W, H, 13, 12, mouth_dark);
        }
        "excited" => {
            // Sparkly golden star-glint eyes + big open grin + bright blush
            spx(&mut px, W, H, 10, 9, gold);
            spx(&mut px, W, H, 14, 9, gold);
            spx(&mut px, W, H, 9, 11, blush);
            spx(&mut px, W, H, 15, 11, blush);
            srect(&mut px, W, H, 11, 11, 3, 2, mouth_dark);
            spx(&mut px, W, H, 12, 11, white);
        }
        "love" => {
            // Pink heart eyes + rosy cheeks + sweet smile
            srect(&mut px, W, H, 10, 9, 2, 2, pink);
            srect(&mut px, W, H, 14, 9, 2, 2, pink);
            spx(&mut px, W, H, 9, 11, blush);
            spx(&mut px, W, H, 15, 11, blush);
            spx(&mut px, W, H, 11, 12, mouth_dark);
            spx(&mut px, W, H, 12, 12, mouth_dark);
            spx(&mut px, W, H, 13, 12, mouth_dark);
        }
        "chill" => {
            // Cool dark sunglasses with cyan glint + relaxed smirk
            srect(&mut px, W, H, 9, 9, 7, 2, shades);
            spx(&mut px, W, H, 10, 9, shades_glint);
            spx(&mut px, W, H, 14, 9, shades_glint);
            spx(&mut px, W, H, 12, 12, mouth_dark);
            spx(&mut px, W, H, 13, 12, mouth_dark);
            spx(&mut px, W, H, 14, 11, mouth_dark);
        }
        "proud" => {
            // Confident smirk + sparkle cheek
            spx(&mut px, W, H, 10, 8, dark);
            spx(&mut px, W, H, 11, 8, dark);
            spx(&mut px, W, H, 13, 8, dark);
            spx(&mut px, W, H, 14, 8, dark);
            spx(&mut px, W, H, 11, 12, mouth_dark);
            spx(&mut px, W, H, 12, 12, mouth_dark);
            spx(&mut px, W, H, 13, 11, mouth_dark);
        }
        "sleepy" => {
            // Closed droopy eyelids + tiny yawn
            srect(&mut px, W, H, 10, 10, 2, 1, dark);
            srect(&mut px, W, H, 14, 10, 2, 1, dark);
            spx(&mut px, W, H, 12, 12, mouth_dark);
        }
        "focused" => {
            // Determined brows + set mouth
            spx(&mut px, W, H, 10, 8, dark);
            spx(&mut px, W, H, 11, 9, dark);
            spx(&mut px, W, H, 14, 8, dark);
            spx(&mut px, W, H, 13, 9, dark);
            srect(&mut px, W, H, 11, 12, 3, 1, mouth_dark);
        }
        "surprised" => {
            // Wide white-ringed eyes + small 'o' mouth
            spx(&mut px, W, H, 10, 9, white);
            spx(&mut px, W, H, 14, 9, white);
            srect(&mut px, W, H, 12, 11, 2, 2, mouth_dark);
        }
        "sad" => {
            // Glistening cyan tear drop + downturned mouth
            spx(&mut px, W, H, 10, 11, tear);
            spx(&mut px, W, H, 10, 12, tear);
            spx(&mut px, W, H, 11, 12, mouth_dark);
            spx(&mut px, W, H, 12, 11, mouth_dark);
            spx(&mut px, W, H, 13, 12, mouth_dark);
        }
        "tipsy" | "drunk" => {
            // Half-shut eyes, a red nose and cheeks, and a crooked grin (drunker: redder)
            srect(&mut px, W, H, 10, 9, 2, 1, dark);
            srect(&mut px, W, H, 14, 9, 2, 1, dark);
            srect(&mut px, W, H, 8, 11, 2, 1, blush);
            srect(&mut px, W, H, 15, 11, 1, 1, blush);
            srect(&mut px, W, H, 11, 12, 3, 1, mouth_dark);
            spx(&mut px, W, H, 14, 11, mouth_dark);
            if emotion == "drunk" {
                srect(&mut px, W, H, 12, 10, 2, 1, [236, 84, 84, 255]);
                srect(&mut px, W, H, 8, 10, 2, 2, blush);
            }
        }
        "angry" => {
            // Sharp V-brows + scowl
            spx(&mut px, W, H, 9, 8, dark);
            spx(&mut px, W, H, 10, 8, dark);
            spx(&mut px, W, H, 11, 9, dark);
            spx(&mut px, W, H, 15, 8, dark);
            spx(&mut px, W, H, 14, 8, dark);
            spx(&mut px, W, H, 13, 9, dark);
            spx(&mut px, W, H, 11, 12, mouth_dark);
            spx(&mut px, W, H, 12, 11, mouth_dark);
            spx(&mut px, W, H, 13, 12, mouth_dark);
        }
        _ => {}
    }
    px
}

/// The everyday looks' shirts.
const CASUAL_SHIRTS: [[u8; 3]; 6] = [
    [74, 134, 204],  // denim blue
    [92, 162, 108],  // sage green
    [208, 104, 78],  // terracotta
    [218, 174, 72],  // mustard
    [114, 128, 152], // slate
    [174, 74, 96],   // burgundy
];

/// Somebody's own picture as they're drawn on foot, standing still and facing right, with whatever
/// armour they have on: for showing them somewhere else (at the wheel of a car).
pub(crate) fn likeness(u: &worldbox_core::Unit) -> worldbox_core::PixelArt {
    let own = u.avatar_art.as_deref().and_then(|a| worldbox_core::parse_pixel_art(a, worldbox_core::MAX_AVATAR_ART_DIM).ok());
    let mut p = own.unwrap_or_else(|| {
        let look = worldbox_core::village::looks::preset_of(&u.name);
        let body = if u.race == Race::Human { build_human_variant_frame(look, 0) } else { build_race_frame(u.race, 0) };
        let (shirt, face) = (build_tunic_frame(0), face_overlay("happy"));
        let (width, height) = (UNIT_W * 2, UNIT_H * 2);
        let pixels = (0..width * height)
            .map(|i| {
                let small = i / width / 2 * UNIT_W + i % width / 2;
                let on = shirt[small];
                match (face[i][3], on[3]) {
                    (1.., _) => face[i],
                    (0, 1..) => [0, 1, 2, 3].map(|c| if c < 3 { (on[c] as u16 * CASUAL_SHIRTS[look][c] as u16 / 255) as u8 } else { 255 }),
                    _ => body[small],
                }
            })
            .collect();
        worldbox_core::PixelArt { width, height, pixels }
    });
    let worn = gun_shop::worn_art(gun_shop::worn(u)).and_then(|a| worldbox_core::parse_pixel_art(&a, worldbox_core::MAX_AVATAR_ART_DIM).ok());
    if let Some(on) = worn {
        for y in 0..p.height {
            for x in 0..p.width {
                let c = on.pixels[y * on.height / p.height * on.width + x * on.width / p.width];
                if c[3] > 127 {
                    p.pixels[y * p.width + x] = c;
                }
            }
        }
    }
    p
}

/// Builds a crisp 10x10 floating pixel emote badge displayed beside the character's head.
fn build_emote_badge_10x10(images: &mut Assets<Image>, emotion: &str) -> Handle<Image> {
    const W: usize = 10;
    const H: usize = 10;
    let mut px = vec![[0u8; 4]; W * H];
    let pink = [255, 76, 132, 255];
    let gold = [255, 218, 56, 255];
    let cyan = [96, 214, 255, 255];
    let red = [248, 66, 66, 255];
    let mint = [110, 238, 168, 255];
    let white = [255, 255, 255, 255];

    match emotion {
        "love" => {
            // Crisp pixel heart
            srect(&mut px, W, H, 2, 2, 2, 2, pink);
            srect(&mut px, W, H, 6, 2, 2, 2, pink);
            srect(&mut px, W, H, 2, 3, 6, 3, pink);
            srect(&mut px, W, H, 3, 6, 4, 1, pink);
            srect(&mut px, W, H, 4, 7, 2, 1, pink);
            spx(&mut px, W, H, 3, 3, white);
        }
        "excited" | "proud" => {
            // Sparkling 4-point gold star
            srect(&mut px, W, H, 4, 1, 2, 8, gold);
            srect(&mut px, W, H, 1, 4, 8, 2, gold);
            srect(&mut px, W, H, 3, 3, 4, 4, gold);
            srect(&mut px, W, H, 4, 4, 2, 2, white);
        }
        "sleepy" => {
            // Crisp 'Z' sleep badge
            srect(&mut px, W, H, 2, 2, 6, 1, cyan);
            spx(&mut px, W, H, 6, 3, cyan);
            spx(&mut px, W, H, 5, 4, cyan);
            spx(&mut px, W, H, 4, 5, cyan);
            spx(&mut px, W, H, 3, 6, cyan);
            srect(&mut px, W, H, 2, 7, 6, 1, cyan);
        }
        "angry" => {
            // Red anger vein cross
            srect(&mut px, W, H, 2, 4, 6, 2, red);
            srect(&mut px, W, H, 4, 2, 2, 6, red);
            spx(&mut px, W, H, 2, 2, red);
            spx(&mut px, W, H, 7, 2, red);
            spx(&mut px, W, H, 2, 7, red);
            spx(&mut px, W, H, 7, 7, red);
        }
        "tipsy" => {
            // A mug of beer
            srect(&mut px, W, H, 2, 3, 5, 6, gold);
            srect(&mut px, W, H, 2, 1, 5, 2, white);
            srect(&mut px, W, H, 7, 4, 1, 1, gold);
            srect(&mut px, W, H, 8, 4, 1, 3, gold);
            srect(&mut px, W, H, 7, 7, 1, 1, gold);
        }
        "drunk" => {
            // Seeing stars: a dizzy swirl
            srect(&mut px, W, H, 2, 1, 6, 1, gold);
            srect(&mut px, W, H, 8, 2, 1, 5, gold);
            srect(&mut px, W, H, 3, 7, 5, 1, gold);
            srect(&mut px, W, H, 2, 4, 1, 3, gold);
            srect(&mut px, W, H, 3, 3, 3, 1, gold);
            srect(&mut px, W, H, 6, 4, 1, 2, gold);
            srect(&mut px, W, H, 4, 5, 2, 1, gold);
        }
        "sad" => {
            // Blue raindrop / tear
            srect(&mut px, W, H, 4, 1, 2, 2, cyan);
            srect(&mut px, W, H, 3, 3, 4, 4, cyan);
            srect(&mut px, W, H, 4, 7, 2, 1, cyan);
            spx(&mut px, W, H, 4, 4, white);
        }
        "surprised" => {
            // Bright yellow '!'
            srect(&mut px, W, H, 4, 1, 2, 5, gold);
            srect(&mut px, W, H, 4, 7, 2, 2, gold);
        }
        "chill" => {
            // Mint music note
            srect(&mut px, W, H, 4, 2, 4, 1, mint);
            srect(&mut px, W, H, 4, 2, 1, 5, mint);
            srect(&mut px, W, H, 7, 2, 1, 4, mint);
            srect(&mut px, W, H, 2, 6, 3, 2, mint);
            srect(&mut px, W, H, 5, 5, 3, 2, mint);
        }
        "focused" => {
            // Crisp cyan sweat/focus spark
            srect(&mut px, W, H, 4, 2, 2, 6, cyan);
            srect(&mut px, W, H, 2, 4, 6, 2, cyan);
        }
        "task_brew" => {
            // Steaming coffee cup / mug
            let mug = [166, 108, 62, 255];
            let steam = [235, 240, 248, 255];
            spx(&mut px, W, H, 3, 1, steam);
            spx(&mut px, W, H, 5, 2, steam);
            srect(&mut px, W, H, 2, 4, 5, 4, mug);
            srect(&mut px, W, H, 3, 4, 3, 1, [92, 54, 28, 255]);
            spx(&mut px, W, H, 7, 5, mug);
            spx(&mut px, W, H, 7, 6, mug);
            srect(&mut px, W, H, 2, 8, 5, 1, white);
        }
        "task_read" => {
            // Open book
            let cover = [176, 62, 58, 255];
            let page = [248, 242, 224, 255];
            let ink = [110, 104, 96, 255];
            srect(&mut px, W, H, 1, 3, 8, 5, cover);
            srect(&mut px, W, H, 2, 2, 3, 5, page);
            srect(&mut px, W, H, 5, 2, 3, 5, page);
            spx(&mut px, W, H, 3, 4, ink);
            spx(&mut px, W, H, 6, 4, ink);
        }
        "task_music" => {
            // Golden beamed music note
            srect(&mut px, W, H, 3, 2, 5, 1, gold);
            srect(&mut px, W, H, 3, 2, 1, 5, gold);
            srect(&mut px, W, H, 7, 2, 1, 4, gold);
            srect(&mut px, W, H, 2, 6, 2, 2, gold);
            srect(&mut px, W, H, 6, 5, 2, 2, gold);
        }
        "task_work" => {
            // Crisp wrench / hammer tool spark
            let steel = [200, 212, 226, 255];
            let wood = [164, 108, 54, 255];
            srect(&mut px, W, H, 2, 2, 5, 2, steel);
            srect(&mut px, W, H, 4, 4, 2, 4, wood);
            spx(&mut px, W, H, 7, 2, gold);
        }
        "task_chalk" => {
            // Classroom chalkboard / pencil spark
            let board = [58, 128, 86, 255];
            srect(&mut px, W, H, 1, 2, 8, 5, board);
            srect(&mut px, W, H, 2, 3, 3, 1, white);
            srect(&mut px, W, H, 2, 5, 5, 1, gold);
            spx(&mut px, W, H, 6, 3, white);
        }
        "task_science" => {
            // Bubbling cyan flask
            let glass = [196, 238, 255, 255];
            srect(&mut px, W, H, 4, 2, 2, 2, glass);
            srect(&mut px, W, H, 3, 4, 4, 2, glass);
            srect(&mut px, W, H, 2, 6, 6, 2, cyan);
            spx(&mut px, W, H, 5, 1, mint);
            spx(&mut px, W, H, 3, 6, white);
        }
        "task_aim" => {
            // Red/gold target reticle
            srect(&mut px, W, H, 3, 1, 4, 1, red);
            srect(&mut px, W, H, 3, 8, 4, 1, red);
            srect(&mut px, W, H, 1, 3, 1, 4, red);
            srect(&mut px, W, H, 8, 3, 1, 4, red);
            srect(&mut px, W, H, 3, 3, 4, 4, white);
            srect(&mut px, W, H, 4, 4, 2, 2, red);
        }
        "task_pray" => {
            // Warm golden cross / halo spark
            srect(&mut px, W, H, 4, 1, 2, 8, gold);
            srect(&mut px, W, H, 2, 3, 6, 2, gold);
            spx(&mut px, W, H, 4, 3, white);
        }
        "task_eat" => {
            // Warm golden plate & pie slice
            srect(&mut px, W, H, 2, 5, 6, 3, white);
            srect(&mut px, W, H, 3, 3, 4, 3, [232, 162, 68, 255]);
            spx(&mut px, W, H, 4, 4, red);
        }
        "task_chat" => {
            // Compact warm speech bubble
            srect(&mut px, W, H, 2, 2, 6, 4, white);
            spx(&mut px, W, H, 3, 6, white);
            spx(&mut px, W, H, 3, 4, [66, 74, 92, 255]);
            spx(&mut px, W, H, 5, 4, [66, 74, 92, 255]);
            spx(&mut px, W, H, 7, 4, [66, 74, 92, 255]);
        }
        // Normal "happy" (mildly happy): clean silhouette without a floating badge
        _ => {}
    }
    outline_opaque(&mut px, W, H);
    make_rgba_image(images, W, H, px)
}

/// Maps an indoor room waypoint description to a task animation category.
fn classify_indoor_task(activity: &str) -> &'static str {
    let s = activity.to_ascii_lowercase();
    if s.is_empty() {
        return "";
    }
    if s.contains("sleep") || s.contains("nap") || s.contains("honeymoon") || s.contains("resting in") {
        "sleep"
    } else if s.contains("coffee") || s.contains("tea") || s.contains("brew") || s.contains("barista") {
        "brew"
    } else if s.contains("experiment") || s.contains("science") || s.contains("cistern") || s.contains("herb") {
        "science"
    } else if s.contains("equation") || s.contains("homeroom") || s.contains("notes") || s.contains("deeds")
        || s.contains("permit") || s.contains("financ") || s.contains("radio") || s.contains("weather")
    {
        "chalk"
    } else if s.contains("music") || s.contains("hymn") || s.contains("choir") || s.contains("stage")
        || s.contains("chime") || s.contains("bandstand") || s.contains("cheering") || s.contains("dance")
    {
        "music"
    } else if s.contains("target") || s.contains("sight") || s.contains("shot") || s.contains("billiard")
        || s.contains("diamond") || s.contains("gearing") || s.contains("warming up")
    {
        "aim"
    } else if s.contains("read") || s.contains("book") || s.contains("atlas") || s.contains("study")
        || s.contains("storytime") || s.contains("maps") || s.contains("reference") || s.contains("paint")
    {
        "read"
    } else if s.contains("sanctuary") || s.contains("pray") || s.contains("reflect") || s.contains("stained") {
        "pray"
    } else if s.contains("eat") || s.contains("lunch") || s.contains("pie") || s.contains("hot dog")
        || s.contains("picnic") || s.contains("cook") || s.contains("concession") || s.contains("produce")
    {
        "eat"
    } else if s.contains("bar") || s.contains("stor") || s.contains("hearth") || s.contains("lounge")
        || s.contains("council") || s.contains("mayor") || s.contains("gallery") || s.contains("patio")
        || s.contains("garden") || s.contains("koi") || s.contains("bloom")
    {
        "chat"
    } else if s.contains("restor") || s.contains("garage") || s.contains("lift") || s.contains("valve")
        || s.contains("gauge") || s.contains("inventory") || s.contains("barrel") || s.contains("parts")
        || s.contains("locker") || s.contains("craft") || s.contains("supply") || s.contains("hardware")
        || s.contains("telescope") || s.contains("unpack") || s.contains("bath") || s.contains("gear")
        || s.contains("curio") || s.contains("heirloom") || s.contains("coupe")
    {
        "work"
    } else {
        "chat"
    }
}

/// Computes a smooth, classic 2D game up-and-down indoor task animation `(dx, dy, rot, scale, legs, badge_key)`.
fn indoor_task_anim(task: &str, elapsed: f32, unit_id: u32) -> (f32, f32, Quat, Vec3, bool, Option<&'static str>) {
    let p = elapsed * 3.0 + unit_id as f32 * 1.37;
    match task {
        "sleep" => {
            let breath = (p * 0.45).sin() * 0.5 + 0.5;
            let sy = 1.0 - breath * 0.04;
            let sx = 1.0 + breath * 0.03;
            (0.0, breath * 0.35, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), false, Some("sleepy"))
        }
        "brew" => {
            let bob = (p * 1.25).sin().abs();
            let sy = 1.0 + (bob - 0.5) * 0.04;
            let sx = 1.0 - (bob - 0.5) * 0.03;
            (0.0, bob * 0.85, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), false, Some("task_brew"))
        }
        "science" => {
            let bob = (p * 1.6).sin().abs();
            let sy = 1.0 + (bob - 0.5) * 0.05;
            let sx = 1.0 - (bob - 0.5) * 0.03;
            (0.0, bob * 0.95, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), false, Some("task_science"))
        }
        "chalk" => {
            let bob = (p * 1.9).sin().abs();
            (0.0, bob * 0.8, Quat::IDENTITY, Vec3::ONE, false, Some("task_chalk"))
        }
        "music" => {
            let bounce = (p * 1.65).sin().abs();
            let sx = 1.0 + (0.4 - bounce) * 0.07;
            let sy = 1.0 + (bounce - 0.4) * 0.07;
            (0.0, bounce * 1.4, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), true, Some("task_music"))
        }
        "aim" => {
            let cycle = (p * 0.55).sin();
            let pop = if cycle > 0.88 { ((cycle - 0.88) / 0.12).sin() } else { 0.0 };
            let breath = (p * 0.7).sin().abs() * 0.25;
            (0.0, breath + pop * 0.65, Quat::IDENTITY, Vec3::ONE, false, Some("task_aim"))
        }
        "read" => {
            let bob = (p * 0.75).sin().abs();
            (0.0, bob * 0.45, Quat::IDENTITY, Vec3::ONE, false, Some("task_read"))
        }
        "pray" => {
            let bob = (p * 0.6).sin() * 0.5 + 0.5;
            (0.0, bob * 0.6, Quat::IDENTITY, Vec3::ONE, false, Some("task_pray"))
        }
        "eat" => {
            let bob = (p * 1.8).sin().abs();
            let sx = 1.0 + bob * 0.04;
            let sy = 1.0 - bob * 0.03;
            (0.0, bob * 0.55, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), false, Some("task_eat"))
        }
        "work" => {
            let bob = (p * 1.55).sin().abs();
            let sx = 1.0 + (0.4 - bob) * 0.05;
            let sy = 1.0 + (bob - 0.4) * 0.05;
            (0.0, bob * 1.0, Quat::IDENTITY, Vec3::new(sx, sy, 1.0), false, Some("task_work"))
        }
        "chat" => {
            let bob = (p * 1.25).sin().abs();
            (0.0, bob * 0.7, Quat::IDENTITY, Vec3::ONE, false, Some("task_chat"))
        }
        _ => (0.0, 0.0, Quat::IDENTITY, Vec3::ONE, false, None),
    }
}

/// Computes exact local `(translation, rotation, size)` for a character's 1 active held item
/// according to the strict `hold_style` rules (`sword`, `tool`, `torch`, `mascot`, `shield`, `wear_hat`).
fn hold_pose_transform(style: &str, flip: bool, walk_bob: f32) -> (Vec3, Quat, Vec2) {
    let size = Vec2::splat(AVATAR_TALL * worldbox_core::village::scale::carried(style));
    let dir = if flip { -1.0 } else { 1.0 };
    match style {
        "sword" => (
            Vec3::new(dir * 5.2, 1.4 + walk_bob, 0.045),
            Quat::from_rotation_z(-dir * 0.18),
            size,
        ),
        "tool" => (
            Vec3::new(dir * 5.0, 1.6 + walk_bob, 0.045),
            Quat::from_rotation_z(-dir * 0.10),
            size,
        ),
        "torch" => (
            Vec3::new(dir * 4.8, 2.6 + walk_bob * 0.8, 0.045),
            Quat::IDENTITY,
            size,
        ),
        "shield" => (
            Vec3::new(dir * 3.4, -0.4 + walk_bob * 0.5, 0.046),
            Quat::IDENTITY,
            size,
        ),
        // (Worn, not carried: as wide as the head.)
        "wear_hat" => (
            Vec3::new(0.0, 6.4 + walk_bob * 0.6, 0.048),
            Quat::IDENTITY,
            Vec2::splat(8.0),
        ),
        // (Held across the chest, or up to the lips, while it's played.)
        "play" => (Vec3::new(dir * 1.5, -1.0 + walk_bob, 0.047), Quat::from_rotation_z(-dir * 0.30), size * 1.12),
        "blow" => (Vec3::new(dir * 4.9, 1.5 + walk_bob, 0.047), Quat::from_rotation_z(dir * 0.08), size * 0.95),
        // "mascot" and default handheld object
        _ => (
            Vec3::new(dir * 4.8, 0.6 + walk_bob, 0.045),
            Quat::IDENTITY,
            size,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_unit_sprites(
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    mut persist: ResMut<PersistRes>,
    chat: Res<ChatRes>,
    bank: Res<UnitSpriteBank>,
    mut images: ResMut<Assets<Image>>,
    mut pool: ResMut<UnitVisualPool>,
    mut commands: Commands,
    mut tf_q: Query<&mut Transform>,
    mut sp_q: Query<&mut Sprite>,
    mut vis_q: Query<&mut Visibility>,
) {
    let world = &sandbox.world;
    let dt = time.delta_secs().min(0.1);
    let unit_size = Vec2::new(9.5, 12.6);

    // Constant-velocity ~115ms jitter-buffer playout clock shared by all characters:
    // Absorbs internet packet arrival jitter so agents walking together glide in lockstep!
    let use_jitter_buffer = crate::persist::is_authoritative_mode() && persist.latest_auth_tick > 0;
    let ticks_per_sec = 20.0 * (sandbox.sim_speed.max(1) as f64);
    let buffer_ticks = ticks_per_sec * 0.115;
    if use_jitter_buffer {
        let target_playout = (persist.latest_auth_tick as f64 - buffer_ticks).max(0.0);
        if !persist.playout_initialized
            || (persist.playout_tick - target_playout).abs() > ticks_per_sec * 0.45
        {
            persist.playout_tick = target_playout;
            persist.playout_initialized = true;
        } else {
            if sandbox.sim_speed > 0 {
                persist.playout_tick += ticks_per_sec * (dt as f64);
            }
            // Gentle clock-drift phase-lock without causing stop-and-surge velocity waves
            let drift_alpha = 1.0 - (-3.5 * (dt as f64)).exp();
            persist.playout_tick += (target_playout - persist.playout_tick) * drift_alpha;
        }
        persist.playout_tick = persist.playout_tick.min(persist.latest_auth_tick as f64);
    }
    let playout_tick = persist.playout_tick;

    let mut k_colors: Vec<[u8; 3]> = vec![[180, 174, 164]; 32];
    for k in &world.kingdoms {
        if k.alive && (k.id as usize) < k_colors.len() {
            k_colors[k.id as usize] = k.color;
        }
    }

    // (Somebody who's just been met is made again, with their name over them.)
    let strangers = sandbox.strangers;
    let alive: HashMap<u32, (&str, &str)> = world.units.iter().map(|u| (u.id, (u.name.as_str(), strangers.name(&u.name)))).collect();
    let dead_ids: Vec<u32> = pool
        .map
        .iter()
        .filter(|(id, vis)| alive.get(id) != Some(&(vis.name.as_str(), vis.label.as_str())))
        .map(|(id, _)| *id)
        .collect();
    for id in dead_ids {
        if let Some(vis) = pool.map.remove(&id) {
            commands.entity(vis.root).despawn_recursive();
        }
        persist.unit_samples.remove(&id);
    }

    for u in &world.units {
        // Sample linearly interpolated position from jitter buffer when in authoritative mode
        let (mut interp_x, mut interp_y, mut interp_rx, mut interp_ry) =
            (u.x, u.y, u.home_room_x, u.home_room_y);
        let mut from_buffer = false;
        if use_jitter_buffer {
            if let Some(q) = persist.unit_samples.get_mut(&u.id) {
                while q.len() > 2 && (q[1].tick as f64) <= playout_tick {
                    q.pop_front();
                }
                if q.len() >= 2 {
                    let mut matched = false;
                    for pair in q.iter().zip(q.iter().skip(1)) {
                        let (s0, s1) = pair;
                        if s0.inside_home == u.inside_home
                            && s1.inside_home == u.inside_home
                            && (s0.tick as f64) <= playout_tick
                            && playout_tick <= (s1.tick as f64)
                        {
                            let span = (s1.tick.saturating_sub(s0.tick)).max(1) as f64;
                            let frac = ((playout_tick - s0.tick as f64) / span).clamp(0.0, 1.0) as f32;
                            interp_x = s0.x + (s1.x - s0.x) * frac;
                            interp_y = s0.y + (s1.y - s0.y) * frac;
                            interp_rx = s0.home_room_x + (s1.home_room_x - s0.home_room_x) * frac;
                            interp_ry = s0.home_room_y + (s1.home_room_y - s0.home_room_y) * frac;
                            matched = true;
                            from_buffer = true;
                            break;
                        }
                    }
                    if !matched {
                        if let Some(last) = q.back() {
                            if last.inside_home == u.inside_home && playout_tick >= last.tick as f64 {
                                interp_x = last.x;
                                interp_y = last.y;
                                interp_rx = last.home_room_x;
                                interp_ry = last.home_room_y;
                                from_buffer = true;
                            } else if let Some(first) = q.front() {
                                if first.inside_home == u.inside_home {
                                    interp_x = first.x;
                                    interp_y = first.y;
                                    interp_rx = first.home_room_x;
                                    interp_ry = first.home_room_y;
                                    from_buffer = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        let gx = (interp_x as usize).clamp(0, WORLD_W - 1);
        let gy = (interp_y as usize).clamp(0, WORLD_H - 1);
        let on_boat = u.inside_home.is_none() && u.has_boat && world.tile(gx, gy).is_water();
        let wave_bob = if on_boat {
            (time.elapsed_secs() * 3.6 + u.id as f32 * 1.3).sin() * 0.65
        } else {
            0.0
        };
        let expanded_home = crate::buildings::active_expanded_home(&sandbox);
        let (target_wx, base_wy, target_wz, root_visible, root_scale, anim_x, anim_y) =
            if let Some((hx, hy)) = u.inside_home {
                if let Some((ehx, ehy)) = expanded_home {
                    if (hx, hy) == (ehx, ehy) {
                        let pos = crate::buildings::indoor_unit_world_pos_for_sandbox(
                            &sandbox,
                            hx,
                            hy,
                            interp_rx,
                            interp_ry,
                        );
                        (
                            pos.x,
                            // (Standing, their feet are where they stand, however big they're drawn.)
                            pos.y + if u.seat.is_some() { 0.0 } else { (INDOORS_SCALE - 1.0) * 5.0 },
                            // (Sitting, it's the middle of them that's there, and they're in front of the seat.)
                            crate::buildings::room_depth(interp_ry * 50.0 + if u.seat.is_some() { 1.5 } else { 0.0 }),
                            true,
                            INDOORS_SCALE,
                            interp_rx * 80.0,
                            interp_ry * 50.0,
                        )
                    } else {
                        (0.0, 0.0, 2.65, false, 1.0f32, interp_rx * 10.0, interp_ry * 10.0)
                    }
                } else {
                    let open = crate::buildings::is_home_open(&sandbox, hx, hy);
                    let pos = crate::buildings::indoor_unit_world_pos_for_world(
                        world,
                        hx,
                        hy,
                        interp_rx,
                        interp_ry,
                    );
                    (
                        pos.x,
                        pos.y,
                        2.65 + interp_ry * 0.2,
                        open,
                        1.0f32,
                        interp_rx * 10.0,
                        interp_ry * 10.0,
                    )
                }
            } else {
                let wx = (interp_x / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W;
                let wy = (0.5 - interp_y / WORLD_H as f32) * WORLD_SPRITE_H;
                let wz = crate::render::depth(interp_y);
                (wx, wy + 2.0, wz, expanded_home.is_none(), 1.0f32, interp_x, interp_y)
            };
        let target_wy = base_wy + wave_bob;
        let r_idx = match u.race {
            Race::Human => 0,
            Race::Elf => 1,
            Race::Orc => 2,
            Race::Dwarf => 3,
        };
        // (By their name: whatever else they go by changes from one part of the map to the next.)
        let v_idx = worldbox_core::village::looks::preset_of(&u.name);
        let tunic_rgb = if let Some(kid) = u.kingdom_id {
            k_colors.get(kid as usize).copied().unwrap_or([210, 210, 210])
        } else {
            CASUAL_SHIRTS[v_idx]
        };
        let tunic_col = if u.attack_flash > 0 {
            Color::WHITE
        } else {
            Color::srgb(
                tunic_rgb[0] as f32 / 255.0,
                tunic_rgb[1] as f32 / 255.0,
                tunic_rgb[2] as f32 / 255.0,
            )
        };
        let body_tint = if u.attack_flash > 0 {
            Color::srgb(1.4, 1.4, 1.4)
        } else {
            Color::WHITE
        };

        let weapon_img = if u.inventory.has_bow() {
            Some(bank.weapon_bow.clone())
        } else if matches!(u.inventory.weapon, Some(ItemKind::DiamondSword))
            || matches!(u.inventory.tool, Some(ItemKind::DiamondPickaxe))
        {
            Some(bank.weapon_diamond.clone())
        } else if u.inventory.has_iron_gear() {
            Some(bank.weapon_iron.clone())
        } else if u.inventory.weapon.is_some() || u.inventory.tool.is_some() {
            Some(bank.weapon_wood.clone())
        } else {
            None
        };

        let show_shield = u.inventory.has_shield();
        let show_torch = u.inventory.has_torch();
        let badge_img = if u.traits.has(Traits::GENIUS) || u.traits.has(Traits::BLESSED) {
            Some(bank.crown_genius.clone())
        } else if u.traits.has(Traits::CURSED) || u.traits.has(Traits::STUPID) {
            Some(bank.halo_cursed.clone())
        } else {
            None
        };
        let show_chat = chat
            .active_bubble
            .as_ref()
            .map(|b| b.speaker_id == u.id)
            .unwrap_or(false);

        let elapsed = time.elapsed_secs();
        let held_custom_info: Option<(Handle<Image>, &str, &str, ItemRarity)> = u
            .held_item_id
            .and_then(|hid| u.custom_items.iter().find(|it| it.id == hid))
            .and_then(|it| {
                let total_frames = 1 + it.anim_frames.len();
                let frame_idx = if total_frames > 1 && it.anim_fps > 0 {
                    ((elapsed * it.anim_fps as f32) as usize) % total_frames
                } else {
                    0
                };
                let expr: &str = if frame_idx == 0 {
                    &it.art
                } else {
                    &it.anim_frames[frame_idx - 1]
                };
                let handle = if let Some(h) = pool.custom_item_cache.get(expr) {
                    h.clone()
                } else {
                    let h = crate::buildings::pixel_art_to_image(
                        &mut images,
                        expr,
                        worldbox_core::MAX_ITEM_ART_DIM,
                    )?;
                    pool.custom_item_cache.insert(expr.to_string(), h.clone());
                    h
                };
                let (style, motion) = match u.playing.as_ref().filter(|p| p.on == it.name).map(|p| p.voice) {
                    Some(4..=6) => ("blow", "strum"),
                    Some(_) => ("play", "strum"),
                    None => (it.hold_style.as_str(), it.anim_motion.as_str()),
                };
                Some((handle, style, motion, it.rarity))
            });
        // While a drink's going down, it's what's in hand; on the floor, nothing is.
        let settled = worldbox_core::village::seats::seat_of(world, u).map_or(true, |s| {
            let (x, y) = s.at;
            (interp_rx - x).abs() < 0.006 && (interp_ry - y).abs() < 0.006
        });
        let sip = pool.map.get_mut(&u.id).and_then(|v| v.drinking.look(u.drinks, u.is_out(), settled, elapsed));
        let having = sip.filter(|_| u.last_drink > 0).map(|s| bar::drink_art_at(u.last_drink as usize - 1, s.left));
        let held_custom_info = match having {
            _ if u.is_out() || worldbox_core::village::at_home::asleep(world, u) => None,
            None => held_custom_info,
            Some(art) => {
                if !pool.custom_item_cache.contains_key(art) {
                    if let Some(h) = crate::buildings::pixel_art_to_image(&mut images, art, worldbox_core::MAX_ITEM_ART_DIM) {
                        pool.custom_item_cache.insert(art.to_string(), h);
                    }
                }
                pool.custom_item_cache.get(art).map(|h| (h.clone(), "tool", "none", ItemRarity::Common))
            }
        };

        // Armour from the gun shop
        let worn_img: Option<Handle<Image>> = if u.worn == [0; 3] {
            None
        } else {
            let on = gun_shop::worn(u);
            if !pool.worn_cache.contains_key(&on) {
                if let Some(h) = gun_shop::worn_art(on)
                    .and_then(|art| crate::buildings::pixel_art_to_image(&mut images, &art, worldbox_core::MAX_AVATAR_ART_DIM))
                {
                    pool.worn_cache.insert(on, h);
                }
            }
            pool.worn_cache.get(&on).cloned()
        };

        // Evaluate active character emote/pose/interaction animation (dance, jump, yoga, wave, spin, high_five, hug, bow, toast, spar, cheer, custom)
        let (emote_dx, emote_dy, emote_rot, emote_scale, emote_legs, emote_face_left) =
            if let Some(ref anim) = u.active_anim {
                let phase = elapsed * (anim.speed.max(1) as f32) * 1.4 + (u.id as f32 * 0.7);
                let amp = anim.amp_y as f32;
                let tilt = (anim.tilt_deg as f32).to_radians();
                let sq = (anim.squash as f32) / 100.0;
                let lunge_amp = anim.lunge_x as f32;
                let (lunge_dir, force_face) = if let Some(tid) = anim.target_unit_id {
                    if let Some(tu) = world.units.iter().find(|other| other.id == tid) {
                        let diff = if u.inside_home.is_some() && u.inside_home == tu.inside_home {
                            tu.home_room_x - u.home_room_x
                        } else {
                            tu.x - u.x
                        };
                        if diff.abs() > 0.01 {
                            (if diff < 0.0 { -1.0 } else { 1.0 }, Some(diff < 0.0))
                        } else {
                            (1.0, None)
                        }
                    } else {
                        (1.0, None)
                    }
                } else {
                    (if u.target_x < u.x { -1.0 } else { 1.0 }, None)
                };
                match anim.style.as_str() {
                    "dance" => {
                        let bounce = phase.sin().abs();
                        let dy = bounce * amp;
                        let dx = (phase * 0.5).sin() * lunge_amp;
                        let rot = Quat::from_rotation_z((phase * 0.5).sin() * tilt);
                        let sx = 1.0 + (0.5 - bounce) * sq;
                        let sy = 1.0 + (bounce - 0.5) * sq;
                        (dx, dy, rot, Vec3::new(sx, sy, 1.0), true, force_face)
                    }
                    "jump" | "cheer" => {
                        let hop = phase.sin().abs();
                        let dy = hop * amp;
                        let dx = hop * lunge_amp * lunge_dir;
                        let rot = Quat::from_rotation_z(phase.cos() * tilt * 0.4);
                        let sx = 1.0 + (0.35 - hop) * sq;
                        let sy = 1.0 + (hop - 0.35) * sq;
                        (dx, dy, rot, Vec3::new(sx, sy, 1.0), false, force_face)
                    }
                    "yoga" => {
                        let lev = (phase.sin() * 0.5 + 0.5) * amp;
                        let rot = Quat::from_rotation_z((phase * 0.5).sin() * tilt);
                        let breathe = 1.0 + phase.sin() * (sq * 0.5);
                        (
                            0.0,
                            lev,
                            rot,
                            Vec3::new(breathe, 1.0 / breathe.max(0.7), 1.0),
                            false,
                            force_face,
                        )
                    }
                    "wave" => {
                        let hop = (phase * 0.5).sin().abs() * amp;
                        let rot = Quat::from_rotation_z(phase.sin() * tilt);
                        (0.0, hop, rot, Vec3::ONE, false, force_face)
                    }
                    "spin" => {
                        let dy = (phase * 0.5).sin().abs() * amp;
                        let rot = Quat::from_rotation_z(phase * 1.2);
                        (0.0, dy, rot, Vec3::ONE, true, force_face)
                    }
                    "hug" | "bow" => {
                        let lean = phase.sin() * 0.5 + 0.5;
                        let dx = lean * lunge_amp * lunge_dir;
                        let dy = lean * amp;
                        let rot = Quat::from_rotation_z(-lunge_dir * lean * tilt);
                        let sx = 1.0 + lean * (sq * 0.5);
                        let sy = 1.0 - lean * (sq * 0.35);
                        (dx, dy, rot, Vec3::new(sx, sy, 1.0), false, force_face)
                    }
                    "high_five" | "toast" | "spar" => {
                        let pulse = phase.sin().abs();
                        let dx = pulse * lunge_amp * lunge_dir;
                        let dy = pulse * amp;
                        let rot = Quat::from_rotation_z(-lunge_dir * pulse * tilt);
                        let sx = 1.0 + (0.4 - pulse) * sq;
                        let sy = 1.0 + (pulse - 0.4) * sq;
                        (dx, dy, rot, Vec3::new(sx, sy, 1.0), false, force_face)
                    }
                    _ => {
                        let hop = phase.sin().abs();
                        let dx = hop * lunge_amp * lunge_dir;
                        let dy = hop * amp;
                        let rot = Quat::from_rotation_z(-lunge_dir * phase.sin() * tilt);
                        let sx = 1.0 + (0.5 - hop) * sq;
                        let sy = 1.0 + (hop - 0.5) * sq;
                        (dx, dy, rot, Vec3::new(sx, sy, 1.0), false, force_face)
                    }
                }
            } else if u.attack_flash > 0 {
                // Crisp chopping / axe-swing animation (lean forward into tree, chop down, subtle squash)
                let swing =
                    ((u.attack_flash as f32 / 6.0).clamp(0.0, 1.0) * std::f32::consts::PI).sin();
                let dir = if u.target_x < u.x { 1.0 } else { -1.0 };
                let dy = swing * 1.4;
                let rot = Quat::from_rotation_z(dir * swing * 0.28);
                let scale = Vec3::new(1.0 + swing * 0.08, 1.0 - swing * 0.06, 1.0);
                (0.0, dy, rot, scale, false, None)
            } else {
                (0.0, 0.0, Quat::IDENTITY, Vec3::ONE, false, None)
            };

        let pool_ref = &mut *pool;
        if let Some(vis) = pool_ref.map.get_mut(&u.id) {
            let gap_x = target_wx - vis.vis_wx;
            let gap_y = base_wy - vis.vis_wy;
            let gap_sq = gap_x * gap_x + gap_y * gap_y;

            let prev_vis_wx = vis.vis_wx;
            let prev_vis_wy = vis.vis_wy;
            if gap_sq > 48.0 * 48.0 {
                // Large jump (respawn or entering/exiting a house): snap cleanly
                vis.vis_wx = target_wx;
                vis.vis_wy = base_wy;
            } else if from_buffer {
                // Constant-velocity jitter-buffer playback with tight micro-blend (~35ms) for butter-smooth corners
                let alpha = 1.0 - (-28.0 * dt).exp();
                vis.vis_wx += gap_x * alpha;
                vis.vis_wy += gap_y * alpha;
            } else {
                // Fallback 60 FPS smooth exponential glide (offline mode / single sample)
                let rate = 12.0 * (sandbox.sim_speed.max(1) as f32).sqrt();
                let alpha = 1.0 - (-rate * dt).exp();
                vis.vis_wx += gap_x * alpha;
                vis.vis_wy += gap_y * alpha;
            }

            let dx = anim_x - vis.last_x;
            let dy = anim_y - vis.last_y;
            let vis_dx = vis.vis_wx - prev_vis_wx;
            let vis_dy = vis.vis_wy - prev_vis_wy;
            let sim_moved = (dx * dx + dy * dy) > 0.0001;
            let visual_gliding = (vis_dx * vis_dx + vis_dy * vis_dy) > 0.002 || gap_sq > 0.09;

            if let Some(fl) = emote_face_left {
                vis.facing_left = fl;
            } else if vis_dx.abs() > 0.04 {
                vis.facing_left = vis_dx < 0.0;
            } else if dx.abs() > 0.015 {
                vis.facing_left = dx < 0.0;
            } else if gap_x.abs() > 0.2 {
                vis.facing_left = gap_x < 0.0;
            }

            if sim_moved || visual_gliding {
                vis.move_hold = 0.14;
            } else {
                vis.move_hold = (vis.move_hold - dt).max(0.0);
            }

            let (task_dx, task_dy, task_rot, task_scale, task_legs, task_badge) = if let Some((hx, hy)) =
                u.inside_home
            {
                if root_visible
                    && vis.move_hold <= 0.0
                    && u.active_anim.is_none()
                    && u.attack_flash == 0
                {
                    // (What there is to do in a house somebody built shows by where they're stood.)
                    let at_home = worldbox_core::village::at_home::doing(world, u);
                    let activity_label: &str = if u.playing.is_some() {
                        "Making music"
                    } else if let Some(doing) = at_home {
                        doing
                    } else if !u.home_activity.is_empty()
                        && u.home_activity != "Resting at home"
                        && u.home_activity != "Heading to the front door"
                    {
                        u.home_activity
                    } else {
                        let spots = world.home_spots_for(hx, hy);
                        spots
                            .iter()
                            .min_by(|a, b| {
                                let da = (a.0 - interp_rx).powi(2) + (a.1 - interp_ry).powi(2);
                                let db = (b.0 - interp_rx).powi(2) + (b.1 - interp_ry).powi(2);
                                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|s| s.2)
                            .unwrap_or("")
                    };
                    let task_kind = match classify_indoor_task(activity_label) {
                        "chat" | "aim" if at_home.is_some() => "",
                        kind => kind,
                    };
                    indoor_task_anim(task_kind, elapsed, u.id)
                } else {
                    (0.0, 0.0, Quat::IDENTITY, Vec3::ONE, false, None)
                }
            } else {
                (0.0, 0.0, Quat::IDENTITY, Vec3::ONE, false, None)
            };

            let moved = vis.move_hold > 0.0 || emote_legs || task_legs;
            if moved && !on_boat {
                vis.walk_phase = (vis.walk_phase + dt * 11.0 * (sandbox.sim_speed.max(1) as f32).sqrt())
                    % std::f32::consts::TAU;
            } else {
                vis.walk_phase = 0.0;
            }
            vis.last_x = anim_x;
            vis.last_y = anim_y;

            let frame_idx = if moved && !on_boat {
                if vis.walk_phase.sin() >= 0.0 {
                    1
                } else {
                    2
                }
            } else {
                0
            };
            let flip = vis.facing_left;
            let walk_bob = if moved && !on_boat {
                vis.walk_phase.sin() * 0.45
            } else {
                0.0
            };

            let custom_avatar: Option<(Handle<Image>, Vec2)> = u.avatar_art.as_deref().and_then(|base| {
                let expr: &str = if u.avatar_frames.is_empty() {
                    base
                } else if u.avatar_fps > 0 {
                    let total = 1 + u.avatar_frames.len();
                    let fi = ((elapsed * u.avatar_fps as f32) as usize) % total;
                    if fi == 0 {
                        base
                    } else {
                        u.avatar_frames[fi - 1].as_str()
                    }
                } else if moved && !on_boat {
                    let idx = if vis.walk_phase.sin() >= 0.0 {
                        0
                    } else {
                        1.min(u.avatar_frames.len() - 1)
                    };
                    u.avatar_frames[idx].as_str()
                } else {
                    base
                };
                if let Some(cached) = pool_ref.custom_avatar_cache.get(expr) {
                    Some(cached.clone())
                } else {
                    let parsed =
                        worldbox_core::parse_pixel_art(expr, worldbox_core::MAX_AVATAR_ART_DIM)
                            .ok()?;
                    let aspect = parsed.width as f32 / parsed.height.max(1) as f32;
                    let h_world = AVATAR_TALL;
                    let w_world = (h_world * aspect).clamp(8.5, 16.0);
                    let handle = make_rgba_image(&mut images, parsed.width, parsed.height, parsed.pixels);
                    let entry = (handle, Vec2::new(w_world, h_world));
                    pool_ref
                        .custom_avatar_cache
                        .insert(expr.to_string(), entry.clone());
                    Some(entry)
                }
            });
            let has_custom_avatar = custom_avatar.is_some();
            // Gentle classic up-and-down walk bounce (no left-right rocking)
            let av_walk_rot = Quat::IDENTITY;
            let av_walk_dy = if has_custom_avatar && moved && !on_boat {
                vis.walk_phase.sin().abs() * 0.7
            } else {
                0.0
            };

            let eff_dx = emote_dx + task_dx;
            let eff_dy = emote_dy + task_dy;
            let eff_rot = emote_rot * task_rot;
            let eff_scale = emote_scale * task_scale;
            // Tipsy sways, drunk sways a lot, and passed out is flat on the floor.
            let (eff_dx, eff_dy, eff_rot, eff_scale) = if u.is_out() {
                let breath = 1.0 + (elapsed * 1.6).sin() * 0.02;
                (0.0, -2.0, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(breath, 1.0, 1.0))
            } else if u.drinks >= bar::TIPSY {
                let k = if u.drinks >= bar::DRUNK { 1.0 } else { 0.45 };
                let t = elapsed * 1.7 + u.id as f32;
                let lean = (t.sin() + (t * 0.53).sin() * 0.6) * k;
                (eff_dx + lean * 1.5, eff_dy, eff_rot * Quat::from_rotation_z(-lean * 0.2), eff_scale)
            } else {
                (eff_dx, eff_dy, eff_rot, eff_scale)
            };

            if let Ok(mut tf) = tf_q.get_mut(vis.root) {
                tf.translation = Vec3::new(
                    vis.vis_wx + eff_dx * root_scale,
                    vis.vis_wy + wave_bob + eff_dy + av_walk_dy,
                    target_wz,
                );
                tf.scale = Vec3::new(root_scale, root_scale, THIN);
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.body) {
                tf.rotation = eff_rot * av_walk_rot;
                tf.scale = eff_scale;
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.tunic) {
                tf.rotation = eff_rot;
                tf.scale = eff_scale;
            }
            let emo_key = if let Some(face) = drunk_face(u) {
                face
            } else if worldbox_core::village::at_home::asleep(world, u) {
                "sleepy"
            } else if u.emotion.is_empty() {
                "happy"
            } else {
                u.emotion.as_str()
            };
            if let Ok(mut tf) = tf_q.get_mut(vis.face_overlay) {
                let frame_bob = if frame_idx == 1 { 0.8 } else { 0.0 };
                tf.translation = Vec3::new(0.0, frame_bob, 0.015);
                tf.rotation = eff_rot;
                tf.scale = eff_scale;
            }
            if let Ok(mut v) = vis_q.get_mut(vis.face_overlay) {
                *v = if has_custom_avatar {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.face_overlay) {
                if let Some(h) = bank
                    .face_overlays
                    .get(emo_key)
                    .or_else(|| bank.face_overlays.get("happy"))
                {
                    sp.image = h.clone();
                }
                sp.flip_x = flip;
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.emote_badge) {
                let badge_bob = (elapsed * 3.6 + u.id as f32 * 0.9).sin() * 0.9;
                tf.translation = Vec3::new(5.2, 7.6 + badge_bob, 0.095);
            }
            if let Ok(mut v) = vis_q.get_mut(vis.worn) {
                v.set_if_neq(if worn_img.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            }
            if let Some(img) = worn_img {
                if let Ok(mut sp) = sp_q.get_mut(vis.worn) {
                    sp.image = img;
                    sp.custom_size = Some(custom_avatar.as_ref().map_or(unit_size, |a| a.1));
                    sp.flip_x = flip;
                }
                if let Ok(mut tf) = tf_q.get_mut(vis.worn) {
                    tf.translation = Vec3::new(0.0, if frame_idx == 1 { 0.8 } else { 0.0 }, 0.04);
                    tf.rotation = eff_rot;
                    tf.scale = eff_scale;
                }
            }
            let badge_key = if emo_key == "happy" {
                task_badge.unwrap_or(emo_key)
            } else {
                emo_key
            };
            if let Ok(mut sp) = sp_q.get_mut(vis.emote_badge) {
                if let Some(h) = bank
                    .emote_badges
                    .get(badge_key)
                    .or_else(|| bank.emote_badges.get("happy"))
                {
                    sp.image = h.clone();
                }
            }
            if let Ok(mut v) = vis_q.get_mut(vis.root) {
                *v = if root_visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut v) = vis_q.get_mut(vis.shadow) {
                *v = if on_boat {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            if let Ok(mut v) = vis_q.get_mut(vis.boat) {
                *v = if on_boat {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.boat) {
                sp.flip_x = flip;
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.body) {
                if let Some((av_handle, av_size)) = custom_avatar {
                    sp.image = av_handle;
                    sp.custom_size = Some(av_size);
                } else {
                    sp.image = if u.race == Race::Human {
                        bank.human_variants[v_idx][frame_idx].clone()
                    } else {
                        bank.bodies[r_idx][frame_idx].clone()
                    };
                    sp.custom_size = Some(unit_size);
                }
                sp.flip_x = flip;
                sp.color = body_tint;
            }
            if let Ok(mut v) = vis_q.get_mut(vis.tunic) {
                *v = if has_custom_avatar {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.tunic) {
                sp.image = bank.tunics[frame_idx].clone();
                sp.flip_x = flip;
                sp.color = tunic_col;
            }
            if let Ok(mut v) = vis_q.get_mut(vis.weapon) {
                *v = if weapon_img.is_some() && held_custom_info.is_none() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Some(w_img) = weapon_img {
                if let Ok(mut sp) = sp_q.get_mut(vis.weapon) {
                    sp.image = w_img;
                    sp.flip_x = flip;
                }
            }
            if let Ok(mut v) = vis_q.get_mut(vis.shield) {
                *v = if show_shield {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.shield) {
                sp.flip_x = flip;
            }
            if let Ok(mut v) = vis_q.get_mut(vis.utility) {
                *v = if show_torch {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.utility) {
                sp.flip_x = flip;
            }
            if let Ok(mut v) = vis_q.get_mut(vis.badge) {
                *v = if badge_img.is_some() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Some(b_img) = badge_img {
                if let Ok(mut sp) = sp_q.get_mut(vis.badge) {
                    sp.image = b_img;
                    sp.flip_x = flip;
                }
            }
            if let Ok(mut v) = vis_q.get_mut(vis.chat_dot) {
                *v = if show_chat {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Some((h_img, h_style, h_motion, h_rarity)) = held_custom_info {
                let (mut h_pos, mut h_rot, h_sz) = hold_pose_transform(h_style, flip, walk_bob);
                let mut h_scale = Vec3::ONE;
                match h_motion {
                    "bob" => h_pos.y += (elapsed * 4.0 + u.id as f32).sin() * 0.75,
                    "hop" => h_pos.y += (elapsed * 6.5 + u.id as f32).sin().abs() * 1.4,
                    "flicker" => {
                        let s = 1.0 + (elapsed * 14.0 + u.id as f32).sin() * 0.09;
                        h_scale = Vec3::new(1.0, s, 1.0);
                    }
                    "strum" => h_rot *= Quat::from_rotation_z((elapsed * 8.0 + u.id as f32).sin() * 0.07),
                    "sway" => h_rot *= Quat::from_rotation_z((elapsed * 3.5).sin() * 0.22),
                    "spin" => h_rot = Quat::from_rotation_z(elapsed * 3.0),
                    _ => {}
                }
                let (aura_speed, base_alpha, amp_alpha, size_mul) = match h_rarity {
                    ItemRarity::Common => (2.4, 0.34, 0.10, 1.95),
                    ItemRarity::Uncommon => (3.0, 0.40, 0.12, 2.05),
                    ItemRarity::Epic => (4.2, 0.48, 0.16, 2.20),
                    ItemRarity::Legendary => (5.6, 0.58, 0.20, 2.40),
                };
                let pulse = (elapsed * aura_speed + u.id as f32 * 0.7).sin() * 0.5 + 0.5;
                let aura_alpha = (base_alpha + pulse * amp_alpha).clamp(0.15, 0.90);
                let aura_sz = h_sz * (size_mul + pulse * 0.16);
                if let Ok(mut v) = vis_q.get_mut(vis.held_custom_aura) {
                    *v = if having.is_some() { Visibility::Hidden } else { Visibility::Inherited };
                }
                if let Ok(mut sp) = sp_q.get_mut(vis.held_custom_aura) {
                    sp.color = rarity_aura_color(h_rarity, aura_alpha);
                    sp.custom_size = Some(aura_sz);
                }
                if let Ok(mut tf) = tf_q.get_mut(vis.held_custom_aura) {
                    tf.translation = Vec3::new(h_pos.x, h_pos.y, h_pos.z - 0.002);
                    tf.scale = Vec3::ONE;
                }
                if let Ok(mut v) = vis_q.get_mut(vis.held_custom) {
                    *v = Visibility::Inherited;
                }
                if let Ok(mut sp) = sp_q.get_mut(vis.held_custom) {
                    sp.image = h_img;
                    sp.custom_size = Some(h_sz);
                    sp.flip_x = flip;
                }
                // Up to the mouth, tipping as it goes
                if let Some(s) = sip {
                    let dir = if flip { -1.0 } else { 1.0 };
                    h_pos += Vec3::new(-dir * 2.4, 1.9, 0.0) * s.lift;
                    h_rot *= Quat::from_rotation_z(dir * 0.75 * s.lift);
                    h_scale *= s.here;
                }
                if let Ok(mut tf) = tf_q.get_mut(vis.held_custom) {
                    tf.translation = h_pos;
                    tf.rotation = h_rot * emote_rot;
                    tf.scale = h_scale;
                }
            } else {
                if let Ok(mut v) = vis_q.get_mut(vis.held_custom) {
                    *v = Visibility::Hidden;
                }
                if let Ok(mut v) = vis_q.get_mut(vis.held_custom_aura) {
                    *v = Visibility::Hidden;
                }
            }
        } else {
            let mut shadow_e = Entity::PLACEHOLDER;
            let mut boat_e = Entity::PLACEHOLDER;
            let mut body_e = Entity::PLACEHOLDER;
            let mut tunic_e = Entity::PLACEHOLDER;
            let mut face_overlay_e = Entity::PLACEHOLDER;
            let mut emote_badge_e = Entity::PLACEHOLDER;
            let mut weapon_e = Entity::PLACEHOLDER;
            let mut shield_e = Entity::PLACEHOLDER;
            let mut utility_e = Entity::PLACEHOLDER;
            let mut badge_e = Entity::PLACEHOLDER;
            let mut chat_e = Entity::PLACEHOLDER;
            let mut held_custom_e = Entity::PLACEHOLDER;
            let mut held_custom_aura_e = Entity::PLACEHOLDER;
            let mut worn_e = Entity::PLACEHOLDER;

            let root = commands
                .spawn((
                    Transform::from_xyz(target_wx, target_wy, target_wz).with_scale(Vec3::new(root_scale, root_scale, THIN)),
                    if root_visible {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    },
                ))
                .with_children(|parent| {
                    shadow_e = parent
                        .spawn((
                            Sprite {
                                image: bank.shadow.clone(),
                                custom_size: Some(Vec2::new(8.5, 4.0)),
                                ..default()
                            },
                            Transform::from_xyz(0.0, -5.2, -0.05),
                            if on_boat {
                                Visibility::Hidden
                            } else {
                                Visibility::Inherited
                            },
                        ))
                        .id();
                    boat_e = parent
                        .spawn((
                            Sprite {
                                image: bank.boat.clone(),
                                custom_size: Some(Vec2::new(15.0, 8.5)),
                                ..default()
                            },
                            Transform::from_xyz(0.0, -3.8, -0.02),
                            if on_boat {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    body_e = parent
                        .spawn((
                            Sprite {
                                image: if u.race == Race::Human {
                                    bank.human_variants[v_idx][0].clone()
                                } else {
                                    bank.bodies[r_idx][0].clone()
                                },
                                custom_size: Some(unit_size),
                                color: body_tint,
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.0),
                        ))
                        .id();
                    tunic_e = parent
                        .spawn((
                            Sprite {
                                image: bank.tunics[0].clone(),
                                custom_size: Some(unit_size),
                                color: tunic_col,
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.01),
                        ))
                        .id();
                    weapon_e = parent
                        .spawn((
                            Sprite {
                                image: weapon_img.clone().unwrap_or_else(|| bank.weapon_wood.clone()),
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.02),
                            if weapon_img.is_some() && held_custom_info.is_none() {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    shield_e = parent
                        .spawn((
                            Sprite {
                                image: bank.shield.clone(),
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.03),
                            if show_shield {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    utility_e = parent
                        .spawn((
                            Sprite {
                                image: bank.torch.clone(),
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.035),
                            if show_torch {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    badge_e = parent
                        .spawn((
                            Sprite {
                                image: badge_img.clone().unwrap_or_else(|| bank.crown_genius.clone()),
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.04),
                            if badge_img.is_some() {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    chat_e = parent
                        .spawn((
                            Sprite {
                                image: bank.chat_dot.clone(),
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 2.2, 0.05),
                            if show_chat {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                        ))
                        .id();
                    let (hc_img, hc_pos, hc_rot, hc_sz, hc_vis, ha_col) =
                        if let Some((img, style, _motion, rarity)) = held_custom_info {
                            let (p, r, s) = hold_pose_transform(style, false, 0.0);
                            (
                                img,
                                p,
                                r,
                                s,
                                Visibility::Inherited,
                                rarity_aura_color(rarity, 0.42),
                            )
                        } else {
                            (
                                bank.weapon_wood.clone(),
                                Vec3::new(5.0, 1.0, 0.045),
                                Quat::IDENTITY,
                                Vec2::splat(8.0),
                                Visibility::Hidden,
                                Color::NONE,
                            )
                        };
                    held_custom_aura_e = parent
                        .spawn((
                            Sprite {
                                image: bank.rarity_aura.clone(),
                                color: ha_col,
                                custom_size: Some(hc_sz * 2.05),
                                ..default()
                            },
                            Transform::from_xyz(hc_pos.x, hc_pos.y, hc_pos.z - 0.002),
                            hc_vis,
                        ))
                        .id();
                    worn_e = parent
                        .spawn((
                            Sprite { custom_size: Some(unit_size), ..default() },
                            Transform::from_xyz(0.0, 0.0, 0.04),
                            Visibility::Hidden,
                        ))
                        .id();
                    held_custom_e = parent
                        .spawn((
                            Sprite {
                                image: hc_img,
                                custom_size: Some(hc_sz),
                                ..default()
                            },
                            Transform::from_translation(hc_pos).with_rotation(hc_rot),
                            hc_vis,
                        ))
                        .id();
                    if !u.name.is_empty() {
                        // (Clear of the little picture of how they are, by their head.)
                        crate::names::tag(parent, strangers.name(&u.name), 15.2, NAME_LIFT / THIN);
                    }
                    let emo_key = if let Some(face) = drunk_face(u) {
                        face
                    } else if u.emotion.is_empty() {
                        "happy"
                    } else {
                        u.emotion.as_str()
                    };
                    let face_img = bank
                        .face_overlays
                        .get(emo_key)
                        .or_else(|| bank.face_overlays.get("happy"))
                        .cloned()
                        .unwrap_or_else(|| bank.chat_dot.clone());
                    let badge_img_emo = bank
                        .emote_badges
                        .get(emo_key)
                        .or_else(|| bank.emote_badges.get("happy"))
                        .cloned()
                        .unwrap_or_else(|| bank.chat_dot.clone());
                    face_overlay_e = parent
                        .spawn((
                            Sprite {
                                image: face_img,
                                custom_size: Some(unit_size),
                                ..default()
                            },
                            Transform::from_xyz(0.0, 0.0, 0.015),
                        ))
                        .id();
                    emote_badge_e = parent
                        .spawn((
                            Sprite {
                                image: badge_img_emo,
                                custom_size: Some(Vec2::splat(5.8)),
                                ..default()
                            },
                            Transform::from_xyz(5.2, 7.6, 0.095),
                        ))
                        .id();
                })
                .id();

            pool.map.insert(
                u.id,
                UnitVisual {
                    name: u.name.clone(),
                    label: strangers.name(&u.name).to_string(),
                    root,
                    shadow: shadow_e,
                    boat: boat_e,
                    body: body_e,
                    tunic: tunic_e,
                    face_overlay: face_overlay_e,
                    emote_badge: emote_badge_e,
                    weapon: weapon_e,
                    shield: shield_e,
                    utility: utility_e,
                    badge: badge_e,
                    chat_dot: chat_e,
                    held_custom: held_custom_e,
                    held_custom_aura: held_custom_aura_e,
                    worn: worn_e,
                    last_x: anim_x,
                    last_y: anim_y,
                    vis_wx: target_wx,
                    vis_wy: base_wy,
                    move_hold: 0.0,
                    facing_left: false,
                    walk_phase: 0.0,
                    drinking: Default::default(),
                },
            );
        }
    }
}
