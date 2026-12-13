//! Pixel art for the editor toolbar, shelf and outliner.
use crate::level::Kind;
use bevy_egui::egui::*;

fn glyph(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Traveler => &[
            "..ll...gg...",
            "...lgggg....",
            ".....g......",
            "...wwwww....",
            "..wwwwwww...",
            "..wwdwwdw...",
            "..wppwwpp...",
            "rrRwwwwwR...",
            "..rrrrrrr...",
            "..wwwwwcw...",
            "...ccccc....",
            "...bb.bb....",
        ],
        Kind::Oak => &[
            "....lllgg...",
            "..lllylllg..",
            ".lgllggglgg.",
            "glgglggggggg",
            "ggGgggGgggGG",
            "GGGGgGGGGGG.",
            ".G.bb.b.b.G.",
            "....bobo....",
            "....obb.....",
            "....obb.....",
            "...boobb....",
            "..bbbbbbo...",
        ],
        Kind::Pine => &[
            ".....l......",
            "....llg.....",
            "...llggg....",
            "..ggggggg...",
            "...glggG....",
            "..glggggG...",
            ".ggggggGGG..",
            "..gggGGGG...",
            "..gggGggG...",
            ".gGGGGGGGG..",
            "GGG.Gbo.GGG.",
            ".....bo.....",
        ],
        Kind::Rock => &[
            "............",
            "............",
            "...llgg.....",
            "..gllgggg...",
            "..sssssggg..",
            ".sssssaaag..",
            ".sssssaaad..",
            "sssssaaaadd.",
            "saaaaaadddd.",
            "aaadddddddd.",
            "..ddddddd...",
            "............",
        ],
        Kind::Mushroom => &[
            "............",
            "....rrr.....",
            "...rrwwrr...",
            "..rwrrwrrr..",
            ".rrwrrrrwwr.",
            ".rrrrrwwrrR.",
            "RRRrrrrrrRRR",
            ".RRRRRRRRRR.",
            "....cwwc....",
            "....cwwc....",
            "...ccwwwc...",
            "....cccc....",
        ],
        Kind::Sign => &[
            "............",
            ".....ob.....",
            ".....ob.....",
            ".yyyyyyyy...",
            ".ooooboooo..",
            ".oobbbboooo.",
            ".ooooboooo..",
            ".bbbbbbbb...",
            ".....ob.....",
            ".....ob.....",
            ".....ob.....",
            "....gbbgg...",
        ],
        Kind::Bridge => &[
            "............",
            "............",
            ".....y......",
            "y....o....y.",
            "bbyyybyyyyb.",
            "b....b....b.",
            "byyyybyyyyb.",
            "ooyooyooyoo.",
            "yyooyyooyyo.",
            "ooboobooboo.",
            "bbbbbbbbbbb.",
            "............",
        ],
        Kind::Particles => &[
            "........w...",
            "...y...www..",
            "..ywy...w...",
            "...y........",
            "......y.....",
            ".....ywy....",
            ".w....y...w.",
            "www......www",
            ".w...w....w.",
            "....www.....",
            ".....w......",
            "............",
        ],
        Kind::Spark => &[
            ".....y......",
            ".....y......",
            "....ywy.....",
            "....ywy.....",
            "..yywwwyy...",
            "oyywwwwwyyo.",
            "..yywwwyy...",
            "....ywy.....",
            "....ywy.....",
            ".....y......",
            ".....o......",
            "............",
        ],
        Kind::Cube | Kind::Imported(_) => &[
            ".....aa.....",
            "...aassaa...",
            ".aassssssa..",
            "asssssssssa.",
            "aaaaassaaad.",
            "aaaaaaddddd.",
            "aaaaaaddddd.",
            "aaaaaaddddd.",
            ".aaaaadddd..",
            "...aaadd....",
            ".....d......",
            "............",
        ],
    }
}

pub fn icon(p: &Painter, center: Pos2, kind: Kind, scale: f32) {
    paint_pixels(p, center, glyph(kind), scale);
}

pub const CURSOR: &[&str] = &[
    ".dd.........",
    ".dwd........",
    ".dwwd.......",
    ".dwwwd......",
    ".dwwwwd.....",
    ".dwwwwwd....",
    ".dwwwwwwd...",
    ".dwwwsdddd..",
    ".dwddwsd....",
    ".dd.dwsd....",
    ".....dwsd...",
    "......dd....",
];
pub const GRASS_BLOCK: &[&str] = &[
    "............",
    "..l...l..l..",
    ".gllggllglg.",
    "llllllllllll",
    "ggglggggglgG",
    "GggGGggGggGG",
    "bGbobGgbGbbb",
    "bobbbbGbbobb",
    "bbobobbbobbb",
    "bbbbbbobbbob",
    "bbbbbbbbbbbb",
    "............",
];
pub const GRID: &[&str] = &[
    "sssssssss",
    "s..a.a..s",
    "s..a.a..s",
    "saaaaaaas",
    "s..a.a..s",
    "saaaaaaas",
    "s..a.a..s",
    "s..a.a..s",
    "sssssssss",
];
pub const MAGNET: &[&str] = &[
    "sss...sss",
    "aaa...aaa",
    "rrR...rrR",
    "rrR...rrR",
    "rrR...rrR",
    "rrR...rrR",
    ".rrrrrrR.",
    ".RrrrrRR.",
    "..RRRRR..",
];

pub fn paint_pixels(p: &Painter, center: Pos2, pixels: &[&str], scale: f32) {
    let origin = (center - Vec2::splat(scale * pixels.len() as f32 * 0.5)).round();
    let mut mesh = Mesh::default();
    for (row, line) in pixels.iter().enumerate() {
        for (x, v) in line.bytes().enumerate() {
            let c = match v {
                b'l' => 0xb7e35b,
                b'g' => 0x62bb61,
                b'G' => 0x29845a,
                b'b' => 0x905237,
                b'o' => 0xe69d55,
                b's' => 0xc9d9e3,
                b'a' => 0x899bb9,
                b'd' => 0x465577,
                b'w' => 0xfffce5,
                b'c' => 0xe7d2a3,
                b'y' => 0xffdb53,
                b'r' => 0xff5842,
                b'R' => 0xbf3746,
                b'p' => 0xff9a78,
                _ => continue,
            };
            let pos = origin + vec2(x as f32, row as f32) * scale;
            mesh.add_colored_rect(
                Rect::from_min_size(pos, Vec2::splat(scale)),
                Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8),
            );
        }
    }
    p.add(mesh);
}

pub fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
    let p = ui.painter();
    let a = r.center();
    for (points, c) in [
        (
            [(0, -13), (12, -7), (0, -1), (-12, -7)],
            Color32::from_rgb(250, 250, 250),
        ),
        (
            [(-12, -5), (-1, 1), (-1, 13), (-12, 7)],
            Color32::from_rgb(198, 198, 201),
        ),
        (
            [(12, -5), (1, 1), (1, 13), (12, 7)],
            Color32::from_rgb(134, 134, 140),
        ),
    ] {
        p.add(Shape::convex_polygon(
            points.map(|(x, y)| a + vec2(x as f32, y as f32)).to_vec(),
            c,
            Stroke::NONE,
        ));
    }
}
