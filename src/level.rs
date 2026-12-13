use crate::{
    land, script,
    terrain::{Field, Surface},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const SWING_CENTER: Vec2 = vec2(2.185, 0.32);
const SWING_HALF_SIZE: Vec2 = vec2(0.88, 0.53);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Kind {
    Traveler,
    Oak,
    Pine,
    Rock,
    Mushroom,
    Sign,
    Bridge,
    Spark,
    Cube,
    Particles,
    Imported(usize),
}

pub const PALETTE: [Kind; 10] = [
    Kind::Traveler,
    Kind::Oak,
    Kind::Pine,
    Kind::Rock,
    Kind::Mushroom,
    Kind::Sign,
    Kind::Bridge,
    Kind::Spark,
    Kind::Cube,
    Kind::Particles,
];

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Traveler => "Traveler",
            Self::Oak => "Old oak",
            Self::Pine => "Pine",
            Self::Rock => "Boulder",
            Self::Mushroom => "Mushroom",
            Self::Bridge => "Bridge",
            Self::Sign => "Signpost",
            Self::Spark => "Spark",
            Self::Cube => "Block",
            Self::Particles => "Particles",
            Self::Imported(_) => "Imported",
        }
    }

    // Half-width, height and depth for viewport picking.
    pub fn bounds(self, level: &Level) -> Vec3 {
        match self {
            Self::Traveler => vec3(0.54, 2., 0.5),
            Self::Oak => vec3(4.8, 8.5, 2.7),
            Self::Pine => vec3(1.34, 4.5, 1.34),
            Self::Rock => vec3(1., 1., 0.85),
            Self::Mushroom => vec3(0.5, 1., 0.5),
            Self::Sign => vec3(0.6, 1.35, 0.12),
            Self::Bridge => vec3(2.46, 0.98, 1.12),
            Self::Spark => vec3(0.38, 1.32, 0.29),
            Self::Particles => vec3(0.9, 2.2, 0.9),
            Self::Cube => vec3(0.5, 1., 0.5),
            Self::Imported(i) => level.assets[i].bounds,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Role {
    Scenery,
    Player,
    Pickup,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Effect {
    #[default]
    Fireflies,
    Petals,
    Rain,
}

// Keep settings when switching roles, including on objects from older levels.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct ObjectSettings {
    pub height: f32,
    pub tint: [u8; 3],
    pub cast_shadow: bool,
    pub particle_speed: u8,
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub face_movement: bool,
    pub bloom_on_completion: bool,
    pub pickup_radius: f32,
    pub bob_height: f32,
    pub message: String,
    pub message_radius: f32,
}

impl Default for ObjectSettings {
    fn default() -> Self {
        Self {
            height: 1.,
            tint: [255; 3],
            cast_shadow: true,
            particle_speed: 100,
            walk_speed: 3.75,
            sprint_speed: 6.5,
            face_movement: true,
            bloom_on_completion: false,
            pickup_radius: 0.87,
            bob_height: 0.13,
            message: String::new(),
            message_radius: 2.,
        }
    }
}

impl ObjectSettings {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }

    fn valid(&self) -> bool {
        (0.1..=5.).contains(&self.height)
            && self.particle_speed <= 200
            && (0.1..=20.).contains(&self.walk_speed)
            && (0.1..=20.).contains(&self.sprint_speed)
            && (0.1..=10.).contains(&self.pickup_radius)
            && (0.0..=2.).contains(&self.bob_height)
            && self.message.chars().count() <= 160
            && (0.1..=10.).contains(&self.message_radius)
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Object {
    pub name: String,
    pub kind: Kind,
    pub role: Role,
    pub position: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    pub radius: f32,
    pub visible: bool,
    #[serde(default, skip_serializing_if = "ObjectSettings::is_default")]
    pub settings: ObjectSettings,
    #[serde(default)]
    pub effect: Effect,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub extensions: u8,
}
impl Object {
    pub fn new(kind: Kind, at: Vec2) -> Self {
        let radius = match kind {
            Kind::Oak => 1.,
            Kind::Pine => 0.34,
            Kind::Rock => 0.94,
            Kind::Sign => 0.24,
            Kind::Cube => 0.53,
            _ => 0.,
        };
        let role = match kind {
            Kind::Traveler => Role::Player,
            Kind::Spark => Role::Pickup,
            _ => Role::Scenery,
        };
        Self {
            name: kind.label().into(),
            kind,
            role,
            position: [at.x, 0., at.y],
            yaw: 0.,
            scale: 1.,
            radius,
            visible: true,
            settings: ObjectSettings::default(),
            effect: Effect::default(),
            script: String::new(),
            extensions: 0,
        }
    }
    pub fn pos(&self) -> Vec2 {
        vec2(self.position[0], self.position[2])
    }
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.position.into())
            .with_rotation(Quat::from_rotation_y(self.yaw.to_radians()))
            .with_scale(vec3(1., self.settings.height, 1.) * self.scale)
    }
    pub fn extra_half(&self) -> f32 {
        self.extensions as f32
            * match self.kind {
                Kind::Bridge => 0.7,
                Kind::Rock => 0.725,
                Kind::Cube => 0.5,
                _ => 0.,
            }
    }
    pub fn pickup_range(&self) -> f32 {
        self.settings.pickup_radius * self.scale
    }
    pub fn bob_offset(&self, time: f32, index: usize) -> f32 {
        if self.role == Role::Pickup {
            self.settings.bob_height * (time * 2.7 + index as f32).sin()
        } else {
            0.
        }
    }
    pub fn blocking_range(&self) -> f32 {
        if self.radius > 0. {
            self.radius * self.scale + 0.22 // Allow room for the player.
        } else {
            0.
        }
    }
    pub fn hint_range(&self) -> f32 {
        if self.role == Role::Scenery && !self.settings.message.trim().is_empty() {
            self.settings.message_radius
        } else {
            0.
        }
    }
    fn distance_sq(&self, p: Vec2) -> f32 {
        let local = Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos());
        let dx = (local.x.abs() - self.extra_half() * self.scale).max(0.);
        dx * dx + local.y * local.y
    }
    fn swing_depth(&self, p: Vec2) -> f32 {
        let local = Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos()) / self.scale;
        (SWING_HALF_SIZE - (local - SWING_CENTER).abs()).min_element()
    }
    fn deck(&self, p: Vec2) -> Option<f32> {
        if self.kind != Kind::Bridge || self.role != Role::Scenery || !self.visible {
            return None;
        }
        let local = Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos()) / self.scale;
        (local.x.abs() < 2.4 + self.extra_half() && local.y.abs() < 0.86).then(|| {
            self.position[1]
                + self.scale
                    * self.settings.height
                    * land::bridge_height(local.x * 2.4 / (2.4 + self.extra_half()) + 6.2)
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Terrain {
    Flat,
    Creek,
    Meadow,
    Studio,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Light {
    Day,
    Sunset,
    Night,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct AssetFile {
    pub name: String,
    pub format: String,
    pub data: Arc<str>,
    #[serde(skip)]
    pub mesh: Handle<Mesh>,
    #[serde(skip)]
    pub bounds: Vec3,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Level {
    pub version: u8,
    pub name: String,
    pub terrain: Terrain,
    #[serde(default, skip_serializing_if = "Field::pristine")]
    pub field: Arc<Field>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub script: String,
    pub light: Light,
    pub beams: f32,
    pub wind: f32,
    pub haze: f32,
    pub objects: Vec<Object>,
    pub assets: Vec<Arc<AssetFile>>,
}

impl Level {
    pub fn empty() -> Self {
        Self {
            version: 1,
            name: "Untitled".into(),
            terrain: Terrain::Flat,
            field: Arc::default(),
            script: String::new(),
            light: Light::Day,
            beams: 1.,
            wind: 1.,
            haze: 1.,
            objects: vec![],
            assets: vec![],
        }
    }
    pub fn demo() -> Self {
        let mut level = Self {
            name: "Willow Creek".into(),
            terrain: Terrain::Creek,
            ..Self::empty()
        };
        let mut add = |kind, at, scale| {
            level.objects.push(Object {
                scale,
                ..Object::new(kind, at)
            })
        };
        add(Kind::Traveler, vec2(0., 2.1), 1.);
        add(Kind::Oak, land::TREE, 1.);
        add(Kind::Bridge, vec2(6.2, land::BRIDGE_Z), 1.);
        add(Kind::Sign, land::SIGN, 1.);
        for p in [
            vec2(3.84, 1.91),
            vec2(-5.4, 6.6),
            vec2(1.66, -6.55),
            vec2(12., 2.25),
        ] {
            add(Kind::Spark, p, 1.);
        }
        for &(p, r) in land::ROCKS {
            add(Kind::Rock, p, r);
        }
        level
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.script.len() > script::MAX_BYTES {
            return Err("Script exceeds 64 KiB".into());
        }
        if self.version != 1
            || self.objects.len() > 10000
            || self.assets.len() > 256
            || !self.field.valid()
            || self.name.len() > 512
            || ![self.wind, self.beams, self.haze]
                .iter()
                .all(|v| (0.0..=2.0).contains(v))
        {
            return Err("Invalid or unsupported level settings".into());
        }
        for o in &self.objects {
            if !o.settings.valid() {
                return Err(format!("Invalid settings for {}", o.name));
            }
            if o.script.len() > script::MAX_BYTES {
                return Err("Object script exceeds 64 KiB".into());
            }
            if o.extensions > 12
                || matches!(o.kind,Kind::Imported(i) if i>=self.assets.len())
                || o.name.len() > 512
                || !(0.05..=10.).contains(&o.scale)
                || !(0.0..=10.).contains(&o.radius)
                || o.yaw.abs() > 360.
                || o.pos().abs().cmpgt(land::LIMIT).any()
                || o.position.iter().any(|v| !v.is_finite() || v.abs() > 1000.)
            {
                return Err("Invalid object transform or missing mesh".into());
            }
        }
        Ok(())
    }
    pub fn height(&self, p: Vec2) -> f32 {
        if self.terrain == Terrain::Flat {
            self.field.height(p)
        } else {
            0.
        }
    }
    pub fn surface(&self, p: Vec2) -> Surface {
        match self.terrain {
            Terrain::Flat => self.field.surface(p),
            Terrain::Creek if land::bank_distance(p) < 0.24 => Surface::Water,
            _ => Surface::Ground,
        }
    }
    pub fn player(&self) -> Option<usize> {
        self.objects
            .iter()
            .position(|o| o.visible && o.role == Role::Player)
    }
}

// The play snapshot is immutable. Index every touched half-unit cell once
// and visit only nearby footprints during movement and pickup checks.
struct SpatialGrid {
    width: usize,
    cells: Vec<Vec<u16>>,
    max_step: f32,
}

impl SpatialGrid {
    fn cell(p: Vec2) -> UVec2 {
        ((p.clamp(-land::LIMIT, land::LIMIT) + land::LIMIT) * 2.).as_uvec2()
    }
    fn build(level: &Level, player: usize) -> Self {
        let size = Self::cell(land::LIMIT) + UVec2::ONE;
        let width = size.x as usize;
        let mut max_step = 0.075_f32;
        let mut cells = vec![Vec::new(); (size.x * size.y) as usize];
        for (i, o) in level.objects.iter().enumerate() {
            if i == player || !o.visible {
                continue;
            }
            let mut radius = o.hint_range();
            if o.role == Role::Pickup {
                radius = o.pickup_range();
                max_step = max_step.min(radius);
            } else {
                if o.kind == Kind::Bridge {
                    radius = radius.max(2.56 * o.scale);
                }
                if o.kind == Kind::Oak && o.radius > 0. {
                    radius = radius.max((SWING_CENTER + SWING_HALF_SIZE).length() * o.scale);
                }
                radius = radius.max(o.blocking_range());
            }
            if radius == 0. {
                continue;
            }
            let radius = radius + o.extra_half() * o.scale;
            let lo = Self::cell(o.pos() - Vec2::splat(radius));
            let hi = Self::cell(o.pos() + Vec2::splat(radius));
            for z in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    cells[z as usize * width + x as usize].push(i as u16);
                }
            }
        }
        Self {
            width,
            cells,
            max_step,
        }
    }
    fn near(&self, p: Vec2) -> impl Iterator<Item = usize> + '_ {
        let c = Self::cell(p);
        self.cells[c.y as usize * self.width + c.x as usize]
            .iter()
            .map(|&i| i as usize)
    }
}

impl Object {
    pub fn blocks(&self, from: Vec2, to: Vec2) -> bool {
        if !self.visible || self.role == Role::Pickup || self.radius == 0. {
            return false;
        }
        let distance = self.distance_sq(to);
        (distance < self.blocking_range().powi(2) && distance < self.distance_sq(from))
            || (self.kind == Kind::Oak && self.swing_depth(to) > self.swing_depth(from).max(0.))
    }
}

pub struct Play {
    grid: SpatialGrid,
    pub player: usize,
    pub pos: Vec2,
    pub yaw: f32,
    picked_at: Vec<Option<f32>>,
    elapsed: f32,
    completed_at: Option<f32>,
    pub score: usize,
    pub total: usize,
    pub stride: f32,
    pub walking: bool,
    pub script: Option<script::Runtime>,
    pub script_error: Option<String>,
    pub message: String,
    pickup_notice: Option<(usize, f32)>,
    nearby_hint: Option<usize>,
    pub lift: f32,
    pub hidden: Vec<bool>,
}
impl Play {
    pub fn start(level: &Level) -> Option<Self> {
        let player = level.player()?;
        let hero = &level.objects[player];
        let (script, script_error) = match script::Runtime::new(level) {
            Ok(runtime) => (runtime, None),
            Err(err) => (None, Some(err.to_string())),
        };
        Some(Self {
            script,
            script_error,
            message: String::new(),
            pickup_notice: None,
            nearby_hint: None,
            lift: 0.,
            hidden: vec![false; level.objects.len()],
            grid: SpatialGrid::build(level, player),
            player,
            pos: hero.pos(),
            yaw: hero.yaw.to_radians(),
            picked_at: vec![None; level.objects.len()],
            elapsed: 0.,
            completed_at: None,
            score: 0,
            total: level
                .objects
                .iter()
                .filter(|o| o.visible && o.role == Role::Pickup)
                .count(),
            stride: 0.,
            walking: false,
        })
    }
    pub fn deck_height(&self, level: &Level, p: Vec2) -> Option<f32> {
        self.grid
            .near(p)
            .filter(|&i| !self.hidden[i])
            .find_map(|i| {
                let o = &level.objects[i];
                o.deck(p).map(|height| height + level.height(o.pos()))
            })
    }
    pub fn blocked(&self, level: &Level, from: Vec2, to: Vec2) -> bool {
        self.grid
            .near(to)
            .any(|i| !self.hidden[i] && level.objects[i].blocks(from, to))
    }
    pub fn update(&mut self, level: &Level, input: script::Input) {
        self.elapsed += input.dt;
        let mut speed = 1.;
        if let Some(runtime) = self.script.take() {
            match runtime.tick(level, self, input) {
                Ok(multiplier) => {
                    speed = multiplier;
                    self.script = Some(runtime);
                }
                Err(err) => {
                    self.script_error = Some(err.to_string());
                    self.lift = 0.;
                    self.hidden.fill(false);
                }
            }
        }
        if let Some((_, remaining)) = &mut self.pickup_notice {
            *remaining -= input.dt;
            if *remaining <= 0. {
                self.pickup_notice = None;
            }
        }
        let settings = &level.objects[self.player].settings;
        let base = if input.sprint {
            settings.sprint_speed
        } else {
            settings.walk_speed
        };
        self.walk(level, input.dir * base * speed * input.dt);
    }
    pub fn pickup_age(&self, index: usize) -> Option<f32> {
        self.picked_at[index].map(|time| self.elapsed - time)
    }
    pub fn completion_growth(&self) -> Option<f32> {
        self.completed_at
            .map(|time| ((self.elapsed - time) * 2.2).clamp(0.001, 1.))
    }
    pub fn hud_message<'a>(&'a self, level: &'a Level) -> &'a str {
        if !self.message.is_empty() {
            return &self.message;
        }
        self.pickup_notice
            .map(|(i, _)| i)
            .or(self.nearby_hint)
            .map_or("", |i| level.objects[i].settings.message.as_str())
    }
    pub fn walk(&mut self, level: &Level, step: Vec2) {
        let start = self.pos;
        // Check the whole path so sprinting through a small pickup still collects it.
        let steps = (step.length() / self.grid.max_step).ceil();
        self.collect(level);
        for _ in 0..steps as usize {
            for axis in [Vec2::X, Vec2::Y] {
                let p = self.pos + step * axis / steps;
                if p.abs().cmpgt(land::LIMIT).any() {
                    continue;
                }
                if level.surface(p) == Surface::Water && self.deck_height(level, p).is_none() {
                    continue;
                }
                if self.blocked(level, self.pos, p) {
                    continue;
                }
                self.pos = p;
            }
            self.collect(level);
        }
        let length = self.pos.distance(start);
        self.walking = length > 1e-5;
        if self.walking {
            self.stride += length * 5.7;
            if level.objects[self.player].settings.face_movement {
                self.yaw = step.x.atan2(step.y);
            }
        }
        self.nearby_hint = None;
        let mut closest = f32::INFINITY;
        for i in self.grid.near(self.pos) {
            let o = &level.objects[i];
            let range = o.hint_range();
            if self.hidden[i] || range == 0. {
                continue;
            }
            let distance = o.distance_sq(self.pos);
            if distance < closest && distance < range.powi(2) {
                closest = distance;
                self.nearby_hint = Some(i);
            }
        }
    }
    fn collect(&mut self, level: &Level) {
        for i in self.grid.near(self.pos) {
            let o = &level.objects[i];
            if o.role == Role::Pickup
                && !self.hidden[i]
                && self.picked_at[i].is_none()
                && o.distance_sq(self.pos) < o.pickup_range().powi(2)
            {
                self.picked_at[i] = Some(self.elapsed);
                self.score += 1;
                if self.score == self.total {
                    self.completed_at = Some(self.elapsed);
                }
                if !o.settings.message.trim().is_empty() {
                    self.pickup_notice = Some((i, 2.));
                }
            }
        }
    }
}
