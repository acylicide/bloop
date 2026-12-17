//! A regular height field. Each cell has one surface and shares its four corners.
mod paint;
use crate::{
    land,
    level::{Kind, Level, Role, Terrain},
};
use bevy::prelude::*;
pub use paint::Bridge;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const fn default_size() -> [u16; 2] {
    [28, 19]
}
pub const MIN_SIZE: [u16; 2] = [12, 12];
pub const MAX_SIZE: [u16; 2] = [64, 48];
const CELLS_PER_UNIT: usize = 4;
const CELL: f32 = 1. / CELLS_PER_UNIT as f32;
const MAX_HEIGHT: f32 = 3.;

// Scenery is a reversible stamp. The saved field and undo history always
// contain the original strokes, even when a script hides a waterfall.
#[derive(Clone, Copy, PartialEq)]
pub struct Falls {
    center: Vec2,
    rotation: Vec2,
    scale: f32,
}

impl Falls {
    pub fn active<'a>(
        level: &'a Level,
        hidden: Option<&'a [bool]>,
    ) -> impl Iterator<Item = Self> + 'a {
        level
            .objects
            .iter()
            .enumerate()
            .filter(move |(i, o)| {
                o.kind == Kind::Waterfall
                    && o.visible
                    && o.role == Role::Scenery
                    && !hidden.is_some_and(|h| h[*i])
            })
            .map(|(_, o)| Self {
                center: o.pos(),
                rotation: Vec2::from_angle(o.yaw.to_radians()),
                scale: o.scale,
            })
    }

    fn local(self, p: Vec2) -> Vec2 {
        self.rotation.rotate(p - self.center) / self.scale.max(0.18)
    }

    pub fn pool(self, p: Vec2) -> bool {
        let q = self.local(p);
        let rim = 1. + 0.06 * (q.x * 4. + q.y * 2.).sin() + 0.045 * (q.y * 5. - q.x).cos();
        ((q - vec2(0., 0.98)) / vec2(1.94, 1.40)).length() < rim
    }

    pub fn splash_zone(self, p: Vec2) -> bool {
        let q = self.local(p);
        q.x.abs() < 1.53 && (-1.6..1.35).contains(&q.y)
    }

    fn ripple_distance(self, p: Vec2) -> f32 {
        let q = self.local(p);
        vec2((q.x.abs() - 0.94).max(0.), q.y - 0.7).length() / 1.45
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Ground,
    // Unlike untouched Ground, a cleared tile hides preset grass, trails and water.
    Bare,
    Grass,
    Sand,
    Snow,
    Water,
    Dirt,
    Ice,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    #[serde(default = "default_size")]
    size: [u16; 2],
    heights: Vec<f32>,
    tiles: Vec<Surface>,
}

impl Default for Field {
    fn default() -> Self {
        Self::empty(default_size())
    }
}

// Heights are never NaN: brushes clamp them and `valid` rejects anything outside ±MAX_HEIGHT.
// Being `Eq` lets `Arc<Field>` compare by pointer first, so checking whether a level changed
// skips up to 49,601 heights whenever the undo history and the level still share one field.
impl Eq for Field {}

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
    terrain: Terrain,
    last: Vec2,
}

impl Stroke {
    pub fn new(field: &Arc<Field>, at: Vec2) -> Self {
        Self {
            original: field.clone(),
            terrain: Terrain::Flat,
            last: at,
        }
    }

    pub fn for_level(level: &Level, at: Vec2) -> Self {
        Self {
            terrain: level.terrain,
            ..Self::new(&level.field, at)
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
        let [w, h] = field.dimensions();
        let extent = field.extent();
        if self.original.size != field.size {
            return;
        }
        let start = self.last;
        self.last = to;
        let delta = to - start;
        let dist = |p: Vec2| {
            let t = ((p - start).dot(delta) / delta.length_squared().max(1e-8)).clamp(0., 1.);
            p.distance(start + delta * t)
        };
        let lo = ((start.min(to) - radius + extent) / CELL).as_uvec2();
        let hi = ((start.max(to) + radius + extent) / CELL).ceil().as_uvec2();
        for z in lo.y as usize..=h.min(hi.y as usize) {
            for x in lo.x as usize..=w.min(hi.x as usize) {
                let p = field.point(x, z);
                if let Brush::Paint(s) = brush {
                    let s = match (s, self.terrain) {
                        (Surface::Ground, Terrain::Creek | Terrain::Meadow) => Surface::Bare,
                        _ => s,
                    };
                    if x < w
                        && z < h
                        && dist(p + CELL * 0.5) <= radius
                        && field.tiles[z * w + x] != s
                    {
                        Arc::make_mut(field).set_tile(x, z, s);
                    }
                    continue;
                }
                let d = dist(p) / radius;
                if d >= 1. || x == 0 || z == 0 || x == w || z == h {
                    continue;
                }
                // A water tile always has four level corners.
                if [z - 1, z].into_iter().any(|j| {
                    [x - 1, x]
                        .into_iter()
                        .any(|i| field.is_water(i, j, self.terrain))
                }) {
                    continue;
                }
                let i = z * (w + 1) + x;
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

impl Field {
    fn empty(size: [u16; 2]) -> Self {
        let [w, h] = Self::cells(size);
        Self {
            size,
            heights: vec![0.; (w + 1) * (h + 1)],
            tiles: vec![Surface::Ground; w * h],
        }
    }

    pub fn size(&self) -> [u16; 2] {
        self.size
    }

    fn cells(size: [u16; 2]) -> [usize; 2] {
        size.map(|n| n as usize * CELLS_PER_UNIT)
    }

    fn dimensions(&self) -> [usize; 2] {
        Self::cells(self.size)
    }

    pub fn extent(&self) -> Vec2 {
        vec2(self.size[0] as f32, self.size[1] as f32) * 0.5
    }

    pub fn limit(&self) -> Vec2 {
        self.extent() - vec2(0.4, 0.2)
    }

    fn valid_size(size: [u16; 2]) -> bool {
        (0..2).all(|i| (MIN_SIZE[i]..=MAX_SIZE[i]).contains(&size[i]))
    }

    pub fn resized(&self, size: [u16; 2]) -> Option<Self> {
        if !Self::valid_size(size) {
            return None;
        }
        let mut next = Self::empty(size);
        let [w, h] = self.dimensions();
        let [nw, nh] = next.dimensions();
        let (cols, rows) = (w.min(nw), h.min(nh));
        // Both grids have an even cell count, so their origins coincide exactly.
        for z in 0..=rows {
            let from = (h - rows) / 2 + z;
            let to = (nh - rows) / 2 + z;
            let a = from * (w + 1) + (w - cols) / 2;
            let b = to * (nw + 1) + (nw - cols) / 2;
            next.heights[b..=b + cols].copy_from_slice(&self.heights[a..=a + cols]);
            if z < rows {
                let a = from * w + (w - cols) / 2;
                let b = to * nw + (nw - cols) / 2;
                next.tiles[b..b + cols].copy_from_slice(&self.tiles[a..a + cols]);
            }
        }
        Some(next)
    }

    fn point(&self, x: usize, z: usize) -> Vec2 {
        vec2(x as f32, z as f32) * CELL - self.extent()
    }

    fn corners(&self, x: usize, z: usize) -> [usize; 4] {
        let stride = self.dimensions()[0] + 1;
        let i = z * stride + x;
        [i, i + stride, i + stride + 1, i + 1]
    }

    fn set_tile(&mut self, x: usize, z: usize, surface: Surface) {
        let [w, _] = self.dimensions();
        self.tiles[z * w + x] = surface;
        if surface == Surface::Water {
            for i in self.corners(x, z) {
                self.heights[i] = 0.;
            }
        }
    }

    fn is_water(&self, x: usize, z: usize, terrain: Terrain) -> bool {
        match self.tiles[z * self.dimensions()[0] + x] {
            Surface::Water => true,
            Surface::Ground if terrain == Terrain::Creek => {
                land::bank_distance(self.point(x, z) + CELL * 0.5) < 0.
            }
            _ => false,
        }
    }

    pub fn with_falls(level: &Level, falls: &[Falls]) -> Option<Arc<Field>> {
        // Keep the original procedural meshes for untouched presets. Bake the
        // river and scenery into a temporary copy only when composing edits.
        if falls.is_empty() {
            if level.terrain != Terrain::Flat && level.field.unedited() {
                return None;
            }
            if level.terrain != Terrain::Creek {
                return Some(level.field.clone());
            }
        }
        let [w, h] = level.field.dimensions();
        let extent = level.field.extent();
        let mut map = (*level.field).clone();
        if level.terrain == Terrain::Creek {
            for z in 0..h {
                for x in 0..w {
                    if map.is_water(x, z, level.terrain) {
                        map.set_tile(x, z, Surface::Water);
                    }
                }
            }
        }
        for &fall in falls {
            let radius = 2.8 * fall.scale.max(0.18);
            let lo = ((fall.center - radius + extent) / CELL).as_uvec2();
            let hi = ((fall.center + radius + extent) / CELL).as_uvec2();
            for z in lo.y as usize..=h.min(hi.y as usize) {
                for x in lo.x as usize..=w.min(hi.x as usize) {
                    let p = map.point(x, z);
                    if x < w && z < h && fall.pool(p + CELL * 0.5) {
                        map.set_tile(x, z, Surface::Water);
                    }
                    // Feather sculpted banks into the level waterline.
                    let q = fall.local(p);
                    let d = ((q - vec2(0., 0.95)) / vec2(2.55, 1.82)).length();
                    map.heights[z * (w + 1) + x] *= ((d - 0.8) * 5.).clamp(0., 1.);
                }
            }
        }
        Some(Arc::new(map))
    }
    pub fn valid(&self) -> bool {
        let [w, h] = self.dimensions();
        Self::valid_size(self.size)
            && self.tiles.len() == w * h
            && self.heights.len() == (w + 1) * (h + 1)
            && self.heights.iter().all(|v| v.abs() <= MAX_HEIGHT)
    }
    pub fn pristine(&self) -> bool {
        self.size == default_size() && self.unedited()
    }
    fn unedited(&self) -> bool {
        self.tiles.iter().all(|s| *s == Surface::Ground) && self.heights.iter().all(|h| *h == 0.)
    }
    fn raw_surface(&self, p: Vec2) -> Surface {
        let [w, h] = self.dimensions();
        let tile = ((p + self.extent()) / CELL).as_uvec2();
        self.tiles[tile.y.min(h as u32 - 1) as usize * w + tile.x.min(w as u32 - 1) as usize]
    }
    pub fn inherits_preset(&self, p: Vec2) -> bool {
        self.raw_surface(p) == Surface::Ground
    }
    pub fn surface(&self, p: Vec2) -> Surface {
        match self.raw_surface(p) {
            Surface::Bare => Surface::Ground,
            surface => surface,
        }
    }
    fn elevation(&self, i: usize, terrain: Terrain) -> f32 {
        let [w, h] = self.dimensions();
        let x = i % (w + 1);
        let z = i / (w + 1);
        let mut count = 0;
        for b in [z.saturating_sub(1), z.min(h - 1)] {
            for a in [x.saturating_sub(1), x.min(w - 1)] {
                if self.is_water(a, b, terrain) {
                    return 0.;
                }
                count += usize::from(self.tiles[b * w + a] == Surface::Snow);
            }
        }
        self.heights[i] + [0., 0.055, 0.12, 0.19, 0.23][count]
    }
    pub fn height(&self, p: Vec2) -> f32 {
        self.height_on(p, Terrain::Flat)
    }
    pub fn height_on(&self, p: Vec2, terrain: Terrain) -> f32 {
        let [w, h] = self.dimensions();
        let grid = (p + self.extent()) / CELL;
        let x = grid.x as usize;
        let z = grid.y as usize;
        if x >= w || z >= h || grid.min_element() < 0. {
            return 0.;
        }
        let [a, b, c, d] = self.corners(x, z).map(|i| self.elevation(i, terrain));
        let uv = grid.fract();
        // Match the diagonal in Batch::quad, including on steep hills.
        if uv.y > uv.x {
            a + (b - a) * uv.y + (c - b) * uv.x
        } else {
            a + (d - a) * uv.x + (c - d) * uv.y
        }
    }

    // Intersect the orthographic view ray with the nearest visible slope.
    pub fn unproject(&self, plane: Vec2, terrain: Terrain) -> Vec2 {
        let at = |height| plane + Vec2::Y * (height * (0.8 / 0.6));
        let mut upper = MAX_HEIGHT + 0.25;
        while upper > -MAX_HEIGHT {
            let mut lower = upper - 0.0625;
            let ground = self.height_on(at(lower), terrain);
            if ground == lower {
                return at(lower);
            }
            if ground > lower {
                for _ in 0..10 {
                    let mid = (upper + lower) * 0.5;
                    if self.height_on(at(mid), terrain) > mid {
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
