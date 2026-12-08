use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use worldbox_core::{DragonScale, DragonState, WORLD_H, WORLD_W};

use crate::render::{WORLD_SPRITE_H, WORLD_SPRITE_W};
use crate::SandboxRes;

pub const DRAGON_W: usize = 48;
pub const DRAGON_H: usize = 36;

#[derive(Resource)]
pub struct DragonSpriteBank {
    /// [Crimson, Obsidian, Gold] x [wing_up, wing_mid, wing_down, fire_breath, sleeping]
    pub frames: [[Handle<Image>; 5]; 3],
    pub shadow: Handle<Image>,
}

pub struct DragonVisual {
    pub root: Entity,
    pub body: Entity,
    pub shadow: Entity,
    pub last_x: f32,
    pub last_y: f32,
    pub facing_left: bool,
    pub flap_phase: f32,
}

#[derive(Resource, Default)]
pub struct DragonVisualPool {
    pub map: HashMap<u32, DragonVisual>,
}

struct ScalePalette {
    scale_dark: [u8; 4],
    scale_mid: [u8; 4],
    scale_light: [u8; 4],
    belly: [u8; 4],
    belly_shade: [u8; 4],
    wing_bone: [u8; 4],
    wing_mem_dark: [u8; 4],
    wing_mem_light: [u8; 4],
    horn: [u8; 4],
    eye: [u8; 4],
    spike: [u8; 4],
}

fn palette_for(scale: DragonScale) -> ScalePalette {
    match scale {
        DragonScale::Crimson => ScalePalette {
            scale_dark: [132, 22, 24, 255],
            scale_mid: [204, 38, 34, 255],
            scale_light: [244, 78, 52, 255],
            belly: [242, 186, 102, 255],
            belly_shade: [198, 134, 62, 255],
            wing_bone: [152, 28, 28, 255],
            wing_mem_dark: [176, 54, 32, 255],
            wing_mem_light: [236, 118, 48, 255],
            horn: [246, 232, 186, 255],
            eye: [255, 244, 96, 255],
            spike: [238, 168, 68, 255],
        },
        DragonScale::Obsidian => ScalePalette {
            scale_dark: [36, 30, 56, 255],
            scale_mid: [66, 56, 102, 255],
            scale_light: [108, 90, 158, 255],
            belly: [158, 124, 214, 255],
            belly_shade: [112, 82, 166, 255],
            wing_bone: [48, 40, 78, 255],
            wing_mem_dark: [78, 44, 118, 255],
            wing_mem_light: [148, 86, 216, 255],
            horn: [196, 178, 238, 255],
            eye: [112, 246, 255, 255],
            spike: [178, 112, 242, 255],
        },
        DragonScale::Gold => ScalePalette {
            scale_dark: [154, 98, 18, 255],
            scale_mid: [222, 158, 34, 255],
            scale_light: [252, 212, 74, 255],
            belly: [255, 242, 172, 255],
            belly_shade: [216, 174, 92, 255],
            wing_bone: [178, 118, 24, 255],
            wing_mem_dark: [204, 112, 28, 255],
            wing_mem_light: [252, 178, 62, 255],
            horn: [255, 250, 224, 255],
            eye: [72, 248, 168, 255],
            spike: [255, 234, 132, 255],
        },
    }
}

fn make_rgba_image(
    images: &mut Assets<Image>,
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>,
) -> Handle<Image> {
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in pixels {
        raw.extend_from_slice(&p);
    }
    let mut img = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

#[inline]
fn dpx(buf: &mut [[u8; 4]], w: usize, h: usize, x: i32, y: i32, c: [u8; 4]) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        buf[(y as usize) * w + (x as usize)] = c;
    }
}

fn dline(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    c: [u8; 4],
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        dpx(buf, w, h, x, y, c);
    }
}

fn dthick_line(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    r: i32,
    c: [u8; 4],
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let cx = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let cy = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + 1 {
                    dpx(buf, w, h, cx + dx, cy + dy, c);
                }
            }
        }
    }
}

fn dellipse(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    c: [u8; 4],
) {
    let min_x = (cx - rx - 1.0).floor() as i32;
    let max_x = (cx + rx + 1.0).ceil() as i32;
    let min_y = (cy - ry - 1.0).floor() as i32;
    let max_y = (cy + ry + 1.0).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let nx = (x as f32 - cx) / rx.max(0.5);
            let ny = (y as f32 - cy) / ry.max(0.5);
            if nx * nx + ny * ny <= 1.0 {
                dpx(buf, w, h, x, y, c);
            }
        }
    }
}

fn dtriangle(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    c: [u8; 4],
) {
    let min_x = p0.0.min(p1.0).min(p2.0).floor() as i32;
    let max_x = p0.0.max(p1.0).max(p2.0).ceil() as i32;
    let min_y = p0.1.min(p1.1).min(p2.1).floor() as i32;
    let max_y = p0.1.max(p1.1).max(p2.1).ceil() as i32;
    let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
    if area.abs() < 0.01 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.25;
            let py = y as f32 + 0.25;
            let w0 = ((p1.0 - px) * (p2.1 - py) - (p2.0 - px) * (p1.1 - py)) / area;
            let w1 = ((p2.0 - px) * (p0.1 - py) - (p0.0 - px) * (p2.1 - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 >= -0.04 && w1 >= -0.04 && w2 >= -0.04 {
                dpx(buf, w, h, x, y, c);
            }
        }
    }
}

fn outline_dragon(buf: &mut [[u8; 4]], w: usize, h: usize) {
    let orig = buf.to_vec();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let idx = (y as usize) * w + (x as usize);
            if orig[idx][3] > 0 {
                continue;
            }
            let mut near = false;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                    if orig[(ny as usize) * w + (nx as usize)][3] > 0 {
                        near = true;
                        break;
                    }
                }
            }
            if near {
                buf[idx] = [20, 16, 24, 240];
            }
        }
    }
}

fn draw_wing(
    buf: &mut [[u8; 4]],
    pal: &ScalePalette,
    shoulder: (i32, i32),
    wrist: (i32, i32),
    tip_outer: (i32, i32),
    tip_mid: (i32, i32),
    tip_inner: (i32, i32),
    far_wing: bool,
) {
    let mem_a = if far_wing {
        pal.scale_dark
    } else {
        pal.wing_mem_dark
    };
    let mem_b = if far_wing {
        pal.wing_mem_dark
    } else {
        pal.wing_mem_light
    };
    let bone = if far_wing {
        pal.scale_dark
    } else {
        pal.wing_bone
    };

    let s = (shoulder.0 as f32, shoulder.1 as f32);
    let wr = (wrist.0 as f32, wrist.1 as f32);
    let t1 = (tip_outer.0 as f32, tip_outer.1 as f32);
    let t2 = (tip_mid.0 as f32, tip_mid.1 as f32);
    let t3 = (tip_inner.0 as f32, tip_inner.1 as f32);

    // Three overlapping bat-wing membrane webs with warm light->dark shading
    dtriangle(buf, DRAGON_W, DRAGON_H, wr, t1, t2, mem_b);
    dtriangle(buf, DRAGON_W, DRAGON_H, s, wr, t2, mem_a);
    dtriangle(buf, DRAGON_W, DRAGON_H, s, t2, t3, mem_a);

    // Wing finger bones & wrist claw
    dthick_line(buf, DRAGON_W, DRAGON_H, shoulder.0, shoulder.1, wrist.0, wrist.1, 1, bone);
    dline(buf, DRAGON_W, DRAGON_H, wrist.0, wrist.1, tip_outer.0, tip_outer.1, bone);
    dline(buf, DRAGON_W, DRAGON_H, wrist.0, wrist.1, tip_mid.0, tip_mid.1, bone);
    dline(buf, DRAGON_W, DRAGON_H, shoulder.0, shoulder.1, tip_inner.0, tip_inner.1, bone);
    dpx(buf, DRAGON_W, DRAGON_H, wrist.0, wrist.1 - 1, pal.horn);
}

fn build_dragon_frame(scale: DragonScale, frame: usize) -> Vec<[u8; 4]> {
    let mut px = vec![[0u8; 4]; DRAGON_W * DRAGON_H];
    let pal = palette_for(scale);

    // Frame 4: Sleeping coiled dragon
    if frame == 4 {
        // Coiled scaly torso & curled tail
        dellipse(&mut px, DRAGON_W, DRAGON_H, 23.0, 24.5, 9.5, 5.2, pal.scale_dark);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 22.5, 23.5, 8.8, 4.4, pal.scale_mid);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 21.5, 22.0, 6.5, 2.6, pal.scale_light);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 24.0, 27.5, 6.8, 2.0, pal.belly_shade);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 24.0, 26.8, 5.8, 1.4, pal.belly);

        // Curled tail hugging front bottom
        dthick_line(&mut px, DRAGON_W, DRAGON_H, 14, 24, 11, 27, 1, pal.scale_mid);
        dthick_line(&mut px, DRAGON_W, DRAGON_H, 11, 27, 21, 29, 1, pal.scale_dark);
        dline(&mut px, DRAGON_W, DRAGON_H, 21, 29, 29, 28, pal.scale_mid);
        dtriangle(&mut px, DRAGON_W, DRAGON_H, (29.0, 28.0), (33.0, 26.5), (32.0, 29.5), pal.spike);

        // Draped folded wing across the back
        draw_wing(
            &mut px,
            &pal,
            (25, 21),
            (18, 16),
            (12, 19),
            (14, 23),
            (21, 24),
            false,
        );

        // Dorsal ridge along upper curve
        for &(sx, sy) in &[(16, 20), (19, 19), (22, 19), (25, 19), (28, 20)] {
            dpx(&mut px, DRAGON_W, DRAGON_H, sx, sy, pal.spike);
            dpx(&mut px, DRAGON_W, DRAGON_H, sx, sy - 1, pal.horn);
        }

        // Resting head tucked on front claw at right
        dellipse(&mut px, DRAGON_W, DRAGON_H, 32.5, 24.5, 4.4, 2.8, pal.scale_mid);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 35.5, 25.0, 2.8, 1.8, pal.scale_light);
        dline(&mut px, DRAGON_W, DRAGON_H, 30, 22, 26, 18, pal.horn);
        dline(&mut px, DRAGON_W, DRAGON_H, 31, 23, 27, 20, pal.horn);
        // Closed slit eye
        dline(&mut px, DRAGON_W, DRAGON_H, 33, 24, 35, 24, pal.scale_dark);
        // Tucked foreclaw under chin
        dline(&mut px, DRAGON_W, DRAGON_H, 28, 27, 33, 27, pal.scale_dark);
        dpx(&mut px, DRAGON_W, DRAGON_H, 34, 27, pal.horn);

        outline_dragon(&mut px, DRAGON_W, DRAGON_H);
        return px;
    }

    let is_fire = frame == 3;
    let body_dy = match frame {
        0 => 1,
        2 => -1,
        _ => 0,
    };

    // 1. Far wing (behind body for depth)
    let far_wing_pts = match frame {
        0 => ((23, 18 + body_dy), (28, 7), (22, 2), (16, 4), (18, 10)),
        1 => ((23, 19 + body_dy), (28, 12), (22, 7), (16, 9), (18, 13)),
        2 => ((23, 19 + body_dy), (26, 21), (20, 25), (14, 23), (17, 20)),
        _ => ((23, 19 + body_dy), (28, 8), (21, 3), (16, 6), (18, 12)),
    };
    draw_wing(
        &mut px,
        &pal,
        far_wing_pts.0,
        far_wing_pts.1,
        far_wing_pts.2,
        far_wing_pts.3,
        far_wing_pts.4,
        true,
    );

    // 2. S-curved tail reaching left + spade tail tip
    dthick_line(&mut px, DRAGON_W, DRAGON_H, 16, 21 + body_dy, 10, 24 + body_dy, 1, pal.scale_dark);
    dthick_line(&mut px, DRAGON_W, DRAGON_H, 10, 24 + body_dy, 5, 20 + body_dy, 1, pal.scale_mid);
    dline(&mut px, DRAGON_W, DRAGON_H, 5, 20 + body_dy, 2, 17 + body_dy, pal.scale_light);
    dtriangle(
        &mut px,
        DRAGON_W,
        DRAGON_H,
        (3.0, (17 + body_dy) as f32),
        (0.0, (15 + body_dy) as f32),
        (2.0, (20 + body_dy) as f32),
        pal.spike,
    );

    // 3. Torso + armored belly scutes + hind & fore legs with claws
    dellipse(&mut px, DRAGON_W, DRAGON_H, 21.0, (21 + body_dy) as f32, 6.8, 3.8, pal.scale_dark);
    dellipse(&mut px, DRAGON_W, DRAGON_H, 21.2, (20 + body_dy) as f32, 6.2, 3.0, pal.scale_mid);
    dellipse(&mut px, DRAGON_W, DRAGON_H, 21.5, (19 + body_dy) as f32, 4.6, 1.8, pal.scale_light);
    // Ribbed belly plates
    dellipse(&mut px, DRAGON_W, DRAGON_H, 22.0, (23 + body_dy) as f32, 4.8, 1.5, pal.belly_shade);
    dellipse(&mut px, DRAGON_W, DRAGON_H, 22.2, (22 + body_dy) as f32, 4.2, 1.0, pal.belly);
    for rx in [19, 21, 23, 25] {
        dpx(&mut px, DRAGON_W, DRAGON_H, rx, 23 + body_dy, pal.belly_shade);
    }

    // Hind leg & talon
    dthick_line(&mut px, DRAGON_W, DRAGON_H, 17, 23 + body_dy, 15, 27 + body_dy, 1, pal.scale_dark);
    dline(&mut px, DRAGON_W, DRAGON_H, 15, 27 + body_dy, 17, 28 + body_dy, pal.scale_mid);
    dpx(&mut px, DRAGON_W, DRAGON_H, 18, 28 + body_dy, pal.horn);
    // Fore leg & claw
    dline(&mut px, DRAGON_W, DRAGON_H, 25, 23 + body_dy, 27, 27 + body_dy, pal.scale_mid);
    dpx(&mut px, DRAGON_W, DRAGON_H, 28, 27 + body_dy, pal.horn);
    dpx(&mut px, DRAGON_W, DRAGON_H, 27, 28 + body_dy, pal.horn);

    // 4. S-curved neck sweeping up & right
    dthick_line(&mut px, DRAGON_W, DRAGON_H, 26, 20 + body_dy, 30, 16 + body_dy, 2, pal.scale_dark);
    dthick_line(&mut px, DRAGON_W, DRAGON_H, 30, 16 + body_dy, 34, 13 + body_dy, 1, pal.scale_mid);
    dline(&mut px, DRAGON_W, DRAGON_H, 27, 21 + body_dy, 31, 17 + body_dy, pal.belly);

    // Dorsal spines down spine and neck
    for &(sx, sy) in &[
        (8, 22),
        (12, 21),
        (16, 18),
        (19, 17),
        (22, 17),
        (26, 17),
        (29, 14),
        (32, 12),
    ] {
        dpx(&mut px, DRAGON_W, DRAGON_H, sx, sy + body_dy, pal.spike);
        dpx(&mut px, DRAGON_W, DRAGON_H, sx - 1, sy - 1 + body_dy, pal.spike);
    }

    // 5. Horned Head & Jaws (closed/snarling vs roaring fire breath)
    let hy = body_dy;
    if is_fire {
        // Upper skull + snout tilted forward-up
        dellipse(&mut px, DRAGON_W, DRAGON_H, 36.5, (11 + hy) as f32, 4.2, 2.2, pal.scale_mid);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 39.5, (10 + hy) as f32, 3.0, 1.4, pal.scale_light);
        // Wide-open lower jaw
        dthick_line(&mut px, DRAGON_W, DRAGON_H, 35, 13 + hy, 41, 16 + hy, 1, pal.scale_dark);
        dline(&mut px, DRAGON_W, DRAGON_H, 36, 14 + hy, 41, 17 + hy, pal.belly);
        // Swept horns
        dline(&mut px, DRAGON_W, DRAGON_H, 34, 10 + hy, 28, 5 + hy, pal.horn);
        dline(&mut px, DRAGON_W, DRAGON_H, 35, 11 + hy, 30, 7 + hy, pal.horn);
        // Glowing fierce eye
        dpx(&mut px, DRAGON_W, DRAGON_H, 36, 10 + hy, pal.eye);
        dpx(&mut px, DRAGON_W, DRAGON_H, 37, 10 + hy, [255, 255, 255, 255]);
        // Fangs
        dpx(&mut px, DRAGON_W, DRAGON_H, 41, 12 + hy, pal.horn);
        dpx(&mut px, DRAGON_W, DRAGON_H, 40, 15 + hy, pal.horn);
        // Molten glowing throat & flame cone right out of the jaws!
        dtriangle(
            &mut px,
            DRAGON_W,
            DRAGON_H,
            (37.0, (13 + hy) as f32),
            (47.0, (9 + hy) as f32),
            (47.0, (17 + hy) as f32),
            [255, 116, 28, 255],
        );
        dtriangle(
            &mut px,
            DRAGON_W,
            DRAGON_H,
            (38.0, (13 + hy) as f32),
            (46.0, (11 + hy) as f32),
            (46.0, (15 + hy) as f32),
            [255, 232, 92, 255],
        );
        dpx(&mut px, DRAGON_W, DRAGON_H, 39, 13 + hy, [255, 255, 224, 255]);
        dpx(&mut px, DRAGON_W, DRAGON_H, 40, 13 + hy, [255, 255, 224, 255]);
    } else {
        // Fierce skull + closed snarling snout
        dellipse(&mut px, DRAGON_W, DRAGON_H, 36.5, (12 + hy) as f32, 4.2, 2.5, pal.scale_mid);
        dellipse(&mut px, DRAGON_W, DRAGON_H, 40.0, (12 + hy) as f32, 2.8, 1.5, pal.scale_light);
        dline(&mut px, DRAGON_W, DRAGON_H, 36, 14 + hy, 42, 14 + hy, pal.scale_dark);
        // Swept twin horns
        dline(&mut px, DRAGON_W, DRAGON_H, 34, 10 + hy, 28, 5 + hy, pal.horn);
        dline(&mut px, DRAGON_W, DRAGON_H, 35, 11 + hy, 30, 8 + hy, pal.horn);
        // Glowing eye & nostril
        dpx(&mut px, DRAGON_W, DRAGON_H, 36, 11 + hy, pal.eye);
        dpx(&mut px, DRAGON_W, DRAGON_H, 37, 11 + hy, pal.eye);
        dpx(&mut px, DRAGON_W, DRAGON_H, 42, 11 + hy, pal.scale_dark);
        // Fang peeking out
        dpx(&mut px, DRAGON_W, DRAGON_H, 41, 14 + hy, pal.horn);
    }

    // 6. Hero Near Wing (anchored at shoulder, layered crisp above body!)
    let near_wing_pts = match frame {
        0 => ((22, 18 + body_dy), (13, 5), (5, 4), (9, 11), (15, 16)),
        1 => ((22, 19 + body_dy), (11, 11), (4, 9), (8, 16), (15, 18)),
        2 => ((22, 19 + body_dy), (13, 22), (6, 29), (12, 31), (18, 26)),
        _ => ((22, 18 + body_dy), (12, 7), (4, 7), (9, 13), (15, 17)),
    };
    draw_wing(
        &mut px,
        &pal,
        near_wing_pts.0,
        near_wing_pts.1,
        near_wing_pts.2,
        near_wing_pts.3,
        near_wing_pts.4,
        false,
    );

    outline_dragon(&mut px, DRAGON_W, DRAGON_H);
    px
}

fn build_dragon_shadow() -> Vec<[u8; 4]> {
    let w = 36usize;
    let h = 16usize;
    let mut px = vec![[0u8; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 - (w as f32 * 0.5)) / (w as f32 * 0.46);
            let ny = (y as f32 - (h as f32 * 0.5)) / (h as f32 * 0.44);
            let d2 = nx * nx + ny * ny;
            if d2 <= 1.0 {
                let alpha = ((1.0 - d2) * 145.0).clamp(0.0, 145.0) as u8;
                px[y * w + x] = [8, 10, 16, alpha];
            }
        }
    }
    px
}

pub fn setup_dragon_sprites(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let scales = [DragonScale::Crimson, DragonScale::Obsidian, DragonScale::Gold];
    let frames = std::array::from_fn(|s_idx| {
        let scale = scales[s_idx];
        std::array::from_fn(|f| {
            let px = build_dragon_frame(scale, f);
            make_rgba_image(&mut images, DRAGON_W, DRAGON_H, px)
        })
    });
    let shadow = make_rgba_image(&mut images, 36, 16, build_dragon_shadow());
    commands.insert_resource(DragonSpriteBank { frames, shadow });
    commands.init_resource::<DragonVisualPool>();
}

pub fn sync_dragon_sprites(
    mut commands: Commands,
    time: Res<Time>,
    sandbox: Res<SandboxRes>,
    bank: Res<DragonSpriteBank>,
    mut pool: ResMut<DragonVisualPool>,
    mut tf_q: Query<&mut Transform>,
    mut sp_q: Query<&mut Sprite>,
) {
    let dt = time.delta_secs().min(0.05);
    let tile_w = WORLD_SPRITE_W / WORLD_W as f32;
    let tile_h = WORLD_SPRITE_H / WORLD_H as f32;
    let sprite_size = Vec2::new(DRAGON_W as f32, DRAGON_H as f32);

    let alive_ids: HashSet<u32> = sandbox.world.dragons.iter().map(|d| d.id).collect();
    pool.map.retain(|id, vis| {
        if alive_ids.contains(id) {
            true
        } else {
            commands.entity(vis.root).despawn_recursive();
            false
        }
    });

    for d in &sandbox.world.dragons {
        let s_idx = match d.scale {
            DragonScale::Crimson => 0,
            DragonScale::Obsidian => 1,
            DragonScale::Gold => 2,
        };
        let target_wx = (d.x / WORLD_W as f32 - 0.5) * WORLD_SPRITE_W;
        let target_wy = (0.5 - d.y / WORLD_H as f32) * WORLD_SPRITE_H;
        let target_wz = 4.5 + (d.y / WORLD_H as f32) * 0.5;
        let lift_px = d.altitude * 1.5 * tile_h;
        let tint = if d.hurt_flash > 0 {
            Color::srgb(1.45, 0.55, 0.45)
        } else {
            Color::WHITE
        };

        if let Some(vis) = pool.map.get_mut(&d.id) {
            if d.vx < -0.06 {
                vis.facing_left = true;
            } else if d.vx > 0.06 {
                vis.facing_left = false;
            }
            let flip = vis.facing_left;

            if d.state != DragonState::Sleeping {
                let speed_mul = if d.state == DragonState::Swooping {
                    1.35
                } else {
                    1.0
                };
                vis.flap_phase = (vis.flap_phase
                    + dt * 7.5 * speed_mul * (sandbox.sim_speed.max(1) as f32).sqrt())
                    % std::f32::consts::TAU;
            }
            vis.last_x = d.x;
            vis.last_y = d.y;

            let frame_idx = match d.state {
                DragonState::Sleeping => 4,
                DragonState::BreathingFire => 3,
                DragonState::Soaring | DragonState::Swooping => {
                    let s = vis.flap_phase.sin();
                    if s > 0.35 {
                        0
                    } else if s < -0.35 {
                        2
                    } else {
                        1
                    }
                }
            };

            let bob = if d.state == DragonState::Sleeping {
                0.0
            } else {
                (vis.flap_phase * 2.0).sin() * 1.6 * d.altitude
            };
            let raw_tilt = if d.state == DragonState::Sleeping {
                0.0
            } else {
                let pitch = (-d.vy * 0.35).clamp(-0.28, 0.28);
                if flip { -pitch } else { pitch }
            };

            if let Ok(mut tf) = tf_q.get_mut(vis.root) {
                tf.translation = Vec3::new(target_wx, target_wy, target_wz);
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.body) {
                tf.translation = Vec3::new(0.0, lift_px + bob, 0.1);
                tf.rotation = Quat::from_rotation_z(raw_tilt);
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.body) {
                sp.image = bank.frames[s_idx][frame_idx].clone();
                sp.flip_x = flip;
                sp.color = tint;
            }
            if let Ok(mut tf) = tf_q.get_mut(vis.shadow) {
                let sc = (1.0 - d.altitude * 0.28).clamp(0.55, 1.0);
                tf.translation = Vec3::new(0.0, -4.0, -0.1);
                tf.scale = Vec3::new(sc, sc, 1.0);
            }
            if let Ok(mut sp) = sp_q.get_mut(vis.shadow) {
                sp.color = Color::srgba(1.0, 1.0, 1.0, (0.55 - d.altitude * 0.18).clamp(0.2, 0.6));
            }
        } else {
            let facing_left = d.vx < 0.0;
            let init_frame = match d.state {
                DragonState::Sleeping => 4,
                DragonState::BreathingFire => 3,
                _ => 1,
            };
            let mut body_e = Entity::PLACEHOLDER;
            let mut shadow_e = Entity::PLACEHOLDER;
            let _ = tile_w;

            let root = commands
                .spawn((
                    Transform::from_xyz(target_wx, target_wy, target_wz),
                    Visibility::Visible,
                ))
                .with_children(|parent| {
                    shadow_e = parent
                        .spawn((
                            Sprite {
                                image: bank.shadow.clone(),
                                custom_size: Some(Vec2::new(34.0, 14.0)),
                                color: Color::srgba(
                                    1.0,
                                    1.0,
                                    1.0,
                                    (0.55 - d.altitude * 0.18).clamp(0.2, 0.6),
                                ),
                                ..default()
                            },
                            Transform::from_xyz(0.0, -4.0, -0.1).with_scale(Vec3::splat(
                                (1.0 - d.altitude * 0.28).clamp(0.55, 1.0),
                            )),
                        ))
                        .id();
                    body_e = parent
                        .spawn((
                            Sprite {
                                image: bank.frames[s_idx][init_frame].clone(),
                                custom_size: Some(sprite_size),
                                flip_x: facing_left,
                                color: tint,
                                ..default()
                            },
                            Transform::from_xyz(0.0, lift_px, 0.1),
                        ))
                        .id();
                })
                .id();

            pool.map.insert(
                d.id,
                DragonVisual {
                    root,
                    body: body_e,
                    shadow: shadow_e,
                    last_x: d.x,
                    last_y: d.y,
                    facing_left,
                    flap_phase: (d.id as f32) * 1.1,
                },
            );
        }
    }
}
