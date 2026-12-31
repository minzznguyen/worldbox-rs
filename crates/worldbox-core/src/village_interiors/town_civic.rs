//! The places everybody in town uses: the Library & Studio, the Victorian Inn, the Town Hall, the
//! Elementary School, the Community Church, the Water Tower, the Town Park and the Baseball Field.

use super::canvas::{shade, tile_hash, FloorStyle, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::rooms_camp::{drawing, fern, flower, foxglove, frog, paint_pots, piano, squirrel};
use super::rooms_casino::{chandelier, drapes, glow, neon};
use super::rooms_coast::{chart_table, gear, spiral_stair};
use super::rooms_ruins::stroke;
use super::town_shops::shell;
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

const OXBLOOD: Rgba = [122, 38, 44, 255];
const LIME: Rgba = [226, 222, 212, 255];

// ---------------------------------------------------------------------------
// Library & Studio
// ---------------------------------------------------------------------------

pub(super) const LIBRARY_SPOTS: Spots = [
    (0.14, 0.36, "Getting lost in the stacks"),
    (0.50, 0.44, "Whispering at the front desk"),
    (0.84, 0.40, "Painting a redwood, again"),
    (0.40, 0.84, "Studying a map of the coast"),
    (0.84, 0.82, "Listening to a story in the reading nook"),
];

/// The librarian's round desk, with a gap at the bottom to get in by.
fn round_desk(r: &mut HiResRoom, cx: isize, cy: isize) {
    r.mark_tiles(cx / 16 - 6, cy / 16 - 3, 12, 6, CellState::Occupied);
    r.seat("librarian's chair", cx, cy - 8);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (cx as f32, cy as f32);
    r.ellipse_px(x + 4.0, y + 10.0, 98.0, 54.0, [40, 26, 24, 255]);
    for (dy, rx, ry, c) in [(6.0f32, 96.0f32, 52.0f32, OUT), (5.0, 94.0, 50.0, shade(WALNUT, -20)), (-4.0, 96.0, 52.0, OUT), (-4.0, 94.0, 50.0, OAK), (-6.0, 90.0, 46.0, shade(OAK, 14)), (-2.0, 66.0, 30.0, OUT), (-1.0, 64.0, 28.0, [58, 88, 128, 255])] {
        r.ellipse_px(x, y + dy, rx, ry, c);
    }
    chair(r, cx - 7, cy - 14, RED, false);
    // Returns, a stamp, a lamp and a bell
    for (dx, dy, n) in [(-78isize, -4isize, 4isize), (68, -8, 5), (-20, 38, 3)] {
        for k in 0..n {
            let c = [RED, BLUE, GOLD, GREEN, PINK][((k + dx).rem_euclid(5)) as usize];
            r.rect_px(cx + dx - 8, cy + dy - k * 4 - 1, 17, 5, OUT);
            r.rect_px(cx + dx - 7, cy + dy - k * 4, 15, 3, c);
            r.rect_px(cx + dx + 6, cy + dy - k * 4, 2, 3, WHITE);
        }
    }
    r.rect_px(cx + 34, cy + 32, 12, 8, DARK);
    r.rect_px(cx + 36, cy + 28, 8, 5, RED);
    r.ellipse_px(x - 46.0, y + 32.0, 6.0, 4.0, OUT);
    r.ellipse_px(x - 46.0, y + 31.0, 4.8, 3.0, GOLD);
    words(r, cx, cy + 45, "ASK", 2, [255, 230, 160, 255]);
}

pub(super) fn build_library_studio(render: bool) -> HiResRoom {
    let gilt = [222, 180, 88, 255];
    let pal = walls([226, 214, 190, 255], [98, 62, 40, 255], gilt, [46, 84, 130, 255]);
    let wood = boards([154, 108, 68, 255]);
    let mut r = shell(render, &pal, wood);
    let studio = deck([206, 176, 138, 255]);
    let play = carpet([84, 156, 130, 255], [250, 214, 110, 255]);
    r.fill_floor(57, 2, 22, 22, studio);
    r.fill_floor(57, 26, 22, 23, play);
    r.draw_v_partition(56, 2, 49, &pal);
    r.draw_h_partition(57, 79, 24, &pal);
    r.carve_v_doorway(56, 12, 7, studio, &pal);
    r.carve_v_doorway(56, 34, 7, play, &pal);
    for (x, w) in [(28, 6), (36, 8), (46, 6), (59, 8), (69, 8)] {
        window(&mut r, x, 0, w, pal.wainscot_mid);
    }

    // The stacks, rank on rank, with ladders
    sign(&mut r, 210, 4, "SILENCE", 2, OXBLOOD, gilt, CREAM);
    for (k, y) in [3isize, 9, 15, 21, 27, 33, 39, 45].into_iter().enumerate() {
        shelf(&mut r, 2, y, 10, WALNUT, Goods::Books, k * 2 + 1);
        shelf(&mut r, 14, y, 10, WALNUT, Goods::Books, k * 2 + 2);
    }
    if render {
        for (x, y) in [(5isize, 14isize), (20, 32)] {
            for dx in [0, 13] {
                r.rect_px(x * 16 + dx, y * 16 - 10, 4, 58, OUT);
                r.rect_px(x * 16 + dx + 1, y * 16 - 10, 2, 57, [206, 154, 92, 255]);
            }
            for k in 0..6 {
                r.rect_px(x * 16 + 3, y * 16 - 4 + k * 9, 12, 3, [206, 154, 92, 255]);
            }
        }
    }

    // The round desk under the dome's light
    if render {
        round_rug(&mut r, 640, 232, 190.0, 124.0, &[gilt, [46, 74, 116, 255], [46, 74, 116, 255], [46, 74, 116, 255], [58, 88, 128, 255], [58, 88, 128, 255]]);
        r.lying(|r| {
            r.ellipse_px(640.0, 232.0, 178.0, 114.0, [46, 74, 116, 255]);
            for k in 0..24 {
                let a = k as f32 / 24.0 * std::f32::consts::TAU;
                r.ellipse_px(640.0 + a.cos() * 156.0, 232.0 + a.sin() * 98.0, 4.0, 3.0, gilt);
            }
        });
        glow(&mut r, 640, 210, 180, 116, [255, 246, 214, 255], 0.4);
    }
    round_desk(&mut r, 640, 224);
    for (x, y) in [(29, 8), (49, 8), (29, 21), (49, 21)] {
        column(&mut r, x, y, LIME, gilt);
    }
    globe(&mut r, 27, 11);
    globe(&mut r, 52, 11);
    // Reading tables with green lamps
    for (x, y) in [(27, 25), (43, 25)] {
        table(&mut r, x, y, 10, WALNUT, OXBLOOD, Laid::Papers);
        if render {
            for dx in [40isize, 116] {
                let (lx, ly) = (x * 16 + dx, y * 16 + 18);
                glow(&mut r, lx, ly + 10, 40, 22, SUN, 0.4);
                r.rect_px(lx - 8, ly - 4, 16, 6, OUT);
                r.rect_px(lx - 7, ly - 3, 14, 4, [40, 128, 88, 255]);
                r.rect_px(lx - 1, ly + 2, 2, 6, gilt);
                r.rect_px(lx - 4, ly + 7, 8, 2, gilt);
            }
        }
    }
    // Maps, and the stair to the gallery nobody's allowed up
    chart_table(&mut r, 27, 35);
    spiral_stair(&mut r, 820.0, 610.0, 46.0);
    sign(&mut r, 820, 672, "STAFF", 1, OXBLOOD, gilt, CREAM);
    shelf(&mut r, 26, 45, 9, WALNUT, Goods::Files, 3);
    grandfather_clock(&mut r, 53, 44);
    armchair(&mut r, 28, 41, OXBLOOD, shade(OXBLOOD, 30), shade(OXBLOOD, -34));
    armchair(&mut r, 34, 41, OXBLOOD, shade(OXBLOOD, 30), shade(OXBLOOD, -34));
    palm(&mut r, 25, 43);
    palm(&mut r, 46, 44);

    // The studio, with paint where paint goes and where it doesn't
    if render {
        for k in 0..70usize {
            let h = tile_hash(k, 401);
            let c = [RED, GOLD, BLUE, GREEN, PINK, [240, 130, 50, 255]][h % 6];
            let (x, y) = (57 * 16 + 6 + (h >> 3) as isize % 338, 90 + (h >> 11) as isize % 280);
            r.ellipse_px(x as f32, y as f32, 1.0 + (h % 4) as f32, 1.0 + (h % 3) as f32 * 0.7, c);
        }
    }
    for (k, (x, y)) in [(59isize, 6isize), (66, 5), (73, 6), (62, 13), (71, 13)].into_iter().enumerate() {
        r.mark_tiles(x, y, 3, 2, CellState::Occupied);
        if render {
            let (px, py) = (x * 16, y * 16);
            for (a, b) in [(8.0f32, 0.0f32), (40.0, 48.0), (24.0, 24.0)] {
                stroke(&mut r, &[(px as f32 + 24.0, py as f32 - 26.0), (px as f32 + (a + b) / 2.0, py as f32 + 30.0)], 1.8, 1.8, WALNUT);
            }
            picture(&mut r, px, py - 22, 48, 38, OAK, [Art::Redwoods, Art::Blots(3), Art::Sea, Art::Hills, Art::Person(BLUE)][k]);
            r.rect_px(px - 2, py + 16, 52, 5, OUT);
            r.rect_px(px - 1, py + 17, 50, 3, OAK);
            paint_pots(&mut r, px + 4, py + 26, 3);
        }
    }
    shelf(&mut r, 58, 21, 9, OAK, Goods::Paint, 4);
    statue(&mut r, 70, 19, [214, 140, 104, 255], "WET CLAY");
    shelf(&mut r, 74, 21, 4, OAK, Goods::Vases, 5);

    // The children's corner: a tent, cushions, a rainbow and a bear
    if render {
        for (k, c) in [RED, [240, 140, 50, 255], GOLD, GREEN, BLUE, [140, 90, 180, 255]].into_iter().enumerate() {
            let rad = 82.0 - k as f32 * 8.0;
            r.ellipse_px(1090.0, 660.0, rad, rad * 0.66, c);
        }
        r.ellipse_px(1090.0, 660.0, 34.0, 22.0, [84, 156, 130, 255]);
        for (k, (dx, dy)) in [(-64isize, 8isize), (-30, 34), (8, 44), (46, 32), (70, 6)].into_iter().enumerate() {
            let c = [PINK, GOLD, BLUE, RED, [150, 110, 200, 255]][k];
            r.ellipse_px((1090 + dx) as f32, (664 + dy) as f32, 13.0, 9.0, OUT);
            r.ellipse_px((1090 + dx) as f32, (663 + dy) as f32, 11.6, 7.6, c);
            r.ellipse_px((1087 + dx) as f32, (660 + dy) as f32, 5.0, 3.0, shade(c, 34));
        }
    }
    r.mark_tiles(71, 28, 7, 5, CellState::Occupied);
    if render {
        let (cx, top, foot) = (74 * 16 + 8, 26 * 16 + 4, 33 * 16);
        for dy in 0..foot - top {
            let half = 4 + dy * 56 / (foot - top);
            for dx in -half..=half {
                let stripe = (dx + half) * 9 / (half * 2 + 1) % 2 == 0;
                r.set_px(cx + dx, top + dy, if stripe { WHITE } else { [226, 96, 86, 255] });
            }
            r.rect_px(cx - half - 2, top + dy, 2, 1, OUT);
            r.rect_px(cx + half + 1, top + dy, 2, 1, OUT);
            if dy > 40 {
                let gap = (dy - 40) * 22 / (foot - top - 40);
                r.hline_px(cx - gap, cx + gap, top + dy, [70, 40, 56, 255]);
            }
        }
        r.rect_px(cx - 1, top - 12, 3, 14, WALNUT);
        for k in 0..8 {
            r.hline_px(cx + 2, cx + 14 - k, top - 12 + k, GOLD);
        }
        glow(&mut r, cx, foot - 8, 24, 20, SUN, 0.6);
    }
    for (k, x) in [58isize, 63].into_iter().enumerate() {
        shelf(&mut r, x, 27, 4, [120, 190, 210, 255], Goods::Books, 20 + k);
    }
    shelf(&mut r, 58, 33, 4, [250, 214, 110, 255], Goods::Toys, 7);
    toy_corner(&mut r, 73, 44);
    for (k, x) in [59isize, 62, 65, 68].into_iter().enumerate() {
        drawing(&mut r, x * 16, 387, k);
    }
    r
}

// ---------------------------------------------------------------------------
// Victorian Inn
// ---------------------------------------------------------------------------

pub(super) const INN_SPOTS: Spots = [
    (0.14, 0.42, "Bouncing on the bed in the Rose Room"),
    (0.86, 0.42, "Looking for the ghost in the Blue Room"),
    (0.47, 0.54, "Ringing the bell at the front desk"),
    (0.14, 0.72, "Asking what the soup is"),
    (0.84, 0.86, "Playing the parlor piano, badly"),
];

/// Striped wallpaper with sprigs on it, over the plain plaster of a stretch of wall.
fn wallpaper(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, a: Rgba, sprig: Rgba) {
    if !r.render_pixels {
        return;
    }
    let y = ty * 16 + 5;
    for x in 0..tw * 16 {
        r.vline_px(tx * 16 + x, y, y + 11, if x % 12 < 6 { a } else { shade(a, -12) });
        if x % 12 == 3 {
            let dy = (x / 12) % 2 * 5;
            r.rect_px(tx * 16 + x - 1, y + 2 + dy, 3, 3, sprig);
        }
    }
}

/// A claw-foot bath full of bubbles, five tiles by two.
fn clawfoot(r: &mut HiResRoom, tx: isize, ty: isize) {
    r.mark_tiles(tx, ty, 5, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16, ty * 16 - 2);
    r.tint_rect_px(x + 6, y + 31, 72, 6, [14, 10, 10, 80]);
    for fx in [x + 10, x + 62] {
        r.ellipse_px((fx + 3) as f32, (y + 31) as f32, 5.0, 4.0, OUT);
        r.ellipse_px((fx + 3) as f32, (y + 31) as f32, 3.6, 2.6, GOLD);
    }
    r.round_rect_px(x, y + 2, 80, 28, 12, OUT);
    r.round_rect_px(x + 2, y + 4, 76, 24, 11, WHITE);
    r.round_rect_px(x + 6, y + 5, 68, 12, 6, [150, 206, 226, 255]);
    for k in 0..26usize {
        let h = tile_hash(k, 53);
        r.ellipse_px((x + 12 + (h % 56) as isize) as f32, (y + 6 + ((h >> 6) % 8) as isize) as f32, 3.6, 3.0, if h % 3 == 0 { [224, 240, 250, 255] } else { WHITE });
    }
    r.rect_px(x + 70, y - 8, 3, 13, GOLD);
    r.rect_px(x + 64, y - 8, 8, 3, GOLD);
}

pub(super) fn build_victorian_inn(render: bool) -> HiResRoom {
    let gilt = [226, 184, 98, 255];
    let pal = walls([212, 190, 204, 255], [106, 58, 48, 255], gilt, [112, 46, 78, 255]);
    let oak = boards([150, 98, 62, 255]);
    let mut r = shell(render, &pal, oak);
    let rose = carpet([190, 108, 128, 255], [250, 214, 200, 255]);
    let blue = carpet([78, 100, 148, 255], [214, 222, 240, 255]);
    let dining = tiles([232, 222, 204, 255], [146, 62, 66, 255]);
    let parlor = carpet([64, 96, 78, 255], gilt);
    r.fill_floor(1, 2, 24, 22, rose);
    r.fill_floor(55, 2, 24, 22, blue);
    r.fill_floor(1, 26, 24, 23, dining);
    r.fill_floor(55, 26, 24, 23, parlor);
    r.draw_h_partition(1, 26, 24, &pal);
    r.draw_h_partition(54, 79, 24, &pal);
    r.draw_v_partition(25, 2, 49, &pal);
    r.draw_v_partition(54, 2, 49, &pal);
    for (x, y) in [(25, 16), (54, 16), (25, 35), (54, 35)] {
        r.carve_v_doorway(x, y, 6, oak, &pal);
    }
    wallpaper(&mut r, 1, 0, 24, [232, 176, 186, 255], [168, 60, 84, 255]);
    wallpaper(&mut r, 55, 0, 24, [150, 178, 214, 255], [54, 78, 138, 255]);
    wallpaper(&mut r, 1, 24, 24, [226, 204, 160, 255], [150, 60, 58, 255]);
    wallpaper(&mut r, 55, 24, 24, [150, 184, 158, 255], gilt);
    wallpaper(&mut r, 26, 0, 28, [212, 190, 204, 255], [134, 72, 104, 255]);

    // The hall: the great stair, the desk with its keys, and the lobby
    staircase(&mut r, 34, 2, 12, 14, [176, 116, 70, 255], [128, 42, 68, 255]);
    chandelier(&mut r, 39, 5);
    r.mark_tiles(27, 2, 6, 2, CellState::Occupied);
    if render {
        // A key on a hook for each room, and a letter in some of the holes
        r.rect_px(27 * 16 + 4, 4, 88, 52, OUT);
        r.rect_px(27 * 16 + 5, 5, 86, 50, WALNUT);
        for k in 0..12isize {
            let (x, y) = (27 * 16 + 9 + (k % 4) * 20, 9 + (k / 4) * 15);
            r.rect_px(x, y, 17, 12, shade(WALNUT, -40));
            if k % 5 != 2 {
                r.ellipse_px((x + 5) as f32, (y + 4) as f32, 2.4, 2.4, gilt);
                r.rect_px(x + 5, y + 5, 1, 6, gilt);
            }
            if k % 3 == 0 {
                r.rect_px(x + 9, y + 5, 7, 6, WHITE);
            }
        }
    }
    r.mark_tiles(26, 4, 8, 5, CellState::Ground);
    service_counter_h(&mut r, 26, 9, 7, [168, 104, 62, 255], [96, 50, 40, 255], gilt);
    if render {
        r.rect_px(27 * 16, 9 * 16 + 1, 30, 12, OXBLOOD);
        r.rect_px(27 * 16 + 2, 9 * 16 + 2, 12, 9, WHITE);
        r.rect_px(27 * 16 + 15, 9 * 16 + 2, 12, 9, CREAM);
        r.ellipse_px(31.0 * 16.0, 9.0 * 16.0 + 5.0, 6.0, 5.0, OUT);
        r.ellipse_px(31.0 * 16.0, 9.0 * 16.0 + 4.0, 4.8, 3.8, gilt);
    }
    sign(&mut r, 30 * 16 - 6, 11 * 16 + 2, "RING BELL", 1, OXBLOOD, gilt, CREAM);
    grandfather_clock(&mut r, 48, 4);
    sofa_h(&mut r, 48, 9, 5, [128, 42, 68, 255], [168, 74, 98, 255], [84, 24, 44, 255], gilt);
    for (x, art) in [(47isize, Art::Person(OXBLOOD)), (50, Art::Person(BLUE))] {
        picture(&mut r, x * 16 + 4, 1, 30, 34, GOLD, art);
    }
    ornate_rug(&mut r, 30, 20, 20, 13, [112, 40, 70, 255], gilt, [150, 72, 100, 255], CREAM);
    sofa_h(&mut r, 32, 22, 5, [70, 104, 86, 255], [100, 140, 118, 255], [42, 68, 54, 255], gilt);
    sofa_h(&mut r, 43, 22, 5, [70, 104, 86, 255], [100, 140, 118, 255], [42, 68, 54, 255], gilt);
    round_table(&mut r, 37, 25, WALNUT, [128, 42, 68, 255], Laid::Coffee);
    runner_carpet(&mut r, 38, 34, 4, 12, [112, 40, 70, 255], gilt);
    chandelier(&mut r, 39, 36);
    for (x, y) in [(27, 45), (52, 45), (33, 17), (46, 17)] {
        palm(&mut r, x, y);
    }
    if render {
        // Somebody's luggage, on its way up or down
        for (k, (x, w, h, c)) in [(28isize, 40isize, 24isize, [150, 90, 52, 255]), (31, 30, 18, OXBLOOD), (29, 26, 14, [70, 96, 130, 255])].into_iter().enumerate() {
            let y = 39 * 16 + [10, 16, -4][k];
            r.rect_px(x * 16, y, w, h, OUT);
            r.rect_px(x * 16 + 1, y + 1, w - 2, h - 2, c);
            r.rect_px(x * 16 + 6, y + 1, 3, h - 2, gilt);
            r.rect_px(x * 16 + w - 9, y + 1, 3, h - 2, gilt);
            r.rect_px(x * 16 + w / 2 - 5, y - 3, 10, 3, OUT);
        }
    }
    r.mark_tiles(28, 39, 5, 2, CellState::Occupied);
    // Coats and umbrellas
    if render {
        for (k, c) in [BLUE, OXBLOOD, [176, 130, 70, 255], GREEN].into_iter().enumerate() {
            let x = 47 * 16 + k as isize * 18;
            r.rect_px(x, 38 * 16, 14, 26, OUT);
            r.rect_px(x + 1, 38 * 16 + 1, 12, 24, c);
            r.vline_px(x + 7, 38 * 16 + 3, 39 * 16 + 8, shade(c, -34));
        }
        r.rect_px(47 * 16 - 4, 38 * 16 - 4, 78, 4, WALNUT);
    }
    r.mark_tiles(47, 38, 5, 2, CellState::Occupied);

    // The Rose Room
    sign(&mut r, 330, 4, "ROSE", 2, [168, 60, 84, 255], gilt, WHITE);
    window(&mut r, 3, 0, 6, WHITE);
    window(&mut r, 11, 0, 6, WHITE);
    bed(&mut r, 4, 5, WALNUT, Quilt::Hearts([232, 150, 168, 255]), Some([198, 78, 108, 255]));
    nightstand(&mut r, 2, 5);
    nightstand(&mut r, 10, 5);
    wardrobe(&mut r, 14, 3);
    clawfoot(&mut r, 18, 5);
    round_rug(&mut r, 330, 150, 50.0, 26.0, &[WHITE, [232, 150, 168, 255], WHITE, [198, 78, 108, 255]]);
    super::rooms_casino::dressing_table(&mut r, 2, 17);
    armchair(&mut r, 10, 14, [198, 78, 108, 255], [232, 130, 154, 255], [138, 42, 70, 255]);
    round_table(&mut r, 9, 19, WHITE, [198, 78, 108, 255], Laid::Coffee);
    palm(&mut r, 23, 21);

    // The Blue Room, which is haunted
    sign(&mut r, 56 * 16 + 40, 4, "BLUE", 2, [54, 78, 138, 255], gilt, WHITE);
    window(&mut r, 63, 0, 6, WHITE);
    window(&mut r, 71, 0, 6, WHITE);
    bed(&mut r, 66, 5, [84, 60, 50, 255], Quilt::Stripes([92, 122, 182, 255], WHITE), Some([58, 78, 138, 255]));
    nightstand(&mut r, 64, 5);
    nightstand(&mut r, 72, 5);
    wardrobe(&mut r, 75, 4);
    clawfoot(&mut r, 57, 5);
    ornate_rug(&mut r, 64, 13, 11, 6, [54, 78, 138, 255], WHITE, [110, 140, 196, 255], WHITE);
    desk(&mut r, 57, 19, 7, WALNUT, [54, 78, 138, 255], Desk::Lamp);
    armchair(&mut r, 75, 14, [54, 78, 138, 255], [96, 124, 184, 255], [32, 48, 92, 255]);
    shelf(&mut r, 70, 21, 8, WALNUT, Goods::Books, 3);
    if render {
        // Nobody at all, by the wardrobe
        for (dy, half) in (0..30).map(|d: isize| (d, if d < 10 { 5 + d / 3 } else { 9 })) {
            r.tint_rect_px(74 * 16 - half, 8 * 16 + dy, half * 2, 1, [236, 246, 255, 120]);
        }
        r.rect_px(74 * 16 - 4, 8 * 16 + 8, 2, 3, [40, 50, 80, 255]);
        r.rect_px(74 * 16 + 2, 8 * 16 + 8, 2, 3, [40, 50, 80, 255]);
    }

    // The dining room
    fireplace_hearth(&mut r, 10, 24, 6);
    sign(&mut r, 5 * 16, 389, "DINING ROOM", 1, OXBLOOD, gilt, CREAM);
    for (x, y) in [(3, 30), (13, 30), (3, 36), (13, 36)] {
        table(&mut r, x, y, 8, WHITE, OXBLOOD, Laid::Dinner);
    }
    super::rooms_casino::buffet_line(&mut r, 3, 44, 12, 2);
    shelf(&mut r, 17, 44, 7, WALNUT, Goods::Bottles, 4);
    chandelier(&mut r, 12, 40);

    // The parlor
    fireplace_hearth(&mut r, 64, 24, 7);
    picture(&mut r, 57 * 16, 386, 54, 26, GOLD, Art::Hills);
    picture(&mut r, 73 * 16, 386, 54, 26, GOLD, Art::Sea);
    ornate_rug(&mut r, 60, 29, 15, 11, OXBLOOD, gilt, [96, 60, 54, 255], CREAM);
    sofa_h(&mut r, 63, 37, 9, OXBLOOD, shade(OXBLOOD, 32), shade(OXBLOOD, -34), gilt);
    armchair(&mut r, 60, 31, [150, 110, 60, 255], [190, 148, 92, 255], [104, 72, 38, 255]);
    armchair(&mut r, 73, 31, [150, 110, 60, 255], [190, 148, 92, 255], [104, 72, 38, 255]);
    piano(&mut r, 57, 44);
    gramophone(&mut r, 63, 45);
    shelf(&mut r, 67, 45, 11, WALNUT, Goods::Books, 8);
    grandfather_clock(&mut r, 77, 28);
    r
}

// ---------------------------------------------------------------------------
// Town Hall
// ---------------------------------------------------------------------------

pub(super) const TOWN_HALL_SPOTS: Spots = [
    (0.12, 0.36, "Looking up who really owns the quarry"),
    (0.50, 0.30, "Addressing the council at length"),
    (0.88, 0.38, "Sitting in the mayor's chair"),
    (0.12, 0.80, "Waiting for number 74 to be called"),
    (0.88, 0.80, "Registering a very small boat"),
];

/// The council's curved bench, raised, with a nameplate and a chair for each of them.
fn dais(r: &mut HiResRoom, tx: isize, ty: isize, tw: isize, plates: &[&str]) {
    r.mark_tiles(tx, ty, tw, 4, CellState::Occupied);
    let (x, y, w) = (tx * 16, ty * 16, tw * 16);
    let mid = (x + w / 2) as f32;
    let bow = |px: isize| (14.0 * (1.0 - ((px as f32 - mid) / (w as f32 / 2.0)).powi(2))) as isize;
    let n = plates.len() as isize;
    for i in 0..n {
        let cx = x + w * (2 * i + 1) / (2 * n);
        r.seat("council chair", cx, y - 13 + bow(cx));
    }
    if !r.render_pixels {
        return;
    }
    for i in 0..n {
        let cx = x + w * (2 * i + 1) / (2 * n);
        let cy = y - 22 + bow(cx);
        let high = if i == n / 2 { 12 } else { 0 };
        r.round_rect_px(cx - 12, cy - high, 24, 34 + high, 5, OUT);
        r.round_rect_px(cx - 10, cy + 2 - high, 20, 30 + high, 4, OXBLOOD);
        r.rect_px(cx - 7, cy + 5 - high, 14, 4, shade(OXBLOOD, 30));
        r.rect_px(cx - 2, cy + 12, 4, 3, GOLD);
    }
    for px in x..x + w {
        let t = y + 6 + bow(px);
        r.vline_px(px, t, t + 44, OUT);
        r.vline_px(px, t + 2, t + 12, [176, 118, 70, 255]);
        r.set_px(px, t + 2, [218, 166, 108, 255]);
        r.vline_px(px, t + 13, t + 15, GOLD);
        r.vline_px(px, t + 16, t + 41, if (px - x) % 26 < 2 { [70, 42, 28, 255] } else { [118, 74, 44, 255] });
        r.vline_px(px, t + 42, t + 43, [70, 42, 28, 255]);
    }
    for i in 0..n {
        let cx = x + w * (2 * i + 1) / (2 * n);
        let t = y + 6 + bow(cx);
        let pw = wide(plates[i as usize], 1) + 8;
        r.rect_px(cx - pw / 2 - 1, t + 22, pw + 2, 11, OUT);
        r.rect_px(cx - pw / 2, t + 23, pw, 9, GOLD);
        words(r, cx, t + 25, plates[i as usize], 1, [70, 42, 28, 255]);
        // A microphone and some papers
        r.rect_px(cx + 9, t - 4, 1, 9, DARK);
        r.rect_px(cx + 8, t - 6, 3, 3, DARK);
        r.rect_px(cx - 12, t + 4, 10, 6, WHITE);
    }
}

pub(super) fn build_town_hall(render: bool) -> HiResRoom {
    let gold = [224, 180, 80, 255];
    let green = [44, 92, 66, 255];
    let pal = walls([232, 228, 216, 255], [88, 58, 42, 255], gold, [40, 62, 104, 255]);
    let stone = tiles([236, 232, 224, 255], [206, 200, 190, 255]);
    let mut r = shell(render, &pal, stone);
    let blue = carpet([44, 64, 104, 255], gold);
    let wood = boards([140, 94, 60, 255]);
    r.fill_floor(20, 2, 40, 25, blue); // the chamber
    r.fill_floor(1, 2, 18, 25, wood);
    r.fill_floor(61, 2, 18, 25, wood);
    r.draw_v_partition(19, 2, 49, &pal);
    r.draw_v_partition(60, 2, 49, &pal);
    r.draw_h_partition(1, 79, 27, &pal);
    r.draw_v_partition(19, 27, 29, &pal);
    r.draw_v_partition(60, 27, 29, &pal);
    r.carve_h_doorway(35, 27, 10, stone, &pal);
    r.carve_v_doorway(19, 18, 6, wood, &pal);
    r.carve_v_doorway(60, 18, 6, wood, &pal);
    r.carve_v_doorway(19, 36, 7, stone, &pal);
    r.carve_v_doorway(60, 36, 7, stone, &pal);

    // The council chamber
    drapes(&mut r, 21, 2, 9, 60, [38, 60, 108, 255]);
    drapes(&mut r, 50, 2, 9, 60, [38, 60, 108, 255]);
    r.mark_tiles(21, 2, 9, 2, CellState::Occupied);
    r.mark_tiles(50, 2, 9, 2, CellState::Occupied);
    if render {
        // The town's seal: a redwood on gold
        r.ellipse_px(640.0, 28.0, 30.0, 30.0, OUT);
        r.ellipse_px(640.0, 28.0, 28.0, 28.0, gold);
        r.ellipse_px(640.0, 28.0, 23.0, 23.0, green);
        for k in 0..32isize {
            let half = (k % 11) / 2 + k / 8 + 1;
            r.hline_px(640 - half, 640 + half, 10 + k, [96, 176, 104, 255]);
        }
        r.rect_px(637, 41, 6, 8, [150, 92, 56, 255]);
    }
    flag(&mut r, 35, 4, [178, 44, 48, 255], WHITE);
    flag(&mut r, 43, 4, green, gold);
    dais(&mut r, 24, 7, 32, &["ROADS", "TREES", "MAYOR", "MONEY", "NOISE"]);
    // The lectern, and the public benches
    r.mark_tiles(39, 14, 3, 1, CellState::Occupied);
    if render {
        r.rect_px(39 * 16, 13 * 16 + 4, 48, 28, OUT);
        r.rect_px(39 * 16 + 2, 13 * 16 + 6, 44, 9, [176, 118, 70, 255]);
        r.rect_px(39 * 16 + 4, 14 * 16, 40, 14, [118, 74, 44, 255]);
        r.rect_px(39 * 16 + 14, 13 * 16 + 7, 18, 6, WHITE);
        r.ellipse_px(39.0 * 16.0 + 24.0, 14.0 * 16.0 + 7.0, 5.0, 5.0, gold);
    }
    for y in [18, 21, 24] {
        pew(&mut r, 22, y, 13);
        pew(&mut r, 45, y, 13);
    }
    runner_carpet(&mut r, 38, 16, 4, 11, OXBLOOD, gold);

    // The rotunda
    if render {
        round_rug(&mut r, 640, 584, 150.0, 82.0, &[gold, [40, 62, 104, 255]]);
        for (rx, ry, c) in [(140.0, 74.0, [40, 62, 104, 255]), (112.0, 58.0, gold), (108.0, 55.0, [232, 226, 210, 255]), (70.0, 36.0, gold), (67.0, 34.0, green)] {
            r.ellipse_px(640.0, 584.0, rx, ry, c);
        }
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            let long = if k % 2 == 0 { 1.0 } else { 0.86 };
            stroke(&mut r, &[(640.0 + a.cos() * 72.0, 584.0 + a.sin() * 37.0), (640.0 + a.cos() * 104.0 * long, 584.0 + a.sin() * 53.0 * long)], 4.0, 0.6, if k % 2 == 0 { [40, 62, 104, 255] } else { gold });
        }
        words(&mut r, 640, 572, "NORCAL", 3, [255, 236, 170, 255]);
        words(&mut r, 640, 592, "EST 1889", 2, [255, 236, 170, 255]);
    }
    for (x, y) in [(23, 33), (55, 33), (23, 45), (55, 45)] {
        column(&mut r, x, y, [240, 236, 228, 255], gold);
    }
    chandelier(&mut r, 39, 31);
    park_bench(&mut r, 27, 44, 6);
    park_bench(&mut r, 47, 44, 6);
    palm(&mut r, 21, 30);
    palm(&mut r, 58, 30);
    statue(&mut r, 28, 32, [196, 156, 96, 255], "FOUNDER");
    statue(&mut r, 49, 32, [196, 156, 96, 255], "HIS MULE");

    // Records
    sign(&mut r, 160, 4, "RECORDS", 2, green, gold, CREAM);
    for (k, y) in [3isize, 9, 15].into_iter().enumerate() {
        shelf(&mut r, 2, y, 7, [120, 128, 126, 255], Goods::Files, k * 3 + 1);
        shelf(&mut r, 11, y, 7, [120, 128, 126, 255], Goods::Files, k * 3 + 2);
    }
    desk(&mut r, 3, 21, 8, OAK, green, Desk::Typewriter);
    // The mayor's office
    sign(&mut r, 70 * 16, 4, "MAYOR", 2, green, gold, CREAM);
    picture(&mut r, 61 * 16 + 10, 1, 32, 36, GOLD, Art::Person([40, 60, 104, 255]));
    window(&mut r, 73, 0, 5, WHITE);
    ornate_rug(&mut r, 63, 9, 14, 9, OXBLOOD, gold, [150, 60, 62, 255], CREAM);
    desk(&mut r, 65, 5, 10, WALNUT, OXBLOOD, Desk::Lamp);
    flag(&mut r, 62, 7, [178, 44, 48, 255], WHITE);
    flag(&mut r, 77, 7, green, gold);
    armchair(&mut r, 65, 13, [44, 64, 104, 255], [78, 100, 146, 255], [26, 40, 70, 255]);
    armchair(&mut r, 73, 13, [44, 64, 104, 255], [78, 100, 146, 255], [26, 40, 70, 255]);
    shelf(&mut r, 67, 24, 11, WALNUT, Goods::Trophies, 5);
    globe(&mut r, 62, 23);

    // Take a number
    sign(&mut r, 160, 437, "NOW SERVING 12", 2, DARK, gold, [255, 120, 90, 255]);
    for y in [32, 36, 40] {
        for x in [3, 7, 11, 15] {
            r.mark_tiles(x, y, 2, 1, CellState::Occupied);
            r.seat("chair", x * 16 + 13, y * 16 + 5);
            chair(&mut r, x * 16 + 6, y * 16, [58, 90, 146, 255], false);
        }
    }
    shelf(&mut r, 2, 45, 8, OAK, Goods::Books, 14);
    palm(&mut r, 17, 46);
    round_table(&mut r, 11, 45, OAK, green, Laid::Papers);
    // Permits
    sign(&mut r, 70 * 16, 437, "PERMITS", 2, green, gold, CREAM);
    teller_counter(&mut r, 62, 33, 16);
    shelf(&mut r, 62, 29, 5, [120, 128, 126, 255], Goods::Files, 12);
    shelf(&mut r, 73, 29, 5, [120, 128, 126, 255], Goods::Files, 16);
    velvet_rope(&mut r, 65, 37, 10);
    table(&mut r, 63, 41, 9, OAK, green, Laid::Papers);
    shelf(&mut r, 74, 45, 4, OAK, Goods::Files, 6);
    r
}

// ---------------------------------------------------------------------------
// Elementary School
// ---------------------------------------------------------------------------

pub(super) const SCHOOL_SPOTS: Spots = [
    (0.24, 0.42, "Getting the spelling of 'accredited' wrong"),
    (0.50, 0.54, "Not running in the hallway"),
    (0.76, 0.42, "Making the volcano go off early"),
    (0.18, 0.70, "Trading lunches in the cafeteria"),
    (0.82, 0.86, "Missing free throws in the gym"),
];

/// A blackboard right across a wall, chalked all over.
fn blackboard(r: &mut HiResRoom, tx: isize, y: isize, tw: isize, lines: &[&str]) {
    if !r.render_pixels {
        return;
    }
    let (x, w) = (tx * 16, tw * 16);
    r.tint_rect_px(x + 2, y + 3, w, 44, [14, 8, 6, 80]);
    r.rect_px(x, y, w, 44, OUT);
    r.rect_px(x + 1, y + 1, w - 2, 42, OAK);
    r.rect_px(x + 4, y + 4, w - 8, 33, [46, 88, 70, 255]);
    for k in 0..30usize {
        let h = tile_hash(k, tx as usize);
        r.hline_px(x + 8 + (h % (w as usize - 40)) as isize, x + 24 + (h % (w as usize - 40)) as isize, y + 6 + (h >> 9) as isize % 28, [54, 98, 80, 255]);
    }
    for (k, s) in lines.iter().enumerate() {
        let col = (k as isize % 2) * w / 2;
        words(r, x + w / 4 + col, y + 9 + (k as isize / 2) * 14, s, 2, if k % 3 == 1 { [255, 226, 130, 255] } else { WHITE });
    }
    for (k, c) in [WHITE, GOLD, PINK].into_iter().enumerate() {
        r.rect_px(x + 12 + k as isize * 10, y + 38, 7, 2, c);
    }
    r.rect_px(x + w - 26, y + 37, 14, 4, DARK);
}

pub(super) fn build_school(render: bool) -> HiResRoom {
    let yellow = [250, 206, 84, 255];
    let pal = walls([240, 226, 190, 255], [82, 132, 150, 255], yellow, [206, 74, 58, 255]);
    let lino = tiles([232, 228, 212, 255], [198, 214, 210, 255]);
    let mut r = shell(render, &pal, lino);
    let class = boards([206, 160, 106, 255]);
    let lab = tiles([222, 236, 236, 255], [176, 206, 208, 255]);
    let court = FloorStyle::DeckPlanks { a: [214, 156, 92, 255], b: [206, 148, 86, 255], seam: [180, 122, 66, 255] };
    r.fill_floor(1, 2, 38, 21, class);
    r.fill_floor(41, 2, 38, 21, lab);
    r.fill_floor(1, 32, 29, 17, tiles([246, 232, 196, 255], [232, 162, 104, 255]));
    r.fill_floor(51, 32, 28, 17, court);
    r.draw_v_partition(39, 2, 25, &pal);
    r.draw_v_partition(40, 2, 25, &pal);
    r.draw_h_partition(1, 79, 23, &pal);
    r.draw_h_partition(1, 31, 31, &pal);
    r.draw_h_partition(50, 79, 31, &pal);
    r.draw_v_partition(30, 31, 49, &pal);
    r.draw_v_partition(50, 31, 49, &pal);
    r.carve_h_doorway(28, 23, 6, class, &pal);
    r.carve_h_doorway(46, 23, 6, lab, &pal);
    r.carve_h_doorway(12, 31, 6, lino, &pal);
    r.carve_h_doorway(62, 31, 6, lino, &pal);
    r.carve_v_doorway(30, 39, 5, lino, &pal);
    r.carve_v_doorway(50, 39, 5, lino, &pal);

    // Miss Rhonda's room
    blackboard(&mut r, 9, 2, 18, &["2 AND 2", "IS 4", "POP QUIZ", "NO GUM"]);
    if render {
        for (k, ch) in "ABCDEFGHIJKLM".chars().enumerate() {
            let x = 29 * 16 + (k as isize % 7) * 20;
            let y = 3 + (k as isize / 7) * 15;
            r.rect_px(x, y, 16, 13, OUT);
            r.rect_px(x + 1, y + 1, 14, 11, [RED, BLUE, GOLD, GREEN, PINK][k % 5]);
            words(&mut r, x + 8, y + 4, &ch.to_string(), 1, WHITE);
        }
    }
    window(&mut r, 2, 0, 6, WHITE);
    desk(&mut r, 14, 4, 8, OAK, [190, 70, 60, 255], Desk::Lamp);
    pupils(&mut r, 5, 10, 6, 3, [82, 132, 190, 255]);
    globe(&mut r, 26, 5);
    shelf(&mut r, 30, 4, 8, [104, 168, 186, 255], Goods::Books, 6);
    shelf(&mut r, 34, 10, 4, [236, 150, 90, 255], Goods::Toys, 3);
    round_rug(&mut r, 545, 285, 54.0, 32.0, &[RED, yellow, GREEN, BLUE, WHITE]);
    r.mark_tiles(2, 9, 1, 1, CellState::Occupied);

    // Science, with a volcano, a skeleton and something in a tank
    blackboard(&mut r, 47, 2, 14, &["H2O", "BOOM", "WASH", "HANDS"]);
    window(&mut r, 63, 0, 7, WHITE);
    window(&mut r, 71, 0, 7, WHITE);
    sign(&mut r, 43 * 16 + 8, 5, "LAB", 2, [60, 116, 150, 255], WHITE, WHITE);
    desk(&mut r, 51, 4, 7, WHITE, GREEN, Desk::Computer);
    for (k, (x, y)) in [(44isize, 11isize), (54, 11), (64, 11), (54, 17), (64, 17)].into_iter().enumerate() {
        service_counter_h(&mut r, x, y, 7, [70, 76, 86, 255], [196, 206, 212, 255], WHITE);
        bar_stool(&mut r, x + 1, y + 2, [240, 150, 60, 255]);
        bar_stool(&mut r, x + 4, y + 2, [240, 150, 60, 255]);
        if render {
            let (px, py) = (x * 16, y * 16);
            if k == 1 {
                for d in 0..22isize {
                    r.hline_px(px + 52 - 5 - d, px + 52 + 5 + d, py - 14 + d, if d < 2 { OUT } else { [130 - d as u8, 88, 62, 255] });
                }
                for (dx, l) in [(-3isize, 14isize), (2, 20), (6, 10)] {
                    r.rect_px(px + 52 + dx, py - 14, 3, l, [250, 110, 40, 255]);
                }
                for d in 0..9usize {
                    let h = tile_hash(d, 8);
                    r.rect_px(px + 40 + (h % 26) as isize, py - 30 + (h >> 6) as isize % 16, 3, 3, [255, 180, 60, 255]);
                }
                continue;
            }
            for d in 0..4isize {
                let c = [[90, 210, 120, 255], [240, 90, 140, 255], [90, 160, 240, 255], [250, 200, 80, 255]][(d as usize + k) % 4];
                let gx = px + 12 + d * 24;
                r.rect_px(gx + 2, py - 8, 4, 7, [210, 232, 236, 255]);
                r.ellipse_px((gx + 4) as f32, (py + 3) as f32, 6.6, 5.6, OUT);
                r.ellipse_px((gx + 4) as f32, (py + 3) as f32, 5.4, 4.4, c);
                r.rect_px(gx + 1, py, 2, 2, WHITE);
                if d % 2 == 0 {
                    r.ellipse_px((gx + 4) as f32, (py - 13) as f32, 2.4, 2.0, shade(c, 40));
                }
            }
        }
    }
    r.mark_tiles(76, 5, 2, 1, CellState::Occupied);
    if render {
        // Mr. Bones
        let (x, y) = (76.0 * 16.0 + 14.0, 6.0 * 16.0);
        let bone = [240, 236, 220, 255];
        stroke(&mut r, &[(x, y), (x, y - 50.0)], 1.2, 1.2, STEEL);
        r.ellipse_px(x, y - 42.0, 6.6, 7.0, OUT);
        r.ellipse_px(x, y - 42.0, 5.4, 5.8, bone);
        r.rect_px(x as isize - 3, y as isize - 43, 2, 3, OUT);
        r.rect_px(x as isize + 2, y as isize - 43, 2, 3, OUT);
        for k in 0..4 {
            r.rect_px(x as isize - 7, y as isize - 33 + k * 4, 15, 2, bone);
        }
        r.rect_px(x as isize - 1, y as isize - 35, 3, 20, bone);
        for s in [-1.0f32, 1.0] {
            stroke(&mut r, &[(x + s * 8.0, y - 32.0), (x + s * 10.0, y - 16.0)], 1.0, 1.0, bone);
            stroke(&mut r, &[(x + s * 3.0, y - 15.0), (x + s * 4.0, y)], 1.2, 1.0, bone);
        }
    }
    shelf(&mut r, 73, 14, 5, [196, 206, 212, 255], Goods::Jars, 9);
    r.mark_tiles(43, 17, 6, 2, CellState::Occupied);
    if render {
        // The tank, and what's living in it
        r.rect_px(43 * 16, 16 * 16 - 4, 96, 46, OUT);
        r.rect_px(43 * 16 + 2, 16 * 16 - 2, 92, 34, [96, 178, 214, 255]);
        r.rect_px(43 * 16 + 2, 16 * 16 + 24, 92, 8, [226, 204, 150, 255]);
        r.rect_px(43 * 16 + 2, 16 * 16 + 33, 92, 7, DARK);
        for k in 0..5isize {
            stroke(&mut r, &[((43 * 16 + 10 + k * 19) as f32, 278.0), ((43 * 16 + 13 + k * 19) as f32, 268.0), ((43 * 16 + 9 + k * 19) as f32, 260.0 + (k % 2) as f32 * 4.0)], 1.4, 0.8, LEAF);
        }
        for (dx, dy, c) in [(24isize, 10isize, [250, 140, 50, 255]), (60, 16, [250, 220, 90, 255]), (76, 6, PINK)] {
            r.ellipse_px((43 * 16 + dx) as f32, (16 * 16 + dy) as f32, 5.0, 3.0, c);
            r.rect_px(43 * 16 + dx + 4, 16 * 16 + dy - 2, 3, 5, c);
            r.set_px(43 * 16 + dx - 3, 16 * 16 + dy - 1, DARK);
        }
    }

    // The hallway: lockers all along, and what the infants painted
    locker_bank(&mut r, 2, 25, 12, [206, 84, 66, 255]);
    locker_bank(&mut r, 16, 25, 11, [240, 184, 72, 255]);
    locker_bank(&mut r, 54, 25, 11, [82, 146, 190, 255]);
    locker_bank(&mut r, 66, 25, 12, [98, 168, 104, 255]);
    if render {
        for (k, x) in (36isize..45).step_by(2).enumerate() {
            drawing(&mut r, x * 16 - 4, 23 * 16 + 3, k);
        }
        // Hopscotch, where hopscotch isn't allowed
        for (k, (dx, dy)) in [(0isize, 0isize), (0, 1), (-1, 2), (1, 2), (0, 3), (-1, 4), (1, 4), (0, 5)].into_iter().enumerate() {
            let (x, y) = (640 - 13 + dx * 14, 45 * 16 - 20 - dy * 27);
            r.stroke_rect_px(x, y, 27, 27, [RED, BLUE, GREEN, GOLD][k % 4]);
            r.stroke_rect_px(x + 1, y + 1, 25, 25, [RED, BLUE, GREEN, GOLD][k % 4]);
            words(&mut r, x + 13, y + 9, &(k + 1).to_string(), 2, [90, 110, 120, 255]);
        }
    }
    // The way in
    shelf(&mut r, 31, 33, 5, [236, 150, 90, 255], Goods::Trophies, 2);
    shelf(&mut r, 45, 33, 5, [236, 150, 90, 255], Goods::Trophies, 6);
    park_bench(&mut r, 32, 45, 4);
    park_bench(&mut r, 45, 45, 4);

    // Lunch
    sign(&mut r, 5 * 16, 31 * 16 + 5, "LUNCH", 2, [206, 74, 58, 255], yellow, WHITE);
    super::rooms_casino::buffet_line(&mut r, 19, 34, 10, 1);
    for (x, y) in [(2, 34), (2, 39), (2, 44), (17, 44)] {
        table(&mut r, x, y, if y == 34 { 10 } else { 12 }, [150, 200, 220, 255], [240, 150, 60, 255], Laid::Dinner);
    }

    // The gym
    if render {
        let (x0, y0, w, h) = (52 * 16isize, 33 * 16 + 8, 26 * 16, 15 * 16 - 12);
        for d in 0..2 {
            r.stroke_rect_px(x0 + d, y0 + d, w - d * 2, h - d * 2, WHITE);
        }
        r.rect_px(x0 + w / 2 - 1, y0, 2, h, WHITE);
        let (cx, cy) = ((x0 + w / 2) as f32, (y0 + h / 2) as f32);
        for k in 0..220 {
            let a = k as f32 / 220.0 * std::f32::consts::TAU;
            r.rect_px((cx + a.cos() * 36.0) as isize, (cy + a.sin() * 32.0) as isize, 2, 2, WHITE);
            for (bx, s) in [(x0 as f32, 1.0f32), ((x0 + w) as f32, -1.0)] {
                if a.cos() * s > 0.0 {
                    r.rect_px((bx + a.cos() * 92.0) as isize, (cy + a.sin() * 88.0) as isize, 2, 2, WHITE);
                }
            }
        }
        for bx in [x0, x0 + w - 58] {
            r.rect_px(bx + 1, cy as isize - 26, 57, 52, [206, 84, 66, 255]);
            r.stroke_rect_px(bx, cy as isize - 27, 58, 54, WHITE);
        }
        words(&mut r, cx as isize, cy as isize - 7, "NC", 3, [206, 74, 58, 255]);
        for (bx, s) in [(x0 + 6, 1isize), (x0 + w - 10, -1)] {
            r.rect_px(bx, cy as isize - 24, 4, 40, OUT);
            r.rect_px(bx + 1, cy as isize - 23, 2, 38, WHITE);
            r.ellipse_px((bx + 2 + s * 14) as f32, cy, 9.0, 7.0, [240, 110, 40, 255]);
            r.ellipse_px((bx + 2 + s * 14) as f32, cy, 7.0, 5.0, [206, 84, 66, 255]);
        }
        for (bx, by) in [(1010isize, 700isize), (1090, 575), (1210, 720)] {
            r.ellipse_px(bx as f32 + 2.0, by as f32 + 7.0, 7.0, 3.0, [150, 100, 54, 255]);
            r.ellipse_px(bx as f32, by as f32, 7.5, 7.5, OUT);
            r.ellipse_px(bx as f32, by as f32, 6.2, 6.2, [236, 120, 48, 255]);
            r.vline_px(bx, by - 6, by + 6, OUT);
            r.hline_px(bx - 6, bx + 6, by, OUT);
        }
        pennants(&mut r, 51 * 16, 62 * 16 - 6, 31 * 16 + 6, &[[206, 74, 58, 255], yellow]);
        pennants(&mut r, 68 * 16 + 6, 79 * 16, 31 * 16 + 6, &[[206, 74, 58, 255], yellow]);
    }
    r
}

// ---------------------------------------------------------------------------
// Community Church
// ---------------------------------------------------------------------------

pub(super) const CHURCH_SPOTS: Spots = [
    (0.12, 0.40, "Drafting a sermon about trailers"),
    (0.50, 0.32, "Lighting a candle at the altar"),
    (0.88, 0.40, "Taking the top line in the choir"),
    (0.12, 0.72, "Eating donuts in Fellowship Hall"),
    (0.88, 0.72, "Gluing macaroni to the ark"),
];

pub(super) fn build_church(render: bool) -> HiResRoom {
    let gold = [230, 188, 92, 255];
    let pal = walls([234, 226, 210, 255], [112, 78, 54, 255], gold, OXBLOOD);
    let flag_stone = slabs([196, 188, 176, 255]);
    let mut r = shell(render, &pal, flag_stone);
    let wood = boards([164, 116, 74, 255]);
    r.fill_floor(1, 2, 18, 22, wood);
    r.fill_floor(61, 2, 18, 22, carpet(OXBLOOD, gold));
    r.fill_floor(1, 26, 18, 23, tiles([238, 232, 216, 255], [186, 204, 190, 255]));
    r.fill_floor(61, 26, 18, 23, carpet([92, 150, 180, 255], [250, 226, 140, 255]));
    r.draw_h_partition(1, 20, 24, &pal);
    r.draw_h_partition(60, 79, 24, &pal);
    r.draw_v_partition(19, 2, 49, &pal);
    r.draw_v_partition(60, 2, 49, &pal);
    for (x, y) in [(19, 14), (60, 14), (19, 34), (60, 34)] {
        r.carve_v_doorway(x, y, 6, flag_stone, &pal);
    }

    // The chancel, up two steps, under the great window
    r.fill_floor(24, 5, 32, 6, tiles([244, 240, 230, 255], [206, 176, 140, 255]));
    if render {
        for k in 0..2isize {
            r.rect_px(24 * 16 - k * 6, 11 * 16 + k * 8, 32 * 16 + k * 12, 8, [214 - k as u8 * 16, 206 - k as u8 * 16, 194 - k as u8 * 16, 255]);
            r.hline_px(24 * 16 - k * 6, 56 * 16 + k * 6, 11 * 16 + k * 8 + 7, [120, 110, 100, 255]);
        }
    }
    runner_carpet(&mut r, 37, 8, 6, 38, OXBLOOD, gold);
    for (x, w, h, seed) in [(400isize, 40isize, 62isize, 1usize), (480, 48, 70, 4), (800, 48, 70, 7), (880, 40, 62, 9)] {
        stained_glass(&mut r, x, 4, w, h, seed);
    }
    stained_glass(&mut r, 640, 0, 84, 84, 12);
    r.mark_tiles(24, 2, 32, 3, CellState::Occupied);
    if render {
        // The cross in front of it
        r.rect_px(635, 22, 10, 66, OUT);
        r.rect_px(619, 36, 42, 10, OUT);
        r.rect_px(637, 24, 6, 63, gold);
        r.rect_px(621, 38, 38, 6, gold);
        glow(&mut r, 640, 100, 190, 80, SUN, 0.35);
    }
    church_altar(&mut r, 35, 7, 10);
    for x in [31, 48] {
        r.mark_tiles(x, 7, 1, 1, CellState::Occupied);
        if render {
            let px = x * 16 + 8;
            r.rect_px(px - 1, 6 * 16, 3, 30, gold);
            r.rect_px(px - 6, 8 * 16 - 3, 13, 3, GOLD_DK);
            for dx in [-8isize, 0, 8] {
                r.rect_px(px + dx - 1, 6 * 16 - 10, 3, 9, WHITE);
                r.rect_px(px + dx - 1, 6 * 16 - 14, 3, 4, [255, 190, 70, 255]);
                glow(&mut r, px + dx, 6 * 16 - 10, 16, 14, SUN, 0.5);
            }
            r.rect_px(px - 10, 6 * 16 - 1, 21, 2, gold);
        }
    }
    // The pulpit and the font
    r.mark_tiles(26, 9, 3, 2, CellState::Occupied);
    if render {
        r.rect_px(26 * 16, 8 * 16 - 4, 48, 50, OUT);
        r.rect_px(26 * 16 + 2, 8 * 16 - 2, 44, 10, [186, 128, 78, 255]);
        r.rect_px(26 * 16 + 4, 9 * 16 - 6, 40, 34, [128, 82, 50, 255]);
        r.rect_px(26 * 16 + 12, 8 * 16 - 6, 24, 8, WHITE);
        r.rect_px(26 * 16 + 22, 9 * 16, 4, 20, gold);
        r.rect_px(26 * 16 + 16, 9 * 16 + 5, 16, 4, gold);
    }
    r.mark_tiles(52, 9, 2, 2, CellState::Occupied);
    if render {
        r.rect_px(52 * 16 + 10, 9 * 16 + 6, 12, 24, OUT);
        r.rect_px(52 * 16 + 12, 9 * 16 + 6, 8, 22, [226, 220, 210, 255]);
        r.ellipse_px(53.0 * 16.0, 9.0 * 16.0 + 4.0, 19.0, 10.0, OUT);
        r.ellipse_px(53.0 * 16.0, 9.0 * 16.0 + 3.0, 17.0, 8.6, [234, 228, 218, 255]);
        r.ellipse_px(53.0 * 16.0, 9.0 * 16.0 + 3.0, 12.0, 5.4, [128, 196, 226, 255]);
    }
    for y in (16..44).step_by(4) {
        pew(&mut r, 23, y, 13);
        pew(&mut r, 44, y, 13);
    }
    if render {
        // Afternoon coming in down the aisle side
        for k in 0..5isize {
            for d in 0..46isize {
                r.tint_rect_px(21 * 16 + d * 2, 15 * 16 + k * 96 + d, 34, 1, [255, 230, 160, (34 - d * 7 / 10) as u8]);
            }
        }
    }
    for y in [45] {
        table(&mut r, 22, y - 1, 6, OAK, OXBLOOD, Laid::Papers);
    }
    palm(&mut r, 58, 46);
    palm(&mut r, 21, 13);
    palm(&mut r, 58, 13);

    // The rectory, where Pastor Pete lives
    window(&mut r, 3, 0, 5, WHITE);
    picture(&mut r, 150, 3, 44, 28, GOLD, Art::Hills);
    bed_single(&mut r, 2, 4, [90, 120, 160, 255], WHITE);
    nightstand(&mut r, 5, 4);
    shelf(&mut r, 9, 3, 9, WALNUT, Goods::Books, 5);
    ornate_rug(&mut r, 4, 11, 12, 8, [70, 96, 78, 255], gold, [104, 134, 108, 255], CREAM);
    desk(&mut r, 6, 10, 8, WALNUT, OXBLOOD, Desk::Typewriter);
    armchair(&mut r, 3, 18, [120, 84, 56, 255], [160, 118, 80, 255], [82, 54, 34, 255]);
    kitchen(&mut r, 9, 21, 9, [214, 204, 180, 255], [150, 104, 68, 255]);
    // The choir
    pipe_organ(&mut r, 63, 0, 14);
    r.mark_tiles(66, 5, 8, 2, CellState::Occupied);
    if render {
        let (x, y) = (66 * 16isize, 5 * 16isize);
        r.rect_px(x, y - 6, 128, 38, OUT);
        r.rect_px(x + 2, y - 4, 124, 34, [138, 88, 54, 255]);
        for row in 0..2isize {
            r.rect_px(x + 14, y + 1 + row * 10, 100, 9, WHITE);
            for k in 0..14isize {
                r.vline_px(x + 14 + k * 7, y + 1 + row * 10, y + 9 + row * 10, [150, 150, 150, 255]);
                if k % 7 != 2 && k % 7 != 6 {
                    r.rect_px(x + 19 + k * 7, y + 1 + row * 10, 4, 5, DARK);
                }
            }
        }
        for k in 0..5 {
            r.ellipse_px((x + 6) as f32, (y + k * 6) as f32, 2.2, 2.2, WHITE);
            r.ellipse_px((x + 121) as f32, (y + k * 6) as f32, 2.2, 2.2, WHITE);
        }
    }
    for y in [12, 16, 20] {
        pew(&mut r, 64, y, 13);
        if render {
            for k in 0..4isize {
                let x = 65 * 16 + k * 52;
                r.rect_px(x, y * 16 - 22, 16, 12, OUT);
                r.rect_px(x + 1, y * 16 - 21, 14, 10, WHITE);
                for l in 0..3 {
                    r.hline_px(x + 3, x + 12, y * 16 - 19 + l * 3, [120, 120, 130, 255]);
                }
                r.vline_px(x + 8, y * 16 - 10, y * 16 - 7, DARK);
            }
        }
    }
    // Fellowship hall
    sign(&mut r, 160, 389, "FELLOWSHIP", 2, OXBLOOD, gold, CREAM);
    table(&mut r, 3, 28, 13, WHITE, [92, 150, 180, 255], Laid::Dinner);
    table(&mut r, 3, 36, 13, WHITE, [92, 150, 180, 255], Laid::Coffee);
    kitchen(&mut r, 2, 45, 12, [142, 178, 160, 255], WHITE);
    icebox(&mut r, 15, 45, WHITE);
    // Sunday school: the ark, two by two
    for (k, x) in [62isize, 65, 68, 71, 74].into_iter().enumerate() {
        drawing(&mut r, x * 16, 387, k + 2);
    }
    r.mark_tiles(64, 29, 12, 3, CellState::Occupied);
    if render {
        let (x, y) = (64 * 16isize, 29 * 16isize);
        for d in 0..30isize {
            let lean = d * 2 / 3;
            r.hline_px(x + lean, x + 191 - lean, y + 18 + d, if d < 2 || d > 27 { OUT } else if d % 7 == 0 { [120, 74, 42, 255] } else { [176, 116, 68, 255] });
        }
        r.rect_px(x + 50, y - 10, 92, 29, OUT);
        r.rect_px(x + 52, y - 8, 88, 26, [206, 150, 92, 255]);
        for d in 0..16isize {
            r.hline_px(x + 58 + -d + 6, x + 134 + d - 6, y - 26 + d, if d < 2 { OUT } else { [190, 70, 58, 255] });
        }
        for k in 0..3 {
            r.rect_px(x + 62 + k * 25, y - 2, 14, 12, [84, 52, 34, 255]);
        }
        for (k, c) in [[230, 190, 90, 255], [150, 150, 160, 255], [240, 236, 228, 255], [176, 112, 66, 255]].into_iter().enumerate() {
            for t in 0..2isize {
                let (ax, ay) = (x + 14 + k as isize * 44 + t * 17, y + 14);
                r.ellipse_px(ax as f32, ay as f32, 6.0, 4.6, OUT);
                r.ellipse_px(ax as f32, ay as f32, 4.8, 3.4, c);
                r.ellipse_px((ax + 4) as f32, (ay - 6) as f32, 4.0, 4.0, OUT);
                r.ellipse_px((ax + 4) as f32, (ay - 6) as f32, 2.8, 2.8, c);
            }
        }
    }
    table(&mut r, 63, 35, 8, [250, 214, 110, 255], RED, Laid::Crafts);
    round_rug(&mut r, 74 * 16 + 8, 38 * 16, 48.0, 36.0, &[RED, GOLD, GREEN, BLUE, PINK]);
    toy_corner(&mut r, 62, 44);
    shelf(&mut r, 69, 45, 9, [236, 150, 90, 255], Goods::Books, 12);
    r
}

// ---------------------------------------------------------------------------
// Water Tower
// ---------------------------------------------------------------------------

pub(super) const WATER_TOWER_SPOTS: Spots = [
    (0.13, 0.36, "Spotting somebody's dog through the telescope"),
    (0.50, 0.86, "Leaning on the rail of the great tank"),
    (0.87, 0.36, "Watching the needles on the gauges"),
    (0.13, 0.78, "Skipping school in Buck's hideout"),
    (0.87, 0.78, "Whacking a pipe with a wrench"),
];

/// A pipe with flanges, from one point to another in straight runs.
fn pipe(r: &mut HiResRoom, pts: &[(isize, isize)], col: Rgba) {
    if !r.render_pixels {
        return;
    }
    for p in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (p[0], p[1]);
        let (l, t, w, h) = (x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
        r.rect_px(l - 7, t - 7, w + 14, h + 14, OUT);
        r.rect_px(l - 5, t - 5, w + 10, h + 10, col);
        if w >= h {
            r.rect_px(l - 5, t - 3, w + 10, 2, shade(col, 56));
            r.rect_px(l - 5, t + 3, w + 10, 2, shade(col, -34));
        } else {
            r.rect_px(l - 3, t - 5, 2, h + 10, shade(col, 56));
            r.rect_px(l + 3, t - 5, 2, h + 10, shade(col, -34));
        }
    }
    for &(x, y) in pts {
        r.rect_px(x - 9, y - 9, 18, 18, OUT);
        r.rect_px(x - 8, y - 8, 16, 16, shade(col, -16));
        r.rect_px(x - 5, y - 5, 10, 10, shade(col, 16));
        for (dx, dy) in [(-7, -7), (5, -7), (-7, 5), (5, 5)] {
            r.rect_px(x + dx, y + dy, 2, 2, WHITE);
        }
    }
}

fn gauge(r: &mut HiResRoom, cx: isize, cy: isize, rad: f32, at: f32) {
    let (x, y) = (cx as f32, cy as f32);
    r.ellipse_px(x, y, rad + 2.0, rad + 2.0, OUT);
    r.ellipse_px(x, y, rad + 0.6, rad + 0.6, GOLD);
    r.ellipse_px(x, y, rad - 1.4, rad - 1.4, WHITE);
    for k in 0..9 {
        let a = std::f32::consts::PI * (0.8 + k as f32 / 8.0 * 1.4);
        let c = if k > 6 { RED } else { DARK };
        r.rect_px((x + a.cos() * (rad - 3.6)) as isize, (y + a.sin() * (rad - 3.6)) as isize, 2, 2, c);
    }
    let a = std::f32::consts::PI * (0.8 + at * 1.4);
    stroke(r, &[(x, y), (x + a.cos() * (rad - 4.0), y + a.sin() * (rad - 4.0))], 1.1, 0.6, RED);
    r.ellipse_px(x, y, 1.8, 1.8, DARK);
}

fn valve(r: &mut HiResRoom, cx: isize, cy: isize, rad: f32, col: Rgba) {
    let (x, y) = (cx as f32, cy as f32);
    r.ellipse_px(x, y, rad + 1.4, rad + 1.4, OUT);
    r.ellipse_px(x, y, rad, rad, col);
    r.ellipse_px(x, y, rad - 3.0, rad - 3.0, OUT);
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        stroke(r, &[(x, y), (x + a.cos() * (rad - 1.0), y + a.sin() * (rad - 1.0))], 1.6, 1.6, col);
    }
    r.ellipse_px(x, y, 3.0, 3.0, shade(col, 40));
}

pub(super) fn build_water_tower(render: bool) -> HiResRoom {
    let amber = [240, 176, 60, 255];
    let teal = [70, 140, 150, 255];
    let copper = [198, 112, 66, 255];
    let pal = walls([150, 164, 170, 255], [74, 90, 100, 255], amber, [60, 110, 130, 255]);
    let plate = slabs([116, 128, 136, 255]);
    let mut r = shell(render, &pal, plate);
    let timber = boards([138, 98, 64, 255]);
    r.fill_floor(1, 2, 20, 22, timber);
    r.fill_floor(1, 26, 20, 23, timber);
    r.fill_floor(60, 2, 19, 22, slabs([96, 106, 116, 255]));
    r.fill_floor(60, 26, 19, 23, slabs([122, 116, 110, 255]));
    r.draw_h_partition(1, 21, 24, &pal);
    r.draw_h_partition(59, 79, 24, &pal);
    r.draw_v_partition(20, 2, 49, &pal);
    r.draw_v_partition(59, 2, 49, &pal);
    for (x, y) in [(20, 14), (59, 14), (20, 34), (59, 34)] {
        r.carve_v_doorway(x, y, 6, plate, &pal);
    }

    // The great tank, open at the top, with the catwalk round it
    if render {
        for y in 5..47isize {
            for x in 21..59isize {
                if (x + y) % 2 == 0 {
                    r.tint_rect_px(x * 16 + 4, y * 16 + 4, 8, 8, [20, 28, 36, 46]);
                }
            }
        }
    }
    let (cx, cy, rx, ry) = (640.0f32, 356.0f32, 216.0f32, 196.0f32);
    for ty in 0..50isize {
        for tx in 0..80isize {
            let (dx, dy) = ((tx * 16 + 8) as f32 - cx, (ty * 16 + 8) as f32 - cy);
            if (dx / rx).powi(2) + (dy / ry).powi(2) < 1.0 {
                r.mark_tiles(tx, ty, 1, 1, CellState::Occupied);
            }
        }
    }
    if render {
        r.ellipse_px(cx + 6.0, cy + 16.0, rx + 6.0, ry + 4.0, [44, 52, 60, 255]);
        r.ellipse_px(cx, cy + 10.0, rx + 3.0, ry + 3.0, OUT);
        r.ellipse_px(cx, cy + 9.0, rx, ry, [112, 66, 42, 255]);
        r.ellipse_px(cx, cy, rx + 2.0, ry + 2.0, OUT);
        r.ellipse_px(cx, cy, rx, ry, [178, 112, 68, 255]);
        for k in 0..64 {
            let a = k as f32 / 64.0 * std::f32::consts::TAU;
            stroke(&mut r, &[(cx + a.cos() * (rx - 18.0), cy + a.sin() * (ry - 17.0)), (cx + a.cos() * rx, cy + a.sin() * ry)], 0.8, 0.8, [120, 72, 44, 255]);
        }
        r.ellipse_px(cx, cy, rx - 17.0, ry - 16.0, OUT);
        r.ellipse_px(cx, cy + 3.0, rx - 19.0, ry - 19.0, [34, 92, 142, 255]);
        r.ellipse_px(cx, cy + 6.0, rx - 24.0, ry - 26.0, [46, 118, 172, 255]);
        r.ellipse_px(cx + 10.0, cy + 16.0, rx - 60.0, ry - 60.0, [62, 142, 194, 255]);
        // Light moving on it
        for k in 0..150usize {
            let h = tile_hash(k, 611);
            let a = (h % 628) as f32 / 100.0;
            let d = ((h >> 8) % 100) as f32 / 100.0;
            let (px, py) = (cx + a.cos() * d.sqrt() * (rx - 34.0), cy + 4.0 + a.sin() * d.sqrt() * (ry - 34.0));
            let l = 5 + (h >> 4) as isize % 12;
            r.hline_px(px as isize - l, px as isize + l, py as isize, if h % 4 == 0 { [196, 234, 248, 255] } else { [104, 178, 218, 255] });
        }
        glow(&mut r, 560, 280, 90, 60, [230, 248, 255, 255], 0.5);
        // The ladder down into it, the float, and somebody's rubber duck
        for dx in [0isize, 22] {
            r.rect_px(740 + dx, 176, 4, 78, OUT);
            r.rect_px(741 + dx, 176, 2, 77, STEEL);
        }
        for k in 0..8 {
            r.rect_px(743, 182 + k * 9, 20, 3, STEEL);
        }
        r.ellipse_px(640.0, 380.0, 15.0, 11.0, OUT);
        r.ellipse_px(640.0, 379.0, 13.4, 9.4, RED);
        r.rect_px(627, 377, 27, 4, WHITE);
        r.rect_px(638, 330, 4, 42, STEEL);
        r.ellipse_px(520.0, 424.0, 10.0, 6.6, OUT);
        r.ellipse_px(520.0, 423.0, 8.6, 5.4, [250, 214, 70, 255]);
        r.ellipse_px(526.0, 415.0, 5.6, 5.4, OUT);
        r.ellipse_px(526.0, 415.0, 4.4, 4.2, [250, 214, 70, 255]);
        r.rect_px(530, 415, 5, 3, [240, 130, 40, 255]);
        r.set_px(527, 413, DARK);
        for deep in 0..5isize {
            r.rect_px(476, 300 + deep * 20, 12, 2, WHITE);
        }
        sign(&mut r, 640, 556, "NO SWIMMING BUCK", 2, amber, DARK, DARK);
    }
    // Pipes in and out of it
    r.mark_tiles(21, 2, 38, 2, CellState::Occupied);
    pipe(&mut r, &[(352, 44), (500, 44), (500, 190)], copper);
    pipe(&mut r, &[(928, 44), (780, 44), (780, 190)], teal);
    pipe(&mut r, &[(560, 40), (720, 40)], STEEL);
    valve(&mut r, 430, 44, 14.0, RED);
    valve(&mut r, 850, 44, 14.0, amber);
    gauge(&mut r, 640, 30, 20.0, 0.62);
    for (x, y) in [(22, 45), (56, 45), (22, 7), (56, 7)] {
        barrel(&mut r, x, y, None);
    }

    // The lookout: glass all round, a telescope, and the valley
    for x in [2, 8, 14] {
        window(&mut r, x, 0, 6, pal.wainscot_mid);
    }
    r.mark_tiles(5, 5, 3, 2, CellState::Occupied);
    if render {
        let (x, y) = (100.0f32, 116.0f32);
        for s in [-14.0f32, 0.0, 14.0] {
            stroke(&mut r, &[(x, y - 28.0), (x + s, y)], 2.0, 2.0, WALNUT);
        }
        stroke(&mut r, &[(x - 20.0, y - 22.0), (x + 34.0, y - 58.0)], 7.0, 8.6, OUT);
        stroke(&mut r, &[(x - 20.0, y - 22.0), (x + 34.0, y - 58.0)], 5.4, 7.0, GOLD);
        stroke(&mut r, &[(x - 18.0, y - 25.0), (x + 30.0, y - 57.0)], 1.4, 1.8, [255, 236, 170, 255]);
        r.ellipse_px(x + 36.0, y - 59.0, 4.0, 6.0, [150, 206, 232, 255]);
    }
    chart_table(&mut r, 5, 11);
    shelf(&mut r, 2, 20, 8, OAK, Goods::Books, 3);
    armchair(&mut r, 12, 19, teal, shade(teal, 30), shade(teal, -36));
    globe(&mut r, 17, 5);

    // The gauges
    r.mark_tiles(61, 2, 17, 3, CellState::Occupied);
    if render {
        r.rect_px(61 * 16, 4, 17 * 16, 76, OUT);
        r.rect_px(61 * 16 + 2, 6, 17 * 16 - 4, 72, [66, 82, 92, 255]);
        r.rect_px(61 * 16 + 2, 6, 17 * 16 - 4, 3, [110, 130, 142, 255]);
        for (k, at) in [0.3, 0.7, 0.5, 0.9, 0.2].into_iter().enumerate() {
            gauge(&mut r, 61 * 16 + 30 + k as isize * 52, 30, 18.0, at);
        }
        for k in 0..16isize {
            let c = [RED, GREEN, amber, GREEN][(k % 4) as usize];
            r.ellipse_px((61 * 16 + 18 + k * 16) as f32, 58.0, 4.0, 4.0, OUT);
            r.ellipse_px((61 * 16 + 18 + k * 16) as f32, 58.0, 2.8, 2.8, shade(c, 30));
            r.rect_px(61 * 16 + 16 + k * 16, 66, 4, 8, STEEL);
        }
    }
    desk(&mut r, 65, 7, 9, STEEL, teal, Desk::Computer);
    r.mark_tiles(61, 12, 3, 9, CellState::Occupied);
    pipe(&mut r, &[(61 * 16 + 24, 210), (61 * 16 + 24, 330)], copper);
    valve(&mut r, 61 * 16 + 24, 270, 18.0, RED);
    r.mark_tiles(66, 15, 11, 3, CellState::Occupied);
    if render {
        // The pump
        let (x, y) = (66 * 16isize, 15 * 16isize);
        r.tint_rect_px(x + 4, y + 44, 172, 7, [14, 10, 10, 90]);
        r.rect_px(x, y + 34, 176, 13, OUT);
        r.rect_px(x + 1, y + 35, 174, 11, [70, 76, 84, 255]);
        r.round_rect_px(x + 8, y - 6, 92, 42, 14, OUT);
        r.round_rect_px(x + 10, y - 4, 88, 38, 13, teal);
        r.rect_px(x + 20, y - 1, 66, 4, shade(teal, 60));
        for k in 0..7 {
            r.rect_px(x + 22 + k * 10, y + 8, 4, 22, shade(teal, -34));
        }
        r.ellipse_px((x + 134) as f32, (y + 12) as f32, 30.0, 28.0, OUT);
        r.ellipse_px((x + 134) as f32, (y + 12) as f32, 28.0, 26.0, copper);
        r.ellipse_px((x + 126) as f32, (y + 2) as f32, 12.0, 9.0, shade(copper, 50));
        r.ellipse_px((x + 134) as f32, (y + 12) as f32, 10.0, 9.0, OUT);
        r.ellipse_px((x + 134) as f32, (y + 12) as f32, 8.0, 7.0, STEEL);
    }

    // Buck's hideout: a hammock, comics, a slingshot and stolen signs
    sign(&mut r, 150, 389, "KEEP OUT", 2, RED, WHITE, WHITE);
    drawing(&mut r, 26, 387, 4);
    drawing(&mut r, 250, 387, 7);
    r.mark_tiles(3, 29, 11, 2, CellState::Occupied);
    r.seat("hammock", 136, 466);
    if render {
        for px in [50isize, 214] {
            r.rect_px(px, 27 * 16, 8, 72, OUT);
            r.rect_px(px + 1, 27 * 16, 6, 71, WALNUT);
        }
        for k in 0..156isize {
            let u = k as f32 / 155.0;
            let sag = ((u * std::f32::consts::PI).sin() * 30.0) as isize;
            let thick = ((u * std::f32::consts::PI).sin() * 20.0) as isize + 2;
            r.vline_px(58 + k, 440 + sag - 2, 440 + sag + thick + 2, OUT);
            r.vline_px(58 + k, 440 + sag, 440 + sag + thick, if (k / 9) % 3 == 0 { WHITE } else if (k / 9) % 3 == 1 { [70, 120, 190, 255] } else { RED });
        }
        r.round_rect_px(80, 452, 30, 15, 5, WHITE);
        for k in 0..9usize {
            let h = tile_hash(k, 71);
            let (x, y) = (40 + (h % 230) as isize, 530 + (h >> 8) as isize % 70);
            r.rect_px(x, y, 16, 12, OUT);
            r.rect_px(x + 1, y + 1, 14, 10, [RED, BLUE, GOLD, GREEN, PINK][k % 5]);
            r.rect_px(x + 3, y + 3, 6, 5, WHITE);
        }
    }
    shelf(&mut r, 2, 40, 7, OAK, Goods::Toys, 5);
    toy_corner(&mut r, 12, 42);
    r.mark_tiles(2, 45, 5, 2, CellState::Occupied);
    if render {
        for (k, (x, s, c)) in [(34isize, "STOP", RED), (86, "EXIT 9", GREEN), (150, "DEER", amber)].into_iter().enumerate() {
            sign(&mut r, x + 20, 720 + (k as isize % 2) * 12, s, 2, c, WHITE, WHITE);
        }
    }
    string_lights(&mut r, 16, 20 * 16, 425);

    // The workshop
    tool_wall(&mut r, 60 * 16 + 4, 385, 296, 46);
    r.mark_tiles(60, 26, 19, 1, CellState::Occupied);
    prep_island(&mut r, 63, 30, 12);
    tool_chest(&mut r, 73, 35, teal);
    tool_chest(&mut r, 61, 45, RED);
    r.mark_tiles(66, 40, 12, 2, CellState::Occupied);
    pipe(&mut r, &[(67 * 16, 41 * 16 - 4), (73 * 16, 41 * 16 - 4), (77 * 16, 41 * 16 - 4)], copper);
    valve(&mut r, 70 * 16, 41 * 16 - 4, 15.0, amber);
    if render {
        for (x, y, rad) in [(66.0f32, 30.2f32, 9.0f32), (68.0, 30.4, 6.0), (72.0, 30.2, 8.0)] {
            gear(&mut r, x * 16.0, y * 16.0, rad);
        }
        r.ellipse_px(72.0 * 16.0, 45.0 * 16.0, 40.0, 13.0, [96, 156, 196, 255]);
        r.ellipse_px(71.6 * 16.0, 44.8 * 16.0, 22.0, 6.0, [150, 206, 232, 255]);
    }
    barrel(&mut r, 76, 45, None);
    r
}

// ---------------------------------------------------------------------------
// Town Park
// ---------------------------------------------------------------------------

pub(super) const TOWN_PARK_SPOTS: Spots = [
    (0.20, 0.44, "Feeding the koi"),
    (0.50, 0.30, "Listening to the band"),
    (0.84, 0.46, "Stopping to smell the roses"),
    (0.20, 0.74, "Having a picnic"),
    (0.82, 0.86, "Throwing a coin in the fountain"),
];

pub(super) fn build_town_park(render: bool) -> HiResRoom {
    let grass = FloorStyle::Turf { a: [112, 172, 84, 255], b: [104, 164, 78, 255], stripe: [120, 180, 90, 255] };
    let mut pal = walls([150, 200, 222, 255], [66, 122, 62, 255], [240, 226, 190, 255], [176, 150, 110, 255]);
    pal.wall_top = [54, 106, 58, 255];
    let mut r = shell(render, &pal, grass);
    if render {
        // Hedges for walls, and the sky and the hills over them
        for x in 16..1264isize {
            let hill = 6 + ((x as f32 * 0.011).sin() * 4.0 + (x as f32 * 0.031).sin() * 2.0) as isize;
            r.vline_px(x, 0, 12, [168, 214, 238, 255]);
            r.vline_px(x, 14 - hill, 14, [92, 150, 96, 255]);
        }
        for (x, w) in [(150isize, 44isize), (560, 60), (1010, 50)] {
            r.rect_px(x, 2, w, 3, WHITE);
            r.rect_px(x + 8, 1, w - 18, 2, WHITE);
        }
    }
    hedge(&mut r, 1, 1, 78, 2);
    hedge(&mut r, 1, 3, 1, 46);
    hedge(&mut r, 78, 3, 1, 46);
    hedge(&mut r, 2, 48, 33, 1);
    hedge(&mut r, 45, 48, 33, 1);

    // Gravel paths: up from the gate, round, and across
    if render {
        r.lying(|r| {
            let mut path = |x0: isize, y0: isize, w: isize, h: isize| {
                r.round_rect_px(x0 - 3, y0 - 3, w + 6, h + 6, 10, [150, 126, 90, 255]);
                r.round_rect_px(x0, y0, w, h, 9, [222, 202, 160, 255]);
                for k in 0..(w * h / 90) as usize {
                    let n = tile_hash(k + x0 as usize, y0 as usize + k / 7);
                    r.rect_px(x0 + 3 + (n % (w as usize - 6)) as isize, y0 + 3 + ((n >> 9) % (h as usize - 6)) as isize, 2, 1, if n % 2 == 0 { [196, 172, 128, 255] } else { [240, 226, 190, 255] });
                }
            };
            path(600, 330, 80, 470);
            path(60, 392, 1160, 56);
            path(560, 96, 160, 260);
        });
    }
    // The bandstand
    r.mark_tiles(33, 5, 1, 7, CellState::Occupied);
    r.mark_tiles(46, 5, 1, 7, CellState::Occupied);
    if render {
        let (cx, cy) = (640.0f32, 150.0f32);
        r.ellipse_px(cx + 4.0, cy + 10.0, 124.0, 76.0, [70, 110, 60, 255]);
        r.ellipse_px(cx, cy + 6.0, 122.0, 74.0, OUT);
        r.ellipse_px(cx, cy + 5.0, 120.0, 72.0, [180, 170, 156, 255]);
        r.ellipse_px(cx, cy, 120.0, 70.0, [240, 236, 226, 255]);
        r.ellipse_px(cx, cy, 110.0, 62.0, [196, 146, 96, 255]);
        for k in -7isize..=7 {
            let half = (1.0 - (k as f32 * 8.0 / 62.0).powi(2)).max(0.0).sqrt() * 110.0;
            r.hline_px((cx - half) as isize, (cx + half) as isize, cy as isize + k * 8, [160, 112, 70, 255]);
        }
        for (x, y) in [(536isize, 176isize), (744, 176), (560, 106), (720, 106)] {
            r.rect_px(x - 4, y - 74, 8, 76, OUT);
            r.rect_px(x - 3, y - 74, 6, 75, WHITE);
            r.vline_px(x + 2, y - 74, y, [190, 190, 196, 255]);
        }
        // Its roof, seen past, and bunting under it
        for d in 0..42isize {
            let half = 26 + d * 5 / 2;
            for dx in -half..=half {
                let seg = ((dx + half) * 8 / (half * 2 + 1)) % 2 == 0;
                r.set_px(640 + dx, 26 + d, if d < 2 || d > 39 { OUT } else if seg { [196, 66, 56, 255] } else { WHITE });
            }
        }
        r.ellipse_px(640.0, 24.0, 6.0, 6.0, GOLD);
        pennants(&mut r, 520, 762, 70, &[RED, WHITE, BLUE]);
    }
    // The band's gone for lunch and left its things
    r.mark_tiles(38, 6, 4, 2, CellState::Occupied);
    if render {
        r.ellipse_px(640.0, 118.0, 21.0, 19.0, OUT);
        r.ellipse_px(640.0, 118.0, 19.0, 17.0, RED);
        r.ellipse_px(640.0, 118.0, 15.0, 13.0, WHITE);
        words(&mut r, 640, 115, "NC", 1, RED);
        for (x, c) in [(602.0f32, GOLD), (678.0, [206, 214, 224, 255])] {
            r.ellipse_px(x, 122.0, 12.0, 3.0, OUT);
            r.ellipse_px(x, 121.0, 11.0, 2.2, c);
            stroke(&mut r, &[(x, 122.0), (x, 142.0)], 1.0, 1.0, STEEL);
        }
        for x in [560isize, 590, 690, 720] {
            r.rect_px(x, 152, 14, 11, OUT);
            r.rect_px(x + 1, 153, 12, 9, WHITE);
            r.vline_px(x + 7, 163, 176, DARK);
        }
    }

    // The koi pond with its bridge
    koi_pond(&mut r, 5, 8, 17, 10);
    if render {
        for d in 0..176isize {
            let arch = ((d as f32 / 175.0 * std::f32::consts::PI).sin() * 16.0) as isize;
            let y = 8 * 16 - 10 + d;
            r.hline_px(13 * 16 - 4 - arch / 4, 13 * 16 + 42 + arch / 4, y, if d % 8 == 0 { [120, 40, 34, 255] } else { [196, 72, 58, 255] });
            r.rect_px(13 * 16 - 8 - arch / 4, y, 4, 1, [120, 40, 34, 255]);
            r.rect_px(13 * 16 + 42 + arch / 4, y, 4, 1, [120, 40, 34, 255]);
        }
    }
    r.mark_tiles(13, 7, 3, 12, CellState::Ground);
    frog(&mut r, 120.0, 300.0);
    for (x, y, s) in [(64.0f32, 300.0f32, 22.0f32), (370.0, 150.0, 24.0), (366.0, 290.0, 20.0), (90.0, 110.0, 20.0)] {
        fern(&mut r, x, y, s);
    }
    if render {
        // A stone lantern
        r.rect_px(384, 206, 24, 8, OUT);
        r.rect_px(388, 214, 16, 14, [186, 184, 176, 255]);
        r.rect_px(392, 217, 8, 8, [255, 220, 120, 255]);
        r.rect_px(384, 228, 24, 5, OUT);
        r.rect_px(392, 233, 8, 18, [160, 158, 150, 255]);
    }
    r.mark_tiles(24, 14, 2, 2, CellState::Occupied);

    // Roses, in beds, with an arch in to them
    for (k, (x, y, w, h)) in [(53, 7, 10, 4), (66, 7, 10, 4), (53, 14, 10, 4), (66, 14, 10, 4)].into_iter().enumerate() {
        flowerbed(&mut r, x, y, w, h, k + 1);
    }
    super::rooms_casino::flower_arch(&mut r, 61, 21);
    statue(&mut r, 48, 17, [196, 206, 200, 255], "DAWN");
    park_bench(&mut r, 57, 12, 5);
    park_bench(&mut r, 69, 12, 5);

    // The picnic lawn
    if render {
        for (x, y) in [(6isize, 31isize), (18, 35)] {
            let (px, py) = (x * 16, y * 16);
            r.at_size(0.62, px as f32 + 55.0, py as f32 + 32.0, |r| {
            r.lying(|r| {
                r.rect_px(px + 3, py + 4, 112, 80, [80, 130, 62, 255]);
                for k in 0..70isize {
                    let (gx, gy) = (k % 10, k / 10);
                    r.rect_px(px + gx * 11, py + gy * 11, 11, 11, if (gx + gy) % 2 == 0 { [214, 62, 58, 255] } else { WHITE });
                }
            });
            r.rect_px(px + 38, py + 20, 34, 24, OUT);
            r.rect_px(px + 39, py + 21, 32, 22, [206, 150, 84, 255]);
            for k in 0..7 {
                r.vline_px(px + 42 + k * 4, py + 28, py + 42, [160, 108, 56, 255]);
            }
            r.rect_px(px + 42, py + 12, 26, 9, OUT);
            r.rect_px(px + 45, py + 15, 20, 6, [214, 62, 58, 255]);
            for (dx, dy, c) in [(18isize, 20isize, [240, 200, 90, 255]), (90, 24, [226, 90, 70, 255]), (24, 56, [120, 180, 80, 255]), (84, 58, [196, 130, 70, 255])] {
                r.ellipse_px((px + dx) as f32, (py + dy) as f32, 9.0, 6.4, OUT);
                r.ellipse_px((px + dx) as f32, (py + dy) as f32, 8.0, 5.4, WHITE);
                r.ellipse_px((px + dx) as f32, (py + dy) as f32, 4.6, 3.0, c);
            }
            });
        }
    }
    r.mark_tiles(8, 32, 2, 2, CellState::Occupied);
    r.mark_tiles(20, 36, 2, 2, CellState::Occupied);
    for (x, y, s, c) in [
        (4isize, 30isize, 34.0f32, [86, 152, 72, 255]),
        (30, 33, 38.0, [104, 164, 74, 255]),
        (4, 45, 40.0, [74, 140, 70, 255]),
        (15, 46, 32.0, [228, 150, 176, 255]),
        (30, 45, 36.0, [86, 152, 72, 255]),
        (28, 10, 34.0, [228, 150, 176, 255]),
        (50, 12, 30.0, [104, 164, 74, 255]),
        (49, 34, 38.0, [230, 160, 64, 255]),
        (75, 33, 38.0, [86, 152, 72, 255]),
        (49, 46, 34.0, [104, 164, 74, 255]),
        (76, 46, 36.0, [230, 160, 64, 255]),
    ] {
        tree(&mut r, x, y, s, c);
    }
    squirrel(&mut r, 420.0, 700.0, true);
    squirrel(&mut r, 860.0, 520.0, false);

    // The fountain court
    if render {
        r.lying(|r| {
            r.ellipse_px(63.0 * 16.0, 37.6 * 16.0, 178.0, 112.0, [150, 126, 90, 255]);
            r.ellipse_px(63.0 * 16.0, 37.6 * 16.0, 174.0, 108.0, [222, 206, 176, 255]);
            for k in 0..40 {
                let a = k as f32 / 40.0 * std::f32::consts::TAU;
                stroke(r, &[(1008.0 + a.cos() * 66.0, 601.0 + a.sin() * 42.0), (1008.0 + a.cos() * 172.0, 601.0 + a.sin() * 106.0)], 0.7, 0.7, [190, 170, 136, 255]);
            }
            for f in [0.62f32, 0.82] {
                for k in 0..400 {
                    let a = k as f32 / 400.0 * std::f32::consts::TAU;
                    r.set_px((1008.0 + a.cos() * 174.0 * f) as isize, (601.0 + a.sin() * 108.0 * f) as isize, [190, 170, 136, 255]);
                }
            }
        });
    }
    fountain(&mut r, 59, 34, [206, 202, 194, 255]);
    for (x, y) in [(54, 33), (68, 33), (54, 42), (68, 42)] {
        park_bench(&mut r, x, y, 4);
    }
    // Lamps down the main path, and flowers in the grass
    for (x, y) in [(35, 31), (44, 31), (35, 38), (44, 38), (35, 45), (44, 45)] {
        r.mark_tiles(x, y, 1, 1, CellState::Occupied);
        if render {
            let (px, py) = (x * 16 + 8, y * 16 + 12);
            glow(&mut r, px, py - 48, 26, 24, SUN, 0.5);
            r.rect_px(px - 2, py - 44, 5, 46, OUT);
            r.rect_px(px - 1, py - 44, 3, 45, [56, 74, 72, 255]);
            r.round_rect_px(px - 6, py - 58, 13, 15, 3, OUT);
            r.round_rect_px(px - 4, py - 56, 9, 11, 2, [255, 238, 170, 255]);
            r.rect_px(px - 5, py - 1, 11, 3, OUT);
        }
    }
    if render {
        for k in 0..90usize {
            let h = tile_hash(k, 907);
            let (x, y) = (40 + h % 1200, 70 + (h >> 11) % 690);
            if r.cells[y / 16 * 80 + x / 16] == CellState::Ground && r.px[y * super::INTERIOR_W + x][1] > 150 && r.px[y * super::INTERIOR_W + x][0] < 130 {
                flower(&mut r, x as f32, y as f32, [WHITE, PINK, GOLD, [150, 120, 210, 255]][h % 4]);
            }
        }
        for (x, y) in [(50.0f32, 330.0f32), (1226.0, 340.0), (460.0, 90.0), (820.0, 90.0)] {
            foxglove(&mut r, x, y, 26.0);
        }
    }
    r
}

// ---------------------------------------------------------------------------
// Baseball Field
// ---------------------------------------------------------------------------

pub(super) const BASEBALL_SPOTS: Spots = [
    (0.50, 0.42, "Standing on the mound, thinking"),
    (0.12, 0.40, "Leaving gum under the home bench"),
    (0.88, 0.40, "Ordering a hot dog with everything"),
    (0.12, 0.80, "Doing the wave alone"),
    (0.88, 0.80, "Swinging for the fences in the cage"),
];

pub(super) fn build_baseball_field(render: bool) -> HiResRoom {
    let turf = FloorStyle::Turf { a: [96, 160, 78, 255], b: [84, 146, 70, 255], stripe: [96, 160, 78, 255] };
    let pal = walls([44, 92, 66, 255], [36, 76, 56, 255], [250, 216, 90, 255], [178, 120, 74, 255]);
    let mut r = shell(render, &pal, turf);
    let dirt = [196, 136, 84, 255];
    let concrete = slabs([150, 150, 146, 255]);
    // Everything off the field: dugouts, food, stands
    r.fill_floor(1, 2, 17, 47, concrete);
    r.fill_floor(62, 2, 17, 47, concrete);

    if render {
        // Mown in stripes, then the diamond, home plate at the bottom
        for y in 32..784isize {
            for x in 18 * 16..62 * 16isize {
                if ((x + y) / 34) % 2 == 0 {
                    let i = (y * super::INTERIOR_W as isize + x) as usize;
                    r.px[i] = shade(r.px[i], 13);
                }
            }
        }
        let (hx, hy, s) = (640.0f32, 650.0f32, 190.0f32);
        let ink = |r: &mut HiResRoom, x: isize, y: isize, c: Rgba| r.set_px(x, y, shade(c, (tile_hash(x as usize, y as usize) % 14) as i16 - 7));
        for y in 200..740isize {
            for x in 18 * 16 + 4..62 * 16 - 4isize {
                let (dx, dy) = (x as f32 - hx, hy - y as f32);
                // Along the first and third base lines
                let (a, b) = ((dx + dy) / 1.4142, (dy - dx) / 1.4142);
                let from_mound = ((dx).powi(2) + (dy - s * 0.707).powi(2)).sqrt();
                let infield = a > -10.0 && b > -10.0 && from_mound < s * 1.02;
                let inner = a > 18.0 && b > 18.0 && a < s - 18.0 && b < s - 18.0;
                let home = (dx * dx + dy * dy).sqrt() < 38.0;
                let bases = [(s, 0.0), (0.0, s), (s, s)].iter().any(|&(p, q)| ((a - p).powi(2) + (b - q).powi(2)).sqrt() < 27.0);
                if (infield && !inner) || home || (inner && (bases || from_mound < 25.0)) {
                    ink(&mut r, x, y, dirt);
                }
                // The chalk
                if (a.abs() < 1.6 && b > 30.0 && b < 620.0) || (b.abs() < 1.6 && a > 30.0 && a < 620.0) {
                    r.set_px(x, y, WHITE);
                }
            }
        }
        for (a, b) in [(s, 0.0f32), (0.0, s), (s, s)] {
            let (x, y) = (hx + (a - b) / 1.4142, hy - (a + b) / 1.4142);
            for d in 0..13isize {
                let half = 6 - (d - 6).abs();
                r.hline_px(x as isize - half - 1, x as isize + half + 1, y as isize - 6 + d, OUT);
                r.hline_px(x as isize - half, x as isize + half, y as isize - 6 + d, WHITE);
            }
        }
        let (mx, my) = (640isize, (hy - s * 0.707) as isize);
        r.ellipse_px(mx as f32, my as f32, 24.0, 19.0, shade(dirt, 14));
        r.rect_px(mx - 8, my - 2, 16, 4, WHITE);
        r.rect_px(634, 642, 13, 8, WHITE);
        r.rect_px(636, 650, 9, 3, WHITE);
        r.rect_px(638, 653, 5, 2, WHITE);
        for bx in [606isize, 654] {
            r.stroke_rect_px(bx, 626, 20, 44, WHITE);
        }
        // Bats and a ball left lying about
        stroke(&mut r, &[(690.0, 690.0), (724.0, 676.0)], 1.4, 2.8, [206, 150, 90, 255]);
        r.ellipse_px(668.0, 548.0, 3.6, 3.6, OUT);
        r.ellipse_px(668.0, 548.0, 2.6, 2.6, WHITE);
        // The warning track under the scoreboard
        for y in 76..104isize {
            for x in 18 * 16..62 * 16isize {
                ink(&mut r, x, y, dirt);
            }
        }
    }
    // The scoreboard
    r.mark_tiles(25, 2, 30, 3, CellState::Occupied);
    if render {
        let (x, y, w) = (25 * 16isize, 1isize, 30 * 16isize);
        r.rect_px(x, y, w, 76, OUT);
        r.rect_px(x + 2, y + 2, w - 4, 72, [30, 66, 48, 255]);
        r.stroke_rect_px(x + 4, y + 4, w - 8, 68, [250, 216, 90, 255]);
        words(&mut r, x + w / 2, y + 8, "NORCAL LOGGERS", 3, [250, 216, 90, 255]);
        for (row, (who, runs)) in [("HOME", "0 1 0 2 0 3 1 0 4"), ("AWAY", "1 0 0 5 2 0 1 0 0")].into_iter().enumerate() {
            let ry = y + 32 + row as isize * 19;
            words(&mut r, x + 52, ry + 2, who, 2, WHITE);
            for (k, n) in runs.split(' ').enumerate() {
                let bx = x + 100 + k as isize * 30;
                r.rect_px(bx, ry - 2, 24, 17, [14, 26, 20, 255]);
                words(&mut r, bx + 12, ry + 2, n, 2, [255, 176, 70, 255]);
            }
            r.rect_px(x + 380, ry - 2, 56, 17, [14, 26, 20, 255]);
            words(&mut r, x + 408, ry + 2, if row == 0 { "11" } else { "9" }, 2, [255, 96, 76, 255]);
        }
        // Boards along the fence, sold by the yard
        sign(&mut r, 21 * 16 + 4, 6, "DAVES", 2, [206, 60, 50, 255], WHITE, WHITE);
        sign(&mut r, 21 * 16 + 4, 34, "CARS", 2, [206, 60, 50, 255], WHITE, WHITE);
        sign(&mut r, 58 * 16 + 8, 6, "DRINK", 2, [226, 170, 60, 255], WHITE, DARK);
        sign(&mut r, 58 * 16 + 8, 34, "STOUT", 2, [226, 170, 60, 255], WHITE, DARK);
    }

    // Chain-link between the field and the rest, with gaps
    for x in [18isize, 61] {
        for y in 2..49isize {
            if (18..24).contains(&y) || (37..43).contains(&y) {
                continue;
            }
            r.mark_tiles(x, y, 1, 1, CellState::Occupied);
            if render {
                let (px, py) = (x * 16, y * 16);
                for d in 0..16isize {
                    r.set_px(px + d, py + d, [190, 196, 200, 255]);
                    r.set_px(px + 15 - d, py + d, [150, 158, 164, 255]);
                    r.set_px(px + (d + 8) % 16, py + d, [170, 178, 184, 255]);
                }
                r.rect_px(px - 1, py, 3, 16, [120, 128, 134, 255]);
                r.rect_px(px + 14, py, 3, 16, [120, 128, 134, 255]);
            }
        }
    }

    // The home dugout
    sign(&mut r, 9 * 16, 4, "HOME", 3, [30, 66, 48, 255], [250, 216, 90, 255], WHITE);
    locker_bank(&mut r, 2, 3, 15, [44, 100, 72, 255]);
    for y in [8, 13] {
        park_bench(&mut r, 3, y, 12);
    }
    r.mark_tiles(3, 17, 6, 1, CellState::Occupied);
    if render {
        r.rect_px(48, 16 * 16 + 6, 96, 28, OUT);
        r.rect_px(49, 16 * 16 + 7, 94, 26, WALNUT);
        for k in 0..9isize {
            let x = 54 + k * 10;
            let c = [[206, 150, 90, 255], [160, 100, 60, 255], [60, 56, 60, 255]][(k % 3) as usize];
            r.rect_px(x, 16 * 16 - 10, 5, 34, OUT);
            r.rect_px(x + 1, 16 * 16 - 9, 3, 32, c);
            r.rect_px(x, 16 * 16 - 12, 5, 4, c);
        }
    }
    barrel(&mut r, 13, 16, Some(WHITE));
    shelf(&mut r, 3, 22, 13, OAK, Goods::Trophies, 4);

    // Hot dogs
    neon(&mut r, 70 * 16 + 8, 2, "HOT DOGS", [255, 110, 80, 255]);
    r.mark_tiles(63, 3, 15, 2, CellState::Occupied);
    shelf(&mut r, 63, 3, 7, [206, 60, 50, 255], Goods::Bottles, 5);
    shelf(&mut r, 71, 3, 7, [206, 60, 50, 255], Goods::Bread, 5);
    super::rooms_casino::buffet_line(&mut r, 63, 9, 14, 4);
    if render {
        // An awning over the counter
        for k in 0..14isize {
            let c = if k % 2 == 0 { [214, 62, 54, 255] } else { WHITE };
            r.rect_px(63 * 16 + k * 16, 7 * 16 - 4, 16, 18, c);
            r.ellipse_px((63 * 16 + 8 + k * 16) as f32, (8 * 16 - 2) as f32, 8.0, 6.0, c);
        }
        r.hline_px(63 * 16, 77 * 16 - 1, 7 * 16 - 5, OUT);
    }
    for (x, y) in [(63, 14), (71, 14), (63, 24), (71, 24)] {
        round_table(&mut r, x, y, [240, 236, 226, 255], [214, 62, 54, 255], Laid::Dinner);
    }

    // The stands
    for (k, y) in [27isize, 32, 38, 43].into_iter().enumerate() {
        r.mark_tiles(2, y, 14, 2, CellState::Occupied);
        for step in 0..2isize {
            for s in 0..9isize {
                r.seat("seat in the stands", 46 + s * 24, y * 16 - 4 + step * 18);
            }
        }
        if render {
            let py = y * 16 - 6;
            r.tint_rect_px(36, py + 38, 222, 7, [14, 10, 10, 90]);
            for step in 0..2isize {
                r.rect_px(32, py + step * 18, 224, 19, OUT);
                r.rect_px(33, py + step * 18 + 1, 222, 9, [196, 202, 208, 255]);
                r.hline_px(33, 254, py + step * 18 + 1, WHITE);
                r.rect_px(33, py + step * 18 + 11, 222, 7, [92, 104, 112, 255]);
                for s in 0..9isize {
                    let h = tile_hash(s as usize + k * 9, step as usize);
                    if h % 4 == 0 {
                        // Somebody's cushion, cup or foam finger
                        r.rect_px(40 + s * 24, py + step * 18 - 1, 13, 7, [RED, [250, 216, 90, 255], BLUE][h / 4 % 3]);
                    }
                }
            }
        }
    }
    sign(&mut r, 9 * 16, 47 * 16 - 2, "STANDS", 2, [30, 66, 48, 255], [250, 216, 90, 255], WHITE);

    // The batting cage, in its net, with the machine at the far end
    sign(&mut r, 70 * 16, 28 * 16 + 4, "CAGE", 2, [30, 66, 48, 255], [250, 216, 90, 255], WHITE);
    r.fill_floor(64, 31, 13, 15, FloorStyle::Turf { a: [82, 144, 72, 255], b: [76, 136, 66, 255], stripe: [82, 144, 72, 255] });
    for x in [63, 77] {
        r.mark_tiles(x, 31, 1, 15, CellState::Occupied);
    }
    r.mark_tiles(63, 30, 15, 1, CellState::Occupied);
    if render {
        for y in 30 * 16..46 * 16isize {
            for x in 63 * 16..78 * 16isize {
                if (x + y) % 12 == 0 || (x - y).rem_euclid(12) == 0 {
                    r.tint_rect_px(x, y, 1, 1, [230, 236, 230, 60]);
                }
            }
        }
        for x in [63 * 16isize, 77 * 16 + 10] {
            r.rect_px(x, 29 * 16 + 8, 6, 17 * 16 - 8, OUT);
            r.rect_px(x + 1, 29 * 16 + 8, 4, 17 * 16 - 8, STEEL);
        }
        r.rect_px(63 * 16, 29 * 16 + 8, 15 * 16, 6, STEEL);
        let (x, y) = (70 * 16isize, 33 * 16isize);
        r.rect_px(x - 14, y - 8, 30, 26, OUT);
        r.rect_px(x - 12, y - 6, 26, 22, [54, 104, 176, 255]);
        for wy in [y - 2, y + 9] {
            r.ellipse_px((x + 1) as f32, wy as f32, 7.0, 5.0, OUT);
            r.ellipse_px((x + 1) as f32, wy as f32, 4.6, 3.0, [70, 70, 78, 255]);
        }
        for k in 0..16usize {
            let h = tile_hash(k, 33);
            r.ellipse_px((65 * 16 + (h % 180) as isize) as f32, (36 * 16 + (h >> 8) as isize % 130) as f32, 2.4, 2.4, WHITE);
        }
        r.rect_px(x - 6, 43 * 16, 14, 9, WHITE);
        r.stroke_rect_px(x - 36, 42 * 16 - 8, 20, 40, WHITE);
        r.stroke_rect_px(x + 18, 42 * 16 - 8, 20, 40, WHITE);
    }
    r.mark_tiles(69, 32, 2, 2, CellState::Occupied);
    r
}
