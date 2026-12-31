//! Where the town lives: the Lurve Mansion, the Yellow Cottage, the Ranch House and the Old
//! Trailer.

use super::canvas::{shade, tile_hash, FloorStyle, HiResRoom};
use super::furniture::*;
use super::pieces::*;
use super::rooms_camp::{fern, flower, piano, squirrel};
use super::rooms_casino::{chandelier, drapes, dressing_table, glow, heart_tub, neon, pool};
use super::rooms_ruins::stroke;
use super::town_shops::shell;
use crate::world::CellState;

type Spots = [(f32, f32, &'static str); 5];

// ---------------------------------------------------------------------------
// Lurve Mansion
// ---------------------------------------------------------------------------

pub(super) const LURVE_MANSION_SPOTS: Spots = [
    (0.13, 0.42, "Lounging about in the heart-shaped tub"),
    (0.50, 0.58, "Waltzing across the ballroom"),
    (0.87, 0.40, "Counting the money, twice"),
    (0.13, 0.84, "Pretending to understand the art"),
    (0.88, 0.70, "Dining at the very far end of the table"),
];

pub(super) fn build_lurve_mansion(render: bool) -> HiResRoom {
    let gold = [238, 194, 92, 255];
    let rose = [206, 62, 108, 255];
    let pal = walls([250, 226, 226, 255], [142, 52, 84, 255], gold, rose);
    let marble = tiles([250, 244, 240, 255], [74, 52, 66, 255]);
    let mut r = shell(render, &pal, marble);
    let plush = carpet([198, 84, 124, 255], [255, 214, 226, 255]);
    let vault = tiles([226, 206, 160, 255], [206, 180, 124, 255]);
    let gallery = tiles([240, 234, 226, 255], [226, 218, 208, 255]);
    r.fill_floor(1, 2, 21, 22, plush);
    r.fill_floor(58, 2, 21, 22, vault);
    r.fill_floor(1, 26, 21, 23, gallery);
    r.fill_floor(58, 26, 21, 23, carpet([104, 34, 58, 255], gold));
    r.draw_h_partition(1, 22, 24, &pal);
    r.draw_h_partition(57, 79, 24, &pal);
    r.draw_v_partition(21, 2, 49, &pal);
    r.draw_v_partition(57, 2, 49, &pal);
    for (x, y, f) in [(21, 15, plush), (57, 15, vault), (21, 36, gallery), (57, 36, marble)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // The ballroom: two stairs, two rows of columns, and hearts wherever a heart would go
    drapes(&mut r, 34, 0, 12, 92, rose);
    r.mark_tiles(34, 2, 12, 4, CellState::Occupied);
    staircase(&mut r, 24, 2, 9, 11, [248, 240, 236, 255], rose);
    staircase(&mut r, 47, 2, 9, 11, [248, 240, 236, 255], rose);
    if render {
        r.rect_px(35 * 16 + 24, 8, 112, 62, OUT);
        r.rect_px(35 * 16 + 26, 10, 108, 58, gold);
        r.rect_px(35 * 16 + 30, 14, 100, 50, [92, 44, 70, 255]);
        heart(&mut r, 639.0, 40.0, 20.0, rose);
        heart(&mut r, 634.0, 35.0, 7.0, [255, 170, 196, 255]);
        words(&mut r, 640, 36, "LURVE", 2, WHITE);
        round_rug(&mut r, 640, 430, 210.0, 142.0, &[gold, rose]);
        r.ellipse_px(640.0, 430.0, 198.0, 132.0, rose);
        r.ellipse_px(640.0, 430.0, 170.0, 112.0, gold);
        r.ellipse_px(640.0, 430.0, 167.0, 109.0, [252, 236, 232, 255]);
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            heart(&mut r, 640.0 + a.cos() * 184.0, 430.0 + a.sin() * 122.0, 7.0, [255, 214, 226, 255]);
        }
        heart(&mut r, 640.0, 436.0, 64.0, rose);
        heart(&mut r, 640.0, 434.0, 52.0, [232, 110, 150, 255]);
        words(&mut r, 640, 408, "P AND M", 2, WHITE);
        glow(&mut r, 640, 420, 240, 150, [255, 238, 200, 255], 0.35);
    }
    chandelier(&mut r, 39, 15);
    chandelier(&mut r, 31, 33);
    chandelier(&mut r, 47, 33);
    for (x, y) in [(24, 17), (54, 17), (24, 31), (54, 31), (24, 44), (54, 44)] {
        column(&mut r, x, y, [250, 240, 238, 255], gold);
    }
    statue(&mut r, 34, 9, [240, 206, 120, 255], "MEL");
    statue(&mut r, 43, 9, [240, 206, 120, 255], "PETE");
    piano(&mut r, 27, 43);
    sofa_h(&mut r, 46, 43, 6, rose, [236, 118, 156, 255], [140, 34, 70, 255], gold);
    palm(&mut r, 34, 45);
    palm(&mut r, 45, 45);

    // The bedroom, with the tub in it
    drapes(&mut r, 2, 0, 7, 40, [238, 140, 172, 255]);
    window(&mut r, 14, 0, 6, gold);
    bed(&mut r, 3, 4, WALNUT, Quilt::Hearts([240, 150, 178, 255]), Some(rose));
    nightstand(&mut r, 1, 5);
    nightstand(&mut r, 9, 5);
    heart_tub(&mut r, 12, 4);
    dressing_table(&mut r, 2, 13);
    wardrobe(&mut r, 8, 13);
    wardrobe(&mut r, 11, 13);
    shelf(&mut r, 2, 21, 9, WHITE, Goods::Boots, 9);
    armchair(&mut r, 14, 20, rose, [236, 118, 156, 255], [140, 34, 70, 255]);
    if render {
        for k in 0..36usize {
            let h = tile_hash(k, 777);
            r.ellipse_px((40 + h % 280) as f32, (150 + (h >> 9) % 220) as f32, 2.6, 1.8, if h % 2 == 0 { [255, 120, 150, 255] } else { [255, 190, 206, 255] });
        }
    }

    // The money room. It is just money.
    neon(&mut r, 68 * 16 + 8, 2, "MINE", [255, 214, 90, 255]);
    vault_door(&mut r, 60, 0);
    r.mark_tiles(66, 6, 10, 6, CellState::Occupied);
    if render {
        // A great heap of it, and a diving board
        for k in 0..900usize {
            let h = tile_hash(k, 88);
            let u = (h % 1000) as f32 / 1000.0;
            let up = ((h >> 11) % 1000) as f32 / 1000.0;
            let half = 80.0 * (1.0 - up * up);
            let (x, y) = (71.0 * 16.0 + (u - 0.5) * 2.0 * half, 190.0 - up * 76.0);
            r.ellipse_px(x, y, 4.6, 3.0, [150, 96, 24, 255]);
            r.ellipse_px(x, y - 0.8, 4.0, 2.4, if h % 5 == 0 { [255, 238, 160, 255] } else { [246, 200, 76, 255] });
            if k % 60 == 0 {
                r.ellipse_px(x, y - 3.0, 4.0, 3.4, [RED, BLUE, [70, 200, 140, 255]][k / 60 % 3]);
                r.rect_px(x as isize - 1, y as isize - 5, 2, 2, WHITE);
            }
        }
        r.rect_px(74 * 16 + 4, 5 * 16, 66, 6, OUT);
        r.rect_px(74 * 16 + 5, 5 * 16 + 1, 64, 3, [120, 196, 226, 255]);
        for x in [76 * 16 + 10, 77 * 16 + 12] {
            r.rect_px(x, 5 * 16 + 5, 4, 60, OUT);
        }
        for k in 0..5 {
            r.rect_px(76 * 16 + 12, 6 * 16 + k * 11, 18, 2, STEEL);
        }
    }
    r.mark_tiles(76, 5, 3, 4, CellState::Occupied);
    for (x, y) in [(60, 7), (60, 11), (64, 14), (74, 14)] {
        money(&mut r, x, y);
    }
    gold_bar_stack(&mut r, 69, 14);
    desk(&mut r, 65, 19, 9, WHITE, rose, Desk::Lamp);
    knight(&mut r, 76, 20, rose);

    // The gallery
    for (k, (x, w)) in [(24isize, 46isize), (90, 60), (170, 46), (236, 60)].into_iter().enumerate() {
        picture(&mut r, x + 6, 385, w, 32, GOLD, [Art::Heart, Art::Blots(5), Art::Person(rose), Art::Sea][k]);
    }
    for (x, y, cap, c) in [(3isize, 30isize, "LOVE", [250, 240, 236, 255]), (11, 30, "MONEY", [240, 206, 120, 255]), (3, 38, "PETE", [214, 224, 230, 255]), (11, 38, "PETE", [240, 206, 120, 255])] {
        statue(&mut r, x, y, c, cap);
    }
    velvet_rope(&mut r, 2, 34, 14);
    velvet_rope(&mut r, 2, 42, 14);
    r.mark_tiles(4, 45, 3, 2, CellState::Occupied);
    if render {
        // A banana. It cost a fortune.
        r.rect_px(4 * 16, 44 * 16, 48, 36, OUT);
        r.rect_px(4 * 16 + 1, 44 * 16 + 1, 46, 8, WHITE);
        r.rect_px(4 * 16 + 1, 44 * 16 + 10, 46, 25, [226, 220, 214, 255]);
        for k in 0..20isize {
            let y = 44 * 16 + 1 + ((k as f32 / 19.0 * std::f32::consts::PI).sin() * 6.0) as isize;
            r.rect_px(4 * 16 + 13 + k, y - 5, 2, 5, [250, 216, 70, 255]);
        }
        words(&mut r, 5 * 16 + 8, 45 * 16 + 2, "ART", 1, rose);
    }
    shelf(&mut r, 10, 45, 9, WHITE, Goods::Vases, 6);

    // The dining room, for two
    fireplace_hearth(&mut r, 65, 24, 7);
    chandelier(&mut r, 68, 30);
    table(&mut r, 61, 33, 15, WHITE, rose, Laid::Dinner);
    table(&mut r, 61, 41, 15, WHITE, rose, Laid::Dinner);
    super::rooms_casino::cake(&mut r, 60, 45, [255, 190, 206, 255]);
    shelf(&mut r, 66, 46, 11, WALNUT, Goods::Bottles, 11);
    r
}

// ---------------------------------------------------------------------------
// Yellow Cottage
// ---------------------------------------------------------------------------

pub(super) const COTTAGE_SPOTS: Spots = [
    (0.14, 0.40, "On mute in the home office"),
    (0.46, 0.42, "Burning the pancakes"),
    (0.86, 0.42, "Oiling a baseball glove"),
    (0.14, 0.82, "Folding the good quilt"),
    (0.86, 0.76, "Watering the seedlings"),
];

pub(super) fn build_yellow_cottage(render: bool) -> HiResRoom {
    let butter = [250, 214, 104, 255];
    let sky = [128, 190, 214, 255];
    let pal = walls([254, 238, 184, 255], [250, 250, 240, 255], butter, [96, 156, 176, 255]);
    let pine = boards([220, 172, 112, 255]);
    let mut r = shell(render, &pal, pine);
    let office = carpet([150, 182, 160, 255], [240, 240, 220, 255]);
    let tile = tiles([252, 248, 236, 255], [182, 216, 222, 255]);
    let boy = carpet([88, 140, 190, 255], [250, 250, 250, 255]);
    let bedroom = carpet([232, 190, 176, 255], [252, 240, 230, 255]);
    let sun = tiles([226, 160, 112, 255], [214, 146, 100, 255]);
    r.fill_floor(1, 2, 23, 21, office);
    r.fill_floor(26, 2, 28, 21, tile);
    r.fill_floor(56, 2, 23, 21, boy);
    r.fill_floor(1, 26, 23, 23, bedroom);
    r.fill_floor(56, 26, 23, 23, sun);
    r.draw_h_partition(1, 25, 24, &pal);
    r.draw_h_partition(55, 79, 24, &pal);
    r.draw_h_partition(25, 32, 24, &pal);
    r.draw_h_partition(48, 55, 24, &pal);
    r.draw_v_partition(24, 2, 49, &pal);
    r.draw_v_partition(55, 2, 49, &pal);
    for (x, y, f) in [(24, 14, office), (55, 14, boy), (24, 35, bedroom), (55, 35, sun)] {
        r.carve_v_doorway(x, y, 6, f, &pal);
    }

    // Two people working from home, back to back
    window(&mut r, 3, 0, 7, WHITE);
    window(&mut r, 14, 0, 7, WHITE);
    desk(&mut r, 3, 5, 8, WHITE, sky, Desk::Computer);
    desk(&mut r, 13, 5, 8, WHITE, butter, Desk::Computer);
    round_rug(&mut r, 192, 230, 88.0, 46.0, &[WHITE, sky, WHITE, butter]);
    round_table(&mut r, 10, 13, OAK, sky, Laid::Coffee);
    shelf(&mut r, 2, 20, 8, WHITE, Goods::Books, 4);
    shelf(&mut r, 13, 20, 7, WHITE, Goods::Plants, 4);
    if render {
        for (k, c) in [butter, PINK, sky, GREEN, PINK, butter].into_iter().enumerate() {
            r.rect_px(172 + (k as isize % 3) * 12, 4 + (k as isize / 3) * 12, 10, 10, c);
            r.hline_px(174 + (k as isize % 3) * 12, 179 + (k as isize % 3) * 12, 8 + (k as isize / 3) * 12, DARK);
        }
    }
    palm(&mut r, 21, 20);

    // The kitchen
    window(&mut r, 36, 0, 8, WHITE);
    kitchen(&mut r, 27, 4, 14, sky, [250, 244, 228, 255]);
    icebox(&mut r, 43, 4, butter);
    shelf(&mut r, 46, 3, 7, WHITE, Goods::Jars, 7);
    prep_island(&mut r, 34, 11, 12);
    if render {
        // Flour everywhere, and a pie cooling
        for k in 0..60usize {
            let h = tile_hash(k, 61);
            r.rect_px(34 * 16 + (h % 180) as isize, 13 * 16 + 4 + (h >> 9) as isize % 14, 2, 1, WHITE);
        }
        for (x, c) in [(570.0f32, [206, 90, 70, 255]), (640.0, [226, 176, 90, 255])] {
            r.ellipse_px(x, 178.0, 13.0, 7.0, OUT);
            r.ellipse_px(x, 177.0, 11.6, 5.8, [230, 180, 110, 255]);
            r.ellipse_px(x, 176.0, 8.6, 4.0, c);
        }
    }
    table(&mut r, 34, 17, 11, WHITE, butter, Laid::Dinner);
    for x in [36, 40] {
        hanging_lamp(&mut r, x * 16 + 8, 8 * 16, butter);
    }
    palm(&mut r, 27, 20);
    shelf(&mut r, 48, 20, 6, WHITE, Goods::Bread, 3);

    // Timmy's room
    sign(&mut r, 58 * 16 + 14, 4, "TIMMY", 2, [206, 60, 50, 255], WHITE, WHITE);
    window(&mut r, 64, 0, 6, WHITE);
    pennants(&mut r, 71 * 16, 78 * 16, 6, &[[206, 60, 50, 255], butter, WHITE]);
    bed(&mut r, 72, 4, OAK, Quilt::Stripes([206, 60, 50, 255], WHITE), None);
    nightstand(&mut r, 70, 5);
    r.mark_tiles(57, 4, 5, 2, CellState::Occupied);
    if render {
        // Bats on the wall, and the glove, and every ball he's found
        for k in 0..5isize {
            let x = (57 * 16 + 8 + k * 15) as f32;
            stroke(&mut r, &[(x, 64.0), (x, 92.0)], 4.2, 2.4, OUT);
            stroke(&mut r, &[(x, 64.0), (x, 92.0)], 3.0, 1.4, [[210, 156, 96, 255], [150, 92, 56, 255], [60, 60, 70, 255]][k as usize % 3]);
        }
        r.rect_px(57 * 16, 82, 80, 6, OAK);
        round_rug(&mut r, 1070, 230, 74.0, 46.0, &[WHITE]);
        r.ellipse_px(1070.0, 230.0, 72.0, 44.0, [250, 248, 240, 255]);
        for s in [-1.0f32, 1.0] {
            for k in 0..14 {
                let a = (k as f32 / 13.0 - 0.5) * 1.9;
                let (x, y) = (1070.0 + s * (86.0 - a.cos() * 48.0), 230.0 + a.sin() * 36.0);
                r.rect_px(x as isize - 3, y as isize, 7, 2, [206, 60, 50, 255]);
            }
        }
        for (x, y) in [(960.0f32, 200.0f32), (978.0, 214.0), (952.0, 222.0), (1180.0, 200.0)] {
            r.ellipse_px(x, y, 5.0, 5.0, OUT);
            r.ellipse_px(x, y, 3.8, 3.8, WHITE);
            r.vline_px(x as isize - 1, y as isize - 2, y as isize + 2, RED);
        }
    }
    shelf(&mut r, 58, 20, 7, OAK, Goods::Trophies, 3);
    toy_corner(&mut r, 67, 20);
    desk(&mut r, 73, 18, 5, OAK, [206, 60, 50, 255], Desk::Lamp);

    // The sitting room
    fireplace_hearth(&mut r, 26, 24, 5);
    for (k, x) in [776isize, 812, 848].into_iter().enumerate() {
        picture(&mut r, x, 387, 28, 26, OAK, [Art::Person(sky), Art::Person(PINK), Art::Person(RED)][k]);
    }
    if render {
        round_rug(&mut r, 640, 500, 118.0, 72.0, &[WHITE, sky, butter, WHITE, [232, 150, 130, 255], butter, sky, WHITE]);
    }
    sofa_h(&mut r, 36, 28, 8, [240, 200, 96, 255], [252, 226, 146, 255], [190, 146, 52, 255], WHITE);
    armchair(&mut r, 32, 31, sky, shade(sky, 30), shade(sky, -34));
    armchair(&mut r, 46, 31, sky, shade(sky, 30), shade(sky, -34));
    round_table(&mut r, 37, 31, WHITE, butter, Laid::Coffee);
    tv_console(&mut r, 38, 37);
    shelf(&mut r, 27, 44, 7, WHITE, Goods::Books, 15);
    shelf(&mut r, 46, 44, 7, WHITE, Goods::Boots, 15);
    if render {
        // The cat, asleep where it's most in the way
        r.ellipse_px(700.0, 540.0, 12.0, 8.0, OUT);
        r.ellipse_px(700.0, 540.0, 10.6, 6.6, [240, 156, 70, 255]);
        r.ellipse_px(692.0, 536.0, 6.0, 5.0, OUT);
        r.ellipse_px(692.0, 536.0, 4.8, 3.8, [250, 176, 90, 255]);
        r.rect_px(687, 529, 3, 4, [240, 156, 70, 255]);
        r.rect_px(694, 529, 3, 4, [240, 156, 70, 255]);
        for k in 0..3 {
            r.vline_px(699 + k * 4, 534, 537, [196, 110, 40, 255]);
        }
    }

    // The big bedroom
    drapes(&mut r, 2, 386, 5, 34, [250, 236, 214, 255]);
    drapes(&mut r, 17, 386, 5, 34, [250, 236, 214, 255]);
    bed(&mut r, 9, 28, WHITE, Quilt::Patchwork, None);
    nightstand(&mut r, 7, 29);
    nightstand(&mut r, 15, 29);
    wardrobe(&mut r, 2, 28);
    wardrobe(&mut r, 20, 28);
    ornate_rug(&mut r, 6, 36, 11, 6, [232, 160, 140, 255], WHITE, [246, 206, 190, 255], butter);
    bathtub(&mut r, 2, 45);
    vanity_sink(&mut r, 9, 45);
    toilet(&mut r, 14, 45);
    dressing_table(&mut r, 19, 44);

    // The sunroom
    for x in [57, 64, 71] {
        window(&mut r, x, 24, 6, WHITE);
    }
    for (k, (x, y)) in [(58, 29), (68, 29), (58, 34)].into_iter().enumerate() {
        shelf(&mut r, x, y, 8, WHITE, Goods::Plants, k + 8);
    }
    flowerbed(&mut r, 58, 41, 8, 3, 6);
    flowerbed(&mut r, 69, 41, 8, 3, 9);
    armchair(&mut r, 72, 35, [234, 214, 170, 255], [250, 238, 204, 255], [186, 156, 104, 255]);
    round_table(&mut r, 66, 36, WHITE, [234, 214, 170, 255], Laid::Coffee);
    for (x, y) in [(57, 46), (77, 46), (77, 33)] {
        palm(&mut r, x, y);
    }
    if render {
        glow(&mut r, 1080, 560, 170, 150, [255, 240, 180, 255], 0.35);
        fern(&mut r, 1070.0, 770.0, 24.0);
        fern(&mut r, 1120.0, 774.0, 20.0);
    }
    r
}

// ---------------------------------------------------------------------------
// Ranch House
// ---------------------------------------------------------------------------

pub(super) const RANCH_SPOTS: Spots = [
    (0.14, 0.40, "Shining a saddle that has never seen a horse"),
    (0.50, 0.42, "Putting boots up by the big fire"),
    (0.86, 0.40, "Stirring the chili"),
    (0.14, 0.80, "Sleeping in past six"),
    (0.86, 0.82, "Losing at pool to nobody"),
];

/// A pair of horns on a shield, on the wall.
fn longhorn(r: &mut HiResRoom, cx: isize, cy: isize) {
    let (x, y) = (cx as f32, cy as f32);
    for s in [-1.0f32, 1.0] {
        stroke(r, &[(x + s * 6.0, y - 4.0), (x + s * 30.0, y - 3.0), (x + s * 46.0, y - 12.0), (x + s * 52.0, y - 24.0)], 5.2, 2.0, OUT);
        stroke(r, &[(x + s * 6.0, y - 4.0), (x + s * 30.0, y - 3.0), (x + s * 46.0, y - 12.0), (x + s * 52.0, y - 23.0)], 3.8, 1.0, [240, 228, 200, 255]);
    }
    for (rx, ry, dy, c) in [(11.0f32, 17.0f32, 6.0f32, OUT), (9.6, 15.6, 6.0, [226, 212, 184, 255]), (6.0, 6.0, 15.0, [196, 178, 148, 255])] {
        r.ellipse_px(x, y + dy, rx, ry, c);
    }
    for s in [-1isize, 1] {
        r.rect_px(cx + s * 5 - 2, cy + 1, 4, 5, OUT);
        r.rect_px(cx + s * 2 - 1, cy + 17, 2, 3, OUT);
    }
}

/// A saddle on its stand, three tiles by two.
fn saddle(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 3, 2, CellState::Occupied);
    if !r.render_pixels {
        return;
    }
    let (x, y) = ((tx * 16 + 24) as f32, (ty * 16) as f32);
    r.tint_rect_px(tx * 16 + 4, ty * 16 + 27, 42, 6, [14, 10, 10, 90]);
    for s in [-1.0f32, 1.0] {
        stroke(r, &[(x + s * 6.0, y + 8.0), (x + s * 18.0, y + 30.0)], 2.4, 2.4, WALNUT);
    }
    r.rect_px(tx * 16 + 2, ty * 16 + 8, 44, 7, OUT);
    r.rect_px(tx * 16 + 3, ty * 16 + 9, 42, 5, OAK);
    r.ellipse_px(x, y + 3.0, 21.0, 10.0, OUT);
    r.ellipse_px(x, y + 2.4, 19.6, 8.8, col);
    r.ellipse_px(x - 2.0, y, 12.0, 4.4, shade(col, 34));
    r.rect_px(tx * 16 + 5, ty * 16 - 14, 7, 14, OUT);
    r.rect_px(tx * 16 + 6, ty * 16 - 13, 5, 12, shade(col, -20));
    r.round_rect_px(tx * 16 + 36, ty * 16 - 10, 9, 13, 3, OUT);
    r.round_rect_px(tx * 16 + 37, ty * 16 - 9, 7, 11, 2, shade(col, -20));
    r.rect_px(tx * 16 + 22, ty * 16 + 8, 3, 15, shade(col, -34));
    r.stroke_rect_px(tx * 16 + 18, ty * 16 + 21, 11, 8, STEEL);
}

/// A cowhide, flat out on the boards.
fn cowhide(r: &mut HiResRoom, cx: isize, cy: isize, s: f32) {
    r.lying(|r| {
        if !r.render_pixels {
            return;
        }
        let (x, y) = (cx as f32, cy as f32);
        for (grow, c) in [(2.0f32, [90, 60, 40, 255]), (0.0, [244, 236, 220, 255])] {
            r.ellipse_px(x, y, s + grow, s * 0.6 + grow, c);
            for (dx, dy) in [(-0.8f32, -0.5f32), (0.8, -0.5), (-0.8, 0.5), (0.8, 0.5)] {
                r.ellipse_px(x + dx * s, y + dy * s, s * 0.28 + grow, s * 0.2 + grow, c);
            }
        }
        for k in 0..11usize {
            let h = tile_hash(k, cx as usize);
            let a = (h % 628) as f32 / 100.0;
            let d = ((h >> 9) % 100) as f32 / 125.0;
            r.ellipse_px(x + a.cos() * d * s, y + a.sin() * d * s * 0.6, s * 0.13 + (h % 5) as f32, s * 0.08 + (h % 4) as f32, [120, 74, 46, 255]);
        }
    });
}

pub(super) fn build_ranch_house(render: bool) -> HiResRoom {
    let rust = [178, 74, 46, 255];
    let teal = [60, 128, 124, 255];
    let sand = [236, 206, 150, 255];
    let hide = [160, 98, 56, 255];
    let pal = walls([222, 184, 132, 255], [108, 66, 40, 255], [226, 160, 78, 255], rust);
    let plank = boards([164, 108, 64, 255]);
    let mut r = shell(render, &pal, plank);
    let terra = tiles([206, 122, 82, 255], [190, 106, 70, 255]);
    r.fill_floor(1, 2, 22, 22, deck([182, 142, 98, 255]));
    r.fill_floor(57, 2, 22, 22, terra);
    r.fill_floor(1, 26, 22, 23, carpet([150, 88, 62, 255], sand));
    r.fill_floor(57, 26, 22, 23, deck([130, 88, 58, 255]));
    r.draw_h_partition(1, 24, 24, &pal);
    r.draw_h_partition(56, 79, 24, &pal);
    r.draw_v_partition(23, 2, 49, &pal);
    r.draw_v_partition(56, 2, 49, &pal);
    for (x, y) in [(23, 15), (56, 15), (23, 36), (56, 36)] {
        r.carve_v_doorway(x, y, 6, plank, &pal);
    }

    // The great room: beams, horns, hides and a fire you could park in
    if render {
        for x in [28isize, 34, 45, 51] {
            r.tint_rect_px(x * 16 + 9, 36, 8, 720, [30, 16, 8, 34]);
        }
    }
    fireplace_hearth(&mut r, 34, 0, 12);
    longhorn(&mut r, 480, 26);
    longhorn(&mut r, 802, 26);
    cowhide(&mut r, 640, 270, 104.0);
    sofa_h(&mut r, 35, 20, 10, hide, shade(hide, 32), shade(hide, -40), OAK);
    armchair(&mut r, 29, 13, hide, shade(hide, 32), shade(hide, -40));
    armchair(&mut r, 48, 13, hide, shade(hide, 32), shade(hide, -40));
    round_table(&mut r, 37, 14, OAK, rust, Laid::Coffee);
    if render {
        // Woven, zigzag on zigzag
        let (x0, y0, w, h) = (30 * 16isize, 28 * 16isize, 20 * 16isize, 13 * 16isize);
        r.lying(|r| {
            r.rect_px(x0 - 2, y0 - 2, w + 4, h + 4, OUT);
            for y in 0..h {
                for x in 0..w {
                    let z = (y + ((x % 32) - 16).abs()) / 13;
                    r.set_px(x0 + x, y0 + y, [rust, sand, teal, sand, [120, 48, 36, 255], [236, 160, 70, 255]][(z % 6) as usize]);
                }
            }
            for x in (0..w).step_by(5) {
                r.vline_px(x0 + x, y0 - 7, y0 - 2, sand);
                r.vline_px(x0 + x, y0 + h + 1, y0 + h + 6, sand);
            }
        });
    }
    table(&mut r, 32, 32, 16, WALNUT, hide, Laid::Dinner);
    if render {
        // A wagon wheel over it for a light
        let (x, y) = (640.0f32, 420.0f32);
        glow(&mut r, 640, 500, 170, 90, SUN, 0.45);
        r.hanging(|r| {
            stroke(r, &[(x, y - 34.0), (x, y)], 1.4, 1.4, DARK);
            for (rx, c) in [(48.0f32, OUT), (46.0, OAK)] {
                for k in 0..260 {
                    let a = k as f32 / 260.0 * std::f32::consts::TAU;
                    r.ellipse_px(x + a.cos() * rx, y + a.sin() * 13.0, 3.0, 2.4, c);
                }
            }
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                stroke(r, &[(x, y), (x + a.cos() * 46.0, y + a.sin() * 13.0)], 1.6, 1.6, OAK);
                let (lx, ly) = ((x + a.cos() * 46.0) as isize, (y + a.sin() * 13.0) as isize);
                r.rect_px(lx - 2, ly - 9, 5, 8, WHITE);
                r.rect_px(lx - 1, ly - 13, 3, 4, [255, 196, 80, 255]);
            }
        });
    }
    barrel(&mut r, 25, 44, None);
    barrel(&mut r, 27, 45, Some([200, 60, 46, 255]));
    r.mark_tiles(48, 44, 5, 2, CellState::Occupied);
    if render {
        // Hats and boots by the door
        r.rect_px(48 * 16, 43 * 16, 84, 5, OUT);
        r.rect_px(48 * 16 + 1, 43 * 16 + 1, 82, 3, OAK);
        for (k, c) in [hide, [232, 214, 176, 255], [70, 52, 44, 255]].into_iter().enumerate() {
            let hx = (48 * 16 + 14 + k as isize * 27) as f32;
            r.ellipse_px(hx, 43.0 * 16.0 + 6.0, 13.0, 4.6, OUT);
            r.ellipse_px(hx, 43.0 * 16.0 + 5.4, 11.8, 3.6, c);
            r.round_rect_px(hx as isize - 7, 42 * 16 + 8, 14, 13, 4, OUT);
            r.round_rect_px(hx as isize - 6, 42 * 16 + 9, 12, 11, 3, c);
            r.rect_px(hx as isize - 6, 43 * 16, 12, 2, rust);
            for d in [0isize, 10] {
                let bx = hx as isize - 9 + d;
                r.rect_px(bx, 44 * 16 + 10, 8, 18, OUT);
                r.rect_px(bx + 1, 44 * 16 + 11, 6, 13, shade(c, -16));
                r.rect_px(bx - 2, 45 * 16 + 7, 10, 5, OUT);
            }
        }
    }

    // The tack room
    sign(&mut r, 150, 4, "TACK", 2, rust, sand, CREAM);
    if render {
        for k in 0..5isize {
            // Coils of rope and horseshoes along the wall
            let x = (200 + k * 32) as f32;
            for (rad, c) in [(11.0f32, OUT), (10.0, if k % 2 == 0 { sand } else { STEEL }), (6.6, OUT), (5.6, [222, 184, 132, 255])] {
                r.ellipse_px(x, 17.0, rad, rad, c);
            }
            if k % 2 == 1 {
                r.rect_px(x as isize - 4, 19, 8, 11, [222, 184, 132, 255]);
            }
        }
    }
    for (k, (x, y)) in [(3isize, 6isize), (9, 6), (15, 6), (3, 13), (9, 13)].into_iter().enumerate() {
        saddle(&mut r, x, y, [hide, [98, 56, 38, 255], rust, [70, 50, 44, 255], [196, 140, 84, 255]][k]);
    }
    shelf(&mut r, 2, 20, 9, OAK, Goods::Boots, 2);
    sacks(&mut r, 14, 20, 3, sand);

    // The kitchen
    window(&mut r, 65, 0, 7, WHITE);
    kitchen(&mut r, 59, 4, 14, teal, [214, 170, 120, 255]);
    icebox(&mut r, 75, 4, WHITE);
    prep_island(&mut r, 62, 11, 11);
    shelf(&mut r, 76, 11, 3, OAK, Goods::Tins, 4);
    table(&mut r, 62, 17, 12, OAK, teal, Laid::Dinner);
    if render {
        for k in 0..8isize {
            // Chilis, drying
            let x = 58 * 16 + 10 + k * 9;
            r.ellipse_px(x as f32, (24 + k % 3 * 3) as f32, 2.0, 6.0, [200, 46, 36, 255]);
            r.rect_px(x - 1, 14 + k % 3 * 3, 2, 5, GREEN);
        }
        r.hline_px(58 * 16 + 6, 58 * 16 + 78, 14, DARK);
    }

    // The bedroom
    picture(&mut r, 180, 386, 56, 26, OAK, Art::Hills);
    bed(&mut r, 9, 28, WALNUT, Quilt::Stripes(rust, sand), None);
    nightstand(&mut r, 7, 29);
    nightstand(&mut r, 15, 29);
    wardrobe(&mut r, 2, 28);
    cowhide(&mut r, 190, 620, 62.0);
    shelf(&mut r, 2, 35, 5, OAK, Goods::Books, 12);
    bathtub(&mut r, 2, 45);
    vanity_sink(&mut r, 9, 45);
    toilet(&mut r, 13, 45);
    armchair(&mut r, 18, 44, teal, shade(teal, 32), shade(teal, -34));

    // The den
    neon(&mut r, 62 * 16, 386, "SALOON", [255, 150, 70, 255]);
    longhorn(&mut r, 73 * 16, 24 * 16 + 24);
    pool_table(&mut r, 62, 32);
    dartboard(&mut r, 58 * 16, 401);
    jukebox(&mut r, 76, 29);
    service_counter_h(&mut r, 59, 43, 12, [206, 140, 84, 255], [96, 58, 38, 255], sand);
    for x in [60, 63, 66, 69] {
        bar_stool(&mut r, x, 41, rust);
    }
    shelf(&mut r, 73, 45, 5, WALNUT, Goods::Bottles, 21);
    cask(&mut r, 73, 38);
    r
}

// ---------------------------------------------------------------------------
// Old Trailer
// ---------------------------------------------------------------------------

pub(super) const TRAILER_SPOTS: Spots = [
    (0.13, 0.40, "Looking under the mattress for savings"),
    (0.42, 0.38, "Hitting the television until it works"),
    (0.86, 0.38, "Heating up a can of beans"),
    (0.18, 0.78, "Telling the flamingos about the old days"),
    (0.86, 0.80, "Fixing the truck, as ever"),
];

/// A flamingo, on one leg, on the lawn.
fn flamingo(r: &mut HiResRoom, x: f32, y: f32, left: bool) {
    r.at_size(0.65, x, y, |r| {
        r.stood_on(x - 7.0, x + 7.0, y, 10.0);
        let s = if left { -1.0f32 } else { 1.0 };
        let pink = [250, 130, 160, 255];
        stroke(r, &[(x, y), (x, y - 16.0)], 0.9, 0.9, DARK);
        r.ellipse_px(x, y - 20.0, 10.0, 6.6, OUT);
        stroke(r, &[(x + s * 7.0, y - 22.0), (x + s * 11.0, y - 29.0), (x + s * 7.0, y - 36.0), (x + s * 11.0, y - 40.0)], 3.0, 2.6, OUT);
        r.ellipse_px(x, y - 20.0, 8.8, 5.4, pink);
        stroke(r, &[(x + s * 7.0, y - 22.0), (x + s * 11.0, y - 29.0), (x + s * 7.0, y - 36.0), (x + s * 11.0, y - 40.0)], 1.8, 1.6, pink);
        r.ellipse_px(x - s * 2.0, y - 20.0, 5.0, 2.6, [224, 90, 126, 255]);
        r.rect_px((x + s * 14.0) as isize - 1, y as isize - 40, 3, 4, DARK);
    });
}

/// A lawn chair in webbing.
fn lawn_chair(r: &mut HiResRoom, tx: isize, ty: isize, col: Rgba) {
    r.mark_tiles(tx, ty, 2, 1, CellState::Occupied);
    r.seat("lawn chair", tx * 16 + 16, ty * 16);
    if !r.render_pixels {
        return;
    }
    let (x, y) = (tx * 16 + 2, ty * 16 - 12);
    r.tint_rect_px(x + 1, y + 26, 28, 4, [14, 10, 10, 80]);
    for px in [x, x + 25] {
        r.rect_px(px, y, 3, 28, [206, 212, 218, 255]);
        r.rect_px(px - 1, y + 11, 5, 3, WHITE);
    }
    for k in 0..4isize {
        r.rect_px(x + 3, y + 1 + k * 4, 22, 3, if k % 2 == 0 { col } else { WHITE });
        r.rect_px(x + 3 + k * 6, y + 16, 4, 6, if k % 2 == 0 { col } else { WHITE });
    }
}

pub(super) fn build_old_trailer(render: bool) -> HiResRoom {
    let avocado = [150, 164, 82, 255];
    let mustard = [222, 170, 66, 255];
    let brown = [132, 84, 50, 255];
    let pal = walls([206, 172, 120, 255], [122, 78, 46, 255], [214, 206, 190, 255], [110, 120, 60, 255]);
    let lino = tiles([226, 212, 176, 255], [204, 184, 136, 255]);
    let mut r = shell(render, &pal, lino);
    let shag = carpet([190, 112, 54, 255], [222, 150, 80, 255]);
    let dirt = FloorStyle::Turf { a: [170, 152, 96, 255], b: [162, 144, 90, 255], stripe: [176, 158, 100, 255] };
    r.fill_floor(1, 2, 46, 20, shag);
    r.fill_floor(1, 25, 78, 24, dirt);
    // Long and thin: bedroom, sitting room, kitchen, bath
    r.draw_h_partition(1, 79, 22, &pal);
    r.draw_v_partition(20, 2, 22, &pal);
    r.draw_v_partition(68, 2, 22, &pal);
    r.carve_v_doorway(20, 13, 6, shag, &pal);
    r.carve_v_doorway(68, 13, 6, lino, &pal);
    r.carve_h_doorway(37, 22, 6, lino, &pal);
    if render {
        // Fake wood panelling, everywhere there's wall
        for x in (4..1276isize).step_by(9) {
            r.vline_px(x, 5, 17, [176, 142, 92, 255]);
        }
        // Outside of the thing: tin, a stripe, and rust
        for y in 0..34isize {
            for x in 16..1264isize {
                if (37 * 16..43 * 16).contains(&x) {
                    continue;
                }
                let c = if (12..19).contains(&y) { [206, 116, 62, 255] } else if y % 6 == 0 { [180, 184, 180, 255] } else { [222, 224, 216, 255] };
                r.set_px(x, 22 * 16 + 14 + y, if y == 0 || y == 33 { OUT } else { c });
            }
        }
        for k in 0..40usize {
            let h = tile_hash(k, 313);
            let x = 24 + (h % 1220) as isize;
            if !(36 * 16..44 * 16).contains(&x) {
                r.rect_px(x, 22 * 16 + 34 + (h >> 11) as isize % 8, 2, 4 + (h >> 5) as isize % 7, [170, 100, 56, 255]);
            }
        }
        for x in [120isize, 300, 480, 820, 1000, 1160] {
            r.rect_px(x, 22 * 16 + 17, 54, 16, OUT);
            r.rect_px(x + 2, 22 * 16 + 19, 50, 12, [255, 226, 150, 255]);
            r.rect_px(x + 2, 22 * 16 + 19, 12, 12, [206, 90, 70, 255]);
            r.rect_px(x + 40, 22 * 16 + 19, 12, 12, [206, 90, 70, 255]);
        }
    }

    // Robert's bedroom, and his savings
    window(&mut r, 3, 0, 5, [214, 206, 190, 255]);
    bed(&mut r, 3, 4, brown, Quilt::Patchwork, None);
    nightstand(&mut r, 9, 5);
    wardrobe(&mut r, 12, 3);
    shelf(&mut r, 15, 4, 5, brown, Goods::Tins, 2);
    r.mark_tiles(2, 17, 7, 2, CellState::Occupied);
    if render {
        // Coffee cans. Every one of them is full of coins.
        for k in 0..11isize {
            let (row, i) = if k < 6 { (0, k) } else { (1, k - 6) };
            let (x, y) = (34 + i * 17 + row * 8, 17 * 16 + 10 - row * 15);
            r.rect_px(x, y, 15, 17, OUT);
            r.rect_px(x + 1, y + 1, 13, 15, [[200, 60, 46, 255], [60, 110, 160, 255], [66, 130, 80, 255]][(k % 3) as usize]);
            r.rect_px(x + 1, y + 6, 13, 6, CREAM);
            r.ellipse_px((x + 7) as f32, y as f32, 6.6, 3.0, OUT);
            r.ellipse_px((x + 7) as f32, y as f32, 5.4, 2.2, if k % 4 == 3 { [120, 120, 126, 255] } else { [250, 206, 80, 255] });
        }
        sign(&mut r, 88, 18 * 16 + 14, "NOT MONEY", 1, CREAM, brown, DARK);
        for k in 0..7usize {
            let h = tile_hash(k, 19);
            r.ellipse_px((150 + h % 130) as f32, (190 + (h >> 8) % 110) as f32, 6.0, 3.6, [[96, 120, 150, 255], WHITE, [170, 70, 60, 255]][k % 3]);
        }
    }

    // The sitting room
    window(&mut r, 24, 0, 6, [214, 206, 190, 255]);
    window(&mut r, 40, 0, 6, [214, 206, 190, 255]);
    picture(&mut r, 520, 4, 44, 28, OAK, Art::Redwoods);
    sofa_h(&mut r, 24, 4, 8, mustard, shade(mustard, 30), shade(mustard, -44), brown);
    armchair(&mut r, 35, 5, avocado, shade(avocado, 28), shade(avocado, -34));
    r.mark_tiles(27, 13, 3, 2, CellState::Occupied);
    if render {
        round_rug(&mut r, 500, 160, 76.0, 34.0, &[brown, mustard, avocado, mustard]);
        // The set, with a coat hanger for an aerial
        r.at_size(0.68, 456.0, 242.0, |r| {
            let (x, y) = (26 * 16isize, 12 * 16isize);
            stroke(r, &[((x + 40) as f32, y as f32), ((x + 22) as f32, (y - 24) as f32)], 0.9, 0.9, STEEL);
            stroke(r, &[((x + 40) as f32, y as f32), ((x + 60) as f32, (y - 22) as f32)], 0.9, 0.9, STEEL);
            r.rect_px(x, y, 80, 50, OUT);
            r.rect_px(x + 2, y + 2, 76, 42, brown);
            r.round_rect_px(x + 7, y + 6, 48, 33, 6, OUT);
            for d in 0..29isize {
                r.hline_px(x + 9, x + 52, y + 8 + d, if tile_hash(d as usize, 3) % 3 == 0 { [196, 214, 220, 255] } else { [120, 146, 160, 255] });
            }
            for d in 0..2isize {
                r.ellipse_px((x + 66) as f32, (y + 14 + d * 14) as f32, 5.0, 5.0, OUT);
                r.ellipse_px((x + 66) as f32, (y + 14 + d * 14) as f32, 3.6, 3.6, CREAM);
            }
        });
        // A bucket under the leak
        r.rect_px(560, 270, 22, 18, OUT);
        r.rect_px(562, 272, 18, 15, STEEL);
        r.ellipse_px(571.0, 271.0, 10.0, 3.6, [120, 190, 220, 255]);
        for k in 0..3 {
            r.rect_px(570, 180 + k * 28, 2, 6, [140, 200, 230, 255]);
        }
    }
    r.mark_tiles(35, 17, 2, 1, CellState::Occupied);
    shelf(&mut r, 24, 19, 8, brown, Goods::Curios, 7);
    // The kitchen end
    r.fill_floor(47, 2, 21, 20, lino);
    window(&mut r, 54, 0, 5, [214, 206, 190, 255]);
    kitchen(&mut r, 49, 4, 13, avocado, mustard);
    icebox(&mut r, 64, 4, avocado);
    table(&mut r, 50, 12, 8, [226, 226, 220, 255], [200, 70, 54, 255], Laid::Coffee);
    crate_barrel_stack(&mut r, 62, 17);
    if render {
        string_lights(&mut r, 47 * 16, 67 * 16, 40);
    }
    // The bath
    bathtub(&mut r, 71, 4);
    toilet(&mut r, 76, 9);
    vanity_sink(&mut r, 71, 9);
    r.mark_tiles(71, 19, 6, 1, CellState::Occupied);
    if render {
        // Washing, on a line across it
        r.hline_px(70 * 16, 79 * 16 - 4, 18 * 16, DARK);
        for (k, c) in [WHITE, [200, 70, 54, 255], [96, 120, 150, 255], WHITE, mustard].into_iter().enumerate() {
            let x = 70 * 16 + 10 + k as isize * 26;
            r.rect_px(x, 18 * 16, 19, 24, OUT);
            r.rect_px(x + 1, 18 * 16, 17, 23, c);
            r.rect_px(x + 3, 18 * 16 - 2, 2, 5, OAK);
            r.rect_px(x + 14, 18 * 16 - 2, 2, 5, OAK);
        }
    }

    // The steps, the porch and the yard
    if render {
        r.fill_floor(33, 25, 14, 5, deck([168, 122, 78, 255]));
        r.rect_px(33 * 16, 30 * 16, 14 * 16, 7, OUT);
        r.rect_px(33 * 16, 30 * 16, 14 * 16, 5, [120, 80, 48, 255]);
        string_lights(&mut r, 33 * 16, 47 * 16, 25 * 16 + 6);
        r.lying(|r| {
            for y in 31 * 16..784isize {
                let sway = ((y as f32 * 0.03).sin() * 9.0) as isize;
                for x in 640 - 44 + sway..640 + 44 + sway {
                    if tile_hash(x as usize, y as usize) % 9 > 0 {
                        r.set_px(x, y, shade([196, 164, 112, 255], (tile_hash(y as usize, x as usize) % 16) as i16 - 8));
                    }
                }
            }
        });
        for k in 0..130usize {
            let h = tile_hash(k, 515);
            let (x, y) = ((30 + h % 1210) as isize, (440 + (h >> 11) % 330) as isize);
            if (x - 640).abs() > 70 {
                for d in -2..=2isize {
                    r.vline_px(x + d * 2, y - 6 + d.abs() * 2, y, if h % 2 == 0 { [132, 150, 74, 255] } else { [196, 178, 104, 255] });
                }
            }
        }
        for k in 0..18usize {
            let h = tile_hash(k, 99);
            flower(&mut r, (30 + h % 500) as f32, (450 + (h >> 9) % 320) as f32, [WHITE, mustard][k % 2]);
        }
    }
    lawn_chair(&mut r, 34, 27, [70, 150, 110, 255]);
    lawn_chair(&mut r, 44, 27, [226, 120, 60, 255]);
    // The fire in the drum, with chairs round it
    r.mark_tiles(14, 35, 2, 2, CellState::Occupied);
    if render {
        glow(&mut r, 240, 560, 110, 70, [255, 170, 80, 255], 0.6);
        r.rect_px(224, 552, 34, 40, OUT);
        r.rect_px(226, 552, 30, 38, [140, 84, 54, 255]);
        for dy in [562isize, 576] {
            r.hline_px(226, 255, dy, [96, 54, 36, 255]);
        }
        r.ellipse_px(241.0, 552.0, 17.0, 6.0, OUT);
        r.ellipse_px(241.0, 552.0, 15.0, 4.6, [255, 150, 50, 255]);
        for (dx, h, c) in [(-8.0f32, 18.0f32, [250, 110, 40, 255]), (0.0, 30.0, [255, 160, 50, 255]), (7.0, 20.0, [250, 110, 40, 255]), (1.0, 16.0, [255, 230, 130, 255])] {
            stroke(&mut r, &[(241.0 + dx, 553.0), (241.0 + dx * 0.6, 553.0 - h)], 5.0, 0.8, c);
        }
    }
    lawn_chair(&mut r, 9, 35, [80, 140, 200, 255]);
    lawn_chair(&mut r, 19, 35, [226, 120, 60, 255]);
    lawn_chair(&mut r, 14, 41, [70, 150, 110, 255]);
    for (x, y, l) in [(60.0f32, 480.0f32, false), (92.0, 500.0, true), (430.0, 470.0, false), (464.0, 490.0, true), (470.0, 700.0, true), (60.0, 740.0, false)] {
        flamingo(&mut r, x, y, l);
    }
    tyres(&mut r, 3, 41, 3);
    flowerbed(&mut r, 21, 43, 8, 3, 4);
    // A satellite dish that gets one channel
    r.mark_tiles(28, 34, 2, 2, CellState::Occupied);
    if render {
        r.rect_px(462, 548, 5, 30, OUT);
        r.ellipse_px(462.0, 540.0, 24.0, 18.0, OUT);
        r.ellipse_px(462.0, 539.0, 22.4, 16.4, [206, 212, 216, 255]);
        r.ellipse_px(458.0, 535.0, 13.0, 9.0, [232, 236, 238, 255]);
        stroke(&mut r, &[(462.0, 539.0), (476.0, 524.0)], 1.2, 1.2, DARK);
        r.ellipse_px(476.0, 524.0, 3.0, 3.0, RED);
    }
    // The truck, on blocks, and what came out of it
    car(&mut r, 57, 34, [92, 146, 154, 255], true);
    if render {
        let foot = car_foot(57, 34);
        r.at_size(CAR, foot.0, foot.1, |r| {
            for (x, w) in [(57 * 16 + 18, 24isize), (57 * 16 + 116, 24)] {
                r.rect_px(x, 38 * 16 - 8, w, 14, OUT);
                r.rect_px(x + 1, 38 * 16 - 7, w - 2, 12, [176, 170, 160, 255]);
            }
        });
        r.ellipse_px(1010.0, 626.0, 46.0, 9.0, [54, 46, 40, 255]);
        for k in 0..9usize {
            let h = tile_hash(k, 222);
            r.rect_px((940 + h % 190) as isize, (640 + (h >> 8) % 40) as isize, 5 + (h % 6) as isize, 3, [STEEL, [150, 90, 56, 255], DARK][k % 3]);
        }
    }
    tool_chest(&mut r, 70, 35, [200, 60, 46, 255]);
    tyres(&mut r, 74, 41, 4);
    r.mark_tiles(52, 43, 4, 2, CellState::Occupied);
    if render {
        // An icebox that's been outside for years, and the mailbox
        r.rect_px(52 * 16, 42 * 16, 60, 40, OUT);
        r.rect_px(52 * 16 + 1, 42 * 16 + 1, 58, 38, [226, 226, 216, 255]);
        r.hline_px(52 * 16 + 2, 52 * 16 + 57, 42 * 16 + 14, [150, 150, 146, 255]);
        words(&mut r, 52 * 16 + 30, 42 * 16 + 22, "BAIT", 2, [60, 110, 160, 255]);
        r.rect_px(45 * 16 + 6, 44 * 16 + 4, 4, 34, WALNUT);
        r.round_rect_px(45 * 16 - 6, 43 * 16 + 4, 28, 16, 5, OUT);
        r.round_rect_px(45 * 16 - 4, 43 * 16 + 6, 24, 12, 4, [150, 156, 162, 255]);
        r.rect_px(45 * 16 + 20, 43 * 16 - 4, 3, 12, RED);
    }
    squirrel(&mut r, 1130.0, 760.0, true);
    r.mark_tiles(45, 45, 1, 1, CellState::Occupied);
    pool(&mut r, 62, 43, 9, 4);
    tree(&mut r, 76, 31, 34.0, [120, 146, 66, 255]);
    r
}
