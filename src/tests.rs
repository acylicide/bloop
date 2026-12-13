use super::*;
use bevy::mesh::VertexAttributeValues;
use editor::Editor;
use level::*;
use std::io::Cursor;

#[test]
fn sunmeadow_plays_from_the_embedded_level_and_restarts() {
    use KeyCode::*;
    use std::{path::Path, time::Duration};

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("levels/sunmeadow.mini.json");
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
    ed.action(files::Action::New);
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
        .push(Object::new(Kind::Cube, vec2(6., land::BRIDGE_Z)));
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
    level.objects.push(Object::new(Kind::Cube, vec2(1., 2.)));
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
    level.objects.extend([hero, star]);
    let mut play = Play::start(&level).unwrap();
    play.walk(&level, Vec2::X);
    assert!(play.pos.abs_diff_eq(Vec2::X, 1e-5));
    assert_eq!(play.score, 1);
}

fn compare_queries(n: usize, samples: usize) {
    use std::{hint::black_box, time::Instant};
    let mut rng = geometry::Rng(349043);
    let mut level = Level::empty();
    level.objects.push(Object::new(Kind::Traveler, Vec2::ZERO));
    for _ in 1..n {
        let mut obj = Object::new(
            Kind::Rock,
            vec2(rng.range(-13.6, 13.6), rng.range(-9.3, 9.3)),
        );
        obj.scale = rng.range(0.06, 0.3);
        level.objects.push(obj);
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
    assert!(level.field.unproject(vec2(0., -0.4 * 0.8 / 0.6)).length() < 0.001);
    for surface in [
        Surface::Grass,
        Surface::Sand,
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
    level.objects.push(Object::new(Kind::Traveler, Vec2::ZERO));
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
    level.objects.push(hero);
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
    level
        .objects
        .extend([Object::new(Kind::Traveler, Vec2::ZERO), far, near, hidden]);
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
    level
        .objects
        .extend([Object::new(Kind::Traveler, Vec2::ZERO), tiny, wide]);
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
        .extend([Object::new(Kind::Traveler, Vec2::ZERO), bridge]);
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
fn viewport_picks_the_stretched_bobbing_pickup() {
    use bevy_egui::egui::{Modifiers, pos2};
    let mut pickup = Object::new(Kind::Cube, Vec2::ZERO);
    pickup.role = Role::Pickup;
    pickup.settings.height = 3.;
    pickup.settings.bob_height = 2.;
    let mut level = Level::empty();
    level.objects.push(pickup);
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
        level.objects.push(Object::new(Kind::Cube, vec2(x, 0.)));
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
    level.objects.push(Object::new(Kind::Traveler, Vec2::ZERO));
    level.script = "function update(dt,g) g.message='level' end".into();
    for _ in 0..2 {
        let mut spark = Object::new(Kind::Spark, Vec2::ZERO);
        spark.script="local n=0 function update(dt,g,o) n=n+1 if o.taken then g.message=g.message .. o.id .. n end end".into();
        level.objects.push(spark);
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
    level.objects.push(Object::new(Kind::Traveler, Vec2::ZERO));
    for kind in [Kind::Bridge, Kind::Rock, Kind::Cube] {
        let mut o = Object::new(kind, Vec2::ZERO);
        o.yaw = 90.;
        o.scale = 2.;
        o.extensions = 6;
        level.objects.truncate(1);
        level.objects.push(o);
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
