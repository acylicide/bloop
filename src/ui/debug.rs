use super::*;

fn excerpt(level: &Level, error: &str) -> Option<String> {
    let (source, name) = if let Some(i) = script::error_object(error) {
        (
            &level.objects.get(i)?.script,
            format!("object-{}.lua:", i + 1),
        )
    } else {
        (&level.script, "level.lua:".to_owned())
    };
    let line = error
        .split_once(&name)?
        .1
        .split(':')
        .next()?
        .parse::<usize>()
        .ok()?;
    let start = line.saturating_sub(3);
    Some(
        source
            .lines()
            .enumerate()
            .skip(start)
            .take(5)
            .map(|(i, s)| {
                format!(
                    "{} {:>4}   {}",
                    if i + 1 == line { ">" } else { " " },
                    i + 1,
                    s.chars().take(140).collect::<String>()
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

pub(super) fn detail(ui: &mut Ui, level: &Level, error: &str) {
    let (summary, trace) = error.split_once("stack traceback:").unwrap_or((error, ""));
    ui.colored_label(Color32::LIGHT_RED, summary.trim());
    if let Some(text) = excerpt(level, error) {
        Frame::new()
            .fill(FIELD)
            .inner_margin(10)
            .corner_radius(6)
            .show(ui, |ui| {
                for line in text.lines() {
                    let color = if line.starts_with('>') {
                        Color32::from_rgb(255, 217, 145)
                    } else {
                        MUTED
                    };
                    ui.label(RichText::new(line).monospace().color(color));
                }
            });
    }
    if !trace.is_empty() {
        ui.collapsing("Stack trace", |ui| {
            ui.monospace(trace.trim());
        });
    }
}

pub(super) fn show(ctx: &Context, ed: &mut Editor) {
    if ed.session.confirm_reset {
        let response = Modal::new(Id::new("reset_progress")).show(ctx, |ui| {
            ui.set_width(330.);
            ui.heading("Start a new game?");
            ui.label(
                "Clear this run’s checkpoint and saved progress, then return to the first level.",
            );
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    ed.session.confirm_reset = false;
                }
                if ui.button("Start new game").clicked() {
                    ed.session.confirm_reset = false;
                    if let Err(e) = ed.reset_run() {
                        ed.problem = Some(format!("Could not clear progress\n{e}"));
                    }
                }
            });
        });
        if response.should_close() {
            ed.session.confirm_reset = false;
        }
        return;
    }
    if ed.play.is_some() && ctx.input(|i| i.key_pressed(Key::F3)) {
        ed.debug = !ed.debug;
        if !ed.debug {
            ed.paused = false;
        }
    }
    if ed.play.is_some() && ed.debug {
        let mut restart = false;
        let mut open = true;
        Window::new("Debug · F3")
            .open(&mut open)
            .default_width(430.)
            .show(ctx, |ui| {
                let game = ed.play.as_mut().unwrap();
                ui.horizontal(|ui| {
                    if ui
                        .button(if ed.paused { "Resume" } else { "Pause" })
                        .clicked()
                    {
                        ed.paused = !ed.paused;
                    }
                    if ui
                        .add_enabled(
                            ed.paused && game.phase == crate::screens::Phase::Hud,
                            Button::new("Step"),
                        )
                        .clicked()
                    {
                        ed.step = true;
                    }
                    restart = ui.button("Restart").clicked();
                    if ui.button("Clear log").clicked() {
                        game.log.clear();
                    }
                });
                let hidden = game.hidden.iter().filter(|h| **h).count();
                ui.monospace(format!(
                    "{}   frame {}   {:.0} FPS",
                    game.phase.label(),
                    game.frame,
                    ed.fps
                ));
                ui.monospace(format!(
                    "player X {:.2}   Z {:.2}   lift {:.2}",
                    game.pos.x, game.pos.y, game.lift
                ));
                ui.monospace(format!(
                    "{} objects   {hidden} hidden   {}/{} collected",
                    game.hidden.len(),
                    game.score,
                    game.total
                ));
                if let Some(error) = &game.script_error {
                    ui.colored_label(Color32::LIGHT_RED, "Scripts stopped");
                    if ui.button("Show report").clicked() {
                        game.error_dismissed = false;
                    }
                    ui.add(Label::new(error.lines().next().unwrap_or_default()).truncate());
                }
                ui.separator();
                ui.label("F6  Checkpoint     R  Retry     Shift+R  New game");
                ui.strong("Lua console");
                ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .max_height(220.)
                    .show(ui, |ui| {
                        if game.log.is_empty() {
                            ui.colored_label(MUTED, "Use print(...) in Lua to log values here.");
                        }
                        for line in &game.log {
                            ui.monospace(line);
                        }
                    });
            });
        if restart {
            ed.restart(false);
        }
        ed.debug = open;
        if !open {
            ed.paused = false;
        }
    }
    if ed.confirm.is_some() || ed.busy {
        return;
    }
    if let Some(problem) = &ed.problem {
        let (heading, info) = problem
            .split_once('\n')
            .unwrap_or(("Something went wrong", problem));
        let (mut close, mut fix) = (false, false);
        let repair = ed.fix.map(|fix| match fix {
            crate::editor::Fix::AddTraveler => "Add Traveler".to_owned(),
            crate::editor::Fix::Show(i) => format!(
                "Show {}",
                ed.level
                    .objects
                    .get(i)
                    .map_or("player", |o| o.name.as_str())
            ),
        });
        let response = Modal::new(Id::new("operation_error"))
            .frame(bar(PANEL, 22, 18).corner_radius(18))
            .show(ctx, |ui| {
                ui.set_width(390.);
                if repair.is_some() {
                    // Problems with a fix come from the Traveler, in plain words.
                    ui.horizontal(|ui| {
                        cute::mascot(ui);
                        ui.add_space(6.);
                        ui.vertical(|ui| {
                            ui.add_space(10.);
                            ui.heading(heading);
                            ui.add(Label::new(info).wrap());
                        });
                    });
                } else {
                    ui.heading(heading);
                    ScrollArea::vertical().max_height(160.).show(ui, |ui| {
                        ui.label(info);
                    });
                }
                ui.horizontal(|ui| {
                    if let Some(label) = &repair {
                        fix = ui
                            .add(
                                Button::new(RichText::new(label).color(FIELD).strong()).fill(WHITE),
                            )
                            .clicked();
                        close = ui.button("Not now").clicked();
                    } else {
                        close = ui.button("Dismiss").clicked();
                        if ui.button("Copy details").clicked() {
                            ctx.copy_text(problem.clone());
                        }
                    }
                });
            });
        if fix {
            ed.apply_fix();
        } else if close || response.should_close() {
            ed.problem = None;
            ed.fix = None;
        }
        return;
    }
    let Some(game) = &ed.play else {
        return;
    };
    let Some(error) = game.script_error.as_ref().filter(|_| !game.error_dismissed) else {
        return;
    };
    let (mut edit, mut retry, mut resume) = (false, false, false);
    Modal::new(Id::new("script_error")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 72.).clamp(280., 620.));
        ui.add_space(6.);
        ui.heading("Lua stopped");
        ui.colored_label(
            MUTED,
            format!(
                "{}  ·  Frame {}  ·  Simulation paused",
                ed.level.name, game.frame
            ),
        );
        ScrollArea::vertical()
            .max_height(ctx.content_rect().height() * 0.48)
            .show(ui, |ui| {
                detail(ui, &ed.level, error);
                if !game.log.is_empty() {
                    ui.strong("Recent output");
                }
                for line in game.log.iter().rev().take(4).rev() {
                    ui.monospace(line);
                }
            });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if !ed.standalone && ed.session.original.is_none() {
                edit = ui.button("Edit script").clicked();
            }
            retry = ui.button("Restart").clicked();
            resume = ui.button("Continue without scripts").clicked();
            if ui.button("Copy report").clicked() {
                ctx.copy_text(format!(
                    "{} · Frame {}\n{}\n{}\n{}",
                    ed.level.name,
                    game.frame,
                    error,
                    excerpt(&ed.level, error).unwrap_or_default(),
                    game.log.iter().cloned().collect::<Vec<_>>().join("\n")
                ));
            }
        });
    });
    if edit {
        ed.toggle_play();
    } else if retry {
        ed.restart(false);
    } else if resume {
        ed.play.as_mut().unwrap().error_dismissed = true;
        ed.paused = false;
    }
}
