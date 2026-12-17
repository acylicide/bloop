//! Level UI: the designer for the game's own screens. Start shows before play, the HUD on top of
//! the game while playing and End once the level is finished. Each screen is a stack of layers
//! (text, boxes and buttons) edited in the left panel, the inspector on the right and directly
//! in the preview.
use super::*;
use crate::screens::{Click, Designer, Element, Layer, Phase, Screen};

/// The accent of the preview overlay: the selection outline, its handles and its name tag.
const GOLD: Color32 = Color32::from_rgb(255, 217, 145);

/// Width of the Level UI screens and layers panel, room for Start, HUD and End with their icons.
pub(super) const SCREENS_WIDTH: f32 = 264.;
/// Width of the layer inspector on the right.
const INSPECTOR_WIDTH: f32 = 288.;
/// The most layers one screen can hold, the same limit the level file allows.
const MAX_LAYERS: usize = 64;
/// Space kept between a layer and the edge of the screen when lining it up with that edge, in
/// percent of the screen.
const EDGE: f32 = 3.;
/// How close to the middle of the screen, in percent, a dragged layer snaps to it.
const SNAP: f32 = 1.;

/// The values a text can show, filled in while playing: the code, a friendly name and what it is.
const LIVE: [(&str, &str, &str); 4] = [
    (
        "{level}",
        "Level name",
        "Adds {level}: the name of the level.",
    ),
    (
        "{score}",
        "Pickups found",
        "Adds {score}: how many pickups the player has found so far.",
    ),
    (
        "{total}",
        "All pickups",
        "Adds {total}: how many pickups the level has in all.",
    ),
    (
        "{message}",
        "Messages",
        "Adds {message}: hints near objects, pickup notes and messages from your script.",
    ),
];

fn kind_icon(kind: Element) -> char {
    match kind {
        Element::Text => TEXT,
        Element::Panel => RECTANGLE,
        Element::Button => BUTTON,
    }
}

/// The name people see for a kind of layer. A panel is called a box, so it isn't confused with
/// the editor's own panels.
fn kind_name(kind: Element) -> &'static str {
    match kind {
        Element::Text => "Text",
        Element::Panel => "Box",
        Element::Button => "Button",
    }
}

fn kind_about(kind: Element) -> &'static str {
    match kind {
        Element::Text => "Words on the screen, such as a title or the score.",
        Element::Panel => "A colored box. Put it behind text to make the text easier to read.",
        Element::Button => "A box with words that players click to do something.",
    }
}

fn screen_icon(phase: Phase) -> char {
    match phase {
        Phase::Start => SCREEN_START,
        Phase::Hud => SCREEN_HUD,
        Phase::End => SCREEN_END,
    }
}

fn screen_title(phase: Phase) -> &'static str {
    match phase {
        Phase::Start => "Start screen",
        Phase::Hud => "HUD, while playing",
        Phase::End => "End screen",
    }
}

fn screen_about(phase: Phase) -> &'static str {
    match phase {
        Phase::Start => "Shows before play begins. Players click a button or press Enter to start.",
        Phase::Hud => "Shows on top of the game while playing, for the score, hints and buttons.",
        Phase::End => {
            "Shows when the level is finished: every pickup found, or your script ends it."
        }
    }
}

/// What turning a screen off does, for the help of Show in game.
fn screen_off(phase: Phase) -> &'static str {
    match phase {
        Phase::Start => "When it is off, the game skips this screen and starts right away.",
        Phase::Hud => "When it is off, the game shows its own simple hints and messages instead.",
        Phase::End => "When it is off, play simply carries on after the level is finished.",
    }
}

/// The click actions a button can have on each screen.
fn actions(phase: Phase) -> &'static [Click] {
    match phase {
        Phase::Start => &[Click::Default],
        Phase::Hud => &[Click::Default, Click::Restart, Click::Title, Click::Script],
        Phase::End => &[Click::Default, Click::Title],
    }
}

fn click_icon(click: Click, phase: Phase) -> char {
    match click {
        Click::Default => match phase {
            Phase::Start => SCREEN_START,
            Phase::Hud => FLAG,
            Phase::End => REPEAT,
        },
        Click::Restart => RESET,
        Click::Title => HOME,
        Click::Script => CODE,
    }
}

fn click_about(click: Click, phase: Phase) -> &'static str {
    match click {
        Click::Default => match phase {
            Phase::Start => "Closes this screen and starts the game.",
            Phase::Hud => {
                "Ends the level right away, as if every pickup was found. The End screen \
                 shows if it is on."
            }
            Phase::End => "Plays the level again from the beginning, without the Start screen.",
        },
        Click::Restart => "Starts the level over from the beginning, without the Start screen.",
        Click::Title => "Starts over from the Start screen, if it is on.",
        Click::Script => {
            "Tells your script the button was clicked. For one frame, game.button holds the \
             button's words."
        }
    }
}

/// The name of a layer in the list: the first line of its words, or its kind.
fn layer_name(l: &Layer) -> String {
    let words = l.text.lines().map(str::trim).find(|line| !line.is_empty());
    match (l.kind, words) {
        (Element::Panel, _) => kind_name(l.kind).to_owned(),
        (_, Some(words)) => words.to_owned(),
        (_, None) => format!("{} with no words", kind_name(l.kind)),
    }
}

/// A change to the layers of a screen, from the list, its menus or the inspector.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edit {
    Select(usize),
    Add(Element),
    ToggleHidden(usize),
    Forward(usize),
    Backward(usize),
    Duplicate(usize),
    Delete(usize),
}

fn apply(screen: &mut Screen, d: &mut Designer, edit: Edit) {
    let n = screen.layers.len();
    match edit {
        Edit::Select(i) => d.selected = i,
        Edit::Add(kind) if n < MAX_LAYERS => {
            screen.layers.push(Layer::new(kind, d.phase));
            d.selected = n;
            // A screen someone adds to is one they want to see in the game.
            screen.enabled = true;
        }
        Edit::ToggleHidden(i) if i < n => screen.layers[i].hidden ^= true,
        Edit::Forward(i) if i + 1 < n => {
            screen.layers.swap(i, i + 1);
            d.selected = i + 1;
        }
        Edit::Backward(i) if i > 0 && i < n => {
            screen.layers.swap(i, i - 1);
            d.selected = i - 1;
        }
        Edit::Duplicate(i) if i < n && n < MAX_LAYERS => {
            let mut copy = screen.layers[i].clone();
            // A little lower, so both can be seen.
            copy.center[1] = (copy.center[1] + 6.).min(96.);
            screen.layers.insert(i + 1, copy);
            d.selected = i + 1;
        }
        Edit::Delete(i) if i < n => {
            screen.layers.remove(i);
            d.selected = i.min(n.saturating_sub(2));
        }
        _ => {}
    }
}

pub(super) fn panels(ctx: &Context, ed: &mut Editor) {
    let d = &mut ed.designer;
    let screens = &mut ed.level.screens;
    SidePanel::left("screen_layers")
        .exact_width(roomy(ctx, SCREENS_WIDTH))
        .resizable(false)
        .frame(bar(PANEL, 14, 14))
        .show(ctx, |ui| screens_panel(ui, d, &mut screens.0));
    let screen = &mut screens.0[d.phase as usize];
    d.selected = d.selected.min(screen.layers.len().saturating_sub(1));
    SidePanel::right("screen_inspector")
        .exact_width(roomy(ctx, INSPECTOR_WIDTH))
        .resizable(false)
        .frame(bar(PANEL, 14, 14))
        .show(ctx, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| inspector(ui, d, screen));
        });
    TopBottomPanel::top("screen_bar")
        .exact_height(44.)
        .frame(bar(BAR, 14, 0))
        .show(ctx, |ui| screen_bar(ui, d, screen));
}

/// A panel title: an icon and a name, a little larger than body text.
fn panel_title(ui: &mut Ui, icon: char, label: &str, help: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.), Sense::hover());
        lucide(ui.painter(), r.center(), icon, 18., WHITE);
        ui.label(
            RichText::new(label)
                .color(WHITE)
                .size(TextStyle::Body.resolve(ui.style()).size + 2.)
                .strong(),
        );
        if !help.is_empty() {
            help_icon(ui, help);
        }
    });
}

/// A small name over a part of a panel, like the name of a field.
fn part_name(ui: &mut Ui, label: &str, help: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        ui.add(
            Label::new(RichText::new(label).color(WHITE).strong())
                .selectable(false)
                .truncate(),
        );
        if !help.is_empty() {
            help_icon(ui, help);
        }
    });
}

/// The left panel: what Level UI is, the screen to design, its settings and its layers.
fn screens_panel(ui: &mut Ui, d: &mut Designer, screens: &mut [Screen; 3]) {
    panel_title(
        ui,
        LEVEL_UI,
        "Level UI",
        "Design the screens players see before, during and after the game.",
    );
    ui.add_space(6.);
    let choices: Vec<_> = Phase::ALL
        .iter()
        .map(|&phase| (phase.label(), screen_icon(phase)))
        .collect();
    if let Some(i) = segments(
        ui,
        "screen",
        &choices,
        Phase::ALL.iter().position(|&p| p == d.phase),
    ) && Phase::ALL[i] != d.phase
    {
        d.phase = Phase::ALL[i];
        d.selected = 0;
    }
    ui.add_space(8.);
    let phase = d.phase;
    let screen = &mut screens[phase as usize];
    let card = Section::new(screen_icon(phase), screen_title(phase))
        .caption(screen_about(phase))
        .action(RESET, "Start over from the ready-made layout")
        .show(ui, |ui| {
            switch(ui, &mut screen.enabled, "Show in game", screen_off(phase));
            field_stack(
                ui,
                "Darken the game",
                "How much the game behind this screen is darkened, so its words are easier to \
                 read.",
                |ui| percent_slider(ui, &mut screen.dim, "Darken the game"),
            );
        });
    if card.clicked(RESET) {
        *screen = Screen::template(phase);
        screen.enabled = true;
        d.selected = 0;
    }
    ui.add_space(12.);
    ui.horizontal(|ui| {
        ui.set_min_height(24.);
        part_name(
            ui,
            "Layers",
            "The pieces this screen is made of. Layers higher in the list are drawn on top of \
             the ones below them.",
        );
        right(ui, |ui| {
            ui.add(
                Label::new(RichText::new(screen.layers.len().to_string()).color(GRAY))
                    .selectable(false),
            )
        });
    });
    let mut edits = Vec::new();
    // Leave room for the Add buttons under the list.
    let add_height = 20. + 62. + 12.;
    if screen.layers.is_empty() {
        ui.add_space(4.);
        cute::mascot_says(
            ui,
            "This screen is empty",
            "Add text, a box or a button below, or bring back the ready-made layout with the \
             arrow above.",
            true,
        );
        ui.add_space(8.);
    } else {
        ScrollArea::vertical()
            .id_salt(("layers", phase as usize))
            .max_height((ui.available_height() - add_height).max(ROW * 2.))
            .auto_shrink([false, true])
            .show(ui, |ui| layer_list(ui, d, screen, &mut edits));
        ui.add_space(8.);
    }
    part_name(ui, "Add to this screen", "");
    ui.add_space(2.);
    ui.add_enabled_ui(screen.layers.len() < MAX_LAYERS, |ui| {
        if let Some(kind) = add_buttons(ui) {
            edits.push(Edit::Add(kind));
        }
    })
    .response
    .on_disabled_hover_text("A screen can hold up to 64 layers.");
    for edit in edits {
        apply(screen, d, edit);
    }
}

/// The layers of a screen, the top one first, each with its kind, a show or hide eye and a
/// menu of more options.
fn layer_list(ui: &mut Ui, d: &Designer, screen: &Screen, edits: &mut Vec<Edit>) {
    ui.spacing_mut().item_spacing.y = 2.;
    let n = screen.layers.len();
    for i in (0..n).rev() {
        let l = &screen.layers[i];
        let (eye, tip) = if l.hidden {
            (EYE_OFF, "Show this layer")
        } else {
            (EYE, "Hide this layer")
        };
        // The crossed-out eye already says a layer is hidden, and the name keeps its room.
        let (row, action) = list_row(
            ui,
            kind_icon(l.kind),
            &layer_name(l),
            d.selected == i,
            "",
            &[(eye, tip), (MORE, "More options")],
        );
        let row = row.on_hover_text(kind_name(l.kind));
        let open = action == Some(MORE) || row.secondary_clicked();
        // Opening a layer's menu selects it too, so the preview shows which one it acts on.
        if row.clicked() || open {
            edits.push(Edit::Select(i));
        }
        if action == Some(eye) {
            edits.push(Edit::ToggleHidden(i));
        }
        Popup::menu(&row)
            .open_memory(open.then_some(SetOpenCommand::Toggle))
            .align(RectAlign::BOTTOM_END)
            .show(|ui| {
                if let Some(edit) = layer_menu(ui, i, n) {
                    edits.push(edit);
                }
            });
    }
}

/// The menu of a layer's row: order, duplicate and delete.
fn layer_menu(ui: &mut Ui, i: usize, n: usize) -> Option<Edit> {
    ui.set_min_width(200.);
    let mut edit = None;
    for (icon, label, tip, enabled, what) in [
        (
            BRING_FRONT,
            "Bring forward",
            "Draw it on top of the layer above it",
            i + 1 < n,
            Edit::Forward(i),
        ),
        (
            SEND_BACK,
            "Send backward",
            "Draw it under the layer below it",
            i > 0,
            Edit::Backward(i),
        ),
        (
            COPY_PLUS,
            "Duplicate",
            "Add a copy just below it on the screen",
            n < MAX_LAYERS,
            Edit::Duplicate(i),
        ),
    ] {
        if menu_item(ui, icon, label, enabled, false)
            .on_hover_text(tip)
            .clicked()
        {
            edit = Some(what);
        }
    }
    ui.separator();
    if menu_item(ui, TRASH, "Delete", true, true).clicked() {
        edit = Some(Edit::Delete(i));
    }
    if edit.is_some() {
        ui.close();
    }
    edit
}

/// An entry of a menu with an icon before its name. Actions that delete are red.
fn menu_item(ui: &mut Ui, icon: char, label: &str, enabled: bool, danger: bool) -> Response {
    let glyph = ui.id().with(("menu_item", label));
    let ink = if !enabled {
        GRAY
    } else if danger {
        Color32::LIGHT_RED
    } else {
        WHITE
    };
    let button = ui
        .add_enabled_ui(enabled, |ui| {
            ui.spacing_mut().icon_spacing = 10.;
            Button::new((
                Atom::custom(glyph, Vec2::splat(16.)),
                RichText::new(label).color(ink),
            ))
            .min_size(vec2(0., 30.))
            .atom_ui(ui)
        })
        .inner;
    if let Some(rect) = button.rect(glyph) {
        lucide(ui.painter(), rect.center(), icon, 15., ink);
    }
    button.response
}

/// Three big buttons that add a text, a box or a button, each with its icon over its name.
fn add_buttons(ui: &mut Ui) -> Option<Element> {
    let mut added = None;
    ui.horizontal(|ui| {
        let gap = 6.;
        ui.spacing_mut().item_spacing.x = gap;
        let width = (ui.available_width() - 2. * gap) / 3.;
        let enabled = ui.is_enabled();
        for kind in [Element::Text, Element::Panel, Element::Button] {
            let (rect, response) = ui.allocate_exact_size(vec2(width, 62.), Sense::click());
            let name = format!("Add {}", kind_name(kind).to_lowercase());
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &name));
            let hot = enabled && (response.hovered() || response.has_focus());
            let p = ui.painter();
            let fill = if enabled && response.is_pointer_button_down_on() {
                ACTIVE
            } else if hot {
                HOVER
            } else {
                CONTROL
            };
            p.rect_filled(rect, 12, fill);
            if response.has_focus() {
                focus_ring(p, rect, 12.);
            }
            let ink = if !enabled {
                GRAY
            } else if hot {
                WHITE
            } else {
                MUTED
            };
            lucide(p, rect.center() - vec2(0., 10.), kind_icon(kind), 18., ink);
            p.text(
                rect.center() + vec2(0., 13.),
                Align2::CENTER_CENTER,
                kind_name(kind),
                TextStyle::Body.resolve(ui.style()),
                if enabled { WHITE } else { GRAY },
            );
            if response
                .on_hover_text(kind_about(kind))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                added = Some(kind);
            }
        }
    });
    added
}

/// A slider from 0 to 100% for a value stored from 0 to 255, such as an opacity.
fn percent_slider(ui: &mut Ui, value: &mut u8, label: &str) -> Response {
    let mut percent = (f32::from(*value) / 2.55).round() as i32;
    let response = ui.add(
        SliderField::new(&mut percent, 0..=100)
            .suffix("%")
            .label(label),
    );
    if response.changed() {
        *value = (percent.clamp(0, 100) as f32 * 2.55).round() as u8;
    }
    response
}

/// The right panel: everything about the selected layer, in sections.
fn inspector(ui: &mut Ui, d: &mut Designer, screen: &mut Screen) {
    let phase = d.phase;
    let i = d.selected;
    let n = screen.layers.len();
    let Some(l) = screen.layers.get_mut(i) else {
        ui.add_space(24.);
        cute::mascot_says(
            ui,
            "Nothing to edit yet",
            "Add a layer on the left, then click it to change it here.",
            true,
        );
        return;
    };
    let mut edit = None;
    if l.hidden {
        let shown = ui
            .horizontal(|ui| {
                ui.set_min_height(BOX);
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                lucide(ui.painter(), r.center(), EYE_OFF, 15., GOLD);
                ui.add(
                    Label::new(RichText::new("Hidden from players").color(GOLD)).selectable(false),
                );
                right(ui, |ui| quiet_button(ui, EYE, "Show").clicked())
            })
            .inner;
        if shown {
            edit = Some(Edit::ToggleHidden(i));
        }
        ui.add_space(4.);
    }
    let kind = l.kind;
    let main = Section::new(kind_icon(kind), kind_name(kind))
        .caption(kind_about(kind))
        .action(COPY_PLUS, "Duplicate this layer")
        .action(TRASH, "Delete this layer")
        .show(ui, |ui| match kind {
            Element::Panel => {
                fill_fields(ui, l, "Color");
            }
            _ => words(ui, l),
        });
    if main.clicked(COPY_PLUS) && n < MAX_LAYERS {
        edit = Some(Edit::Duplicate(i));
    }
    if main.clicked(TRASH) {
        edit = Some(Edit::Delete(i));
    }
    if kind == Element::Button {
        ui.add_space(8.);
        let about = if actions(phase).len() == 1 {
            "On the Start screen, buttons always start the game."
        } else {
            click_about(l.click, phase)
        };
        Section::new(CLICK, "When clicked")
            .help("What happens when a player clicks this button while playing.")
            .caption(about)
            .show(ui, |ui| click_choice(ui, l, phase));
    }
    if kind != Element::Panel {
        ui.add_space(8.);
        Section::new(SWATCHES, "Look").show(ui, |ui| {
            field_row(ui, "Text color", "", |ui| {
                color_field(ui, &mut l.ink, "The color of the words.")
            });
            field_stack(
                ui,
                "Text size",
                "How big the letters are. They grow and shrink with the game window.",
                |ui| {
                    ui.add(
                        SliderField::new(&mut l.font, 10. ..=120.)
                            .decimals(0)
                            .label("Text size"),
                    )
                },
            );
            if kind == Element::Button {
                fill_fields(ui, l, "Button color");
            }
        });
    }
    ui.add_space(8.);
    Section::new(MOVE, "Position and size")
        .help(
            "Measured in percent of the game screen, so the layout fits any window. \
             0% is the left or top edge, 100% the right or bottom edge.\n\n\
             Tip: drag a layer in the preview to move it, or drag a corner to resize it.",
        )
        .show(ui, |ui| {
            field_stack(
                ui,
                "Position",
                "Where the middle of the layer is: X from the left edge, Y from the top.",
                |ui| pair(ui, &mut l.center, ["X", "Y"], 0.),
            );
            field_stack(ui, "Size", "The layer's width and height.", |ui| {
                pair(ui, &mut l.size, ["W", "H"], 3.)
            });
            field_stack(
                ui,
                "Line up",
                "Moves the layer to an edge or to the middle of the screen.",
                |ui| line_up(ui, l),
            );
        });
    if let Some(edit) = edit {
        apply(screen, d, edit);
    }
}

/// The words of a text or button and the live values it can show.
fn words(ui: &mut Ui, l: &mut Layer) {
    let id = ui.id().with("layer words");
    field_stack(ui, "Words", "", |ui| {
        text_area(
            ui,
            TextEdit::multiline(&mut l.text)
                .id(id)
                .hint_text("Type what it should say")
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .char_limit(256),
        )
    });
    field_stack(
        ui,
        "Add a live value",
        "The game fills these in while playing. In the box above they look like {score}.",
        |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4., 4.);
                for (code, name, tip) in LIVE {
                    if chip(ui, name).on_hover_text(tip).clicked() {
                        insert_live(ui.ctx(), id, &mut l.text, code);
                    }
                }
            });
        },
    );
}

/// A small rounded button with a plus, for adding a live value to a text.
fn chip(ui: &mut Ui, label: &str) -> Response {
    let glyph = ui.id().with(("chip", label));
    let size = TextStyle::Body.resolve(ui.style()).size - 1.;
    let button = Button::new((
        Atom::custom(glyph, Vec2::splat(12.)),
        RichText::new(label).size(size).color(WHITE),
    ))
    .fill(CONTROL)
    .corner_radius(8)
    .min_size(vec2(0., 26.))
    .atom_ui(ui);
    if let Some(rect) = button.rect(glyph) {
        lucide(ui.painter(), rect.center(), PLUS, 12., MUTED);
    }
    button.response
}

/// Puts a live value into the words where the text cursor was last, replacing any selection,
/// or at the end. Keeps to the 256 characters a layer may hold.
fn insert_live(ctx: &Context, id: Id, text: &mut String, code: &str) {
    let count = text.chars().count();
    let mut state = TextEdit::load_state(ctx, id).unwrap_or_default();
    let range = state
        .cursor
        .char_range()
        .map_or(count..count, |r| r.as_sorted_char_range());
    let range = range.start.min(count)..range.end.min(count);
    let added = code.chars().count();
    if count - range.len() + added > 256 {
        return;
    }
    let byte = |at: usize| text.char_indices().nth(at).map_or(text.len(), |(b, _)| b);
    let bytes = byte(range.start)..byte(range.end);
    text.replace_range(bytes, code);
    state
        .cursor
        .set_char_range(Some(text::CCursorRange::one(text::CCursor::new(
            range.start + added,
        ))));
    state.store(ctx, id);
}

/// The fill color and opacity of a box or button.
fn fill_fields(ui: &mut Ui, l: &mut Layer, label: &str) {
    field_row(ui, label, "", |ui| {
        color_field(ui, &mut l.fill, "The color that fills the box.")
    });
    field_stack(
        ui,
        "Opacity",
        "100% is solid. Lower values let the game show through.",
        |ui| percent_slider(ui, &mut l.opacity, "Opacity"),
    );
}

/// The click actions this screen allows, as a column of choices, and what the chosen one does.
fn click_choice(ui: &mut Ui, l: &mut Layer, phase: Phase) {
    let options = actions(phase);
    let choices: Vec<_> = options
        .iter()
        .map(|&click| (click.label(phase), click_icon(click, phase)))
        .collect();
    if let Some(i) = option_list(
        ui,
        ("click", phase as usize),
        &choices,
        options.iter().position(|&c| c == l.click),
    ) {
        l.click = options[i];
    }
    if l.click == Click::Script {
        ui.add_space(2.);
        note_line(ui, "For example, in your script (Script in the top bar):");
        script_example(ui, &l.text);
    }
}

/// A few lines of Lua that react to a click on a button with these words, in a code box.
fn script_example(ui: &mut Ui, words: &str) {
    // Debug formatting quotes the words the way Lua reads them, with \" and \n.
    let code = format!("if game.button == {words:?} then\n  -- what happens\nend");
    Frame::new()
        .fill(FIELD)
        .corner_radius(8)
        .inner_margin(Margin::symmetric(8, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Small enough that the first line of a short button's example fits on one line.
            let size = (TextStyle::Body.resolve(ui.style()).size - 2.5).max(10.5);
            ui.add(
                Label::new(
                    RichText::new(code)
                        .font(FontId::monospace(size))
                        .color(WHITE),
                )
                .wrap(),
            );
        });
}

/// A column of choices drawn like [`segments`]: the chosen one white, the others lit under the
/// pointer. Returns the choice clicked this frame.
fn option_list(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    choices: &[(&str, char)],
    chosen: Option<usize>,
) -> Option<usize> {
    let row = 34.;
    let gap = 3.;
    let n = choices.len() as f32;
    let (track, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), 6. + n * row + (n - 1.) * gap),
        Sense::hover(),
    );
    ui.painter().rect_filled(track, 12, FIELD);
    let id = ui.id().with(id);
    let font = TextStyle::Body.resolve(ui.style());
    let mut picked = None;
    for (i, &(label, glyph)) in choices.iter().enumerate() {
        let r = Rect::from_min_size(
            track.min + vec2(3., 3. + i as f32 * (row + gap)),
            vec2(track.width() - 6., row),
        );
        let response = ui.interact(r, id.with(i), Sense::click());
        let on = chosen == Some(i);
        let hot = response.hovered() || response.has_focus();
        let p = ui.painter();
        if on {
            p.rect_filled(r, 9, WHITE);
        } else if hot {
            p.rect_filled(r, 9, CONTROL);
        }
        if response.has_focus() {
            focus_ring(p, r, 9.);
        }
        let ink = if on {
            FIELD
        } else if hot {
            WHITE
        } else {
            MUTED
        };
        lucide(p, r.left_center() + vec2(18., 0.), glyph, 15., ink);
        p.text(
            r.left_center() + vec2(36., 0.),
            Align2::LEFT_CENTER,
            label,
            font.clone(),
            ink,
        );
        if on {
            lucide(p, r.right_center() - vec2(16., 0.), CHECK, 14., FIELD);
        }
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, on, label));
        if response.clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// Two percent boxes side by side, such as X and Y.
fn pair(ui: &mut Ui, values: &mut [f32; 2], names: [&str; 2], min: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        let width = (ui.available_width() - 6.) / 2.;
        for (v, name) in values.iter_mut().zip(names) {
            value_box(
                ui,
                vec2(width, BOX),
                DragValue::new(v)
                    .speed(0.25)
                    .range(min..=100.)
                    .clamp_existing_to_range(false)
                    .fixed_decimals(1)
                    .prefix(format!("{name}  "))
                    .suffix("%"),
            );
        }
    });
}

/// Where lining up a layer of `size` puts its middle along one side of the screen: at the
/// start (-1), the middle (0) or the end (1), a little away from the edges.
fn line_up_target(size: f32, place: i8) -> f32 {
    let half = size / 2.;
    let at = match place {
        -1 => half + EDGE,
        0 => 50.,
        _ => 100. - half - EDGE,
    };
    at.clamp(half.min(50.), (100. - half).max(50.))
}

/// Six buttons that line a layer up with the left, middle or right of the screen, and its top,
/// middle or bottom. The way the layer lines up now is shown white.
fn line_up(ui: &mut Ui, l: &mut Layer) {
    let groups = [
        (
            0,
            [
                "Line up with the left edge",
                "Center across the screen",
                "Line up with the right edge",
            ],
        ),
        (
            1,
            [
                "Line up with the top edge",
                "Center up and down",
                "Line up with the bottom edge",
            ],
        ),
    ];
    let between = 8.;
    let half = (ui.available_width() - between) / 2.;
    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), BOX + 4.), Sense::hover());
    for (g, (axis, tips)) in groups.into_iter().enumerate() {
        let track = Rect::from_min_size(
            whole.min + vec2(g as f32 * (half + between), 0.),
            vec2(half, whole.height()),
        );
        ui.painter().rect_filled(track, 12, FIELD);
        let inner = track.shrink(3.);
        let gap = 2.;
        let width = (inner.width() - 2. * gap) / 3.;
        for (k, tip) in tips.into_iter().enumerate() {
            let place = k as i8 - 1;
            let r = Rect::from_min_size(
                inner.min + vec2(k as f32 * (width + gap), 0.),
                vec2(width, inner.height()),
            );
            let response = ui.interact(r, ui.id().with(("line up", axis, k)), Sense::click());
            let target = line_up_target(l.size[axis], place);
            let on = (l.center[axis] - target).abs() < 0.05;
            let hot = response.hovered() || response.has_focus();
            let p = ui.painter();
            if on {
                p.rect_filled(r, 9, WHITE);
            } else if hot {
                p.rect_filled(r, 9, CONTROL);
            }
            if response.has_focus() {
                focus_ring(p, r, 9.);
            }
            let ink = if on {
                FIELD
            } else if hot {
                WHITE
            } else {
                MUTED
            };
            align_icon(p, r.center(), axis == 1, place, ink);
            let enabled = ui.is_enabled();
            response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, on, tip));
            if response.on_hover_text(tip).clicked() {
                l.center[axis] = target;
            }
        }
    }
}

/// Draws an alignment icon: a line for the edge or middle, and two bars lined up against it.
/// `vertical` lines up top to bottom instead of left to right.
fn align_icon(p: &Painter, center: Pos2, vertical: bool, place: i8, color: Color32) {
    // Drawn for left to right, then turned for top to bottom.
    let turn = |v: Vec2| if vertical { vec2(v.y, v.x) } else { v };
    let stroke = Stroke::new(1.5_f32, color);
    let edge = f32::from(place) * 7.;
    p.line_segment(
        [
            center + turn(vec2(edge, -8.)),
            center + turn(vec2(edge, 8.)),
        ],
        stroke,
    );
    for (y, length) in [(-3.5, 11.), (3.5, 7.)] {
        let (start, end) = match place {
            -1 => (edge + 2.5, edge + 2.5 + length),
            0 => (-length / 2., length / 2.),
            _ => (edge - 2.5 - length, edge - 2.5),
        };
        let a = center + turn(vec2(start, y - 2.));
        let b = center + turn(vec2(end, y + 2.));
        p.rect_stroke(Rect::from_two_pos(a, b), 1.5, stroke, StrokeKind::Middle);
    }
}

/// The bar over the preview: which screen it is, whether players see it (click to change
/// that), and the way back.
fn screen_bar(ui: &mut Ui, d: &mut Designer, screen: &mut Screen) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.), Sense::hover());
        lucide(ui.painter(), r.center(), screen_icon(d.phase), 16., WHITE);
        ui.add(
            Label::new(RichText::new(screen_title(d.phase)).color(WHITE).strong())
                .selectable(false),
        );
        let (icon, words, ink, tip) = if screen.enabled {
            (
                CHECK,
                "Shown in game",
                MUTED,
                "Players see this screen. Click to turn it off, so the game skips it.",
            )
        } else {
            (
                EYE_OFF,
                "Off in game",
                GOLD,
                "Players won't see this screen yet. Click to show it in the game.",
            )
        };
        let font = TextStyle::Body.resolve(ui.style());
        let galley = ui.painter().layout_no_wrap(words.into(), font, ink);
        let (pill, response) = ui.allocate_exact_size(
            vec2(9. + 14. + 6. + galley.size().x + 10., 26.),
            Sense::click(),
        );
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::Checkbox, true, screen.enabled, "Show in game")
        });
        let hot = response.hovered() || response.has_focus();
        let p = ui.painter();
        p.rect_filled(pill, 13, if hot { HOVER } else { CONTROL });
        if response.has_focus() {
            focus_ring(p, pill, 13.);
        }
        lucide(p, pill.left_center() + vec2(16., 0.), icon, 13., ink);
        p.galley(
            pos2(pill.left() + 29., pill.center().y - galley.size().y / 2.),
            galley,
            ink,
        );
        if response
            .on_hover_text(tip)
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            screen.enabled ^= true;
        }
        right(ui, |ui| {
            if quiet_button(ui, ARROW_LEFT, "Back to scene")
                .on_hover_text("Close Level UI (Esc)")
                .clicked()
            {
                d.open = false;
            }
        });
    });
}

fn bounds(l: &Layer, r: Rect) -> Rect {
    Rect::from_center_size(
        r.min + r.size() * Vec2::from(l.center) / 100.,
        r.size() * Vec2::from(l.size) / 100.,
    )
}

/// Resizes a layer by dragging one of its corners to `point`, both in percent of the screen,
/// while the opposite corner stays where it is. `corner` is -1 or 1 along each side.
fn drag_corner(l: &mut Layer, corner: Vec2, point: Vec2) {
    let center = Vec2::from(l.center);
    let half = Vec2::from(l.size) / 2.;
    let fixed = center - corner * half;
    let point = point.clamp(Vec2::ZERO, Vec2::splat(100.));
    let size = ((point - fixed) * corner).clamp(Vec2::splat(3.), Vec2::splat(100.));
    l.size = size.into();
    l.center = (fixed + corner * size / 2.)
        .clamp(Vec2::ZERO, Vec2::splat(100.))
        .into();
}

/// Snaps a dragged layer's middle to the middle of the screen when it comes close. Returns the
/// snapped position and, for each side, whether it snapped.
fn snap_center(raw: Vec2) -> (Vec2, [bool; 2]) {
    let mut at = raw;
    let mut snapped = [false; 2];
    for axis in 0..2 {
        if (raw[axis] - 50.).abs() < SNAP {
            at[axis] = 50.;
            snapped[axis] = true;
        }
    }
    (at, snapped)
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
    let mut hovered = None;
    let mut guides = [false; 2];
    for (i, l) in screen.layers.iter_mut().enumerate() {
        if l.hidden {
            continue;
        }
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
                // Where the drag would put the layer without snapping, kept between frames.
                let raw_id = response.id.with("raw");
                if response.drag_started() {
                    ui.data_mut(|m| m.insert_temp(raw_id, Vec2::from(l.center)));
                }
                if response.dragged() {
                    let half = Vec2::from(l.size) * 0.5;
                    let raw = ui
                        .data(|m| m.get_temp(raw_id))
                        .unwrap_or(Vec2::from(l.center))
                        + 100. * response.drag_delta() / r.size();
                    let raw = raw.clamp(half, Vec2::splat(100.) - half);
                    ui.data_mut(|m| m.insert_temp(raw_id, raw));
                    let (center, snapped) = snap_center(raw);
                    guides = snapped;
                    l.center = center.into();
                    area = bounds(l, r);
                }
                if response.hovered() && !response.dragged() {
                    hovered = Some(i);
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
        selection(ui, &p, ed, phase, hovered, guides);
        return;
    }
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
    if phase != Phase::Hud
        && !screen
            .layers
            .iter()
            .any(|l| l.kind == Element::Button && !l.hidden)
    {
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

/// In the preview: a soft outline under the pointer, center guides while dragging, and the
/// selected layer's outline, name tag and corner handles for resizing.
fn selection(
    ui: &mut Ui,
    p: &Painter,
    ed: &mut Editor,
    phase: Phase,
    hovered: Option<usize>,
    guides: [bool; 2],
) {
    let r = ui.max_rect();
    let selected = ed.designer.selected;
    let screen = &mut ed.level.screens.0[phase as usize];
    let guide = Stroke::new(1_f32, GOLD.gamma_multiply(0.8));
    if guides[0] {
        p.add(Shape::dashed_line(
            &[r.center_top(), r.center_bottom()],
            guide,
            6.,
            5.,
        ));
    }
    if guides[1] {
        p.add(Shape::dashed_line(
            &[r.left_center(), r.right_center()],
            guide,
            6.,
            5.,
        ));
    }
    if let Some(i) = hovered.filter(|&i| i != selected)
        && let Some(l) = screen.layers.get(i)
    {
        p.rect_stroke(
            bounds(l, r),
            3,
            Stroke::new(1_f32, Color32::from_white_alpha(150)),
            StrokeKind::Outside,
        );
    }
    let Some(l) = screen.layers.get(selected) else {
        return;
    };
    let rect = bounds(l, r);
    let kind = l.kind;
    let hidden = l.hidden;
    let corners = [
        (vec2(-1., -1.), CursorIcon::ResizeNwSe),
        (vec2(1., -1.), CursorIcon::ResizeNeSw),
        (vec2(-1., 1.), CursorIcon::ResizeNeSw),
        (vec2(1., 1.), CursorIcon::ResizeNwSe),
    ];
    let mut hot = None;
    for (k, (corner, cursor)) in corners.into_iter().enumerate() {
        let at = rect.center() + corner * rect.size() / 2.;
        let grip = ui
            .interact(
                Rect::from_center_size(at, Vec2::splat(18.)),
                ui.id().with(("resize", phase as usize, selected, k)),
                Sense::drag(),
            )
            .on_hover_cursor(cursor);
        if grip.hovered() || grip.dragged() {
            hot = Some(k);
        }
        if grip.dragged()
            && let Some(point) = grip.interact_pointer_pos()
        {
            drag_corner(
                &mut screen.layers[selected],
                corner,
                100. * (point - r.min) / r.size(),
            );
        }
    }
    let rect = bounds(&screen.layers[selected], r);
    if hidden {
        let corners = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.left_top(),
        ];
        p.add(Shape::dashed_line(
            &corners,
            Stroke::new(1.5_f32, GOLD),
            6.,
            4.,
        ));
    } else {
        p.rect_stroke(rect, 3, Stroke::new(1.5_f32, GOLD), StrokeKind::Outside);
    }
    for (k, (corner, _)) in corners.into_iter().enumerate() {
        let at = rect.center() + corner * (rect.size() / 2. + Vec2::splat(1.5));
        let radius = if hot == Some(k) { 6.5 } else { 5. };
        p.circle(at, radius, GOLD, Stroke::new(1.5_f32, FIELD));
    }
    // A tag with the layer's kind, above it, or inside when there is no room above.
    let font = FontId::proportional(12.);
    let label = if hidden {
        format!("{} · hidden", kind_name(kind))
    } else {
        kind_name(kind).to_owned()
    };
    let galley = p.layout_no_wrap(label, font, FIELD);
    let size = vec2(8. + 13. + 5. + galley.size().x + 9., 20.);
    let mut at = rect.left_top() - vec2(-1., size.y + 6.);
    if at.y < r.top() + 2. {
        at.y = rect.top() + 6.;
        at.x += 5.;
    }
    let tag = Rect::from_min_size(at, size);
    p.rect_filled(tag, 6, GOLD);
    lucide(
        p,
        tag.left_center() + vec2(14.5, 0.),
        kind_icon(kind),
        12.,
        FIELD,
    );
    p.galley(
        pos2(tag.left() + 26., tag.center().y - galley.size().y / 2.),
        galley,
        FIELD,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::Screens;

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

    /// Draws Level UI, or the game while playing, the way the app does, and returns the preview
    /// rect and the output.
    fn frame(ctx: &Context, ed: &mut Editor, events: Vec<Event>) -> (Rect, FullOutput) {
        let mut rect = Rect::NOTHING;
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 820.))),
                events,
                ..Default::default()
            },
            |ctx| {
                let designing = ed.play.is_none();
                if designing {
                    panels(ctx, ed);
                }
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    rect = ui.max_rect();
                    viewport::draw(ui, ed, TextureId::Managed(1));
                    if designing {
                        overlay(ui, ed);
                    } else {
                        game_ui(ui, ed);
                    }
                });
            },
        );
        (rect, output)
    }

    fn click(ctx: &Context, ed: &mut Editor, pos: Pos2) -> FullOutput {
        for pressed in [true, false] {
            let events = vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                },
            ];
            frame(ctx, ed, events);
        }
        // Move away, so nothing stays lit or shows a tooltip, and let the change settle.
        frame(ctx, ed, vec![Event::PointerMoved(pos2(600., 5.))]);
        frame(ctx, ed, vec![]).1
    }

    /// Where `label` is drawn inside `area`, if it is.
    fn find(output: &FullOutput, label: &str, area: Rect) -> Option<Rect> {
        output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == label => {
                let rect = Rect::from_min_size(t.pos, t.galley.size());
                area.contains(rect.center()).then_some(rect)
            }
            _ => None,
        })
    }

    fn designer() -> (Context, Editor, Rect, FullOutput) {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::default();
        ed.designer.open = true;
        frame(&ctx, &mut ed, vec![]);
        let (rect, output) = frame(&ctx, &mut ed, vec![]);
        (ctx, ed, rect, output)
    }

    #[test]
    fn layers_are_added_reordered_copied_hidden_and_deleted() {
        let mut screen = Screen {
            enabled: false,
            dim: 0,
            layers: vec![],
        };
        let mut d = Designer {
            phase: Phase::Hud,
            ..Default::default()
        };
        let kinds = |screen: &Screen| screen.layers.iter().map(|l| l.kind).collect::<Vec<_>>();
        for kind in [Element::Text, Element::Panel, Element::Button] {
            apply(&mut screen, &mut d, Edit::Add(kind));
            assert_eq!(screen.layers.last().unwrap().kind, kind);
            assert_eq!(d.selected, screen.layers.len() - 1);
        }
        // Adding to a screen turns it on, and a new button has words that fit the screen.
        assert!(screen.enabled);
        assert_eq!(screen.layers[2].text, "Finish");
        use Element::{Button, Panel, Text};

        // The selection follows a layer as it moves, and the ends of the list stay put.
        apply(&mut screen, &mut d, Edit::Forward(1));
        assert_eq!((kinds(&screen), d.selected), (vec![Text, Button, Panel], 2));
        apply(&mut screen, &mut d, Edit::Forward(2));
        apply(&mut screen, &mut d, Edit::Backward(0));
        assert_eq!(kinds(&screen), [Text, Button, Panel]);
        apply(&mut screen, &mut d, Edit::Backward(2));
        assert_eq!((kinds(&screen), d.selected), (vec![Text, Panel, Button], 1));

        // A copy goes right above the original in the list and a little lower on the screen.
        apply(&mut screen, &mut d, Edit::Duplicate(1));
        assert_eq!(
            (kinds(&screen), d.selected),
            (vec![Text, Panel, Panel, Button], 2)
        );
        assert_eq!(screen.layers[2].center[1], screen.layers[1].center[1] + 6.);

        apply(&mut screen, &mut d, Edit::ToggleHidden(0));
        assert!(screen.layers[0].hidden);
        apply(&mut screen, &mut d, Edit::ToggleHidden(0));
        assert!(!screen.layers[0].hidden);

        // Deleting the top layer selects the one under it; edits past the end do nothing.
        apply(&mut screen, &mut d, Edit::Delete(3));
        assert_eq!((kinds(&screen), d.selected), (vec![Text, Panel, Panel], 2));
        for edit in [
            Edit::Delete(3),
            Edit::ToggleHidden(3),
            Edit::Forward(3),
            Edit::Duplicate(3),
        ] {
            apply(&mut screen, &mut d, edit);
        }
        assert_eq!(screen.layers.len(), 3);

        // A screen holds at most 64 layers, the most a level file allows.
        while screen.layers.len() < MAX_LAYERS {
            apply(&mut screen, &mut d, Edit::Add(Text));
        }
        apply(&mut screen, &mut d, Edit::Add(Button));
        apply(&mut screen, &mut d, Edit::Duplicate(0));
        assert_eq!(screen.layers.len(), MAX_LAYERS);
        let mut level = Level::empty();
        level.screens.0[1] = screen;
        assert!(level.validate().is_ok());
    }

    #[test]
    fn add_buttons_and_layer_menu_change_the_screen() {
        let (ctx, mut ed, preview, mut output) = designer();
        let left = Rect::from_x_y_ranges(0. ..=preview.left(), 0. ..=820.);
        let start = ed.level.screens.0[0].layers.clone();
        for (kind, label) in [
            (Element::Text, "Text"),
            (Element::Panel, "Box"),
            (Element::Button, "Button"),
        ] {
            let at = find(&output, label, left).expect(label).center();
            output = click(&ctx, &mut ed, at);
            let screen = &ed.level.screens.0[0];
            assert_eq!(screen.layers.last().unwrap().kind, kind);
            assert_eq!(ed.designer.selected, screen.layers.len() - 1);
            assert!(screen.enabled);
        }
        assert_eq!(ed.level.screens.0[0].layers.len(), start.len() + 3);

        // The top row is the newest layer: its menu sends it backward, under the box.
        ed.designer.selected = 0;
        let output = frame(&ctx, &mut ed, vec![]).1;
        let row = find(&output, "Start game", left).unwrap();
        let band = Rect::from_x_y_ranges(left.x_range(), row.y_range().expand(4.));
        let more = find(&output, &MORE.to_string(), band).expect("⋯").center();
        let output = click(&ctx, &mut ed, more);
        assert_eq!(
            ed.designer.selected, 5,
            "opening the menu selects the layer"
        );
        let at = find(&output, "Send backward", Rect::EVERYTHING)
            .expect("menu")
            .center();
        click(&ctx, &mut ed, at);
        let kinds: Vec<_> = ed.level.screens.0[0]
            .layers
            .iter()
            .map(|l| l.kind)
            .collect();
        assert_eq!(
            &kinds[3..],
            [Element::Text, Element::Button, Element::Panel]
        );
        assert_eq!(ed.designer.selected, 4);
    }

    #[test]
    fn buttons_offer_the_click_actions_of_their_screen() {
        assert_eq!(actions(Phase::Start), [Click::Default]);
        assert_eq!(actions(Phase::End), [Click::Default, Click::Title]);
        // Every action a screen offers passes the level file's checks there.
        for phase in Phase::ALL {
            for &click in actions(phase) {
                let mut level = Level::empty();
                level.screens.0[phase as usize].layers[0].click = click;
                assert!(level.validate().is_ok(), "{phase:?} {click:?}");
            }
        }

        let (ctx, mut ed, preview, _) = designer();
        let inspector = Rect::from_x_y_ranges(preview.right()..=1200., 0. ..=820.);
        // On the Start screen buttons always start the game, so there is nothing to choose.
        ed.designer.selected = 2;
        let output = frame(&ctx, &mut ed, vec![]).1;
        // That is said under the section's info icon, not as a line of text.
        let only = "On the Start screen, buttons always start the game.";
        assert!(find(&output, only, inspector).is_none());
        assert!(find(&output, "When clicked", inspector).is_some());
        assert!(find(&output, "Return to start", inspector).is_none());

        ed.designer.phase = Phase::Hud;
        ed.level.screens.0[1]
            .layers
            .push(Layer::new(Element::Button, Phase::Hud));
        ed.designer.selected = 3;
        let output = frame(&ctx, &mut ed, vec![]).1;
        for label in ["Finish level", "Restart game", "Return to start"] {
            assert!(find(&output, label, inspector).is_some(), "{label}");
        }
        let at = find(&output, "Send to Lua", inspector).unwrap().center();
        let output = click(&ctx, &mut ed, at);
        assert_eq!(ed.level.screens.0[1].layers[3].click, Click::Script);
        let hint = "if game.button == \"Finish\" then\n  -- what happens\nend";
        assert!(find(&output, hint, inspector).is_some());

        ed.designer.phase = Phase::End;
        ed.designer.selected = 2;
        let output = frame(&ctx, &mut ed, vec![]).1;
        assert!(find(&output, "Send to Lua", inspector).is_none());
        let at = find(&output, "Return to start", inspector)
            .unwrap()
            .center();
        click(&ctx, &mut ed, at);
        assert_eq!(ed.level.screens.0[2].layers[2].click, Click::Title);
    }

    #[test]
    fn the_bar_over_the_preview_turns_the_screen_on_and_off() {
        let (ctx, mut ed, _, output) = designer();
        assert!(!ed.level.screens.0[0].enabled);
        let at = find(&output, "Off in game", Rect::EVERYTHING)
            .unwrap()
            .center();
        let output = click(&ctx, &mut ed, at);
        assert!(ed.level.screens.0[0].enabled);
        let at = find(&output, "Shown in game", Rect::EVERYTHING)
            .unwrap()
            .center();
        click(&ctx, &mut ed, at);
        assert!(!ed.level.screens.0[0].enabled);
    }

    #[test]
    fn hidden_layers_stay_out_of_the_preview_and_the_game() {
        let (ctx, mut ed, preview, _) = designer();
        let start = &mut ed.level.screens.0[0];
        start.enabled = true;
        start.layers[0].text = "Secret title".into();
        start.layers[0].hidden = true;
        start.layers[2].hidden = true;
        ed.designer.selected = 1;
        let (_, output) = frame(&ctx, &mut ed, vec![]);
        // The list still names it, but the preview doesn't draw it.
        assert!(find(&output, "Secret title", preview).is_none());
        assert!(find(&output, "Secret title", Rect::EVERYTHING).is_some());
        assert!(find(&output, "Collect all the sparks", preview).is_some());
        // Clicking where it would be doesn't pick it.
        let at = bounds(&ed.level.screens.0[0].layers[0], preview).center();
        click(&ctx, &mut ed, at);
        assert_eq!(ed.designer.selected, 1);

        ed.designer.open = false;
        ed.toggle_play();
        assert_eq!(ed.play.as_ref().unwrap().phase, Phase::Start);
        let (rect, output) = frame(&ctx, &mut ed, vec![]);
        assert!(find(&output, "Secret title", rect).is_none());
        assert!(find(&output, "Collect all the sparks", rect).is_some());
        // The only button is hidden, so players are told to press Enter, and clicking where
        // the button would be does nothing.
        assert!(find(&output, "Enter to continue", rect).is_some());
        let at = bounds(&ed.level.screens.0[0].layers[2], rect).center();
        click(&ctx, &mut ed, at);
        assert_eq!(ed.play.as_ref().unwrap().phase, Phase::Start);
        ed.level.screens.0[0].layers[2].hidden = false;
        frame(&ctx, &mut ed, vec![]);
        click(&ctx, &mut ed, at);
        assert_eq!(ed.play.as_ref().unwrap().phase, Phase::Hud);
    }

    #[test]
    fn levels_without_hidden_layers_load_and_save_the_same() {
        let level: Level =
            serde_json::from_str(include_str!("../../levels/lantern-grove.mini.json")).unwrap();
        assert!(level.validate().is_ok());
        let layers = || level.screens.0.iter().flat_map(|s| &s.layers);
        assert!(layers().count() > 0 && layers().all(|l| !l.hidden));
        // Layers that are shown save exactly as before, so older versions can open the file.
        let json = serde_json::to_string(&level.screens).unwrap();
        assert!(!json.contains("hidden"));
        let mut screens = level.screens.clone();
        screens.0[0].layers[0].hidden = true;
        let json = serde_json::to_string(&screens).unwrap();
        assert_eq!(json.matches("\"hidden\":true").count(), 1);
        assert_eq!(serde_json::from_str::<Screens>(&json).unwrap(), screens);
    }

    #[test]
    fn lining_up_resizing_snapping_and_live_values() {
        // Lining up keeps a small gap from the edges, and a layer wider than the screen stays
        // in the middle.
        assert_eq!(line_up_target(20., -1), 13.);
        assert_eq!(line_up_target(20., 0), 50.);
        assert_eq!(line_up_target(20., 1), 87.);
        assert_eq!(line_up_target(100., -1), 50.);

        // Dragging the bottom right corner keeps the top left one in place.
        let mut l = Layer::new(Element::Panel, Phase::Hud);
        l.center = [50., 50.];
        l.size = [20., 20.];
        drag_corner(&mut l, vec2(1., 1.), vec2(70., 80.));
        assert_eq!((l.center, l.size), ([55., 60.], [30., 40.]));
        // Dragging past the opposite corner stops at the smallest size.
        drag_corner(&mut l, vec2(-1., -1.), vec2(90., 90.));
        assert_eq!(l.size, [3., 3.]);

        assert_eq!(
            snap_center(vec2(50.6, 40.)),
            (vec2(50., 40.), [true, false])
        );
        assert_eq!(
            snap_center(vec2(52., 49.5)),
            (vec2(52., 50.), [false, true])
        );

        // A live value goes where the text cursor was, or at the end.
        let ctx = Context::default();
        let id = Id::new("words");
        let mut text = String::from("Score:  sparks");
        insert_live(&ctx, id, &mut text, "{score}");
        assert_eq!(text, "Score:  sparks{score}");
        let mut state = TextEdit::load_state(&ctx, id).unwrap();
        state
            .cursor
            .set_char_range(Some(text::CCursorRange::one(text::CCursor::new(7))));
        state.store(&ctx, id);
        let mut text = String::from("Score:  sparks");
        insert_live(&ctx, id, &mut text, "{score}");
        assert_eq!(text, "Score: {score} sparks");
        // Never past the 256 characters a layer may hold.
        let mut full = "x".repeat(252);
        insert_live(&ctx, id, &mut full, "{total}");
        assert_eq!(full.len(), 252);
    }
}
