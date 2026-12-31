//! The pets ([`super::pets`]), drawn small: rows of letters, a colour to a letter ('.' is clear), all
//! facing right. Each has four pictures: standing, two steps, and what it does when it's kept waiting.

use super::{make_interior_shell_48, Canvas};
use crate::pixel_art::PixelArt;

type Rgba = [u8; 4];
type Rows = &'static [&'static str];

const fn c(r: u8, g: u8, b: u8) -> Rgba {
    [r, g, b, 255]
}

/// Letters that mean the same in every picture: the outline, an eye and its shine, a nose.
const SHARED: [(char, Rgba); 4] = [('O', c(38, 24, 18)), ('E', c(18, 14, 16)), ('W', c(250, 246, 236)), ('N', c(30, 22, 24))];

pub(super) struct Look {
    colours: &'static [(char, Rgba)],
    /// What's above its legs, and its legs: standing, and a step with each.
    body: Rows,
    legs: [Rows; 3],
    waiting: Rows,
}

pub(super) const SLUG: Look = Look {
    colours: &[('Y', c(246, 212, 62)), ('y', c(204, 164, 34)), ('S', c(112, 88, 22)), ('R', c(206, 62, 52)), ('r', c(152, 40, 38)), ('G', c(120, 126, 138))],
    body: &[
        "..............E..E",
        "..............Y..Y",
        ".....OOOOOO...OYOY",
        "...OOYYYYYYOOOYYYO",
        ".OOYYSYYYSYYYYYYYO",
        "OyyyyyyyyySyyyyyO.",
        "ROOOOOOOOOOOOOOOR.",
        ".RRRRRRRRRRRRRRR..",
        ".rrrrrrrrrrrrrrr..",
    ],
    legs: [&["..OGO......OGO....", "...O........O....."], &["..OWO......OWO....", "...O........O....."], &["..OGO......OWO....", "...O........O....."]],
    waiting: &[
        "..................",
        "..................",
        ".....OOOOOO....E.E",
        "...OOYYYYYYOOOOYOY",
        ".OOYYSYYYSYYYYYYYO",
        "OyyyyyyyyySyyyyyO.",
        "ROOOOOOOOOOOOOOOR.",
        ".RRRRRRRRRRRRRRR..",
        ".rrrrrrrrrrrrrrr..",
        "..OGO......OGO....",
        "...O........O.....",
    ],
};

pub(super) const HEN: Look = Look {
    colours: &[('B', c(186, 96, 48)), ('b', c(142, 66, 34)), ('L', c(222, 146, 84)), ('R', c(214, 48, 44)), ('Y', c(244, 178, 52))],
    body: &[
        "........R.R..",
        "........RRRR.",
        "........OBBO.",
        "OO.....OBBEBO",
        "ObO....OBBBYY",
        "ObbO...OBBRO.",
        "ObBOOOOBBBRO.",
        "OBBBBBBBBBO..",
        ".OBbbbbBBLO..",
        ".OBBbbBBLLO..",
        "..OBBBBLLO...",
        "...OOOOOO....",
    ],
    legs: [&["....Y..Y.....", "....YY.YY...."], &["...Y....Y....", "...YY...YY..."], &["....YY.......", "....YYY......"]],
    waiting: &[
        ".............",
        "........R.R..",
        "........RRRR.",
        "........OBBO.",
        "OO.....OBBEBO",
        "ObO....OBBBYY",
        "ObbOOOOOBBRO.",
        "OBBBBBBBBBRO.",
        "OBBbbbbBBBO..",
        "OBBBbbbBBLO..",
        ".OBBBBBBLLO..",
        ".OBBBBBLLLO..",
        "..OLLLLLLO...",
        "...OOOOOO....",
    ],
};

pub(super) const RABBIT: Look = Look {
    colours: &[('C', c(240, 226, 202)), ('d', c(208, 186, 154)), ('B', c(164, 116, 78)), ('b', c(124, 84, 56)), ('P', c(232, 150, 146))],
    body: &[
        ".......OOOO..",
        "......OCCCCO.",
        ".....OBBCCCCO",
        ".....OBbCCECO",
        ".....OBbCCCCP",
        ".OOOOOBbCCCO.",
        "OCCCCCOOCCO..",
        "OCCCCCCCCCO..",
        "WWCCCCCCCdO..",
        "WWCCCCCCCdO..",
        ".OdCCCCCddO..",
    ],
    legs: [&[".OCCO..OCO...", ".OOOO..OOO..."], &["OCCO....OCO..", "OOO......OO.."], &["..OCCOOCO....", "...OOOOO....."]],
    waiting: &[
        ".............",
        ".......OOOO..",
        "......OCCCCO.",
        ".....OBBCCCCO",
        ".....OBbCCECO",
        ".....OBbCCCCP",
        "...OOOBbCCCO.",
        "..OCCCOOCCO..",
        ".OCCCCCCCCO..",
        "WWCCCCCCCdO..",
        "WWCCCCCCddO..",
        ".OdCCCCOCCO..",
        "..OOOOOOOO...",
    ],
};

pub(super) const CAT: Look = Look {
    colours: &[('t', c(236, 148, 60)), ('T', c(188, 98, 34)), ('L', c(252, 226, 184)), ('P', c(230, 134, 128)), ('G', c(98, 168, 82))],
    body: &[
        ".OO........O...O",
        "OTTO......OtOOtO",
        "OttO......OtTTtO",
        "OTTO......OGttGO",
        ".OttO.....OtLPLO",
        ".OTTO.....OtLLLO",
        "..OttOOOOOOttOO.",
        "..OttTttTttttO..",
        "..OttTttTtttLO..",
        "..OtttttttLLLO..",
    ],
    legs: [&["..OtO.OO.OtO....", "..OtO....OtO....", "..OLO....OLO....", "...O......O....."], &["..OtO.....OtO...", ".OtO.......OtO..", ".OLO.......OLO..", "..O.........O..."], &["..OtO....OtO....", "...OtO..OtO.....", "...OLO..OLO.....", "....O....O......"]],
    waiting: &[
        "................",
        "......O...O.....",
        ".....OtOOtO.....",
        ".....OtTTtO.....",
        ".....OGttGO.....",
        ".....OtLPLO.....",
        ".....OtLLLO.....",
        "......OttO......",
        ".....OttLLO.....",
        "OO..OTttLLO.....",
        "OtO.OttTLLO.....",
        "OTO.OTttLLO.....",
        ".OtOOttttLO.....",
        "..OtTOLOOLO.....",
        "...OOOOOOO......",
    ],
};

pub(super) const DOG: Look = Look {
    colours: &[('B', c(206, 142, 78)), ('b', c(158, 98, 50)), ('R', c(212, 60, 50)), ('Y', c(246, 200, 72)), ('P', c(240, 132, 138))],
    body: &[
        "...........OOOO....",
        "..........ObBBBOO..",
        ".........ObbBEBBOO.",
        "OO.......ObbBBBWWNO",
        "OBO......ObbBWWWWO.",
        ".OBO.....OObBWWPO..",
        ".OBBOOOOOOOBRROO...",
        "..OBBBBBBBBBRYO....",
        "..OBBbbBBBBBWWO....",
        "..OBBBbBBBBWWWO....",
        "..OBBBBBBBBWWO.....",
        "..OBWWWWWWWWO......",
    ],
    legs: [&["..OBO.....OWO......", "..OBO.....OWO......", "..OWO.....OWO......", "...O.......O......."], &["..OBO.....OWO......", ".OBO.......OWO.....", ".OWO.......OWO.....", "..O.........O......"], &["..OBO.....OWO......", "...OBO...OWO.......", "...OWO...OWO.......", "....O.....O........"]],
    waiting: &[
        "...................",
        "........OOOO.......",
        ".......ObBBBOO.....",
        "......ObbBEBBOO....",
        "......ObbBBBWWNO...",
        "......ObbBWWWWO....",
        "......OObBWWPO.....",
        ".......OBRROPO.....",
        "......OBBRYO.......",
        ".....OBBWWWO.......",
        "OO..OBBBWWWO.......",
        "OBOOBBBBWWWO.......",
        ".OBOBBBBBWWO.......",
        "..OOBBBOOWWO.......",
        "...OWWWWOWWWO......",
        "....OOOOOOOO.......",
    ],
};

pub(super) const GOAT: Look = Look {
    colours: &[('G', c(150, 144, 142)), ('g', c(108, 102, 104)), ('H', c(214, 192, 148)), ('K', c(48, 42, 46)), ('P', c(222, 166, 158)), ('V', c(120, 172, 74))],
    body: &[
        "..........HO.HO....",
        ".........OHOOHO....",
        ".........OHGGHO....",
        ".......OOOGGGGGO...",
        ".......OPPGGEGGGO..",
        "........OOGGGWWWNO.",
        "OO........OGGWWWO..",
        "OGO.......OGGOOO...",
        ".OGOOOOOOOGGGWO....",
        ".OGGGGGGGGGGGWO....",
        ".OGggGGGWWGGGGO....",
        ".OGgGGGWWWGGGO.....",
        ".OGGGGGGWGGGGO.....",
        ".OGWWWWWWWWGGO.....",
    ],
    legs: [&[".OGO......OGO......", ".OGO......OGO......", ".OKO......OKO......", "..O........O......."], &[".OGO......OGO......", "OGO........OGO.....", "OKO........OKO.....", ".O..........O......"], &[".OGO......OGO......", "..OGO....OGO.......", "..OKO....OKO.......", "...O......O........"]],
    waiting: &[
        "...................",
        "...................",
        "...................",
        "..........HO.HO....",
        ".........OHOOHO....",
        ".........OHGGHO....",
        ".......OOOGGGGGO...",
        ".......OPPGGEGGGO..",
        "........OOGGGWWWNO.",
        "OO........OGGWWOVV.",
        "OGO.......OGGOOO.V.",
        ".OGOOOOOOOGGGWO....",
        ".OGGGGGGGGGGGWO....",
        ".OGggGGGWWGGGGO....",
        ".OGgGGGWWWGGGO.....",
        ".OGGGGGGWGGGGO.....",
        "..OWWWWWWWGGO......",
        "...OOKKOOOOKKO.....",
    ],
};

pub(super) const RACCOON: Look = Look {
    colours: &[('G', c(150, 146, 142)), ('g', c(112, 106, 104)), ('M', c(44, 38, 42)), ('L', c(228, 222, 212))],
    body: &[
        "..........OO..OO.",
        ".........OGGOOGGO",
        ".........OGGGGGGO",
        "OO.......OLLGGLLO",
        "OMO......OMWMMWMO",
        "OGGO.....OMMLLMMO",
        ".OMMO....OLLNNLLO",
        ".OGGOOOOOOOLLLLO.",
        "..OMMGGGGGGOOOO..",
        "..OGGgGGgGGGGO...",
        "..OGgGGgGGGGGO...",
        "..OGGGGGGGGGLO...",
        "..OgLLLLLLLLO....",
    ],
    legs: [&["..OgO.....OgO....", "..OMO.....OMO....", "...O.......O....."], &[".OgO.......OgO...", ".OMO.......OMO...", "..O.........O...."], &["...OgO...OgO.....", "...OMO...OMO.....", "....O.....O......"]],
    waiting: &[
        ".................",
        "....OO..OO.......",
        "...OGGOOGGO......",
        "...OGGGGGGO......",
        "...OLLGGLLO......",
        "...OMWMMWMO......",
        "...OMMLLMMO......",
        "...OLLNNLLO......",
        "....OLLLLO.......",
        "...OGGLLGGO......",
        "..OGMOLLOMGO.OO..",
        "..OGOMMMMOGOOMO..",
        "..OGGLLLLGGOGGO..",
        "..OGGLLLLGGMMO...",
        "...OMMOOMMOOO....",
        "....OO..OO.......",
    ],
};

pub(super) const FOX: Look = Look {
    colours: &[('R', c(222, 106, 44)), ('r', c(176, 74, 30)), ('K', c(46, 32, 34))],
    body: &[
        "............O...O...",
        "...........OKO.OKO..",
        "...........ORROORRO.",
        ".OOO.......ORRRRRRO.",
        "OWWROO.....ORERRERO.",
        "OWWRRRO....OWRRRRWO.",
        ".OWRRRRO....OWWNWO..",
        "..OORRRROOOOOWWWO...",
        "....OrRRRRRRRROO....",
        "....ORRRRRRRRWWO....",
        "....ORrRRRRRRWWO....",
        "....ORRrRRRRWWO.....",
        "....OrWWWWWWWO......",
    ],
    legs: [&["....ORO....ORO......", "....ORO....ORO......", "....OKO....OKO......", ".....O......O......."], &["....ORO....ORO......", "...ORO......ORO.....", "...OKO......OKO.....", "....O........O......"], &["....ORO....ORO......", ".....ORO..ORO.......", ".....OKO..OKO.......", "......O....O........"]],
    waiting: &[
        "....................",
        "......O...O.........",
        ".....OKO.OKO........",
        ".....ORROORRO.......",
        ".....ORRRRRRO.......",
        ".....ORERRERO.......",
        ".....OWRRRRWO.......",
        "......OWWNWO........",
        ".....ORRWWWO........",
        "....ORRRWWWO........",
        "OOO.ORRRWWWO........",
        "OWROORRRRWWO........",
        "OWWRORRRRRWO........",
        ".OWWRRRRRORO........",
        "..OOWROKKOKKO.......",
        "....OOOOOOOO........",
    ],
};

pub(super) const OWL: Look = Look {
    colours: &[('T', c(204, 150, 84)), ('t', c(150, 102, 56)), ('d', c(214, 190, 148)), ('Y', c(240, 184, 74)), ('P', c(228, 190, 160))],
    body: &[],
    legs: [
        &[
            "....OOOOO....",
            "...OTtTtTO...",
            "..OTWWOWWTO..",
            "..OWWWWWWWO..",
            "..OWEEWEEWO..",
            "..OWEEYEEWO..",
            "..OTWWYWWTO..",
            ".OTTOWWWOTTO.",
            ".OtTWWdWWTtO.",
            ".OTtWdWdWtTO.",
            ".OtTWWdWWTtO.",
            ".OTtWWWWWtTO.",
            "..OtTWWWTtO..",
            "...OOYOYOO...",
            "....YY.YY....",
        ],
        &[
            "OO...............OO",
            "OTOO...OOOOO...OOTO",
            "OtTTO.OTtTtTO.OTTtO",
            "OdtTTOTWWOWWTOTTtdO",
            ".OdtTTWEEWEEWTTtdO.",
            ".OWdtTWEEYEEWTtdWO.",
            "..OWdTTWWYWWTTdWO..",
            "...OOTTWWWWWTTOO...",
            "......OWWdWWO......",
            "......OWdWdWO......",
            ".......OWWWO.......",
            "........YOY........",
        ],
        &[
            "...................",
            ".......OOOOO.......",
            "......OTtTtTO......",
            ".....OTWWOWWTO.....",
            "...OOTWEEWEEWTOO...",
            "..OTTTWEEYEEWTTTO..",
            ".OTtTTTWWYWWTTTtTO.",
            "OTtdTTTWWWWWTTTdtTO",
            "OtdWOOOWWdWWOOOWdtO",
            "OdWO..OWdWdWO..OWdO",
            "OWO....OWWWO....OWO",
            ".O......YOY......O.",
        ],
    ],
    waiting: &[
        "....OOOOO....",
        "...OTtTtTO...",
        "..OTWWOWWTO..",
        "..OWWWWWWWO..",
        "..OWWWWWWWO..",
        "..OWOOYOOWO..",
        "..OTWWYWWTO..",
        ".OTTOWWWOTTO.",
        ".OtTWWdWWTtO.",
        ".OTtWdWdWtTO.",
        ".OtTWWdWWTtO.",
        ".OTtWWWWWtTO.",
        "..OtTWWWTtO..",
        "...OOYOYOO...",
        "....YY.YY....",
    ],
};

pub(super) const BEAR: Look = Look {
    colours: &[('B', c(112, 78, 60)), ('b', c(78, 54, 46)), ('h', c(140, 102, 78)), ('L', c(192, 146, 102))],
    body: &[
        "..........OO...OO..",
        ".........OhBO.OBhO.",
        ".........OBBOOOBBO.",
        "........OBBBBBBBBBO",
        "........OBBEBBBEBBO",
        "........OBBBLLLBBBO",
        "...OOOOOOBBLNNNLBO.",
        ".OOBhhhBBOBLLNLLBO.",
        "OBBhhBBBBBOBLLLOO..",
        "OBBBBBBBBBBOOOO....",
        "OBBBBBBBBBBBBO.....",
        "ObBBBBBBBBBBBO.....",
        "ObBBBBBBBBBBBO.....",
        ".ObbbbbbbbbbO......",
    ],
    legs: [&[".OBBO....OBBO......", ".OBBO....OBBO......", ".OLLO....OLLO......", "..OO......OO......."], &[".OBBO....OBBO......", "OBBO......OBBO.....", "OLLO......OLLO.....", ".OO........OO......"], &[".OBBO....OBBO......", "..OBBO..OBBO.......", "..OLLO..OLLO.......", "...OO....OO........"]],
    waiting: &[
        "...................",
        "...OO...OO.........",
        "..OhBO.OBhO........",
        "..OBBOOOBBO........",
        ".OBBBBBBBBBO.......",
        ".OBBEBBBEBBO.......",
        ".OBBBLLLBBBO.......",
        "..OBLNNNLBO........",
        "..OBLLNLLBO........",
        "..OBBLLLBBO........",
        ".OBBhhhhhBBO.......",
        "OBBhhhhhhhBBO......",
        "OBOBhhhhhBOBO......",
        ".OOBBhhhBBOO.......",
        ".OLLOBBBOLLO.......",
        ".OLLLOOOLLLO.......",
        "..OOO...OOO........",
    ],
};

pub(super) const JACKALOPE: Look = Look {
    colours: &[('B', c(180, 142, 98)), ('b', c(136, 102, 68)), ('L', c(236, 216, 180)), ('P', c(232, 160, 146)), ('H', c(226, 200, 142)), ('h', c(170, 138, 84))],
    body: &[
        ".....H..H....H..H",
        "......H.H....H.H.",
        "......HhH....HhH.",
        "...OO..Hh....hH..",
        "..OBPOO.HhOOhH...",
        "...ObPPOOBBBBO...",
        "....OObPBBBBBBO..",
        "......OBBBBEBBBO.",
        "......OBBBBBBBPO.",
        ".OO...OBBBBLLLO..",
        "OWWOOOOBBBBLOO...",
        "OWWBBBBBBBLLO....",
        ".OBBbBBBBBLLO....",
        ".OBbBBBBBBLLO....",
        "..ObBBBBBLLO.....",
    ],
    legs: [&["..OBBO..OBO......", "..OLLLO.OLLO.....", "...OOO...OO......"], &[".OBBO....OBO.....", "OLLO......OLO....", ".OO........O....."], &["...OBBOOBO.......", "...OLLOOLO.......", "....OO..O........"]],
    waiting: &[
        ".....H..H....H..H",
        "......H.H....H.H.",
        "......HhH....HhH.",
        "...OO..Hh....hH..",
        "..OBPOO.HhOOhH...",
        "...ObPPOOBBBBO...",
        "....OObPBBBBBBO..",
        "......OBBBBEBBBO.",
        "......OBBBBBBBPO.",
        "......OBBBBLLLO..",
        ".....OBBBBLLOO...",
        "....OBBBBBLLO....",
        "...OBBbBBBLLO....",
        "OOOBBbBBBOBLO....",
        "WWOBBbBBBOBLO....",
        "WWOBBBBBBOBLO....",
        ".OOLLLLLOOLLO....",
        "...OOOOO..OO.....",
    ],
};

pub(super) const DRAGON: Look = Look {
    colours: &[('G', c(74, 164, 104)), ('g', c(44, 118, 78)), ('Y', c(246, 214, 118)), ('V', c(214, 92, 62)), ('v', c(160, 56, 44)), ('H', c(250, 234, 196))],
    body: &[],
    legs: [
        &[
            "..............H.H...",
            ".............OHOHO..",
            "............OGGGGGO.",
            "............OGWEGGGO",
            ".....OO.....OGWEGGNO",
            "....OVVO....OgGGGGO.",
            "...OVvVVO...OgYYYO..",
            "..OVVvVVVO.OgGYO....",
            "..OVvVVvVVOgGGYO....",
            "..OVOVVOVVOgGYYO....",
            "O..O.OO.OOGgGYYO....",
            "GO.....OgGGGGYYO....",
            "OGO...OgGGGGYYO.....",
            ".OGOOOgGGGGGYYO.....",
            "..OGGgGGGGGYYO......",
            "...OOgGGOGGYO.......",
            ".....OGGO.OGGO......",
            ".....OOOO.OOOO......",
        ],
        &[
            "...OO...............",
            "..OVVO........H.H...",
            "..OVvVO......OHOHO..",
            "...OVvVO....OGGGGGO.",
            "...OVVvVO...OGWEGGGO",
            "...OVVvVVO..OGWEGGNO",
            "....OVVvVO..OgGGGGO.",
            "....OVVvVVOOOgYYYO..",
            ".....OVVvVOgGGYOO...",
            "O.....OVVOgGGYYO....",
            "GO....OOOgGGGYYO....",
            "OGOOOOgGGGGGYYO.....",
            ".OGGGgGGGGGYYO......",
            "..OOOOgGGYYYO.......",
            ".....OGGOOGGO.......",
            "......OO..OO........",
        ],
        &[
            "..............H.H...",
            ".............OHOHO..",
            "............OGGGGGO.",
            "............OGWEGGGO",
            "............OGWEGGNO",
            "............OgGGGGO.",
            "............OgYYYO..",
            "..........OOgGYOO...",
            "O......OOOgGGYYO....",
            "GO...OOGGGGGGYYO....",
            "OGOOOgGOVVVOYYO.....",
            ".OGGGgOVVvVVOO......",
            "..OOOOVVvVVO........",
            "....OVVvVVOGO.......",
            "...OVVvVOO.O........",
            "...OVVOO............",
            "....OO..............",
        ],
    ],
    waiting: &[
        "..............H.H...",
        ".............OHOHO..",
        "............OGGGGGO.",
        "............OGGGGGGO",
        "............OGOOGGNO",
        "............OgGGGGO.",
        ".........OO.OgYYYO..",
        "........OVVOOgGYO...",
        ".......OVVvVOGGYYO..",
        ".......OVvVvVOGYYO..",
        ".......OVVvVVOGYYO..",
        "......OgOVvVOgGYYO..",
        ".....OgGGOVOgGGYYO..",
        ".OO..OgGGGOgGGYYO...",
        "OGGO.OgGGGGGGGYYO...",
        ".OGGOOGGGGGGGGGGGO..",
        "..OGGGGGGGOGGGOGGO..",
        "...OOOOOOOOOOOOOO...",
    ],
};

/// The pictures there are of each: how they stand, a step, the other step, and waiting about.
pub const FRAMES: usize = 4;

/// One of a pet's pictures.
pub(super) fn frame(look: &Look, n: usize) -> PixelArt {
    let rows: Vec<&str> = match n {
        0..=2 => look.body.iter().chain(look.legs[n]).copied().collect(),
        _ => look.waiting.to_vec(),
    };
    let width = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let height = rows.len();
    let of = |ch: u8| look.colours.iter().chain(&SHARED).find(|(k, _)| *k == ch as char).map_or([0; 4], |k| k.1);
    let pixels = rows.iter().flat_map(|r| (0..width).map(move |x| r.as_bytes().get(x).copied().unwrap_or(b'.'))).map(of).collect();
    PixelArt { width, height, pixels }
}

/// The shop from the street: a yellow clapboard front with a paw over the door, a cat in one window and
/// a dog in the other, and a kennel by the step.
pub(super) fn shop_exterior() -> String {
    // 1 outline 2 yellow 3 yellow shadow 4 green 5 green dark 6 cream 7 cream shadow 8 red 9 glow bright 10 glow
    // 11 ginger 12 ginger dark 13 brown 14 brown dark 15 green light
    let mut c = Canvas::new(48, 48, &["#1c1a1d", "#f0c95c", "#cf9f3c", "#3f8a63", "#2a6248", "#fbf3df", "#d8c8a4", "#cc4a3c", "#fff3b8", "#eaa944", "#ec943c", "#a85a24", "#9a6a3a", "#6b4526", "#64b487"]);
    c.rect(1, 43, 46, 4, 1);
    c.rect(2, 43, 44, 3, 7);
    // Walls, with boards
    c.rect(3, 20, 42, 24, 1);
    c.rect(4, 21, 40, 22, 2);
    for y in [24isize, 27, 30, 33, 36, 39, 42] {
        c.hline(4, 43, y, 3);
    }
    // A stepped gable with the paw on it
    c.rect(11, 1, 26, 21, 1);
    c.rect(12, 2, 24, 19, 2);
    for y in [5isize, 8, 11, 14, 17, 20] {
        c.hline(12, 35, y, 3);
    }
    c.rect(9, 0, 30, 3, 1);
    c.rect(10, 1, 28, 1, 15);
    c.rect(1, 18, 11, 4, 1);
    c.rect(2, 19, 9, 2, 4);
    c.hline(2, 10, 19, 15);
    c.rect(36, 18, 11, 4, 1);
    c.rect(37, 19, 9, 2, 4);
    c.hline(37, 45, 19, 15);
    c.rect(17, 3, 14, 12, 1);
    c.rect(18, 4, 12, 10, 6);
    for (x, y, w, h) in [(19isize, 6isize, 2isize, 3isize), (22, 5, 2, 3), (25, 5, 2, 3), (27, 7, 2, 3), (21, 9, 6, 4), (22, 8, 4, 1)] {
        c.rect(x, y, w, h, 13);
    }
    c.hline(22, 25, 12, 14);
    // PETS, on a board across the front
    c.rect(12, 15, 24, 8, 1);
    c.rect(13, 16, 22, 6, 4);
    c.text_scaled(13 + (22 - Canvas::text_width_scaled("PETS", 1)) / 2, 16, "PETS", 9, 1);
    // The awning
    c.rect(4, 23, 40, 6, 1);
    for x in 5..43isize {
        let k = if (x - 5) / 4 % 2 == 0 { 4 } else { 6 };
        c.vline(x, 24, 26, k);
        c.set(x, 27, if k == 4 { 5 } else { 7 });
    }
    // The door, no taller than anybody needs, with a flap in it for smaller customers
    c.rect(19, 30, 10, 14, 1);
    c.rect(20, 31, 8, 12, 8);
    c.rect(21, 32, 6, 4, 10);
    c.hline(21, 26, 32, 9);
    c.rect(22, 38, 4, 5, 1);
    c.rect(23, 39, 2, 4, 14);
    c.set(26, 37, 9);
    // The windows: a cat asleep in one, a dog that isn't in the other
    for x in [5isize, 31] {
        c.rect(x, 30, 12, 10, 1);
        c.rect(x + 1, 31, 10, 8, 10);
        c.rect(x + 1, 31, 10, 3, 9);
        c.rect(x - 1, 39, 14, 2, 1);
        c.hline(x, x + 11, 39, 6);
    }
    c.rect(8, 35, 7, 4, 11);
    c.rect(7, 34, 3, 3, 11);
    c.set(7, 33, 11);
    c.set(9, 33, 11);
    c.vline(11, 35, 36, 12);
    c.vline(13, 35, 37, 12);
    c.hline(10, 14, 38, 12);
    c.rect(34, 33, 5, 4, 13);
    c.vline(34, 33, 36, 14);
    c.vline(39, 34, 35, 14);
    c.set(36, 34, 1);
    c.rect(37, 35, 3, 2, 6);
    c.set(39, 35, 1);
    c.rect(34, 37, 4, 2, 6);
    c.set(37, 37, 8);
    // Flower boxes at the walls' feet, and a water bowl by the door
    for x in [5isize, 9, 13, 33, 37, 41] {
        c.rect(x - 1, 41, 4, 3, 5);
        c.set(x, 41, 8);
        c.set(x + 1, 42, 15);
    }
    c.rect(29, 42, 4, 2, 1);
    c.hline(30, 31, 42, 15);
    c.encode()
}

pub(super) fn shop_interior() -> String {
    let mut c = make_interior_shell_48(&["#1c1a1d", "#fbf3df", "#3f8a63", "#d8b47c", "#c39c62", "#cc4a3c", "#7cb35e", "#9a6a3a", "#f0c95c"], 1, 2, 3, 4, 5, 6);
    // The pens down both sides, and the counter across the back
    for y in [11isize, 19, 27, 35] {
        for x in [3isize, 33] {
            c.rect(x, y, 12, 6, 1);
            c.rect(x + 1, y + 1, 10, 4, 7);
            c.hline(x + 1, x + 10, y + 4, 8);
        }
    }
    c.rect(17, 15, 14, 4, 1);
    c.rect(18, 16, 12, 2, 8);
    c.rect(21, 27, 5, 4, 1);
    c.rect(22, 28, 3, 2, 9);
    c.encode()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_a_colour() {
        for look in [&SLUG, &HEN, &RABBIT, &CAT, &DOG, &GOAT, &RACCOON, &FOX, &OWL, &BEAR, &JACKALOPE, &DRAGON] {
            for rows in [look.body, look.legs[0], look.legs[1], look.legs[2], look.waiting] {
                for ch in rows.concat().chars() {
                    assert!(ch == '.' || look.colours.iter().chain(&SHARED).any(|k| k.0 == ch), "{ch}");
                }
            }
        }
    }

    #[test]
    fn the_shops_pictures_are_pictures() {
        let front = crate::pixel_art::parse_pixel_art(&shop_exterior(), crate::pixel_art::MAX_STRUCT_ART_DIM).unwrap();
        assert_eq!((front.width, front.height), (48, 48));
        crate::pixel_art::validate_creation_art(&shop_interior(), true).unwrap();
    }
}
