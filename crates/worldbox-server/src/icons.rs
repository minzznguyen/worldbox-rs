//! Item pictures for the notebook's inventory slots: the game's own 8x8 pixel art,
//! drawn to a small PNG and sent as a data URL so the page shows exactly what the game shows.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use worldbox_core::{
    parse_pixel_art, ItemKind, ART_APPLE, ART_ARMOR, ART_BOAT, ART_BOW, ART_FALLBACK_ITEM,
    ART_PICKAXE, ART_SHIELD, ART_STONE, ART_SWORD, ART_TORCH, ART_WOOD, MAX_ITEM_ART_DIM,
};

pub const WOOD: &str = ART_WOOD;
pub const STONE: &str = ART_STONE;
pub const BOAT: &str = ART_BOAT;

/// The picture for each of the plain things people carry (the notebook's, and the inspector's).
pub fn item_kind_art(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::WoodenSword | ItemKind::StoneSword | ItemKind::IronSword | ItemKind::DiamondSword => {
            ART_SWORD
        }
        ItemKind::Bow => ART_BOW,
        ItemKind::WoodenPickaxe | ItemKind::IronPickaxe | ItemKind::DiamondPickaxe => ART_PICKAXE,
        ItemKind::Shield => ART_SHIELD,
        ItemKind::LeatherArmor | ItemKind::IronArmor | ItemKind::DiamondArmor => ART_ARMOR,
        ItemKind::Torch => ART_TORCH,
        ItemKind::Bread | ItemKind::GoldenApple => ART_APPLE,
        _ => ART_FALLBACK_ITEM,
    }
}

/// `data:image/png;base64,...` of the art, or of the fallback item if it will not parse.
pub fn icon_data_url(art: &str) -> String {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(art) {
        return hit.clone();
    }
    let parsed = parse_pixel_art(art, MAX_ITEM_ART_DIM)
        .or_else(|_| parse_pixel_art(ART_FALLBACK_ITEM, MAX_ITEM_ART_DIM));
    let url = match parsed.ok().and_then(|p| png_of(p.width, p.height, &p.pixels)) {
        Some(bytes) => format!("data:image/png;base64,{}", base64(&bytes)),
        None => String::new(),
    };
    let mut c = cache.lock().unwrap();
    if c.len() > 512 {
        c.clear();
    }
    c.insert(art.to_string(), url.clone());
    url
}

/// The same for a picture that's already been drawn, known by `name` (its size is part of it).
pub fn pixels_data_url(name: &str, w: usize, h: usize, px: &[[u8; 4]]) -> String {
    static CACHE: OnceLock<Mutex<HashMap<(String, usize), String>>> = OnceLock::new();
    let key = (name.to_string(), w);
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap();
    cache.entry(key).or_insert_with(|| png_of(w, h, px).map(|b| format!("data:image/png;base64,{}", base64(&b))).unwrap_or_default()).clone()
}

fn png_of(w: usize, h: usize, px: &[[u8; 4]]) -> Option<Vec<u8>> {
    let rgba: Vec<u8> = px.iter().flatten().copied().collect();
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().ok()?;
        wr.write_image_data(&rgba).ok()?;
    }
    Some(out)
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for ch in bytes.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_gets_a_png_picture() {
        for k in ItemKind::ALL {
            assert!(icon_data_url(item_kind_art(k)).starts_with("data:image/png;base64,iVBOR"));
        }
        assert!(icon_data_url("not art").starts_with("data:image/png;base64,"));
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
    }
}
