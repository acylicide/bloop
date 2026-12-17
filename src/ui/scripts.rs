//! The Lua script window: which script to edit, checking it, a guide with examples to insert,
//! and the code editor itself.
use super::*;
use bevy_egui::egui::{
    cache::{ComputerMut, FrameCache},
    text::{CCursor, CCursorRange, LayoutJob},
    text_edit::TextEditState,
};

/// Width of the guide beside the code, at the normal text size. Its examples fit without wrapping.
const GUIDE_WIDTH: f32 = 380.;
/// Narrowest the code gets beside the guide. Below this the guide takes the code's place.
const CODE_MIN: f32 = 420.;
/// Width the code gets when the guide opens, if the screen has room.
const CODE_ROOM: f32 = 500.;
const GAP: f32 = 14.;
/// Height of the line under the code with the cursor position and the size meter.
const FOOTER: f32 = 22.;

// Soft colors for Lua code that sit well on the dark boxes.
const INK: Color32 = Color32::from_rgb(232, 232, 236);
const KEYWORD: Color32 = Color32::from_rgb(255, 160, 198);
const TEXT: Color32 = Color32::from_rgb(236, 208, 140);
const NUMBER: Color32 = Color32::from_rgb(255, 180, 132);
const API: Color32 = Color32::from_rgb(142, 200, 255);

/// What the window remembers between frames that isn't part of the level.
#[derive(Clone, Default)]
struct View {
    guide: bool,
    /// The topic open in the guide.
    topic: Option<usize>,
    /// The topic was just opened, so scroll it to the top of the guide.
    show_topic: bool,
    /// A script, named like `target` in `editor`, and a character in it to put the text cursor
    /// on and scroll to. A change of script shows only from the next frame, so it says which.
    reveal: Option<(Option<usize>, usize)>,
    /// "An object" was clicked while no object was selected.
    pick_hint: bool,
    /// The guide example copied last, and when, to show a check for a moment.
    copied: Option<(usize, usize, f64)>,
}

impl View {
    fn id() -> Id {
        Id::new("lua-view")
    }
    fn load(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Self::id())).unwrap_or_default()
    }
    fn store(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Self::id(), self));
    }
}

// The choice of script used `icon_tab` before it became `segments`, and nothing else uses it.
// This keeps it free of an unused warning until the final review decides whether to keep it.
const _: fn(&mut Ui, &str, char, bool) -> bool = icon_tab;

/// The code editor of the level script (`None`) or of an object's script.
fn editor_id(target: Option<usize>) -> Id {
    Id::new(("lua", target))
}

fn source(ed: &Editor, target: Option<usize>) -> &String {
    match target {
        Some(i) => &ed.level.objects[i].script,
        None => &ed.level.script,
    }
}

fn source_mut(ed: &mut Editor, target: Option<usize>) -> &mut String {
    match target {
        Some(i) => &mut ed.level.objects[i].script,
        None => &mut ed.level.script,
    }
}

fn body_size(ui: &Ui) -> f32 {
    TextStyle::Body.resolve(ui.style()).size
}

pub(super) fn script_window(ctx: &Context, ed: &mut Editor, font_size: f32) {
    if ed.selected.only().is_none() {
        ed.object_script = false;
    }
    let mut view = View::load(ctx);
    let screen = ctx.content_rect();
    let guide_width = roomy(ctx, GUIDE_WIDTH);
    // Opening the guide widens the window so the code keeps its room, when the screen allows.
    let min_width = if view.guide {
        (CODE_ROOM + GAP + guide_width + 4.).min(screen.width() - 48.)
    } else {
        480.
    };
    let mut open = ed.scripting;
    Window::new("Scripts · Lua")
        .open(&mut open)
        .default_size([700., (screen.height() - 150.).clamp(340., 640.)])
        .min_width(min_width.max(360.))
        .min_height(340.)
        // Stay on screen when the app's window gets smaller.
        .max_size([screen.width() - 32., screen.height() - 72.])
        .show(ctx, |ui| {
            let width = ui.available_width();
            if view.guide && width >= CODE_MIN + GAP + guide_width {
                let height = ui.available_height();
                let spacing = ui.spacing().item_spacing;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.;
                    let code = width - GAP - guide_width;
                    ui.allocate_ui_with_layout(
                        vec2(code, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing = spacing;
                            ui.set_width(code);
                            code_column(ui, ed, &mut view, font_size);
                        },
                    );
                    ui.add_space(GAP);
                    ui.allocate_ui_with_layout(
                        vec2(guide_width, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing = spacing;
                            ui.set_width(guide_width);
                            guide(ui, ed, &mut view, false);
                        },
                    );
                });
            } else if view.guide {
                guide(ui, ed, &mut view, true);
            } else {
                code_column(ui, ed, &mut view, font_size);
            }
        });
    ed.scripting = open;
    view.store(ctx);
}

/// Which script, the actions, the status and the code.
fn code_column(ui: &mut Ui, ed: &mut Editor, view: &mut View, font_size: f32) {
    picker(ui, ed, view);
    let target = ed.selected.only().filter(|_| ed.object_script);
    toolbar(ui, ed, view, target);
    status(ui, ed, view, target);
    editor(ui, ed, view, target, font_size);
}

/// Shortens a name to `max` characters with an ellipsis.
fn shorten(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        name.to_owned()
    } else {
        format!(
            "{}…",
            name.chars().take(max - 1).collect::<String>().trim_end()
        )
    }
}

/// The choice between the level's script and the selected object's script, with a line that
/// says how they differ.
fn picker(ui: &mut Ui, ed: &mut Editor, view: &mut View) {
    let selected = ed.selected.only();
    if selected.is_some() {
        view.pick_hint = false;
    }
    let name = selected.map(|i| ed.level.objects[i].name.clone());
    let object = name
        .as_deref()
        .map_or("An object".to_owned(), |n| shorten(n, 22));
    ui.horizontal(|ui| {
        ui.set_min_height(BOX);
        ui.add(Label::new(RichText::new("Script for").color(MUTED)).selectable(false));
        ui.add_space(4.);
        let chosen = usize::from(ed.object_script);
        match segments(
            ui,
            "lua-target",
            &[("Level", GLOBE), (&object, OBJECT_BOX)],
            Some(chosen),
        ) {
            Some(0) => {
                ed.object_script = false;
                view.pick_hint = false;
            }
            Some(_) if selected.is_some() => ed.object_script = true,
            Some(_) => view.pick_hint = true,
            None => {}
        }
    });
    let text = match &name {
        Some(n) if ed.object_script => format!(
            "Runs every frame for {n} only, after the level script. In it, the word this stands for {n}."
        ),
        _ if view.pick_hint => {
            "To give one object its own script, select it in the scene or in Objects first.".into()
        }
        _ => "Runs every frame for the whole level: rules, messages, music and more.".into(),
    };
    caption(ui, &text);
}

/// A quiet button that stays lit while its panel is open.
fn quiet_toggle(ui: &mut Ui, icon: char, label: &str, on: bool) -> Response {
    let id = ui.next_auto_id();
    let hot = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.hovered() || r.has_focus());
    let ink = if on || hot { WHITE } else { MUTED };
    let glyph = id.with("icon");
    let mut button = Button::new((
        Atom::custom(glyph, Vec2::splat(16.)),
        RichText::new(label).color(ink),
    ))
    .min_size(vec2(0., 30.));
    button = if on {
        button.fill(CONTROL)
    } else {
        button.frame_when_inactive(false)
    };
    let button = button.atom_ui(ui);
    if let Some(rect) = button.rect(glyph) {
        lucide(ui.painter(), rect.center(), icon, 15., ink);
    }
    let response = button.response;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, on, label));
    response
}

fn toolbar(ui: &mut Ui, ed: &mut Editor, view: &mut View, target: Option<usize>) {
    ui.horizontal(|ui| {
        ui.set_min_height(BOX);
        ui.spacing_mut().item_spacing.x = 4.;
        if quiet_button(ui, CIRCLE_CHECK, "Check all")
            .on_hover_text(
                "Test the level script and every object script: load them and play one frame, to find mistakes before you play",
            )
            .clicked()
        {
            check(ed);
        }
        let empty = source(ed, target).trim().is_empty();
        let example = ui
            .add_enabled_ui(empty, |ui| quiet_button(ui, WAND, "Insert example"))
            .inner
            .on_hover_text(if target.is_some() {
                "Start from a script that shows a message when this object is collected"
            } else {
                "Start from a script for a dash on Space that is slower on sand"
            })
            .on_disabled_hover_text("Empty the script to insert the example");
        if example.clicked() {
            insert_example(ed, view, target);
        }
        if quiet_toggle(ui, BOOK, "Guide", view.guide)
            .on_hover_text(if view.guide {
                "Close the scripting guide"
            } else {
                "Open the scripting guide, with examples you can insert"
            })
            .clicked()
        {
            view.guide = !view.guide;
        }
    });
}

/// Loads every script and plays one test frame, then shows the script with the problem.
fn check(ed: &mut Editor) {
    let report = script::check(&ed.level);
    if report.starts_with("Error") {
        ed.object_script = false;
        if let Some(i) = script::error_object(&report).filter(|&i| i < ed.level.objects.len()) {
            ed.selected.set(Some(i));
            ed.object_script = true;
        }
    }
    ed.diagnostic = Some(report);
}

fn insert_example(ed: &mut Editor, view: &mut View, target: Option<usize>) {
    let example = if target.is_some() {
        script::OBJECT_EXAMPLE
    } else {
        script::EXAMPLE
    };
    *source_mut(ed, target) = example.into();
    ed.diagnostic = None;
    view.reveal = Some((target, 0));
}

/// The result of Check, a problem found while playing, and the welcome for an empty script.
fn status(ui: &mut Ui, ed: &mut Editor, view: &mut View, target: Option<usize>) {
    let empty = source(ed, target).trim().is_empty();
    match ed.diagnostic.clone().as_deref() {
        Some(report) if report.starts_with("Error") => problem_card(ui, ed, view, target, report),
        Some("Ready to play") => note(
            ui,
            CIRCLE_CHECK,
            ACCENT,
            "Ready to play",
            "Every script loaded and ran a test frame without problems.",
        ),
        Some("Loaded. Add a player to test.") => note(
            ui,
            INFO,
            Color32::LIGHT_YELLOW,
            "Scripts loaded",
            "Add a player to the level to test a frame of play.",
        ),
        Some("No script") if empty => {}
        Some("No script") => note(
            ui,
            INFO,
            MUTED,
            "Nothing to check yet",
            "Write a script or insert the example first.",
        ),
        Some(other) => note(ui, INFO, MUTED, other, ""),
        None => {}
    }
    if empty {
        welcome(ui, ed, view, target);
    }
}

/// A one-line result in a soft card.
fn note(ui: &mut Ui, icon: char, color: Color32, title: &str, text: &str) {
    Frame::new()
        .fill(SURFACE)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                lucide(ui.painter(), r.center(), icon, 16., color);
                ui.add(Label::new(RichText::new(title).color(WHITE).strong()).selectable(false));
                if !text.is_empty() {
                    ui.add(Label::new(RichText::new(text).color(MUTED)).selectable(false));
                }
            });
        });
}

/// A script error from Check or a playtest, picked apart for people.
#[derive(Debug, PartialEq)]
struct Problem {
    /// The object whose script failed, or `None` for the level script.
    object: Option<usize>,
    line: Option<usize>,
    /// What Lua said, without the file name and the stack trace.
    message: String,
    /// The same in plain words, when there is a kinder way to say it.
    hint: Option<String>,
}

/// Reads a diagnostic such as `Error · Updating level.lua\nruntime error: level.lua:6: …`.
fn problem(report: &str) -> Option<Problem> {
    let report = report.strip_prefix("Error")?.trim_start_matches([' ', '·']);
    let body = report
        .split_once("stack traceback:")
        .map_or(report, |(head, _)| head);
    let object = script::error_object(body);
    let file = object.map_or("level.lua".to_owned(), |i| format!("object-{}.lua", i + 1));
    let cause = ["runtime error: ", "syntax error: ", "memory error: "]
        .iter()
        .find_map(|p| body.find(p).map(|at| &body[at + p.len()..]))
        .or_else(|| body.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or(body)
        .trim();
    let mut message = cause;
    let mut line = None;
    if let Some(rest) = cause
        .strip_prefix(file.as_str())
        .and_then(|r| r.strip_prefix(':'))
    {
        match rest.split_once(':') {
            Some((n, after)) if n.trim().parse::<usize>().is_ok() => {
                line = n.trim().parse().ok();
                message = after.trim();
            }
            _ => message = rest.trim(),
        }
    }
    let message = message.trim_end_matches('.').to_owned();
    Some(Problem {
        object,
        line,
        hint: explain(&message),
        message,
    })
}

/// Says a Lua error in plain words, for the errors beginners meet most. Names from scripts are
/// between backticks, for `prose`.
fn explain(message: &str) -> Option<String> {
    let m = message.to_lowercase();
    // The name Lua quotes, as in "attempt to index a nil value (local 'gate')".
    let quoted = message
        .split_once('\'')
        .and_then(|(_, rest)| rest.split_once('\''))
        .map(|(name, _)| name);
    let text = if m.contains("attempt to index a nil value") {
        match quoted {
            Some(n @ ("game" | "this")) => format!(
                "`{n}` only exists inside `function update`. Move this line into `update`."
            ),
            Some(n @ ("string" | "table" | "os" | "io" | "require" | "debug" | "load")) => {
                format!(
                    "Scripts can't use `{n}`. They can use math, pairs, ipairs, type, tostring, tonumber, assert, error and print."
                )
            }
            Some(n) => format!(
                "`{n}` is nil, which means it has no value, so there is nothing inside it to read. If it comes from `game.objects`, check that the name matches the Objects list exactly."
            ),
            None => "Something on this line is nil, which means it has no value. Check the names used here.".into(),
        }
    } else if m.contains("attempt to call a nil value") {
        match quoted {
            Some(n) => format!(
                "`{n}` isn't something scripts can call. Check its spelling, or find the right name in the guide."
            ),
            None => "This line calls something that doesn't exist. Check the spelling.".into(),
        }
    } else if m.contains("attempt to perform arithmetic") {
        "This line does math with something that isn't a number, maybe a name that is misspelled or still nil.".into()
    } else if m.contains("attempt to compare") {
        "This line compares values that can't be compared, such as a number and text.".into()
    } else if m.contains("attempt to concatenate") {
        "Only text and numbers can be joined with `..` and one of these values is something else."
            .into()
    } else if m.contains("'end' expected") {
        let opened = message
            .split_once("(to close '")
            .and_then(|(_, rest)| rest.split_once("' at line "))
            .and_then(|(word, rest)| {
                let n = rest.split(|c: char| !c.is_ascii_digit()).next()?;
                Some((word, n.parse::<usize>().ok()?))
            });
        match opened {
            Some((word, n)) => {
                format!("An `end` is missing. The `{word}` that starts on line {n} needs its own `end`.")
            }
            None => {
                "An `end` is missing. Every `function`, `if`, `for` and `while` needs its own `end`.".into()
            }
        }
    } else if m.contains("'then' expected") {
        "An `if` needs `then` after its condition, as in `if game.space then`.".into()
    } else if m.contains("'do' expected") {
        "A `for` or `while` loop needs `do`, as in `for i = 1, 3 do`.".into()
    } else if m.contains("unfinished string") {
        "A piece of text is missing its closing quote.".into()
    } else if m.contains("')' expected") || m.contains("'}' expected") || m.contains("']' expected")
    {
        "A bracket is missing its closing pair.".into()
    } else if m.contains("unexpected symbol")
        || m.contains("syntax error near")
        || m.contains("'=' expected")
    {
        "Lua can't read this line. Look for a typo, an extra symbol or a missing word.".into()
    } else if m.contains("define function update") {
        "Every script needs a function called `update`. Insert the example to see how one looks."
            .into()
    } else if m.contains("exceeded 50,000 instructions") {
        "The script did too much work in one frame. Look for a loop that never ends.".into()
    } else if m.contains("not enough memory") {
        "The script used too much memory. Look for a table that keeps growing.".into()
    } else if m.contains("unknown object kind") {
        "That kind of object doesn't exist. Use a name from Add objects, such as `\"Spark\"`."
            .into()
    } else if m.contains("unknown object") {
        "No object has that name. Names must match the Objects list exactly, capitals included."
            .into()
    } else if m.contains("unknown sound") {
        "No sound has that name. Use a name from the Sound window, such as `\"Chime\"`.".into()
    } else if m.contains("read-only object field") {
        "Scripts can change only x, y, z, tint and hidden of an object.".into()
    } else if m.contains("exceeds 64 kib") {
        "This script is longer than 64 KiB. Move some of the work into object scripts.".into()
    } else {
        return None;
    };
    Some(text)
}

/// The problem from Check or from playing: where it is, what it means, and a way to get there.
fn problem_card(
    ui: &mut Ui,
    ed: &mut Editor,
    view: &mut View,
    target: Option<usize>,
    report: &str,
) {
    let Some(found) = problem(report) else {
        return note(ui, ALERT, Color32::LIGHT_RED, report, "");
    };
    // An object index from an older version of the level may be gone.
    let object = found.object.filter(|&i| i < ed.level.objects.len());
    let here = object == target;
    let whose = match object {
        Some(i) => format!(
            "In the script of {}",
            shorten(&ed.level.objects[i].name, 28)
        ),
        None => "In the level script".to_owned(),
    };
    let title = match found.line {
        Some(n) => format!("Problem on line {n}"),
        None => "Problem in a script".to_owned(),
    };
    let size = body_size(ui);
    let mut go = false;
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1_f32, Color32::LIGHT_RED.gamma_multiply(0.45)))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.;
            ui.horizontal(|ui| {
                ui.set_min_height(28.);
                let (r, _) = ui.allocate_exact_size(Vec2::splat(20.), Sense::hover());
                lucide(ui.painter(), r.center(), ALERT, 18., Color32::LIGHT_RED);
                ui.add(
                    Label::new(RichText::new(&title).color(WHITE).strong().size(size + 1.))
                        .selectable(false),
                );
                right(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    if icon_action(ui, COPY, "Copy the whole error, to ask for help").clicked() {
                        ui.ctx().copy_text(report.to_owned());
                    }
                    let label = match (here, found.line) {
                        (true, Some(_)) => "Go to line",
                        (true, None) => "",
                        (false, _) => "Open script",
                    };
                    if !label.is_empty() {
                        go = quiet_button(ui, ARROW_RIGHT, label)
                            .on_hover_text(if here {
                                "Put the text cursor on this line"
                            } else {
                                "Open the script with the problem"
                            })
                            .clicked();
                    }
                });
            });
            ui.add(Label::new(RichText::new(&whose).color(GRAY).size(size - 1.)).wrap());
            if let Some(hint) = &found.hint {
                ui.add(Label::new(prose(hint, size, WHITE)).wrap());
            }
            let said = if found.hint.is_some() {
                format!("Lua says: {}", found.message)
            } else {
                found.message.clone()
            };
            let color = if found.hint.is_some() { GRAY } else { WHITE };
            ui.add(
                Label::new(
                    RichText::new(said)
                        .color(color)
                        .font(FontId::monospace(size - 1.)),
                )
                .wrap(),
            );
        });
    if go {
        if !here {
            ed.object_script = object.is_some();
            if let Some(i) = object {
                ed.selected.set(Some(i));
            }
        }
        let text = source(ed, object);
        view.reveal = Some((object, found.line.map_or(0, |n| line_start(text, n))));
    }
}

/// The Traveler welcomes an empty script with the two easiest ways to start.
fn welcome(ui: &mut Ui, ed: &mut Editor, view: &mut View, target: Option<usize>) {
    let heading = match target {
        Some(i) => format!(
            "{} has no script yet",
            shorten(&ed.level.objects[i].name, 28)
        ),
        None => "This level has no script yet".to_owned(),
    };
    let body = if target.is_some() {
        "Give it a behavior of its own. Start from the example, or find ideas in the guide."
    } else {
        "Scripts add rules, messages and surprises. Start from the example, or find ideas in the guide."
    };
    Frame::new()
        .fill(SURFACE)
        .corner_radius(14)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            cute::mascot_says(ui, &heading, body, false);
            ui.horizontal(|ui| {
                ui.add_space(cute::MASCOT.x + 8.);
                if primary_button(ui, "Insert example").clicked() {
                    insert_example(ed, view, target);
                }
                if !view.guide && quiet_button(ui, BOOK, "Open the guide").clicked() {
                    view.guide = true;
                }
            });
        });
}

/// The character index where `line` (counted from 1) starts, after its indentation.
fn line_start(text: &str, line: usize) -> usize {
    let mut chars = 0;
    for (n, l) in text.split('\n').enumerate() {
        if n + 1 == line {
            return chars + l.chars().take_while(|c| c.is_whitespace()).count();
        }
        chars += l.chars().count() + 1;
    }
    text.chars().count()
}

/// The line and column, both counted from 1, of a character index.
fn line_column(text: &str, at: usize) -> (usize, usize) {
    let (mut line, mut column) = (1, 1);
    for c in text.chars().take(at) {
        if c == '\n' {
            (line, column) = (line + 1, 1);
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[derive(Default)]
struct Highlighter;

impl ComputerMut<(&str, &FontId), LayoutJob> for Highlighter {
    fn compute(&mut self, (code, font): (&str, &FontId)) -> LayoutJob {
        highlight(code, font)
    }
}

/// Colors Lua: keywords, text in quotes, numbers, comments, and `game` and `this`.
fn highlight(code: &str, font: &FontId) -> LayoutJob {
    const KEYWORDS: [&str; 18] = [
        "and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in",
        "local", "not", "or", "repeat", "return", "then", "until",
    ];
    let mut job = LayoutJob::default();
    let mut push = |text: &str, color: Color32, italics: bool| {
        let format = TextFormat {
            font_id: font.clone(),
            color,
            italics,
            ..Default::default()
        };
        // Runs of one color share a section, so long scripts stay quick to lay out.
        if let Some(last) = job.sections.last_mut()
            && last.format == format
        {
            job.text.push_str(text);
            last.byte_range.end = job.text.len();
        } else {
            job.append(text, 0., format);
        }
    };
    let mut rest = code;
    while let Some(c) = rest.chars().next() {
        let (len, color, italics) = if rest.starts_with("--") {
            let len = if rest.starts_with("--[[") {
                rest.find("]]").map_or(rest.len(), |n| n + 2)
            } else {
                rest.find('\n').unwrap_or(rest.len())
            };
            (len, GRAY, true)
        } else if c == '"' || c == '\'' {
            let mut end = rest.len();
            let mut escaped = false;
            for (i, d) in rest.char_indices().skip(1) {
                if d == '\n' {
                    end = i;
                    break;
                }
                if !escaped && d == c {
                    end = i + 1;
                    break;
                }
                escaped = !escaped && d == '\\';
            }
            (end, TEXT, false)
        } else if rest.starts_with("[[") {
            (rest.find("]]").map_or(rest.len(), |n| n + 2), TEXT, false)
        } else if c.is_ascii_digit() {
            let len = rest
                .find(|d: char| !(d.is_ascii_alphanumeric() || d == '.'))
                .unwrap_or(rest.len());
            (len, NUMBER, false)
        } else if c.is_alphabetic() || c == '_' {
            let len = rest
                .find(|d: char| !(d.is_alphanumeric() || d == '_'))
                .unwrap_or(rest.len());
            let word = &rest[..len];
            // A word after a dot is a field, as in `game.this`.
            let field = code[..code.len() - rest.len()].ends_with('.')
                && !code[..code.len() - rest.len()].ends_with("..");
            let color = if field {
                INK
            } else if KEYWORDS.contains(&word) {
                KEYWORD
            } else if matches!(word, "true" | "false" | "nil") {
                NUMBER
            } else if matches!(word, "game" | "this") {
                API
            } else {
                INK
            };
            (len, color, false)
        } else {
            (c.len_utf8(), INK, false)
        };
        push(&rest[..len], color, italics);
        rest = &rest[len..];
    }
    job
}

/// Lays out Lua with colors, remembering the result while the code doesn't change.
fn highlighted(ctx: &Context, code: &str, font: &FontId, wrap: f32) -> LayoutJob {
    let mut job = ctx.memory_mut(|m| {
        m.caches
            .cache::<FrameCache<LayoutJob, Highlighter>>()
            .get((code, font))
    });
    job.wrap.max_width = wrap;
    job
}

/// The code with line numbers, the current line and the problem line marked, and a footer with
/// the cursor position and how full the script is.
fn editor(ui: &mut Ui, ed: &mut Editor, view: &mut View, target: Option<usize>, font_size: f32) {
    let id = editor_id(target);
    let font = FontId::monospace(font_size);
    let spacing = ui.spacing().item_spacing.y;
    let size = vec2(
        ui.available_width(),
        (ui.available_height() - FOOTER - spacing).max(80.),
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let lines = source(ed, target).split('\n').count();
    let digit = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
    let gutter = (lines.to_string().len().max(2) as f32 * digit + 24.).round();
    let focused = ui.memory(|m| m.has_focus(id));
    let p = ui.painter();
    p.rect_filled(rect, 12, FIELD);
    p.rect_filled(
        Rect::from_min_max(rect.min, pos2(rect.left() + gutter, rect.bottom())),
        CornerRadius {
            nw: 12,
            sw: 12,
            ne: 0,
            se: 0,
        },
        BAR,
    );
    let bad_line = ed
        .diagnostic
        .as_deref()
        .and_then(problem)
        .filter(|p| p.object.filter(|&i| i < ed.level.objects.len()) == target)
        .and_then(|p| p.line);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(1.))
            .layout(Layout::top_down(Align::Min)),
    );
    let mut cursor = None;
    ScrollArea::vertical()
        .id_salt(("lua-scroll", target))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                ui.add_space(gutter - 1.);
                let under = ui.painter().add(Shape::Noop);
                let ctx = ui.ctx().clone();
                let mut layouter = |ui: &Ui, text: &dyn TextBuffer, wrap: f32| {
                    let job = highlighted(&ctx, text.as_str(), &font, wrap);
                    ui.fonts_mut(|f| f.layout_job(job))
                };
                let hint = if target.is_some() {
                    "function update(dt, game, this)\n    -- What this object does each frame\nend"
                } else {
                    "function update(dt, game)\n    -- What happens each frame\nend"
                };
                let output = TextEdit::multiline(source_mut(ed, target))
                    .id(id)
                    .font(font.clone())
                    .frame(false)
                    .margin(Margin {
                        left: 10,
                        right: 12,
                        top: 10,
                        bottom: 10,
                    })
                    .desired_width(f32::INFINITY)
                    .min_size(vec2(0., rect.height() - 2.))
                    .lock_focus(true)
                    .hint_text(RichText::new(hint).color(GRAY).font(font.clone()))
                    .char_limit(script::MAX_BYTES)
                    .layouter(&mut layouter)
                    .show(ui);
                if output.response.changed() {
                    ed.diagnostic = None;
                }
                let text = source(ed, target);
                // Like the edge of the box, this doesn't wait for the app window to have focus.
                if ui.memory(|m| m.has_focus(id)) {
                    cursor = output
                        .cursor_range
                        .map(|c| line_column(text, c.primary.index));
                }
                if let Some((_, at)) = view.reveal.take_if(|(script, _)| *script == target) {
                    let at = at.min(text.chars().count());
                    let mut state = output.state.clone();
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                    state.store(ui.ctx(), id);
                    ui.memory_mut(|m| m.request_focus(id));
                    let spot = output
                        .galley
                        .pos_from_cursor(CCursor::new(at))
                        .translate(output.galley_pos.to_vec2());
                    ui.scroll_to_rect(spot.expand(font_size), Some(Align::Center));
                    cursor = Some(line_column(text, at));
                }
                let current = cursor.map(|(line, _)| line);
                let left = rect.left() + 1.;
                let clip = ui.clip_rect();
                let mut marks = Vec::new();
                let (mut line, mut start) = (1, true);
                for row in &output.galley.rows {
                    let top = output.galley_pos.y + row.pos.y;
                    if top > clip.bottom() {
                        break;
                    }
                    let band = Rect::from_min_max(
                        pos2(left, top),
                        pos2(rect.right() - 1., top + row.size.y),
                    );
                    let bad = bad_line == Some(line);
                    if bad {
                        marks.push(Shape::rect_filled(
                            band,
                            0,
                            Color32::LIGHT_RED.gamma_multiply(0.14),
                        ));
                    } else if current == Some(line) {
                        marks.push(Shape::rect_filled(band, 0, Color32::from_white_alpha(7)));
                    }
                    if start && band.bottom() >= clip.top() {
                        let color = if bad {
                            Color32::LIGHT_RED
                        } else if current == Some(line) {
                            WHITE
                        } else {
                            GRAY
                        };
                        ui.painter().text(
                            pos2(left + gutter - 12., top),
                            Align2::RIGHT_TOP,
                            line.to_string(),
                            font.clone(),
                            color,
                        );
                    }
                    start = row.ends_with_newline;
                    if start {
                        line += 1;
                    }
                }
                ui.painter().set(under, Shape::Vec(marks));
            });
        });
    if focused {
        ui.painter()
            .rect_stroke(rect, 12, Stroke::new(1.5_f32, ACCENT), StrokeKind::Inside);
    } else {
        ui.painter()
            .rect_stroke(rect, 12, Stroke::new(1_f32, CONTROL), StrokeKind::Inside);
    }
    footer(ui, source(ed, target), cursor);
}

/// Where the text cursor is, and a small meter of how full the script is.
fn footer(ui: &mut Ui, text: &str, cursor: Option<(usize, usize)>) {
    let small = body_size(ui) - 1.;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), FOOTER),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_height(FOOTER);
            let place = match cursor {
                Some((line, column)) => format!("Line {line}, column {column}"),
                None => match text.split('\n').count() {
                    1 if text.is_empty() => "Click the code to start typing".to_owned(),
                    1 => "1 line".to_owned(),
                    n => format!("{n} lines"),
                },
            };
            ui.add(Label::new(RichText::new(place).color(GRAY).size(small)).selectable(false));
            right(ui, |ui| {
                // Clear of the window's resize corner.
                ui.add_space(14.);
                size_meter(ui, text.len());
            });
        },
    );
}

/// "0.6 of 64 KiB" beside a short bar that fills up, yellow when nearly full and red when full.
fn size_meter(ui: &mut Ui, bytes: usize) {
    let full = bytes as f32 / script::MAX_BYTES as f32;
    let color = if full >= 1. {
        Color32::LIGHT_RED
    } else if full > 0.8 {
        Color32::LIGHT_YELLOW
    } else {
        MUTED
    };
    let tip = format!(
        "Each script can hold up to 64 KiB of text. This one uses {:.1} KiB.",
        bytes as f32 / 1024.
    );
    let (bar, response) = ui.allocate_exact_size(vec2(64., 6.), Sense::hover());
    let p = ui.painter();
    p.rect_filled(bar, 3, CONTROL);
    if bytes > 0 {
        let width = (bar.width() * full.min(1.)).max(6.);
        p.rect_filled(
            Rect::from_min_size(bar.min, vec2(width, bar.height())),
            3,
            color,
        );
    }
    response.on_hover_text(&tip);
    let label = format!("{:.1} of 64 KiB", bytes as f32 / 1024.);
    let ink = if full > 0.8 { color } else { GRAY };
    ui.add(Label::new(RichText::new(label).color(ink).size(body_size(ui) - 1.)).selectable(false))
        .on_hover_text(tip);
}

/// An idea in the guide: a sentence, and maybe Lua to insert.
struct Tip {
    text: &'static str,
    code: &'static str,
    /// Uses `this`, so it works only in an object's script.
    object: bool,
    /// A whole script with its own `update`, rather than lines to put inside one.
    whole: bool,
}

impl Tip {
    const fn lines(text: &'static str, code: &'static str) -> Self {
        Self {
            text,
            code,
            object: false,
            whole: false,
        }
    }
    const fn object(text: &'static str, code: &'static str) -> Self {
        Self {
            object: true,
            ..Self::lines(text, code)
        }
    }
    const fn whole(text: &'static str, code: &'static str) -> Self {
        Self {
            whole: true,
            ..Self::lines(text, code)
        }
    }
    const fn note(text: &'static str) -> Self {
        Self::lines(text, "")
    }
}

struct Topic {
    icon: char,
    name: &'static str,
    about: &'static str,
    tips: &'static [Tip],
}

const TOPICS: &[Topic] = &[
    Topic {
        icon: LIGHTBULB,
        name: "Basics",
        about: "How a script runs",
        tips: &[
            Tip::whole(
                "bloop calls `update(dt, game)` every frame, before the player moves. `dt` is the time since the last frame, in seconds.",
                "function update(dt, game)\n    game.message = \"Hello!\"\nend\n",
            ),
            Tip::whole(
                "Values made with `local` outside `update` keep their value while you play.",
                "local time = 0\nfunction update(dt, game)\n    time = time + dt\n    game.message = math.floor(time)\nend\n",
            ),
            Tip {
                object: true,
                ..Tip::whole(
                    "An object's own script runs after the level script, in scene order. Its `update` also gets `this`: the object itself.",
                    "local time = 0\nfunction update(dt, game, this)\n    time = time + dt\n    this.y = math.sin(time) * 0.5 + 0.5\nend\n",
                )
            },
            Tip::object(
                "`this` has id, name, kind, x, y, z, tint, taken, hidden and extensions (the extra sections of a bridge, rock or block). Scripts can change x, y, z, tint and hidden.",
                "if this.taken then\n    game.message = \"Got \" .. this.name\nend",
            ),
            Tip::note(
                "Scripts can use math, pairs, ipairs, type, tostring, tonumber, assert, error and print. Join text and numbers with two dots, as in `\"Score \" .. game.score`.",
            ),
        ],
    },
    Topic {
        icon: KEYBOARD,
        name: "Reading input",
        about: "Keys, buttons and the ground",
        tips: &[
            Tip::lines(
                "`game.dx` and `game.dz` say which way the player walks, each from -1 to 1.",
                "if game.dx == 0 and game.dz == 0 then\n    game.message = \"Standing still\"\nend",
            ),
            Tip::lines(
                "`game.sprint` and `game.space` are true while Shift or Space is held. `game.interact` is true on the frame E is pressed.",
                "if game.interact then\n    game.message = \"You pressed E\"\nend",
            ),
            Tip::lines(
                "When a HUD button made in Level UI is set to Send to Lua, `game.button` holds its label on the frame it is clicked.",
                "if game.button == \"Hint\" then\n    game.message = \"Try the east bank\"\nend",
            ),
            Tip::lines(
                "`game.surface` is the ground under the player: Grass, Sand, Snow, Water, Dirt, Ice, Ground or Bare.",
                "if game.surface == \"Sand\" then\n    game.speed = 0.5\nend",
            ),
            Tip::lines(
                "`game.score` is how many pickups were collected, and `game.total` how many there are.",
                "local left = game.total - game.score\ngame.message = left .. \" left to find\"",
            ),
        ],
    },
    Topic {
        icon: PERSON,
        name: "The player",
        about: "Speed, position and messages",
        tips: &[
            Tip::lines(
                "Set `game.speed` to change how fast the player walks, from 0 to 8. 1 is normal.",
                "game.speed = 2",
            ),
            Tip::lines(
                "Set `game.message` to show text on screen, up to 160 letters. It shows while your script keeps setting it, every frame.",
                "game.message = \"Find the lost key\"",
            ),
            Tip::lines(
                "`game.x` and `game.z` are where the player stands, and `game.lift` how high. Set them to move the player.",
                "game.lift = 1",
            ),
            Tip::lines(
                "Set `game.finish` to `true` to end the level and show its End screen. This ends it after three pickups.",
                "if game.score == 3 then\n    game.finish = true\nend",
            ),
        ],
    },
    Topic {
        icon: OBJECT_BOX,
        name: "Objects",
        about: "Find, move, color, hide and create",
        tips: &[
            Tip::lines(
                "Find an object by its name in `game.objects`. Give the objects you script unique names.",
                "local gate = game.objects[\"Gate\"]",
            ),
            Tip::lines(
                "Hide an object with `game.hidden` and its id. Set it to false to show it again.",
                "local gate = game.objects[\"Gate\"]\ngame.hidden[gate.id] = game.score > 0",
            ),
            Tip::lines(
                "`game.move` puts an object at x, y and z. `game.tint` colors it with red, green and blue, each from 0 to 255.",
                "game.move(\"Gate\", 2, 0, 3)\ngame.tint(\"Gate\", 255, 80, 40)",
            ),
            Tip::object(
                "In an object's script, change it through `this`.",
                "this.tint = {255, 180, 90}\nthis.hidden = game.score > 2",
            ),
            Tip::lines(
                "`game.create` adds an object and gives it back: a kind from Add objects, a new unique name, then x, y and z. Create each name only once.",
                "if not game.objects[\"Orb\"] then\n    game.create(\"Spark\", \"Orb\", 2, 0, 3)\nend",
            ),
        ],
    },
    Topic {
        icon: MUSIC,
        name: "Sounds",
        about: "Music and sound effects",
        tips: &[
            Tip::lines(
                "`game.play` plays a sound from the Sound window by its name. Chime, Spark, Fanfare and Meadow are built in. `update` runs every frame, so play sounds when something happens.",
                "if game.interact then\n    game.play(\"Chime\")\nend",
            ),
            Tip::lines(
                "Add `true` to keep a sound looping.",
                "if game.interact then\n    game.play(\"Meadow\", true)\nend",
            ),
            Tip::lines(
                "`game.stop` stops a sound.",
                "if game.surface == \"Water\" then\n    game.stop(\"Meadow\")\nend",
            ),
        ],
    },
    Topic {
        icon: FLAG,
        name: "Progress and levels",
        about: "Remember things and travel",
        tips: &[
            Tip::lines(
                "`game.progress` remembers true or false, numbers and text from level to level. Playtests keep it only until you press Stop.",
                "if game.interact then\n    game.progress.key = true\nend",
            ),
            Tip::lines(
                "Read it back in any level of the same game.",
                "if game.progress.key then\n    game.message = \"The gate is open\"\nend",
            ),
            Tip::lines(
                "`game.checkpoint()` saves where the player is, and `game.respawn()` sends them back there. Use them when something happens, not every frame.",
                "if game.surface == \"Water\" then\n    game.respawn()\nend",
            ),
            Tip::lines(
                "`game.transition` opens another level saved in the same folder, by its file name.",
                "if game.score == 3 then\n    game.transition(\"cave.mini.json\")\nend",
            ),
        ],
    },
    Topic {
        icon: BUG,
        name: "Finding mistakes",
        about: "Print values and check scripts",
        tips: &[
            Tip::lines(
                "`print` writes values to the Lua console. While playing, open Debug in the top bar (or press F3) to read it.",
                "if game.interact then\n    print(\"score\", game.score)\nend",
            ),
            Tip::note(
                "Check loads every script and plays one test frame, so many mistakes show up before you play.",
            ),
            Tip::note(
                "When a script stops during play, every script pauses. Choose Edit script to come back here with the line marked.",
            ),
            Tip::note(
                "A script stops if it does too much work in one frame (50,000 steps). Each script holds up to 64 KiB of text.",
            ),
        ],
    },
];

/// Puts guide lines into a script and returns the character index just after them.
///
/// On a blank line they go at the text cursor `at`. After code they go on the next line, indented
/// to fit, one step deeper after a line that opens a block. Without a cursor they go at the top of
/// `update`, which is added when the script has none.
fn insert_snippet(text: &mut String, at: Option<usize>, snippet: &str, object: bool) -> usize {
    let snippet = snippet.trim_end_matches('\n');
    let byte = |text: &str, chars: usize| {
        text.char_indices()
            .nth(chars)
            .map_or(text.len(), |(b, _)| b)
    };
    let at = match at {
        Some(at) => byte(text, at),
        None => match text.find("function update") {
            Some(header) => header,
            None => {
                // No update yet, so add one around the lines.
                if !text.trim().is_empty() {
                    if !text.ends_with('\n') {
                        text.push('\n');
                    }
                    text.push('\n');
                }
                let head = if object {
                    "function update(dt, game, this)"
                } else {
                    "function update(dt, game)"
                };
                text.push_str(head);
                text.push('\n');
                text.push_str(&indented(snippet, "    ", true));
                let end = text.chars().count();
                text.push_str("\nend\n");
                return end;
            }
        },
    };
    let line_start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let line_end = text[at..].find('\n').map_or(text.len(), |n| at + n);
    let line = &text[line_start..line_end];
    let (at, insert) = if line.trim().is_empty() {
        let before = &text[line_start..at];
        if before.is_empty() {
            // At the start of a blank line: indent like the code above.
            let above = text[..line_start]
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("");
            (at, indented(snippet, &indent_after(above), true))
        } else {
            (at, indented(snippet, before, false))
        }
    } else {
        let lines = indented(snippet, &indent_after(line), true);
        (line_end, format!("\n{lines}"))
    };
    text.insert_str(at, &insert);
    text[..at + insert.len()].chars().count()
}

/// Indents every line of `snippet` but the first, which is indented only when `first` is set.
fn indented(snippet: &str, indent: &str, first: bool) -> String {
    snippet
        .lines()
        .enumerate()
        .map(|(i, l)| {
            if (i > 0 || first) && !l.is_empty() {
                format!("{indent}{l}")
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The indentation for lines that follow `line`: one step deeper after a line opening a block.
fn indent_after(line: &str) -> String {
    let lead: String = line.chars().take_while(|c| c.is_whitespace()).collect();
    let t = line.trim();
    let opens = t.starts_with("function ")
        || t.starts_with("local function ")
        || t.ends_with(" then")
        || t.ends_with(" do")
        || t == "do"
        || t == "else"
        || t == "repeat";
    if opens { lead + "    " } else { lead }
}

/// Why a guide example can't be inserted into the script being shown, if it can't.
fn blocked(tip: &Tip, target: Option<usize>, empty: bool) -> Option<&'static str> {
    if tip.object && target.is_none() {
        Some("This works only in an object's script. Choose an object above first.")
    } else if tip.whole && !empty {
        Some("This is a whole script. Empty the script to insert it, or copy it.")
    } else {
        None
    }
}

/// Puts a guide example into the script being shown, at the text cursor.
fn insert_tip(ctx: &Context, ed: &mut Editor, view: &mut View, tip: &Tip) {
    let target = ed.selected.only().filter(|_| ed.object_script);
    let at = TextEditState::load(ctx, editor_id(target))
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index);
    let text = source_mut(ed, target);
    let end = if tip.whole {
        *text = tip.code.into();
        0
    } else {
        insert_snippet(text, at, tip.code, target.is_some())
    };
    ed.diagnostic = None;
    view.reveal = Some((target, end));
}

/// The scripting guide: topics that open one at a time, each with short explanations and
/// examples to insert or copy. `alone` is set when it takes the code's place.
fn guide(ui: &mut Ui, ed: &mut Editor, view: &mut View, alone: bool) {
    let target = ed.selected.only().filter(|_| ed.object_script);
    let empty = source(ed, target).trim().is_empty();
    let size = body_size(ui);
    Frame::new()
        .fill(SURFACE)
        .corner_radius(14)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
                ui.painter().rect_filled(r, 9, CONTROL);
                lucide(ui.painter(), r.center(), BOOK, 16., WHITE);
                ui.add(
                    Label::new(
                        RichText::new("Scripting guide")
                            .color(WHITE)
                            .strong()
                            .size(size + 1.),
                    )
                    .selectable(false),
                );
                right(ui, |ui| {
                    let closed = if alone {
                        quiet_button(ui, ARROW_LEFT, "Back to code").clicked()
                    } else {
                        icon_action(ui, CLOSE, "Close the guide").clicked()
                    };
                    if closed {
                        view.guide = false;
                    }
                });
            });
            caption(
                ui,
                "Pick a topic. Insert puts an example where your text cursor is in the script.",
            );
            ui.add_space(2.);
            ScrollArea::vertical()
                .id_salt("lua-guide")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.;
                    for (t, topic) in TOPICS.iter().enumerate() {
                        let open = view.topic == Some(t);
                        let row = topic_row(ui, topic, open);
                        if row.clicked() {
                            view.topic = if open { None } else { Some(t) };
                            view.show_topic = !open;
                        } else if open && view.show_topic {
                            row.scroll_to_me(Some(Align::Min));
                            view.show_topic = false;
                        }
                        if open {
                            ui.add_space(4.);
                            for (k, tip) in topic.tips.iter().enumerate() {
                                tip_ui(
                                    ui,
                                    ed,
                                    view,
                                    (t, k),
                                    tip,
                                    blocked(tip, target, empty),
                                    alone,
                                );
                            }
                            ui.add_space(6.);
                        }
                    }
                });
        });
}

/// A topic's row: its icon, name and what it covers, with a chevron that shows if it is open.
fn topic_row(ui: &mut Ui, topic: &Topic, open: bool) -> Response {
    let size = body_size(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, open, topic.name));
    let hot = response.hovered() || response.has_focus();
    let p = ui.painter();
    if open || hot {
        p.rect_filled(rect, 10, if hot { HOVER } else { CONTROL });
    }
    if response.has_focus() {
        focus_ring(p, rect, 10.);
    }
    let tile = Rect::from_center_size(rect.left_center() + vec2(21., 0.), Vec2::splat(28.));
    p.rect_filled(tile, 9, if open || hot { ACTIVE } else { CONTROL });
    lucide(p, tile.center(), topic.icon, 15., WHITE);
    let x = tile.right() + 10.;
    p.text(
        pos2(x, rect.center().y - 1.),
        Align2::LEFT_BOTTOM,
        topic.name,
        FontId::proportional(size),
        WHITE,
    );
    p.text(
        pos2(x, rect.center().y + 1.),
        Align2::LEFT_TOP,
        topic.about,
        FontId::proportional(size - 2.),
        if open || hot { MUTED } else { GRAY },
    );
    lucide(
        p,
        rect.right_center() - vec2(16., 0.),
        if open { CHEVRON_DOWN } else { CHEVRON_RIGHT },
        14.,
        if hot { WHITE } else { GRAY },
    );
    response
}

/// Text with the names from scripts between backticks colored like code.
fn prose(text: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let words = FontId::proportional(size);
    let code = FontId::monospace(size - 1.);
    for (i, part) in text.split('`').enumerate() {
        if i % 2 == 0 {
            job.append(part, 0., TextFormat::simple(words.clone(), color));
        } else {
            for section in highlight(part, &code).sections {
                job.append(&part[section.byte_range.clone()], 0., section.format);
            }
        }
    }
    job
}

/// One idea of a topic: what it does, the Lua for it, and Insert and Copy.
fn tip_ui(
    ui: &mut Ui,
    ed: &mut Editor,
    view: &mut View,
    key: (usize, usize),
    tip: &Tip,
    blocked: Option<&str>,
    alone: bool,
) {
    let size = body_size(ui);
    ui.horizontal_top(|ui| {
        ui.add_space(6.);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.;
            if tip.code.is_empty() {
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(16., size + 2.), Sense::hover());
                    lucide(ui.painter(), r.center(), INFO, 13., GRAY);
                    ui.add(Label::new(prose(tip.text, size, MUTED)).wrap());
                });
                ui.add_space(4.);
                return;
            }
            ui.add(Label::new(prose(tip.text, size, MUTED)).wrap());
            let font = FontId::monospace((size - 1.).max(12.));
            Frame::new()
                .fill(FIELD)
                .corner_radius(8)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let job =
                        highlighted(ui.ctx(), tip.code.trim_end(), &font, ui.available_width());
                    ui.add(Label::new(job).wrap());
                });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                let tag = if tip.whole && tip.object {
                    Some((OBJECT_BOX, "Whole object script"))
                } else if tip.whole {
                    Some((SCROLL_TEXT, "Whole script"))
                } else if tip.object {
                    Some((OBJECT_BOX, "Object scripts only"))
                } else {
                    None
                };
                if let Some((icon, label)) = tag {
                    let (r, _) = ui.allocate_exact_size(vec2(18., 28.), Sense::hover());
                    lucide(ui.painter(), r.center(), icon, 13., GRAY);
                    ui.add(
                        Label::new(RichText::new(label).color(GRAY).size(size - 2.))
                            .selectable(false),
                    );
                }
                right(ui, |ui| {
                    let copied = view.copied.is_some_and(|(t, k, when)| {
                        (t, k) == key && ui.input(|i| i.time) - when < 1.5
                    });
                    if copied {
                        ui.ctx().request_repaint();
                    }
                    let (icon, words) = if copied {
                        (CHECK, "Copied")
                    } else {
                        (COPY, "Copy this example")
                    };
                    if icon_action(ui, icon, words).clicked() {
                        ui.ctx().copy_text(tip.code.to_owned());
                        view.copied = Some((key.0, key.1, ui.input(|i| i.time)));
                    }
                    let insert = ui
                        .add_enabled_ui(blocked.is_none(), |ui| {
                            quiet_button(ui, LIST_PLUS, "Insert")
                        })
                        .inner
                        .on_hover_text("Put this into your script, where your text cursor is");
                    let insert = match blocked {
                        Some(why) => insert.on_disabled_hover_text(why),
                        None => insert,
                    };
                    if insert.clicked() {
                        insert_tip(ui.ctx(), ed, view, tip);
                        if alone {
                            view.guide = false;
                        }
                    }
                });
            });
            ui.add_space(4.);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2 as At;

    const LARGE: Vec2 = vec2(1440., 900.);
    const SMALL: Vec2 = vec2(1000., 660.);

    /// Runs the script window for one frame on a screen of `size`.
    fn frame(ctx: &Context, ed: &mut Editor, size: Vec2, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| script_window(ctx, ed, 15.),
        )
    }

    /// Two quiet frames, so sizes settle, and the second one's output.
    fn settle(ctx: &Context, ed: &mut Editor, size: Vec2) -> FullOutput {
        frame(ctx, ed, size, vec![]);
        frame(ctx, ed, size, vec![])
    }

    /// Every place a piece of text was drawn, with the area it may be seen in.
    fn all(output: &FullOutput, label: &str) -> Vec<(Rect, Rect)> {
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => {
                    Some((Rect::from_min_size(t.pos, t.galley.size()), s.clip_rect))
                }
                _ => None,
            })
            .collect()
    }

    /// Where a piece of text was drawn, checking that it can be seen whole.
    fn find(output: &FullOutput, label: &str) -> Rect {
        let (rect, clip) = *all(output, label)
            .first()
            .unwrap_or_else(|| panic!("{label} isn't shown"));
        assert!(clip.contains_rect(rect), "{label} is cut off");
        rect
    }

    fn has(output: &FullOutput, label: &str) -> bool {
        !all(output, label).is_empty()
    }

    fn click(ctx: &Context, ed: &mut Editor, size: Vec2, pos: Pos2) {
        frame(ctx, ed, size, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                ctx,
                ed,
                size,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        // Move away, so the next click starts fresh.
        frame(ctx, ed, size, vec![Event::PointerGone]);
    }

    fn click_text(ctx: &Context, ed: &mut Editor, size: Vec2, label: &str) {
        let output = settle(ctx, ed, size);
        click(ctx, ed, size, find(&output, label).center());
    }

    /// A level with a player, an object called Gate and a pickup.
    fn level() -> Level {
        let mut level = Level::empty();
        level.objects.push(Object::new(Kind::Traveler, At::ZERO));
        let mut gate = Object::new(Kind::Sign, At::new(2., 0.));
        gate.name = "Gate".into();
        level.objects.push(gate);
        let mut star = Object::new(Kind::Spark, At::new(-2., 0.));
        star.name = "Star".into();
        level.objects.push(star);
        level
    }

    fn editor(level: Level) -> (Context, Editor) {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(level, None);
        ed.scripting = true;
        (ctx, ed)
    }

    fn cursor(ctx: &Context, ed: &Editor) -> Option<usize> {
        let target = ed.selected.only().filter(|_| ed.object_script);
        TextEditState::load(ctx, editor_id(target))
            .and_then(|s| s.cursor.char_range())
            .map(|r| r.primary.index)
    }

    #[test]
    fn guide_examples_are_lua_that_runs() {
        for topic in TOPICS {
            for tip in topic.tips.iter().filter(|t| !t.code.is_empty()) {
                let mut level = level();
                let script = if tip.object {
                    &mut level.objects[2].script
                } else {
                    &mut level.script
                };
                if tip.whole {
                    *script = tip.code.into();
                } else {
                    insert_snippet(script, None, tip.code, tip.object);
                }
                let mut game = Play::start(&level).unwrap();
                game.phase = crate::screens::Phase::Hud;
                for busy in [false, true] {
                    if busy {
                        game.score = 3;
                        game.button = Some("Hint".into());
                    }
                    game.update(
                        &level,
                        script::Input {
                            dt: 1. / 60.,
                            dir: At::X * f32::from(u8::from(busy)),
                            sprint: busy,
                            space: busy,
                            interact: busy,
                        },
                    );
                    assert_eq!(game.script_error, None, "{}", tip.code);
                }
            }
        }
    }

    #[test]
    fn snippets_go_where_the_cursor_is_and_fit_the_indentation() {
        // An empty script gets an update around the lines.
        let mut text = String::new();
        let end = insert_snippet(&mut text, None, "game.speed = 2", false);
        assert_eq!(text, "function update(dt, game)\n    game.speed = 2\nend\n");
        assert_eq!(
            &text[..end],
            "function update(dt, game)\n    game.speed = 2"
        );
        let mut text = String::new();
        insert_snippet(&mut text, None, "this.hidden = true", true);
        assert!(text.starts_with("function update(dt, game, this)\n    this.hidden"));
        // Without a cursor, lines go at the top of update.
        let mut text = "local n = 0\nfunction update(dt, game)\n    n = n + 1\nend\n".to_owned();
        insert_snippet(&mut text, None, "if game.space then\n    n = 0\nend", false);
        assert_eq!(
            text,
            "local n = 0\nfunction update(dt, game)\n    if game.space then\n        n = 0\n    end\n    n = n + 1\nend\n"
        );
        // After code, they go on the next line, one step deeper after a line that opens a block.
        let mut text =
            "function update(dt, game)\n    if game.space then\n    end\nend\n".to_owned();
        let at = text.find("then").unwrap();
        insert_snippet(&mut text, Some(at), "game.speed = 3", false);
        assert!(
            text.contains("then\n        game.speed = 3\n    end"),
            "{text}"
        );
        // On a blank indented line, they go right at the cursor.
        let mut text = "function update(dt, game)\n    \nend\n".to_owned();
        insert_snippet(&mut text, Some(30), "game.lift = 1", false);
        assert_eq!(text, "function update(dt, game)\n    game.lift = 1\nend\n");
    }

    #[test]
    fn inserting_an_example_from_the_guide() {
        let mut level = level();
        level.script = "function update(dt, game)\nend\n".into();
        let (ctx, mut ed) = editor(level);
        click_text(&ctx, &mut ed, LARGE, "Guide");
        let output = settle(&ctx, &mut ed, LARGE);
        // Every topic can be seen at a glance before one is opened.
        for topic in TOPICS {
            find(&output, topic.name);
            find(&output, topic.about);
        }
        assert!(!has(&output, "Insert"));
        click_text(&ctx, &mut ed, LARGE, "The player");
        let output = settle(&ctx, &mut ed, LARGE);
        let insert = all(&output, "Insert")[0].0;
        click(&ctx, &mut ed, LARGE, insert.center());
        assert_eq!(
            ed.level.script,
            "function update(dt, game)\n    game.speed = 2\nend\n"
        );
        // The text cursor waits just after the new line, ready for more.
        settle(&ctx, &mut ed, LARGE);
        assert_eq!(
            cursor(&ctx, &ed),
            ed.level.script.find("2\n").map(|n| n + 1)
        );
        // Clicking an open topic closes it.
        click_text(&ctx, &mut ed, LARGE, "The player");
        let output = settle(&ctx, &mut ed, LARGE);
        assert!(!has(&output, "Insert"));
        // An example for object scripts can't go into the level's script.
        click_text(&ctx, &mut ed, LARGE, "Objects");
        let output = settle(&ctx, &mut ed, LARGE);
        // Scroll down to the end of the topic.
        let over = find(&output, "Scripting guide").center() + vec2(0., 300.);
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -2000.),
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut ed, LARGE, vec![Event::PointerMoved(over), wheel]);
        for _ in 0..60 {
            frame(&ctx, &mut ed, LARGE, vec![]);
        }
        let output = settle(&ctx, &mut ed, LARGE);
        let shown = all(&output, "Insert").len();
        let tips = TOPICS[3].tips.iter().filter(|t| !t.code.is_empty()).count();
        let tip = TOPICS[3].tips.iter().position(|t| t.object).unwrap() + shown - tips;
        let before = ed.level.script.clone();
        click(&ctx, &mut ed, LARGE, all(&output, "Insert")[tip].0.center());
        assert_eq!(ed.level.script, before);
        // It can once an object is chosen.
        ed.selected.set(Some(2));
        ed.object_script = true;
        let output = settle(&ctx, &mut ed, LARGE);
        click(&ctx, &mut ed, LARGE, all(&output, "Insert")[tip].0.center());
        assert!(
            ed.level.objects[2]
                .script
                .contains("    this.tint = {255, 180, 90}")
        );
    }

    #[test]
    fn guide_examples_fit_without_wrapping() {
        // Every text size the settings allow.
        for body in [12., 14., 16.] {
            let (ctx, mut ed) = editor(level());
            ctx.style_mut(|s| {
                for (text, id) in &mut s.text_styles {
                    if matches!(text, TextStyle::Body | TextStyle::Button) {
                        id.size = body;
                    }
                }
            });
            for (t, topic) in TOPICS.iter().enumerate() {
                // The guide as beside the code, tall enough to show a whole topic.
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 3000.))),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            let width = roomy(ctx, GUIDE_WIDTH);
                            ui.allocate_ui(vec2(width, 2900.), |ui| {
                                ui.set_width(width);
                                let mut view = View {
                                    guide: true,
                                    topic: Some(t),
                                    ..Default::default()
                                };
                                guide(ui, &mut ed, &mut view, false);
                            });
                        });
                    },
                );
                for tip in topic.tips.iter().filter(|t| !t.code.is_empty()) {
                    let code = tip.code.trim_end();
                    let rows = output
                        .shapes
                        .iter()
                        .find_map(|s| match &s.shape {
                            Shape::Text(t) if t.galley.text() == code => Some(t.galley.rows.len()),
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("{code} isn't shown"));
                    assert_eq!(rows, code.lines().count(), "{code} wraps at {body} pt");
                }
            }
        }
    }

    #[test]
    fn an_empty_script_offers_the_example() {
        let (ctx, mut ed) = editor(level());
        let output = settle(&ctx, &mut ed, LARGE);
        find(&output, "This level has no script yet");
        let example = all(&output, "Insert example");
        // The toolbar's and the welcome's.
        assert_eq!(example.len(), 2);
        click(&ctx, &mut ed, LARGE, example[1].0.center());
        assert_eq!(ed.level.script, script::EXAMPLE);
        let output = settle(&ctx, &mut ed, LARGE);
        assert!(!has(&output, "This level has no script yet"));
        // An object's script starts from the object example.
        ed.selected.set(Some(2));
        click_text(&ctx, &mut ed, LARGE, "Star");
        assert!(ed.object_script);
        let output = settle(&ctx, &mut ed, LARGE);
        find(&output, "Star has no script yet");
        click(
            &ctx,
            &mut ed,
            LARGE,
            all(&output, "Insert example")[1].0.center(),
        );
        assert_eq!(ed.level.objects[2].script, script::OBJECT_EXAMPLE);
        // Choosing an object with nothing selected explains how.
        ed.selected.set(None);
        settle(&ctx, &mut ed, LARGE);
        assert!(!ed.object_script);
        click_text(&ctx, &mut ed, LARGE, "An object");
        let output = settle(&ctx, &mut ed, LARGE);
        find(
            &output,
            "To give one object its own script, select it in the scene or in Objects first.",
        );
    }

    #[test]
    fn problems_are_read_from_lua_errors() {
        let mut level = level();
        level.script =
            "function update(dt, game)\n    local gate = game.objects.Gat\n    gate.x = 1\nend\n"
                .into();
        let found = problem(&script::check(&level)).unwrap();
        assert_eq!(found.object, None);
        assert_eq!(found.line, Some(3));
        assert_eq!(found.message, "attempt to index a nil value (local 'gate')");
        assert!(found.hint.unwrap().starts_with("`gate` is nil"));
        level.script.clear();
        level.objects[2].script =
            "function update(dt, game, this)\n    if this.taken\n    end\nend".into();
        let found = problem(&script::check(&level)).unwrap();
        assert_eq!(found.object, Some(2));
        assert_eq!(found.line, Some(3));
        assert!(found.hint.unwrap().contains("then"));
        level.objects[2].script = "function update(dt, game, this)\n".into();
        let found = problem(&script::check(&level)).unwrap();
        assert_eq!(
            found.hint.unwrap(),
            "An `end` is missing. The `function` that starts on line 1 needs its own `end`."
        );
        level.objects[2].script = "local x = 1".into();
        let found = problem(&script::check(&level)).unwrap();
        assert_eq!((found.object, found.line), (Some(2), None));
        assert_eq!(found.message, "Define function update(dt, game)");
        assert_eq!(problem("Ready to play"), None);
    }

    #[test]
    fn a_problem_shows_its_line_in_plain_words() {
        let mut level = level();
        level.objects[2].script =
            "function update(dt, game, this)\n    this.y = 0.5\n    this.name = \"Moon\"\nend\n"
                .into();
        let (ctx, mut ed) = editor(level);
        click_text(&ctx, &mut ed, LARGE, "Check all");
        // Check opens the script with the problem.
        assert_eq!(ed.selected.only(), Some(2));
        assert!(ed.object_script);
        let output = settle(&ctx, &mut ed, LARGE);
        find(&output, "Problem on line 3");
        find(&output, "In the script of Star");
        find(
            &output,
            "Scripts can change only x, y, z, tint and hidden of an object.",
        );
        find(&output, "Lua says: Unknown or read-only object field name");
        // The line is marked beside the code.
        let marked = output.shapes.iter().any(|s| {
            matches!(&s.shape, Shape::Text(t)
                if t.galley.text() == "3" && t.fallback_color == Color32::LIGHT_RED)
        });
        assert!(marked, "line 3 isn't marked");
        click_text(&ctx, &mut ed, LARGE, "Go to line");
        let start = ed.level.objects[2].script.find("this.name").unwrap();
        assert_eq!(cursor(&ctx, &ed), Some(start));
        let output = settle(&ctx, &mut ed, LARGE);
        find(&output, "Line 3, column 5");
        // From the level script, the same problem offers to open the object's script.
        ed.object_script = false;
        let output = settle(&ctx, &mut ed, LARGE);
        assert!(!has(&output, "Go to line"));
        // Line 3 moves down, to show that the cursor goes there again.
        ed.level.objects[2].script.insert(0, '\n');
        click_text(&ctx, &mut ed, LARGE, "Open script");
        settle(&ctx, &mut ed, LARGE);
        assert!(ed.object_script);
        let line = line_start(&ed.level.objects[2].script, 3);
        assert_ne!(line, start);
        assert_eq!(cursor(&ctx, &ed), Some(line));
        // Editing the script clears the problem.
        frame(&ctx, &mut ed, LARGE, vec![Event::Text("-".into())]);
        assert_eq!(ed.diagnostic, None);
        let output = settle(&ctx, &mut ed, LARGE);
        assert!(!has(&output, "Problem on line 3"));
        // A clean check says so.
        ed.level.objects[2].script = script::OBJECT_EXAMPLE.into();
        click_text(&ctx, &mut ed, LARGE, "Check all");
        let output = settle(&ctx, &mut ed, LARGE);
        find(&output, "Ready to play");
    }

    #[test]
    fn the_window_shrinks_with_the_screen() {
        let mut level = level();
        level.script = script::EXAMPLE.repeat(4);
        let (ctx, mut ed) = editor(level);
        click_text(&ctx, &mut ed, LARGE, "Guide");
        let lines = format!("{} lines", ed.level.script.split('\n').count());
        for size in [LARGE, SMALL] {
            let output = settle(&ctx, &mut ed, size);
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            for label in [&lines, "Scripting guide"] {
                assert!(
                    screen.contains_rect(find(&output, label)),
                    "{label} at {size:?}"
                );
            }
        }
    }

    #[test]
    fn the_window_fits_small_and_large_screens() {
        let mut level = level();
        level.script = script::EXAMPLE.repeat(4);
        level
            .script
            .push_str("function update(dt, game)\n    game.nope()\nend\n");
        for size in [LARGE, SMALL] {
            let (ctx, mut ed) = editor(level.clone());
            ed.diagnostic = Some(script::check(&ed.level));
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            for guide in [false, true] {
                if guide {
                    click_text(&ctx, &mut ed, size, "Guide");
                    click_text(&ctx, &mut ed, size, "Objects");
                }
                let output = settle(&ctx, &mut ed, size);
                let lines = format!("{} lines", ed.level.script.split('\n').count());
                for label in ["Scripts · Lua", "Level", "Check all", "Go to line", &lines] {
                    let rect = find(&output, label);
                    assert!(
                        screen.contains_rect(rect),
                        "{label} is off screen at {size:?}"
                    );
                }
                if guide {
                    let rect = find(&output, "Scripting guide");
                    assert!(
                        screen.contains_rect(rect),
                        "the guide is off screen at {size:?}"
                    );
                    // The code keeps room beside the guide.
                    let code = find(&output, "Check all");
                    assert!(rect.left() - code.left() >= CODE_MIN, "{size:?}");
                }
            }
        }
    }

    #[test]
    fn lua_is_colored_by_kind() {
        let font = FontId::monospace(14.);
        let job = highlight("local n = game.score -- \"note\"\nprint(\"hi\", 2)", &font);
        let color = |word: &str| {
            let at = job.text.find(word).unwrap();
            job.sections
                .iter()
                .find(|s| s.byte_range.contains(&at))
                .unwrap()
                .format
                .color
        };
        assert_eq!(color("local"), KEYWORD);
        assert_eq!(color("game"), API);
        assert_eq!(color("score"), INK);
        assert_eq!(color("note"), GRAY);
        assert_eq!(color("hi"), TEXT);
        assert_eq!(color("2"), NUMBER);
        assert_eq!(
            job.text,
            "local n = game.score -- \"note\"\nprint(\"hi\", 2)"
        );
        // Guide text colors only the names between backticks.
        let job = prose("Set `game.speed` to `2`.", 14., MUTED);
        assert_eq!(job.text, "Set game.speed to 2.");
        let colors: Vec<_> = job.sections.iter().map(|s| s.format.color).collect();
        assert_eq!(colors, [MUTED, API, INK, MUTED, NUMBER, MUTED]);
    }
}
