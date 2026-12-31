//! 5-room `80x50`-tile (`1280x800` px) interiors of the two buildings the town plan no longer has:
//! the Craftsman House and the Boatwright Shop (the homes it does have are in `town_homes`).

use super::canvas::{FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;

pub(super) const CRAFTSMAN_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.28, "Resting in the Master Bedroom"),
    (0.50, 0.30, "Warming by the river-stone fireplace"),
    (0.84, 0.28, "Cooking in the Country Kitchen"),
    (0.24, 0.72, "Reading in the Woodworking Study"),
    (0.75, 0.72, "Relaxing on the sunlit porch & bath wing"),
];

pub(super) fn build_craftsman_house(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [34, 24, 18, 255],
        wall_top: [88, 58, 36, 255],
        plaster: [134, 152, 122, 255],
        plaster_hi: [162, 180, 148, 255],
        wainscot_top: [168, 114, 68, 255],
        wainscot_mid: [122, 78, 44, 255],
        wainscot_dk: [78, 48, 28, 255],
        trim: [224, 184, 92, 255],
        mat_main: [148, 68, 46, 255],
        mat_trim: [238, 206, 128, 255],
    };
    let oak = FloorStyle::Hardwood {
        a: [164, 114, 68, 255],
        b: [148, 100, 58, 255],
        grain: [106, 68, 38, 255],
    };
    let kitchen_tile = FloorStyle::CheckeredTile {
        a: [242, 236, 224, 255],
        b: [198, 188, 168, 255],
        grout: [126, 118, 104, 255],
    };
    let porch = FloorStyle::DeckPlanks {
        a: [182, 138, 92, 255],
        b: [166, 124, 80, 255],
        seam: [112, 80, 48, 255],
    };

    r.build_shell(&pal, oak);
    r.fill_floor(55, 2, 24, 22, kitchen_tile); // NE: Country Kitchen
    r.fill_floor(41, 26, 38, 23, porch); // SE: Sun Porch & Bath

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, oak, &pal);
    r.carve_v_doorway(54, 11, 5, kitchen_tile, &pal);
    r.carve_h_doorway(11, 24, 5, oak, &pal);
    r.carve_h_doorway(31, 24, 5, oak, &pal);
    r.carve_h_doorway(43, 24, 5, oak, &pal);
    r.carve_h_doorway(63, 24, 5, porch, &pal);
    r.carve_v_doorway(40, 35, 5, oak, &pal);

    r.north_window(5, 0, 5, [255, 250, 216, 255], [222, 238, 208, 255], pal.wainscot_mid, pal.outline, [255, 242, 188, 28]);
    r.north_window(66, 0, 5, [255, 250, 216, 255], [222, 238, 208, 255], pal.wainscot_mid, pal.outline, [255, 242, 188, 28]);
    fireplace_hearth(&mut r, 37, 0, 6);

    // NW: Master Bedroom
    bed_king(&mut r, 10, 5, [156, 58, 48, 255], [224, 146, 98, 255]);
    nightstand(&mut r, 8, 5);
    nightstand(&mut r, 15, 5);
    wardrobe(&mut r, 3, 14);
    ornate_rug(&mut r, 9, 11, 10, 7, [78, 106, 74, 255], pal.trim, [112, 142, 102, 255], [238, 224, 194, 255]);

    // N-Center: Living Room
    ornate_rug(&mut r, 31, 6, 18, 11, [148, 58, 44, 255], pal.trim, [182, 86, 62, 255], [244, 232, 206, 255]);
    sofa_h(&mut r, 36, 10, 8, [68, 92, 62, 255], [96, 126, 86, 255], [46, 64, 42, 255], [232, 186, 92, 255]);
    armchair(&mut r, 29, 10, [142, 72, 48, 255], [176, 98, 68, 255], [98, 48, 32, 255]);
    armchair(&mut r, 49, 10, [142, 72, 48, 255], [176, 98, 68, 255], [98, 48, 32, 255]);
    bistro_set(&mut r, 38, 17, [246, 240, 226, 255], [224, 138, 62, 255]);

    // NE: Country Kitchen & Breakfast Nook
    kitchen_stove(&mut r, 58, 4);
    kitchen_sink(&mut r, 65, 4);
    fridge(&mut r, 74, 4);
    prep_island(&mut r, 59, 12, 9);
    banquet_table(&mut r, 68, 16, 8, 3, [126, 80, 44, 255], [248, 242, 226, 255], true);

    // SW: Woodworking Study & Den
    bookshelf(&mut r, 3, 28, 9);
    office_desk(&mut r, 16, 29, true);
    prep_island(&mut r, 5, 40, 10);
    crate_barrel_stack(&mut r, 22, 41);
    armchair(&mut r, 30, 31, [92, 118, 84, 255], [122, 152, 112, 255], [64, 82, 58, 255]);
    potted_plant(&mut r, 35, 44, true);

    // SE: Sun Porch & Full Bath
    bathtub(&mut r, 72, 28);
    vanity_sink(&mut r, 66, 28);
    toilet(&mut r, 75, 40);
    sofa_h(&mut r, 46, 31, 8, [186, 132, 78, 255], [218, 164, 106, 255], [134, 88, 48, 255], [248, 242, 224, 255]);
    bistro_set(&mut r, 52, 41, [248, 244, 232, 255], [228, 118, 82, 255]);
    potted_plant(&mut r, 44, 44, true);
    r
}

pub(super) const BOATWRIGHT_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.30, "Shaping cedar planks in the workshop"),
    (0.50, 0.30, "Inspecting a keel in the drydock"),
    (0.84, 0.30, "Stitching canvas in the Sail Loft"),
    (0.24, 0.72, "Charting currents in the Captain's Office"),
    (0.75, 0.72, "Loading oars on the Harbor Porch"),
];

pub(super) fn build_boatwright_shop(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [28, 34, 44, 255],
        wall_top: [62, 86, 108, 255],
        plaster: [228, 234, 238, 255],
        plaster_hi: [246, 250, 252, 255],
        wainscot_top: [72, 118, 158, 255],
        wainscot_mid: [112, 78, 52, 255],
        wainscot_dk: [72, 48, 32, 255],
        trim: [228, 188, 86, 255],
        mat_main: [48, 92, 138, 255],
        mat_trim: [242, 224, 168, 255],
    };
    let deck = FloorStyle::DeckPlanks {
        a: [158, 118, 78, 255],
        b: [144, 106, 68, 255],
        seam: [94, 66, 40, 255],
    };
    r.build_shell(&pal, deck);
    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);
    r.carve_v_doorway(25, 11, 5, deck, &pal);
    r.carve_v_doorway(54, 11, 5, deck, &pal);
    r.carve_h_doorway(11, 24, 5, deck, &pal);
    r.carve_h_doorway(31, 24, 5, deck, &pal);
    r.carve_h_doorway(43, 24, 5, deck, &pal);
    r.carve_h_doorway(63, 24, 5, deck, &pal);
    r.carve_v_doorway(40, 35, 5, deck, &pal);

    r.north_window(30, 0, 6, [196, 236, 255, 255], [134, 204, 246, 255], [244, 246, 248, 255], pal.outline, [176, 224, 255, 32]);
    r.north_window(44, 0, 6, [196, 236, 255, 255], [134, 204, 246, 255], [244, 246, 248, 255], pal.outline, [176, 224, 255, 32]);

    prep_island(&mut r, 5, 8, 12);
    crate_barrel_stack(&mut r, 6, 17);
    crate_barrel_stack(&mut r, 16, 17);
    banquet_table(&mut r, 32, 9, 14, 5, [122, 74, 42, 255], [168, 114, 66, 255], false);
    ornate_rug(&mut r, 59, 6, 16, 12, [242, 238, 228, 255], pal.wainscot_top, [252, 250, 244, 255], pal.trim);
    office_desk(&mut r, 14, 30, false);
    bookshelf(&mut r, 4, 29, 7);
    crate_barrel_stack(&mut r, 48, 32);
    crate_barrel_stack(&mut r, 56, 32);
    crate_barrel_stack(&mut r, 66, 32);
    park_bench(&mut r, 52, 42, 8);
    r
}
