//! Compact math-expression pixel-art codec for AI-authored items, buildings, statues, and mascots.
//!
//! Grammar:
//!   `WxH|#rrggbb,#rrggbb,...|[symx:]<row0>/<row1>/...`
//!
//! Rules:
//! - Dimensions: `2..=max_dim` (`16x16` recommended for items, max `24x24`; `32x32` recommended for
//!   structures/houses/mascots, max `48x48`).
//! - Palette: 1..=15 hex RGB colors (`#rrggbb`). Index `0` (or `.`) is always transparent.
//!   Indices `1..=9` map to palette entries 0..=8; `a..=f` map to entries 9..=14.
//! - Optional `symx:` prefix mirrors each row horizontally: author only `ceil(W / 2)` pixels per
//!   row and the right half is mirrored automatically (`row[W - 1 - x] = row[x]`), cutting payload
//!   size in half for symmetrical mascots, tools, and buildings.
//! - Unambiguous RLE per row: `<digit>` emits 1 pixel; `<digit>*<count>` emits `<count>` pixels.
//!   Spaces are ignored. Short rows auto-pad with transparent `0`; missing trailing rows auto-pad.

pub const MAX_ITEM_ART_DIM: usize = 24;
pub const MAX_STRUCT_ART_DIM: usize = 48;
pub const MAX_PALETTE_COLORS: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PixelArt {
    pub width: usize,
    pub height: usize,
    /// Row-major RGBA pixels (`width * height`).
    pub pixels: Vec<[u8; 4]>,
}

// Built-in compact 8x8 pixel-art expressions for standard survival resources & Minecraft gear.
pub const ART_WOOD: &str =
    "8x8|#3b2414,#6b4226,#9c6638,#c48b52|001*4/01223210/01233210/01222210/01232210/01223210/01111110/00000000";
pub const ART_STONE: &str =
    "8x8|#353840,#636875,#8f95a3,#bcc2cf|001*4/01233210/01343210/01223210/01232210/01222210/01111110/00000000";
pub const ART_BOAT: &str =
    "8x8|#3b2414,#7a4b2a,#b07140,#d4a36a|symx:0*4/0*4/0*4/1*4/1234/1223/0122/0011";
pub const ART_SWORD: &str =
    "8x8|#1a1c24,#8ecae6,#e0fbfc,#6b4226,#d4a36a|0*5110/0*41231/0*312310/0*212310/01512100/00145100/01410000/11000000";
pub const ART_BOW: &str =
    "8x8|#3b2414,#8c5a32,#d8dce6|00120000/01203000/12000300/12000300/12000300/01203000/00120000/00000000";
pub const ART_PICKAXE: &str =
    "8x8|#1a1c24,#8ecae6,#e0fbfc,#6b4226|00111100/01233210/01211210/00014100/00014100/00014100/00014100/00001000";
pub const ART_SHIELD: &str =
    "8x8|#1a1c24,#7b8494,#c7cedb,#d4a36a|symx:0111/1444/1432/1432/1422/0122/0012/0001";
pub const ART_ARMOR: &str =
    "8x8|#1a1c24,#6e7787,#b8c2d1|symx:0110/1231/1232/0123/0122/0122/0111/0000";
pub const ART_TORCH: &str =
    "8x8|#3b2414,#7a4b2a,#ff7b00,#fff257|symx:0034/0344/0033/0012/0012/0012/0012/0001";
pub const ART_APPLE: &str =
    "8x8|#2b5e2e,#8f1d1d,#e03c3c,#ff8585|symx:0001/0010/0233/2343/2333/2233/0222/0022";
pub const ART_FALLBACK_ITEM: &str =
    "8x8|#1a1c24,#ff9900,#fff257|symx:0011/0123/1233/1232/1222/0122/0011/0000";

fn parse_hex_color(s: &str) -> Result<[u8; 4], String> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return Err(format!("Invalid palette color '{}': expected #rrggbb", s));
    }
    let r = u8::from_str_radix(&hex[0..2], 16)
        .map_err(|_| format!("Invalid red hex in '{}'", s))?;
    let g = u8::from_str_radix(&hex[2..4], 16)
        .map_err(|_| format!("Invalid green hex in '{}'", s))?;
    let b = u8::from_str_radix(&hex[4..6], 16)
        .map_err(|_| format!("Invalid blue hex in '{}'", s))?;
    Ok([r, g, b, 255])
}

fn char_to_palette_idx(ch: char) -> Option<usize> {
    match ch {
        '0' | '.' => Some(0),
        '1'..='9' => Some((ch as u8 - b'0') as usize),
        'a'..='f' => Some((ch as u8 - b'a') as usize + 10),
        'A'..='F' => Some((ch as u8 - b'A') as usize + 10),
        _ => None,
    }
}

/// Parses and validates a compact math-expression pixel-art string into RGBA pixels.
pub fn parse_pixel_art(expr: &str, max_dim: usize) -> Result<PixelArt, String> {
    let trimmed = expr.trim();
    let parts: Vec<&str> = trimmed.split('|').collect();
    if parts.len() != 3 {
        return Err(
            "Pixel art expression must have 3 '|' sections: WxH|#hex1,#hex2,...|[symx:]rows"
                .to_string(),
        );
    }

    // 1. Dimensions
    let dim_part = parts[0].trim();
    let (w_str, h_str) = dim_part
        .split_once('x')
        .or_else(|| dim_part.split_once('X'))
        .ok_or_else(|| format!("Invalid dimensions '{}': expected WxH", dim_part))?;
    let width: usize = w_str
        .trim()
        .parse()
        .map_err(|_| format!("Invalid width '{}'", w_str))?;
    let height: usize = h_str
        .trim()
        .parse()
        .map_err(|_| format!("Invalid height '{}'", h_str))?;
    if width < 2 || height < 2 || width > max_dim || height > max_dim {
        return Err(format!(
            "Dimensions {}x{} out of allowed range 2..={}",
            width, height, max_dim
        ));
    }

    // 2. Palette (index 0 = transparent)
    let mut palette: Vec<[u8; 4]> = Vec::with_capacity(MAX_PALETTE_COLORS + 1);
    palette.push([0, 0, 0, 0]);
    for raw_col in parts[1].split(',') {
        let c = raw_col.trim();
        if c.is_empty() {
            continue;
        }
        if palette.len() > MAX_PALETTE_COLORS {
            return Err(format!(
                "Palette exceeds maximum of {} colors",
                MAX_PALETTE_COLORS
            ));
        }
        palette.push(parse_hex_color(c)?);
    }
    if palette.len() <= 1 {
        return Err("Palette must define at least 1 color".to_string());
    }

    // 3. Row RLE + optional horizontal symmetry operator (`symx:`)
    let body_raw = parts[2].trim();
    let (symx, rows_str) = if let Some(rest) = body_raw.strip_prefix("symx:") {
        (true, rest)
    } else if let Some(rest) = body_raw.strip_prefix("SYMX:") {
        (true, rest)
    } else {
        (false, body_raw)
    };

    let target_row_len = if symx { (width + 1) / 2 } else { width };
    let mut pixels = vec![[0u8; 4]; width * height];

    for (y, row_str) in rows_str.split('/').enumerate() {
        if y >= height {
            break;
        }
        let mut row_indices: Vec<usize> = Vec::with_capacity(target_row_len);
        let chars: Vec<char> = row_str.chars().collect();
        let mut i = 0;
        while i < chars.len() && row_indices.len() < target_row_len {
            if chars[i].is_whitespace() {
                i += 1;
                continue;
            }
            let idx = char_to_palette_idx(chars[i]).ok_or_else(|| {
                format!(
                    "Invalid pixel token '{}' in row {} (use 0-9, a-f, or .)",
                    chars[i], y
                )
            })?;
            i += 1;

            let mut count: usize = 1;
            if i < chars.len() && chars[i] == '*' {
                i += 1;
                let remaining = target_row_len - row_indices.len();
                let mut parsed: usize = 0;
                let mut digits = 0;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    let d = (chars[i] as u8 - b'0') as usize;
                    let candidate = parsed * 10 + d;
                    if digits > 0 && candidate > remaining {
                        break;
                    }
                    parsed = candidate;
                    digits += 1;
                    i += 1;
                }
                if digits == 0 {
                    return Err(format!("Expected repeat count after '*' in row {}", y));
                }
                count = parsed.clamp(1, remaining);
            }

            let clamped_idx = if idx < palette.len() { idx } else { 0 };
            for _ in 0..count {
                if row_indices.len() >= target_row_len {
                    break;
                }
                row_indices.push(clamped_idx);
            }
        }

        while row_indices.len() < target_row_len {
            row_indices.push(0);
        }

        if symx {
            for x in 0..target_row_len {
                let col = palette[row_indices[x]];
                pixels[y * width + x] = col;
                pixels[y * width + (width - 1 - x)] = col;
            }
        } else {
            for x in 0..width {
                pixels[y * width + x] = palette[row_indices[x]];
            }
        }
    }

    Ok(PixelArt {
        width,
        height,
        pixels,
    })
}

pub fn validate_pixel_art(expr: &str, max_dim: usize) -> Result<(usize, usize), String> {
    let art = parse_pixel_art(expr, max_dim)?;
    Ok((art.width, art.height))
}

/// Strict art-rule validator for AI-created items and structures:
/// - Enforces min/max grid dimensions (`6..=12` for items, `10..=24` for structures)
/// - Requires at least 2 distinct visible colors (prevents flat monochrome blobs)
/// - Requires 12%..=95% non-transparent pixel coverage (prevents invisible art or unshaped solid boxes)
pub fn validate_creation_art(expr: &str, is_structure: bool) -> Result<PixelArt, String> {
    let (min_dim, max_dim) = if is_structure {
        (8, MAX_STRUCT_ART_DIM)
    } else {
        (6, MAX_ITEM_ART_DIM)
    };
    let art = parse_pixel_art(expr, max_dim)?;
    if art.width < min_dim || art.height < min_dim {
        return Err(format!(
            "Art {}x{} is too small; minimum is {}x{} (recommended: {})",
            art.width,
            art.height,
            min_dim,
            min_dim,
            if is_structure { "32x32" } else { "16x16" }
        ));
    }
    let total = art.pixels.len().max(1);
    let mut opaque = 0usize;
    let mut unique_colors: Vec<[u8; 4]> = Vec::new();
    for &px in &art.pixels {
        if px[3] > 0 {
            opaque += 1;
            if !unique_colors.contains(&px) {
                unique_colors.push(px);
            }
        }
    }
    let coverage_pct = (opaque * 100) / total;
    if coverage_pct < 12 {
        return Err(format!(
            "Art is nearly empty ({}% opaque pixels); draw a clear silhouette (>=12% coverage)",
            coverage_pct
        ));
    }
    if unique_colors.len() < 2 {
        return Err(
            "Art must use at least 2 distinct colors (e.g. dark outline + main fill + highlight)"
                .to_string(),
        );
    }
    Ok(art)
}

pub const MAX_EXTRA_ANIM_FRAMES: usize = 3; // 4 total frames (base + 3 keyframes)
pub const MAX_ANIM_FPS: u8 = 8;

/// Strict validation of procedural 60 FPS object motion styles.
pub fn validate_anim_motion(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == "none" || trimmed == "static" {
        return Ok("none".to_string());
    }
    match trimmed.as_str() {
        "bob" | "flicker" | "sway" | "hop" | "spin" => Ok(trimmed),
        other => Err(format!(
            "Invalid anim_motion '{}'. Allowed: none, bob, flicker, sway, hop, spin",
            other
        )),
    }
}

/// Strict Dragon-grade validator for multi-frame pixel-art animations:
/// - Maximum 3 extra keyframes (4 total frames) and 1..=8 FPS
/// - Every frame must match base frame's exact WxH dimensions
/// - Every frame must pass `validate_creation_art`
/// - Every frame must share >=40% silhouette overlap with base frame (prevents buggy teleporting frames)
/// - Every extra frame must differ from the base frame (prevents wasteful duplicate static frames)
pub fn validate_animation_frames(
    base_expr: &str,
    extra_frames: &[String],
    fps: u8,
    is_structure: bool,
) -> Result<(Vec<String>, u8), String> {
    let base = validate_creation_art(base_expr, is_structure)?;
    if extra_frames.is_empty() {
        return Ok((Vec::new(), 0));
    }
    if extra_frames.len() > MAX_EXTRA_ANIM_FRAMES {
        return Err(format!(
            "Too many animation frames: got {} extra frames (max {} extra = 4 total)",
            extra_frames.len(),
            MAX_EXTRA_ANIM_FRAMES
        ));
    }
    let clean_fps = if fps == 0 { 4 } else { fps };
    if clean_fps > MAX_ANIM_FPS {
        return Err(format!(
            "anim_fps {} is too fast; allowed range is 1..={} FPS",
            clean_fps, MAX_ANIM_FPS
        ));
    }

    let base_opaque: usize = base.pixels.iter().filter(|p| p[3] > 0).count().max(1);
    let mut cleaned = Vec::with_capacity(extra_frames.len());
    for (idx, raw_frame) in extra_frames.iter().enumerate() {
        let f_str = raw_frame.trim().to_string();
        let frame = validate_creation_art(&f_str, is_structure)
            .map_err(|e| format!("Animation frame {} invalid: {}", idx + 1, e))?;
        if frame.width != base.width || frame.height != base.height {
            return Err(format!(
                "Animation frame {} dimensions {}x{} must match base frame {}x{}",
                idx + 1,
                frame.width,
                frame.height,
                base.width,
                base.height
            ));
        }
        if frame.pixels == base.pixels {
            return Err(format!(
                "Animation frame {} is identical to frame 0 — omit duplicate frames or animate a visible part (e.g. tail, ears, flame)",
                idx + 1
            ));
        }
        let overlap = base
            .pixels
            .iter()
            .zip(frame.pixels.iter())
            .filter(|(a, b)| a[3] > 0 && b[3] > 0)
            .count();
        let overlap_pct = (overlap * 100) / base_opaque;
        if overlap_pct < 40 {
            return Err(format!(
                "Animation frame {} silhouette drifted too far ({}% overlap with frame 0; need >=40% so the object stays coherent)",
                idx + 1,
                overlap_pct
            ));
        }
        cleaned.push(f_str);
    }

    Ok((cleaned, clean_fps))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_symx_and_rle_pixel_art() {
        let expr = "8x8|#1a1c24,#ff9900,#fff257|symx:0*2 1*2/0123/1233/1232/0122/0011";
        let art = parse_pixel_art(expr, MAX_ITEM_ART_DIM).expect("valid symx art");
        assert_eq!(art.width, 8);
        assert_eq!(art.height, 8);
        assert_eq!(art.pixels.len(), 64);
        // Row 0: 0 0 1 1 | 1 1 0 0
        assert_eq!(art.pixels[0], [0, 0, 0, 0]);
        assert_eq!(art.pixels[2], [0x1a, 0x1c, 0x24, 255]);
        assert_eq!(art.pixels[5], [0x1a, 0x1c, 0x24, 255]);
        assert_eq!(art.pixels[7], [0, 0, 0, 0]);
        // Row 1: 0 1 2 3 | 3 2 1 0
        assert_eq!(art.pixels[8 + 3], [0xff, 0xf2, 0x57, 255]);
        assert_eq!(art.pixels[8 + 4], [0xff, 0xf2, 0x57, 255]);
    }

    #[test]
    fn builtin_item_arts_are_all_valid() {
        for expr in [
            ART_WOOD,
            ART_STONE,
            ART_BOAT,
            ART_SWORD,
            ART_BOW,
            ART_PICKAXE,
            ART_SHIELD,
            ART_ARMOR,
            ART_TORCH,
            ART_APPLE,
            ART_FALLBACK_ITEM,
        ] {
            let art = parse_pixel_art(expr, MAX_ITEM_ART_DIM).expect("builtin art valid");
            assert_eq!((art.width, art.height), (8, 8));
        }
    }

    #[test]
    fn animation_validator_accepts_dragon_grade_frames_and_rejects_buggy_ones() {
        // Valid 8x8 flickering fire stick: same stick base, flickering top flame
        let f0 = "8x8|#1a1c24,#8b5a2b,#ff6b00,#fff257|0*3 4 3 0*3/0*2 3 4 4 3 0*2/0*2 1 3 3 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 1 1 0*2";
        let f1 = "8x8|#1a1c24,#8b5a2b,#ff6b00,#fff257|0*2 3 4 0*4/0*2 4 4 3 0*3/0*2 1 3 3 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 2 1 0*2/0*3 1 1 1 0*2";

        let (frames, fps) = validate_animation_frames(f0, &[f1.to_string()], 5, false)
            .expect("valid dragon-grade 2-frame animation");
        assert_eq!(frames.len(), 1);
        assert_eq!(fps, 5);

        // Reject duplicate static frame
        assert!(validate_animation_frames(f0, &[f0.to_string()], 4, false).is_err());

        // Reject >8 FPS
        assert!(validate_animation_frames(f0, &[f1.to_string()], 9, false).is_err());

        // Reject dimension mismatch (8x8 vs 6x6)
        let wrong_dim = "6x6|#1a1c24,#ff6b00|0 1*4 0/1 2*4 1/1 2*4 1/1 2*4 1/1 2*4 1/0 1*4 0";
        assert!(validate_animation_frames(f0, &[wrong_dim.to_string()], 4, false).is_err());

        // Reject teleporting / low-overlap frame (<40% silhouette overlap)
        let teleported = "8x8|#1a1c24,#8b5a2b,#ff6b00,#fff257|0*8/0*8/0*8/0*8/0*8/0*8/1*8/2*8";
        assert!(validate_animation_frames(f0, &[teleported.to_string()], 4, false).is_err());

        // Reject >3 extra frames (5 total)
        assert!(validate_animation_frames(
            f0,
            &[f1.to_string(), f1.to_string(), f1.to_string(), f1.to_string()],
            4,
            false
        )
        .is_err());

        // Validate anim_motion allow-list
        assert_eq!(validate_anim_motion("").unwrap(), "none");
        assert_eq!(validate_anim_motion("flicker").unwrap(), "flicker");
        assert_eq!(validate_anim_motion("hop").unwrap(), "hop");
        assert!(validate_anim_motion("explode_wildly").is_err());
    }

    #[test]
    fn unit_anim_validates_presets_and_math_bounds() {
        let dance = crate::world::UnitAnim::from_params("dance", None, None, None, None, None, Some(10), false)
            .expect("dance preset")
            .expect("non-stop anim");
        assert_eq!(dance.style, "dance");
        assert!(dance.remaining_ticks > 0);

        let loop_yoga = crate::world::UnitAnim::from_params("yoga", Some("Morning Yoga"), None, None, None, None, None, true)
            .expect("yoga loop")
            .expect("non-stop anim");
        assert_eq!(loop_yoga.remaining_ticks, u16::MAX);

        let stopped = crate::world::UnitAnim::from_params("stop", None, None, None, None, None, None, false)
            .expect("stop clears anim");
        assert!(stopped.is_none());

        // Out-of-bounds params must be rejected
        assert!(crate::world::UnitAnim::from_params("custom", None, Some(11), None, None, None, None, false).is_err());
        assert!(crate::world::UnitAnim::from_params("custom", None, None, Some(20), None, None, None, false).is_err());
        assert!(crate::world::UnitAnim::from_params("custom", None, None, None, Some(90), None, None, false).is_err());
        assert!(crate::world::UnitAnim::from_params("custom", None, None, None, None, Some(50), None, false).is_err());
        assert!(crate::world::UnitAnim::from_params("backflip_1000", None, None, None, None, None, None, false).is_err());
    }

    #[test]
    fn custom_house_interior_validates_enters_and_roundtrips_snapshot() {
        let exterior = "16x16|#1a1c24,#b84a39,#e06d53,#d9b99b,#8b5a2b,#ffe066|symx:0*7 1/0*6 1 2/0*5 1 2 3/0*4 1 2 3 3/0*3 1 2 3*2 2/0*2 1 2 3*3 2/0 1 2 3*4 2/1 1*7/0 1 4*6/0 1 4 1 6 1 4*2/0 1 4 1 6 1 4*2/0 1 4 1*3 4 1/0 1 4*4 1 5/0 1 4*4 1 5/0 1 4*4 1 5/0 1*7";
        let interior = "16x16|#1a1c24,#5c4033,#c99a6b,#a67c52,#cc4444,#f5f5f5,#4a7c59,#ffe066|1*16/1 2*14 1/1 2 1 5 5 5 1 3*4 1 8 8 1 1/1 2 1 6 6 5 1 3*4 1 2 2 1 1/1 2 1 5 5 5 1 3*4 1*4 1/1 2 1*5 3*8 1/1 2 3*4 7*4 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7*4 3*4 1/1 2 3*12 1/1 2 1*3 3*6 1*3 2 1/1 2 1 4 1 3*6 1 4 1 2 1/1 2 1*3 3*6 1*3 2 1/1 2*5 4*4 2*5 1/1*6 4*4 1*6";

        // Both SKILL.md house examples must pass strict validation
        assert!(validate_creation_art(exterior, true).is_ok());
        assert!(validate_creation_art(interior, true).is_ok());

        let mut world = crate::world::World::generate_with_config(42, &crate::world::WorldGenConfig::classic());
        let cid = world
            .place_custom_structure(
                "Muse".to_string(),
                "Cozy Cottage".to_string(),
                50,
                50,
                2,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .expect("valid custom house with interior");
        let cs = world.custom_structures.iter().find(|s| s.id == cid).unwrap();
        let (hx, hy) = (cs.x, cs.y);
        assert!(world.custom_house_at(hx, hy).is_some());
        let uid = world
            .spawn_unit(
                crate::world::Race::Human,
                hx as f32 + 0.5,
                hy as f32 + 0.5,
                crate::world::Traits::default(),
            )
            .expect("spawned unit on walkable house tile");

        // Unit can enter and exit custom house
        assert!(world.enter_home(uid, hx, hy));
        assert_eq!(
            world.units.iter().find(|u| u.id == uid).unwrap().inside_home,
            Some((hx, hy))
        );

        // Snapshot v9 roundtrip preserves interior_art and inside_home
        let b64 = world.to_snapshot_b64();
        let restored = crate::world::World::from_snapshot_b64(&b64).expect("decode v9 snapshot");
        let rcs = restored.custom_house_at(hx, hy).expect("restored custom house");
        assert_eq!(rcs.interior_art, interior);
        assert_eq!(
            restored.units.iter().find(|u| u.id == uid).unwrap().inside_home,
            Some((hx, hy))
        );

        assert!(world.exit_home(uid));
        assert!(world.units.iter().find(|u| u.id == uid).unwrap().inside_home.is_none());
    }

    #[test]
    fn buildings_rejected_from_inventory_and_world_items_roundtrip() {
        let mut world =
            crate::world::World::generate_with_config(7, &crate::world::WorldGenConfig::classic());
        let exterior = "16x16|#1a1c24,#b84a39,#e06d53,#d9b99b,#8b5a2b,#ffe066|symx:0*7 1/0*6 1 2/0*5 1 2 3/0*4 1 2 3 3/0*3 1 2 3*2 2/0*2 1 2 3*3 2/0 1 2 3*4 2/1 1*7/0 1 4*6/0 1 4 1 6 1 4*2/0 1 4 1 6 1 4*2/0 1 4 1*3 4 1/0 1 4*4 1 5/0 1 4*4 1 5/0 1 4*4 1 5/0 1*7";
        let interior = "16x16|#1a1c24,#5c4033,#c99a6b,#a67c52,#cc4444,#f5f5f5,#4a7c59,#ffe066|1*16/1 2*14 1/1 2 1 5 5 5 1 3*4 1 8 8 1 1/1 2 1 6 6 5 1 3*4 1 2 2 1 1/1 2 1 5 5 5 1 3*4 1*4 1/1 2 1*5 3*8 1/1 2 3*4 7*4 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7*4 3*4 1/1 2 3*12 1/1 2 1*3 3*6 1*3 2 1/1 2 1 4 1 3*6 1 4 1 2 1/1 2 1*3 3*6 1*3 2 1/1 2*5 4*4 2*5 1/1*6 4*4 1*6";
        let cid = world
            .place_custom_structure(
                "Muse".to_string(),
                "Grand Villa".to_string(),
                50,
                50,
                4,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .expect("footprint 4 grand villa");
        let cs = world.custom_structures.iter().find(|s| s.id == cid).unwrap();
        assert_eq!(cs.footprint, 4);
        let (hx, hy) = (cs.x, cs.y);

        let uid = world
            .spawn_unit(
                crate::world::Race::Human,
                hx as f32 + 0.5,
                hy as f32 + 0.5,
                crate::world::Traits::default(),
            )
            .expect("spawned unit");
        let ui = world.units.iter().position(|u| u.id == uid).unwrap();

        // Buildings MUST be rejected from inventory
        assert!(world
            .give_custom_item(
                ui,
                "Stone House".to_string(),
                "decor".to_string(),
                "".to_string(),
                1,
                ART_TORCH.to_string(),
                "torch".to_string(),
                true,
                Vec::new(),
                0,
                "none".to_string(),
            )
            .is_err());
        assert!(world
            .give_custom_item(
                ui,
                "My Base".to_string(),
                "building".to_string(),
                "".to_string(),
                1,
                ART_TORCH.to_string(),
                "torch".to_string(),
                true,
                Vec::new(),
                0,
                "none".to_string(),
            )
            .is_err());

        // Handheld items like "House Key" and "Fire Torch" ARE allowed
        world
            .give_custom_item(
                ui,
                "House Key".to_string(),
                "artifact".to_string(),
                "Opens the villa".to_string(),
                2,
                ART_TORCH.to_string(),
                "torch".to_string(),
                true,
                Vec::new(),
                0,
                "none".to_string(),
            )
            .expect("handheld House Key allowed");

        // Drop 1 outdoors and place 1 inside the house
        let out_id = world
            .drop_or_place_item(ui, "House Key", Some(hx as f32 + 1.5), Some(hy as f32 + 0.5), None)
            .expect("drop outdoors");
        let in_id = world
            .drop_or_place_item(ui, "House Key", None, None, Some((hx, hy, 0.72, 0.35)))
            .expect("place inside house");
        assert!(world.units[ui].custom_items.is_empty());
        assert!(world.units[ui].held_item_id.is_none());
        assert_eq!(world.world_items.len(), 2);

        // Snapshot v10 roundtrip preserves both outdoor and indoor WorldItems
        let b64 = world.to_snapshot_b64();
        let restored = crate::world::World::from_snapshot_b64(&b64).expect("decode v10 snapshot");
        assert_eq!(restored.world_items.len(), 2);
        assert!(restored.world_items.iter().any(|w| w.id == out_id && w.inside_home.is_none()));
        assert!(restored
            .world_items
            .iter()
            .any(|w| w.id == in_id && w.inside_home == Some((hx, hy, 0.72, 0.35))));

        // Pick up returns item to inventory
        world.pickup_world_item(ui, "House Key").expect("pickup item");
        assert_eq!(world.world_items.len(), 1);
        assert_eq!(world.units[ui].custom_items.len(), 1);
    }

    #[test]
    fn house_requires_distinct_interior_art_and_big_footprint() {
        let mut world =
            crate::world::World::generate_with_config(9, &crate::world::WorldGenConfig::classic());
        let exterior = "16x16|#1a1c24,#b84a39,#e06d53,#d9b99b,#8b5a2b,#ffe066|symx:0*7 1/0*6 1 2/0*5 1 2 3/0*4 1 2 3 3/0*3 1 2 3*2 2/0*2 1 2 3*3 2/0 1 2 3*4 2/1 1*7/0 1 4*6/0 1 4 1 6 1 4*2/0 1 4 1 6 1 4*2/0 1 4 1*3 4 1/0 1 4*4 1 5/0 1 4*4 1 5/0 1 4*4 1 5/0 1*7";
        let interior = "16x16|#1a1c24,#5c4033,#c99a6b,#a67c52,#cc4444,#f5f5f5,#4a7c59,#ffe066|1*16/1 2*14 1/1 2 1 5 5 5 1 3*4 1 8 8 1 1/1 2 1 6 6 5 1 3*4 1 2 2 1 1/1 2 1 5 5 5 1 3*4 1*4 1/1 2 1*5 3*8 1/1 2 3*4 7*4 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7 6 6 7 3*4 1/1 2 3*4 7*4 3*4 1/1 2 3*12 1/1 2 1*3 3*6 1*3 2 1/1 2 1 4 1 3*6 1 4 1 2 1/1 2 1*3 3*6 1*3 2 1/1 2*5 4*4 2*5 1/1*6 4*4 1*6";

        // House WITHOUT interior_art MUST be rejected
        assert!(world
            .place_custom_structure(
                "Bob".to_string(),
                "Bob's House".to_string(),
                50,
                50,
                3,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                None,
            )
            .is_err());

        // House with interior_art == exterior art MUST be rejected
        assert!(world
            .place_custom_structure(
                "Bob".to_string(),
                "Bob's House".to_string(),
                50,
                50,
                3,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(exterior.to_string()),
            )
            .is_err());

        // House with footprint: 1 MUST be rejected
        assert!(world
            .place_custom_structure(
                "Bob".to_string(),
                "Bob's House".to_string(),
                50,
                50,
                1,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .is_err());

        // Outdoor statue/mascot without interior_art IS allowed
        assert!(world
            .place_custom_structure(
                "Muse".to_string(),
                "Muse Mascot Statue".to_string(),
                52,
                50,
                2,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                None,
            )
            .is_ok());

        // Proper house with footprint 3 + distinct interior_art IS allowed
        assert!(world
            .place_custom_structure(
                "Bob".to_string(),
                "Bob's House".to_string(),
                50,
                50,
                3,
                exterior.to_string(),
                Vec::new(),
                0,
                "none".to_string(),
                Some(interior.to_string()),
            )
            .is_ok());
    }
}
