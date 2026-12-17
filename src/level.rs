use crate::{
    land,
    screens::{Phase, Screens},
    script,
    sound::{Request, Sound},
    terrain::{Falls, Field, Surface},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

mod checkpoint;
pub use checkpoint::Checkpoint;

const SWING_CENTER: Vec2 = vec2(2.185, 0.32);
const SWING_HALF_SIZE: Vec2 = vec2(0.88, 0.53);

/// A copy-on-write value. Copies of a level for undo, saving, recovery and play share every
/// object that has not changed since, instead of each holding its own copy, and comparing two
/// copies skips the objects they share. Changing an object through `DerefMut` copies only that
/// object, and only while another copy still holds it.
#[derive(Clone, Default)]
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}

impl<T> From<T> for Shared<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<T> std::ops::Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> std::ops::DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl<T: PartialEq> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: Serialize> Serialize for Shared<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Shared<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Species {
    Birch,
    Maple,
    Willow,
    Cypress,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Kind {
    Traveler,
    Oak,
    Pine,
    Tree(Species),
    DeadTree(Species),
    Rock,
    RiverRock,
    Sandstone,
    Basalt,
    Crag,
    Cobbles,
    Mushroom,
    Cattails,
    Lavender,
    BerryBush,
    Stump,
    Sign,
    Bridge,
    Cave,
    Overhang,
    Path,
    Waterfall,
    Spark,
    Cube,
    Particles,
    Wall,
    WindowWall,
    Door,
    Roof,
    Fence,
    Tent,
    Campfire,
    CampLog,
    Firewood,
    Pillar,
    Statue,
    Shrine,
    Windmill,
    Gravestone,
    StoneWall,
    BrickWall,
    Stairs,
    WindowBox,
    Well,
    Bench,
    Table,
    Barrel,
    Crate,
    Lantern,
    StreetLamp,
    MarketStall,
    Cart,
    TallGrass,
    Fern,
    Sunflower,
    Pumpkin,
    Crops,
    Cactus,
    Palm,
    AutumnTree,
    BlossomTree,
    Swing,
    PicnicCloth,
    Fountain,
    Lighthouse,
    Boat,
    Dock,
    Pier,
    PondBridge,
    Imported(usize),
}

pub const PALETTE: [Kind; 75] = [
    Kind::Traveler,
    Kind::Oak,
    Kind::Pine,
    Kind::Rock,
    Kind::Mushroom,
    Kind::Cattails,
    Kind::Lavender,
    Kind::BerryBush,
    Kind::Stump,
    Kind::Sign,
    Kind::Bridge,
    Kind::Cave,
    Kind::Overhang,
    Kind::Path,
    Kind::Waterfall,
    Kind::Spark,
    Kind::Cube,
    Kind::Particles,
    Kind::Tree(Species::Birch),
    Kind::Tree(Species::Maple),
    Kind::Tree(Species::Willow),
    Kind::Tree(Species::Cypress),
    Kind::DeadTree(Species::Birch),
    Kind::DeadTree(Species::Maple),
    Kind::DeadTree(Species::Willow),
    Kind::DeadTree(Species::Cypress),
    Kind::RiverRock,
    Kind::Sandstone,
    Kind::Basalt,
    Kind::Crag,
    Kind::Cobbles,
    Kind::Wall,
    Kind::WindowWall,
    Kind::Door,
    Kind::Roof,
    Kind::Fence,
    Kind::Tent,
    Kind::Campfire,
    Kind::CampLog,
    Kind::Firewood,
    Kind::Pillar,
    Kind::Statue,
    Kind::Shrine,
    Kind::Windmill,
    Kind::Gravestone,
    Kind::StoneWall,
    Kind::BrickWall,
    Kind::Stairs,
    Kind::WindowBox,
    Kind::Well,
    Kind::Bench,
    Kind::Table,
    Kind::Barrel,
    Kind::Crate,
    Kind::Lantern,
    Kind::StreetLamp,
    Kind::MarketStall,
    Kind::Cart,
    Kind::TallGrass,
    Kind::Fern,
    Kind::Sunflower,
    Kind::Pumpkin,
    Kind::Crops,
    Kind::Cactus,
    Kind::Palm,
    Kind::AutumnTree,
    Kind::BlossomTree,
    Kind::Swing,
    Kind::PicnicCloth,
    Kind::Fountain,
    Kind::Lighthouse,
    Kind::Boat,
    Kind::Dock,
    Kind::Pier,
    Kind::PondBridge,
];

impl Kind {
    pub fn modular(self) -> bool {
        matches!(
            self,
            Self::Wall
                | Self::WindowWall
                | Self::Roof
                | Self::Fence
                | Self::StoneWall
                | Self::BrickWall
                | Self::Stairs
                | Self::WindowBox
                | Self::Bench
                | Self::Table
                | Self::MarketStall
                | Self::Crops
                | Self::Swing
                | Self::Pier
                | Self::PondBridge
        )
    }

    pub fn building(self) -> bool {
        self.modular() || self == Self::Door
    }

    pub fn is_camp(self) -> bool {
        matches!(
            self,
            Self::Wall
                | Self::WindowWall
                | Self::Door
                | Self::Roof
                | Self::Fence
                | Self::Tent
                | Self::Campfire
                | Self::CampLog
                | Self::Firewood
        )
    }

    pub fn is_village(self) -> bool {
        matches!(
            self,
            Self::StoneWall
                | Self::BrickWall
                | Self::Stairs
                | Self::WindowBox
                | Self::Well
                | Self::Bench
                | Self::Table
                | Self::Barrel
                | Self::Crate
                | Self::Lantern
                | Self::StreetLamp
                | Self::MarketStall
                | Self::Cart
                | Self::Swing
                | Self::PicnicCloth
        )
    }

    pub fn is_landmark(self) -> bool {
        matches!(
            self,
            Self::Pillar
                | Self::Statue
                | Self::Shrine
                | Self::Windmill
                | Self::Gravestone
                | Self::Fountain
                | Self::Lighthouse
        )
    }

    pub fn is_waterside(self) -> bool {
        matches!(
            self,
            Self::Boat | Self::Dock | Self::Pier | Self::PondBridge
        )
    }

    pub fn is_tree(self) -> bool {
        matches!(
            self,
            Self::Oak
                | Self::Pine
                | Self::Tree(_)
                | Self::DeadTree(_)
                | Self::Palm
                | Self::AutumnTree
                | Self::BlossomTree
        )
    }

    pub fn is_plant(self) -> bool {
        matches!(
            self,
            Self::Mushroom
                | Self::Cattails
                | Self::Lavender
                | Self::BerryBush
                | Self::TallGrass
                | Self::Fern
                | Self::Sunflower
                | Self::Pumpkin
                | Self::Crops
                | Self::Cactus
        )
    }

    /// Scenery that is refitted to painted ground, water, sand and snow.
    pub fn grounded(self) -> bool {
        self.is_camp()
            || self.is_village()
            || self.is_landmark()
            || self.is_waterside()
            || matches!(self, Self::Pumpkin | Self::Crops)
    }

    /// Objects with a Lit setting. Lamps light their surroundings like fires.
    pub fn lights(self) -> bool {
        matches!(
            self,
            Self::Campfire
                | Self::Lantern
                | Self::StreetLamp
                | Self::Shrine
                | Self::Dock
                | Self::Lighthouse
        )
    }

    pub fn is_rock(self) -> bool {
        matches!(
            self,
            Self::Rock
                | Self::RiverRock
                | Self::Sandstone
                | Self::Basalt
                | Self::Crag
                | Self::Cobbles
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Traveler => "Traveler",
            Self::Oak => "Old oak",
            Self::Pine => "Pine",
            Self::Tree(Species::Birch) => "Birch",
            Self::Tree(Species::Maple) => "Maple",
            Self::Tree(Species::Willow) => "Willow",
            Self::Tree(Species::Cypress) => "Cypress",
            Self::DeadTree(Species::Birch) => "Dead birch",
            Self::DeadTree(Species::Maple) => "Dead maple",
            Self::DeadTree(Species::Willow) => "Dead willow",
            Self::DeadTree(Species::Cypress) => "Dead cypress",
            Self::Rock => "Boulder",
            Self::RiverRock => "River rock",
            Self::Sandstone => "Sandstone",
            Self::Basalt => "Basalt",
            Self::Crag => "Crag",
            Self::Cobbles => "Cobbles",
            Self::Mushroom => "Mushroom",
            Self::Cattails => "Cattails",
            Self::Lavender => "Lavender",
            Self::BerryBush => "Berry bush",
            Self::Stump => "Stump",
            Self::Bridge => "Bridge",
            Self::Cave => "Cave",
            Self::Overhang => "Overhang",
            Self::Path => "High path",
            Self::Waterfall => "Waterfall",
            Self::Sign => "Signpost",
            Self::Spark => "Spark",
            Self::Cube => "Block",
            Self::Particles => "Particles",
            Self::Wall => "Wooden wall",
            Self::WindowWall => "Window wall",
            Self::Door => "Door",
            Self::Roof => "Wooden roof",
            Self::Fence => "Fence",
            Self::Tent => "Tent",
            Self::Campfire => "Campfire",
            Self::CampLog => "Camp log",
            Self::Firewood => "Firewood",
            Self::Pillar => "Ruined pillar",
            Self::Statue => "Statue",
            Self::Shrine => "Shrine",
            Self::Windmill => "Windmill",
            Self::Gravestone => "Gravestone",
            Self::StoneWall => "Stone wall",
            Self::BrickWall => "Brick wall",
            Self::Stairs => "Stairs",
            Self::WindowBox => "Window box",
            Self::Well => "Well",
            Self::Bench => "Bench",
            Self::Table => "Table",
            Self::Barrel => "Barrel",
            Self::Crate => "Crate",
            Self::Lantern => "Lantern",
            Self::StreetLamp => "Street lamp",
            Self::MarketStall => "Market stall",
            Self::Cart => "Cart",
            Self::TallGrass => "Tall grass",
            Self::Fern => "Fern",
            Self::Sunflower => "Sunflower",
            Self::Pumpkin => "Pumpkin",
            Self::Crops => "Crops",
            Self::Cactus => "Cactus",
            Self::Palm => "Palm",
            Self::AutumnTree => "Autumn tree",
            Self::BlossomTree => "Blossom tree",
            Self::Swing => "Swing",
            Self::PicnicCloth => "Picnic cloth",
            Self::Fountain => "Fountain",
            Self::Lighthouse => "Lighthouse",
            Self::Boat => "Boat",
            Self::Dock => "Dock",
            Self::Pier => "Pier",
            Self::PondBridge => "Pond bridge",
            Self::Imported(_) => "Imported",
        }
    }

    // Half-width, height and depth for viewport picking.
    pub fn bounds(self, level: &Level) -> Vec3 {
        match self {
            Self::Traveler => vec3(0.54, 2., 0.5),
            Self::Oak => vec3(4.8, 8.5, 2.7),
            Self::Pine => vec3(1.34, 4.5, 1.34),
            Self::Tree(species) | Self::DeadTree(species) => {
                let bare = matches!(self, Self::DeadTree(_));
                let (live, dead) = match species {
                    Species::Birch => ((1.65, 6.1), (1.22, 5.4)),
                    Species::Maple => ((2.68, 5.25), (1.95, 4.35)),
                    Species::Willow => ((2.88, 5.1), (2.28, 4.25)),
                    Species::Cypress => ((1.05, 6.75), (0.83, 6.25)),
                };
                let (width, height) = if bare { dead } else { live };
                vec3(width, height, width)
            }
            Self::Rock
            | Self::RiverRock
            | Self::Sandstone
            | Self::Basalt
            | Self::Crag
            | Self::Cobbles => crate::rocks::bounds(self),
            Self::Mushroom => vec3(0.5, 1., 0.5),
            Self::Cattails => vec3(0.55, 1.55, 0.55),
            Self::Lavender => vec3(0.5, 0.95, 0.5),
            Self::BerryBush => vec3(0.89, 1.05, 0.89),
            Self::Stump => vec3(0.7, 0.72, 0.7),
            Self::Sign => vec3(0.6, 1.35, 0.12),
            Self::Cave | Self::Overhang => vec3(2.54, 2.8, 1.58),
            Self::Path => vec3(3., 2.92, 0.87),
            Self::Waterfall => vec3(2.35, 3.32, 1.8),
            Self::Bridge => vec3(2.46, 0.98, 1.12),
            Self::Spark => vec3(0.38, 1.32, 0.29),
            Self::Particles => vec3(0.9, 2.2, 0.9),
            Self::Cube => vec3(0.5, 1., 0.5),
            Self::Wall | Self::WindowWall | Self::Door => vec3(1.11, 2.5, 0.21),
            Self::Roof => vec3(1.14, 1.45, 1.18),
            Self::Fence => vec3(1.11, 1.27, 0.15),
            Self::Tent => vec3(1.64, 2.19, 1.55),
            Self::Campfire => vec3(0.74, 1.25, 0.74),
            Self::CampLog => vec3(1., 0.52, 0.26),
            Self::Firewood => vec3(0.64, 0.59, 0.43),
            Self::Pillar
            | Self::Statue
            | Self::Shrine
            | Self::Windmill
            | Self::Gravestone
            | Self::StoneWall
            | Self::BrickWall
            | Self::Stairs
            | Self::WindowBox
            | Self::Well
            | Self::Bench
            | Self::Table
            | Self::Barrel
            | Self::Crate
            | Self::Lantern
            | Self::StreetLamp
            | Self::MarketStall
            | Self::Cart
            | Self::TallGrass
            | Self::Fern
            | Self::Sunflower
            | Self::Pumpkin
            | Self::Crops
            | Self::Cactus
            | Self::Palm
            | Self::AutumnTree
            | Self::BlossomTree
            | Self::Swing
            | Self::PicnicCloth
            | Self::Fountain
            | Self::Lighthouse
            | Self::Boat
            | Self::Dock
            | Self::Pier
            | Self::PondBridge => crate::village::bounds(self),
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

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Interaction {
    #[default]
    None,
    Checkpoint,
    Exit,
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
    pub interaction: Interaction,
    pub destination: String,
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
            interaction: Interaction::None,
            destination: String::new(),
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
            && self.destination.chars().count() <= 255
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
    #[serde(default, skip_serializing_if = "crate::camp::Build::is_default")]
    pub build: crate::camp::Build,
}
impl Object {
    pub fn new(kind: Kind, at: Vec2) -> Self {
        let radius = match kind {
            Kind::Oak => 1.,
            Kind::Pine => 0.34,
            Kind::Stump => 0.46,
            Kind::Tree(species) | Kind::DeadTree(species) => match species {
                Species::Birch => 0.23,
                Species::Maple => 0.39,
                Species::Willow => 0.51,
                Species::Cypress => 0.27,
            },
            Kind::Rock => 0.94,
            Kind::RiverRock => 0.83,
            Kind::Sandstone => 1.,
            Kind::Basalt => 0.82,
            Kind::Crag => 1.14,
            Kind::Cobbles => 0.51,
            Kind::Sign => 0.24,
            Kind::Cube => 0.53,
            Kind::Wall | Kind::WindowWall | Kind::Door | Kind::Fence => 0.12,
            Kind::Tent => 1.13,
            Kind::Campfire => 0.61,
            Kind::CampLog => 0.24,
            Kind::Firewood => 0.4,
            kind => crate::village::radius(kind),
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
            position: [at.x, if kind == Kind::Roof { 2.5 } else { 0. }, at.y],
            yaw: 0.,
            scale: 1.,
            radius,
            visible: true,
            settings: ObjectSettings::default(),
            effect: Effect::default(),
            script: String::new(),
            extensions: 0,
            build: default(),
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
                kind if kind.is_rock() => crate::rocks::spacing(kind) * 0.5,
                Kind::Cube => 0.5,
                k if k.modular() => self.build.width * 0.5,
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
        if self.role == Role::Scenery
            && (self.settings.interaction != Interaction::None
                || !self.settings.message.trim().is_empty())
        {
            self.settings.message_radius
        } else {
            0.
        }
    }
    pub fn contact_half(&self) -> f32 {
        match self.kind {
            k if k.building() => self.half_span(),
            Kind::CampLog => 0.79,
            Kind::Firewood => 0.25,
            Kind::Cart => crate::village::CART_REACH,
            Kind::Boat => crate::waterside::BOAT_REACH,
            _ => self.extra_half(),
        }
    }
    fn distance_sq(&self, p: Vec2) -> f32 {
        let local = Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos());
        let dx = (local.x.abs() - self.contact_half() * self.scale).max(0.);
        dx * dx + local.y * local.y
    }
    fn swing_depth(&self, p: Vec2) -> f32 {
        let local = Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos()) / self.scale;
        (SWING_HALF_SIZE - (local - SWING_CENTER).abs()).min_element()
    }
    fn local(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(self.yaw.to_radians()).rotate(p - self.pos()) / self.scale
    }
    fn deck(&self, p: Vec2) -> Option<f32> {
        if self.role != Role::Scenery || !self.visible {
            return None;
        }
        let local = self.local(p);
        let q = local.abs();
        let h = match self.kind {
            Kind::Stairs => crate::village::stair_height(local, self.half_span())?,
            Kind::Dock => crate::waterside::dock_height(local)?,
            Kind::Pier => crate::waterside::pier_height(local, self.half_span())?,
            Kind::PondBridge => {
                crate::waterside::bridge_height(self.build.span, local, self.half_span())?
            }
            Kind::Bridge if q.x < 2.4 + self.extra_half() && q.y < 0.86 => {
                land::bridge_height(q.x * 2.4 / (2.4 + self.extra_half()) + 6.2)
            }
            Kind::Path if q.x <= 3. && q.y <= 0.8 => path_height(q.x),
            Kind::Overhang | Kind::Cave if q.x <= 2. && q.y <= 1.3 => 2.4,
            _ => return None,
        };
        Some(self.position[1] + self.scale * self.settings.height * h)
    }
}

pub fn path_height(x: f32) -> f32 {
    (3. - x.abs()).clamp(0., 1.5) * 1.6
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

fn default_fireflies() -> bool {
    true
}

fn default_firefly_amount() -> u8 {
    100
}

fn default_lightning() -> f32 {
    1.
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
    #[serde(default)]
    pub rain: f32,
    #[serde(default)]
    pub snowfall: f32,
    #[serde(default)]
    pub fog: f32,
    #[serde(default)]
    pub storm: f32,
    #[serde(default = "default_lightning")]
    pub lightning: f32,
    pub haze: f32,
    #[serde(default = "default_fireflies")]
    pub fireflies: bool,
    #[serde(default = "default_firefly_amount")]
    pub firefly_amount: u8,
    #[serde(default)]
    pub screens: Screens,
    #[serde(default)]
    pub sound: Sound,
    pub objects: Vec<Shared<Object>>,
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
            rain: 0.,
            snowfall: 0.,
            fog: 0.,
            storm: 0.,
            lightning: default_lightning(),
            haze: 1.,
            fireflies: default_fireflies(),
            firefly_amount: default_firefly_amount(),
            screens: Screens::default(),
            sound: Sound::default(),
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
            level.objects.push(
                Object {
                    scale,
                    ..Object::new(kind, at)
                }
                .into(),
            )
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
        add(Kind::Cattails, vec2(5.75, 1.00), 1.00);
        add(Kind::Cattails, vec2(5.96, 1.65), 0.72);
        add(Kind::Cattails, vec2(8.35, 4.00), 0.90);
        add(Kind::Cattails, vec2(5.08, 5.00), 0.85);
        add(Kind::Cattails, vec2(8.46, -4.50), 1.00);
        add(Kind::Lavender, vec2(-2.00, 2.00), 0.95);
        add(Kind::Lavender, vec2(-2.62, 2.38), 0.68);
        add(Kind::Lavender, vec2(2.80, 5.90), 1.10);
        add(Kind::Lavender, vec2(10.94, 3.54), 0.80);
        add(Kind::Lavender, vec2(-7.20, -4.95), 1.00);
        add(Kind::BerryBush, vec2(-6.22, 0.96), 1.00);
        add(Kind::BerryBush, vec2(-8.50, 3.40), 0.77);
        add(Kind::BerryBush, vec2(11.00, -5.10), 0.94);
        add(Kind::BerryBush, vec2(1.00, -4.00), 0.79);
        add(Kind::Stump, vec2(-9.60, -1.60), 1.00);
        add(Kind::Stump, vec2(11.80, 5.40), 0.83);
        add(Kind::Mushroom, vec2(-9.03, -1.30), 0.50);
        add(Kind::Mushroom, vec2(-8.80, -1.70), 0.36);
        add(Kind::Mushroom, vec2(-5.79, 1.60), 0.42);
        level
    }
    pub fn validate(&self) -> Result<(), String> {
        self.screens.validate()?;
        self.sound.validate()?;
        if self.script.len() > script::MAX_BYTES {
            return Err("Script exceeds 64 KiB".into());
        }
        if self.version != 1
            || self.firefly_amount > 200
            || self.objects.len() > 10000
            || self.assets.len() > 256
            || !self.field.valid()
            || self.name.len() > 512
            || ![
                self.wind,
                self.rain,
                self.snowfall,
                self.fog,
                self.storm,
                self.lightning,
                self.beams,
                self.haze,
            ]
            .iter()
            .all(|v| (0.0..=2.0).contains(v))
        {
            return Err("Invalid or unsupported level settings".into());
        }
        for o in &self.objects {
            if !o.settings.valid() || !o.build.valid() {
                return Err(format!("Invalid settings for {}", o.name));
            }
            if o.script.len() > script::MAX_BYTES {
                return Err("Object script exceeds 64 KiB".into());
            }
            if o.extensions > 12
                || (o.kind.grounded() && !o.kind.modular() && o.extensions != 0)
                || matches!(o.kind,Kind::Imported(i) if i>=self.assets.len())
                || o.name.len() > 512
                || !(0.05..=10.).contains(&o.scale)
                || !(0.0..=10.).contains(&o.radius)
                || o.yaw.abs() > 360.
                || o.pos().abs().cmpgt(self.field.limit()).any()
                || o.position.iter().any(|v| !v.is_finite() || v.abs() > 1000.)
            {
                return Err("Invalid object transform or missing mesh".into());
            }
        }
        Ok(())
    }
    pub fn height(&self, p: Vec2) -> f32 {
        self.field.height_on(p, self.terrain)
    }
    pub fn surface(&self, p: Vec2) -> Surface {
        if self.terrain == Terrain::Creek
            && self.field.inherits_preset(p)
            && land::bank_distance(p) < 0.24
        {
            Surface::Water
        } else {
            self.field.surface(p)
        }
    }
    pub fn player(&self) -> Option<usize> {
        self.objects
            .iter()
            .position(|o| o.visible && o.role == Role::Player)
    }
}

// Index every touched half-unit cell, updating moved footprints in place,
// and visit only nearby footprints during movement and pickup checks.
struct SpatialGrid {
    limit: Vec2,
    width: usize,
    cells: Vec<Vec<u16>>,
    max_step: f32,
}

impl SpatialGrid {
    fn cell(p: Vec2, limit: Vec2) -> UVec2 {
        ((p.clamp(-limit, limit) + limit) * 2.).as_uvec2()
    }
    fn build(level: &Level, player: usize) -> Self {
        let limit = level.field.limit();
        let size = Self::cell(limit, limit) + UVec2::ONE;
        let width = size.x as usize;
        let mut grid = Self {
            limit,
            width,
            cells: vec![Vec::new(); (size.x * size.y) as usize],
            max_step: 0.075,
        };
        for (i, o) in level.objects.iter().enumerate() {
            if i != player {
                grid.index(i, o, true);
            }
        }
        grid
    }
    fn index(&mut self, i: usize, o: &Object, add: bool) {
        if !o.visible {
            return;
        }
        let limit = self.limit;
        let mut radius = o.hint_range();
        if o.role == Role::Pickup {
            radius = o.pickup_range();
            self.max_step = self.max_step.min(radius);
        } else {
            if matches!(
                o.kind,
                Kind::Cave | Kind::Overhang | Kind::Path | Kind::Waterfall
            ) {
                radius = radius.max(3.2 * o.scale);
            }
            if o.kind == Kind::Door {
                radius = radius.max(1.25);
            }
            if o.kind == Kind::Stairs {
                radius = radius.max(crate::village::STAIR_RUN * o.scale);
            }
            if matches!(o.kind, Kind::Pier | Kind::PondBridge) {
                radius = radius.max(crate::waterside::PIER * o.scale);
            }
            if o.kind == Kind::Dock {
                radius = radius.max(crate::waterside::DOCK.length() * o.scale);
            }
            if o.kind == Kind::Bridge {
                radius = radius.max(2.56 * o.scale);
            }
            if o.kind == Kind::Oak && o.radius > 0. {
                radius = radius.max((SWING_CENTER + SWING_HALF_SIZE).length() * o.scale);
            }
            radius = radius.max(o.blocking_range());
        }
        if radius == 0. {
            return;
        }
        let radius = radius + o.contact_half() * o.scale;
        let lo = Self::cell(o.pos() - Vec2::splat(radius), limit);
        let hi = Self::cell(o.pos() + Vec2::splat(radius), limit);
        for z in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let cell = &mut self.cells[z as usize * self.width + x as usize];
                if add {
                    cell.push(i as u16);
                } else {
                    cell.retain(|&id| id != i as u16);
                }
            }
        }
    }
    fn near(&self, p: Vec2) -> impl Iterator<Item = usize> + '_ {
        let c = Self::cell(p, self.limit);
        self.cells[c.y as usize * self.width + c.x as usize]
            .iter()
            .map(|&i| i as usize)
    }
}

impl Object {
    pub fn blocks(&self, from: Vec2, to: Vec2) -> bool {
        if self.visible
            && self.role == Role::Scenery
            && matches!(self.kind, Kind::Cave | Kind::Overhang | Kind::Waterfall)
        {
            let depth = |p| {
                let q = self.local(p);
                if self.kind == Kind::Waterfall {
                    return (1.92 - q.x.abs()).min(0.91 - (q.y + 0.69).abs());
                }
                let x = if self.kind == Kind::Cave {
                    q.x.abs()
                } else {
                    -q.x
                };
                (0.72 - (x - 1.73).abs()).min(1.46 - q.y.abs())
            };
            return depth(to) > depth(from).max(0.);
        }
        if !self.visible || self.role == Role::Pickup || self.radius == 0. {
            return false;
        }
        let distance = |p| {
            let mut d = self.distance_sq(p);
            if self.kind == Kind::Door && self.build.open {
                // A clear opening between two short blocking jambs.
                let gap = self.build.opening_half() - self.local(p).x.abs();
                d += (gap.max(0.) * self.scale).powi(2);
            }
            d
        };
        let next = distance(to);
        (next < self.blocking_range().powi(2) && next < distance(from))
            || (self.kind == Kind::Oak && self.swing_depth(to) > self.swing_depth(from).max(0.))
    }
}

pub struct Play {
    pub progress: crate::progress::Values,
    pub travel: Option<crate::progress::Request>,
    pub notice: Option<(&'static str, f32)>,
    pub scene: Option<Level>,
    pub phase: Phase,
    pub sounds: Vec<Request>,
    /// Footsteps waiting to play. They follow the sound effects preference, not the level's sounds.
    pub effects: Vec<crate::sound::Cue>,
    /// Counts footsteps, so they alternate feet and vary.
    footfalls: u8,
    pub button: Option<String>,
    pub log: std::collections::VecDeque<String>,
    pub frame: u64,
    pub error_dismissed: bool,
    spatial_change: bool,
    pub tracks: [Vec4; 32],
    track_index: usize,
    distance: f32,
    pub floor: f32,
    pub offset: f32,
    field: Option<Arc<Field>>,
    falls: Vec<Falls>,
    support: Option<usize>,
    grid: SpatialGrid,
    pub player: usize,
    pub pos: Vec2,
    pub yaw: f32,
    picked_at: Vec<Option<f32>>,
    elapsed: f32,
    completed_at: Option<f32>,
    pub score: usize,
    pub total: usize,
    stride: f32,
    walking: bool,
    pub script: Option<script::Runtime>,
    pub script_error: Option<String>,
    pub message: String,
    pickup_notice: Option<(usize, f32)>,
    nearby_hint: Option<usize>,
    nearby_door: Option<usize>,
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
        let falls: Vec<_> = Falls::active(level, None).collect();
        let field = Field::with_falls(level, &falls);
        let mut game = Self {
            progress: default(),
            travel: None,
            notice: None,
            scene: script.as_ref().map(|_| level.clone()),
            phase: Phase::Start,
            sounds: vec![Request::Reset],
            effects: vec![],
            footfalls: 0,
            button: None,
            log: Default::default(),
            frame: 0,
            error_dismissed: false,
            spatial_change: false,
            field,
            falls,
            support: None,
            script,
            script_error,
            message: String::new(),
            pickup_notice: None,
            nearby_hint: None,
            nearby_door: None,
            lift: 0.,
            hidden: vec![false; level.objects.len()],
            tracks: [Vec4::ZERO; 32],
            track_index: 0,
            distance: 0.,
            floor: level.height(hero.pos()),
            offset: hero.position[1],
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
        };
        game.resettle(level);
        // A player placed at a deck's elevation starts on that deck. Do
        // not add the placement height again after walking down the ramp.
        if hero.position[1] > 0.45 {
            let spawn = game.ground(hero.pos()) + hero.position[1];
            if let Some((id, y)) = game.grid.near(hero.pos()).find_map(|i| {
                let o = &level.objects[i];
                let y = o.deck(hero.pos())? + game.ground(o.pos());
                ((y - spawn).abs() < 0.05).then_some((i, y))
            }) {
                game.support = Some(id);
                game.floor = y;
                game.offset = 0.;
            }
        }
        if !level.screens.0[Phase::Start as usize].enabled {
            game.begin(level);
        }
        Some(game)
    }

    pub fn begin(&mut self, level: &Level) {
        self.phase = Phase::Hud;
        level.sound.cue(0, &mut self.sounds);
        level.sound.cue(3, &mut self.sounds);
    }

    pub fn finish(&mut self, level: &Level) {
        if self.completed_at.is_some() {
            return;
        }
        self.completed_at = Some(self.elapsed);
        level.sound.cue(2, &mut self.sounds);
        if level.screens.0[Phase::End as usize].enabled {
            self.phase = Phase::End;
        }
    }

    pub fn apply_scene(
        &mut self,
        level: &mut Level,
        additions: Vec<Object>,
        edits: Vec<(usize, [f32; 3], [u8; 3])>,
        visibility: Vec<(usize, bool)>,
    ) {
        let old_len = level.objects.len();
        for obj in additions {
            if obj.role == Role::Pickup {
                self.total += 1;
            }
            self.hidden.push(false);
            self.picked_at.push(None);
            level.objects.push(obj.into());
        }
        for (i, position, tint) in edits {
            let o = &mut level.objects[i];
            o.settings.tint = tint;
            if i != self.player && (i >= old_len || position != o.position) {
                if i < old_len {
                    self.grid.index(i, o, false);
                }
                o.position = position;
                self.grid.index(i, o, true);
                self.spatial_change = true;
            }
        }
        for (i, hidden) in visibility {
            self.spatial_change |= self.hidden[i] != hidden;
            self.hidden[i] = hidden;
        }
    }

    fn ground(&self, p: Vec2) -> f32 {
        self.field.as_ref().map_or(0., |f| f.height(p))
    }

    pub fn surface(&self, level: &Level, p: Vec2) -> Surface {
        // Keep the preset creek's original margin around the water even
        // when the pool has been merged into its render mesh.
        if level.terrain == Terrain::Creek && level.surface(p) == Surface::Water {
            return Surface::Water;
        }
        self.field
            .as_ref()
            .map_or(Surface::Ground, |f| f.surface(p))
    }

    fn resettle(&mut self, level: &Level) {
        self.floor = self.ground(self.pos);
        self.support = None;
        if let Some((id, y)) = self.reachable(level, self.pos) {
            self.floor = y;
            self.support = Some(id);
        }
    }

    // Stay on the current span through intersections. A low bridge may be
    // entered from the bank, but an elevated one must be reached by a ramp.
    fn reachable(&self, level: &Level, p: Vec2) -> Option<(usize, f32)> {
        let ground = self.ground(p);
        self.grid
            .near(p)
            .filter(|&i| !self.hidden[i])
            .filter_map(|i| {
                let o = &level.objects[i];
                let y = o.deck(p)? + self.ground(o.pos());
                let attached = o.kind == Kind::Bridge
                    && o.position[1].abs() < 0.05
                    && self.support.is_none()
                    && y - ground < 1.45;
                (y >= ground - 0.02
                    && (self.support == Some(i) || (y - self.floor).abs() <= 0.45 || attached))
                    .then_some((i, y))
            })
            .min_by(|(a, ya), (b, yb)| {
                (self.support != Some(*a))
                    .cmp(&(self.support != Some(*b)))
                    .then_with(|| (ya - self.floor).abs().total_cmp(&(yb - self.floor).abs()))
            })
    }

    #[cfg(test)]
    pub fn deck_height(&self, level: &Level, p: Vec2) -> Option<f32> {
        self.reachable(level, p).map(|(_, y)| y)
    }

    fn clearance(&self, level: &Level) -> f32 {
        let hero = &level.objects[self.player];
        hero.kind.bounds(level).y.min(1.68) * hero.scale * hero.settings.height
    }

    fn obstruction(&self, level: &Level, from: Vec2, to: Vec2, floor: f32) -> bool {
        let head = floor + self.clearance(level);
        self.grid.near(to).any(|i| {
            let o = &level.objects[i];
            if self.hidden[i] || o.role != Role::Scenery {
                return false;
            }
            let anchor = if o.kind.is_rock() || o.kind.grounded() {
                let q = o.local(to);
                let x = q.x.clamp(-o.contact_half(), o.contact_half());
                o.pos() + Vec2::from_angle(-o.yaw.to_radians()) * (x * o.scale)
            } else {
                o.pos()
            };
            let base = self.ground(anchor) + o.position[1];
            let scale = o.scale * o.settings.height;
            if base > head || base + o.kind.bounds(level).y * scale <= floor + 0.02 {
                return false;
            }
            if o.kind == Kind::Door && o.build.open && base + 2.04 * scale < head && o.radius > 0. {
                // A shortened doorway must still leave clearance under the lintel.
                let d = o.distance_sq(to);
                return d < o.blocking_range().powi(2) && d < o.distance_sq(from);
            }
            if let Some(h) = o.deck(to) {
                let top = self.ground(o.pos()) + h;
                if floor >= top - 0.02 {
                    return false;
                }
                let thickness = match o.kind {
                    Kind::Cave | Kind::Overhang => 0.5,
                    Kind::Bridge => 0.19,
                    _ => 0.18,
                };
                if top - thickness * scale < head {
                    return true;
                }
            }
            o.blocks(from, to)
        })
    }

    #[cfg(test)]
    pub fn blocked(&self, level: &Level, from: Vec2, to: Vec2) -> bool {
        self.obstruction(level, from, to, self.floor)
    }

    pub fn update(&mut self, source: &Level, input: script::Input) {
        if self.phase != Phase::Hud {
            return;
        }
        self.frame += 1;
        let mut scene = self.scene.take();
        self.elapsed += input.dt;
        let mut speed = 1.;
        if let Some(runtime) = self.script.take() {
            let before = self.pos;
            let level = scene.as_mut().expect("script runtime owns a scene");
            let result = runtime.tick(level, self, input);
            runtime.drain_log(&mut self.log);
            match result {
                Ok(multiplier) => {
                    speed = multiplier;
                    self.script = Some(runtime);
                }
                Err(err) => {
                    self.script_error = Some(err.to_string());
                    self.lift = 0.;
                    self.spatial_change = true;
                    self.hidden.fill(false);
                }
            }
            let active = || Falls::active(level, Some(&self.hidden));
            let changed = active().ne(self.falls.iter().copied());
            if changed {
                self.falls = active().collect();
                self.field = Field::with_falls(level, &self.falls);
            }
            if self.spatial_change
                || before != self.pos
                || self.support.is_some_and(|id| self.hidden[id])
                || (changed && self.support.is_none())
            {
                self.resettle(level);
                self.spatial_change = false;
            }
        }
        if input.interact
            && self.travel.is_none()
            && (self.script_error.is_none() || self.error_dismissed)
            && let Some(i) = self.hint_in_reach(scene.as_ref().unwrap_or(source))
        {
            let settings = &scene.as_ref().unwrap_or(source).objects[i].settings;
            self.travel = match settings.interaction {
                Interaction::None => None,
                Interaction::Checkpoint => Some(crate::progress::Request::Checkpoint),
                Interaction::Exit => {
                    Some(crate::progress::Request::Go(settings.destination.clone()))
                }
            };
        }
        if input.interact
            && self.travel.is_none()
            && let Some(i) = self.door_in_reach(scene.as_ref().unwrap_or(source))
        {
            let door = &mut scene.get_or_insert_with(|| source.clone()).objects[i];
            if !door.build.open || door.distance_sq(self.pos) >= door.blocking_range().powi(2) {
                door.build.open = !door.build.open;
            }
        }
        let level = scene.as_ref().unwrap_or(source);
        if self.phase == Phase::End {
            self.scene = scene;
            return;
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
        self.scene = scene;
    }
    pub fn pickup_age(&self, index: usize) -> Option<f32> {
        self.picked_at[index].map(|time| self.elapsed - time)
    }
    pub fn walk_cycle(&self) -> f32 {
        if self.walking { self.stride.sin() } else { 0. }
    }
    pub fn completion_growth(&self) -> Option<f32> {
        self.completed_at
            .map(|time| ((self.elapsed - time) * 2.2).clamp(0.001, 1.))
    }
    pub fn hud_message<'a>(&'a self, level: &'a Level) -> &'a str {
        let level = self.scene.as_ref().unwrap_or(level);
        if let Some((text, _)) = self.notice {
            return text;
        }
        if !self.message.is_empty() {
            return &self.message;
        }
        self.pickup_notice
            .map(|(i, _)| i)
            .or(self.nearby_hint)
            .map(|i| {
                let o = &level.objects[i];
                if o.role == Role::Scenery && o.settings.message.trim().is_empty() {
                    match o.settings.interaction {
                        Interaction::Checkpoint => return "E  Save checkpoint",
                        Interaction::Exit => return "E  Enter next area",
                        Interaction::None => {}
                    }
                }
                o.settings.message.as_str()
            })
            .or_else(|| {
                self.nearby_door.map(|i| {
                    let door = &level.objects[i];
                    if !door.build.open {
                        "E  Open door"
                    } else if door.distance_sq(self.pos) >= door.blocking_range().powi(2) {
                        "E  Close door"
                    } else {
                        ""
                    }
                })
            })
            .unwrap_or("")
    }
    fn door_in_reach(&self, level: &Level) -> Option<usize> {
        self.grid
            .near(self.pos)
            .filter_map(|i| {
                let o = &level.objects[i];
                if o.kind != Kind::Door
                    || o.settings.interaction != Interaction::None
                    || o.role != Role::Scenery
                    || self.hidden[i]
                    || !self.same_layer(o)
                {
                    return None;
                }
                let d = o.distance_sq(self.pos);
                (d < 1.25_f32.powi(2)).then_some((i, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    pub fn walk(&mut self, level: &Level, step: Vec2) {
        let start = self.pos;
        // Check the whole path so sprinting through a small pickup still collects it.
        let steps = (step.length() / self.grid.max_step).ceil();
        self.collect(level);
        for _ in 0..steps as usize {
            let prev = self.pos;
            for axis in [Vec2::X, Vec2::Y] {
                let p = self.pos + step * axis / steps;
                if p == self.pos || p.abs().cmpgt(self.grid.limit).any() {
                    continue;
                }
                let deck = self.reachable(level, p);
                if deck.is_none() && self.surface(level, p) == Surface::Water {
                    continue;
                }
                let y = deck.map_or_else(|| self.ground(p), |(_, h)| h);
                if deck.is_none() && self.support.is_some() && self.floor - y > 0.48 {
                    continue;
                }
                if self.obstruction(level, self.pos, p, y) {
                    continue;
                }
                self.floor = y;
                self.support = deck.map(|(i, _)| i);
                self.pos = p;
            }
            let motion = self.pos - prev;
            self.distance += motion.length();
            if self.distance >= 0.48 {
                self.distance -= 0.48;
                self.footstep(level);
                let d = motion.normalize_or_zero();
                let foot = self.pos - d * self.distance
                    + d.perp()
                        * if self.track_index.is_multiple_of(2) {
                            0.18
                        } else {
                            -0.18
                        };
                if self.support.is_none()
                    && (self.lift + self.offset).abs() < 0.05
                    && self.surface(level, self.pos) == Surface::Snow
                    && self.surface(level, foot) == Surface::Snow
                {
                    self.tracks[self.track_index] = vec4(foot.x, foot.y, d.x, d.y);
                    self.track_index = (self.track_index + 1) % self.tracks.len();
                }
            }
            self.collect(level);
        }
        let length = self.pos.distance(start);
        self.walking = length > 1e-5;
        if self.walking {
            self.stride += length * std::f32::consts::PI / 0.48;
            if level.objects[self.player].settings.face_movement {
                self.yaw = step.x.atan2(step.y);
            }
        }
        self.nearby_door = self.door_in_reach(level);
        self.nearby_hint = self.hint_in_reach(level);
    }
    /// Queues a soft footstep for the ground under the player, unless they are in the air.
    fn footstep(&mut self, level: &Level) {
        use crate::sound::{Cue, Footing};
        if (self.lift + self.offset).abs() >= 0.05 || self.effects.len() >= 4 {
            return;
        }
        let footing = if self.support.is_some() {
            Footing::Boards
        } else {
            match self.surface(level, self.pos) {
                Surface::Sand => Footing::Sand,
                Surface::Snow => Footing::Snow,
                Surface::Ice => Footing::Ice,
                Surface::Grass => Footing::Grass,
                _ => Footing::Earth,
            }
        };
        self.footfalls = self.footfalls.wrapping_add(1);
        self.effects.push(Cue::Step(footing, self.footfalls));
    }
    fn hint_in_reach(&self, level: &Level) -> Option<usize> {
        let mut hint = None;
        let mut closest = f32::INFINITY;
        for i in self.grid.near(self.pos) {
            let o = &level.objects[i];
            let range = o.hint_range();
            if self.hidden[i] || range == 0. || !self.same_layer(o) {
                continue;
            }
            let distance = o.distance_sq(self.pos);
            if distance < closest && distance < range.powi(2) {
                closest = distance;
                hint = Some(i);
            }
        }
        hint
    }
    fn same_layer(&self, o: &Object) -> bool {
        (self.floor - self.ground(o.pos()) - o.position[1]).abs() < 1.45
    }
    fn collect(&mut self, level: &Level) {
        for i in self.grid.near(self.pos) {
            let o = &level.objects[i];
            if o.role == Role::Pickup
                && !self.hidden[i]
                && self.picked_at[i].is_none()
                && self.same_layer(o)
                && o.distance_sq(self.pos) < o.pickup_range().powi(2)
            {
                self.picked_at[i] = Some(self.elapsed);
                self.score += 1;
                level.sound.cue(1, &mut self.sounds);
                if let Some(runtime) = &self.script
                    && let Err(e) = runtime.mark_taken(i)
                {
                    self.script_error = Some(e.to_string());
                    self.script = None;
                }
                if !o.settings.message.trim().is_empty() {
                    self.pickup_notice = Some((i, 2.));
                }
            }
        }
        if self.score > 0 && self.score == self.total {
            self.finish(level);
        }
    }
}
