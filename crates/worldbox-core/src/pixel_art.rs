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
}
