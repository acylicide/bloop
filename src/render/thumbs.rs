//! Shelf thumbnails. Every built-in object, and the level's imports, are drawn again off screen
//! with the scene's own material, so the shelf shows the real object instead of an icon.
use super::*;
use bevy::camera::ClearColorConfig;

const RESOLVE: Handle<Shader> = uuid_handle!("cf703aac-6419-4992-949c-a681d8a0e75c");
pub const COLUMNS: usize = 12;
pub const ROWS: usize = 12;
/// Logical pixels per thumbnail. The shelf draws each one at twice this size.
pub const CELL: UVec2 = uvec2(56, 46);
/// World units per thumbnail at the camera's angle. Each object is scaled to fit inside.
const CELL_WORLD: Vec2 = vec2(2., 2. * 46. / 56.);
const OBJECTS: usize = 3;
const OUTPUT: usize = 4;
/// How often the swaying shelf pictures redraw. Drawing them is a second shadowed 3D view with
/// a target larger than the scene's. A 60 Hz display still redraws them on every frame, and a
/// faster one skips that GPU work in between, which the slow sway doesn't show.
const REFRESH: f32 = 1. / 60.;
/// How often still pictures redraw, for reduced motion. They only need to catch late shaders.
const STILL_REFRESH: f32 = 0.25;
/// Redraw on every frame for this long after the pictures change, so new art shows at once.
const SETTLE: f32 = 0.5;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Resolve {
    #[texture(0)]
    scene: Handle<Image>,
}
impl Material2d for Resolve {
    fn fragment_shader() -> ShaderRef {
        RESOLVE.into()
    }
}

/// A shelf camera, with the layer it draws when the pictures redraw.
#[derive(Component)]
struct Studio(usize);

/// A layer with nothing on it. Between redraws the shelf cameras look at it and skip clearing,
/// so their targets keep the last picture. Switching layers instead of turning the cameras off
/// keeps their views and textures alive. A camera off for three frames loses its cached
/// textures, and reallocating them on every redraw churned GPU memory.
const RESTING: usize = 5;

#[derive(Resource)]
pub struct Thumbnails {
    /// The atlas the editor shows, `COLUMNS` × `ROWS` cells of `CELL` logical pixels.
    pub output: Handle<Image>,
    /// Whether the shelf is on screen. The editor sets this every frame.
    pub wanted: bool,
    /// Holds every thumbnail still, for reduced motion.
    pub still: bool,
    paint: Handle<Paint>,
    builtins: bool,
    imports: Vec<(AssetId<Mesh>, Entity)>,
    /// When the pictures next redraw.
    next: f32,
    /// Redraw on every frame until then.
    settle_until: f32,
    /// Whether the last redraw was still, so a change of preference redraws at once.
    drawn_still: bool,
}

/// The atlas cell that shows `kind`, if it has one.
pub fn cell(kind: Kind) -> Option<usize> {
    match kind {
        Kind::Imported(i) => Some(PALETTE.len() + i).filter(|&c| c < COLUMNS * ROWS),
        kind => PALETTE.iter().position(|&k| k == kind),
    }
}

pub(super) fn build(app: &mut App) {
    app.add_plugins(Material2dPlugin::<Resolve>::default())
        .add_systems(Startup, setup.after(super::setup))
        .add_systems(Update, sync.after(sync_scene));
    load_internal_asset!(app, RESOLVE, "../../assets/thumbs.wgsl", Shader::from_wgsl);
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut resolve: ResMut<Assets<Resolve>>,
    mut paint: ResMut<Assets<Paint>>,
    mut textures: ResMut<EguiUserTextures>,
    mut shading: ResMut<Shading>,
) {
    let size = uvec2(COLUMNS as u32, ROWS as u32) * CELL;
    let scene = images.add(Image::new_target_texture(
        size.x * 2,
        size.y * 2,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    let output = images.add(image);
    textures.add_image(EguiTextureHandle::Strong(output.clone()));
    let clear = ClearColorConfig::Custom(Color::NONE);
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: -4,
            clear_color: clear,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scale: CELL_WORLD.x / (CELL.x * 2) as f32,
            ..OrthographicProjection::default_3d()
        }),
        RenderTarget::Image(scene.clone().into()),
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
        Msaa::Off,
        Tonemapping::None,
        ShadowFilteringMethod::Hardware2x2,
        ClusterConfig::None,
        RenderLayers::layer(OBJECTS),
        Studio(OBJECTS),
    ));
    // Lights only reach views on their layers, so the scene's sun never touches the shelf.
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
        RenderLayers::layer(OBJECTS),
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -3,
            clear_color: clear,
            ..default()
        },
        RenderTarget::Image(output.clone().into()),
        Msaa::Off,
        Tonemapping::None,
        RenderLayers::layer(OUTPUT),
        Studio(OUTPUT),
    ));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial2d(resolve.add(Resolve { scene })),
        Transform::from_scale(size.as_vec2().extend(1.)),
        RenderLayers::layer(OUTPUT),
    ));
    // Park the Traveler far away so nothing fades around it.
    shading.thumbs.player = vec4(1e4, 1e4, 0., 0.);
    shading.thumbs.view_info = vec4(0., CELL.x as f32 / CELL_WORLD.x, 1., 0.);
    commands.insert_resource(Thumbnails {
        output,
        wanted: true,
        still: false,
        paint: paint.add(Paint {
            role: Vec4::ZERO,
            state: shading.buffers.thumbs.clone(),
        }),
        builtins: false,
        imports: vec![],
        next: 0.,
        settle_until: 0.,
        drawn_still: false,
    });
}

/// Scales and places an object of `size` (half width, height, half depth) in its cell.
fn placement(cell: usize, size: Vec3) -> Transform {
    let column = (cell % COLUMNS) as f32 + 0.5 - COLUMNS as f32 * 0.5;
    let row = ROWS as f32 * 0.5 - (cell / COLUMNS) as f32 - 0.5;
    let center = vec2(column, row) * CELL_WORLD;
    // The camera shows heights at 0.8 and depths at 0.6 of their length.
    let tall = size.y * 0.8 + size.z * 1.2;
    let fit = (CELL_WORLD.x * 0.86 / (2. * size.x))
        .min(CELL_WORLD.y * 0.84 / tall)
        .min(3.);
    // Stack rows by height instead of depth, so every object stays near the middle of the map.
    let base = (center.y - 0.4 * size.y * fit) / 0.8;
    Transform::from_xyz(center.x, base, 0.).with_scale(Vec3::splat(fit))
}

fn size(obj: &Object, level: &Level) -> Vec3 {
    let mut size = obj.kind.bounds(level).max(Vec3::splat(0.05));
    if obj.kind.building() {
        size.x += obj.build.width * 0.5 - 1.;
        if obj.kind == Kind::Roof {
            size.y = obj.build.roof_height() + 0.26;
            size.z = obj.build.depth * 0.5 + obj.build.overhang + 0.08;
            size.x += obj.build.overhang;
        }
    }
    size
}

#[allow(clippy::too_many_arguments)]
fn sync(
    mut commands: Commands,
    mut thumbs: ResMut<Thumbnails>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shading: ResMut<Shading>,
    mut cameras: Query<(&mut Camera, &mut RenderLayers, &Studio)>,
    editor: Res<Editor>,
    time: Res<Time>,
) {
    let active = thumbs.wanted && editor.play.is_none() && !editor.standalone;
    for (mut camera, ..) in &mut cameras {
        if camera.is_active != active {
            camera.is_active = active;
        }
    }
    if !active {
        return;
    }
    let now = time.elapsed_secs();
    let material = MeshMaterial3d(thumbs.paint.clone());
    let spawn = |commands: &mut Commands, obj: &Object, cell, mesh| {
        let [r, g, b] = obj.settings.tint;
        commands
            .spawn((
                Mesh3d(mesh),
                material.clone(),
                placement(cell, size(obj, &editor.level)),
                MeshTag(u32::from_le_bytes([
                    !r,
                    !g,
                    !b,
                    obj.settings.particle_speed,
                ])),
                RenderLayers::layer(OBJECTS),
            ))
            .id()
    };
    if !thumbs.builtins {
        thumbs.builtins = true;
        thumbs.settle_until = now + SETTLE;
        for (cell, kind) in PALETTE.into_iter().enumerate() {
            let obj = Object::new(kind, Vec2::ZERO);
            let fitted = if kind.is_rock() {
                rocks::Placement::from(&obj).fitted(None, Terrain::Flat)
            } else if kind.grounded() {
                camp::Placement::from(&obj).fitted(None, Terrain::Flat)
            } else {
                None
            };
            let mesh = match fitted {
                Some(mesh) => meshes.add(mesh),
                None => library
                    .models
                    .entry((kind, obj.effect, obj.extensions))
                    .or_insert_with(|| meshes.add(props::mesh(kind, obj.effect, obj.extensions)))
                    .clone(),
            };
            spawn(&mut commands, &obj, cell, mesh);
        }
    }
    let assets = &editor.level.assets;
    if thumbs
        .imports
        .iter()
        .map(|(id, _)| *id)
        .ne(assets.iter().map(|a| a.mesh.id()))
    {
        thumbs.settle_until = now + SETTLE;
        for (_, entity) in thumbs.imports.drain(..) {
            commands.entity(entity).despawn();
        }
        for (i, asset) in assets.iter().enumerate() {
            let Some(cell) = cell(Kind::Imported(i)) else {
                break;
            };
            let obj = Object::new(Kind::Imported(i), Vec2::ZERO);
            let entity = spawn(&mut commands, &obj, cell, asset.mesh.clone());
            thumbs.imports.push((asset.mesh.id(), entity));
        }
    }
    if thumbs.still != thumbs.drawn_still {
        thumbs.settle_until = now + SETTLE;
    }
    // The atlas keeps its last picture while the cameras rest.
    let draw = now >= thumbs.next || now < thumbs.settle_until;
    for (mut camera, mut layers, studio) in &mut cameras {
        let (layer, clear) = if draw {
            (studio.0, ClearColorConfig::Custom(Color::NONE))
        } else {
            (RESTING, ClearColorConfig::None)
        };
        if !layers.intersects(&RenderLayers::layer(layer)) {
            *layers = RenderLayers::layer(layer);
            camera.clear_color = clear;
        }
    }
    if !draw {
        return;
    }
    thumbs.drawn_still = thumbs.still;
    thumbs.next = if thumbs.still {
        now + STILL_REFRESH
    } else {
        // Keep an even 60 per second on fast displays, without catching up after a pause.
        (thumbs.next + REFRESH).max(now)
    };
    let m = &mut shading.thumbs;
    if thumbs.still {
        m.climate.x = 0.;
    } else {
        m.climate.x = 0.6;
        m.player.w = now;
    }
}
