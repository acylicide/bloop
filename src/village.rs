//! Village masonry, street furniture and landmarks. Distances are unscaled
//! local units: X runs along a wall or bench, +Z faces the default camera.
use crate::{
    camp::{Build, CEDAR, DARK, HONEY},
    garden,
    geometry::*,
    land,
    level::Kind,
    park, waterside,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// Weathered limestone for carved work: quoins, sills, treads and monuments.
pub const DRESSED: &[u32] = &[0xeadfc6, 0xdfd2b6, 0xf0e6cf, 0xd5c8ab, 0xe4d7bc];
// Warm field stone. Shade cools it toward the boulders' gray.
pub const FIELD: &[u32] = &[0xc4b39a, 0xb5a48c, 0xcdbda3, 0xa99a84, 0xbcab92, 0xd2c3a8];
const BRICK: &[u32] = &[0xd86a45, 0xcc5f3f, 0xe0784e, 0xc25840, 0xe68658, 0xd26a4a];
const MORTAR: u32 = 0xd8c7a6;
pub const FOOTING: u32 = 0x9a8c78;
pub const MOSS: &[u32] = &[0x77a34c, 0xa0bc59, 0x5f9443, 0x8db84e];
pub const IRON: u32 = 0x3b3646;
pub const GLOW: u32 = 0xffd46a;
pub const GLASS: u32 = 0x3c5672;
pub const SHINGLE: &[u32] = &[0x974937, 0xb35d39, 0xa75133, 0xc66c40, 0x9d5037];
pub const ROPE: u32 = 0xe8c27a;
const MONUMENT: u32 = 0xd3ccb8;

// Six stone steps climb toward -Z. Their deck matches these treads.
pub const STAIR_RISE: f32 = 0.2;
pub const STAIR_TREAD: f32 = 0.34;
pub const STAIR_STEPS: usize = 6;
pub const STAIR_RUN: f32 = STAIR_TREAD * STAIR_STEPS as f32;
pub const CART_REACH: f32 = 0.72;

pub fn stair_height(local: Vec2, half: f32) -> Option<f32> {
    let front = STAIR_RUN * 0.5;
    if local.x.abs() > half || local.y.abs() > front {
        return None;
    }
    let step = ((front - local.y) / STAIR_TREAD)
        .floor()
        .clamp(0., STAIR_STEPS as f32 - 1.);
    Some((step + 1.) * STAIR_RISE)
}

/// Half-width, height and half-depth of one default section.
pub fn bounds(kind: Kind) -> Vec3 {
    match kind {
        Kind::Pillar => vec3(1.2, 3.15, 0.92),
        Kind::Statue => vec3(1.1, 2.84, 0.74),
        Kind::Shrine => vec3(0.98, 2.24, 0.93),
        Kind::Windmill => vec3(2.95, 7.55, 1.62),
        Kind::Gravestone => vec3(0.64, 1.06, 0.86),
        Kind::StoneWall => vec3(1.27, 2.5, 0.41),
        Kind::BrickWall => vec3(1.27, 2.5, 0.33),
        Kind::Stairs => vec3(1.4, 1.62, 1.24),
        Kind::WindowBox => vec3(0.68, 1.1, 0.66),
        Kind::Well => vec3(1.22, 2.78, 1.1),
        Kind::Bench => vec3(1.11, 1.08, 0.38),
        Kind::Table => vec3(1.15, 1.26, 0.56),
        Kind::Barrel => vec3(0.42, 1.0, 0.5),
        Kind::Crate => vec3(0.46, 0.8, 0.44),
        Kind::Lantern => vec3(0.15, 0.7, 0.15),
        Kind::StreetLamp => vec3(0.28, 3.6, 0.28),
        Kind::MarketStall => vec3(1.12, 2.68, 0.98),
        Kind::Cart => vec3(1.62, 1.3, 0.8),
        Kind::TallGrass => vec3(0.66, 1.16, 0.66),
        Kind::Fern => vec3(0.9, 0.6, 0.96),
        Kind::Sunflower => vec3(0.66, 2.5, 0.6),
        Kind::Pumpkin => vec3(0.98, 0.5, 0.94),
        Kind::Crops => vec3(1.06, 1.05, 1.05),
        Kind::Cactus => vec3(0.78, 2.4, 0.58),
        Kind::Palm => vec3(3.24, 5.1, 2.4),
        Kind::AutumnTree => vec3(2.8, 5.76, 2.45),
        Kind::BlossomTree => vec3(3.3, 4.8, 2.48),
        Kind::Swing => vec3(1.65, 2.34, 1.05),
        Kind::PicnicCloth => vec3(1.0, 0.56, 0.8),
        Kind::Fountain => vec3(1.5, 2.19, 1.36),
        Kind::Lighthouse => vec3(1.36, 6.27, 1.28),
        Kind::Boat => vec3(1.35, 0.66, 0.51),
        Kind::Dock => vec3(1.17, 1.92, 1.52),
        Kind::Pier => vec3(1.12, 1.67, 1.05),
        Kind::PondBridge => vec3(1.19, 1.46, 0.87),
        _ => unreachable!(),
    }
}

pub fn radius(kind: Kind) -> f32 {
    match kind {
        Kind::Pillar => 0.46,
        Kind::Statue => 0.72,
        Kind::Shrine => 0.6,
        Kind::Windmill => 1.36,
        Kind::Gravestone => 0.3,
        Kind::StoneWall | Kind::BrickWall => 0.2,
        Kind::Well => 0.84,
        Kind::Bench => 0.26,
        Kind::Table => 0.5,
        Kind::Barrel => 0.42,
        Kind::Crate => 0.44,
        Kind::Lantern => 0.12,
        Kind::StreetLamp => 0.26,
        Kind::MarketStall => 0.66,
        Kind::Cart => 0.6,
        Kind::Sunflower => 0.12,
        Kind::Pumpkin => 0.38,
        Kind::Cactus => 0.3,
        Kind::Palm => 0.28,
        Kind::AutumnTree => 0.4,
        Kind::BlossomTree => 0.36,
        Kind::Swing => 0.3,
        Kind::Fountain => 1.05,
        Kind::Lighthouse => 0.95,
        Kind::Boat => 0.5,
        _ => 0.,
    }
}

/// Upright pieces stay level on slopes. Their footings reach lower ground.
pub fn rigid(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Pillar
            | Kind::Statue
            | Kind::Shrine
            | Kind::Windmill
            | Kind::Stairs
            | Kind::Well
            | Kind::Bench
            | Kind::Table
            | Kind::StreetLamp
            | Kind::MarketStall
            | Kind::Swing
            | Kind::Fountain
            | Kind::Lighthouse
            | Kind::Dock
            | Kind::Pier
            | Kind::PondBridge
    )
}

pub fn footprint(kind: Kind) -> Vec2 {
    match kind {
        Kind::Barrel => Vec2::splat(0.36),
        Kind::Crate => Vec2::splat(0.4),
        Kind::Lantern => Vec2::splat(0.12),
        Kind::Gravestone => vec2(0.32, 0.2),
        Kind::Cart => vec2(1.1, 0.66),
        Kind::Pumpkin => vec2(0.6, 0.5),
        Kind::Boat => vec2(1.2, 0.45),
        Kind::PicnicCloth => vec2(0.9, 0.7),
        _ => Vec2::ONE,
    }
}

/// Masonry fills the gap under its footing with matching stone.
pub fn skirt(kind: Kind) -> Option<(f32, u32)> {
    match kind {
        Kind::StoneWall => Some((0.205, FOOTING)),
        Kind::BrickWall => Some((0.175, FOOTING)),
        _ => None,
    }
}

/// Where a lit lamp's glow comes from, and how far it reaches.
pub fn light(kind: Kind) -> Option<(Vec3, f32)> {
    match kind {
        Kind::Lantern => Some((Vec3::Y * 0.22, 0.42)),
        Kind::StreetLamp => Some((Vec3::Y * 2.86, 0.92)),
        Kind::Shrine => Some((vec3(0., 1.08, 0.1), 0.34)),
        Kind::Dock => Some((crate::waterside::DOCK_LAMP, 0.42)),
        Kind::Lighthouse => Some((crate::waterside::BEACON, 1.5)),
        _ => None,
    }
}

pub fn assemble(m: &mut Batch, kind: Kind, extra: u8, b: Build) {
    let half = (1. + extra as f32) * b.width * 0.5;
    let posts = (0..=extra as usize + 1).map(|i| i as f32 * b.width - half);
    let posts: Vec<f32> = posts.collect();
    match kind {
        Kind::StoneWall | Kind::BrickWall => masonry(m, kind == Kind::BrickWall, &posts, b),
        Kind::Stairs => stairs(m, &posts, b),
        Kind::WindowBox => window_boxes(m, &posts, b),
        Kind::Bench => bench(m, &posts, b),
        Kind::Table => table(m, &posts, b),
        Kind::MarketStall => stall(m, &posts, b),
        Kind::Crops => garden::crops(m, &posts, b),
        Kind::Pumpkin => garden::pumpkin_patch(m),
        Kind::Well => well(m),
        Kind::Barrel => barrel(m),
        Kind::Crate => crate_box(m),
        Kind::Lantern => lantern(m, Vec3::ZERO, 1., b.lit),
        Kind::StreetLamp => street_lamp(m, b.lit),
        Kind::Cart => cart(m, b.dressed),
        Kind::Pillar => pillar(m),
        Kind::Statue => statue(m),
        Kind::Shrine => shrine(m, b.lit),
        Kind::Windmill => windmill(m),
        Kind::Gravestone => gravestone(m),
        Kind::Swing => park::swing(m, &posts),
        Kind::PicnicCloth => park::picnic(m, b.dressed),
        Kind::Fountain
        | Kind::Lighthouse
        | Kind::Boat
        | Kind::Dock
        | Kind::Pier
        | Kind::PondBridge => waterside::assemble(m, kind, &posts, b),
        _ => unreachable!("{kind:?} is not part of the village kit"),
    }
}

// Shared shapes.

pub fn cube(m: &mut Batch, lo: Vec3, hi: Vec3, col: u32, kind: f32) {
    m.block((lo + hi) * 0.5, hi - lo, Quat::IDENTITY, col, kind);
}

pub fn strut(m: &mut Batch, a: Vec3, b: Vec3, w: f32, col: u32, kind: f32) {
    let d = b - a;
    m.block(
        a.midpoint(b),
        vec3(d.length(), w, w),
        Quat::from_rotation_arc(Vec3::X, d.normalize()),
        col,
        kind,
    );
}

pub fn pyramid(m: &mut Batch, base: Vec3, half: Vec2, h: f32, col: u32, kind: f32) {
    let apex = base + Vec3::Y * h;
    let c = [
        vec3(-half.x, 0., -half.y),
        vec3(half.x, 0., -half.y),
        vec3(half.x, 0., half.y),
        vec3(-half.x, 0., half.y),
    ];
    for i in 0..4 {
        let a = base + c[i];
        let b = base + c[(i + 1) % 4];
        let mut n = (b - a).cross(apex - a).normalize();
        if n.dot(a + b - base * 2.) < 0. {
            n = -n;
        }
        m.tri([a, b, apex], n, rgb(col), kind, [0.; 3]);
    }
}

/// A faceted column. Alternate facet colors read as flutes or ribs.
pub fn fluted(
    m: &mut Batch,
    a: Vec3,
    b: Vec3,
    [r0, r1]: [f32; 2],
    sides: u32,
    cols: [u32; 2],
    kind: f32,
) {
    let axis = (b - a).normalize();
    let u = if axis.y.abs() > 0.9 {
        Vec3::Z
    } else {
        axis.cross(Vec3::Y).normalize()
    };
    let v = axis.cross(u);
    let ring = |i: u32| {
        let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
        u * s + v * c
    };
    for i in 0..sides {
        let (x, y) = (ring(i), ring(i + 1));
        let n = ((x + y) * 0.5 + axis * ((r0 - r1) / a.distance(b))).normalize();
        let col = rgb(cols[i as usize % 2]);
        m.face(
            [a + x * r0, a + y * r0, b + y * r1, b + x * r1],
            n,
            col,
            kind,
        );
        m.tri([b, b + x * r1, b + y * r1], axis, col, kind, [0.; 3]);
    }
}

pub fn moss(m: &mut Batch, r: &mut Rng, p: Vec3, size: f32) {
    for _ in 0..3 {
        let s = size * r.range(0.6, 1.);
        m.oval(
            p + at(r.disc(size * 0.7), 0.),
            vec3(s, s * 0.32, s * 0.8),
            r.pick(MOSS),
            LEAF,
        );
    }
}

pub fn ivy(m: &mut Batch, r: &mut Rng, top: Vec3, length: f32, out: Vec3) {
    let mut a = top;
    let count = (length / 0.13) as usize;
    for j in 0..count {
        let b = a + vec3(r.range(-0.035, 0.035), -0.13, 0.);
        let side = if j % 2 == 0 { 0.1 } else { -0.1 };
        let end = b + vec3(side, -0.11, 0.) + out * 0.03;
        let mid = b.lerp(end, 0.5) + out * 0.02;
        let across = vec3(0.062, 0.04, 0.);
        m.face(
            [b, mid + across, end, mid - across],
            Vec3::Y,
            rgb(r.pick(&[0x679536, 0x9aba3b, 0xabc54a, 0x7eb03c])),
            LEAF,
        );
        a = b;
    }
}

pub fn tufts(m: &mut Batch, r: &mut Rng, x0: f32, x1: f32, z: f32, count: usize) {
    for _ in 0..count {
        let p = vec2(r.range(x0, x1), z + r.range(-0.05, 0.05));
        land::tuft(m, r, p, |_| 0.);
    }
}

/// A small petal flower facing up and toward the camera.
pub fn bloom(m: &mut Batch, p: Vec3, col: u32, s: f32) {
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
    let q = p + Vec3::Y * 0.012;
    m.face(
        [q - a * 0.36, q - b * 0.48, q + a * 0.36, q + b * 0.48],
        Vec3::Y,
        rgb(0xff9f22),
        PETAL,
    );
}

pub fn posy(r: &mut Rng) -> u32 {
    r.pick(&[0xfffce0, 0xffd839, 0xff8065, 0xb1a1ff, 0xed3554, 0xff8fb0])
}

// Masonry. Courses meet the window openings at their joints, so stones and
// bricks stop cleanly at sills, jambs and lintels.

#[derive(Clone, Copy)]
struct Hole {
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
}

fn open_spans(x0: f32, x1: f32, y0: f32, y1: f32, holes: &[Hole]) -> Vec<(f32, f32)> {
    let mut spans = vec![(x0, x1)];
    for h in holes {
        if h.y0 >= y1 - 0.01 || h.y1 <= y0 + 0.01 {
            continue;
        }
        spans = spans
            .into_iter()
            .flat_map(|(a, b)| {
                let mut out = Vec::new();
                if h.x0 > a {
                    out.push((a, h.x0.min(b)));
                }
                if h.x1 < b {
                    out.push((h.x1.max(a), b));
                }
                out
            })
            .filter(|(a, b)| b - a > 0.02)
            .collect();
    }
    spans
}

#[allow(clippy::too_many_arguments)]
fn course(
    m: &mut Batch,
    r: &mut Rng,
    brick: bool,
    (x0, x1): (f32, f32),
    (y0, y1): (f32, f32),
    depth: f32,
    holes: &[Hole],
    row: usize,
) {
    let gap = 0.034;
    let h = y1 - y0;
    let y = (y0 + y1) * 0.5;
    for (a, b) in open_spans(x0, x1, y0, y1, holes) {
        m.block(
            vec3((a + b) * 0.5, y, 0.),
            vec3(b - a, h, depth - 0.03),
            Quat::IDENTITY,
            if brick { MORTAR } else { 0x6c7176 },
            SOLID,
        );
        let mut units = Vec::new();
        if brick {
            // Running bond on a shared lattice, so bricks line up across openings.
            let unit = 0.25;
            let shift = if row % 2 == 1 { unit * 0.5 } else { 0. };
            let mut x = ((a + shift) / unit).floor() * unit - shift;
            while x < b - 0.001 {
                units.push((x.max(a), (x + unit).min(b)));
                x += unit;
            }
        } else {
            let mut x = a;
            while x < b - 0.001 {
                let mut w = r.range(0.26, 0.58);
                if b - (x + w) < 0.16 {
                    w = b - x;
                }
                units.push((x, x + w));
                x += w;
            }
        }
        for (u0, u1) in units {
            if u1 - u0 < gap * 1.6 {
                continue;
            }
            let center = vec3((u0 + u1) * 0.5, y, 0.);
            if brick {
                let roll = r.unit();
                let col = if roll < 0.07 {
                    0x8f4433
                } else if roll < 0.13 {
                    0xd88a5e
                } else {
                    r.pick(BRICK)
                };
                m.block(
                    center,
                    vec3(u1 - u0 - gap, h - gap, depth + 0.02),
                    Quat::IDENTITY,
                    col,
                    SOLID,
                );
            } else {
                let tilt = Quat::from_rotation_z(r.range(-0.03, 0.03));
                let col = rgb(r.pick(FIELD)) * r.range(0.93, 1.06);
                let size = vec3(u1 - u0 - gap, h - gap, depth + r.range(0.0, 0.05));
                stone_block(
                    m,
                    center + Vec3::Z * r.range(-0.012, 0.012),
                    size,
                    tilt,
                    col,
                );
            }
        }
    }
}

pub fn stone_block(m: &mut Batch, center: Vec3, size: Vec3, rot: Quat, col: Vec3) {
    let half = size * 0.5;
    for (u, v, n) in [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Z, Vec3::X, Vec3::Y),
    ] {
        for s in [-1., 1.] {
            let p = center + rot * (n * half * s);
            let a = rot * (u * half * s);
            let b = rot * (v * half);
            // Lit tops and darker undersides give each stone a soft bevel.
            let shade = if n == Vec3::Y {
                if s > 0. { 1.08 } else { 0.8 }
            } else {
                1.
            };
            m.face(
                [p - a - b, p + a - b, p + a + b, p - a + b],
                rot * n * s,
                col * shade,
                SOLID,
            );
        }
    }
}

// Course boundaries pass through each required height.
fn rows(r: &mut Rng, stops: &[f32], target: f32, jitter: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let n = ((b - a) / target).round().max(1.) as usize;
        let step = (b - a) / n as f32;
        let mut last = a;
        for i in 1..=n {
            let next = if i == n {
                b
            } else {
                a + step * i as f32 + r.range(-jitter, jitter) * step
            };
            out.push((last, next));
            last = next;
        }
    }
    out
}

fn masonry(m: &mut Batch, brick: bool, posts: &[f32], b: Build) {
    let mut r = Rng(if brick { 0x5b1c7 } else { 0x2d9e1 });
    let depth = if brick { 0.29 } else { 0.35 };
    let (start, end) = (posts[0], *posts.last().unwrap());
    let low = b.low;
    let field_top = if low {
        if brick { 0.84 } else { 0.86 }
    } else {
        2.38
    };
    let hw = (b.width * 0.18).min(0.8);
    let window = b.windows && !low;
    let (sill, opening, lintel) = (0.84, 0.97, 1.99);
    let lintel_top = 2.24;
    let mut holes = Vec::new();
    if window {
        for pair in posts.windows(2) {
            let c = (pair[0] + pair[1]) * 0.5;
            let jamb = if brick { 0. } else { 0.2 };
            holes.push(Hole {
                x0: c - hw - 0.14,
                x1: c + hw + 0.14,
                y0: sill,
                y1: opening,
            });
            holes.push(Hole {
                x0: c - hw - jamb,
                x1: c + hw + jamb,
                y0: opening,
                y1: lintel,
            });
            holes.push(Hole {
                x0: c - hw - 0.2,
                x1: c + hw + 0.2,
                y0: lintel,
                y1: lintel_top,
            });
        }
    }
    // Footing course of broad, dark stones.
    let mut x = start - 0.22;
    while x < end + 0.21 {
        let w = r.range(0.42, 0.72).min(end + 0.22 - x);
        let col = rgb(r.pick(FIELD)) * r.range(0.78, 0.9);
        stone_block(
            m,
            vec3(x + w * 0.5, 0.04, 0.),
            vec3(w - 0.03, 0.32, depth + 0.06),
            Quat::IDENTITY,
            col,
        );
        x += w;
    }
    let stops: Vec<f32> = if window {
        vec![0.2, sill, opening, lintel, lintel_top, field_top]
    } else {
        vec![0.2, field_top]
    };
    let courses = if brick {
        rows(&mut r, &stops, 0.128, 0.)
    } else {
        rows(&mut r, &stops, 0.27, 0.18)
    };
    for (row, &(y0, y1)) in courses.iter().enumerate() {
        course(
            m,
            &mut r,
            brick,
            (start + 0.17, end - 0.17),
            (y0, y1),
            depth,
            &holes,
            row,
        );
    }
    if window {
        for pair in posts.windows(2) {
            let c = (pair[0] + pair[1]) * 0.5;
            masonry_window(
                m,
                &mut r,
                brick,
                c,
                hw,
                depth,
                (sill, opening, lintel, lintel_top),
            );
        }
    }
    // Quoins alternate long and short faces at every bay post.
    let quoin_top = if low { field_top + 0.2 } else { field_top };
    for (i, &x) in posts.iter().enumerate() {
        let n = ((quoin_top - 0.2) / 0.3).round().max(1.) as usize;
        let h = (quoin_top - 0.2) / n as f32;
        for k in 0..n {
            let long = (k + i) % 2 == 0;
            let col = rgb(r.pick(DRESSED)) * r.range(0.95, 1.04);
            stone_block(
                m,
                vec3(x, 0.2 + h * (k as f32 + 0.5), 0.),
                vec3(
                    if long { 0.52 } else { 0.36 },
                    h - 0.03,
                    depth + if long { 0.03 } else { 0.07 },
                ),
                Quat::IDENTITY,
                col,
            );
        }
        if low {
            cube(
                m,
                vec3(x - 0.27, quoin_top, -depth * 0.5 - 0.06),
                vec3(x + 0.27, quoin_top + 0.08, depth * 0.5 + 0.06),
                DRESSED[1],
                SOLID,
            );
            pyramid(
                m,
                Vec3::new(x, quoin_top + 0.08, 0.),
                vec2(0.2, depth * 0.5 + 0.02),
                0.2,
                DRESSED[0],
                SOLID,
            );
        }
    }
    if low {
        if brick {
            // A soldier course of bricks on end.
            let mut x = start + 0.17;
            while x < end - 0.2 {
                let w = 0.1_f32.min(end - 0.17 - x);
                let col = r.pick(BRICK);
                m.block(
                    vec3(x + w * 0.5, field_top + 0.1, 0.),
                    vec3(w - 0.022, 0.2, depth + 0.04),
                    Quat::IDENTITY,
                    col,
                    SOLID,
                );
                x += w;
            }
            cube(
                m,
                vec3(start + 0.17, field_top, -depth * 0.5 + 0.02),
                vec3(end - 0.17, field_top + 0.19, depth * 0.5 - 0.02),
                MORTAR,
                SOLID,
            );
        } else {
            // Rough capstones, each tipped a little differently.
            let mut x = start + 0.18;
            while x < end - 0.2 {
                let mut w = r.range(0.24, 0.42);
                if end - 0.18 - (x + w) < 0.14 {
                    w = end - 0.18 - x;
                }
                let h = r.range(0.1, 0.16);
                let col = rgb(r.pick(FIELD)) * r.range(0.95, 1.1);
                stone_block(
                    m,
                    vec3(
                        x + w * 0.5,
                        field_top + h * 0.5 - 0.01,
                        r.range(-0.015, 0.015),
                    ),
                    vec3(w - 0.03, h, depth + r.range(0.02, 0.07)),
                    Quat::from_rotation_z(r.range(-0.06, 0.06)),
                    col,
                );
                x += w;
            }
            for _ in 0..(end - start).max(1.) as usize {
                let p = vec3(
                    r.range(start + 0.3, end - 0.3),
                    field_top + 0.12,
                    r.range(-0.08, 0.08),
                );
                moss(m, &mut r, p, 0.12);
            }
        }
    } else {
        // Dressed cornice under the roof plate.
        let mut x = start - 0.27;
        while x < end + 0.26 {
            let w = r.range(0.5, 0.82).min(end + 0.27 - x);
            let col = rgb(r.pick(DRESSED)) * r.range(0.96, 1.03);
            stone_block(
                m,
                vec3(x + w * 0.5, 2.44, 0.),
                vec3(w - 0.025, 0.12, depth + 0.09),
                Quat::IDENTITY,
                col,
            );
            x += w;
        }
        for pair in posts.windows(2) {
            if r.unit() < 0.45 {
                let x = r.range(pair[0] + 0.35, pair[1] - 0.35);
                if !window || (x - (pair[0] + pair[1]) * 0.5).abs() > hw + 0.45 {
                    let length = r.range(0.6, 1.5);
                    ivy(
                        m,
                        &mut r,
                        vec3(x, 2.38, depth * 0.5 + 0.03),
                        length,
                        Vec3::Z,
                    );
                }
            }
        }
    }
    if !brick {
        for pair in posts.windows(2) {
            let p = vec3(
                r.range(pair[0] + 0.3, pair[1] - 0.3),
                0.21,
                depth * 0.5 + 0.02,
            );
            moss(m, &mut r, p, 0.09);
        }
    }
    for side in [-1., 1.] {
        let n = ((end - start) * 1.6) as usize;
        tufts(m, &mut r, start, end, side * (depth * 0.5 + 0.09), n);
    }
}

fn masonry_window(
    m: &mut Batch,
    r: &mut Rng,
    brick: bool,
    c: f32,
    hw: f32,
    depth: f32,
    (sill, opening, lintel, top): (f32, f32, f32, f32),
) {
    let front = depth * 0.5;
    // Projecting sill.
    cube(
        m,
        vec3(c - hw - 0.14, sill, -front - 0.01),
        vec3(c + hw + 0.14, opening - 0.01, front + 0.09),
        DRESSED[2],
        SOLID,
    );
    if brick {
        // Gauged soldier arch with a keystone.
        let n = ((hw * 2. + 0.4) / 0.092).round() as usize;
        let step = (hw * 2. + 0.4) / n as f32;
        for i in 0..n {
            let x = c - hw - 0.2 + step * (i as f32 + 0.5);
            if (x - c).abs() < 0.08 {
                continue;
            }
            m.block(
                vec3(x, (lintel + top) * 0.5, 0.),
                vec3(step - 0.024, top - lintel - 0.03, depth + 0.02),
                Quat::IDENTITY,
                r.pick(BRICK),
                SOLID,
            );
        }
        cube(
            m,
            vec3(c - hw - 0.2, lintel, -front + 0.015),
            vec3(c + hw + 0.2, top, front - 0.015),
            MORTAR,
            SOLID,
        );
        cube(
            m,
            vec3(c - 0.08, lintel - 0.03, -front - 0.02),
            vec3(c + 0.08, top + 0.03, front + 0.03),
            DRESSED[0],
            SOLID,
        );
    } else {
        stone_block(
            m,
            vec3(c, (lintel + top) * 0.5, 0.),
            vec3(hw * 2. + 0.4, top - lintel - 0.03, depth + 0.04),
            Quat::IDENTITY,
            rgb(DRESSED[0]),
        );
        // Jamb stones alternate in length.
        let n = 3;
        let h = (lintel - opening) / n as f32;
        for k in 0..n {
            for s in [-1., 1.] {
                let w = if (k + (s > 0.) as usize).is_multiple_of(2) {
                    0.2
                } else {
                    0.14
                };
                stone_block(
                    m,
                    vec3(c + s * (hw + w * 0.5), opening + h * (k as f32 + 0.5), 0.),
                    vec3(w - 0.02, h - 0.03, depth + 0.03),
                    Quat::IDENTITY,
                    rgb(r.pick(DRESSED)),
                );
            }
        }
    }
    // Recessed frame, glazing bars and a little reflected sky.
    let (y0, y1) = (opening, lintel);
    cube(
        m,
        vec3(c - hw, y0, -0.03),
        vec3(c + hw, y1, 0.0),
        GLASS,
        SOLID,
    );
    for s in [-1., 1.] {
        cube(
            m,
            vec3(c + s * hw - 0.045, y0, -0.05),
            vec3(c + s * hw + 0.045, y1, 0.04),
            DARK,
            WOOD,
        );
        let gx = c + s * hw * 0.5;
        strut(
            m,
            vec3(gx - 0.1, y1 - 0.12, 0.005),
            vec3(gx + 0.02, y1 - 0.3, 0.005),
            0.028,
            0xa9c4d6,
            SOLID,
        );
    }
    cube(
        m,
        vec3(c - hw, y1 - 0.06, -0.05),
        vec3(c + hw, y1, 0.04),
        DARK,
        WOOD,
    );
    cube(
        m,
        vec3(c - hw, y0, -0.05),
        vec3(c + hw, y0 + 0.05, 0.04),
        DARK,
        WOOD,
    );
    cube(
        m,
        vec3(c - 0.025, y0, -0.04),
        vec3(c + 0.025, y1, 0.03),
        DARK,
        WOOD,
    );
    cube(
        m,
        vec3(c - hw, (y0 + y1) * 0.5 - 0.025, -0.04),
        vec3(c + hw, (y0 + y1) * 0.5 + 0.025, 0.03),
        DARK,
        WOOD,
    );
    // Louvered shutters folded back against the front face.
    let paint = if brick { 0x6f9a5a } else { 0x4f8f9a };
    let sw = hw * 0.95;
    for s in [-1., 1.] {
        let x = c + s * (hw + 0.035 + sw * 0.5);
        let z = front + 0.045;
        m.block(
            vec3(x, (y0 + y1) * 0.5, z),
            vec3(sw, y1 - y0, 0.05),
            Quat::IDENTITY,
            paint,
            WOOD,
        );
        let slats = 6;
        for k in 0..slats {
            let y = y0 + 0.1 + (y1 - y0 - 0.2) * k as f32 / (slats - 1) as f32;
            m.block(
                vec3(x, y, z + 0.03),
                vec3(sw - 0.1, 0.035, 0.02),
                Quat::IDENTITY,
                darken(paint, 0.74),
                WOOD,
            );
        }
        for y in [y0 + 0.16, y1 - 0.16] {
            m.block(
                vec3(c + s * (hw + 0.035 + sw - 0.05), y, z + 0.035),
                vec3(0.09, 0.035, 0.02),
                Quat::IDENTITY,
                IRON,
                SOLID,
            );
        }
    }
}

pub fn darken(c: u32, f: f32) -> u32 {
    let v = rgb(c) * f * 255.;
    ((v.x as u32) << 16) | ((v.y as u32) << 8) | v.z as u32
}

// Stairs.

fn stairs(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0x51a1e);
    let (start, end) = (posts[0], *posts.last().unwrap());
    let front = STAIR_RUN * 0.5;
    for i in 0..STAIR_STEPS {
        let z0 = front - STAIR_TREAD * (i + 1) as f32;
        let z1 = front - STAIR_TREAD * i as f32;
        let top = STAIR_RISE * (i + 1) as f32;
        let riser = darken(FIELD[i % FIELD.len()], 0.8);
        cube(
            m,
            vec3(start, -0.14, z0),
            vec3(end, top - 0.05, z1 - 0.02),
            riser,
            SOLID,
        );
        // Tread slabs with a slight nosing; joints change on every step.
        for pair in posts.windows(2) {
            let mut x = pair[0];
            while x < pair[1] - 0.001 {
                let mut w = r.range(0.45, 0.85);
                if pair[1] - (x + w) < 0.25 {
                    w = pair[1] - x;
                }
                let col = rgb(r.pick(DRESSED)) * r.range(0.95, 1.04);
                stone_block(
                    m,
                    vec3(x + w * 0.5, top - 0.035, (z0 + z1) * 0.5 + 0.02),
                    vec3(w - 0.025, 0.075, STAIR_TREAD + 0.03),
                    Quat::IDENTITY,
                    col,
                );
                x += w;
            }
        }
        if r.unit() < 0.5 {
            let x = if r.unit() < 0.5 {
                start + 0.12
            } else {
                end - 0.12
            };
            moss(m, &mut r, vec3(x, top, z0 + 0.06), 0.07);
        }
    }
    // Stepped cheek walls with coping and a newel at the foot.
    for (enabled, side) in [(b.left, -1.), (b.right, 1.)] {
        if !enabled {
            continue;
        }
        let x = if side < 0. { start - 0.15 } else { end + 0.15 };
        for i in 0..STAIR_STEPS {
            let z0 = front - STAIR_TREAD * (i + 1) as f32;
            let z1 = front - STAIR_TREAD * i as f32;
            let top = STAIR_RISE * (i + 1) as f32 + 0.3;
            let col = rgb(r.pick(FIELD)) * r.range(0.92, 1.04);
            stone_block(
                m,
                vec3(x, (top - 0.14) * 0.5, (z0 + z1) * 0.5),
                vec3(0.28, top + 0.14, z1 - z0 - 0.02),
                Quat::IDENTITY,
                col,
            );
            cube(
                m,
                vec3(x - 0.17, top, z0 - 0.01),
                vec3(x + 0.17, top + 0.07, z1 + 0.01),
                DRESSED[(i + 1) % DRESSED.len()],
                SOLID,
            );
        }
        let z = front - STAIR_TREAD * 0.5;
        stone_block(
            m,
            vec3(x, 0.32, z + 0.02),
            vec3(0.36, 0.78, STAIR_TREAD + 0.06),
            Quat::IDENTITY,
            rgb(DRESSED[0]),
        );
        cube(
            m,
            vec3(x - 0.21, 0.71, z - 0.19),
            vec3(x + 0.21, 0.78, z + 0.23),
            DRESSED[2],
            SOLID,
        );
        m.ellipsoid(
            vec3(x, 0.9, z + 0.02),
            Vec3::splat(0.13),
            rgb(DRESSED[1]),
            SOLID,
            10,
            6,
        );
        tufts(m, &mut r, x - 0.25, x + 0.25, front + 0.12, 2);
    }
    tufts(
        m,
        &mut r,
        start,
        end,
        front + 0.1,
        ((end - start) * 1.5) as usize,
    );
}

// Window boxes hang under the sills of standard window walls.

fn window_boxes(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0x3b0c5);
    let bw = b.opening_half() * 2. + 0.1;
    let (z0, z1) = (0.24, 0.54);
    let (y0, y1) = (0.46, 0.74);
    for pair in posts.windows(2) {
        let c = (pair[0] + pair[1]) * 0.5;
        let (x0, x1) = (c - bw * 0.5, c + bw * 0.5);
        cube(m, vec3(x0, y0, z0), vec3(x1, y1, z1), 0xa15a35, WOOD);
        for (k, y) in [(0, y0), (1, (y0 + y1) * 0.5)] {
            let col = CEDAR[(k + 2) % CEDAR.len()];
            cube(
                m,
                vec3(x0 + 0.02, y + 0.012, z1),
                vec3(x1 - 0.02, y + (y1 - y0) * 0.5 - 0.012, z1 + 0.025),
                col,
                WOOD,
            );
        }
        for x in [x0, x1 - 0.06] {
            cube(
                m,
                vec3(x, y0 - 0.01, z1 - 0.02),
                vec3(x + 0.06, y1 + 0.01, z1 + 0.04),
                HONEY,
                WOOD,
            );
        }
        cube(
            m,
            vec3(x0 - 0.02, y1, z0 - 0.02),
            vec3(x1 + 0.02, y1 + 0.03, z1 + 0.04),
            HONEY,
            WOOD,
        );
        cube(
            m,
            vec3(x0 + 0.03, y1 - 0.04, z0 + 0.03),
            vec3(x1 - 0.03, y1 + 0.035, z1 - 0.03),
            0x5a3a2c,
            SOLID,
        );
        // Iron brackets under each end.
        for x in [x0 + bw * 0.2, x1 - bw * 0.2] {
            cube(
                m,
                vec3(x - 0.025, y0 - 0.26, z0 - 0.04),
                vec3(x + 0.025, y0, z0),
                IRON,
                SOLID,
            );
            strut(
                m,
                vec3(x, y0 - 0.24, z0 - 0.02),
                vec3(x, y0 - 0.01, z1 - 0.06),
                0.04,
                IRON,
                SOLID,
            );
        }
        // Foliage first, then flowers on top and trailing stems over the front.
        let n = (bw / 0.15) as usize;
        for i in 0..n {
            let x = x0 + 0.1 + (bw - 0.2) * (i as f32 + 0.5) / n as f32;
            let p = vec3(
                x + r.range(-0.03, 0.03),
                y1 + 0.06,
                r.range(z0 + 0.08, z1 - 0.08),
            );
            m.oval(
                p,
                vec3(0.1, 0.08, 0.1) * r.range(0.8, 1.2),
                r.pick(&[0x5f9443, 0x77a34c, 0x4c883a]),
                LEAF,
            );
        }
        let flowers = (bw / 0.2) as usize;
        let palette = [posy(&mut r), posy(&mut r), 0xed3554];
        for i in 0..flowers {
            let x = x0 + 0.1 + (bw - 0.2) * (i as f32 + r.range(0.2, 0.8)) / flowers as f32;
            let base = vec3(x, y1, r.range(z0 + 0.08, z1 - 0.06));
            let tip = base
                + vec3(
                    r.range(-0.04, 0.04),
                    r.range(0.16, 0.3),
                    r.range(-0.02, 0.04),
                );
            m.tube(base, tip, [0.014, 0.01], 0x4f8a3a, SOLID, 4);
            let col = palette[i % palette.len()];
            if i % 3 == 2 {
                // A geranium head of small clustered florets.
                for k in 0..5 {
                    let d = Vec2::from_angle(k as f32 * TAU / 5.) * 0.04;
                    m.oval(
                        tip + at(d, (k % 2) as f32 * 0.025),
                        Vec3::splat(0.035),
                        col,
                        PETAL,
                    );
                }
            } else {
                bloom(m, tip, col, r.range(0.06, 0.085));
            }
        }
        for _ in 0..(bw * 2.4) as usize {
            let x = r.range(x0 + 0.08, x1 - 0.08);
            let mut p = vec3(x, y1 + 0.02, z1 + 0.03);
            for k in 0..r.range(2., 6.) as usize {
                let next = p + vec3(
                    r.range(-0.03, 0.03),
                    -0.07,
                    if k == 0 { 0.03 } else { 0.004 },
                );
                m.tube(p, next, [0.01, 0.01], 0x4f8a3a, SOLID, 4);
                m.oval(
                    next,
                    vec3(0.04, 0.03, 0.025),
                    r.pick(&[0x7eb03c, 0x5f9443, 0x9aba3b]),
                    LEAF,
                );
                if r.unit() < 0.3 {
                    m.oval(
                        next + Vec3::Z * 0.02,
                        Vec3::splat(0.022),
                        r.pick(&[0xb1a1ff, 0xfffce0, 0x8b7bff]),
                        PETAL,
                    );
                }
                p = next;
            }
        }
    }
}

// Well.

/// One ring of stones between heights y0 and y1, offset by `phase` stones.
pub fn ring_course(
    m: &mut Batch,
    r: &mut Rng,
    (y0, y1): (f32, f32),
    (radius, thick): (f32, f32),
    count: usize,
    phase: f32,
    palette: &[u32],
) {
    for i in 0..count {
        let a = (i as f32 + phase) * TAU / count as f32;
        let dir = vec3(a.cos(), 0., a.sin());
        let tangent = vec3(-a.sin(), 0., a.cos());
        let len = TAU * radius / count as f32 - 0.035;
        let col = rgb(r.pick(palette)) * r.range(0.92, 1.06);
        stone_block(
            m,
            dir * (radius + r.range(-0.01, 0.015)) + Vec3::Y * (y0 + y1) * 0.5,
            vec3(len, y1 - y0 - 0.03, thick),
            Quat::from_rotation_arc(Vec3::X, tangent),
            col,
        );
    }
}

fn well(m: &mut Batch) {
    let mut r = Rng(0x9e11);
    ring_course(m, &mut r, (-0.14, 0.04), (0.68, 0.3), 12, 0.25, FIELD);
    for k in 0..3 {
        let y0 = 0.04 + k as f32 * 0.24;
        let phase = (k % 2) as f32 * 0.5;
        ring_course(m, &mut r, (y0, y0 + 0.24), (0.66, 0.24), 11, phase, FIELD);
    }
    ring_course(m, &mut r, (0.76, 0.86), (0.67, 0.34), 10, 0.2, DRESSED);
    m.tube(
        Vec3::Y * 0.34,
        Vec3::Y * 0.36,
        [0.56; 2],
        0x2d6f80,
        SOLID,
        14,
    );
    m.oval(
        vec3(-0.16, 0.365, 0.12),
        vec3(0.14, 0.004, 0.05),
        0x7fc3c8,
        SOLID,
    );
    for _ in 0..4 {
        let a = r.range(0., TAU);
        moss(m, &mut r, vec3(a.cos() * 0.67, 0.86, a.sin() * 0.67), 0.07);
    }
    // Posts, top plate and a small shingled gable.
    for s in [-1., 1.] {
        cube(
            m,
            vec3(s * 0.72 - 0.065, 0.7, -0.065),
            vec3(s * 0.72 + 0.065, 2.1, 0.065),
            DARK,
            WOOD,
        );
        strut(
            m,
            vec3(s * 0.72, 1.72, 0.),
            vec3(s * 0.42, 2.06, 0.),
            0.06,
            DARK,
            WOOD,
        );
        cube(
            m,
            vec3(s * 0.72 - 0.03, 2.08, -0.03),
            vec3(s * 0.72 + 0.03, 2.64, 0.03),
            DARK,
            WOOD,
        );
    }
    cube(
        m,
        vec3(-0.86, 2.06, -0.07),
        vec3(0.86, 2.15, 0.07),
        0x8a4a30,
        WOOD,
    );
    gable(m, &mut r, vec3(0., 2.1, 0.), 1.02, 0.74, 0.56, 0.);
    // Windlass, rope and bucket.
    m.tube(
        vec3(-0.78, 1.5, 0.),
        vec3(0.9, 1.5, 0.),
        [0.055; 2],
        0xb9814d,
        WOOD,
        8,
    );
    m.tube(
        vec3(-0.22, 1.5, 0.),
        vec3(0.22, 1.5, 0.),
        [0.09; 2],
        ROPE,
        SOLID,
        10,
    );
    for x in [-0.15, -0.05, 0.05, 0.15] {
        m.tube(
            vec3(x - 0.008, 1.5, 0.),
            vec3(x + 0.008, 1.5, 0.),
            [0.093; 2],
            0xc49a55,
            SOLID,
            10,
        );
    }
    strut(
        m,
        vec3(0.9, 1.5, 0.),
        vec3(0.95, 1.22, 0.),
        0.05,
        IRON,
        SOLID,
    );
    m.tube(
        vec3(0.95, 1.22, 0.),
        vec3(1.1, 1.22, 0.),
        [0.035; 2],
        0xb9814d,
        WOOD,
        6,
    );
    m.tube(
        vec3(0.12, 1.42, 0.05),
        vec3(0.12, 1.2, 0.05),
        [0.016; 2],
        ROPE,
        SOLID,
        4,
    );
    bucket(m, vec3(0.12, 0.92, 0.05), 0.13, false);
    bucket(m, vec3(0.98, 0., 0.58), 0.16, true);
    for _ in 0..7 {
        let a = r.range(0., TAU);
        let p = Vec2::from_angle(a) * r.range(0.86, 1.05);
        land::tuft(m, &mut r, p, |_| 0.);
    }
    for k in 0..3 {
        let a = -0.6 + k as f32 * 0.5;
        let p = at(Vec2::from_angle(a) * 0.92, 0.);
        m.tube(p, p + Vec3::Y * 0.22, [0.012, 0.01], 0x4f8a3a, SOLID, 4);
        bloom(
            m,
            p + Vec3::Y * 0.22,
            [0xfffce0, 0xffd839, 0xb1a1ff][k],
            0.07,
        );
    }
}

pub fn bucket(m: &mut Batch, base: Vec3, radius: f32, water: bool) {
    let h = radius * 1.7;
    m.tube(
        base,
        base + Vec3::Y * h,
        [radius * 0.85, radius],
        0xc47a44,
        WOOD,
        10,
    );
    for y in [0.2, 0.78] {
        let p = base + Vec3::Y * h * y;
        let rr = radius * (0.85 + 0.15 * y) + 0.008;
        m.tube(p, p + Vec3::Y * 0.03, [rr; 2], IRON, SOLID, 10);
    }
    let top = base + Vec3::Y * (h - 0.02);
    m.tube(
        top,
        top + Vec3::Y * 0.01,
        [radius * 0.9; 2],
        if water { 0x3f8a99 } else { 0x7a4a30 },
        SOLID,
        10,
    );
    for s in [-1., 1.] {
        strut(
            m,
            top + Vec3::X * s * radius,
            base + Vec3::Y * (h + radius * 0.9),
            0.016,
            IRON,
            SOLID,
        );
    }
}

/// A shingled gable with its ridge along local X, rotated by `yaw`.
fn gable(m: &mut Batch, r: &mut Rng, origin: Vec3, half: f32, run: f32, rise: f32, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let place = |p: Vec3| origin + turn * p;
    for side in [1., -1.] {
        let rot = Quat::from_rotation_x(side * rise.atan2(run));
        let span = rise.hypot(run);
        let rows = (span / 0.17).ceil() as usize;
        let step = span / rows as f32;
        let point = |x: f32, h: f32, t: f32| vec3(x, rise, 0.) + rot * vec3(0., h, side * t);
        for i in 0..rows {
            let t = step * (i as f32 + 0.5);
            let unit = 0.24;
            let mut x = -half - if i % 2 == 1 { unit * 0.5 } else { 0. };
            while x < half - 0.001 {
                let x0 = x.max(-half);
                let x1 = (x + unit).min(half);
                m.block(
                    place(point((x0 + x1) * 0.5, 0.035, t + 0.02)),
                    vec3(x1 - x0 - 0.012, 0.06, step + 0.05),
                    turn * rot * Quat::from_rotation_x(-side * 0.09),
                    r.pick(SHINGLE),
                    WOOD,
                );
                x += unit;
            }
        }
        m.block(
            place(point(0., -0.02, span * 0.5)),
            vec3(half * 2. - 0.1, 0.04, span),
            turn * rot,
            0x7a4130,
            WOOD,
        );
        for s in [-1., 1.] {
            m.block(
                place(point(s * (half - 0.03), 0.03, span * 0.5 + 0.03)),
                vec3(0.07, 0.1, span + 0.08),
                turn * rot,
                DARK,
                WOOD,
            );
        }
    }
    m.block(
        place(vec3(0., rise + 0.06, 0.)),
        vec3(half * 2. + 0.06, 0.08, 0.12),
        turn,
        DARK,
        WOOD,
    );
}

// Benches and tables share a post at every section joint.

fn bench(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0xbe7c);
    let last = posts.len() - 1;
    let seat = 0.5;
    let back = |y: f32| -0.17 - 0.1 * (y + 0.08) / 1.13;
    for (i, &x) in posts.iter().enumerate() {
        cube(
            m,
            vec3(x - 0.05, -0.08, 0.15),
            vec3(x + 0.05, seat - 0.04, 0.25),
            DARK,
            WOOD,
        );
        strut(
            m,
            vec3(x, -0.08, -0.17),
            vec3(x, 1.05, -0.27),
            0.1,
            DARK,
            WOOD,
        );
        cube(
            m,
            vec3(x - 0.04, seat - 0.12, -0.22),
            vec3(x + 0.04, seat - 0.04, 0.27),
            0x8a4a30,
            WOOD,
        );
        cube(
            m,
            vec3(x - 0.035, 0.1, -0.2),
            vec3(x + 0.035, 0.16, 0.22),
            0x8a4a30,
            WOOD,
        );
        for z in [0.27, -0.24] {
            m.oval(
                vec3(x + 0.055, seat - 0.08, z),
                Vec3::splat(0.022),
                IRON,
                SOLID,
            );
        }
        let arm = (i == 0 && b.left) || (i == last && b.right);
        if arm {
            cube(
                m,
                vec3(x - 0.05, 0.76, -0.24),
                vec3(x + 0.05, 0.82, 0.33),
                HONEY,
                WOOD,
            );
            cube(
                m,
                vec3(x - 0.035, seat - 0.04, 0.2),
                vec3(x + 0.035, 0.77, 0.27),
                DARK,
                WOOD,
            );
            m.ellipsoid(
                vec3(x, 0.79, 0.33),
                vec3(0.06, 0.05, 0.05),
                rgb(HONEY),
                WOOD,
                8,
                5,
            );
        }
    }
    for (j, pair) in posts.windows(2).enumerate() {
        let x0 = pair[0] - if j == 0 { 0.1 } else { 0. };
        let x1 = pair[1] + if j + 2 == posts.len() { 0.1 } else { 0. };
        for z in [-0.14, 0.03, 0.2] {
            let col = r.pick(CEDAR);
            cube(
                m,
                vec3(x0 + 0.006, seat - 0.035, z - 0.072),
                vec3(x1 - 0.006, seat + 0.03, z + 0.072),
                col,
                WOOD,
            );
        }
        for y in [0.68, 0.92] {
            let col = r.pick(CEDAR);
            m.block(
                vec3((x0 + x1) * 0.5, y, back(y) + 0.06),
                vec3(x1 - x0 - 0.012, 0.15, 0.05),
                Quat::from_rotation_x(-0.088),
                col,
                WOOD,
            );
        }
    }
}

fn table(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0x7ab1e);
    let top = 0.86;
    let (start, end) = (posts[0], *posts.last().unwrap());
    for &x in posts {
        cube(
            m,
            vec3(x - 0.07, -0.06, -0.44),
            vec3(x + 0.07, 0.08, 0.44),
            DARK,
            WOOD,
        );
        cube(
            m,
            vec3(x - 0.065, 0.06, -0.065),
            vec3(x + 0.065, top - 0.08, 0.065),
            0x8a4a30,
            WOOD,
        );
        cube(
            m,
            vec3(x - 0.06, top - 0.16, -0.46),
            vec3(x + 0.06, top - 0.08, 0.46),
            DARK,
            WOOD,
        );
        for s in [-1., 1.] {
            strut(
                m,
                vec3(x, 0.08, s * 0.32),
                vec3(x, 0.42, s * 0.05),
                0.05,
                DARK,
                WOOD,
            );
        }
    }
    cube(
        m,
        vec3(start - 0.1, 0.28, -0.04),
        vec3(end + 0.1, 0.36, 0.04),
        0x9a5634,
        WOOD,
    );
    for x in [start - 0.12, end + 0.12] {
        cube(
            m,
            vec3(x - 0.03, 0.26, -0.05),
            vec3(x + 0.03, 0.38, 0.05),
            HONEY,
            WOOD,
        );
    }
    for s in [-1., 1.] {
        cube(
            m,
            vec3(start - 0.02, top - 0.17, s * 0.44 - 0.025),
            vec3(end + 0.02, top - 0.08, s * 0.44 + 0.025),
            0x9a5634,
            WOOD,
        );
    }
    for (j, pair) in posts.windows(2).enumerate() {
        let x0 = pair[0] - if j == 0 { 0.14 } else { 0. };
        let x1 = pair[1] + if j + 2 == posts.len() { 0.14 } else { 0. };
        for k in 0..4 {
            let z = -0.39 + k as f32 * 0.26;
            let col = r.pick(&[0xd18c52, 0xc47a44, 0xd69959, 0xcd8146]);
            cube(
                m,
                vec3(x0 + 0.005, top - 0.08, z - 0.125),
                vec3(x1 - 0.005, top, z + 0.125),
                col,
                WOOD,
            );
        }
        if b.dressed {
            setting(m, &mut r, pair[0], pair[1], top, b.lit);
        }
    }
}

fn setting(out: &mut Batch, r: &mut Rng, x0: f32, x1: f32, top: f32, lit: bool) {
    let slots = [0.22, 0.5, 0.78];
    let first = (r.unit() * 6.) as usize;
    for (k, f) in slots.into_iter().enumerate() {
        let x = x0 + (x1 - x0) * f + r.range(-0.06, 0.06);
        let z = r.range(-0.2, 0.16);
        let mut item = Batch::default();
        let m = &mut item;
        let p = Vec3::ZERO;
        match (first + k) % 6 {
            0 => {
                m.tube(p, p + Vec3::Y * 0.02, [0.17, 0.16], 0xfff1d6, SOLID, 12);
                m.oval(
                    p + vec3(-0.04, 0.08, 0.),
                    Vec3::splat(0.065),
                    0xe8433a,
                    SOLID,
                );
                m.oval(
                    p + vec3(0.07, 0.07, 0.04),
                    Vec3::splat(0.055),
                    0x9bd34a,
                    SOLID,
                );
                m.tube(
                    p + vec3(-0.04, 0.14, 0.),
                    p + vec3(-0.03, 0.18, 0.),
                    [0.008; 2],
                    0x6b4a2b,
                    SOLID,
                    4,
                );
            }
            1 => {
                m.tube(p, p + Vec3::Y * 0.16, [0.06, 0.065], 0xd9a066, WOOD, 10);
                m.tube(
                    p + Vec3::Y * 0.15,
                    p + Vec3::Y * 0.155,
                    [0.052; 2],
                    0xf3e3b8,
                    SOLID,
                    10,
                );
                strut(
                    m,
                    p + vec3(0.06, 0.13, 0.),
                    p + vec3(0.11, 0.1, 0.),
                    0.022,
                    0xb8794a,
                    WOOD,
                );
                strut(
                    m,
                    p + vec3(0.11, 0.1, 0.),
                    p + vec3(0.06, 0.04, 0.),
                    0.022,
                    0xb8794a,
                    WOOD,
                );
            }
            2 => {
                m.ellipsoid(
                    p + Vec3::Y * 0.07,
                    vec3(0.19, 0.08, 0.1),
                    rgb(0xd99a4e),
                    SOLID,
                    10,
                    6,
                );
                for dx in [-0.08, 0., 0.08] {
                    m.oval(
                        p + vec3(dx, 0.14, 0.),
                        vec3(0.012, 0.012, 0.07),
                        0xf2c983,
                        SOLID,
                    );
                }
            }
            3 => {
                m.ellipsoid(
                    p + Vec3::Y * 0.12,
                    vec3(0.1, 0.12, 0.1),
                    rgb(0xd2774a),
                    SOLID,
                    10,
                    6,
                );
                m.tube(
                    p + Vec3::Y * 0.2,
                    p + Vec3::Y * 0.3,
                    [0.045, 0.055],
                    0xd2774a,
                    SOLID,
                    8,
                );
                m.tube(
                    p + vec3(-0.09, 0.22, 0.),
                    p + vec3(-0.12, 0.12, 0.),
                    [0.015; 2],
                    0xb8603d,
                    SOLID,
                    4,
                );
            }
            4 => {
                m.tube(p, p + Vec3::Y * 0.03, [0.09, 0.11], IRON, SOLID, 10);
                m.tube(
                    p + Vec3::Y * 0.03,
                    p + Vec3::Y * 0.2,
                    [0.03; 2],
                    0xfff3d6,
                    SOLID,
                    8,
                );
                if lit {
                    m.oval(
                        p + Vec3::Y * 0.25,
                        vec3(0.025, 0.05, 0.025),
                        0xffc94a,
                        SPARK,
                    );
                }
            }
            _ => {
                m.ellipsoid(
                    p + Vec3::Y * 0.05,
                    vec3(0.17, 0.07, 0.17),
                    rgb(0xb9814d),
                    WOOD,
                    12,
                    5,
                );
                for (i, col) in [0xe8433a, 0xffa531, 0x9bd34a, 0xe8433a]
                    .into_iter()
                    .enumerate()
                {
                    let d = Vec2::from_angle(i as f32 * 1.7) * 0.07;
                    m.oval(
                        p + at(d, 0.12 + (i / 3) as f32 * 0.04),
                        Vec3::splat(0.06),
                        col,
                        SOLID,
                    );
                }
            }
        }
        item.scale(1.3);
        item.translate(vec3(x, top, z));
        out.append(item);
    }
}

// Containers and lamps.

fn barrel(m: &mut Batch) {
    let mut r = Rng(0xba11e1);
    let profile = [
        (0., 0.31),
        (0.12, 0.355),
        (0.5, 0.385),
        (0.88, 0.355),
        (1., 0.31),
    ];
    let staves = 14;
    let point = |i: usize, (y, rad): (f32, f32)| {
        let a = TAU * i as f32 / staves as f32;
        vec3(a.cos() * rad, y, a.sin() * rad)
    };
    for i in 0..staves {
        let col = rgb(r.pick(CEDAR)) * r.range(0.9, 1.05);
        for pair in profile.windows(2) {
            let (a, b) = (point(i, pair[0]), point(i, pair[1]));
            let (c, d) = (point(i + 1, pair[1]), point(i + 1, pair[0]));
            let n = (b - a).cross(d - a).normalize();
            let n = if n.dot(a + c) < 0. { -n } else { n };
            m.face([a, b, c, d], n, col, WOOD);
        }
    }
    m.tube(Vec3::ZERO, Vec3::Y * 0.01, [0.31; 2], 0x8a4a30, WOOD, 14);
    m.tube(Vec3::Y * 0.93, Vec3::Y * 0.955, [0.3; 2], HONEY, WOOD, 14);
    for x in [-0.1, 0.1] {
        cube(
            m,
            vec3(x - 0.008, 0.955, -0.28),
            vec3(x + 0.008, 0.958, 0.28),
            0xa96a3c,
            WOOD,
        );
    }
    cube(
        m,
        vec3(-0.12, 0.955, -0.03),
        vec3(0.12, 0.99, 0.03),
        DARK,
        WOOD,
    );
    for (y, rad) in [(0.1, 0.353), (0.27, 0.377), (0.7, 0.377), (0.86, 0.358)] {
        m.tube(
            Vec3::Y * (y - 0.025),
            Vec3::Y * (y + 0.025),
            [rad + 0.012; 2],
            IRON,
            SOLID,
            14,
        );
    }
    m.tube(
        vec3(0., 0.22, 0.34),
        vec3(0., 0.22, 0.46),
        [0.035, 0.03],
        HONEY,
        WOOD,
        6,
    );
    cube(
        m,
        vec3(-0.012, 0.24, 0.41),
        vec3(0.012, 0.31, 0.44),
        DARK,
        WOOD,
    );
}

fn crate_box(m: &mut Batch) {
    let mut r = Rng(0xc7a7e);
    let s = 0.39;
    cube(
        m,
        vec3(-s + 0.02, 0., -s + 0.02),
        vec3(s - 0.02, 2. * s - 0.02, s - 0.02),
        0x8f4c2e,
        WOOD,
    );
    // Boards on all four sides and the lid.
    for k in 0..3 {
        let y0 = 0.04 + k as f32 * 0.245;
        for (n, t) in [
            (Vec3::Z, Vec3::X),
            (-Vec3::Z, Vec3::X),
            (Vec3::X, Vec3::Z),
            (-Vec3::X, Vec3::Z),
        ] {
            let center = n * (s - 0.015) + Vec3::Y * (y0 + 0.11);
            m.block(
                center,
                t * (2. * s - 0.08) + Vec3::Y * 0.215 + n.abs() * 0.025,
                Quat::IDENTITY,
                r.pick(CEDAR),
                WOOD,
            );
        }
        let z = -s + 0.13 + k as f32 * 0.26;
        m.block(
            vec3(0., 2. * s - 0.005, z),
            vec3(2. * s - 0.08, 0.025, 0.235),
            Quat::IDENTITY,
            r.pick(CEDAR),
            WOOD,
        );
    }
    let frame = 0x9a5634;
    for &(a, b) in &[
        (vec3(-s, 0., -s), vec3(s, 0.07, -s + 0.07)),
        (vec3(-s, 0., s - 0.07), vec3(s, 0.07, s)),
        (vec3(-s, 2. * s - 0.07, -s), vec3(s, 2. * s, -s + 0.07)),
        (vec3(-s, 2. * s - 0.07, s - 0.07), vec3(s, 2. * s, s)),
        (vec3(-s, 0., -s), vec3(-s + 0.07, 0.07, s)),
        (vec3(s - 0.07, 0., -s), vec3(s, 0.07, s)),
        (vec3(-s, 2. * s - 0.07, -s), vec3(-s + 0.07, 2. * s, s)),
        (vec3(s - 0.07, 2. * s - 0.07, -s), vec3(s, 2. * s, s)),
    ] {
        cube(m, a - 0.006, b + 0.006, frame, WOOD);
    }
    for x in [-s, s - 0.07] {
        for z in [-s, s - 0.07] {
            cube(
                m,
                vec3(x, 0., z) - 0.006,
                vec3(x + 0.07, 2. * s, z + 0.07) + 0.006,
                frame,
                WOOD,
            );
        }
    }
    // Diagonal braces and nail heads on the two faces in view.
    strut(
        m,
        vec3(-s + 0.08, 0.1, s + 0.012),
        vec3(s - 0.08, 2. * s - 0.1, s + 0.012),
        0.07,
        frame,
        WOOD,
    );
    strut(
        m,
        vec3(s + 0.012, 0.1, s - 0.08),
        vec3(s + 0.012, 2. * s - 0.1, -s + 0.08),
        0.07,
        frame,
        WOOD,
    );
    for x in [-s + 0.035, s - 0.035] {
        for y in [0.035, 2. * s - 0.035] {
            m.oval(vec3(x, y, s + 0.012), Vec3::splat(0.014), IRON, SOLID);
        }
    }
}

pub fn lantern(m: &mut Batch, base: Vec3, s: f32, lit: bool) {
    let h = 0.3 * s;
    let w = 0.09 * s;
    cube(
        m,
        base + vec3(-0.12, 0., -0.12) * s,
        base + vec3(0.12, 0.05, 0.12) * s,
        IRON,
        SOLID,
    );
    let glass = base + Vec3::Y * (0.05 * s + h * 0.5);
    if lit {
        m.block(glass, vec3(2. * w, h, 2. * w), Quat::IDENTITY, GLOW, SPARK);
        m.oval(
            glass - Vec3::Y * 0.02 * s,
            vec3(0.035, 0.07, 0.035) * s,
            0xfff6c8,
            SPARK,
        );
    } else {
        m.block(
            glass,
            vec3(2. * w, h, 2. * w),
            Quat::IDENTITY,
            0x4a5a6a,
            SOLID,
        );
        m.tube(
            glass - Vec3::Y * h * 0.45,
            glass - Vec3::Y * h * 0.1,
            [0.03 * s; 2],
            0xfff3d6,
            SOLID,
            6,
        );
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = base + vec3(x * w, 0., z * w);
            cube(
                m,
                p + vec3(-0.018, 0.04, -0.018) * s,
                p + vec3(0.018, 0.4, 0.018) * s,
                IRON,
                SOLID,
            );
        }
    }
    for n in [Vec3::X, Vec3::Z] {
        let across = Vec3::ONE - n - Vec3::Y;
        for side in [-1., 1.] {
            m.block(
                glass + n * side * (w + 0.004 * s),
                across * 2. * w + Vec3::Y * 0.02 * s + n * 0.012 * s,
                Quat::IDENTITY,
                IRON,
                SOLID,
            );
        }
    }
    let roof = base + Vec3::Y * (0.05 * s + h);
    cube(
        m,
        roof + vec3(-0.13, 0., -0.13) * s,
        roof + vec3(0.13, 0.04, 0.13) * s,
        IRON,
        SOLID,
    );
    pyramid(
        m,
        roof + Vec3::Y * 0.04 * s,
        Vec2::splat(0.11 * s),
        0.13 * s,
        IRON,
        SOLID,
    );
    let ring = roof + Vec3::Y * 0.22 * s;
    for i in 0..8 {
        let a = |k: usize| {
            ring + vec3((k as f32 * TAU / 8.).cos(), (k as f32 * TAU / 8.).sin(), 0.) * 0.055 * s
        };
        strut(m, a(i), a(i + 1), 0.016 * s, IRON, SOLID);
    }
}

fn street_lamp(m: &mut Batch, lit: bool) {
    stone_block(
        m,
        Vec3::Y * 0.1,
        vec3(0.5, 0.4, 0.5),
        Quat::IDENTITY,
        rgb(DRESSED[1]),
    );
    stone_block(
        m,
        Vec3::Y * 0.34,
        vec3(0.42, 0.09, 0.42),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    m.tube(Vec3::Y * 0.38, Vec3::Y * 2.62, [0.07, 0.05], IRON, SOLID, 8);
    for (y, rad, h) in [(0.4, 0.11, 0.1), (1.25, 0.08, 0.05), (2.42, 0.085, 0.06)] {
        m.tube(Vec3::Y * y, Vec3::Y * (y + h), [rad; 2], IRON, SOLID, 8);
    }
    // Scrolled brackets under the lamp head.
    for k in 0..4 {
        let d = Vec2::from_angle(k as f32 * FRAC_PI_2 + PI / 4.);
        let a = at(d * 0.05, 2.36);
        let b = at(d * 0.17, 2.56);
        strut(m, a, b, 0.03, IRON, SOLID);
        m.oval(at(d * 0.18, 2.52), Vec3::splat(0.035), IRON, SOLID);
    }
    lantern(m, Vec3::Y * 2.6, 1.55, lit);
    m.oval(Vec3::Y * 3.32, Vec3::splat(0.05), IRON, SOLID);
}

// Market stalls repeat a striped awning and produce counter per section.

fn stall(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0x57a11);
    let (start, end) = (posts[0], *posts.last().unwrap());
    let (zf, zb) = (0.62, -0.62);
    let (front_top, back_top) = (2.18, 2.58);
    for &x in posts {
        cube(
            m,
            vec3(x - 0.055, -0.1, zf - 0.055),
            vec3(x + 0.055, front_top, zf + 0.055),
            DARK,
            WOOD,
        );
        cube(
            m,
            vec3(x - 0.055, -0.1, zb - 0.055),
            vec3(x + 0.055, back_top, zb + 0.055),
            DARK,
            WOOD,
        );
        strut(
            m,
            vec3(x, back_top - 0.02, zb),
            vec3(x, front_top - 0.02, zf + 0.2),
            0.07,
            DARK,
            WOOD,
        );
    }
    cube(
        m,
        vec3(start - 0.08, front_top - 0.1, zf - 0.05),
        vec3(end + 0.08, front_top, zf + 0.05),
        0x8a4a30,
        WOOD,
    );
    cube(
        m,
        vec3(start - 0.08, back_top - 0.1, zb - 0.05),
        vec3(end + 0.08, back_top, zb + 0.05),
        0x8a4a30,
        WOOD,
    );
    // Awning stripes run down the slope, with a scalloped valance in front.
    let (a0, a1) = (
        vec2(back_top + 0.06, zb - 0.1),
        vec2(front_top + 0.04, zf + 0.3),
    );
    let n = vec3(0., a1.y - a0.y, a0.x - a1.x).normalize();
    let n = if n.y < 0. { -n } else { n };
    let stripes = ((end - start + 0.2) / 0.25).round() as usize;
    let sw = (end - start + 0.2) / stripes as f32;
    for i in 0..stripes {
        let x0 = start - 0.1 + sw * i as f32;
        let x1 = x0 + sw;
        let col = if i % 2 == 0 { 0xfff1d0 } else { 0xe0533d };
        m.face(
            [
                vec3(x0, a0.x, a0.y),
                vec3(x1, a0.x, a0.y),
                vec3(x1, a1.x, a1.y),
                vec3(x0, a1.x, a1.y),
            ],
            n,
            rgb(col),
            CANVAS,
        );
        let z = a1.y + 0.002;
        let y = a1.x;
        m.face(
            [
                vec3(x0, y, z),
                vec3(x1, y, z),
                vec3(x1, y - 0.16, z),
                vec3(x0, y - 0.16, z),
            ],
            Vec3::Z,
            rgb(if i % 2 == 0 { 0xe0533d } else { 0xfff1d0 }),
            CANVAS,
        );
        m.tri(
            [
                vec3(x0, y - 0.16, z),
                vec3(x1, y - 0.16, z),
                vec3((x0 + x1) * 0.5, y - 0.26, z),
            ],
            Vec3::Z,
            rgb(if i % 2 == 0 { 0xe0533d } else { 0xfff1d0 }),
            CANVAS,
            [0.; 3],
        );
    }
    for (j, pair) in posts.windows(2).enumerate() {
        let (x0, x1) = (pair[0] + 0.06, pair[1] - 0.06);
        // Counter with vertical boards and an overhanging top.
        cube(m, vec3(x0, -0.06, 0.2), vec3(x1, 0.92, 0.6), 0x8f4c2e, WOOD);
        let boards = ((x1 - x0) / 0.2).round() as usize;
        let bw = (x1 - x0) / boards as f32;
        for k in 0..boards {
            let x = x0 + bw * k as f32;
            cube(
                m,
                vec3(x + 0.008, -0.04, 0.6),
                vec3(x + bw - 0.008, 0.9, 0.625),
                r.pick(CEDAR),
                WOOD,
            );
        }
        cube(
            m,
            vec3(x0 - 0.04, 0.92, 0.14),
            vec3(x1 + 0.04, 0.98, 0.7),
            HONEY,
            WOOD,
        );
        cube(
            m,
            vec3(x0, 0.5, -0.58),
            vec3(x1, 0.56, -0.22),
            0xa15a35,
            WOOD,
        );
        if b.dressed {
            for (k, f) in [0.27, 0.73].into_iter().enumerate() {
                let x = x0 + (x1 - x0) * f;
                produce_crate(
                    m,
                    &mut r,
                    vec3(x, 0.98, 0.42),
                    (x1 - x0) * 0.4,
                    (j * 2 + k) % PRODUCE.len(),
                );
            }
            produce_crate(
                m,
                &mut r,
                vec3((x0 + x1) * 0.5, 0.56, -0.4),
                (x1 - x0) * 0.55,
                (j * 3 + 2) % PRODUCE.len(),
            );
            // Herb bundles drying under the front beam.
            for f in [0.18, 0.82] {
                let x = x0 + (x1 - x0) * f;
                let top = vec3(x, front_top - 0.1, zf);
                m.tube(top, top - Vec3::Y * 0.2, [0.008; 2], ROPE, SOLID, 4);
                for k in 0..5 {
                    let d = Vec2::from_angle(k as f32 * TAU / 5.) * 0.035;
                    m.oval(
                        top - Vec3::Y * 0.3 + at(d, 0.),
                        vec3(0.03, 0.09, 0.03),
                        r.pick(&[0x7eb03c, 0x9aba3b, 0xc9b25a]),
                        LEAF,
                    );
                }
            }
        }
        if j == 0 {
            // A small sign hangs from the beam.
            let c = vec3((x0 + x1) * 0.5, front_top - 0.38, zf + 0.06);
            for s in [-1., 1.] {
                m.tube(
                    c + vec3(s * 0.2, 0.1, 0.),
                    c + vec3(s * 0.2, 0.28, 0.),
                    [0.008; 2],
                    ROPE,
                    SOLID,
                    4,
                );
            }
            m.block(c, vec3(0.56, 0.2, 0.035), Quat::IDENTITY, 0x3f4a44, WOOD);
            m.block(
                c + Vec3::Z * 0.0,
                vec3(0.62, 0.26, 0.025),
                Quat::IDENTITY,
                HONEY,
                WOOD,
            );
            for (k, w) in [0.3, 0.2].into_iter().enumerate() {
                m.block(
                    c + vec3(-0.05 + k as f32 * 0.05, 0.035 - k as f32 * 0.07, 0.02),
                    vec3(w, 0.025, 0.01),
                    Quat::IDENTITY,
                    0xfff6e0,
                    SOLID,
                );
            }
        }
    }
    tufts(
        &mut *m,
        &mut r,
        start,
        end,
        zf + 0.15,
        ((end - start) * 1.2) as usize,
    );
}

const PRODUCE: [(u32, u32, f32); 6] = [
    (0xe8433a, 0xf06548, 0.07),
    (0xff9a2e, 0xffb347, 0.068),
    (0x8fcc5a, 0x6fb04a, 0.1),
    (0xd99a4e, 0xe8b468, 0.085),
    (0xffd84a, 0xf5c531, 0.06),
    (0x7b4aa8, 0x9361c0, 0.07),
];

fn produce_crate(m: &mut Batch, r: &mut Rng, base: Vec3, width: f32, kind: usize) {
    let (a, b, size) = PRODUCE[kind];
    let tilt = Quat::from_rotation_x(0.22);
    let depth = 0.32;
    let place = |p: Vec3| base + tilt * p;
    m.block(
        place(Vec3::Y * 0.04),
        vec3(width, 0.08, depth),
        tilt,
        0xa15a35,
        WOOD,
    );
    for s in [-1., 1.] {
        m.block(
            place(vec3(0., 0.08, s * depth * 0.5)),
            vec3(width + 0.03, 0.14, 0.03),
            tilt,
            r.pick(CEDAR),
            WOOD,
        );
        m.block(
            place(vec3(s * width * 0.5, 0.08, 0.)),
            vec3(0.03, 0.14, depth),
            tilt,
            HONEY,
            WOOD,
        );
    }
    let cols = (width / (size * 1.8)).max(1.) as usize;
    let rows = (depth / (size * 1.8)).max(1.) as usize;
    for i in 0..cols {
        for j in 0..rows {
            let x = -width * 0.5 + width * (i as f32 + 0.5) / cols as f32 + r.range(-0.01, 0.01);
            let z = -depth * 0.5 + depth * (j as f32 + 0.5) / rows as f32;
            let p = place(vec3(x, 0.1 + size * 0.6, z));
            if kind == 3 {
                m.ellipsoid(
                    p,
                    vec3(size * 1.1, size * 0.65, size * 0.75),
                    rgb(if (i + j) % 2 == 0 { a } else { b }),
                    SOLID,
                    8,
                    5,
                );
            } else if kind == 5 {
                m.ellipsoid(
                    p,
                    vec3(size * 1.3, size * 0.8, size * 0.8),
                    rgb(a),
                    SOLID,
                    8,
                    5,
                );
                m.tube(
                    p + vec3(size * 1.2, 0., 0.),
                    p + vec3(size * 1.6, 0.02, 0.),
                    [0.014; 2],
                    0x5f8a3a,
                    SOLID,
                    4,
                );
            } else {
                m.oval(
                    p,
                    Vec3::splat(size),
                    if r.unit() < 0.6 { a } else { b },
                    SOLID,
                );
            }
        }
    }
    // A second layer heaped in the middle.
    for i in 0..cols.saturating_sub(1) {
        let x = -width * 0.5 + width * (i as f32 + 1.) / cols as f32;
        let p = place(vec3(x, 0.1 + size * 1.6, 0.));
        m.oval(p, Vec3::splat(size), if kind == 3 { b } else { a }, SOLID);
    }
}

// Cart, with its long axis along X so its collision capsule follows it.

fn cart(m: &mut Batch, dressed: bool) {
    let mut r = Rng(0xca27);
    let bed = 0.62;
    let (x0, x1) = (-0.85, 0.65);
    for s in [-1., 1.] {
        cube(
            m,
            vec3(x0, bed - 0.1, s * 0.3 - 0.05),
            vec3(1.55, bed, s * 0.3 + 0.05),
            DARK,
            WOOD,
        );
        m.tube(
            vec3(1.42, bed - 0.05, s * 0.3),
            vec3(1.6, bed - 0.05, s * 0.3),
            [0.045; 2],
            HONEY,
            WOOD,
            6,
        );
    }
    for k in 0..4 {
        let z = -0.375 + k as f32 * 0.25;
        cube(
            m,
            vec3(x0, bed, z - 0.118),
            vec3(x1, bed + 0.06, z + 0.118),
            r.pick(CEDAR),
            WOOD,
        );
    }
    for s in [-1., 1.] {
        for (y0, y1) in [(0.72, 0.83), (0.88, 0.99)] {
            cube(
                m,
                vec3(x0, y0, s * 0.5 - 0.03),
                vec3(x1, y1, s * 0.5 + 0.03),
                r.pick(CEDAR),
                WOOD,
            );
        }
        for x in [x0 + 0.04, -0.1, x1 - 0.04] {
            cube(
                m,
                vec3(x - 0.04, bed - 0.04, s * 0.5 - 0.045),
                vec3(x + 0.04, 1.03, s * 0.5 + 0.045),
                DARK,
                WOOD,
            );
        }
    }
    for x in [x0, x1] {
        cube(
            m,
            vec3(x - 0.03, bed + 0.05, -0.47),
            vec3(x + 0.03, 0.86, 0.47),
            r.pick(CEDAR),
            WOOD,
        );
    }
    // A prop stick keeps the bed level.
    strut(
        m,
        vec3(1.18, -0.04, 0.),
        vec3(1.2, bed - 0.08, 0.),
        0.06,
        DARK,
        WOOD,
    );
    cube(
        m,
        vec3(1.15, bed - 0.12, -0.32),
        vec3(1.25, bed - 0.06, 0.32),
        DARK,
        WOOD,
    );
    let hub = vec3(-0.1, 0.5, 0.);
    m.tube(
        hub - Vec3::Z * 0.74,
        hub + Vec3::Z * 0.74,
        [0.045; 2],
        IRON,
        SOLID,
        6,
    );
    for s in [-1., 1.] {
        let c = hub + Vec3::Z * s * 0.64;
        let rim = 0.5;
        let n = 16;
        for i in 0..n {
            let a = |k: usize| {
                c + vec3(
                    (k as f32 * TAU / n as f32).cos(),
                    (k as f32 * TAU / n as f32).sin(),
                    0.,
                ) * rim
            };
            let (p, q) = (a(i), a(i + 1));
            m.block(
                p.midpoint(q),
                vec3(p.distance(q) + 0.02, 0.08, 0.09),
                Quat::from_rotation_arc(Vec3::X, (q - p).normalize()),
                0x8a4a30,
                WOOD,
            );
            m.block(
                p.midpoint(q) * 1. + (p.midpoint(q) - c).normalize() * 0.045,
                vec3(p.distance(q) + 0.02, 0.02, 0.1),
                Quat::from_rotation_arc(Vec3::X, (q - p).normalize()),
                IRON,
                SOLID,
            );
        }
        for k in 0..8 {
            let d = Vec2::from_angle(k as f32 * TAU / 8. + 0.2);
            strut(
                m,
                c + d.extend(0.) * 0.08,
                c + d.extend(0.) * (rim - 0.03),
                0.04,
                HONEY,
                WOOD,
            );
        }
        m.tube(
            c - Vec3::Z * 0.08,
            c + Vec3::Z * 0.08,
            [0.1, 0.09],
            0x9a5634,
            WOOD,
            10,
        );
        m.tube(
            c + Vec3::Z * s * 0.08,
            c + Vec3::Z * s * 0.11,
            [0.06; 2],
            IRON,
            SOLID,
            8,
        );
    }
    if dressed {
        for (p, col) in [
            (vec3(-0.5, bed + 0.3, -0.18), 0xd9b77e),
            (vec3(-0.3, bed + 0.27, 0.2), 0xcda46a),
        ] {
            m.ellipsoid(p, vec3(0.24, 0.27, 0.2), rgb(col), CANVAS, 10, 6);
            m.tube(
                p + Vec3::Y * 0.24,
                p + Vec3::Y * 0.31,
                [0.06, 0.035],
                col,
                CANVAS,
                6,
            );
            m.tube(
                p + Vec3::Y * 0.25,
                p + Vec3::Y * 0.28,
                [0.066; 2],
                0x8a5a2e,
                SOLID,
                6,
            );
        }
        garden::gourd(m, vec3(0.3, bed + 0.06, -0.05), 0.24, 0.19, 0xf08a24);
        m.tube(
            vec3(0.3, bed + 0.24, -0.05),
            vec3(0.33, bed + 0.33, -0.03),
            [0.025, 0.018],
            0x6b6a35,
            SOLID,
            5,
        );
        for (i, col) in [0xe8433a, 0x9bd34a, 0xe8433a].into_iter().enumerate() {
            m.oval(
                vec3(
                    0.22 + i as f32 * 0.1,
                    bed + 0.12,
                    0.3 - (i % 2) as f32 * 0.06,
                ),
                Vec3::splat(0.065),
                col,
                SOLID,
            );
        }
    }
}

// Landmarks.

fn pillar(m: &mut Batch) {
    let mut r = Rng(0x9111a);
    stone_block(
        m,
        Vec3::Y * 0.01,
        vec3(1.0, 0.22, 1.0),
        Quat::IDENTITY,
        rgb(DRESSED[3]),
    );
    stone_block(
        m,
        vec3(0.38, 0.06, 0.38),
        vec3(0.3, 0.1, 0.3),
        Quat::from_rotation_y(0.3),
        rgb(DRESSED[1]) * 0.9,
    );
    stone_block(
        m,
        Vec3::Y * 0.22,
        vec3(0.8, 0.2, 0.8),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    m.tube(
        Vec3::Y * 0.32,
        Vec3::Y * 0.42,
        [0.42, 0.37],
        DRESSED[2],
        SOLID,
        16,
    );
    let light = DRESSED[2];
    let dark = darken(DRESSED[3], 0.88);
    let mut y = 0.42;
    let mut offset = Vec3::ZERO;
    for k in 0..3 {
        let r0 = 0.32 - k as f32 * 0.012;
        let next = offset + vec3(r.range(-0.025, 0.025), 0., r.range(-0.02, 0.02));
        fluted(
            m,
            Vec3::Y * y + offset,
            Vec3::Y * (y + 0.68) + next,
            [r0, r0 - 0.012],
            16,
            [light, dark],
            SOLID,
        );
        y += 0.7;
        offset = next;
    }
    // A broken drum with a jagged top.
    let sides = 16;
    let base = Vec3::Y * y + offset;
    let heights: Vec<f32> = (0..sides)
        .map(|i| {
            let a = i as f32 / sides as f32;
            0.1 + 0.48 * (0.5 + 0.5 * (a * TAU + 0.6).sin()).powf(1.5) + r.range(0., 0.1)
        })
        .collect();
    let rad = 0.28;
    let point = |i: usize, top: bool| {
        let a = TAU * (i % sides) as f32 / sides as f32;
        base + vec3(
            a.sin() * rad,
            if top { heights[i % sides] } else { 0. },
            a.cos() * rad,
        )
    };
    let peak = base + Vec3::Y * 0.3;
    for i in 0..sides {
        let (a, b, c, d) = (
            point(i, false),
            point(i + 1, false),
            point(i + 1, true),
            point(i, true),
        );
        let n = (a + b - base * 2.).normalize();
        m.face(
            [a, b, c, d],
            n,
            rgb(if i % 2 == 0 { light } else { dark }),
            SOLID,
        );
        let n = (c - peak).cross(d - peak).normalize();
        m.tri(
            [peak, d, c],
            if n.y < 0. { -n } else { n },
            rgb(DRESSED[4]) * 1.04,
            SOLID,
            [0.; 3],
        );
    }
    moss(m, &mut r, base + vec3(-0.12, 0.22, 0.08), 0.1);
    // A fallen drum and rubble.
    let a = vec3(0.6, 0.26, 0.48);
    let dir = vec3(0.86, 0., -0.5).normalize();
    fluted(m, a, a + dir * 0.52, [0.26, 0.26], 14, [light, dark], SOLID);
    m.tube(a - dir * 0.001, a, [0.26; 2], DRESSED[4], SOLID, 14);
    for _ in 0..7 {
        let p = r.disc(0.95);
        if p.length() < 0.6 {
            continue;
        }
        let s = r.range(0.07, 0.16);
        stone_block(
            m,
            at(p, s * 0.3),
            vec3(s * 1.4, s, s),
            Quat::from_rotation_y(r.range(0., PI)) * Quat::from_rotation_z(r.range(-0.3, 0.3)),
            rgb(r.pick(DRESSED)) * 0.95,
        );
    }
    moss(m, &mut r, vec3(-0.35, 0.33, 0.3), 0.12);
    moss(m, &mut r, vec3(0.3, 0.12, -0.42), 0.1);
    for x in [-0.12, 0.14] {
        let length = r.range(1.1, 1.9);
        ivy(m, &mut r, vec3(x, y + 0.08, 0.3), length, Vec3::Z);
    }
    for _ in 0..9 {
        let p = r.disc(1.05);
        if p.length() > 0.55 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}

fn statue(m: &mut Batch) {
    let mut r = Rng(0x57a7);
    stone_block(
        m,
        Vec3::Y * -0.01,
        vec3(1.42, 0.18, 1.42),
        Quat::IDENTITY,
        rgb(DRESSED[3]),
    );
    stone_block(
        m,
        Vec3::Y * 0.15,
        vec3(1.18, 0.14, 1.18),
        Quat::IDENTITY,
        rgb(DRESSED[1]),
    );
    stone_block(
        m,
        Vec3::Y * 0.27,
        vec3(1.0, 0.1, 1.0),
        Quat::IDENTITY,
        rgb(DRESSED[2]),
    );
    stone_block(
        m,
        Vec3::Y * 0.62,
        vec3(0.86, 0.62, 0.86),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    stone_block(
        m,
        Vec3::Y * 0.97,
        vec3(1.02, 0.1, 1.02),
        Quat::IDENTITY,
        rgb(DRESSED[2]),
    );
    // A bronze plaque.
    m.block(
        vec3(0., 0.64, 0.44),
        vec3(0.42, 0.24, 0.02),
        Quat::IDENTITY,
        0xb98a3a,
        SOLID,
    );
    for (k, w) in [0.28, 0.2, 0.24].into_iter().enumerate() {
        m.block(
            vec3(0., 0.71 - k as f32 * 0.06, 0.452),
            vec3(w, 0.02, 0.006),
            Quat::IDENTITY,
            0x6e4f22,
            SOLID,
        );
    }
    // A hooded wanderer with a staff and a book.
    let stone = MONUMENT;
    let shade = darken(MONUMENT, 0.86);
    m.ellipsoid(
        Vec3::Y * 1.04,
        vec3(0.38, 0.05, 0.34),
        rgb(shade),
        SOLID,
        12,
        4,
    );
    fluted(
        m,
        Vec3::Y * 1.02,
        Vec3::Y * 1.92,
        [0.36, 0.22],
        12,
        [stone, shade],
        SOLID,
    );
    m.ellipsoid(
        Vec3::Y * 1.97,
        vec3(0.33, 0.16, 0.25),
        rgb(stone),
        SOLID,
        12,
        6,
    );
    m.ellipsoid(
        vec3(0., 2.24, -0.02),
        vec3(0.18, 0.2, 0.18),
        rgb(stone),
        SOLID,
        12,
        8,
    );
    m.ellipsoid(
        vec3(0., 2.28, -0.05),
        vec3(0.21, 0.23, 0.2),
        rgb(shade),
        SOLID,
        12,
        8,
    );
    m.ellipsoid(
        vec3(0., 2.23, 0.1),
        vec3(0.12, 0.13, 0.07),
        rgb(darken(MONUMENT, 0.62)),
        SOLID,
        10,
        6,
    );
    m.tube(
        vec3(0.26, 1.98, 0.04),
        vec3(0.36, 1.62, 0.17),
        [0.08, 0.07],
        stone,
        SOLID,
        8,
    );
    m.oval(vec3(0.37, 1.6, 0.2), vec3(0.07, 0.07, 0.07), stone, SOLID);
    m.tube(
        vec3(0.38, 1.04, 0.22),
        vec3(0.41, 2.68, 0.2),
        [0.035, 0.03],
        shade,
        SOLID,
        6,
    );
    m.oval(vec3(0.41, 2.74, 0.2), Vec3::splat(0.075), stone, SOLID);
    m.tube(
        vec3(-0.26, 1.98, 0.04),
        vec3(-0.13, 1.66, 0.22),
        [0.08, 0.07],
        stone,
        SOLID,
        8,
    );
    m.block(
        vec3(-0.08, 1.66, 0.27),
        vec3(0.24, 0.3, 0.06),
        Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(0.15),
        shade,
        SOLID,
    );
    m.oval(
        vec3(-0.12, 1.62, 0.3),
        vec3(0.065, 0.065, 0.06),
        stone,
        SOLID,
    );
    for p in [
        vec3(0.22, 2.08, -0.05),
        vec3(-0.18, 2.42, -0.08),
        vec3(0.32, 1.01, 0.3),
        vec3(-0.38, 1.0, -0.3),
    ] {
        moss(m, &mut r, p, 0.07);
    }
    for _ in 0..6 {
        let p = vec3(r.range(-0.4, 0.4), r.range(0.35, 0.85), 0.432);
        m.oval(p, vec3(0.03, 0.025, 0.005), 0xd8e0a0, SOLID);
    }
    for x in [-0.4, 0.42] {
        for k in 0..3 {
            let base = vec3(x + k as f32 * 0.05 - 0.05, 0.22, 0.56);
            let tip = base + vec3(r.range(-0.04, 0.04), r.range(0.16, 0.24), 0.03);
            m.tube(base, tip, [0.012, 0.009], 0x4f8a3a, SOLID, 4);
            bloom(m, tip, [0xfffce0, 0xffd839, 0xff8065][k], 0.065);
        }
    }
    for _ in 0..8 {
        let p = r.disc(1.05);
        if p.abs().max_element() > 0.75 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}

fn shrine(m: &mut Batch, lit: bool) {
    let mut r = Rng(0x5481e);
    stone_block(
        m,
        Vec3::Y * 0.0,
        vec3(1.3, 0.2, 1.1),
        Quat::IDENTITY,
        rgb(DRESSED[3]),
    );
    stone_block(
        m,
        Vec3::Y * 0.18,
        vec3(1.02, 0.16, 0.86),
        Quat::IDENTITY,
        rgb(DRESSED[1]),
    );
    stone_block(
        m,
        Vec3::Y * 0.54,
        vec3(0.64, 0.56, 0.5),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    stone_block(
        m,
        Vec3::Y * 0.85,
        vec3(0.9, 0.06, 0.7),
        Quat::IDENTITY,
        rgb(0xa15a35),
    );
    // A small timber house on the pedestal, open at the front.
    cube(
        m,
        vec3(-0.38, 0.88, -0.32),
        vec3(0.38, 1.66, -0.26),
        CEDAR[0],
        WOOD,
    );
    for s in [-1., 1.] {
        cube(
            m,
            vec3(s * 0.38 - 0.03, 0.88, -0.32),
            vec3(s * 0.38 + 0.03, 1.66, 0.2),
            CEDAR[2],
            WOOD,
        );
        cube(
            m,
            vec3(s * 0.4 - 0.04, 0.86, 0.2),
            vec3(s * 0.4 + 0.04, 1.72, 0.28),
            DARK,
            WOOD,
        );
        cube(
            m,
            vec3(s * 0.4 - 0.04, 0.86, -0.36),
            vec3(s * 0.4 + 0.04, 1.72, -0.28),
            DARK,
            WOOD,
        );
    }
    cube(
        m,
        vec3(-0.44, 1.66, 0.2),
        vec3(0.44, 1.74, 0.28),
        DARK,
        WOOD,
    );
    // Front gable with a gilded roundel.
    m.tri(
        [
            vec3(-0.4, 1.72, 0.25),
            vec3(0.4, 1.72, 0.25),
            vec3(0., 2.08, 0.25),
        ],
        Vec3::Z,
        rgb(CEDAR[3]),
        WOOD,
        [0.; 3],
    );
    m.tube(
        vec3(0., 1.87, 0.25),
        vec3(0., 1.87, 0.27),
        [0.075; 2],
        0xe0b052,
        SOLID,
        10,
    );
    m.tube(
        vec3(0., 1.87, 0.26),
        vec3(0., 1.87, 0.275),
        [0.04; 2],
        0xb98a3a,
        SOLID,
        10,
    );
    gable(m, &mut r, vec3(0., 1.7, -0.04), 0.48, 0.6, 0.42, FRAC_PI_2);
    // A stele, offerings and candles inside.
    stone_block(
        m,
        vec3(0., 1.15, -0.18),
        vec3(0.3, 0.5, 0.1),
        Quat::IDENTITY,
        rgb(MONUMENT),
    );
    m.tube(
        vec3(0., 1.4, -0.23),
        vec3(0., 1.4, -0.13),
        [0.15; 2],
        MONUMENT,
        SOLID,
        12,
    );
    m.tube(
        vec3(0., 1.27, -0.125),
        vec3(0., 1.27, -0.12),
        [0.07; 2],
        if lit { 0xffd46a } else { 0x8a8f86 },
        if lit { SPARK } else { SOLID },
        10,
    );
    m.ellipsoid(
        vec3(0., 0.93, 0.02),
        vec3(0.14, 0.05, 0.1),
        rgb(0xb9814d),
        WOOD,
        10,
        4,
    );
    for (i, col) in [0xe8433a, 0xffa531, 0xe8433a].into_iter().enumerate() {
        m.oval(
            vec3(
                -0.05 + i as f32 * 0.05,
                0.98 + (i == 1) as usize as f32 * 0.03,
                0.02,
            ),
            Vec3::splat(0.045),
            col,
            SOLID,
        );
    }
    for x in [-0.25, 0.25] {
        m.tube(
            vec3(x, 0.88, 0.1),
            vec3(x, 1.02, 0.1),
            [0.025; 2],
            0xfff3d6,
            SOLID,
            6,
        );
        if lit {
            m.oval(
                vec3(x, 1.06, 0.1),
                vec3(0.018, 0.035, 0.018),
                0xffc94a,
                SPARK,
            );
        }
    }
    // A bell on a cord under the gable.
    m.tube(
        vec3(0., 1.72, 0.3),
        vec3(0., 1.6, 0.3),
        [0.008; 2],
        0xd9473a,
        SOLID,
        4,
    );
    m.tube(
        vec3(0., 1.48, 0.3),
        vec3(0., 1.6, 0.3),
        [0.06, 0.03],
        0xe0b052,
        SOLID,
        8,
    );
    m.oval(vec3(0., 1.46, 0.3), Vec3::splat(0.02), 0xb98a3a, SOLID);
    for x in [-0.55, 0.55] {
        for k in 0..3 {
            let base = vec3(x + (k as f32 - 1.) * 0.06, 0.1, 0.5);
            let tip = base + vec3(r.range(-0.04, 0.04), r.range(0.16, 0.28), 0.02);
            m.tube(base, tip, [0.012, 0.009], 0x4f8a3a, SOLID, 4);
            bloom(m, tip, posy(&mut r), 0.065);
        }
    }
    moss(m, &mut r, vec3(-0.48, 0.12, 0.42), 0.08);
    moss(m, &mut r, vec3(0.4, 0.27, -0.3), 0.07);
    for _ in 0..7 {
        let p = r.disc(1.0);
        if p.x.abs() > 0.7 || p.y.abs() > 0.6 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}

// The tower faces +Z, with its door and sails toward the camera.
fn windmill(m: &mut Batch) {
    let mut r = Rng(0x3111);
    ring_course(m, &mut r, (-0.16, 0.22), (1.28, 0.34), 18, 0., FIELD);
    ring_course(m, &mut r, (0.22, 0.56), (1.25, 0.3), 17, 0.5, FIELD);
    let (y0, y1, r0, r1) = (0.56, 4.3, 1.2, 0.86);
    let sides = 8;
    let corner = |i: usize, y: f32| {
        let a = (i as f32 - 0.5) * TAU / sides as f32;
        let rad = r0 + (r1 - r0) * (y - y0) / (y1 - y0);
        vec3(a.sin() * rad, y, a.cos() * rad)
    };
    for i in 0..sides {
        let col = rgb(if i % 2 == 0 { 0xf3ead6 } else { 0xe6dcc5 });
        let (a, b, c, d) = (
            corner(i, y0),
            corner(i + 1, y0),
            corner(i + 1, y1),
            corner(i, y1),
        );
        let n = (b - a).cross(d - a).normalize();
        let n = if n.dot(a + b) < 0. { -n } else { n };
        m.face([a, b, c, d], n, col, SOLID);
        // Timber bands with a little proud depth.
        for y in [2.42, 4.2] {
            let (p, q) = (
                corner(i, y) * vec3(1.03, 1., 1.03),
                corner(i + 1, y) * vec3(1.03, 1., 1.03),
            );
            let mid = p.midpoint(q);
            m.block(
                mid,
                vec3(p.distance(q) + 0.04, 0.1, 0.06),
                Quat::from_rotation_arc(Vec3::X, (q - p).normalize()),
                DARK,
                WOOD,
            );
        }
    }
    let apothem = |y: f32| (r0 + (r1 - r0) * (y - y0) / (y1 - y0)) * (PI / sides as f32).cos();
    let lean = ((r0 - r1) * (PI / sides as f32).cos()).atan2(y1 - y0);
    let tilt = Quat::from_rotation_x(lean);
    let on_face =
        |yaw: f32, y: f32, out: f32| Quat::from_rotation_y(yaw) * vec3(0., y, apothem(y) + out);
    // Door with iron straps and a stone step.
    let door = on_face(0., 1.2, 0.02);
    m.block(door, vec3(0.74, 1.24, 0.06), tilt, DARK, WOOD);
    for k in 0..4 {
        m.block(
            door + tilt * vec3(-0.21 + k as f32 * 0.14, 0., 0.035),
            vec3(0.13, 1.1, 0.04),
            tilt,
            r.pick(&[0x874329, 0x964e32, 0x9f5532]),
            WOOD,
        );
    }
    for y in [-0.3, 0.3] {
        m.block(
            door + tilt * vec3(0., y, 0.06),
            vec3(0.6, 0.05, 0.02),
            tilt,
            IRON,
            SOLID,
        );
    }
    m.oval(
        door + tilt * vec3(0.2, 0., 0.08),
        Vec3::splat(0.035),
        0xffbd3d,
        SOLID,
    );
    stone_block(
        m,
        vec3(0., 0.6, apothem(0.6) + 0.18),
        vec3(0.9, 0.1, 0.36),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    for (yaw, y) in [
        (0., 2.95),
        (TAU / sides as f32 * 2., 1.9),
        (-TAU / sides as f32 * 2., 3.3),
    ] {
        let p = on_face(yaw, y, 0.03);
        let rot = Quat::from_rotation_y(yaw) * tilt;
        m.block(p, vec3(0.44, 0.48, 0.05), rot, DARK, WOOD);
        m.block(
            p + rot * Vec3::Z * 0.02,
            vec3(0.32, 0.36, 0.04),
            rot,
            GLASS,
            SOLID,
        );
        m.block(
            p + rot * Vec3::Z * 0.04,
            vec3(0.04, 0.36, 0.02),
            rot,
            DARK,
            WOOD,
        );
        m.block(
            p + rot * Vec3::Z * 0.04,
            vec3(0.32, 0.04, 0.02),
            rot,
            DARK,
            WOOD,
        );
        m.block(
            p + rot * vec3(0., -0.27, 0.06),
            vec3(0.52, 0.06, 0.14),
            rot,
            DRESSED[0],
            SOLID,
        );
    }
    // A stepped shingle cap.
    m.tube(Vec3::Y * 4.26, Vec3::Y * 4.4, [0.98; 2], DARK, WOOD, 16);
    let courses = 6;
    for k in 0..courses {
        let t0 = k as f32 / courses as f32;
        let t1 = (k + 1) as f32 / courses as f32;
        let rad = |t: f32| 1.08 * (1. - t).powf(0.85);
        let (ya, yb) = (4.4 + t0 * 1.3, 4.4 + t1 * 1.3);
        m.tube(
            Vec3::Y * ya,
            Vec3::Y * (yb + 0.04),
            [rad(t0), rad(t1) + 0.06],
            SHINGLE[k % SHINGLE.len()],
            WOOD,
            16,
        );
    }
    m.tube(Vec3::Y * 5.68, Vec3::Y * 6.0, [0.04, 0.02], IRON, SOLID, 6);
    m.oval(Vec3::Y * 5.82, Vec3::splat(0.07), 0xe0b052, SOLID);
    // Axle, hub and four lattice sails.
    let hub = vec3(0., 4.78, 1.32);
    m.tube(vec3(0., 4.78, 0.6), hub, [0.11, 0.1], DARK, WOOD, 8);
    m.oval(hub + Vec3::Z * 0.05, vec3(0.18, 0.18, 0.12), DARK, WOOD);
    for k in 0..4 {
        let a = 0.38 + k as f32 * FRAC_PI_2;
        let dir = vec3(a.cos(), a.sin(), 0.);
        let side = vec3(-a.sin(), a.cos(), 0.);
        let tip = hub + dir * 2.75 + Vec3::Z * 0.06;
        strut(m, hub + Vec3::Z * 0.06, tip, 0.1, DARK, WOOD);
        let (inner, outer) = (0.58, 2.68);
        let width = 0.66;
        let z = Vec3::Z * 0.1;
        let p = |t: f32, w: f32| hub + dir * t + side * w;
        let canvas = rgb(if k % 2 == 0 { 0xf4e6c8 } else { 0xeedcb8 });
        m.face(
            [
                p(inner, 0.05) + z * 0.6,
                p(outer, 0.05) + z * 0.6,
                p(outer, width) + z * 0.6,
                p(inner, width) + z * 0.6,
            ],
            Vec3::Z,
            canvas,
            CANVAS,
        );
        strut(
            m,
            p(inner, width) + z,
            p(outer, width) + z,
            0.05,
            HONEY,
            WOOD,
        );
        let bars = 8;
        for j in 0..=bars {
            let t = inner + (outer - inner) * j as f32 / bars as f32;
            strut(m, p(t, 0.) + z, p(t, width) + z, 0.035, HONEY, WOOD);
        }
        strut(
            m,
            p(inner, width * 0.5) + z * 1.2,
            p(outer, width * 0.5) + z * 1.2,
            0.025,
            0xd8b98a,
            WOOD,
        );
    }
    // Flour sacks by the door and a few tufts.
    for (p, col) in [
        (vec3(0.62, 0.24, 1.25), 0xf2e6c9),
        (vec3(0.88, 0.2, 1.05), 0xe8d8b4),
        (vec3(0.78, 0.18, 1.42), 0xd9b77e),
    ] {
        m.ellipsoid(p, vec3(0.2, 0.24, 0.17), rgb(col), CANVAS, 10, 6);
        m.tube(
            p + Vec3::Y * 0.2,
            p + Vec3::Y * 0.28,
            [0.05, 0.03],
            col,
            CANVAS,
            6,
        );
        m.tube(
            p + Vec3::Y * 0.21,
            p + Vec3::Y * 0.24,
            [0.056; 2],
            0x8a5a2e,
            SOLID,
            6,
        );
    }
    for _ in 0..14 {
        let a = r.range(0., TAU);
        let p = Vec2::from_angle(a) * r.range(1.45, 1.6);
        land::tuft(m, &mut r, p, |_| 0.);
    }
}

fn gravestone(m: &mut Batch) {
    let mut r = Rng(0x6a7e);
    let lean = Quat::from_rotation_x(-0.07) * Quat::from_rotation_z(0.05);
    let col = 0xa9aea7;
    let place = |p: Vec3| lean * p;
    m.block(
        place(vec3(0., 0.31, 0.)),
        vec3(0.62, 0.72, 0.15),
        lean,
        col,
        SOLID,
    );
    m.tube(
        place(vec3(0., 0.67, -0.075)),
        place(vec3(0., 0.67, 0.075)),
        [0.31; 2],
        col,
        SOLID,
        16,
    );
    let face = 0.078;
    let carve = darken(col, 0.62);
    for i in 0..10 {
        let a = |k: usize| {
            place(
                vec3(0., 0.7, face)
                    + vec3(
                        (k as f32 * TAU / 10.).cos(),
                        (k as f32 * TAU / 10.).sin(),
                        0.,
                    ) * 0.085,
            )
        };
        strut(m, a(i), a(i + 1), 0.022, carve, SOLID);
    }
    for (k, w) in [0.34, 0.26, 0.3, 0.18].into_iter().enumerate() {
        m.block(
            place(vec3(0., 0.5 - k as f32 * 0.075, face)),
            vec3(w, 0.024, 0.006),
            lean,
            carve,
            SOLID,
        );
    }
    for _ in 0..5 {
        let p = place(vec3(r.range(-0.25, 0.25), r.range(0.1, 0.85), face));
        m.oval(p, vec3(0.03, 0.022, 0.005), 0xd8e0a0, SOLID);
    }
    for k in 0..5 {
        let a = PI * (0.15 + 0.7 * k as f32 / 4.);
        let p = place(vec3(a.cos() * 0.31, 0.67 + a.sin() * 0.31, 0.));
        m.oval(p, vec3(0.08, 0.035, 0.09), r.pick(MOSS), LEAF);
    }
    // A low grassy mound and a few wildflowers.
    m.ellipsoid(
        vec3(0., -0.02, 0.48),
        vec3(0.34, 0.09, 0.36),
        rgb(0x6dad3d),
        LEAF,
        10,
        5,
    );
    for k in 0..4 {
        let base = vec3(-0.18 + k as f32 * 0.12, 0.04, 0.2 + (k % 2) as f32 * 0.06);
        let tip = base + vec3(r.range(-0.04, 0.04), r.range(0.12, 0.2), 0.02);
        m.tube(base, tip, [0.01, 0.008], 0x4f8a3a, SOLID, 4);
        bloom(m, tip, [0xfffce0, 0xb1a1ff, 0xffd839, 0xfffce0][k], 0.055);
    }
    for _ in 0..6 {
        let p = r.disc(0.7);
        if p.length() > 0.3 {
            land::tuft(m, &mut r, p, |_| 0.);
        }
    }
}
