use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const DISCLOSURE: &str = "Send editor launches and first playtests to PostHog with the app version and a random session ID. No project content or file paths.";

/// The folder name before the app was renamed to bloop.
const OLD_DIR: &str = "MiniEngine";

/// The folder that holds settings, recovery drafts and saved progress.
///
/// Called from several places, so the answer is worked out once per run. The first call moves
/// a folder left by an earlier version to its new name.
pub(crate) fn config_dir() -> Option<PathBuf> {
    static DIR: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|base| migrate(&base))
    })
    .clone()
}

/// Returns `base/bloop`. If only the old `base/MiniEngine` folder exists, it is renamed first.
/// When the rename fails, the old folder keeps being used. Nothing is deleted or merged.
fn migrate(base: &Path) -> PathBuf {
    let dir = base.join("bloop");
    let old = base.join(OLD_DIR);
    if !dir.exists() && old.is_dir() {
        if let Err(err) = fs::rename(&old, &dir) {
            bevy::log::warn!(
                "Could not move {} to {}: {err}",
                old.display(),
                dir.display()
            );
            return old;
        }
    }
    dir
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    font_size: u8,
    pub script_size: u8,
    compact: bool,
    pub status_bar: bool,
    pub panels: Panels,
    telemetry: Option<bool>,
    /// The bloop when adding objects.
    pub sound_effects: bool,
    /// Turns off pops, bounces, sparkles and swaying thumbnails.
    pub reduce_motion: bool,
    /// Frame rate and the scene's size in pixels, in the status bar.
    pub details: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            font_size: 14,
            script_size: 15,
            compact: false,
            status_bar: true,
            panels: Panels::default(),
            telemetry: None,
            sound_effects: true,
            reduce_motion: false,
            details: false,
        }
    }
}

impl Preferences {
    fn read(path: &Path) -> Self {
        let mut prefs: Self = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        prefs.font_size = prefs.font_size.clamp(12, 16);
        prefs.script_size = prefs.script_size.clamp(12, 24);
        prefs
    }

    fn save(self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(tmp.as_file(), &self)?;
        tmp.persist(dir.join("settings.json"))?;
        Ok(())
    }

    pub(super) fn apply(self, ctx: &Context) {
        ctx.style_mut(|s| {
            let font = FontId::proportional(self.font_size as f32);
            s.text_styles.insert(TextStyle::Body, font.clone());
            s.text_styles.insert(TextStyle::Button, font);
            s.spacing.item_spacing = if self.compact {
                vec2(6., 4.)
            } else {
                vec2(8., 7.)
            };
            s.spacing.button_padding = if self.compact {
                vec2(7., 4.)
            } else {
                vec2(10., 6.)
            };
            s.spacing.interact_size.y = if self.compact { 22. } else { 26. };
            s.animation_time = if self.reduce_motion { 0. } else { 1. / 12. };
        });
        ctx.data_mut(|d| d.insert_temp(Id::new(CALM), self.reduce_motion));
    }
}

#[derive(Default)]
pub struct Settings {
    dir: Option<PathBuf>,
    session: telemetry::Session,
    pub(super) support: support::Prompt,
    pub(super) initialized: bool,
    pub(super) open: bool,
    pub(super) pinned: bool,
    /// The layout to bring back after hiding every panel.
    pub(super) hidden: Option<Panels>,
    /// Asks for the start screen, from File or Ctrl+N.
    pub(super) start_screen: bool,
    pub(super) current: Preferences,
    draft: Preferences,
    error: Option<String>,
}

impl Settings {
    pub(super) fn load(&mut self, ctx: &Context) {
        self.dir = config_dir();
        self.support.load(self.dir.as_deref());
        if let Some(dir) = &self.dir {
            self.current = Preferences::read(&dir.join("settings.json"));
            self.draft = self.current;
            self.current.apply(ctx);
        }
    }

    fn save(&self) -> io::Result<()> {
        let dir = self
            .dir
            .as_deref()
            .ok_or_else(|| io::Error::other("No configuration folder"))?;
        self.draft.save(dir)
    }

    /// The panels to draw. The quick tour shows all of them without changing the saved layout.
    pub(super) fn panels(&self) -> Panels {
        if self.pinned {
            Panels {
                pinned: true,
                ..Default::default()
            }
        } else {
            self.current.panels
        }
    }

    /// Saves changes made outside the settings dialog, such as hiding a panel.
    pub(super) fn keep_layout(&mut self) {
        if self.open || self.draft == self.current {
            return;
        }
        self.draft = self.current;
        if let Err(err) = self.save() {
            bevy::log::warn!("Could not save the panel layout: {err}");
        }
    }

    pub(super) fn track(&mut self, playing: bool) {
        self.session
            .update(self.current.telemetry, playing, telemetry::send);
    }

    pub(super) fn needs_consent(&self) -> bool {
        self.current.telemetry.is_none()
    }

    pub(super) fn ask_consent(&mut self, ctx: &Context) {
        let response = Modal::new(Id::new("telemetry-consent"))
            .frame(bar(PANEL, 24, 22).corner_radius(18))
            .show(ctx, |ui| {
                ui.set_width(390.);
                ui.heading("Share usage data?");
                ui.label(DISCLOSURE);
                ui.colored_label(MUTED, "Change this anytime in File > Settings > Privacy.");
                ui.add_space(8.);
                ui.horizontal(|ui| {
                    if ui.button("No thanks").clicked() {
                        Some(false)
                    } else if ui.button("Allow telemetry").clicked() {
                        Some(true)
                    } else {
                        None
                    }
                })
                .inner
            });
        if let Some(allow) = response
            .inner
            .or_else(|| response.should_close().then_some(false))
        {
            self.draft.telemetry = Some(allow);
            if let Err(err) = self.save() {
                bevy::log::warn!("Could not save telemetry preference: {err}");
                self.draft.telemetry = Some(false);
            }
            self.current = self.draft;
        }
    }

    pub(super) fn show(&mut self, ctx: &Context) {
        let mut save = false;
        let response = Modal::new(Id::new("editor-settings"))
            .frame(bar(PANEL, 24, 22).corner_radius(18))
            .show(ctx, |ui| {
                ui.set_width(680.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
                    lucide(ui.painter(), r.center(), SETTINGS, 20., WHITE);
                    ui.heading("Settings");
                });
                ui.add_space(6.);
                let draft = &mut self.draft;
                ui.columns(2, |columns| {
                    let ui = &mut columns[0];
                    Section::new(SWATCHES, "Appearance").show(ui, |ui| {
                        for (label, value, range) in [
                            ("Editor text", &mut draft.font_size, 12..=16),
                            ("Script text", &mut draft.script_size, 12..=24),
                        ] {
                            field_row(ui, label, "", |ui| {
                                ui.add(SliderField::new(value, range).suffix(" pt").label(label))
                            });
                        }
                        bar(FIELD, 12, 8).corner_radius(10).show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(RichText::new("Level script").size(draft.font_size as f32));
                            ui.label(
                                RichText::new("function update(dt, game)")
                                    .monospace()
                                    .size(draft.script_size as f32)
                                    .color(MUTED),
                            );
                        });
                        switch(
                            ui,
                            &mut draft.compact,
                            "Compact spacing",
                            "Smaller gaps between rows and buttons, to fit more on a small screen",
                        );
                        switch(
                            ui,
                            &mut draft.status_bar,
                            "Status bar",
                            "The strip along the bottom with tips and messages",
                        );
                        ui.add_enabled_ui(draft.status_bar, |ui| {
                            switch(
                                ui,
                                &mut draft.details,
                                "Frame rate and pixel size",
                                "Adds FPS and the scene's size in pixels to the status bar",
                            );
                        });
                    });
                    let ui = &mut columns[1];
                    Section::new(SPARKLES, "Motion and sound").show(ui, |ui| {
                        switch(
                            ui,
                            &mut draft.sound_effects,
                            "Sound effects",
                            "A soft bloop when you add an object",
                        );
                        switch(
                            ui,
                            &mut draft.reduce_motion,
                            "Reduce motion",
                            "Turns off pops, bounces, sparkles and swaying pictures",
                        );
                    });
                    ui.add_space(8.);
                    Section::new(LOCK, "Privacy").show(ui, |ui| {
                        let mut enabled = draft.telemetry == Some(true);
                        if switch(ui, &mut enabled, "Share usage data", "").changed() {
                            draft.telemetry = Some(enabled);
                        }
                        note_line(ui, DISCLOSURE);
                    });
                });
                ui.add_space(10.);
                if let Some(error) = &self.error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                ui.horizontal(|ui| {
                    if quiet_button(ui, RESET, "Reset defaults")
                        .on_hover_text("Go back to the original settings. Privacy stays as it is.")
                        .clicked()
                    {
                        self.draft = Preferences {
                            telemetry: self.current.telemetry,
                            ..Default::default()
                        };
                    }
                    right(ui, |ui| {
                        save = primary_button(ui, "Apply").clicked();
                        if ui
                            .add(Button::new("Cancel").min_size(vec2(0., BOX)))
                            .clicked()
                        {
                            self.open = false;
                        }
                    });
                });
            });
        if save {
            match self.save() {
                Ok(()) => {
                    self.current = self.draft;
                    self.current.apply(ctx);
                    self.open = false;
                }
                Err(err) => self.error = Some(format!("Could not save settings: {err}")),
            }
        }
        if response.should_close() || !self.open {
            self.open = false;
            self.draft = self.current;
            self.error = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consent_and_privacy_toggle_persist_only_after_confirmation() {
        for (choice, allow) in [("Allow telemetry", true), ("No thanks", false)] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            fs::write(&path, r#"{"font_size":16}"#).unwrap();
            let current = Preferences::read(&path);
            let mut settings = Settings {
                dir: Some(dir.path().into()),
                current,
                draft: current,
                ..Default::default()
            };
            assert!(settings.needs_consent());
            let ctx = Context::default();
            style(&ctx);
            let click = |settings: &mut Settings, label: &str| {
                let mut frame = |events| {
                    ctx.run(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.))),
                            events,
                            ..Default::default()
                        },
                        |ctx| {
                            if settings.open {
                                settings.show(ctx);
                            } else if settings.needs_consent() {
                                settings.ask_consent(ctx);
                            }
                        },
                    )
                };
                frame(vec![]);
                let output = frame(vec![]);
                let pos = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Text(t) if t.galley.text() == label => {
                            Some(t.pos + t.galley.size() * 0.5)
                        }
                        _ => None,
                    })
                    .expect(label);
                for pressed in [true, false] {
                    frame(vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ]);
                }
            };
            click(&mut settings, choice);
            assert!(!settings.needs_consent());
            assert_eq!(Preferences::read(&path).telemetry, Some(allow));
            assert_eq!(Preferences::read(&path).font_size, 16);
            settings.open = true;
            click(&mut settings, "Share usage data");
            assert_eq!(settings.draft.telemetry, Some(!allow));
            assert_eq!(settings.current.telemetry, Some(allow));
            click(&mut settings, "Apply");
            assert_eq!(Preferences::read(&path).telemetry, Some(!allow));
        }
    }

    #[test]
    fn preferences_round_trip_and_recover_from_invalid_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let prefs = Preferences {
            font_size: 16,
            script_size: 21,
            compact: true,
            status_bar: false,
            panels: Panels {
                objects: false,
                ..Default::default()
            },
            telemetry: Some(true),
            sound_effects: false,
            reduce_motion: true,
            details: true,
        };
        prefs.save(dir.path()).unwrap();
        assert_eq!(Preferences::read(&path), prefs);
        Preferences::default().save(dir.path()).unwrap();
        assert_eq!(Preferences::read(&path), Preferences::default());
        fs::write(&path, r#"{"font_size":0,"script_size":250}"#).unwrap();
        assert_eq!(
            Preferences::read(&path),
            Preferences {
                font_size: 12,
                script_size: 24,
                ..Default::default()
            }
        );
        fs::write(&path, "{").unwrap();
        assert_eq!(Preferences::read(&path), Preferences::default());
    }

    #[test]
    fn hidden_panels_persist() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut settings = Settings {
            dir: Some(dir.path().into()),
            ..Default::default()
        };
        settings.keep_layout();
        assert!(!path.exists());
        settings.current.panels.objects = false;
        settings.keep_layout();
        assert_eq!(Preferences::read(&path), settings.current);
        // Settings saved before panels could be hidden still show everything.
        fs::write(&path, r#"{"status_bar":false}"#).unwrap();
        assert_eq!(Preferences::read(&path).panels, Panels::default());
    }

    #[test]
    fn settings_fit_at_max_font_sizes_and_escape_discards_edits() {
        let ctx = Context::default();
        style(&ctx);
        let current = Preferences {
            font_size: 16,
            script_size: 24,
            ..Default::default()
        };
        current.apply(&ctx);
        let mut settings = Settings {
            open: true,
            current,
            draft: current,
            ..Default::default()
        };
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.));
        let frame = |settings: &mut Settings, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| settings.show(ctx),
            )
        };
        frame(&mut settings, vec![]);
        let output = frame(&mut settings, vec![]);
        let mut labels = Vec::new();
        for shape in &output.shapes {
            if let Shape::Text(t) = &shape.shape {
                assert!(
                    screen.contains_rect(Rect::from_min_size(t.pos, t.galley.size())),
                    "{}",
                    t.galley.text()
                );
                labels.push(t.galley.text());
            }
        }
        for label in [
            "Appearance",
            "Motion and sound",
            "Sound effects",
            "Reduce motion",
            "Editor text",
            "16 pt",
            "24 pt",
            "Privacy",
            "Share usage data",
            "Reset defaults",
            "Apply",
            "Cancel",
        ] {
            assert!(labels.contains(&label), "{label}");
        }
        settings.draft.compact = true;
        frame(
            &mut settings,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(!settings.open);
        assert_eq!(settings.draft, current);
    }

    #[test]
    fn old_settings_folder_is_renamed_once_and_never_overwritten() {
        let base = tempfile::tempdir().unwrap();
        let (old, new) = (base.path().join("MiniEngine"), base.path().join("bloop"));
        assert_eq!(migrate(base.path()), new);
        assert!(!old.exists() && !new.exists());

        fs::create_dir_all(old.join("recovery")).unwrap();
        fs::write(old.join("settings.json"), b"{\"compact\":true}").unwrap();
        assert_eq!(migrate(base.path()), new);
        assert!(!old.exists());
        assert!(new.join("recovery").is_dir());
        assert_eq!(
            fs::read(new.join("settings.json")).unwrap(),
            b"{\"compact\":true}"
        );
        assert_eq!(migrate(base.path()), new);

        let other = tempfile::tempdir().unwrap();
        fs::create_dir_all(other.path().join("MiniEngine")).unwrap();
        fs::write(
            other.path().join("MiniEngine").join("settings.json"),
            b"old",
        )
        .unwrap();
        fs::create_dir_all(other.path().join("bloop")).unwrap();
        assert_eq!(migrate(other.path()), other.path().join("bloop"));
        assert!(
            other
                .path()
                .join("MiniEngine")
                .join("settings.json")
                .exists()
        );
    }
}
