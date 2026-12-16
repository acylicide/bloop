use super::*;
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Add,
    Edit,
    Paint,
    Play,
    Save,
}

const STEPS: [Step; 5] = [Step::Add, Step::Edit, Step::Paint, Step::Play, Step::Save];

pub struct Tour {
    pub(super) normal_launch: bool,
    marker: Option<PathBuf>,
    step: Option<Step>,
    pub(super) terrain: Rect,
    pub(super) properties: Rect,
    pub(super) play: Rect,
    pub(super) save: Rect,
}

/// Whether the editor was started on its own, rather than to open, play, capture or measure a level.
pub(super) fn normal_launch() -> bool {
    !std::env::args_os().any(|a| {
        matches!(
            a.to_str(),
            Some("--open" | "--play" | "--capture" | "--benchmark")
        )
    })
}

impl Default for Tour {
    fn default() -> Self {
        let marker = settings::config_dir().map(|dir| dir.join("tour-v1"));
        let normal_launch = normal_launch();
        let show = normal_launch && !marker.as_ref().is_some_and(|p| p.exists());
        Self {
            normal_launch,
            marker,
            step: show.then_some(Step::Add),
            terrain: Rect::NOTHING,
            properties: Rect::NOTHING,
            play: Rect::NOTHING,
            save: Rect::NOTHING,
        }
    }
}

// Only watch the current task, and only for the duration of this UI pass.
pub(super) enum Watch {
    Objects(usize),
    Transform(usize, [f32; 6]),
    Terrain(Arc<crate::terrain::Field>),
    Playing,
    None,
}

fn transform(obj: &Object) -> [f32; 6] {
    let [x, y, z] = obj.position;
    [x, y, z, obj.yaw, obj.scale, obj.settings.height]
}

impl Tour {
    pub(super) fn active(&self) -> bool {
        self.step.is_some()
    }

    pub(super) fn start(&mut self, ed: &mut Editor) {
        // Replay returns to the scene, where the highlighted controls live.
        ed.designer.open = false;
        ed.scripting = false;
        if ed.audio_open {
            ed.audio_open = false;
            ed.preview.push(crate::sound::Request::Reset);
        }
        self.step = Some(Step::Add);
    }

    fn finish(&mut self) {
        self.step = None;
        if let Some(path) = &self.marker
            && let Some(dir) = path.parent()
            && let Err(err) =
                std::fs::create_dir_all(dir).and_then(|_| std::fs::write(path, b"seen"))
        {
            bevy::log::warn!("Could not save tour preference: {err}");
        }
    }

    pub(super) fn watch(&self, ed: &Editor) -> Watch {
        match self.step {
            None => Watch::None,
            _ if ed.play.is_some() => Watch::Playing,
            Some(Step::Add) => Watch::Objects(ed.level.objects.len()),
            Some(Step::Edit) => ed.selected.only().map_or(Watch::None, |i| {
                Watch::Transform(i, transform(&ed.level.objects[i]))
            }),
            Some(Step::Paint) if ed.brush.is_some() => Watch::Terrain(ed.level.field.clone()),
            _ => Watch::None,
        }
    }

    pub(super) fn show(&mut self, ctx: &Context, ed: &Editor, before: Watch) {
        if ed.session.confirm_reset || ctx.memory(|m| m.top_modal_layer().is_some()) {
            return;
        }
        let playing = ed.play.is_some();
        if playing {
            self.step = Some(Step::Play);
        } else if ed.designer.open || ed.scripting || ed.audio_open {
            return;
        } else {
            match before {
                Watch::Objects(n) if ed.level.objects.len() > n => self.step = Some(Step::Edit),
                Watch::Transform(i, old)
                    if ed.selected.only() == Some(i) && transform(&ed.level.objects[i]) != old =>
                {
                    self.step = Some(Step::Paint);
                }
                Watch::Terrain(old) if !Arc::ptr_eq(&old, &ed.level.field) => {
                    self.step = Some(Step::Play);
                }
                Watch::Playing => self.step = Some(Step::Save),
                _ => {}
            }
        }
        let Some(step) = self.step else { return };
        let panel = |name| {
            panel::PanelState::load(ctx, Id::new(name)).map_or(Rect::NOTHING, |s| s.rect.shrink(4.))
        };
        let shelf = panel("assets");
        let objects = panel("scene");
        let properties = if self.properties.is_positive() {
            self.properties
        } else {
            panel("details")
        };
        let (target, heading, body) = match step {
            Step::Add if ed.level.player().is_none() => (
                shelf,
                "First, add me!",
                "Choose Built-in, then click Traveler. That’s me, the character you control in Play.",
            ),
            Step::Add => (
                shelf,
                "Hi! Let’s add something",
                "Click a tile in Add objects below. Try a mushroom. It pops up in the middle of the scene.",
            ),
            Step::Edit if ed.level.objects.is_empty() => (
                shelf,
                "Pick an object to edit",
                "Click a tile below to add an object and open its Properties.",
            ),
            Step::Edit if ed.selected.only().is_none() => (
                objects,
                "Select one object",
                "Click a name in Objects to see its Properties. Double-click to center the view.",
            ),
            Step::Edit => (
                properties,
                "Move, rotate or resize",
                "Drag the object to move it. Drag the gold ring to rotate, a red or blue cube to resize, or the green cube to change height. Right-click it for more options.",
            ),
            Step::Paint if ed.brush.is_none() => (
                self.terrain.expand(3.),
                "Try the terrain tools",
                "Click Terrain above the scene to open the paint and sculpt brushes in Properties.",
            ),
            Step::Paint => (
                properties,
                "Paint a path",
                "Choose Dirt or Ice under Paint, then drag across the ground. Ctrl+Z undoes a stroke.",
            ),
            Step::Play if playing => (
                self.play.expand(3.),
                "Let’s explore together",
                "Move me with WASD and press E to interact. Click Stop or press Esc to return to the editor.",
            ),
            Step::Play if ed.level.player().is_none() => (
                shelf,
                "Add me so we can play",
                "Choose Built-in and click Traveler. Play needs someone to walk around as.",
            ),
            Step::Play => (
                self.play.expand(3.),
                "Test your level",
                "Click Play or press F5 to try your changes. You can return to editing at any time.",
            ),
            Step::Save if ed.path.is_some() && !ed.dirty() => (
                self.save.expand(3.),
                "Saved. Nice work!",
                "Use Ctrl+S to save future edits. Click Quick tour any time and I’ll show you around again.",
            ),
            Step::Save => (
                self.save.expand(3.),
                "Keep your work",
                "Click Save or press Ctrl+S. The star beside the level name means you have unsaved edits.",
            ),
        };
        if target.is_positive() {
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("tour-highlight")));
            p.rect_stroke(target, 10, Stroke::new(4., BAR), StrokeKind::Inside);
            p.rect_stroke(target, 10, Stroke::new(2., WHITE), StrokeKind::Inside);
        }

        let index = step as usize;
        let screen = ctx.content_rect();
        let bottom = if playing {
            screen.bottom() - 48.
        } else {
            shelf.top() - 16.
        };
        let (pivot, x) = if target == objects {
            (Align2::RIGHT_BOTTOM, screen.right() - 12.)
        } else {
            (Align2::LEFT_BOTTOM, screen.left() + 12.)
        };
        let response = Area::new(Id::new("quick-tour"))
            .pivot(pivot)
            .fixed_pos(pos2(x, bottom))
            .order(Order::Middle)
            .show(ctx, |ui| {
                bar(BAR, 16, 13)
                    .corner_radius(14)
                    .stroke(Stroke::new(1., ACTIVE))
                    .show(ui, |ui| {
                        ui.set_width(316.);
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                WHITE,
                                format!("Quick tour   {} / {}", index + 1, STEPS.len()),
                            );
                            right(ui, |ui| {
                                for i in (0..STEPS.len()).rev() {
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(16., 4.), Sense::hover());
                                    ui.painter().rect_filled(
                                        r,
                                        2,
                                        if i <= index { WHITE } else { CONTROL },
                                    );
                                }
                            });
                        });
                        ui.heading(heading);
                        ui.colored_label(MUTED, body);
                        ui.add_space(3.);
                        ui.horizontal(|ui| {
                            if link(ui, "Skip onboarding").clicked() {
                                self.finish();
                            }
                            if !playing {
                                right(ui, |ui| {
                                    let next = STEPS.get(index + 1);
                                    let label = if next.is_some() { "Next" } else { "Finish" };
                                    if ui
                                        .add(
                                            Button::new(RichText::new(label).color(FIELD))
                                                .fill(WHITE),
                                        )
                                        .clicked()
                                    {
                                        match next {
                                            Some(&next) => self.step = Some(next),
                                            None => self.finish(),
                                        }
                                    }
                                    if index > 0 && ui.button("Back").clicked() {
                                        self.step = Some(STEPS[index - 1]);
                                    }
                                });
                            }
                        });
                    });
            });
        // The Traveler hosts the tour, standing on top of the card.
        let card = response.response.rect;
        let side = Rect::from_min_size(
            pos2(
                card.right() - cute::MASCOT.x - 18.,
                card.top() - cute::MASCOT.y + 8.,
            ),
            cute::MASCOT,
        );
        let p = ctx.layer_painter(response.response.layer_id);
        cute::paint_mascot(&p, side);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &Context, ed: &mut Editor, tour: &mut Tour, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.))),
                events,
                ..Default::default()
            },
            |ctx| {
                let before = tour.watch(ed);
                let mut settings = Settings::default();
                settings.pinned = tour.active();
                shortcuts(ctx, ed, &mut settings);
                header(ctx, ed, tour, &mut settings);
                status(ctx, ed, false);
                if ed.play.is_none() {
                    scene_panels(ctx, ed, tour, &mut settings);
                }
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    viewport::draw(ui, ed, TextureId::User(0));
                });
                if tour.active() {
                    tour.show(ctx, ed, before);
                }
            },
        )
    }

    fn click(ctx: &Context, ed: &mut Editor, tour: &mut Tour, label: &str) {
        frame(ctx, ed, tour, vec![]);
        let output = frame(ctx, ed, tour, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => {
                    let rect = Rect::from_min_size(t.pos, t.galley.size());
                    assert!(s.clip_rect.contains_rect(rect), "{label} clipped");
                    Some(rect.center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {label}"));
        click_at(ctx, ed, tour, pos);
    }

    fn click_at(ctx: &Context, ed: &mut Editor, tour: &mut Tour, pos: Pos2) {
        for pressed in [true, false] {
            frame(
                ctx,
                ed,
                tour,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    }

    #[test]
    fn editing_through_highlights_advances_the_tour() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::default();
        let mut tour = Tour {
            marker: None,
            ..Tour::default()
        };
        tour.start(&mut ed);
        frame(&ctx, &mut ed, &mut tour, vec![]);
        let output = frame(&ctx, &mut ed, &mut tour, vec![]);
        let shelf = panel::PanelState::load(&ctx, Id::new("assets"))
            .unwrap()
            .rect;
        assert!(output.shapes.iter().any(|s| matches!(&s.shape,
            Shape::Rect(r) if r.stroke.color == WHITE && r.rect == shelf.shrink(4.)
        )));
        let card = ctx.memory(|m| m.area_rect("quick-tour")).unwrap();
        assert!(!card.intersects(shelf));
        click(&ctx, &mut ed, &mut tour, "Mushroom");
        assert_eq!(tour.step, Some(Step::Edit));
        assert!(tour.properties.is_positive());
        frame(
            &ctx,
            &mut ed,
            &mut tour,
            vec![Event::Key {
                key: Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert_eq!(tour.step, Some(Step::Paint));
        click(&ctx, &mut ed, &mut tour, "Terrain");
        assert!(ed.brush.is_some());
        assert_eq!(tour.step, Some(Step::Paint));
        click(&ctx, &mut ed, &mut tour, "Dirt");
        assert!(tour.properties.is_positive());
        assert_eq!(ed.brush, Some(Brush::Paint(Surface::Dirt)));
        assert_eq!(tour.step, Some(Step::Paint));
        click_at(&ctx, &mut ed, &mut tour, pos2(500., 300.));
        assert_eq!(tour.step, Some(Step::Play));
        click(&ctx, &mut ed, &mut tour, "Play");
        assert!(ed.play.is_some());
        click(&ctx, &mut ed, &mut tour, "Stop");
        assert_eq!(tour.step, Some(Step::Save));
        click(&ctx, &mut ed, &mut tour, "Finish");
        assert!(!tour.active());
    }

    #[test]
    fn tour_navigation_and_dismissal() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("seen");
        let ctx = Context::default();
        style(&ctx);
        // Browsing the guide must preserve values with more precision than the sliders display.
        let mut ed = Editor::new(
            Level {
                wind: 0.85,
                ..Level::empty()
            },
            None,
        );
        let mut tour = Tour {
            marker: Some(marker.clone()),
            ..Tour::default()
        };
        tour.start(&mut ed);
        for (label, expected) in [
            ("Next", Some(Step::Edit)),
            ("Back", Some(Step::Add)),
            ("Next", Some(Step::Edit)),
            ("Next", Some(Step::Paint)),
            ("Next", Some(Step::Play)),
            ("Next", Some(Step::Save)),
            ("Finish", None),
            ("Skip onboarding", None),
        ] {
            if !tour.active() {
                click(&ctx, &mut ed, &mut tour, "File");
                // The smallest window shows the tour's icon without its name.
                click(&ctx, &mut ed, &mut tour, &COMPASS.to_string());
            }
            click(&ctx, &mut ed, &mut tour, label);
            assert_eq!(tour.step, expected, "{label}");
            assert_eq!(marker.exists(), expected.is_none());
            if marker.exists() {
                std::fs::remove_file(&marker).unwrap();
            }
        }
        assert!(!ed.dirty());
    }
}
