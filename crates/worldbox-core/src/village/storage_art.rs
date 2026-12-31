//! What the storage place ([`super::storage`]) looks like from the street, and in small on the inside.

use super::{make_interior_shell_48, Canvas};

pub(super) fn storage_exterior() -> String {
    // 1 outline 2 cream block 3 cream shadow 4 teal 5 teal dark 6 orange 7 orange dark 8 orange light
    // 9 glow bright 10 glow 11 steel 12 steel dark 13 dark 14 cardboard 15 cardboard dark
    let mut c = Canvas::new(48, 48, &["#1c1a1d", "#eadfc4", "#cdbf9f", "#2f8480", "#1f5f5e", "#ea7a2c", "#b85618", "#f6a45c", "#fff3b8", "#eaa944", "#b8bec6", "#7f868f", "#2a2a30", "#c8935a", "#9a6a3a"]);
    c.rect(1, 43, 46, 4, 1);
    c.rect(2, 43, 44, 3, 12);
    // A long low building of painted block, with a flat roof
    c.rect(1, 15, 46, 29, 1);
    c.rect(2, 16, 44, 27, 2);
    for y in [30isize, 36, 42] {
        c.hline(2, 45, y, 3);
    }
    c.rect(0, 13, 48, 5, 1);
    c.rect(1, 14, 46, 2, 4);
    c.hline(1, 46, 16, 5);
    // The tower over the office, with the name on it and a great big padlock on top
    c.rect(3, 9, 42, 13, 1);
    c.rect(4, 10, 40, 11, 6);
    c.hline(4, 43, 10, 8);
    c.hline(4, 43, 20, 7);
    let name = "STORAGE";
    c.text_scaled(4 + (40 - Canvas::text_width_scaled(name, 1)) / 2, 13, name, 9, 1);
    c.rect(19, 3, 10, 7, 1);
    c.rect(20, 4, 8, 5, 10);
    c.hline(20, 27, 4, 9);
    c.rect(20, 0, 8, 4, 1);
    c.hline(21, 26, 1, 11);
    c.vline(21, 1, 3, 11);
    c.vline(26, 1, 3, 12);
    c.rect(22, 2, 4, 2, 0);
    c.rect(23, 6, 2, 2, 13);
    // The office door, no taller than anybody needs, with a light over it
    c.rect(18, 25, 12, 19, 1);
    c.rect(19, 26, 10, 17, 4);
    c.rect(19, 26, 10, 4, 9);
    c.hline(19, 28, 29, 10);
    c.vline(23, 26, 29, 1);
    c.hline(19, 28, 30, 1);
    c.rect(20, 32, 8, 5, 10);
    c.rect(20, 32, 8, 2, 9);
    c.vline(23, 31, 42, 5);
    c.vline(24, 31, 42, 5);
    c.set(22, 38, 11);
    c.set(25, 38, 11);
    c.rect(16, 23, 16, 3, 1);
    for x in 17..31isize {
        c.set(x, 24, if x / 2 % 2 == 0 { 6 } else { 2 });
    }
    // Lockers down both sides, with roll-up doors: one's been left up a bit
    for (x, up) in [(3isize, 0isize), (10, 0), (31, 6), (38, 0)] {
        c.rect(x, 25, 7, 19, 1);
        c.rect(x + 1, 26, 5, 17, 13);
        for y in 26..43 - up {
            c.hline(x + 1, x + 5, y, if y % 3 == 0 { 7 } else { 6 });
        }
        c.hline(x + 1, x + 5, 26, 8);
        c.hline(x + 2, x + 4, 41 - up, 11);
        if up > 0 {
            c.rect(x + 2, 39, 3, 4, 14);
            c.hline(x + 2, x + 4, 39, 15);
        }
    }
    // Boxes waiting to go in, and a hand truck
    c.rect(39, 37, 8, 7, 1);
    c.rect(40, 38, 6, 5, 14);
    c.hline(40, 45, 38, 15);
    c.vline(43, 38, 42, 15);
    c.rect(1, 39, 6, 5, 1);
    c.rect(2, 40, 4, 3, 14);
    c.vline(4, 40, 42, 15);
    c.encode()
}

pub(super) fn storage_interior() -> String {
    let mut c = make_interior_shell_48(&["#1c1a1d", "#eadfc4", "#2f8480", "#b8b4aa", "#a09c92", "#ea7a2c", "#b85618", "#c8935a", "#2a2a30"], 1, 2, 3, 4, 5, 6);
    // Lockers down both sides, the counter across the back
    for y in [11isize, 19, 27, 35] {
        for x in [3isize, 33] {
            c.rect(x, y, 12, 5, 1);
            for k in 0..3isize {
                c.rect(x + 1 + k * 4, y + 1, 3, 3, 6);
                c.hline(x + 1 + k * 4, x + 3 + k * 4, y + 2, 7);
            }
        }
    }
    c.rect(17, 15, 14, 4, 1);
    c.rect(18, 16, 12, 2, 8);
    c.rect(19, 27, 5, 5, 1);
    c.rect(20, 28, 3, 3, 8);
    c.encode()
}

#[cfg(test)]
mod tests {
    use crate::pixel_art::{parse_pixel_art, validate_creation_art, MAX_STRUCT_ART_DIM};

    #[test]
    fn the_pictures_are_pictures() {
        let front = parse_pixel_art(&super::storage_exterior(), MAX_STRUCT_ART_DIM).unwrap();
        assert_eq!((front.width, front.height), (48, 48));
        validate_creation_art(&super::storage_interior(), true).unwrap();
    }
}
