//! Derive a continuous landscape from the saved brush cells. The paint grid
//! stays authoritative for editing, collision, and scripts.
use super::{CELL, Falls, Field, Surface};
use crate::{geometry::*, land, level::Terrain};
use bevy::prelude::*;

const WATER_Y: f32 = -0.215;
const SHALLOW_Y: f32 = -0.035;
// The shader's border noise stays below this, so the middle of a cell always
// shows the paint that decides how it plays.
const KEEP: f32 = 0.4;

#[derive(Clone, Copy)]
struct Corner {
    p: Vec2,
    normal: Vec3,
    path: f32,
    depth: f32,
    snow: f32,
    // Share of dirt and ice around the corner, feathered into other paints.
    cover: f32,
    // Which of the two wins, from -1 for ice to 1 for dirt.
    thaw: f32,
    narrow: bool,
}

impl Corner {
    fn midpoint(self, b: Self) -> Self {
        Self {
            p: self.p.midpoint(b.p),
            normal: self.normal.midpoint(b.normal),
            path: self.path.midpoint(b.path),
            depth: self.depth.midpoint(b.depth),
            snow: self.snow.midpoint(b.snow),
            cover: self.cover.midpoint(b.cover),
            thaw: self.thaw.midpoint(b.thaw),
            narrow: self.narrow,
        }
    }

    fn paint(&self, grid: f32) -> Vec3 {
        // Green keeps the studio grid flag in its whole part.
        vec3(1. - self.snow, grid + self.thaw * 0.25, 1. + self.cover)
    }
}

impl Field {
    pub(super) fn tile(&self, x: i32, z: i32) -> Surface {
        let [w, h] = self.dimensions();
        self.tiles[z.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize]
    }

    // The paint mesh raises isolated, narrow channels close to the bank.
    pub fn waterline(&self, p: Vec2) -> f32 {
        let grid = ((p + self.extent()) / CELL).round().as_ivec2();
        let deep = (grid.y - 1..=grid.y + 1).any(|z| {
            (grid.x - 1..=grid.x + 1).any(|x| {
                [(0, 0), (-1, 0), (0, -1), (-1, -1)]
                    .iter()
                    .all(|(dx, dz)| self.tile(x + dx, z + dz) == Surface::Water)
            })
        });
        if deep { WATER_Y } else { SHALLOW_Y }
    }

    /// Balance of dirt (1) against ice (-1) at a half-cell grid position.
    /// Averaging nearby cells cuts across the stair steps of the paint grid.
    fn thaw(&self, x: i32, z: i32) -> f32 {
        let (mut sum, mut total, mut touching) = (0., 0., 0.);
        let (mut dirt, mut ice) = (false, false);
        let (col, row) = (x.div_euclid(2), z.div_euclid(2));
        for v in row - 2..=row + 1 {
            for u in col - 2..=col + 1 {
                let side = match self.tile(u, v) {
                    Surface::Dirt => 1.,
                    Surface::Ice => -1.,
                    _ => continue,
                };
                let [a, b] = [2 * u + 1 - x, 2 * v + 1 - z].map(|d| (4 - d.abs()).max(0));
                let weight = (a * b) as f32;
                sum += side * weight;
                total += weight;
                if a >= 3 && b >= 3 {
                    touching = side;
                    dirt |= side > 0.;
                    ice |= side < 0.;
                }
            }
        }
        let thaw = if total > 0. { sum / total } else { 0. };
        if dirt == ice {
            return thaw;
        }
        // Thin strokes and single cells are outnumbered by their neighbors.
        let own = touching * thaw;
        touching * if own < 0.1 { 2. * KEEP } else { own.max(KEEP) }
    }

    fn landscape(&self, preset: Terrain) -> Vec<Corner> {
        let [w, h] = self.dimensions();
        let stride = w + 1;
        let mut vertices = Vec::with_capacity(stride * (h + 1));
        let mut shore = Vec::new();
        let dirt = self.tiles.contains(&Surface::Dirt);
        let border = dirt && self.tiles.contains(&Surface::Ice);
        for z in 0..=h {
            for x in 0..=w {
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
                if x > 0 && z > 0 && x < w && z < h {
                    for (j, other) in [i - stride, i + 1, i + stride, i - 1]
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
                let p = self.point(x, z);
                let path = if preset == Terrain::Creek
                    && cells
                        .iter()
                        .all(|s| matches!(s, Surface::Ground | Surface::Water))
                {
                    land::trail(p)
                } else if sand == 0 {
                    1.
                } else if sand == dry {
                    -1.
                } else {
                    (0.5 - sand as f32 / dry as f32) * 0.84
                };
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
                    snow: cells.iter().filter(|&&s| s == Surface::Snow).count() as f32 * 0.25,
                    cover: cells
                        .iter()
                        .filter(|s| matches!(s, Surface::Dirt | Surface::Ice))
                        .count() as f32
                        * 0.25,
                    thaw: if border {
                        self.thaw(2 * u, 2 * v)
                    } else if dirt {
                        1.
                    } else {
                        -1.
                    },
                    narrow: wet.iter().any(|w| *w) && !wet.iter().all(|w| *w),
                    depth: if wet.iter().all(|w| *w) { 1.5 } else { 0. },
                });
            }
        }

        smooth_shores(self, &mut vertices, &shore);
        measure_distances(stride, &mut vertices);
        vertices
    }

    #[cfg(test)]
    fn mesh(&self, bridges: &[Bridge]) -> (Mesh, Option<Mesh>) {
        self.scene_mesh(bridges, &[], Terrain::Flat)
    }

    pub fn scene_mesh(
        &self,
        bridges: &[Bridge],
        falls: &[Falls],
        preset: Terrain,
    ) -> (Mesh, Option<Mesh>) {
        let [w, h] = self.dimensions();
        let stride = w + 1;
        let mut ground = Batch::default();
        let mut decor = Batch::default();
        let vertices = self.landscape(preset);
        // Continue the outer paint past the play boundary. A river reaching
        // the edge of the canvas should flow out of view.
        for z in -1..=h as i32 {
            for x in -1..=w as i32 {
                let tile = self.tile(x, z);
                let water = tile == Surface::Water;
                let get = |u: i32, v: i32| {
                    let a = u.clamp(0, w as i32);
                    let b = v.clamp(0, h as i32);
                    let i = b as usize * stride + a as usize;
                    let mut corner = vertices[i];
                    corner.p += vec2((u - a) as f32, (v - b) as f32) * 40.;
                    let level = if corner.narrow { SHALLOW_Y } else { WATER_Y };
                    let pos = at(
                        corner.p,
                        if water {
                            level
                        } else {
                            self.elevation(i, Terrain::Flat)
                        },
                    );
                    (pos, corner)
                };
                let quad = [get(x, z), get(x, z + 1), get(x + 1, z + 1), get(x + 1, z)];
                // Subdivide powder along the same diagonal used by height sampling.
                if tile == Surface::Snow && (0..w as i32).contains(&x) && (0..h as i32).contains(&z)
                {
                    let [a, b, c, d] = quad.map(|v| v.0);
                    let [na, nb, nc, nd] = quad.map(|v| v.1.normal);
                    let mut grid = [[0; 5]; 5];
                    for j in 0..=4 {
                        for i in 0..=4 {
                            let u = i as f32 * 0.25;
                            let v = j as f32 * 0.25;
                            let pos = if v > u {
                                a + (b - a) * v + (c - b) * u
                            } else {
                                a + (d - a) * u + (c - d) * v
                            };
                            let edge = (i == 0 && self.tile(x - 1, z) != tile)
                                || (i == 4 && self.tile(x + 1, z) != tile)
                                || (j == 0 && self.tile(x, z - 1) != tile)
                                || (j == 4 && self.tile(x, z + 1) != tile)
                                || ((i == 0 || i == 4)
                                    && (j == 0 || j == 4)
                                    && self.tile(x + i as i32 / 2 - 1, z + j as i32 / 2 - 1)
                                        != tile);
                            grid[j][i] = ground.vertex(
                                pos,
                                na.lerp(nd, u).lerp(nb.lerp(nc, u), v).normalize(),
                                Vec3::ONE,
                                SNOW,
                                if edge { 0. } else { 1. },
                            );
                            if i > 0 && j > 0 {
                                ground.quad(
                                    grid[j - 1][i - 1],
                                    grid[j][i - 1],
                                    grid[j][i],
                                    grid[j - 1][i],
                                );
                            }
                        }
                    }
                    continue;
                }
                let grid = f32::from(matches!(tile, Surface::Ground | Surface::Bare));
                let kind = match tile {
                    Surface::Snow => SNOW,
                    Surface::Dirt => DIRT,
                    Surface::Ice => ICE,
                    _ => GROUND,
                };
                let thin_sand = tile == Surface::Sand && quad.iter().all(|(_, c)| c.path >= 0.);
                // Split cells along an ice and dirt border in four, so the
                // shader can draw a shoreline instead of the cell outline.
                if !water
                    && (0..w as i32).contains(&x)
                    && (0..h as i32).contains(&z)
                    && quad.iter().any(|(_, c)| c.cover > 0.)
                    && quad.iter().any(|(_, c)| c.thaw.abs() < 1.)
                {
                    let mid = |i: usize, j: usize| {
                        (quad[i].0.midpoint(quad[j].0), quad[i].1.midpoint(quad[j].1))
                    };
                    let mut points = [
                        [quad[0], mid(0, 3), quad[3]],
                        [mid(0, 1), mid(0, 2), mid(3, 2)],
                        [quad[1], mid(1, 2), quad[2]],
                    ];
                    if thin_sand {
                        points[1][1].1.path = -0.38;
                        points[1][1].1.cover = 0.;
                    }
                    let mut ids = [[0; 3]; 3];
                    for j in 0..3 {
                        for i in 0..3 {
                            let (pos, mut c) = points[j][i];
                            c.thaw = self.thaw(2 * x + i as i32, 2 * z + j as i32);
                            ids[j][i] = ground.vertex(
                                pos,
                                c.normal.normalize(),
                                c.paint(grid),
                                kind,
                                c.path,
                            );
                            if i > 0 && j > 0 {
                                ground.quad(
                                    ids[j - 1][i - 1],
                                    ids[j][i - 1],
                                    ids[j][i],
                                    ids[j - 1][i],
                                );
                            }
                        }
                    }
                    continue;
                }
                let ids = quad.map(|(pos, c)| {
                    if water {
                        // Vertex red stores normalized distance to the nearest
                        // impact line. Ordinary water uses white (no wake).
                        let wake = falls
                            .iter()
                            .map(|f| f.ripple_distance(pos.xz()))
                            .fold(1., f32::min);
                        ground.vertex(
                            pos,
                            Vec3::Y,
                            vec3(wake, 1., 1.),
                            WATER,
                            if c.narrow { 0.25 } else { c.depth },
                        )
                    } else {
                        ground.vertex(pos, c.normal, c.paint(grid), kind, c.path)
                    }
                });
                let thin_water = water && quad.iter().all(|(_, c)| c.depth == 0.);
                // A thin stroke can have all four corners on its boundary.
                // Keep its center painted instead of letting the noise erase it.
                if thin_sand || thin_water {
                    let center = (quad[0].0 + quad[2].0) * 0.5;
                    let mid = if water {
                        ground.vertex(center, Vec3::Y, Vec3::ONE, WATER, 0.43)
                    } else {
                        let color = vec3(1., grid + quad[0].1.thaw * 0.25, 1.);
                        ground.vertex(center, quad[0].1.normal, color, GROUND, -0.38)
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
                    if !thin_water && (0..w as i32).contains(&x) && (0..h as i32).contains(&z) {
                        let mut r = seed((z as usize * w + x as usize) * 4 + i, 0xa521);
                        let p = a.lerp(b, r.range(0.1, 0.9)).xz();
                        if !under_bridge(bridges, p)
                            && !falls.iter().any(|f| f.splash_zone(p))
                            && (preset != Terrain::Creek
                                || land::bank_distance(p).abs() > 0.35
                                || falls.iter().any(|f| f.pool(p)))
                            && r.unit() < 0.38
                        {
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
        self.scatter(&mut ground, &mut decor, bridges, falls, preset);
        (ground.finish(), (!decor.is_empty()).then(|| decor.finish()))
    }

    fn scatter(
        &self,
        grass: &mut Batch,
        decor: &mut Batch,
        bridges: &[Bridge],
        falls: &[Falls],
        preset: Terrain,
    ) {
        let [w, h] = self.dimensions();
        // Independent random streams keep nearby flowers and stones still
        // when a distant brush stroke changes the number of accepted samples.
        // Each grass cell gets a jittered tuft even at the smallest brush
        // size. Use the same distribution for the visible outer margin.
        for z in -20..h as i32 + 20 {
            for x in -20..w as i32 + 20 {
                if self.tile(x, z) != Surface::Grass {
                    continue;
                }
                let mut r = seed(((z + 20) * (w as i32 + 40) + x + 20) as usize, 0x71ea1);
                let p =
                    (vec2(x as f32, z as f32) + vec2(r.unit(), r.unit())) * CELL - self.extent();
                land::tuft(grass, &mut r, p, |v| self.height(v));
            }
        }
        let span = self.extent() + vec2(6., 6.5);
        for i in 0..(18700. * span.x * span.y / 320.) as usize {
            let mut r = seed(i, 0xdead3561);
            let p = vec2(r.range(-span.x, span.x), r.range(-span.y, span.y));
            match self.surface(p) {
                Surface::Sand if r.unit() < 0.11 => {
                    land::pebble(decor, &mut r, at(p, self.height(p)))
                }
                Surface::Water
                    if r.unit() < 0.055
                        && (preset != Terrain::Creek || land::bank_distance(p) > 0.)
                        && !under_bridge(bridges, p)
                        && !falls.iter().any(|f| f.splash_zone(p))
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
        let span = self.extent() + vec2(2., 2.5);
        for i in 0..(254. * span.x * span.y / 192.) as usize {
            let mut r = seed(i, 0xa8c55);
            let center = vec2(r.range(-span.x, span.x), r.range(-span.y, span.y));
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

fn smooth_shores(field: &Field, vertices: &mut [Corner], shore: &[(usize, usize, usize)]) {
    let [w, h] = field.dimensions();
    let stride = w + 1;
    // In single-cell channels a full bank would hide the water from
    // the oblique camera. Look for an interior water vertex nearby.
    for i in 0..vertices.len() {
        if !vertices[i].narrow {
            continue;
        }
        let x = i % stride;
        let z = i / stride;
        vertices[i].narrow = (z.saturating_sub(1)..=(z + 1).min(h)).all(|row| {
            (x.saturating_sub(1)..=(x + 1).min(w))
                .all(|col| vertices[row * stride + col].depth == 0.)
        });
    }

    // Relax only along connected shores. Shared corners keep the bank,
    // ground, and water watertight. Pin four-way junctions and bound the
    // motion so even a one-cell channel stays open.
    let mut next = Vec::with_capacity(shore.len());
    for _ in 0..4 {
        next.clear();
        for &(i, a, b) in shore {
            let center = field.point(i % stride, i / stride);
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

fn measure_distances(stride: usize, vertices: &mut [Corner]) {
    // Measure the distance to the bank for brook() and to the trail
    // margin for grassland(). Keep pure interiors free of noise spots.
    for reverse in [false, true] {
        for j in 0..vertices.len() {
            let i = if reverse { vertices.len() - 1 - j } else { j };
            let mut path = vertices[i].path;
            let mut depth = vertices[i].depth;
            for (offset, dx) in [(1, 1), (stride - 1, -1), (stride, 0), (stride + 1, 1)] {
                let x = (i % stride) as i32 + if reverse { dx } else { -dx };
                if !(0..stride as i32).contains(&x) {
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
    let edge = match surface {
        Surface::Sand => 0xdba767,
        Surface::Dirt => 0x965b39,
        Surface::Ice => 0x68d2ca,
        Surface::Snow => 0xdceaf3,
        _ => 0x719643,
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
        for (surface, material) in [(Surface::Dirt, DIRT), (Surface::Ice, ICE)] {
            paint(&mut field, dot, 0.2, surface);
            assert!(vertices(&field.mesh(&[]).0).any(|(_, kind, _)| kind == material));
        }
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

    // Position, material, ice and dirt coverage, and the border balance.
    fn thaws(mesh: &Mesh) -> Vec<(Vec3, f32, f32, f32)> {
        let Some(VertexAttributeValues::Float32x4(color)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!()
        };
        vertices(mesh)
            .zip(color)
            .filter(|((_, kind, _), _)| [GROUND, DIRT, ICE].contains(kind))
            .map(|((p, kind, _), c)| (p, kind, c[2] - 1., (c[1] - c[1].round()) * 4.))
            .collect()
    }

    #[test]
    fn ice_and_dirt_share_one_shoreline_in_every_direction() {
        use std::collections::HashMap;
        for angle in [0., 0.28, std::f32::consts::FRAC_PI_4, 1.1, 2., 2.9] {
            let mut field = Field::default();
            let [w, h] = field.dimensions();
            let side = Vec2::from_angle(angle);
            for z in 0..h {
                for x in 0..w {
                    let p = field.point(x, z) + CELL * 0.5;
                    let surface = if p.y > 5. {
                        Surface::Ground
                    } else if p.y.abs() < 0.8 {
                        Surface::Water
                    } else if p.dot(side) > 0. {
                        Surface::Ice
                    } else {
                        Surface::Dirt
                    };
                    field.set_tile(x, z, surface);
                }
            }
            let mut seen = HashMap::new();
            let mut blended = [0; 3];
            for (p, kind, cover, thaw) in thaws(&field.mesh(&[]).0) {
                if cover <= 0. || p.xz().abs().cmpge(field.extent()).any() {
                    continue;
                }
                // Materials used to switch at the cell outline. A corner has
                // to blend the same way from every cell that touches it.
                let key = p.to_array().map(|v| (v * 1024.).round() as i32);
                let first = *seen.entry(key).or_insert(thaw);
                assert!((first - thaw).abs() < 1e-5, "{angle} {p} {first} {thaw}");
                if thaw.abs() < 0.9 {
                    blended[[GROUND, DIRT, ICE].iter().position(|k| *k == kind).unwrap()] += 1;
                }
                // The blend stays close to the border the player walks over.
                assert!(thaw.abs() == 1. || p.xz().dot(side).abs() < 3.3 * CELL);
            }
            assert!(blended.iter().all(|n| *n > 0), "{angle} {blended:?}");
        }
    }

    #[test]
    fn border_smoothing_keeps_each_cell_center_and_the_height_field() {
        let mut field = Arc::new(Field::default());
        paint(&mut field, Vec2::ZERO, 4., Surface::Dirt);
        paint(&mut field, vec2(-1.5, 0.), 1.3, Surface::Ice);
        // One cell, a one-cell line, and a diagonal of single cells.
        let marks = [vec2(2., 2.), vec2(2., -1.), vec2(2.25, -1.), vec2(2.5, -1.)]
            .into_iter()
            .chain((0..4).map(|i| vec2(1., 0.) + i as f32 * CELL));
        for p in marks {
            paint(&mut field, p + CELL * 0.5, 0.1, Surface::Ice);
        }
        Stroke::new(&field, Vec2::ZERO).apply(&mut field, Vec2::ZERO, Brush::Raise, 2., 0.7);
        let [w, h] = field.dimensions();
        for z in 0..h as i32 {
            for x in 0..w as i32 {
                let thaw = field.thaw(2 * x + 1, 2 * z + 1);
                match field.tile(x, z) {
                    Surface::Dirt => assert!(thaw >= KEEP),
                    Surface::Ice => assert!(thaw <= -KEEP),
                    _ => {}
                }
            }
        }
        // A line of single cells stays connected where they meet.
        let edge = ((vec2(2.25, -1.) + field.extent()) / CELL).as_ivec2();
        assert!(field.thaw(2 * edge.x, 2 * edge.y + 1) <= -KEEP);
        for (p, ..) in thaws(&field.mesh(&[]).0) {
            if p.xz().abs().cmplt(field.extent()).all() {
                assert!((p.y - field.height(p.xz())).abs() < 1e-4, "{p}");
            }
        }
    }

    #[test]
    fn preset_mesh_keeps_paint_and_sculpting_alongside_creek_features() {
        use crate::level::Level;
        let mut level = Level::demo();
        let hill = vec2(-3., 1.);
        let grass = vec2(0., 3.);
        paint(&mut level.field, hill, 1., Surface::Sand);
        paint(&mut level.field, grass, 1., Surface::Grass);
        Stroke::for_level(&level, hill).apply(&mut level.field, hill, Brush::Raise, 1., 0.5);
        let composed = Field::with_falls(&level, &[]).unwrap();
        let (mesh, _) = composed.scene_mesh(&[], &[], level.terrain);
        assert!(
            vertices(&mesh).any(|(p, k, d)| p.xz() == hill && p.y == 0.5 && k == GROUND && d < 0.)
        );
        assert!(vertices(&mesh).any(|(p, k, _)| p.xz().distance(grass) < 0.5 && k == GRASS));
        assert!(vertices(&mesh).any(|(p, k, d)| p.xz() == grass && k == GROUND && d > 0.));
        assert!(vertices(&mesh).any(|(p, k, d)| p.xz() == vec2(0., 5.) && k == GROUND && d < 0.));
        assert!(vertices(&mesh).any(|(p, k, _)| land::bank_distance(p.xz()) < -1. && k == WATER));
    }

    #[test]
    fn rounded_banks_and_weighted_trails_preserve_the_field() {
        let mut field = Arc::new(Field::default());
        paint(&mut field, Vec2::ZERO, 3., Surface::Sand);
        paint(&mut field, Vec2::ZERO, 1.65, Surface::Water);
        let original = field.clone();
        let grid = field.landscape(Terrain::Flat);
        let [w, h] = field.dimensions();
        let stride = w + 1;
        let row = (h / 2) * stride + w / 2;
        assert!(grid[row].depth > 1.2 && grid[row + 5].depth < grid[row].depth);
        assert!(
            grid[row + 9].path < 0. && grid[row + 12].path.abs() < 0.1 && grid[row + 15].path > 0.
        );
        let mut moved = 0;
        for (i, c) in grid.iter().enumerate() {
            let shift = c.p.distance(field.point(i % stride, i / stride));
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
    fn waterfall_joins_a_painted_stream_and_keeps_the_impact_clear() {
        use crate::level::{Kind, Level, Object};
        let mut level = Level::empty();
        level
            .objects
            .push(Object::new(Kind::Waterfall, Vec2::ZERO).into());
        paint(&mut level.field, Vec2::ZERO, 4., Surface::Grass);
        paint(&mut level.field, vec2(0., 3.), 1.3, Surface::Water);
        let falls: Vec<_> = Falls::active(&level, None).collect();
        let field = Field::with_falls(&level, &falls).unwrap();
        for i in 1..16 {
            assert_eq!(field.surface(vec2(0., i as f32 * CELL)), Surface::Water);
        }
        let (mesh, _) = field.scene_mesh(&[], &falls, Terrain::Flat);
        let center = vec2(0., 0.75);
        assert!(
            vertices(&mesh).any(|(v, k, depth)| v.xz().distance(center) < 0.1
                && k == WATER
                && v.y == WATER_Y
                && depth > 0.8)
        );
        assert!(!vertices(&mesh).any(|(v, k, _)| v.xz().distance(center) < 0.47 && k == GRASS));
        assert_eq!(level.surface(center), Surface::Grass);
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
