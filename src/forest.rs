use crate::{
    geometry::*,
    land::{BRIDGE_Z, TREE, bridge_height, creek},
    level::Species,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub fn branch(m: &mut Batch, path: &[(Vec3, f32)], color: u32) {
    for pair in path.windows(2) {
        let ((a, s), (b, t)) = (pair[0], pair[1]);
        m.tube(a, b, [s, t], color, BARK, 9);
        m.oval(b, vec3(t, t, t), color, BARK);
    }
}

// Overlapping crowns use smooth normals for the large clumps. The smaller
// leaf sprays inherit those normals, so they read as groups even in shade.
pub fn crown(m: &mut Batch, r: &mut Rng, p: Vec3, radii: Vec3, col: u32, detail: usize) {
    crown_of(m, r, p, radii, col, detail, LEAF);
}

/// A crown in another material, such as blossom petals.
pub fn crown_of(
    m: &mut Batch,
    r: &mut Rng,
    p: Vec3,
    radii: Vec3,
    col: u32,
    detail: usize,
    kind: f32,
) {
    let c = rgb(col);
    m.ellipsoid(p, radii, c, kind, 11, 8);
    for _ in 0..detail {
        let y = r.range(-0.88, 1.);
        let d = at(Vec2::from_angle(r.unit() * TAU) * (1. - y * y).sqrt(), y);
        let q = p + d * radii * 0.915;
        let s = r.range(0.115, 0.324) * radii;
        let color = c * r.range(0.84, 1.14);
        m.ellipsoid(q, s, color, kind, 6, 4);
        for _ in 0..5 {
            let origin = q + at(r.disc(s.x), r.range(-s.y, s.y));
            let size = r.range(0.088, 0.225);
            let dir = vec3(r.range(-1., 1.), r.range(-0.65, 0.75), 0.25).normalize() * size;
            let across = vec3(-dir.y, dir.x, -dir.z) * 0.45;
            let shade = color * r.range(1.03, 1.32);
            m.face(
                [origin - dir, origin + across, origin + dir, origin - across],
                d,
                shade,
                kind,
            );
        }
    }
}

// Build the entire skeleton before touching the foliage RNG. The live and
// leafless variants share every root, fork and twig.
pub fn tree(m: &mut Batch, species: Species, dead: bool) {
    use Species::*;
    let (height, radius, bark, count) = match species {
        Birch => (5.35, 0.19, 0xe9dfc8, 10),
        Maple => (4.12, 0.35, 0x874934, 9),
        Willow => (4.0, 0.48, 0x775434, 11),
        Cypress => (6.2, 0.24, 0x905738, 18),
    };
    let wood = if dead {
        if species == Birch { 0xc8bcac } else { 0x806454 }
    } else {
        bark
    };
    let spine = |t: f32| {
        let bend = match species {
            Willow => -0.37 * (t * 5.1).sin(),
            Maple => 0.18 * (t * 6.4).sin(),
            Birch => 0.21 * t + 0.09 * (t * 8.).sin(),
            Cypress => 0.06 * t,
        };
        vec3(bend, t * height, radius * 0.24 * (t * 7.).sin())
    };
    let girth = |t: f32| radius * (1. - 0.9 * t);
    for i in 0..10 {
        let t = i as f32 / 10.;
        m.tube(
            spine(t),
            spine(t + 0.1),
            [girth(t), girth(t + 0.1)],
            wood,
            BARK,
            9,
        );
    }
    for i in 0..7 {
        let d = at(Vec2::from_angle(i as f32 * TAU / 7.), 0.);
        m.tube(
            spine(0.13),
            d * radius * 2.35 - Vec3::Y * 0.1,
            [radius * 0.65, 0.055],
            wood,
            BARK,
            6,
        );
    }
    let mut r = Rng(0x71a4b3);
    if species == Birch {
        for i in 1..25 {
            let t = i as f32 * 0.036;
            let d = at(Vec2::from_angle(i as f32 * 2.4), 0.);
            m.oval(
                spine(t) + d * girth(t) * 0.91,
                vec3(0.091, 0.031, 0.075),
                0x55474a,
                BARK,
            );
        }
    }
    let mut sprays = Vec::new();
    for i in 0..count {
        let t = i as f32 / count as f32;
        let dir = at(Vec2::from_angle(i as f32 * 2.4 + 0.2), 0.);
        let side = dir.cross(Vec3::Y);
        let (start, reach, rise) = match species {
            Birch => (0.32 + t * 0.56, 0.95 - 0.44 * t, 1.1 - 0.38 * t),
            Maple => (0.29 + t * 0.41, 1.74 - 0.75 * t, 1.5 - 0.32 * t),
            Willow => (0.32 + t * 0.34, 1.97 - 0.82 * t, 1.53 - 0.34 * t),
            Cypress => (0.14 + t * 0.79, 0.76 - 0.52 * t, 0.69 - 0.36 * t),
        };
        let a = spine(start);
        let b =
            a + dir * reach * 0.48 + Vec3::Y * rise * if species == Willow { 0.92 } else { 0.46 };
        let tip = a + dir * reach + Vec3::Y * (rise + r.range(-0.15, 0.14));
        let size = radius * (0.46 - 0.26 * t);
        m.tube(a, b, [size, size * 0.58], wood, BARK, 7);
        m.tube(b, tip, [size * 0.64, 0.026], wood, BARK, 6);
        for sign in [-1., 1.] {
            let fork = b.lerp(tip, 0.33);
            let end = tip + side * sign * reach * 0.29 + Vec3::Y * r.range(-0.12, 0.23);
            m.tube(fork, end, [size * 0.39, 0.013], wood, BARK, 5);
            let twig = match species {
                Willow => end - dir * 0.09 - Vec3::Y * r.range(0.27, 0.94),
                _ => end + dir * 0.12 + Vec3::Y * 0.21,
            };
            m.tube(end, twig, [0.019, 0.006], wood, BARK, 4);
        }
        sprays.push((tip, dir, t));
    }
    if dead {
        return;
    }
    const FOLIAGE: u32 = 0x82b435;
    let top = match species {
        Birch => vec3(0.77, 0.86, 0.69),
        Maple => vec3(1.33, 1.09, 1.23),
        Willow => vec3(1.42, 0.9, 1.28),
        Cypress => vec3(0.45, 0.8, 0.45),
    };
    for (tip, dir, t) in sprays {
        let radii = match species {
            Birch => vec3(0.62, 0.89, 0.61),
            Maple => vec3(1.03, 0.84, 0.99),
            Willow => vec3(1.04, 0.72, 0.9),
            Cypress => vec3(0.47, 1.23, 0.47) * (1. - 0.33 * t),
        };
        crown(m, &mut r, tip - dir * radii.x * 0.32, radii, FOLIAGE, 18);
        if species == Willow {
            for j in -4..=4 {
                let origin = tip + dir * r.range(0.04, 0.5) + dir.cross(Vec3::Y) * j as f32 * 0.17;
                let length = r.range(1.17, 2.52);
                let shade = rgb(FOLIAGE) * r.range(0.84, 1.14);
                for k in 0..9 {
                    let u = k as f32 / 8.;
                    let center = origin + dir * 0.12 * (u * 4.).sin() - Vec3::Y * u * length;
                    let width = 0.16 - 0.077 * u;
                    m.ellipsoid(center, vec3(width, 0.27, width), shade, LEAF, 8, 5);
                }
            }
        }
    }
    crown(m, &mut r, spine(0.97), top, FOLIAGE, 36);
}

pub fn oak(m: &mut Batch, r: &mut Rng) {
    let p = at(TREE, 0.);
    let bark = 0x9c5d37;
    branch(
        m,
        &[
            (p - Vec3::Y * 0.15, 1.08),
            (p + vec3(0.18, 1., 0.07), 0.74),
            (p + vec3(-0.18, 2.38, 0.), 0.60),
            (p + vec3(0.04, 3.8, 0.), 0.54),
            (p + vec3(-0.65, 5.3, -0.05), 0.24),
        ],
        bark,
    );
    for i in 0..12 {
        let dir = at(Vec2::from_angle(i as f32 * TAU / 12. + 0.08), 0.);
        let t = dir.cross(Vec3::Y);
        let col = r.pick(&[0x87452c, 0x985732, 0x7d422d, 0xaf6838]);
        branch(
            m,
            &[
                (p + dir * r.range(1.7, 2.57) - 0.07 * Vec3::Y, 0.085),
                (p + dir * 1.17 + t * 0.23 + Vec3::Y * 0.19, 0.26),
                (p + dir * 0.65 + Vec3::Y * 0.96 + Vec3::X * 0.18, 0.235),
                (p + dir * 0.51 + vec3(-0.17, 2.38, 0.), 0.117),
                (p + dir * 0.39 + vec3(0., 3.68, 0.), 0.08),
            ],
            col,
        );
    }
    branch(
        m,
        &[
            (p + vec3(-0.1, 2.3, 0.), 0.42),
            (p + vec3(-1.55, 3.12, 0.35), 0.35),
            (p + vec3(-2.39, 4.52, 0.1), 0.25),
            (p + vec3(-3.44, 4.86, 0.), 0.085),
        ],
        bark,
    );
    branch(
        m,
        &[
            (p + vec3(-1.58, 3.15, 0.35), 0.24),
            (p + vec3(-2.69, 3.49, 0.69), 0.16),
            (p + vec3(-3.28, 4.1, 0.95), 0.08),
        ],
        0x754133,
    );
    branch(
        m,
        &[
            (p + vec3(-0.1, 2.28, 0.), 0.44),
            (p + vec3(0.99, 3.34, 0.07), 0.33),
            (p + vec3(2.94, 3.73, 0.26), 0.18),
            (p + vec3(3.55, 4.47, 0.3), 0.095),
        ],
        bark,
    );
    branch(
        m,
        &[
            (p + vec3(1., 3.35, 0.08), 0.26),
            (p + vec3(1.46, 4.67, 0.25), 0.175),
            (p + vec3(2.44, 5.6, 0.16), 0.085),
        ],
        0x7f4c38,
    );
    // A small rope swing hanging just above the roots.
    for x in [1.71, 2.66] {
        let start = p + vec3(x, 3.45 + (x - 1.6) * 0.21, 0.21);
        let end = p + vec3(x, 0.66, 0.32);
        m.tube(start, end, [0.034, 0.034], 0xe8b55e, SOLID, 6);
        for i in 0..3 {
            m.oval(
                end + Vec3::Y * (0.07 + i as f32 * 0.056),
                vec3(0.067, 0.051, 0.065),
                0xce8d44,
                SOLID,
            );
        }
    }
    m.block(
        p + vec3(2.185, 0.64, 0.32),
        vec3(1.28, 0.135, 0.52),
        Quat::IDENTITY,
        0xe29d55,
        WOOD,
    );

    let clumps = [
        (-3.27, 4.5, 0.56, 1.69, 1.06, 0x6ea63d),
        (-2.4, 5.45, -0.73, 2.19, 1.37, 0x82be40),
        (-0.25, 5.97, -0.5, 2.62, 1.67, 0x93c63c),
        (2.31, 5.38, -0.32, 1.96, 1.43, 0x96c839),
        (3.53, 4.66, 0.15, 1.35, 0.93, 0x9ccc44),
        (-0.38, 4.67, 0.83, 1.51, 0.96, 0x559b45),
        (1.14, 5.46, 1.36, 1.79, 1.07, 0x82ba37),
        (-1.87, 5.62, 1.55, 1.5, 1.17, 0x76b641),
        (-3.45, 5.34, 1.17, 1.17, 0.66, 0x9ecb43),
        (3.02, 4.97, 1., 0.95, 0.73, 0x94c937),
        (-0.8, 6.6, 1.1, 1.76, 1.04, 0xa0cc3f),
    ];
    for (x, y, z, s, h, col) in clumps {
        let lift = if z > 0.6 { 0.51 } else { 0.19 };
        crown(
            m,
            r,
            p + vec3(x, y + lift, z - 0.54),
            vec3(s, h, s * 0.72),
            col,
            100,
        );
    }
    // Ivy chains break up the tree's silhouette.
    for x in [
        -3.88, -3.65, -2.62, -1.15, -0.84, 0.5, 0.75, 3.12, 3.65, 3.8,
    ] {
        let mut a = p + vec3(x, 4.88, 1.03);
        for j in 0..r.range(6., 17.) as i32 {
            let b = a + vec3(r.range(-0.04, 0.04), -0.155, 0.);
            m.tube(a, b, [0.018, 0.018], 0x507934, SOLID, 4);
            let end = b + vec3(if j % 2 == 0 { 0.12 } else { -0.12 }, -0.16, 0.);
            let mid = b.lerp(end, 0.5);
            let across = vec3(0.074, 0.043, 0.);
            m.face(
                [b, mid + across, end, mid - across],
                Vec3::Y,
                rgb(r.pick(&[0x679536, 0x9aba3b, 0xabc54a])),
                LEAF,
            );
            a = b;
        }
    }
    for _ in 0..38 {
        let pt = TREE + r.disc(1.98);
        if pt.distance(TREE) < 1.02 {
            continue;
        }
        let s = r.range(0.12, 0.45);
        m.oval(
            at(pt, 0.11),
            vec3(s, 0.65 * s, s),
            r.pick(&[0x579446, 0x81ae38, 0x43894d]),
            LEAF,
        );
    }
}

pub fn perimeter(m: &mut Batch, r: &mut Rng, extent: Vec2) {
    let across = ((extent.x + 11.) / 2.15).ceil() as i32;
    let along = ((extent.y + 4.) / 2.6).ceil() as i32;
    for row in 0..1 {
        for i in -across..=across {
            let x = i as f32 * 2.15 + r.range(-0.74, 0.74);
            let z = -extent.y - 2.2 - row as f32 * 3.1 + r.range(-0.65, 0.65);
            let (river, width) = creek(z);
            let x = if (x - river).abs() < width + 0.58 {
                river - width - 0.63
            } else {
                x
            };
            let col = r.pick(&[0x428354, 0x457a4c, 0x386f59, 0x52924b]);
            let p = vec3(x, 0., z);
            let h = r.range(4., 8.5);
            let a = p + vec3(r.range(-0.56, 0.56), h, 0.);
            let s = r.range(0.34, 0.68);
            m.tube(p, a, [s, s * 0.54], 0x674336, BARK, 7);
            m.tube(p, a.lerp(p, 0.76), [s * 1.65, s], 0x674336, BARK, 7);
            for sign in [-1., 1.] {
                m.tube(
                    p.lerp(a, 0.49),
                    a + vec3(sign * 1.6, -0.37, 0.),
                    [s * 0.55, 0.07],
                    0x674336,
                    BARK,
                    6,
                );
            }
            crown(m, r, a, vec3(2.91, 2.32, 2.52), col, 21);
        }
    }
    for side in [-1., 1.] {
        for i in -along..along {
            let p = vec3(side * (extent.x + r.range(1.7, 4.3)), 0., i as f32 * 2.6);
            let a = p + vec3(0., r.range(4., 7.), 0.);
            m.tube(p, a, [0.72, 0.31], 0x704433, BARK, 8);
            crown(m, r, a, vec3(2.6, 1.88, 2.5), 0x579446, 36);
        }
    }
    let margin = extent + vec2(7., 1.5);
    for i in 0..(150. * (extent.x + extent.y) / 23.5) as usize {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let (x, z) = if i % 4 < 2 {
            (
                r.range(-margin.x, margin.x),
                side * (extent.y + r.range(0.97, 4.9)),
            )
        } else {
            (
                side * (extent.x + r.range(0.86, 6.)),
                r.range(-margin.y, margin.y),
            )
        };
        if (x - creek(z).0).abs() < 1.47 {
            continue;
        }
        let col = r.pick(&[0x388361, 0x4c9649, 0x367855, 0x6aa449, 0x488139]);
        let s = r.range(0.66, 1.53);
        let h = r.range(0.61, 1.85);
        crown(m, r, vec3(x, 0.33, z), vec3(s, h, s), col, 13);
    }
}

pub fn undergrowth(m: &mut Batch, r: &mut Rng, canvas: &crate::terrain::Field) {
    let mut skipped = Batch::default();
    for (x, z, s) in [
        (-9.4, 8.65, 1.63),
        (-7.61, 9.87, 1.28),
        (10.1, 9.01, 1.8),
        (-9.95, -1.4, 0.87),
        (-10.66, -0.75, 1.09),
        (4.46, -6.2, 0.92),
        (-5.3, -7.3, 1.38),
        (10.35, -5.65, 1.33),
        (-12.2, 5.56, 1.7),
    ] {
        let p = vec2(x, z);
        let target = if canvas.inherits_preset(p) {
            &mut *m
        } else {
            &mut skipped
        };
        crown(
            target,
            r,
            at(p, canvas.height(p) + 0.3),
            vec3(s, s * 0.73, s),
            0x64a63e,
            46,
        );
    }
    for (x, z) in [
        (-5.83, 0.59),
        (-3.44, 0.67),
        (-7.04, 4.3),
        (3.68, 6.48),
        (-1.76, -5.28),
        (9.47, 4.09),
        (-10.63, -0.29),
    ] {
        for j in 0..3 {
            let p = vec2(x, z) + r.disc(0.37);
            let m = if canvas.inherits_preset(p) {
                &mut *m
            } else {
                &mut skipped
            };
            let a = at(p, canvas.height(p));
            let s = 1. - j as f32 * 0.22;
            let b = a + Vec3::Y * 0.38 * s;
            m.tube(a, b, [0.092 * s, 0.062 * s], 0xffddb4, SOLID, 7);
            m.oval(b, vec3(0.26, 0.159, 0.26) * s, 0xf34b30, PETAL);
            for k in 0..5 {
                let v = Vec2::from_angle(k as f32 * TAU / 5.) * 0.164;
                m.oval(
                    b + at(v, 0.113) * s,
                    Vec3::splat(0.048 * s),
                    0xffebbe,
                    PETAL,
                );
            }
        }
    }
}

pub fn bridge(m: &mut Batch, r: &mut Rng, extra: u8) {
    let half = 0.7 * extra as f32;
    let height = |x: f32| bridge_height(6.2 + (x - 6.2) * 2.4 / (2.4 + half));
    let sections = 2 + extra;
    let pitch = (3.94 + 2. * half) / sections as f32;
    let post = |i: u8| 4.23 - half + pitch * i as f32;
    for s in [-1., 1.] {
        m.block(
            vec3(6.2, -0.012, BRIDGE_Z + s * 0.71),
            vec3(4.64 + 2. * half, 0.21, 0.2),
            Quat::IDENTITY,
            0x76432d,
            WOOD,
        );
        for x in (0..=sections).map(post) {
            let p = vec3(x, -0.39, BRIDGE_Z + s * 1.01);
            let top = vec3(x, height(x) + 0.62, BRIDGE_Z + s * 1.01);
            m.tube(p, top, [0.15, 0.135], 0x955032, BARK, 7);
            m.oval(top, vec3(0.135, 0.028, 0.135), 0xefbb6b, SOLID);
            for j in 0..2 {
                let a = top - Vec3::Y * (0.13 + 0.065 * j as f32);
                m.tube(a, a + Vec3::Y * 0.06, [0.16, 0.16], 0xe3aa58, SOLID, 8);
            }
        }
        for x in (0..sections).map(post) {
            let a = vec3(x, height(x) + 0.46, BRIDGE_Z + s * 1.01);
            let b = vec3(x + pitch, height(x + pitch) + 0.46, a.z);
            let mid = a.lerp(b, 0.5) - Vec3::Y * 0.18;
            for (p, q) in [(a, mid), (mid, b)] {
                m.tube(p, q, [0.04, 0.04], 0xe2a05a, SOLID, 6);
            }
        }
    }
    for i in 0..14 + 4 * extra {
        let x = 3.925 - half + i as f32 * 0.35;
        let y = height(x);
        let rot = Quat::from_rotation_z((height(x + 0.05) - height(x - 0.05)) * 10.);
        let c = r.pick(&[0xcb8041, 0xf1ad5d, 0xdf994e, 0xce8641]);
        m.block(
            vec3(x, y - 0.063, BRIDGE_Z),
            vec3(0.336, 0.126, r.range(1.87, 2.06)),
            rot,
            c,
            WOOD,
        );
        for s in [-1., 1.] {
            m.oval(
                vec3(x, y, BRIDGE_Z + s * 0.72),
                vec3(0.046, 0.021, 0.046),
                0x603828,
                SOLID,
            );
        }
    }
}
pub fn sign(m: &mut Batch) {
    let p = Vec3::ZERO;
    m.block(
        p + Vec3::Y * 0.61,
        vec3(0.17, 1.29, 0.19),
        Quat::from_rotation_z(-0.12),
        0xa46639,
        BARK,
    );
    let board = p + vec3(0.06, 0.97, 0.04);
    m.block(
        board,
        vec3(1.13, 0.45, 0.17),
        Quat::IDENTITY,
        0xd78d43,
        WOOD,
    );
    let head = board + vec3(0.062, 0., 0.095);
    m.block(
        head,
        vec3(0.57, 0.073, 0.026),
        Quat::IDENTITY,
        0x663223,
        SOLID,
    );
    for s in [-1., 1.] {
        m.block(
            head + vec3(0.24, 0.069 * s, 0.),
            vec3(0.24, 0.075, 0.027),
            Quat::from_rotation_z(-0.68 * s),
            0x663223,
            SOLID,
        );
    }
}
