use crate::{
    forest,
    geometry::*,
    land,
    level::{Effect, Kind},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

fn traveler() -> Mesh {
    let mut m = Batch::default();
    let cream = 0xfff6d5;
    m.ellipsoid(
        vec3(0., 1.02, 0.),
        Vec3::splat(0.453),
        rgb(cream),
        HERO,
        22,
        14,
    );
    m.tube(
        vec3(0., 0.54, 0.),
        vec3(0., 1.02, 0.),
        [0.453, 0.453],
        cream,
        HERO,
        22,
    );
    m.ellipsoid(
        vec3(0., 0.54, 0.),
        Vec3::splat(0.453),
        rgb(cream),
        HERO,
        22,
        12,
    );
    for s in [-1., 1.] {
        m.oval(
            vec3(0.17 * s, 1.152, 0.41),
            vec3(0.062, 0.112, 0.058),
            0x302339,
            HERO,
        );
        m.oval(
            vec3(0.276 * s, 1.006, 0.363),
            vec3(0.082, 0.056, 0.041),
            0xff8a66,
            HERO,
        );
        m.oval(
            vec3(0.432 * s, 0.52, 0.01),
            vec3(0.103, 0.19, 0.124),
            cream,
            HERO,
        );
    }
    m.ellipsoid(
        vec3(0., 0.732, 0.),
        vec3(0.512, 0.182, 0.523),
        rgb(0xff4025),
        HERO,
        20,
        8,
    );
    m.oval(vec3(-0.45, 0.745, 0.094), Vec3::splat(0.17), 0xef301c, HERO);
    for i in 0..8 {
        let u = i as f32 / 8.;
        let ribbon = |f: f32| {
            vec3(
                -0.44 - f * 0.68,
                0.74 + 0.09 * (f * 6.).sin(),
                0.05 - f * 0.33,
            )
        };
        let a = ribbon(u);
        let b = ribbon(u + 0.125);
        let h = Vec3::Y * 0.096;
        m.face([a - h, b - h, b + h, a + h], Vec3::Y, rgb(0xff371d), RIBBON);
    }
    m.tube(
        vec3(0., 1.41, 0.),
        vec3(0.045, 1.68, 0.),
        [0.033, 0.039],
        0x49833c,
        HERO,
        6,
    );
    for s in [-1., 1.] {
        let base = vec3(0.03, 1.59, 0.);
        let mid = base + vec3(0.165 * s, 0.15, 0.);
        let tip = base + vec3(0.35 * s, 0.23 + 0.06 * s, 0.);
        let d = vec3(0.06 * s, -0.076, 0.085);
        m.face(
            [base, mid + d, tip, mid - d],
            Vec3::Y,
            rgb(if s > 0. { 0x9bd941 } else { 0x61b237 }),
            HERO,
        );
    }
    m.translate(Vec3::Y * 0.135);
    for s in [-1., 1.] {
        m.oval(
            vec3(0.195 * s, 0.137, 0.061),
            vec3(0.151, 0.137, 0.2),
            0x633832,
            BOOT,
        );
    }
    m.finish()
}

fn sun() -> Mesh {
    let mut m = Batch::default();
    let point = |i: usize| {
        let angle = i as f32 * TAU / 8.;
        let s = if i.is_multiple_of(2) { 1. } else { 0.395 };
        vec3(angle.sin() * 0.35, angle.cos() * 0.38, -angle.cos() * 0.284) * s
    };
    for i in 0..8 {
        let a = point(i);
        let b = point(i + 1);
        m.tri(
            [a, b, Vec3::Z * 0.09],
            Vec3::Z,
            rgb(if i % 2 == 0 { 0xffe032 } else { 0xff9f14 }),
            SPARK,
            [0.; 3],
        );
        m.tri(
            [
                a * 0.58 + Vec3::Z * 0.065,
                b * 0.58 + Vec3::Z * 0.065,
                Vec3::Z * 0.12,
            ],
            Vec3::Z,
            Vec3::ONE,
            SPARK,
            [0.; 3],
        );
    }
    m.translate(Vec3::Y * 0.88);
    m.finish()
}

pub fn blossom() -> Mesh {
    let mut m = Batch::default();
    for i in 0..8 {
        let petal = Vec2::from_angle(TAU * i as f32 / 8.) * 0.153;
        m.oval(petal.extend(0.), vec3(0.103, 0.103, 0.071), 0xffcf19, HERO);
    }
    m.oval(Vec3::Z * 0.053, vec3(0.126, 0.126, 0.067), 0xe57611, HERO);
    m.finish()
}

// Shared quads carry a stable phase per particle. The vertex shader animates
// them in local space so resizing and rotating emitters works like other props.
fn particles(effect: Effect) -> Mesh {
    let mut m = Batch::default();
    let mut rng = Rng(90273);
    let (kind, color, size, count) = match effect {
        Effect::Fireflies => (11., 0xffea65, vec2(0.048, 0.055), 36),
        Effect::Petals => (12., 0xff90b4, vec2(0.063, 0.044), 56),
        Effect::Rain => (13., 0x9ebdce, vec2(0.011, 0.109), 56),
    };
    for i in 0..count {
        let phase = (i as f32 + rng.unit()) / count as f32;
        let center = at(rng.disc(1.), phase * 2.2);
        let x = Vec3::X * size.x;
        let y = if effect == Effect::Rain {
            Vec3::Y * size.y * rng.range(0.67, 1.35)
        } else {
            vec3(0., 0.8, -0.6) * size.y
        };
        let shade = rgb(color).lerp(Vec3::ONE, rng.range(0., 0.52));
        let ids = [-x - y, x - y, x + y, -x + y]
            .map(|v| m.vertex(center + v, Vec3::Z, shade, kind, phase));
        m.quad(ids[0], ids[1], ids[2], ids[3]);
    }
    m.finish()
}

pub fn mesh(kind: Kind, effect: Effect, extra: u8) -> Mesh {
    let m = &mut Batch::default();
    let r = &mut Rng(463977);
    match kind {
        Kind::Traveler => return traveler(),
        Kind::Spark => return sun(),
        Kind::Particles => return particles(effect),
        Kind::Oak => {
            forest::oak(m, r);
            m.translate(-at(land::TREE, 0.));
        }
        Kind::Tree(species) | Kind::DeadTree(species) => {
            forest::tree(m, species, matches!(kind, Kind::DeadTree(_)))
        }
        Kind::Path => high_path(m, r),
        Kind::Cave | Kind::Overhang => arch(m, r, kind == Kind::Cave),
        Kind::Waterfall => waterfall(m, r),
        Kind::Bridge => {
            forest::bridge(m, r, extra);
            m.translate(vec3(-6.2, 0., -land::BRIDGE_Z));
        }
        Kind::Sign => forest::sign(m),
        Kind::Rock
        | Kind::RiverRock
        | Kind::Sandstone
        | Kind::Basalt
        | Kind::Crag
        | Kind::Cobbles => {
            return crate::rocks::mesh(kind, extra);
        }
        Kind::Pine => {
            m.tube(Vec3::ZERO, Vec3::Y * 3., [0.24, 0.13], 0x925439, BARK, 8);
            for (i, col) in [0x277456, 0x459450, 0x72ad47, 0x95c14c]
                .into_iter()
                .enumerate()
            {
                let p = Vec3::Y * (0.68 + i as f32 * 0.68);
                m.tube(
                    p,
                    p + Vec3::Y * 1.78,
                    [1.34 - i as f32 * 0.215, 0.03],
                    col,
                    LEAF,
                    9,
                );
            }
        }
        Kind::Cube => m.block(
            Vec3::Y * 0.5,
            vec3(1. + extra as f32, 1., 1.),
            Quat::IDENTITY,
            0xc0c7da,
            SOLID,
        ),
        Kind::Cattails | Kind::Lavender => {
            let reeds = kind == Kind::Cattails;
            for i in 0..9 {
                let dir = Vec2::from_angle(i as f32 * 2.4);
                let base = at(dir * 0.16, 0.);
                let h = [0.72, 0.56, 0.65, 0.79][i % 4];
                let tip = at(
                    dir * (0.25 + 0.05 * (i % 3) as f32),
                    if reeds { h * 1.72 } else { h },
                );
                m.tube(base, tip, [0.024, 0.014], 0x508543, SOLID, 5);
                m.tube(
                    base,
                    at(dir * 0.49, h * if reeds { 1.3 } else { 0.6 }),
                    [0.065, 0.004],
                    if i % 2 == 0 { 0x87bb39 } else { 0x449547 },
                    LEAF,
                    5,
                );
                if reeds {
                    if i % 2 == 0 {
                        m.tube(
                            tip - Vec3::Y * 0.15,
                            tip + Vec3::Y * 0.13,
                            [0.062, 0.052],
                            0x994827,
                            BARK,
                            7,
                        );
                    }
                } else {
                    for j in 0..3 {
                        m.oval(
                            tip + Vec3::Y * (j as f32 * 0.055),
                            Vec3::splat(0.071 - j as f32 * 0.012),
                            [0x7143ae, 0xa169e6, 0xe1baff][j],
                            PETAL,
                        );
                    }
                }
            }
        }
        Kind::BerryBush => {
            m.oval(Vec3::Y * 0.55, vec3(0.59, 0.49, 0.59), 0x74b93d, LEAF);
            for i in 0..7 {
                let d = Vec2::from_angle(i as f32 * TAU / 7.);
                let p = at(d * 0.49, 0.34 + 0.12 * (i % 3) as f32);
                m.oval(
                    p,
                    vec3(0.39, 0.35, 0.39),
                    [0x26764b, 0x459647, 0x68ad39][i % 3],
                    LEAF,
                );
                for offset in [-0.07, 0.06] {
                    m.oval(
                        p + at(d * 0.29 + d.perp() * offset, 0.23 + offset * 0.4),
                        Vec3::splat(0.079),
                        0xed3554,
                        PETAL,
                    );
                }
            }
        }
        Kind::Stump => {
            m.tube(Vec3::ZERO, Vec3::Y * 0.68, [0.5, 0.39], 0x80462d, BARK, 11);
            for i in 0..6 {
                let d = Vec2::from_angle(i as f32 * TAU / 6.);
                m.tube(
                    at(d * 0.32, 0.35),
                    at(d * 0.65, 0.04),
                    [0.15, 0.05],
                    0x995733,
                    BARK,
                    6,
                );
            }
            for (i, c) in [0xf3bd74, 0xc58245, 0xf3bd74, 0xb87540]
                .into_iter()
                .enumerate()
            {
                let p = Vec3::Y * (0.68 + i as f32 * 0.006);
                m.tube(
                    p,
                    p + Vec3::Y * 0.006,
                    [0.34 - i as f32 * 0.09; 2],
                    c,
                    SOLID,
                    11,
                );
            }
        }
        Kind::Mushroom => {
            m.tube(
                Vec3::ZERO,
                Vec3::Y * 0.56,
                [0.19, 0.135],
                0xffedc4,
                SOLID,
                8,
            );
            m.oval(Vec3::Y * 0.58, vec3(0.48, 0.33, 0.48), 0xff4832, PETAL);
            for i in 0..6 {
                m.oval(
                    at(Vec2::from_angle(i as f32 * TAU / 6.) * 0.33, 0.8),
                    Vec3::splat(0.081),
                    0xffefcf,
                    PETAL,
                );
            }
            m.oval(Vec3::Y * 0.90, Vec3::splat(0.092), 0xffefcf, PETAL);
        }
        Kind::Wall
        | Kind::WindowWall
        | Kind::Door
        | Kind::Roof
        | Kind::Fence
        | Kind::Tent
        | Kind::Campfire
        | Kind::CampLog
        | Kind::Firewood => return crate::camp::mesh(kind, extra),
        Kind::Pillar
        | Kind::Statue
        | Kind::Shrine
        | Kind::Windmill
        | Kind::Gravestone
        | Kind::StoneWall
        | Kind::BrickWall
        | Kind::Stairs
        | Kind::WindowBox
        | Kind::Well
        | Kind::Bench
        | Kind::Table
        | Kind::Barrel
        | Kind::Crate
        | Kind::Lantern
        | Kind::StreetLamp
        | Kind::MarketStall
        | Kind::Cart
        | Kind::Pumpkin
        | Kind::Crops
        | Kind::Swing
        | Kind::PicnicCloth
        | Kind::Fountain
        | Kind::Lighthouse
        | Kind::Boat
        | Kind::Dock
        | Kind::Pier
        | Kind::PondBridge => return crate::camp::mesh(kind, extra),
        Kind::TallGrass
        | Kind::Fern
        | Kind::Sunflower
        | Kind::Cactus
        | Kind::Palm
        | Kind::AutumnTree
        | Kind::BlossomTree => crate::garden::plant(m, kind),
        Kind::Imported(_) => unreachable!("imported meshes come from the level"),
    }
    std::mem::take(m).finish()
}

fn high_path(m: &mut Batch, r: &mut Rng) {
    use crate::level::path_height;
    // The seams at the two changes of grade land on plank boundaries.
    for i in -12..12 {
        let x = (i as f32 + 0.5) * 0.25;
        let delta = path_height(x + 0.125) - path_height(x - 0.125);
        let rot = Quat::from_rotation_z(delta.atan2(0.25));
        let top = vec3(x, path_height(x), 0.);
        m.block(
            top - rot * Vec3::Y * 0.064,
            vec3(delta.hypot(0.25) - 0.011, 0.128, r.range(1.63, 1.73)),
            rot,
            r.pick(&[0xc28b54, 0xe3aa64, 0xd39856, 0xefbc77]),
            WOOD,
        );
        for side in [-1., 1.] {
            m.oval(
                top + Vec3::Z * side * 0.67,
                Vec3::splat(0.025),
                0x653a32,
                SOLID,
            );
        }
    }
    for side in [-1., 1.] {
        let z = side * 0.78;
        let mut last = None;
        for x in [-2.87, -1.5, 0., 1.5, 2.87] {
            let foot = vec3(x, path_height(x) - 0.17, z);
            let top = foot + Vec3::Y * 0.69;
            m.tube(foot, top, [0.082, 0.075], 0x875338, BARK, 7);
            m.tube(
                top - Vec3::Y * 0.11,
                top - Vec3::Y * 0.045,
                [0.091; 2],
                0xf1c27c,
                WOOD,
                7,
            );
            if let Some((a, b)) = last {
                m.tube(a, foot, [0.085; 2], 0x794731, WOOD, 6);
                let start: Vec3 = b;
                let mid = start.lerp(top, 0.5) - Vec3::Y * 0.21;
                for (u, v) in [(start - Vec3::Y * 0.08, mid), (mid, top - Vec3::Y * 0.08)] {
                    m.tube(u, v, [0.032; 2], 0xbb814e, WOOD, 5);
                }
            }
            last = Some((foot, top));
        }
    }
}

// Split the cliff into strata with chipped corners, tilted faces and a
// bevel catching the light. The cap remains level for walking.
fn ledge(m: &mut Batch, r: &mut Rng, center: Vec3, radii: Vec3, moss: bool) {
    let outline = [
        (-1., -0.63),
        (-0.74, -1.),
        (0.53, -1.),
        (0.96, -0.79),
        (1., 0.46),
        (0.74, 0.97),
        (0.14, 1.),
        (-0.62, 0.96),
        (-0.98, 0.68),
    ];
    let base = rgb(r.pick(&[0x747b82, 0x89908c, 0x85848a, 0x70757e, 0x92968d]));
    let cap = if moss {
        rgb(r.pick(&[0x82b344, 0x97be4a, 0x89b74b]))
    } else {
        base * 1.10
    };
    let rim = outline.map(|(x, z)| {
        let p = vec3(x, 0., z) * r.range(0.97, 1.045);
        let lip = r.range(0.41, 0.81);
        [p * 0.94 - Vec3::Y, p + Vec3::Y * lip, p * 0.86 + Vec3::Y].map(|v| center + v * radii)
    });
    let y = Vec3::Y * radii.y;
    for i in 0..rim.len() {
        let a = rim[i];
        let b = rim[(i + 1) % rim.len()];
        for j in 0..2 {
            let n = (a[j + 1] - a[j]).cross(b[j] - a[j]).normalize();
            let c = if j == 1 {
                cap
            } else {
                base * r.range(0.82, 1.07)
            };
            m.face([a[j], a[j + 1], b[j + 1], b[j]], n, c, SOLID);
        }
        m.tri([center + y, b[2], a[2]], Vec3::Y, cap, SOLID, [0.; 3]);
        m.tri(
            [center - y, a[0], b[0]],
            -Vec3::Y,
            base * 0.72,
            SOLID,
            [0.; 3],
        );
    }
}

fn ivy(m: &mut Batch, r: &mut Rng, p: Vec3) {
    let count = r.range(3., 9.) as usize;
    for i in 0..count {
        let size = 1. - 0.57 * i as f32 / count as f32;
        m.oval(
            p + vec3(r.range(-0.048, 0.048), -0.084 * i as f32, 0.),
            vec3(0.094, 0.115, 0.053) * size,
            r.pick(&[0x548944, 0x7eb03c, 0x9bca4e]),
            LEAF,
        );
    }
}

fn arch(m: &mut Batch, r: &mut Rng, cave: bool) {
    for s in [-1., 1.] {
        if !cave && s > 0. {
            continue;
        }
        for i in 0..4 {
            let w = r.range(0.48, 0.61);
            let d = r.range(1.24, 1.46);
            ledge(
                m,
                r,
                vec3(s * 1.68, 0.16 + i as f32 * 0.54, 0.),
                vec3(w, 0.335, d),
                i == 0,
            );
        }
        for z in [-1., 1.] {
            let p = vec2(1.67 * s, 1.16 * z);
            land::boulder(m, p, 0.45, r);
            land::boulder(m, vec2(2.04 * s, 0.62 * z), 0.62, r);
            let haunch = vec3(s * 1.48, 1.88, z * 0.68);
            ledge(m, r, haunch, vec3(0.67, 0.32, 0.82), false);
            for _ in 0..5 {
                let v = p + r.disc(0.42);
                land::tuft(m, r, v, |_| 0.);
            }
        }
    }
    ledge(m, r, vec3(0., 2.08, 0.), vec3(2.26, 0.18, 1.53), false);
    ledge(m, r, vec3(0., 2.285, 0.), vec3(2.27, 0.115, 1.49), true);
    for _ in 0..45 {
        let p = vec2(r.range(-1.83, 1.83), r.range(-1.08, 1.08));
        if p.y.abs() > 0.68 || p.x.abs() > 1.53 {
            land::tuft(m, r, p, |_| 2.4);
            if r.unit() < 0.37 {
                land::wildflower(m, r, at(p, 2.4), 0xffcf57);
            }
        }
    }
    for x in [-1.76, -1.58, -1.34, -0.79, 0.5, 1.29, 1.46, 1.68] {
        ivy(
            m,
            r,
            vec3(x, 2.37, if x.abs() > 1.55 { 1.41 } else { 1.50 }),
        );
    }
}

fn waterfall(m: &mut Batch, r: &mut Rng) {
    for i in 0..5 {
        let width = r.range(1.58, 1.83);
        ledge(
            m,
            r,
            vec3(0., 0.16 + i as f32 * 0.604, -0.86),
            vec3(width, 0.39, 0.81),
            i == 4,
        );
    }
    for s in [-1., 1.] {
        for i in 0..5 {
            let center = vec3(
                s * (1.71 - i as f32 * 0.085),
                0.14 + i as f32 * 0.64,
                -0.24 - i as f32 * 0.13,
            );
            let w = r.range(0.42, 0.65);
            ledge(m, r, center, vec3(w, 0.43, 0.84), i == 0 || i >= 3);
            if i >= 3 {
                ivy(m, r, center + vec3(s * 0.05, 0.38, 0.835));
            }
        }
        for _ in 0..13 {
            let p = vec2(s * r.range(1.19, 1.62), r.range(-1.23, -0.3));
            land::tuft(m, r, p, |_| 3.13);
        }
        for _ in 0..5 {
            let p = vec2(s * r.range(1.44, 2.07), r.range(0.26, 1.32));
            land::boulder(m, p, r.range(0.2, 0.54), r);
        }
    }
    // Continuous flow coordinate from the feeder stream over the curved
    // lip and out into the plunge pool. Offset the lanes along the drop.
    let profile = [
        (-1.55, 3.01, 0.),
        (-0.28, 3.01, 1.27),
        (-0.02, 2.97, 1.53),
        (0.16, 2.81, 1.78),
        (0.27, 2.49, 2.12),
        (0.38, 1.80, 2.82),
        (0.49, 0.88, 3.75),
        (0.57, 0.18, 4.46),
        (0.66, -0.08, 4.75),
    ];
    for i in 0..=32 {
        let u = i as f32 / 16. - 1.;
        let jitter = r.range(-0.064, 0.064);
        for (j, &(z, y, flow)) in profile.iter().enumerate() {
            let drop = (flow / 4.75_f32).powi(2);
            let point = vec3(
                u * (1.035 + drop * 0.21),
                y + jitter * 0.15,
                z + drop * jitter + 0.047 * (u * 11.).sin(),
            );
            let normal = Vec3::Y
                .lerp(Vec3::Z, ((flow - 1.25) * 1.5).clamp(0., 1.))
                .normalize();
            let k = m.vertex(point, normal, Vec3::ONE, CASCADE, flow);
            if i > 0 && j > 0 {
                let a = k - profile.len() as u32;
                m.quad(a - 1, a, k, k - 1);
            }
        }
    }
    for i in 0..42 {
        let x = r.range(-1.29, 1.29);
        let p = vec3(x, r.range(0.025, 0.115), r.range(0.54, 0.91));
        let size = r.range(0.11, 0.30);
        m.oval(p, vec3(1., 0.67, 0.94) * size, 0xe1fff0, FOAM);
        let seed = i as f32 / 42.;
        let a = Vec3::X * r.range(0.012, 0.034);
        let b = Vec3::Y * r.range(0.019, 0.046);
        let ids = [-a - b, a - b, a + b, -a + b]
            .map(|d| m.vertex(p + d, Vec3::Y, Vec3::ONE, SPRAY, seed));
        m.quad(ids[0], ids[1], ids[2], ids[3]);
    }
}
