//! A run belongs to its launch level. Only standalone runs get a disk slot.
use crate::{
    editor::Editor,
    files,
    level::{Checkpoint, Level, Play},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Flag(bool),
    Integer(i64),
    Number(f64),
    Text(String),
}
pub type Values = BTreeMap<String, Value>;

pub fn validate(values: &Values) -> Result<(), String> {
    if values.len() > 128
        || values.iter().any(|(key, value)| {
            key.is_empty()
                || key.len() > 64
                || match value {
                    Value::Text(s) => s.len() > 1024,
                    Value::Number(n) => !n.is_finite(),
                    Value::Flag(_) | Value::Integer(_) => false,
                }
        })
    {
        return Err("game.progress allows 128 keys (1–64 bytes), finite numbers, booleans and strings up to 1024 bytes".into());
    }
    Ok(())
}

pub enum Request {
    Go(String),
    Checkpoint,
    Respawn,
}

#[derive(Default)]
pub struct Session {
    pub original: Option<Level>,
    pub entry_version: u64,
    pub entry_values: Values,
    pub confirm_reset: bool,
    area: Option<String>,
    area_version: u64,
    checkpoint: Option<Checkpoint>,
    slot: Option<PathBuf>,
}

#[derive(Serialize, Deserialize)]
struct Save {
    version: u8,
    entry_version: u64,
    area: Option<String>,
    area_version: u64,
    entry_values: Values,
    checkpoint: Checkpoint,
}

// Stable FNV-1a for local file identity and detecting changed level data.
pub fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub fn valid_name(name: &str) -> bool {
    name.len() <= 255
        && name.len() > ".mini.json".len()
        && name.to_ascii_lowercase().ends_with(".mini.json")
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

fn sibling(entry: &Path, name: &str) -> Result<PathBuf, String> {
    if !valid_name(name) {
        return Err("Use a .mini.json filename in the starting level’s folder.".into());
    }
    let file = entry
        .with_file_name(name)
        .canonicalize()
        .map_err(|e| format!("{name} · {e}"))?;
    if file.parent() != entry.parent()
        || !file.is_file()
        || !file
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(valid_name)
    {
        return Err("Destination must be a level in the same folder.".into());
    }
    Ok(file)
}

impl Editor {
    pub fn enable_progress(&mut self, dir: &Path, meshes: &mut Assets<Mesh>) -> Result<(), String> {
        let version = self.session.entry_version;
        self.session.area_version = version;
        let key = if let Some(path) = &self.path {
            fingerprint(
                path.canonicalize()
                    .map_err(|e| e.to_string())?
                    .as_os_str()
                    .as_encoded_bytes(),
            )
        } else {
            version
        };
        let slot = dir.join("progress").join(format!("{key:016x}.json"));
        self.session.slot = Some(slot.clone());
        if !slot.try_exists().map_err(|e| e.to_string())? {
            return Ok(());
        }
        let save: Save =
            serde_json::from_slice(&files::read(&slot, 8 << 20)?).map_err(|e| e.to_string())?;
        if save.version != 1 || save.entry_version != version {
            return Err("The starting level has changed or the save format is unsupported.".into());
        }
        validate(&save.entry_values)?;
        self.enter(save.area.as_deref(), meshes, Some(&save))?;
        self.session.checkpoint = Some(save.checkpoint);
        self.session.entry_values = save.entry_values;
        self.notice("Progress restored");
        Ok(())
    }

    fn notice(&mut self, text: &'static str) {
        if let Some(play) = &mut self.play {
            play.notice = Some((text, 2.));
        }
    }

    fn enter(
        &mut self,
        name: Option<&str>,
        meshes: &mut Assets<Mesh>,
        save: Option<&Save>,
    ) -> Result<(), String> {
        // Resolve and validate everything before replacing the running area.
        let mut linked = None;
        if let Some(name) = name {
            let path = self
                .path
                .as_ref()
                .ok_or("Save the starting level beside its destination first.")?;
            let entry = path.canonicalize().map_err(|e| e.to_string())?;
            let target = sibling(&entry, name)?;
            if target != entry {
                linked = Some(files::area(&target, meshes)?);
            }
        }
        let (level, version) = match &linked {
            Some((level, version)) => (level, *version),
            None => (self.design(), self.session.entry_version),
        };
        let game = if let Some(save) = save {
            if save.area_version != version {
                return Err("The saved area has changed.".into());
            }
            save.checkpoint.restore(level)?
        } else {
            let mut next = Play::start(level).ok_or("The destination needs a visible Player.")?;
            next.progress
                .clone_from(&self.play.as_ref().unwrap().progress);
            next
        };
        if let Some(error) = &game.script_error {
            return Err(error.clone());
        }
        if let Some((level, _)) = linked {
            let old = std::mem::replace(&mut self.level, level);
            self.session.original.get_or_insert(old);
            self.session.area = name.map(str::to_owned);
        } else {
            if let Some(original) = self.session.original.take() {
                self.level = original;
            }
            self.session.area = None;
        }
        self.session.area_version = version;
        self.session.entry_values.clone_from(&game.progress);
        self.play = Some(game);
        Ok(())
    }

    fn checkpoint(&mut self) -> Result<(), String> {
        let checkpoint = self.play.as_ref().unwrap().checkpoint(&self.level);
        let session = &mut self.session;
        if let Some(slot) = &session.slot {
            let save = Save {
                version: 1,
                entry_version: session.entry_version,
                area: session.area.clone(),
                area_version: session.area_version,
                entry_values: session.entry_values.clone(),
                checkpoint,
            };
            let data = serde_json::to_vec(&save).map_err(|e| e.to_string())?;
            session.checkpoint = Some(save.checkpoint);
            fs::create_dir_all(slot.parent().unwrap()).map_err(|e| e.to_string())?;
            files::atomic_write(slot, &data)?;
            self.notice("Progress saved");
        } else {
            session.checkpoint = Some(checkpoint);
            self.notice("Checkpoint set for this run");
        }
        Ok(())
    }

    pub fn reset_run(&mut self) -> Result<(), String> {
        if let Some(slot) = &self.session.slot
            && slot.try_exists().map_err(|e| e.to_string())?
        {
            fs::remove_file(slot).map_err(|e| e.to_string())?;
        }
        if let Some(original) = self.session.original.take() {
            self.level = original;
        }
        self.session.area = None;
        self.session.area_version = self.session.entry_version;
        self.session.entry_values.clear();
        self.session.checkpoint = None;
        self.restart(false);
        Ok(())
    }

    pub fn respawn(&mut self) -> Result<(), String> {
        if let Some(checkpoint) = &self.session.checkpoint {
            self.play = Some(
                checkpoint
                    .restore(&self.level)
                    .map_err(|e| format!("Could not restore checkpoint\n{e}"))?,
            );
            self.notice("Checkpoint restored");
        } else {
            self.restart(false);
        }
        Ok(())
    }

    fn travel(&mut self, request: Request, meshes: &mut Assets<Mesh>) -> Result<(), String> {
        match request {
            Request::Go(name) => {
                self.enter(Some(&name), meshes, None)
                    .map_err(|e| format!("Could not enter {name}\n{e}"))?;
            }
            Request::Checkpoint => {}
            Request::Respawn => return self.respawn(),
        }
        self.checkpoint()
            .map_err(|e| format!("Progress saved in memory only\n{e}"))
    }
}

pub fn update(mut editor: ResMut<Editor>, mut meshes: ResMut<Assets<Mesh>>) {
    if let Some(request) = editor.play.as_mut().and_then(|p| p.travel.take())
        && let Err(error) = editor.travel(request, &mut meshes)
    {
        editor.problem = Some(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::*, script::Input};

    fn level(name: &str) -> Level {
        let mut level = Level::empty();
        level.name = name.to_owned();
        level
            .objects
            .push(Object::new(Kind::Traveler, Vec2::ZERO).into());
        level
    }

    fn frame(ed: &mut Editor, meshes: &mut Assets<Mesh>, interact: bool) -> Result<(), String> {
        let game = ed.play.as_mut().unwrap();
        game.update(
            &ed.level,
            Input {
                interact,
                ..default()
            },
        );
        assert_eq!(game.script_error, None);
        if let Some(request) = game.travel.take() {
            ed.travel(request, meshes)?;
        }
        Ok(())
    }

    #[test]
    fn cedar_trail_controls_save_restore_and_resume_in_camp() {
        use KeyCode::*;
        let dir = tempfile::tempdir().unwrap();
        let launch = || {
            let mut meshes = Assets::default();
            let mut ed =
                files::load("levels/cedar-trail.mini.json".into(), &mut meshes, true).unwrap();
            ed.enable_progress(dir.path(), &mut meshes).unwrap();
            let mut clock = Time::<()>::default();
            clock.advance_by(std::time::Duration::from_secs_f32(1. / 60.));
            let mut app = App::new();
            app.insert_resource(clock)
                .insert_resource(ed)
                .insert_resource(meshes)
                .init_resource::<ButtonInput<KeyCode>>()
                .add_systems(Update, (crate::editor::simulate, update).chain());
            app
        };
        fn press(app: &mut App, key: KeyCode) -> &Play {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let ed = app.world().resource::<Editor>();
            assert_eq!(ed.problem, None);
            ed.play.as_ref().unwrap()
        }
        let mut app = launch();
        let fire = press(&mut app, KeyE).pos;
        for _ in 0..20 {
            press(&mut app, KeyD);
        }
        assert_eq!(press(&mut app, KeyD).score, 1);
        assert_eq!(press(&mut app, KeyR).pos, fire);
        for _ in 0..20 {
            press(&mut app, KeyD);
        }
        let midway = press(&mut app, F6).pos;
        drop(app);
        let mut app = launch();
        let play = press(&mut app, KeyR);
        assert_eq!((play.pos, play.score), (midway, 1));
        for _ in 0..65 {
            press(&mut app, KeyD);
        }
        assert_eq!(press(&mut app, KeyD).score, 2);
        press(&mut app, KeyE);
        assert_eq!(app.world().resource::<Editor>().level.name, "Cedar Camp");
        drop(app);
        assert_eq!(
            launch().world().resource::<Editor>().level.name,
            "Cedar Camp"
        );
    }

    #[test]
    fn standalone_resumes_linked_area_and_authored_state_then_resets() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let path = dir.join("start.mini.json");
        let mut first = level("Start");
        first.script = r#"function update(dt, game)
            game.progress.key = true
            game.progress.count = 2
            game.progress.route = "west"
            game.transition("cave.mini.json")
        end"#
            .into();
        files::save(&path, &first).unwrap();
        let mut next = level("Cave");
        next.objects
            .push(Object::new(Kind::Spark, vec2(3., 0.)).into());
        next.objects
            .push(Object::new(Kind::Spark, vec2(8., 0.)).into());
        next.objects
            .push(Object::new(Kind::Door, vec2(1., 0.)).into());
        next.objects
            .push(Object::new(Kind::Cube, vec2(4., 1.)).into());
        next.script = r#"function update(dt, game)
            assert(game.progress.key and game.progress.route == "west")
            if game.progress.count == 3 then
                assert(game.objects.Spark.taken and game.objects.Block.hidden)
                assert(game.objects.Block.x == 6 and game.objects.Block.tint[2] == 80)
            elseif game.x == 3 then
                game.progress.count = 3
                game.objects.Block.hidden = true
                game.objects.Block.x = 6
                game.objects.Block.tint = {1,80,2}
                game.checkpoint()
            end
        end"#
            .into();
        files::save(&dir.join("cave.mini.json"), &next).unwrap();
        let mut meshes = Assets::default();
        let launch = |meshes: &mut Assets<Mesh>| {
            let mut ed = files::load(path.clone(), meshes, true).unwrap();
            ed.enable_progress(dir, meshes).unwrap();
            ed
        };
        let mut ed = launch(&mut meshes);
        frame(&mut ed, &mut meshes, false).unwrap();
        assert_eq!(ed.level, next);
        let mut ed = launch(&mut meshes);
        assert_eq!(ed.level.name, "Cave");
        frame(&mut ed, &mut meshes, true).unwrap();
        ed.play.as_mut().unwrap().pos = vec2(3., 0.);
        frame(&mut ed, &mut meshes, false).unwrap();
        ed.play.as_mut().unwrap().pos = vec2(8., 0.);
        frame(&mut ed, &mut meshes, false).unwrap();
        assert_eq!(ed.play.as_ref().unwrap().score, 2);
        ed.respawn().unwrap();
        assert_eq!(ed.play.as_ref().unwrap().score, 1);
        let mut ed = launch(&mut meshes);
        let play = ed.play.as_ref().unwrap();
        assert_eq!(play.pos, vec2(3., 0.));
        assert_eq!(play.score, 1);
        assert!(play.scene.as_ref().unwrap().objects[3].build.open);
        assert!(play.hidden[4]);
        frame(&mut ed, &mut meshes, false).unwrap();
        assert_eq!(ed.level, next);
        ed.reset_run().unwrap();
        assert_eq!(ed.level, first);
        assert_eq!(launch(&mut meshes).level, first);
        assert!(ed.play.unwrap().progress.is_empty());
    }

    #[test]
    fn scenery_uses_e_and_stop_preserves_unsaved_design_and_history() {
        let dir = tempfile::tempdir().unwrap();
        let mut meshes = Assets::default();
        let path = dir.path().join("start.mini.json");
        let mut first = level("Original");
        let mut sign = Object::new(Kind::Sign, vec2(1., 0.));
        sign.settings.interaction = Interaction::Exit;
        sign.settings.destination = "next.mini.json".into();
        first.objects.push(sign.clone().into());
        files::save(&path, &first).unwrap();
        sign.settings.interaction = Interaction::Checkpoint;
        let mut next = level("Next");
        next.objects.push(sign.into());
        files::save(&dir.path().join("next.mini.json"), &next).unwrap();
        let mut ed = files::load(path.clone(), &mut meshes, false).unwrap();
        ed.level.name = "Unsaved".into();
        let edited = ed.level.clone();
        ed.toggle_play();
        frame(&mut ed, &mut meshes, false).unwrap();
        assert!(
            ed.play
                .as_ref()
                .unwrap()
                .hud_message(&ed.level)
                .contains("Enter")
        );
        frame(&mut ed, &mut meshes, true).unwrap();
        assert_eq!(ed.level, next);
        assert_eq!(ed.design(), &edited);
        ed.play.as_mut().unwrap().pos = vec2(1., 1.);
        frame(&mut ed, &mut meshes, true).unwrap();
        ed.play.as_mut().unwrap().pos = vec2(5., 5.);
        ed.respawn().unwrap();
        assert_eq!(ed.play.as_ref().unwrap().pos, vec2(1., 1.));
        ed.travel(Request::Go("start.mini.json".into()), &mut meshes)
            .unwrap();
        assert_eq!(ed.level, edited);
        ed.travel(Request::Go("next.mini.json".into()), &mut meshes)
            .unwrap();
        ed.toggle_play();
        assert_eq!(ed.level, edited);
        assert_eq!(ed.path, Some(path));
        assert!(ed.dirty() && ed.session.checkpoint.is_none());
        ed.history(false);
        assert_eq!(ed.level, first);
        assert!(!ed.dirty());
    }

    #[test]
    fn bad_destinations_and_stale_or_damaged_saves_leave_source_playable() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let path = dir.join("entry.mini.json");
        let first = level("Start");
        files::save(&path, &first).unwrap();
        files::save(&dir.join("empty.mini.json"), &Level::empty()).unwrap();
        let mut meshes = Assets::default();
        let mut ed = files::load(path.clone(), &mut meshes, true).unwrap();
        ed.enable_progress(dir, &mut meshes).unwrap();
        ed.checkpoint().unwrap();
        let slot = ed.session.slot.clone().unwrap();
        let original = fs::read(&slot).unwrap();
        for name in [
            "../bad.mini.json",
            r"..\bad.mini.json",
            "x:bad.mini.json",
            "/x.mini.json",
            "file.txt",
            "missing.mini.json",
            "empty.mini.json",
        ] {
            assert!(ed.travel(Request::Go(name.into()), &mut meshes).is_err());
            assert_eq!(ed.level, first);
            assert!(ed.play.is_some());
            assert_eq!(fs::read(&slot).unwrap(), original);
        }
        files::save(&path, &level("Changed")).unwrap();
        let mut changed = files::load(path, &mut meshes, true).unwrap();
        assert!(changed.enable_progress(dir, &mut meshes).is_err());
        assert_eq!(changed.level.name, "Changed");
        fs::write(&slot, b"{").unwrap();
        assert!(changed.enable_progress(dir, &mut meshes).is_err());
        assert!(changed.play.is_some());
        assert_eq!(fs::read(slot).unwrap(), b"{");
    }

    #[test]
    fn lua_respawn_restores_progress_even_if_disk_writes_fail() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = level("Hill");
        source.script = r#"function update(dt, game)
            if game.interact then
                game.x = 2
                game.progress.id = 9007199254740993
                game.checkpoint()
            elseif game.x > 4 then
                game.progress.id = nil
                game.respawn()
            else
                assert(game.progress.id == 9007199254740993)
            end
        end"#
            .into();
        let mut ed = Editor::new(source, None);
        ed.toggle_play();
        let mut meshes = Assets::default();
        let blocked = temp.path().join("not-a-directory");
        fs::write(&blocked, b"unchanged").unwrap();
        ed.session.slot = Some(blocked.join("game.json"));
        assert!(frame(&mut ed, &mut meshes, true).is_err());
        ed.play.as_mut().unwrap().pos.x = 5.;
        frame(&mut ed, &mut meshes, false).unwrap();
        assert_eq!(ed.play.as_ref().unwrap().pos.x, 2.);
        frame(&mut ed, &mut meshes, false).unwrap();
        assert_eq!(fs::read(blocked).unwrap(), b"unchanged");
    }

    #[test]
    fn failed_script_frame_cannot_request_a_save_or_mutate_progress() {
        for bad in [
            "g.progress.x = {}",
            "g.progress[1] = 'a'",
            "g.progress.x = 0/0",
            "error('stop')",
        ] {
            let mut source = level("Start");
            source.script =
                format!("function update(dt,g) g.progress.key=true g.checkpoint() {bad} end");
            let mut game = Play::start(&source).unwrap();
            game.update(&source, default());
            assert!(game.script_error.is_some());
            assert!(game.travel.is_none() && game.progress.is_empty());
        }
    }
}
