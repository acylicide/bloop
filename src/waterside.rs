//! Boats, docks, piers and pond bridges, and two water landmarks: a fountain
//! and a lighthouse. Distances are unscaled local units: X runs along a pier
//! or bridge and +Z faces the default camera.
use crate::{
    camp::{Build, CEDAR, DARK, HONEY, Span},
    geometry::*,
    land,
    level::Kind,
    village::{
        DRESSED, FIELD, GLASS, GLOW, IRON, MOSS, ROPE, bloom, bucket, cube, darken, fluted, ivy,
        lantern, moss, posy, pyramid, ring_course, stone_block, strut,
    },
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Docks and piers share one deck height, so they meet flush.
pub const DECK: f32 = 0.36;
/// Half the dock's deck, across and out over the water.
pub const DOCK: Vec2 = vec2(1.1, 1.3);
/// Half the width of a pier's walkway.
pub const PIER: f32 = 0.74;
/// How far a boat's hull reaches from its middle, for collisions.
pub const BOAT_REACH: f32 = 0.86;

// Weathered piles, painted hulls and the red of life rings and lighthouses.
const PILE: u32 = 0x8a5a3a;
const CAP: u32 = 0xefbb6b;
const CREAM: u32 = 0xfff1d0;
const SIGNAL: u32 = 0xd9473a;
const TEAL: u32 = 0x4f8f9a;

/// Kinds whose deck stays at the height of the ground at their middle, even
/// when that middle is over water, so walking matches the model.
pub fn decked(kind: Kind) -> bool {
    matches!(kind, Kind::Dock | Kind::Pier | Kind::PondBridge)
}

/// How far above the waterline these pieces look wet, in local units.
pub fn tide(kind: Kind) -> Option<f32> {
    match kind {
        Kind::Boat => Some(0.03),
        Kind::Dock | Kind::Pier | Kind::PondBridge | Kind::Lighthouse | Kind::Fountain => {
            Some(0.12)
        }
        _ => None,
    }
}

pub fn assemble(m: &mut Batch, kind: Kind, posts: &[f32], b: Build) {
    match kind {
        Kind::Boat => boat(m, b.dressed),
        Kind::Dock => dock(m, b.lit),
        Kind::Pier => pier(m, posts, b),
        Kind::PondBridge => pond_bridge(m, posts, b.span),
        Kind::Fountain => fountain(m),
        Kind::Lighthouse => lighthouse(m, b.lit),
        _ => unreachable!("{kind:?} is not a waterside piece"),
    }
}

// Walkable decks, as heights above the ground at the object's middle.

pub fn dock_height(local: Vec2) -> Option<f32> {
    (local.abs().cmple(DOCK).all()).then_some(DECK)
}

pub fn pier_height(local: Vec2, half: f32) -> Option<f32> {
    (local.x.abs() <= half + 0.12 && local.y.abs() <= PIER).then_some(DECK)
}

fn arched_rise(half: f32) -> f32 {
    (0.3 + 0.22 * half).min(1.1)
}

fn stone_rise(half: f32) -> f32 {
    (0.5 + 0.24 * half).min(1.4)
}

/// The top of a pond bridge's deck at `x`, for a bridge whose end posts are `half` from its middle.
pub fn span_height(span: Span, x: f32, half: f32) -> f32 {
    let u = (x / half).clamp(-1., 1.);
    match span {
        Span::Arched => 0.12 + arched_rise(half) * (1. - u * u),
        Span::Stone => 0.16 + stone_rise(half) * (1. - u * u),
        Span::Plank => 0.2,
    }
}

/// Half the width you can walk on, between the railings or parapets.
fn walkway(span: Span) -> f32 {
    match span {
        Span::Arched => 0.58,
        Span::Stone => 0.44,
        Span::Plank => 0.54,
    }
}

pub fn bridge_height(span: Span, local: Vec2, half: f32) -> Option<f32> {
    (local.x.abs() <= half + 0.06 && local.y.abs() <= walkway(span))
        .then(|| span_height(span, local.x, half))
}

// Shared pieces.

/// A stone cut to four corners in the XY plane, listed counter-clockwise from
/// the front, `depth` thick around `z`.
fn prism(m: &mut Batch, c: [Vec2; 4], z: f32, depth: f32, col: Vec3) {
    let f = |p: Vec2, s: f32| vec3(p.x, p.y, z + s * depth * 0.5);
    m.face(
        [f(c[0], 1.), f(c[1], 1.), f(c[2], 1.), f(c[3], 1.)],
        Vec3::Z,
        col,
        SOLID,
    );
    m.face(
        [f(c[3], -1.), f(c[2], -1.), f(c[1], -1.), f(c[0], -1.)],
        -Vec3::Z,
        col,
        SOLID,
    );
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let e = b - a;
        let n = vec3(e.y, -e.x, 0.).normalize_or(Vec3::Y);
        // Lit tops and darker undersides, as on the village's stones.
        let shade = if n.y > 0.5 {
            1.08
        } else if n.y < -0.5 {
            0.8
        } else {
            1.
        };
        m.face(
            [f(a, -1.), f(b, -1.), f(b, 1.), f(a, 1.)],
            n,
            col * shade,
            SOLID,
        );
    }
}

/// Blocks laid end to end through `points` in the XY plane at `z`, each
/// `size.x` tall and `size.y` thick, tilted to follow the curve.
fn rail(m: &mut Batch, points: &[Vec2], z: f32, size: Vec2, col: u32, kind: f32) {
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let d = b - a;
        m.block(
            a.midpoint(b).extend(z),
            vec3(d.length() + 0.012, size.x, size.y),
            Quat::from_rotation_z(d.y.atan2(d.x)),
            col,
            kind,
        );
    }
}

/// Points that split a curve from -half to half into equal lengths of about `pitch`.
fn stations(half: f32, pitch: f32, h: impl Fn(f32) -> f32) -> Vec<f32> {
    let dx = 0.004;
    let mut marks = vec![(-half, 0.)];
    let (mut x, mut total) = (-half, 0.);
    while x < half {
        let next = (x + dx).min(half);
        total += (next - x).hypot(h(next) - h(x));
        x = next;
        marks.push((x, total));
    }
    let n = (total / pitch).round().max(1.) as usize;
    let mut out = Vec::with_capacity(n + 1);
    let mut i = 0;
    for k in 0..=n {
        let target = total * k as f32 / n as f32;
        while i + 1 < marks.len() && marks[i + 1].1 < target {
            i += 1;
        }
        out.push(if k == n { half } else { marks[i].0 });
    }
    out
}

/// A round pile driven into the bed, from below the water up to `top`.
fn pile(m: &mut Batch, x: f32, z: f32, top: f32) {
    m.tube(
        vec3(x, -0.75, z),
        vec3(x, top, z),
        [0.09, 0.082],
        PILE,
        BARK,
        7,
    );
}

/// A pile that rises above the deck, with a cap and two bands of lashing.
fn post(m: &mut Batch, x: f32, z: f32, top: f32) {
    pile(m, x, z, top);
    m.oval(vec3(x, top, z), vec3(0.09, 0.03, 0.09), CAP, SOLID);
    for j in 0..2 {
        let y = top - 0.13 - 0.065 * j as f32;
        m.tube(
            vec3(x, y, z),
            vec3(x, y + 0.05, z),
            [0.1; 2],
            0xe3aa58,
            SOLID,
            8,
        );
    }
}

/// Planks laid across a straight deck from x0 to x1, `width` wide in Z.
fn planks(m: &mut Batch, r: &mut Rng, (x0, x1): (f32, f32), width: f32, nails: f32) {
    let n = ((x1 - x0) / 0.2).round().max(1.) as usize;
    let pitch = (x1 - x0) / n as f32;
    for k in 0..n {
        let x = x0 + pitch * (k as f32 + 0.5);
        m.block(
            vec3(x, DECK - 0.035, r.range(-0.02, 0.02)),
            vec3(pitch - 0.018, 0.07, width - r.range(0., 0.06)),
            Quat::IDENTITY,
            r.pick(CEDAR),
            WOOD,
        );
        for s in [-1., 1.] {
            m.oval(
                vec3(x, DECK, s * nails),
                vec3(0.022, 0.01, 0.022),
                0x603828,
                SOLID,
            );
        }
    }
}

/// A coil of rope lying on a deck.
pub fn coil(m: &mut Batch, center: Vec3, radius: f32) {
    let n = 12;
    for k in 0..3 {
        let rad = radius * (1. - k as f32 * 0.3);
        let y = center.y + 0.022 + k as f32 * 0.03;
        let p = |i: usize| {
            let a = i as f32 * TAU / n as f32 + k as f32;
            vec3(center.x + a.cos() * rad, y, center.z + a.sin() * rad)
        };
        for i in 0..n {
            m.tube(p(i), p(i + 1), [0.024; 2], ROPE, SOLID, 5);
        }
    }
}

/// A red and white life ring, upright and facing +Z before `turn`.
fn life_ring(m: &mut Batch, center: Vec3, turn: Quat) {
    let n = 16;
    let p = |i: usize| {
        let a = i as f32 * TAU / n as f32;
        center + turn * vec3(a.cos(), a.sin(), 0.) * 0.15
    };
    for i in 0..n {
        let col = if (i / 2) % 2 == 0 { SIGNAL } else { CREAM };
        m.tube(p(i), p(i + 1), [0.048; 2], col, SOLID, 6);
    }
    for i in [1, 5, 9, 13] {
        let q = p(i) + turn * Vec3::Z * 0.03;
        m.oval(q, Vec3::splat(0.03), ROPE, SOLID);
    }
    m.tube(
        center + turn * vec3(0., 0.15, 0.),
        center + turn * vec3(0., 0.26, -0.02),
        [0.014; 2],
        ROPE,
        SOLID,
        4,
    );
}

/// A rope hanging between two points, sagging `sag` in the middle.
fn swag(m: &mut Batch, a: Vec3, b: Vec3, sag: f32, col: u32) {
    let p = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4. * t * (1. - t);
    for k in 0..4 {
        m.tube(
            p(k as f32 / 4.),
            p((k + 1) as f32 / 4.),
            [0.022; 2],
            col,
            SOLID,
            5,
        );
    }
}

/// A seagull standing on `feet`, looking toward the camera.
fn gull(m: &mut Batch, feet: Vec3) {
    let white = 0xfdfbf5;
    m.ellipsoid(
        feet + vec3(0., 0.14, -0.01),
        vec3(0.08, 0.085, 0.15),
        rgb(white),
        SOLID,
        10,
        6,
    );
    m.ellipsoid(
        feet + vec3(0., 0.25, 0.09),
        Vec3::splat(0.066),
        rgb(white),
        SOLID,
        10,
        6,
    );
    for s in [-1., 1.] {
        m.ellipsoid(
            feet + vec3(s * 0.07, 0.165, -0.04),
            vec3(0.03, 0.06, 0.13),
            rgb(0xb9c2cc),
            SOLID,
            8,
            5,
        );
        m.oval(
            feet + vec3(s * 0.042, 0.27, 0.135),
            Vec3::splat(0.012),
            0x2a2633,
            SOLID,
        );
        m.tube(
            feet + vec3(s * 0.03, 0., 0.),
            feet + vec3(s * 0.03, 0.08, 0.),
            [0.009; 2],
            0xffa531,
            SOLID,
            4,
        );
    }
    m.tube(
        feet + vec3(0., 0.245, 0.14),
        feet + vec3(0., 0.225, 0.22),
        [0.02, 0.006],
        0xffa531,
        SOLID,
        6,
    );
    m.ellipsoid(
        feet + vec3(0., 0.16, -0.16),
        vec3(0.05, 0.035, 0.05),
        rgb(0x4a4458),
        SOLID,
        6,
        4,
    );
}

/// A clump of reeds around a pile, rooted below the waterline.
fn reeds(m: &mut Batch, r: &mut Rng, p: Vec2) {
    for _ in 0..5 {
        let root = at(p + r.disc(0.1), -0.05);
        let tip = root
            + vec3(
                r.range(-0.14, 0.14),
                r.range(0.45, 0.8),
                r.range(-0.06, 0.06),
            );
        let side = Vec3::X * 0.045;
        m.tri(
            [root - side, root + side, tip],
            Vec3::Y,
            rgb(r.pick(&[0x397950, 0x699a36, 0xb4be50])),
            GRASS,
            [0., 0., 1.],
        );
        if r.unit() < 0.25 {
            m.oval(tip, vec3(0.04, 0.11, 0.04), 0x9b4a2d, SOLID);
        }
    }
}

// Boat. A clinker-built rowboat with its bow toward +X and a square stern.

const BOAT_HALF: f32 = 1.3;

fn half_beam(u: f32) -> f32 {
    if u > 0. {
        0.5 * (1. - u * u).max(0.)
    } else {
        0.5 * (1. - 0.36 * u * u)
    }
}

fn sheer(u: f32) -> f32 {
    0.36 + if u > 0. { 0.24 * u * u } else { 0.08 * u * u }
}

fn keel(u: f32) -> f32 {
    -0.1 + if u > 0. {
        0.22 * u.powi(3)
    } else {
        0.08 * u * u
    }
}

/// A point on the hull at station `u` and girth `t`, from the keel at 0 to the gunwale at 1.
fn hull(u: f32, t: f32, side: f32, inner: bool) -> Vec3 {
    let (beam, bottom) = if inner {
        (half_beam(u) * 0.92, keel(u) + 0.05)
    } else {
        (half_beam(u), keel(u))
    };
    let a = t * FRAC_PI_2;
    vec3(
        u * BOAT_HALF,
        bottom + (sheer(u) - bottom) * (1. - a.cos()),
        side * beam * a.sin(),
    )
}

/// How far the inside of the hull reaches across at height `y`, if it is that deep.
fn hull_width(u: f32, y: f32) -> Option<f32> {
    let bottom = keel(u) + 0.05;
    let top = sheer(u);
    (y > bottom && y < top).then(|| {
        let c = 1. - (y - bottom) / (top - bottom);
        half_beam(u) * 0.92 * (1. - c * c).sqrt()
    })
}

fn boat(m: &mut Batch, dressed: bool) {
    let stations = 26;
    let strakes = 5;
    // Red below the waterline, cream topsides and a teal sheer strake.
    let paint = [0xc85a3e, 0xc85a3e, CREAM, 0xf4e6c8, TEAL];
    let us: Vec<f32> = (0..=stations)
        .map(|i| -1. + 2. * i as f32 / stations as f32)
        .collect();
    for side in [-1., 1.] {
        for (k, &coat) in paint.iter().enumerate() {
            let (t0, t1) = (k as f32 / strakes as f32, (k + 1) as f32 / strakes as f32);
            for pair in us.windows(2) {
                let (u0, u1) = (pair[0], pair[1]);
                for inner in [false, true] {
                    let q = [
                        hull(u0, t0, side, inner),
                        hull(u1, t0, side, inner),
                        hull(u1, t1, side, inner),
                        hull(u0, t1, side, inner),
                    ];
                    let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
                    let axis = vec3(mid.x, (keel(u0) + sheer(u0)) * 0.5, 0.);
                    let mut n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
                    if n.dot(mid - axis) < 0. {
                        n = -n;
                    }
                    let col = if inner {
                        n = -n;
                        rgb(if k % 2 == 0 { 0xb9693c } else { 0xa95f37 })
                    } else {
                        // Each overlapping strake catches the light a little differently.
                        rgb(coat) * if k % 2 == 0 { 1. } else { 0.95 }
                    };
                    m.face(q, n, col, WOOD);
                }
            }
        }
        // Gunwale capping the strakes.
        let rim: Vec<Vec3> = us
            .iter()
            .map(|&u| hull(u, 1., side, false) * vec3(1., 1., 0.96) + Vec3::Y * 0.012)
            .collect();
        for pair in rim.windows(2) {
            strut(m, pair[0], pair[1], 0.06, DARK, WOOD);
        }
    }
    // Ribs inside the planking, from the floorboards up to the gunwale.
    for i in 0..9 {
        let u = -0.86 + i as f32 * 0.215;
        for side in [-1., 1.] {
            let rib: Vec<Vec3> = (0..=4)
                .map(|j| hull(u, 0.5 + j as f32 * 0.12, side, true) * vec3(1., 1., 0.96))
                .collect();
            for pair in rib.windows(2) {
                strut(m, pair[0], pair[1], 0.035, 0x8a4a30, WOOD);
            }
        }
    }
    // A square transom at the stern, painted to match.
    let fan: Vec<Vec3> = (0..=8)
        .map(|j| hull(-1., j as f32 / 8., 1., false))
        .collect();
    let center = vec3(-BOAT_HALF, (keel(-1.) + sheer(-1.)) * 0.5, 0.);
    for pair in fan.windows(2) {
        for s in [-1., 1.] {
            let flip = vec3(1., 1., s);
            m.tri(
                [center, pair[0] * flip, pair[1] * flip],
                -Vec3::X,
                rgb(TEAL),
                WOOD,
                [0.; 3],
            );
            m.tri(
                [
                    center + Vec3::X * 0.04,
                    pair[0] * flip + vec3(0.04, 0.03, -s * 0.03),
                    pair[1] * flip + vec3(0.04, 0.03, -s * 0.03),
                ],
                Vec3::X,
                rgb(0xcd8146),
                WOOD,
                [0.; 3],
            );
        }
    }
    // Keel, stem and a ring for the painter.
    let keel_line: Vec<Vec3> = us.iter().map(|&u| hull(u, 0., 1., false)).collect();
    for pair in keel_line.windows(2) {
        strut(m, pair[0], pair[1], 0.05, DARK, WOOD);
    }
    let stem = vec3(BOAT_HALF + 0.02, sheer(1.) + 0.05, 0.);
    strut(m, hull(1., 0., 1., false), stem, 0.06, DARK, WOOD);
    m.tube(
        stem - vec3(0.03, 0.08, 0.),
        stem - vec3(0.03, 0.08, 0.) + Vec3::X * 0.015,
        [0.035; 2],
        IRON,
        SOLID,
        8,
    );
    // Floorboards keep the waterline out of the boat.
    let sole = 0.1;
    let span: Vec<(f32, f32)> = us
        .iter()
        .filter_map(|&u| hull_width(u, sole).map(|w| (u * BOAT_HALF, w)))
        .collect();
    for pair in span.windows(2) {
        let ((xa, wa), (xb, wb)) = (pair[0], pair[1]);
        for j in 0..4 {
            let (f0, f1) = (-1. + j as f32 * 0.5, -0.5 + j as f32 * 0.5);
            let q = [
                vec3(xa, sole, wa * f0),
                vec3(xb, sole, wb * f0),
                vec3(xb, sole, wb * f1),
                vec3(xa, sole, wa * f1),
            ];
            let col = if j % 2 == 0 { HONEY } else { 0xd9a05a };
            m.face(q, Vec3::Y, rgb(col), WOOD);
        }
    }
    // Thwarts: one at the stern, one to row from and one in the bow.
    for (u, wide) in [(-0.66, 0.26), (0.02, 0.2), (0.56, 0.18)] {
        let y = sheer(u) - 0.11;
        let w = hull_width(u, y).unwrap_or(0.3) + 0.01;
        m.block(
            vec3(u * BOAT_HALF, y, 0.),
            vec3(wide, 0.045, w * 2.),
            Quat::IDENTITY,
            HONEY,
            WOOD,
        );
        for s in [-1., 1.] {
            cube(
                m,
                vec3(u * BOAT_HALF - wide * 0.4, y - 0.05, s * w - 0.02),
                vec3(u * BOAT_HALF + wide * 0.4, y - 0.02, s * w + 0.02),
                DARK,
                WOOD,
            );
        }
    }
    // Oarlocks behind the rowing thwart.
    for s in [-1., 1.] {
        let p = hull(-0.2, 1., s, false) + Vec3::Y * 0.03;
        for dx in [-0.04, 0.04] {
            m.tube(
                p + Vec3::X * dx,
                p + vec3(dx, 0.07, 0.),
                [0.012; 2],
                IRON,
                SOLID,
                4,
            );
        }
    }
    if !dressed {
        return;
    }
    // Two oars shipped along the thwarts, blades toward the stern.
    for s in [-1., 1.] {
        let grip = vec3(0.72, sheer(0.56) - 0.04, s * 0.15);
        let neck = vec3(-0.62, sheer(-0.66) - 0.04, s * 0.2);
        m.tube(grip, neck, [0.022; 2], 0xe0b070, WOOD, 6);
        m.tube(
            grip,
            grip + (grip - neck).normalize() * 0.14,
            [0.026; 2],
            DARK,
            WOOD,
            6,
        );
        let dir = (neck - grip).normalize();
        let rot = Quat::from_rotation_arc(Vec3::X, dir);
        m.block(
            neck + dir * 0.2,
            vec3(0.4, 0.018, 0.12),
            rot,
            0xe0b070,
            WOOD,
        );
        m.block(neck + dir * 0.36, vec3(0.08, 0.02, 0.122), rot, TEAL, WOOD);
    }
    coil(m, vec3(0.92, sole, 0.), 0.11);
    // A tin bailer on the floorboards.
    m.tube(
        vec3(-0.32, sole, 0.18),
        vec3(-0.32, sole + 0.09, 0.18),
        [0.05, 0.055],
        0xa9aeb8,
        SOLID,
        8,
    );
    m.tube(
        vec3(-0.27, sole + 0.05, 0.18),
        vec3(-0.17, sole + 0.07, 0.15),
        [0.012; 2],
        0x8a8f99,
        SOLID,
        4,
    );
}

// Dock. A landing stage reaching out toward +Z, with a ladder into the water.

fn dock(m: &mut Batch, lit: bool) {
    let mut r = Rng(0xd0c4);
    let (hx, hz) = (DOCK.x, DOCK.y);
    let front = hz - 0.18;
    // Piles in three rows under cap beams, then joists and the deck.
    for z in [-front, 0., front] {
        for x in [-0.98, 0.98] {
            if z < front {
                pile(m, x, z, DECK - 0.27);
            }
        }
        cube(
            m,
            vec3(-hx - 0.04, DECK - 0.33, z - 0.07),
            vec3(hx + 0.04, DECK - 0.21, z + 0.07),
            DARK,
            WOOD,
        );
    }
    for x in [-0.9, 0., 0.9] {
        cube(
            m,
            vec3(x - 0.06, DECK - 0.21, -hz),
            vec3(x + 0.06, DECK - 0.07, hz),
            0x8a4a30,
            WOOD,
        );
    }
    let n = (2. * hz / 0.2).round() as usize;
    let pitch = 2. * hz / n as f32;
    for k in 0..n {
        let z = -hz + pitch * (k as f32 + 0.5);
        m.block(
            vec3(r.range(-0.03, 0.03), DECK - 0.035, z),
            vec3(2. * hx - r.range(0., 0.06), 0.07, pitch - 0.018),
            Quat::IDENTITY,
            r.pick(CEDAR),
            WOOD,
        );
        for x in [-0.9, 0.9] {
            m.oval(vec3(x, DECK, z), vec3(0.022, 0.01, 0.022), 0x603828, SOLID);
        }
    }
    // Rim boards on the three sides that face the water.
    cube(
        m,
        vec3(-hx - 0.03, DECK - 0.2, hz),
        vec3(hx + 0.03, DECK - 0.05, hz + 0.05),
        0x8a4a30,
        WOOD,
    );
    for s in [-1., 1.] {
        cube(
            m,
            vec3(s * hx - 0.025, DECK - 0.2, -hz),
            vec3(s * hx + 0.025, DECK - 0.05, hz),
            0x8a4a30,
            WOOD,
        );
    }
    // Mooring posts at the front corners, a rope made fast to one of them.
    for s in [-1., 1.] {
        post(m, s * 0.98, front, DECK + 0.42);
    }
    coil(m, vec3(-0.62, DECK, front - 0.12), 0.13);
    for k in 0..4 {
        let y = DECK + 0.2 + k as f32 * 0.04;
        m.tube(
            vec3(-0.98, y, front),
            vec3(-0.98, y + 0.03, front),
            [0.11; 2],
            ROPE,
            SOLID,
            8,
        );
    }
    let mut a = vec3(-0.9, DECK + 0.24, front + 0.08);
    for k in 1..=5 {
        let t = k as f32 / 5.;
        let b = vec3(
            -0.9 + 0.16 * t,
            DECK + 0.24 - 0.6 * t * t,
            front + 0.08 + 0.3 * t,
        );
        m.tube(a, b, [0.02; 2], ROPE, SOLID, 4);
        a = b;
    }
    // A ladder down the front, between rope fenders.
    for x in [0.26, 0.62] {
        cube(
            m,
            vec3(x - 0.03, -0.55, hz + 0.05),
            vec3(x + 0.03, DECK + 0.32, hz + 0.11),
            DARK,
            WOOD,
        );
    }
    for k in 0..5 {
        let y = DECK - 0.1 - k as f32 * 0.2;
        cube(
            m,
            vec3(0.26, y - 0.025, hz + 0.06),
            vec3(0.62, y + 0.025, hz + 0.1),
            HONEY,
            WOOD,
        );
    }
    for x in [-0.36, 0.86] {
        let top = vec3(x, DECK - 0.06, hz + 0.08);
        m.tube(top, top - Vec3::Y * 0.1, [0.012; 2], ROPE, SOLID, 4);
        m.tube(
            top - Vec3::Y * 0.12,
            top - Vec3::Y * 0.4,
            [0.07; 2],
            ROPE,
            SOLID,
            8,
        );
        for y in [0.12, 0.4] {
            m.oval(top - Vec3::Y * y, vec3(0.07, 0.03, 0.07), 0xd9ad62, SOLID);
        }
    }
    // A cleat on the open side.
    let cleat = vec3(hx - 0.1, DECK, 0.2);
    cube(
        m,
        cleat + vec3(-0.03, 0., -0.05),
        cleat + vec3(0.03, 0.05, 0.05),
        IRON,
        SOLID,
    );
    m.tube(
        cleat + vec3(0., 0.05, -0.12),
        cleat + vec3(0., 0.05, 0.12),
        [0.022; 2],
        IRON,
        SOLID,
        6,
    );
    // A lantern on a post at the landward corner, and a bucket beside it.
    let lamp = vec3(-0.95, DECK, -front);
    cube(
        m,
        lamp + vec3(-0.055, 0., -0.055),
        lamp + vec3(0.055, 0.92, 0.055),
        DARK,
        WOOD,
    );
    lantern(m, lamp + Vec3::Y * 0.92, 1., lit);
    bucket(m, vec3(-0.55, DECK, -front + 0.05), 0.12, true);
    for x in [-0.98, 0.98] {
        reeds(m, &mut r, vec2(x + 0.1, front + 0.1));
    }
}

/// Where a lit dock lantern's glow comes from.
pub const DOCK_LAMP: Vec3 = vec3(-0.95, DECK + 1.12, -(DOCK.y - 0.18));

// Pier. A boardwalk on piles that repeats along X, with railings on either side.

fn pier(m: &mut Batch, posts: &[f32], b: Build) {
    let mut r = Rng(0x91e2);
    let (start, end) = (posts[0], *posts.last().unwrap());
    let (x0, x1) = (start - 0.12, end + 0.12);
    for z in [-0.6, 0., 0.6] {
        cube(
            m,
            vec3(x0, DECK - 0.21, z - 0.06),
            vec3(x1, DECK - 0.07, z + 0.06),
            0x8a4a30,
            WOOD,
        );
    }
    planks(m, &mut r, (x0, x1), 2. * PIER, 0.6);
    let sides = [(b.left, -1.), (b.right, 1.)];
    for &x in posts {
        cube(
            m,
            vec3(x - 0.07, DECK - 0.33, -0.88),
            vec3(x + 0.07, DECK - 0.21, 0.88),
            DARK,
            WOOD,
        );
        for (railed, s) in sides {
            let z = s * 0.82;
            if railed {
                post(m, x, z, DECK + 0.98);
            } else {
                // A stubby bollard to tie up to.
                post(m, x, z, DECK + 0.3);
            }
        }
        for s in [-1., 1.] {
            strut(
                m,
                vec3(x, -0.4, s * 0.8),
                vec3(x, DECK - 0.36, -s * 0.8),
                0.06,
                DARK,
                WOOD,
            );
        }
    }
    for (railed, s) in sides {
        if !railed {
            continue;
        }
        let z = s * 0.82;
        cube(
            m,
            vec3(start - 0.05, DECK + 0.84, z - 0.05),
            vec3(end + 0.05, DECK + 0.91, z + 0.05),
            HONEY,
            WOOD,
        );
        for pair in posts.windows(2) {
            swag(
                m,
                vec3(pair[0], DECK + 0.58, z),
                vec3(pair[1], DECK + 0.58, z),
                0.16,
                0xe2a05a,
            );
        }
    }
    // A life ring on the first bay, and a gull keeping watch at the end.
    let front = if b.right {
        Some(1.)
    } else if b.left {
        Some(-1.)
    } else {
        None
    };
    if let Some(s) = front {
        let c = (posts[0] + posts[1]) * 0.5;
        life_ring(
            m,
            vec3(c, DECK + 0.62, s * 0.9),
            Quat::from_rotation_y(if s > 0. { 0. } else { PI }),
        );
        gull(m, vec3(end, DECK + 0.99, s * 0.82));
    }
    coil(m, vec3(end - 0.35, DECK, -0.35), 0.12);
    for (i, &x) in posts.iter().enumerate() {
        if i % 2 == 0 {
            reeds(m, &mut r, vec2(x + 0.12, 0.95));
        }
    }
}

// Pond bridges: a wooden arch, a stone humpback or a low plank walk.

fn pond_bridge(m: &mut Batch, posts: &[f32], span: Span) {
    let half = *posts.last().unwrap();
    match span {
        Span::Arched => arched(m, posts, half),
        Span::Stone => stone(m, posts, half),
        Span::Plank => plank(m, posts, half),
    }
}

fn arched(m: &mut Batch, posts: &[f32], half: f32) {
    let mut r = Rng(0xa2c4);
    let h = |x: f32| span_height(Span::Arched, x, half);
    let curve = |dy: f32| -> Vec<Vec2> {
        (0..=24)
            .map(|i| {
                let x = -half + 2. * half * i as f32 / 24.;
                vec2(x, h(x) + dy)
            })
            .collect()
    };
    // Deck planks, evenly spaced along the curve.
    let marks = stations(half, 0.2, h);
    for pair in marks.windows(2) {
        let (a, b) = (vec2(pair[0], h(pair[0])), vec2(pair[1], h(pair[1])));
        let d = b - a;
        let rot = Quat::from_rotation_z(d.y.atan2(d.x));
        m.block(
            a.midpoint(b).extend(r.range(-0.02, 0.02)) + rot * Vec3::NEG_Y * 0.035,
            vec3(d.length() - 0.016, 0.07, 1.24 - r.range(0., 0.05)),
            rot,
            r.pick(CEDAR),
            WOOD,
        );
    }
    // Stringers under the deck and the laminated arch beneath them.
    for z in [-0.5, 0., 0.5] {
        rail(m, &curve(-0.14), z, vec2(0.14, 0.1), 0x8a4a30, WOOD);
    }
    let reach = half + 0.12;
    let crown = h(0.) - 0.3;
    let arch: Vec<Vec2> = (0..=24)
        .map(|i| {
            let x = -reach + 2. * reach * i as f32 / 24.;
            vec2(x, -0.32 + (crown + 0.32) * (1. - (x / reach).powi(2)))
        })
        .collect();
    for s in [-1., 1.] {
        rail(m, &curve(-0.12), s * 0.64, vec2(0.17, 0.07), DARK, WOOD);
        rail(m, &arch, s * 0.6, vec2(0.12, 0.1), DARK, WOOD);
        // Spindles tie the arch to the deck.
        let n = ((2. * half) / 0.4).round().max(2.) as usize;
        for i in 1..n {
            let x = -half + 2. * half * i as f32 / n as f32;
            let low = -0.32 + (crown + 0.32) * (1. - (x / reach).powi(2));
            if h(x) - 0.2 - low > 0.05 {
                cube(
                    m,
                    vec3(x - 0.025, low, s * 0.6 - 0.025),
                    vec3(x + 0.025, h(x) - 0.18, s * 0.6 + 0.025),
                    DARK,
                    WOOD,
                );
            }
        }
    }
    // Balusters, posts at the joints, a handrail and newel posts at each end.
    for s in [-1., 1.] {
        let z = s * 0.64;
        rail(m, &curve(0.78), z, vec2(0.07, 0.1), HONEY, WOOD);
        rail(m, &curve(0.06), z, vec2(0.05, 0.07), HONEY, WOOD);
        let n = ((2. * half) / 0.36).round().max(2.) as usize;
        for i in 1..n {
            let x = -half + 2. * half * i as f32 / n as f32;
            cube(
                m,
                vec3(x - 0.018, h(x) + 0.06, z - 0.018),
                vec3(x + 0.018, h(x) + 0.76, z + 0.018),
                0x8a4a30,
                WOOD,
            );
        }
        for (i, &x) in posts.iter().enumerate() {
            let end = i == 0 || i + 1 == posts.len();
            let w = if end { 0.08 } else { 0.06 };
            let top = h(x) + if end { 0.96 } else { 0.86 };
            let foot = if end { -0.3 } else { h(x) - 0.2 };
            cube(
                m,
                vec3(x - w, foot, z - w),
                vec3(x + w, top, z + w),
                DARK,
                WOOD,
            );
            if end {
                cube(
                    m,
                    vec3(x - w - 0.02, top, z - w - 0.02),
                    vec3(x + w + 0.02, top + 0.04, z + w + 0.02),
                    HONEY,
                    WOOD,
                );
                m.oval(vec3(x, top + 0.1, z), Vec3::splat(0.075), CAP, SOLID);
            } else {
                pyramid(m, vec3(x, top, z), Vec2::splat(w + 0.01), 0.1, HONEY, WOOD);
                // Inner joints stand on piles in the water.
                pile(m, x, s * 0.5, h(x) - 0.2);
            }
        }
    }
    for x in [-half, half] {
        reeds(m, &mut r, vec2(x * 0.82, 0.78));
    }
}

fn stone(m: &mut Batch, posts: &[f32], half: f32) {
    let mut r = Rng(0x570e);
    let h = |x: f32| span_height(Span::Stone, x, half);
    let face = 0.66;
    let spring = -0.1;
    let ring = 0.22;
    let foot = -0.35;
    let end = half + 0.16;
    // One arch per bay, as wide as the bay and as tall as the deck allows.
    let arches: Vec<(f32, f32)> = posts
        .windows(2)
        .map(|p| {
            let c = (p[0] + p[1]) * 0.5;
            let rad = ((p[1] - p[0]) * 0.5 - 0.22)
                .min(h(c) - 0.36 - spring)
                .max(0.2);
            (c, rad)
        })
        .collect();
    let extrados = |x: f32| {
        arches.iter().find_map(|&(c, rad)| {
            let big = rad + ring;
            ((x - c).abs() < big).then(|| spring + (big * big - (x - c).powi(2)).max(0.).sqrt())
        })
    };
    // Column edges, with breaks where the arches begin so no stone spans an opening.
    let breaks: Vec<f32> = arches
        .iter()
        .flat_map(|&(c, rad)| [c - rad - ring, c - rad, c + rad, c + rad + ring])
        .collect();
    let mut edges = vec![-end, end];
    let mut x = -end + r.range(0.3, 0.5);
    while x < end - 0.2 {
        if breaks.iter().all(|b| (x - b).abs() > 0.12) {
            edges.push(x);
        }
        x += r.range(0.3, 0.5);
    }
    edges.extend(breaks.iter().copied());
    edges.sort_by(f32::total_cmp);
    let top = |x: f32| h(x.clamp(-half, half)) - 0.08;
    for s in [-1., 1.] {
        let z = s * (face - 0.12);
        for (i, pair) in edges.windows(2).enumerate() {
            let (xa, xb) = (pair[0], pair[1]);
            let open = arches
                .iter()
                .any(|&(c, rad)| ((xa + xb) * 0.5 - c).abs() < rad + ring);
            let bottom = |x: f32| {
                if open {
                    extrados(x).unwrap_or(foot)
                } else {
                    foot
                }
            };
            let (ya, yb) = ((bottom(xa), top(xa)), (bottom(xb), top(xb)));
            // A mortar backing, then courses that follow the deck and the arches.
            prism(
                m,
                [
                    vec2(xa, ya.0),
                    vec2(xb, yb.0),
                    vec2(xb, yb.1),
                    vec2(xa, ya.1),
                ],
                z - s * 0.02,
                0.2,
                rgb(0x8f8a7c),
            );
            let rows = (((ya.1 - ya.0).max(yb.1 - yb.0)) / 0.16).round().max(1.) as usize;
            let shift = if i % 2 == 0 { 0. } else { 0.5 };
            let mut cuts = vec![0.];
            cuts.extend((0..rows).map(|k| ((k as f32 + 1. - shift) / rows as f32).min(1.)));
            cuts.dedup_by(|a, b| (*a - *b).abs() < 0.05);
            if *cuts.last().unwrap() < 1. {
                cuts.push(1.);
            }
            for w in cuts.windows(2) {
                let lerp = |(lo, hi): (f32, f32), t: f32| lo + (hi - lo) * t;
                let g = 0.014;
                let col = rgb(r.pick(FIELD)) * r.range(0.97, 1.1);
                prism(
                    m,
                    [
                        vec2(xa + g, lerp(ya, w[0]) + g),
                        vec2(xb - g, lerp(yb, w[0]) + g),
                        vec2(xb - g, lerp(yb, w[1]) - g),
                        vec2(xa + g, lerp(ya, w[1]) - g),
                    ],
                    z,
                    0.24 + r.range(0., 0.03),
                    col,
                );
            }
        }
    }
    // Voussoirs ring each arch, with a lighter keystone, over a vault and its piers.
    for &(c, rad) in &arches {
        let count = ((PI * (rad + ring * 0.5)) / 0.2).round().max(5.) as usize | 1;
        for k in 0..count {
            let (a0, a1) = (
                PI * k as f32 / count as f32 + 0.012,
                PI * (k + 1) as f32 / count as f32 - 0.012,
            );
            let key = k == count / 2;
            let out = rad + ring + if key { 0.05 } else { 0. };
            let p = |a: f32, rr: f32| vec2(c + a.cos() * rr, spring + a.sin() * rr);
            let col = rgb(if key { DRESSED[2] } else { r.pick(DRESSED) }) * r.range(0.95, 1.03);
            prism(
                m,
                [p(a0, out), p(a1, out), p(a1, rad), p(a0, rad)],
                0.,
                2. * face + 0.04,
                col,
            );
        }
        let sides = 14;
        for k in 0..sides {
            let (a0, a1) = (
                PI * k as f32 / sides as f32,
                PI * (k + 1) as f32 / sides as f32,
            );
            let p = |a: f32, zz: f32| vec3(c + a.cos() * rad, spring + a.sin() * rad, zz);
            let n = -vec3(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.);
            m.face(
                [p(a0, -face), p(a1, -face), p(a1, face), p(a0, face)],
                n,
                rgb(darken(DRESSED[k % DRESSED.len()], 0.86)),
                SOLID,
            );
        }
        for s in [-1., 1.] {
            stone_block(
                m,
                vec3(c + s * (rad + ring * 0.5), (spring + foot) * 0.5, 0.),
                vec3(ring + 0.02, spring - foot, 2. * face - 0.04),
                Quat::IDENTITY,
                rgb(r.pick(FIELD)) * 0.9,
            );
        }
    }
    // Ends of the abutments, where the bridge meets the banks.
    for s in [-1., 1.] {
        stone_block(
            m,
            vec3(s * (end - 0.06), (foot + top(s * end)) * 0.5, 0.),
            vec3(0.12, top(s * end) - foot, 2. * face - 0.06),
            Quat::IDENTITY,
            rgb(FIELD[3]),
        );
    }
    // Flagstones laid across the deck.
    let marks = stations(half, 0.32, h);
    for pair in marks.windows(2) {
        let (a, b) = (vec2(pair[0], h(pair[0])), vec2(pair[1], h(pair[1])));
        let d = b - a;
        let rot = Quat::from_rotation_z(d.y.atan2(d.x));
        let mid = a.midpoint(b).extend(0.);
        m.block(
            mid + rot * Vec3::NEG_Y * 0.06,
            vec3(d.length() + 0.02, 0.1, 2. * face - 0.04),
            rot,
            0x8f8a7c,
            SOLID,
        );
        let pieces = if r.unit() < 0.5 { 2 } else { 3 };
        let width = 2. * (face - 0.2);
        for k in 0..pieces {
            let z = -width * 0.5 + width * (k as f32 + 0.5) / pieces as f32;
            stone_block(
                m,
                mid + rot * vec3(0., -0.03, z),
                vec3(d.length() - 0.025, 0.06, width / pieces as f32 - 0.025),
                rot,
                rgb(r.pick(DRESSED)) * r.range(0.93, 1.03),
            );
        }
    }
    // Low parapets of two staggered courses under coping stones, with moss and trailing ivy.
    let wall = 0.3;
    let parapet = stations(half, 0.27, h);
    let edge = |x: f32, y: f32| vec2(x, h(x) + y);
    for s in [-1., 1.] {
        let z = s * (face - 0.11);
        for (i, pair) in parapet.windows(2).enumerate() {
            let (xa, xb) = (pair[0] + 0.01, pair[1] - 0.01);
            let mid = (xa + xb) * 0.5;
            for (row, (y0, y1)) in [(-0.1, 0.1), (0.1, wall)].into_iter().enumerate() {
                // Every other course breaks its joint in the middle of the stone below.
                let cuts: &[(f32, f32)] = if (i + row) % 2 == 0 {
                    &[(xa, xb)]
                } else {
                    &[(xa, mid - 0.01), (mid + 0.01, xb)]
                };
                for &(u, v) in cuts {
                    prism(
                        m,
                        [
                            edge(u, y0 + 0.01),
                            edge(v, y0 + 0.01),
                            edge(v, y1 - 0.01),
                            edge(u, y1 - 0.01),
                        ],
                        z,
                        0.22,
                        rgb(r.pick(FIELD)) * r.range(0.97, 1.1),
                    );
                }
            }
            prism(
                m,
                [
                    edge(xa - 0.004, wall),
                    edge(xb + 0.004, wall),
                    edge(xb + 0.004, wall + 0.07),
                    edge(xa - 0.004, wall + 0.07),
                ],
                z,
                0.3,
                rgb(r.pick(DRESSED)),
            );
            if r.unit() < 0.3 {
                moss(m, &mut r, vec3(mid, h(mid) + wall + 0.07, z), 0.08);
            }
        }
        // Newel piers at both ends.
        for x in [-half, half] {
            let base = h(x);
            stone_block(
                m,
                vec3(x, base + 0.15, z),
                vec3(0.3, 0.5, 0.3),
                Quat::IDENTITY,
                rgb(DRESSED[0]),
            );
            cube(
                m,
                vec3(x - 0.19, base + 0.4, z - 0.19),
                vec3(x + 0.19, base + 0.46, z + 0.19),
                DRESSED[2],
                SOLID,
            );
            m.ellipsoid(
                vec3(x, base + 0.56, z),
                Vec3::splat(0.1),
                rgb(DRESSED[1]),
                SOLID,
                10,
                6,
            );
        }
    }
    for &(c, rad) in &arches {
        let x = c + rad * r.range(-0.5, 0.5);
        let length = r.range(0.5, (h(x) + wall - spring - rad * 0.5).max(0.6));
        ivy(
            m,
            &mut r,
            vec3(x, h(x) + wall, face + 0.03),
            length,
            Vec3::Z,
        );
    }
}

fn plank(m: &mut Batch, posts: &[f32], half: f32) {
    let mut r = Rng(0x91a4);
    let y = span_height(Span::Plank, 0., half);
    let (x0, x1) = (-half - 0.1, half + 0.1);
    // Short piles under every post and halfway along each bay.
    let mut bents: Vec<f32> = posts.to_vec();
    bents.extend(posts.windows(2).map(|p| (p[0] + p[1]) * 0.5));
    for &x in &bents {
        cube(
            m,
            vec3(x - 0.06, y - 0.28, -0.6),
            vec3(x + 0.06, y - 0.17, 0.6),
            DARK,
            WOOD,
        );
        for z in [-0.46, 0.46] {
            pile(m, x, z, y - 0.17);
        }
    }
    for z in [-0.42, 0., 0.42] {
        cube(
            m,
            vec3(x0, y - 0.17, z - 0.05),
            vec3(x1, y - 0.07, z + 0.05),
            0x8a4a30,
            WOOD,
        );
    }
    // Uneven planks, each one laid by hand.
    let n = ((x1 - x0) / 0.19).round() as usize;
    let pitch = (x1 - x0) / n as f32;
    for k in 0..n {
        let x = x0 + pitch * (k as f32 + 0.5);
        m.block(
            vec3(x, y - 0.035 + r.range(-0.008, 0.004), r.range(-0.04, 0.04)),
            vec3(pitch - 0.022, 0.07, 1.14 - r.range(0., 0.1)),
            Quat::from_rotation_y(r.range(-0.03, 0.03)),
            r.pick(&[0xcb8041, 0xf1ad5d, 0xdf994e, 0xce8641]),
            WOOD,
        );
    }
    // Rope handrails sag between the posts.
    for s in [-1., 1.] {
        let z = s * 0.6;
        for &x in posts {
            m.tube(
                vec3(x, y - 0.1, z),
                vec3(x, y + 0.82, z),
                [0.06, 0.054],
                0x955032,
                BARK,
                7,
            );
            m.oval(vec3(x, y + 0.82, z), vec3(0.055, 0.02, 0.055), CAP, SOLID);
        }
        for pair in posts.windows(2) {
            for (dy, sag) in [(0.72, 0.18), (0.38, 0.1)] {
                swag(
                    m,
                    vec3(pair[0], y + dy, z),
                    vec3(pair[1], y + dy, z),
                    sag,
                    ROPE,
                );
            }
        }
    }
    for &x in &bents {
        if r.unit() < 0.6 {
            let z = if r.unit() < 0.5 { -0.8 } else { 0.8 };
            reeds(m, &mut r, vec2(x + 0.1, z));
        }
    }
}

// Fountain. Three tiers of dressed stone; water spills from each bowl.

/// A round pool of water at `center`. Ripples ring out from `land`, a radius.
fn pool(m: &mut Batch, center: Vec3, radius: f32, land: f32) {
    let (sectors, rings) = (28usize, 5usize);
    let first = m.next_index();
    for j in 0..=rings {
        let rad = radius * j as f32 / rings as f32;
        for i in 0..sectors {
            let a = i as f32 * TAU / sectors as f32;
            let bank = (radius - rad) * 1.6;
            let ripple = ((rad - land).abs() / radius * 1.1).min(0.98);
            m.vertex(
                center + vec3(a.cos() * rad, 0., a.sin() * rad),
                Vec3::Y,
                vec3(ripple, 1., 1.),
                WATER,
                bank,
            );
        }
    }
    for j in 1..=rings {
        for i in 0..sectors {
            let k = first + (j * sectors + i) as u32;
            let next = first + (j * sectors + (i + 1) % sectors) as u32;
            m.quad(k - sectors as u32, next - sectors as u32, next, k);
        }
    }
}

/// A curved sheet of falling water through `profile` (radius, height, flow)
/// between two angles around `center`.
fn spill(m: &mut Batch, center: Vec3, profile: &[(f32, f32, f32)], (a0, a1): (f32, f32)) {
    let steps = 3usize;
    let first = m.next_index();
    for &(rad, y, flow) in profile {
        for i in 0..=steps {
            let a = a0 + (a1 - a0) * i as f32 / steps as f32;
            let dir = vec3(a.cos(), 0., a.sin());
            m.vertex(
                center + dir * rad + Vec3::Y * y,
                dir,
                Vec3::ONE,
                CASCADE,
                flow,
            );
        }
    }
    let cols = (steps + 1) as u32;
    for j in 1..profile.len() as u32 {
        for i in 0..steps as u32 {
            let k = first + j * cols + i;
            m.quad(k - cols, k - cols + 1, k + 1, k);
        }
    }
}

/// Streams spilling evenly from a bowl's lip, each `spread` radians wide either side,
/// with a little froth where each one lands.
fn streams(m: &mut Batch, profile: &[(f32, f32, f32)], count: usize, spread: f32) {
    let (land, y, _) = *profile.last().unwrap();
    for k in 0..count {
        let a = (k as f32 + 0.5) * TAU / count as f32;
        spill(m, Vec3::ZERO, profile, (a - spread, a + spread));
        for (dr, da, s) in [(0.03, 0., 0.05), (-0.04, 0.6, 0.035), (0.02, -0.7, 0.03)] {
            let b = a + da * spread;
            m.oval(
                vec3(b.cos(), 0., b.sin()) * (land + dr) + Vec3::Y * (y + 0.004),
                vec3(s, s * 0.35, s),
                0xe1fff0,
                SOLID,
            );
        }
    }
}

/// A shallow stone bowl on a stem, with scalloped lobes underneath and an open lip.
fn bowl(m: &mut Batch, y: f32, radius: f32, depth: f32) {
    m.tube(
        Vec3::Y * (y - depth),
        Vec3::Y * y,
        [radius * 0.24, radius],
        DRESSED[1],
        SOLID,
        16,
    );
    let sides = 20;
    let ring = |i: usize, rad: f32, h: f32| {
        let a = i as f32 * TAU / sides as f32;
        vec3(a.cos() * rad, h, a.sin() * rad)
    };
    let (outer, inner, lo, hi) = (radius + 0.025, radius - 0.035, y - 0.03, y + 0.05);
    for i in 0..sides {
        let n = ring(i, 1., 0.) + ring(i + 1, 1., 0.);
        m.face(
            [
                ring(i, outer, lo),
                ring(i + 1, outer, lo),
                ring(i + 1, outer, hi),
                ring(i, outer, hi),
            ],
            n.normalize(),
            rgb(DRESSED[0]),
            SOLID,
        );
        m.face(
            [
                ring(i, inner, hi),
                ring(i + 1, inner, hi),
                ring(i + 1, outer, hi),
                ring(i, outer, hi),
            ],
            Vec3::Y,
            rgb(DRESSED[2]),
            SOLID,
        );
        m.face(
            [
                ring(i, inner, y),
                ring(i + 1, inner, y),
                ring(i + 1, inner, hi),
                ring(i, inner, hi),
            ],
            -n.normalize(),
            rgb(DRESSED[3]),
            SOLID,
        );
    }
    let lobes = 12;
    for k in 0..lobes {
        let a = k as f32 * TAU / lobes as f32;
        m.ellipsoid(
            vec3(a.cos(), 0., a.sin()) * radius * 0.66 + Vec3::Y * (y - depth * 0.55),
            vec3(radius * 0.17, depth * 0.38, radius * 0.17),
            rgb(DRESSED[2]),
            SOLID,
            8,
            5,
        );
    }
}

fn fountain(m: &mut Batch) {
    let mut r = Rng(0xf047);
    // A low step, then the basin wall and a broad coping.
    ring_course(m, &mut r, (-0.14, 0.06), (1.12, 0.32), 16, 0.25, FIELD);
    ring_course(m, &mut r, (0.06, 0.26), (1.0, 0.22), 14, 0., DRESSED);
    ring_course(m, &mut r, (0.26, 0.42), (1.0, 0.22), 14, 0.5, DRESSED);
    ring_course(m, &mut r, (0.42, 0.5), (1.0, 0.34), 12, 0.2, DRESSED);
    m.tube(
        Vec3::Y * 0.04,
        Vec3::Y * 0.06,
        [0.9; 2],
        0x2d6f80,
        SOLID,
        16,
    );
    pool(m, Vec3::Y * 0.38, 0.89, 0.76);
    // Pedestal and lower bowl.
    stone_block(
        m,
        Vec3::Y * 0.3,
        vec3(0.36, 0.5, 0.36),
        Quat::IDENTITY,
        rgb(DRESSED[0]),
    );
    fluted(
        m,
        Vec3::Y * 0.54,
        Vec3::Y * 1.0,
        [0.15, 0.12],
        12,
        [DRESSED[2], darken(DRESSED[3], 0.9)],
        SOLID,
    );
    bowl(m, 1.22, 0.62, 0.24);
    pool(m, Vec3::Y * 1.255, 0.6, 0.);
    // Upper column, bowl and a little jet.
    fluted(
        m,
        Vec3::Y * 1.25,
        Vec3::Y * 1.7,
        [0.085, 0.07],
        10,
        [DRESSED[2], darken(DRESSED[3], 0.9)],
        SOLID,
    );
    bowl(m, 1.82, 0.3, 0.14);
    pool(m, Vec3::Y * 1.855, 0.28, 0.);
    m.ellipsoid(
        Vec3::Y * 1.92,
        vec3(0.07, 0.1, 0.07),
        rgb(DRESSED[0]),
        SOLID,
        10,
        6,
    );
    // A little jet bubbles up from the finial.
    for k in 0..3 {
        let a = k as f32 * PI / 3.;
        let u = vec3(a.cos(), 0., a.sin()) * 0.028;
        let (lo, hi) = (Vec3::Y * 1.98, Vec3::Y * 2.14);
        let ids = [lo - u, lo + u, hi + u * 0.6, hi - u * 0.6].map(|p| {
            let flow = if p.y > 2. { 1.6 } else { 1.2 };
            m.vertex(p, Vec3::Z, Vec3::ONE, CASCADE, flow)
        });
        m.quad(ids[0], ids[1], ids[2], ids[3]);
    }
    m.oval(Vec3::Y * 2.15, vec3(0.05, 0.035, 0.05), 0xe1fff0, SOLID);
    // Water spills from every lip into the pool below.
    streams(
        m,
        &[
            (0.33, 1.86, 1.45),
            (0.37, 1.78, 1.75),
            (0.39, 1.55, 2.6),
            (0.4, 1.27, 4.15),
        ],
        6,
        0.08,
    );
    streams(
        m,
        &[
            (0.65, 1.27, 1.45),
            (0.69, 1.2, 1.7),
            (0.72, 1.02, 2.3),
            (0.74, 0.78, 3.0),
            (0.75, 0.55, 3.7),
            (0.76, 0.39, 4.2),
        ],
        12,
        0.05,
    );
    // Lily pads, moss on the coping, a frog and flowers round the step.
    for (a, rad, flower) in [(0.6f32, 0.45, true), (2.3, 0.5, false), (4.1, 0.38, false)] {
        land::lily(m, &mut r, vec3(a.cos() * rad, 0.39, a.sin() * rad), flower);
    }
    for _ in 0..5 {
        let a = r.range(0., TAU);
        moss(m, &mut r, vec3(a.cos() * 1.0, 0.5, a.sin() * 1.0), 0.07);
    }
    frog(m, vec3(0.62, 0.5, 0.78));
    for k in 0..7 {
        let a = 0.9 + k as f32 * 0.24 + r.range(-0.05, 0.05);
        let base = vec3(a.cos() * 1.2, 0.02, a.sin() * 1.2);
        let tip = base + vec3(r.range(-0.03, 0.03), r.range(0.14, 0.24), 0.02);
        m.tube(base, tip, [0.012, 0.009], 0x4f8a3a, SOLID, 4);
        bloom(m, tip, posy(&mut r), 0.065);
    }
    for _ in 0..12 {
        let a = r.range(0., TAU);
        let p = Vec2::from_angle(a) * r.range(1.18, 1.3);
        land::tuft(m, &mut r, p, |_| 0.);
    }
}

/// A little green frog sitting on `p`, facing the camera.
fn frog(m: &mut Batch, p: Vec3) {
    let green = 0x7cc043;
    m.ellipsoid(
        p + vec3(0., 0.045, 0.),
        vec3(0.075, 0.05, 0.085),
        rgb(green),
        SOLID,
        10,
        6,
    );
    m.ellipsoid(
        p + vec3(0., 0.08, 0.05),
        vec3(0.06, 0.04, 0.05),
        rgb(green),
        SOLID,
        10,
        6,
    );
    m.oval(
        p + vec3(0., 0.05, 0.03),
        vec3(0.05, 0.03, 0.05),
        0xd8f0a0,
        SOLID,
    );
    for s in [-1., 1.] {
        m.oval(
            p + vec3(s * 0.035, 0.115, 0.05),
            Vec3::splat(0.022),
            0xfffce5,
            SOLID,
        );
        m.oval(
            p + vec3(s * 0.037, 0.118, 0.068),
            Vec3::splat(0.01),
            0x2a2633,
            SOLID,
        );
        m.oval(
            p + vec3(s * 0.06, 0.012, 0.06),
            vec3(0.03, 0.012, 0.04),
            green,
            SOLID,
        );
        m.oval(
            p + vec3(s * 0.07, 0.025, -0.04),
            vec3(0.03, 0.025, 0.05),
            0x6aae3a,
            SOLID,
        );
    }
}

// Lighthouse. A striped tower on a rocky footing, faced toward +Z.

const TOWER: (f32, f32, f32, f32) = (0.6, 4.5, 0.86, 0.56);
/// Where a lit lighthouse's lamp shines from, and how far it reaches.
pub const BEACON: Vec3 = vec3(0., 4.95, 0.);

fn lighthouse(m: &mut Batch, lit: bool) {
    let mut r = Rng(0x119e);
    for k in 0..7 {
        let a = k as f32 * TAU / 7. + 0.4;
        let p = Vec2::from_angle(a) * r.range(1.0, 1.08);
        land::boulder(m, p, r.range(0.26, 0.36), &mut r);
    }
    ring_course(m, &mut r, (-0.16, 0.2), (1.02, 0.34), 16, 0., FIELD);
    ring_course(m, &mut r, (0.2, 0.5), (0.98, 0.3), 15, 0.5, FIELD);
    ring_course(m, &mut r, (0.5, 0.6), (0.96, 0.28), 14, 0.2, DRESSED);
    let (y0, y1, r0, r1) = TOWER;
    let sides = 16;
    let rad = |y: f32| r0 + (r1 - r0) * (y - y0) / (y1 - y0);
    let corner = |i: usize, y: f32| {
        let a = (i as f32 - 0.5) * TAU / sides as f32;
        vec3(a.sin() * rad(y), y, a.cos() * rad(y))
    };
    let bands = 8;
    for k in 0..bands {
        let (ya, yb) = (
            y0 + (y1 - y0) * k as f32 / bands as f32,
            y0 + (y1 - y0) * (k + 1) as f32 / bands as f32,
        );
        let col = if k % 2 == 0 { 0xf6eedc } else { SIGNAL };
        for i in 0..sides {
            let q = [
                corner(i, ya),
                corner(i + 1, ya),
                corner(i + 1, yb),
                corner(i, yb),
            ];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
            let n = if n.dot(q[0] + q[1]) < 0. { -n } else { n };
            m.face(q, n, rgb(col) * if i % 2 == 0 { 1. } else { 0.95 }, SOLID);
        }
    }
    let apothem = |y: f32| rad(y) * (PI / sides as f32).cos();
    let lean = ((r0 - r1) * (PI / sides as f32).cos()).atan2(y1 - y0);
    let tilt = Quat::from_rotation_x(lean);
    let on_face =
        |yaw: f32, y: f32, out: f32| Quat::from_rotation_y(yaw) * vec3(0., y, apothem(y) + out);
    // A teal door under a little stone hood, with a step.
    let door = on_face(0., 1.08, 0.02);
    m.block(door, vec3(0.56, 0.96, 0.06), tilt, DARK, WOOD);
    for k in 0..4 {
        m.block(
            door + tilt * vec3(-0.18 + k as f32 * 0.12, -0.02, 0.035),
            vec3(0.11, 0.84, 0.04),
            tilt,
            r.pick(&[0x4f8f9a, 0x478592, 0x5a99a3]),
            WOOD,
        );
    }
    m.oval(
        door + tilt * vec3(0.17, 0., 0.08),
        Vec3::splat(0.03),
        0xffbd3d,
        SOLID,
    );
    m.block(
        door + tilt * vec3(0., 0.53, 0.08),
        vec3(0.72, 0.08, 0.2),
        tilt,
        DRESSED[0],
        SOLID,
    );
    stone_block(
        m,
        vec3(0., 0.62, apothem(0.62) + 0.17),
        vec3(0.74, 0.1, 0.34),
        Quat::IDENTITY,
        rgb(DRESSED[2]),
    );
    life_ring(
        m,
        on_face(TAU / sides as f32 * 2., 1.35, 0.08),
        Quat::from_rotation_y(TAU / sides as f32 * 2.) * tilt,
    );
    // Small windows climb the tower, warm when the lamp is lit.
    let pane = if lit { (GLOW, SPARK) } else { (GLASS, SOLID) };
    for (yaw, y) in [(0., 2.42), (-TAU / sides as f32 * 2., 3.3), (0., 3.98)] {
        let p = on_face(yaw, y, 0.02);
        let rot = Quat::from_rotation_y(yaw) * tilt;
        m.block(p, vec3(0.3, 0.38, 0.05), rot, DARK, WOOD);
        m.block(
            p + rot * Vec3::Z * 0.02,
            vec3(0.2, 0.28, 0.04),
            rot,
            pane.0,
            pane.1,
        );
        m.block(
            p + rot * Vec3::Z * 0.04,
            vec3(0.03, 0.28, 0.02),
            rot,
            DARK,
            WOOD,
        );
        m.block(
            p + rot * vec3(0., -0.22, 0.06),
            vec3(0.38, 0.05, 0.12),
            rot,
            DRESSED[0],
            SOLID,
        );
    }
    // Corbels carry an iron gallery with a railing.
    let gallery = y1 + 0.02;
    for k in 0..sides {
        let a = (k as f32 + 0.5) * TAU / sides as f32;
        let d = vec3(a.sin(), 0., a.cos());
        strut(
            m,
            d * (r1 - 0.02) + Vec3::Y * (gallery - 0.32),
            d * 0.86 + Vec3::Y * (gallery - 0.04),
            0.08,
            DRESSED[1],
            SOLID,
        );
    }
    m.tube(
        Vec3::Y * (gallery - 0.06),
        Vec3::Y * (gallery + 0.06),
        [0.92; 2],
        IRON,
        SOLID,
        sides as u32,
    );
    let railing = 20;
    let at_rail = |k: usize, y: f32| {
        let a = k as f32 * TAU / railing as f32;
        vec3(a.sin() * 0.86, y, a.cos() * 0.86)
    };
    for k in 0..railing {
        m.tube(
            at_rail(k, gallery + 0.06),
            at_rail(k, gallery + 0.4),
            [0.014; 2],
            IRON,
            SOLID,
            4,
        );
        for y in [gallery + 0.22, gallery + 0.4] {
            strut(m, at_rail(k, y), at_rail(k + 1, y), 0.03, IRON, SOLID);
        }
    }
    // The lantern room: a red base, eight panes and iron mullions.
    let (g0, g1, gr) = (gallery + 0.06, gallery + 0.74, 0.44);
    m.tube(
        Vec3::Y * g0,
        Vec3::Y * (g0 + 0.14),
        [gr + 0.02; 2],
        SIGNAL,
        SOLID,
        8,
    );
    let octagon = |k: usize, y: f32| {
        let a = (k as f32 + 0.5) * TAU / 8.;
        vec3(a.sin() * gr, y, a.cos() * gr)
    };
    for k in 0..8 {
        let q = [
            octagon(k, g0 + 0.14),
            octagon(k + 1, g0 + 0.14),
            octagon(k + 1, g1),
            octagon(k, g1),
        ];
        let n = ((q[0] + q[1]) * vec3(1., 0., 1.)).normalize();
        m.face(
            q,
            n,
            rgb(pane.0) * if k % 2 == 0 { 1. } else { 0.94 },
            pane.1,
        );
        m.tube(
            octagon(k, g0 + 0.12),
            octagon(k, g1 + 0.02),
            [0.024; 2],
            IRON,
            SOLID,
            4,
        );
    }
    m.tube(
        Vec3::Y * g1,
        Vec3::Y * (g1 + 0.08),
        [gr + 0.05; 2],
        IRON,
        SOLID,
        8,
    );
    // A red dome, a vent ball and a weathervane.
    let dome = g1 + 0.08;
    let courses = 5;
    for k in 0..courses {
        let (t0, t1) = (k as f32 / courses as f32, (k + 1) as f32 / courses as f32);
        let ring = |t: f32| {
            (
                0.54 * (t * FRAC_PI_2).cos(),
                dome + 0.44 * (t * FRAC_PI_2).sin(),
            )
        };
        let ((ra, ya), (rb, yb)) = (ring(t0), ring(t1));
        m.tube(
            Vec3::Y * ya,
            Vec3::Y * (yb + 0.01),
            [ra, rb.max(0.03)],
            if k % 2 == 0 { SIGNAL } else { 0xc63f35 },
            SOLID,
            16,
        );
    }
    m.oval(Vec3::Y * (dome + 0.48), Vec3::splat(0.08), IRON, SOLID);
    m.tube(
        Vec3::Y * (dome + 0.5),
        Vec3::Y * (dome + 0.88),
        [0.016; 2],
        IRON,
        SOLID,
        4,
    );
    m.block(
        Vec3::Y * (dome + 0.76),
        vec3(0.34, 0.025, 0.025),
        Quat::IDENTITY,
        IRON,
        SOLID,
    );
    pyramid(
        m,
        vec3(0.19, dome + 0.76, 0.),
        Vec2::splat(0.04),
        0.06,
        0xe0b052,
        SOLID,
    );
    m.block(
        vec3(-0.16, dome + 0.76, 0.),
        vec3(0.06, 0.09, 0.012),
        Quat::IDENTITY,
        0xe0b052,
        SOLID,
    );
    m.oval(Vec3::Y * (dome + 0.9), Vec3::splat(0.03), 0xe0b052, SOLID);
    // Flowers by the door, moss on the rocks and grass round the footing.
    for x in [-0.42, 0.44] {
        for k in 0..3 {
            let base = vec3(x + (k as f32 - 1.) * 0.06, 0.6, 0.86);
            let tip = base + vec3(r.range(-0.03, 0.03), r.range(0.14, 0.22), 0.02);
            m.tube(base, tip, [0.012, 0.009], 0x4f8a3a, SOLID, 4);
            bloom(m, tip, posy(&mut r), 0.065);
        }
    }
    for _ in 0..4 {
        let a = r.range(0., TAU);
        let mut q = at(Vec2::from_angle(a) * 0.97, 0.6);
        q.y += 0.01;
        m.oval(q, vec3(0.08, 0.03, 0.06), r.pick(MOSS), LEAF);
    }
    for _ in 0..12 {
        let a = r.range(0., TAU);
        let p = Vec2::from_angle(a) * r.range(1.15, 1.3);
        land::tuft(m, &mut r, p, |_| 0.);
    }
}
