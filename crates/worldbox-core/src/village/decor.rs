//! Town decor sprites: the standing pieces (street lamps, benches, planters, barrels, shrubs, a
//! mailbox, the welcome sign, boulders, a picnic table, a woodpile, flagpoles and a scarecrow)
//! that the game draws on top of decor tiles, Y-sorted with the people and the redwoods.
//!
//! Each is drawn with the town's `Canvas` (same palette rules and dark 1px outline as the
//! buildings) and returned as RGBA with a soft, see-through ground shadow. The flat decor kinds
//! (flower beds, picket fences, wildflowers) are painted into the ground by the game instead.

use super::Canvas;
use crate::world::TileKind;

/// World units per art pixel: the same scale as the redwoods and the people.
pub const DECOR_UNITS_PER_PX: f32 = 0.875;

/// One decor sprite: `w x h` row-major RGBA pixels. The object stands on row `h - 1 - foot`.
pub struct DecorSprite {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
    /// Rows below the object's lowest solid row (only ground shadow is drawn there).
    pub foot: usize,
}

const OUTLINE: &str = "#1c1a1d";
/// Palette entry drawn as a soft, see-through ground shadow.
const SHADOW: &str = "#101c0e";
const SHADOW_ALPHA: u8 = 92;

/// How many looks a decor kind has (0 for kinds that are not standing sprites).
pub fn decor_variants(kind: TileKind) -> usize {
    match kind {
        TileKind::Bush | TileKind::Planter | TileKind::MarketStall => 3,
        TileKind::StreetTree => 5,
        TileKind::Boulder => 2,
        k if k.is_sprite_decor() => 1,
        _ => 0,
    }
}

/// The look a decor tile gets, so every client draws the same one.
pub fn decor_variant_for_tile(kind: TileKind, x: usize, y: usize) -> usize {
    let n = decor_variants(kind).max(1);
    let h = x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503) ^ 0x9e37;
    (h >> 3) % n
}

/// The standing sprite for a decor kind and look, or `None` for kinds painted into the ground.
pub fn decor_sprite(kind: TileKind, variant: usize) -> Option<DecorSprite> {
    let c = match kind {
        TileKind::LampPost => lamp_post(),
        TileKind::Bench => bench(),
        TileKind::Planter => planter(variant % 3),
        TileKind::Barrel => barrel(),
        TileKind::Bush => bush(variant % 3),
        TileKind::Mailbox => mailbox(),
        TileKind::WelcomeSign => welcome_sign(),
        TileKind::Boulder => boulder(variant % 2),
        TileKind::PicnicTable => picnic_table(),
        TileKind::Woodpile => woodpile(),
        TileKind::Flagpole => flagpole(),
        TileKind::Scarecrow => scarecrow(),
        TileKind::Hydrant => hydrant(),
        TileKind::TrashCan => trash_can(),
        TileKind::StreetSign => street_sign(),
        TileKind::MarketStall => market_stall(variant % 3),
        TileKind::Swings => swings(),
        TileKind::BikeRack => bike_rack(),
        TileKind::Fountain => fountain(),
        TileKind::StreetClock => street_clock(),
        TileKind::StreetTree => street_tree(variant % 5),
        _ => return None,
    };
    Some(to_sprite(&c))
}

fn hex(s: &str) -> [u8; 3] {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

fn to_sprite(c: &Canvas) -> DecorSprite {
    let pal: Vec<[u8; 4]> = c
        .palette
        .iter()
        .map(|s| {
            let [r, g, b] = hex(s);
            [r, g, b, if *s == SHADOW { SHADOW_ALPHA } else { 255 }]
        })
        .collect();
    let px: Vec<[u8; 4]> = c
        .px
        .iter()
        .map(|&i| if i == 0 { [0, 0, 0, 0] } else { pal[i as usize - 1] })
        .collect();
    // The object stands on its lowest solid row; only shadow lies below that.
    let lowest = (0..c.h)
        .rev()
        .find(|&y| (0..c.w).any(|x| px[y * c.w + x][3] == 255))
        .unwrap_or(c.h - 1);
    DecorSprite { w: c.w, h: c.h, px, foot: c.h - 1 - lowest }
}

/// Soft elliptical ground shadow, laid only where nothing is drawn yet.
fn shadow(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, idx: u8) {
    for y in 0..c.h as isize {
        for x in 0..c.w as isize {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            let i = y as usize * c.w + x as usize;
            if dx * dx + dy * dy <= 1.0 && c.px[i] == 0 {
                c.px[i] = idx;
            }
        }
    }
}

/// Filled ellipse sampled at pixel centres (rounder than `Canvas::circle` at these tiny sizes).
fn blob(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, col: u8) {
    for y in 0..c.h as isize {
        for x in 0..c.w as isize {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                c.set(x, y, col);
            }
        }
    }
}

/// Cast-iron street lamp with a lit lantern (11x28).
fn lamp_post() -> Canvas {
    // 1 outline 2 iron dark 3 iron mid 4 iron hi 5 glass bright 6 glass glow 7 shadow
    let mut c = Canvas::new(11, 28, &[OUTLINE, "#262a30", "#434a54", "#717b88", "#fff6c8", "#f2c255", SHADOW]);
    // Finial and cap
    c.set(5, 1, 4);
    c.hline(4, 6, 2, 3);
    c.set(4, 2, 4);
    c.hline(3, 7, 3, 3);
    c.hline(3, 4, 3, 4);
    c.hline(2, 8, 4, 2);
    // Lantern: iron frame round warm glass
    c.rect(3, 5, 5, 5, 2);
    c.rect(4, 5, 3, 2, 5);
    c.rect(4, 7, 3, 3, 6);
    c.set(4, 5, 5);
    c.hline(2, 8, 10, 2);
    c.hline(3, 7, 11, 3);
    // Post with a collar
    c.vline(5, 12, 23, 3);
    c.set(5, 12, 4);
    c.hline(4, 6, 17, 2);
    c.set(4, 17, 4);
    // Stepped base
    c.hline(4, 6, 22, 3);
    c.rect(3, 23, 5, 2, 2);
    c.hline(3, 5, 23, 3);
    c.auto_silhouette_outline(1, 7);
    shadow(&mut c, 5.5, 25.8, 4.2, 1.4, 7);
    c
}

/// Wooden slatted park bench on iron ends (20x13).
fn bench() -> Canvas {
    // 1 outline 2 wood dark 3 wood mid 4 wood hi 5 iron 6 iron hi 7 shadow
    let mut c = Canvas::new(20, 13, &[OUTLINE, "#6e4127", "#a0643a", "#cf9459", "#2c3036", "#5b626b", SHADOW]);
    // Backrest: two slats with a gap
    c.hline(2, 17, 2, 4);
    c.hline(2, 17, 3, 3);
    c.hline(2, 17, 5, 4);
    c.hline(2, 17, 6, 2);
    // Seat: lit top, front edge in shade
    c.hline(2, 17, 7, 4);
    c.hline(2, 17, 8, 3);
    c.hline(2, 17, 9, 2);
    // Iron ends: back post, armrest and legs
    for x in [1isize, 18] {
        c.vline(x, 2, 11, 5);
        c.set(x, 2, 6);
    }
    c.hline(0, 1, 6, 6);
    c.hline(18, 19, 6, 6);
    c.vline(3, 10, 11, 5);
    c.vline(16, 10, 11, 5);
    c.auto_silhouette_outline(1, 7);
    shadow(&mut c, 10.0, 11.8, 9.0, 1.4, 7);
    c
}

/// Half-barrel planter of flowers (13x14): 0 red geraniums, 1 marigolds, 2 petunias.
fn planter(variant: usize) -> Canvas {
    let (bloom, bloom_hi) = match variant {
        0 => ("#d8333a", "#f57373"),
        1 => ("#ef9f22", "#ffd65c"),
        _ => ("#8a4cc0", "#c595f0"),
    };
    // 1 outline 2 stave dark 3 stave mid 4 stave hi 5 hoop 6 soil 7 leaf dark 8 leaf 9 leaf hi
    // 10 bloom 11 bloom hi 12 shadow
    let mut c = Canvas::new(
        13,
        14,
        &[OUTLINE, "#6a3f24", "#946039", "#b97d4b", "#3b3a3a", "#4a3324", "#2f6b34", "#47883f", "#6aa74f", bloom, bloom_hi, SHADOW],
    );
    // Barrel: slightly bulging staves with two iron hoops
    c.hline(2, 10, 7, 3);
    c.rect(1, 8, 11, 4, 3);
    c.hline(2, 10, 12, 3);
    for x in [3isize, 5, 7, 9] {
        c.vline(x, 8, 12, 2);
    }
    c.vline(2, 8, 11, 4);
    c.hline(1, 11, 8, 5);
    c.hline(1, 11, 11, 5);
    c.hline(2, 10, 7, 6);
    // Foliage mound
    blob(&mut c, 6.5, 5.0, 5.6, 3.2, 7);
    blob(&mut c, 6.0, 4.4, 4.6, 2.6, 8);
    for (x, y) in [(3isize, 4isize), (6, 2), (9, 4), (5, 5)] {
        c.set(x, y, 9);
    }
    // Blooms: 2x2 clusters with a lit corner
    for (x, y) in [(2isize, 4isize), (5, 2), (8, 3), (10, 5), (6, 5), (3, 6)] {
        c.rect(x, y, 2, 2, 10);
        c.set(x, y, 11);
    }
    c.auto_silhouette_outline(1, 12);
    shadow(&mut c, 6.5, 13.0, 5.8, 1.2, 12);
    c
}

/// Oak barrel with iron hoops (11x14).
fn barrel() -> Canvas {
    // 1 outline 2 stave dark 3 stave mid 4 stave hi 5 hoop 6 hoop hi 7 lid 8 shadow
    let mut c = Canvas::new(11, 14, &[OUTLINE, "#5e3820", "#8a5530", "#b27542", "#34302d", "#6d665e", "#c08a55", SHADOW]);
    c.rect(2, 3, 7, 9, 3);
    c.vline(1, 5, 10, 3);
    c.vline(9, 5, 10, 2);
    c.vline(2, 3, 11, 4);
    for x in [4isize, 6, 8] {
        c.vline(x, 4, 11, 2);
    }
    c.hline(1, 9, 5, 5);
    c.hline(1, 9, 10, 5);
    c.set(2, 5, 6);
    c.set(2, 10, 6);
    // Lid seen from above
    c.hline(3, 7, 1, 2);
    c.hline(2, 8, 2, 7);
    c.hline(2, 8, 3, 2);
    c.set(4, 2, 4);
    c.auto_silhouette_outline(1, 8);
    shadow(&mut c, 5.5, 13.0, 4.8, 1.1, 8);
    c
}

/// Round garden shrub (17x14): 0 plain, 1 blue hydrangea, 2 pink roses.
fn bush(variant: usize) -> Canvas {
    let (f1, f2) = match variant {
        1 => ("#6f8fe0", "#a99be8"),
        2 => ("#e0507f", "#f799b8"),
        _ => ("#7fb85b", "#9dcb6c"),
    };
    // 1 outline 2 leaf deep 3 leaf mid 4 leaf hi 5 flower 6 flower hi 7 shadow
    let mut c = Canvas::new(17, 14, &[OUTLINE, "#285c30", "#3f7f3b", "#5f9e4b", f1, f2, SHADOW]);
    blob(&mut c, 5.0, 8.0, 4.2, 3.8, 2);
    blob(&mut c, 12.0, 8.0, 4.2, 3.8, 2);
    blob(&mut c, 8.5, 5.5, 5.2, 4.5, 2);
    blob(&mut c, 4.6, 7.2, 3.2, 2.8, 3);
    blob(&mut c, 8.0, 4.8, 4.0, 3.2, 3);
    blob(&mut c, 11.6, 7.4, 3.0, 2.6, 3);
    for (x, y) in [(6isize, 3isize), (7, 3), (5, 4), (3, 6), (10, 6), (11, 5)] {
        c.set(x, y, 4);
    }
    if variant == 0 {
        // New growth: a few pale leaves
        for (x, y) in [(4isize, 8isize), (9, 4), (12, 8), (7, 7)] {
            c.set(x, y, 5);
        }
        c.set(10, 3, 6);
    } else {
        for (x, y) in [(3isize, 6isize), (7, 2), (11, 5), (6, 8), (12, 9), (9, 6)] {
            c.rect(x, y, 2, 2, 5);
            c.set(x, y, 6);
        }
    }
    c.auto_silhouette_outline(1, 7);
    shadow(&mut c, 8.5, 12.6, 7.6, 1.4, 7);
    c
}

/// Rural mailbox on a cedar post, flag up (11x16).
fn mailbox() -> Canvas {
    // 1 outline 2 box dark 3 box mid 4 box hi 5 post 6 post hi 7 flag red 8 shadow
    let mut c = Canvas::new(11, 16, &[OUTLINE, "#2f343b", "#4f5862", "#8892a0", "#6b4a2e", "#946a43", "#d23a33", SHADOW]);
    // Rounded box seen from the front-side
    c.hline(3, 7, 2, 4);
    c.rect(2, 3, 7, 4, 3);
    c.hline(3, 7, 3, 4);
    c.vline(2, 3, 6, 2);
    c.hline(2, 8, 7, 2);
    // Raised red flag
    c.vline(8, 1, 5, 7);
    c.set(9, 1, 7);
    c.set(9, 2, 7);
    // Post
    c.vline(5, 8, 14, 5);
    c.vline(4, 8, 14, 6);
    c.auto_silhouette_outline(1, 8);
    shadow(&mut c, 5.0, 15.0, 3.6, 1.0, 8);
    c
}

/// The town's welcome sign: a green painted board under a little shingle cap on two log posts,
/// with a bed of flowers at its foot (48x30).
fn welcome_sign() -> Canvas {
    // 1 outline 2 wood dark 3 wood mid 4 wood hi 5 board green 6 board dark 7 cream 8 gold
    // 9 roof dark 10 roof mid 11 flower red 12 flower yellow 13 leaf 14 leaf dark 15 shadow
    let mut c = Canvas::new(
        48,
        30,
        &[
            OUTLINE, "#5e3720", "#8a5432", "#b47848", "#2f5a42", "#224332", "#f4ead0", "#e6b84e",
            "#3e3029", "#6b5242", "#e04848", "#f2c84b", "#4f8a3e", "#2f6332", SHADOW,
        ],
    );
    // Log posts
    for x in [7isize, 38] {
        c.rect(x, 4, 3, 22, 3);
        c.vline(x, 4, 25, 4);
        c.vline(x + 2, 4, 25, 2);
        for y in [9isize, 15, 21] {
            c.set(x + 1, y, 2);
        }
    }
    // Shingle cap over the board
    c.hline(5, 42, 2, 9);
    c.hline(4, 43, 3, 10);
    c.hline(3, 44, 4, 9);
    let mut x = 6;
    while x < 43 {
        c.set(x, 3, 9);
        x += 4;
    }
    // Framed board
    c.rect(3, 5, 42, 15, 3);
    c.hline(3, 44, 5, 4);
    c.hline(3, 44, 19, 2);
    c.rect(4, 6, 40, 13, 5);
    c.hline(4, 43, 18, 6);
    let w1 = Canvas::text_width("WELCOME");
    c.text(4 + (40 - w1) / 2, 7, "WELCOME", 7);
    let w2 = Canvas::text_width("EST 1923");
    c.text(4 + (40 - w2) / 2, 13, "EST 1923", 8);
    // Flower bed between the posts
    blob(&mut c, 24.0, 25.0, 13.5, 3.2, 14);
    blob(&mut c, 24.0, 24.4, 12.5, 2.4, 13);
    let mut fx = 12;
    let mut k = 0;
    while fx < 36 {
        let fy = if k % 2 == 0 { 23 } else { 25 };
        c.rect(fx, fy, 2, 2, if k % 3 == 1 { 12 } else { 11 });
        fx += 3;
        k += 1;
    }
    c.auto_silhouette_outline(1, 15);
    shadow(&mut c, 24.0, 27.8, 19.0, 1.6, 15);
    c
}

/// Granite boulder (14x10): 0 bare, 1 with moss.
fn boulder(variant: usize) -> Canvas {
    // 1 outline 2 rock dark 3 rock mid 4 rock hi 5 moss 6 shadow
    let mut c = Canvas::new(14, 10, &[OUTLINE, "#66635e", "#8e8a83", "#b9b4aa", "#6f8f45", SHADOW]);
    blob(&mut c, 7.0, 5.4, 5.8, 3.8, 2);
    blob(&mut c, 6.2, 4.8, 4.6, 3.0, 3);
    blob(&mut c, 5.0, 3.6, 2.4, 1.4, 4);
    c.set(9, 6, 2);
    c.set(10, 5, 2);
    if variant == 1 {
        c.hline(6, 10, 2, 5);
        c.hline(8, 11, 3, 5);
        c.set(7, 3, 5);
    }
    c.auto_silhouette_outline(1, 6);
    shadow(&mut c, 7.0, 9.0, 6.6, 1.1, 6);
    c
}

/// Wooden picnic table with a bench in front (22x14).
fn picnic_table() -> Canvas {
    // 1 outline 2 wood dark 3 wood mid 4 wood hi 5 shadow
    let mut c = Canvas::new(22, 14, &[OUTLINE, "#6e4127", "#a0643a", "#cf9459", SHADOW]);
    // Tabletop planks
    c.rect(2, 2, 18, 3, 4);
    c.hline(2, 19, 3, 3);
    c.hline(2, 19, 5, 2);
    c.vline(8, 2, 4, 3);
    c.vline(14, 2, 4, 3);
    // Splayed legs
    c.line(5, 6, 4, 11, 2);
    c.line(16, 6, 17, 11, 2);
    // Bench in front
    c.hline(1, 20, 8, 4);
    c.hline(1, 20, 9, 2);
    c.vline(2, 10, 11, 2);
    c.vline(19, 10, 11, 2);
    c.auto_silhouette_outline(1, 5);
    shadow(&mut c, 11.0, 12.6, 10.5, 1.5, 5);
    c
}

/// Stacked rounds of split firewood, ends towards the street (22x14).
fn woodpile() -> Canvas {
    // 1 outline 2 bark dark 3 bark 4 end wood 5 end ring 6 end hi 7 shadow
    let mut c = Canvas::new(22, 14, &[OUTLINE, "#3e2818", "#5f3d24", "#d9a66a", "#a8723f", "#f0c890", SHADOW]);
    // Bark behind, so the gaps between log ends read as wood
    c.rect(2, 4, 18, 8, 2);
    c.rect(4, 2, 14, 2, 2);
    let ends: [(f32, f32); 9] = [
        (4.0, 9.5),
        (8.5, 9.5),
        (13.0, 9.5),
        (17.5, 9.5),
        (6.2, 6.0),
        (10.7, 6.0),
        (15.2, 6.0),
        (8.5, 2.7),
        (13.0, 2.7),
    ];
    for (cx, cy) in ends {
        blob(&mut c, cx, cy, 2.3, 2.0, 3);
        blob(&mut c, cx, cy, 1.6, 1.4, 4);
        c.set(cx as isize, cy as isize, 5);
        c.set(cx as isize - 1, cy as isize - 1, 6);
    }
    c.auto_silhouette_outline(1, 7);
    shadow(&mut c, 11.0, 12.8, 10.0, 1.3, 7);
    c
}

/// Flagpole flying the Stars and Stripes, on a concrete footing (16x48).
fn flagpole() -> Canvas {
    // 1 outline 2 pole 3 pole shade 4 gold 5 red 6 white 7 blue 8 concrete 9 concrete dark
    // 10 shadow
    let mut c = Canvas::new(16, 48, &[OUTLINE, "#e0e5ea", "#98a1ab", "#e6b84e", "#c8323c", "#f4f1ea", "#2b3f7a", "#cbc6ba", "#8f8a80", SHADOW]);
    // Gold ball and pole
    c.rect(2, 1, 2, 2, 4);
    c.vline(2, 3, 43, 2);
    c.vline(3, 3, 43, 3);
    // Flag: 7 stripes with a canton, rippled down a row on its outer half
    for x in 4isize..=14 {
        let dip = if (9..=12).contains(&x) { 1 } else { 0 };
        for r in 0isize..7 {
            let col = if r % 2 == 0 { 5 } else { 6 };
            c.set(x, 4 + r + dip, col);
        }
    }
    c.rect(4, 4, 5, 4, 7);
    for (x, y) in [(5isize, 5isize), (7, 5), (6, 6), (5, 7), (7, 7)] {
        c.set(x, y, 6);
    }
    // Concrete footing
    c.rect(0, 43, 6, 3, 8);
    c.hline(0, 5, 45, 9);
    c.auto_silhouette_outline(1, 10);
    shadow(&mut c, 4.0, 46.6, 4.2, 1.0, 10);
    c
}

/// Straw scarecrow in a plaid shirt and a straw hat (17x26).
fn scarecrow() -> Canvas {
    // 1 outline 2 post 3 straw 4 straw dark 5 burlap 6 plaid red 7 plaid dark 8 hat band 9 eye
    // 10 shadow
    let mut c = Canvas::new(17, 26, &[OUTLINE, "#7a5232", "#e6c766", "#b89a3e", "#caa36c", "#c0393b", "#6e1f25", "#7a3324", "#2b2320", SHADOW]);
    // Post
    c.vline(8, 9, 24, 2);
    // Shirt with outstretched sleeves, plaid
    c.rect(2, 10, 13, 3, 6);
    c.rect(5, 10, 7, 8, 6);
    for x in (2isize..=14).step_by(3) {
        c.vline(x, 10, 12, 7);
    }
    for x in (6isize..=11).step_by(3) {
        c.vline(x, 13, 17, 7);
    }
    c.hline(2, 14, 11, 7);
    c.hline(5, 11, 15, 7);
    // Straw hands and a straw fringe under the shirt
    c.rect(0, 10, 2, 3, 3);
    c.rect(15, 10, 2, 3, 3);
    c.hline(5, 11, 18, 3);
    for x in [5isize, 7, 9, 11] {
        c.set(x, 19, 4);
    }
    // Burlap head with stitched face
    blob(&mut c, 8.5, 7.0, 2.8, 2.6, 5);
    c.set(7, 7, 9);
    c.set(10, 7, 9);
    c.hline(7, 10, 9, 4);
    // Straw hat
    c.hline(3, 13, 4, 3);
    c.rect(5, 1, 7, 3, 3);
    c.hline(5, 11, 3, 8);
    c.hline(6, 10, 1, 4);
    c.auto_silhouette_outline(1, 10);
    shadow(&mut c, 8.5, 25.0, 4.0, 0.9, 10);
    c
}

/// Red fire hydrant (9x14).
fn hydrant() -> Canvas {
    // 1 outline 2 red dark 3 red 4 red hi 5 brass 6 shadow
    let mut c = Canvas::new(9, 14, &[OUTLINE, "#8e1f22", "#c9343a", "#ef6d62", "#d8b04a", SHADOW]);
    c.set(4, 1, 5);
    c.hline(3, 5, 2, 4);
    c.hline(2, 6, 3, 3);
    c.hline(2, 6, 4, 2);
    c.rect(3, 5, 3, 6, 3);
    c.vline(3, 5, 10, 4);
    c.vline(5, 5, 10, 2);
    c.hline(1, 7, 6, 3);
    c.hline(1, 7, 7, 2);
    c.set(1, 6, 5);
    c.set(7, 6, 5);
    c.set(4, 7, 5);
    c.hline(2, 6, 11, 2);
    c.auto_silhouette_outline(1, 6);
    shadow(&mut c, 4.5, 12.9, 3.8, 1.0, 6);
    c
}

/// Slatted green litter bin with a domed lid (11x16).
fn trash_can() -> Canvas {
    // 1 outline 2 green dark 3 green 4 green hi 5 steel 6 steel hi 7 hole 8 shadow
    let mut c = Canvas::new(11, 16, &[OUTLINE, "#1f4434", "#31654c", "#4f8d6b", "#4a5058", "#8d97a3", "#15181a", SHADOW]);
    c.hline(4, 6, 1, 6);
    c.hline(3, 7, 2, 5);
    c.hline(2, 8, 3, 5);
    c.hline(3, 5, 2, 6);
    c.hline(3, 7, 4, 7);
    c.rect(2, 5, 7, 8, 3);
    for x in [2isize, 4, 6, 8] {
        c.vline(x, 5, 12, if x == 2 { 4 } else { 2 });
    }
    c.hline(2, 8, 5, 5);
    c.hline(2, 8, 13, 5);
    c.auto_silhouette_outline(1, 8);
    shadow(&mut c, 5.5, 14.9, 4.6, 1.1, 8);
    c
}

/// Street-name sign on a corner: two green blades on a post (20x32).
fn street_sign() -> Canvas {
    // 1 outline 2 green dark 3 green 4 white 5 post 6 post hi 7 shadow
    let mut c = Canvas::new(20, 32, &[OUTLINE, "#175038", "#24764f", "#f1f4ec", "#6d757e", "#a9b2bb", SHADOW]);
    c.vline(9, 1, 29, 6);
    c.vline(10, 1, 29, 5);
    for (y, x0, x1) in [(3isize, 1isize, 18isize), (10, 4, 15)] {
        c.rect(x0, y, x1 - x0 + 1, 5, 3);
        c.hline(x0, x1, y + 4, 2);
        // (The name, as you'd see it from over the road.)
        let mut x = x0 + 2;
        while x < x1 - 1 {
            c.hline(x, x + 1 + (x % 2), y + 2, 4);
            c.set(x, y + 1, 4);
            x += 4;
        }
    }
    c.auto_silhouette_outline(1, 7);
    shadow(&mut c, 10.0, 30.6, 3.4, 1.0, 7);
    c
}

/// Farmers' market stall under a striped awning (42x34): 0 vegetables, 1 fruit, 2 bread and flowers.
fn market_stall(variant: usize) -> Canvas {
    let (stripe, stripe_dark) = match variant {
        0 => ("#3f8a4d", "#2b6438"),
        1 => ("#cf4038", "#98292a"),
        _ => ("#3b74b8", "#285288"),
    };
    // 1 outline 2 wood dark 3 wood 4 wood hi 5 stripe 6 stripe dark 7 cream 8 cream dark 9 shade
    // 10 red 11 orange 12 green 13 yellow 14 loaf 15 shadow
    let mut c = Canvas::new(
        42,
        34,
        &[
            OUTLINE, "#5e3720", "#8a5432", "#b98050", stripe, stripe_dark, "#f6efdd", "#d5cab0", "#3a2b22",
            "#d63b35", "#ec8f2e", "#5fa246", "#f1cd4e", "#cf9350", SHADOW,
        ],
    );
    // Posts, and the dim inside of the stall
    c.rect(4, 11, 34, 10, 9);
    for x in [3isize, 37] {
        c.rect(x, 8, 2, 23, 3);
        c.vline(x + 1, 8, 30, 2);
    }
    // Awning: stripes, scalloped at the front
    for x in 1isize..=40 {
        let band = ((x - 1) / 5) % 2 == 0;
        let (light, dark) = if band { (5, 6) } else { (7, 8) };
        let slope = if !(3..=38).contains(&x) { 1 } else { 0 };
        c.vline(x, 1 + slope, 8, light);
        c.vline(x, 9, 9 + if (x - 1) % 5 == 0 || (x - 1) % 5 == 4 { 0 } else { 2 }, dark);
    }
    c.hline(3, 38, 1, 8);
    // Counter, with crates of goods sloping towards us
    c.rect(2, 20, 38, 3, 4);
    c.hline(2, 39, 22, 3);
    c.rect(2, 23, 38, 8, 3);
    for x in (2isize..=39).step_by(6) {
        c.vline(x, 23, 30, 2);
    }
    c.hline(2, 39, 30, 2);
    let goods: [u8; 4] = match variant {
        0 => [12, 11, 10, 12],
        1 => [10, 13, 11, 12],
        _ => [14, 13, 14, 10],
    };
    for (i, &g) in goods.iter().enumerate() {
        let x0 = 4 + i as isize * 9;
        c.rect(x0, 17, 8, 4, 2);
        for k in 0isize..4 {
            c.rect(x0 + k * 2, 16 + (k % 2), 2, 2, g);
            c.set(x0 + k * 2, 16 + (k % 2), if g == 14 { 13 } else { 7 });
        }
        c.hline(x0, x0 + 7, 19, g);
    }
    c.auto_silhouette_outline(1, 15);
    shadow(&mut c, 21.0, 31.8, 19.5, 1.5, 15);
    c
}

/// Set of two swings on an A-frame (40x32).
fn swings() -> Canvas {
    // 1 outline 2 frame dark 3 frame 4 frame hi 5 chain 6 seat 7 seat hi 8 shadow
    let mut c = Canvas::new(40, 32, &[OUTLINE, "#a83228", "#d64a3a", "#f28b6c", "#868e97", "#2f4e86", "#5e86c6", SHADOW]);
    for x in [6isize, 32] {
        c.line(x, 3, x - 4, 29, 2);
        c.line(x + 1, 3, x - 3, 29, 3);
        c.line(x, 3, x + 4, 29, 2);
        c.line(x + 1, 3, x + 5, 29, 3);
    }
    c.hline(4, 35, 2, 4);
    c.hline(4, 35, 3, 3);
    c.hline(4, 35, 4, 2);
    for (x, low) in [(13isize, 21isize), (23, 23)] {
        c.vline(x, 5, low, 5);
        c.vline(x + 5, 5, low, 5);
        c.hline(x - 1, x + 6, low + 1, 7);
        c.hline(x - 1, x + 6, low + 2, 6);
    }
    shadow(&mut c, 19.5, 29.8, 18.5, 1.6, 8);
    c
}

/// Bicycle rack with two bicycles in it (30x17).
fn bike_rack() -> Canvas {
    // 1 outline 2 tyre 3 spoke 4 red 5 blue 6 steel 7 saddle 8 shadow
    let mut c = Canvas::new(30, 17, &[OUTLINE, "#26282c", "#7d858e", "#cf3f3a", "#3672b8", "#aab2ba", "#4b3324", SHADOW]);
    let wheel = |c: &mut Canvas, cx: isize| {
        for (dx, dy) in [(-1, -3), (0, -3), (1, -3), (-3, -1), (-3, 0), (-3, 1), (3, -1), (3, 0), (3, 1), (-1, 3), (0, 3), (1, 3), (-2, -2), (2, -2), (-2, 2), (2, 2)] {
            c.set(cx + dx, 11 + dy, 2);
        }
        c.set(cx, 11, 3);
    };
    for (x0, paint) in [(1isize, 4u8), (15, 5)] {
        wheel(&mut c, x0 + 3);
        wheel(&mut c, x0 + 10);
        c.line(x0 + 3, 11, x0 + 5, 6, paint);
        c.line(x0 + 5, 7, x0 + 9, 7, paint);
        c.line(x0 + 5, 7, x0 + 7, 11, paint);
        c.line(x0 + 7, 11, x0 + 9, 7, paint);
        c.line(x0 + 10, 11, x0 + 9, 4, paint);
        c.hline(x0 + 4, x0 + 6, 5, 7);
        c.hline(x0 + 8, x0 + 10, 3, 3);
    }
    c.hline(0, 29, 13, 6);
    for x in [0isize, 14, 29] {
        c.vline(x, 9, 14, 6);
    }
    shadow(&mut c, 15.0, 15.0, 14.0, 1.3, 8);
    c
}

/// Two-tiered stone fountain (48x40).
fn fountain() -> Canvas {
    // 1 outline 2 stone dark 3 stone 4 stone hi 5 water dark 6 water 7 water hi 8 foam 9 shadow
    let mut c = Canvas::new(48, 40, &[OUTLINE, "#7f7a70", "#b2ac9e", "#dcd6c6", "#2f6f96", "#4a97bd", "#86c5de", "#eef9ff", SHADOW]);
    // The basin
    blob(&mut c, 24.0, 28.5, 23.0, 9.0, 2);
    blob(&mut c, 24.0, 26.0, 23.0, 8.6, 3);
    blob(&mut c, 24.0, 25.4, 22.4, 8.0, 4);
    blob(&mut c, 24.0, 26.0, 20.0, 6.6, 5);
    blob(&mut c, 24.0, 26.8, 19.0, 5.6, 6);
    for (x0, x1, y) in [(9isize, 14isize, 25isize), (33, 39, 24), (12, 18, 29), (30, 36, 29), (20, 28, 31), (7, 10, 28)] {
        c.hline(x0, x1, y, 7);
    }
    for x in (4isize..46).step_by(7) {
        c.vline(x, 31, 36, 2);
    }
    // The stem and the upper bowl, spilling over
    c.rect(21, 14, 6, 14, 3);
    c.vline(21, 14, 27, 4);
    c.vline(26, 14, 27, 2);
    c.hline(19, 28, 27, 2);
    blob(&mut c, 24.0, 14.0, 11.0, 3.6, 2);
    blob(&mut c, 24.0, 12.6, 11.0, 3.2, 4);
    blob(&mut c, 24.0, 12.6, 9.2, 2.2, 6);
    for x in [14isize, 16, 31, 33] {
        c.vline(x, 14, 25, 7);
        c.set(x, 26, 8);
        c.set(x - 1, 26, 8);
        c.set(x + 1, 27, 8);
    }
    // The jet
    c.rect(23, 3, 2, 9, 7);
    c.vline(23, 2, 11, 8);
    for (x, y) in [(21isize, 4isize), (20, 6), (19, 9), (26, 4), (27, 6), (28, 9), (22, 2), (25, 2)] {
        c.set(x, y, 8);
    }
    c.auto_silhouette_outline(1, 9);
    shadow(&mut c, 24.0, 37.6, 22.5, 1.6, 9);
    c
}

/// Cast-iron street clock with a lit face (15x42).
fn street_clock() -> Canvas {
    // 1 outline 2 iron dark 3 iron 4 iron hi 5 face 6 face shade 7 gold 8 shadow
    let mut c = Canvas::new(15, 42, &[OUTLINE, "#1e3a31", "#2f5a4a", "#578a74", "#fbf3d8", "#e2d3a4", "#e6b84e", SHADOW]);
    c.set(7, 1, 7);
    c.hline(6, 8, 2, 3);
    blob(&mut c, 7.5, 9.0, 6.4, 6.4, 2);
    blob(&mut c, 7.5, 9.0, 5.4, 5.4, 7);
    blob(&mut c, 7.5, 9.0, 4.6, 4.6, 5);
    c.hline(5, 9, 12, 6);
    for (x, y) in [(7isize, 5isize), (7, 13), (3, 9), (11, 9)] {
        c.set(x, y, 2);
    }
    c.vline(7, 6, 9, 1);
    c.hline(7, 9, 9, 1);
    c.rect(6, 15, 3, 21, 3);
    c.vline(6, 15, 35, 4);
    c.vline(8, 15, 35, 2);
    c.hline(5, 9, 17, 7);
    c.hline(5, 9, 27, 2);
    c.hline(5, 9, 35, 4);
    c.rect(4, 36, 7, 3, 3);
    c.hline(4, 10, 36, 4);
    c.hline(3, 11, 38, 2);
    c.auto_silhouette_outline(1, 8);
    shadow(&mut c, 7.5, 39.8, 5.4, 1.2, 8);
    c
}

/// Small round-headed street tree (22x32): green maples (0, 3), deeper green limes (1, 4), and one turning
/// gold (2).
fn street_tree(variant: usize) -> Canvas {
    let leaves: [&'static str; 4] = match variant {
        0 | 3 => ["#2f6a33", "#458a3e", "#66a84c", "#93c868"],
        1 | 4 => ["#265c3a", "#367a48", "#54985a", "#7fb878"],
        _ => ["#8a5a1e", "#bb8128", "#dca63c", "#f3cd66"],
    };
    // 1 outline 2 bark dark 3 bark 4 bark hi 5 deep leaf 6 leaf 7 leaf lit 8 leaf hi 9 shadow
    let mut c = Canvas::new(22, 32, &[OUTLINE, "#4a3222", "#6d4a30", "#8f6743", leaves[0], leaves[1], leaves[2], leaves[3], SHADOW]);
    // Trunk
    c.rect(10, 18, 3, 12, 3);
    c.vline(10, 18, 29, 4);
    c.vline(12, 18, 29, 2);
    c.hline(9, 13, 29, 2);
    c.line(10, 22, 7, 18, 2);
    c.line(12, 22, 15, 18, 2);
    // Crown: bunches of leaves, darkest underneath
    for (x, y, rx, ry) in [(11.0, 14.5, 9.2, 5.6), (5.6, 11.4, 4.8, 4.7), (16.4, 11.4, 4.8, 4.7), (11.0, 7.4, 7.0, 6.2)] {
        blob(&mut c, x, y, rx, ry, 5);
    }
    for (x, y, rx, ry) in [(10.6, 13.2, 7.8, 4.4), (5.4, 10.4, 3.8, 3.7), (15.9, 10.4, 3.9, 3.7), (10.6, 6.6, 5.9, 5.2)] {
        blob(&mut c, x, y, rx, ry, 6);
    }
    for (x, y, rx, ry) in [(9.2, 5.2, 4.0, 3.1), (4.8, 9.4, 2.5, 2.2), (15.0, 9.0, 2.7, 2.1), (8.6, 11.8, 3.7, 2.1), (14.4, 13.4, 2.2, 1.4)] {
        blob(&mut c, x, y, rx, ry, 7);
    }
    for (x, y) in [(7isize, 4isize), (9, 2), (10, 4), (4, 8), (14, 8), (7, 11), (13, 13), (11, 6)] {
        c.hline(x, x + 1, y, 8);
    }
    for (x, y) in [(13isize, 5isize), (14, 6), (6, 8), (11, 9), (18, 12), (5, 14), (11, 15), (15, 15)] {
        c.hline(x, x + 1, y, 5);
    }
    c.auto_silhouette_outline(1, 9);
    shadow(&mut c, 11.0, 30.2, 7.4, 1.4, 9);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_standing_decor_has_a_sprite_with_its_object_on_the_ground() {
        for kind in TileKind::DECOR {
            if !kind.is_sprite_decor() {
                assert!(decor_sprite(kind, 0).is_none(), "{:?} is painted into the ground", kind);
                assert_eq!(decor_variants(kind), 0);
                continue;
            }
            assert!(decor_variants(kind) >= 1);
            for v in 0..decor_variants(kind) {
                let s = decor_sprite(kind, v).unwrap_or_else(|| panic!("{:?} has no sprite", kind));
                assert_eq!(s.px.len(), s.w * s.h);
                assert!(s.w <= 48 && s.h <= 48, "{:?} is {}x{}", kind, s.w, s.h);
                // The object stands at the bottom of its image, with at most a couple of
                // shadow rows under it
                assert!(s.foot <= 2, "{:?} v{} floats {} rows up", kind, v, s.foot);
                // A see-through ground shadow
                assert!(s.px.iter().any(|p| p[3] == SHADOW_ALPHA), "{:?} has no shadow", kind);
            }
        }
    }

    #[test]
    #[ignore]
    fn preview_decor_art() {
        // WB_ART_DIR=<dir> cargo test -p worldbox-core preview_decor_art -- --ignored
        let dir = std::env::var("WB_ART_DIR").unwrap_or_else(|_| ".".to_string());
        let scale = 8;
        let mut sprites = Vec::new();
        for kind in TileKind::DECOR {
            for v in 0..decor_variants(kind) {
                sprites.push(decor_sprite(kind, v).unwrap());
            }
        }
        let pad = 4;
        let total_w: usize = sprites.iter().map(|s| s.w + pad).sum::<usize>() + pad;
        let total_h = sprites.iter().map(|s| s.h).max().unwrap() + 2 * pad;
        let (w, h) = (total_w * scale, total_h * scale);
        let grass = [104u8, 152, 72];
        let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
        let mut img = vec![grass; w * h];
        let mut ox = pad;
        for s in &sprites {
            let oy = total_h - pad - s.h;
            for y in 0..s.h {
                for x in 0..s.w {
                    let p = s.px[y * s.w + x];
                    if p[3] == 0 {
                        continue;
                    }
                    let a = p[3] as f32 / 255.0;
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let i = ((oy + y) * scale + sy) * w + (ox + x) * scale + sx;
                            let b = img[i];
                            img[i] = [
                                (b[0] as f32 * (1.0 - a) + p[0] as f32 * a) as u8,
                                (b[1] as f32 * (1.0 - a) + p[1] as f32 * a) as u8,
                                (b[2] as f32 * (1.0 - a) + p[2] as f32 * a) as u8,
                            ];
                        }
                    }
                }
            }
            ox += s.w + pad;
        }
        for p in img {
            out.extend_from_slice(&p);
        }
        std::fs::write(format!("{}/decor.ppm", dir), out).unwrap();
    }
}
