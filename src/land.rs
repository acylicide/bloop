use crate::geometry::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const CREEK_Y: f32 = -0.245;
pub const BRIDGE_Z: f32 = -1.85;
pub const TREE: Vec2 = vec2(-4.65, -0.65);
pub const ROCKS: &[(Vec2, f32)] = &[
    (vec2(-7.3, 3.8), 0.81),
    (vec2(-6.48, 4.2), 0.47),
    (vec2(-8.1, -5.7), 0.93),
    (vec2(4.5, 6.65), 0.68),
    (vec2(3.77, 7.14), 0.39),
    (vec2(-1.6, -5.8), 0.73),
    (vec2(10.43, 4.2), 0.78),
    (vec2(12., -5.73), 1.1),
    (vec2(-11.5, 1.35), 1.03),
];
pub const SIGN: Vec2 = vec2(2.87, -0.4);

pub fn creek(z: f32) -> (f32, f32) {
    (
        7.12 + 0.94 * (z * 0.68).sin() + 0.38 * (z * 1.14).cos(),
        1.42 + 0.21 * (z * 0.77).sin() + 0.19 * (z * 1.51).cos(),
    )
}
pub fn bank_distance(p: Vec2) -> f32 {
    let (x, w) = creek(p.y);
    (p.x - x).abs() - w
}
pub fn on_bridge(p: Vec2) -> bool {
    (p.y - BRIDGE_Z).abs() < 0.83 && (3.85..8.55).contains(&p.x)
}
pub fn bridge_height(x: f32) -> f32 {
    0.13 + 0.21 * (1. - ((x - 6.2) / 2.4).powi(2)).max(0.)
}
pub fn trail(p: Vec2) -> f32 {
    const WAYPOINTS: &[Vec2] = &[
        vec2(-1.6, 12.),
        vec2(-2.3, 9.),
        vec2(-1.96, 7.3),
        vec2(-0.75, 5.6),
        vec2(0., 3.7),
        vec2(0., 2.1),
        vec2(0.9, 0.2),
        vec2(2.45, -1.32),
        vec2(4.2, BRIDGE_Z),
        vec2(9.4, BRIDGE_Z),
        vec2(11., -0.7),
        vec2(11.45, 1.8),
        vec2(13.6, 3.9),
    ];
    let mut dist = f32::MAX;
    for segment in WAYPOINTS.windows(2) {
        let v = segment[1] - segment[0];
        let q = p - segment[0];
        dist = dist.min((q - v * (q.dot(v) / v.length_squared()).clamp(0., 1.)).length_squared());
    }
    let fork = vec2(
        p.x - 1.6 - (p.y * 0.74).sin() * 0.76,
        (p.y + 0.45).max(0.) + (p.y + 10.).min(0.),
    );
    (dist.sqrt() - 0.94).min(fork.length() - 0.57)
}

pub fn terrain(m: &mut Batch, river: bool, extent: Vec2) {
    if !river {
        let Vec2 { x, y: z } = extent + Vec2::splat(40.);
        let ids = [(-x, -z), (-x, z), (x, z), (x, -z)]
            .map(|(x, z)| m.vertex(vec3(x, 0., z), Vec3::Y, Vec3::ONE, GROUND, 1.));
        m.quad(ids[0], ids[1], ids[2], ids[3]);
        return;
    }
    let half_rows = ((extent.y + 22.) / 0.3).ceil() as i32;
    let steps = ((extent.x + 32.) / 0.44).ceil() as u32;
    // Topsoil and grassy lips are sewn to the same bank curve as the shallows.
    for sign in [-1., 1.] {
        for j in -half_rows..=half_rows {
            let z = j as f32 * 0.3;
            let (x, w) = creek(z);
            for i in 0..=steps {
                let p = vec2(x + sign * (w + (i as f32 * 0.44)), z);
                let idx = m.vertex(at(p, 0.), Vec3::Y, Vec3::ONE, GROUND, trail(p));
                if i > 0 && j > -half_rows {
                    let k = idx - steps - 1;
                    m.quad(k - 1, idx - 1, idx, k);
                }
            }
        }
        let edge = |z: f32, y: f32, offset: f32| {
            let (x, w) = creek(z);
            vec3(x + sign * (w + offset), y, z)
        };
        for j in -half_rows..half_rows {
            let a = j as f32 * 0.3;
            let b = a + 0.3;
            let lip = -0.08 + (a * 3.1).sin() * 0.025;
            let n = vec3(-sign, 0.3, 0.);
            m.face(
                [
                    edge(a, 0., 0.),
                    edge(b, 0., 0.),
                    edge(b, lip, -0.05),
                    edge(a, lip, -0.05),
                ],
                n,
                rgb(0x719643),
                SOLID,
            );
            m.face(
                [
                    edge(a, lip, 0.),
                    edge(b, lip, 0.),
                    edge(b, -0.48, -0.1),
                    edge(a, -0.48, -0.1),
                ],
                n,
                rgb(0xa87251),
                SOLID,
            );
            m.face(
                [
                    edge(a, 0., 0.),
                    edge(a, lip, -0.05),
                    edge(a, -0.47, -0.1),
                    edge(a, -0.45, 0.1),
                ],
                n,
                rgb(0x785348),
                SOLID,
            );
        }
    }
    for j in -half_rows..=half_rows {
        let z = j as f32 * 0.3;
        let (x, w) = creek(z);
        for i in 0..=16 {
            let u = i as f32 / 8. - 1.;
            let id = m.vertex(
                vec3(x + w * u, CREEK_Y, z),
                Vec3::Y,
                Vec3::ONE,
                WATER,
                (1. - u.abs()) * w,
            );
            if j > -half_rows && i > 0 {
                m.quad(id - 18, id - 1, id, id - 17);
            }
        }
    }
}

pub fn meadow(
    grass: &mut Batch,
    decor: &mut Batch,
    r: &mut Rng,
    river: bool,
    falls: &[crate::terrain::Falls],
    canvas: &crate::terrain::Field,
    surface: Option<&crate::terrain::Field>,
) {
    // Keep consuming random samples under painted tiles and basins so each
    // stroke leaves the surrounding meadow and perimeter forest unchanged.
    let extent = canvas.extent();
    let clear =
        |p| !canvas.inherits_preset(p) || falls.iter().any(|f| f.pool(p) || f.splash_zone(p));
    let height = |p| surface.map_or(0., |f| f.height(p));
    let mut skipped = Batch::default();
    let mut skipped_decor = Batch::default();
    let span = extent + vec2(6., 6.5);
    for _ in 0..(15700. * span.x * span.y / 320.) as usize {
        let p = vec2(r.range(-span.x, span.x), r.range(-span.y, span.y));
        let path = trail(p);
        if river && (path < r.range(-0.24, 0.25) || bank_distance(p) < 0.08 || on_bridge(p)) {
            continue;
        }
        tuft(if clear(p) { &mut skipped } else { grass }, r, p, height);
    }
    let span = extent + vec2(1., 1.5);
    for _ in 0..(214. * span.x * span.y / 165.) as usize {
        let center = vec2(r.range(-span.x, span.x), r.range(-span.y, span.y));
        let col = flower_color(r);
        for _ in 0..7 {
            let p = center + r.disc(0.72);
            if river && (trail(p) < 0.14 || bank_distance(p) < 0.16 || on_bridge(p)) {
                continue;
            }
            wildflower(
                if clear(p) { &mut skipped } else { grass },
                r,
                at(p, height(p)),
                col,
            );
        }
    }
    if !river {
        return;
    }
    for _ in 0..460 {
        let p = vec2(r.range(-4., 14.), r.range(-10., 10.));
        if trail(p) > 0.05 || bank_distance(p) < 0.09 || on_bridge(p) {
            continue;
        }
        pebble(
            if clear(p) { &mut skipped } else { decor },
            r,
            at(p, height(p)),
        );
    }
    let depth = extent.y + 3.5;
    for i in 0..(110. * depth / 13.) as usize {
        let z = r.range(-depth, depth);
        let (x, w) = creek(z);
        let s = if i % 2 == 0 { 1. } else { -1. };
        let p = vec2(x + s * (w + r.range(-0.26, 0.23)), z);
        if (z - BRIDGE_Z).abs() < 1.45 {
            continue;
        }
        let (grass, decor) = if clear(p) {
            (&mut skipped, &mut skipped_decor)
        } else {
            (&mut *grass, &mut *decor)
        };
        if i % 3 == 0 {
            boulder(decor, p, r.range(0.12, 0.56), r);
        } else {
            reeds(grass, decor, r, p);
        }
    }
    let depth = extent.y + 2.5;
    for i in 0..(55. * depth / 12.) as usize {
        let z = r.range(-depth, depth);
        if (z - BRIDGE_Z).abs() < 1.48 {
            continue;
        }
        let (x, w) = creek(z);
        let pos = vec3(
            x + w * r.range(-0.86, 0.86),
            if surface.is_none() { -0.232 } else { -0.202 },
            z,
        );
        lily(
            if clear(pos.xz()) { &mut skipped } else { decor },
            r,
            pos,
            i % 5 == 0,
        );
    }
}

// Shared by the generated creek and the editable landscape.
pub fn tuft(grass: &mut Batch, r: &mut Rng, p: Vec2, height: impl Fn(Vec2) -> f32) {
    let field = (p.x * 1.1 + p.y * 0.29).sin() * (p.y * 1.53).cos();
    let size = r.range(0.15, 0.417) * (1. + field * 0.47);
    let shade = rgb(r.pick(&[0x88b941, 0x6dad3d, 0x4c883a, 0xb9d950, 0xc0e257, 0x68a13e]));
    for i in -1..=1 {
        let base = p + r.disc(0.09);
        let root = at(base, height(base) - 0.015);
        let dir = vec3(r.range(0.029, 0.057), 0., r.range(-0.036, 0.036));
        let tip = root
            + vec3(
                i as f32 * r.range(0.055, 0.185),
                size * r.range(0.55, 1.12),
                0.,
            );
        grass.tri(
            [root - dir, root + dir, tip],
            Vec3::Y,
            shade,
            GRASS,
            [0., 0., 1.],
        );
    }
}
pub fn flower_color(r: &mut Rng) -> u32 {
    r.pick(&[
        0xfffce0, 0xfffcdd, 0xffb52b, 0xffd839, 0xff8065, 0xb1a1ff, 0xffe6bc,
    ])
}
pub fn wildflower(grass: &mut Batch, r: &mut Rng, root: Vec3, col: u32) {
    let tip = root + vec3(r.range(-0.12, 0.12), r.range(0.18, 0.44), 0.);
    grass.tri(
        [root - Vec3::X * 0.025, root + Vec3::X * 0.025, tip],
        Vec3::Y,
        rgb(0x477333),
        SOLID,
        [-1.; 3], // Generated flower stem, masked with its petals in clearings.
    );
    flower(grass, tip, col, r.range(0.061, 0.11));
}
pub fn pebble(decor: &mut Batch, r: &mut Rng, pos: Vec3) {
    let radius = r.range(0.04, 0.145);
    decor.oval(
        pos,
        vec3(1., 0.43, r.range(0.62, 0.86)) * radius,
        crate::rocks::STONE,
        SOLID,
    );
}
pub fn reeds(grass: &mut Batch, decor: &mut Batch, r: &mut Rng, p: Vec2) {
    for _ in 0..6 {
        let root = at(p + r.disc(0.14), -0.28);
        let tip = root + vec3(r.range(-0.25, 0.25), r.range(0.5, 0.98), 0.);
        grass.tri(
            [root - Vec3::X * 0.055, root + Vec3::X * 0.055, tip],
            Vec3::Y,
            rgb(r.pick(&[0x397950, 0x699a36, 0xb4be50])),
            GRASS,
            [0., 0., 1.],
        );
        if r.unit() < 0.13 {
            decor.oval(tip, vec3(0.053, 0.15, 0.055), 0x9b4a2d, SOLID);
        }
    }
}
pub fn lily(decor: &mut Batch, r: &mut Rng, pos: Vec3, bloom: bool) {
    let s = r.range(0.095, 0.31);
    decor.oval(
        pos,
        vec3(s, 0.025, s),
        r.pick(&[0x64b563, 0x99cc58, 0x429b65]),
        SOLID,
    );
    if bloom {
        flower(decor, pos + Vec3::Y * 0.075, 0xffafbb, 0.16);
    }
}

fn flower(m: &mut Batch, p: Vec3, col: u32, s: f32) {
    let a = Vec3::X * s;
    let b = vec3(0., 0.83, -0.55) * s;
    for d in [a, b] {
        let u = if d.x == 0. { a } else { b } * 0.39;
        m.face(
            [p - d - u, p + d - u, p + d + u, p - d + u],
            Vec3::Y,
            rgb(col),
            PETAL,
        );
    }
    let q = p + Vec3::Y * 0.018;
    m.face(
        [q - a * 0.36, q - b * 0.48, q + a * 0.36, q + b * 0.48],
        Vec3::Y,
        rgb(0xff9f22),
        PETAL,
    );
}

pub fn boulder(m: &mut Batch, p: Vec2, radius: f32, r: &mut Rng) {
    let c = at(p, -0.09);
    let col = rgb(crate::rocks::STONE);
    let depth = r.range(0.78, 0.92);
    let h = radius * r.range(0.65, 1.18);
    let ring = |i: usize, level: f32| {
        let d = Vec2::from_angle(TAU * i as f32 / 7. + level * 0.22);
        at(
            d * vec2(1., depth) * radius * (1. - level * level * 0.43),
            h * level,
        )
    };
    for i in 0..7 {
        let a = ring(i, 0.);
        let b = ring(i + 1, 0.);
        let d = ring(i, 1.);
        let e = ring(i + 1, 1.);
        let n = (d - a).cross(b - a).normalize();
        m.face(
            [c + a, c + d, c + e, c + b],
            n,
            col * r.range(0.89, 1.),
            SOLID,
        );
        m.tri(
            [c + Vec3::Y * h * 1.1, c + e, c + d],
            Vec3::Y,
            col * 1.12,
            SOLID,
            [0.; 3],
        );
    }
    if radius > 0.42 {
        for _ in 0..7 {
            let pt = c + at(r.disc(radius * 0.44), h * 1.025);
            m.oval(
                pt,
                vec3(0.33, 0.105, 0.23) * radius,
                r.pick(&[0x77a34c, 0xa0bc59]),
                LEAF,
            );
        }
    }
}
