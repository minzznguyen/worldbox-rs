//! The instruments Gwen keeps at the back of the General Store, sixteen pixels square, the way
//! they're held: neck or bell to the top right.

use super::Canvas;

/// A picture for each of [`super::music::STOCK`].
pub(super) fn art(idx: usize) -> String {
    match idx {
        0 => super::item_guitar_art(),
        1 => ukulele(),
        2 => banjo(),
        3 => fiddle(),
        4 => harmonica(),
        5 => flute(),
        6 => trumpet(),
        7 => squeezebox(),
        _ => drum(),
    }
}

/// A neck from the body up to the top right, with its frets and pegs.
fn neck(c: &mut Canvas, from: isize, to: isize, wood: u8, light: u8) {
    for i in from..=to {
        c.rect(i, 15 - i, 2, 2, wood);
        c.set(i, 15 - i, light);
    }
}

fn ukulele() -> String {
    let mut c = Canvas::new(16, 16, &["#1f120c", "#8a4a20", "#e0a04a", "#f6cf86", "#fff3d2", "#5a2c14"]);
    neck(&mut c, 8, 12, 6, 2);
    c.rect(12, 1, 3, 3, 2);
    c.circle(5.6, 10.8, 3.6, 3.3, 3);
    c.circle(8.0, 8.6, 2.3, 2.1, 3);
    c.circle(5.2, 10.4, 2.4, 2.0, 4);
    c.circle(6.4, 9.8, 1.1, 1.1, 1);
    c.rect(3, 12, 3, 1, 6);
    c.set(12, 1, 5);
    c.set(14, 3, 5);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn banjo() -> String {
    let mut c = Canvas::new(16, 16, &["#1c1512", "#7a4526", "#c9ced6", "#f7efdc", "#ded0b0", "#e0b64a"]);
    neck(&mut c, 8, 12, 2, 6);
    c.rect(12, 1, 3, 3, 2);
    c.circle(5.4, 10.4, 4.5, 4.5, 3);
    c.circle(5.4, 10.4, 3.4, 3.4, 4);
    c.circle(5.9, 11.1, 2.3, 2.3, 5);
    c.rect(4, 11, 3, 1, 2);
    for (x, y) in [(1, 10), (5, 6), (9, 11), (5, 14)] {
        c.set(x, y, 6);
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn fiddle() -> String {
    let mut c = Canvas::new(16, 16, &["#1c0e0a", "#7c2f16", "#b9521f", "#e08038", "#f4ead6", "#2c1a14"]);
    neck(&mut c, 8, 12, 6, 2);
    c.circle(13.5, 2.0, 1.4, 1.4, 2);
    c.circle(4.8, 11.4, 3.3, 3.1, 3);
    c.circle(8.2, 8.2, 2.5, 2.4, 3);
    c.circle(4.4, 11.0, 2.1, 1.8, 4);
    c.circle(7.9, 7.9, 1.3, 1.2, 4);
    c.set(4, 9, 1);
    c.set(8, 12, 1);
    c.line(4, 12, 7, 9, 6);
    // The bow, laid across it.
    c.line(1, 5, 11, 15, 5);
    c.line(1, 4, 11, 14, 2);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn harmonica() -> String {
    let mut c = Canvas::new(16, 16, &["#15171c", "#8f98a8", "#dfe5ee", "#ffffff", "#7a3b22", "#c9a14a"]);
    c.rect(1, 5, 14, 3, 3);
    c.hline(2, 13, 5, 4);
    c.rect(1, 8, 14, 2, 5);
    c.rect(1, 10, 14, 2, 2);
    for x in 0..6 {
        c.set(2 + x * 2, 8, 1);
        c.set(2 + x * 2, 9, 1);
    }
    c.rect(5, 6, 6, 1, 6);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn flute() -> String {
    let mut c = Canvas::new(16, 16, &["#1d1009", "#8a5528", "#c98a48", "#edc083", "#3a2010"]);
    for i in 0..12isize {
        c.rect(2 + i, 12 - i, 2, 2, 3);
        c.set(2 + i, 12 - i, 4);
        c.set(3 + i, 13 - i, 2);
    }
    for i in [1isize, 3, 5, 9] {
        c.set(3 + i, 12 - i, 5);
    }
    c.rect(12, 1, 3, 3, 2);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn trumpet() -> String {
    let mut c = Canvas::new(16, 16, &["#2a1804", "#a8721a", "#e6b332", "#ffe489", "#fff8d8"]);
    // Mouthpiece, tube, and the bell.
    c.rect(0, 7, 2, 3, 4);
    c.hline(1, 11, 8, 3);
    c.hline(1, 11, 7, 4);
    c.rect(11, 6, 1, 4, 3);
    c.rect(12, 5, 1, 6, 3);
    c.rect(13, 3, 2, 10, 3);
    c.vline(14, 4, 11, 5);
    c.stroke_rect(3, 8, 8, 5, 3);
    c.hline(4, 9, 12, 2);
    for x in [5, 7, 9] {
        c.vline(x, 5, 10, 4);
        c.set(x, 4, 5);
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn squeezebox() -> String {
    let mut c = Canvas::new(16, 16, &["#1a0f12", "#a32a34", "#d9545a", "#f3e7d2", "#2c2430", "#e4b84c"]);
    c.rect(1, 3, 4, 11, 2);
    c.rect(11, 3, 4, 11, 2);
    c.vline(1, 3, 13, 3);
    c.vline(11, 3, 13, 3);
    for x in 5..11isize {
        c.vline(x, if x % 2 == 0 { 4 } else { 5 }, if x % 2 == 0 { 12 } else { 11 }, if x % 2 == 0 { 4 } else { 5 });
    }
    for y in [4, 6, 8, 10, 12] {
        c.set(13, y, 4);
        c.set(3, y, 6);
    }
    c.auto_silhouette_outline(1, 0);
    c.encode()
}

fn drum() -> String {
    let mut c = Canvas::new(16, 16, &["#1d110c", "#a4582a", "#cf7f3e", "#f5e8cc", "#dcc79c", "#4d6f8f", "#e8c65a"]);
    c.rect(3, 5, 10, 9, 2);
    c.vline(4, 6, 13, 3);
    c.vline(5, 6, 13, 3);
    c.rect(3, 8, 10, 2, 6);
    for x in [4, 7, 10] {
        c.line(x, 6, x + 1, 13, 7);
    }
    c.circle(8.0, 4.4, 5.6, 1.9, 5);
    c.circle(8.0, 4.0, 4.6, 1.4, 4);
    c.hline(4, 11, 14, 2);
    c.auto_silhouette_outline(1, 0);
    c.encode()
}
