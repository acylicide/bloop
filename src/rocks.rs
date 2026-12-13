//! Fit each stone in a row independently, in object-local coordinates.
use crate::{
    geometry::*,
    land,
    level::{Kind, Object, Terrain},
    terrain::{Field, Surface},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const STONE: u32 = 0x969da0;

pub fn bounds(kind: Kind) -> Vec3 {
    match kind {
        Kind::Rock => vec3(1., 0.97, 0.85),
        Kind::RiverRock => vec3(1.05, 0.48, 0.78),
        Kind::Sandstone => vec3(1.14, 1.08, 0.87),
        Kind::Basalt => vec3(0.94, 1.92, 0.76),
        Kind::Crag => vec3(1.34, 2.56, 1.02),
        Kind::Cobbles => vec3(0.63, 0.37, 0.48),
        _ => unreachable!(),
    }
}

pub fn spacing(kind: Kind) -> f32 {
    match kind {
        Kind::Cobbles => 0.92,
        Kind::Crag => 2.,
        _ => 1.45,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Placement {
    kind: Kind,
    origin: Vec2,
    yaw: f32,
    scale: f32,
    height: f32,
    extra: u8,
}

impl From<&Object> for Placement {
    fn from(o: &Object) -> Self {
        Self {
            kind: o.kind,
            origin: o.pos(),
            yaw: o.yaw,
            scale: o.scale,
            height: o.settings.height,
            extra: o.extensions,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Site {
    offset: f32,
    slope: Vec2,
    bottom: f32,
    surface: Surface,
}

fn centers(kind: Kind, extra: u8) -> impl Iterator<Item = Vec2> {
    (0..=extra).map(move |i| Vec2::X * (i as f32 - extra as f32 * 0.5) * spacing(kind))
}

impl Placement {
    // A flat, dry site can use the shared library mesh.
    pub fn fitted(self, field: Option<&Field>, terrain: Terrain) -> Option<Mesh> {
        if field.is_none() && terrain != Terrain::Creek {
            return None;
        }
        let rotation = Vec2::from_angle(-self.yaw.to_radians());
        let world = |p| self.origin + rotation.rotate(p) * self.scale;
        let ground = |p| field.map_or(0., |f| f.height(p));
        let base = ground(self.origin);
        let vertical = self.height * self.scale;
        let sample = |p| {
            let at = world(p);
            let surface = field.map_or_else(
                || {
                    if land::bank_distance(at) < 0. {
                        Surface::Water
                    } else {
                        Surface::Ground
                    }
                },
                |f| f.surface(at),
            );
            let y = if surface == Surface::Water {
                field.map_or(land::CREEK_Y, |f| f.waterline(at))
            } else {
                ground(at)
            };
            ((y - base) / vertical, surface)
        };
        let mut sites = [Site::default(); 13];
        let footprint = bounds(self.kind).xz();
        for (site, center) in sites.iter_mut().zip(centers(self.kind, self.extra)) {
            let (offset, surface) = sample(center);
            let mut bottom = 0_f32;
            let mut slope = Vec2::ZERO;
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 * TAU / 8.);
                let delta = sample(center + d * footprint).0 - offset;
                bottom = bottom.min(delta);
                slope += d * delta / (4. * footprint);
            }
            // Keep the cap rigid even at a cliff. Extend the foot into the
            // lowest downhill sample so the underside cannot hang in space.
            let slope =
                slope.clamp_length_max(if matches!(self.kind, Kind::RiverRock | Kind::Cobbles) {
                    0.24
                } else {
                    0.46
                });
            *site = Site {
                offset,
                slope,
                bottom,
                surface: if surface == Surface::Grass {
                    Surface::Ground
                } else {
                    surface
                },
            };
        }
        sites
            .iter()
            .any(|s| *s != Site::default())
            .then(|| build(self.kind, self.extra, sites))
    }
}

pub fn mesh(kind: Kind, extra: u8) -> Mesh {
    build(kind, extra, [Site::default(); 13])
}

fn build(kind: Kind, extra: u8, sites: [Site; 13]) -> Mesh {
    let mut m = Batch::default();

    let radii = bounds(kind).xz();
    for (center, site) in centers(kind, extra).zip(sites) {
        let c = at(center, site.offset);
        // All six silhouettes use the same material. Each ring specifies
        // height and width relative to the stone's footprint.
        match kind {
            Kind::Rock => stone(
                &mut m,
                site,
                c,
                radii,
                7,
                0.,
                &[(-0.09, 1.), (0.76, 0.64), (0.92, 0.42)],
            ),
            Kind::RiverRock => stone(
                &mut m,
                site,
                c,
                radii,
                12,
                0.,
                &[(-0.13, 0.87), (0.13, 1.), (0.32, 0.83), (0.43, 0.5)],
            ),
            Kind::Sandstone => stone(
                &mut m,
                site,
                c,
                radii,
                8,
                0.,
                &[
                    (-0.12, 1.),
                    (0.29, 0.97),
                    (0.37, 0.84),
                    (0.47, 0.94),
                    (0.76, 0.87),
                    (0.86, 0.8),
                    (1., 0.72),
                ],
            ),
            Kind::Crag => stone(
                &mut m,
                site,
                c,
                radii,
                5,
                0.25,
                &[(-0.15, 1.), (0.68, 0.84), (1.72, 0.43), (2.5, 0.08)],
            ),
            Kind::Basalt => {
                for (x, z, r, h) in [
                    (-0.45, 0.05, 0.46, 1.12),
                    (0.08, -0.23, 0.53, 1.85),
                    (0.54, 0.2, 0.4, 0.91),
                    (-0.01, 0.38, 0.37, 0.65),
                ] {
                    let p = vec2(x, z);
                    stone(
                        &mut m,
                        site,
                        c + at(p, site.slope.dot(p)),
                        Vec2::splat(r),
                        6,
                        0.,
                        &[(-0.16, 1.), (h - 0.09, 0.93), (h, 0.8)],
                    );
                }
            }
            Kind::Cobbles => {
                for (x, z, r, h) in [
                    (-0.19, -0.09, 0.42, 0.32),
                    (0.32, 0.04, 0.31, 0.19),
                    (-0.02, 0.3, 0.22, 0.11),
                ] {
                    let p = vec2(x, z);
                    stone(
                        &mut m,
                        site,
                        c + at(p, site.slope.dot(p)),
                        vec2(r, r * 0.8),
                        9,
                        0.,
                        &[(-0.08, 0.88), (h * 0.35, 1.), (h * 0.79, 0.78), (h, 0.41)],
                    );
                }
            }
            _ => unreachable!(),
        }
    }
    m.finish()
}

fn stone(
    m: &mut Batch,
    site: Site,
    c: Vec3,
    radii: Vec2,
    sides: u32,
    lean: f32,
    layers: &[(f32, f32)],
) {
    let center = |y: f32| Vec2::X * lean * y.max(0.);
    let ring = |i: u32, (y, width): (f32, f32)| {
        let angle = TAU * (i % sides) as f32 / sides as f32;
        let v = center(y)
            + Vec2::from_angle(angle) * radii * width * (0.96 + 0.04 * (angle * 3. + 1.).cos());
        let dy = site.slope.dot(v);
        c + at(v, y + if y < 0. { site.bottom.min(dy) } else { dy })
    };
    let color = match site.surface {
        Surface::Water => rgb(STONE) * 0.72,
        Surface::Sand => rgb(STONE).lerp(rgb(0xe4aa67), 0.21),
        _ => rgb(STONE),
    };
    let cap = if site.surface == Surface::Snow {
        rgb(0xeff8ff)
    } else {
        color
    };
    for i in 0..sides {
        for pair in layers.windows(2) {
            let a = ring(i, pair[0]);
            let b = ring(i, pair[1]);
            let d = ring(i + 1, pair[0]);
            let normal = (b - a).cross(d - a).normalize();
            m.face([a, b, ring(i + 1, pair[1]), d], normal, color, SOLID);
        }
        let foot = c + Vec3::Y * (layers[0].0 + site.bottom);
        m.tri(
            [foot, ring(i, layers[0]), ring(i + 1, layers[0])],
            -Vec3::Y,
            color,
            SOLID,
            [0.; 3],
        );
        let top = *layers.last().unwrap();
        let a = ring(i, top);
        let b = ring(i + 1, top);
        let offset = center(top.0);
        let peak = c + at(offset, top.0 + 0.045 + site.slope.dot(offset));
        m.tri(
            [peak, b, a],
            (b - peak).cross(a - peak).normalize(),
            cap,
            SOLID,
            [0.; 3],
        );
    }
}
