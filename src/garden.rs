//! Garden plants, crops and three ornamental trees.
use crate::{
    camp::{Build, Crop, DARK},
    forest::{branch, crown, crown_of},
    geometry::*,
    land,
    level::Kind,
    village::{bloom, cube, darken},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const STEM: u32 = 0x4f8a3a;
const SOIL: u32 = 0x6e4430;

pub fn plant(m: &mut Batch, kind: Kind) {
    match kind {
        Kind::TallGrass => tall_grass(m),
        Kind::Fern => fern(m),
        Kind::Sunflower => sunflowers(m),
        Kind::Cactus => cactus(m),
        Kind::Palm => palm(m),
        Kind::AutumnTree => autumn_tree(m),
        Kind::BlossomTree => blossom_tree(m),
        _ => unreachable!("{kind:?} is not a garden plant"),
    }
}

/// A single swaying blade. Weight 1 at the tip lets wind and the player bend it.
fn blade(m: &mut Batch, root: Vec3, tip: Vec3, width: f32, col: Vec3) {
    let lean = (tip - root).xz();
    let side = if lean.length() > 0.001 {
        at(lean.normalize().perp(), 0.)
    } else {
        Vec3::X
    } * width;
    let side = (side + Vec3::X * width * 0.5).normalize() * width;
    m.tri(
        [root - side, root + side, tip],
        Vec3::Y,
        col,
        GRASS,
        [0., 0., 1.],
    );
}

/// A grain head that moves with its stalk.
fn seed_head(m: &mut Batch, root: Vec3, tip: Vec3, length: f32, width: f32, col: Vec3) {
    let dir = (tip - root).normalize();
    let side = dir.cross(Vec3::Z).normalize_or(Vec3::X) * width;
    let h = tip.y - root.y;
    let weight = |p: Vec3| ((p.y - root.y) / h).clamp(0., 1.);
    let points = [
        tip - dir * length,
        tip - dir * length * 0.5 - side,
        tip + dir * 0.02,
        tip - dir * length * 0.5 + side,
    ];
    let ids = points.map(|p| m.vertex(p, Vec3::Y, col, GRASS, weight(p)));
    m.quad(ids[0], ids[1], ids[2], ids[3]);
}

fn tall_grass(m: &mut Batch) {
    let mut r = Rng(0x7a11);
    let greens = [0x88b941, 0x6dad3d, 0x4c883a, 0xb9d950, 0x68a13e, 0x9fc94a];
    for i in 0..34 {
        let d = Vec2::from_angle(i as f32 * 2.399 + r.range(-0.2, 0.2));
        let root = at(d * r.range(0., 0.26), -0.02);
        let height = r.range(0.55, 1.12);
        let tip = root + at(d * r.range(0.12, 0.5) * height, height);
        let golden = i % 5 == 0;
        let col = rgb(if golden {
            r.pick(&[0xd9c26b, 0xc8c46a])
        } else {
            r.pick(&greens)
        });
        blade(m, root, tip, r.range(0.03, 0.045), col);
        if i % 4 == 0 {
            seed_head(
                m,
                root,
                tip,
                0.2,
                0.035,
                rgb(r.pick(&[0xe0c77a, 0xd2b25e, 0xc9a85a])),
            );
        }
    }
    for k in 0..3 {
        let d = Vec2::from_angle(k as f32 * 2.1 + 0.4) * 0.2;
        let root = at(d, 0.);
        let tip = root + at(d * 0.3, r.range(0.4, 0.62));
        blade(m, root, tip, 0.012, rgb(STEM));
        bloom(m, tip, [0xfffce0, 0xffd839, 0xb1a1ff][k], 0.06);
    }
}

fn fern(m: &mut Batch) {
    let mut r = Rng(0xfe27);
    let greens = [0x5fae4a, 0x77c04f, 0x4c9a45, 0x6db347];
    let fronds = 11;
    for k in 0..fronds {
        let a = k as f32 * TAU / fronds as f32 + r.range(-0.15, 0.15);
        let dir = at(Vec2::from_angle(a), 0.);
        let side = dir.cross(Vec3::Y);
        let length = r.range(0.72, 0.98);
        let lift = r.range(0.5, 0.68);
        let path = |t: f32| {
            dir * length * t + Vec3::Y * (lift * (PI * t * 0.88).sin() * (1. - 0.3 * t) - 0.05 * t)
        };
        let col = rgb(r.pick(&greens));
        let steps = 12;
        for j in 0..steps {
            let (t0, t1) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
            m.tube(
                path(t0),
                path(t1),
                [0.02 * (1. - t0 * 0.7), 0.02 * (1. - t1 * 0.7)],
                0x6a9a3c,
                SOLID,
                4,
            );
            if j == 0 {
                continue;
            }
            let p = path(t0);
            let along = (path(t1) - p).normalize();
            let size = 0.26 * (1. - t0).powf(0.6) + 0.05;
            for s in [-1., 1.] {
                let out = (side * s * 0.92 - Vec3::Y * 0.2 + along * 0.22).normalize();
                let tip = p + out * size;
                let mid = p.lerp(tip, 0.42);
                let w = along * size * 0.42;
                let shade = col * r.range(0.9, 1.15);
                m.face([p, mid + w, tip, mid - w], Vec3::Y, shade, LEAF);
            }
        }
    }
    // Two fiddleheads uncurling at the center.
    for (k, s) in [(0, 1.), (1, -1.)] {
        let base = vec3(s * 0.06, 0., 0.04 * k as f32);
        let mut p = base;
        for j in 0..5 {
            let a = j as f32 * 0.7;
            let next = p + vec3(
                s * 0.03 * a.sin(),
                0.07 * (1. - j as f32 * 0.18),
                0.02 * a.cos(),
            );
            m.tube(p, next, [0.02, 0.018], 0x7bb34a, SOLID, 4);
            p = next;
        }
        m.oval(p, Vec3::splat(0.035), 0x8cc45a, LEAF);
    }
}

fn sunflowers(m: &mut Batch) {
    let mut r = Rng(0x5011);
    for (x, z, h, turn) in [
        (-0.18, 0.06, 1.55, -0.25),
        (0.16, -0.12, 2.05, 0.15),
        (0.32, 0.22, 1.25, 0.45),
    ] {
        let base = vec3(x, 0., z);
        let bend = vec3(r.range(-0.08, 0.08), 0., 0.06);
        let stem = |t: f32| base + Vec3::Y * h * t + bend * t * t;
        for j in 0..6 {
            let (t0, t1) = (j as f32 / 6., (j + 1) as f32 / 6.);
            m.tube(
                stem(t0),
                stem(t1),
                [0.045 - t0 * 0.015, 0.045 - t1 * 0.015],
                0x5f9a3c,
                SOLID,
                6,
            );
        }
        for (k, t) in [0.25, 0.42, 0.6, 0.76].into_iter().enumerate() {
            let s = if k % 2 == 0 { 1. } else { -1. };
            let p = stem(t);
            let out = vec3(s * 0.85, 0.15, r.range(-0.3, 0.5)).normalize();
            let size = 0.34 - t * 0.12;
            let tip = p + out * size - Vec3::Y * 0.08;
            let mid = p.lerp(tip, 0.45) + Vec3::Y * 0.03;
            let w = out.cross(Vec3::Y).normalize() * size * 0.32;
            m.face(
                [p, mid + w, tip, mid - w],
                Vec3::Y,
                rgb(r.pick(&[0x5fa83f, 0x4f9a45, 0x6db347])),
                LEAF,
            );
        }
        let center = stem(1.) + Vec3::Y * 0.04;
        let face = Quat::from_rotation_y(turn) * vec3(0., 0.42, 1.).normalize();
        let u = face.cross(Vec3::Y).normalize();
        let v = u.cross(face);
        let scale = 0.8 + h * 0.12;
        m.tube(
            center - face * 0.07,
            center - face * 0.01,
            [0.1 * scale, 0.15 * scale],
            0x5f9a3c,
            SOLID,
            10,
        );
        for (ring, count, inner, outer, cols) in [
            (0, 13, 0.12, 0.33, [0xf0a415, 0xe8961a]),
            (1, 13, 0.12, 0.36, [0xffcf19, 0xffd93d]),
        ] {
            for i in 0..count {
                let a = (i as f32 + ring as f32 * 0.5) * TAU / count as f32;
                let d = u * a.cos() + v * a.sin();
                let across = u * -a.sin() + v * a.cos();
                let p0 = center + d * inner * scale + face * (0.01 * ring as f32 - 0.02);
                let p1 = center + d * outer * scale + face * (0.03 - 0.03 * ring as f32);
                let mid = p0.lerp(p1, 0.5);
                let w = across * 0.05 * scale;
                m.face([p0, mid + w, p1, mid - w], face, rgb(cols[i % 2]), PETAL);
            }
        }
        m.tube(
            center,
            center + face * 0.03,
            [0.15 * scale, 0.14 * scale],
            0x6b3f22,
            SOLID,
            14,
        );
        for i in 0..14 {
            let a = i as f32 * 2.399;
            let rad = 0.11 * scale * ((i as f32 + 0.5) / 14.).sqrt();
            let p = center + face * 0.035 + (u * a.cos() + v * a.sin()) * rad;
            m.oval(p, Vec3::splat(0.014), 0x8a5a2e, SOLID);
        }
        m.oval(center + face * 0.04, Vec3::splat(0.03), 0x4a2a18, SOLID);
    }
    for _ in 0..6 {
        let p = r.disc(0.5);
        land::tuft(m, &mut r, p, |_| 0.);
    }
}

/// A ribbed gourd built like a squashed sphere with grooves between lobes.
pub fn gourd(m: &mut Batch, base: Vec3, radius: f32, height: f32, col: u32) {
    let (sectors, rings, ribs) = (32u32, 9u32, 8.);
    let center = base + Vec3::Y * height * 0.5;
    let first = m.next_index();
    let c = rgb(col);
    for j in 0..=rings {
        let phi = PI * (j as f32 / rings as f32 - 0.5);
        let (y, xz) = phi.sin_cos();
        for i in 0..sectors {
            let theta = TAU * i as f32 / sectors as f32;
            let groove = (0.5 - 0.5 * (ribs * theta).cos()).powf(2.);
            let radial = 1. - 0.1 * groove;
            let dimple = (1. - xz).powi(2) * 0.4 * y.signum();
            let d = vec3(
                theta.cos() * xz * radial,
                y - dimple,
                theta.sin() * xz * radial,
            );
            let p = center + d * vec3(radius, height * 0.5, radius);
            let n = (vec3(theta.cos() * xz, y * 1.4, theta.sin() * xz)).normalize();
            let shade = 1.04 - 0.2 * groove;
            let k = m.vertex(p, n, c * shade, SOLID, 0.);
            if j > 0 {
                let next = first + j * sectors + (i + 1) % sectors;
                m.quad(k - sectors, k, next, next - sectors);
            }
        }
    }
}

pub fn pumpkin_patch(m: &mut Batch) {
    let mut r = Rng(0x9c41);
    let leaves = [0x4f9a45, 0x6db347, 0x3f8247];
    // A vine wanders between the fruit, with broad leaves lying on the ground.
    let vine = [
        vec3(-0.85, 0.03, 0.2),
        vec3(-0.5, 0.04, 0.42),
        vec3(-0.1, 0.05, 0.38),
        vec3(0.3, 0.04, 0.3),
        vec3(0.62, 0.04, 0.1),
        vec3(0.85, 0.03, -0.3),
    ];
    for pair in vine.windows(2) {
        m.tube(pair[0], pair[1], [0.022, 0.02], 0x5a8a34, SOLID, 5);
    }
    for (i, p) in [
        vec3(-0.75, 0.06, -0.1),
        vec3(-0.35, 0.07, 0.66),
        vec3(0.15, 0.06, 0.62),
        vec3(0.75, 0.06, 0.42),
        vec3(0.62, 0.07, -0.42),
        vec3(-0.2, 0.08, -0.55),
    ]
    .into_iter()
    .enumerate()
    {
        let s = r.range(0.2, 0.28);
        m.oval(p, vec3(s, 0.06, s * 0.85), leaves[i % 3], LEAF);
        m.oval(
            p + vec3(0.05, 0.04, -0.03),
            vec3(s * 0.6, 0.05, s * 0.5),
            darken(leaves[i % 3], 1.12),
            LEAF,
        );
    }
    for (p, rad, h, col) in [
        (vec3(0., 0., 0.), 0.44, 0.36, 0xf08a24),
        (vec3(0.6, 0., 0.32), 0.28, 0.24, 0xe8781c),
        (vec3(-0.55, 0., 0.42), 0.24, 0.2, 0xf4b13a),
    ] {
        gourd(m, p - Vec3::Y * 0.02, rad, h, col);
        let top = p + Vec3::Y * (h - 0.05);
        m.tube(
            top,
            top + vec3(0.03, h * 0.35, 0.02),
            [rad * 0.12, rad * 0.08],
            0x6b6a35,
            SOLID,
            6,
        );
    }
    // Curling tendrils.
    for start in [vec3(-0.3, 0.05, 0.4), vec3(0.45, 0.05, 0.22)] {
        let mut p = start;
        for j in 0..7 {
            let a = j as f32 * 1.1;
            let next = p + vec3(a.cos() * 0.05, 0.035, a.sin() * 0.05);
            m.tube(p, next, [0.008; 2], 0x7bb34a, SOLID, 4);
            p = next;
        }
    }
    for _ in 0..8 {
        let p = r.disc(0.95);
        if p.length() > 0.5 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}

pub fn crops(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0xc409);
    let (start, end) = (posts[0], *posts.last().unwrap());
    let half = b.depth * 0.5;
    let rows = (b.depth / 0.5).round().max(1.) as usize;
    let pitch = b.depth / rows as f32;
    let bordered = b.crop != Crop::Wheat;
    cube(
        m,
        vec3(start, -0.14, -half),
        vec3(end, 0.04, half),
        SOIL,
        SOLID,
    );
    for k in 0..rows {
        let z = -half + pitch * (k as f32 + 0.5);
        m.block(
            vec3((start + end) * 0.5, 0.03, z),
            vec3(end - start - 0.08, 0.17, 0.17),
            Quat::from_rotation_x(PI / 4.),
            0x8a573a,
            SOLID,
        );
        let spacing = match b.crop {
            Crop::Wheat => 0.13,
            Crop::Cabbage => 0.42,
            Crop::Carrot => 0.2,
        };
        let count = ((end - start - 0.12) / spacing).floor().max(1.) as usize;
        let step = (end - start - 0.12) / count as f32;
        for i in 0..count {
            let x = start + 0.06 + step * (i as f32 + 0.5) + r.range(-0.02, 0.02);
            let p = vec3(x, 0.13, z + r.range(-0.03, 0.03));
            match b.crop {
                Crop::Wheat => {
                    for _ in 0..3 {
                        let root = p + vec3(r.range(-0.04, 0.04), -0.04, r.range(-0.05, 0.05));
                        let h = r.range(0.72, 0.92);
                        let tip = root + vec3(r.range(-0.08, 0.08), h, r.range(-0.04, 0.08));
                        let col = rgb(r.pick(&[0xe0b54a, 0xd9a73e, 0xc9b25a, 0xe8c35a]));
                        blade(m, root, tip, 0.022, col);
                        seed_head(
                            m,
                            root,
                            tip,
                            0.2,
                            0.04,
                            rgb(r.pick(&[0xf0c95a, 0xe6b64c, 0xdcae48])),
                        );
                    }
                    let leaf = p + vec3(r.range(-0.05, 0.05), 0.32, 0.);
                    blade(
                        m,
                        p - Vec3::Y * 0.04,
                        leaf + vec3(0.12, 0., 0.04),
                        0.03,
                        rgb(0x9fb84a),
                    );
                }
                Crop::Cabbage => {
                    m.oval(p + Vec3::Y * 0.1, vec3(0.13, 0.12, 0.13), 0xc8e690, LEAF);
                    for j in 0..6 {
                        let d = Vec2::from_angle(j as f32 * TAU / 6. + r.range(0., 0.5));
                        m.oval(
                            p + at(d * 0.13, 0.05),
                            vec3(0.12, 0.07, 0.12),
                            r.pick(&[0x6fb04a, 0x8cc45a, 0x5a9a42]),
                            LEAF,
                        );
                    }
                }
                Crop::Carrot => {
                    m.oval(
                        p + vec3(0., 0.03, 0.03),
                        vec3(0.065, 0.06, 0.065),
                        0xf08a2c,
                        SOLID,
                    );
                    for j in 0..7 {
                        let d = Vec2::from_angle(j as f32 * TAU / 7. + r.range(0., 0.8));
                        let tip = p + at(d * r.range(0.1, 0.18), r.range(0.28, 0.42));
                        blade(
                            m,
                            p,
                            tip,
                            0.04,
                            rgb(r.pick(&[0x7cc043, 0x6db347, 0x8fcc5a])),
                        );
                        m.oval(
                            tip,
                            vec3(0.06, 0.035, 0.06),
                            r.pick(&[0x86c64a, 0x9fd25a]),
                            LEAF,
                        );
                    }
                }
            }
        }
    }
    if bordered {
        let col = 0x8a5a36;
        for s in [-1., 1.] {
            for pair in posts.windows(2) {
                cube(
                    m,
                    vec3(pair[0], -0.06, s * half - 0.03),
                    vec3(pair[1], 0.18, s * half + 0.03),
                    col,
                    WOOD,
                );
            }
        }
        for (x, on) in [(start, b.left), (end, b.right)] {
            if on {
                cube(
                    m,
                    vec3(x - 0.03, -0.06, -half),
                    vec3(x + 0.03, 0.18, half),
                    col,
                    WOOD,
                );
            }
        }
        for &x in posts {
            for s in [-1., 1.] {
                cube(
                    m,
                    vec3(x - 0.045, -0.06, s * half - 0.045),
                    vec3(x + 0.045, 0.24, s * half + 0.045),
                    DARK,
                    WOOD,
                );
            }
        }
    }
}

fn ribbed(m: &mut Batch, a: Vec3, b: Vec3, r0: f32, r1: f32) {
    crate::village::fluted(m, a, b, [r0, r1], 10, [0x5e9e4a, 0x47863f], SOLID);
}

fn spines(m: &mut Batch, a: Vec3, b: Vec3, radius: f32) {
    let axis = (b - a).normalize();
    let u = axis.cross(Vec3::Z).normalize_or(Vec3::X);
    let v = axis.cross(u);
    let n = (a.distance(b) / 0.16) as usize;
    for j in 0..n {
        for k in 0..5 {
            let ang = TAU * (k as f32 * 2. + (j % 2) as f32) / 10.;
            let d = u * ang.sin() + v * ang.cos();
            let p = a.lerp(b, (j as f32 + 0.5) / n as f32) + d * radius;
            m.tri(
                [p, p + d * 0.05 + axis * 0.015, p + axis * 0.03],
                d,
                rgb(0xf5f1d8),
                SOLID,
                [0.; 3],
            );
        }
    }
}

fn cactus(m: &mut Batch) {
    let mut r = Rng(0xcac7);
    m.ellipsoid(
        Vec3::Y * -0.02,
        vec3(0.62, 0.08, 0.55),
        rgb(0xe2c28a),
        SOLID,
        12,
        5,
    );
    let top = Vec3::Y * 2.1;
    ribbed(m, Vec3::ZERO, top, 0.27, 0.25);
    m.ellipsoid(top, vec3(0.25, 0.18, 0.25), rgb(0x5e9e4a), SOLID, 10, 6);
    spines(m, Vec3::Y * 0.1, top, 0.27);
    for (s, y, h) in [(1., 0.92, 0.72), (-1., 1.28, 0.58)] {
        let elbow = vec3(s * 0.52, y + 0.06, 0.);
        m.tube(
            vec3(s * 0.15, y, 0.),
            elbow,
            [0.15, 0.15],
            0x528f44,
            SOLID,
            10,
        );
        m.ellipsoid(elbow, Vec3::splat(0.155), rgb(0x528f44), SOLID, 10, 6);
        let tip = elbow + vec3(s * 0.04, h, 0.);
        ribbed(m, elbow, tip, 0.155, 0.145);
        m.ellipsoid(tip, vec3(0.145, 0.11, 0.145), rgb(0x5e9e4a), SOLID, 10, 6);
        spines(m, elbow + Vec3::Y * 0.1, tip, 0.155);
        bloom(m, tip + Vec3::Y * 0.11, 0xff6f9a, 0.07);
    }
    for k in 0..3 {
        let a = k as f32 * TAU / 3. + 0.3;
        let p = top + at(Vec2::from_angle(a) * 0.12, 0.12);
        for j in 0..5 {
            let d = Vec2::from_angle(j as f32 * TAU / 5.) * 0.045;
            m.oval(p + at(d, 0.02), vec3(0.04, 0.025, 0.04), 0xff6f9a, PETAL);
        }
        m.oval(p + Vec3::Y * 0.04, Vec3::splat(0.025), 0xffd839, PETAL);
    }
    // A prickly pear at the foot.
    for (p, s) in [
        (vec3(0.46, 0.18, 0.36), 1.),
        (vec3(0.6, 0.42, 0.34), 0.8),
        (vec3(0.36, 0.44, 0.4), 0.75),
    ] {
        m.oval(p, vec3(0.15, 0.19, 0.05) * s, 0x6fa84e, SOLID);
        m.oval(p + Vec3::Y * 0.2 * s, Vec3::splat(0.04), 0xd6336c, SOLID);
    }
    for _ in 0..7 {
        let p = r.disc(0.6);
        land::pebble(m, &mut r, at(p, 0.03));
    }
}

fn palm(m: &mut Batch) {
    let mut r = Rng(0x9a1f);
    let height = 4.6;
    let spine = |t: f32| vec3(1.1 * t.powf(1.8), t * height, 0.12 * t * t);
    m.tube(
        Vec3::Y * -0.05,
        Vec3::Y * 0.32,
        [0.36, 0.22],
        0x8a6747,
        BARK,
        9,
    );
    let n = 13;
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let w = 1. - 0.3 * t0;
        let col = if i % 2 == 0 { 0x9b7653 } else { 0x86643f };
        m.tube(spine(t0), spine(t1), [0.19 * w, 0.24 * w], col, BARK, 9);
    }
    let crown_at = spine(1.);
    m.oval(crown_at, vec3(0.26, 0.2, 0.26), 0x7a6a3a, BARK);
    for k in 0..4 {
        let d = Vec2::from_angle(k as f32 * TAU / 4. + 0.4) * 0.17;
        m.oval(crown_at + at(d, -0.2), Vec3::splat(0.12), 0x6b4a2b, SOLID);
    }
    let fronds = 11;
    for k in 0..fronds {
        let a = k as f32 * TAU / fronds as f32 + r.range(-0.12, 0.12);
        let dir = at(Vec2::from_angle(a), 0.);
        let side = dir.cross(Vec3::Y);
        let old = k % 5 == 2;
        let length = r.range(1.8, 2.25);
        let arch = if old { 0.1 } else { r.range(0.35, 0.55) };
        let droop = if old { 1.5 } else { 1.0 };
        let path = |t: f32| {
            crown_at + dir * length * t + Vec3::Y * (arch * (PI * t).sin() - droop * t * t)
        };
        let greens: &[u32] = if old {
            &[0xb5b44a, 0xc4a94a]
        } else {
            &[0x6db347, 0x86c64a, 0x5fae4a]
        };
        let col = rgb(r.pick(greens));
        let steps = 12;
        for j in 0..steps {
            let (t0, t1) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
            m.tube(
                path(t0),
                path(t1),
                [0.035 * (1. - t0 * 0.7), 0.035 * (1. - t1 * 0.7)],
                0x7a8a3a,
                LEAF,
                4,
            );
            if j == 0 {
                continue;
            }
            let p = path(t0);
            let along = (path(t1) - p).normalize();
            let size = 0.62 * (1. - t0 * 0.6);
            for s in [-1., 1.] {
                for lean in [0.15, 0.45] {
                    let out = (side * s * 0.8 - Vec3::Y * (0.25 + lean) + along * 0.3).normalize();
                    let tip = p + out * size * (1.05 - lean * 0.5);
                    let mid = p.lerp(tip, 0.45);
                    let w = along * size * 0.2;
                    m.face(
                        [p, mid + w, tip, mid - w],
                        Vec3::Y,
                        col * r.range(0.9, 1.15),
                        LEAF,
                    );
                }
            }
        }
    }
    for _ in 0..6 {
        let p = r.disc(0.65);
        if p.length() > 0.35 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}

fn roots(m: &mut Batch, trunk: Vec3, radius: f32, bark: u32) {
    for i in 0..6 {
        let d = at(Vec2::from_angle(i as f32 * TAU / 6. + 0.3), 0.);
        m.tube(
            trunk + Vec3::Y * 0.45,
            d * radius * 2.3 - Vec3::Y * 0.1,
            [radius * 0.6, 0.05],
            bark,
            BARK,
            6,
        );
    }
}

fn fallen(m: &mut Batch, r: &mut Rng, count: usize, reach: (f32, f32), palette: &[u32], size: f32) {
    for _ in 0..count {
        let a = r.range(0., TAU);
        let p = at(
            Vec2::from_angle(a) * r.range(reach.0, reach.1),
            r.range(0.015, 0.04),
        );
        let d = at(Vec2::from_angle(r.range(0., TAU)), 0.) * size;
        let across = d.cross(Vec3::Y) * 0.6;
        m.face(
            [p - d, p + across, p + d, p - across],
            Vec3::Y,
            rgb(r.pick(palette)) * r.range(0.9, 1.08),
            SOLID,
        );
    }
}

fn autumn_tree(m: &mut Batch) {
    let mut r = Rng(0xa07);
    let bark = 0x7c4a34;
    roots(m, Vec3::ZERO, 0.36, bark);
    branch(
        m,
        &[
            (Vec3::Y * -0.15, 0.4),
            (vec3(0.08, 1.2, 0.), 0.32),
            (vec3(-0.05, 2.15, 0.), 0.27),
            (vec3(0.05, 2.7, -0.05), 0.2),
        ],
        bark,
    );
    let clumps = [
        (vec3(-1.3, 3.45, 0.15), vec3(1.2, 0.92, 1.05), 0xe0662b),
        (vec3(1.25, 3.62, -0.1), vec3(1.28, 0.98, 1.1), 0xd94a2a),
        (vec3(0.05, 4.42, -0.25), vec3(1.42, 1.08, 1.22), 0xf0a830),
        (vec3(-0.4, 3.4, 0.95), vec3(1.05, 0.8, 0.9), 0xe8823a),
        (vec3(0.75, 3.22, 0.85), vec3(1.0, 0.76, 0.88), 0xe8c13a),
        (vec3(0.15, 3.1, -1.0), vec3(1.1, 0.8, 0.9), 0xd94a2a),
        (vec3(-0.9, 4.1, -0.6), vec3(0.95, 0.75, 0.85), 0xe8c13a),
    ];
    for (c, _, _) in clumps {
        let fork = vec3(0., 2.2, 0.);
        let mid = fork.lerp(c, 0.55) + Vec3::Y * 0.2;
        branch(
            m,
            &[
                (fork, 0.2),
                (mid, 0.12),
                (c - (c - fork).normalize() * 0.5, 0.06),
            ],
            bark,
        );
    }
    for (c, radii, col) in clumps {
        crown(m, &mut r, c, radii, col, 40);
    }
    fallen(
        m,
        &mut r,
        90,
        (0.45, 2.4),
        &[0xe0662b, 0xd94a2a, 0xf0a830, 0xe8c13a],
        0.09,
    );
}

fn blossom_tree(m: &mut Batch) {
    let mut r = Rng(0xb105);
    let bark = 0x5f4038;
    roots(m, Vec3::ZERO, 0.32, bark);
    let trunk = [
        (Vec3::Y * -0.15, 0.34),
        (vec3(0.22, 0.9, 0.), 0.27),
        (vec3(0.05, 1.75, 0.), 0.23),
        (vec3(0.3, 2.35, 0.), 0.18),
    ];
    branch(m, &trunk, bark);
    let clumps = [
        (vec3(-1.95, 2.95, 0.2), vec3(1.1, 0.68, 0.95), 0xffa9c6),
        (vec3(2.05, 3.15, -0.1), vec3(1.15, 0.7, 1.0), 0xff8fb8),
        (vec3(0.35, 3.75, -0.3), vec3(1.35, 0.8, 1.15), 0xffc4d9),
        (vec3(-0.75, 3.45, 0.85), vec3(1.0, 0.62, 0.85), 0xf7b2d0),
        (vec3(1.05, 2.9, 0.95), vec3(0.95, 0.6, 0.85), 0xffa9c6),
        (vec3(-0.6, 3.7, -0.9), vec3(1.05, 0.65, 0.85), 0xff8fb8),
    ];
    for (c, _, _) in clumps {
        let fork = vec3(0.25, 2.2, 0.);
        let elbow = fork.lerp(c, 0.5) + vec3(0., -0.15, 0.) + at(r.disc(0.2), 0.);
        branch(
            m,
            &[
                (fork, 0.17),
                (elbow, 0.11),
                (c - (c - fork).normalize() * 0.45, 0.05),
            ],
            bark,
        );
    }
    for (c, radii, col) in clumps {
        crown_of(m, &mut r, c, radii, col, 34, PETAL);
        for _ in 0..10 {
            let y = r.range(-0.2, 1.);
            let d = at(Vec2::from_angle(r.range(0., TAU)) * (1. - y * y).sqrt(), y);
            m.oval(
                c + d * radii * 0.98,
                Vec3::splat(0.05),
                r.pick(&[0xfff0f5, 0xffe0ec, 0xffffff]),
                PETAL,
            );
        }
    }
    fallen(
        m,
        &mut r,
        70,
        (0.4, 2.6),
        &[0xffa9c6, 0xffc4d9, 0xfff0f5],
        0.045,
    );
}
