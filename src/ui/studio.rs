use super::*;
use crate::{
    screens::{Click, Element, Layer, Phase, Screen},
    sound::{EVENTS, Request},
};

#[test]
fn drag_preview_and_click_game_buttons() {
    let mut ed = Editor::default();
    ed.designer.open = true;
    ed.level.screens.0[0].enabled = true;
    ed.level.screens.0[2].enabled = true;
    let ctx = Context::default();
    style(&ctx);
    let frame = |ed: &mut Editor, events: Vec<Event>| {
        let mut rect = Rect::NOTHING;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.))),
                events,
                ..Default::default()
            },
            |ctx| {
                if ed.play.is_none() {
                    panels(ctx, ed);
                }
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    rect = ui.max_rect();
                    viewport::draw(ui, ed, TextureId::Managed(1));
                    overlay(ui, ed);
                });
            },
        );
        rect
    };
    let pointer = |pos, pressed| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            },
        ]
    };
    frame(&mut ed, vec![]);
    let rect = frame(&mut ed, vec![]);
    let pos = bounds(&ed.level.screens.0[0].layers[2], rect).center();
    frame(&mut ed, pointer(pos, true));
    let end = pos + vec2(44., 26.);
    frame(&mut ed, vec![Event::PointerMoved(end)]);
    frame(&mut ed, pointer(end, false));
    assert_eq!(ed.designer.selected, 2);
    assert!(ed.level.screens.0[0].layers[2].center[0] > 54.);
    ed.toggle_play();
    for phase in [Phase::Start, Phase::End] {
        let rect = frame(&mut ed, vec![]);
        let pos = bounds(&ed.level.screens.0[phase as usize].layers[2], rect).center();
        frame(&mut ed, pointer(pos, true));
        frame(&mut ed, pointer(pos, false));
        assert_eq!(ed.play.as_ref().unwrap().phase, Phase::Hud);
        ed.play.as_mut().unwrap().finish(&ed.level);
    }
}

const GOLD: Color32 = Color32::from_rgb(255, 217, 145);

/// Width of the Level UI screens and layers panel, room for Start, HUD and End with their icons.
pub(super) const SCREENS_WIDTH: f32 = 248.;

pub(super) fn panels(ctx: &Context, ed: &mut Editor) {
    let d = &mut ed.designer;
    SidePanel::left("screen_layers")
        .exact_width(roomy(ctx, SCREENS_WIDTH))
        .resizable(false)
        .frame(bar(PANEL, 14, 16))
        .show(ctx, |ui| {
            ui.heading("Level UI");
            ui.add_space(6.);
            ui.colored_label(MUTED, "Screen");
            let icons = [SCREEN_START, SCREEN_HUD, SCREEN_END];
            let choices: Vec<_> = Phase::ALL
                .iter()
                .zip(icons)
                .map(|(phase, icon)| (phase.label(), icon))
                .collect();
            if let Some(i) = segments(
                ui,
                "screen",
                &choices,
                Phase::ALL.iter().position(|&p| p == d.phase),
            ) {
                d.phase = Phase::ALL[i];
                d.selected = 0;
            }
            let screen = &mut ed.level.screens.0[d.phase as usize];
            ui.checkbox(&mut screen.enabled, "Show in game");
            ui.colored_label(
                MUTED,
                match d.phase {
                    Phase::Start => "Shown before play begins.",
                    Phase::Hud => "Replaces the default HUD.",
                    Phase::End => "Shown on completion.",
                },
            );
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong("Layers");
                right(ui, |ui| {
                    ui.add_enabled_ui(screen.layers.len() < 64, |ui| {
                        ui.menu_button("+ Add", |ui| {
                            for kind in [Element::Text, Element::Panel, Element::Button] {
                                if ui.button(format!("{kind:?}")).clicked() {
                                    d.selected = screen.layers.len();
                                    screen.layers.push(Layer::new(kind, d.phase));
                                    screen.enabled = true;
                                    ui.close();
                                }
                            }
                        });
                    });
                });
            });
            ScrollArea::vertical()
                .id_salt("layers")
                .max_height((ui.available_height() - 118.).max(60.))
                .show(ui, |ui| {
                    for (i, l) in screen.layers.iter().enumerate().rev() {
                        let name = if l.kind == Element::Panel {
                            "Panel"
                        } else {
                            l.text.lines().next().unwrap_or("Text")
                        };
                        let symbol = match l.kind {
                            Element::Button => "B",
                            Element::Panel => "P",
                            Element::Text => "T",
                        };
                        if ui
                            .add_sized(
                                [ui.available_width(), 30.],
                                Button::new(format!("{symbol}    {name}"))
                                    .truncate()
                                    .selected(d.selected == i),
                            )
                            .clicked()
                        {
                            d.selected = i;
                        }
                    }
                });
            ui.add_space(4.);
            ui.horizontal(|ui| {
                let i = d.selected;
                if ui
                    .add_enabled(i + 1 < screen.layers.len(), Button::new("Forward"))
                    .clicked()
                {
                    screen.layers.swap(i, i + 1);
                    d.selected += 1;
                }
                if ui
                    .add_enabled(i > 0 && i < screen.layers.len(), Button::new("Back"))
                    .clicked()
                {
                    screen.layers.swap(i, i - 1);
                    d.selected -= 1;
                }
            });
            ui.separator();
            if ui.button("Restore template").clicked() {
                *screen = Screen::template(d.phase);
                screen.enabled = true;
                d.selected = 0;
            }
        });
    let screen = &mut ed.level.screens.0[d.phase as usize];
    d.selected = d.selected.min(screen.layers.len().saturating_sub(1));
    SidePanel::right("screen_inspector")
        .exact_width(264.)
        .resizable(false)
        .frame(bar(PANEL, 16, 16))
        .show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Appearance");
                ui.add_space(6.);
                ui.add(Slider::new(&mut screen.dim, 0..=255).text("Dim scene"));
                ui.separator();
                let Some(l) = screen.layers.get_mut(d.selected) else {
                    ui.label("Add a layer to start designing.");
                    return;
                };
                ui.strong(format!("{:?}", l.kind));
                if l.kind != Element::Panel {
                    ui.add(
                        TextEdit::multiline(&mut l.text)
                            .desired_rows(2)
                            .char_limit(256),
                    );
                    ui.colored_label(MUTED, "{level}    {score}    {total}    {message}");
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgb(&mut l.ink);
                        ui.label("Text color");
                    });
                    ui.add(Slider::new(&mut l.font, 10. ..=120.).text("Font"));
                }
                if l.kind != Element::Text {
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgb(&mut l.fill);
                        ui.label("Fill color");
                    });
                    ui.add(Slider::new(&mut l.opacity, 0..=255).text("Opacity"));
                }
                if l.kind == Element::Button {
                    ComboBox::from_label("On click")
                        .selected_text(l.click.label(d.phase))
                        .show_ui(ui, |ui| {
                            for action in
                                [Click::Default, Click::Restart, Click::Title, Click::Script]
                            {
                                if (action == Click::Script && d.phase != Phase::Hud)
                                    || (action == Click::Title && d.phase == Phase::Start)
                                    || (action == Click::Restart && d.phase != Phase::Hud)
                                {
                                    continue;
                                }
                                ui.selectable_value(&mut l.click, action, action.label(d.phase));
                            }
                        });
                    if l.click == Click::Script {
                        ui.colored_label(GOLD, "game.button receives this label for one frame.");
                    }
                }
                ui.separator();
                ui.strong("Layout");
                for (label, values, min) in
                    [("Center", &mut l.center, 0.), ("Size", &mut l.size, 3.)]
                {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        for v in values {
                            ui.add(DragValue::new(v).speed(0.25).range(min..=100.).suffix("%"));
                        }
                    });
                }
                ui.add_space(8.);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(screen.layers.len() < 64, Button::new("Duplicate"))
                        .clicked()
                    {
                        let mut copy = screen.layers[d.selected].clone();
                        copy.center[1] = (copy.center[1] + 6.).min(96.);
                        d.selected = screen.layers.len();
                        screen.layers.push(copy);
                    }
                    if ui
                        .button(RichText::new("Delete").color(Color32::LIGHT_RED))
                        .clicked()
                    {
                        screen.layers.remove(d.selected);
                    }
                });
            });
        });
    TopBottomPanel::top("screen_bar")
        .exact_height(44.)
        .frame(bar(BAR, 14, 0))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.strong(format!("{} preview", d.phase.label()));
                if !screen.enabled {
                    ui.colored_label(GOLD, "Off in game");
                }
                right(ui, |ui| {
                    if ui.button("Back to scene").clicked() {
                        d.open = false;
                    }
                });
            });
        });
}

fn bounds(l: &Layer, r: Rect) -> Rect {
    Rect::from_center_size(
        r.min + r.size() * Vec2::from(l.center) / 100.,
        r.size() * Vec2::from(l.size) / 100.,
    )
}

pub(super) fn overlay(ui: &mut Ui, ed: &mut Editor) {
    let design = ed.play.is_none();
    let phase = ed.play.as_ref().map_or(ed.designer.phase, |p| p.phase);
    let r = ui.max_rect();
    let scale = (r.width() / 1280.).min(r.height() / 720.);
    let score = ed.play.as_ref().map_or(0, |p| p.score);
    let total = ed.play.as_ref().map_or_else(
        || {
            ed.level
                .objects
                .iter()
                .filter(|o| o.visible && o.role == Role::Pickup)
                .count()
        },
        |p| p.total,
    );
    let message = ed
        .play
        .as_ref()
        .map_or("Your message", |p| p.hud_message(&ed.level))
        .to_owned();
    let screen = &mut ed.level.screens.0[phase as usize];
    if !design && !screen.enabled {
        return;
    }
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0, Color32::from_black_alpha(screen.dim));
    let mut activate = None;
    for (i, l) in screen.layers.iter_mut().enumerate() {
        let mut area = bounds(l, r);
        let mut hover = false;
        if design || l.kind == Element::Button {
            let response = ui.interact(
                area,
                ui.id().with(("layer", phase as usize, i, design)),
                if design {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                },
            );
            if design {
                if response.clicked() || response.drag_started() {
                    ed.designer.selected = i;
                }
                if response.dragged() {
                    let mut center = Vec2::from(l.center) + 100. * response.drag_delta() / r.size();
                    let half = Vec2::from(l.size) * 0.5;
                    center = center.clamp(half, Vec2::splat(100.) - half);
                    l.center = center.into();
                    area = bounds(l, r);
                }
                response.on_hover_cursor(CursorIcon::Grab);
            } else {
                hover = response.hovered();
                if response.clicked() {
                    activate = Some((l.click, l.text.clone()));
                }
                response.on_hover_cursor(CursorIcon::PointingHand);
            }
        }
        if l.kind != Element::Text {
            let [red, green, blue] = l.fill;
            let fill = Color32::from_rgba_unmultiplied(red, green, blue, l.opacity);
            p.rect_filled(
                area,
                12. * scale,
                if hover {
                    fill.gamma_multiply(0.82)
                } else {
                    fill
                },
            );
        }
        if l.kind != Element::Panel {
            let text = l
                .text
                .replace("{score}", &score.to_string())
                .replace("{total}", &total.to_string())
                .replace("{level}", &ed.level.name)
                .replace("{message}", &message);
            let ink = Color32::from_rgb(l.ink[0], l.ink[1], l.ink[2]);
            p.with_clip_rect(area.intersect(r)).text(
                area.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional((l.font * scale).max(5.)),
                ink,
            );
        }
    }
    if design {
        if let Some(l) = screen.layers.get(ed.designer.selected) {
            let rect = bounds(l, r);
            let grip = ui
                .interact(
                    Rect::from_center_size(rect.right_bottom(), Vec2::splat(18.)),
                    ui.id()
                        .with(("resize", phase as usize, ed.designer.selected)),
                    Sense::drag(),
                )
                .on_hover_cursor(CursorIcon::ResizeNwSe);
            if grip.dragged()
                && let Some(point) = grip.interact_pointer_pos()
            {
                let left = 100. * (rect.min - r.min) / r.size();
                let size = (100. * (point - rect.min) / r.size())
                    .clamp(Vec2::splat(3.), Vec2::splat(100.));
                let l = &mut screen.layers[ed.designer.selected];
                l.size = size.into();
                l.center = (left + size * 0.5)
                    .clamp(Vec2::ZERO, Vec2::splat(100.))
                    .into();
            }
            p.rect_stroke(rect, 3, Stroke::new(1.5, GOLD), StrokeKind::Outside);
            for corner in [
                rect.left_top(),
                rect.left_bottom(),
                rect.right_top(),
                rect.right_bottom(),
            ] {
                p.circle_filled(
                    corner,
                    if corner == rect.right_bottom() {
                        5.
                    } else {
                        3.
                    },
                    GOLD,
                );
            }
        }
    } else {
        let Some(play) = &mut ed.play else {
            return;
        };
        if ed.problem.is_some()
            || ed.session.confirm_reset
            || ed.confirm.is_some()
            || (play.script_error.is_some() && !play.error_dismissed)
        {
            return;
        }
        if phase != Phase::Hud && !screen.layers.iter().any(|l| l.kind == Element::Button) {
            p.text(
                r.center_bottom() - vec2(0., 18.),
                Align2::CENTER_BOTTOM,
                "Enter to continue",
                FontId::proportional(16.),
                WHITE,
            );
        }
        if phase != Phase::Hud && ui.input(|i| i.key_pressed(Key::Enter)) {
            activate = Some((Click::Default, String::new()));
        }
        if let Some((action, label)) = activate {
            match action {
                Click::Default => match phase {
                    Phase::Start => play.begin(&ed.level),
                    Phase::Hud => play.finish(&ed.level),
                    Phase::End => ed.restart(true),
                },
                Click::Restart => ed.restart(true),
                Click::Title => ed.restart(false),
                Click::Script => play.button = Some(label),
            }
        }
    }
}

pub(super) fn sound(ctx: &Context, ed: &mut Editor) {
    let mut import = false;
    Window::new("Sound")
        .open(&mut ed.audio_open)
        .default_width(430.)
        .vscroll(true)
        .show(ctx, |ui| {
            let bank = &mut ed.level.sound;
            let names = bank.names().map(str::to_owned).collect::<Vec<_>>();
            ui.horizontal(|ui| {
                ui.add(
                    Slider::new(&mut bank.volume, 0..=100)
                        .suffix("%")
                        .text("Volume"),
                );
                right(ui, |ui| {
                    if ui.button("Stop all").clicked() {
                        ed.preview.push(Request::Reset)
                    }
                });
            });
            ui.separator();
            Grid::new("sound_events")
                .spacing([18., 10.])
                .show(ui, |ui| {
                    for (i, label) in EVENTS.into_iter().enumerate() {
                        ui.label(label);
                        let name = &mut bank.events[i];
                        ComboBox::from_id_salt(label)
                            .width(160.)
                            .selected_text(if name.is_empty() {
                                "Off"
                            } else {
                                name.as_str()
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(name, String::new(), "Off");
                                for n in &names {
                                    ui.selectable_value(name, n.clone(), n);
                                }
                            });
                        if ui
                            .add_enabled(!name.is_empty(), Button::new("Preview"))
                            .clicked()
                        {
                            ed.preview.push(Request::Reset);
                            bank.cue(i, &mut ed.preview);
                        }
                        ui.end_row();
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong("Clips");
                right(ui, |ui| import = ui.button("Import WAV").clicked());
            });
            ui.colored_label(MUTED, "16-bit PCM · up to 8 MiB each · saved in the level");
            for name in names {
                ui.horizontal(|ui| {
                    if ui.small_button("Play").clicked() {
                        ed.preview.push(Request::Reset);
                        ed.preview.push(Request::Play(name.clone(), false));
                    }
                    ui.add_sized([190., 24.], Label::new(&name).truncate())
                        .on_hover_text(&name);
                    if bank.clips.contains_key(&name) {
                        if ui.small_button("Remove").clicked() {
                            bank.clips.remove(&name);
                            for event in &mut bank.events {
                                if *event == name {
                                    event.clear();
                                }
                            }
                            ed.preview.push(Request::Stop(name));
                        }
                    } else {
                        ui.colored_label(MUTED, "Built-in");
                    }
                });
            }
            ui.monospace("game.play(\"Chime\")    game.stop(\"Chime\")");
        });
    if import {
        ed.action(Action::Sound(None));
    }
    if !ed.audio_open {
        ed.preview.push(Request::Reset);
    }
}
