//! A regular height field. Each cell has one surface and shares its four corners.
mod paint;
use bevy::prelude::*;
pub use paint::Bridge;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const W: usize = 112;
const H: usize = 76;
const CELL: f32 = 0.25;
const EXTENT: Vec2 = vec2(14., 9.5);
const MAX_HEIGHT: f32 = 3.;

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Ground,
    Grass,
    Sand,
    Water,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    heights: Vec<f32>,
    tiles: Vec<Surface>,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            heights: vec![0.; (W + 1) * (H + 1)],
            tiles: vec![Surface::Ground; W * H],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Brush {
    Paint(Surface),
    Raise,
    Lower,
    Flatten,
}

#[derive(Clone)]
pub struct Stroke {
    pub original: Arc<Field>,
    last: Vec2,
}

impl Stroke {
    pub fn new(field: &Arc<Field>, at: Vec2) -> Self {
        Self {
            original: field.clone(),
            last: at,
        }
    }

    // Sweep a capsule between input events. Repainting the same point during a
    // stroke never compounds the displacement at high frame rates.
    pub fn apply(
        &mut self,
        field: &mut Arc<Field>,
        to: Vec2,
        brush: Brush,
        radius: f32,
        strength: f32,
    ) {
        let start = self.last;
        self.last = to;
        let delta = to - start;
        let dist = |p: Vec2| {
            let t = ((p - start).dot(delta) / delta.length_squared().max(1e-8)).clamp(0., 1.);
            p.distance(start + delta * t)
        };
        let lo = ((start.min(to) - radius + EXTENT) / CELL).as_uvec2();
        let hi = ((start.max(to) + radius + EXTENT) / CELL).ceil().as_uvec2();
        for z in lo.y as usize..=H.min(hi.y as usize) {
            for x in lo.x as usize..=W.min(hi.x as usize) {
                let p = point(x, z);
                if let Brush::Paint(s) = brush {
                    if x < W
                        && z < H
                        && dist(p + CELL * 0.5) <= radius
                        && field.tiles[z * W + x] != s
                    {
                        let map = Arc::make_mut(field);
                        map.tiles[z * W + x] = s;
                        if s == Surface::Water {
                            for i in corners(x, z) {
                                map.heights[i] = 0.;
                            }
                        }
                    }
                    continue;
                }
                let d = dist(p) / radius;
                if d >= 1. || x == 0 || z == 0 || x == W || z == H {
                    continue;
                }
                // A water tile always has four level corners.
                if [z - 1, z].into_iter().any(|j| {
                    [x - 1, x]
                        .into_iter()
                        .any(|i| field.tiles[j * W + i] == Surface::Water)
                }) {
                    continue;
                }
                let i = z * (W + 1) + x;
                let falloff = 1. - d * d * (3. - 2. * d);
                let base = self.original.heights[i];
                let current = field.heights[i];
                let h = match brush {
                    Brush::Raise => current.max(base + strength * falloff),
                    Brush::Lower => current.min(base - strength * falloff),
                    Brush::Flatten => 0.,
                    Brush::Paint(_) => unreachable!(),
                }
                .clamp(-MAX_HEIGHT, MAX_HEIGHT);
                if h != current {
                    Arc::make_mut(field).heights[i] = h;
                }
            }
        }
    }
}

fn point(x: usize, z: usize) -> Vec2 {
    vec2(x as f32, z as f32) * CELL - EXTENT
}

fn corners(x: usize, z: usize) -> [usize; 4] {
    let i = z * (W + 1) + x;
    [i, i + W + 1, i + W + 2, i + 1]
}

impl Field {
    pub fn valid(&self) -> bool {
        self.tiles.len() == W * H
            && self.heights.len() == (W + 1) * (H + 1)
            && self.heights.iter().all(|v| v.abs() <= MAX_HEIGHT)
    }
    pub fn pristine(&self) -> bool {
        self.tiles.iter().all(|s| *s == Surface::Ground) && self.heights.iter().all(|h| *h == 0.)
    }
    pub fn surface(&self, p: Vec2) -> Surface {
        let tile = ((p + EXTENT) / CELL).as_uvec2();
        self.tiles[tile.y.min(H as u32 - 1) as usize * W + tile.x.min(W as u32 - 1) as usize]
    }
    pub fn height(&self, p: Vec2) -> f32 {
        let grid = (p + EXTENT) / CELL;
        let x = grid.x as usize;
        let z = grid.y as usize;
        if x >= W || z >= H || grid.min_element() < 0. {
            return 0.;
        }
        let [a, b, c, d] = corners(x, z).map(|i| self.heights[i]);
        let uv = grid.fract();
        // Match the diagonal in Batch::quad, including on steep hills.
        if uv.y > uv.x {
            a + (b - a) * uv.y + (c - b) * uv.x
        } else {
            a + (d - a) * uv.x + (c - d) * uv.y
        }
    }

    // Intersect the orthographic view ray with the nearest visible slope.
    pub fn unproject(&self, plane: Vec2) -> Vec2 {
        let at = |height| plane + Vec2::Y * (height * (0.8 / 0.6));
        let mut upper = MAX_HEIGHT;
        while upper > -MAX_HEIGHT {
            let mut lower = upper - 0.0625;
            let ground = self.height(at(lower));
            if ground == lower {
                return at(lower);
            }
            if ground > lower {
                for _ in 0..10 {
                    let mid = (upper + lower) * 0.5;
                    if self.height(at(mid)) > mid {
                        lower = mid;
                    } else {
                        upper = mid;
                    }
                }
                return at(upper);
            }
            upper = lower;
        }
        at(-MAX_HEIGHT)
    }
}
