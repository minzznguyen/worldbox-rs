//! What the hospital ([`super::hospital`]) looks like from the highway, and in small on the inside.

use super::{make_interior_shell_48, Canvas};

pub(super) fn hospital_exterior() -> String {
    // 1 outline 2 wall 3 wall shadow 4 teal 5 teal dark 6 red 7 red dark 8 glass 9 glass light
    // 10 warm light 11 steel 12 steel dark 13 dark 14 white 15 blanket pink
    let mut c = Canvas::new(48, 48, &["#1c1a1d", "#efe9dc", "#d0c8b8", "#3a9a94", "#266c6a", "#d8433f", "#9c2a2c", "#6fb2d2", "#c4e6f4", "#ffe9a6", "#b8bec6", "#7f868f", "#2a2a30", "#ffffff", "#f2a0b0"]);
    c.rect(1, 43, 46, 4, 1);
    c.rect(2, 43, 44, 3, 12);
    // Two wings of painted block, with a flat roof
    c.rect(1, 15, 46, 29, 1);
    c.rect(2, 16, 44, 27, 2);
    c.hline(2, 45, 42, 3);
    c.hline(2, 45, 29, 4);
    c.hline(2, 45, 30, 5);
    c.rect(0, 13, 48, 4, 1);
    c.rect(1, 14, 46, 2, 4);
    c.hline(1, 46, 15, 5);
    // The middle, a storey taller
    c.rect(12, 5, 24, 39, 1);
    c.rect(13, 6, 22, 37, 2);
    c.vline(34, 7, 42, 3);
    c.rect(11, 4, 26, 3, 1);
    c.rect(12, 5, 24, 1, 4);
    // A big red heart with a white cross on it, standing on the roof
    c.circle(20.5, 5.5, 4.6, 4.4, 1);
    c.circle(27.5, 5.5, 4.6, 4.4, 1);
    for k in 0..8isize {
        c.hline(16 + k, 31 - k, 7 + k, 1);
    }
    c.circle(20.5, 5.5, 3.6, 3.4, 6);
    c.circle(27.5, 5.5, 3.6, 3.4, 6);
    for k in 0..7isize {
        c.hline(17 + k, 30 - k, 7 + k, 6);
    }
    c.hline(25, 28, 11, 7);
    c.hline(25, 27, 12, 7);
    c.rect(23, 4, 2, 7, 14);
    c.rect(20, 6, 8, 3, 14);
    // The name
    c.rect(5, 17, 38, 9, 1);
    c.rect(6, 18, 36, 7, 5);
    c.hline(6, 41, 18, 4);
    let name = "HOSPITAL";
    c.text_scaled(24 - Canvas::text_width_scaled(name, 1) / 2, 19, name, 14, 1);
    // Windows, a light on in some of them
    for (x, y, lit) in [(3isize, 32isize, true), (9, 32, false), (34, 32, false), (40, 32, true)] {
        c.rect(x, y, 5, 7, 1);
        c.rect(x + 1, y + 1, 3, 5, if lit { 10 } else { 8 });
        c.hline(x + 1, x + 3, y + 1, if lit { 14 } else { 9 });
        c.vline(x + 2, y + 1, y + 5, if lit { 14 } else { 9 });
        c.hline(x, x + 4, y + 7, 3);
    }
    // Sliding doors under a red awning, no taller than anybody needs
    c.rect(16, 27, 16, 4, 1);
    for x in 17..31isize {
        c.vline(x, 28, 29, if x / 2 % 2 == 0 { 6 } else { 14 });
    }
    c.rect(18, 31, 12, 13, 1);
    c.rect(19, 32, 10, 11, 8);
    c.rect(19, 32, 10, 3, 10);
    c.vline(23, 32, 42, 1);
    c.vline(24, 32, 42, 1);
    c.vline(20, 36, 39, 9);
    c.vline(26, 36, 39, 9);
    c.set(22, 38, 11);
    c.set(25, 38, 11);
    // Flowers by the door
    for x in [14isize, 31] {
        c.rect(x, 40, 3, 4, 1);
        c.set(x + 1, 41, 5);
        c.set(x + 1, 40, 15);
        c.set(x + 1, 42, 12);
    }
    c.encode()
}

pub(super) fn hospital_interior() -> String {
    let mut c = make_interior_shell_48(&["#1c1a1d", "#efe9dc", "#3a9a94", "#dfe8e6", "#c6d6d4", "#d8433f", "#9c2a2c", "#8fc4d0", "#ffffff"], 1, 2, 3, 4, 5, 6);
    // Beds down one side, cupboards down the other, the desk across the back
    for y in [11isize, 20, 29] {
        for x in [3isize, 9] {
            c.rect(x, y, 5, 7, 1);
            c.rect(x + 1, y + 1, 3, 2, 9);
            c.rect(x + 1, y + 3, 3, 3, 8);
        }
        c.rect(34, y, 11, 5, 1);
        c.rect(35, y + 1, 9, 3, 2);
        c.hline(35, 43, y + 2, 6);
    }
    c.rect(17, 15, 14, 4, 1);
    c.rect(18, 16, 12, 2, 3);
    c.encode()
}

#[cfg(test)]
mod tests {
    use crate::pixel_art::{parse_pixel_art, validate_creation_art, MAX_STRUCT_ART_DIM};

    #[test]
    fn the_pictures_are_pictures() {
        let front = parse_pixel_art(&super::hospital_exterior(), MAX_STRUCT_ART_DIM).unwrap();
        assert_eq!((front.width, front.height), (48, 48));
        validate_creation_art(&super::hospital_interior(), true).unwrap();
    }
}
