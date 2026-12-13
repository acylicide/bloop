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
            HERO,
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
        Effect::Rain => (13., 0x8ddcef, vec2(0.012, 0.125), 90),
    };
    for i in 0..count {
        let phase = (i as f32 + rng.unit()) / count as f32;
        let center = at(rng.disc(1.), phase * 2.2);
        let x = Vec3::X * size.x;
        let y = vec3(0., 0.8, -0.6) * size.y;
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
        Kind::Bridge => {
            forest::bridge(m, r, extra);
            m.translate(vec3(-6.2, 0., -land::BRIDGE_Z));
        }
        Kind::Sign => forest::sign(m),
        Kind::Rock => {
            for i in 0..=extra {
                land::boulder(m, Vec2::X * (i as f32 - extra as f32 * 0.5) * 1.45, 1., r)
            }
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
        Kind::Imported(_) => unreachable!("imported meshes come from the level"),
    }
    std::mem::take(m).finish()
}
