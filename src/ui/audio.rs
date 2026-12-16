//! The Sound panel: clips, music and which sound plays on each game event.
use super::*;
use crate::sound::{EVENTS, Request};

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
                ui.colored_label(MUTED, "Volume");
                // Leave room for Stop all on the right.
                let room = ui.available_width() - 90.;
                ui.allocate_ui(vec2(room, BOX), |ui| {
                    ui.add(
                        SliderField::new(&mut bank.volume, 0..=100)
                            .suffix("%")
                            .label("Volume"),
                    );
                });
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
                        let chosen = if name.is_empty() {
                            "Off"
                        } else {
                            name.as_str()
                        };
                        dropdown(ui, label, chosen.to_owned(), 160., |ui| {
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
