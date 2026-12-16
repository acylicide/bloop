//! The Lua script window.
use super::*;

pub(super) fn script_window(ctx: &Context, ed: &mut Editor, font_size: f32) {
    let selected = ed.selected.only();
    if selected.is_none() {
        ed.object_script = false;
    }
    Window::new("Scripts · Lua")
        .open(&mut ed.scripting)
        .default_size([580., 410.])
        .min_width(380.)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(MUTED, "Script for");
                if icon_tab(ui, "Level", GLOBE, !ed.object_script) {
                    ed.object_script = false;
                }
                if let Some(i) = selected {
                    let label = format!("#{} {}", i + 1, ed.level.objects[i].name);
                    if icon_tab(ui, &label, OBJECT_BOX, ed.object_script) {
                        ed.object_script = true;
                    }
                }
            });
            let target = selected.filter(|_| ed.object_script);
            ui.horizontal(|ui| {
                if ui.button("Check all").on_hover_text("Load scripts and test one frame").clicked() {
                    let report=script::check(&ed.level);
                    if report.starts_with("Error") {
                        ed.object_script=false;
                        if let Some(i)=script::error_object(&report).filter(|&i| i<ed.level.objects.len()) {
                            ed.selected.set(Some(i));
                            ed.object_script=true;
                        }
                    }
                    ed.diagnostic = Some(report);
                }
                let source = match target {
                    Some(i) => &mut ed.level.objects[i].script,
                    None => &mut ed.level.script,
                };
                let empty = source.trim().is_empty();
                if ui.add_enabled(empty, Button::new("Insert example"))
                    .on_disabled_hover_text("Clear the script to insert an example")
                    .clicked()
                {
                    *source = if target.is_some() {
                        script::OBJECT_EXAMPLE.into()
                    } else {
                        script::EXAMPLE.into()
                    };
                    ed.diagnostic = None;
                }

                right(ui, |ui| {
                    let bytes = source.len();
                    ui.colored_label(if bytes > script::MAX_BYTES { Color32::LIGHT_RED } else { MUTED },
                        format!("{:.1} / 64 KiB", bytes as f32 / 1024.));
                });
            });
            ui.collapsing("Scripting reference", |ui| {
                ui.label("Object scripts run after the level in scene order. Use update(dt, game, this) with this.id, name, x, z, taken, hidden and extensions.");
                ui.monospace("this.x = this.x + dt\nthis.tint = {255, 180, 90}\ngame.move('Gate', x, y, z)\ngame.tint('Gate', 255, 80, 40)\nlocal orb = game.create('Spark', 'Orb', 2, 0, 3)\ngame.play('Chime')   game.stop('Meadow')\ngame.finish = true   print(game.score)");
                ui.label("Create objects once per unique name. The Debug tab opens the console during play.");
                ui.label("bloop calls update(dt, game) before movement each frame. dt is seconds. Locals outside the function persist during play.");
                ui.monospace("game.dx, dz, sprint, space, interact (E), button\ngame.surface, score, total, objects");
                ui.label("Set game.speed (0–8), x, z, lift or message. Look up objects by name. Give scripted objects unique names.");
                ui.monospace("local gate = game.objects['Gate']\ngame.hidden[gate.id] = game.score > 0");
                ui.label("Use these on events. Playtests keep progress only until Stop. Link levels saved in the same folder.");
                ui.monospace("game.progress.key = true\ngame.checkpoint()    game.respawn()\ngame.transition('cave.mini.json')");
            });
            if let Some(msg) = &ed.diagnostic {
                if msg.starts_with("Error") {
                    ScrollArea::vertical().id_salt("error").max_height(150.).show(ui,|ui|debug::detail(ui,&ed.level,msg));
                } else {ui.label(msg);}
            }
            ui.add_space(4.);
            ScrollArea::both().auto_shrink([false,false]).show(ui, |ui| {
                let source = match target {
                    Some(i) => &mut ed.level.objects[i].script,
                    None => &mut ed.level.script,
                };
                let edit = TextEdit::multiline(source).id_salt(("lua", target))
                    .code_editor().font(FontId::monospace(font_size)).desired_rows(16).desired_width(f32::INFINITY)
                    .hint_text("function update(dt, game)\n    -- Your mechanics here\nend")
                    .char_limit(script::MAX_BYTES);
                ui.horizontal_top(|ui| {
                    ui.add_space(48.);
                    let output = edit.show(ui);
                    if output.response.changed() {
                        ed.diagnostic = None;
                    }
                    let mut line = 1;
                    let mut start = true;
                    for row in &output.galley.rows {
                        let top = output.galley_pos.y + row.pos.y;
                        if top > ui.clip_rect().bottom() {break;}
                        if start && top + row.size.y >= ui.clip_rect().top() {
                            ui.painter().text(pos2(output.galley_pos.x - 12., top),
                                Align2::RIGHT_TOP,line.to_string(),FontId::monospace(font_size),MUTED);
                        }
                        start = row.ends_with_newline;
                        if start {line += 1;}
                    }
                });
            });
        });
}
