use super::*;
use crate::{screens::Phase, sound::Request};
use base64::{Engine, engine::general_purpose::STANDARD};

fn scene() -> Level {
    let mut level = Level::empty();
    level
        .objects
        .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
    level
        .objects
        .push(Object::new(Kind::Cube, vec2(1., 0.)).into());
    level
}

#[test]
fn runtime_edits_move_colliders_and_reset() {
    let mut level = scene();
    level.script = r#"
    local orb
    function update(dt,g)
        if not orb then
            g.move("Block",4,0,0)
            g.tint(2,100,200,30)
            orb=g.create("Spark","Blue",0,0,0)
            orb.tint={0,180,255}
            g.create("Cube","Wall",2,0,0)
            g.objects.Traveler.tint={20,30,40}
            g.play("Chime")
        else
            assert(orb.taken and orb == g.objects.Blue)
            assert(g.objects.Block.y==0.25)
            g.stop("Chime")
            g.objects.Wall.hidden=true
        end
    end"#
        .into();
    level.objects[1].script =
        "function update(dt,g,this) assert(this==g.objects.Block) this.y=this.y+0.25 end".into();
    let mut game = Play::start(&level).unwrap();
    game.update(&level, default());
    assert_eq!(game.script_error, None);
    let world = game.scene.as_ref().unwrap();
    assert_eq!(world.objects[0].settings.tint, [20, 30, 40]);
    assert_eq!(world.objects[1].settings.tint, [100, 200, 30]);
    assert_eq!(world.objects[1].position, [4., 0.25, 0.]);
    assert_eq!(world.objects[2].settings.tint, [0, 180, 255]);
    assert!(!game.blocked(world, vec2(0., 0.), vec2(0.5, 0.)));
    assert!(game.blocked(world, vec2(1., 0.), vec2(1.5, 0.)));
    assert!(game.blocked(world, vec2(3., 0.), vec2(3.5, 0.)));
    assert_eq!((game.score, game.total), (1, 1));
    assert!(game.sounds.contains(&Request::Play("Chime".into(), false)));
    game.update(&level, default());
    assert_eq!(game.script_error, None);
    assert!(game.sounds.contains(&Request::Stop("Chime".into())));
    assert!(!game.blocked(game.scene.as_ref().unwrap(), vec2(1., 0.), vec2(1.5, 0.)));
    let restarted = Play::start(&level).unwrap();
    assert_eq!(restarted.scene.as_ref().unwrap(), &level);
    assert_eq!(restarted.hidden.len(), 2);
    assert_eq!(level.objects[1].position, [1., 0., 0.]);
}

#[test]
fn failures_are_attributed_and_do_not_commit_partial_edits() {
    for bad in [
        "this.x=0/0",
        "this.tint={0,256,1}",
        "g.create('Unknown','Foo',1,0,0)",
        "g.create('Cube','Block',1,0,0)",
        "g.play('Unknown')",
        "error('stop')",
        "g.hidden[999] = false",
        "g.speed = 0/0",
    ] {
        let mut level = scene();
        level.objects[1].script = format!(
            "function update(dt,g,this)\n print('before')\n this.x=5\n g.create('Cube','Temp',2,0,1)\n {bad}\nend"
        );
        let mut ed = Editor::new(level, None);
        ed.toggle_play();
        let game = ed.play.as_mut().unwrap();
        game.update(&ed.level, default());
        let err = game.script_error.as_deref().unwrap();
        assert_eq!(script::error_object(err), Some(1), "{err}");
        assert!(err.contains("object-2.lua:5"), "{err}");
        assert!(game.log.back().unwrap().contains("before"));
        assert_eq!(game.scene.as_ref().unwrap(), &ed.level);
        ed.toggle_play();
        assert!(ed.scripting && ed.object_script);
        assert_eq!(ed.selected.only(), Some(1));
    }
}

#[test]
fn sample_playthrough_and_replay() {
    let data = include_bytes!("../../levels/lantern-grove.mini.json");
    let mut ed = files::load_embedded(data, &mut Assets::default()).unwrap();
    let game = ed.play.as_mut().unwrap();
    game.update(&ed.level, default());
    assert_eq!(game.phase, Phase::Start);
    assert_eq!(game.frame, 0);
    game.begin(&ed.level);
    game.update(&ed.level, default());
    assert_eq!(game.script_error, None);
    assert_eq!(game.total, 3);
    for p in [vec2(-3., -1.), vec2(3., 1.), vec2(0., -3.)] {
        game.pos = p;
        game.update(&ed.level, default());
    }
    assert_eq!(game.phase, Phase::End);
    let frame = game.frame;
    game.update(&ed.level, default());
    assert_eq!(frame, game.frame);
    assert_eq!(
        game.sounds
            .iter()
            .filter(|s| **s == Request::Play("Spark".into(), false))
            .count(),
        3
    );
    assert_eq!(
        game.sounds.last(),
        Some(&Request::Play("Fanfare".into(), false))
    );
    ed.restart(true);
    let game = ed.play.unwrap();
    assert_eq!((game.phase, game.score), (Phase::Hud, 0));
}

#[test]
fn lua_finish_and_check_work_even_with_menus() {
    let mut level = scene();
    level.screens.0[0].enabled = true;
    level.screens.0[2].enabled = true;
    level.script = "function update(dt,g) g.finish = true end".into();
    let mut play = Play::start(&level).unwrap();
    play.begin(&level);
    play.update(&level, default());
    assert_eq!(play.phase, Phase::End);
    level.script = "function update() error('test frame failed') end".into();
    assert!(script::check(&level).contains("test frame failed"));
}

#[test]
fn debugger_steps_one_frame_and_consumes_hud_click_once() {
    let mut level = scene();
    level.script = r#"function update(dt, game)
        if game.button == "Hint" then game.message = "East" end
        print("frame")
    end"#
        .into();
    let mut ed = Editor::new(level, None);
    ed.toggle_play();
    ed.paused = true;
    ed.play.as_mut().unwrap().button = Some("Hint".into());
    let mut app = App::new();
    app.insert_resource(Time::<()>::default())
        .insert_resource(ed)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, editor::simulate);
    app.update();
    assert_eq!(
        app.world()
            .resource::<Editor>()
            .play
            .as_ref()
            .unwrap()
            .frame,
        0
    );
    for (frame, expected) in [(1, "East"), (2, "")] {
        app.world_mut().resource_mut::<Editor>().step = true;
        app.update();
        app.update();
        let play = app.world().resource::<Editor>().play.as_ref().unwrap();
        assert_eq!(play.frame, frame);
        assert_eq!(play.message, expected);
        assert_eq!(play.log.len(), frame as usize);
    }
}

#[test]
fn embedded_wav_and_layout_roundtrip() {
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(
        &mut bytes,
        hound::WavSpec {
            channels: 1,
            sample_rate: 22050,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for x in [0i16, 16384, -16384, 0] {
        writer.write_sample(x).unwrap();
    }
    writer.finalize().unwrap();
    let bytes = bytes.into_inner();
    assert_eq!(
        sound::wav(&bytes).unwrap().collect::<Vec<_>>(),
        [0., 0.5, -0.5, 0.]
    );
    let mut level = scene();
    level.screens.0[1].enabled = true;
    level.screens.0[1].layers[0].center = [50., 65.];
    level
        .sound
        .clips
        .insert("Tone".into(), STANDARD.encode(&bytes).into());
    level.sound.events[3] = "Tone".into();
    let data = serde_json::to_vec(&level).unwrap();
    let ed = files::load_embedded(&data, &mut Assets::default()).unwrap();
    assert_eq!(ed.level, level);
    assert!(
        ed.play
            .unwrap()
            .sounds
            .contains(&Request::Play("Tone".into(), true))
    );
    level.sound.clips.clear();
    assert!(level.validate().is_err());
    level.sound = default();
    level.screens.0[2].layers[0].font = f32::NAN;
    assert!(level.validate().is_err());
}

#[test]
fn play_waits_for_a_visible_player_without_a_popup() {
    let mut level = Level::demo();
    level.objects.retain(|o| o.kind != Kind::Traveler);
    let mut ed = Editor::new(level, None);
    assert!(!ed.can_play());
    ed.toggle_play();
    assert!(ed.play.is_none() && ed.problem.is_none());
    assert_eq!(ed.status, editor::NO_PLAYER);

    // A hidden player doesn't count until it's shown again.
    let mut level = scene();
    level.objects[0].visible = false;
    let mut ed = Editor::new(level, None);
    assert!(!ed.can_play());
    ed.toggle_play();
    assert!(ed.play.is_none() && ed.problem.is_none());
    ed.level.objects[0].visible = true;
    assert!(ed.can_play());
    ed.toggle_play();
    assert!(ed.play.is_some());
}

#[test]
fn added_objects_pop_in_with_a_bloop_unless_motion_is_reduced() {
    let mut ed = Editor::new(scene(), None);
    ed.elapsed = 10.;
    ed.add(Kind::Mushroom);
    let i = ed.level.objects.len() - 1;
    assert_eq!(ed.sounds, [crate::sound::Cue::Bloop]);
    assert_eq!(ed.arrival(i), 0.);
    assert_eq!(ed.arrival(0), 1.);
    ed.elapsed = 10.19;
    assert!((0.4..0.6).contains(&ed.arrival(i)));
    ed.calm = true;
    assert_eq!(ed.arrival(i), 1.);
    ed.calm = false;
    ed.duplicate();
    assert_eq!(ed.arrival(i + 1), 0.);
    assert_eq!(ed.sounds.len(), 2);
}

#[test]
fn walking_steps_softly_on_what_is_underfoot() {
    use crate::sound::{Cue, Footing};
    let mut level = scene();
    terrain::Stroke::new(&level.field, Vec2::ZERO).apply(
        &mut level.field,
        Vec2::ZERO,
        terrain::Brush::Paint(terrain::Surface::Snow),
        2.,
        1.,
    );
    let mut play = Play::start(&level).unwrap();
    assert!(play.effects.is_empty());
    play.walk(&level, Vec2::Y);
    assert_eq!(play.effects.len(), 2, "one step every half meter or so");
    assert!(
        play.effects
            .iter()
            .all(|c| matches!(c, Cue::Step(Footing::Snow, _)))
    );
    assert_ne!(play.effects[0], play.effects[1], "steps vary");
    // Standing still or floating makes no steps.
    play.effects.clear();
    play.walk(&level, Vec2::ZERO);
    play.lift = 1.;
    play.walk(&level, -Vec2::Y);
    assert!(play.effects.is_empty());
}

#[test]
fn resizing_ticks_softly_every_few_percent() {
    use crate::sound::Cue;
    let mut ed = Editor::new(scene(), None);
    ed.resized(1., 1.01);
    assert!(ed.sounds.is_empty(), "a tiny change stays quiet");
    ed.resized(1., 1.2);
    ed.resized(1.2, 0.5);
    assert!(matches!(ed.sounds[..], [Cue::Resize(a), Cue::Resize(b)] if a > 0 && b < 0));
}
