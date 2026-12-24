//! Pixel art for the townsfolk ([`super::residents`]): 24x32 sprites drawn at the villagers'
//! size and in their chunky, dark-outlined style, each with two walking frames. The game draws
//! every avatar at the same height, so the children are drawn shorter on the same canvas, feet
//! on the same row as the grown-ups'.

use super::residents::RESIDENTS;

type Rgba = [u8; 4];

const W: i32 = 24;
const H: i32 = 32;
const CLEAR: Rgba = [0, 0, 0, 0];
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
    fn new() -> Self {
        Self { px: vec![CLEAR; (W * H) as usize] }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.px[(y * W + x) as usize] = c;
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    fn row(&mut self, x0: i32, x1: i32, y: i32, c: Rgba) {
        self.rect(x0, y, x1 - x0 + 1, 1, c);
    }

    fn col(&mut self, x: i32, y0: i32, y1: i32, c: Rgba) {
        self.rect(x, y0, 1, y1 - y0 + 1, c);
    }

    fn dots(&mut self, pts: &[(i32, i32)], c: Rgba) {
        for &(x, y) in pts {
            self.set(x, y, c);
        }
    }

    /// The villagers' dark outline round every solid pixel.
    fn outline(&mut self) {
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
enum Build {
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
struct Geo {
    hx: i32,
    hy: i32,
    tx0: i32,
    tx1: i32,
    ty0: i32,
    ty1: i32,
    al: i32,
    ar: i32,
    arm_top: i32,
    arm_len: i32,
    leg_y0: i32,
    ll: i32,
    rl: i32,
    leg_w: i32,
    shoe_y: i32,
}

fn geo(b: Build) -> Geo {
    match b {
        Build::Adult => Geo { hx: 8, hy: 5, tx0: 7, tx1: 16, ty0: 13, ty1: 20, al: 5, ar: 17, arm_top: 13, arm_len: 6, leg_y0: 21, ll: 8, rl: 13, leg_w: 3, shoe_y: 28 },
        Build::Big => Geo { hx: 8, hy: 5, tx0: 6, tx1: 17, ty0: 13, ty1: 20, al: 4, ar: 18, arm_top: 13, arm_len: 6, leg_y0: 21, ll: 8, rl: 13, leg_w: 3, shoe_y: 28 },
        Build::Teen => Geo { hx: 8, hy: 9, tx0: 8, tx1: 15, ty0: 17, ty1: 22, al: 6, ar: 16, arm_top: 17, arm_len: 4, leg_y0: 23, ll: 9, rl: 13, leg_w: 2, shoe_y: 28 },
        Build::Kid => Geo { hx: 8, hy: 11, tx0: 8, tx1: 15, ty0: 19, ty1: 23, al: 6, ar: 16, arm_top: 19, arm_len: 3, leg_y0: 24, ll: 9, rl: 13, leg_w: 2, shoe_y: 28 },
    }
}

#[derive(Clone, Copy)]
enum Sleeves {
    Long,
    /// This many rows of sleeve, then bare arm.
    Short(i32),
    Bare,
}

#[derive(Clone, Copy)]
enum Legs {
    Pants(Rgba),
    /// Shorts, then bare legs.
    Shorts(Rgba),
    /// A skirt of this many rows over the legs, then legs (bare or tights).
    Skirt(Rgba, i32, Rgba),
}

struct Outfit {
    skin: Rgba,
    shade: Rgba,
    top: Rgba,
    sleeves: Sleeves,
    legs: Legs,
    shoes: Rgba,
}

/// Where the hands ended up (top-left of each 2x2 hand), after the arms' swing.
struct Hands {
    l: (i32, i32),
    r: (i32, i32),
}

fn body(p: &mut Pic, g: &Geo, step: Step, o: &Outfit) -> Hands {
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

fn rgb(r: u8, g: u8, b: u8) -> Rgba {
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
    #[ignore]
    fn preview_resident_art() {
        let dir = std::env::var("WB_ART_DIR").unwrap_or_else(|_| ".".into());
        let s = 8usize;
        let (cw, ch) = (W as usize * s, H as usize * s);
        let cols = 3 * 7;
        let rows = 2;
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
