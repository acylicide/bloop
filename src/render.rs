use crate::{
    editor::Editor,
    forest,
    geometry::{Batch, Rng, at},
    land,
    level::*,
    props,
    rocks::Placement,
    terrain::{Bridge, Falls, Field},
};
use bevy::{
    asset::{load_internal_asset, uuid_handle},
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, ShadowFilteringMethod},
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureFormat,
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};
use bevy::{image::ImageSampler, light::NotShadowCaster};
use bevy_egui::{EguiGlobalSettings, EguiTextureHandle, EguiUserTextures, PrimaryEguiContext};
use std::{collections::HashMap, f32::consts::TAU};

const MEADOW: Handle<Shader> = uuid_handle!("e02760ae-6367-4e27-ba41-a5e651fc92db");
const PIXELS: Handle<Shader> = uuid_handle!("08000f94-ad0f-494e-a3bb-dd59354e45c0");
const CAMERA_OFFSET: Vec3 = vec3(0., 18., 24.);

pub struct MeadowRenderer;
impl Plugin for MeadowRenderer {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<Paint>::default(),
            Material2dPlugin::<Pixels>::default(),
        ))
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(ClearColor(Color::srgb_u8(21, 39, 48)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (sync_scene, camera).chain().after(crate::editor::simulate),
        );
        load_internal_asset!(app, MEADOW, "../assets/meadow.wgsl", Shader::from_wgsl);
        load_internal_asset!(app, PIXELS, "../assets/pixels.wgsl", Shader::from_wgsl);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct Paint {
    #[uniform(0)]
    player: Vec4,
    #[uniform(1)]
    climate: Vec4,
    #[uniform(2)]
    walk_cycle: f32,
    #[uniform(3)]
    tracks: [Vec4; 32],
    #[uniform(4)]
    weather: Vec4,
    #[uniform(5)]
    view_info: Vec4,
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
    #[uniform(1)]
    state: Vec4,
    #[uniform(2)]
    offset: Vec4,
    #[uniform(3)]
    weather: Vec4,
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
#[derive(Resource, Default)]
struct Library {
    rocks: HashMap<usize, (Placement, Option<Handle<Mesh>>)>,
    models: HashMap<(Kind, Effect, u8), Handle<Mesh>>,
    field: Option<std::sync::Arc<crate::terrain::Field>>,
    surface: Option<std::sync::Arc<Field>>,
    falls: Vec<Falls>,
    bridges: Vec<Bridge>,
    backgrounds: HashMap<Terrain, Vec<(Handle<Mesh>, bool)>>,
    terrain: Option<Terrain>,
    scenery: Vec<Entity>,
    instances: Vec<(Entity, AssetId<Mesh>, AssetId<Paint>)>,
    bloom: Option<Entity>,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Pixels>>,
    mut paint: ResMut<Assets<Paint>>,
    mut textures: ResMut<EguiUserTextures>,
    mut settings: ResMut<EguiGlobalSettings>,
) {
    settings.auto_create_primary_context = false;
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
        state: Vec4::ZERO,
        offset: Vec4::ZERO,
        weather: Vec4::ZERO,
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
    commands.insert_resource(Canvas {
        output,
        scene,
        paint: paint.add(Paint::default()),
        actor: paint.add(Paint::default()),
        selected: paint.add(Paint::default()),
        pixels,
        reference: std::env::args_os().any(|a| a == "--reference"),
    });
    commands.init_resource::<Library>();
}

fn background(
    terrain: Terrain,
    extent: Vec2,
    meshes: &mut Assets<Mesh>,
    field: Option<&Field>,
    bridges: &[Bridge],
    falls: &[Falls],
) -> Vec<(Handle<Mesh>, bool)> {
    let river = terrain == Terrain::Creek;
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
        land::meadow(&mut grass, &mut decor, &mut r, river, falls, extent);
        forest::forest(&mut decor, &mut r, extent);
        result.push((meshes.add(grass.finish()), false));
        result.push((meshes.add(decor.finish()), true));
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
    let level = &editor.level;
    let paint = MeshMaterial3d(canvas.paint.clone());
    let flat = level.terrain == Terrain::Flat;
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
    }
    if resized
        || lib.terrain != Some(level.terrain)
        || falls().ne(lib.falls.iter().copied())
        || ((flat || !lib.falls.is_empty()) && bridges().ne(lib.bridges.iter().copied()))
        || (flat
            && lib
                .field
                .as_ref()
                .is_none_or(|old| !std::sync::Arc::ptr_eq(old, &level.field)))
    {
        lib.rocks.clear();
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
                level.field.extent(),
                &mut meshes,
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
                        level.field.extent(),
                        &mut meshes,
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
        lib.rocks.remove(&(lib.instances.len() - 1));
        commands.entity(lib.instances.pop().unwrap().0).despawn();
    }
    let t = editor.elapsed;
    let mut bloom = None;
    for (i, obj) in level.objects.iter().enumerate() {
        let fitted = if obj.kind.is_rock() && obj.role == Role::Scenery {
            let placement = Placement::from(obj);
            if lib.rocks.get(&i).is_none_or(|(old, _)| *old != placement) {
                let mesh = placement
                    .fitted(lib.surface.as_deref(), level.terrain)
                    .map(|m| meshes.add(m));
                lib.rocks.insert(i, (placement, mesh));
            }
            lib.rocks[&i].1.as_ref()
        } else {
            lib.rocks.remove(&i);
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
    paint: ResMut<'w, Assets<Paint>>,
    pixels: ResMut<'w, Assets<Pixels>>,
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
    for (handle, actor) in [
        (&canvas.paint, 0.),
        (&canvas.actor, 1.),
        (&canvas.selected, 2.),
    ] {
        let m = materials.paint.get_mut(handle).unwrap();
        m.weather = weather;
        m.view_info = vec4(hero_y, density, 0., 0.);
        m.tracks = editor.play.as_ref().map_or([Vec4::ZERO; 32], |g| g.tracks);
        m.player = vec4(hero.x, hero.y, actor, time.elapsed_secs());
        m.walk_cycle = if handle == &canvas.actor {
            editor.play.as_ref().map_or(0., Play::walk_cycle)
        } else {
            0.
        };
        m.climate = vec4(
            level.wind,
            level.haze,
            f32::from(level.terrain == Terrain::Studio),
            // Painted landscapes use Sunmeadow's canopy scattering, including
            // over hills and water where a single shadow sample leaves hard cuts.
            f32::from(canvas.reference || (level.terrain == Terrain::Flat && level.beams > 0.)),
        );
    }
    let p = materials.pixels.get_mut(&canvas.pixels).unwrap();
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
