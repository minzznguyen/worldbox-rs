//! 5-room `80x50`-tile (`1280x800` px) Civic, Cultural, Inn & Recreation interiors:
//! Library & Studio, Victorian Inn, Elementary School, Community Church, Water Tower,
//! Town Park & Baseball Field.

use super::canvas::{FloorStyle, HiResRoom, RoomPalette};
use super::furniture::*;

pub(super) const LIBRARY_SPOTS: [(f32, f32, &str); 5] = [
    (0.15, 0.30, "Browsing tall reference stacks"),
    (0.50, 0.32, "Reading under the sunlit atrium dome"),
    (0.84, 0.30, "Painting landscapes in the Art Studio"),
    (0.24, 0.72, "Studying vintage valley maps"),
    (0.75, 0.72, "Enjoying storytime in the Children's Nook"),
];

pub(super) fn build_library_studio(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [30, 22, 24, 255],
        wall_top: [72, 46, 36, 255],
        plaster: [226, 214, 194, 255],
        plaster_hi: [242, 232, 214, 255],
        wainscot_top: [148, 102, 62, 255],
        wainscot_mid: [98, 62, 40, 255],
        wainscot_dk: [66, 40, 26, 255],
        trim: [224, 184, 86, 255],
        mat_main: [48, 86, 132, 255],
        mat_trim: [232, 198, 108, 255],
    };
    let mahog = FloorStyle::Hardwood {
        a: [144, 100, 62, 255],
        b: [128, 86, 52, 255],
        grain: [88, 56, 34, 255],
    };
    let atrium_carpet = FloorStyle::Carpet {
        main: [52, 82, 122, 255],
        pattern: [68, 102, 148, 255],
        accent: [228, 192, 92, 255],
    };
    let studio_wood = FloorStyle::DeckPlanks {
        a: [198, 166, 126, 255],
        b: [184, 152, 114, 255],
        seam: [132, 104, 72, 255],
    };

    r.build_shell(&pal, mahog);
    r.fill_floor(26, 2, 28, 22, atrium_carpet); // N-Center: Reading Rotunda
    r.fill_floor(55, 2, 24, 22, studio_wood); // NE: Art Studio

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, mahog, &pal);
    r.carve_v_doorway(54, 11, 5, studio_wood, &pal);
    r.carve_h_doorway(11, 24, 5, mahog, &pal);
    r.carve_h_doorway(31, 24, 5, atrium_carpet, &pal);
    r.carve_h_doorway(43, 24, 5, atrium_carpet, &pal);
    r.carve_h_doorway(63, 24, 5, studio_wood, &pal);
    r.carve_v_doorway(40, 35, 5, mahog, &pal);

    r.north_window(29, 0, 7, [214, 240, 255, 255], [156, 208, 244, 255], pal.wainscot_mid, pal.outline, [188, 226, 255, 34]);
    r.north_window(44, 0, 7, [214, 240, 255, 255], [156, 208, 244, 255], pal.wainscot_mid, pal.outline, [188, 226, 255, 34]);
    r.north_window(60, 0, 12, [224, 246, 255, 255], [176, 224, 248, 255], pal.wainscot_mid, pal.outline, [218, 242, 255, 38]);

    // NW: Grand Reference Stacks
    for &sy in &[4, 10, 16] {
        bookshelf(&mut r, 3, sy, 8);
        bookshelf(&mut r, 14, sy, 8);
    }
    potted_plant(&mut r, 22, 21, true);

    // N-Center: Atrium Reading Rotunda
    service_counter_h(&mut r, 33, 5, 14, [186, 134, 82, 255], [104, 66, 38, 255], pal.trim);
    cash_register(&mut r, 39, 5);
    banquet_table(&mut r, 29, 13, 9, 3, [122, 78, 44, 255], [244, 236, 218, 255], false);
    banquet_table(&mut r, 43, 13, 9, 3, [122, 78, 44, 255], [244, 236, 218, 255], false);
    armchair(&mut r, 30, 19, [142, 54, 52, 255], [174, 78, 72, 255], [94, 34, 34, 255]);
    armchair(&mut r, 48, 19, [142, 54, 52, 255], [174, 78, 72, 255], [94, 34, 34, 255]);

    // NE: Painter's Art Studio
    art_easel(&mut r, 58, 6, [224, 118, 68, 255]);
    art_easel(&mut r, 65, 6, [72, 168, 92, 255]);
    art_easel(&mut r, 72, 6, [218, 86, 136, 255]);
    prep_island(&mut r, 59, 15, 11);
    potted_plant(&mut r, 75, 19, true);

    // SW: Quiet Study & Map Archive
    bookshelf(&mut r, 3, 28, 7);
    bookshelf(&mut r, 3, 39, 7);
    office_desk(&mut r, 15, 30, true);
    office_desk(&mut r, 26, 30, true);
    banquet_table(&mut r, 16, 40, 14, 4, [118, 76, 44, 255], [72, 108, 142, 255], false);
    grandfather_clock(&mut r, 36, 28);

    // SE: Children's Story Nook & Print Room
    ornate_rug(&mut r, 47, 30, 22, 12, [68, 138, 92, 255], [242, 198, 78, 255], [112, 178, 122, 255], [248, 240, 206, 255]);
    sofa_h(&mut r, 54, 32, 8, [224, 142, 62, 255], [248, 178, 92, 255], [164, 96, 36, 255], [248, 238, 198, 255]);
    bookshelf(&mut r, 71, 29, 6);
    office_desk(&mut r, 66, 43, true);
    bistro_set(&mut r, 46, 42, [250, 244, 224, 255], [118, 178, 232, 255]);
    potted_plant(&mut r, 76, 44, true);
    r
}

pub(super) const INN_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.28, "Resting in the Honeymoon Suite"),
    (0.82, 0.28, "Unpacking in the Twin Guest Bedroom"),
    (0.50, 0.30, "Warming by the grand lobby hearth"),
    (0.24, 0.72, "Tasting pie in the Inn Dining Parlor"),
    (0.75, 0.72, "Running a bath or cooking in the Inn wing"),
];

pub(super) fn build_victorian_inn(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [36, 22, 24, 255],
        wall_top: [92, 48, 42, 255],
        plaster: [242, 224, 198, 255],
        plaster_hi: [252, 238, 218, 255],
        wainscot_top: [232, 186, 84, 255],
        wainscot_mid: [122, 72, 44, 255],
        wainscot_dk: [78, 44, 26, 255],
        trim: [232, 186, 84, 255],
        mat_main: [168, 52, 52, 255],
        mat_trim: [248, 214, 108, 255],
    };
    let pine = FloorStyle::Hardwood {
        a: [176, 128, 78, 255],
        b: [162, 114, 68, 255],
        grain: [118, 78, 46, 255],
    };
    let bath_tile = FloorStyle::CheckeredTile {
        a: [242, 246, 250, 255],
        b: [186, 212, 226, 255],
        grout: [122, 146, 162, 255],
    };
    let suite_carpet = FloorStyle::Carpet {
        main: [148, 56, 62, 255],
        pattern: [176, 76, 82, 255],
        accent: [238, 198, 96, 255],
    };

    r.build_shell(&pal, pine);
    r.fill_floor(1, 2, 24, 22, suite_carpet); // NW: Honeymoon Suite
    r.fill_floor(55, 2, 24, 22, suite_carpet); // NE: Twin Guest Room
    r.fill_floor(61, 26, 18, 23, bath_tile); // SE bath wing

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, pine, &pal);
    r.carve_v_doorway(54, 11, 5, pine, &pal);
    r.carve_h_doorway(11, 24, 5, pine, &pal);
    r.carve_h_doorway(31, 24, 5, pine, &pal);
    r.carve_h_doorway(43, 24, 5, pine, &pal);
    r.carve_h_doorway(63, 24, 5, bath_tile, &pal);
    r.carve_v_doorway(40, 35, 5, pine, &pal);

    r.north_window(6, 0, 5, [255, 246, 194, 255], [244, 214, 132, 255], pal.wainscot_mid, pal.outline, [255, 230, 152, 30]);
    r.north_window(66, 0, 5, [255, 246, 194, 255], [244, 214, 132, 255], pal.wainscot_mid, pal.outline, [255, 230, 152, 30]);
    fireplace_hearth(&mut r, 37, 0, 6);

    // NW: Master Honeymoon Suite
    bed_king(&mut r, 10, 4, [172, 48, 56, 255], [224, 128, 126, 255]);
    nightstand(&mut r, 8, 4);
    nightstand(&mut r, 15, 4);
    wardrobe(&mut r, 3, 12);
    armchair(&mut r, 19, 14, [168, 92, 54, 255], [198, 122, 82, 255], [116, 60, 34, 255]);

    // N-Center: Grand Hearth Lobby & Check-In
    ornate_rug(&mut r, 31, 5, 18, 11, [168, 92, 38, 255], pal.trim, [196, 118, 48, 255], [248, 240, 224, 255]);
    sofa_h(&mut r, 36, 9, 8, [132, 62, 48, 255], [164, 84, 66, 255], [88, 38, 30, 255], pal.trim);
    service_counter_h(&mut r, 31, 17, 18, [224, 206, 176, 255], [118, 70, 42, 255], pal.trim);
    cash_register(&mut r, 40, 17);
    potted_plant(&mut r, 27, 5, true);
    potted_plant(&mut r, 51, 5, true);

    // NE: Twin Guest Bedroom
    bed_single(&mut r, 58, 5, [58, 108, 158, 255], [148, 192, 228, 255]);
    bed_single(&mut r, 70, 5, [68, 134, 88, 255], [162, 212, 168, 255]);
    nightstand(&mut r, 64, 5);
    wardrobe(&mut r, 72, 15);
    bistro_set(&mut r, 59, 16, [248, 242, 228, 255], [228, 168, 72, 255]);

    // SW: Inn Dining Parlor & Tea Room
    ornate_rug(&mut r, 8, 31, 24, 13, [142, 54, 48, 255], pal.trim, [172, 78, 66, 255], [248, 242, 228, 255]);
    banquet_table(&mut r, 12, 34, 14, 4, [118, 70, 40, 255], [250, 244, 232, 255], true);
    bistro_set(&mut r, 4, 42, [250, 244, 232, 255], [238, 142, 148, 255]);
    bistro_set(&mut r, 31, 42, [250, 244, 232, 255], [238, 186, 72, 255]);
    bookshelf(&mut r, 3, 28, 6);

    // SE: Inn Kitchen & Clawfoot Bath Wing
    kitchen_stove(&mut r, 44, 28);
    kitchen_sink(&mut r, 50, 28);
    fridge(&mut r, 56, 28);
    prep_island(&mut r, 45, 38, 9);
    bathtub(&mut r, 72, 30);
    vanity_sink(&mut r, 66, 28);
    toilet(&mut r, 75, 41);
    potted_plant(&mut r, 63, 44, false);
    r
}

pub(super) const SCHOOL_SPOTS: [(f32, f32, &str); 5] = [
    (0.18, 0.28, "Solving equations in the Homeroom"),
    (0.50, 0.56, "Checking lockers in the central hallway"),
    (0.84, 0.28, "Running experiments in the Science Lab"),
    (0.20, 0.74, "Reading in the School Library"),
    (0.80, 0.74, "Eating lunch in the Cafeteria"),
];

pub(super) fn build_school(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [30, 32, 38, 255],
        wall_top: [108, 118, 96, 255],
        plaster: [240, 234, 212, 255],
        plaster_hi: [250, 246, 228, 255],
        wainscot_top: [148, 108, 68, 255],
        wainscot_mid: [148, 164, 134, 255],
        wainscot_dk: [102, 118, 92, 255],
        trim: [228, 188, 72, 255],
        mat_main: [46, 82, 148, 255],
        mat_trim: [244, 214, 96, 255],
    };
    let hall_tile = FloorStyle::Terrazzo {
        base: [224, 220, 206, 255],
        speck_a: [182, 178, 164, 255],
        speck_b: [148, 158, 142, 255],
    };
    let classroom_wood = FloorStyle::Hardwood {
        a: [192, 152, 98, 255],
        b: [178, 138, 86, 255],
        grain: [128, 94, 54, 255],
    };
    let lab_tile = FloorStyle::CheckeredTile {
        a: [236, 244, 246, 255],
        b: [186, 208, 218, 255],
        grout: [126, 148, 158, 255],
    };

    r.build_shell(&pal, hall_tile);
    r.fill_floor(1, 2, 30, 22, classroom_wood); // NW: Homeroom
    r.fill_floor(49, 2, 30, 22, lab_tile); // NE: Science & Art Lab
    r.fill_floor(1, 26, 30, 23, classroom_wood); // SW: School Library

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(31, 2, 24, &pal);
    r.draw_v_partition(48, 2, 24, &pal);
    r.draw_v_partition(31, 26, 49, &pal);
    r.draw_v_partition(48, 26, 49, &pal);

    // Wide hallway connections to every wing
    r.carve_v_doorway(31, 11, 5, hall_tile, &pal);
    r.carve_v_doorway(48, 11, 5, hall_tile, &pal);
    r.carve_h_doorway(14, 24, 5, hall_tile, &pal);
    r.carve_h_doorway(37, 24, 6, hall_tile, &pal);
    r.carve_h_doorway(60, 24, 5, lab_tile, &pal);
    r.carve_v_doorway(31, 35, 5, hall_tile, &pal);
    r.carve_v_doorway(48, 35, 5, hall_tile, &pal);

    r.north_window(3, 0, 5, [242, 250, 255, 255], [176, 220, 248, 255], [244, 240, 226, 255], pal.outline, [255, 248, 206, 34]);
    wall_chalkboard(&mut r, 10, 0, 12);
    wall_chalkboard(&mut r, 52, 0, 12);
    r.north_window(68, 0, 5, [242, 250, 255, 255], [176, 220, 248, 255], [244, 240, 226, 255], pal.outline, [255, 248, 206, 34]);

    // NW: Main Homeroom Classroom
    office_desk(&mut r, 14, 5, false);
    for &ry in &[11, 16, 20] {
        for &rx in &[5, 11, 17, 23] {
            school_desk(&mut r, rx, ry);
        }
    }

    // Center-North & Center-South: Locker Hallway & Trophy Case
    locker_bank(&mut r, 34, 4, 12, [68, 108, 164, 255]);
    glass_display_case(&mut r, 35, 15, 10, [242, 202, 72, 255]);
    locker_bank(&mut r, 34, 28, 12, [68, 108, 164, 255]);
    runner_carpet(&mut r, 37, 32, 6, 14, [156, 48, 48, 255], pal.trim);

    // NE: Science & Art Lab
    prep_island(&mut r, 53, 8, 8);
    prep_island(&mut r, 66, 8, 8);
    art_easel(&mut r, 54, 16, [238, 142, 62, 255]);
    art_easel(&mut r, 69, 16, [82, 168, 224, 255]);
    kitchen_sink(&mut r, 74, 18);

    // SW: School Library & Reading Room
    bookshelf(&mut r, 3, 28, 9);
    bookshelf(&mut r, 16, 28, 9);
    bookshelf(&mut r, 3, 39, 9);
    banquet_table(&mut r, 16, 38, 11, 4, [126, 82, 46, 255], [244, 238, 224, 255], false);

    // SE: Cafeteria & Principal's Office
    service_counter_h(&mut r, 52, 28, 14, [232, 236, 240, 255], [142, 156, 134, 255], pal.trim);
    kitchen_stove(&mut r, 70, 28);
    banquet_table(&mut r, 52, 36, 10, 3, [148, 104, 62, 255], [246, 240, 224, 255], true);
    banquet_table(&mut r, 52, 42, 10, 3, [148, 104, 62, 255], [246, 240, 224, 255], true);
    office_desk(&mut r, 68, 41, true);
    r
}

pub(super) const CHURCH_SPOTS: [(f32, f32, &str); 5] = [
    (0.14, 0.28, "Preparing notes in the Pastor's Study"),
    (0.50, 0.30, "Reflecting beneath stained glass in the Sanctuary"),
    (0.84, 0.28, "Practicing hymns in the Choir Loft"),
    (0.24, 0.72, "Sharing coffee in Fellowship Hall"),
    (0.75, 0.72, "Setting up crafts in the Sunday School wing"),
];

pub(super) fn build_church(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [32, 24, 22, 255],
        wall_top: [92, 62, 42, 255],
        plaster: [244, 238, 224, 255],
        plaster_hi: [254, 250, 240, 255],
        wainscot_top: [232, 194, 86, 255],
        wainscot_mid: [118, 76, 44, 255],
        wainscot_dk: [76, 46, 26, 255],
        trim: [232, 194, 86, 255],
        mat_main: [148, 38, 42, 255],
        mat_trim: [242, 206, 98, 255],
    };
    let oak = FloorStyle::Hardwood {
        a: [164, 118, 74, 255],
        b: [148, 104, 64, 255],
        grain: [102, 68, 40, 255],
    };
    let chancel = FloorStyle::Carpet {
        main: [148, 36, 42, 255],
        pattern: [176, 52, 58, 255],
        accent: [238, 198, 86, 255],
    };
    let hall = FloorStyle::StoneTile {
        base: [212, 204, 190, 255],
        hi: [238, 232, 220, 255],
        lo: [168, 160, 146, 255],
        grout: [128, 120, 108, 255],
    };

    r.build_shell(&pal, oak);
    r.fill_floor(21, 2, 38, 22, chancel); // N-Center: Sanctuary
    r.fill_floor(1, 26, 39, 23, hall); // SW: Fellowship Hall

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(20, 2, 24, &pal);
    r.draw_v_partition(59, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(20, 11, 5, oak, &pal);
    r.carve_v_doorway(59, 11, 5, oak, &pal);
    r.carve_h_doorway(9, 24, 5, hall, &pal);
    r.carve_h_doorway(37, 24, 6, chancel, &pal);
    r.carve_h_doorway(67, 24, 5, oak, &pal);
    r.carve_v_doorway(40, 35, 5, oak, &pal);

    // Tall stained-glass windows casting jewel-toned sunbeams
    r.north_window(23, 0, 4, [255, 252, 236, 255], [224, 72, 72, 255], pal.wainscot_dk, pal.outline, [238, 92, 92, 30]);
    r.north_window(31, 0, 4, [255, 252, 236, 255], [68, 132, 224, 255], pal.wainscot_dk, pal.outline, [92, 162, 242, 30]);
    pipe_organ(&mut r, 36, 0, 8);
    r.north_window(46, 0, 4, [255, 252, 236, 255], [76, 178, 96, 255], pal.wainscot_dk, pal.outline, [104, 206, 122, 30]);
    r.north_window(53, 0, 4, [255, 252, 236, 255], [238, 186, 62, 255], pal.wainscot_dk, pal.outline, [248, 212, 92, 30]);

    // NW: Vestry & Pastor's Study
    bookshelf(&mut r, 3, 4, 8);
    office_desk(&mut r, 5, 11, false);
    armchair(&mut r, 13, 14, [138, 56, 52, 255], [168, 78, 72, 255], [92, 36, 34, 255]);
    potted_plant(&mut r, 3, 20, true);

    // N-Center: Grand Sanctuary
    church_altar(&mut r, 36, 5, 8);
    runner_carpet(&mut r, 37, 8, 6, 16, [186, 48, 52, 255], pal.trim);
    for &py in &[11, 14, 17, 20] {
        church_pew(&mut r, 24, py, 10);
        church_pew(&mut r, 46, py, 10);
    }

    // NE: Choir Rehearsal Loft
    music_stage(&mut r, 62, 5, 14, 6);
    for &py in &[15, 19] {
        church_pew(&mut r, 63, py, 11);
    }

    // SW: Fellowship Hall
    banquet_table(&mut r, 6, 30, 12, 3, [122, 78, 44, 255], [250, 246, 236, 255], true);
    banquet_table(&mut r, 22, 30, 12, 3, [122, 78, 44, 255], [250, 246, 236, 255], true);
    banquet_table(&mut r, 12, 40, 14, 3, [122, 78, 44, 255], [250, 246, 236, 255], true);
    potted_plant(&mut r, 3, 44, true);

    // SE: Church Kitchen & Sunday School
    kitchen_stove(&mut r, 45, 28);
    kitchen_sink(&mut r, 51, 28);
    fridge(&mut r, 56, 28);
    school_desk(&mut r, 63, 30);
    school_desk(&mut r, 69, 30);
    school_desk(&mut r, 63, 38);
    school_desk(&mut r, 69, 38);
    bookshelf(&mut r, 46, 43, 8);
    r
}

pub(super) const WATER_TOWER_SPOTS: [(f32, f32, &str); 5] = [
    (0.15, 0.30, "Gazing across Redwood Valley with the telescope"),
    (0.50, 0.36, "Monitoring water level in the Cistern Chamber"),
    (0.84, 0.30, "Checking pressure gauges in Hydro Control"),
    (0.24, 0.72, "Tuning valves in the Maintenance Workshop"),
    (0.75, 0.72, "Logging weather reports at the radio desk"),
];

pub(super) fn build_water_tower(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [28, 34, 42, 255],
        wall_top: [72, 84, 96, 255],
        plaster: [132, 146, 158, 255],
        plaster_hi: [164, 178, 192, 255],
        wainscot_top: [198, 208, 218, 255],
        wainscot_mid: [92, 106, 118, 255],
        wainscot_dk: [58, 68, 78, 255],
        trim: [228, 178, 66, 255],
        mat_main: [58, 108, 148, 255],
        mat_trim: [218, 228, 238, 255],
    };
    let grating = FloorStyle::StoneTile {
        base: [122, 132, 142, 255],
        hi: [152, 162, 172, 255],
        lo: [88, 96, 106, 255],
        grout: [62, 70, 78, 255],
    };
    let lookout = FloorStyle::DeckPlanks {
        a: [162, 116, 74, 255],
        b: [148, 102, 64, 255],
        seam: [98, 66, 38, 255],
    };

    r.build_shell(&pal, grating);
    r.fill_floor(1, 2, 24, 22, lookout); // NW: Valley Observation Deck
    r.fill_floor(41, 26, 38, 23, lookout); // SE: Caretaker's Quarters

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, grating, &pal);
    r.carve_v_doorway(54, 11, 5, grating, &pal);
    r.carve_h_doorway(11, 24, 5, lookout, &pal);
    r.carve_h_doorway(32, 24, 5, grating, &pal);
    r.carve_h_doorway(43, 24, 5, grating, &pal);
    r.carve_h_doorway(63, 24, 5, lookout, &pal);
    r.carve_v_doorway(40, 35, 5, grating, &pal);

    for &wx in &[4, 12, 18] {
        r.north_window(wx, 0, 4, [196, 234, 255, 255], [134, 196, 236, 255], pal.wainscot_dk, pal.outline, [196, 234, 255, 32]);
    }
    r.room_plaque(58, 0, 8, pal.outline, [42, 62, 82, 255], pal.trim, [132, 224, 255, 255]);

    // NW: Valley Observation Deck
    park_bench(&mut r, 5, 16, 6);
    park_bench(&mut r, 15, 16, 6);
    potted_plant(&mut r, 4, 5, true);
    potted_plant(&mut r, 21, 5, true);

    // N-Center: Giant Redwood Cistern Tank Chamber
    redwood_cistern_tank(&mut r, 34, 6);

    // NE: Hydro Control & Gauge Room
    service_counter_h(&mut r, 58, 5, 16, [188, 198, 208, 255], [68, 86, 102, 255], pal.trim);
    cash_register(&mut r, 63, 5);
    cash_register(&mut r, 70, 5);
    office_desk(&mut r, 63, 14, true);

    // SW: Maintenance Workshop
    prep_island(&mut r, 6, 30, 11);
    crate_barrel_stack(&mut r, 22, 30);
    crate_barrel_stack(&mut r, 28, 30);
    grocery_aisle_rack(&mut r, 6, 40, 14, 61);
    crate_barrel_stack(&mut r, 30, 42);

    // SE: Caretaker's Bunk & Radio Post
    bed_single(&mut r, 69, 28, [68, 116, 158, 255], [162, 204, 234, 255]);
    nightstand(&mut r, 67, 28);
    office_desk(&mut r, 46, 30, true);
    kitchen_stove(&mut r, 46, 42);
    fridge(&mut r, 54, 42);
    armchair(&mut r, 70, 41, [142, 72, 52, 255], [174, 98, 72, 255], [96, 48, 34, 255]);
    r
}

pub(super) const TOWN_PARK_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.30, "Feeding koi by the Zen Footbridge"),
    (0.50, 0.28, "Listening to music in the Bandstand Gazebo"),
    (0.84, 0.30, "Smelling blooms in the Rose Conservatory"),
    (0.24, 0.72, "Having a picnic under the park canopy"),
    (0.75, 0.72, "Sipping iced tea at the Garden Pavilion"),
];

pub(super) fn build_town_park(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [32, 52, 28, 255],
        wall_top: [62, 108, 52, 255],
        plaster: [132, 168, 118, 255],
        plaster_hi: [168, 204, 148, 255],
        wainscot_top: [238, 226, 198, 255],
        wainscot_mid: [78, 126, 62, 255],
        wainscot_dk: [48, 86, 38, 255],
        trim: [238, 202, 112, 255],
        mat_main: [188, 164, 124, 255],
        mat_trim: [242, 232, 206, 255],
    };
    let lawn = FloorStyle::Turf {
        a: [92, 162, 74, 255],
        b: [80, 148, 64, 255],
        stripe: [112, 182, 86, 255],
    };
    let gravel = FloorStyle::InfieldDirt {
        base: [204, 182, 142, 255],
        pebble: [228, 212, 178, 255],
    };
    let greenhouse = FloorStyle::StoneTile {
        base: [212, 222, 206, 255],
        hi: [238, 246, 234, 255],
        lo: [164, 178, 158, 255],
        grout: [122, 138, 116, 255],
    };

    r.build_shell(&pal, lawn);
    r.fill_floor(55, 2, 24, 22, greenhouse); // NE: Rose Conservatory
    // Walkable gravel promenade cross-paths
    r.fill_floor(36, 2, 8, 47, gravel);
    r.fill_floor(1, 22, 78, 5, gravel);

    // Light garden hedge partitions with wide open archways
    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, gravel, &pal);
    r.carve_v_doorway(54, 11, 5, gravel, &pal);
    r.carve_h_doorway(11, 24, 5, gravel, &pal);
    r.carve_h_doorway(36, 24, 8, gravel, &pal);
    r.carve_h_doorway(63, 24, 5, greenhouse, &pal);
    r.carve_v_doorway(40, 35, 5, gravel, &pal);

    r.north_window(59, 0, 14, [234, 252, 255, 255], [186, 232, 244, 255], [244, 248, 242, 255], pal.outline, [255, 252, 224, 34]);

    // NW: Koi Pond & Zen Footbridge
    koi_pond(&mut r, 4, 6, 17, 13);
    park_bench(&mut r, 5, 21, 5);
    park_bench(&mut r, 16, 21, 5);
    potted_plant(&mut r, 3, 4, true);

    // N-Center: Bandstand Gazebo & Lawn
    park_gazebo(&mut r, 35, 6);
    park_bench(&mut r, 27, 17, 5);
    park_bench(&mut r, 47, 17, 5);

    // NE: Rose & Botanical Conservatory
    for &(px, py) in &[(58, 6), (62, 6), (66, 6), (70, 6), (74, 6), (58, 16), (66, 16), (74, 16)] {
        potted_plant(&mut r, px, py, true);
    }
    bistro_set(&mut r, 61, 11, [248, 244, 238, 255], [228, 72, 98, 255]);
    bistro_set(&mut r, 70, 11, [248, 244, 238, 255], [238, 152, 186, 255]);

    // SW: Playground & Picnic Grove
    ornate_rug(&mut r, 6, 30, 12, 9, [206, 68, 58, 255], [250, 246, 238, 255], [224, 92, 82, 255], [250, 246, 238, 255]);
    banquet_table(&mut r, 22, 30, 8, 3, [148, 98, 54, 255], [238, 228, 206, 255], false);
    banquet_table(&mut r, 22, 39, 8, 3, [148, 98, 54, 255], [238, 228, 206, 255], false);
    park_bench(&mut r, 6, 43, 6);
    potted_plant(&mut r, 34, 44, true);

    // SE: Garden Tea Pavilion & Potting Shed
    service_counter_h(&mut r, 46, 29, 12, [238, 232, 218, 255], [78, 128, 72, 255], pal.trim);
    bistro_set(&mut r, 48, 38, [252, 248, 240, 255], [244, 186, 72, 255]);
    bistro_set(&mut r, 60, 38, [252, 248, 240, 255], [224, 92, 134, 255]);
    prep_island(&mut r, 68, 30, 8);
    crate_barrel_stack(&mut r, 72, 42);
    r
}

pub(super) const BASEBALL_SPOTS: [(f32, f32, &str); 5] = [
    (0.50, 0.28, "Stepping onto the infield diamond"),
    (0.12, 0.30, "Gearing up in the Home Clubhouse"),
    (0.87, 0.30, "Grabbing hot dogs at Concessions"),
    (0.20, 0.78, "Warming up in the Home Dugout"),
    (0.78, 0.78, "Cheering from the Grandstand Bleachers"),
];

pub(super) fn build_baseball_field(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [28, 44, 28, 255],
        wall_top: [62, 102, 52, 255],
        plaster: [176, 184, 174, 255],
        plaster_hi: [204, 212, 202, 255],
        wainscot_top: [238, 206, 86, 255],
        wainscot_mid: [72, 118, 62, 255],
        wainscot_dk: [44, 78, 38, 255],
        trim: [242, 208, 86, 255],
        mat_main: [188, 148, 96, 255],
        mat_trim: [250, 246, 238, 255],
    };
    let concourse = FloorStyle::StoneTile {
        base: [168, 166, 160, 255],
        hi: [198, 196, 190, 255],
        lo: [128, 126, 120, 255],
        grout: [98, 96, 92, 255],
    };
    let locker_floor = FloorStyle::Hardwood {
        a: [164, 122, 78, 255],
        b: [148, 108, 68, 255],
        grain: [104, 72, 42, 255],
    };

    r.build_shell(&pal, concourse);
    // Walkable championship diamond across N-Center!
    baseball_diamond_field(&mut r, 19, 2, 42, 30);
    r.fill_floor(1, 2, 17, 30, locker_floor); // W: Home Clubhouse

    // Partitions framing West Clubhouse, East Concessions, SW Dugout & SE Bleachers
    r.draw_v_partition(18, 2, 32, &pal);
    r.draw_v_partition(61, 2, 32, &pal);
    r.draw_h_partition(1, 79, 32, &pal);
    r.draw_v_partition(40, 34, 49, &pal);

    // Wide open gates onto the field & concourse
    r.carve_v_doorway(18, 14, 6, concourse, &pal);
    r.carve_v_doorway(61, 14, 6, concourse, &pal);
    r.carve_h_doorway(8, 32, 5, concourse, &pal);
    r.carve_h_doorway(36, 32, 8, concourse, &pal);
    r.carve_h_doorway(67, 32, 5, concourse, &pal);
    r.carve_v_doorway(40, 40, 5, concourse, &pal);

    // W: Home Clubhouse & Lockers
    locker_bank(&mut r, 3, 4, 12, [178, 52, 46, 255]);
    locker_bank(&mut r, 3, 24, 12, [178, 52, 46, 255]);
    park_bench(&mut r, 5, 11, 8);
    park_bench(&mut r, 5, 18, 8);
    fridge(&mut r, 15, 27);

    // E: Press Box & Concession Stand
    service_counter_h(&mut r, 64, 8, 12, [238, 234, 224, 255], [168, 52, 46, 255], pal.trim);
    cash_register(&mut r, 69, 8);
    kitchen_stove(&mut r, 65, 3);
    fridge(&mut r, 74, 3);
    office_desk(&mut r, 66, 22, true);
    crate_barrel_stack(&mut r, 74, 27);

    // SW: Home Dugout & Batting Cage
    bleacher_tier(&mut r, 4, 36, 18, 3);
    park_bench(&mut r, 26, 37, 8);
    crate_barrel_stack(&mut r, 28, 43);
    prep_island(&mut r, 5, 43, 8);

    // SE: Grandstand Bleachers & Visitor Dugout
    bleacher_tier(&mut r, 45, 36, 30, 4);
    bistro_set(&mut r, 46, 43, [246, 242, 234, 255], [188, 52, 46, 255]);
    bistro_set(&mut r, 66, 43, [246, 242, 234, 255], [52, 98, 168, 255]);
    r
}

pub(super) const TOWN_HALL_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.28, "Checking deeds in the Town Records Archive"),
    (0.50, 0.30, "Addressing the council chamber dais"),
    (0.84, 0.28, "Meeting the mayor in the executive office"),
    (0.24, 0.72, "Waiting in the marble civic gallery"),
    (0.75, 0.72, "Reviewing permits at the clerk's counter"),
];

pub(super) fn build_town_hall(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let pal = RoomPalette {
        outline: [28, 30, 36, 255],
        wall_top: [44, 68, 56, 255],
        plaster: [238, 232, 218, 255],
        plaster_hi: [250, 246, 234, 255],
        wainscot_top: [148, 114, 72, 255],
        wainscot_mid: [96, 70, 44, 255],
        wainscot_dk: [58, 42, 26, 255],
        trim: [226, 184, 78, 255],
        mat_main: [44, 88, 68, 255],
        mat_trim: [234, 198, 96, 255],
    };
    let oak = FloorStyle::Hardwood {
        a: [152, 114, 72, 255],
        b: [136, 100, 62, 255],
        grain: [94, 68, 42, 255],
    };
    let marble = FloorStyle::CheckeredTile {
        a: [236, 232, 224, 255],
        b: [204, 198, 188, 255],
        grout: [142, 138, 130, 255],
    };
    let chamber_carpet = FloorStyle::Carpet {
        main: [42, 84, 64, 255],
        pattern: [54, 104, 80, 255],
        accent: [226, 188, 86, 255],
    };

    r.build_shell(&pal, marble);
    r.fill_floor(1, 2, 24, 22, oak); // NW: Records Archive
    r.fill_floor(26, 2, 28, 22, chamber_carpet); // N-Center: Council Chamber
    r.fill_floor(55, 2, 24, 22, oak); // NE: Mayor's Office

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, oak, &pal);
    r.carve_v_doorway(54, 11, 5, oak, &pal);
    r.carve_h_doorway(11, 24, 5, oak, &pal);
    r.carve_h_doorway(31, 24, 5, chamber_carpet, &pal);
    r.carve_h_doorway(43, 24, 5, chamber_carpet, &pal);
    r.carve_h_doorway(63, 24, 5, oak, &pal);
    r.carve_v_doorway(40, 35, 5, marble, &pal);

    r.north_window(6, 0, 6, [224, 244, 255, 255], [168, 212, 244, 255], pal.wainscot_mid, pal.outline, [206, 234, 255, 34]);
    r.north_window(30, 0, 7, [224, 244, 255, 255], [168, 212, 244, 255], pal.wainscot_mid, pal.outline, [206, 234, 255, 36]);
    r.north_window(43, 0, 7, [224, 244, 255, 255], [168, 212, 244, 255], pal.wainscot_mid, pal.outline, [206, 234, 255, 36]);
    r.north_window(62, 0, 6, [224, 244, 255, 255], [168, 212, 244, 255], pal.wainscot_mid, pal.outline, [206, 234, 255, 34]);
    r.room_plaque(37, 0, 6, pal.outline, [38, 62, 48, 255], pal.trim, [246, 224, 134, 255]);

    // NW: Town Records Archive
    bookshelf(&mut r, 3, 5, 8);
    bookshelf(&mut r, 14, 5, 8);
    bookshelf(&mut r, 3, 15, 8);
    office_desk(&mut r, 15, 16, true);
    potted_plant(&mut r, 22, 4, true);

    // N-Center: Council Chamber & Dais
    service_counter_h(&mut r, 30, 5, 20, [142, 96, 56, 255], [84, 54, 34, 255], pal.trim);
    banquet_table(&mut r, 31, 12, 18, 3, [118, 76, 44, 255], [244, 238, 222, 255], false);
    park_bench(&mut r, 29, 18, 8);
    park_bench(&mut r, 43, 18, 8);

    // NE: Mayor's Office
    ornate_rug(&mut r, 58, 7, 17, 11, [44, 88, 68, 255], pal.trim, [68, 124, 96, 255], [244, 236, 212, 255]);
    office_desk(&mut r, 63, 6, true);
    bookshelf(&mut r, 72, 5, 6);
    armchair(&mut r, 59, 15, [132, 54, 46, 255], [164, 72, 62, 255], [88, 34, 30, 255]);
    armchair(&mut r, 70, 15, [132, 54, 46, 255], [164, 72, 62, 255], [88, 34, 30, 255]);
    potted_plant(&mut r, 75, 19, true);

    // SW: Marble Civic Gallery & Waiting Hall
    ornate_rug(&mut r, 8, 30, 22, 12, [44, 86, 68, 255], pal.trim, [66, 120, 96, 255], [244, 238, 220, 255]);
    park_bench(&mut r, 6, 30, 10);
    park_bench(&mut r, 6, 40, 10);
    park_bench(&mut r, 22, 30, 10);
    park_bench(&mut r, 22, 40, 10);
    grandfather_clock(&mut r, 36, 28);
    potted_plant(&mut r, 35, 44, true);

    // SE: Permit Counter & Town Map Room
    service_counter_h(&mut r, 46, 29, 20, [238, 232, 218, 255], [46, 86, 68, 255], pal.trim);
    cash_register(&mut r, 54, 29);
    banquet_table(&mut r, 47, 39, 14, 4, [118, 76, 44, 255], [76, 118, 92, 255], false);
    bookshelf(&mut r, 71, 29, 6);
    office_desk(&mut r, 67, 42, true);
    potted_plant(&mut r, 76, 44, true);
    r
}

pub(super) const PIONEER_BANK_SPOTS: [(f32, f32, &str); 5] = [
    (0.16, 0.30, "Going over the books in the Manager's Office"),
    (0.50, 0.30, "Counting out cash at the teller windows"),
    (0.84, 0.30, "Checking the vault door, twice"),
    (0.24, 0.72, "Waiting by the fire in the lounge"),
    (0.75, 0.72, "Reading loan papers very slowly"),
];

/// Pioneer Bank: a marble banking hall with its teller line, the manager's office, the vault,
/// a waiting lounge by the fire, and the loans & records office.
pub(super) fn build_pioneer_bank(render_pixels: bool) -> HiResRoom {
    let mut r = HiResRoom::new(render_pixels);
    let navy = [47, 62, 90, 255];
    let brass = [214, 172, 72, 255];
    let pal = RoomPalette {
        outline: [26, 28, 34, 255],
        wall_top: [40, 52, 76, 255],
        plaster: [226, 220, 204, 255],
        plaster_hi: [240, 236, 222, 255],
        wainscot_top: [128, 92, 60, 255],
        wainscot_mid: [92, 64, 40, 255],
        wainscot_dk: [56, 38, 24, 255],
        trim: brass,
        mat_main: navy,
        mat_trim: brass,
    };
    let walnut = FloorStyle::Hardwood {
        a: [126, 88, 58, 255],
        b: [112, 78, 50, 255],
        grain: [76, 52, 32, 255],
    };
    let marble = FloorStyle::CheckeredTile {
        a: [238, 234, 226, 255],
        b: [196, 192, 184, 255],
        grout: [140, 136, 128, 255],
    };
    let steel = FloorStyle::StoneTile {
        base: [128, 132, 138, 255],
        hi: [156, 160, 166, 255],
        lo: [98, 102, 108, 255],
        grout: [70, 74, 80, 255],
    };
    let lounge_carpet = FloorStyle::Carpet {
        main: [118, 36, 44, 255],
        pattern: [138, 48, 56, 255],
        accent: brass,
    };

    r.build_shell(&pal, marble);
    r.fill_floor(1, 2, 24, 22, walnut); // NW: Manager's Office
    r.fill_floor(55, 2, 24, 22, steel); // NE: The Vault
    r.fill_floor(1, 26, 39, 23, lounge_carpet); // SW: Waiting Lounge
    r.fill_floor(41, 26, 38, 23, walnut); // SE: Loans & Records

    r.draw_h_partition(1, 79, 24, &pal);
    r.draw_v_partition(25, 2, 24, &pal);
    r.draw_v_partition(54, 2, 24, &pal);
    r.draw_v_partition(40, 26, 49, &pal);

    r.carve_v_doorway(25, 11, 5, walnut, &pal);
    r.carve_v_doorway(54, 11, 5, steel, &pal);
    r.carve_h_doorway(11, 24, 5, walnut, &pal);
    r.carve_h_doorway(31, 24, 5, marble, &pal);
    r.carve_h_doorway(43, 24, 5, marble, &pal);
    r.carve_h_doorway(63, 24, 5, walnut, &pal);
    r.carve_v_doorway(40, 35, 5, lounge_carpet, &pal);

    r.north_window(6, 0, 6, [226, 238, 248, 255], [176, 200, 222, 255], pal.wainscot_mid, pal.outline, [214, 232, 250, 30]);
    r.north_window(30, 0, 6, [226, 238, 248, 255], [176, 200, 222, 255], pal.wainscot_mid, pal.outline, [214, 232, 250, 32]);
    r.north_window(44, 0, 6, [226, 238, 248, 255], [176, 200, 222, 255], pal.wainscot_mid, pal.outline, [214, 232, 250, 32]);
    r.room_plaque(37, 0, 6, pal.outline, navy, brass, [246, 226, 150, 255]);

    // NW: Manager's Office
    bookshelf(&mut r, 3, 4, 6);
    grandfather_clock(&mut r, 21, 4);
    office_desk(&mut r, 9, 8, true);
    armchair(&mut r, 10, 12, navy, [70, 88, 122, 255], [30, 40, 60, 255]);
    ornate_rug(&mut r, 5, 15, 15, 6, navy, brass, [64, 80, 112, 255], [236, 224, 194, 255]);
    bookshelf(&mut r, 15, 21, 7);
    potted_plant(&mut r, 3, 20, true);

    // N-centre: the Banking Hall and its teller line
    teller_counter(&mut r, 28, 8, 24);
    grandfather_clock(&mut r, 27, 3);
    potted_plant(&mut r, 51, 3, true);
    velvet_rope(&mut r, 30, 13, 8);
    velvet_rope(&mut r, 42, 13, 8);
    ornate_rug(&mut r, 31, 17, 17, 5, navy, brass, [60, 76, 108, 255], [236, 224, 194, 255]);

    // NE: The Vault
    vault_door(&mut r, 62, 0);
    safe_deposit_wall(&mut r, 69, 3, 9);
    gold_bar_stack(&mut r, 57, 6);
    gold_bar_stack(&mut r, 57, 9);
    gold_bar_stack(&mut r, 71, 9);
    gold_bar_stack(&mut r, 74, 9);
    safe_deposit_wall(&mut r, 56, 18, 8);
    safe_deposit_wall(&mut r, 70, 18, 8);

    // SW: Waiting Lounge
    fireplace_hearth(&mut r, 14, 24, 6);
    ornate_rug(&mut r, 8, 30, 18, 11, navy, brass, [64, 80, 112, 255], [236, 224, 194, 255]);
    sofa_h(&mut r, 13, 33, 8, [118, 36, 44, 255], [150, 56, 64, 255], [80, 22, 28, 255], brass);
    armchair(&mut r, 6, 33, navy, [70, 88, 122, 255], [30, 40, 60, 255]);
    armchair(&mut r, 27, 33, navy, [70, 88, 122, 255], [30, 40, 60, 255]);
    bookshelf(&mut r, 3, 43, 7);
    potted_plant(&mut r, 35, 28, true);
    potted_plant(&mut r, 3, 28, true);

    // SE: Loans & Records
    office_desk(&mut r, 45, 30, true);
    office_desk(&mut r, 58, 30, true);
    armchair(&mut r, 46, 33, navy, [70, 88, 122, 255], [30, 40, 60, 255]);
    armchair(&mut r, 59, 33, navy, [70, 88, 122, 255], [30, 40, 60, 255]);
    bookshelf(&mut r, 70, 28, 7);
    locker_bank(&mut r, 44, 42, 10, [118, 124, 132, 255]);
    potted_plant(&mut r, 75, 44, true);
    r
}
