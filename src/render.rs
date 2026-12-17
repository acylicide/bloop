use crate::{
    camp,
    editor::Editor,
    forest,
    geometry::{Batch, Rng, at},
    gizmo::{Gizmo, Grip},
    land,
    level::*,
    props, rocks,
    terrain::{Bridge, Falls, Field},
};
use bevy::{
    asset::{load_internal_asset, uuid_handle},
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        CascadeShadowConfigBuilder, DirectionalLightShadowMap, ShadowFilteringMethod,
        cluster::ClusterConfig,
    },
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            AsBindGroup, Buffer, BufferDescriptor, BufferUsages, RenderPipelineDescriptor,
            ShaderType, SpecializedMeshPipelineError, TextureFormat, encase,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};
use bevy::{image::ImageSampler, light::NotShadowCaster};
use bevy_egui::{EguiGlobalSettings, EguiTextureHandle, EguiUserTextures, PrimaryEguiContext};
// Bevy's map uses a fast fixed hasher. These maps are read for every object on every frame.
use bevy::platform::collections::HashMap;
use std::f32::consts::TAU;

mod thumbs;
pub use thumbs::{
    CELL as THUMBNAIL, COLUMNS as THUMBNAIL_COLUMNS, ROWS as THUMBNAIL_ROWS, Thumbnails,
    cell as thumbnail,
};

const MEADOW: Handle<Shader> = uuid_handle!("e02760ae-6367-4e27-ba41-a5e651fc92db");
const PIXELS: Handle<Shader> = uuid_handle!("08000f94-ad0f-494e-a3bb-dd59354e45c0");
const CAMERA_OFFSET: Vec3 = vec3(0., 18., 24.);

pub struct MeadowRenderer;
impl Plugin for MeadowRenderer {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<Paint>::default(),
            Material2dPlugin::<Pixels>::default(),
            ExtractResourcePlugin::<Shading>::default(),
        ))
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(ClearColor(Color::srgb_u8(21, 39, 48)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (sync_scene, sync_gizmo, camera)
                .chain()
                .after(crate::editor::simulate),
        );
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(Render, upload.in_set(RenderSystems::PrepareResources));
        }
        thumbs::build(app);
        load_internal_asset!(app, MEADOW, "../assets/meadow.wgsl", Shader::from_wgsl);
        load_internal_asset!(app, PIXELS, "../assets/pixels.wgsl", Shader::from_wgsl);
    }
}

// One bit per quarter-unit terrain cell across the maximum 64 x 48 map.
// Mask only generated vegetation, without rebuilding the meadow on each drag.
#[derive(ShaderType, Clone, Debug)]
struct Clearings {
    cells: [UVec4; 384],
}

impl Default for Clearings {
    fn default() -> Self {
        Self {
            cells: [UVec4::ZERO; 384],
        }
    }
}

impl Clearings {
    fn stamp(&mut self, o: &Object) {
        let half = match o.kind {
            Kind::Tent => vec2(1.34, 1.33),
            Kind::Campfire => Vec2::splat(0.82),
            Kind::CampLog => vec2(1.05, 0.28),
            Kind::Firewood => vec2(0.66, 0.41),
            Kind::Door => vec2(o.half_span(), 0.38),
            Kind::Stairs => vec2(o.half_span() + 0.3, crate::village::STAIR_RUN * 0.5 + 0.04),
            Kind::Crops => vec2(o.half_span(), o.build.depth * 0.5),
            Kind::MarketStall => vec2(o.half_span(), 0.7),
            Kind::Well => Vec2::splat(0.84),
            Kind::Windmill => Vec2::splat(1.4),
            Kind::Shrine => vec2(0.66, 0.56),
            Kind::Statue => Vec2::splat(0.72),
            Kind::Pillar => Vec2::splat(0.5),
            Kind::Swing => vec2(o.half_span(), 0.62),
            Kind::PicnicCloth => crate::park::CLOTH + 0.04,
            Kind::Fountain => Vec2::splat(1.16),
            Kind::Lighthouse => Vec2::splat(1.2),
            Kind::Boat => vec2(1.3, 0.5),
            Kind::Dock => crate::waterside::DOCK,
            Kind::Pier => vec2(o.half_span() + 0.1, 0.9),
            Kind::PondBridge => vec2(o.half_span() + 0.1, 0.7),
            _ => return,
        } * o.scale;
        let size = vec2(256., 192.);
        let center = o.pos() * 4. + size * 0.5;
        let rotation = Vec2::from_angle(o.yaw.to_radians());
        let delta = rotation.abs();
        let bounds = vec2(delta.dot(half), delta.dot(half.yx())) * 4.;
        let lo = (center - bounds).max(Vec2::ZERO).as_uvec2();
        let hi = (center + bounds).ceil().min(size).as_uvec2();
        for z in lo.y..hi.y {
            for x in lo.x..hi.x {
                let p = rotation.rotate((vec2(x as f32, z as f32) + 0.5 - center) * 0.25);
                if p.abs().cmple(half).all() {
                    let i = (z * 256 + x) as usize;
                    self.cells[i / 128][(i / 32) % 4] |= 1u32 << (i % 32);
                }
            }
        }
    }
}

/// Everything the paint shader reads that can change from frame to frame.
///
/// It lives in a GPU buffer that the render world rewrites each frame, never in the material
/// asset. Bevy re-specializes every mesh drawn with a material, and rebuilds that material's
/// buffers and bind group, whenever the material asset changes, so animating time through
/// the asset used to redo that work for the whole scene on every frame.
#[derive(ShaderType, Clone, Debug, Default)]
struct SceneState {
    /// xy = traveler on the XZ plane, w = time.
    player: Vec4,
    /// Wind strength, haze, studio floor and reference sampling mode.
    climate: Vec4,
    weather: Vec4,
    /// Player floor, logical pixels per unit and the shelf thumbnail switch.
    view_info: Vec4,
    walk_cycle: f32,
    tracks: [Vec4; 32],
    fires: [Vec4; 8],
    clearings: Clearings,
}

/// The per-frame inputs of the pixel resolve pass.
#[derive(ShaderType, Clone, Debug, Default)]
struct PixelState {
    /// Light preset, elapsed time, beam strength, logical pixels per unit.
    state: Vec4,
    /// Camera XZ, ambient firefly density, lightning strength.
    offset: Vec4,
    weather: Vec4,
}

/// GPU-side copies of the per-frame shading state, one buffer per consumer.
#[derive(Clone)]
struct ShadingBuffers {
    scene: Buffer,
    thumbs: Buffer,
    pixels: Buffer,
}

/// The per-frame shading state. The main world fills it in, it is extracted only when it
/// changed, and [`upload`] copies it into [`ShadingBuffers`] for the frame being rendered.
#[derive(Resource, Clone, ExtractResource)]
struct Shading {
    scene: SceneState,
    /// The shelf thumbnails' own view of the world, with the Traveler parked far away.
    thumbs: SceneState,
    pixels: PixelState,
    buffers: ShadingBuffers,
}

fn upload(shading: Option<Res<Shading>>, queue: Res<RenderQueue>, mut bytes: Local<Vec<u8>>) {
    let Some(shading) = shading else { return };
    let buffers = &shading.buffers;
    write(&queue, &buffers.scene, &shading.scene, &mut bytes);
    write(&queue, &buffers.thumbs, &shading.thumbs, &mut bytes);
    write(&queue, &buffers.pixels, &shading.pixels, &mut bytes);
}

/// Lays `value` out as the shader expects and queues it for the GPU, reusing `bytes`.
fn write<T: ShaderType + encase::internal::WriteInto>(
    queue: &RenderQueue,
    buffer: &Buffer,
    value: &T,
    bytes: &mut Vec<u8>,
) {
    bytes.clear();
    encase::StorageBuffer::new(&mut *bytes)
        .write(value)
        .unwrap();
    queue.write_buffer(buffer, 0, bytes);
}

fn state_buffer(device: &RenderDevice, label: &'static str, size: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some(label),
        size,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Paint {
    /// x is 0 for ordinary objects, 1 for the player and 2 for the selection.
    #[uniform(0)]
    role: Vec4,
    #[storage(1, read_only, buffer)]
    state: Buffer,
}

impl Material for Paint {
    fn vertex_shader() -> ShaderRef {
        MEADOW.into()
    }
    fn fragment_shader() -> ShaderRef {
        MEADOW.into()
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Grass and individual leaves are deliberately single sheets.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Pixels {
    #[texture(0)]
    scene: Handle<Image>,
    #[storage(1, read_only, buffer)]
    state: Buffer,
}
impl Material2d for Pixels {
    fn fragment_shader() -> ShaderRef {
        PIXELS.into()
    }
}

#[derive(Component)]
struct Rig;
#[derive(Component)]
struct Screen;

#[derive(Resource)]
pub struct Canvas {
    pub output: Handle<Image>,
    scene: Handle<Image>,
    paint: Handle<Paint>,
    actor: Handle<Paint>,
    selected: Handle<Paint>,
    pixels: Handle<Pixels>,
    pub reference: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Placement {
    Rock(rocks::Placement),
    Camp(camp::Placement, bool),
}
#[derive(Resource, Default)]
struct Library {
    /// Terrain-fitted meshes by object index, with the placement each was built for.
    fitted: Vec<Option<(Placement, Option<Handle<Mesh>>)>>,
    models: HashMap<(Kind, Effect, u8), Handle<Mesh>>,
    field: Option<std::sync::Arc<crate::terrain::Field>>,
    surface: Option<std::sync::Arc<Field>>,
    falls: Vec<Falls>,
    bridges: Vec<Bridge>,
    backgrounds: HashMap<Terrain, Vec<(Handle<Mesh>, bool)>>,
    perimeters: HashMap<Terrain, (Handle<Mesh>, u32)>,
    terrain: Option<Terrain>,
    scenery: Vec<Entity>,
    instances: Vec<(Entity, AssetId<Mesh>, AssetId<Paint>)>,
    bloom: Option<Entity>,
    clearings: Clearings,
    fires: [Vec4; 8],
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Pixels>>,
    mut paint: ResMut<Assets<Paint>>,
    mut textures: ResMut<EguiUserTextures>,
    mut settings: ResMut<EguiGlobalSettings>,
    device: Res<RenderDevice>,
) {
    settings.auto_create_primary_context = false;
    let buffers = ShadingBuffers {
        scene: state_buffer(&device, "scene_state", SceneState::min_size().get()),
        thumbs: state_buffer(&device, "thumbnail_state", SceneState::min_size().get()),
        pixels: state_buffer(&device, "pixel_state", PixelState::min_size().get()),
    };
    let role = |role: f32| Paint {
        role: Vec4::X * role,
        state: buffers.scene.clone(),
    };
    let scene = images.add(Image::new_target_texture(
        864,
        488,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: -2,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scale: 1. / 40.,
            ..OrthographicProjection::default_3d()
        }),
        RenderTarget::Image(scene.clone().into()),
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
        Msaa::Off,
        Tonemapping::None,
        ShadowFilteringMethod::Hardware2x2,
        // The scene has only the sun. Campfire and lamp glow is computed in the shader, so
        // assigning lights to view clusters would be wasted work each frame.
        ClusterConfig::None,
        Rig,
    ));
    commands.spawn((
        DirectionalLight {
            shadows_enabled: true,
            shadow_normal_bias: 1.2,
            shadow_depth_bias: 0.018,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 10.,
            maximum_distance: 52.,
            ..default()
        }
        .build(),
        Transform::from_xyz(0.82, 1., -0.44).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let layer = RenderLayers::layer(1);
    let mut image = Image::new_target_texture(432, 244, TextureFormat::Bgra8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    let output = images.add(image);
    textures.add_image(EguiTextureHandle::Strong(output.clone()));
    let pixels = materials.add(Pixels {
        scene: scene.clone(),
        state: buffers.pixels.clone(),
    });
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(output.clone().into()),
        Msaa::Off,
        Tonemapping::None,
        layer.clone(),
    ));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial2d(pixels.clone()),
        layer,
        Screen,
    ));
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Tonemapping::None,
        RenderLayers::layer(2),
        PrimaryEguiContext,
    ));
    let terrain_paint = paint.add(role(0.));
    for grip in Grip::ALL {
        commands.spawn((
            grip,
            Mesh3d(meshes.add(grip.mesh())),
            MeshMaterial3d(terrain_paint.clone()),
            MeshTag(0),
            NotShadowCaster,
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(Canvas {
        output,
        scene,
        paint: terrain_paint,
        actor: paint.add(role(1.)),
        selected: paint.add(role(2.)),
        pixels,
        reference: std::env::args_os().any(|a| a == "--reference"),
    });
    commands.insert_resource(Shading {
        scene: SceneState::default(),
        thumbs: SceneState::default(),
        pixels: PixelState::default(),
        buffers,
    });
    commands.init_resource::<Library>();
}

fn sync_gizmo(
    editor: Res<Editor>,
    mut grips: Query<(&Grip, &mut Visibility, &mut Transform, &mut MeshTag)>,
) {
    let selected = Gizmo::selected(&editor);
    for (&grip, mut visibility, mut transform, mut tag) in &mut grips {
        let Some(gizmo) = &selected else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = Visibility::Visible;
        transform.translation = gizmo.pivot;
        transform.scale = Vec3::splat(gizmo.radius);
        if grip == Grip::Yaw {
            transform.rotation =
                Quat::from_rotation_y(editor.level.objects[gizmo.index].yaw.to_radians());
        }
        // The paint shader reads the high byte as the per-instance parameter.
        tag.0 = if editor.gizmo_hover == Some(grip) {
            100 << 24
        } else {
            0
        };
    }
}

fn background(
    terrain: Terrain,
    canvas: &Field,
    meshes: &mut Assets<Mesh>,
    perimeters: &mut HashMap<Terrain, (Handle<Mesh>, u32)>,
    field: Option<&Field>,
    bridges: &[Bridge],
    falls: &[Falls],
) -> Vec<(Handle<Mesh>, bool)> {
    let river = terrain == Terrain::Creek;
    let extent = canvas.extent();
    let mut result = Vec::new();
    if let Some(field) = field {
        let (ground, decor) = field.scene_mesh(bridges, falls, terrain);
        result.push((meshes.add(ground), false));
        if let Some(mesh) = decor {
            result.push((meshes.add(mesh), true));
        }
    } else {
        let mut ground = Batch::default();
        land::terrain(&mut ground, river, extent);
        result.push((meshes.add(ground.finish()), false));
    }
    if matches!(terrain, Terrain::Creek | Terrain::Meadow) {
        let mut r = Rng(463977);
        let mut grass = Batch::default();
        let mut decor = Batch::default();
        land::meadow(&mut grass, &mut decor, &mut r, river, falls, canvas, field);
        // The trees outside the editable area only depend on preset and size.
        // Resume the same random sequence for the shrubs inside the map.
        let (trees, seed) = perimeters.entry(terrain).or_insert_with(|| {
            let mut trees = Batch::default();
            forest::perimeter(&mut trees, &mut r, extent);
            (meshes.add(trees.finish()), r.0)
        });
        result.push((trees.clone(), true));
        forest::undergrowth(&mut decor, &mut Rng(*seed), field.unwrap_or(canvas));
        if !grass.is_empty() {
            result.push((meshes.add(grass.finish()), false));
        }
        if !decor.is_empty() {
            result.push((meshes.add(decor.finish()), true));
        }
    }
    result
}

fn sync_scene(
    mut commands: Commands,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    canvas: Res<Canvas>,
    editor: Res<Editor>,
    mut objects: Query<(
        &mut Transform,
        &mut Visibility,
        &mut MeshTag,
        Has<NotShadowCaster>,
    )>,
) {
    let lib = &mut *library;
    let level = editor
        .play
        .as_ref()
        .and_then(|p| p.scene.as_ref())
        .unwrap_or(&editor.level);
    let paint = MeshMaterial3d(canvas.paint.clone());
    let hidden = editor.play.as_ref().map(|g| g.hidden.as_slice());
    let falls = || Falls::active(level, hidden);
    let bridges = || {
        level
            .objects
            .iter()
            .enumerate()
            .filter(|(i, o)| {
                o.kind == Kind::Bridge
                    && o.visible
                    && o.role == Role::Scenery
                    && !hidden.is_some_and(|h| h[*i])
            })
            .map(|(_, o)| Bridge {
                center: o.pos(),
                rotation: Vec2::from_angle(o.yaw.to_radians()),
                scale: o.scale,
                extra: o.extra_half(),
            })
    };
    let resized = lib
        .field
        .as_ref()
        .is_none_or(|old| old.size() != level.field.size());
    if resized {
        lib.backgrounds.clear();
        lib.perimeters.clear();
    }
    if resized
        || lib.terrain != Some(level.terrain)
        || falls().ne(lib.falls.iter().copied())
        || (lib.surface.is_some() && bridges().ne(lib.bridges.iter().copied()))
        || lib
            .field
            .as_ref()
            .is_none_or(|old| !std::sync::Arc::ptr_eq(old, &level.field))
    {
        lib.fitted.clear();
        for entity in lib.scenery.drain(..) {
            commands.entity(entity).despawn();
        }
        lib.field = Some(level.field.clone());
        lib.falls = falls().collect();
        lib.bridges = bridges().collect();
        lib.surface = Field::with_falls(level, &lib.falls);
        let parts = if let Some(field) = &lib.surface {
            background(
                level.terrain,
                &level.field,
                &mut meshes,
                &mut lib.perimeters,
                Some(field),
                &lib.bridges,
                &lib.falls,
            )
        } else {
            lib.backgrounds
                .entry(level.terrain)
                .or_insert_with(|| {
                    background(
                        level.terrain,
                        &level.field,
                        &mut meshes,
                        &mut lib.perimeters,
                        None,
                        &[],
                        &[],
                    )
                })
                .clone()
        };
        for (mesh, shadow) in parts {
            let mut item = commands.spawn((Mesh3d(mesh), paint.clone()));
            if !shadow {
                item.insert(NotShadowCaster);
            }
            lib.scenery.push(item.id());
        }
        lib.terrain = Some(level.terrain);
    }
    while lib.instances.len() > level.objects.len() {
        commands.entity(lib.instances.pop().unwrap().0).despawn();
    }
    lib.fitted.truncate(level.objects.len());
    let t = editor.elapsed;
    let mut bloom = None;
    lib.fires.fill(Vec4::ZERO);
    lib.clearings.cells.fill(UVec4::ZERO);
    let mut fire_count = 0;
    for (i, obj) in level.objects.iter().enumerate() {
        let obj: &Object = obj;
        let placement = if obj.kind.is_rock() && obj.role == Role::Scenery {
            Some(Placement::Rock(obj.into()))
        } else if obj.kind.grounded() {
            Some(Placement::Camp(obj.into(), obj.role == Role::Scenery))
        } else {
            None
        };
        let fitted = if let Some(placement) = placement {
            if lib
                .fitted
                .get(i)
                .and_then(Option::as_ref)
                .is_none_or(|(old, _)| *old != placement)
            {
                let surface = lib.surface.as_deref();
                let mesh = match placement {
                    Placement::Rock(p) => p.fitted(surface, level.terrain),
                    Placement::Camp(p, true) => p.fitted(surface, level.terrain),
                    Placement::Camp(p, false) => p.fitted(None, Terrain::Flat),
                }
                .map(|m| meshes.add(m));
                if lib.fitted.len() <= i {
                    lib.fitted.resize_with(i + 1, || None);
                }
                lib.fitted[i] = Some((placement, mesh));
            }
            lib.fitted[i].as_ref().and_then(|(_, mesh)| mesh.as_ref())
        } else {
            if let Some(slot) = lib.fitted.get_mut(i) {
                *slot = None;
            }
            None
        };
        let mesh = fitted.unwrap_or_else(|| match obj.kind {
            Kind::Imported(k) => &level.assets[k].mesh,
            kind => lib
                .models
                .entry((kind, obj.effect, obj.extensions))
                .or_insert_with(|| meshes.add(props::mesh(kind, obj.effect, obj.extensions))),
        });
        let mut tf = obj.transform();
        tf.translation.y +=
            lib.surface.as_ref().map_or(0., |f| f.height(obj.pos())) + obj.bob_offset(t, i);
        let afloat = || {
            lib.surface.as_ref().map_or_else(
                || level.terrain == Terrain::Creek && land::bank_distance(obj.pos()) < 0.,
                |f| f.surface(obj.pos()) == crate::terrain::Surface::Water,
            )
        };
        if obj.kind == Kind::Boat
            && obj.role == Role::Scenery
            && obj.position[1].abs() < 0.1
            && !editor.calm
            && afloat()
        {
            // Boats ride the water with a slow bob and roll.
            let phase = t * 1.6 + i as f32 * 2.3;
            tf.translation.y += 0.022 * obj.scale * phase.sin();
            tf.rotation *= Quat::from_rotation_x(0.035 * (phase * 0.8 + 0.7).sin())
                * Quat::from_rotation_z(0.02 * (phase * 0.6).cos());
        }
        let grown = editor.arrival(i);
        if grown < 1. {
            // Pop in from the ground with a small overshoot.
            let back = grown - 1.;
            tf.scale *= (1. + 2.70158 * back.powi(3) + 1.70158 * back.powi(2)).max(0.02);
        }
        let mut visible = obj.visible;
        // Pack per-instance appearance without cloning meshes or materials.
        // Untagged terrain has tag zero, so store the inverse tint.
        let [r, g, b] = obj.settings.tint;
        let tag = MeshTag(u32::from_le_bytes([
            !r,
            !g,
            !b,
            obj.settings.particle_speed,
        ]));
        let cast_shadow = obj.kind != Kind::Particles && obj.settings.cast_shadow;
        if let Some(game) = &editor.play {
            visible &= !game.hidden[i];
            if let Some(age) = game.pickup_age(i) {
                if obj.kind == Kind::Spark && age < 0.45 {
                    let center = Vec3::Y * 0.88;
                    let pivot = tf.transform_point(center) + Vec3::Y * (age * 2.);
                    tf.rotation =
                        Quat::from_axis_angle(vec3(0., 0.6, 0.8), age * TAU) * tf.rotation;
                    tf.scale *= 1. - age / 0.45;
                    tf.translation = pivot - tf.rotation * (tf.scale * center);
                } else {
                    visible = false;
                }
            }
            if game.player == i {
                let step = game.walk_cycle();
                tf.translation = at(
                    game.pos,
                    game.offset
                        + game.floor
                        + game.lift
                        + 0.11 * step.abs()
                        + 0.024 * (t * 3.1).sin(),
                );
                if obj.settings.face_movement {
                    tf.rotation = Quat::from_rotation_y(game.yaw - 0.30 * game.yaw.sin())
                        * Quat::from_rotation_z(0.085 * step);
                }
                if obj.kind == Kind::Traveler
                    && obj.settings.bloom_on_completion
                    && let Some(growth) = game.completion_growth()
                {
                    bloom = Some(
                        Transform::from_translation(
                            tf.translation + vec3(0.028, 2.025, 0.) * tf.scale,
                        )
                        .with_rotation(
                            Quat::from_rotation_x(-0.644)
                                * Quat::from_rotation_z(0.19 * (t * 3.).sin()),
                        )
                        .with_scale(tf.scale * growth),
                    );
                }
            }
        }
        if visible
            && obj.role == Role::Scenery
            && obj.kind.grounded()
            && obj.position[1].abs() < 0.1
        {
            lib.clearings.stamp(obj);
        }
        if visible && obj.kind == Kind::Campfire && obj.build.lit && fire_count < lib.fires.len() {
            let wet = lib.surface.as_ref().map_or_else(
                || level.terrain == Terrain::Creek && land::bank_distance(obj.pos()) < 0.,
                |f| f.surface(obj.pos()) == crate::terrain::Surface::Water,
            );
            if obj.role != Role::Scenery || obj.position[1] > 0. || !wet {
                lib.fires[fire_count] =
                    (tf.translation + Vec3::Y * tf.scale.y * 0.52).extend(obj.scale);
                fire_count += 1;
            }
        }
        if visible
            && obj.build.lit
            && fire_count < lib.fires.len()
            && let Some((source, reach)) = crate::village::light(obj.kind)
        {
            lib.fires[fire_count] = tf.transform_point(source).extend(obj.scale * reach);
            fire_count += 1;
        }
        let vis = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let material = if editor.play.is_none() && editor.selected.ids.contains(&i) {
            &canvas.selected
        } else if obj.role == Role::Player {
            &canvas.actor
        } else {
            &canvas.paint
        };
        if let Some((id, current, previous)) = lib.instances.get_mut(i) {
            if material.id() != *previous {
                commands
                    .entity(*id)
                    .insert(MeshMaterial3d(material.clone()));
                *previous = material.id();
            }
            if *current != mesh.id() {
                commands
                    .entity(*id)
                    .insert(Mesh3d(mesh.clone()))
                    .remove::<bevy::camera::primitives::Aabb>();
                *current = mesh.id();
            }
            if let Ok((mut transform, mut visibility, mut current_tag, no_shadow)) =
                objects.get_mut(*id)
            {
                transform.set_if_neq(tf);
                visibility.set_if_neq(vis);
                current_tag.set_if_neq(tag);
                if cast_shadow && no_shadow {
                    commands.entity(*id).remove::<NotShadowCaster>();
                } else if !cast_shadow && !no_shadow {
                    commands.entity(*id).insert(NotShadowCaster);
                }
            }
        } else {
            let id = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    tf,
                    vis,
                    tag,
                ))
                .id();
            if !cast_shadow {
                commands.entity(id).insert(NotShadowCaster);
            }
            lib.instances.push((id, mesh.id(), material.id()));
        }
    }
    if let Some(transform) = bloom {
        if let Some(entity) = lib.bloom {
            commands.entity(entity).insert(transform);
        } else {
            lib.bloom = Some(
                commands
                    .spawn((
                        Mesh3d(meshes.add(props::blossom())),
                        MeshMaterial3d(canvas.actor.clone()),
                        transform,
                        NotShadowCaster,
                    ))
                    .id(),
            );
        }
    } else if let Some(entity) = lib.bloom.take() {
        commands.entity(entity).despawn();
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Materials<'w> {
    library: Res<'w, Library>,
    pixels: ResMut<'w, Assets<Pixels>>,
    shading: ResMut<'w, Shading>,
}

fn camera(
    editor: Res<Editor>,
    time: Res<Time>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    mut rig: Single<(&mut Projection, &mut Transform), With<Rig>>,
    mut screen: Single<&mut Transform, (With<Screen>, Without<Rig>)>,
    mut materials: Materials,
) {
    let grid = editor.resolution();
    let output = if canvas.reference {
        editor.viewport
    } else {
        grid
    };
    for (handle, size) in [(&canvas.scene, grid * 2), (&canvas.output, output)] {
        if images.get(handle).unwrap().size() != size {
            images
                .get_mut(handle)
                .unwrap()
                .resize(bevy::render::render_resource::Extent3d {
                    width: size.x,
                    height: size.y,
                    depth_or_array_layers: 1,
                });
            if handle == &canvas.scene {
                // The resolve pass binds the scene texture, which a resize replaces.
                // Rebuild its bind group, now that the material no longer changes each frame.
                materials.pixels.get_mut(&canvas.pixels);
            }
        }
    }
    screen.scale = output.as_vec2().extend(1.);
    let density = editor.density();
    if let Projection::Orthographic(proj) = &mut *rig.0 {
        proj.scale = 0.5 / density;
    }
    let focus = editor.snapped_focus();
    // At map scale the near edge can extend behind the usual camera.
    let distance = (grid.y as f32 / density * (0.8 / 1.2) + 10.).max(CAMERA_OFFSET.length());
    rig.1.translation = CAMERA_OFFSET.normalize() * distance + at(focus, 0.);
    let level = &editor.level;
    let hero = editor
        .play
        .as_ref()
        .map(|p| p.pos)
        .or_else(|| level.player().map(|i| level.objects[i].pos()))
        .unwrap_or(Vec2::splat(500.));
    let weather = vec4(level.rain, level.snowfall, level.storm, level.fog) * 0.5;
    let hero_y = level.player().map_or(0., |i| {
        editor.play.as_ref().map_or_else(
            || level.objects[i].position[1] + level.height(hero),
            |g| g.floor + g.offset + g.lift,
        )
    });
    let shading = &mut *materials.shading;
    let m = &mut shading.scene;
    m.weather = weather;
    m.fires = materials.library.fires;
    m.clearings.clone_from(&materials.library.clearings);
    m.view_info = vec4(hero_y, density, 0., 0.);
    m.tracks = editor.play.as_ref().map_or([Vec4::ZERO; 32], |g| g.tracks);
    // The material's role picks ordinary, player or selection shading.
    m.player = vec4(hero.x, hero.y, 0., time.elapsed_secs());
    // Only the player's material animates its boots; the shader checks the role.
    m.walk_cycle = editor.play.as_ref().map_or(0., Play::walk_cycle);
    m.climate = vec4(
        level.wind,
        level.haze,
        f32::from(level.terrain == Terrain::Studio),
        // Painted landscapes use Sunmeadow's canopy scattering, including
        // over hills and water where a single shadow sample leaves hard cuts.
        f32::from(canvas.reference || (level.terrain == Terrain::Flat && level.beams > 0.)),
    );
    let p = &mut shading.pixels;
    p.state = vec4(
        level.light as u8 as f32,
        time.elapsed_secs(),
        level.beams,
        density,
    );
    let amount = if level.fireflies {
        f32::from(level.firefly_amount) / 100.
    } else {
        0.
    };
    p.weather = weather;
    p.offset = vec4(focus.x, focus.y, amount, level.lightning);
}
