use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};

const DELAY: f64 = 10. * 60.;
const GITHUB: &str = "https://github.com/acylicide/miniengine";

#[derive(Default)]
pub(super) struct Prompt {
    path: Option<PathBuf>,
    seconds: f64,
    last_focused: Option<f32>,
    dismissed: bool,
    pub(super) open: bool,
}

impl Prompt {
    pub(super) fn load(&mut self, dir: Option<&Path>) {
        if std::env::args_os().any(|a| a == "--capture" || a == "--benchmark") {
            self.dismissed = true;
            return;
        }
        let Some(dir) = dir else { return };
        let path = dir.join("support-v1");
        (self.seconds, self.dismissed) = Self::progress(&path);
        self.path = Some(path);
    }

    fn progress(path: &Path) -> (f64, bool) {
        let value = fs::read_to_string(path).unwrap_or_default();
        let seconds = value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|s| (0.0..=DELAY).contains(s))
            .unwrap_or_default();
        (seconds, value.trim() == "seen")
    }

    fn save(&self, value: &str) {
        if let Some(path) = &self.path
            && let Some(dir) = path.parent()
            && let Err(err) = fs::create_dir_all(dir).and_then(|_| fs::write(path, value))
        {
            bevy::log::warn!("Could not save support prompt progress: {err}");
        }
    }

    pub(super) fn tick(&mut self, now: f32, focused: bool) {
        if self.dismissed || self.seconds >= DELAY {
            return;
        }
        // The editor clock is shared by all egui passes in a frame.
        if let Some(last) = self.last_focused
            && focused
        {
            self.seconds = (self.seconds + f64::from((now - last).max(0.))).min(DELAY);
        }
        self.last_focused = focused.then_some(now);
    }

    pub(super) fn show(&mut self, ctx: &Context) {
        if self.dismissed || self.seconds < DELAY {
            return;
        }
        if !self.open {
            if ctx.wants_keyboard_input()
                || Popup::is_any_open(ctx)
                || ctx.input(|i| {
                    !i.focused
                        || !i.keys_down.is_empty()
                        || i.pointer.any_down()
                        || i.pointer.any_released()
                })
            {
                return;
            }
            self.open = true;
        }
        let response = Modal::new(Id::new("support"))
            .frame(bar(PANEL, 24, 22).corner_radius(18))
            .show(ctx, |ui| {
                ui.set_width(374.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(56.), Sense::hover());
                    ui.painter().rect_filled(r, 12, FIELD);
                    icon(ui.painter(), r.center(), Kind::Spark, 4.);
                    ui.add_space(4.);
                    ui.vertical(|ui| {
                        ui.heading("Enjoying MiniEngine?");
                        ui.colored_label(MUTED, "Star it on GitHub, or donate.");
                    });
                });
                ui.add_space(10.);
                ui.horizontal(|ui| {
                    if plain(ui, "No thanks").clicked() {
                        ui.close();
                    }
                    right(ui, |ui| {
                        if ui
                            .add(
                                Button::new(RichText::new("Star on GitHub").color(FIELD))
                                    .fill(WHITE),
                            )
                            .clicked()
                        {
                            ctx.open_url(OpenUrl::new_tab(GITHUB));
                            ui.close();
                        }
                        ui.add_enabled(false, Button::new("Donate"))
                            .on_disabled_hover_text("Donations aren't available yet.");
                    });
                });
            });
        if response.should_close() {
            self.open = false;
            self.dismissed = true;
            self.save("seen");
        }
    }
}

impl Drop for Prompt {
    fn drop(&mut self) {
        if self.dismissed || self.seconds == 0. {
            return;
        }
        // Another editor window may already have saved more time or dismissed the prompt.
        if let Some(path) = &self.path {
            let (seconds, dismissed) = Self::progress(path);
            if !dismissed && seconds < self.seconds {
                self.save(&self.seconds.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_focused_time_across_sessions_and_remembers_dismissal() {
        let dir = tempfile::tempdir().unwrap();
        {
            let mut first = Prompt::default();
            first.load(Some(dir.path()));
            first.tick(0., true);
            first.tick(300., true);
            first.tick(300., true);
            first.tick(301., false);
            first.tick(999., true);
            assert_eq!(first.seconds, 300.);
        }
        let ctx = Context::default();
        let frame = |prompt: &mut Prompt, events| {
            ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| prompt.show(ctx),
            )
        };
        let mut prompt = Prompt::default();
        prompt.load(Some(dir.path()));
        let mut other_editor = Prompt::default();
        other_editor.load(Some(dir.path()));
        prompt.tick(0., true);
        prompt.tick(299.99, true);
        frame(&mut prompt, vec![]);
        assert!(!prompt.open);
        prompt.tick(300., true);
        frame(&mut prompt, vec![]);
        assert!(prompt.open);
        frame(
            &mut prompt,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(!prompt.open);
        drop(prompt);
        drop(other_editor);
        let mut next = Prompt::default();
        next.load(Some(dir.path()));
        next.tick(0., true);
        next.tick(601., true);
        frame(&mut next, vec![]);
        assert!(!next.open);
    }

    #[test]
    fn waits_for_focus_and_for_editor_input_to_finish() {
        let ctx = Context::default();
        let mut prompt = Prompt::default();
        prompt.tick(0., true);
        prompt.tick(600., true);
        let mut frame = |focused, events| {
            let _ = ctx.run(
                RawInput {
                    focused,
                    events,
                    ..Default::default()
                },
                |ctx| prompt.show(ctx),
            );
            prompt.open
        };
        let escape = |pressed| Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let pointer = |pressed| Event::PointerButton {
            pos: pos2(20., 20.),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        assert!(!frame(false, vec![]));
        assert!(!frame(true, vec![escape(true)]));
        assert!(!frame(true, vec![escape(false), pointer(true)]));
        assert!(!frame(true, vec![pointer(false)]));
        assert!(frame(true, vec![]));
    }

    #[test]
    fn support_buttons_only_open_the_selected_link() {
        for label in ["No thanks", "Donate", "Star on GitHub"] {
            let ctx = Context::default();
            style(&ctx);
            let mut prompt = Prompt::default();
            prompt.tick(0., true);
            prompt.tick(600., true);
            let mut frame = |events| {
                ctx.run(
                    RawInput {
                        events,
                        ..Default::default()
                    },
                    |ctx| prompt.show(ctx),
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
            let mut urls = Vec::new();
            for pressed in [true, false] {
                let output = frame(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]);
                for command in output.platform_output.commands {
                    if let OutputCommand::OpenUrl(link) = command {
                        urls.push(link.url);
                    }
                }
            }
            assert_eq!(prompt.open, label == "Donate", "{label}");
            if label == "Star on GitHub" {
                assert_eq!(urls, [GITHUB]);
            } else {
                assert!(urls.is_empty());
            }
        }
    }
}
