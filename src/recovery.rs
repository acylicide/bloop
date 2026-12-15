//! Crash recovery is independent of manual saves, undo history and player saves.
use crate::{editor::Editor, files};
use bevy::prelude::*;
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const INTERVAL: Duration = Duration::from_secs(10);

// Keep the lease on a separate file because atomic saves replace the draft itself.
struct Draft {
    path: PathBuf,
    _lease: File,
}

impl Draft {
    fn claim(path: PathBuf) -> std::io::Result<Self> {
        let lease = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.with_extension("lock"))?;
        lease.try_lock()?;
        Ok(Self {
            path,
            _lease: lease,
        })
    }

    fn remove(self) -> std::io::Result<()> {
        let lock = self.path.with_extension("lock");
        if self.path.try_exists()? {
            fs::remove_file(&self.path)?;
        }
        drop(self);
        fs::remove_file(lock)
    }
}

#[derive(Resource, Default)]
pub struct Recovery {
    directory: Option<PathBuf>,
    active: Option<Draft>,
    offered: Option<Draft>,
    pub prompting: bool,
    next: Option<Instant>,
    last: Option<crate::level::Level>,
    job: Option<JoinHandle<Result<(), String>>>,
    error: Option<String>,
}

impl Recovery {
    pub fn new(dir: &Path) -> Self {
        let mut recovery = Self {
            directory: Some(dir.join("recovery")),
            ..default()
        };
        recovery.find();
        recovery
    }

    pub fn find(&mut self) {
        let Some(dir) = &self.directory else { return };
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let id = path.file_name()?.to_str()?.strip_suffix(".mini.json")?;
                uuid::Uuid::parse_str(id).ok()?;
                if !entry.file_type().ok()?.is_file() {
                    return None;
                }
                Some((entry.metadata().ok()?.modified().ok()?, path))
            })
            .collect();
        paths.sort_unstable_by_key(|(time, _)| std::cmp::Reverse(*time));
        self.offered = None;
        self.offered = paths
            .into_iter()
            .find_map(|(_, path)| Draft::claim(path).ok());
        self.prompting = self.offered.is_some();
    }

    pub fn offered(&self) -> Option<&Path> {
        self.offered.as_ref().map(|d| d.path.as_path())
    }

    pub fn discard_offer(&mut self) -> Result<(), String> {
        self.prompting = false;
        if let Some(draft) = self.offered.take() {
            draft.remove().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn adopt(&mut self) {
        self.clear();
        self.active = self.offered.take();
    }

    fn finish(&mut self) {
        if let Some(job) = self.job.take()
            && let Err(e) = job
                .join()
                .unwrap_or_else(|_| Err("Draft worker stopped".into()))
        {
            self.last = None;
            self.error = Some(e);
        }
    }

    pub fn clear(&mut self) {
        // Wait for the sole writer before deletion so a late save cannot resurrect a draft.
        self.finish();
        self.last = None;
        self.next = None;
        if let Some(draft) = self.active.take()
            && let Err(e) = draft.remove()
        {
            self.error = Some(e.to_string());
        }
    }

    fn write(&mut self, ed: &Editor) -> Result<(), String> {
        let Some(dir) = &self.directory else {
            return Ok(());
        };
        if self.active.is_none() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let path = dir.join(format!("{}.mini.json", uuid::Uuid::new_v4()));
            self.active = Some(Draft::claim(path).map_err(|e| e.to_string())?);
        }
        let path = self.active.as_ref().unwrap().path.clone();
        let snapshot = ed.design().clone();
        self.last = Some(snapshot.clone());
        self.job = Some(thread::spawn(move || files::save(&path, &snapshot)));
        Ok(())
    }

    fn tick(&mut self, ed: &mut Editor, now: Instant) {
        if self.directory.is_none() || ed.standalone {
            return;
        }
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            self.finish();
        }
        if !ed.dirty() {
            if self.active.is_some() {
                self.clear();
            }
            self.next = None;
        } else if now >= *self.next.get_or_insert(now + INTERVAL) && self.job.is_none() {
            self.next = Some(now + INTERVAL);
            if self.last.as_ref() != Some(ed.design())
                && let Err(e) = self.write(ed)
            {
                self.error = Some(e);
            }
        }
        if let Some(e) = self.error.take() {
            ed.status = format!("Error saving recovery draft · {e}");
            warn!("{}", ed.status);
        }
    }
}

pub fn update(mut recovery: ResMut<Recovery>, mut editor: ResMut<Editor>) {
    recovery.tick(&mut editor, Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;

    #[test]
    fn draft_survives_interruption_without_touching_manual_save_or_other_editors() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let path = dir.join("start.mini.json");
        let source = Level::demo();
        files::save(&path, &source).unwrap();
        let original = fs::read(&path).unwrap();
        let mut ed = Editor::new(source, Some(path.clone()));
        let mut recovery = Recovery::new(dir);
        let now = Instant::now();
        recovery.tick(&mut ed, now);
        assert!(recovery.active.is_none());
        ed.level.name = "Draft".into();
        ed.level.script = "function update() end".into();
        recovery.tick(&mut ed, now);
        recovery.tick(&mut ed, now + INTERVAL);
        recovery.finish();
        let draft = recovery.active.as_ref().unwrap().path.clone();
        assert!(draft.is_file());
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!Recovery::new(dir).prompting);
        ed.level.name = "Later changes".into();
        let design = ed.level.clone();
        ed.toggle_play();
        ed.session.original = Some(ed.level.clone());
        ed.level = Level::empty();
        recovery.tick(&mut ed, now + INTERVAL * 2);
        recovery.finish();
        drop(recovery);
        let mut recovery = Recovery::new(dir);
        assert!(recovery.prompting);
        assert_eq!(recovery.offered(), Some(draft.as_path()));
        let level = files::load(draft.clone(), &mut Assets::default(), false)
            .unwrap()
            .level;
        assert_eq!(level, design);
        recovery.adopt();
        let mut restored = Editor::from_code(level);
        assert!(restored.dirty() && restored.path.is_none());
        restored.saved(dir.join("copy.mini.json"), restored.level.clone());
        recovery.tick(&mut restored, now);
        assert!(!draft.exists());
        assert!(!Recovery::new(dir).prompting);
        assert_eq!(fs::read(&path).unwrap(), original);
    }

    #[test]
    fn later_keeps_the_draft_and_recovery_checks_for_unsaved_work() {
        use bevy_egui::egui::*;
        let dir = tempfile::tempdir().unwrap();
        let mut ed = Editor::from_code(Level::demo());
        let mut recovery = Recovery::new(dir.path());
        recovery.write(&ed).unwrap();
        recovery.finish();
        drop(recovery);
        let mut recovery = Recovery::new(dir.path());
        let path = recovery.offered().unwrap().to_owned();
        let ctx = Context::default();
        for label in ["Later", "Recover draft"] {
            recovery.find();
            let mut draw = |events| {
                ctx.run(
                    RawInput {
                        events,
                        ..default()
                    },
                    |ctx| {
                        crate::ui::draft_prompt(ctx, &mut ed, &mut recovery);
                    },
                )
            };
            draw(vec![]);
            let output = draw(vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .unwrap();
            for pressed in [true, false] {
                draw(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
            assert!(!recovery.prompting && path.is_file());
            assert!(ed.request.is_none());
            assert_eq!(ed.confirm.is_some(), label == "Recover draft");
        }
    }

    #[test]
    fn failed_draft_keeps_last_copy_and_discard_waits_for_writes() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let mut recovery = Recovery::new(dir);
        let mut ed = Editor::from_code(Level::demo());
        recovery.write(&ed).unwrap();
        recovery.finish();
        let path = recovery.active.as_ref().unwrap().path.clone();
        let original = fs::read(&path).unwrap();
        ed.level.version = 0;
        recovery.write(&ed).unwrap();
        recovery.finish();
        assert!(recovery.error.is_some());
        assert_eq!(fs::read(&path).unwrap(), original);
        ed.level.version = 1;
        recovery.write(&ed).unwrap();
        recovery.clear();
        assert!(!path.exists());
        recovery.write(&ed).unwrap();
        recovery.finish();
        drop(recovery);
        let mut recovery = Recovery::new(dir);
        assert!(recovery.prompting);
        recovery.discard_offer().unwrap();
        assert!(!Recovery::new(dir).prompting);
    }
}
