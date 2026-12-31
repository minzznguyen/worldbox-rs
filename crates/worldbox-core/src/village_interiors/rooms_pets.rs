//! The Muddy Paw (`village::pets`): Kit's counter, a pen for each animal there is to take home, and the
//! yard where the ones that belong to somebody wait for them. (The animals themselves are the game's.)

use super::canvas::{shade, tile_hash, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::town_shops::shell;
use crate::village::pets::{COUNTER_TILES, PEN, PENS, PRICE_BOARD, STOCK, YARD};
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

const MOSS: Rgba = [63, 138, 99, 255];
const TOMATO: Rgba = [204, 74, 60, 255];
const STRAW: Rgba = [232, 200, 118, 255];
const TURF: Rgba = [124, 176, 92, 255];
const STONE: Rgba = [146, 140, 140, 255];

pub(super) const PET_SHOP_SPOTS: Spots = [
    (0.29, 0.62, "Reading the back of a bag of biscuits"),
    (0.50, 0.44, "Letting the cat decide"),
    (0.70, 0.30, "Having a staring match with the owl"),
    (0.29, 0.92, "Watching the yard, and getting nothing done"),
    (0.71, 0.76, "Keeping well back from the dragonling"),
];

/// A paw print, its middle at `(cx, cy)`.
fn paw(r: &mut HiResRoom, cx: isize, cy: isize, col: Rgba) {
    r.ellipse_px(cx as f32, (cy + 2) as f32, 4.0, 3.2, col);
    for (dx, dy) in [(-5, -2), (-2, -5), (2, -5), (5, -2)] {
        r.ellipse_px((cx + dx) as f32, (cy + dy) as f32, 1.7, 2.1, col);
    }
}

/// A gem, five pixels wide.
fn gem(r: &mut HiResRoom, x: isize, y: isize, k: isize) {
    for (row, (from, w)) in [(1, 3), (0, 5), (0, 5), (1, 3), (2, 1)].into_iter().enumerate() {
        r.rect_px(x + from * k, y + row as isize * k, w * k, k, [92, 214, 240, 255]);
    }
    r.rect_px(x + k, y + k, k, k, [220, 250, 255, 255]);
    r.rect_px(x + 3 * k, y + 2 * k, k, k, [44, 150, 190, 255]);
}

/// Rails along the back (`tall`) or the front of a run, from `x0` to `x1`, standing on `foot`.
fn rails(r: &mut HiResRoom, x0: isize, x1: isize, foot: isize, wood: Rgba) {
    for y in [foot - 15, foot - 8] {
        r.rect_px(x0, y, x1 - x0, 5, OUT);
        r.rect_px(x0 + 1, y + 1, x1 - x0 - 2, 3, wood);
        r.hline_px(x0 + 1, x1 - 2, y + 1, shade(wood, 26));
    }
    let n = ((x1 - x0) / 36).max(1);
    for k in 0..=n {
        let x = x0 + (x1 - x0 - 6) * k / n;
        r.rect_px(x, foot - 19, 6, 19, OUT);
        r.rect_px(x + 1, foot - 18, 4, 17, shade(wood, -8));
        r.vline_px(x + 1, foot - 18, foot - 3, shade(wood, 26));
    }
}

/// A fenced bit of floor, with nobody but animals let in.
fn run(r: &mut HiResRoom, (tx, ty, tw, th): (isize, isize, isize, isize), ground: Rgba, wood: Rgba) {
    r.mark_tiles(tx, ty, tw, th, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w, h) = (tx * 16, ty * 16, tw * 16, th * 16);
    r.lying(|r| {
        r.rect_px(x0 + 1, y0 + 2, w - 2, h - 3, shade(ground, -26));
        r.rect_px(x0 + 3, y0 + 4, w - 6, h - 7, ground);
        // Tufts, or straws
        for k in 0..(w * h / 150) as usize {
            let n = tile_hash(k * 3 + tx as usize, k + ty as usize * 7);
            let (x, y) = (x0 + 6 + (n % (w - 14) as usize) as isize, y0 + 8 + ((n >> 7) % (h - 18) as usize) as isize);
            let c = shade(ground, [22, -18, 34][k % 3]);
            r.rect_px(x, y, 3, 1, c);
            r.rect_px(x + 1, y - 1, 1, 1, c);
        }
    });
    rails(r, x0, x0 + w, y0 + 14, wood);
    for x in [x0, x0 + w - 5] {
        r.rect_px(x, y0 + 4, 5, h - 6, OUT);
        r.rect_px(x + 1, y0 + 5, 3, h - 8, wood);
        r.vline_px(x + 1, y0 + 5, y0 + h - 5, shade(wood, 26));
    }
}

/// A bowl of water or of something crunchy.
fn bowl(r: &mut HiResRoom, x: isize, y: isize, col: Rgba, what: Rgba) {
    r.ellipse_px(x as f32, (y + 1) as f32, 8.0, 4.5, OUT);
    r.ellipse_px(x as f32, y as f32, 7.0, 3.6, col);
    r.ellipse_px(x as f32, (y - 1) as f32, 5.2, 2.2, what);
}

/// One animal's pen, with its name and what it costs hung on the front.
fn pen(r: &mut HiResRoom, i: usize) {
    let ((tx, ty), (tw, th)) = (PENS[i], PEN);
    let ground = match i {
        0..=3 => STRAW,
        4..=8 => TURF,
        _ => STONE,
    };
    let wood = if i < 9 { OAK } else { WALNUT };
    run(r, (tx, ty, tw, th), ground, wood);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16, tw * 16);
    bowl(r, x0 + 20, y0 + 32, [70, 120, 190, 255], [150, 206, 232, 255]);
    match STOCK[i].name {
        "Barn Owl" => {
            // A branch to sit on
            r.rect_px(x0 + 70, y0 + 28, 8, 40, OUT);
            r.rect_px(x0 + 71, y0 + 28, 6, 39, WALNUT);
            r.rect_px(x0 + 44, y0 + 58, 60, 8, OUT);
            r.rect_px(x0 + 45, y0 + 59, 58, 5, OAK);
        }
        "Redwood Dragonling" => {
            // Its hoard, such as it is
            r.ellipse_px((x0 + 74) as f32, (y0 + 70) as f32, 42.0, 13.0, OUT);
            r.ellipse_px((x0 + 74) as f32, (y0 + 69) as f32, 40.0, 11.0, GOLD_DK);
            for k in 0..70usize {
                let n = tile_hash(k * 5, k + 3);
                let (dx, dy) = ((n % 74) as isize - 37, ((n >> 8) % 19) as isize - 9);
                if (dx * dx) as f32 / 1400.0 + (dy * dy) as f32 / 90.0 < 1.0 {
                    r.rect_px(x0 + 74 + dx, y0 + 68 + dy, 4, 2, if n % 9 == 0 { [92, 214, 240, 255] } else { GOLD });
                }
            }
        }
        "Skateboard Slug" => {
            // A ramp
            for k in 0..18isize {
                r.rect_px(x0 + 96 + k, y0 + 66 - k * 2 / 3, 1, 4 + k * 2 / 3, if k == 17 { OUT } else { [200, 160, 110, 255] });
            }
        }
        "Pygmy Goat" => {
            // A box, to be king of
            r.rect_px(x0 + 94, y0 + 30, 30, 22, OUT);
            r.rect_px(x0 + 95, y0 + 31, 28, 7, shade(OAK, 26));
            r.rect_px(x0 + 95, y0 + 39, 28, 12, OAK);
        }
        "Bear Cub" => {
            // Honey
            r.ellipse_px((x0 + 112) as f32, (y0 + 38) as f32, 11.0, 12.0, OUT);
            r.ellipse_px((x0 + 112) as f32, (y0 + 38) as f32, 9.6, 10.6, [214, 142, 62, 255]);
            r.rect_px(x0 + 104, y0 + 26, 17, 5, OUT);
            r.rect_px(x0 + 105, y0 + 27, 15, 3, GOLD);
        }
        _ => {}
    }
    // The front, which goes over whoever's in there
    let foot = y0 + th * 16 - 1;
    r.covering(ty + th - 1, |r| {
        r.tint_rect_px(x0 + 2, foot, w, 4, [16, 10, 8, 70]);
        rails(r, x0, x0 + w, foot, wood);
        let last = STOCK[i].name.rsplit(' ').next().unwrap_or("").to_uppercase();
        let price = STOCK[i].price.to_string();
        let (lw, pw) = (wide(&last, 2), wide(&price, 2));
        let sw = lw + pw + 34;
        let (sx, sy) = (x0 + (w - sw) / 2, foot - 19);
        r.rect_px(sx, sy, sw, 18, OUT);
        r.rect_px(sx + 1, sy + 1, sw - 2, 16, if i < 9 { CREAM } else { [250, 224, 150, 255] });
        r.rect_px(sx + 1, sy + 14, sw - 2, 3, if i < 9 { MOSS } else { TOMATO });
        words(r, sx + 6 + lw / 2, sy + 3, &last, 2, DARK);
        gem(r, sx + lw + 12, sy + 3, 2);
        words(r, sx + lw + 26 + pw / 2, sy + 3, &price, 2, [30, 96, 140, 255]);
    });
}

/// A long tank of fish that aren't for sale: Kit's fond of them.
fn fish_tank(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, seed: usize) {
    r.mark_tiles(tx, ty, tw, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y, w) = (tx * 16, ty * 16 - 14, tw * 16);
    r.tint_rect_px(x + 3, y + 45, w, 5, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 46, OUT);
    r.rect_px(x + 1, y + 32, w - 2, 13, WALNUT);
    r.rect_px(x + 1, y + 1, w - 2, 5, DARK);
    r.rect_px(x + 2, y + 6, w - 4, 25, [58, 142, 190, 255]);
    r.rect_px(x + 2, y + 6, w - 4, 4, [150, 216, 240, 255]);
    r.rect_px(x + 2, y + 27, w - 4, 4, STRAW);
    for k in 0..w / 16 {
        let n = tile_hash(k as usize * 11 + seed, seed);
        let (fx, fy) = (x + 6 + k * 15, y + 12 + (n % 12) as isize);
        if n % 3 == 0 {
            for d in 0..9 {
                r.rect_px(fx + (d / 2) % 2, y + 27 - d, 2, 1, [66, 150, 84, 255]);
            }
            continue;
        }
        let c = [[246, 142, 50, 255], [250, 220, 90, 255], [236, 100, 110, 255]][n % 3];
        r.rect_px(fx, fy, 6, 3, c);
        r.rect_px(fx + 1, fy - 1, 3, 5, c);
        r.rect_px(fx - 2, fy - 1, 2, 5, shade(c, -24));
        r.set_px(fx + 5, fy + 1, OUT);
    }
}

/// A round bed with a cushion in it.
fn basket(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (cx, cy) = ((tx * 16 + 16) as f32, (ty * 16 + 8) as f32);
    r.ellipse_px(cx, cy, 16.0, 8.0, OUT);
    r.ellipse_px(cx, cy - 0.5, 14.8, 7.0, OAK);
    r.ellipse_px(cx, cy - 1.0, 11.0, 4.6, shade(col, -28));
    r.ellipse_px(cx, cy - 0.5, 10.0, 3.8, col);
}

/// Where somebody's pet waits for them.
fn yard(r: &mut HiResRoom) {
    let (tx, ty, tw, th) = YARD;
    run(r, YARD, TURF, WHITE);
    if !r.render_pixels {
        return;
    }
    let (x0, y0, w) = (tx * 16, ty * 16, tw * 16);
    // Three kennels along the back
    for (k, col) in [TOMATO, BLUE, GOLD].into_iter().enumerate() {
        let (x, y) = (x0 + 24 + k as isize * 90, y0 + 6);
        r.tint_rect_px(x + 2, y + 41, 50, 5, [16, 10, 8, 70]);
        r.rect_px(x + 2, y + 14, 46, 29, OUT);
        r.rect_px(x + 3, y + 15, 44, 27, [226, 190, 134, 255]);
        for d in [22, 29, 36] {
            r.hline_px(x + 3, x + 46, y + d, [196, 156, 102, 255]);
        }
        for d in 0..16isize {
            r.rect_px(x + 24 - d * 27 / 15, y + d, d * 54 / 15 + 2, 1, if d == 0 || d == 15 { OUT } else { shade(col, 16 - d as i16 * 2) });
        }
        r.ellipse_px((x + 25) as f32, (y + 32) as f32, 9.0, 11.0, OUT);
        r.rect_px(x + 16, y + 32, 19, 11, OUT);
        r.ellipse_px((x + 25) as f32, (y + 32) as f32, 7.6, 9.6, [58, 40, 34, 255]);
        r.rect_px(x + 18, y + 32, 15, 10, [58, 40, 34, 255]);
    }
    r.lying(|r| {
        // A pond to paddle in, and what's been left lying about
        r.ellipse_px((x0 + 228) as f32, (y0 + 206) as f32, 44.0, 20.0, [96, 142, 74, 255]);
        r.ellipse_px((x0 + 228) as f32, (y0 + 206) as f32, 40.0, 17.0, [90, 168, 212, 255]);
        r.ellipse_px((x0 + 220) as f32, (y0 + 201) as f32, 22.0, 6.0, [146, 208, 236, 255]);
        r.ellipse_px((x0 + 78) as f32, (y0 + 150) as f32, 7.0, 7.0, OUT);
        r.ellipse_px((x0 + 78) as f32, (y0 + 150) as f32, 5.8, 5.8, TOMATO);
        r.rect_px(x0 + 72, y0 + 149, 12, 2, WHITE);
        for (x, y) in [(150, 120), (60, 220)] {
            r.rect_px(x0 + x, y0 + y, 14, 4, WHITE);
            for (dx, dy) in [(-2, -2), (-2, 2), (12, -2), (12, 2)] {
                r.rect_px(x0 + x + dx, y0 + y + dy, 4, 4, WHITE);
            }
        }
        bowl(r, x0 + 30, y0 + 90, TOMATO, [150, 96, 58, 255]);
        bowl(r, x0 + 52, y0 + 90, [70, 120, 190, 255], [150, 206, 232, 255]);
    });
    let foot = y0 + th * 16 - 1;
    r.covering(ty + th - 1, |r| {
        r.tint_rect_px(x0 + 2, foot, w, 4, [16, 10, 8, 70]);
        rails(r, x0, x0 + w, foot, WHITE);
        sign(r, x0 + w / 2, foot - 19, "THE YARD  BACK SOON", 2, MOSS, GOLD, CREAM);
    });
}

/// Kit's counter: the till, two jars of biscuits, and the board with the prices.
fn counter(r: &mut HiResRoom) {
    let (tx, ty, tw) = COUNTER_TILES;
    service_counter_h(r, tx, ty, tw, [226, 190, 134, 255], MOSS, GOLD);
    if !r.render_pixels {
        return;
    }
    let y0 = ty * 16;
    cash_register(r, tx + 1, ty);
    // Biscuits
    for (k, x) in [35 * 16 - 2, 35 * 16 + 17].into_iter().enumerate() {
        r.rect_px(x, y0 - 8, 14, 19, OUT);
        r.rect_px(x + 1, y0 - 7, 12, 17, [206, 230, 236, 255]);
        r.rect_px(x + 2, y0 - 2, 10, 11, [[196, 140, 78, 255], [150, 96, 58, 255]][k]);
        r.rect_px(x - 1, y0 - 11, 16, 4, OUT);
        r.rect_px(x, y0 - 10, 14, 2, TOMATO);
    }
    // The prices
    let (x, y, w, h) = PRICE_BOARD;
    r.tint_rect_px(x + 2, y + h, w - 2, 3, [16, 10, 8, 90]);
    for foot in [x + 5, x + w - 9] {
        r.rect_px(foot, y + h - 1, 4, 4, OUT);
    }
    r.rect_px(x, y, w, h, OUT);
    r.rect_px(x + 1, y + 1, w - 2, h - 2, OAK);
    r.rect_px(x + 3, y + 3, w - 6, h - 6, [40, 58, 50, 255]);
    words(r, x + w / 2 - 6, y + 6, "PETS", 2, CREAM);
    gem(r, x + w - 17, y + 7, 2);
    for k in 0..4isize {
        let ly = y + 20 + k * 4;
        r.rect_px(x + 7, ly, [18, 24, 14, 20][k as usize], 2, [190, 214, 200, 255]);
        r.rect_px(x + w - 14, ly, 7, 2, [92, 214, 240, 255]);
    }
}

pub(super) fn build_pet_shop(render: bool) -> HiResRoom {
    let pal = walls([250, 236, 200, 255], MOSS, OAK, [120, 86, 56, 255]);
    let mut r = shell(render, &pal, boards([206, 164, 112, 255]));
    r.fill_floor(23, 2, 34, 47, tiles([246, 238, 218, 255], [206, 224, 204, 255]));
    r.fill_floor(37, 14, 6, 35, carpet(MOSS, GOLD));
    if r.render_pixels {
        // Somebody's been in with muddy feet
        r.lying(|r| {
            for k in 0..15isize {
                paw(r, 640 + if k % 2 == 0 { -9 } else { 9 } + (k * 7 % 5) - 2, 760 - k * 35, [150, 108, 66, 255]);
            }
            for k in 0..6isize {
                paw(r, 560 - k * 26, 548 + if k % 2 == 0 { -7 } else { 7 }, [186, 150, 104, 255]);
            }
        });
    }
    for i in 0..PENS.len() {
        pen(&mut r, i);
    }
    yard(&mut r);

    sign(&mut r, 640, 4, "THE MUDDY PAW", 2, MOSS, GOLD, CREAM);
    shelf(&mut r, 32, 4, 16, OAK, Goods::Jars, 5);
    shelf(&mut r, 24, 4, 7, OAK, Goods::Tins, 3);
    shelf(&mut r, 49, 4, 7, OAK, Goods::Toys, 8);
    counter(&mut r);
    for x in [35, 45] {
        hanging_lamp(&mut r, x * 16, 18 * 16, TOMATO);
    }
    fish_tank(&mut r, 24, 13, 6, 4);
    fish_tank(&mut r, 50, 13, 6, 9);
    // Things to eat and things to chew, down both sides
    shelf(&mut r, 25, 20, 9, OAK, Goods::Tins, 7);
    shelf(&mut r, 46, 20, 9, OAK, Goods::Toys, 2);
    shelf(&mut r, 25, 27, 9, OAK, Goods::Boxes, 12);
    shelf(&mut r, 46, 27, 9, OAK, Goods::Cloth, 6);
    sacks(&mut r, 25, 34, 4, [196, 140, 78, 255]);
    basket(&mut r, 46, 34, TOMATO);
    basket(&mut r, 49, 34, BLUE);
    basket(&mut r, 52, 34, GOLD);
    // Bath time, whether they like it or not, and somewhere to sit while it happens
    bathtub(&mut r, 25, 41);
    shelf(&mut r, 29, 41, 4, OAK, Goods::Bottles, 4);
    sofa_h(&mut r, 47, 41, 7, MOSS, shade(MOSS, 26), shade(MOSS, -34), DARK);
    potted_plant(&mut r, 24, 46, true);
    potted_plant(&mut r, 54, 46, true);
    r
}
