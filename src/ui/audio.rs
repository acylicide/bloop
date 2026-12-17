//! The Sound panel: how loud the level is, which sound plays at each moment of the game, and the
//! library of built-in and imported sounds.
use super::*;
use crate::sound::{BUILTINS, EVENTS, Request, Sound};
use base64::{Engine, engine::general_purpose::STANDARD};

/// Width of the panel at 14 pt text. It grows with larger editor text.
const WIDTH: f32 = 500.;
/// Narrowest the panel can be dragged, so every row keeps its names.
const MIN_WIDTH: f32 = 440.;
/// Space between the window's edge and its contents.
const MARGIN: i8 = 12;
/// Most sounds of their own a level can hold, as `Sound::validate` allows.
const MAX_CLIPS: usize = 32;
/// What can be imported and how, as `files::run` and `sound::wav` accept it.
const FORMATS: &str = "Import a 16-bit WAV file up to 8 MiB, or drag one onto the editor \
                       window. It is saved inside the level.";

/// The moments of the game, in the order of `EVENTS`: an icon, a short line on when the sound
/// plays, and the whole story for the tooltip.
const MOMENTS: [(char, &str, &str); 4] = [
    (
        PLAY,
        "When the game begins",
        "Plays once when play begins, right after the start screen if the level has one.",
    ),
    (
        GEM,
        "When a pickup is taken",
        "Plays each time the player collects a pickup, such as a gem or a star.",
    ),
    (
        TROPHY,
        "When the level is won",
        "Plays once when the player has collected every pickup, or when a script finishes the level.",
    ),
    (
        REPEAT,
        "Background music, on repeat",
        "Background music. It starts with the game and repeats until play stops.",
    ),
];

/// The built-in sounds, in the order of `BUILTINS`: an icon, the length in seconds (the notes in
/// `Sound::samples` times their duration) and what they sound like.
const BUILT_IN: [(char, f32, &str); 4] = [
    (BELL, 0.36, "Three bright notes going up. Nice for Start."),
    (SPARKLES, 0.24, "A short, high twinkle. Nice for Pickup."),
    (STAR, 0.84, "A cheerful little tune. Nice for Finish."),
    (MUSIC, 8., "A calm, gentle tune. Nice for the music loop."),
];

pub(super) fn sound(ctx: &Context, ed: &mut Editor) {
    let mut open = ed.audio_open;
    let mut import = false;
    // Keep the window below the top bar, so it never hides File, Play or Save,
    let mut room = ctx.content_rect();
    if let Some(top) = containers::panel::PanelState::load(ctx, Id::new("main")) {
        room.min.y = room.min.y.max(top.rect.bottom());
    }
    // And above the status bar, where Imported and Removed messages show.
    if let Some(status) = containers::panel::PanelState::load(ctx, Id::new("status")) {
        room.max.y = room.max.y.min(status.rect.top());
    }
    // As tall as the sections, or as the room allows; then it scrolls. Both heights are measured
    // the frame before: the sections, and the title bar and margins around them.
    let sizes = Id::new("sound_height");
    let last = ctx
        .data(|d| d.get_temp::<(f32, f32)>(sizes))
        .unwrap_or_else(|| (roomy(ctx, 800.), 80.));
    let height = last.0.min(room.height() - last.1).max(200.);
    let shown = Window::new("Sound")
        .open(&mut open)
        .default_width(roomy(ctx, WIDTH))
        .min_width(roomy(ctx, MIN_WIDTH))
        .resizable([true, false])
        .min_height(height)
        .max_height(height)
        .constrain_to(room)
        .frame(Frame::window(&ctx.style()).inner_margin(MARGIN))
        .vscroll(true)
        .show(ctx, |ui| {
            let sections = ui.vertical(|ui| import = panel(ui, ed));
            sections.response.rect.height().round()
        });
    if let Some(window) = shown
        && let Some(content) = window.inner
    {
        let measured = (content, window.response.rect.height() - height);
        if measured != last {
            // Grow or shrink to the new size now, not at the next click.
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(sizes, measured));
    }
    ed.audio_open = open;
    if import {
        ed.action(Action::Sound(None));
    }
    if !ed.audio_open {
        ed.preview.push(Request::Reset);
    }
}

/// Draws the panel's three sections and says whether Import was clicked.
fn panel(ui: &mut Ui, ed: &mut Editor) -> bool {
    let mut player = Player::load(ui.ctx(), &mut ed.preview);
    if ed
        .problem
        .as_deref()
        .is_some_and(|p| p.starts_with("Audio playback failed"))
    {
        // Nothing can be heard, so no button should offer to stop it.
        player.state.from = None;
    }
    let bank = &mut ed.level.sound;
    volume(ui, bank, &mut player);
    ui.add_space(8.);
    moments(ui, bank, &mut player);
    ui.add_space(8.);
    let import = library(ui, bank, &mut player, &mut ed.status);
    player.store(ui.ctx());
    import
}

/// Which button started the sound that is playing, so that button can offer Stop.
#[derive(Clone, Debug, PartialEq)]
enum Source {
    Event(usize),
    Clip(String),
}

/// The sound being previewed, kept in egui's memory between frames.
#[derive(Clone, Default)]
struct Preview {
    from: Option<Source>,
    /// When it ends, in seconds of `InputState::time`. Infinite for the music loop.
    until: f64,
    /// The last pass that drew the panel, to forget the preview once the panel was closed.
    pass: u64,
}

/// Starts and stops previews through the editor's preview queue.
struct Player<'a> {
    state: Preview,
    queue: &'a mut Vec<Request>,
    now: f64,
}

impl<'a> Player<'a> {
    fn id() -> Id {
        Id::new("sound_preview")
    }

    fn load(ctx: &Context, queue: &'a mut Vec<Request>) -> Self {
        let now = ctx.input(|i| i.time);
        let pass = ctx.cumulative_pass_nr();
        let mut state: Preview = ctx.data(|d| d.get_temp(Self::id())).unwrap_or_default();
        // Closing the panel or playing the level stops every preview.
        if state.pass + 1 < pass || now >= state.until {
            state.from = None;
        }
        state.pass = pass;
        Self { state, queue, now }
    }

    fn store(self, ctx: &Context) {
        if self.state.from.is_some() && self.state.until.is_finite() {
            // Turn the stop button back into play as the sound ends.
            ctx.request_repaint_after_secs((self.state.until - self.now) as f32);
        }
        ctx.data_mut(|d| d.insert_temp(Self::id(), self.state));
    }

    fn playing(&self, from: &Source) -> bool {
        self.state.from.as_ref() == Some(from)
    }

    /// Plays a game moment's sound, or a sound from the library, alone.
    fn listen(&mut self, ctx: &Context, bank: &Sound, from: Source) {
        self.queue.push(Request::Reset);
        let (name, looping) = match &from {
            Source::Event(i) => {
                bank.cue(*i, self.queue);
                (bank.events[*i].as_str(), *i == 3)
            }
            Source::Clip(name) => {
                self.queue.push(Request::Play(name.clone(), false));
                (name.as_str(), false)
            }
        };
        let seconds = if looping {
            f64::INFINITY
        } else {
            length(ctx, bank, name).unwrap_or(1.) as f64
        };
        self.state.until = self.now + seconds;
        self.state.from = Some(from);
    }

    fn stop(&mut self) {
        self.queue.push(Request::Reset);
        self.state.from = None;
    }

    /// Plays `from`, or stops it if it is the one playing.
    fn toggle(&mut self, ctx: &Context, bank: &Sound, from: Source) {
        if self.playing(&from) {
            self.stop();
        } else {
            self.listen(ctx, bank, from);
        }
    }
}

/// How long a sound lasts in seconds, if it can be read.
fn length(ctx: &Context, bank: &Sound, name: &str) -> Option<f32> {
    if let Some(i) = BUILTINS.iter().position(|b| *b == name) {
        return Some(BUILT_IN[i].1);
    }
    let data = bank.clips.get(name)?;
    // Reading a clip decodes it, so remember the answer for as long as the clip stays the same.
    let id = Id::new(("sound_length", name, data.len(), data.as_ptr() as usize));
    if let Some(seconds) = ctx.data(|d| d.get_temp::<Option<f32>>(id)) {
        return seconds;
    }
    let seconds = STANDARD.decode(data.as_bytes()).ok().and_then(|bytes| {
        let reader = hound::WavReader::new(bytes.as_slice()).ok()?;
        let rate = reader.spec().sample_rate;
        (rate > 0).then(|| reader.duration() as f32 / rate as f32)
    });
    ctx.data_mut(|d| d.insert_temp(id, seconds));
    seconds
}

/// A short length such as "0.4 s", "12 s" or "1:05".
fn duration(seconds: f32) -> String {
    if seconds < 9.95 {
        format!("{seconds:.1} s")
    } else if seconds < 59.5 {
        format!("{seconds:.0} s")
    } else {
        let whole = seconds.round() as u32;
        format!("{}:{:02}", whole / 60, whole % 60)
    }
}

/// The icon that stands for a sound: its own for a built-in one, a file for an imported one and
/// a crossed circle for no sound.
fn sound_icon(name: &str) -> char {
    if name.is_empty() {
        BAN
    } else {
        BUILTINS
            .iter()
            .position(|b| *b == name)
            .map_or(FILE_AUDIO, |i| BUILT_IN[i].0)
    }
}

fn volume(ui: &mut Ui, bank: &mut Sound, player: &mut Player) {
    // Mute remembers the volume, so turning the sound back on restores it.
    let unmute = Id::new("sound_unmute");
    let level = bank.volume;
    let icon = match level {
        0 => MUTE,
        1..=40 => VOLUME_LOW,
        _ => SPEAKER,
    };
    let (switch, tip) = if level == 0 {
        (SPEAKER, "Turn the sound back on")
    } else {
        (MUTE, "Mute")
    };
    let mut card = Section::new(icon, "Volume").help(
        "How loud the level's sounds and music are while it is played. It is saved with the level.",
    );
    if player.state.from.is_some() {
        // Only while a sound plays, left of Mute so Mute stays in place.
        card = card.action(CIRCLE_STOP, "Stop all sounds");
    }
    let card = card.action(switch, tip).show(ui, |ui| {
        ui.add(
            SliderField::new(&mut bank.volume, 0..=100)
                .suffix("%")
                .label("Volume"),
        );
        if bank.volume == 0 {
            caption(ui, "Muted. The level plays no sound until you turn it up.");
        }
    });
    if card.clicked(CIRCLE_STOP) {
        player.stop();
    }
    if card.clicked(switch) {
        if bank.volume == 0 {
            bank.volume = ui
                .data(|d| d.get_temp::<u8>(unmute))
                .filter(|&v| v > 0)
                .unwrap_or(Sound::default().volume);
        } else {
            ui.data_mut(|d| d.insert_temp(unmute, bank.volume));
            bank.volume = 0;
        }
    }
}

fn moments(ui: &mut Ui, bank: &mut Sound, player: &mut Player) {
    let clips: Vec<String> = bank.clips.keys().cloned().collect();
    Section::new(BELL, "Game sounds")
        .help(
            "Choose a sound for each moment of the game, or No sound to keep it quiet. \
             Choosing a sound plays it once, so you can hear it.",
        )
        .show(ui, |ui| {
            // Close together, like the library's rows, so the panel fits a laptop screen.
            ui.spacing_mut().item_spacing.y = 4.;
            for i in 0..EVENTS.len() {
                moment(ui, i, bank, &clips, player);
            }
        });
}

/// One moment of the game: its icon, name and when it plays, the chosen sound and a play button.
fn moment(ui: &mut Ui, i: usize, bank: &mut Sound, clips: &[String], player: &mut Player) {
    let (icon, when, about) = MOMENTS[i];
    let from = Source::Event(i);
    let playing = player.playing(&from);
    let before = bank.events[i].clone();
    let mut play = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.;
        ui.set_min_height(ROW);
        let (tile, _) = ui.allocate_exact_size(Vec2::splat(32.), Sense::hover());
        ui.painter().rect_filled(tile, 9, CONTROL);
        lucide(ui.painter(), tile.center(), icon, 16., WHITE);
        let rest = ui.available_width();
        let pick = (rest * 0.44).clamp(140., 230.);
        let words = (rest - pick - BOX - 20.).max(60.);
        let small = TextStyle::Body.resolve(ui.style()).size - 1.;
        ui.allocate_ui_with_layout(vec2(words, ROW), Layout::top_down(Align::Min), |ui| {
            ui.set_width(words);
            ui.spacing_mut().item_spacing.y = 1.;
            ui.add(
                Label::new(RichText::new(EVENTS[i]).color(WHITE).strong())
                    .truncate()
                    .selectable(false),
            );
            ui.add(
                Label::new(RichText::new(when).color(GRAY).size(small))
                    .wrap()
                    .selectable(false),
            );
        })
        .response
        .on_hover_text(about);
        let chosen = &mut bank.events[i];
        let shown = if chosen.is_empty() {
            "No sound".to_owned()
        } else {
            chosen.clone()
        };
        ui.allocate_ui(vec2(pick, BOX), |ui| {
            // A long name ends with … instead of widening the box.
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
            // A list as long as the room below allows, so the level's own sounds show without
            // scrolling where they fit.
            let below = ui.ctx().content_rect().bottom() - ui.max_rect().bottom() - 48.;
            ui.spacing_mut().combo_height = below.clamp(200., roomy(ui.ctx(), 440.));
            icon_dropdown(
                ui,
                ("sound_moment", i),
                sound_icon(chosen),
                &shown,
                pick,
                |ui| sound_menu(ui, chosen, clips),
            )
            .response
            .on_hover_text(format!("The sound for {}", EVENTS[i].to_lowercase()));
        });
        let tip = if playing {
            "Stop".to_owned()
        } else if chosen.is_empty() {
            "Choose a sound to listen to it".to_owned()
        } else {
            format!("Listen to {chosen}")
        };
        play = play_button(ui, playing, !chosen.is_empty(), &tip).clicked();
    });
    if bank.events[i] != before {
        // Hear the new choice right away, or fall quiet for No sound.
        if bank.events[i].is_empty() {
            if playing {
                player.stop();
            }
        } else {
            player.listen(ui.ctx(), bank, from);
        }
    } else if play {
        player.toggle(ui.ctx(), bank, from);
    }
}

/// The list of a moment's dropdown: No sound, then the built-in sounds and the level's own.
fn sound_menu(ui: &mut Ui, chosen: &mut String, clips: &[String]) {
    ui.set_min_width(230.);
    // Whether the list was drawn the pass before, or has just opened.
    let seen = ui.id().with("sound_menu_seen");
    let pass = ui.ctx().cumulative_pass_nr();
    let opened = ui
        .data(|d| d.get_temp::<u64>(seen))
        .is_none_or(|p| p + 1 < pass);
    ui.data_mut(|d| d.insert_temp(seen, pass));
    let was = chosen.clone();
    let mut entry = |ui: &mut Ui, value: &str, icon: char, label: &str| {
        let response = choice(ui, chosen, value.to_owned(), icon, label);
        if opened && value == was {
            // A long list opens at the chosen sound.
            response.scroll_to_me(Some(Align::Center));
        }
        response
    };
    entry(ui, "", BAN, "No sound").on_hover_text("Keep this moment quiet");
    menu_heading(ui, "Built in");
    for (name, (icon, _, about)) in BUILTINS.into_iter().zip(BUILT_IN) {
        entry(ui, name, icon, name).on_hover_text(about);
    }
    if !clips.is_empty() {
        menu_heading(ui, "Your sounds");
        for name in clips {
            entry(ui, name, FILE_AUDIO, name);
        }
    }
}

fn menu_heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.);
    let size = TextStyle::Body.resolve(ui.style()).size - 1.;
    ui.add(Label::new(RichText::new(text).color(GRAY).size(size)).selectable(false));
}

/// A round play button that turns into a lit stop button while its sound plays.
fn play_button(ui: &mut Ui, playing: bool, enabled: bool, tip: &str) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(BOX), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip));
        let hot = enabled && (response.hovered() || response.has_focus());
        let p = ui.painter();
        if playing {
            p.rect_filled(rect, 10, WHITE);
        } else if enabled && response.is_pointer_button_down_on() {
            p.rect_filled(rect, 10, ACTIVE);
        } else if hot {
            p.rect_filled(rect, 10, HOVER);
        }
        if response.has_focus() {
            focus_ring(p, rect, 10.);
        }
        if playing {
            // A solid square, the sign for stop that everyone knows.
            p.rect_filled(
                Rect::from_center_size(rect.center(), Vec2::splat(11.)),
                2,
                FIELD,
            );
        } else {
            let ink = if !enabled {
                GRAY.gamma_multiply(0.6)
            } else if hot {
                WHITE
            } else {
                MUTED
            };
            lucide(p, rect.center(), CIRCLE_PLAY, 19., ink);
        }
        response.on_hover_text(tip).on_disabled_hover_text(tip)
    })
    .inner
}

/// What the ⋯ menu of an imported sound asks for.
#[derive(Clone, Copy, PartialEq)]
enum Edit {
    Rename,
    Remove,
}

/// An imported sound being renamed, kept in egui's memory between frames.
#[derive(Clone, Default)]
struct Rename {
    name: String,
    text: String,
    started: bool,
}

fn library(ui: &mut Ui, bank: &mut Sound, player: &mut Player, status: &mut String) -> bool {
    let mut import = false;
    Section::new(LIST_MUSIC, "Sound library")
        .help(
            "Every sound this level can use. Click one to listen. You can add your own 16-bit WAV \
             files, up to 32 of 8 MiB each. Scripts can play sounds by name too, for example \
             game.play(\"Chime\") and game.stop(\"Chime\").",
        )
        .show(ui, |ui| {
            group_heading(ui, "Built in", "");
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                for (name, (icon, seconds, about)) in BUILTINS.into_iter().zip(BUILT_IN) {
                    let from = Source::Clip(name.to_owned());
                    let playing = player.playing(&from);
                    let (glyph, tip) = play_action(playing, name);
                    let (row, action) = list_row(
                        ui,
                        icon,
                        name,
                        playing,
                        &duration(seconds),
                        &[(glyph, &tip)],
                    );
                    if row.on_hover_text(about).clicked() || action.is_some() {
                        player.toggle(ui.ctx(), bank, from);
                    }
                }
            });
            let count = format!("{} of {MAX_CLIPS}", bank.clips.len());
            group_heading(ui, "Your sounds", &count);
            if bank.clips.is_empty() {
                import = first_import(ui);
                return;
            }
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                own_sounds(ui, bank, player, status);
            });
            let full = bank.clips.len() >= MAX_CLIPS;
            import = ui
                .add_enabled_ui(!full, import_button)
                .inner
                .on_hover_text(FORMATS)
                .on_disabled_hover_text("The library is full")
                .clicked();
            caption(
                ui,
                if full {
                    "A level holds up to 32 sounds of its own. Remove one to import another."
                } else {
                    FORMATS
                },
            );
        });
    import
}

/// The library with no sounds of the level's own: the Traveler says how to add one, beside the
/// Import button. Says whether Import was clicked.
fn first_import(ui: &mut Ui) -> bool {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.;
        let me = cute::mascot(ui);
        ui.vertical(|ui| {
            let bubble = Frame::new()
                .fill(CONTROL)
                .corner_radius(12)
                .inner_margin(Margin::symmetric(11, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 3.;
                    let heading = RichText::new("No sounds of your own yet").color(WHITE);
                    ui.add(Label::new(heading.strong()).wrap().selectable(false));
                    let body = "Import a WAV file, or drag one onto the editor window.";
                    ui.add(
                        Label::new(RichText::new(body).color(MUTED))
                            .wrap()
                            .selectable(false),
                    );
                })
                .response
                .rect;
            // A little tail toward the Traveler.
            let y = me
                .center()
                .y
                .clamp(bubble.top() + 12., bubble.bottom() - 12.);
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos2(bubble.left() + 1., y - 7.),
                    pos2(bubble.left() + 1., y + 7.),
                    pos2(bubble.left() - 7., y + 1.),
                ],
                CONTROL,
                Stroke::NONE,
            ));
            import_button(ui).on_hover_text(FORMATS).clicked()
        })
        .inner
    })
    .inner
}

/// The play or stop action of a library row and its tooltip.
fn play_action(playing: bool, name: &str) -> (char, String) {
    if playing {
        (CIRCLE_STOP, "Stop".to_owned())
    } else {
        (CIRCLE_PLAY, format!("Listen to {name}"))
    }
}

/// A small muted heading over a group of rows, with an optional note on the right.
fn group_heading(ui: &mut Ui, text: &str, note: &str) {
    let size = TextStyle::Body.resolve(ui.style()).size - 1.;
    let heading = RichText::new(text).color(MUTED).size(size).strong();
    let row = ui.add(Label::new(heading).selectable(false)).rect;
    if !note.is_empty() {
        let p = ui.painter();
        let galley = p.layout_no_wrap(note.into(), FontId::proportional(size), GRAY);
        let at = pos2(
            ui.max_rect().right() - galley.size().x,
            row.center().y - galley.size().y / 2.,
        );
        p.galley(at, galley, GRAY);
    }
}

/// The rows of the level's imported sounds, each with a ⋯ menu to rename or remove it.
fn own_sounds(ui: &mut Ui, bank: &mut Sound, player: &mut Player, status: &mut String) {
    let ctx = ui.ctx().clone();
    let rename_id = Id::new("sound_rename");
    let mut rename: Option<Rename> = ctx.data(|d| d.get_temp(rename_id)).flatten();
    let names: Vec<String> = bank.clips.keys().cloned().collect();
    for name in names {
        if let Some(edit) = rename.as_mut().filter(|r| r.name == name) {
            match rename_row(ui, bank, edit) {
                Some(true) => {
                    let new = edit.text.trim().to_owned();
                    if new != name {
                        if player.playing(&Source::Clip(name.clone())) {
                            player.stop();
                        }
                        player.queue.push(Request::Stop(name.clone()));
                        rename_clip(bank, &name, &new);
                        *status = format!("Renamed {name} to {new}");
                    }
                    rename = None;
                }
                Some(false) => rename = None,
                None => {}
            }
            continue;
        }
        let from = Source::Clip(name.clone());
        let playing = player.playing(&from);
        let detail = length(&ctx, bank, &name).map(duration).unwrap_or_default();
        let (glyph, tip) = play_action(playing, &name);
        let (row, action) = list_row(
            ui,
            FILE_AUDIO,
            &name,
            playing,
            &detail,
            &[(MORE, "Rename or remove"), (glyph, &tip)],
        );
        let menu = Id::new(("sound_more", &name));
        if action == Some(MORE) {
            Popup::toggle_id(&ctx, menu);
        }
        // The ⋯ spot sits just right of the row's name area.
        let spot = Rect::from_min_size(
            pos2(row.rect.right() + 2., row.rect.center().y - 14.),
            Vec2::splat(28.),
        );
        if row.on_hover_text("Click to listen").clicked() || action == Some(glyph) {
            player.toggle(&ctx, bank, from);
        }
        match clip_menu(ui, menu, spot) {
            Some(Edit::Rename) => {
                rename = Some(Rename {
                    name: name.clone(),
                    text: name.clone(),
                    started: false,
                })
            }
            Some(Edit::Remove) => {
                if playing {
                    player.stop();
                }
                remove_clip(bank, &name);
                player.queue.push(Request::Stop(name.clone()));
                *status = format!("Removed {name}. Ctrl+Z brings it back.");
            }
            None => {}
        }
    }
    ctx.data_mut(|d| d.insert_temp(rename_id, rename));
}

/// The ⋯ menu of an imported sound, anchored to its ⋯ button.
fn clip_menu(ui: &Ui, id: Id, spot: Rect) -> Option<Edit> {
    Popup::new(id, ui.ctx().clone(), spot, ui.layer_id())
        .kind(PopupKind::Menu)
        .layout(Layout::top_down_justified(Align::Min))
        .style(containers::menu::menu_style)
        .align(RectAlign::BOTTOM_END)
        .open_memory(None)
        .show(|ui| {
            ui.set_min_width(200.);
            if menu_item(ui, PENCIL, "Rename", WHITE) {
                Some(Edit::Rename)
            } else if menu_item(ui, TRASH, "Remove from level", Color32::LIGHT_RED) {
                Some(Edit::Remove)
            } else {
                None
            }
        })
        .and_then(|r| r.inner)
}

/// One entry of a ⋯ menu: an icon and a name. Closes the menu when clicked.
fn menu_item(ui: &mut Ui, icon: char, label: &str, color: Color32) -> bool {
    let glyph = ui.id().with(("sound_item", label));
    let button = Button::new((
        Atom::custom(glyph, Vec2::splat(18.)),
        RichText::new(label).color(color),
    ))
    .atom_ui(ui);
    if let Some(rect) = button.rect(glyph) {
        lucide(ui.painter(), rect.center(), icon, 16., color);
    }
    let clicked = button.response.clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Why `text` can't be the new name of the imported sound `old`, if it can't.
fn name_problem(bank: &Sound, old: &str, text: &str) -> Option<&'static str> {
    let new = text.trim();
    if new.is_empty() {
        Some("Give the sound a name.")
    } else if new.len() > 128 {
        Some("That name is too long.")
    } else if new != old && bank.names().any(|n| n == new) {
        Some("Another sound already has this name.")
    } else {
        None
    }
}

/// A box to type an imported sound's new name, with save and cancel. Returns `Some(true)` to
/// save, `Some(false)` to cancel.
fn rename_row(ui: &mut Ui, bank: &Sound, edit: &mut Rename) -> Option<bool> {
    let problem = name_problem(bank, &edit.name, &edit.text);
    let mut result = None;
    ui.horizontal(|ui| {
        ui.set_min_height(ROW);
        ui.spacing_mut().item_spacing.x = 2.;
        // Room for the gap and the save and cancel buttons, with the spaces between them; any
        // more and the window would grow wider every frame.
        let room = ui.available_width() - (4. + 2. * 28. + 3. * 2.);
        let id = Id::new("sound_rename_box");
        let mut output = ui
            .allocate_ui(vec2(room, BOX), |ui| {
                text_box(
                    ui,
                    TextEdit::singleline(&mut edit.text)
                        .id(id)
                        .char_limit(128)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner;
        if !edit.started {
            // Start with the whole name chosen, so typing replaces it.
            edit.started = true;
            output.response.request_focus();
            let end = text::CCursor::new(edit.text.chars().count());
            output
                .state
                .cursor
                .set_char_range(Some(text::CCursorRange::two(text::CCursor::new(0), end)));
            output.state.store(ui.ctx(), id);
        }
        let done = output.response.lost_focus();
        let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        if done && enter && problem.is_some() {
            // Stay in the box, so the name can be fixed or Escape can cancel.
            output.response.request_focus();
        }
        ui.add_space(4.);
        let save = ui
            .add_enabled_ui(problem.is_none(), |ui| {
                icon_action(ui, CHECK, "Save the new name")
            })
            .inner
            .clicked();
        let cancel = icon_action(ui, CLOSE, "Keep the old name").clicked();
        if save || (done && enter && problem.is_none()) {
            result = Some(true);
        } else if cancel || (done && escape) {
            result = Some(false);
        }
    });
    match problem {
        Some(problem) => {
            let size = TextStyle::Body.resolve(ui.style()).size - 1.;
            ui.colored_label(Color32::LIGHT_YELLOW, RichText::new(problem).size(size));
        }
        None => {
            caption(ui, "Scripts that play it by name need the new name too.");
        }
    }
    result
}

fn rename_clip(bank: &mut Sound, old: &str, new: &str) {
    if let Some(data) = bank.clips.remove(old) {
        bank.clips.insert(new.to_owned(), data);
        for event in &mut bank.events {
            if event == old {
                *event = new.to_owned();
            }
        }
    }
}

fn remove_clip(bank: &mut Sound, name: &str) {
    bank.clips.remove(name);
    for event in &mut bank.events {
        if event == name {
            event.clear();
        }
    }
}

/// The library's main action: a white button with an upload icon that fills the width.
fn import_button(ui: &mut Ui) -> Response {
    // Centered, so the icon and the name sit in the middle of the wide button.
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        // Last frame's state of this button, to pick its fill before drawing it.
        let id = ui.next_auto_id();
        let (hot, down) = ui.ctx().read_response(id).map_or((false, false), |r| {
            let enabled = r.enabled();
            (
                enabled && (r.hovered() || r.has_focus()),
                enabled && r.is_pointer_button_down_on(),
            )
        });
        let fill = if down {
            Color32::from_rgb(208, 208, 214)
        } else if hot {
            Color32::from_rgb(228, 228, 233)
        } else {
            WHITE
        };
        let glyph = id.with("icon");
        let button = Button::new((
            Atom::custom(glyph, Vec2::splat(16.)),
            RichText::new("Import a WAV file").color(FIELD).strong(),
        ))
        .fill(fill)
        .min_size(vec2(ui.available_width(), BOX))
        .atom_ui(ui);
        if let Some(rect) = button.rect(glyph) {
            lucide(ui.painter(), rect.center(), UPLOAD, 16., FIELD);
        }
        button.response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    const SCREEN: Vec2 = vec2(1440., 900.);

    /// A quiet 16-bit mono WAV, base64 encoded like an imported sound.
    fn clip(seconds: f32) -> Arc<str> {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut bytes = std::io::Cursor::new(Vec::new());
        let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
        for _ in 0..(seconds * 8000.) as usize {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
        STANDARD.encode(bytes.into_inner()).into()
    }

    fn context(font: f32) -> Context {
        let ctx = Context::default();
        style(&ctx);
        ctx.style_mut(|s| {
            for (text, id) in &mut s.text_styles {
                if matches!(text, TextStyle::Body | TextStyle::Button) {
                    id.size = font;
                }
            }
        });
        ctx
    }

    fn editor() -> Editor {
        let mut ed = Editor::new(Level::empty(), None);
        ed.audio_open = true;
        ed
    }

    /// Opens the panel and lets its layout settle.
    fn open(ctx: &Context, ed: &mut Editor) -> FullOutput {
        for _ in 0..3 {
            frame(ctx, ed, SCREEN, vec![]);
        }
        frame(ctx, ed, SCREEN, vec![])
    }

    fn frame(ctx: &Context, ed: &mut Editor, screen: Vec2, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                events,
                ..Default::default()
            },
            |ctx| {
                // The top bar and the status bar, which the window stays between.
                TopBottomPanel::top("main")
                    .exact_height(56.)
                    .show(ctx, |_| {});
                TopBottomPanel::bottom("status")
                    .exact_height(29.)
                    .show(ctx, |_| {});
                sound(ctx, ed)
            },
        )
    }

    /// Every piece of text drawn: what it says, where, and whether it was shortened with ….
    fn texts(output: &FullOutput) -> Vec<(String, Rect, bool)> {
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => {
                    // Right-aligned text is drawn to the left of its position.
                    let rect = t.galley.rect.translate(t.pos.to_vec2());
                    // Only what can be seen, not rows scrolled out of the panel.
                    // A dropdown draws its icon and the chosen name together; keep only the name.
                    let text = t.galley.text();
                    let name = text.trim_start_matches(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
                    let text = if name.is_empty() { text } else { name };
                    s.clip_rect
                        .intersects(rect)
                        .then(|| (text.to_owned(), rect, t.galley.elided))
                }
                _ => None,
            })
            .collect()
    }

    /// Where `label` is drawn, of those places that `pick` accepts.
    fn find(output: &FullOutput, label: &str, pick: impl Fn(Rect) -> bool) -> Rect {
        texts(output)
            .into_iter()
            .find(|(text, rect, _)| text == label && pick(*rect))
            .map(|(_, rect, _)| rect)
            .unwrap_or_else(|| panic!("{label} is not on screen"))
    }

    fn icon(glyph: char) -> String {
        glyph.to_string()
    }

    /// The same height as `row`, give or take a few pixels.
    fn beside(row: Rect) -> impl Fn(Rect) -> bool {
        move |r| (r.center().y - row.center().y).abs() < 12.
    }

    /// Moves to `pos`, presses and releases over three frames, and draws the result.
    fn click(ctx: &Context, ed: &mut Editor, pos: Pos2) -> FullOutput {
        frame(ctx, ed, SCREEN, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                ctx,
                ed,
                SCREEN,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        frame(
            ctx,
            ed,
            SCREEN,
            vec![Event::PointerMoved(pos2(1430., 890.))],
        );
        frame(ctx, ed, SCREEN, vec![])
    }

    fn press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn choosing_a_sound_for_a_moment_plays_it_and_no_sound_keeps_it_quiet() {
        let ctx = context(14.);
        let mut ed = editor();
        let output = open(&ctx, &mut ed);
        // Every moment says when it plays, and starts quiet.
        for (event, (_, when, _)) in EVENTS.into_iter().zip(MOMENTS) {
            let row = find(&output, event, |_| true);
            find(&output, when, |r| r.top() > row.top());
            find(&output, "No sound", beside(row));
        }
        let start = find(&output, "Start", |_| true);
        let picker = find(&output, "No sound", beside(start));
        let output = click(&ctx, &mut ed, picker.center());
        // The list offers No sound and every built-in sound under the box.
        find(&output, "No sound", |r| r.top() > picker.bottom());
        let chime = find(&output, "Chime", |r| {
            r.top() > picker.bottom() && r.left() > picker.left() - 30.
        });
        click(&ctx, &mut ed, chime.center());
        assert_eq!(
            ed.level.sound.events,
            ["Chime", "", "", ""].map(String::from)
        );
        // Choosing a sound plays it once, alone.
        assert_eq!(
            ed.preview,
            [Request::Reset, Request::Play("Chime".into(), false)]
        );

        ed.preview.clear();
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        let picker = find(&output, "Chime", beside(start));
        let output = click(&ctx, &mut ed, picker.center());
        let none = find(&output, "No sound", |r| r.top() > picker.bottom());
        let output = click(&ctx, &mut ed, none.center());
        assert!(ed.level.sound.events.iter().all(String::is_empty));
        assert!(!ed.preview.iter().any(|r| matches!(r, Request::Play(..))));
        find(&output, "No sound", beside(start));
        assert!(ed.level.sound.validate().is_ok());
    }

    #[test]
    fn the_play_button_previews_a_moment_and_stops_it() {
        let ctx = context(14.);
        let mut ed = editor();
        ed.level.sound.events[3] = "Meadow".into();
        let output = open(&ctx, &mut ed);
        let row = find(&output, "Music loop", |_| true);
        // Nothing plays yet, so the volume has no stop button.
        let stop_all = |output: &FullOutput| {
            texts(output)
                .into_iter()
                .find(|(t, r, _)| *t == icon(CIRCLE_STOP) && r.top() < row.top())
                .map(|(_, r, _)| r)
        };
        assert_eq!(stop_all(&output), None);
        let play = find(&output, &icon(CIRCLE_PLAY), beside(row));
        let output = click(&ctx, &mut ed, play.center());
        assert_eq!(
            ed.preview,
            [Request::Reset, Request::Play("Meadow".into(), true)]
        );
        // While the music plays, its button turns into a stop button, and Stop all shows.
        let playing = |output: &FullOutput| {
            !texts(output)
                .iter()
                .any(|(t, r, _)| *t == icon(CIRCLE_PLAY) && beside(row)(*r))
        };
        assert!(playing(&output));
        assert!(stop_all(&output).is_some());
        ed.preview.clear();
        let output = click(&ctx, &mut ed, play.center());
        assert_eq!(ed.preview, [Request::Reset]);
        assert!(!playing(&output) && stop_all(&output).is_none());

        // Stop all silences the music too.
        let output = click(&ctx, &mut ed, play.center());
        assert!(playing(&output));
        ed.preview.clear();
        let output = click(&ctx, &mut ed, stop_all(&output).unwrap().center());
        assert_eq!(ed.preview, [Request::Reset]);
        assert!(!playing(&output) && stop_all(&output).is_none());

        // A built-in sound in the library plays when its row is clicked.
        ed.preview.clear();
        let spark = find(&output, "Spark", |r| r.top() > row.bottom());
        click(&ctx, &mut ed, spark.center());
        assert_eq!(
            ed.preview,
            [Request::Reset, Request::Play("Spark".into(), false)]
        );
        // Closing the panel stops every sound.
        ed.preview.clear();
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        let close = find(&output, "Sound", |r| r.top() < row.top());
        let x = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::LineSegment { points, .. } => Some(points[0]),
                _ => None,
            })
            .filter(|p| (p.y - close.center().y).abs() < 12. && p.x > close.right())
            .fold(Pos2::ZERO, |a, p| if p.x > a.x { p } else { a });
        click(&ctx, &mut ed, x + vec2(4., 4.));
        assert!(!ed.audio_open);
        assert!(ed.preview.contains(&Request::Reset));
    }

    #[test]
    fn volume_follows_the_slider_and_mute_remembers_it() {
        let ctx = context(14.);
        let mut ed = editor();
        let output = open(&ctx, &mut ed);
        let title = find(&output, "Volume", |_| true);
        let value = find(&output, "65%", |_| true);
        // A click a quarter of the way along the track turns the level down.
        let track = title.left() - 36.;
        let at = pos2(track + (value.left() - track) * 0.25, value.center().y);
        click(&ctx, &mut ed, at);
        let low = ed.level.sound.volume;
        assert!((10..40).contains(&low), "{low}");
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        find(&output, &format!("{low}%"), |_| true);

        // Mute turns it off, with a note, and the speaker button brings it back.
        let mute = find(&output, &icon(MUTE), beside(title));
        let output = click(&ctx, &mut ed, mute.center());
        assert_eq!(ed.level.sound.volume, 0);
        find(&output, "0%", |_| true);
        assert!(texts(&output).iter().any(|(t, ..)| t.starts_with("Muted.")));
        let unmute = find(&output, &icon(SPEAKER), beside(title));
        click(&ctx, &mut ed, unmute.center());
        assert_eq!(ed.level.sound.volume, low);
    }

    #[test]
    fn imported_sounds_can_be_renamed_and_removed() {
        let ctx = context(14.);
        let mut ed = editor();
        let output = open(&ctx, &mut ed);
        // With none imported, the Traveler explains how to add one.
        find(&output, "No sounds of your own yet", |_| true);
        find(&output, "Import a WAV file", |_| true);
        find(&output, "0 of 32", |_| true);

        let sound = &mut ed.level.sound;
        sound.clips.insert("Door".into(), clip(1.2));
        sound.clips.insert("Pop".into(), clip(0.1));
        sound.events[1] = "Door".into();
        frame(&ctx, &mut ed, SCREEN, vec![]);
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        find(&output, "2 of 32", |_| true);
        // They are in each moment's list too, below the built-in ones, without scrolling.
        let finish = find(&output, "Finish", |_| true);
        let picker = find(&output, "No sound", beside(finish));
        let output = click(&ctx, &mut ed, picker.center());
        let pop = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == "Pop" => {
                    let rect = t.galley.rect.translate(t.pos.to_vec2());
                    (rect.left() > picker.left() - 30. && s.clip_rect.contains_rect(rect))
                        .then_some(rect)
                }
                _ => None,
            })
            .expect("Pop is hidden in the list");
        let output = click(&ctx, &mut ed, pop.center());
        assert_eq!(ed.level.sound.events[2], "Pop");
        let door = find(&output, "Door", |r| r.left() < 200.);
        find(&output, "1.2 s", beside(door));
        let more = find(&output, &icon(MORE), beside(door));
        let output = click(&ctx, &mut ed, more.center());
        let rename = find(&output, "Rename", |_| true);
        let width = || ctx.memory(|m| m.area_rect(Id::new("Sound")).unwrap().width());
        let before = width();
        click(&ctx, &mut ed, rename.center());
        // The name box starts with the whole name chosen, so typing replaces it.
        frame(
            &ctx,
            &mut ed,
            SCREEN,
            vec![Event::Text("Creaky door".into())],
        );
        // The box fits its row, so the window keeps its width.
        assert_eq!(width(), before);
        frame(&ctx, &mut ed, SCREEN, vec![press(Key::Enter)]);
        assert!(ed.level.sound.clips.contains_key("Creaky door"));
        assert!(!ed.level.sound.clips.contains_key("Door"));
        assert_eq!(ed.level.sound.events[1], "Creaky door");
        assert!(ed.level.sound.validate().is_ok());
        assert_eq!(ed.status, "Renamed Door to Creaky door");

        // A name another sound has is refused.
        frame(&ctx, &mut ed, SCREEN, vec![]);
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        let door = find(&output, "Creaky door", |r| r.left() < 200.);
        let more = find(&output, &icon(MORE), beside(door));
        let output = click(&ctx, &mut ed, more.center());
        let rename = find(&output, "Rename", |_| true);
        click(&ctx, &mut ed, rename.center());
        frame(&ctx, &mut ed, SCREEN, vec![Event::Text("Chime".into())]);
        let output = frame(&ctx, &mut ed, SCREEN, vec![press(Key::Enter)]);
        find(&output, "Another sound already has this name.", |_| true);
        assert!(ed.level.sound.clips.contains_key("Creaky door"));
        frame(&ctx, &mut ed, SCREEN, vec![press(Key::Escape)]);
        let output = frame(&ctx, &mut ed, SCREEN, vec![]);
        assert!(ed.level.sound.clips.contains_key("Creaky door"));

        // Removing it also clears the moment that used it.
        let door = find(&output, "Creaky door", |r| r.left() < 200.);
        let more = find(&output, &icon(MORE), beside(door));
        let output = click(&ctx, &mut ed, more.center());
        let remove = find(&output, "Remove from level", |_| true);
        let output = click(&ctx, &mut ed, remove.center());
        assert_eq!(ed.level.sound.clips.keys().collect::<Vec<_>>(), ["Pop"]);
        assert_eq!(ed.level.sound.events, ["", "", "Pop", ""].map(String::from));
        assert!(ed.preview.contains(&Request::Stop("Creaky door".into())));
        find(&output, "1 of 32", |_| true);
        assert!(ed.level.sound.validate().is_ok());
    }

    #[test]
    fn the_panel_fits_and_keeps_its_names_at_every_text_size() {
        for font in [12., 14., 16.] {
            let ctx = context(font);
            let mut ed = editor();
            let sound = &mut ed.level.sound;
            let long = "Forest birds at dawn with a very long name".to_owned();
            sound.clips.insert(long.clone(), clip(0.5));
            sound.events = [
                "Chime".into(),
                "Spark".into(),
                "Fanfare".into(),
                long.clone(),
            ];

            // At the narrowest the panel can be dragged, only the long name is shortened.
            let width = roomy(&ctx, MIN_WIDTH);
            let screen = vec2(width, 2000.);
            for _ in 0..2 {
                let _ = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                            panel(ui, &mut ed);
                        });
                    },
                );
            }
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                        panel(ui, &mut ed);
                    });
                },
            );
            let drawn = texts(&output);
            for (text, rect, elided) in &drawn {
                assert!(
                    rect.right() <= width + 0.5,
                    "{text} sticks out at {font} pt"
                );
                if *elided {
                    let kept = text.trim_end_matches('…');
                    assert!(
                        kept.len() > 4 && long.starts_with(kept),
                        "{text} is cut at {font} pt"
                    );
                }
            }
            for name in EVENTS
                .into_iter()
                .chain(MOMENTS.map(|m| m.1))
                .chain(BUILTINS)
                .chain([
                    "Volume",
                    "Game sounds",
                    "Sound library",
                    "Import a WAV file",
                ])
            {
                assert!(
                    drawn.iter().any(|(t, _, elided)| t == name && !elided),
                    "{name} is missing at {font} pt"
                );
            }
            // Each moment's chosen sound and play button sit in its row, right of its words.
            for (i, event) in EVENTS.into_iter().enumerate() {
                let name = find(&output, event, |_| true);
                let when = find(&output, MOMENTS[i].1, |r| r.top() > name.top());
                let row = name.union(when);
                let inside = |r: Rect| {
                    r.left() > row.right() && (row.top()..row.bottom()).contains(&r.center().y)
                };
                let chosen = &ed.level.sound.events[i];
                let shown = drawn.iter().any(|(t, r, _)| {
                    chosen.starts_with(t.trim_end_matches('…')) && t.len() > 4 && inside(*r)
                });
                assert!(shown, "{event} doesn't show {chosen} at {font} pt");
                find(&output, &icon(CIRCLE_PLAY), inside);
            }

            // The window stays on screen and below the top bar, at both sizes, with and without
            // sounds of the level's own.
            for screen in [vec2(1000., 660.), SCREEN] {
                for ed in [&mut ed, &mut editor()] {
                    let ctx = context(font);
                    for _ in 0..3 {
                        frame(&ctx, ed, screen, vec![]);
                    }
                    let output = frame(&ctx, ed, screen, vec![]);
                    let window = ctx.memory(|m| m.area_rect(Id::new("Sound"))).unwrap();
                    // No row is wider than its room, or the window would grow every frame.
                    for _ in 0..3 {
                        frame(&ctx, ed, screen, vec![]);
                    }
                    assert_eq!(
                        ctx.memory(|m| m.area_rect(Id::new("Sound"))),
                        Some(window),
                        "{font} pt {screen:?}"
                    );
                    assert!(
                        Rect::from_min_size(Pos2::ZERO, screen - vec2(0., 29.))
                            .contains_rect(window),
                        "{window:?} at {screen:?}, {font} pt"
                    );
                    assert!(window.top() >= 56., "{window:?} hides the top bar");
                    assert!(window.width() >= roomy(&ctx, MIN_WIDTH));
                    let (content, chrome): (f32, f32) =
                        ctx.data(|d| d.get_temp(Id::new("sound_height"))).unwrap();
                    if screen == SCREEN && font < 16. {
                        // On a large screen every section shows without scrolling.
                        assert!(
                            content + chrome <= screen.y - 56. - 29.,
                            "{content} at {font} pt"
                        );
                        let shown = output.shapes.iter().any(|s| match &s.shape {
                            Shape::Text(t) if t.galley.text() == "Import a WAV file" => s
                                .clip_rect
                                .contains_rect(t.galley.rect.translate(t.pos.to_vec2())),
                            _ => false,
                        });
                        assert!(shown, "Import is hidden at {font} pt");
                        let bottom = texts(&output)
                            .iter()
                            .map(|t| t.1.bottom())
                            .fold(0., f32::max);
                        assert!(bottom < window.bottom() - 12., "{bottom} at {font} pt");
                    }
                }
            }
        }
    }
}
