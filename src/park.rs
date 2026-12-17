//! A swing set and a picnic cloth for village greens. Distances are unscaled
//! local units: X runs along the swing's beam, +Z faces the default camera.
use crate::{
    camp::{CEDAR, DARK, HONEY},
    geometry::*,
    village::{DRESSED, IRON, ROPE, bloom, cube, stone_block, tufts},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

// The swing beam, the seats and how far the A-frame legs spread.
const BEAM: f32 = 2.24;
const SEAT: f32 = 0.52;
const SPREAD: f32 = 0.8;
// Grass worn thin where feet scuff under a seat.
const TRODDEN: u32 = 0xc2a46c;
// End frames lean out along the beam, so the set reads as an A from the front.
const LEAN: f32 = 0.32;

/// A flat, ragged patch lying just above the ground.
fn patch(m: &mut Batch, r: &mut Rng, center: Vec3, radii: Vec2, col: u32) {
    let n = 18;
    let edge: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = i as f32 * TAU / n as f32;
            let d = Vec2::from_angle(a) * radii * r.range(0.86, 1.06);
            center + at(d, 0.)
        })
        .collect();
    for i in 0..n {
        m.tri(
            [center, edge[(i + 1) % n], edge[i]],
            Vec3::Y,
            rgb(col),
            SOLID,
            [0.; 3],
        );
    }
}

// Swing sets repeat an A-frame at every post and hang one seat in each bay.
pub fn swing(m: &mut Batch, posts: &[f32]) {
    let mut r = Rng(0x5e1d);
    let (start, end) = (posts[0], *posts.last().unwrap());
    // How far a leg is from the apex at height y, as a share of its foot's offset.
    let leg = |y: f32| 1. - (y + 0.12) / (BEAM + 0.14);
    let last = posts.len() - 1;
    let lean = |i: usize| match i {
        0 => -LEAN,
        i if i == last => LEAN,
        _ => 0.,
    };
    for (i, &x) in posts.iter().enumerate() {
        let out = lean(i);
        for s in [-1., 1.] {
            m.tube(
                vec3(x + out, -0.12, s * SPREAD),
                vec3(x, BEAM + 0.02, s * 0.06),
                [0.07, 0.058],
                DARK,
                WOOD,
                7,
            );
            stone_block(
                m,
                vec3(x + out, -0.01, s * (SPREAD + 0.01)),
                vec3(0.26, 0.08, 0.24),
                Quat::from_rotation_y(r.range(-0.3, 0.3)),
                rgb(r.pick(DRESSED)) * 0.92,
            );
        }
        // A spreader bar halfway up, and the bolt through the apex.
        let (bar, z) = (x + out * leg(0.95), SPREAD * leg(0.95) + 0.09);
        cube(
            m,
            vec3(bar - 0.04, 0.9, -z),
            vec3(bar + 0.04, 1.0, z),
            0x8a4a30,
            WOOD,
        );
        m.tube(
            vec3(x - 0.09, BEAM, 0.),
            vec3(x + 0.09, BEAM, 0.),
            [0.03; 2],
            IRON,
            SOLID,
            6,
        );
    }
    // A round beam with its growth rings showing at both ends.
    let (a, b) = (vec3(start - 0.24, BEAM, 0.), vec3(end + 0.24, BEAM, 0.));
    m.tube(a, b, [0.085; 2], 0xb9814d, WOOD, 10);
    for (p, dir) in [(a, -Vec3::X), (b, Vec3::X)] {
        for (i, col) in [HONEY, 0xa15a35, 0xe49d55].into_iter().enumerate() {
            let q = p + dir * (i as f32 * 0.004);
            m.tube(
                q,
                q + dir * 0.004,
                [0.074 - i as f32 * 0.022; 2],
                col,
                SOLID,
                10,
            );
        }
    }
    for (j, pair) in posts.windows(2).enumerate() {
        let c = (pair[0] + pair[1]) * 0.5;
        // Seats rest a little forward or back, as if someone just hopped off.
        let pivot = vec3(c, BEAM - 0.06, 0.);
        let tilt = Quat::from_rotation_x(if j % 2 == 0 { -0.16 } else { 0.11 });
        let place = |p: Vec3| pivot + tilt * (p - pivot);
        for s in [-1., 1.] {
            let x = c + s * 0.36;
            m.tube(
                vec3(x - 0.025, BEAM, 0.),
                vec3(x + 0.025, BEAM, 0.),
                [0.1; 2],
                IRON,
                SOLID,
                8,
            );
            let top = place(vec3(x, BEAM - 0.09, 0.));
            let low = place(vec3(x, SEAT + 0.03, 0.));
            m.tube(top, low, [0.022; 2], ROPE, SOLID, 5);
            for k in 0..2 {
                m.oval(
                    place(vec3(x, SEAT + 0.07 + k as f32 * 0.05, 0.)),
                    vec3(0.042, 0.032, 0.04),
                    0xce8d44,
                    SOLID,
                );
            }
            m.oval(
                place(vec3(x, SEAT - 0.07, 0.)),
                Vec3::splat(0.038),
                0xce8d44,
                SOLID,
            );
        }
        m.block(
            place(vec3(c, SEAT, 0.)),
            vec3(0.92, 0.06, 0.32),
            tilt,
            r.pick(CEDAR),
            WOOD,
        );
        for z in [-0.1, 0.1] {
            m.block(
                place(vec3(c, SEAT - 0.045, z)),
                vec3(0.84, 0.035, 0.06),
                tilt,
                DARK,
                WOOD,
            );
        }
        // Feet wear the grass thin where the seat swings.
        patch(m, &mut r, vec3(c, 0.012, 0.05), vec2(0.26, 0.46), TRODDEN);
    }
    for (i, &x) in posts.iter().enumerate() {
        let x = x + lean(i);
        for s in [-1., 1.] {
            tufts(m, &mut r, x - 0.2, x + 0.2, s * (SPREAD + 0.12), 3);
        }
    }
}

// Picnic cloth. The checks drape over the ground one by one.

const GINGHAM: [u32; 3] = [0xd9473a, 0xf09a86, 0xfff3e0];
const WICKER: [u32; 3] = [0xc8914f, 0xa8743a, 0xd9a866];

pub const CLOTH: Vec2 = vec2(1., 0.8);
const CHECK: f32 = 0.2;
// The front right corner is folded back along x + z = FOLD.
const FOLD: f32 = 1.4;

fn ruck(x: f32, z: f32) -> f32 {
    0.016 + 0.011 * ((x * 5.3 + z * 2.1).sin() * (z * 4.1 - x * 1.3).cos())
}

fn ruck_normal(x: f32, z: f32) -> Vec3 {
    let e = 0.01;
    let dx = (ruck(x + e, z) - ruck(x - e, z)) / (2. * e);
    let dz = (ruck(x, z + e) - ruck(x, z - e)) / (2. * e);
    vec3(-dx, 1., -dz).normalize()
}

pub fn picnic(m: &mut Batch, dressed: bool) {
    let mut r = Rng(0x91c41c);
    let p = |x: f32, z: f32| vec3(x, ruck(x, z), z);
    let (cols, rows) = (
        (2. * CLOTH.x / CHECK).round() as usize,
        (2. * CLOTH.y / CHECK).round() as usize,
    );
    for i in 0..cols {
        for j in 0..rows {
            let (x0, z0) = (-CLOTH.x + i as f32 * CHECK, -CLOTH.y + j as f32 * CHECK);
            let (x1, z1) = (x0 + CHECK, z0 + CHECK);
            if x0 + z0 > FOLD - 0.01 {
                continue;
            }
            // Gingham: dark where the stripes cross, light between them.
            let col = rgb(GINGHAM[(i % 2 + j % 2) % 3]);
            let n = ruck_normal((x0 + x1) * 0.5, (z0 + z1) * 0.5);
            if x1 + z1 > FOLD + 0.01 {
                m.tri([p(x0, z0), p(x0, z1), p(x1, z0)], n, col, CANVAS, [0.; 3]);
            } else {
                m.face([p(x0, z0), p(x1, z0), p(x1, z1), p(x0, z1)], n, col, CANVAS);
            }
        }
    }
    // The folded corner shows the paler underside, with a soft crease.
    let (a, b) = (vec2(FOLD - CLOTH.y, CLOTH.y), vec2(CLOTH.x, FOLD - CLOTH.x));
    let corner = vec2(FOLD - CLOTH.y, FOLD - CLOTH.x);
    let lift = |v: Vec2, h: f32| vec3(v.x, ruck(v.x, v.y) + h, v.y);
    m.tri(
        [lift(a, 0.014), lift(b, 0.014), lift(corner, 0.01)],
        Vec3::Y,
        rgb(0xf6d3c6),
        CANVAS,
        [0.; 3],
    );
    let crease = (b - a).normalize().perp() * 0.025;
    m.face(
        [
            lift(a, 0.02),
            lift(b, 0.02),
            lift(b - crease, 0.016),
            lift(a - crease, 0.016),
        ],
        Vec3::Y,
        rgb(0xe9a898),
        CANVAS,
    );
    if !dressed {
        return;
    }
    basket(m, &mut r, vec3(-0.5, ruck(-0.5, -0.3), -0.3), 0.18);
    pie(m, vec3(0.46, ruck(0.46, -0.36), -0.36));
    // Two plates: a sandwich, and strawberries with biscuits.
    let first = vec3(0.1, ruck(0.1, 0.34), 0.34);
    plate(m, first);
    let rot = Quat::from_rotation_y(0.5);
    for (k, (col, h)) in [
        (0xe8c07a, 0.026),
        (0x8fcc5a, 0.012),
        (0xffd84a, 0.014),
        (0xf2d39a, 0.026),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.03 + [0., 0.026, 0.038, 0.052][k] + h * 0.5;
        let size = if k == 1 { 0.19 } else { 0.17 };
        m.block(first + Vec3::Y * y, vec3(size, h, size), rot, col, SOLID);
    }
    let second = vec3(-0.38, ruck(-0.38, 0.42), 0.42);
    plate(m, second);
    for k in 0..5 {
        let d = Vec2::from_angle(k as f32 * TAU / 5. + 0.3) * 0.055;
        let q = second + at(d, 0.06);
        m.oval(q, vec3(0.032, 0.036, 0.032), 0xe8433a, SOLID);
        m.oval(
            q + Vec3::Y * 0.03,
            vec3(0.022, 0.008, 0.022),
            0x6fb04a,
            LEAF,
        );
    }
    for (k, dx) in [-0.07, 0.08].into_iter().enumerate() {
        let q = second + vec3(dx, 0.035 + k as f32 * 0.012, 0.08);
        m.tube(q, q + Vec3::Y * 0.014, [0.042; 2], 0xd99a4e, SOLID, 10);
    }
    // Lemonade and two cups.
    let bottle = vec3(-0.02, ruck(-0.02, -0.06), -0.06);
    m.tube(
        bottle,
        bottle + Vec3::Y * 0.2,
        [0.052, 0.05],
        0xb8e07a,
        SOLID,
        10,
    );
    m.tube(
        bottle + Vec3::Y * 0.07,
        bottle + Vec3::Y * 0.13,
        [0.054; 2],
        0xfff6e0,
        SOLID,
        10,
    );
    m.tube(
        bottle + Vec3::Y * 0.2,
        bottle + Vec3::Y * 0.28,
        [0.05, 0.022],
        0xb8e07a,
        SOLID,
        10,
    );
    m.tube(
        bottle + Vec3::Y * 0.28,
        bottle + Vec3::Y * 0.315,
        [0.024; 2],
        0xc49a55,
        SOLID,
        6,
    );
    for (x, z) in [(0.19, -0.02), (-0.18, 0.12)] {
        let q = vec3(x, ruck(x, z), z);
        m.tube(q, q + Vec3::Y * 0.1, [0.034, 0.042], 0xfff6e0, SOLID, 10);
        m.tube(
            q + Vec3::Y * 0.06,
            q + Vec3::Y * 0.08,
            [0.042; 2],
            0xd9473a,
            SOLID,
            10,
        );
        m.tube(
            q + Vec3::Y * 0.095,
            q + Vec3::Y * 0.1,
            [0.036; 2],
            0xf5d24a,
            SOLID,
            10,
        );
    }
    // Apples rolled out of the basket.
    for (x, z, col) in [
        (-0.14, -0.44, 0xe8433a),
        (-0.06, -0.31, 0x9bd34a),
        (-0.84, 0.02, 0xe8433a),
    ] {
        let q = vec3(x, ruck(x, z) + 0.05, z);
        m.oval(q, vec3(0.055, 0.05, 0.055), col, SOLID);
        m.tube(
            q + Vec3::Y * 0.04,
            q + vec3(0.01, 0.075, 0.),
            [0.007; 2],
            0x6b4a2b,
            SOLID,
            4,
        );
    }
    // A jar of wildflowers.
    let jar = vec3(0.36, ruck(0.36, 0.02), 0.02);
    m.tube(
        jar,
        jar + Vec3::Y * 0.12,
        [0.045, 0.05],
        0x9ad3e0,
        SOLID,
        10,
    );
    m.tube(
        jar + Vec3::Y * 0.1,
        jar + Vec3::Y * 0.12,
        [0.054; 2],
        0x7ab8c8,
        SOLID,
        10,
    );
    for (k, col) in [0xfffce0, 0xffd839, 0xb1a1ff].into_iter().enumerate() {
        let a = k as f32 * 2.1;
        let tip = jar + vec3(a.cos() * 0.06, 0.24 + k as f32 * 0.03, a.sin() * 0.04);
        m.tube(jar + Vec3::Y * 0.1, tip, [0.008, 0.006], 0x4f8a3a, SOLID, 4);
        bloom(m, tip, col, 0.06);
    }
}

fn plate(m: &mut Batch, at: Vec3) {
    m.tube(at, at + Vec3::Y * 0.014, [0.15; 2], 0x4f8f9a, SOLID, 14);
    m.tube(
        at + Vec3::Y * 0.014,
        at + Vec3::Y * 0.03,
        [0.14, 0.13],
        0xfffaf0,
        SOLID,
        14,
    );
}

fn pie(m: &mut Batch, at: Vec3) {
    m.tube(at, at + Vec3::Y * 0.05, [0.19, 0.23], 0xe6dccb, SOLID, 14);
    m.tube(
        at + Vec3::Y * 0.05,
        at + Vec3::Y * 0.075,
        [0.215, 0.2],
        0xe8a24e,
        SOLID,
        14,
    );
    for k in 0..4 {
        let d = (k as f32 - 1.5) * 0.085;
        for (u, v) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let half = (0.2f32.powi(2) - d * d).sqrt() - 0.01;
            m.block(
                at + Vec3::Y * 0.08 + v * d,
                u * half * 2. + Vec3::Y * 0.014 + v * 0.03,
                Quat::IDENTITY,
                0xd9893c,
                SOLID,
            );
        }
    }
    // Crimped crust around the rim.
    for k in 0..16 {
        let a = k as f32 * TAU / 16.;
        m.oval(
            at + vec3(a.cos() * 0.205, 0.075, a.sin() * 0.205),
            vec3(0.03, 0.022, 0.03),
            0xf0b660,
            SOLID,
        );
    }
}

/// A lidded wicker basket. One flap stands open over a checked napkin and a loaf.
fn basket(m: &mut Batch, r: &mut Rng, base: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let place = |p: Vec3| base + turn * p;
    let (hx, hz, h) = (0.26, 0.18, 0.26);
    m.block(
        place(Vec3::Y * 0.02),
        vec3(hx * 2., 0.04, hz * 2.),
        turn,
        WICKER[1],
        SOLID,
    );
    // Woven courses, the over-and-under shifting on every row.
    let rows = 6;
    let step = (h - 0.04) / rows as f32;
    for k in 0..rows {
        let y = 0.04 + step * (k as f32 + 0.5);
        for (n, t, half, along) in [
            (Vec3::Z, Vec3::X, hz, hx),
            (-Vec3::Z, Vec3::X, hz, hx),
            (Vec3::X, Vec3::Z, hx, hz),
            (-Vec3::X, Vec3::Z, hx, hz),
        ] {
            let count = (along * 2. / 0.09).round() as usize;
            let w = along * 2. / count as f32;
            for i in 0..count {
                let u = -along + w * (i as f32 + 0.5);
                let col = WICKER[(i + k) % 2];
                m.block(
                    place(n * half + t * u + Vec3::Y * y),
                    t * (w + 0.002) + Vec3::Y * (step - 0.008) + n.abs() * 0.03,
                    turn,
                    col,
                    SOLID,
                );
            }
        }
    }
    m.block(
        place(Vec3::Y * (h + 0.005)),
        vec3(hx * 2. + 0.05, 0.035, hz * 2. + 0.05),
        turn,
        WICKER[2],
        SOLID,
    );
    // The back flap lies shut, the front one is thrown open.
    m.block(
        place(vec3(0., h + 0.035, -hz * 0.5)),
        vec3(hx * 2. + 0.02, 0.025, hz),
        turn,
        WICKER[0],
        SOLID,
    );
    let open = turn * Quat::from_rotation_x(-1.9);
    m.block(
        place(vec3(0., h + 0.03, 0.)) + open * vec3(0., 0.012, hz * 0.5),
        vec3(hx * 2. + 0.02, 0.025, hz),
        open,
        WICKER[2],
        SOLID,
    );
    for (i, x) in [-0.16, -0.08, 0., 0.08, 0.16].into_iter().enumerate() {
        m.block(
            place(vec3(x, h + 0.02, hz * 0.5)),
            vec3(0.08, 0.03, hz * 0.9),
            turn * Quat::from_rotation_z(r.range(-0.15, 0.15)),
            GINGHAM[i % 2 * 2],
            CANVAS,
        );
    }
    m.tube(
        place(vec3(-0.12, h + 0.05, hz * 0.45)),
        place(vec3(0.16, h + 0.12, hz * 0.6)),
        [0.045, 0.04],
        0xe0a860,
        SOLID,
        8,
    );
    // An arched handle over the shut flap.
    let arc = |t: f32| {
        place(vec3(
            -0.2 + 0.4 * t,
            h + 0.04 + 0.22 * (PI * t).sin(),
            -0.02,
        ))
    };
    for k in 0..8 {
        let (t0, t1) = (k as f32 / 8., (k + 1) as f32 / 8.);
        m.tube(arc(t0), arc(t1), [0.02; 2], WICKER[1], SOLID, 5);
    }
}
