//! The start screen, where beginners pick a starting place instead of landing in a sample level.
use super::*;
use crate::files::Starter;

pub struct Welcome {
    pub(super) open: bool,
    /// Opened from File, so it can go back to the level that was already open.
    pub(super) can_close: bool,
    /// The level path before Open was chosen. Open closes the screen only if a level loads.
    opening: Option<Option<std::path::PathBuf>>,
}

impl Default for Welcome {
    fn default() -> Self {
        Self {
            open: tour::normal_launch(),
            can_close: false,
            opening: None,
        }
    }
}

struct Card {
    starter: Starter,
    title: &'static str,
    body: &'static str,
    tag: &'static str,
    picture: &'static [u8],
}

const CARDS: [Card; 3] = [
    Card {
        starter: Starter::Meadow,
        title: "Empty meadow",
        body: "A quiet field with just the Traveler. Build anything you like.",
        tag: "Start fresh",
        picture: include_bytes!("../../assets/pictures/start-meadow.png"),
    },
    Card {
        starter: Starter::Camp,
        title: "Cozy camp",
        body: "A cabin, a tent and a crackling campfire, ready to decorate.",
        tag: "Decorate",
        picture: include_bytes!("../../assets/pictures/start-camp.png"),
    },
    Card {
        starter: Starter::Sparks,
        title: "Collect the sparks",
        body: "A little adventure by the creek. Can you find all four sparks?",
        tag: "Play first",
        picture: include_bytes!("../../assets/pictures/start-sparks.png"),
    },
];

const CARD: Vec2 = vec2(300., 276.);
const PICTURE: Vec2 = vec2(300., 170.);

impl Welcome {
    /// Opens the start screen over the current level.
    pub(super) fn reopen(&mut self) {
        self.open = true;
        self.can_close = true;
        self.opening = None;
    }

    /// Notices when a level picked from here has finished loading.
    pub(super) fn watch(&mut self, ed: &Editor) {
        if ed.busy || ed.request.is_some() {
            return;
        }
        if let Some(before) = self.opening.take()
            && ed.path != before
        {
            self.open = false;
        }
    }

    pub(super) fn show(&mut self, ctx: &Context, ed: &mut Editor) {
        if self.can_close
            && !ed.busy
            && ed.problem.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.open = false;
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BAR))
            .show(ctx, |ui| {
                let screen = ui.max_rect();
                let gap = 22.;
                let content = vec2(CARD.x * 3. + gap * 2., 92. + 26. + CARD.y + 76.);
                let top = (screen.center().y - content.y * 0.5).max(screen.top() + 16.);
                let left = screen.center().x - content.x * 0.5;
                let area = Rect::from_min_size(pos2(left, top), content);
                ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                    ui.horizontal(|ui| {
                        cute::mascot(ui);
                        ui.add_space(8.);
                        ui.vertical(|ui| {
                            ui.add_space(18.);
                            ui.label(
                                RichText::new("Hi! I’m the Traveler. Where shall we start?")
                                    .size(24.)
                                    .strong()
                                    .color(WHITE),
                            );
                            ui.colored_label(
                                MUTED,
                                "Pick a starting place. You can change everything later.",
                            );
                        });
                    });
                    ui.add_space(14.);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for card in &CARDS {
                            if self.card(ui, card) {
                                ed.action(Action::Starter(card.starter));
                                self.open = false;
                            }
                        }
                    });
                    ui.add_space(18.);
                    ui.horizontal(|ui| {
                        let open = icon_button(ui, "Open a level…", FOLDER_OPEN)
                            .on_hover_text("Open a .mini.json file   Ctrl+O");
                        if open.clicked() {
                            self.opening = Some(ed.path.clone());
                            ed.action(Action::Open(None));
                        }
                        if self.can_close && ui.button("Back to my level").clicked() {
                            self.open = false;
                        }
                    });
                });
            });
    }

    /// Draws one picture card and returns whether it was chosen.
    fn card(&self, ui: &mut Ui, card: &Card) -> bool {
        let (rect, response) = ui.allocate_exact_size(CARD, Sense::click());
        let hover = response.hovered() || response.has_focus();
        let lift = (cute::bounce(ui.ctx(), response.id, hover) * 6.).round();
        let r = rect.translate(vec2(0., -lift));
        let p = ui.painter();
        p.rect_filled(r, 18, if hover { HOVER } else { PANEL });
        let picture = Rect::from_min_size(r.min, PICTURE);
        let texture = cute::picture(ui.ctx(), card.title, card.picture);
        p.add(
            epaint::RectShape::filled(
                picture,
                CornerRadius {
                    nw: 18,
                    ne: 18,
                    sw: 0,
                    se: 0,
                },
                Color32::WHITE,
            )
            .with_texture(texture.id(), Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))),
        );
        let chip = p.layout_no_wrap(card.tag.into(), FontId::proportional(12.), FIELD);
        let chip_rect = Rect::from_min_size(
            picture.left_top() + vec2(12., 12.),
            chip.size() + vec2(16., 8.),
        );
        p.rect_filled(chip_rect, 9, WHITE);
        p.galley(chip_rect.min + vec2(8., 4.), chip, FIELD);
        let text = r.shrink2(vec2(16., 0.));
        p.text(
            pos2(text.left(), picture.bottom() + 24.),
            Align2::LEFT_CENTER,
            card.title,
            FontId::proportional(19.),
            WHITE,
        );
        let body = p.layout(
            card.body.into(),
            TextStyle::Body.resolve(ui.style()),
            MUTED,
            text.width(),
        );
        p.galley(pos2(text.left(), picture.bottom() + 44.), body, MUTED);
        p.rect_stroke(
            r,
            18,
            Stroke::new(
                if hover { 2_f32 } else { 1. },
                if hover { WHITE } else { CONTROL },
            ),
            StrokeKind::Inside,
        );
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, card.title));
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_a_card_loads_its_level() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::default();
        let mut welcome = Welcome {
            open: true,
            ..Welcome::default()
        };
        let frame = |ed: &mut Editor, welcome: &mut Welcome, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.))),
                    events,
                    ..Default::default()
                },
                |ctx| welcome.show(ctx, ed),
            )
        };
        frame(&mut ed, &mut welcome, vec![]);
        let output = frame(&mut ed, &mut welcome, vec![]);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.));
        let mut cozy = None;
        for shape in &output.shapes {
            if let Shape::Text(t) = &shape.shape {
                let rect = Rect::from_min_size(t.pos, t.galley.size());
                assert!(screen.contains_rect(rect), "{}", t.galley.text());
                if t.galley.text() == "Cozy camp" {
                    cozy = Some(rect.center());
                }
            }
        }
        let pos = cozy.expect("Cozy camp card");
        for pressed in [true, false] {
            frame(
                &mut ed,
                &mut welcome,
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
        assert!(!welcome.open);
        assert!(matches!(ed.request, Some(Action::Starter(Starter::Camp))));
    }
}
