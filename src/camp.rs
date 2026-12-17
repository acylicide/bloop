//! Two-unit timber bays and camp props. All distances are in unscaled local units.
use crate::{
    geometry::*,
    land,
    level::{Kind, Object, Terrain},
    terrain::{Field, Surface},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Roof {
    Gable,
    Shed,
    Flat,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Fence {
    Rails,
    Cross,
    Picket,
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Crop {
    #[default]
    Wheat,
    Cabbage,
    Carrot,
}

/// The style of a pond bridge.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Span {
    #[default]
    Arched,
    Stone,
    Plank,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Build {
    pub width: f32,
    pub depth: f32,
    pub rise: f32,
    pub roof: Roof,
    pub ends: bool,
    pub overhang: f32,
    pub left: bool,
    pub right: bool,
    pub fence: Fence,
    pub open: bool,
    pub lit: bool,
    pub windows: bool,
    pub low: bool,
    pub dressed: bool,
    pub crop: Crop,
    pub span: Span,
}

impl Default for Build {
    fn default() -> Self {
        Self {
            width: 2.,
            depth: 2.,
            rise: 1.15,
            roof: Roof::Gable,
            ends: true,
            overhang: 0.18,
            left: true,
            right: true,
            fence: Fence::Rails,
            open: false,
            lit: true,
            windows: false,
            low: false,
            dressed: true,
            crop: Crop::Wheat,
            span: Span::Arched,
        }
    }
}

impl Build {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self) -> bool {
        (1.5..=4.).contains(&self.width)
            && (1.0..=12.).contains(&self.depth)
            && (0.25..=4.).contains(&self.rise)
            && (0.0..=0.6).contains(&self.overhang)
    }
    pub fn opening_half(&self) -> f32 {
        self.width * 0.29
    }
    pub fn roof_height(&self) -> f32 {
        if self.roof == Roof::Flat {
            0.
        } else {
            self.rise
        }
    }
}

impl Object {
    pub fn half_span(&self) -> f32 {
        self.build.width * 0.5 + self.extra_half()
    }

    // Centerlines intersect at post centers, even when two pieces use different scales.
    pub fn sockets(&self) -> impl Iterator<Item = Vec2> {
        let half = self.half_span();
        let depth = if self.kind == Kind::Roof {
            self.build.depth * 0.5
        } else {
            0.
        };
        let rotation = Vec2::from_angle(-self.yaw.to_radians());
        [
            vec2(-half, depth),
            vec2(half, depth),
            vec2(-half, -depth),
            vec2(half, -depth),
        ]
        .into_iter()
        .take(if depth == 0. { 2 } else { 4 })
        .map(move |d| rotation.rotate(d) * self.scale)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Placement {
    kind: Kind,
    origin: Vec2,
    yaw: f32,
    scale: f32,
    vertical: f32,
    elevated: bool,
    extra: u8,
    build: Build,
}

impl From<&Object> for Placement {
    fn from(o: &Object) -> Self {
        Self {
            kind: o.kind,
            origin: o.pos(),
            yaw: o.yaw,
            scale: o.scale,
            vertical: o.scale * o.settings.height,
            elevated: o.position[1] > 0.,
            extra: o.extensions,
            build: o.build,
        }
    }
}

impl Placement {
    pub fn fitted(self, field: Option<&Field>, terrain: Terrain) -> Option<Mesh> {
        if field.is_none() && terrain != Terrain::Creek && self.build.is_default() {
            return None;
        }
        let rotation = Vec2::from_angle(-self.yaw.to_radians());
        let base = field.map_or(0., |f| f.height(self.origin));
        let sample = |local: Vec2| {
            let p = self.origin + rotation.rotate(local) * self.scale;
            let (y, surface) = if let Some(f) = field {
                let surface = f.surface(p);
                (
                    if surface == Surface::Water {
                        f.waterline(p)
                    } else {
                        f.height(p)
                    },
                    surface,
                )
            } else if terrain == Terrain::Creek && land::bank_distance(p) < 0. {
                (land::CREEK_Y, Surface::Water)
            } else {
                (0., Surface::Ground)
            };
            ((y - base) / self.vertical, surface)
        };
        let mut build = self.build;
        let (offset, surface) = sample(Vec2::ZERO);
        // Decks keep to the ground at their middle, as walking does, even over water.
        let offset = if crate::waterside::decked(self.kind) {
            0.
        } else {
            offset
        };
        let tide = crate::waterside::tide(self.kind);
        if self.kind == Kind::Campfire && surface == Surface::Water && !self.elevated {
            build.lit = false;
        }
        // Masonry, stalls and landmarks stay level. Only their footings reach
        // down to lower ground, so stair treads keep matching their deck.
        let rigid = crate::village::rigid(self.kind);
        let graded = self.kind.building() && !rigid;
        let mut changed = !self.build.is_default();
        let mut m = assemble(self.kind, self.extra, build);
        let half = (1. + self.extra as f32) * build.width * 0.5;
        let depth = build.depth * 0.5;
        // Interpolate the grade between supports so that rails, frames and
        // shingle courses meet at the same height as their shared posts.
        let cols = self.extra as usize + 1;
        let rows = if self.kind == Kind::Roof {
            (build.depth / 2.).round().max(1.) as usize
        } else {
            0
        };
        let row_step = build.depth / rows.max(1) as f32;
        let mut supports = [[0.; 14]; 7];
        if graded {
            for (j, row) in supports.iter_mut().enumerate().take(rows + 1) {
                let z = if rows == 0 {
                    0.
                } else {
                    j as f32 * row_step - depth
                };
                for (i, y) in row.iter_mut().enumerate().take(cols + 1) {
                    *y = sample(vec2(i as f32 * build.width - half, z)).0;
                }
            }
        }
        let grade = |q: Vec2| {
            let u = ((q.x + half) / build.width).clamp(0., cols as f32);
            let i = (u as usize).min(cols - 1);
            let row = |j: usize| supports[j][i].lerp(supports[j][i + 1], u - i as f32);
            if rows == 0 {
                return row(0);
            }
            let v = ((q.y + depth) / row_step).clamp(0., rows as f32);
            let j = (v as usize).min(rows - 1);
            row(j).lerp(row(j + 1), v - j as f32)
        };
        // Measure the grade across the actual footprint. For example, a creek
        // just beyond a log's narrow side should not tip it into the water.
        let footprint = match self.kind {
            Kind::CampLog => vec2(0.98, 0.23),
            Kind::Firewood => vec2(0.54, 0.32),
            Kind::Campfire => Vec2::splat(0.54),
            Kind::Tent => Vec2::splat(1.22),
            kind => crate::village::footprint(kind),
        };
        let rise = |d: Vec2| (sample(d).0 - sample(-d).0) / (2. * d.length());
        let slope = if self.kind.building() || rigid {
            Vec2::ZERO
        } else {
            vec2(rise(Vec2::X * footprint.x), rise(Vec2::Y * footprint.y))
        };
        m.adjust_vertices(|p, c, uv| {
            let local = vec2(p[0], p[2]);
            let (ground, surface) = sample(local);
            let y = p[1];
            let dy = if rigid {
                if y < 0.02 { ground.min(offset) } else { offset }
            } else if graded {
                let line = grade(local);
                if y < 0. && self.kind != Kind::Roof {
                    line.min(ground)
                } else {
                    line
                }
            } else {
                // Stakes and canvas hems touch the ground independently.
                // Keep the fire, stacked timber and tent ridge coherent.
                let plane = offset + slope.dot(local);
                match self.kind {
                    Kind::Tent => ground.lerp(plane, (y / 1.9).clamp(0., 1.)),
                    Kind::PicnicCloth if uv[0] == CANVAS => ground,
                    Kind::Campfire if uv[0] == SOLID => ground,
                    Kind::Campfire if uv[0] == FLAME || uv[0] == EMBER => offset,
                    _ => plane,
                }
            };
            p[1] += dy;
            changed |= dy.abs() > 0.0001;
            // Flames, glows and water keep their own colors and parameters.
            if [FLAME, EMBER, SPARK, WATER, CASCADE].contains(&uv[0]) {
                return;
            }
            match surface {
                // Canvas sheds snow, and grass blades keep their sway weights.
                Surface::Snow if uv[0] == CANVAS || uv[0] == GRASS => return,
                Surface::Snow
                    if self.kind == Kind::Campfire && build.lit && local.length() < 0.48 =>
                {
                    return;
                }
                Surface::Snow => uv[1] = 1.,
                // Piles and hulls are only wet up to a little above the waterline.
                Surface::Water if tide.is_some_and(|wet| p[1] > ground + wet) => return,
                Surface::Water => {
                    c[0] *= 0.65;
                    c[1] *= 0.78;
                    c[2] *= 0.86;
                }
                Surface::Sand => {
                    c[0] *= 1.09;
                    c[2] *= 0.84;
                }
                _ => return,
            }
            changed = true;
        });
        // Fill hollows between posts without stretching the openings or changing
        // the height of the lintel. Keep the sill below the normal ground line.
        let skirt = match self.kind {
            Kind::WindowWall | Kind::Wall | Kind::Door => Some((0.063, DARK)),
            kind => crate::village::skirt(kind),
        };
        if let Some((face, color)) = skirt {
            let count = ((2. * half * self.scale / 0.22).ceil() as usize).clamp(4, 512);
            let step = 2. * half / count as f32;
            for side in [-1., 1.] {
                let edge = |i: usize| {
                    let x = i as f32 * step - half;
                    let p = vec2(x, side * face);
                    let top = grade(p);
                    [at(p, top), at(p, sample(p).0.min(top) - 0.07)]
                };
                let mut a = edge(0);
                for i in 1..=count {
                    let b = edge(i);
                    if a[0].y - a[1].y > 0.105 || b[0].y - b[1].y > 0.105 {
                        changed = true;
                        m.face([a[0], a[1], b[1], b[0]], Vec3::Z * side, rgb(color), WOOD);
                    }
                    a = b;
                }
            }
        }
        (changed || surface == Surface::Water).then(|| m.finish())
    }
}

pub fn mesh(kind: Kind, extra: u8) -> Mesh {
    assemble(kind, extra, Build::default()).finish()
}

fn assemble(kind: Kind, extra: u8, b: Build) -> Batch {
    let mut m = Batch::default();
    let mut rng = Rng(18427);
    let half = (1. + extra as f32) * b.width * 0.5;
    match kind {
        Kind::Wall | Kind::WindowWall | Kind::Door | Kind::Fence => {
            let fence = kind == Kind::Fence;
            for i in 0..=extra + 1 {
                let x = i as f32 * b.width - half;
                plank(
                    &mut m,
                    vec3(x, if fence { 0.55 } else { 1.19 }, 0.),
                    vec3(0.19, if fence { 1.32 } else { 2.6 }, 0.22),
                    DARK,
                );
                plank(
                    &mut m,
                    vec3(x, if fence { 1.21 } else { 2.45 }, 0.),
                    vec3(0.23, 0.10, 0.26),
                    HONEY,
                );
                if i > extra {
                    break;
                }
                let center = x + b.width * 0.5;
                if fence {
                    railing(&mut m, center, b, &mut rng);
                } else {
                    wall(&mut m, center, b, kind, &mut rng);
                }
            }
        }
        Kind::Roof => roof(&mut m, half, b, &mut rng),
        Kind::Tent => tent(&mut m),
        Kind::Campfire => fire(&mut m, b.lit, &mut rng),
        Kind::CampLog => log(&mut m, Vec3::Y * 0.23, 0.98, 0.25, 0.),
        Kind::Firewood => {
            for i in 0..3 {
                for j in 0..3 - i {
                    log(
                        &mut m,
                        vec3(
                            0.,
                            0.105 + i as f32 * 0.19,
                            (j as f32 - 1. + i as f32 * 0.5) * 0.23,
                        ),
                        rng.range(0.48, 0.62),
                        0.118,
                        rng.range(-0.04, 0.04),
                    );
                }
            }
        }
        _ => crate::village::assemble(&mut m, kind, extra, b),
    }
    m
}

pub const DARK: u32 = 0x75412c;
pub const HONEY: u32 = 0xe9ac60;
pub const CEDAR: &[u32] = &[0xc47a44, 0xd18c52, 0xb9693c, 0xd69959, 0xcd8146];

fn plank(m: &mut Batch, p: Vec3, size: Vec3, color: u32) {
    m.block(p, size, Quat::IDENTITY, color, WOOD);
}

fn beam(m: &mut Batch, a: Vec3, b: Vec3, w: f32, color: u32) {
    m.block(
        a.midpoint(b),
        vec3(a.distance(b), w, w),
        Quat::from_rotation_arc(Vec3::X, (b - a).normalize()),
        color,
        WOOD,
    );
}

fn wall(m: &mut Batch, x: f32, b: Build, kind: Kind, r: &mut Rng) {
    let w = b.width;
    let hole = b.opening_half();
    let door = kind == Kind::Door;
    let window = kind == Kind::WindowWall;
    // Leave genuine openings. Short boards stop at the two jambs.
    for i in 0..9 {
        let y = 0.11 + i as f32 * 0.266;
        let low = if i == 0 { 0.1 } else { 0. };
        let color = r.pick(CEDAR);
        if (window && (3..8).contains(&i)) || (door && i < 8) {
            for s in [-1., 1.] {
                plank(
                    m,
                    vec3(x + s * (w * 0.5 + hole) * 0.5, y - low * 0.5, 0.),
                    vec3(w * 0.5 - hole, 0.266 + low, 0.134),
                    color,
                );
            }
        } else {
            plank(
                m,
                vec3(x, y - low * 0.5, 0.),
                vec3(w - 0.1, 0.266 + low, 0.134),
                color,
            );
        }
    }
    plank(m, vec3(x, 2.4, 0.), vec3(w - 0.1, 0.19, 0.205), DARK);
    if !door && !window {
        plank(m, vec3(x, 0.115, 0.), vec3(w - 0.1, 0.19, 0.191), DARK);
        return;
    }
    let bottom = if door { 0. } else { 0.78 };
    for s in [-1., 1.] {
        plank(
            m,
            vec3(x + s * hole, 1.05 + bottom * 0.5, 0.),
            vec3(0.125, 2.18 - bottom, 0.205),
            DARK,
        );
    }
    plank(
        m,
        vec3(x, 2.12, 0.),
        vec3(hole * 2. + 0.29, 0.145, 0.255),
        HONEY,
    );
    if window {
        plank(
            m,
            vec3(x, 0.80, 0.),
            vec3(hole * 2. + 0.31, 0.13, 0.4),
            HONEY,
        );
        plank(m, vec3(x, 1.46, 0.), vec3(0.06, 1.22, 0.09), DARK);
        plank(m, vec3(x, 1.46, 0.), vec3(hole * 2., 0.06, 0.09), DARK);
    } else {
        let hinge = vec3(x - hole + 0.06, 0., 0.);
        let rot = Quat::from_rotation_y(if b.open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.
        });
        let width = hole * 2. - 0.12;
        let mut board = |p, size, c| m.block(hinge + rot * p, size, rot, c, WOOD);
        for i in 0..6 {
            board(
                vec3(width * (i as f32 + 0.5) / 6., 1.04, 0.),
                vec3(width / 6., 2.04, 0.092),
                r.pick(&[0x874329, 0x964e32, 0x9f5532]),
            );
        }
        for y in [0.32, 1.79] {
            board(vec3(width * 0.5, y, 0.), vec3(width, 0.13, 0.14), 0x60352a);
            board(
                vec3(width * 0.17, y, 0.),
                vec3(width * 0.33, 0.085, 0.151),
                0x373144,
            );
        }
        for s in [-1., 1.] {
            m.oval(
                hinge + rot * vec3(width - 0.12, 1., s * 0.078),
                Vec3::splat(0.073),
                0xffbd3d,
                SOLID,
            );
        }
    }
}

fn railing(m: &mut Batch, x: f32, b: Build, r: &mut Rng) {
    for y in [0.35, 0.93] {
        plank(
            m,
            vec3(x, y, 0.),
            vec3(b.width - 0.08, 0.144, 0.118),
            r.pick(CEDAR),
        );
    }
    match b.fence {
        Fence::Rails => (),
        Fence::Cross => {
            for s in [-1., 1.] {
                let dx = (b.width * 0.5 - 0.085) * s;
                beam(
                    m,
                    vec3(x - dx, 0.31, s * 0.073),
                    vec3(x + dx, 0.97, s * 0.073),
                    0.101,
                    HONEY,
                );
            }
        }
        Fence::Picket => {
            let n = (b.width / 0.28).round() as usize;
            let step = (b.width - 0.16) / n as f32;
            for i in 0..n {
                let p = vec3(x + step * ((i as f32 + 0.5) - n as f32 * 0.5), 0.58, 0.084);
                let color = r.pick(CEDAR);
                plank(m, p, vec3(step * 0.73, 1.03, 0.083), color);
                m.block(
                    p + Vec3::Y * 0.515,
                    vec3(step * 0.515, step * 0.515, 0.082),
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
                    color,
                    WOOD,
                );
            }
        }
    }
}

fn roof(m: &mut Batch, half: f32, b: Build, r: &mut Rng) {
    let d = b.depth * 0.5;
    let rise = b.roof_height();
    let ridge = b.roof == Roof::Gable;
    let start = if ridge { 0. } else { -d };
    let over = b.overhang;
    let left = -half - if b.left { over } else { 0. };
    let right = half + if b.right { over } else { 0. };
    let width = 2. * half;
    let count = (width / b.width).round() as usize;
    for side in [1., -1.] {
        if side < 0. && !ridge {
            break;
        }
        let run = d - start;
        let rot = Quat::from_rotation_x(side * rise.atan2(run));
        let span = rise.hypot(run);
        let rows = (span / 0.38).ceil() as usize;
        let step = span / rows as f32;
        let point = |x, h, t| vec3(x, rise, side * start) + rot * vec3(0., h, side * t);
        for i in 0..rows {
            let t = step * (i as f32 + 0.5);
            // Alternate the seams and bevel the courses with a slight overlap.
            let mut x = left;
            let unit = b.width / 3.;
            while x < right - 0.001 {
                let w = if x == left && i % 2 == 1 {
                    unit * 0.5
                } else {
                    unit
                };
                let w = w.min(right - x);
                let length = step + if i + 1 == rows { over } else { 0.045 };
                m.block(
                    point(x + w * 0.5, 0.065, t + (length - step) * 0.5),
                    vec3(w, 0.13, length),
                    rot * Quat::from_rotation_x(-side * 0.085),
                    r.pick(&[0x974937, 0xb35d39, 0xa75133, 0xc66c40, 0x9d5037]),
                    WOOD,
                );
                x += w;
            }
        }
        for i in 0..=count {
            let x = -half + b.width * i as f32;
            m.block(
                point(x, -0.025, (span + over) * 0.5),
                vec3(0.155, 0.135, span + over),
                rot,
                DARK,
                WOOD,
            );
            if i < count {
                let center = x + b.width * 0.5;
                plank(
                    m,
                    point(center, 0., span + over * 0.66),
                    vec3(b.width, 0.15, 0.13),
                    DARK,
                );
                if b.ends && b.roof == Roof::Shed {
                    plank(
                        m,
                        vec3(center, rise * 0.5, -d),
                        vec3(b.width, rise, 0.115),
                        0xb97342,
                    );
                }
            }
        }
        if b.ends && rise > 0. {
            for s in [-1., 1.] {
                if (s < 0. && !b.left) || (s > 0. && !b.right) {
                    continue;
                }
                let x = s * half;
                let n = (run / 0.25).ceil() as usize;
                for i in 0..n {
                    let a = i as f32 / n as f32;
                    let z = side * (start + run * a);
                    let h = (1. - a) * rise;
                    let end = z + side * run / n as f32;
                    m.face(
                        [
                            vec3(x, 0., z),
                            vec3(x, h, z),
                            vec3(x, (h - rise / n as f32).max(0.), end),
                            vec3(x, 0., end),
                        ],
                        Vec3::X * s,
                        rgb(r.pick(CEDAR)),
                        WOOD,
                    );
                }
            }
        }
    }
    for i in 0..count {
        let x = -half + (i as f32 + 0.5) * b.width;
        plank(
            m,
            vec3(x, rise + 0.102, start),
            vec3(b.width, 0.167, 0.24),
            DARK,
        );
    }
}

fn tent(m: &mut Batch) {
    let cloth = 0xeaa342;
    let seam = 0xffdb88;
    let edge = 0xb2522d;
    for s in [-1., 1.] {
        let peak = vec3(0., 2.01, 0.);
        let toe = vec3(s * 1.25, 0., 0.);
        let normal = vec3(s * 2.01, 1.25, 0.).normalize();
        for (z0, z1, color) in [
            (-1.3, -1.16, edge),
            (-1.16, -0.76, cloth),
            (-0.76, -0.68, seam),
            (-0.68, 0.69, cloth),
            (0.69, 0.77, seam),
            (0.77, 1.16, cloth),
            (1.16, 1.3, edge),
        ] {
            let a = Vec3::Z * z0;
            let b = Vec3::Z * z1;
            m.face(
                [toe + a, peak + a, peak + b, toe + b],
                normal,
                rgb(color),
                CANVAS,
            );
        }
        let front = Vec3::Z * 1.18;
        m.tri(
            [peak + front, toe + front, vec3(s * 0.74, 0., 1.18)],
            Vec3::Z,
            rgb(0xf5bd62),
            CANVAS,
            [0.; 3],
        );
        m.tri(
            [peak - front, toe - front, -front],
            -Vec3::Z,
            rgb(0xa85932),
            CANVAS,
            [0.; 3],
        );
        m.tri(
            [
                peak + front,
                vec3(s * 0.74, 0., 1.18),
                vec3(s * 0.72, 0.76, 1.29),
            ],
            Vec3::Z,
            rgb(0xc76631),
            CANVAS,
            [0.; 3],
        );
        for z in [-1.22, 1.22] {
            let stake = vec3(s * 1.58, 0., z);
            m.tube(
                stake - Vec3::Y * 0.12,
                stake + Vec3::Y * 0.24,
                [0.046; 2],
                DARK,
                WOOD,
                6,
            );
            m.tube(
                vec3(s * 0.58, 1.11, z),
                stake + Vec3::Y * 0.19,
                [0.018; 2],
                seam,
                SOLID,
                5,
            );
            m.tube(
                vec3(s * 1.17, -0.1, z),
                vec3(-s * 0.083, 2.16, z),
                [0.046; 2],
                DARK,
                WOOD,
                6,
            );
        }
    }
    m.tube(
        vec3(0., 2.035, -1.47),
        vec3(0., 2.035, 1.47),
        [0.065; 2],
        DARK,
        WOOD,
        7,
    );
    plank(m, vec3(0., 0.033, 0.), vec3(2.42, 0.085, 2.45), 0x6a3c35);
    m.block(
        vec3(0.22, 0.12, 0.03),
        vec3(0.76, 0.14, 1.8),
        Quat::IDENTITY,
        0x337777,
        SOLID,
    );
    m.oval(
        vec3(0.22, 0.22, -0.62),
        vec3(0.35, 0.109, 0.22),
        0xffedb5,
        SOLID,
    );
}

fn log(m: &mut Batch, center: Vec3, half: f32, radius: f32, angle: f32) {
    let axis = Quat::from_rotation_y(angle) * Vec3::X;
    let end = axis * half;
    m.tube(center - end, center + end, [radius; 2], 0x773d29, WOOD, 10);
    for s in [-1., 1.] {
        for (i, color) in [HONEY, 0xa15a35, 0xe49d55, 0xbb713c]
            .into_iter()
            .enumerate()
        {
            let a = center + axis * s * (half + i as f32 * 0.005);
            m.tube(
                a,
                a + axis * s * 0.005,
                [radius * (0.83 - i as f32 * 0.214); 2],
                color,
                SOLID,
                10,
            );
        }
    }
    if radius > 0.2 {
        let p = center - axis * 0.48;
        m.tube(p, p + vec3(-0.11, 0.21, 0.19), [0.11, 0.076], DARK, WOOD, 7);
        for i in 0..7 {
            let (y, z) = (i as f32 * TAU / 7.).sin_cos();
            let p = center + vec3(0., y, z) * radius * 0.93;
            m.tube(
                p - axis * 0.91,
                p + axis * 0.9,
                [0.028, 0.024],
                0x914929,
                WOOD,
                5,
            );
        }
    }
}

fn fire(m: &mut Batch, lit: bool, r: &mut Rng) {
    m.tube(
        -Vec3::Y * 0.07,
        Vec3::Y * 0.072,
        [0.61, 0.56],
        0x483036,
        SOLID,
        13,
    );
    for i in 0..11 {
        let dir = Vec2::from_angle(i as f32 * TAU / 11.);
        let color = r.pick(&[0x797581, 0x9a8f8c, 0x6b666d, 0x918989]);
        m.ellipsoid(
            at(dir * 0.59, 0.085),
            vec3(0.183, r.range(0.13, 0.215), 0.18),
            rgb(color),
            SOLID,
            6,
            4,
        );
    }
    for i in 0..3 {
        log(
            m,
            Vec3::Y * (0.144 + i as f32 * 0.075),
            0.48,
            0.092,
            i as f32 * 1.07,
        );
    }
    if !lit {
        return;
    }
    for i in 0..8 {
        let d = Vec2::from_angle(i as f32 * TAU / 7.);
        let center = i == 7;
        let a = at(d * if center { 0. } else { 0.22 }, 0.26);
        let b = a + Vec3::Y * if center { 0.95 } else { r.range(0.38, 0.72) } - at(d * 0.094, 0.);
        let mid = a.lerp(b, 0.31) + at(d * 0.079, 0.);
        let width = if center { 0.205 } else { 0.135 };
        let col = if center {
            0xffde41
        } else {
            r.pick(&[0xff7025, 0xff9831, 0xff4a17])
        };
        m.tube(a, mid, [width * 0.81, width], col, FLAME, 6);
        m.tube(mid, b, [width, 0.007], col, FLAME, 6);
    }
    for i in 0..12 {
        let p = at(r.disc(0.38), 0.48);
        let phase = i as f32 / 12.;
        let u = Vec3::X * r.range(0.013, 0.033);
        let v = vec3(0., 0.037, -0.027);
        let ids = [-u - v, u - v, u + v, -u + v]
            .map(|d| m.vertex(p + d, Vec3::Y, rgb(0xffcc48), EMBER, phase));
        m.quad(ids[0], ids[1], ids[2], ids[3]);
    }
}
