//! Derive a continuous landscape from the saved brush cells. The paint grid
//! stays authoritative for editing, collision, and scripts.
use super::{CELL, Field, H, Surface, W, point};
use crate::{geometry::*, land};
use bevy::prelude::*;

const STRIDE: usize = W + 1;
const WATER_Y: f32 = -0.215;

#[derive(Clone, Copy)]
struct Corner {
    p: Vec2,
    normal: Vec3,
    path: f32,
    depth: f32,
    narrow: bool,
}

impl Field {
    fn tile(&self, x: i32, z: i32) -> Surface {
        self.tiles[z.clamp(0, H as i32 - 1) as usize * W + x.clamp(0, W as i32 - 1) as usize]
    }

    fn landscape(&self) -> Vec<Corner> {
        let mut vertices = Vec::with_capacity(STRIDE * (H + 1));
        let mut shore = Vec::new();
        for z in 0..=H {
            for x in 0..=W {
                let (u, v) = (x as i32, z as i32);
                // Clockwise incident tiles. Each transition is one bank edge.
                let cells = [
                    self.tile(u - 1, v - 1),
                    self.tile(u, v - 1),
                    self.tile(u, v),
                    self.tile(u - 1, v),
                ];
                let wet = cells.map(|s| s == Surface::Water);
                let mut adjacent = [0; 4];
                let mut count = 0;
                let i = vertices.len();
                if x > 0 && z > 0 && x < W && z < H {
                    for (j, other) in [i - STRIDE, i + 1, i + STRIDE, i - 1]
                        .into_iter()
                        .enumerate()
                    {
                        if wet[j] != wet[(j + 1) % 4] {
                            adjacent[count] = other;
                            count += 1;
                        }
                    }
                    if count == 2 {
                        shore.push((i, adjacent[0], adjacent[1]));
                    }
                }
                // Signed trail weights go through the same noisy edge shader
                // as Sunmeadow's footpath. Water doesn't erode a sandy beach.
                let dry = wet.iter().filter(|w| !**w).count().max(1);
                let sand = cells.iter().filter(|&&s| s == Surface::Sand).count();
                let path = if sand == 0 {
                    1.
                } else if sand == dry {
                    -1.
                } else {
                    (0.5 - sand as f32 / dry as f32) * 0.84
                };
                let p = point(x, z);
                let normal = vec3(
                    self.height(p - Vec2::X * CELL) - self.height(p + Vec2::X * CELL),
                    2. * CELL,
                    self.height(p - Vec2::Y * CELL) - self.height(p + Vec2::Y * CELL),
                )
                .normalize();
                vertices.push(Corner {
                    p,
                    normal,
                    path,
                    narrow: wet.iter().any(|w| *w) && !wet.iter().all(|w| *w),
                    depth: if wet.iter().all(|w| *w) { 1.5 } else { 0. },
                });
            }
        }

        smooth_shores(&mut vertices, &shore);
        measure_distances(&mut vertices);
        vertices
    }

    pub fn mesh(&self, bridges: &[Bridge]) -> (Mesh, Option<Mesh>) {
        let mut ground = Batch::default();
        let mut decor = Batch::default();
        let vertices = self.landscape();
        // Continue the outer paint past the play boundary. A river reaching
        // the edge of the canvas should flow out of view.
        for z in -1..=H as i32 {
            for x in -1..=W as i32 {
                let tile = self.tile(x, z);
                let water = tile == Surface::Water;
                let get = |u: i32, v: i32| {
                    let a = u.clamp(0, W as i32);
                    let b = v.clamp(0, H as i32);
                    let i = b as usize * STRIDE + a as usize;
                    let mut corner = vertices[i];
                    corner.p += vec2((u - a) as f32, (v - b) as f32) * 14.;
                    let level = if corner.narrow { -0.035 } else { WATER_Y };
                    let pos = at(corner.p, if water { level } else { self.heights[i] });
                    (pos, corner)
                };
                let quad = [get(x, z), get(x, z + 1), get(x + 1, z + 1), get(x + 1, z)];
                let ids = quad.map(|(pos, c)| {
                    if water {
                        ground.vertex(
                            pos,
                            Vec3::Y,
                            Vec3::ONE,
                            WATER,
                            if c.narrow { 0.25 } else { c.depth },
                        )
                    } else {
                        ground.vertex(pos, c.normal, Vec3::ONE, GROUND, c.path)
                    }
                });
                let thin_water = water && quad.iter().all(|(_, c)| c.depth == 0.);
                // A thin stroke can have all four corners on its boundary.
                // Keep its center painted instead of letting the noise erase it.
                if (tile == Surface::Sand && quad.iter().all(|(_, c)| c.path >= 0.)) || thin_water {
                    let center = (quad[0].0 + quad[2].0) * 0.5;
                    let mid = if water {
                        ground.vertex(center, Vec3::Y, Vec3::ONE, WATER, 0.43)
                    } else {
                        ground.vertex(center, quad[0].1.normal, Vec3::ONE, GROUND, -0.38)
                    };
                    ground.quad(ids[0], ids[1], mid, ids[3]);
                    ground.quad(ids[2], ids[3], mid, ids[1]);
                } else {
                    ground.quad(ids[0], ids[1], ids[2], ids[3]);
                }
                if !water {
                    continue;
                }
                for (i, (dx, dz)) in [(-1, 0), (0, 1), (1, 0), (0, -1)].into_iter().enumerate() {
                    let neighbor = self.tile(x + dx, z + dz);
                    if neighbor == Surface::Water {
                        continue;
                    }
                    let a = quad[i].0;
                    let b = quad[(i + 1) % 4].0;
                    bank(&mut ground, a, b, neighbor);
                    if !thin_water && (0..W as i32).contains(&x) && (0..H as i32).contains(&z) {
                        let mut r = seed((z as usize * W + x as usize) * 4 + i, 0xa521);
                        let p = a.lerp(b, r.range(0.1, 0.9)).xz();
                        if !under_bridge(bridges, p) && r.unit() < 0.38 {
                            if r.unit() < 0.32 {
                                land::boulder(&mut decor, p, r.range(0.13, 0.44), &mut r);
                            } else {
                                land::reeds(&mut ground, &mut decor, &mut r, p);
                            }
                        }
                    }
                }
            }
        }
        self.scatter(&mut ground, &mut decor, bridges);
        (ground.finish(), (!decor.is_empty()).then(|| decor.finish()))
    }

    fn scatter(&self, grass: &mut Batch, decor: &mut Batch, bridges: &[Bridge]) {
        // Independent random streams keep nearby flowers and stones still
        // when a distant brush stroke changes the number of accepted samples.
        // Each grass cell gets a jittered tuft even at the smallest brush
        // size. Use the same distribution for the visible outer margin.
        for z in -20..H as i32 + 20 {
            for x in -20..W as i32 + 20 {
                if self.tile(x, z) != Surface::Grass {
                    continue;
                }
                let mut r = seed(((z + 20) * (W as i32 + 40) + x + 20) as usize, 0x71ea1);
                let p =
                    (vec2(x as f32, z as f32) + vec2(r.unit(), r.unit())) * CELL - super::EXTENT;
                land::tuft(grass, &mut r, p, |v| self.height(v));
            }
        }
        for i in 0..18700 {
            let mut r = seed(i, 0xdead3561);
            let p = vec2(r.range(-20., 20.), r.range(-16., 16.));
            match self.surface(p) {
                Surface::Sand if r.unit() < 0.11 => {
                    land::pebble(decor, &mut r, at(p, self.height(p)))
                }
                Surface::Water
                    if r.unit() < 0.055
                        && !under_bridge(bridges, p)
                        && [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
                            .into_iter()
                            .all(|d| self.surface(p + d * CELL) == Surface::Water) =>
                {
                    let bloom = r.unit() < 0.2;
                    land::lily(decor, &mut r, at(p, WATER_Y + 0.013), bloom);
                }
                _ => {}
            }
        }
        for i in 0..254 {
            let mut r = seed(i, 0xa8c55);
            let center = vec2(r.range(-16., 16.), r.range(-12., 12.));
            let color = land::flower_color(&mut r);
            for _ in 0..7 {
                let p = center + r.disc(0.72);
                if self.surface(p) == Surface::Grass {
                    land::wildflower(grass, &mut r, at(p, self.height(p)), color);
                }
            }
        }
    }
}

fn smooth_shores(vertices: &mut [Corner], shore: &[(usize, usize, usize)]) {
    // In single-cell channels a full bank would hide the water from
    // the oblique camera. Look for an interior water vertex nearby.
    for i in 0..vertices.len() {
        if !vertices[i].narrow {
            continue;
        }
        let x = i % STRIDE;
        let z = i / STRIDE;
        vertices[i].narrow = (z.saturating_sub(1)..=(z + 1).min(H)).all(|row| {
            (x.saturating_sub(1)..=(x + 1).min(W))
                .all(|col| vertices[row * STRIDE + col].depth == 0.)
        });
    }

    // Relax only along connected shores. Shared corners keep the bank,
    // ground, and water watertight. Pin four-way junctions and bound the
    // motion so even a one-cell channel stays open.
    let mut next = Vec::with_capacity(shore.len());
    for _ in 0..4 {
        next.clear();
        for &(i, a, b) in shore {
            let center = point(i % STRIDE, i / STRIDE);
            let avg = (vertices[a].p + vertices[b].p) * 0.5;
            let offset = vertices[i].p.lerp(avg, 0.5) - center;
            next.push(
                center
                    + offset.clamp_length_max(CELL * if vertices[i].narrow { 0.17 } else { 0.47 }),
            );
        }
        for (&(i, _, _), &p) in shore.iter().zip(&next) {
            vertices[i].p = p;
        }
    }
}

fn measure_distances(vertices: &mut [Corner]) {
    // Measure the distance to the bank for brook() and to the trail
    // margin for grassland(). Keep pure interiors free of noise spots.
    for reverse in [false, true] {
        for j in 0..vertices.len() {
            let i = if reverse { vertices.len() - 1 - j } else { j };
            let mut path = vertices[i].path;
            let mut depth = vertices[i].depth;
            for (offset, dx) in [(1, 1), (STRIDE - 1, -1), (STRIDE, 0), (STRIDE + 1, 1)] {
                let x = (i % STRIDE) as i32 + if reverse { dx } else { -dx };
                if !(0..=W as i32).contains(&x) {
                    continue;
                }
                let k = if reverse {
                    i + offset
                } else {
                    i.wrapping_sub(offset)
                };
                if let Some(other) = vertices.get(k) {
                    let length = vertices[i].p.distance(other.p);
                    depth = depth.min(other.depth + length);
                    path = path.signum() * path.abs().min(other.path.abs() + length);
                }
            }
            vertices[i].depth = depth;
            vertices[i].path = path;
        }
    }
}

fn seed(i: usize, salt: u32) -> Rng {
    let mut r = Rng((i as u32).wrapping_mul(0x9e3779b9) ^ salt);
    r.unit();
    r
}

fn bank(m: &mut Batch, a: Vec3, b: Vec3, surface: Surface) {
    let top = |p: Vec3| at(p.xz(), 0.);
    let lip = |p: Vec3| at(p.xz(), p.y * (0.36 + 0.10 * (3.1 * p.z + 1.9 * p.x).sin()));
    let normal = Vec3::Y.cross(b - a).normalize();
    let edge = if surface == Surface::Sand {
        0xdba767
    } else {
        0x719643
    };
    m.face([top(a), top(b), lip(b), lip(a)], normal, rgb(edge), SOLID);
    m.face([lip(a), lip(b), b, a], normal, rgb(0x955c41), SOLID);
}

#[derive(Clone, Copy, PartialEq)]
pub struct Bridge {
    pub center: Vec2,
    pub rotation: Vec2,
    pub scale: f32,
    pub extra: f32,
}

fn under_bridge(bridges: &[Bridge], p: Vec2) -> bool {
    bridges.iter().any(|b| {
        let local = b.rotation.rotate(p - b.center).abs();
        local.x < (2.6 + b.extra) * b.scale && local.y < 1.32 * b.scale
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{Brush, Stroke};
    use bevy::mesh::VertexAttributeValues;
    use std::sync::Arc;

    fn paint(field: &mut Arc<Field>, center: Vec2, radius: f32, surface: Surface) {
        Stroke::new(field, center).apply(field, center, Brush::Paint(surface), radius, 0.);
    }

    fn vertices(mesh: &Mesh) -> impl Iterator<Item = (Vec3, f32, f32)> + '_ {
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!()
        };
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!()
        };
        pos.iter()
            .zip(uv)
            .map(|(&p, &[kind, w])| (p.into(), kind, w))
    }

    #[test]
    fn small_brush_marks_stay_visible_and_erase_cleanly() {
        let mut field = Arc::new(Field::default());
        let dot = Vec2::splat(CELL / 2.);
        paint(&mut field, dot, 0.2, Surface::Grass);
        assert!(vertices(&field.mesh(&[]).0).any(|(_, kind, _)| kind == GRASS));
        paint(&mut field, dot, 0.2, Surface::Sand);
        assert!(vertices(&field.mesh(&[]).0).any(|(_, kind, d)| kind == GROUND && d < 0.));
        paint(&mut field, dot, 0.2, Surface::Water);
        let (mesh, decor) = field.mesh(&[]);
        assert!(decor.is_none());
        assert!(vertices(&mesh).any(|(v, kind, d)| kind == WATER && v.y > -0.05 && d > 0.2));
        paint(&mut field, dot, 0.2, Surface::Ground);
        assert!(field.pristine());
        let (mesh, decor) = field.mesh(&[]);
        assert!(decor.is_none());
        assert!(vertices(&mesh).all(|(v, k, d)| k == GROUND && v.y == 0. && d > 0.5));
    }

    #[test]
    fn rounded_banks_and_weighted_trails_preserve_the_field() {
        let mut field = Arc::new(Field::default());
        paint(&mut field, Vec2::ZERO, 3., Surface::Sand);
        paint(&mut field, Vec2::ZERO, 1.65, Surface::Water);
        let original = field.clone();
        let grid = field.landscape();
        let row = (H / 2) * STRIDE + W / 2;
        assert!(grid[row].depth > 1.2 && grid[row + 5].depth < grid[row].depth);
        assert!(
            grid[row + 9].path < 0. && grid[row + 12].path.abs() < 0.1 && grid[row + 15].path > 0.
        );
        let mut moved = 0;
        for (i, c) in grid.iter().enumerate() {
            let shift = c.p.distance(point(i % STRIDE, i / STRIDE));
            if shift > 0.001 {
                assert!(shift < CELL * 0.5);
                moved += 1;
            }
        }
        assert!(moved > 0);
        let (mesh, decor) = field.mesh(&[]);
        assert!(decor.is_some());
        assert!(vertices(&mesh).any(|(v, k, _)| k == WATER && v.y == WATER_Y));
        assert_eq!(field, original);
    }

    #[test]
    fn grass_and_blooms_are_stable_across_unrelated_edits() {
        let mut field = Arc::new(Field::default());
        paint(&mut field, Vec2::ZERO, 3., Surface::Grass);
        let plants = |f: &Field| {
            vertices(&f.mesh(&[]).0)
                .filter(|(_, k, _)| *k == GRASS || *k == PETAL)
                .collect::<Vec<_>>()
        };
        let before = plants(&field);
        assert!(before.iter().any(|(_, k, _)| *k == PETAL));
        paint(&mut field, vec2(-7., -4.), 1.8, Surface::Sand);
        assert_eq!(before, plants(&field));
    }

    #[test]
    fn bridge_clearance_follows_rotation_and_scale() {
        let b = Bridge {
            center: vec2(4., 3.),
            rotation: Vec2::Y,
            scale: 1.5,
            extra: 0.,
        };
        assert!(under_bridge(&[b], b.center + Vec2::Y * 3.));
        assert!(!under_bridge(&[b], b.center + Vec2::X * 3.));
    }
}
