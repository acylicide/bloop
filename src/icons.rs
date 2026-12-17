//! Lucide icons for the editor's controls and pixel art for its objects.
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
        Kind::Pillar => &[
            "...s.s..", "..sasa..", "..sasa..", "..sasa..", "..sasa.g", "..sasa.g", ".ssaaad.",
            "gaaaaddg",
        ],
        Kind::Statue => &[
            "...aa...", "..saad..", "..saad.s", ".ssaadda", "..sad..a", ".sssaaad", ".saaaadd",
            "aaaddddd",
        ],
        Kind::Shrine => &[
            "...rR...", "..rrRR..", ".rrrRRR.", "..byyb..", "..bwyb..", "..bbbb..", ".ssaaad.",
            "saaaaddd",
        ],
        Kind::Windmill => &[
            "o...r..o", ".o.rR.o.", "..oRRo..", ".o.cc.o.", "o..cwc.o", "...cwc..", "..ccbcc.",
            "..aabaa.",
        ],
        Kind::Gravestone => &[
            "........", "..sss...", ".saaad..", ".sddad..", ".saaad..", ".sddad..", ".saaad..",
            "ggaaaddg",
        ],
        Kind::StoneWall => &[
            "cssaascc", "sadsaads", "ddaddsdd", "asadsaas", "dsdaadda", "saasdsas", "adddaddd",
            "dddddddd",
        ],
        Kind::BrickWall => &[
            "cnnRnnRc", "cccccccc", "nRnnRnnR", "cccccccc", "nnRnnRnn", "cccccccc", "RnnRnnRn",
            "aaaaaaaa",
        ],
        Kind::Stairs => &[
            "......sd", "......ad", "....ssad", "....aaad", "..ssaaad", "..aaaaad", "ssaaaaad",
            "aaaaaaad",
        ],
        Kind::WindowBox => &[
            ".aaaaaa.", ".aTTaTa.", ".aTaaTa.", ".aaaaaa.", "rgyrgwrg", "gGgGgGgg", "oooooooo",
            "obbbbbbo",
        ],
        Kind::Well => &[
            "..RRRR..", ".RRRRRR.", ".b....b.", ".b.cc.b.", ".b.bb.b.", "ssaassaa", "saasdaad",
            "aaddddda",
        ],
        Kind::Bench => &[
            "........", "bbbbbbbb", "oooooooo", "b......b", "oooooooo", "cccccccc", "b.b..b.b",
            "b.b..b.b",
        ],
        Kind::Table => &[
            "..r.y...", ".wrcww..", "oooooooo", "bbbbbbbb", "..b..b..", "..b..b..", ".bbbbbb.",
            ".b....b.",
        ],
        Kind::Barrel => &[
            "..cccc..", ".oooooo.", ".mmmmmm.", "oobooboo", "oobooboo", ".mmmmmm.", ".oobobo.",
            "..bbbb..",
        ],
        Kind::Crate => &[
            "cccccccc", "cobbbboc", "cbobbbbc", "cbbobbbc", "cbbbobbc", "cbbbbobc", "cobbbboc",
            "cccccccc",
        ],
        Kind::Lantern => &[
            "...mm...", "..m..m..", "..mmmm..", ".mmmmmm.", ".myyyym.", ".mywyym.", ".myyyym.",
            ".mmmmmm.",
        ],
        Kind::StreetLamp => &[
            "...mm...", "..mmmm..", "..myym..", "..mywm..", "...mm...", "...mm...", "...mm...",
            "..ssaa..",
        ],
        Kind::MarketStall => &[
            "wrwrwrwr", "rwrwrwrw", "RRRRRRRR", "b......b", "brygruyb", "booooobb", "booooobb",
            "b......b",
        ],
        Kind::Cart => &[
            "........", "..cc.u..", "oooooooo", "bobbbob.", ".bmmb.bb", "bmbbmb..", "bmbbmb..",
            ".bmmb...",
        ],
        Kind::TallGrass => &[
            "..y..y..", ".lg.lg.l", ".gl.gg.g", "lg.gg.lg", ".gg.gGg.", "g.gGgg.g", ".GgGGgG.",
            "..GGGG..",
        ],
        Kind::Fern => &[
            "........", "...g....", ".g.lg.g.", "..glgl..", "glgGGglg", ".lgGGgl.", "g.gGGg.g",
            "...GG...",
        ],
        Kind::Sunflower => &[
            ".yyy.yy.", "yybyyby.", ".yyy.yy.", "..gl..g.", ".lgg.lg.", "..g.gg..", "..gGg...",
            "..GG....",
        ],
        Kind::Pumpkin => &[
            "...g....", "...bg...", ".uuouuu.", "uuoyuouu", "uouuouou", "uuoyuouu", ".uuouuu.",
            "g.GGG.gg",
        ],
        Kind::Crops => &[
            "y.y.y.y.", "yoyoyoyo", "g.g.g.g.", "bbbbbbbb", "y.y.y.y.", "yoyoyoyo", "g.g.g.g.",
            "bbbbbbbb",
        ],
        Kind::Cactus => &[
            "...k....", "..gGg...", "g.gGg...", "gggGg.g.", ".ggGg.g.", "..gGgggg", "..gGg...",
            "ccgGgcc.",
        ],
        Kind::Palm => &[
            "lgg..ggl", "g..lg..g", ".g.bb.g.", "g...b..g", ".....b..", ".....b..", "....b...",
            "...bb...",
        ],
        Kind::AutumnTree => &[
            "...yy...", "..yuuy..", ".ruuyur.", "ruyuuurR", "RruurRR.", ".R.bb.R.", "...bo...",
            ".u.bbr..",
        ],
        Kind::BlossomTree => &[
            "..kkw...", ".kkwkkk.", "kwkkKkkw", "kkKkkKk.", ".K.bb.K.", "...b....", "..bb.k..",
            ".k.bb...",
        ],
        Kind::Swing => &[
            "oooooooo", "b.c..c.b", "b.c..c.b", "b.c..c.b", "b.c..c.b", "b.oooo.b", "b......b",
            "bg.gg.gb",
        ],
        Kind::PicnicCloth => &[
            "........", "...bb...", "..b..b..", "..obbo.r", "rprooprp", "pwpwpwpw", "rprprprp",
            "pwpwpwpw",
        ],
        Kind::Fountain => &[
            "...tt...", "..taat..", ".t.as.t.", ".t.as.t.", "saaaaaad", "sTtTtTtd", "saaaaadd",
            ".adddda.",
        ],
        Kind::Lighthouse => &[
            "...RR...", "..myym..", ".mmmmmm.", "...ww...", "..rrrr..", "..wwww..", ".rrrrrr.",
            "aawwwwaa",
        ],
        Kind::Boat => &[
            "........", ".......b", "b.....bb", "bbbbbbbb", "TTTTTTT.", "cccccc..", ".rrrr...",
            "tTtTtTtT",
        ],
        Kind::Dock => &[
            ".y......", ".m......", ".b....b.", "oooooooo", "bbbbbbbb", "tbtTtbtT", "TbtTtbtT",
            "tTtTtTtT",
        ],
        Kind::Pier => &[
            "......w.", "b..b..b.", "yyyyyyyy", "b.cb.cb.", "oooooooo", "bbbbbbbb", "tbtTbTtb",
            "tTtTtTtT",
        ],
        Kind::PondBridge => &[
            "..b..b..", ".yyyyyy.", "y.b..b.y", "boooooob", "oo....oo", "o..tt..o", "tTtTtTtT",
            "TtTtTtTt",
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

pub const LUCIDE: &str = "Lucide";

// Adding an icon also means adding its glyph to the subset in assets/fonts/Lucide.ttf.
// These code points come from lucide-static 0.544.0.
pub const UNDO: char = '\u{e2a1}'; // undo-2
pub const REDO: char = '\u{e2a0}'; // redo-2
pub const LEVEL_UI: char = '\u{e12c}'; // panels-top-left
pub const SPEAKER: char = '\u{e1ab}'; // volume-2
pub const CODE: char = '\u{e206}'; // code-xml
pub const CURSOR: char = '\u{e1c3}'; // mouse-pointer-2
pub const MOUNTAIN: char = '\u{e231}';
pub const GRID: char = '\u{e0e9}'; // grid-3x3
pub const MAGNET: char = '\u{e2b5}';
pub const AXES: char = '\u{e2e5}'; // move-3d
pub const GAMEPAD: char = '\u{e0df}'; // gamepad-2
pub const SWATCHES: char = '\u{e1dd}'; // palette
pub const WEATHER: char = '\u{e216}'; // cloud-sun
pub const LAYERS: char = '\u{e52d}';
pub const SHAPES: char = '\u{e4b7}';
pub const SLIDERS: char = '\u{e29a}'; // sliders-horizontal
pub const SHOVEL: char = '\u{e15d}';
pub const BRUSH: char = '\u{e2e7}'; // paintbrush
pub const COMPASS: char = '\u{e09b}';
pub const PENCIL: char = '\u{e1f9}';
pub const COPY: char = '\u{e09e}';
pub const LOCATE: char = '\u{e1db}'; // locate-fixed
pub const EYE: char = '\u{e0ba}';
pub const EYE_OFF: char = '\u{e0bb}';
pub const SIMILAR: char = '\u{e2d0}'; // boxes
pub const SELECT_ALL: char = '\u{e50d}'; // square-dashed-mouse-pointer
pub const RESET: char = '\u{e148}'; // rotate-ccw
pub const TRASH: char = '\u{e18e}'; // trash-2
pub const PLUS: char = '\u{e13d}';
pub const FOLDER_OPEN: char = '\u{e247}';
pub const SUN: char = '\u{e178}';
pub const SUNSET: char = '\u{e17a}';
pub const MOON: char = '\u{e11e}';
pub const RAISE: char = '\u{e074}'; // chevrons-up
pub const LOWER: char = '\u{e071}'; // chevrons-down
pub const FLATTEN: char = '\u{e1bd}'; // equal
pub const SCREEN_START: char = '\u{e13c}'; // play
pub const SCREEN_HUD: char = '\u{e1bf}'; // gauge
pub const SCREEN_END: char = '\u{e0d1}'; // flag
pub const GLOBE: char = '\u{e0e8}';
pub const OBJECT_BOX: char = '\u{e061}'; // box

/// More icons for the panels, with the Lucide name in each comment. Some aren't used yet,
/// so they are kept in their own module that allows that.
#[allow(dead_code)]
mod extra {
    // Help and status.
    pub const HELP: char = '\u{e082}'; // circle-question-mark
    pub const INFO: char = '\u{e0f9}'; // info
    pub const CHECK: char = '\u{e06c}'; // check
    pub const CIRCLE_CHECK: char = '\u{e226}'; // circle-check
    pub const ALERT: char = '\u{e077}'; // circle-alert
    pub const WARNING: char = '\u{e193}'; // triangle-alert
    pub const LIGHTBULB: char = '\u{e1c2}'; // lightbulb

    // Small actions.
    pub const CLOSE: char = '\u{e1b2}'; // x
    pub const MINUS: char = '\u{e11c}'; // minus
    pub const MORE: char = '\u{e0b6}'; // ellipsis
    pub const SEARCH: char = '\u{e151}'; // search
    pub const SETTINGS: char = '\u{e154}'; // settings
    pub const REFRESH: char = '\u{e145}'; // refresh-cw
    pub const CHEVRON_DOWN: char = '\u{e06d}'; // chevron-down
    pub const CHEVRON_UP: char = '\u{e070}'; // chevron-up
    pub const CHEVRON_RIGHT: char = '\u{e06f}'; // chevron-right
    pub const CHEVRON_LEFT: char = '\u{e06e}'; // chevron-left
    pub const ARROW_UP: char = '\u{e04a}'; // arrow-up
    pub const ARROW_DOWN: char = '\u{e042}'; // arrow-down
    pub const ARROW_LEFT: char = '\u{e048}'; // arrow-left
    pub const ARROW_RIGHT: char = '\u{e049}'; // arrow-right
    pub const ZOOM_IN: char = '\u{e1b6}'; // zoom-in
    pub const ZOOM_OUT: char = '\u{e1b7}'; // zoom-out
    pub const HOME: char = '\u{e0f5}'; // house
    pub const LOCK: char = '\u{e10b}'; // lock
    pub const UNLOCK: char = '\u{e10c}'; // lock-open
    pub const BAN: char = '\u{e051}'; // ban, for a "Nothing" or "Off" choice
    pub const GRIP: char = '\u{e0eb}'; // grip-vertical, a handle to drag a row by
    pub const ARROW_DOWN_UP: char = '\u{e046}'; // arrow-down-up
    pub const PENCIL_LINE: char = '\u{e4f4}'; // pencil-line
    pub const COPY_PLUS: char = '\u{e401}'; // copy-plus
    pub const ERASER: char = '\u{e28f}'; // eraser
    pub const SCISSORS: char = '\u{e14e}'; // scissors
    pub const SPLIT: char = '\u{e444}'; // split
    pub const LIST: char = '\u{e106}'; // list
    pub const LIST_PLUS: char = '\u{e23f}'; // list-plus
    pub const FILE_PLUS: char = '\u{e0ca}'; // file-plus-2
    pub const DICES: char = '\u{e2c5}'; // dices

    // Transform and size.
    pub const MOVE: char = '\u{e121}'; // move
    pub const ROTATE: char = '\u{e2ea}'; // rotate-3d
    pub const ROTATE_CW: char = '\u{e149}'; // rotate-cw
    pub const SCALE: char = '\u{e2ec}'; // scaling
    pub const MAXIMIZE: char = '\u{e113}'; // maximize-2
    pub const RULER: char = '\u{e14b}'; // ruler
    pub const HEIGHT: char = '\u{e1c7}'; // move-vertical
    pub const ARROW_UP_DOWN: char = '\u{e381}'; // arrow-up-down
    pub const ARROW_LEFT_RIGHT: char = '\u{e24a}'; // arrow-left-right
    pub const MOVE_HORIZONTAL: char = '\u{e1c6}'; // move-horizontal
    pub const ARROW_UP_FROM_LINE: char = '\u{e45e}'; // arrow-up-from-line
    pub const CIRCLE_DOT: char = '\u{e349}'; // circle-dot

    // Gameplay.
    pub const FOOTPRINTS: char = '\u{e3bd}'; // footprints
    pub const ZAP: char = '\u{e1b4}'; // zap
    pub const TARGET: char = '\u{e180}'; // target
    pub const RADIUS: char = '\u{e531}'; // radius
    pub const CIRCLE_DASHED: char = '\u{e4b4}'; // circle-dashed
    pub const CROSSHAIR: char = '\u{e0ac}'; // crosshair
    pub const HAND: char = '\u{e1d7}'; // hand
    pub const MESSAGE: char = '\u{e117}'; // message-square
    pub const DOOR: char = '\u{e3da}'; // door-open
    pub const SPARKLES: char = '\u{e416}'; // sparkles
    pub const SPARKLE: char = '\u{e482}'; // sparkle
    pub const GEM: char = '\u{e242}'; // gem
    pub const KEY: char = '\u{e0fd}'; // key
    pub const HEART: char = '\u{e0f2}'; // heart
    pub const PERSON: char = '\u{e21e}'; // person-standing
    pub const PACKAGE: char = '\u{e129}'; // package
    pub const MAP_PIN: char = '\u{e111}'; // map-pin
    pub const TIMER: char = '\u{e1e0}'; // timer
    pub const CLOCK: char = '\u{e087}'; // clock
    pub const HOURGLASS: char = '\u{e296}'; // hourglass
    pub const FLAG: char = '\u{e0d1}'; // flag, the same as SCREEN_END
    pub const LOG_OUT: char = '\u{e10e}'; // log-out
    pub const RABBIT: char = '\u{e4fa}'; // rabbit
    pub const TURTLE: char = '\u{e4fd}'; // turtle
    pub const NAVIGATION: char = '\u{e123}'; // navigation
    pub const TROPHY: char = '\u{e377}'; // trophy
    pub const STAR: char = '\u{e176}'; // star
    pub const HASH: char = '\u{e0ef}'; // hash
    pub const CHAT: char = '\u{e116}'; // message-circle

    // Color and appearance.
    pub const DROPLET: char = '\u{e0b4}'; // droplet
    pub const PAINT_BUCKET: char = '\u{e2e6}'; // paint-bucket
    pub const PIPETTE: char = '\u{e13b}'; // pipette
    pub const CONTRAST: char = '\u{e09d}'; // contrast
    pub const BLEND: char = '\u{e5a0}'; // blend
    pub const FIRE: char = '\u{e0d2}'; // flame
    pub const LAMP: char = '\u{e2d8}'; // lamp

    // Weather and land.
    pub const WIND: char = '\u{e1b0}'; // wind
    pub const RAIN: char = '\u{e08e}'; // cloud-rain
    pub const SNOWFLAKE: char = '\u{e165}'; // snowflake
    pub const LIGHTNING: char = '\u{e08c}'; // cloud-lightning
    pub const FOG: char = '\u{e214}'; // cloud-fog
    pub const HAZE: char = '\u{e0f0}'; // haze
    pub const CLOUD: char = '\u{e088}'; // cloud
    pub const SUNRISE: char = '\u{e179}'; // sunrise
    pub const SUN_DIM: char = '\u{e299}'; // sun-dim
    pub const BUG: char = '\u{e20c}'; // bug
    pub const TREES: char = '\u{e2f5}'; // trees
    pub const WAVES: char = '\u{e283}'; // waves
    pub const FLOWER: char = '\u{e2d3}'; // flower
    pub const SPROUT: char = '\u{e1eb}'; // sprout
    pub const LEAF: char = '\u{e2de}'; // leaf
    pub const TREE: char = '\u{e2f3}'; // tree-deciduous
    pub const PINE: char = '\u{e2f4}'; // tree-pine
    pub const SUN_MOON: char = '\u{e2b2}'; // sun-moon

    // Screens and text.
    pub const TEXT: char = '\u{e198}'; // type
    pub const FONT_SIZE: char = '\u{e58b}'; // a-large-small
    pub const TEXT_INPUT: char = '\u{e265}'; // text-cursor-input
    pub const IMAGE: char = '\u{e0f6}'; // image
    pub const SQUARE: char = '\u{e167}'; // square
    pub const CLICK: char = '\u{e120}'; // mouse-pointer-click
    pub const BRING_FRONT: char = '\u{e4f3}'; // bring-to-front
    pub const SEND_BACK: char = '\u{e4f7}'; // send-to-back
    pub const MONITOR: char = '\u{e11d}'; // monitor
    pub const RECTANGLE: char = '\u{e37a}'; // rectangle-horizontal
    pub const BUTTON: char = '\u{e202}'; // square-mouse-pointer
    pub const TEMPLATE: char = '\u{e207}'; // layout-template
    pub const IMAGE_PLUS: char = '\u{e1f7}'; // image-plus

    // Sound.
    pub const MUSIC: char = '\u{e122}'; // music
    pub const LIST_MUSIC: char = '\u{e2e0}'; // list-music
    pub const PLAY: char = '\u{e13c}'; // play
    pub const STOP: char = '\u{e167}'; // square
    pub const PAUSE: char = '\u{e12e}'; // pause
    pub const UPLOAD: char = '\u{e19e}'; // upload
    pub const FILE_AUDIO: char = '\u{e30e}'; // file-audio
    pub const REPEAT: char = '\u{e146}'; // repeat
    pub const BELL: char = '\u{e059}'; // bell
    pub const MUTE: char = '\u{e1ac}'; // volume-x
    pub const AUDIO_LINES: char = '\u{e55e}'; // audio-lines
    pub const WAVEFORM: char = '\u{e55f}'; // audio-waveform
    pub const HEADPHONES: char = '\u{e0f1}'; // headphones
    pub const CIRCLE_PLAY: char = '\u{e080}'; // circle-play
    pub const CIRCLE_STOP: char = '\u{e083}'; // circle-stop
    pub const VOLUME_LOW: char = '\u{e1aa}'; // volume-1

    // Scripts.
    pub const BOOK: char = '\u{e05f}'; // book-open
    pub const WAND: char = '\u{e35b}'; // wand-sparkles
    pub const TERMINAL: char = '\u{e181}'; // terminal
    pub const SCROLL_TEXT: char = '\u{e463}'; // scroll-text
    pub const BRACES: char = '\u{e36e}'; // braces
    pub const FILE_CODE: char = '\u{e0c3}'; // file-code
    pub const KEYBOARD: char = '\u{e284}'; // keyboard
}
// Allowed like the module, so the list may hold icons that no panel uses yet.
#[allow(unused_imports)]
pub use extra::*;

pub fn lucide(p: &Painter, center: Pos2, icon: char, size: f32, color: Color32) {
    let font = FontId::new(size, FontFamily::Name(LUCIDE.into()));
    p.text(center, Align2::CENTER_CENTER, icon, font, color);
}

fn paint_pixels(p: &Painter, center: Pos2, pixels: &[&str], scale: f32) {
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
                b'k' => 0xffa6c9,
                b'K' => 0xe0669a,
                b'm' => 0x4a4458,
                b'n' => 0xc0603f,
                b'u' => 0xf08a24,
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
    let id = Id::new("bloop-logo");
    let texture = ui
        .data(|data| data.get_temp::<TextureHandle>(id))
        .unwrap_or_else(|| {
            let pixels = image::load_from_memory(include_bytes!("../assets/logo.png"))
                .expect("embedded bloop logo")
                .into_rgba8();
            let size = [pixels.width() as usize, pixels.height() as usize];
            let image = ColorImage::from_rgba_unmultiplied(size, &pixels);
            let texture = ui
                .ctx()
                .load_texture("bloop", image, TextureOptions::LINEAR);
            ui.data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        });
    ui.add(Image::new((texture.id(), Vec2::splat(28.))).corner_radius(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_in_the_font() {
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            LUCIDE.into(),
            FontData::from_static(include_bytes!("../assets/fonts/Lucide.ttf")).into(),
        );
        fonts
            .families
            .insert(FontFamily::Name(LUCIDE.into()), vec![LUCIDE.into()]);
        let ctx = Context::default();
        ctx.set_fonts(fonts);
        let _ = ctx.run(RawInput::default(), |_| {});
        // Every code point written in this file, so a new constant can't miss its glyph.
        let icons = include_str!("icons.rs")
            .split("'\\u{")
            .skip(1)
            .map(|s| u32::from_str_radix(&s[..s.find('}').unwrap()], 16).unwrap())
            .collect::<Vec<_>>();
        assert!(icons.len() > 140, "{}", icons.len());
        let font = FontId::new(16., FontFamily::Name(LUCIDE.into()));
        ctx.fonts_mut(|f| {
            for code in icons {
                let c = char::from_u32(code).unwrap();
                assert!(
                    f.has_glyph(&font, c),
                    "U+{code:X} is missing from Lucide.ttf"
                );
            }
        });
    }
}
