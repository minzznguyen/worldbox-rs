//! The keeper's house by the light on North Ridge (coast.rs), drawn with the same 48x48 `Canvas` as
//! the town's shops: whitewashed clapboard under a red roof, salted and faded but looked after. The
//! light itself is taller than a building can be, so the game draws it (its own coast.rs).

use super::Canvas;

const PALETTE: [&str; 14] = [
    "#22202a", "#f4f1e6", "#d9d3c3", "#b3ab9c", "#a83a34", "#c9554a", "#7c2a2c", "#41607e", "#86aec4", "#6d5a48",
    "#8c7a62", "#5f7f4e", "#e8c25a", "#10131c",
];
const OUT: u8 = 1;
const WHITE: u8 = 2;
const PALE: u8 = 3;
const GREY: u8 = 4;
const RED: u8 = 5;
const RED_LT: u8 = 6;
const RED_DK: u8 = 7;
const BLUE: u8 = 8;
const GLASS: u8 = 9;
const WOOD: u8 = 10;
const STONE: u8 = 11;
const GREEN: u8 = 12;
const LAMP: u8 = 13;
const VOID: u8 = 14;

fn chance(x: isize, y: isize, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85EB_CA6B);
    (h ^ (h >> 16)) % 100
}

/// Whitewashed boards, the paint worn through where the weather gets at it.
fn clapboard(c: &mut Canvas, x0: isize, y0: isize, x1: isize, y1: isize) {
    c.rect(x0 - 1, y0 - 1, x1 - x0 + 3, y1 - y0 + 3, OUT);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let col = if (y - y0) % 3 == 2 {
                GREY
            } else if chance(x / 3, y / 3, 3) < 12 || x > x1 - 3 {
                PALE
            } else {
                WHITE
            };
            c.set(x, y, col);
        }
    }
}

fn window(c: &mut Canvas, x: isize, y: isize, w: isize, h: isize, lit: bool) {
    // Blue shutters either side.
    c.rect(x - 3, y, 3, h, OUT);
    c.rect(x + w, y, 3, h, OUT);
    c.rect(x - 2, y + 1, 2, h - 2, BLUE);
    c.rect(x + w, y + 1, 2, h - 2, BLUE);
    c.rect(x, y, w, h, OUT);
    c.rect(x + 1, y + 1, w - 2, h - 2, if lit { LAMP } else { GLASS });
    c.vline(x + w / 2, y + 1, y + h - 2, WHITE);
    c.hline(x + 1, x + w - 2, y + h / 2, WHITE);
    c.hline(x - 1, x + w, y + h, GREY);
}

pub(super) fn keepers_house() -> String {
    let mut c = Canvas::new(48, 48, &PALETTE);
    // The long house and its roof.
    clapboard(&mut c, 3, 24, 44, 42);
    c.shingled_roof(24, 10, 24, 18, 23, OUT, RED_DK, RED, RED_LT, RED_DK);
    // Two chimneys.
    for x in [6isize, 36] {
        c.rect(x, 4, 6, 10, OUT);
        c.rect(x + 1, 5, 4, 8, STONE);
        c.vline(x + 4, 5, 12, WOOD);
        c.hline(x + 1, x + 4, 8, GREY);
        c.rect(x - 1, 3, 8, 2, OUT);
    }
    // The porch gable over the door.
    for y in 14..26isize {
        let w = (y - 13) * 9 / 12;
        for x in 24 - w - 2..=24 + w + 2 {
            let rim = (x - 24).abs();
            c.set(x, y, if rim > w + 1 { OUT } else if rim > w - 1 { RED_LT } else if (y - 14) % 3 == 2 { GREY } else { WHITE });
        }
    }
    c.circle(24.0, 21.0, 2.6, 2.6, OUT);
    c.circle(24.0, 21.0, 1.7, 1.7, LAMP);
    window(&mut c, 8, 29, 7, 8, true);
    window(&mut c, 33, 29, 7, 8, false);
    // Porch posts, the door, the step.
    c.rect(18, 26, 13, 2, OUT);
    c.hline(18, 30, 26, WHITE);
    for x in [18isize, 30] {
        c.vline(x, 28, 43, WHITE);
        c.vline(x + 1, 28, 43, GREY);
        c.vline(x - 1, 28, 43, OUT);
    }
    c.rect(20, 29, 9, 15, OUT);
    c.rect(21, 30, 7, 2, GLASS);
    c.rect(21, 33, 7, 11, BLUE);
    c.rect(22, 34, 5, 3, GLASS);
    c.vline(24, 34, 36, WHITE);
    c.set(26, 38, LAMP);
    c.rect(18, 43, 14, 3, OUT);
    c.hline(19, 30, 44, STONE);
    // A lifebelt and a coil of rope by the door, and what grows against the wall.
    c.circle(44.0, 40.0, 3.0, 3.0, OUT);
    c.circle(44.0, 40.0, 2.2, 2.2, RED);
    c.set(44, 40, VOID);
    c.set(43, 38, WHITE);
    c.set(45, 41, WHITE);
    for x in (3..18isize).chain(32..42) {
        let up = 1 + (chance(x, 1, 9) % 4) as isize;
        for k in 0..up {
            c.set(x, 45 - k, if chance(x, k, 10) < 22 { LAMP } else { GREEN });
        }
    }
    c.hline(3, 44, 46, OUT);
    c.encode()
}

pub(super) fn keepers_room() -> String {
    let mut c = super::make_interior_shell_48(&PALETTE, OUT, WHITE, BLUE, STONE, WOOD, RED);
    // Hearth, table and chart, bed, and the great lens.
    c.rect(20, 3, 8, 8, OUT);
    c.rect(21, 4, 6, 6, STONE);
    c.rect(22, 6, 4, 4, LAMP);
    c.rect(5, 12, 10, 6, OUT);
    c.rect(6, 13, 8, 4, WOOD);
    c.rect(7, 13, 5, 3, WHITE);
    c.rect(35, 12, 8, 11, OUT);
    c.rect(36, 13, 6, 9, BLUE);
    c.rect(36, 13, 6, 3, WHITE);
    c.circle(12.0, 32.0, 6.0, 6.0, OUT);
    c.circle(12.0, 32.0, 5.0, 5.0, GLASS);
    c.circle(12.0, 32.0, 2.0, 2.0, LAMP);
    c.rect(33, 31, 9, 6, OUT);
    c.rect(34, 32, 7, 4, RED);
    c.encode()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_keepers_house_is_good_pixel_art() {
        for (k, art) in [super::keepers_house(), super::keepers_room()].iter().enumerate() {
            let p = crate::parse_pixel_art(art, crate::MAX_STRUCT_ART_DIM).unwrap_or_else(|e| panic!("{k}: {e}"));
            assert_eq!((p.width, p.height), (48, 48));
            if let Ok(dir) = std::env::var("ART_OUT") {
                std::fs::write(format!("{dir}/coast-house-{k}.rgba"), p.pixels.concat()).unwrap();
            }
        }
    }
}
