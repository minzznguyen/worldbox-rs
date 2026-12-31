//! Pixel art for the townsfolk ([`super::residents`]): 24x32 sprites drawn at the villagers'
//! size and in their chunky, dark-outlined style, each with two walking frames. The game draws
//! every avatar at the same height, so the children are drawn shorter on the same canvas, feet
//! on the same row as the grown-ups'.

use super::residents::RESIDENTS;

pub(super) type Rgba = [u8; 4];

pub(super) const W: i32 = 24;
pub(super) const H: i32 = 32;
pub(super) const CLEAR: Rgba = [0, 0, 0, 0];
const OUTLINE: Rgba = [24, 22, 26, 255];
const EYE: Rgba = [32, 34, 42, 255];

/// Which foot is forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Stand,
    Left,
    Right,
}

#[derive(Clone)]
pub(crate) struct Pic {
    pub(crate) px: Vec<Rgba>,
}

impl Pic {
    pub(super) fn new() -> Self {
        Self { px: vec![CLEAR; (W * H) as usize] }
    }

    pub(super) fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.px[(y * W + x) as usize] = c;
        }
    }

    pub(super) fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    pub(super) fn row(&mut self, x0: i32, x1: i32, y: i32, c: Rgba) {
        self.rect(x0, y, x1 - x0 + 1, 1, c);
    }

    pub(super) fn col(&mut self, x: i32, y0: i32, y1: i32, c: Rgba) {
        self.rect(x, y0, 1, y1 - y0 + 1, c);
    }

    pub(super) fn dots(&mut self, pts: &[(i32, i32)], c: Rgba) {
        for &(x, y) in pts {
            self.set(x, y, c);
        }
    }

    /// The villagers' dark outline round every solid pixel.
    pub(super) fn outline(&mut self) {
        let orig = self.px.clone();
        let solid = |x: i32, y: i32| {
            (0..W).contains(&x) && (0..H).contains(&y) && orig[(y * W + x) as usize][3] > 0
        };
        for y in 0..H {
            for x in 0..W {
                if !solid(x, y) && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)) {
                    self.px[(y * W + x) as usize] = OUTLINE;
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Build {
    Adult,
    /// A broad grown-up (a belly, or just big).
    Big,
    /// Twelve or so.
    Teen,
    /// Eight or so.
    Kid,
}

/// Where the parts of a body are (all inclusive), for the hair and clothes drawn on top.
#[derive(Clone, Copy)]
pub(super) struct Geo {
    pub(super) hx: i32,
    pub(super) hy: i32,
    pub(super) tx0: i32,
    pub(super) tx1: i32,
    pub(super) ty0: i32,
    pub(super) ty1: i32,
    pub(super) al: i32,
    pub(super) ar: i32,
    pub(super) arm_top: i32,
    pub(super) arm_len: i32,
    pub(super) leg_y0: i32,
    pub(super) ll: i32,
    pub(super) rl: i32,
    pub(super) leg_w: i32,
    pub(super) shoe_y: i32,
}

pub(super) fn geo(b: Build) -> Geo {
    match b {
        Build::Adult => Geo { hx: 8, hy: 5, tx0: 7, tx1: 16, ty0: 13, ty1: 20, al: 5, ar: 17, arm_top: 13, arm_len: 6, leg_y0: 21, ll: 8, rl: 13, leg_w: 3, shoe_y: 28 },
        Build::Big => Geo { hx: 8, hy: 5, tx0: 6, tx1: 17, ty0: 13, ty1: 20, al: 4, ar: 18, arm_top: 13, arm_len: 6, leg_y0: 21, ll: 8, rl: 13, leg_w: 3, shoe_y: 28 },
        Build::Teen => Geo { hx: 8, hy: 9, tx0: 8, tx1: 15, ty0: 17, ty1: 22, al: 6, ar: 16, arm_top: 17, arm_len: 4, leg_y0: 23, ll: 9, rl: 13, leg_w: 2, shoe_y: 28 },
        Build::Kid => Geo { hx: 8, hy: 11, tx0: 8, tx1: 15, ty0: 19, ty1: 23, al: 6, ar: 16, arm_top: 19, arm_len: 3, leg_y0: 24, ll: 9, rl: 13, leg_w: 2, shoe_y: 28 },
    }
}

#[derive(Clone, Copy)]
pub(super) enum Sleeves {
    Long,
    /// This many rows of sleeve, then bare arm.
    Short(i32),
    Bare,
}

#[derive(Clone, Copy)]
pub(super) enum Legs {
    Pants(Rgba),
    /// Shorts, then bare legs.
    Shorts(Rgba),
    /// A skirt of this many rows over the legs, then legs (bare or tights).
    Skirt(Rgba, i32, Rgba),
}

pub(super) struct Outfit {
    pub(super) skin: Rgba,
    pub(super) shade: Rgba,
    pub(super) top: Rgba,
    pub(super) sleeves: Sleeves,
    pub(super) legs: Legs,
    pub(super) shoes: Rgba,
}

/// Where the hands ended up (top-left of each 2x2 hand), after the arms' swing.
pub(super) struct Hands {
    pub(super) l: (i32, i32),
    pub(super) r: (i32, i32),
}

pub(super) fn body(p: &mut Pic, g: &Geo, step: Step, o: &Outfit) -> Hands {
    // Legs and shoes; the forward foot is lifted a row.
    let (l_up, r_up) = match step {
        Step::Left => (1, 0),
        Step::Right => (0, 1),
        Step::Stand => (0, 0),
    };
    for (x0, up, out) in [(g.ll, l_up, -1), (g.rl, r_up, 0)] {
        let shoe_top = g.shoe_y - up;
        for y in g.leg_y0..shoe_top {
            let c = match o.legs {
                Legs::Pants(c) => c,
                Legs::Shorts(c) => {
                    if y < g.leg_y0 + 2 {
                        c
                    } else {
                        o.skin
                    }
                }
                Legs::Skirt(_, _, legs) => legs,
            };
            p.row(x0, x0 + g.leg_w - 1, y, c);
        }
        let sx = if out < 0 { x0 - 1 } else { x0 };
        p.rect(sx, shoe_top, g.leg_w + 1, 2, o.shoes);
    }
    let seat = match o.legs {
        Legs::Pants(c) | Legs::Shorts(c) => c,
        Legs::Skirt(_, _, legs) => legs,
    };
    p.rect(g.ll + g.leg_w, g.leg_y0, g.rl - g.ll - g.leg_w, 2, seat);
    if let Legs::Skirt(c, rows, _) = o.legs {
        for i in 0..rows {
            let flare = if i == rows - 1 { 1 } else { 0 };
            p.row(g.tx0 - flare, g.tx1 + flare, g.leg_y0 + i, c);
        }
    }

    // Torso and arms; the arms swing against the legs.
    p.rect(g.tx0, g.ty0, g.tx1 - g.tx0 + 1, g.ty1 - g.ty0 + 1, o.top);
    let (l_sw, r_sw) = match step {
        Step::Left => (-1, 1),
        Step::Right => (1, -1),
        Step::Stand => (0, 0),
    };
    let mut hands = Hands { l: (0, 0), r: (0, 0) };
    for (ax, sw, left) in [(g.al, l_sw, true), (g.ar, r_sw, false)] {
        let top = g.arm_top + sw;
        for i in 0..g.arm_len {
            let c = match o.sleeves {
                Sleeves::Long => o.top,
                Sleeves::Short(n) if i < n => o.top,
                _ => o.skin,
            };
            p.row(ax, ax + 1, top + i, c);
        }
        p.rect(ax, top + g.arm_len, 2, 2, o.skin);
        let hand = (ax, top + g.arm_len);
        if left {
            hands.l = hand;
        } else {
            hands.r = hand;
        }
    }

    // Head: rounded, a shaded chin, two eyes.
    p.rect(g.hx, g.hy, 8, 8, o.skin);
    p.row(g.hx + 1, g.hx + 6, g.hy + 7, o.shade);
    p.dots(&[(g.hx, g.hy), (g.hx + 7, g.hy), (g.hx, g.hy + 7), (g.hx + 7, g.hy + 7)], CLEAR);
    p.dots(&[(g.hx + 2, g.hy + 4), (g.hx + 2, g.hy + 5), (g.hx + 5, g.hy + 4), (g.hx + 5, g.hy + 5)], EYE);
    hands
}

pub(super) fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    [r, g, b, 255]
}

fn rhonda(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(236, 190, 158);
    let cardigan = rgb(134, 46, 66);
    body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(204, 150, 122),
        top: cardigan,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(88, 112, 156)),
        shoes: rgb(56, 42, 36),
    });
    // A mustard floral blouse under the open cardigan.
    let blouse = rgb(232, 200, 104);
    p.rect(10, g.ty0, 4, g.ty1 - g.ty0 + 1, blouse);
    p.dots(&[(11, 15), (12, 18), (10, 20)], rgb(226, 118, 146));
    // A big brassy perm, dark at the roots.
    let hair = rgb(214, 150, 70);
    let roots = rgb(132, 88, 48);
    p.row(hx + 1, hx + 6, hy - 2, hair);
    p.row(hx - 1, hx + 8, hy - 1, hair);
    p.row(hx - 2, hx + 9, hy, hair);
    p.row(hx - 2, hx + 9, hy + 1, hair);
    p.dots(&[(hx - 2, hy + 2), (hx - 1, hy + 2), (hx, hy + 2), (hx + 2, hy + 2), (hx + 4, hy + 2), (hx + 7, hy + 2), (hx + 8, hy + 2), (hx + 9, hy + 2)], hair);
    for y in hy + 3..=hy + 6 {
        p.dots(&[(hx - 2, y), (hx - 1, y), (hx + 8, y), (hx + 9, y)], hair);
    }
    p.dots(&[(hx - 1, hy + 7), (hx + 8, hy + 7)], hair);
    p.dots(&[(hx + 2, hy - 2), (hx + 3, hy - 2), (hx + 3, hy - 1), (hx + 4, hy - 1), (hx - 1, hy + 1), (hx + 9, hy + 3), (hx - 2, hy + 5), (hx + 8, hy + 6)], roots);
    // Blue eyeshadow, a flat mouth and a cigarette.
    p.dots(&[(hx + 2, hy + 3), (hx + 5, hy + 3)], rgb(96, 140, 200));
    p.dots(&[(hx + 2, hy + 6), (hx + 3, hy + 6)], rgb(150, 78, 74));
    p.dots(&[(hx + 4, hy + 6), (hx + 5, hy + 6)], rgb(242, 240, 234));
    p.set(hx + 6, hy + 6, rgb(240, 110, 40));
    p.outline();
    p
}

fn timmy(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Kid);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(244, 204, 172);
    let red = rgb(204, 62, 56);
    let white = rgb(240, 240, 240);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(214, 168, 136),
        top: red,
        sleeves: Sleeves::Short(2),
        legs: Legs::Shorts(rgb(190, 160, 110)),
        shoes: white,
    });
    p.row(g.tx0, g.tx1, g.ty0 + 2, white);
    // Blue ball cap over brown hair.
    let cap = rgb(44, 84, 170);
    p.row(hx + 1, hx + 6, hy - 1, cap);
    p.row(hx, hx + 7, hy, cap);
    p.row(hx, hx + 7, hy + 1, cap);
    p.row(hx - 1, hx + 8, hy + 2, rgb(30, 56, 118));
    p.dots(&[(hx + 3, hy), (hx + 4, hy)], white);
    p.dots(&[(hx, hy + 3), (hx + 7, hy + 3)], rgb(122, 74, 42));
    // Grin, rosy cheeks, freckles.
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(150, 80, 74));
    p.dots(&[(hx + 1, hy + 5), (hx + 6, hy + 5)], rgb(240, 150, 150));
    // A baseball glove on his left hand.
    let glove = rgb(150, 94, 50);
    p.rect(h.l.0 - 1, h.l.1 - 1, 3, 3, glove);
    p.set(h.l.0, h.l.1, rgb(110, 66, 34));
    p.outline();
    p
}

fn sally(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Kid);
    let (hx, hy) = (g.hx, g.hy);
    let pink = rgb(236, 112, 166);
    let white = rgb(248, 246, 248);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(248, 214, 186),
        shade: rgb(222, 180, 150),
        top: pink,
        sleeves: Sleeves::Short(2),
        legs: Legs::Skirt(pink, 2, white),
        shoes: rgb(40, 36, 48),
    });
    p.row(g.tx0 + 2, g.tx1 - 2, g.ty0, white);
    // Blonde pigtails and a big pink bow.
    let hair = rgb(240, 200, 96);
    let curl = rgb(206, 158, 64);
    p.row(hx + 1, hx + 6, hy - 1, hair);
    p.row(hx, hx + 7, hy, hair);
    p.row(hx, hx + 7, hy + 1, hair);
    p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 2, hy + 2), (hx + 5, hy + 2), (hx + 6, hy + 2), (hx + 7, hy + 2)], hair);
    for y in hy + 2..=hy + 6 {
        p.dots(&[(hx - 2, y), (hx - 1, y), (hx + 8, y), (hx + 9, y)], hair);
    }
    p.dots(&[(hx - 2, hy + 4), (hx - 1, hy + 6), (hx + 9, hy + 4), (hx + 8, hy + 6), (hx + 3, hy), (hx + 4, hy + 1)], curl);
    p.rect(hx + 5, hy - 3, 2, 2, pink);
    p.rect(hx + 8, hy - 3, 2, 2, pink);
    p.set(hx + 7, hy - 2, pink);
    // Lashes, a pout.
    p.dots(&[(hx + 1, hy + 4), (hx + 6, hy + 4)], EYE);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(220, 110, 130));
    // A little purple handbag.
    let bag = rgb(146, 84, 178);
    p.rect(h.r.0 + 1, h.r.1 + 1, 3, 2, bag);
    p.set(h.r.0 + 2, h.r.1, bag);
    p.outline();
    p
}

fn buck(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Teen);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(236, 196, 160);
    let tee = rgb(44, 42, 50);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(206, 160, 124),
        top: tee,
        sleeves: Sleeves::Short(2),
        legs: Legs::Pants(rgb(80, 104, 150)),
        shoes: rgb(150, 150, 156),
    });
    // A lightning bolt on his band tee; holes in the knees.
    let white = rgb(232, 232, 232);
    p.dots(&[(12, g.ty0 + 1), (11, g.ty0 + 2), (12, g.ty0 + 2), (11, g.ty0 + 3)], white);
    p.dots(&[(g.ll, g.leg_y0 + 2), (g.rl + 1, g.leg_y0 + 3)], skin);
    // A dirty-blond buzz cut, and the rat tail down over his shoulder.
    let hair = rgb(176, 140, 86);
    let dark = rgb(138, 106, 60);
    p.row(hx + 1, hx + 6, hy - 1, hair);
    p.row(hx, hx + 7, hy, hair);
    p.dots(&[(hx, hy + 1), (hx + 1, hy + 1), (hx + 3, hy + 1), (hx + 6, hy + 1), (hx + 7, hy + 1)], hair);
    p.dots(&[(hx + 1, hy - 2), (hx + 4, hy - 2), (hx + 2, hy), (hx + 5, hy)], dark);
    p.dots(&[(hx + 8, hy + 4), (hx + 8, hy + 5), (hx + 8, hy + 6), (hx + 9, hy + 7), (hx + 9, hy + 8), (hx + 9, hy + 9), (hx + 9, hy + 10)], dark);
    // A smirk and a bandaid.
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(150, 80, 74));
    p.set(hx + 5, hy + 7, rgb(150, 80, 74));
    p.dots(&[(hx + 5, hy + 2), (hx + 6, hy + 2)], rgb(232, 214, 170));
    // A slingshot.
    let wood = rgb(128, 82, 42);
    let (rx, ry) = h.r;
    p.dots(&[(rx + 2, ry + 1), (rx + 2, ry), (rx + 2, ry - 1), (rx + 1, ry - 2), (rx + 3, ry - 2)], wood);
    p.outline();
    p
}

fn mel(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(242, 200, 170);
    let pink = rgb(226, 58, 122);
    let red = rgb(204, 36, 64);
    let gold = rgb(240, 196, 64);
    let white = rgb(248, 246, 242);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(212, 164, 136),
        top: pink,
        sleeves: Sleeves::Bare,
        legs: Legs::Skirt(pink, 4, skin),
        shoes: red,
    });
    // A white fur stole and pearls.
    p.row(g.al, g.ar + 1, g.ty0, white);
    p.row(g.tx0, g.tx1, g.ty0 + 1, white);
    p.dots(&[(g.al, g.ty0 + 1), (g.ar + 1, g.ty0 + 1)], white);
    p.dots(&[(g.al + 1, g.ty0), (g.tx0 + 2, g.ty0 + 1), (g.tx1 - 3, g.ty0 + 1), (g.ar, g.ty0)], rgb(214, 208, 204));
    p.dots(&[(9, g.ty0 + 2), (11, g.ty0 + 3), (12, g.ty0 + 3), (14, g.ty0 + 2)], white);
    // A big blonde blowout with sunglasses pushed up in it.
    let hair = rgb(246, 212, 110);
    let shade = rgb(218, 168, 70);
    p.row(hx, hx + 7, hy - 2, hair);
    p.row(hx - 1, hx + 8, hy - 1, hair);
    p.row(hx - 2, hx + 9, hy, hair);
    p.row(hx - 2, hx + 9, hy + 1, hair);
    p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 2, hy + 2), (hx + 3, hy + 2), (hx + 7, hy + 2)], hair);
    for y in hy + 2..=hy + 8 {
        p.dots(&[(hx - 2, y), (hx - 1, y), (hx + 8, y), (hx + 9, y)], hair);
    }
    p.dots(&[(hx - 1, hy + 3), (hx - 2, hy + 6), (hx + 9, hy + 4), (hx + 8, hy + 7), (hx + 3, hy + 1), (hx + 1, hy - 1)], shade);
    let shades = rgb(30, 30, 36);
    p.dots(&[(hx + 1, hy - 1), (hx + 2, hy - 1), (hx + 3, hy - 1), (hx + 4, hy - 1), (hx + 5, hy - 1), (hx + 6, hy - 1)], shades);
    // Red lips, lashes.
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], red);
    p.dots(&[(hx + 1, hy + 4), (hx + 6, hy + 4)], EYE);
    // Gold bracelet and a gold clutch.
    p.row(h.l.0, h.l.0 + 1, h.l.1, gold);
    p.rect(h.r.0 + 1, h.r.1, 3, 2, gold);
    p.outline();
    p
}

fn pete(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let salmon = rgb(238, 138, 128);
    let brown = rgb(110, 66, 36);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(232, 186, 150),
        shade: rgb(200, 150, 116),
        top: salmon,
        sleeves: Sleeves::Short(3),
        legs: Legs::Pants(rgb(200, 178, 128)),
        shoes: brown,
    });
    // Popped collar, belt, gold watch.
    let collar = rgb(206, 104, 98);
    p.dots(&[(10, g.ty0), (13, g.ty0), (10, g.ty0 - 1), (13, g.ty0 - 1)], collar);
    p.row(g.tx0, g.tx1, g.ty1, brown);
    p.set(h.l.0, h.l.1, rgb(240, 196, 64));
    // A pale yellow sweater tied over his shoulders.
    let sweater = rgb(246, 222, 130);
    p.row(g.al, g.ar + 1, g.ty0, sweater);
    p.dots(&[(11, g.ty0 + 1), (12, g.ty0 + 1), (11, g.ty0 + 2), (10, g.ty0 + 2), (13, g.ty0 + 2), (10, g.ty0 + 3), (13, g.ty0 + 3)], sweater);
    // A blond swoop.
    let hair = rgb(228, 190, 108);
    let shade = rgb(188, 146, 70);
    p.row(hx + 2, hx + 7, hy - 2, hair);
    p.row(hx, hx + 8, hy - 1, hair);
    p.row(hx - 1, hx + 8, hy, hair);
    p.row(hx, hx + 7, hy + 1, hair);
    p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 2, hy + 2), (hx + 7, hy + 2)], hair);
    p.dots(&[(hx + 3, hy - 1), (hx + 4, hy), (hx + 3, hy + 1), (hx + 8, hy - 1)], shade);
    // Half-lidded eyes and a smirk.
    p.dots(&[(hx + 2, hy + 4), (hx + 5, hy + 4)], rgb(200, 150, 116));
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6), (hx + 5, hy + 6)], rgb(150, 80, 74));
    p.set(hx + 6, hy + 5, rgb(150, 80, 74));
    p.outline();
    p
}

fn dave(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let mustard = rgb(206, 164, 62);
    let plaid = rgb(152, 114, 40);
    let black = rgb(28, 28, 34);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(232, 190, 156),
        shade: rgb(200, 152, 120),
        top: mustard,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(112, 82, 58)),
        shoes: rgb(70, 48, 34),
    });
    // Plaid sport coat, white shirt, red tie.
    for y in [g.ty0 + 3, g.ty0 + 6] {
        p.row(g.tx0, g.tx1, y, plaid);
        p.row(g.al, g.al + 1, y, plaid);
        p.row(g.ar, g.ar + 1, y, plaid);
    }
    for x in [g.tx0 + 1, g.tx1 - 1] {
        p.col(x, g.ty0, g.ty1, plaid);
    }
    let white = rgb(244, 244, 244);
    p.rect(10, g.ty0, 4, 4, white);
    p.dots(&[(10, g.ty0 + 4), (13, g.ty0 + 4)], plaid);
    let tie = rgb(200, 40, 48);
    p.col(11, g.ty0, g.ty0 + 6, tie);
    p.col(12, g.ty0, g.ty0 + 5, tie);
    // A gold ring.
    p.set(h.r.0 + 1, h.r.1 + 1, rgb(240, 196, 64));
    // Slicked-back black hair with a shine.
    let sheen = rgb(96, 104, 124);
    p.row(hx + 1, hx + 6, hy - 1, black);
    p.row(hx, hx + 7, hy, black);
    p.row(hx, hx + 7, hy + 1, black);
    p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3)], black);
    p.dots(&[(hx + 2, hy - 1), (hx + 3, hy - 1), (hx + 4, hy), (hx + 5, hy), (hx + 6, hy + 1)], sheen);
    // Raised eyebrows, a mustache and a big white grin.
    p.dots(&[(hx + 2, hy + 3), (hx + 5, hy + 3)], black);
    p.row(hx + 2, hx + 5, hy + 6, black);
    p.dots(&[(hx + 3, hy + 7), (hx + 4, hy + 7)], white);
    p.outline();
    p
}

fn larry(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Big);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(238, 186, 152);
    let white = rgb(242, 242, 238);
    let black = rgb(46, 46, 54);
    let red = rgb(210, 72, 72);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(206, 148, 118),
        top: white,
        sleeves: Sleeves::Short(3),
        legs: Legs::Pants(black),
        shoes: black,
    });
    // Black vest and a red bow tie.
    p.rect(g.tx0, g.ty0, 3, g.ty1 - g.ty0 + 1, black);
    p.rect(g.tx1 - 2, g.ty0, 3, g.ty1 - g.ty0 + 1, black);
    p.dots(&[(10, g.ty0), (11, g.ty0), (12, g.ty0), (13, g.ty0), (11, g.ty0 + 1), (12, g.ty0 + 1)], red);
    // Bald on top, grey-brown tufts at the sides, a shine.
    let tuft = rgb(150, 128, 108);
    p.dots(&[(hx + 2, hy), (hx + 3, hy)], rgb(252, 232, 212));
    for y in hy + 1..=hy + 4 {
        p.dots(&[(hx - 1, y), (hx, y), (hx + 7, y), (hx + 8, y)], tuft);
    }
    p.dots(&[(hx - 2, hy + 2), (hx + 9, hy + 2)], tuft);
    // Red nose and cheeks, a bushy mustache.
    p.dots(&[(hx + 3, hy + 5), (hx + 4, hy + 5), (hx + 1, hy + 5), (hx + 6, hy + 5)], red);
    p.row(hx + 1, hx + 6, hy + 6, tuft);
    p.dots(&[(hx + 3, hy + 7), (hx + 4, hy + 7)], rgb(150, 80, 74));
    // A beer mug: amber glass, white head, a handle.
    let amber = rgb(232, 170, 52);
    let (rx, ry) = h.r;
    p.rect(rx + 1, ry - 1, 3, 3, amber);
    p.row(rx + 1, rx + 3, ry - 2, white);
    p.dots(&[(rx + 4, ry - 1), (rx + 4, ry)], white);
    p.outline();
    p
}

fn alex(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let grey = rgb(150, 156, 168);
    let fold = rgb(118, 124, 136);
    let white = rgb(240, 240, 240);
    let black = rgb(30, 30, 36);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(236, 196, 162),
        shade: rgb(204, 158, 124),
        top: grey,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(70, 96, 140)),
        shoes: white,
    });
    // Hoodie: hood at the neck, drawstrings, a pocket and the orange Skuber "S".
    p.row(g.tx0, g.tx1, g.ty0, fold);
    p.dots(&[(10, g.ty0 + 1), (10, g.ty0 + 2), (13, g.ty0 + 1), (13, g.ty0 + 2)], white);
    p.row(g.tx0 + 2, g.tx1 - 2, g.ty1 - 1, fold);
    let orange = rgb(244, 140, 40);
    p.dots(&[(11, g.ty0 + 3), (12, g.ty0 + 3), (11, g.ty0 + 4), (12, g.ty0 + 5), (11, g.ty0 + 5)], orange);
    // Neat brown hair.
    let hair = rgb(112, 76, 50);
    let part = rgb(84, 56, 36);
    p.row(hx + 1, hx + 6, hy - 1, hair);
    p.row(hx, hx + 7, hy, hair);
    p.row(hx, hx + 7, hy + 1, hair);
    p.dots(&[(hx, hy + 2), (hx + 7, hy + 2)], hair);
    p.dots(&[(hx + 5, hy - 1), (hx + 5, hy)], part);
    // Glasses and a smile.
    p.row(hx + 1, hx + 6, hy + 4, black);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], part);
    // His phone.
    let (rx, ry) = h.r;
    p.rect(rx + 1, ry - 1, 2, 3, black);
    p.set(rx + 1, ry - 1, rgb(90, 170, 240));
    p.outline();
    p
}

fn ashley(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let cream = rgb(234, 222, 198);
    let black = rgb(36, 36, 42);
    body(&mut p, &g, step, &Outfit {
        skin: rgb(240, 200, 168),
        shade: rgb(208, 162, 130),
        top: cream,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(black),
        shoes: black,
    });
    // A teal blouse under her cardigan, and her work badge with its four colored dots.
    p.rect(10, g.ty0, 4, g.ty1 - g.ty0 + 1, rgb(56, 158, 160));
    p.dots(&[(10, g.ty0), (10, g.ty0 + 1), (13, g.ty0), (13, g.ty0 + 1)], black);
    p.rect(10, g.ty0 + 3, 4, 3, rgb(248, 248, 248));
    p.dots(&[(10, g.ty0 + 4)], rgb(66, 133, 244));
    p.dots(&[(11, g.ty0 + 4)], rgb(219, 68, 55));
    p.dots(&[(12, g.ty0 + 4)], rgb(244, 180, 0));
    p.dots(&[(13, g.ty0 + 4)], rgb(15, 157, 88));
    // Shoulder-length brown hair.
    let hair = rgb(98, 62, 40);
    let shade = rgb(70, 44, 28);
    p.row(hx + 1, hx + 6, hy - 1, hair);
    p.row(hx - 1, hx + 8, hy, hair);
    p.row(hx - 1, hx + 8, hy + 1, hair);
    p.dots(&[(hx, hy + 2), (hx + 1, hy + 2), (hx + 2, hy + 2), (hx + 7, hy + 2)], hair);
    for y in hy + 2..=hy + 8 {
        p.dots(&[(hx - 1, y), (hx + 8, y)], hair);
    }
    p.dots(&[(hx + 3, hy), (hx + 2, hy + 1), (hx - 1, hy + 6), (hx + 8, hy + 4)], shade);
    // Her headset: band over the top, ear cups, the mic by her mouth.
    p.row(hx + 1, hx + 6, hy - 2, black);
    p.dots(&[(hx, hy - 1), (hx + 7, hy - 1)], black);
    p.rect(hx - 2, hy + 3, 2, 3, black);
    p.rect(hx + 8, hy + 3, 2, 3, black);
    p.dots(&[(hx - 1, hy + 6), (hx, hy + 7), (hx + 1, hy + 7)], black);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], shade);
    p.outline();
    p
}

fn pastor(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let black = rgb(40, 40, 48);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(238, 196, 164),
        shade: rgb(206, 158, 126),
        top: black,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(black),
        shoes: rgb(24, 24, 30),
    });
    // Clerical collar, shirt folds.
    let fold = rgb(72, 72, 86);
    p.dots(&[(11, g.ty0), (12, g.ty0)], rgb(250, 250, 250));
    p.col(g.tx0 + 2, g.ty0 + 2, g.ty1, fold);
    p.col(g.tx1 - 2, g.ty0 + 2, g.ty1, fold);
    p.col(12, g.leg_y0 + 1, g.leg_y0 + 5, fold);
    // Neat silver hair.
    let silver = rgb(208, 208, 214);
    let shade = rgb(166, 166, 176);
    p.row(hx + 1, hx + 6, hy - 1, silver);
    p.row(hx, hx + 7, hy, silver);
    p.row(hx, hx + 7, hy + 1, silver);
    p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3)], silver);
    p.dots(&[(hx + 2, hy - 1), (hx + 2, hy), (hx + 6, hy + 1)], shade);
    // A kind smile.
    p.dots(&[(hx + 2, hy + 6), (hx + 3, hy + 7), (hx + 4, hy + 7), (hx + 5, hy + 6)], rgb(160, 84, 78));
    // A Bible with a gold cross.
    let (lx, ly) = h.l;
    p.rect(lx - 1, ly - 1, 3, 4, rgb(140, 40, 48));
    p.dots(&[(lx, ly), (lx, ly + 1), (lx - 1, ly)], rgb(240, 196, 64));
    p.outline();
    p
}

fn robert(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Big);
    let (hx, hy) = (g.hx, g.hy);
    let skin = rgb(226, 180, 146);
    let shade = rgb(194, 144, 112);
    let sweats = rgb(130, 132, 140);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade,
        top: skin,
        sleeves: Sleeves::Bare,
        legs: Legs::Pants(sweats),
        shoes: rgb(110, 80, 50),
    });
    // A stained tank top over his belly; saggy sweats; flip-flops.
    let tank = rgb(234, 230, 214);
    p.rect(g.tx0 + 2, g.ty0 + 2, g.tx1 - g.tx0 - 3, g.ty1 - g.ty0 - 1, tank);
    p.col(g.tx0 + 2, g.ty0, g.ty0 + 1, tank);
    p.col(g.tx1 - 2, g.ty0, g.ty0 + 1, tank);
    p.dots(&[(10, g.ty0 + 5), (11, g.ty0 + 5), (11, g.ty0 + 6), (14, g.ty0 + 3)], rgb(206, 188, 112));
    p.dots(&[(g.tx0 + 1, g.ty1), (g.tx1 - 1, g.ty1)], shade);
    let fold = rgb(104, 106, 114);
    p.dots(&[(g.ll + 1, g.leg_y0 + 2), (g.rl + 1, g.leg_y0 + 4), (g.ll, g.leg_y0 + 5)], fold);
    for (x0, up) in [(g.ll - 1, step == Step::Left), (g.rl, step == Step::Right)] {
        let y = g.shoe_y - up as i32;
        p.row(x0, x0 + g.leg_w, y, skin);
    }
    // Messy dirty-blond hair.
    let hair = rgb(150, 124, 78);
    let dark = rgb(112, 90, 52);
    p.dots(&[(hx + 1, hy - 2), (hx + 4, hy - 2), (hx + 6, hy - 2)], hair);
    p.row(hx, hx + 7, hy - 1, hair);
    p.row(hx - 1, hx + 8, hy, hair);
    p.row(hx - 1, hx + 8, hy + 1, hair);
    p.dots(&[(hx - 1, hy + 2), (hx + 1, hy + 2), (hx + 6, hy + 2), (hx + 8, hy + 2), (hx - 1, hy + 3)], hair);
    p.dots(&[(hx + 2, hy - 1), (hx + 5, hy), (hx + 1, hy + 1), (hx + 7, hy + 1)], dark);
    // Droopy eyes, a red nose, stubble.
    p.dots(&[(hx + 2, hy + 4), (hx + 5, hy + 4)], shade);
    p.dots(&[(hx + 3, hy + 5), (hx + 4, hy + 5)], rgb(210, 96, 88));
    let stubble = rgb(170, 136, 112);
    p.dots(&[(hx + 1, hy + 6), (hx + 2, hy + 6), (hx + 5, hy + 6), (hx + 6, hy + 6)], stubble);
    p.row(hx + 2, hx + 5, hy + 7, stubble);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(120, 70, 64));
    // A can of beer.
    let (rx, ry) = h.r;
    p.rect(rx + 1, ry - 1, 2, 3, rgb(184, 190, 200));
    p.row(rx + 1, rx + 2, ry, rgb(210, 96, 88));
    p.outline();
    p
}

fn linda(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let black = rgb(40, 38, 48);
    let red = rgb(204, 40, 52);
    body(&mut p, &g, step, &Outfit {
        skin: rgb(244, 206, 176),
        shade: rgb(214, 170, 140),
        top: black,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(56, 54, 66)),
        shoes: red,
    });
    // Her green Redwood Coffee apron, over the top of her jeans.
    let green = rgb(44, 122, 82);
    p.rect(9, g.ty0 + 2, 6, g.leg_y0 + 2 - g.ty0, green);
    p.dots(&[(9, g.ty0), (9, g.ty0 + 1), (14, g.ty0), (14, g.ty0 + 1)], green);
    p.row(10, 13, g.ty0 + 5, rgb(30, 92, 58));
    // Long purple hair with blunt bangs.
    let hair = rgb(164, 84, 224);
    let shade = rgb(112, 52, 170);
    p.row(hx + 1, hx + 6, hy - 1, hair);
    p.row(hx - 1, hx + 8, hy, hair);
    p.row(hx - 1, hx + 8, hy + 1, hair);
    p.row(hx, hx + 7, hy + 2, hair);
    for y in hy + 3..=hy + 9 {
        p.dots(&[(hx - 1, y), (hx + 8, y)], hair);
    }
    for y in hy + 5..=hy + 9 {
        p.dots(&[(hx - 2, y), (hx + 9, y)], hair);
    }
    p.dots(&[(hx + 2, hy + 1), (hx + 5, hy + 2), (hx - 1, hy + 4), (hx + 9, hy + 7), (hx - 2, hy + 8), (hx + 8, hy + 5)], shade);
    // A red beret, tilted, with a gold star.
    let gold = rgb(244, 196, 60);
    p.row(hx + 3, hx + 7, hy - 3, red);
    p.row(hx + 1, hx + 9, hy - 2, red);
    p.set(hx + 5, hy - 4, red);
    p.set(hx + 4, hy - 2, gold);
    // Winged liner, a nose ring, a smile.
    p.dots(&[(hx + 1, hy + 3), (hx + 6, hy + 3)], EYE);
    p.set(hx + 4, hy + 5, gold);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], rgb(214, 98, 126));
    p.outline();
    p
}

fn harry(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Big);
    let (hx, hy) = (g.hx, g.hy);
    let camo = rgb(96, 116, 66);
    let camo_dark = rgb(62, 78, 44);
    let camo_brown = rgb(128, 100, 62);
    let red = rgb(196, 40, 40);
    body(&mut p, &g, step, &Outfit {
        skin: rgb(234, 180, 140),
        shade: rgb(200, 140, 104),
        top: camo,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(72, 98, 146)),
        shoes: camo_brown,
    });
    // Camo blotches, and a flag patch on his chest.
    p.dots(&[(7, 14), (8, 14), (8, 15), (12, 14), (13, 13), (15, 17), (16, 17), (16, 18), (9, 18), (10, 19), (6, 20), (13, 20), (4, 15), (5, 16), (18, 14), (19, 16), (4, 18)], camo_dark);
    p.dots(&[(10, 16), (11, 16), (7, 17), (14, 15), (17, 19), (12, 18), (5, 13), (19, 18)], camo_brown);
    let white = rgb(240, 240, 240);
    p.row(13, 16, 15, red);
    p.row(13, 16, 16, white);
    p.row(13, 16, 17, red);
    p.rect(13, 15, 2, 2, rgb(52, 72, 150));
    // Red trucker cap.
    p.row(hx + 1, hx + 6, hy - 1, red);
    p.row(hx, hx + 7, hy, red);
    p.row(hx, hx + 7, hy + 1, red);
    p.row(hx - 1, hx + 8, hy + 2, rgb(150, 28, 32));
    // A big bushy beard.
    let beard = rgb(118, 78, 46);
    let dark = rgb(86, 56, 32);
    p.dots(&[(hx, hy + 3), (hx + 7, hy + 3), (hx, hy + 4), (hx + 7, hy + 4), (hx, hy + 5), (hx + 7, hy + 5)], beard);
    p.row(hx, hx + 7, hy + 6, beard);
    p.row(hx, hx + 7, hy + 7, beard);
    p.row(hx + 1, hx + 6, hy + 8, beard);
    p.row(hx + 2, hx + 5, hy + 9, beard);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], dark);
    p.dots(&[(hx + 1, hy + 7), (hx + 5, hy + 8), (hx + 3, hy + 9)], dark);
    p.outline();
    p
}

fn bill(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let suit = rgb(58, 62, 74);
    let stripe = rgb(88, 94, 108);
    let gold = rgb(226, 182, 70);
    let grey = rgb(176, 176, 172);
    body(&mut p, &g, step, &Outfit {
        skin: rgb(236, 198, 166),
        shade: rgb(206, 162, 130),
        top: suit,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(50, 54, 64)),
        shoes: rgb(34, 28, 26),
    });
    // A pinstripe three-piece: white collar, red tie, a gold watch chain.
    for x in [g.tx0 + 1, g.tx1 - 1] {
        p.col(x, g.ty0 + 1, g.ty1, stripe);
    }
    let white = rgb(244, 244, 240);
    p.row(10, 13, g.ty0, white);
    p.row(11, 12, g.ty0 + 1, white);
    let red = rgb(176, 36, 44);
    p.dots(&[(11, g.ty0 + 1), (12, g.ty0 + 1), (11, g.ty0 + 2), (12, g.ty0 + 2), (11, g.ty0 + 3), (12, g.ty0 + 4)], red);
    p.dots(&[(9, g.ty0 + 5), (10, g.ty0 + 6), (13, g.ty0 + 6), (14, g.ty0 + 5)], gold);
    // Neat grey hair at the sides, under a green teller's eyeshade.
    p.dots(&[(hx, hy + 1), (hx, hy + 2), (hx + 7, hy + 1), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3)], grey);
    p.row(hx + 1, hx + 6, hy - 1, rgb(70, 160, 96));
    p.row(hx - 1, hx + 8, hy, rgb(44, 112, 66));
    p.row(hx, hx + 7, hy + 1, rgb(70, 160, 96));
    // Little round spectacles and a grey moustache.
    p.dots(&[(hx + 1, hy + 4), (hx + 3, hy + 4), (hx + 4, hy + 4), (hx + 6, hy + 4)], gold);
    p.row(hx + 2, hx + 5, hy + 6, grey);
    p.outline();
    p
}

fn gwen(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let mustard = rgb(226, 168, 60);
    let skin = rgb(214, 160, 122);
    let h = body(&mut p, &g, step, &Outfit {
        skin,
        shade: rgb(180, 126, 92),
        top: mustard,
        sleeves: Sleeves::Short(3),
        legs: Legs::Skirt(rgb(74, 98, 142), 4, skin),
        shoes: rgb(110, 62, 40),
    });
    // A striped apron with a pocket, and a pencil in it.
    let cream = rgb(246, 238, 220);
    let stripe = rgb(196, 72, 58);
    p.rect(9, g.ty0 + 2, 6, g.leg_y0 + 3 - g.ty0, cream);
    p.dots(&[(9, g.ty0), (9, g.ty0 + 1), (14, g.ty0), (14, g.ty0 + 1)], cream);
    for x in [10, 13] {
        p.col(x, g.ty0 + 3, g.leg_y0 + 3, stripe);
    }
    p.row(9, 14, g.ty0 + 6, rgb(214, 200, 176));
    p.dots(&[(12, g.ty0 + 5), (12, g.ty0 + 4)], mustard);
    // A tomato, for squeezing.
    p.rect(h.r.0, h.r.1 + 1, 2, 2, stripe);
    p.set(h.r.0, h.r.1, rgb(84, 142, 62));
    // Silver hair up in a bun, with a red scarf round it.
    let silver = rgb(204, 206, 214);
    let dark = rgb(160, 162, 176);
    p.row(hx + 2, hx + 5, hy - 4, silver);
    p.row(hx + 2, hx + 5, hy - 3, silver);
    p.set(hx + 4, hy - 4, dark);
    p.row(hx + 1, hx + 6, hy - 2, stripe);
    p.row(hx + 1, hx + 6, hy - 1, silver);
    p.row(hx, hx + 7, hy, silver);
    p.row(hx, hx + 7, hy + 1, silver);
    p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3), (hx + 6, hy + 2)], silver);
    p.dots(&[(hx + 2, hy), (hx + 5, hy + 1), (hx + 3, hy - 1)], dark);
    // Round red glasses, and a knowing smile.
    p.dots(&[(hx + 1, hy + 4), (hx + 3, hy + 4), (hx + 4, hy + 4), (hx + 6, hy + 4)], rgb(168, 44, 60));
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6), (hx + 5, hy + 5)], rgb(170, 74, 66));
    p.outline();
    p
}

fn abe(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let plum = rgb(108, 36, 72);
    let light = rgb(152, 60, 104);
    let gold = rgb(236, 190, 74);
    let wood = rgb(120, 68, 34);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(146, 98, 66),
        shade: rgb(114, 74, 50),
        top: plum,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(52, 50, 62)),
        shoes: rgb(30, 26, 30),
    });
    // A plum tailcoat over a gold waistcoat, white collar and a big spotted bow tie.
    let white = rgb(246, 244, 238);
    p.rect(10, g.ty0, 4, 7, gold);
    p.row(10, 13, g.ty0, white);
    p.dots(&[(11, g.ty0 + 4), (11, g.ty0 + 6)], wood);
    p.dots(&[(9, g.ty0), (9, g.ty0 + 1), (14, g.ty0), (14, g.ty0 + 1), (9, g.ty0 + 2), (14, g.ty0 + 2)], light);
    let teal = rgb(40, 150, 146);
    p.dots(&[(10, g.ty0 + 1), (13, g.ty0 + 1), (10, g.ty0 + 2), (13, g.ty0 + 2), (11, g.ty0 + 1), (12, g.ty0 + 1)], teal);
    // His gavel.
    p.col(h.r.0 + 1, h.r.1 - 2, h.r.1 + 1, wood);
    p.rect(h.r.0 - 1, h.r.1 - 4, 5, 2, wood);
    p.dots(&[(h.r.0 - 1, h.r.1 - 4), (h.r.0 + 3, h.r.1 - 4)], gold);
    // A tall top hat with a teal band.
    let felt = rgb(46, 42, 56);
    p.rect(hx + 1, hy - 4, 6, 4, felt);
    p.col(hx + 2, hy - 4, hy - 2, rgb(82, 76, 98));
    p.row(hx + 1, hx + 6, hy - 1, teal);
    p.row(hx - 1, hx + 8, hy, felt);
    // White sideburns and a moustache that curls up at the ends.
    p.dots(&[(hx, hy + 1), (hx + 7, hy + 1), (hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3)], white);
    p.row(hx + 2, hx + 5, hy + 5, white);
    p.dots(&[(hx + 1, hy + 5), (hx + 6, hy + 5), (hx + 1, hy + 4), (hx + 6, hy + 4)], white);
    p.outline();
    p
}

fn walt(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Big);
    let (hx, hy) = (g.hx, g.hy);
    let hiviz = rgb(236, 122, 44);
    let band = rgb(238, 240, 196);
    let shirt = rgb(70, 104, 128);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(222, 170, 132),
        shade: rgb(188, 134, 100),
        top: shirt,
        sleeves: Sleeves::Long,
        legs: Legs::Pants(rgb(112, 88, 62)),
        shoes: rgb(74, 52, 34),
    });
    // An orange vest with bright bands, open down the middle, and a tool belt under it.
    p.rect(g.tx0 + 1, g.ty0, 4, g.ty1 - g.ty0, hiviz);
    p.rect(g.tx1 - 4, g.ty0, 4, g.ty1 - g.ty0, hiviz);
    for y in [g.ty0 + 2, g.ty0 + 5] {
        p.row(g.tx0 + 1, g.tx0 + 4, y, band);
        p.row(g.tx1 - 4, g.tx1 - 1, y, band);
    }
    p.row(g.tx0, g.tx1, g.ty1, rgb(96, 60, 32));
    p.dots(&[(11, g.ty1), (12, g.ty1)], rgb(244, 192, 44));
    // A roll of plans under his arm.
    p.rect(h.l.0 - 1, h.l.1 - 4, 2, 6, band);
    p.dots(&[(h.l.0 - 1, h.l.1 - 4), (h.l.0, h.l.1 - 4)], rgb(96, 150, 196));
    // A yellow hard hat with a lamp-bright ridge.
    let hat = rgb(244, 192, 44);
    p.row(hx + 1, hx + 6, hy - 2, hat);
    p.row(hx, hx + 7, hy - 1, hat);
    p.row(hx, hx + 7, hy, hat);
    p.row(hx - 1, hx + 8, hy + 1, rgb(206, 150, 26));
    p.col(hx + 3, hy - 2, hy, rgb(255, 232, 140));
    // Grey at the temples, a big grey moustache, and a pencil behind the ear.
    let grey = rgb(158, 156, 154);
    p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3)], grey);
    p.row(hx + 1, hx + 6, hy + 5, grey);
    p.dots(&[(hx + 1, hy + 6), (hx + 6, hy + 6)], grey);
    p.dots(&[(hx + 7, hy + 3), (hx + 8, hy + 2)], hat);
    p.outline();
    p
}

fn kit(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let green = rgb(74, 136, 92);
    let cream = rgb(244, 232, 206);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(236, 190, 152),
        shade: rgb(204, 150, 114),
        top: cream,
        sleeves: Sleeves::Short(4),
        legs: Legs::Pants(rgb(92, 118, 158)),
        shoes: rgb(86, 58, 38),
    });
    // A green apron with a paw print on the bib and muddy ones lower down.
    p.rect(9, g.ty0 + 2, 6, g.leg_y0 - g.ty0, green);
    p.dots(&[(9, g.ty0), (14, g.ty0), (9, g.ty0 + 1), (14, g.ty0 + 1)], green);
    p.dots(&[(11, g.ty0 + 3), (13, g.ty0 + 3), (12, g.ty0 + 4), (11, g.ty0 + 5), (12, g.ty0 + 5), (13, g.ty0 + 5)], cream);
    p.dots(&[(10, g.leg_y0), (13, g.leg_y0 + 1), (11, g.leg_y0 + 1)], rgb(112, 78, 50));
    // A carrot, held out of reach.
    p.dots(&[(h.r.0, h.r.1 + 1), (h.r.0, h.r.1 + 2), (h.r.0, h.r.1 + 3)], rgb(238, 126, 44));
    p.dots(&[(h.r.0, h.r.1 - 1), (h.r.0 + 1, h.r.1 - 1)], green);
    // Red hair going everywhere, with a bit of straw in it.
    let hair = rgb(196, 92, 46);
    let shine = rgb(228, 128, 70);
    p.row(hx + 1, hx + 6, hy - 2, hair);
    p.row(hx - 1, hx + 8, hy - 1, hair);
    p.row(hx - 1, hx + 8, hy, hair);
    p.dots(&[(hx + 2, hy - 3), (hx + 5, hy - 3), (hx - 1, hy + 1), (hx, hy + 1), (hx + 8, hy + 1), (hx + 7, hy + 1), (hx + 3, hy + 1), (hx - 1, hy + 2), (hx + 8, hy + 2), (hx - 1, hy + 3), (hx + 8, hy + 3)], hair);
    p.dots(&[(hx + 2, hy - 1), (hx + 5, hy - 2), (hx + 6, hy), (hx + 1, hy)], shine);
    p.dots(&[(hx + 7, hy - 3), (hx + 6, hy - 2)], cream);
    // Freckles, and a grin.
    p.dots(&[(hx + 1, hy + 5), (hx + 6, hy + 5)], rgb(204, 150, 114));
    p.row(hx + 3, hx + 5, hy + 6, rgb(112, 78, 50));
    p.outline();
    p
}

fn jojo(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let pink = rgb(238, 118, 150);
    let deep = rgb(198, 78, 114);
    let white = rgb(250, 250, 250);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(238, 194, 160),
        shade: rgb(206, 154, 122),
        top: pink,
        sleeves: Sleeves::Short(4),
        legs: Legs::Pants(pink),
        shoes: white,
    });
    // Pink scrubs with a V at the neck, a pocket with a pen in it, and a watch pinned on.
    p.dots(&[(11, g.ty0), (12, g.ty0), (13, g.ty0), (12, g.ty0 + 1)], rgb(238, 194, 160));
    p.dots(&[(10, g.ty0), (11, g.ty0 + 1), (13, g.ty0 + 1), (14, g.ty0), (12, g.ty0 + 2)], deep);
    p.row(13, 15, g.ty0 + 4, deep);
    p.dots(&[(14, g.ty0 + 3)], rgb(62, 92, 168));
    p.dots(&[(10, g.ty0 + 3)], rgb(240, 194, 74));
    p.row(g.tx0, g.tx1, g.ty1, deep);
    // A clipboard, with your name on it.
    p.rect(h.r.0 - 1, h.r.1 - 3, 4, 5, rgb(150, 100, 60));
    p.rect(h.r.0, h.r.1 - 2, 2, 3, white);
    // Platinum hair piled up on top, with a pink streak, and a little white cap with a heart on it.
    let hair = rgb(246, 222, 150);
    let dark = rgb(212, 176, 96);
    p.rect(hx - 1, hy - 1, 10, 3, hair);
    p.dots(&[(hx - 1, hy + 2), (hx - 1, hy + 3), (hx - 1, hy + 4), (hx, hy + 2), (hx + 8, hy + 2)], hair);
    p.dots(&[(hx - 1, hy + 5), (hx, hy + 1), (hx + 3, hy + 1)], dark);
    p.dots(&[(hx + 6, hy), (hx + 7, hy + 1), (hx + 7, hy + 2)], pink);
    p.rect(hx - 3, hy - 2, 3, 3, hair);
    p.dots(&[(hx - 3, hy), (hx - 2, hy + 1)], dark);
    p.rect(hx + 1, hy - 3, 6, 2, white);
    p.dots(&[(hx + 3, hy - 3), (hx + 4, hy - 2), (hx + 5, hy - 3)], rgb(216, 67, 63));
    // One eyebrow up, gold hoops, and lipstick.
    p.dots(&[(hx + 5, hy + 2), (hx + 6, hy + 2)], dark);
    p.dots(&[(hx, hy + 5), (hx, hy + 6)], rgb(240, 194, 74));
    p.row(hx + 4, hx + 6, hy + 6, rgb(206, 44, 72));
    p.outline();
    p
}

fn lou(step: Step) -> Pic {
    let mut p = Pic::new();
    let g = geo(Build::Adult);
    let (hx, hy) = (g.hx, g.hy);
    let teal = rgb(47, 132, 128);
    let dark = rgb(32, 98, 98);
    let orange = rgb(234, 122, 44);
    let h = body(&mut p, &g, step, &Outfit {
        skin: rgb(168, 112, 76),
        shade: rgb(134, 86, 58),
        top: teal,
        sleeves: Sleeves::Short(4),
        legs: Legs::Pants(teal),
        shoes: rgb(74, 52, 34),
    });
    // Teal coveralls zipped up the front, with a name patch and a tool belt.
    p.col(12, g.ty0, g.leg_y0 + 1, dark);
    p.rect(13, g.ty0 + 2, 3, 2, rgb(250, 246, 236));
    p.dots(&[(14, g.ty0 + 2)], orange);
    p.row(g.tx0, g.tx1, g.ty1, rgb(74, 52, 34));
    // A great big ring of keys.
    let gold = rgb(240, 194, 74);
    p.dots(&[(h.r.0, h.r.1 + 1), (h.r.0 + 1, h.r.1 + 1), (h.r.0 - 1, h.r.1 + 2), (h.r.0 + 2, h.r.1 + 2), (h.r.0, h.r.1 + 3), (h.r.0 + 1, h.r.1 + 3)], gold);
    p.dots(&[(h.r.0 - 1, h.r.1 + 4), (h.r.0 + 1, h.r.1 + 4), (h.r.0 + 1, h.r.1 + 5)], rgb(206, 212, 220));
    // Dark curls, held back with an orange bandana.
    let hair = rgb(58, 38, 34);
    let shine = rgb(94, 62, 50);
    p.row(hx + 1, hx + 6, hy - 3, hair);
    p.row(hx, hx + 7, hy - 2, hair);
    p.row(hx - 1, hx + 8, hy - 1, hair);
    p.row(hx, hx + 7, hy, orange);
    p.row(hx, hx + 7, hy + 1, rgb(200, 94, 28));
    p.dots(&[(hx + 8, hy), (hx + 9, hy - 1), (hx + 9, hy + 1)], orange);
    p.dots(&[(hx + 2, hy - 3), (hx + 5, hy - 2), (hx + 1, hy - 1), (hx + 7, hy - 1)], shine);
    p.dots(&[(hx - 1, hy + 1), (hx - 1, hy + 2), (hx - 1, hy + 3), (hx, hy + 2), (hx + 8, hy + 2), (hx + 8, hy + 3), (hx + 7, hy + 2)], hair);
    // A pencil behind one ear, and a grin.
    p.dots(&[(hx + 8, hy + 1)], gold);
    p.row(hx + 3, hx + 5, hy + 6, rgb(250, 246, 236));
    p.dots(&[(hx + 2, hy + 5), (hx + 6, hy + 5)], rgb(74, 52, 34));
    p.outline();
    p
}

/// How one of the casino town's people wears their hair or hat.
#[derive(Clone, Copy)]
enum Top {
    Short(Rgba),
    Long(Rgba),
    /// Piled up high.
    Updo(Rgba),
    Bald,
    /// A tall white chef's hat.
    Toque(Rgba),
    /// A slicked-back wave.
    Wave(Rgba),
}

/// How many kinds of people work in the casino town, and which is which.
pub const STAFF: usize = 9;
pub const DEALER: usize = 0;
pub const DEALER_TWO: usize = 1;
pub const WAITRESS: usize = 2;
pub const SECURITY: usize = 3;
pub const SINGER: usize = 4;
pub const CHEF: usize = 5;
/// The two in the floor show.
pub const DANCER: usize = 6;
pub const DANCER_TWO: usize = 7;
/// Runs the pawn shop, or an engine: whatever wants strong arms.
pub const BROKER: usize = 8;

/// One of the people who work in the casino town: 24x32 pixels.
pub fn staff(kind: usize, step: Step) -> Vec<[u8; 4]> {
    let pale = (rgb(244, 208, 178), rgb(214, 170, 140));
    let tan = (rgb(214, 160, 116), rgb(180, 126, 88));
    let brown = (rgb(150, 100, 70), rgb(118, 76, 52));
    let dark = (rgb(104, 68, 50), rgb(80, 50, 38));
    let (black, white, gold) = (rgb(38, 36, 44), rgb(246, 244, 238), rgb(240, 194, 78));
    let red = rgb(206, 48, 60);
    let long = Sleeves::Long;
    let ((skin, shade), build, top, sleeves, legs, shoes, hair) = match kind % STAFF {
        DEALER => (tan, Build::Adult, white, long, Legs::Pants(black), black, Top::Short(rgb(60, 40, 32))),
        DEALER_TWO => (dark, Build::Adult, white, long, Legs::Pants(black), black, Top::Updo(rgb(34, 28, 30))),
        WAITRESS => (pale, Build::Adult, black, Sleeves::Short(2), Legs::Skirt(black, 3, rgb(120, 92, 88)), red, Top::Updo(rgb(186, 84, 46))),
        SECURITY => (brown, Build::Big, black, long, Legs::Pants(black), rgb(24, 22, 26), Top::Bald),
        SINGER => (pale, Build::Adult, gold, long, Legs::Pants(white), white, Top::Wave(rgb(44, 34, 40))),
        CHEF => (brown, Build::Big, white, long, Legs::Pants(rgb(108, 112, 124)), black, Top::Toque(white)),
        DANCER => (dark, Build::Adult, red, Sleeves::Bare, Legs::Skirt(red, 5, dark.0), gold, Top::Long(rgb(36, 28, 30))),
        DANCER_TWO => (brown, Build::Adult, gold, Sleeves::Bare, Legs::Skirt(gold, 5, brown.0), gold, Top::Updo(rgb(54, 34, 28))),
        _ => (pale, Build::Big, black, Sleeves::Bare, Legs::Pants(rgb(62, 74, 104)), black, Top::Bald),
    };
    let mut p = Pic::new();
    let g = geo(build);
    let (hx, hy) = (g.hx, g.hy);
    let hands = body(&mut p, &g, step, &Outfit { skin, shade, top, sleeves, legs, shoes });
    let mouth = rgb(158, 70, 72);
    p.dots(&[(hx + 3, hy + 6), (hx + 4, hy + 6)], mouth);
    match hair {
        Top::Short(c) | Top::Wave(c) => {
            p.row(hx + 1, hx + 6, hy - 1, c);
            p.row(hx, hx + 7, hy, c);
            p.row(hx, hx + 7, hy + 1, c);
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2), (hx, hy + 3), (hx + 7, hy + 3)], c);
            if matches!(hair, Top::Wave(_)) {
                p.row(hx + 1, hx + 7, hy - 2, c);
                p.row(hx + 3, hx + 7, hy - 3, c);
                p.dots(&[(hx, hy + 4), (hx + 7, hy + 4)], c);
            }
        }
        Top::Long(c) => {
            p.row(hx + 1, hx + 6, hy - 1, c);
            p.row(hx - 1, hx + 8, hy, c);
            p.row(hx - 1, hx + 8, hy + 1, c);
            for y in hy + 2..hy + 9 {
                p.dots(&[(hx - 1, y), (hx + 8, y)], c);
            }
            p.dots(&[(hx, hy + 2), (hx + 7, hy + 2)], c);
        }
        Top::Updo(c) => {
            p.rect(hx + 2, hy - 4, 4, 2, c);
            p.row(hx + 1, hx + 6, hy - 2, c);
            p.row(hx, hx + 7, hy - 1, c);
            p.row(hx, hx + 7, hy, c);
            p.dots(&[(hx, hy + 1), (hx + 1, hy + 1), (hx + 7, hy + 1), (hx, hy + 2), (hx + 7, hy + 2)], c);
        }
        Top::Bald => p.dots(&[(hx + 2, hy + 1), (hx + 3, hy + 1)], rgb(255, 232, 210)),
        Top::Toque(c) => {
            p.row(hx + 1, hx + 6, hy - 1, c);
            p.row(hx, hx + 7, hy, c);
            p.row(hx, hx + 7, hy + 1, c);
            p.rect(hx - 1, hy - 4, 10, 3, c);
        }
    }
    // What gives each of them away.
    match kind % STAFF {
        DEALER | DEALER_TWO => {
            // A red waistcoat and a bow tie.
            p.rect(g.tx0, g.ty0 + 1, 3, 7, red);
            p.rect(g.tx1 - 2, g.ty0 + 1, 3, 7, red);
            p.rect(g.tx0 + 3, g.ty0 + 5, 4, 3, red);
            p.dots(&[(10, g.ty0), (11, g.ty0 + 1), (12, g.ty0 + 1), (13, g.ty0)], black);
        }
        WAITRESS => {
            p.rect(10, g.ty0 + 3, 4, 5, white);
            let (x, y) = hands.r;
            p.rect(x - 2, y - 2, 6, 1, rgb(196, 200, 206));
            p.rect(x - 1, y - 4, 1, 2, gold);
            p.rect(x + 1, y - 4, 1, 2, red);
        }
        SECURITY => {
            p.row(hx + 1, hx + 6, hy + 4, black);
            p.dots(&[(hx + 2, hy + 5), (hx + 5, hy + 5)], black);
            p.rect(11, g.ty0, 2, 3, white);
            p.rect(11, g.ty0 + 1, 1, 5, red);
            p.set(hx + 8, hy + 5, white);
        }
        SINGER => {
            p.dots(&[(8, 15), (10, 17), (9, 19), (14, 15), (13, 18), (15, 19), (11, 16), (12, 14)], white);
            p.rect(11, g.ty0, 2, 2, rgb(255, 120, 160));
            let (x, y) = hands.r;
            p.rect(x, y - 2, 1, 3, black);
            p.set(x, y - 3, rgb(210, 214, 220));
        }
        CHEF => p.dots(&[(10, 15), (13, 15), (10, 17), (13, 17), (10, 19), (13, 19)], rgb(150, 152, 160)),
        DANCER | DANCER_TWO => {
            let glint = if kind % STAFF == DANCER { rgb(255, 140, 140) } else { rgb(255, 240, 180) };
            p.dots(&[(8, 15), (11, 17), (14, 16), (9, 19), (13, 20), (10, 22), (15, 23), (12, 24), (8, 24)], glint);
            p.rect(9, g.ty0, 6, 1, skin);
        }
        _ => {
            p.rect(hx + 1, hy + 6, 6, 3, rgb(140, 84, 44));
            p.row(hx + 3, hx + 4, hy + 6, mouth);
            p.dots(&[(g.al, 15), (g.al + 1, 17), (g.ar, 16)], rgb(70, 110, 150));
        }
    }
    p.outline();
    p.px
}

/// A resident's sprite, by index into [`RESIDENTS`].
pub(crate) fn sprite(idx: usize, step: Step) -> Pic {
    match RESIDENTS[idx].name {
        "Rhonda" => rhonda(step),
        "Timmy" => timmy(step),
        "Bratty Sally" => sally(step),
        "Buck" => buck(step),
        "Money Bags Mel" => mel(step),
        "Pretentious Pete" => pete(step),
        "Dave" => dave(step),
        "Larry" => larry(step),
        "Alex" => alex(step),
        "Ashley" => ashley(step),
        "Pastor Pete" => pastor(step),
        "Robert" => robert(step),
        "Lovely Linda" => linda(step),
        "Banker Bill" => bill(step),
        "Grocer Gwen" => gwen(step),
        "Auctioneer Abe" => abe(step),
        "Foreman Walt" => walt(step),
        "Locker Lou" => lou(step),
        "Critter Kit" => kit(step),
        "Nurse Jojo" => jojo(step),
        _ => harry(step),
    }
}

/// Writes a sprite in the pixel-art grammar avatars use (`WxH|#palette|rows`), run-length
/// encoded. A run's count is followed by a space when the next symbol is a digit, so the two
/// can't run together.
pub(crate) fn encode(p: &Pic) -> Result<String, String> {
    let mut palette: Vec<Rgba> = Vec::new();
    let mut sym = Vec::with_capacity(p.px.len());
    for &c in &p.px {
        if c[3] == 0 {
            sym.push('.');
            continue;
        }
        let i = match palette.iter().position(|&q| q == [c[0], c[1], c[2], 255]) {
            Some(i) => i,
            None => {
                palette.push([c[0], c[1], c[2], 255]);
                palette.len() - 1
            }
        };
        if palette.len() > crate::pixel_art::MAX_PALETTE_COLORS {
            return Err(format!("{} colors; at most {}", palette.len(), crate::pixel_art::MAX_PALETTE_COLORS));
        }
        sym.push(char::from_digit(i as u32 + 1, 16).unwrap());
    }
    let mut rows: Vec<String> = Vec::new();
    for y in 0..H as usize {
        let mut cells: Vec<char> = sym[y * W as usize..(y + 1) * W as usize].to_vec();
        while cells.last() == Some(&'.') {
            cells.pop();
        }
        let mut out = String::new();
        let mut i = 0;
        while i < cells.len() {
            let c = cells[i];
            let mut n = 1;
            while i + n < cells.len() && cells[i + n] == c {
                n += 1;
            }
            if n >= 3 {
                out.push(c);
                out.push('*');
                out.push_str(&n.to_string());
                if cells.get(i + n).is_some_and(|d| d.is_ascii_digit()) {
                    out.push(' ');
                }
            } else {
                for _ in 0..n {
                    out.push(c);
                }
            }
            i += n;
        }
        rows.push(out);
    }
    while rows.last().is_some_and(|r| r.is_empty()) {
        rows.pop();
    }
    let pal: Vec<String> = palette.iter().map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).collect();
    Ok(format!("{}x{}|{}|{}", W, H, pal.join(","), rows.join("/")))
}

/// A resident's avatar: the standing sprite, and the two walking frames.
pub fn avatar(idx: usize) -> (String, Vec<String>) {
    let enc = |s| encode(&sprite(idx, s)).unwrap_or_else(|e| panic!("{}'s sprite: {}", RESIDENTS[idx].name, e));
    (enc(Step::Stand), vec![enc(Step::Left), enc(Step::Right)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::{parse_pixel_art, validate_avatar_art, MAX_AVATAR_ART_DIM};

    #[test]
    fn every_avatar_is_valid_and_round_trips() {
        for (i, r) in RESIDENTS.iter().enumerate() {
            let (base, frames) = avatar(i);
            validate_avatar_art(&base, &frames, 0).unwrap_or_else(|e| panic!("{}: {}", r.name, e));
            for (step, expr) in [(Step::Stand, &base), (Step::Left, &frames[0]), (Step::Right, &frames[1])] {
                let art = parse_pixel_art(expr, MAX_AVATAR_ART_DIM).unwrap();
                let want = sprite(i, step);
                for (k, (a, b)) in art.pixels.iter().zip(want.px.iter()).enumerate() {
                    let same = if b[3] == 0 { a[3] == 0 } else { a[..3] == b[..3] && a[3] == 255 };
                    assert!(same, "{} {:?}: pixel {} decodes as {:?}, drawn {:?}", r.name, step, k, a, b);
                }
            }
        }
    }

    #[test]
    fn children_are_drawn_shorter_with_their_feet_on_the_same_row() {
        let span = |i: usize| {
            let p = sprite(i, Step::Stand);
            let rows: Vec<i32> = (0..H).filter(|&y| (0..W).any(|x| p.px[(y * W + x) as usize][3] > 0)).collect();
            (rows[0], *rows.last().unwrap())
        };
        let idx = |n: &str| RESIDENTS.iter().position(|r| r.name == n).unwrap();
        let (adult_top, adult_feet) = span(idx("Dave"));
        for kid in ["Timmy", "Bratty Sally", "Buck"] {
            let (top, feet) = span(idx(kid));
            assert_eq!(feet, adult_feet, "{}'s feet", kid);
            assert!(top >= adult_top + 3, "{} is as tall as a grown-up", kid);
        }
    }

    /// Writes every resident's three frames side by side, 8x, to `$WB_ART_DIR/residents.ppm`.
    #[test]
    fn everyone_on_the_staff_is_somebody_different() {
        let all: Vec<_> = (0..STAFF).map(|k| staff(k, Step::Stand)).collect();
        for (k, p) in all.iter().enumerate() {
            assert_eq!(p.len(), (W * H) as usize);
            assert!(p.iter().filter(|c| c[3] > 0).count() > 200, "staff {k}");
            assert!(all[..k].iter().all(|q| q != p), "staff {k} has a double");
            assert_ne!(*p, staff(k, Step::Left), "staff {k} can walk");
            if let Ok(dir) = std::env::var("ART_OUT") {
                std::fs::write(format!("{dir}/staff-{k:02}.rgba"), p.concat()).unwrap();
            }
        }
    }

    #[test]
    #[ignore]
    fn preview_resident_art() {
        let dir = std::env::var("WB_ART_DIR").unwrap_or_else(|_| ".".into());
        let s = 8usize;
        let (cw, ch) = (W as usize * s, H as usize * s);
        let cols = 3 * 7;
        let rows = RESIDENTS.len().div_ceil(7);
        let (iw, ih) = (cols * (cw + 8), rows * (ch + 8));
        let mut img = vec![[118u8, 160, 92]; iw * ih];
        for i in 0..RESIDENTS.len() {
            for (f, step) in [Step::Stand, Step::Left, Step::Right].into_iter().enumerate() {
                let p = sprite(i, step);
                let (ox, oy) = (((i % 7) * 3 + f) * (cw + 8), (i / 7) * (ch + 8));
                for y in 0..ch {
                    for x in 0..cw {
                        let c = p.px[(y / s) * W as usize + x / s];
                        if c[3] > 0 {
                            img[(oy + y) * iw + ox + x] = [c[0], c[1], c[2]];
                        }
                    }
                }
            }
        }
        let mut out = format!("P6\n{} {}\n255\n", iw, ih).into_bytes();
        for c in img {
            out.extend_from_slice(&c);
        }
        std::fs::write(format!("{}/residents.ppm", dir), out).unwrap();
    }
}
