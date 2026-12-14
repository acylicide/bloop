//! Pixel art for the editor toolbar, shelf and outliner.
use crate::level::{Kind, Species};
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
        Kind::Tree(Species::Birch) => &[
            "....ll..", "...llgg.", "..lllgG.", ".lgggg..", ".ggGwgg.", "..GdwG..", "...wd...",
            "...dw...",
        ],
        Kind::Tree(Species::Maple) => &[
            "...ll...", "..llggg.", ".lgggggg", "ggggggGG", "gggbgGG.", ".G.bb.G.", "...bo...",
            "..bbb...",
        ],
        Kind::Tree(Species::Willow) => &[
            "..lllgg.", ".llggggg", "lgGGgGlg", "lgbbgG.g", "gG.bg..g", "g..b.g.G", "..bb...g",
            ".bbbo...",
        ],
        Kind::Tree(Species::Cypress) => &[
            "...l....", "...lg...", "..lgG...", "..lgGG..", "..gGGG..", "..gGG...", "...Gg...",
            "...bb...",
        ],
        Kind::DeadTree(Species::Birch) => &[
            "....d...", ".a..s.a.", "..d.wd..", "...ds..a", ".d..wd..", "..ddw...", "...wd...",
            "...dw...",
        ],
        Kind::DeadTree(Species::Maple) => &[
            "...b....", ".b.ob.b.", "b.b.bbb.", "bb.ob..b", ".bbb.bb.", "...bb...", "...ob...",
            "..bbb...",
        ],
        Kind::DeadTree(Species::Willow) => &[
            "...bb...", ".bb.bbb.", "b..bb..b", "b.bb.b.b", "..bb.b..", "...b....", "..bb....",
            ".bbbo...",
        ],
        Kind::DeadTree(Species::Cypress) => &[
            "...b....", "...b.b..", "..bbbo..", "...b....", ".b.bo.b.", "..bbob..", "...b....",
            "...bb...",
        ],
        Kind::RiverRock => &[
            "........", "........", "........", "..ssaa..", ".saaaad.", "aaaddddd", ".ddddd..",
            "........",
        ],
        Kind::Sandstone => &[
            "........", "..ssss..", ".saaaad.", ".daaddd.", "sssssas.", "daaaaadd", ".dddddd.",
            "........",
        ],
        Kind::Basalt => &[
            "...sa...", "..aad...", "..aadsa.", "ssaadad.", "adaadad.", "adaddad.", "ddddddd.",
            "........",
        ],
        Kind::Crag => &[
            ".....s..", "....ss..", "...ssa..", "..ssaa..", "..ssaad.", ".saaaad.", "saaaaddd",
            "aadddddd",
        ],
        Kind::Cobbles => &[
            "........", "........", "........", "..ss....", ".saad.s.", ".aaddsad", "ss.d.add",
            "ad......",
        ],
        Kind::Rock => &[
            "............",
            "............",
            "...ssss.....",
            "..sssssss...",
            "..sssssaaa..",
            ".sssssaaad..",
            ".sssssaaad..",
            "sssssaaaadd.",
            "saaaaaadddd.",
            "aaadddddddd.",
            "..ddddddd...",
            "............",
        ],
        Kind::Cattails => &[
            "..o.....", ".ob..o..", "..g..b..", "g.g..g.g", ".gg.ggg.", ".GgggG..", "..GggG..",
            "...GG...",
        ],
        Kind::Lavender => &[
            "...s..s.", ".s.a..a.", ".a.s.s..", ".s.g.a..", ".g.g.g..", "g.ggg.g.", ".Ggggg..",
            "..GGG...",
        ],
        Kind::BerryBush => &[
            "........", "..lll...", ".glrrlg.", "lggrgggl", "grrgggrg", "GgggrrgG", ".GGggGG.",
            "..GGGG..",
        ],
        Kind::Stump => &[
            "........", "..oooo..", ".occcco.", ".boooob.", ".bobbbb.", ".bobobb.", "bbobbbob",
            "bb....bb",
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
        Kind::Waterfall => &[
            "..l......g..",
            ".glgttttglg.",
            ".sggwwttggG.",
            ".saatwtTasa.",
            ".aadtTttdad.",
            ".dsatTtwdsd.",
            ".aadtwTtdaa.",
            ".gddttTwdgg.",
            ".sgtwwttwGa.",
            "..twwwwwwt..",
            ".TttttwwttT.",
            "...TTTTTT...",
        ],
        Kind::Cave => &[
            "............",
            "....l..g....",
            "..gllggllg..",
            ".llggggggGg.",
            ".gsassaaagG.",
            ".sasadddaaa.",
            "ssad....daaa",
            "sad......dad",
            "aad......dad",
            "gad......dag",
            "gga......agg",
            "............",
        ],
        Kind::Overhang => &[
            "............",
            "..l..g...l..",
            ".gllggllglg.",
            "llgggggggggG",
            "gsasassaaaGa",
            "ssaadddddd..",
            "saad........",
            "aad.........",
            "sad.........",
            "gad.........",
            "ggaa........",
            "............",
        ],
        Kind::Path => &[
            "............",
            "...o....o...",
            "...byyyyb...",
            "..yb....by..",
            "..oyoyoyoo..",
            "..yobbbboy..",
            ".yo......oy.",
            ".ob......bo.",
            "yo........oy",
            "ob........bo",
            "............",
            "............",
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
        Kind::Wall => &[
            "cooooooc", "bbbbbbbb", "boooooob", "bccccccb", "boooooob", "bccccccb", "boooooob",
            "bbbbbbbb",
        ],
        Kind::WindowWall => &[
            "cooooooc", "bbbbbbbb", "boccccob", "bo.b..ob", "bobbbbob", "bo.b..ob", "boccccob",
            "bbbbbbbb",
        ],
        Kind::Door => &[
            "cooooooc", "obbbbbbo", "obobobbo", "oddddobo", "oboboybo", "obobobbo", "oddddobo",
            "obobobbo",
        ],
        Kind::Roof => &[
            "........", "..cccccc", ".roooooR", ".oRRrRoR", "rooRoorr", "RoRrRRrR", "bbbbbbbb",
            "b......b",
        ],
        Kind::Fence => &[
            "........", "oc....oc", "bo....bo", "oooooooo", "bo....bo", "oooooooo", "bo....bo",
            "bb....bb",
        ],
        Kind::Tent => &[
            "...bb...", "..boob..", "..cyyo..", ".cybyyo.", ".oydbyo.", "oybdbyyo", "cybddbyo",
            "obbddboo",
        ],
        Kind::Campfire => &[
            "....r...", "...rr...", "..roy.r.", ".royyor.", ".oywyyo.", ".royyor.", "abbobboa",
            ".assssa.",
        ],
        Kind::CampLog => &[
            "........", "........", ".ooooocc", "obbbboco", "obbbbooc", "bbbbbboc", ".bbbbbb.",
            "........",
        ],
        Kind::Firewood => &[
            "........", "..ooooc.", "..bbbco.", "..obobc.", ".bboocco", ".oooooc.", "bboococo",
            ".bbobobb",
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
    let pixels = glyph(kind);
    let scale = if pixels.len() == 8 && scale >= 2. {
        (scale * 1.5).floor()
    } else {
        scale
    };
    paint_pixels(p, center, pixels, scale);
}

pub const UNDO: &[&str] = &[
    "..........",
    "...w......",
    "..ww......",
    ".wwwwwww..",
    "wwwwwwwww.",
    ".www...aww",
    "..ww....ww",
    "...w...aw.",
    "......aa..",
    "..........",
];
pub const REDO: &[&str] = &[
    "..........",
    "......w...",
    "......ww..",
    "..wwwwwww.",
    ".wwwwwwwww",
    "wwa...www.",
    "ww....ww..",
    ".wa...w...",
    "..aa......",
    "..........",
];
pub const LEVEL_UI: &[&str] = &[
    "..........",
    "ssssssssss",
    "sdddddddds",
    "ssssssssss",
    "s..s.....s",
    "s..s.ttt.s",
    "s..s.ttt.s",
    "s..s.....s",
    "aaaaaaaaaa",
    "..........",
];
pub const SPEAKER: &[&str] = &[
    "..........",
    "....y..s..",
    "...yy...s.",
    "yyyyy.s..s",
    "yyyyy..s.s",
    "yyyyy..s.s",
    "ooooy.s..s",
    "...yo...s.",
    "....o..s..",
    "..........",
];
pub const CODE: &[&str] = &[
    "......s...",
    "......s...",
    "..t..s.t..",
    ".tt..s.tt.",
    "tt...s..tt",
    "tt..s...tt",
    ".tt.s..tt.",
    "..t.s..t..",
    "...s......",
    "...s......",
];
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
                b't' => 0x54dbc3,
                b'T' => 0x198da6,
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
    let id = Id::new("miniengine-logo");
    let texture = ui
        .data(|data| data.get_temp::<TextureHandle>(id))
        .unwrap_or_else(|| {
            let pixels = image::load_from_memory(include_bytes!("../assets/logo.png"))
                .expect("embedded MiniEngine logo")
                .into_rgba8();
            let size = [pixels.width() as usize, pixels.height() as usize];
            let image = ColorImage::from_rgba_unmultiplied(size, &pixels);
            let texture = ui
                .ctx()
                .load_texture("MiniEngine", image, TextureOptions::LINEAR);
            ui.data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        });
    ui.add(Image::new((texture.id(), Vec2::splat(28.))).corner_radius(7));
}
