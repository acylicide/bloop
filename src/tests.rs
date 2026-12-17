mod features;
use super::*;
use bevy::mesh::VertexAttributeValues;
use editor::Editor;
use level::*;
use std::io::Cursor;

#[test]
fn ambient_fireflies_preserve_old_levels_and_disabled_amount() {
    let mut level: Level =
        serde_json::from_str(include_str!("../levels/amber-pines.mini.json")).unwrap();
    assert!(level.fireflies);
    assert_eq!(level.firefly_amount, 100);
    assert_eq!(level.lightning, 1.);
    level.fireflies = false;
    level.firefly_amount = 175;
    let saved = serde_json::to_string(&level).unwrap();
    assert_eq!(serde_json::from_str::<Level>(&saved).unwrap(), level);
    level.validate().unwrap();
    level.firefly_amount = 201;
    assert!(level.validate().is_err());
}

#[test]
fn creek_plays_from_the_embedded_level_and_restarts() {
    use KeyCode::*;
    use std::time::Duration;

    let mut level = Level::demo();
    level.objects[0].settings.bloom_on_completion = true;
    level
        .objects
        .push(Object::new(Kind::Spark, vec2(-11.6, -4.65)).into());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("creek.mini.json");
    std::fs::write(&path, serde_json::to_vec(&level).unwrap()).unwrap();
    let mut meshes = Assets::default();
    let editable = files::load(path.clone(), &mut meshes, false).unwrap();
    let embedded = files::load_embedded(&std::fs::read(path).unwrap(), &mut meshes).unwrap();
    assert_eq!(editable.level, embedded.level);
    assert!(editable.play.is_none());
    assert!(embedded.standalone);
    assert_eq!(embedded.play.as_ref().unwrap().total, 5);

    let mut app = App::new();
    let mut clock = Time::<()>::default();
    clock.advance_by(Duration::from_secs_f32(1. / 60.));
    app.insert_resource(clock)
        .insert_resource(embedded)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, editor::simulate);

    fn press(app: &mut App, keys: &[KeyCode]) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.reset_all();
        for &key in keys {
            input.press(key);
        }
        app.update();
    }

    let start = vec2(0., 2.1);
    for (key, axis, destination) in [
        (KeyD, 0, 3.8),
        (KeyA, 0, 0.),
        (ArrowDown, 1, 6.6),
        (ArrowLeft, 0, -8.92),
        (KeyW, 1, -3.3),
        (KeyA, 0, -11.6),
        (KeyW, 1, -4.65),
        (KeyS, 1, -3.27),
        (ArrowRight, 0, 1.66),
        (ArrowUp, 1, -6.55),
        (KeyS, 1, land::BRIDGE_Z),
        (KeyD, 0, 12.),
        (KeyS, 1, 2.2),
    ] {
        let distance = |app: &App| {
            let play = app.world().resource::<Editor>().play.as_ref().unwrap();
            (play.pos[axis] - destination).abs()
        };
        for _ in 0..250 {
            if distance(&app) < 0.06 {
                break;
            }
            press(&mut app, &[key, ShiftLeft]);
        }
        assert!(
            distance(&app) < 0.06,
            "blocked heading {key:?} to {destination}"
        );
    }

    let ed = app.world().resource::<Editor>();
    let play = ed.play.as_ref().unwrap();
    assert_eq!(play.score, 5);
    assert!(ed.level.objects[play.player].settings.bloom_on_completion);
    assert!(play.completion_growth().is_some());

    press(&mut app, &[KeyR]);
    let play = app.world().resource::<Editor>().play.as_ref().unwrap();
    assert_eq!(play.pos, start);
    assert_eq!(play.score, 0);
    assert_eq!(play.completion_growth(), None);
}

#[test]
fn editor_history_and_play_are_independent() {
    let mut ed = Editor::new(Level::empty(), None);
    ed.toggle_play();
    assert!(ed.play.is_none());
    ed.add(Kind::Traveler);
    ed.add(Kind::Spark);
    ed.duplicate();
    ed.delete();
    ed.history(false);
    assert_eq!(ed.level.objects.len(), 3);
    ed.history(true);
    assert_eq!(ed.level.objects.len(), 2);
    let initial = ed.level.clone();
    ed.toggle_play();
    let play = ed.play.as_mut().unwrap();
    play.walk(&ed.level, vec2(0.2, 0.));
    assert_eq!(play.score, 1);
    play.walk(&ed.level, vec2(1., 0.));
    ed.toggle_play();
    assert_eq!(ed.level, initial);
    ed.action(files::Action::Starter(files::Starter::Meadow));
    assert!(ed.confirm.is_some());
    assert!(ed.request.is_none());
}

#[test]
fn edited_bridge_and_collisions_change_play() {
    let mut level = Level::demo();
    level.objects[0].position = [3.9, 0., land::BRIDGE_Z];
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 4.8);
    assert!(play.pos.x > 8.6);
    level.objects[2].position[2] = 5.;
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 4.8);
    assert!(play.pos.x < 5.);
    level.terrain = Terrain::Studio;
    level
        .objects
        .push(Object::new(Kind::Cube, vec2(6., land::BRIDGE_Z)).into());
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 4.8);
    assert!((5.15..=5.26).contains(&play.pos.x));
    level.objects.last_mut().unwrap().visible = false;
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 4.8);
    assert!(play.pos.x > 8.);
}

#[test]
fn rejects_broken_levels() {
    let mut level = Level::demo();
    level.validate().unwrap();
    level.objects[0].kind = Kind::Imported(42);
    assert!(level.validate().is_err());
    level.objects[0].kind = Kind::Oak;
    level.objects[0].scale = 0.;
    assert!(level.validate().is_err());
    level.objects[0].scale = 1.;
    level.version = 127;
    assert!(level.validate().is_err());
}

#[test]
fn obj_is_triangulated_grounded_and_normalized() {
    let model = import::decode("obj", b"v 1 4 0\nv 5 4 0\nv 5 6 0\nv 1 6 0\nf 1 2 3 4\n").unwrap();
    assert_eq!(model.bounds, vec3(1., 1., 0.04));
    assert_eq!(model.mesh.count_vertices(), 6);
    let Some(VertexAttributeValues::Float32x3(p)) = model.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!()
    };
    assert!(p.contains(&[-1., 0., 0.]));
    assert!(p.contains(&[1., 1., 0.]));
    for format in ["obj", "glb", "png", "xyz"] {
        assert!(import::decode(format, b"bad").is_err());
    }
}

#[test]
fn glb_uses_node_transforms() {
    let mut json=br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],
    "bufferViews":[{"buffer":0,"byteLength":36}],
    "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
    "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
    "nodes":[{"mesh":0,"scale":[2,1,1]}],"scenes":[{"nodes":[0]}],"scene":0}"#.to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut glb = Vec::new();
    for word in [
        0x46546c67u32,
        2,
        64 + json.len() as u32,
        json.len() as u32,
        0x4e4f534a,
    ] {
        glb.extend(word.to_le_bytes());
    }
    glb.extend(json);
    glb.extend(36u32.to_le_bytes());
    glb.extend(0x004e4942u32.to_le_bytes());
    for x in [0f32, 0., 0., 1., 0., 0., 0., 1., 0.] {
        glb.extend(x.to_le_bytes());
    }
    let decoded = import::decode("glb", &glb).unwrap();
    assert_eq!(decoded.mesh.count_vertices(), 3);
    assert_eq!(decoded.bounds, vec3(1., 1., 0.04));
}

#[test]
fn sprites_merge_runs_and_skip_transparent_pixels() {
    let mut img = image::RgbaImage::new(3, 2);
    for x in 0..3 {
        img.put_pixel(x, 1, image::Rgba([255, 0, 0, 255]));
    }
    let mut png = Cursor::new(Vec::new());
    img.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let sprite = import::decode("png", png.get_ref()).unwrap();
    assert_eq!(sprite.mesh.count_vertices(), 4);
}

#[test]
fn viewport_drag_and_snap_work_with_pan_and_zoom() {
    use bevy_egui::egui::{Modifiers, Pos2};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Cube, vec2(1., 2.)).into());
    let mut ed = Editor::new(level, None);
    ed.focus = vec2(1., 2.);
    ed.zoom = 1.5;
    ed.snap = true;
    viewport_gesture(
        &mut ed,
        Pos2::new(400., 280.),
        Pos2::new(477., 327.),
        Modifiers::NONE,
    );
    assert_eq!(ed.selected.only(), Some(0));
    assert_eq!(ed.level.objects[0].pos(), vec2(2., 3.));
}

#[test]
fn gameplay_roles_are_independent_of_mesh() {
    let mut level = Level::empty();
    let mut hero = Object::new(Kind::Cube, Vec2::ZERO);
    hero.role = Role::Player;
    let mut star = Object::new(Kind::Rock, Vec2::X);
    star.role = Role::Pickup;
    level
        .objects
        .extend([hero, star].map(crate::level::Shared::from));
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X);
    assert!(play.pos.abs_diff_eq(Vec2::X, 1e-5));
    assert_eq!(play.score, 1);
}

fn compare_queries(n: usize, samples: usize) {
    use std::{hint::black_box, time::Instant};
    let mut rng = geometry::Rng(349043);
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    for _ in 1..n {
        let mut obj = Object::new(
            Kind::Rock,
            vec2(rng.range(-13.6, 13.6), rng.range(-9.3, 9.3)),
        );
        obj.scale = rng.range(0.06, 0.3);
        level.objects.push(obj.into());
    }
    let points: Vec<_> = (0..samples)
        .map(|_| vec2(rng.range(-13.6, 13.6), rng.range(-9.3, 9.3)))
        .collect();
    let start = Instant::now();
    let play = Play::start(&level).unwrap();
    let build = start.elapsed();
    let start = Instant::now();
    let scan: Vec<_> = black_box(&points)
        .iter()
        .map(|&p| {
            level.objects[1..]
                .iter()
                .any(|o| o.blocks(p - Vec2::X * 0.05, p))
        })
        .collect();
    let linear = start.elapsed();
    let start = Instant::now();
    let grid: Vec<_> = black_box(&points)
        .iter()
        .map(|&p| play.blocked(&level, p - Vec2::X * 0.05, p))
        .collect();
    let indexed = start.elapsed();
    assert_eq!(scan, grid);
    println!(
        "{samples} movement queries, {n} objects: build {build:?}, scan {linear:?}, grid {indexed:?}, {:.1}x",
        linear.as_secs_f64() / indexed.as_secs_f64()
    );
}

#[test]
fn grid_matches_full_scan() {
    compare_queries(150, 2000);
}

#[test]
#[ignore = "run with --release -- --ignored --nocapture for timings"]
fn benchmark_collision_queries() {
    compare_queries(10000, 50000);
}

#[test]
fn explorer_selection_and_group_edits_preserve_offsets() {
    let mut ed = Editor::default();
    ed.selected.click(0, false, false, None);
    ed.selected.click(2, true, false, None);
    ed.selected.click(5, true, true, Some(&[0, 2, 4, 5, 7]));
    assert_eq!(
        ed.selected.ids.iter().copied().collect::<Vec<_>>(),
        [0, 2, 4, 5]
    );
    ed.selected.click(2, true, false, None);
    ed.selected.click(4, false, true, None);
    assert_eq!(
        ed.selected.ids.iter().copied().collect::<Vec<_>>(),
        [2, 3, 4]
    );
    ed.search = "spark".into();
    ed.select_all();
    assert_eq!(ed.selected.ids.len(), 4);
    let offset = ed.level.objects[5].pos() - ed.level.objects[4].pos();
    ed.move_selection(Vec2::splat(50.));
    assert!((ed.level.objects[5].pos() - ed.level.objects[4].pos()).abs_diff_eq(offset, 1e-5));
    ed.level.validate().unwrap();
    ed.record();
    ed.selected.click(0, true, false, None);
    let originals = ed.level.clone();
    ed.duplicate();
    assert_eq!(ed.level.objects.len(), originals.objects.len() + 5);
    assert_eq!(
        ed.level
            .objects
            .iter()
            .filter(|o| o.role == Role::Player)
            .count(),
        1
    );
    ed.delete();
    assert_eq!(ed.level, originals);
    ed.history(false);
    assert_eq!(ed.level.objects.len(), originals.objects.len() + 5);
    ed.history(false);
    assert_eq!(ed.level, originals);
}

#[test]
fn strokes_are_continuous_reversible_and_frame_rate_independent() {
    use terrain::{Brush, Stroke, Surface};
    let mut ed = Editor::new(Level::empty(), None);
    let level = &mut ed.level;
    assert_eq!(level.terrain, Terrain::Flat);
    assert!(level.field.pristine());
    let mut stroke = Stroke::new(&level.field, -Vec2::X * 4.);
    for _ in 0..5 {
        stroke.apply(&mut level.field, Vec2::X * 4., Brush::Raise, 1., 0.4);
    }
    assert_eq!(level.height(Vec2::ZERO), 0.4);
    assert!(
        level
            .field
            .unproject(vec2(0., -0.4 * 0.8 / 0.6), level.terrain)
            .length()
            < 0.001
    );
    for surface in [
        Surface::Grass,
        Surface::Sand,
        Surface::Dirt,
        Surface::Ice,
        Surface::Water,
        Surface::Ground,
    ] {
        let mut stroke = Stroke::new(&level.field, -Vec2::X * 4.);
        stroke.apply(
            &mut level.field,
            Vec2::X * 4.,
            Brush::Paint(surface),
            0.5,
            0.,
        );
        for i in -15..16 {
            assert_eq!(level.surface(Vec2::X * (i as f32 * 0.25)), surface);
        }
        if surface == Surface::Water {
            assert_eq!(level.height(Vec2::ZERO), 0.);
        }
    }
    Stroke::new(&level.field, Vec2::ZERO).apply(
        &mut level.field,
        Vec2::ZERO,
        Brush::Lower,
        1.,
        0.7,
    );
    assert_eq!(level.height(Vec2::ZERO), -0.7);
    ed.record();
    Stroke::new(&ed.level.field, Vec2::ZERO).apply(
        &mut ed.level.field,
        Vec2::ZERO,
        Brush::Flatten,
        1.,
        0.,
    );
    ed.record();
    assert_eq!(ed.level.height(Vec2::ZERO), 0.);
    ed.history(false);
    assert_eq!(ed.level.height(Vec2::ZERO), -0.7);
    ed.history(false);
    assert!(ed.level.field.pristine());
    ed.history(true);
    assert_eq!(ed.level.height(Vec2::ZERO), -0.7);
}

#[test]
fn brush_input_sweeps_the_viewport() {
    use bevy_egui::egui::{Modifiers, Pos2};
    use terrain::{Brush, Surface};
    let mut ed = Editor::new(Level::empty(), None);
    ed.focus = Vec2::ZERO;
    ed.brush = Some(Brush::Paint(Surface::Sand));
    viewport_gesture(
        &mut ed,
        Pos2::new(200., 305.),
        Pos2::new(600., 305.),
        Modifiers::NONE,
    );
    for x in [-4., 0., 4.] {
        assert_eq!(ed.level.surface(vec2(x, 0.)), Surface::Sand);
    }
}

#[test]
fn all_presets_keep_viewport_edits_through_history_save_and_play() {
    use bevy_egui::egui::{Modifiers, pos2};
    use terrain::{Brush, Surface};
    for terrain in [
        Terrain::Flat,
        Terrain::Creek,
        Terrain::Meadow,
        Terrain::Studio,
    ] {
        let mut level = Level {
            terrain,
            ..Level::empty()
        };
        level
            .objects
            .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
        let mut ed = Editor::new(level, None);
        ed.focus = Vec2::ZERO;
        for brush in [Brush::Paint(Surface::Sand), Brush::Raise] {
            ed.brush = Some(brush);
            viewport_gesture(&mut ed, pos2(320., 305.), pos2(480., 305.), Modifiers::NONE);
            ed.record();
        }
        assert_eq!(ed.level.height(Vec2::ZERO), ed.strength);
        ed.history(false);
        assert_eq!(ed.brush, Some(Brush::Raise));
        assert_eq!(ed.level.height(Vec2::ZERO), 0.);
        assert_eq!(ed.level.surface(Vec2::ZERO), Surface::Sand);
        ed.history(true);
        let loaded: Level =
            serde_json::from_slice(&serde_json::to_vec(&ed.level).unwrap()).unwrap();
        loaded.validate().unwrap();
        assert_eq!(loaded.terrain, terrain);
        let play = Play::start(&loaded).unwrap();
        assert_eq!(play.floor, ed.strength);
        assert_eq!(play.surface(&loaded, Vec2::ZERO), Surface::Sand);
    }
}

#[test]
fn dirt_and_ice_replace_water_and_reach_lua_after_reload() {
    use terrain::{Brush, Stroke, Surface};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, -Vec2::X).into());
    level.script = "function update(dt, game) game.message = game.surface end".into();
    let mut ed = Editor::new(level, None);
    for (surface, center, radius) in [
        (Surface::Water, Vec2::ZERO, 3.),
        (Surface::Dirt, -Vec2::X, 1.25),
        (Surface::Ice, Vec2::X, 1.25),
    ] {
        Stroke::for_level(&ed.level, center).apply(
            &mut ed.level.field,
            center,
            Brush::Paint(surface),
            radius,
            0.,
        );
        ed.record();
    }
    ed.history(false);
    assert_eq!(ed.level.surface(Vec2::X), Surface::Water);
    ed.history(true);
    let saved: Level = serde_json::from_slice(&serde_json::to_vec(&ed.level).unwrap()).unwrap();
    saved.validate().unwrap();
    let mut game = Play::start(&saved).unwrap();
    game.update(&saved, default());
    assert_eq!(game.message, "Dirt");
    game.walk(&saved, Vec2::X * 2.);
    assert!(game.pos.abs_diff_eq(Vec2::X, 0.001));
    game.update(&saved, default());
    assert_eq!(game.message, "Ice");
    game.walk(&saved, Vec2::X * 2.);
    assert!(game.pos.x < 2.5);
}

#[test]
fn creek_can_be_repainted_without_losing_the_river_or_other_edits() {
    use terrain::{Brush, Falls, Field, Stroke, Surface};
    let mut level = Level::demo();
    let river = vec2(land::creek(0.).0, 0.);
    let upstream = vec2(land::creek(-4.).0, -4.);
    assert_eq!(level.surface(river), Surface::Water);
    Stroke::for_level(&level, river).apply(&mut level.field, river, Brush::Raise, 0.6, 0.5);
    assert!(level.field.pristine());
    Stroke::for_level(&level, river).apply(
        &mut level.field,
        river,
        Brush::Paint(Surface::Ground),
        1.,
        0.,
    );
    Stroke::for_level(&level, river).apply(&mut level.field, river, Brush::Raise, 0.6, 0.5);
    let level: Level = serde_json::from_slice(&serde_json::to_vec(&level).unwrap()).unwrap();
    for waterfall in [false, true] {
        let mut level = level.clone();
        if waterfall {
            level
                .objects
                .push(Object::new(Kind::Waterfall, Vec2::ZERO).into());
        }
        let falls: Vec<_> = Falls::active(&level, None).collect();
        let field = Field::with_falls(&level, &falls).unwrap();
        let play = Play::start(&level).unwrap();
        assert_eq!(field.height(river), 0.5);
        assert_eq!(field.height(river), level.height(river));
        for (p, surface) in [(river, Surface::Ground), (upstream, Surface::Water)] {
            assert_eq!(field.surface(p), surface);
            assert_eq!(level.surface(p), surface);
            assert_eq!(play.surface(&level, p), surface);
        }
        if waterfall {
            assert_eq!(play.surface(&level, Vec2::Y), Surface::Water);
        }
    }
}

#[test]
fn scripted_level_roundtrips_and_opens_a_real_crossing() {
    let level: Level =
        serde_json::from_str(include_str!("../levels/firefly-crossing.mini.json")).unwrap();
    level.validate().unwrap();
    assert_eq!(
        level,
        serde_json::from_slice::<Level>(&serde_json::to_vec(&level).unwrap()).unwrap()
    );
    assert!(
        level
            .objects
            .iter()
            .any(|o| o.kind == Kind::Particles && o.effect == Effect::Petals)
    );
    let mut game = Play::start(&level).unwrap();
    let tick = script::Input {
        dt: 1. / 60.,
        ..default()
    };
    game.update(&level, tick);
    assert_eq!(game.script_error, None);
    assert!(game.message.contains("west"));
    game.pos = vec2(-0.2, 0.);
    game.walk(&level, Vec2::X * 4.5);
    assert!(game.pos.x < 1.);
    for obj in level
        .objects
        .iter()
        .filter(|o| o.role == Role::Pickup && o.pos().x < 0.)
    {
        game.pos = obj.pos();
        game.update(&level, tick);
    }
    assert_eq!(game.score, 2);
    game.update(&level, tick);
    assert!(game.message.contains("open"));
    game.pos = vec2(-0.2, 0.);
    game.walk(&level, Vec2::X * 4.5);
    assert!(game.pos.x > 4.);
    let mut restarted = Play::start(&level).unwrap();
    restarted.update(&level, tick);
    assert!(restarted.message.contains("west"));
}

#[test]
fn lua_state_input_and_resource_limits() {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    level.script = script::EXAMPLE.into();
    let mut game = Play::start(&level).unwrap();
    let input = script::Input {
        dt: 0.05,
        dir: Vec2::X,
        space: true,
        ..default()
    };
    game.update(&level, input);
    game.update(
        &level,
        script::Input {
            space: false,
            ..input
        },
    );
    assert!((game.pos.x - 1.125).abs() < 0.001);
    assert_eq!(game.message, "Recharging...");
    for source in [
        "function update(",
        "while true do end",
        "function update(dt,g) while true do end end",
        "function update(dt,g) g.speed = 0/0 end",
        "function update(dt,g) g.x = 1/0 end",
        "function update(dt,g) g.hidden[999] = true end",
        "function update(dt,g) local x='abc' for i=1,30 do x=x..x end end",
    ] {
        level.script = source.into();
        let mut game = Play::start(&level).unwrap();
        game.update(&level, input);
        assert!(game.script_error.is_some(), "{source}");
        assert!(game.script.is_none());
        assert!((game.pos.x - 0.1875).abs() < 0.001);
    }
    level.script="assert(os==nil and io==nil and require==nil and load==nil and debug==nil) function update() end".into();
    assert!(script::Runtime::new(&level).is_ok());
}

#[test]
fn old_levels_load_and_invalid_fields_are_rejected() {
    let mut level: Level =
        serde_json::from_str(include_str!("../levels/amber-pines.mini.json")).unwrap();
    level.validate().unwrap();
    assert!(level.script.is_empty() && level.field.pristine());
    assert!(
        level
            .objects
            .iter()
            .all(|o| o.settings == ObjectSettings::default())
    );
    level.field = serde_json::from_str(r#"{"heights":[0.0],"tiles":[]}"#).unwrap();
    assert!(level.validate().is_err());
}

#[test]
fn settings_follow_history_duplicates_and_saved_levels() {
    let mut ed = Editor::new(Level::empty(), None);
    ed.add(Kind::Particles);
    let custom = ObjectSettings {
        height: 1.5,
        tint: [10, 22, 234],
        particle_speed: 65,
        message: "Welcome!".into(),
        message_radius: 3.,
        ..default()
    };
    ed.level.objects[0].settings = custom.clone();
    ed.record();
    ed.history(false);
    assert_eq!(ed.level.objects[0].settings, ObjectSettings::default());
    ed.history(true);
    ed.duplicate();
    assert_eq!(ed.level.objects[1].settings, custom);
    let mut loaded: Level =
        serde_json::from_slice(&serde_json::to_vec(&ed.level).unwrap()).unwrap();
    assert_eq!(loaded, ed.level);
    loaded.validate().unwrap();
    for bad in [
        ObjectSettings {
            height: 0.,
            ..default()
        },
        ObjectSettings {
            walk_speed: f32::NAN,
            ..default()
        },
        ObjectSettings {
            sprint_speed: 21.,
            ..default()
        },
        ObjectSettings {
            particle_speed: 201,
            ..default()
        },
        ObjectSettings {
            pickup_radius: -1.,
            ..default()
        },
        ObjectSettings {
            bob_height: 3.,
            ..default()
        },
        ObjectSettings {
            message: "a".repeat(161),
            ..default()
        },
        ObjectSettings {
            message_radius: 11.,
            ..default()
        },
    ] {
        loaded.objects[0].settings = bad;
        assert!(loaded.validate().is_err());
    }
}

#[test]
fn movement_settings_combine_with_lua_and_fixed_facing() {
    let mut level = Level::empty();
    let mut hero = Object::new(Kind::Cube, Vec2::ZERO);
    hero.role = Role::Player;
    hero.yaw = 30.;
    hero.settings.face_movement = false;
    hero.settings.walk_speed = 2.;
    hero.settings.sprint_speed = 8.;
    level.objects.push(hero.into());
    level.script = "function update(dt, game) game.speed = 0.5 end".into();
    let mut play = Play::start(&level).unwrap();
    let input = script::Input {
        dt: 0.05,
        dir: Vec2::X,
        ..default()
    };
    play.update(&level, input);
    assert!((play.pos.x - 0.05).abs() < 1e-5);
    play.update(
        &level,
        script::Input {
            sprint: true,
            ..input
        },
    );
    assert!((play.pos.x - 0.25).abs() < 1e-5);
    assert_eq!(play.yaw, 30f32.to_radians());
}

#[test]
fn nearby_hints_respect_distance_visibility_and_script_priority() {
    let mut level = Level::empty();
    let mut far = Object::new(Kind::Sign, Vec2::X * 4.);
    far.settings.message = "East".into();
    far.settings.message_radius = 5.;
    let mut near = Object::new(Kind::Mushroom, -Vec2::X);
    near.settings.message = "West".into();
    let mut hidden = near.clone();
    hidden.visible = false;
    hidden.position[0] = 0.;
    hidden.settings.message = "Hidden".into();
    level.objects.extend(
        [Object::new(Kind::Traveler, Vec2::ZERO), far, near, hidden]
            .map(crate::level::Shared::from),
    );
    level.script =
        "function update(dt,g) if g.space then g.message='Script' end g.hidden[3]=g.sprint end"
            .into();
    let mut play = Play::start(&level).unwrap();
    play.update(&level, default());
    assert_eq!(play.hud_message(&level), "West");
    play.update(
        &level,
        script::Input {
            space: true,
            ..default()
        },
    );
    assert_eq!(play.hud_message(&level), "Script");
    play.update(
        &level,
        script::Input {
            sprint: true,
            ..default()
        },
    );
    assert_eq!(play.hud_message(&level), "East");
    play.pos = Vec2::Y * 6.;
    play.update(&level, default());
    assert!(play.hud_message(&level).is_empty());
}

#[test]
fn scaled_pickups_trigger_along_the_path_and_notices_expire() {
    let mut level = Level::empty();
    let mut tiny = Object::new(Kind::Spark, Vec2::X * 0.33);
    tiny.scale = 0.05;
    tiny.settings.pickup_radius = 0.1;
    tiny.settings.bob_height = 0.;
    tiny.settings.message = "Tiny".into();
    assert_eq!(tiny.bob_offset(1., 1), 0.);
    let mut wide = Object::new(Kind::Spark, Vec2::X * 6.);
    wide.scale = 2.;
    wide.settings.pickup_radius = 2.;
    wide.settings.message = "Wide".into();
    level.objects.extend(
        [Object::new(Kind::Traveler, Vec2::ZERO), tiny, wide].map(crate::level::Shared::from),
    );
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X);
    assert_eq!(play.score, 1);
    assert_eq!(play.hud_message(&level), "Tiny");
    play.walk(&level, Vec2::X * 1.1);
    assert_eq!(play.score, 2);
    assert_eq!(play.hud_message(&level), "Wide");
    play.update(
        &level,
        script::Input {
            dt: 2.,
            ..default()
        },
    );
    assert!(play.hud_message(&level).is_empty());
    assert_eq!(play.score, 2);
}

#[test]
fn bridge_height_matches_the_stretched_model() {
    let mut level = Level::empty();
    let mut bridge = Object::new(Kind::Bridge, Vec2::ZERO);
    bridge.scale = 2.;
    bridge.settings.height = 1.5;
    assert_eq!(bridge.transform().scale, vec3(2., 3., 2.));
    level
        .objects
        .extend([Object::new(Kind::Traveler, Vec2::ZERO), bridge].map(crate::level::Shared::from));
    let play = Play::start(&level).unwrap();
    assert_eq!(
        play.deck_height(&level, Vec2::ZERO),
        Some(3. * land::bridge_height(6.2))
    );
}

fn viewport_gesture(
    ed: &mut Editor,
    a: bevy_egui::egui::Pos2,
    b: bevy_egui::egui::Pos2,
    modifiers: bevy_egui::egui::Modifiers,
) {
    use bevy_egui::egui::{self, Event, PointerButton, Pos2, Rect, Vec2 as Size};
    let ctx = egui::Context::default();
    let mut frame = |events: Vec<Event>| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Size::new(800., 610.))),
            events,
            modifiers,
            ..default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    viewport::draw(ui, ed, egui::TextureId::User(0));
                });
        });
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers,
    };
    frame(vec![]);
    frame(vec![Event::PointerMoved(a), button(a, true)]);
    frame(vec![Event::PointerMoved(b)]);
    frame(vec![button(b, false)]);
}

#[test]
fn selected_object_handles_rotate_and_resize_without_moving() {
    use bevy_egui::egui::{Modifiers, pos2};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Cube, Vec2::ZERO).into());
    let mut ed = Editor::new(level, None);
    ed.focus = Vec2::ZERO;
    ed.selected.set(Some(0));
    ed.snap = true;
    // At 50 pixels per unit the radius is 68 px. Drag the +Z side toward +X.
    let pivot = pos2(400., 305.);
    viewport_gesture(&mut ed, pos2(400., 346.), pos2(468., 307.), Modifiers::NONE);
    assert_eq!(ed.level.objects[0].yaw, 90.);
    ed.record();
    let red = bevy_egui::egui::vec2(1.04, 1.04 * 0.6) * 68.;
    viewport_gesture(&mut ed, pivot + red, pivot + red * 2., Modifiers::NONE);
    assert_eq!(ed.selected.only(), Some(0));
    let obj = &ed.level.objects[0];
    assert_eq!(obj.pos(), Vec2::ZERO);
    assert_eq!(obj.yaw, 90.);
    assert!((obj.scale - 2.).abs() < 0.001);
    ed.record();
    ed.history(false);
    assert_eq!(ed.level.objects[0].scale, 1.);
    assert_eq!(ed.level.objects[0].yaw, 90.);
    ed.history(false);
    assert_eq!(ed.level.objects[0].yaw, 0.);
    ed.history(true);
    ed.history(true);
    let saved: Level = serde_json::from_slice(&serde_json::to_vec(&ed.level).unwrap()).unwrap();
    saved.validate().unwrap();
    assert_eq!(saved.objects[0], ed.level.objects[0]);
}

#[test]
fn height_and_left_scale_handles_change_only_their_own_value() {
    use bevy_egui::egui::{Modifiers, pos2, vec2 as size};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Cube, Vec2::ZERO).into());
    let mut ed = Editor::new(level, None);
    ed.focus = Vec2::ZERO;
    ed.selected.set(Some(0));
    let original = ed.level.objects[0].clone();
    let pivot = pos2(400., 305.);

    // Height projects upward at 0.8, and the grip sits 1.72 radii above the base.
    let green = size(0., -1.72 * 0.8) * 68.;
    viewport_gesture(&mut ed, pivot + green, pivot + green * 2., Modifiers::NONE);
    let mut expected = original.clone();
    expected.settings.height = ed.level.objects[0].settings.height;
    assert!((expected.settings.height - 2.).abs() < 0.001);
    assert_eq!(ed.level.objects[0], expected);
    ed.record();
    ed.history(false);
    assert_eq!(ed.level.objects[0], original);

    let blue = size(-1.04, 1.04 * 0.6) * 68.;
    viewport_gesture(&mut ed, pivot + blue, pivot + blue * 1.5, Modifiers::NONE);
    let mut expected = original.clone();
    expected.scale = ed.level.objects[0].scale;
    assert!((expected.scale - 1.5).abs() < 0.001);
    assert_eq!(ed.level.objects[0], expected);

    // Dragging past the center stops at the smallest valid values.
    ed.level.objects[0] = original;
    viewport_gesture(&mut ed, pivot + green, pivot - green, Modifiers::NONE);
    viewport_gesture(&mut ed, pivot + blue, pivot - blue, Modifiers::NONE);
    assert_eq!(ed.level.objects[0].settings.height, 0.1);
    assert_eq!(ed.level.objects[0].scale, 0.05);
    ed.level.validate().unwrap();
}

#[test]
fn large_objects_rotate_from_the_front_of_the_ring_at_any_zoom() {
    use bevy_egui::egui::{Modifiers, pos2, vec2 as size};
    for zoom in [0.55, 1., 4.] {
        let mut level = Level::empty();
        level
            .objects
            .push(Object::new(Kind::Oak, Vec2::ZERO).into());
        let mut ed = Editor::new(level, None);
        ed.focus = Vec2::ZERO;
        ed.selected.set(Some(0));
        ed.zoom = zoom;
        // The oak is wide enough to reach the 108 px limit at every zoom.
        let pivot = pos2(400., 305.);
        let start = pivot + size(0., 0.6) * 108.;
        viewport_gesture(&mut ed, start, pivot + size(108., 0.), Modifiers::NONE);
        let obj = &ed.level.objects[0];
        assert_eq!(obj.yaw, 90., "zoom {zoom}");
        assert_eq!(obj.pos(), Vec2::ZERO, "zoom {zoom}");
        // The trunk covers the back of the ring, so dragging there moves the tree.
        ed.level.objects[0].yaw = 0.;
        let back = pivot - size(0., 0.6) * 108.;
        viewport_gesture(&mut ed, back, back + size(60., 0.), Modifiers::NONE);
        assert_eq!(ed.level.objects[0].yaw, 0., "zoom {zoom}");
        assert!(ed.level.objects[0].pos().x > 0., "zoom {zoom}");
    }
}

#[test]
fn back_of_the_ring_rotates_an_oak_where_it_shows_beside_the_trunk() {
    use bevy_egui::egui::{Modifiers, pos2, vec2 as size};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Oak, Vec2::ZERO).into());
    let mut ed = Editor::new(level, None);
    ed.focus = Vec2::ZERO;
    ed.selected.set(Some(0));
    let pivot = pos2(400., 305.);
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let start = pivot + size(cos, -sin * 0.6) * 108.;
    viewport_gesture(&mut ed, start, pivot + size(108., 0.), Modifiers::NONE);
    let obj = &ed.level.objects[0];
    assert_eq!(obj.yaw, 330.);
    assert_eq!(obj.pos(), Vec2::ZERO);
}

#[test]
fn viewport_picks_the_stretched_bobbing_pickup() {
    use bevy_egui::egui::{Modifiers, pos2};
    let mut pickup = Object::new(Kind::Cube, Vec2::ZERO);
    pickup.role = Role::Pickup;
    pickup.settings.height = 3.;
    pickup.settings.bob_height = 2.;
    let mut level = Level::empty();
    level.objects.push(pickup.into());
    let mut ed = Editor::new(level, None);
    ed.focus = Vec2::ZERO;
    ed.elapsed = std::f32::consts::FRAC_PI_2 / 2.7;
    let top = pos2(400., 125.);
    viewport_gesture(&mut ed, top, top, Modifiers::NONE);
    assert_eq!(ed.selected.only(), Some(0));
    let ground = pos2(400., 300.);
    viewport_gesture(&mut ed, ground, ground, Modifiers::NONE);
    assert_eq!(ed.selected.only(), None);
}

#[test]
fn viewport_modifier_clicks_box_selection_and_group_drag() {
    use bevy_egui::egui::{Modifiers, pos2};
    let mut level = Level::empty();
    for x in [-2., 0., 2.] {
        level
            .objects
            .push(Object::new(Kind::Cube, vec2(x, 0.)).into());
    }
    let mut ed = Editor::new(level, None);
    ed.focus = Vec2::ZERO;
    let left = pos2(300., 285.);
    let right = pos2(500., 285.);
    viewport_gesture(&mut ed, left, left, Modifiers::NONE);
    viewport_gesture(&mut ed, right, right, Modifiers::COMMAND);
    assert_eq!(ed.selected.ids.iter().copied().collect::<Vec<_>>(), [0, 2]);
    viewport_gesture(&mut ed, left, pos2(350., 285.), Modifiers::NONE);
    assert_eq!(ed.level.objects[0].pos(), -Vec2::X);
    assert_eq!(ed.level.objects[1].pos(), Vec2::ZERO);
    assert_eq!(ed.level.objects[2].pos(), Vec2::X * 3.);
    viewport_gesture(&mut ed, pos2(220., 200.), pos2(415., 330.), Modifiers::NONE);
    assert_eq!(ed.selected.ids.iter().copied().collect::<Vec<_>>(), [0, 1]);
}

#[test]
fn object_scripts_follow_level_and_observe_pickups() {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    level.script = "function update(dt,g) g.message='level' end".into();
    for _ in 0..2 {
        let mut spark = Object::new(Kind::Spark, Vec2::ZERO);
        spark.script="local n=0 function update(dt,g,o) n=n+1 if o.taken then g.message=g.message .. o.id .. n end end".into();
        level.objects.push(spark.into());
    }
    let level: Level = serde_json::from_slice(&serde_json::to_vec(&level).unwrap()).unwrap();
    let mut game = Play::start(&level).unwrap();
    game.update(&level, Default::default());
    game.update(&level, Default::default());
    assert_eq!(game.script_error, None);
    assert_eq!(game.message, "level2232");
}

#[test]
fn extended_props_follow_rotation_and_scale() {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    for kind in [Kind::Bridge, Kind::Rock, Kind::Cube] {
        let mut o = Object::new(kind, Vec2::ZERO);
        o.yaw = 90.;
        o.scale = 2.;
        o.extensions = 6;
        level.objects.truncate(1);
        level.objects.push(o.into());
        let game = Play::start(&level).unwrap();
        if kind == Kind::Bridge {
            assert!(game.deck_height(&level, Vec2::Y * 12.).is_some());
            assert!(game.deck_height(&level, Vec2::X * 12.).is_none());
        } else {
            assert!(game.blocked(&level, vec2(4., 6.), vec2(0., 6.)));
            assert!(!game.blocked(&level, vec2(7., 0.), vec2(6., 0.)));
        }
        let mesh = props::mesh(kind, Effect::default(), 6);
        assert!(mesh.count_vertices() > 0);
    }
}

#[test]
fn snowy_walk_and_weather_roundtrip() {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    terrain::Stroke::new(&level.field, Vec2::ZERO).apply(
        &mut level.field,
        Vec2::ZERO,
        terrain::Brush::Paint(terrain::Surface::Snow),
        2.,
        1.,
    );
    level.rain = 0.4;
    level.snowfall = 1.;
    level.storm = 0.3;
    level.lightning = 0.6;
    level.fog = 0.8;
    assert_eq!(level.height(Vec2::ZERO), 0.23);
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X);
    assert!(play.tracks[0].y * play.tracks[1].y < 0.);
    assert_eq!(
        serde_json::from_str::<Level>(&serde_json::to_string(&level).unwrap()).unwrap(),
        level
    );
    level.fog = 3.;
    assert!(level.validate().is_err());
    level.fog = 0.;
    level.lightning = -1.;
    assert!(level.validate().is_err());
}

#[test]
fn high_path_supports_two_crossing_routes() {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, vec2(-3.2, 0.)).into());
    level
        .objects
        .push(Object::new(Kind::Path, Vec2::ZERO).into());
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 3.2);
    assert_eq!(play.deck_height(&level, play.pos), Some(2.4));
    play.walk(&level, Vec2::X * 3.2);
    assert!(play.pos.x > 3.);
    level.objects[0].position = [0., 0., -2.];
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::Y * 2.);
    assert_eq!(play.deck_height(&level, play.pos), None);
    play.walk(&level, Vec2::Y * 2.);
    assert!(play.pos.y > 1.9);
}

#[test]
fn waterfall_carves_a_rotated_basin_and_restores_the_original_field() {
    use terrain::{Brush, Stroke, Surface};
    let mut level = Level::empty();
    let mut fall = Object::new(Kind::Waterfall, Vec2::ZERO);
    fall.yaw = 90.;
    fall.scale = 1.5;
    level
        .objects
        .extend([Object::new(Kind::Traveler, Vec2::X * 5.), fall].map(crate::level::Shared::from));
    let p = Vec2::X * 2.;
    Stroke::new(&level.field, p).apply(&mut level.field, p, Brush::Raise, 1., 0.6);
    level.script = "function update(dt,g) g.hidden[2] = g.space end".into();
    let original = level.field.clone();
    let mut game = Play::start(&level).unwrap();
    assert_eq!(game.surface(&level, p), Surface::Water);
    assert_eq!(game.surface(&level, -p), Surface::Ground);
    game.walk(&level, -Vec2::X * 4.);
    assert!(game.pos.x > 3.);
    game.update(
        &level,
        script::Input {
            space: true,
            ..default()
        },
    );
    assert_eq!(game.surface(&level, p), Surface::Ground);
    game.walk(&level, p - game.pos);
    assert!((game.floor - 0.6).abs() < 0.001);
    assert_eq!(level.field, original);
    game.update(&level, default());
    assert_eq!(game.surface(&level, p), Surface::Water);
    assert_eq!(game.floor, 0.);
}

#[test]
fn rotating_a_cave_rotates_the_opening_and_overhang_has_one_wall() {
    let mut level = Level::empty();
    let mut cave = Object::new(Kind::Cave, Vec2::ZERO);
    cave.yaw = 90.;
    level
        .objects
        .extend([Object::new(Kind::Traveler, -Vec2::X * 3.), cave].map(crate::level::Shared::from));
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::X * 6.);
    assert!(game.pos.x > 2.9);
    level.objects[0].position = [0., 0., -3.];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::Y * 6.);
    assert!(game.pos.y < -2.);
    level.objects[1].kind = Kind::Overhang;
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::Y * 6.);
    assert!((0.9..1.1).contains(&game.pos.y));
    level.objects[1].settings.height = 0.7;
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::Y * 6.);
    assert!(game.pos.y < -1.25);
}

#[test]
fn stacked_bridge_and_path_keep_obstacles_and_pickups_on_their_floor() {
    let mut level = Level::empty();
    let mut bridge = Object::new(Kind::Bridge, Vec2::ZERO);
    bridge.yaw = 90.;
    let mut high = Object::new(Kind::Spark, Vec2::ZERO);
    high.position[1] = 2.4;
    level.objects.extend(
        [
            Object::new(Kind::Traveler, -Vec2::X * 3.2),
            Object::new(Kind::Path, Vec2::ZERO),
            bridge,
            Object::new(Kind::Spark, Vec2::ZERO),
            high,
            Object::new(Kind::Cube, Vec2::X),
        ]
        .map(crate::level::Shared::from),
    );
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::X * 3.2);
    assert_eq!(game.floor, 2.4);
    assert!(game.pickup_age(4).is_some() && game.pickup_age(3).is_none());
    game.walk(&level, Vec2::X * 3.2);
    assert!(game.pos.x > 3.);
    level.objects[0].position = [0., 0., -3.];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::Y * 3.);
    assert!((game.floor - land::bridge_height(6.2)).abs() < 0.001);
    assert!(game.pickup_age(3).is_some() && game.pickup_age(4).is_none());
    game.walk(&level, Vec2::Y * 3.);
    assert!(game.pos.y > 2.9);
    level.objects[0].position = [0., 2.4, 0.];
    let mut game = Play::start(&level).unwrap();
    assert_eq!(game.floor, 2.4);
    game.walk(&level, Vec2::X * 3.2);
    assert_eq!(game.floor + game.offset, 0.);
}

#[test]
fn snow_tracks_keep_spacing_on_diagonals_and_skip_water_and_decks() {
    use terrain::{Brush, Stroke, Surface};
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    Stroke::new(&level.field, Vec2::ZERO).apply(
        &mut level.field,
        Vec2::ZERO,
        Brush::Paint(Surface::Snow),
        4.,
        0.,
    );
    let mut game = Play::start(&level).unwrap();
    let d = Vec2::ONE.normalize();
    game.walk(&level, d * 2.5);
    for (i, track) in game.tracks[..5].iter().enumerate() {
        assert!((track.xy().dot(d) - (i + 1) as f32 * 0.48).abs() < 0.001);
        assert!(track.zw().abs_diff_eq(d, 0.001));
        assert_eq!(track.xy().dot(d.perp()) > 0., i % 2 == 0);
    }
    let water = vec2(0.125, 0.125);
    Stroke::new(&level.field, water).apply(
        &mut level.field,
        water,
        Brush::Paint(Surface::Water),
        0.2,
        0.,
    );
    assert_eq!(level.height(Vec2::ZERO), 0.);
    level
        .objects
        .push(Object::new(Kind::Bridge, Vec2::ZERO).into());
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::X * 1.6);
    assert!(game.pos.x > 1.5);
    assert!(game.tracks.iter().all(|t| *t == Vec4::ZERO));
}

#[test]
fn resize_preserves_world_samples_and_is_undoable() {
    use terrain::{Brush, Stroke, Surface};
    let mut ed = Editor::new(Level::empty(), None);
    let at = vec2(-4.75, 3.5);
    for brush in [Brush::Paint(Surface::Sand), Brush::Raise] {
        Stroke::new(&ed.level.field, at).apply(&mut ed.level.field, at, brush, 1., 0.8);
    }
    let old = ed.level.clone();
    let mut legacy = serde_json::to_value(&old).unwrap();
    legacy["field"].as_object_mut().unwrap().remove("size");
    assert_eq!(serde_json::from_value::<Level>(legacy).unwrap(), old);
    ed.terrain_size = [55, 32];
    ed.resize_terrain();
    assert_eq!(ed.level.height(at), 0.8);
    assert_eq!(ed.level.surface(at), Surface::Sand);
    assert_eq!(ed.level.surface(vec2(24., 12.)), Surface::Ground);
    assert_eq!(ed.level.field.resized([28, 19]).unwrap(), *old.field);
    ed.history(false);
    assert_eq!(ed.level, old);
    assert_eq!(ed.terrain_size, [28, 19]);
    ed.history(true);
    assert_eq!(ed.terrain_size, [55, 32]);
    ed.focus = vec2(24., 12.);
    ed.add(Kind::Tree(Species::Willow));
    ed.terrain_size = [28, 19];
    ed.resize_terrain();
    assert_eq!(ed.level.field.size(), [55, 32]);
    assert!(ed.status.contains("Willow"));
    ed.delete();
    ed.resize_terrain();
    assert_eq!(ed.level, old);
    assert_eq!(ed.focus, ed.level.field.limit());
}

#[test]
fn enlarged_terrain_paints_saves_and_plays_to_the_new_edges() {
    use terrain::{Brush, Falls, Field, MAX_SIZE, Stroke, Surface};
    let mut ed = Editor::new(Level::empty(), None);
    ed.terrain_size = MAX_SIZE;
    ed.resize_terrain();
    let saved = serde_json::to_string(&ed.level).unwrap();
    let mut level: Level = serde_json::from_str(&saved).unwrap();
    assert_eq!(level.field.size(), MAX_SIZE);
    assert!(level.field.resized([65, 19]).is_none());
    assert!(level.field.resized([28, 0]).is_none());
    let p = vec2(22., 16.);
    Stroke::new(&level.field, p).apply(&mut level.field, p, Brush::Paint(Surface::Snow), 1.5, 0.);
    assert_eq!(level.surface(p), Surface::Snow);
    assert_eq!(level.height(p), 0.23);
    level.objects.extend(
        [
            Object::new(Kind::Traveler, p),
            Object::new(Kind::Spark, p + Vec2::X),
            Object::new(Kind::Basalt, p + Vec2::X * 3.),
            Object::new(Kind::Waterfall, -p),
        ]
        .map(crate::level::Shared::from),
    );
    level.script = "function update(dt,g) if g.space then g.x=90 g.z=-90 end end".into();
    let level: Level = serde_json::from_slice(&serde_json::to_vec(&level).unwrap()).unwrap();
    level.validate().unwrap();
    let falls: Vec<_> = Falls::active(&level, None).collect();
    let field = Field::with_falls(&level, &falls).unwrap();
    assert_eq!(field.surface(-p + Vec2::Y), Surface::Water);
    assert!(
        field
            .scene_mesh(&[], &falls, Terrain::Flat)
            .0
            .count_vertices()
            > 0
    );
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X * 6.);
    assert_eq!(play.score, 1);
    assert!((23.8..24.1).contains(&play.pos.x));
    play.update(
        &level,
        script::Input {
            space: true,
            ..default()
        },
    );
    assert_eq!(play.pos, level.field.limit() * vec2(1., -1.));
    let edge = play.pos;
    play.walk(&level, vec2(2., -2.));
    assert_eq!(play.pos, edge);
}

#[test]
fn tree_pairs_share_branch_geometry_and_only_live_crowns_have_leaves() {
    use geometry::{BARK, LEAF};
    let mut foliage = None;
    for species in [
        Species::Birch,
        Species::Maple,
        Species::Willow,
        Species::Cypress,
    ] {
        let living = Kind::Tree(species);
        let dead = Kind::DeadTree(species);
        let mut scene = Level::empty();
        for kind in [living, dead] {
            assert!(PALETTE.contains(&kind));
            scene.objects.push(Object::new(kind, Vec2::ZERO).into());
        }
        let decoded: Level = serde_json::from_slice(&serde_json::to_vec(&scene).unwrap()).unwrap();
        assert_eq!(decoded, scene);
        assert!(scene.objects[0].radius > 0.);
        assert_eq!(scene.objects[0].radius, scene.objects[1].radius);
        let tree = props::mesh(living, Effect::default(), 0);
        let bare = props::mesh(dead, Effect::default(), 0);
        let kinds = |mesh: &Mesh| {
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!()
            };
            uv.iter().map(|v| v[0]).collect::<Vec<_>>()
        };
        let Some(VertexAttributeValues::Float32x4(colors)) = tree.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!()
        };
        let materials = kinds(&tree);
        assert!(materials.contains(&LEAF));
        for (&kind, &[r, g, b, _]) in materials.iter().zip(colors) {
            if kind == LEAF {
                // Brightness varies across the crown, but all four trees share one hue.
                let hue = vec3(r, g, b).normalize();
                assert!(hue.abs_diff_eq(*foliage.get_or_insert(hue), 1e-5));
            }
        }
        assert!(kinds(&bare).iter().all(|&k| k == BARK));
        assert!(mesh_positions(&tree).starts_with(mesh_positions(&bare)));
    }
}

fn mesh_positions(mesh: &Mesh) -> &[[f32; 3]] {
    let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!()
    };
    p
}

#[test]
fn rock_library_has_six_distinct_profiles_with_one_material() {
    let mut heights = Vec::new();
    for kind in PALETTE.into_iter().filter(|k| k.is_rock()) {
        let mesh = props::mesh(kind, Effect::default(), 0);
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!()
        };
        let stone = geometry::rgb(rocks::STONE).extend(1.).to_array();
        assert!(colors.iter().all(|c| *c == stone), "{kind:?}");
        let size = mesh_positions(&mesh)
            .iter()
            .map(|&v| Vec3::from(v).abs())
            .fold(Vec3::ZERO, Vec3::max);
        assert!(size.cmple(kind.bounds(&Level::empty())).all(), "{kind:?}");
        assert!(!heights.contains(&size.y));
        heights.push(size.y);
    }
    assert!(heights.len() >= 6);
}

#[test]
fn fitted_rocks_follow_each_rotated_section_and_water_depth() {
    use terrain::{Brush, Stroke, Surface};
    let center = vec2(3., 1.);
    for kind in PALETTE.into_iter().filter(|k| k.is_rock()) {
        let mut level = Level::empty();
        let spacing = rocks::spacing(kind);
        let end = center - Vec2::Y * spacing * 2.;
        Stroke::new(&level.field, end).apply(&mut level.field, end, Brush::Raise, 2.4, 1.);
        let mut o = Object::new(kind, center);
        o.yaw = 90.;
        o.scale = 2.;
        o.settings.height = 0.5;
        o.extensions = 2;
        let mesh = rocks::Placement::from(&o)
            .fitted(Some(&level.field), level.terrain)
            .unwrap();
        let p = mesh_positions(&mesh);
        let height = |x: f32| {
            p.iter()
                .filter(|v| (v[0] - x).abs() < 0.65)
                .map(|v| v[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(height(spacing) > height(-spacing) + 0.4, "{kind:?}");
        assert!(p.iter().flatten().all(|v| v.is_finite()));
        assert!(o.radius > 0.);
    }
    let o = Object::new(Kind::RiverRock, Vec2::ZERO);
    let placement = rocks::Placement::from(&o);
    let mut flat = Level::empty();
    assert!(placement.fitted(Some(&flat.field), flat.terrain).is_none());
    let peak = |mesh: &Mesh| {
        mesh_positions(mesh)
            .iter()
            .map(|v| v[1])
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let dry = peak(&rocks::mesh(o.kind, 0));
    for (radius, depth) in [(0.2, 0.035), (3., 0.215)] {
        let p = Vec2::splat(0.125);
        Stroke::new(&flat.field, p).apply(
            &mut flat.field,
            p,
            Brush::Paint(Surface::Water),
            radius,
            0.,
        );
        let wet = placement.fitted(Some(&flat.field), flat.terrain).unwrap();
        assert!((dry - peak(&wet) - depth).abs() < 0.001);
    }
}

#[test]
fn camp_kit_roundtrips_and_responds_to_painted_surfaces() {
    use terrain::{Brush, Stroke, Surface};
    let mut level: Level =
        serde_json::from_str(include_str!("../levels/cedar-camp.mini.json")).unwrap();
    level.validate().unwrap();
    assert_eq!(
        serde_json::from_slice::<Level>(&serde_json::to_vec(&level).unwrap()).unwrap(),
        level
    );
    let at = Vec2::ZERO;
    Stroke::new(&level.field, at).apply(&mut level.field, at, Brush::Paint(Surface::Snow), 4., 0.);
    let uv = |mesh: &Mesh| {
        let Some(VertexAttributeValues::Float32x2(data)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!()
        };
        data.clone()
    };
    for kind in PALETTE.into_iter().filter(|k| k.is_camp()) {
        assert!(level.objects.iter().any(|o| o.kind == kind));
        let o = Object::new(kind, at);
        let mesh = camp::Placement::from(&o)
            .fitted(Some(&level.field), level.terrain)
            .unwrap();
        assert!(
            mesh_positions(&mesh)
                .iter()
                .flatten()
                .all(|v| v.is_finite())
        );
        let tags = uv(&mesh);
        assert!(
            tags.iter().any(|&[k, v]| k <= geometry::WOOD && v == 1.),
            "{kind:?}"
        );
        if kind == Kind::Tent {
            assert!(tags.iter().any(|&[k, _]| k == geometry::CANVAS));
            assert!(tags.iter().all(|&[k, v]| k != geometry::CANVAS || v == 0.));
            assert!(tags.iter().any(|&[k, v]| k == geometry::WOOD && v == 1.));
        }
    }
    let fire = Object::new(Kind::Campfire, at);
    let dry = props::mesh(Kind::Campfire, Effect::default(), 0);
    assert!(uv(&dry).iter().any(|&[k, _]| k == geometry::FLAME));
    Stroke::new(&level.field, at).apply(&mut level.field, at, Brush::Paint(Surface::Water), 3., 0.);
    let wet = camp::Placement::from(&fire)
        .fitted(Some(&level.field), level.terrain)
        .unwrap();
    assert!(
        uv(&wet)
            .iter()
            .all(|&[k, _]| k != geometry::FLAME && k != geometry::EMBER)
    );
    level.objects[0].build.depth = 42.;
    assert!(level.validate().is_err());
}

#[test]
fn rotated_runs_follow_each_post_and_close_the_downhill_gap() {
    use terrain::{Brush, Stroke};
    let mut level = Level::empty();
    let end = vec2(0., -4.5);
    Stroke::new(&level.field, end).apply(&mut level.field, end, Brush::Raise, 2.4, 1.);
    for kind in [Kind::Wall, Kind::WindowWall, Kind::Fence, Kind::Roof] {
        let mut o = Object::new(kind, Vec2::ZERO);
        o.yaw = 90.;
        o.scale = 1.5;
        o.settings.height = 0.5;
        o.extensions = 2;
        let mesh = camp::Placement::from(&o)
            .fitted(Some(&level.field), level.terrain)
            .unwrap();
        let top = |sign: f32| {
            mesh_positions(&mesh)
                .iter()
                .filter(|p| p[0] * sign > 2.65)
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(top(1.) > top(-1.) + 0.15, "{kind:?}");
        if kind != Kind::Roof {
            assert!(o.blocks(vec2(0.7, -4.3), vec2(0.1, -4.3)));
            assert!(!o.blocks(vec2(0.7, -5.2), vec2(0.1, -5.2)));
        }
    }
    let center = Vec2::ZERO;
    Stroke::new(&level.field, center).apply(&mut level.field, center, Brush::Lower, 0.89, 1.);
    let wall = Object::new(Kind::Wall, center);
    let mesh = camp::Placement::from(&wall)
        .fitted(Some(&level.field), level.terrain)
        .unwrap();
    assert!(
        mesh_positions(&mesh)
            .iter()
            .any(|v| v[0].abs() < 0.2 && v[1] + level.height(center) < 0.1)
    );
}

#[test]
fn snapped_corners_and_split_bays_keep_offsets_and_history() {
    let mut level = Level::empty();
    let mut wall = Object::new(Kind::Wall, vec2(0.21, 0.11));
    wall.yaw = 90.;
    wall.scale = 1.25;
    wall.extensions = 2;
    wall.position[1] = 0.7;
    let other = Object::new(Kind::Fence, Vec2::ZERO);
    level.objects = vec![wall.clone().into(), other.into()];
    let mut ed = Editor::new(level.clone(), None);
    let at = ed.snap_target(1, vec2(1.16, 3.98));
    assert!(at.distance(vec2(1.21, 3.86)) < 0.00001);
    ed.split_bays(0);
    assert_eq!(ed.level.objects.len(), 4);
    for (i, id) in [0, 2, 3].into_iter().enumerate() {
        let o = &ed.level.objects[id];
        assert_eq!(o.extensions, 0);
        assert_eq!(o.position[1], 0.7);
        assert!(
            o.pos()
                .distance(wall.pos() + Vec2::Y * (1. - i as f32) * 2.5)
                < 0.001
        );
    }
    ed.history(false);
    assert_eq!(ed.level, level);
}

#[test]
fn doors_interact_only_in_play_and_keep_jambs_solid() {
    let mut level = Level::empty();
    level.objects = vec![
        Object::new(Kind::Traveler, vec2(0., 0.9)).into(),
        Object::new(Kind::Door, Vec2::ZERO).into(),
    ];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, vec2(0., -2.));
    assert!(game.pos.y > 0.3);
    assert_eq!(game.hud_message(&level), "E  Open door");
    let interact = script::Input {
        interact: true,
        ..default()
    };
    game.update(&level, interact);
    assert!(!level.objects[1].build.open);
    let door = &game.scene.as_ref().unwrap().objects[1];
    assert!(door.build.open);
    assert!(door.blocks(vec2(0.8, 0.6), vec2(0.8, 0.1)));
    game.update(
        &level,
        script::Input {
            dir: -Vec2::Y,
            dt: 0.1,
            ..default()
        },
    );
    game.update(&level, interact);
    assert!(game.scene.as_ref().unwrap().objects[1].build.open);
    game.update(
        &level,
        script::Input {
            dir: -Vec2::Y,
            dt: 0.2,
            ..default()
        },
    );
    assert!(game.pos.y < -0.5);
    game.update(&level, interact);
    assert!(!game.scene.as_ref().unwrap().objects[1].build.open);
}

#[test]
fn roof_edges_and_joined_fence_styles_are_independent() {
    use camp::{Fence, Placement, Roof};
    let mut level = Level::empty();
    let mut o = Object::new(Kind::Roof, Vec2::ZERO);
    o.extensions = 2;
    o.build.depth = 4.;
    o.build.rise = 2.;
    for style in [Roof::Flat, Roof::Gable, Roof::Shed] {
        o.build.roof = style;
        let mesh = Placement::from(&o).fitted(None, Terrain::Flat).unwrap();
        let top = mesh_positions(&mesh)
            .iter()
            .map(|p| p[1])
            .fold(0., f32::max);
        assert!((top - o.build.roof_height()).abs() < 0.3);
    }
    level.objects.push(o.into());
    let mut ed = Editor::new(level, None);
    ed.split_bays(0);
    let parts = &ed.level.objects;
    assert!(parts[0].build.left && !parts[0].build.right);
    assert!(!parts[1].build.left && !parts[1].build.right);
    assert!(!parts[2].build.left && parts[2].build.right);
    assert_eq!(parts[1].pos(), Vec2::ZERO);
    let mut fence = Object::new(Kind::Fence, Vec2::ZERO);
    fence.extensions = 12;
    fence.build.width = 1.5;
    let counts = [Fence::Rails, Fence::Cross, Fence::Picket].map(|style| {
        fence.build.fence = style;
        let mesh = Placement::from(&fence).fitted(None, Terrain::Flat).unwrap();
        mesh_positions(&mesh).len()
    });
    assert!(counts[0] < counts[1] && counts[1] < counts[2]);
}

const VILLAGE_KIT: [Kind; 27] = [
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
];

fn shading(mesh: &Mesh) -> &[[f32; 2]] {
    let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        panic!()
    };
    uv
}

#[test]
fn village_and_garden_kits_sit_on_one_shelf_and_fit_their_bounds() {
    let mut scene = Level::empty();
    for kind in PALETTE {
        let shelves = [
            kind.is_tree(),
            kind.is_plant(),
            kind.is_rock(),
            kind.is_camp(),
            kind.is_village(),
            kind.is_landmark(),
            kind.is_waterside(),
        ];
        let count = shelves.iter().filter(|&&s| s).count();
        assert!(count <= 1, "{kind:?}");
        if VILLAGE_KIT.contains(&kind) {
            assert_eq!(count, 1, "{kind:?}");
        }
    }
    for kind in VILLAGE_KIT {
        assert!(PALETTE.contains(&kind) && !kind.label().is_empty());
        let mesh = props::mesh(kind, Effect::default(), 0);
        let p = mesh_positions(&mesh);
        assert!(p.len() > 24 && p.iter().flatten().all(|v| v.is_finite()));
        let size = p
            .iter()
            .map(|&[x, y, z]| vec3(x.abs(), y, z.abs()))
            .fold(Vec3::ZERO, Vec3::max);
        let bounds = kind.bounds(&scene);
        // Picking boxes hug the model: nothing pokes out and little is empty.
        assert!(size.cmple(bounds + 0.02).all(), "{kind:?} {size} {bounds}");
        assert!(size.cmpge(bounds * 0.75).all(), "{kind:?} {size} {bounds}");
        let mut o = Object::new(kind, Vec2::ZERO);
        o.build.windows = kind == Kind::BrickWall;
        o.build.low = kind == Kind::StoneWall;
        o.build.dressed = kind != Kind::Table;
        o.build.crop = camp::Crop::Carrot;
        scene.objects.push(o.into());
    }
    scene.validate().unwrap();
    let decoded: Level = serde_json::from_slice(&serde_json::to_vec(&scene).unwrap()).unwrap();
    assert_eq!(decoded, scene);
}

#[test]
fn stairs_climb_one_tread_at_a_time_and_block_their_sides() {
    use village::{STAIR_RISE, STAIR_RUN, STAIR_STEPS, STAIR_TREAD};
    let front = STAIR_RUN * 0.5;
    let heights: Vec<f32> = (0..STAIR_STEPS)
        .map(|i| {
            village::stair_height(vec2(0., front - STAIR_TREAD * (i as f32 + 0.5)), 1.).unwrap()
        })
        .collect();
    assert!(
        heights
            .windows(2)
            .all(|w| (w[1] - w[0] - STAIR_RISE).abs() < 1e-5)
    );
    assert_eq!(village::stair_height(vec2(1.1, 0.), 1.), None);
    let mut level = Level::empty();
    let mut stairs = Object::new(Kind::Stairs, Vec2::ZERO);
    stairs.extensions = 1;
    level.objects.extend(
        [Object::new(Kind::Traveler, vec2(0.5, front + 1.)), stairs]
            .map(crate::level::Shared::from),
    );
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, vec2(0., -4.));
    let top = STAIR_RISE * STAIR_STEPS as f32;
    assert!((game.floor - top).abs() < 1e-4, "{}", game.floor);
    assert!(game.pos.y < -front + 0.2);
    game.walk(&level, vec2(0., 4.));
    assert_eq!(game.floor, 0.);
    assert!(game.pos.y > front);
    level.objects[0].position = [-4., 0., -0.6];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, vec2(3., 0.));
    assert_eq!(game.floor, 0.);
    assert!(game.pos.x < -1.9);
    // A second flight set on the first one's landing height keeps climbing.
    let mut upper = level.objects[1].clone();
    upper.position = [0., top, -STAIR_RUN];
    level.objects.push(upper);
    level.objects[0].position = [0.5, 0., front + 1.];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, vec2(0., -6.));
    assert!((game.floor - top * 2.).abs() < 1e-4, "{}", game.floor);
}

#[test]
fn village_options_lamps_and_painted_surfaces_change_the_model() {
    use terrain::{Brush, Stroke, Surface};
    let fit = |o: &Object| {
        camp::Placement::from(o)
            .fitted(None, Terrain::Flat)
            .unwrap_or_else(|| camp::mesh(o.kind, o.extensions))
    };
    let peak = |mesh: &Mesh| {
        mesh_positions(mesh)
            .iter()
            .map(|v| v[1])
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let glazed = |mesh: &Mesh| {
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!()
        };
        colors.iter().any(|c| c[2] > c[0] + 0.1)
    };
    for kind in [Kind::StoneWall, Kind::BrickWall] {
        let mut o = Object::new(kind, Vec2::ZERO);
        let tall = fit(&o);
        assert!(peak(&tall) > 2.3 && !glazed(&tall), "{kind:?}");
        o.build.windows = true;
        assert!(glazed(&fit(&o)), "{kind:?}");
        o.build.low = true;
        assert!(peak(&fit(&o)) < 1.4, "{kind:?}");
    }
    let mut crops = Object::new(Kind::Crops, Vec2::ZERO);
    let reach = |mesh: &Mesh| {
        mesh_positions(mesh)
            .iter()
            .map(|v| v[2].abs())
            .fold(0., f32::max)
    };
    let shallow = reach(&fit(&crops));
    crops.build.depth = 4.;
    assert!(reach(&fit(&crops)) > shallow + 0.9);
    let wheat = mesh_positions(&fit(&crops)).len();
    crops.build.crop = camp::Crop::Cabbage;
    assert_ne!(mesh_positions(&fit(&crops)).len(), wheat);
    for kind in PALETTE
        .into_iter()
        .filter(|k| k.lights() && *k != Kind::Campfire)
    {
        assert!(village::light(kind).is_some(), "{kind:?}");
        let mut o = Object::new(kind, Vec2::ZERO);
        assert!(shading(&fit(&o)).iter().any(|&[k, _]| k == geometry::SPARK));
        o.build.lit = false;
        assert!(shading(&fit(&o)).iter().all(|&[k, _]| k != geometry::SPARK));
    }
    let mut level = Level::empty();
    let at = Vec2::ZERO;
    Stroke::new(&level.field, at).apply(&mut level.field, at, Brush::Paint(Surface::Snow), 4., 0.);
    for kind in VILLAGE_KIT.into_iter().filter(|k| k.grounded()) {
        let mesh = camp::Placement::from(&Object::new(kind, at))
            .fitted(Some(&level.field), level.terrain)
            .unwrap();
        assert!(
            mesh_positions(&mesh)
                .iter()
                .flatten()
                .all(|v| v.is_finite())
        );
        assert!(
            shading(&mesh)
                .iter()
                .any(|&[k, v]| k <= geometry::WOOD && v == 1.),
            "{kind:?} keeps no snow"
        );
    }
}

const WATERSIDE_KIT: [Kind; 8] = [
    Kind::Swing,
    Kind::PicnicCloth,
    Kind::Fountain,
    Kind::Lighthouse,
    Kind::Boat,
    Kind::Dock,
    Kind::Pier,
    Kind::PondBridge,
];

const SPANS: [camp::Span; 3] = [camp::Span::Arched, camp::Span::Stone, camp::Span::Plank];

fn colors(mesh: &Mesh) -> &[[f32; 4]] {
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!()
    };
    colors
}

#[test]
fn park_and_waterside_kits_sit_on_one_shelf_and_fit_their_bounds() {
    let mut scene = Level::empty();
    for kind in WATERSIDE_KIT {
        let shelves = [
            kind.is_tree(),
            kind.is_plant(),
            kind.is_rock(),
            kind.is_camp(),
            kind.is_village(),
            kind.is_landmark(),
            kind.is_waterside(),
        ];
        assert_eq!(shelves.iter().filter(|&&s| s).count(), 1, "{kind:?}");
        assert!(PALETTE.contains(&kind) && kind.grounded() && !kind.label().is_empty());
        let mesh = props::mesh(kind, Effect::default(), 0);
        let p = mesh_positions(&mesh);
        assert!(p.len() > 24 && p.iter().flatten().all(|v| v.is_finite()));
        let size = p
            .iter()
            .map(|&[x, y, z]| vec3(x.abs(), y, z.abs()))
            .fold(Vec3::ZERO, Vec3::max);
        let bounds = kind.bounds(&scene);
        // Picking boxes hug the model: nothing pokes out and little is empty.
        assert!(size.cmple(bounds + 0.02).all(), "{kind:?} {size} {bounds}");
        assert!(size.cmpge(bounds * 0.75).all(), "{kind:?} {size} {bounds}");
        let mut o = Object::new(kind, Vec2::ZERO);
        o.build.span = camp::Span::Stone;
        o.build.dressed = kind != Kind::Boat;
        o.build.lit = kind != Kind::Dock;
        o.build.right = kind != Kind::Pier;
        if kind.modular() {
            o.extensions = 2;
        }
        scene.objects.push(o.into());
    }
    // Every bridge style stays inside the picking box of the default one.
    let bounds = Kind::PondBridge.bounds(&scene);
    for span in SPANS {
        let b = camp::Build {
            span,
            ..Default::default()
        };
        let mut m = geometry::Batch::default();
        waterside::assemble(&mut m, Kind::PondBridge, &[-1., 1.], b);
        for &[x, y, z] in mesh_positions(&m.finish()) {
            assert!(
                vec3(x.abs(), y, z.abs()).cmple(bounds + 0.02).all(),
                "{span:?}"
            );
        }
    }
    scene.validate().unwrap();
    let decoded: Level = serde_json::from_slice(&serde_json::to_vec(&scene).unwrap()).unwrap();
    assert_eq!(decoded, scene);
}

/// A flat level with a round pond of `radius` at the middle.
fn pond(radius: f32) -> Level {
    use terrain::{Brush, Stroke, Surface};
    let mut level = Level::empty();
    Stroke::new(&level.field, Vec2::ZERO).apply(
        &mut level.field,
        Vec2::ZERO,
        Brush::Paint(Surface::Water),
        radius,
        0.,
    );
    level
}

#[test]
fn docks_piers_and_pond_bridges_carry_the_player_over_water() {
    let mut level = pond(1.6);
    level
        .objects
        .push(Object::new(Kind::Traveler, vec2(-3., 0.)).into());
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::X * 6.);
    assert!(game.pos.x < -1.3, "the pond should stop the player");
    // A pier with one extra bay spans the pond, a step up from the bank.
    let mut pier = Object::new(Kind::Pier, Vec2::ZERO);
    pier.extensions = 1;
    level.objects.push(pier.into());
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, Vec2::X * 2.5);
    assert!(
        (game.floor - waterside::DECK).abs() < 1e-4,
        "{}",
        game.floor
    );
    // Water still lines both sides of the walkway.
    let side = game.pos;
    game.walk(&level, Vec2::Y * 2.);
    assert!(game.pos.y < waterside::PIER + 0.01 && game.pos.x == side.x);
    game.walk(&level, Vec2::X * 3.5 - Vec2::Y * game.pos.y);
    assert!(game.pos.x > 2.9 && game.floor == 0.);
    // A dock reaching from the bank holds the player out over the water.
    level.objects[1] = Object::new(Kind::Dock, vec2(0., 1.2)).into();
    level.objects[0].position = [0., 0., 3.5];
    let mut game = Play::start(&level).unwrap();
    game.walk(&level, -Vec2::Y * 5.);
    assert!((game.floor - waterside::DECK).abs() < 1e-4);
    assert!(
        (game.pos.y - (1.2 - waterside::DOCK.y)).abs() < 0.1,
        "{}",
        game.pos.y
    );
    // Each bridge style crosses at its own height and returns to the far bank.
    level.objects[0].position = [-3., 0., 0.];
    for span in SPANS {
        let mut bridge = Object::new(Kind::PondBridge, Vec2::ZERO);
        bridge.build.width = 4.;
        bridge.build.span = span;
        let half = bridge.half_span();
        level.objects[1] = bridge.into();
        let mut game = Play::start(&level).unwrap();
        let mut peak = 0f32;
        for _ in 0..24 {
            game.walk(&level, Vec2::X * 0.25);
            peak = peak.max(game.floor);
        }
        let top = waterside::span_height(span, 0., half);
        assert!((peak - top).abs() < 0.03, "{span:?} {peak} {top}");
        assert!(
            game.pos.x > 2.9 && game.floor == 0.,
            "{span:?} {}",
            game.pos.x
        );
    }
}

#[test]
fn boats_float_fountains_flow_and_waterside_options_change_the_model() {
    use terrain::{Brush, Stroke, Surface};
    let fit = |o: &Object, level: &Level| {
        camp::Placement::from(o)
            .fitted(Some(&level.field), level.terrain)
            .unwrap_or_else(|| camp::mesh(o.kind, o.extensions))
    };
    let dry = Level::empty();
    // Bridge styles, oars, the picnic and the railings each change the model.
    let mut bridge = Object::new(Kind::PondBridge, Vec2::ZERO);
    let counts: Vec<usize> = SPANS
        .iter()
        .map(|&span| {
            bridge.build.span = span;
            mesh_positions(&fit(&bridge, &dry)).len()
        })
        .collect();
    assert!(counts[0] != counts[1] && counts[1] != counts[2] && counts[0] != counts[2]);
    for kind in [Kind::Boat, Kind::PicnicCloth, Kind::Pier] {
        let mut o = Object::new(kind, Vec2::ZERO);
        let full = mesh_positions(&fit(&o, &dry)).len();
        o.build.dressed = false;
        o.build.right = false;
        assert!(mesh_positions(&fit(&o, &dry)).len() < full, "{kind:?}");
    }
    // On a pond the boat rides at the waterline. Only its wet bottom darkens.
    let water = pond(3.);
    let boat = Object::new(Kind::Boat, Vec2::ZERO);
    let afloat = fit(&boat, &water);
    let plain = camp::mesh(Kind::Boat, 0);
    let line = -0.215;
    let heights: Vec<f32> = mesh_positions(&afloat).iter().map(|p| p[1]).collect();
    assert!(heights.iter().any(|&y| y < line) && heights.iter().any(|&y| y > line + 0.4));
    for ((y, wet), dry) in heights.iter().zip(colors(&afloat)).zip(colors(&plain)) {
        if *y > line + 0.05 {
            assert_eq!(wet, dry);
        }
    }
    assert!(
        colors(&afloat)
            .iter()
            .zip(colors(&plain))
            .any(|(a, b)| a[0] < b[0])
    );
    // A dock over the water keeps its deck at the bank's height, as walking does,
    // while its piles reach down past the waterline.
    let dock = Object::new(Kind::Dock, Vec2::ZERO);
    let (wet, plain) = (fit(&dock, &water), camp::mesh(Kind::Dock, 0));
    for (a, b) in mesh_positions(&wet).iter().zip(mesh_positions(&plain)) {
        if b[1] < 0.02 {
            assert!(a[1] < b[1]);
        } else {
            assert_eq!(a, b);
        }
    }
    // Fountain water keeps flowing in the snow while its stone takes a dusting.
    let mut snow = Level::empty();
    Stroke::new(&snow.field, Vec2::ZERO).apply(
        &mut snow.field,
        Vec2::ZERO,
        Brush::Paint(Surface::Snow),
        4.,
        0.,
    );
    let fountain = Object::new(Kind::Fountain, Vec2::ZERO);
    let wintry = fit(&fountain, &snow);
    let still = camp::mesh(Kind::Fountain, 0);
    let flows = |mesh: &Mesh| {
        shading(mesh)
            .iter()
            .filter(|[k, _]| *k == geometry::WATER || *k == geometry::CASCADE)
            .copied()
            .collect::<Vec<_>>()
    };
    assert!(flows(&still).iter().any(|[k, _]| *k == geometry::CASCADE));
    assert!(flows(&still).iter().any(|[k, _]| *k == geometry::WATER));
    assert_eq!(flows(&wintry), flows(&still));
    for kind in WATERSIDE_KIT {
        let mesh = fit(&Object::new(kind, Vec2::ZERO), &snow);
        assert!(
            shading(&mesh)
                .iter()
                .any(|&[k, v]| k <= geometry::WOOD && v == 1.),
            "{kind:?} keeps no snow"
        );
    }
    // The cascade's flow stays clear of the shader's plunge-pool range.
    assert!(flows(&still).iter().all(|[_, f]| *f < 4.4));
}

#[test]
fn every_pixel_size_changes_the_view() {
    let mut ed = Editor::default();
    // The default window and a maximized 1440p window, where 1× and 2× used to look alike.
    for viewport in [uvec2(1130, 605), uvec2(2250, 1105)] {
        ed.viewport = viewport;
        let grids = (1..=5)
            .map(|n| {
                ed.pixel_size = n;
                assert_eq!(ed.pixel_factor(), n);
                ed.resolution()
            })
            .collect::<Vec<_>>();
        assert!(grids.windows(2).all(|w| w[0].x > w[1].x && w[0].y > w[1].y));
        assert_eq!(grids[0], viewport);
    }
    // A view too big to draw finely falls back to bigger pixels within the texture limits.
    ed.viewport = uvec2(7680, 4320);
    ed.pixel_size = 1;
    assert!(ed.pixel_factor() > 1);
    let grid = ed.resolution();
    assert!(grid.x * grid.y <= 2560 * 1440 && grid.max_element() * 2 <= 8192);
    ed.pixel_size = 5;
    assert_eq!(ed.pixel_factor(), 5);
}

/// Walks the player toward `to` in small steps, as the keyboard would.
fn walk_to(game: &mut Play, level: &Level, to: Vec2) {
    let mut last = game.pos;
    let mut still = 0;
    while game.pos.distance(to) > 0.04 {
        game.walk(level, (to - game.pos).clamp_length_max(0.05));
        still = if game.pos == last { still + 1 } else { 0 };
        last = game.pos;
        let (name, at) = (&level.name, game.pos);
        assert!(still < 20, "{name}: stuck at {at} on the way to {to}");
    }
}

#[test]
fn waterside_sample_levels_can_be_finished_and_use_every_new_piece() {
    let tours: [(&str, &[(f32, f32)]); 3] = [
        (
            include_str!("../levels/lily-pond-park.mini.json"),
            &[
                // The fountain, the swings and the picnic.
                (-4.4, 1.5),
                (-5., 0.85),
                (-6.2, 2.),
                (-9., 2.),
                (-9.5, -3.),
                (-11., -4.9),
                (-11., -1.),
                (-11.5, 2.),
                (-12.6, 5.6),
                // Out along the dock, then over the arched bridge to the meadow.
                (-8., 5.),
                (-1.5, 2.6),
                (0.6, 2.6),
                (0.6, 4.95),
                (0.6, 2.4),
                (-0.5, -1.),
                (1.2, -4.2),
                (7., -4.2),
                (10.5, -3.4),
                (10.8, 0.),
                (13.6, 2.6),
            ],
        ),
        (
            include_str!("../levels/lighthouse-point.mini.json"),
            &[
                // The fish stall, then down the long pier to its head.
                (-4.2, -0.6),
                (-4.6, -2.9),
                (-4.2, -0.6),
                (-2.4, -0.8),
                (-2.4, 6.14),
                // Over the stone bridge to the shrine islet.
                (-2.4, -0.8),
                (-8.5, -0.8),
                (-8.5, 5.9),
                (-9.7, 6.5),
                // Along the shore to the lighthouse.
                (-8.5, 5.9),
                (-8.5, -0.8),
                (0.5, -0.8),
                (2., 0.2),
                (6.5, 0.6),
                (8.4, 2.),
                (8.7, 4.9),
                // Out on the jetty, then up to the cottages.
                (8.4, 2.),
                (6.5, 0.6),
                (2.9, 1.),
                (2.9, 4.01),
                (2.9, 1.),
                (2., 0.2),
                (3., -2.),
                (6.2, -3.),
                (6.2, -5.6),
            ],
        ),
        (
            include_str!("../levels/maple-isle.mini.json"),
            &[
                // Over the arched bridge to the island's swing and picnic.
                (-1.5, -2.6),
                (-1.5, 1.9),
                (-1.5, 4.1),
                (-3.5, 4.1),
                (-1.5, 4.1),
                (0.1, 2.8),
                // Across the plank bridge to the reeds and back.
                (-1.5, 3.4),
                (-1.5, 8.4),
                (0.1, 9.2),
                (-1.5, 8.4),
                (-1.5, -2.6),
                // Around the west shore to the fishing pier.
                (-8., -2.6),
                (-11.2, 1.),
                (-11.2, 4.4),
                (-6.48, 4.4),
                // Past the fence into the pumpkin patch.
                (-11.2, 4.4),
                (-11.2, 1.),
                (-8., -2.6),
                (-8., -4.4),
                (-12.2, -4.6),
                (-12.2, -7.4),
                (-9.8, -7.8),
                // Back along the lane to the boathouse dock.
                (-12.2, -7.4),
                (-12.2, -4.6),
                (-8., -4.4),
                (-1.5, -3.4),
                (4., -3.),
                (6.5, -1.6),
                (6.5, 0.89),
            ],
        ),
    ];
    let mut kinds = std::collections::HashSet::new();
    for (data, route) in tours {
        let level: Level = serde_json::from_str(data).unwrap();
        level.validate().unwrap();
        kinds.extend(level.objects.iter().map(|o| o.kind));
        let mut game = Play::start(&level).unwrap();
        for &(x, z) in route {
            walk_to(&mut game, &level, vec2(x, z));
        }
        assert!(game.total >= 6, "{}", level.name);
        assert_eq!(game.score, game.total, "{} at {}", level.name, game.pos);
    }
    for kind in WATERSIDE_KIT {
        assert!(kinds.contains(&kind), "{kind:?} is in no sample level");
    }
}
