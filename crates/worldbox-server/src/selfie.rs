//! Pure-Rust zero-cost pixel-art selfie & world snapshot PNG renderer.
//! Renders directly from the in-memory `World` arrays in ~5-15ms with zero browser/GPU overhead.

use worldbox_core::village::{coast, gun_shop, ski_resort, summer_camp};
use worldbox_core::{
    parse_pixel_art, Race, TileKind, Unit, World, MAX_ITEM_ART_DIM, MAX_STRUCT_ART_DIM, WORLD_H,
    WORLD_W,
};

pub const IMG_W: usize = 640;
pub const IMG_H: usize = 480;
const CAPTION_H: usize = 44;
const VIEW_H: usize = IMG_H - CAPTION_H;

/// The places whose ground has colours of its own: the ski resort, the coast and the summer camp.
struct Ground {
    peak: Option<(usize, usize)>,
    stretch: Option<usize>,
    camp: bool,
}

impl Ground {
    fn of(world: &World) -> Self {
        Ground {
            peak: ski_resort::quarter_of(world),
            stretch: coast::stretch_of(world),
            camp: summer_camp::is_camp(world),
        }
    }

    fn colour(&self, tile: TileKind, x: usize, y: usize) -> Option<[u8; 4]> {
        let [r, g, b] = if let Some(which) = self.peak {
            ski_resort::map_colour(which, tile, x, y)?
        } else if let Some(part) = self.stretch {
            coast::map_colour(part, tile, x, y)?
        } else if self.camp {
            summer_camp::map_colour(tile, x, y)?
        } else {
            return None;
        };
        Some([r, g, b, 255])
    }
}

struct Canvas {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgba: vec![0u8; w * h * 4],
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || c[3] == 0 {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 4;
        if c[3] == 255 {
            self.rgba[idx] = c[0];
            self.rgba[idx + 1] = c[1];
            self.rgba[idx + 2] = c[2];
            self.rgba[idx + 3] = 255;
        } else {
            let a = c[3] as u32;
            let inv = 255 - a;
            self.rgba[idx] = ((c[0] as u32 * a + self.rgba[idx] as u32 * inv) / 255) as u8;
            self.rgba[idx + 1] =
                ((c[1] as u32 * a + self.rgba[idx + 1] as u32 * inv) / 255) as u8;
            self.rgba[idx + 2] =
                ((c[2] as u32 * a + self.rgba[idx + 2] as u32 * inv) / 255) as u8;
            self.rgba[idx + 3] = 255;
        }
    }

    #[inline]
    fn blend_px_alpha(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || c[3] == 0 {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 4;
        if c[3] == 255 {
            self.rgba[idx] = c[0];
            self.rgba[idx + 1] = c[1];
            self.rgba[idx + 2] = c[2];
            self.rgba[idx + 3] = 255;
            return;
        }
        let src_a = c[3] as f32 / 255.0;
        let dst_a = self.rgba[idx + 3] as f32 / 255.0;
        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a <= 0.0 {
            return;
        }
        let inv = 1.0 - src_a;
        self.rgba[idx] =
            ((c[0] as f32 * src_a + self.rgba[idx] as f32 * dst_a * inv) / out_a).round() as u8;
        self.rgba[idx + 1] =
            ((c[1] as f32 * src_a + self.rgba[idx + 1] as f32 * dst_a * inv) / out_a).round() as u8;
        self.rgba[idx + 2] =
            ((c[2] as f32 * src_a + self.rgba[idx + 2] as f32 * dst_a * inv) / out_a).round() as u8;
        self.rgba[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    fn blit_nearest_alpha(
        &mut self,
        src: &[[u8; 4]],
        sw: usize,
        sh: usize,
        dst_x: i32,
        dst_y: i32,
        dst_w: i32,
        dst_h: i32,
    ) {
        if sw == 0 || sh == 0 || dst_w <= 0 || dst_h <= 0 {
            return;
        }
        let x_start = dst_x.max(0);
        let y_start = dst_y.max(0);
        let x_end = (dst_x + dst_w).min(self.w as i32);
        let y_end = (dst_y + dst_h).min(self.h as i32);
        for y in y_start..y_end {
            let sy = (((y - dst_y) as usize) * sh / dst_h as usize).min(sh - 1);
            for x in x_start..x_end {
                let sx = (((x - dst_x) as usize) * sw / dst_w as usize).min(sw - 1);
                let col = src[sy * sw + sx];
                if col[3] > 0 {
                    self.blend_px_alpha(x, y, col);
                }
            }
        }
    }

    fn draw_rarity_aura_alpha(&mut self, cx: i32, cy: i32, radius: i32, rarity: worldbox_core::ItemRarity) {
        let [r, g, b] = rarity.aura_rgb();
        let rad = radius.max(4) as f32;
        let max_a = match rarity {
            worldbox_core::ItemRarity::Legendary => 130.0,
            worldbox_core::ItemRarity::Epic => 115.0,
            worldbox_core::ItemRarity::Uncommon => 100.0,
            worldbox_core::ItemRarity::Common => 90.0,
        };
        let x0 = (cx - radius).max(0);
        let y0 = (cy - radius).max(0);
        let x1 = (cx + radius).min(self.w as i32 - 1);
        let y1 = (cy + radius).min(self.h as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x - cx) as f32 / rad;
                let dy = (y - cy) as f32 / rad;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 1.0 {
                    let a = ((1.0 - d).powf(1.8) * max_a).round() as u8;
                    if a > 0 {
                        self.blend_px_alpha(x, y, [r, g, b, a]);
                    }
                }
            }
        }
    }

    fn fill_rect(&mut self, x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
        let x_start = x0.max(0);
        let y_start = y0.max(0);
        let x_end = (x0 + rw).min(self.w as i32);
        let y_end = (y0 + rh).min(self.h as i32);
        for y in y_start..y_end {
            for x in x_start..x_end {
                self.blend_px(x, y, c);
            }
        }
    }

    fn draw_rarity_aura(&mut self, cx: i32, cy: i32, radius: i32, rarity: worldbox_core::ItemRarity) {
        let [r, g, b] = rarity.aura_rgb();
        let rad = radius.max(4) as f32;
        let max_a = match rarity {
            worldbox_core::ItemRarity::Legendary => 145.0,
            worldbox_core::ItemRarity::Epic => 125.0,
            worldbox_core::ItemRarity::Uncommon => 105.0,
            worldbox_core::ItemRarity::Common => 95.0,
        };
        let x0 = (cx - radius).max(0);
        let y0 = (cy - radius).max(0);
        let x1 = (cx + radius).min(self.w as i32 - 1);
        let y1 = (cy + radius).min(self.h as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x - cx) as f32 / rad;
                let dy = (y - cy) as f32 / rad;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 1.0 {
                    let a = ((1.0 - d).powf(1.7) * max_a).round() as u8;
                    if a > 0 {
                        self.blend_px(x, y, [r, g, b, a]);
                    }
                }
            }
        }
    }

    fn stroke_rect(&mut self, x0: i32, y0: i32, rw: i32, rh: i32, thick: i32, c: [u8; 4]) {
        self.fill_rect(x0, y0, rw, thick, c);
        self.fill_rect(x0, y0 + rh - thick, rw, thick, c);
        self.fill_rect(x0, y0, thick, rh, c);
        self.fill_rect(x0 + rw - thick, y0, thick, rh, c);
    }

    fn blit_nearest(
        &mut self,
        src: &[[u8; 4]],
        sw: usize,
        sh: usize,
        dst_x: i32,
        dst_y: i32,
        dst_w: i32,
        dst_h: i32,
        clip_y_max: i32,
    ) {
        if sw == 0 || sh == 0 || dst_w <= 0 || dst_h <= 0 {
            return;
        }
        let x_start = dst_x.max(0);
        let y_start = dst_y.max(0);
        let x_end = (dst_x + dst_w).min(self.w as i32);
        let y_end = (dst_y + dst_h).min(clip_y_max.min(self.h as i32));
        for y in y_start..y_end {
            let sy = (((y - dst_y) as usize) * sh / dst_h as usize).min(sh - 1);
            for x in x_start..x_end {
                let sx = (((x - dst_x) as usize) * sw / dst_w as usize).min(sw - 1);
                let col = src[sy * sw + sx];
                if col[3] > 0 {
                    self.blend_px(x, y, col);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_crop_nearest(
        &mut self,
        src: &[[u8; 4]],
        sw: usize,
        sh: usize,
        src_x: usize,
        src_y: usize,
        src_w: usize,
        src_h: usize,
        dst_x: i32,
        dst_y: i32,
        dst_w: i32,
        dst_h: i32,
        clip_y_max: i32,
    ) {
        if sw == 0 || sh == 0 || src_w == 0 || src_h == 0 || dst_w <= 0 || dst_h <= 0 {
            return;
        }
        let x_start = dst_x.max(0);
        let y_start = dst_y.max(0);
        let x_end = (dst_x + dst_w).min(self.w as i32);
        let y_end = (dst_y + dst_h).min(clip_y_max.min(self.h as i32));
        for y in y_start..y_end {
            let sy = (src_y + ((y - dst_y) as usize) * src_h / dst_h as usize).min(sh - 1);
            for x in x_start..x_end {
                let sx = (src_x + ((x - dst_x) as usize) * src_w / dst_w as usize).min(sw - 1);
                let col = src[sy * sw + sx];
                if col[3] > 0 {
                    self.blend_px(x, y, col);
                }
            }
        }
    }

    fn draw_text(&mut self, text: &str, x0: i32, y0: i32, scale: i32, color: [u8; 4]) {
        let mut cx = x0;
        for ch in text.chars() {
            let glyph = glyph_5x7(ch.to_ascii_uppercase());
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 != 0 {
                        self.fill_rect(
                            cx + col * scale,
                            y0 + row as i32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            cx += 6 * scale;
        }
    }

    fn encode_png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(32 * 1024);
        {
            let mut encoder = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(png::Compression::Fast);
            let mut writer = encoder
                .write_header()
                .map_err(|e| format!("PNG header error: {}", e))?;
            writer
                .write_image_data(&self.rgba)
                .map_err(|e| format!("PNG encode error: {}", e))?;
        }
        Ok(out)
    }
}

fn tile_color(t: TileKind, gx: usize, gy: usize) -> [u8; 4] {
    let h = ((gx.wrapping_mul(374_761_393)) ^ (gy.wrapping_mul(668_265_263))) & 7;
    let d: i16 = (h as i16) - 3;
    let base: [u8; 3] = match t {
        TileKind::DeepOcean => [22, 60, 96],
        TileKind::ShallowWater => [46, 106, 140],
        TileKind::Sand => [204, 192, 160],
        TileKind::Plains => {
            // Coastal grass, golden in the same dry summer patches as the game
            let g = worldbox_core::norcal::meadow_gold(gx, gy);
            let (a, b) = ([104u8, 152, 72], worldbox_core::norcal::GOLDEN_GRASS);
            [
                (a[0] as f32 + (b[0] as f32 - a[0] as f32) * g) as u8,
                (a[1] as f32 + (b[1] as f32 - a[1] as f32) * g) as u8,
                (a[2] as f32 + (b[2] as f32 - a[2] as f32) * g) as u8,
            ]
        }
        TileKind::Forest => [88, 92, 56],
        TileKind::Road => [74, 74, 78],
        TileKind::Path => [184, 160, 118],
        TileKind::Sidewalk => [196, 192, 182],
        TileKind::Crosswalk => [150, 150, 150],
        TileKind::Hedge | TileKind::StreetTree => [62, 112, 54],
        TileKind::Fountain => [120, 170, 190],
        TileKind::MarketStall => [206, 92, 74],
        TileKind::Scarecrow => [186, 152, 74],
        TileKind::FlowerBed => [172, 92, 110],
        TileKind::Wildflowers => [146, 166, 82],
        t if t.is_decor() => {
            let g = worldbox_core::norcal::meadow_gold(gx, gy);
            let (a, b) = ([104u8, 152, 72], worldbox_core::norcal::GOLDEN_GRASS);
            [
                (a[0] as f32 + (b[0] as f32 - a[0] as f32) * g) as u8,
                (a[1] as f32 + (b[1] as f32 - a[1] as f32) * g) as u8,
                (a[2] as f32 + (b[2] as f32 - a[2] as f32) * g) as u8,
            ]
        }
        TileKind::Hills => [138, 132, 118],
        TileKind::CraterRim => [164, 142, 110],
        TileKind::CraterFloor => {
            // Darker the deeper it goes.
            let d = worldbox_core::village::crater::crater_depth(gx as f32 + 0.5, gy as f32 + 0.5);
            let k = ((d - 0.4) / 0.6).clamp(0.0, 1.0);
            [(70.0 + 70.0 * k) as u8, (54.0 + 64.0 * k) as u8, (46.0 + 50.0 * k) as u8]
        }
        TileKind::Abyss => {
            // Black all the way down, but for the earth's glowing core at the bottom.
            let d = worldbox_core::village::crater::crater_depth(gx as f32 + 0.5, gy as f32 + 0.5);
            if d < 0.07 {
                [236, 128, 44]
            } else if d < 0.13 {
                [120, 36, 20]
            } else {
                [12, 6, 10]
            }
        }
        TileKind::Mountain => [98, 96, 102],
        TileKind::Lava => [236, 86, 28],
        TileKind::Farmland => [186, 152, 74],
        TileKind::CoalOre => [72, 74, 78],
        TileKind::IronOre => [156, 142, 132],
        TileKind::DiamondOre => [74, 214, 224],
        TileKind::RedstoneOre => [188, 52, 52],
        TileKind::Obsidian => [44, 34, 62],
        TileKind::Clay => [174, 154, 142],
        TileKind::Glowstone => [238, 206, 98],
        TileKind::Netherrack => [132, 54, 54],
        TileKind::Ice => [172, 224, 244],
        TileKind::Snow => [234, 242, 250],
        TileKind::TNT => [212, 62, 52],
        _ => [94, 166, 72],
    };
    [
        (base[0] as i16 + d * 2).clamp(0, 255) as u8,
        (base[1] as i16 + d * 2).clamp(0, 255) as u8,
        (base[2] as i16 + d * 2).clamp(0, 255) as u8,
        255,
    ]
}

/// Builds a crisp 24x32 expressive character sprite (2x pixel density) with facial expression!
pub(crate) fn build_unit_24x32(_world: &World, u: &Unit) -> Vec<[u8; 4]> {
    const W: usize = 24;
    const H: usize = 32;
    let mut px = vec![[0u8; 4]; W * H];
    fn set_px(px: &mut [[u8; 4]], x: i32, y: i32, c: [u8; 4]) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            px[y as usize * W + x as usize] = c;
        }
    }
    fn rect(px: &mut [[u8; 4]], x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
        for y in y0..(y0 + rh) {
            for x in x0..(x0 + rw) {
                set_px(px, x, y, c);
            }
        }
    }

    // (Picked as the game picks them, `sprites.rs`, so somebody's picture is in their own colors.)
    let v_idx = worldbox_core::village::looks::preset_of(&u.name);
    let skins: [[u8; 4]; 6] = [
        [244, 208, 174, 255],
        [224, 178, 138, 255],
        [248, 218, 192, 255],
        [212, 166, 126, 255],
        [148, 98, 66, 255],
        [236, 192, 156, 255],
    ];
    let hairs: [[u8; 4]; 6] = [
        [106, 68, 42, 255],
        [36, 36, 44, 255],
        [214, 174, 86, 255],
        [86, 52, 34, 255],
        [30, 26, 28, 255],
        [156, 74, 44, 255],
    ];
    let shirts: [[u8; 4]; 6] = [
        [74, 134, 204, 255],
        [92, 162, 108, 255],
        [208, 104, 78, 255],
        [218, 174, 72, 255],
        [114, 128, 152, 255],
        [174, 74, 96, 255],
    ];
    let skin = match u.race {
        Race::Human => skins[v_idx],
        Race::Elf => [248, 226, 206, 255],
        Race::Orc => [124, 188, 92, 255],
        Race::Dwarf => [236, 184, 146, 255],
    };
    let skin_shade = [
        skin[0].saturating_sub(32),
        skin[1].saturating_sub(32),
        skin[2].saturating_sub(32),
        255,
    ];
    let hair = match u.race {
        Race::Elf => [242, 214, 118, 255],
        Race::Orc => [44, 52, 40, 255],
        _ => hairs[v_idx],
    };
    let shirt = shirts[v_idx];
    let shirt_shade = [
        shirt[0].saturating_sub(34),
        shirt[1].saturating_sub(34),
        shirt[2].saturating_sub(34),
        255,
    ];
    let trousers: [[u8; 4]; 6] = [
        [62, 92, 138, 255],
        [56, 60, 68, 255],
        [52, 68, 108, 255],
        [68, 102, 148, 255],
        [156, 134, 96, 255],
        [76, 84, 98, 255],
    ];
    let pants = if u.race == Race::Human { trousers[v_idx] } else { [54, 58, 74, 255] };
    let boot = [76, 52, 34, 255];

    // Boots & legs
    rect(&mut px, 8, 26, 4, 4, boot);
    rect(&mut px, 12, 26, 4, 4, boot);
    rect(&mut px, 8, 22, 8, 4, pants);

    // Torso / shirt
    rect(&mut px, 8, 14, 8, 8, shirt);
    rect(&mut px, 8, 20, 8, 2, shirt_shade);

    // Arms
    rect(&mut px, 6, 16, 2, 6, skin_shade);
    rect(&mut px, 16, 16, 2, 6, skin);

    // Head (x = 8..16, y = 6..14)
    rect(&mut px, 8, 6, 8, 8, skin);
    rect(&mut px, 8, 13, 8, 1, skin_shade);

    // Hair
    rect(&mut px, 8, 4, 8, 3, hair);
    rect(&mut px, 6, 6, 2, 4, hair);

    // Default eyes (2x density)
    let eye = [30, 32, 42, 255];
    rect(&mut px, 10, 9, 2, 2, eye);
    rect(&mut px, 14, 9, 2, 2, eye);

    // Expressive 24x32 facial emotion overlay!
    let dark = [28, 26, 36, 255];
    let white = [255, 255, 255, 255];
    let blush = [255, 130, 148, 220];
    let pink = [255, 72, 126, 255];
    let gold = [255, 214, 56, 255];
    let tear = [86, 206, 255, 255];
    let mouth = [110, 44, 48, 255];
    let shades = [22, 26, 38, 255];
    let glint = [132, 224, 255, 255];

    match u.emotion.as_str() {
        "excited" => {
            set_px(&mut px, 10, 9, gold);
            set_px(&mut px, 14, 9, gold);
            set_px(&mut px, 9, 11, blush);
            set_px(&mut px, 15, 11, blush);
            rect(&mut px, 11, 11, 3, 2, mouth);
            set_px(&mut px, 12, 11, white);
        }
        "love" => {
            rect(&mut px, 10, 9, 2, 2, pink);
            rect(&mut px, 14, 9, 2, 2, pink);
            set_px(&mut px, 9, 11, blush);
            set_px(&mut px, 15, 11, blush);
            rect(&mut px, 11, 12, 3, 1, mouth);
        }
        "chill" => {
            rect(&mut px, 9, 9, 7, 2, shades);
            set_px(&mut px, 10, 9, glint);
            set_px(&mut px, 14, 9, glint);
            set_px(&mut px, 12, 12, mouth);
            set_px(&mut px, 13, 12, mouth);
            set_px(&mut px, 14, 11, mouth);
        }
        "proud" => {
            rect(&mut px, 10, 8, 2, 1, dark);
            rect(&mut px, 13, 8, 2, 1, dark);
            set_px(&mut px, 11, 12, mouth);
            set_px(&mut px, 12, 12, mouth);
            set_px(&mut px, 13, 11, mouth);
        }
        "sleepy" => {
            rect(&mut px, 10, 9, 2, 1, skin);
            rect(&mut px, 14, 9, 2, 1, skin);
            rect(&mut px, 10, 10, 2, 1, dark);
            rect(&mut px, 14, 10, 2, 1, dark);
            set_px(&mut px, 12, 12, mouth);
        }
        "focused" => {
            set_px(&mut px, 10, 8, dark);
            set_px(&mut px, 11, 9, dark);
            set_px(&mut px, 14, 8, dark);
            set_px(&mut px, 13, 9, dark);
            rect(&mut px, 11, 12, 3, 1, mouth);
        }
        "surprised" => {
            set_px(&mut px, 10, 9, white);
            set_px(&mut px, 14, 9, white);
            rect(&mut px, 12, 11, 2, 2, mouth);
        }
        "sad" => {
            set_px(&mut px, 10, 11, tear);
            set_px(&mut px, 10, 12, tear);
            set_px(&mut px, 11, 12, mouth);
            set_px(&mut px, 12, 11, mouth);
            set_px(&mut px, 13, 12, mouth);
        }
        "angry" => {
            rect(&mut px, 9, 8, 2, 1, dark);
            set_px(&mut px, 11, 9, dark);
            rect(&mut px, 14, 8, 2, 1, dark);
            set_px(&mut px, 13, 9, dark);
            set_px(&mut px, 11, 12, mouth);
            set_px(&mut px, 12, 11, mouth);
            set_px(&mut px, 13, 12, mouth);
        }
        _ => {
            // Mildly happy (normal default): gentle 3px smile
            rect(&mut px, 11, 12, 3, 1, mouth);
        }
    }

    // Crisp 1px dark outline
    let orig = px.clone();
    for y in 0..H {
        for x in 0..W {
            if orig[y * W + x][3] > 0 {
                continue;
            }
            for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < W && (ny as usize) < H {
                    if orig[ny as usize * W + nx as usize][3] > 0 {
                        px[y * W + x] = [24, 22, 26, 240];
                        break;
                    }
                }
            }
        }
    }
    px
}

fn build_emote_badge_rgba(emotion: &str) -> Vec<[u8; 4]> {
    const W: usize = 10;
    const H: usize = 10;
    let mut px = vec![[0u8; 4]; W * H];
    fn rect(px: &mut [[u8; 4]], x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
        for y in y0..(y0 + rh) {
            for x in x0..(x0 + rw) {
                if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
                    px[y as usize * W + x as usize] = c;
                }
            }
        }
    }
    let pink = [255, 76, 132, 255];
    let gold = [255, 218, 56, 255];
    let cyan = [96, 214, 255, 255];
    let red = [248, 66, 66, 255];
    let mint = [110, 238, 168, 255];
    let white = [255, 255, 255, 255];
    match emotion {
        "love" => {
            rect(&mut px, 2, 2, 2, 2, pink);
            rect(&mut px, 6, 2, 2, 2, pink);
            rect(&mut px, 2, 3, 6, 3, pink);
            rect(&mut px, 3, 6, 4, 1, pink);
            rect(&mut px, 4, 7, 2, 1, pink);
            rect(&mut px, 3, 3, 1, 1, white);
        }
        "excited" | "proud" => {
            rect(&mut px, 4, 1, 2, 8, gold);
            rect(&mut px, 1, 4, 8, 2, gold);
            rect(&mut px, 3, 3, 4, 4, gold);
            rect(&mut px, 4, 4, 2, 2, white);
        }
        "sleepy" => {
            rect(&mut px, 2, 2, 6, 1, cyan);
            rect(&mut px, 6, 3, 1, 1, cyan);
            rect(&mut px, 5, 4, 1, 1, cyan);
            rect(&mut px, 4, 5, 1, 1, cyan);
            rect(&mut px, 3, 6, 1, 1, cyan);
            rect(&mut px, 2, 7, 6, 1, cyan);
        }
        "angry" => {
            rect(&mut px, 2, 4, 6, 2, red);
            rect(&mut px, 4, 2, 2, 6, red);
        }
        "sad" => {
            rect(&mut px, 4, 1, 2, 2, cyan);
            rect(&mut px, 3, 3, 4, 4, cyan);
            rect(&mut px, 4, 7, 2, 1, cyan);
        }
        "surprised" => {
            rect(&mut px, 4, 1, 2, 5, gold);
            rect(&mut px, 4, 7, 2, 2, gold);
        }
        "chill" => {
            rect(&mut px, 4, 2, 4, 1, mint);
            rect(&mut px, 4, 2, 1, 5, mint);
            rect(&mut px, 7, 2, 1, 4, mint);
            rect(&mut px, 2, 6, 3, 2, mint);
            rect(&mut px, 5, 5, 3, 2, mint);
        }
        "focused" => {
            rect(&mut px, 4, 2, 2, 6, cyan);
            rect(&mut px, 2, 4, 6, 2, cyan);
        }
        // Normal "happy" (mildly happy): clean silhouette without floating badge
        _ => {}
    }
    let orig = px.clone();
    for y in 0..H {
        for x in 0..W {
            if orig[y * W + x][3] > 0 {
                continue;
            }
            for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < W && (ny as usize) < H {
                    if orig[ny as usize * W + nx as usize][3] > 0 {
                        px[y * W + x] = [20, 22, 28, 235];
                        break;
                    }
                }
            }
        }
    }
    px
}

/// Renders a crisp 640x480 pixel-art selfie PNG centered on the requested character (or world center).
pub fn render_world_selfie_png(
    world: &World,
    character_name: Option<&str>,
    mode: &str,
    clock_hhmm: &str,
) -> Result<Vec<u8>, String> {
    render_selfie(world, character_name, mode, clock_hhmm)?.0.encode_png()
}

/// A close-up of one character, cut from their selfie: a square a little taller than they are,
/// centred on them, for the little picture in the page's bar. `None` when they aren't in the
/// world.
pub fn render_portrait_png(world: &World, character_name: &str) -> Result<Option<Vec<u8>>, String> {
    if !world.units.iter().any(|u| u.name.eq_ignore_ascii_case(character_name.trim())) {
        return Ok(None);
    }
    let (canvas, focus) = render_selfie(world, Some(character_name), "selfie", "")?;
    let Some((cx, cy, size)) = focus else { return Ok(None) };
    let size = size.clamp(32, VIEW_H as i32) as usize;
    let x0 = (cx - size as i32 / 2).clamp(0, (IMG_W - size) as i32) as usize;
    let y0 = (cy - size as i32 / 2).clamp(0, (VIEW_H - size) as i32) as usize;
    let mut out = Canvas::new(size, size);
    for y in 0..size {
        let from = ((y0 + y) * IMG_W + x0) * 4;
        let to = y * size * 4;
        out.rgba[to..to + size * 4].copy_from_slice(&canvas.rgba[from..from + size * 4]);
    }
    out.encode_png().map(Some)
}

fn render_fighter_sprite_canvas(world: &World, character_name: &str) -> Option<Canvas> {
    let target = character_name.trim();
    if target.is_empty() {
        return None;
    }
    let u = world
        .units
        .iter()
        .find(|u| u.name.eq_ignore_ascii_case(target))?;

    let mut canvas = Canvas::new(64, 72);
    let feet_y: i32 = 68;
    let cx: i32 = 28;

    let (dst_x, dst_y, dst_w, dst_h) = if let Some(ref av_expr) = u.avatar_art {
        if let Ok(art) = parse_pixel_art(av_expr, worldbox_core::MAX_AVATAR_ART_DIM) {
            let aspect = art.width as f32 / art.height.max(1) as f32;
            let h_px = 60i32;
            let w_px = (h_px as f32 * aspect).round().clamp(24.0, 52.0) as i32;
            let dx = cx - w_px / 2;
            let dy = feet_y - h_px;
            canvas.blit_nearest_alpha(&art.pixels, art.width, art.height, dx, dy, w_px, h_px);
            (dx, dy, w_px, h_px)
        } else {
            let u_px = build_unit_24x32(world, u);
            let (dx, dy, w_px, h_px) = (cx - 24, feet_y - 64, 48, 64);
            canvas.blit_nearest_alpha(&u_px, 24, 32, dx, dy, w_px, h_px);
            (dx, dy, w_px, h_px)
        }
    } else {
        let u_px = build_unit_24x32(world, u);
        let (dx, dy, w_px, h_px) = (cx - 24, feet_y - 64, 48, 64);
        canvas.blit_nearest_alpha(&u_px, 24, 32, dx, dy, w_px, h_px);
        (dx, dy, w_px, h_px)
    };

    if let Some(arm_art) = gun_shop::worn_art(gun_shop::worn(u)) {
        if let Ok(art) = parse_pixel_art(&arm_art, worldbox_core::MAX_AVATAR_ART_DIM) {
            canvas.blit_nearest_alpha(&art.pixels, art.width, art.height, dst_x, dst_y, dst_w, dst_h);
        }
    }

    if let Some(hid) = u.held_item_id {
        if let Some(it) = u.custom_items.iter().find(|it| it.id == hid) {
            if let Ok(art) = parse_pixel_art(&it.art, MAX_ITEM_ART_DIM) {
                let ix = (cx + dst_w / 4).min(64 - 24);
                let iy = (feet_y - dst_h * 5 / 8).clamp(0, 72 - 24);
                canvas.draw_rarity_aura_alpha(ix + 12, iy + 12, 16, it.rarity);
                canvas.blit_nearest_alpha(&art.pixels, art.width, art.height, ix, iy, 24, 24);
            }
        }
    }

    Some(canvas)
}

/// Renders a crisp transparent 64x72 full-body PNG of a character (body, armor, held weapon, and
/// rarity glow) so they can stand directly on the Battle Field ground with no card background.
pub fn render_fighter_sprite_png(world: &World, character_name: &str) -> Result<Option<Vec<u8>>, String> {
    match render_fighter_sprite_canvas(world, character_name) {
        Some(canvas) => canvas.encode_png().map(Some),
        None => Ok(None),
    }
}

/// The armour a character has on, over them where they've been drawn `w` x `h`, standing at
/// `(sx, sy)`.
fn draw_worn(canvas: &mut Canvas, u: &Unit, sx: i32, sy: i32, w: i32, h: i32) {
    let Some(art) = gun_shop::worn_art(gun_shop::worn(u)) else { return };
    if let Ok(art) = parse_pixel_art(&art, worldbox_core::MAX_AVATAR_ART_DIM) {
        canvas.blit_nearest(&art.pixels, art.width, art.height, sx - w / 2, sy - h * 3 / 4, w, h, VIEW_H as i32);
    }
}

/// Draws a selfie and says where in it the character is: (centre x, centre y, a good square
/// size round them), if they were drawn.
fn render_selfie(
    world: &World,
    character_name: Option<&str>,
    mode: &str,
    clock_hhmm: &str,
) -> Result<(Canvas, Option<(i32, i32, i32)>), String> {
    let target_unit = character_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|name| {
            world
                .units
                .iter()
                .find(|u| u.name.eq_ignore_ascii_case(name))
        })
        .or_else(|| world.units.first());
    let target_id = target_unit.map(|u| u.id);
    let mut focus: Option<(i32, i32, i32)> = None;

    let (cam_tx, cam_ty) = target_unit
        .map(|u| (u.x, u.y))
        .unwrap_or((WORLD_W as f32 * 0.5, WORLD_H as f32 * 0.5));
    let open_home = target_unit.and_then(|u| u.inside_home);

    let tiles_w: f32 = if mode.eq_ignore_ascii_case("world") {
        32.0
    } else {
        16.0
    };
    let px_per_tile: f32 = IMG_W as f32 / tiles_w;
    let tiles_h: f32 = VIEW_H as f32 / px_per_tile;
    let view_x0 = (cam_tx - tiles_w * 0.5).clamp(0.0, (WORLD_W as f32 - tiles_w).max(0.0));
    let view_y0 = (cam_ty - tiles_h * 0.5).clamp(0.0, (WORLD_H as f32 - tiles_h).max(0.0));

    let to_screen = |tx: f32, ty: f32| -> (i32, i32) {
        (
            ((tx - view_x0) * px_per_tile).round() as i32,
            ((ty - view_y0) * px_per_tile).round() as i32,
        )
    };

    let mut canvas = Canvas::new(IMG_W, IMG_H);

    // If the target character is indoors, render the full-frame Expanded Interior Room!
    if let Some((hx, hy)) = open_home {
        if let Some(cs) = world.custom_house_at(hx, hy) {
            canvas.fill_rect(0, 0, IMG_W as i32, VIEW_H as i32, [14, 12, 18, 255]);
            let (rx0, ry0, rw, rh) = if cs.has_detailed_rooms() {
                if let Some((iw, ih, px, _)) = worldbox_core::render_village_interior(cs.rooms()) {
                    let dw = IMG_W as i32;
                    let dh = (IMG_W * ih / iw.max(1)).min(VIEW_H) as i32;
                    let dy = (VIEW_H as i32 - dh) / 2;
                    if mode.eq_ignore_ascii_case("world") || iw <= IMG_W || ih <= VIEW_H {
                        canvas.blit_nearest(&px, iw, ih, 0, dy, dw, dh, VIEW_H as i32);
                        canvas.stroke_rect(0, dy, dw, dh, 2, [242, 212, 122, 255]);
                        (0, dy, dw, dh)
                    } else {
                        // Crisp 1:1 pixel-native room crop centered on the character!
                        let crop_w = IMG_W.min(iw);
                        let crop_h = (VIEW_H as usize).min(ih);
                        let (ux_n, uy_n) = target_unit
                            .map(|u| (u.home_room_x, u.home_room_y))
                            .unwrap_or((0.5, 0.5));
                        let cx = (ux_n * iw as f32).round() as isize;
                        let cy = (uy_n * ih as f32).round() as isize;
                        let src_x = (cx - crop_w as isize / 2).clamp(0, (iw - crop_w) as isize) as usize;
                        let src_y = (cy - crop_h as isize / 2).clamp(0, (ih - crop_h) as isize) as usize;
                        let dst_y = (VIEW_H as i32 - crop_h as i32) / 2;
                        canvas.blit_crop_nearest(
                            &px,
                            iw,
                            ih,
                            src_x,
                            src_y,
                            crop_w,
                            crop_h,
                            0,
                            dst_y,
                            crop_w as i32,
                            crop_h as i32,
                            VIEW_H as i32,
                        );
                        canvas.stroke_rect(0, dst_y, crop_w as i32, crop_h as i32, 2, [242, 212, 122, 255]);
                        (-(src_x as i32), dst_y - src_y as i32, iw as i32, ih as i32)
                    }
                } else {
                    canvas.stroke_rect(110, 10, 420, 420, 2, [242, 212, 122, 255]);
                    (110, 10, 420, 420)
                }
            } else if let Ok(art) = parse_pixel_art(&cs.interior_art, MAX_STRUCT_ART_DIM) {
                let d = (VIEW_H as i32 - 20).min(IMG_W as i32 - 20);
                let dx = (IMG_W as i32 - d) / 2;
                let dy = (VIEW_H as i32 - d) / 2;
                canvas.blit_nearest(&art.pixels, art.width, art.height, dx, dy, d, d, VIEW_H as i32);
                canvas.stroke_rect(dx, dy, d, d, 2, [242, 212, 122, 255]);
                (dx, dy, d, d)
            } else {
                canvas.stroke_rect(110, 10, 420, 420, 2, [242, 212, 122, 255]);
                (110, 10, 420, 420)
            };

            // Draw stocked/placed indoor items
            for wi in &world.world_items {
                if let Some((ihx, ihy, rx, ry)) = wi.inside_home {
                    if (ihx, ihy) == (hx, hy) {
                        if let Ok(art) = parse_pixel_art(&wi.item.art, MAX_ITEM_ART_DIM) {
                            let sx = rx0 + (rx * rw as f32).round() as i32;
                            let sy = ry0 + (ry * rh as f32).round() as i32;
                            canvas.draw_rarity_aura(sx, sy, 22, wi.item.rarity);
                            canvas.blit_nearest(&art.pixels, art.width, art.height, sx - 12, sy - 12, 24, 24, VIEW_H as i32);
                        }
                    }
                }
            }

            // Draw characters inside this room
            for u in &world.units {
                if u.inside_home != Some((hx, hy)) {
                    continue;
                }
                let sx = rx0 + (u.home_room_x * rw as f32).round() as i32;
                let sy = ry0 + (u.home_room_y * rh as f32).round() as i32;
                if Some(u.id) == target_id {
                    focus = Some((sx, sy - 9, 50));
                }
                let (uw, uh) = if let Some(ref av_expr) = u.avatar_art {
                    if let Ok(art) = parse_pixel_art(av_expr, worldbox_core::MAX_AVATAR_ART_DIM) {
                        let aspect = art.width as f32 / art.height.max(1) as f32;
                        let h_px = 42i32;
                        let w_px = (h_px as f32 * aspect).round().max(18.0) as i32;
                        canvas.blit_nearest(&art.pixels, art.width, art.height, sx - w_px / 2, sy - h_px * 3 / 4, w_px, h_px, VIEW_H as i32);
                        (w_px, h_px)
                    } else {
                        let u_px = build_unit_24x32(world, u);
                        canvas.blit_nearest(&u_px, 24, 32, sx - 15, sy - 30, 30, 40, VIEW_H as i32);
                        (30, 40)
                    }
                } else {
                    let u_px = build_unit_24x32(world, u);
                    canvas.blit_nearest(&u_px, 24, 32, sx - 15, sy - 30, 30, 40, VIEW_H as i32);
                    (30, 40)
                };
                draw_worn(&mut canvas, u, sx, sy, uw, uh);
                if let Some(hid) = u.held_item_id {
                    if let Some(it) = u.custom_items.iter().find(|it| it.id == hid) {
                        if let Ok(art) = parse_pixel_art(&it.art, MAX_ITEM_ART_DIM) {
                            let ix = sx + uw / 4;
                            let iy = sy - uh / 2;
                            canvas.draw_rarity_aura(ix + 11, iy + 11, 20, it.rarity);
                            canvas.blit_nearest(&art.pixels, art.width, art.height, ix, iy, 22, 22, VIEW_H as i32);
                        }
                    }
                }
                let badge_px = build_emote_badge_rgba(&u.emotion);
                canvas.blit_nearest(&badge_px, 10, 10, sx + uw / 3, sy - uh - 6, 18, 18, VIEW_H as i32);
                if !u.name.is_empty() {
                    let label = u.name.to_uppercase();
                    let pill_w = label.chars().count() as i32 * 6 + 10;
                    let px0 = sx - pill_w / 2;
                    let py0 = (sy - uh - 18).max(4);
                    canvas.fill_rect(px0, py0, pill_w, 13, [20, 22, 28, 220]);
                    canvas.draw_text(&label, px0 + 5, py0 + 3, 1, [252, 244, 218, 255]);
                }
            }

            // Ephemeral on-the-spot indoor interaction VFX
            for fx in &world.world_fx {
                if fx.inside_home != Some((hx, hy)) {
                    continue;
                }
                let total_f = 1 + fx.anim_frames.len();
                let fi = if total_f > 1 && fx.anim_fps > 0 {
                    (world.tick_count as usize + fx.id as usize) % total_f
                } else {
                    0
                };
                let expr = if fi == 0 {
                    &fx.art
                } else {
                    &fx.anim_frames[fi - 1]
                };
                let Ok(art) = parse_pixel_art(expr, worldbox_core::MAX_VFX_ART_DIM) else {
                    continue;
                };
                let ax = world
                    .units
                    .iter()
                    .find(|u| u.id == fx.actor_id && u.inside_home == Some((hx, hy)))
                    .map(|u| u.home_room_x)
                    .unwrap_or(fx.x);
                let ay = world
                    .units
                    .iter()
                    .find(|u| u.id == fx.actor_id && u.inside_home == Some((hx, hy)))
                    .map(|u| u.home_room_y)
                    .unwrap_or(fx.y);
                let tx = fx
                    .target_id
                    .and_then(|tid| {
                        world
                            .units
                            .iter()
                            .find(|u| u.id == tid && u.inside_home == Some((hx, hy)))
                            .map(|u| u.home_room_x)
                    })
                    .unwrap_or(fx.to_x);
                let ty = fx
                    .target_id
                    .and_then(|tid| {
                        world
                            .units
                            .iter()
                            .find(|u| u.id == tid && u.inside_home == Some((hx, hy)))
                            .map(|u| u.home_room_y)
                    })
                    .unwrap_or(fx.to_y);
                let progress = 1.0
                    - (fx.remaining_ticks as f32 / fx.total_ticks.max(1) as f32).clamp(0.0, 1.0);
                let (rx, ry, y_lift) = match fx.placement.as_str() {
                    "between" => ((ax + tx) * 0.5, (ay + ty) * 0.5, 16),
                    "above_me" => (ax, ay, 34),
                    "above_target" => (tx, ty, 34),
                    "on_me" => (ax, ay, 14),
                    "on_target" => (tx, ty, 14),
                    "throw_to_target" => {
                        let arc = (progress * std::f32::consts::PI).sin() * 26.0;
                        (ax + (tx - ax) * progress, ay + (ty - ay) * progress, 16 + arc as i32)
                    }
                    _ => ((ax + tx) * 0.5, (ay + ty) * 0.5, 16),
                };
                let fx_px = 34;
                let sx = rx0 + (rx * rw as f32).round() as i32 - fx_px / 2;
                let sy = ry0 + (ry * rh as f32).round() as i32 - y_lift - fx_px / 2;
                canvas.blit_nearest(
                    &art.pixels,
                    art.width,
                    art.height,
                    sx,
                    sy,
                    fx_px,
                    fx_px,
                    VIEW_H as i32,
                );
            }

            // Bottom Polaroid caption bar
            canvas.fill_rect(0, VIEW_H as i32, IMG_W as i32, CAPTION_H as i32, [22, 24, 32, 255]);
            canvas.fill_rect(0, VIEW_H as i32, IMG_W as i32, 2, [255, 198, 72, 255]);
            if let Some(u) = target_unit {
                let emo_label = if u.emotion.is_empty() || u.emotion == "happy" {
                    "MILDLY HAPPY".to_string()
                } else {
                    u.emotion.to_uppercase()
                };
                canvas.draw_text(
                    &format!("{}  -  FEELING {}", u.name.to_uppercase(), emo_label),
                    14,
                    VIEW_H as i32 + 8,
                    2,
                    [255, 228, 128, 255],
                );
                canvas.draw_text(
                    &format!("INSIDE {}  -  {}", cs.name.to_uppercase(), clock_hhmm),
                    14,
                    VIEW_H as i32 + 27,
                    1,
                    [214, 222, 236, 255],
                );
            }
            return Ok((canvas, focus));
        }
    }

    // 1. Terrain tiles
    let gx0 = (view_x0.floor() as isize - 1).max(0) as usize;
    let gy0 = (view_y0.floor() as isize - 1).max(0) as usize;
    let gx1 = ((view_x0 + tiles_w).ceil() as usize + 1).min(WORLD_W);
    let gy1 = ((view_y0 + tiles_h).ceil() as usize + 1).min(WORLD_H);
    let tile_px_i = px_per_tile.ceil() as i32 + 1;
    let ground = Ground::of(world);
    for gy in gy0..gy1 {
        for gx in gx0..gx1 {
            let (sx, sy) = to_screen(gx as f32, gy as f32);
            let t = world.tile(gx, gy);
            let col = ground.colour(t, gx, gy).unwrap_or_else(|| tile_color(t, gx, gy));
            canvas.fill_rect(sx, sy, tile_px_i, tile_px_i, col);
        }
    }

    // 2. Custom structures (closed exterior, or open cutaway interior if target character is inside!)
    for cs in &world.custom_structures {
        let is_open = !cs.interior_art.is_empty() && open_home == Some((cs.x, cs.y));
        let base_tiles: f32 = match cs.footprint {
            1 => 1.8,
            2 => 3.4,
            3 => 5.4,
            _ => 7.2,
        };
        let dim_tiles = if is_open { base_tiles * 1.28 } else { base_tiles };
        let dim_px = (dim_tiles * px_per_tile).round() as i32;
        let (cx, cy) = to_screen(cs.x as f32 + 0.5, cs.y as f32 + 0.5 - base_tiles * 0.28);
        let dx = cx - dim_px / 2;
        let dy = cy - dim_px / 2;
        let total_frames = 1 + cs.anim_frames.len();
        let expr: &str = if is_open {
            &cs.interior_art
        } else if total_frames > 1 && cs.anim_fps > 0 {
            let fi = (world.tick_count as usize + cs.id as usize) % total_frames;
            if fi == 0 {
                &cs.art
            } else {
                &cs.anim_frames[fi - 1]
            }
        } else {
            &cs.art
        };
        if let Ok(art) = parse_pixel_art(expr, MAX_STRUCT_ART_DIM) {
            canvas.blit_nearest(
                &art.pixels,
                art.width,
                art.height,
                dx,
                dy,
                dim_px,
                dim_px,
                VIEW_H as i32,
            );
            if is_open {
                canvas.stroke_rect(dx - 2, dy - 2, dim_px + 4, dim_px + 4, 2, [255, 255, 255, 255]);
                canvas.stroke_rect(dx, dy, dim_px, dim_px, 2, [255, 224, 46, 255]);
            }
        }
    }

    // 3. Placed WorldItems (outdoors, or indoors inside the open house!)
    for wi in &world.world_items {
        let pos_opt = if let Some((hx, hy, rx, ry)) = wi.inside_home {
            if open_home == Some((hx, hy)) {
                if let Some(cs) = world.custom_house_at(hx, hy) {
                    let base_tiles: f32 = match cs.footprint {
                        1 => 1.8,
                        2 => 3.4,
                        3 => 5.4,
                        _ => 7.2,
                    };
                    let open_tiles = base_tiles * 1.28;
                    let tx = hx as f32 + 0.5 + (rx - 0.5) * open_tiles * 0.78;
                    let ty = hy as f32 + 0.5 - base_tiles * 0.28 + (ry - 0.5) * open_tiles * 0.72;
                    Some((tx, ty, 1.05))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            Some((wi.x, wi.y, 1.2))
        };
        if let Some((wx, wy, sz_t)) = pos_opt {
            if let Ok(art) = parse_pixel_art(&wi.item.art, MAX_ITEM_ART_DIM) {
                let sz_px = (sz_t * px_per_tile).round() as i32;
                let (sx, sy) = to_screen(wx, wy);
                canvas.draw_rarity_aura(sx, sy, (sz_px * 9) / 10, wi.item.rarity);
                canvas.blit_nearest(
                    &art.pixels,
                    art.width,
                    art.height,
                    sx - sz_px / 2,
                    sy - sz_px / 2,
                    sz_px,
                    sz_px,
                    VIEW_H as i32,
                );
            }
        }
    }

    // 4. Towering coast redwoods (Y-sorted, shared variants, strictly non-overlapping & clear of town)
    let tree_sprites: Vec<(usize, usize, Vec<[u8; 4]>)> =
        (0..worldbox_core::redwood::REDWOOD_VARIANTS)
            .map(worldbox_core::redwood::redwood_rgba)
            .collect();
    let draw_trees: Vec<(usize, usize)> = world
        .tree_anchor_positions()
        .into_iter()
        .filter(|&(gx, gy)| gx >= gx0 && gx < gx1 && gy >= gy0 && gy < gy1)
        .collect();

    // Draw trees behind units, then units, then trees in front of units
    let draw_tree = |canvas: &mut Canvas, gx: usize, gy: usize| {
        let (tree_w, tree_h, tree_pixels) =
            &tree_sprites[worldbox_core::redwood::redwood_variant_for_tile(gx, gy)];
        let w_px = (2.1 * px_per_tile).round() as i32;
        let h_px = (5.6 * px_per_tile).round() as i32;
        let (sx, sy) = to_screen(gx as f32 + 0.5, gy as f32 + 0.5);
        canvas.blit_nearest(
            tree_pixels,
            *tree_w,
            *tree_h,
            sx - w_px / 2,
            sy - (h_px * 92) / 100,
            w_px,
            h_px,
            VIEW_H as i32,
        );
    };

    for &(gx, gy) in &draw_trees {
        if (gy as f32) <= cam_ty {
            draw_tree(&mut canvas, gx, gy);
        }
    }

    // 5. Characters (24x32 expressive faces + held item + floating emote badge + name pill)
    for u in &world.units {
        let (ux, uy) = if let Some((hx, hy)) = u.inside_home {
            if open_home != Some((hx, hy)) {
                continue;
            }
            if let Some(cs) = world.custom_house_at(hx, hy) {
                let base_tiles: f32 = match cs.footprint {
                    1 => 1.8,
                    2 => 3.4,
                    3 => 5.4,
                    _ => 7.2,
                };
                let open_tiles = base_tiles * 1.28;
                (
                    hx as f32 + 0.5 + (u.home_room_x - 0.5) * open_tiles * 0.78,
                    hy as f32 + 0.5 - base_tiles * 0.28 + (u.home_room_y - 0.5) * open_tiles * 0.72,
                )
            } else {
                (hx as f32 + 0.5, hy as f32 + 0.5)
            }
        } else {
            (u.x, u.y)
        };
        let (sx, sy) = to_screen(ux, uy);
        let base_uw = (0.95 * px_per_tile).round() as i32;
        let base_uh = (1.26 * px_per_tile).round() as i32;
        if Some(u.id) == target_id {
            focus = Some((sx, sy - base_uh / 4, base_uh * 13 / 10));
        }
        let (uw, uh) = if let Some(ref av_expr) = u.avatar_art {
            if let Ok(art) = parse_pixel_art(av_expr, worldbox_core::MAX_AVATAR_ART_DIM) {
                let aspect = art.width as f32 / art.height.max(1) as f32;
                let h_px = (1.35 * px_per_tile).round() as i32;
                let w_px = (h_px as f32 * aspect).round().max(12.0) as i32;
                canvas.blit_nearest(
                    &art.pixels,
                    art.width,
                    art.height,
                    sx - w_px / 2,
                    sy - h_px * 3 / 4,
                    w_px,
                    h_px,
                    VIEW_H as i32,
                );
                (w_px, h_px)
            } else {
                let u_px = build_unit_24x32(world, u);
                canvas.blit_nearest(
                    &u_px,
                    24,
                    32,
                    sx - base_uw / 2,
                    sy - base_uh * 3 / 4,
                    base_uw,
                    base_uh,
                    VIEW_H as i32,
                );
                (base_uw, base_uh)
            }
        } else {
            let u_px = build_unit_24x32(world, u);
            canvas.blit_nearest(
                &u_px,
                24,
                32,
                sx - base_uw / 2,
                sy - base_uh * 3 / 4,
                base_uw,
                base_uh,
                VIEW_H as i32,
            );
            (base_uw, base_uh)
        };

        draw_worn(&mut canvas, u, sx, sy, uw, uh);
        // Held custom item
        if let Some(hid) = u.held_item_id {
            if let Some(it) = u.custom_items.iter().find(|it| it.id == hid) {
                if let Ok(art) = parse_pixel_art(&it.art, MAX_ITEM_ART_DIM) {
                    let isz = (0.80 * px_per_tile).round() as i32;
                    let ix = sx + uw / 4;
                    let iy = sy - uh / 2;
                    canvas.draw_rarity_aura(ix + isz / 2, iy + isz / 2, (isz * 9) / 10, it.rarity);
                    canvas.blit_nearest(
                        &art.pixels,
                        art.width,
                        art.height,
                        ix,
                        iy,
                        isz,
                        isz,
                        VIEW_H as i32,
                    );
                }
            }
        }

        // Floating 10x10 pixel emote badge
        let badge_px = build_emote_badge_rgba(&u.emotion);
        let bsz = (0.58 * px_per_tile).round() as i32;
        canvas.blit_nearest(
            &badge_px,
            10,
            10,
            sx + uw / 3,
            sy - uh - bsz / 3,
            bsz,
            bsz,
            VIEW_H as i32,
        );

        // Name pill
        if !u.name.is_empty() {
            let label = u.name.to_uppercase();
            let text_w = label.chars().count() as i32 * 6;
            let pill_w = text_w + 10;
            let px0 = sx - pill_w / 2;
            let py0 = sy - uh - 18;
            if py0 > 2 && py0 + 14 < VIEW_H as i32 {
                canvas.fill_rect(px0, py0, pill_w, 13, [20, 22, 28, 215]);
                canvas.draw_text(&label, px0 + 5, py0 + 3, 1, [252, 244, 218, 255]);
            }
        }
    }

    for &(gx, gy) in &draw_trees {
        if (gy as f32) > cam_ty {
            draw_tree(&mut canvas, gx, gy);
        }
    }

    // 5b. Active ephemeral on-the-spot interaction VFX outdoors
    for fx in &world.world_fx {
        if fx.inside_home.is_some() {
            continue;
        }
        let total_f = 1 + fx.anim_frames.len();
        let fi = if total_f > 1 && fx.anim_fps > 0 {
            (world.tick_count as usize + fx.id as usize) % total_f
        } else {
            0
        };
        let expr = if fi == 0 {
            &fx.art
        } else {
            &fx.anim_frames[fi - 1]
        };
        let Ok(art) = parse_pixel_art(expr, worldbox_core::MAX_VFX_ART_DIM) else {
            continue;
        };
        let ax = world
            .units
            .iter()
            .find(|u| u.id == fx.actor_id && u.inside_home.is_none())
            .map(|u| u.x)
            .unwrap_or(fx.x);
        let ay = world
            .units
            .iter()
            .find(|u| u.id == fx.actor_id && u.inside_home.is_none())
            .map(|u| u.y)
            .unwrap_or(fx.y);
        let tx = fx
            .target_id
            .and_then(|tid| {
                world
                    .units
                    .iter()
                    .find(|u| u.id == tid && u.inside_home.is_none())
                    .map(|u| u.x)
            })
            .unwrap_or(fx.to_x);
        let ty = fx
            .target_id
            .and_then(|tid| {
                world
                    .units
                    .iter()
                    .find(|u| u.id == tid && u.inside_home.is_none())
                    .map(|u| u.y)
            })
            .unwrap_or(fx.to_y);
        let progress =
            1.0 - (fx.remaining_ticks as f32 / fx.total_ticks.max(1) as f32).clamp(0.0, 1.0);
        let (wx, wy, lift_tiles) = match fx.placement.as_str() {
            "between" => ((ax + tx) * 0.5, (ay + ty) * 0.5, 0.55),
            "above_me" => (ax, ay, 1.25 + progress * 0.35),
            "above_target" => (tx, ty, 1.25 + progress * 0.35),
            "on_me" => (ax, ay, 0.45),
            "on_target" => (tx, ty, 0.45),
            "throw_to_target" => {
                let arc = (progress * std::f32::consts::PI).sin() * 1.1;
                (
                    ax + (tx - ax) * progress,
                    ay + (ty - ay) * progress,
                    0.5 + arc,
                )
            }
            _ => ((ax + tx) * 0.5, (ay + ty) * 0.5, 0.55),
        };
        let (sx, sy) = to_screen(wx, wy - lift_tiles);
        let dim = (1.15 * px_per_tile).round() as i32;
        canvas.blit_nearest(
            &art.pixels,
            art.width,
            art.height,
            sx - dim / 2,
            sy - dim / 2,
            dim,
            dim,
            VIEW_H as i32,
        );
    }

    // 6. Polaroid bottom caption bar
    canvas.fill_rect(0, VIEW_H as i32, IMG_W as i32, CAPTION_H as i32, [22, 24, 32, 255]);
    canvas.fill_rect(0, VIEW_H as i32, IMG_W as i32, 2, [255, 198, 72, 255]);

    let (line1, line2) = if let Some(u) = target_unit {
        let emo_label = if u.emotion.is_empty() || u.emotion == "happy" {
            "MILDLY HAPPY".to_string()
        } else {
            u.emotion.to_uppercase()
        };
        let loc = if let Some((hx, hy)) = u.inside_home {
            if let Some(cs) = world.custom_house_at(hx, hy) {
                format!("INSIDE {}", cs.name.to_uppercase())
            } else {
                format!("INSIDE HOME ({},{})", hx, hy)
            }
        } else {
            format!("OUTDOORS ({:.0},{:.0})", u.x, u.y)
        };
        (
            format!("{}  -  FEELING {}", u.name.to_uppercase(), emo_label),
            format!("{}  -  {}", loc, clock_hhmm),
        )
    } else {
        (
            "WORLDBOX LIVE SNAPSHOT".to_string(),
            format!("POP {}  -  {}", world.units.len(), clock_hhmm),
        )
    };
    canvas.draw_text(&line1, 14, VIEW_H as i32 + 8, 2, [255, 228, 128, 255]);
    canvas.draw_text(&line2, 14, VIEW_H as i32 + 27, 1, [214, 222, 236, 255]);

    Ok((canvas, focus))
}

fn glyph_5x7(c: char) -> [u8; 7] {
    match c {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '/' => [0b00001, 0b00010, 0b00100, 0b00100, 0b01000, 0b10000, 0b00000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worldbox_core::{Traits, WorldGenConfig};

    #[test]
    fn portrait_is_a_close_square_of_the_character() {
        let mut world = World::generate_with_config(42, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 50.5, 50.5, Traits::default())
            .expect("spawned unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world.units[ui].name = "Bob".to_string();
        let png = render_portrait_png(&world, "bob").expect("render").expect("Bob is drawn");
        let dec = png::Decoder::new(std::io::Cursor::new(png));
        let info = dec.read_info().expect("valid png").info().clone();
        assert_eq!(info.width, info.height, "square");
        assert!(info.width >= 32 && info.width < 120, "a close-up, not the whole scene: {}", info.width);
        assert!(render_portrait_png(&world, "Nobody").expect("render").is_none());
    }

    #[test]
    fn renders_transparent_fighter_sprite_png() {
        let mut world = World::generate_with_config(42, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 50.5, 50.5, Traits::default())
            .expect("spawned unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world.units[ui].name = "Bob".to_string();

        let canvas = render_fighter_sprite_canvas(&world, "bob").expect("canvas");
        assert_eq!(canvas.w, 64);
        assert_eq!(canvas.h, 72);
        // Corner pixel must remain fully transparent
        assert_eq!(canvas.rgba[3], 0, "top-left corner must be transparent");
        // Center body pixel must be opaque
        let center_a = canvas.rgba[(40 * canvas.w + 28) * 4 + 3];
        assert_eq!(center_a, 255, "fighter body center must be opaque");

        let png = render_fighter_sprite_png(&world, "bob")
            .expect("render")
            .expect("Bob sprite");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "valid PNG header");
        let dec = png::Decoder::new(std::io::Cursor::new(png));
        let info = dec.read_info().expect("valid png info").info().clone();
        assert_eq!(info.width, 64);
        assert_eq!(info.height, 72);
        assert!(render_fighter_sprite_png(&world, "Nobody").expect("render").is_none());
    }

    #[test]
    fn renders_valid_selfie_png_outdoors_and_inside_house() {
        let mut world = World::generate_with_config(42, &WorldGenConfig::classic());
        let uid = world
            .spawn_unit(Race::Human, 50.5, 50.5, Traits::default())
            .expect("spawned unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();
        world.units[ui].name = "Bob".to_string();
        world.set_unit_emotion(ui, "excited").expect("valid emotion");

        let png = render_world_selfie_png(&world, Some("Bob"), "selfie", "14:20")
            .expect("render outdoor selfie png");
        assert!(png.len() > 500, "PNG should be non-trivial");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "valid PNG signature");

        // Snapshot v11 preserves emotion
        let b64 = world.to_snapshot_b64();
        let restored = World::from_snapshot_b64(&b64).expect("decode v11");
        let bob = restored
            .units
            .iter()
            .find(|u| u.name == "Bob")
            .expect("Bob in restored snapshot");
        assert_eq!(bob.emotion, "excited");
    }
}

/// Pixels per tile in [`render_world_map_png`].
pub const MAP_PX_PER_TILE: usize = 3;

/// The whole world from above as a small map (`240x150` tiles at [`MAP_PX_PER_TILE`] px each):
/// ground, woods, roads and trails, every building drawn from its own exterior art, and anyone
/// outdoors as a dot. Used by the map page of the town and the worlds off its edges.
pub fn render_world_map_png(world: &World) -> Result<Vec<u8>, String> {
    let k = MAP_PX_PER_TILE as i32;
    let ground = Ground::of(world);
    let mut canvas = Canvas::new(WORLD_W * MAP_PX_PER_TILE, WORLD_H * MAP_PX_PER_TILE);
    for gy in 0..WORLD_H {
        for gx in 0..WORLD_W {
            let t = world.tile(gx, gy);
            let c = if let Some(c) = ground.colour(t, gx, gy) {
                c
            } else if t == TileKind::Forest {
                // Redwood canopy, a touch lighter and darker from tree to tree
                let h = ((gx.wrapping_mul(2_654_435_761)) ^ (gy.wrapping_mul(40_503))) % 3;
                [[40u8, 88, 52, 255], [46, 98, 58, 255], [36, 80, 48, 255]][h]
            } else {
                tile_color(t, gx, gy)
            };
            canvas.fill_rect(gx as i32 * k, gy as i32 * k, k, k, c);
        }
    }
    for cs in &world.custom_structures {
        let Some((x0, y0, x1, y1)) =
            worldbox_core::world::custom_structure_tile_rect(cs.x, cs.y, cs.footprint)
        else {
            continue;
        };
        let (dx, dy) = (x0 as i32 * k, y0 as i32 * k);
        let (dw, dh) = ((x1 - x0 + 1) as i32 * k, (y1 - y0 + 1) as i32 * k);
        match parse_pixel_art(&cs.art, MAX_STRUCT_ART_DIM) {
            Ok(art) => canvas.blit_nearest(&art.pixels, art.width, art.height, dx, dy, dw, dh, canvas.h as i32),
            Err(_) => canvas.fill_rect(dx, dy, dw, dh, [150, 110, 80, 255]),
        }
    }
    for u in &world.units {
        if u.inside_home.is_some() {
            continue;
        }
        let (ux, uy) = ((u.x * k as f32) as i32, (u.y * k as f32) as i32);
        canvas.fill_rect(ux - 2, uy - 2, 4, 4, [28, 26, 30, 255]);
        canvas.fill_rect(ux - 1, uy - 1, 2, 2, [250, 246, 236, 255]);
    }
    canvas.encode_png()
}
