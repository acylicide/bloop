//! Batched meshes. Colors are artist-facing sRGB and get converted in meadow.wgsl.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

pub const SOLID: f32 = 0.;
pub const GROUND: f32 = 1.;
pub const GRASS: f32 = 2.;
pub const LEAF: f32 = 3.;
pub const BARK: f32 = 4.;
pub const WATER: f32 = 5.;
pub const HERO: f32 = 6.;
pub const SPARK: f32 = 7.;
pub const PETAL: f32 = 8.;
pub const RIBBON: f32 = 9.;
pub const WOOD: f32 = 10.;
pub const BOOT: f32 = 14.;
pub const SNOW: f32 = 15.;
pub const CASCADE: f32 = 16.;
pub const FOAM: f32 = 17.;
pub const SPRAY: f32 = 18.;
pub const FLAME: f32 = 19.;
pub const EMBER: f32 = 20.;
pub const CANVAS: f32 = 21.;
pub const DIRT: f32 = 22.;
pub const ICE: f32 = 23.;
pub const GIZMO: f32 = 24.;

pub struct Rng(pub u32);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn pick(&mut self, colors: &[u32]) -> u32 {
        colors[(self.unit() * colors.len() as f32) as usize]
    }
    pub fn disc(&mut self, r: f32) -> Vec2 {
        Vec2::from_angle(TAU * self.unit()) * r * self.unit().sqrt()
    }
}

pub fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
pub fn at(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}

#[derive(Default)]
pub struct Batch {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    c: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Batch {
    pub fn colored_triangle(&mut self, p: [Vec3; 3], n: Vec3, colors: [Vec3; 3]) {
        for i in 0..3 {
            let idx = self.vertex(p[i], n, colors[i], SOLID, 0.);
            self.indices.push(idx);
        }
    }

    pub fn scale(&mut self, scale: f32) {
        for p in &mut self.p {
            *p = (Vec3::from(*p) * scale).to_array();
        }
    }
    pub fn translate(&mut self, offset: Vec3) {
        for p in &mut self.p {
            *p = (Vec3::from(*p) + offset).to_array();
        }
    }

    pub fn adjust_vertices(
        &mut self,
        mut adjust: impl FnMut(&mut [f32; 3], &mut [f32; 4], &mut [f32; 2]),
    ) {
        for ((p, c), uv) in self.p.iter_mut().zip(&mut self.c).zip(&mut self.uv) {
            adjust(p, c, uv);
        }
    }

    /// Move another batch's triangles into this one.
    pub fn append(&mut self, other: Batch) {
        let offset = self.p.len() as u32;
        self.p.extend(other.p);
        self.n.extend(other.n);
        self.uv.extend(other.uv);
        self.c.extend(other.c);
        self.indices
            .extend(other.indices.into_iter().map(|i| i + offset));
    }

    /// The index the next vertex will receive.
    pub fn next_index(&self) -> u32 {
        self.p.len() as u32
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.indices))
    }
    // UV.x selects a shading model, UV.y holds an optional per-vertex parameter.
    pub fn vertex(&mut self, p: Vec3, n: Vec3, c: Vec3, kind: f32, weight: f32) -> u32 {
        let i = self.p.len() as u32;
        self.p.push(p.to_array());
        self.n.push(n.to_array());
        self.c.push(c.extend(1.).to_array());
        self.uv.push([kind, weight]);
        i
    }
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend_from_slice(&[a, b, c, a, c, d]);
    }
    pub fn tri(&mut self, v: [Vec3; 3], n: Vec3, c: Vec3, kind: f32, w: [f32; 3]) {
        for i in 0..3 {
            let id = self.vertex(v[i], n, c, kind, w[i]);
            self.indices.push(id);
        }
    }
    pub fn face(&mut self, v: [Vec3; 4], n: Vec3, c: Vec3, kind: f32) {
        let ids = v.map(|p| self.vertex(p, n, c, kind, 0.));
        self.quad(ids[0], ids[1], ids[2], ids[3]);
    }
    pub fn block(&mut self, center: Vec3, size: Vec3, rot: Quat, col: u32, kind: f32) {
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
                self.face(
                    [p - a - b, p + a - b, p + a + b, p - a + b],
                    rot * n * s,
                    rgb(col),
                    kind,
                );
            }
        }
    }
    pub fn tube(&mut self, a: Vec3, b: Vec3, [r0, r1]: [f32; 2], col: u32, kind: f32, sides: u32) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let ring = |i: u32| {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            c * u + s * v
        };
        let col = rgb(col);
        for i in 0..sides {
            let x = ring(i);
            let y = ring(i + 1);
            let n = ((x + y) * 0.5 + axis * ((r0 - r1) / a.distance(b))).normalize();
            self.face(
                [a + x * r0, a + y * r0, b + y * r1, b + x * r1],
                n,
                col,
                kind,
            );
            self.tri([b, b + x * r1, b + y * r1], axis, col, kind, [0.; 3]);
            self.tri([a, a + y * r0, a + x * r0], -axis, col, kind, [0.; 3]);
        }
    }
    pub fn oval(&mut self, p: Vec3, r: Vec3, col: u32, kind: f32) {
        self.ellipsoid(p, r, rgb(col), kind, 8, 5);
    }
    pub fn ellipsoid(&mut self, p: Vec3, r: Vec3, c: Vec3, kind: f32, sectors: u32, rings: u32) {
        let first = self.p.len() as u32;
        for j in 0..=rings {
            let (y, xz) = (PI * (j as f32 / rings as f32 - 0.5)).sin_cos();
            for i in 0..sectors {
                let (s, t) = (TAU * i as f32 / sectors as f32).sin_cos();
                let d = vec3(xz * t, y, xz * s);
                let k = self.vertex(p + r * d, (d / r).normalize(), c, kind, 0.);
                if j > 0 {
                    let next = first + j * sectors + (i + 1) % sectors;
                    self.quad(k - sectors, k, next, next - sectors);
                }
            }
        }
    }
}
