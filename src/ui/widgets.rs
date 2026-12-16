//! Controls shared by every editor panel, and a short style guide for using them.
//!
//! # Palette
//!
//! The colors live at the top of `src/ui.rs`. Keep to them, so every panel feels like one app.
//!
//! - `PANEL` is the panel and window background, `BAR` the top and status bars.
//! - `SURFACE` fills the soft cards that [`Section`] draws, one step lighter than the panel.
//! - `FIELD` is the inside of anything you type into or pick from: text, number and value
//!   boxes, dropdowns and the track behind [`segments`].
//! - `CONTROL`, `HOVER` and `ACTIVE` are buttons at rest, under the pointer and pressed.
//! - `WHITE` is main text, the chosen option of a choice (a white fill with `FIELD` ink) and the
//!   one primary button of a dialog.
//! - `MUTED` names fields and secondary text. `GRAY` is for captions, idle icons and disabled
//!   parts.
//! - `ACCENT`, a leaf green, is the only friendly color. Keep it for live values: the filled part
//!   of a slider, a switch that is on and the edge of the box being typed in. Never use it for
//!   text, large areas or decoration.
//! - `Color32::LIGHT_YELLOW` warns, `Color32::LIGHT_RED` marks errors and actions that delete.
//!
//! # Sizes and spacing
//!
//! - Inputs are [`BOX`] (32 px) tall, with text 1 pt larger than body text ([`input_font`]).
//!   Sizes of text follow the editor font setting (12 to 16 pt): resolve them from
//!   `TextStyle::Body` rather than writing a number of points.
//! - Inside a [`Section`], rows are 8 px apart (5 with compact spacing). Put `ui.add_space(8.)`
//!   between two sections.
//! - Icons: 15 to 16 px in rows and section headers, 18 px in the top bar.
//! - Write labels in sentence case and plain words. Add units where they help (°, ×, %, s, pt).
//!
//! # Which component to use
//!
//! - [`Section`] groups related controls in a card with an icon, a title, an optional help icon
//!   and small icon actions such as `RESET` on the right, or an on/off switch.
//! - [`field_row`] puts a name (and a help icon) beside its control, which fills the rest of the
//!   row, so the controls of a panel line up. [`field_stack`] puts the name above a wide
//!   control, such as a message box. [`caption`] adds a muted line of explanation under a field.
//!   [`help_icon`] is a small ? with a tooltip.
//! - [`SliderField`] for amounts with a natural range, in a [`field_row`] or [`field_stack`]
//!   ([`slider_row`] is a [`field_row`] with a slider and no help). In a narrow place such as a
//!   section of the Properties panel, [`field_stack`] gives the track the whole width.
//! - For exact numbers, [`value_box`] with a `DragValue` (often in a [`field_row`]), or
//!   [`number`] for the plain name-and-box row. [`step_button`] goes beside a number that
//!   changes in whole steps.
//! - [`text_box`] for a line of text, [`text_area`] for a few lines, [`search_box`] for
//!   filtering a list.
//! - [`segments`] for 2 to 4 choices, with an icon and a name each. [`dropdown`] for longer
//!   lists, or [`icon_dropdown`] with a [`choice`] per entry for lists that have icons.
//! - [`color_field`] for a color: a swatch, its hex code and a friendly picker.
//! - [`list_row`] for the rows of a list that can be selected, such as screen layers or sound
//!   clips, drawn like the rows of Objects, with small icon actions on the right.
//! - [`switch`] for an on/off setting with its name, [`toggle`] for the bare switch.
//! - [`icon_action`] and [`reset_button`] for small secondary actions: an icon with a tooltip and
//!   no background until hovered. [`quiet_button`] is the same with a short name beside the icon.
//! - [`primary_button`] for the one main action of a dialog or a section.
//! - [`title`], [`tab`] and [`icon_tab`] for panel titles and tabs.
//! - For a control of your own, [`input_style`] gives it the look of a box to type into,
//!   [`paint_switch`] draws a switch and [`focus_ring`] shows that it has the keyboard. Respect
//!   reduced motion (`cute::calm`) in any animation.
//! - Icons are the constants in `src/icons.rs`, drawn with `lucide(painter, center, icon, size,
//!   color)`.
//!
//! Every field whose meaning isn't obvious to a beginner gets a help icon or a caption in plain
//! words, such as "How close the player can walk before bumping into it".
//!
//! # Pitfalls
//!
//! - In a `ui.horizontal` row of your own beside a 32 px control, call `ui.set_min_height(BOX)`
//!   first, or the names sit higher than the boxes. [`field_row`] does this for you.
//! - Labels are selectable by default and then swallow clicks. Inside anything clickable, use
//!   `Label::new(…).selectable(false)`.
//! - `DragValue::range` clamps the value as soon as it is shown. For values loaded from a level,
//!   add `.clamp_existing_to_range(false)`, so they are only clamped when edited.
//!   [`SliderField`] and [`number`] already do.
//! - [`SliderField`], [`color_field`] and [`list_row`] fill the width they are given. In a row of
//!   your own, give them a sized `Ui` (for example with `ui.allocate_ui`) or add them last.
//! - [`Section::switch`] borrows its flag until the section is shown, so the body can't also
//!   borrow the whole struct that holds it. Borrow the fields the body needs, or copy the flag
//!   into a local and write it back after `show`.
//! - A header action's click arrives after the body is drawn: check
//!   [`SectionOutput::clicked`] once `show` returns, and change the values then.
use super::*;
use ecolor::HsvaGamma;
use std::ops::RangeInclusive;

pub(super) fn title(ui: &mut Ui, label: &str) {
    let icon = match label {
        "Objects" => LAYERS,
        "Add objects" => SHAPES,
        "Properties" => SLIDERS,
        "Appearance" => SWATCHES,
        "Gameplay" => GAMEPAD,
        "Environment" => WEATHER,
        "Sculpt" => SHOVEL,
        "Paint" => BRUSH,
        _ => AXES,
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.), Sense::hover());
        lucide(ui.painter(), r.center(), icon, 18., WHITE);
        ui.label(
            RichText::new(label)
                .color(WHITE)
                .size(TextStyle::Body.resolve(ui.style()).size + 2.)
                .strong(),
        );
    });
}

pub(super) fn tab(ui: &mut Ui, text: &str, on: bool) -> bool {
    let button = if on {
        Button::new(RichText::new(text).color(FIELD)).fill(WHITE)
    } else {
        Button::new(text)
    };
    ui.add(button).clicked()
}

/// Like `tab`, with an icon before the name.
pub(super) fn icon_tab(ui: &mut Ui, text: &str, glyph: char, on: bool) -> bool {
    let id = ui.id().with(("icon_tab", text));
    let color = if on { FIELD } else { WHITE };
    let mut button = Button::new((
        Atom::custom(id, Vec2::splat(16.)),
        RichText::new(text).color(color),
    ));
    if on {
        button = button.fill(WHITE);
    }
    let button = button.atom_ui(ui);
    if let Some(rect) = button.rect(id) {
        lucide(ui.painter(), rect.center(), glyph, 15., color);
    }
    let response = button.response;
    response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, on, text));
    response.clicked()
}

/// A name on the left and a 110 px number box on the right, with two decimals. The returned
/// response covers the whole row and reports a change of the number. A value loaded from outside
/// the range is kept until the person edits it. For a help icon or a unit, use [`field_row`]
/// with a [`value_box`].
pub(super) fn number(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
) -> Response {
    let row = ui.horizontal(|ui| {
        // As tall as the box from the start, so the name sits level with the number.
        ui.set_min_height(BOX);
        ui.colored_label(MUTED, label);
        right(ui, |ui| {
            value_box(
                ui,
                vec2(110., BOX),
                DragValue::new(value)
                    .speed(speed)
                    .range(range)
                    .clamp_existing_to_range(false)
                    .fixed_decimals(2),
            )
        })
    });
    row.response.union(row.inner)
}

/// A row of equal choices filling the width, each with an icon and its name. When a name doesn't
/// fit beside its icon, every choice puts its icon above its name instead, so names stay visible
/// in narrow places. Returns the choice clicked this frame.
pub(super) fn segments(
    ui: &mut Ui,
    id: &str,
    choices: &[(&str, char)],
    chosen: Option<usize>,
) -> Option<usize> {
    let gap = 3.;
    let n = choices.len() as f32;
    let width = (ui.available_width() - 6. - gap * (n - 1.)) / n;
    let font = TextStyle::Body.resolve(ui.style());
    let (glyph_size, space) = (15., 5.);
    let layout = |font: &FontId| {
        choices
            .iter()
            .map(|&(label, _)| {
                ui.fonts_mut(|f| f.layout_no_wrap(label.into(), font.clone(), Color32::PLACEHOLDER))
            })
            .collect::<Vec<_>>()
    };
    let mut names = layout(&font);
    // With at least 6 px to spare on both sides, so a chosen name doesn't touch its edges.
    let beside = names
        .iter()
        .all(|g| glyph_size + space + g.size().x + 12. <= width);
    let mut above = false;
    if !beside {
        // Under its icon, a name is 1 pt smaller, like a caption.
        let small = layout(&FontId::new(font.size - 1., font.family.clone()));
        if small.iter().all(|g| g.size().x + 4. <= width) {
            above = true;
            names = small;
        }
    }
    let text_height = names.first().map_or(font.size, |g| g.size().y);
    let height = if above {
        // Room for the icon, a small gap and the name, with the usual padding around them.
        6. + 14. + glyph_size + 3. + text_height
    } else {
        36.
    };
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(track, 12, FIELD);
    let inner = track.shrink(3.);
    let mut picked = None;
    for (i, (&(label, glyph), galley)) in choices.iter().zip(names).enumerate() {
        let r = Rect::from_min_size(
            inner.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, inner.height()),
        );
        let response = ui.interact(r, ui.id().with((id, i)), Sense::click());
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
        let size = galley.size();
        if beside {
            let total = glyph_size + space + size.x;
            let left = r.center().x - total / 2.;
            lucide(
                p,
                pos2(left + glyph_size / 2., r.center().y),
                glyph,
                glyph_size,
                ink,
            );
            p.galley(
                pos2(left + glyph_size + space, r.center().y - size.y / 2.),
                galley,
                ink,
            );
        } else if above {
            let top = r.center().y - (glyph_size + 3. + size.y) / 2.;
            lucide(
                p,
                pos2(r.center().x, top + glyph_size / 2.),
                glyph,
                glyph_size,
                ink,
            );
            p.galley(
                pos2(r.center().x - size.x / 2., top + glyph_size + 3.),
                galley,
                ink,
            );
        } else {
            // Too narrow even for the name alone, so keep the icon and name it in the tooltip.
            lucide(p, r.center(), glyph, glyph_size, ink);
        }
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, on, label));
        let response = if beside || above {
            response
        } else {
            response.on_hover_text(label)
        };
        if response.clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A named slider row: the label on the left, then a [`SliderField`]. For a help icon or a
/// stacked layout, use [`field_row`] or [`field_stack`] with a [`SliderField`] instead.
/// Values loaded outside the range are kept until the person changes them.
pub(super) fn slider_row<N: emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: RangeInclusive<N>,
    speed: f64,
    decimals: usize,
    suffix: &str,
) -> Response {
    let row = field_row(ui, label, "", |ui| {
        ui.add(
            SliderField::new(value, range)
                .speed(speed)
                .decimals(decimals)
                .suffix(suffix)
                .label(label),
        )
    });
    row.response.union(row.inner)
}

/// Height of number, text and value boxes, dropdowns and slider rows.
pub(super) const BOX: f32 = 32.;

/// The font for text people type, 1 pt larger than body text.
pub(super) fn input_font(ui: &Ui) -> FontId {
    FontId::proportional(TextStyle::Body.resolve(ui.style()).size + 1.)
}

/// Makes the widgets added to `ui` look like boxes to type into: dark inside, a soft edge that
/// brightens under the pointer, and an accent edge while dragging or typing.
pub(super) fn input_style(ui: &mut Ui) {
    let v = ui.visuals_mut();
    for (state, edge) in [
        (&mut v.widgets.inactive, CONTROL),
        (&mut v.widgets.hovered, GRAY),
        (&mut v.widgets.active, ACCENT),
        (&mut v.widgets.open, ACCENT),
    ] {
        state.weak_bg_fill = FIELD;
        state.bg_fill = FIELD;
        state.bg_stroke = Stroke::new(1_f32, edge);
        state.expansion = 0.;
    }
    // A text box draws this edge while it has the keyboard.
    v.selection.stroke = Stroke::new(1.5_f32, ACCENT);
}

/// A number or value box at the given size, styled as a box to type into, with slightly larger
/// text. Use it for every `DragValue`, so they all read as editable.
pub(super) fn value_box(ui: &mut Ui, size: Vec2, widget: impl Widget) -> Response {
    ui.scope(|ui| {
        input_style(ui);
        let font = input_font(ui);
        // A `DragValue` writes its number in the button style.
        ui.style_mut()
            .text_styles
            .insert(TextStyle::Button, font.clone());
        ui.style_mut().override_font_id = Some(font);
        ui.add_sized(size, widget)
    })
    .inner
}

fn roomy_edit<'t>(
    ui: &mut Ui,
    edit: TextEdit<'t>,
    margin: Margin,
    align: Align,
) -> text_edit::TextEditOutput {
    ui.scope(|ui| {
        input_style(ui);
        ui.style_mut().override_font_id = Some(input_font(ui));
        edit.margin(margin)
            .min_size(vec2(0., BOX))
            .vertical_align(align)
            .show(ui)
    })
    .inner
}

/// Adds a roomy one-line text box: 32 px tall, with slightly larger text and an edge that lights
/// up while typing. Build the `TextEdit` as usual, for example
/// `text_box(ui, TextEdit::singleline(&mut name).hint_text("…").desired_width(f32::INFINITY))`.
/// For several lines, use [`text_area`].
pub(super) fn text_box(ui: &mut Ui, edit: TextEdit<'_>) -> text_edit::TextEditOutput {
    roomy_edit(ui, edit, Margin::symmetric(10, 6), Align::Center)
}

/// Like [`text_box`] for a few lines of text, with the text starting at the top left, as in
/// `text_area(ui, TextEdit::multiline(&mut text).desired_rows(3).desired_width(f32::INFINITY))`.
pub(super) fn text_area(ui: &mut Ui, edit: TextEdit<'_>) -> text_edit::TextEditOutput {
    roomy_edit(ui, edit, Margin::symmetric(10, 8), Align::Min)
}

/// A full-width search box with a magnifier inside, and an × to clear it once there is text.
pub(super) fn search_box(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    let mut response = roomy_edit(
        ui,
        TextEdit::singleline(text)
            .hint_text(hint)
            .desired_width(f32::INFINITY),
        Margin {
            left: 32,
            right: 32,
            top: 6,
            bottom: 6,
        },
        Align::Center,
    )
    .response;
    let r = response.rect;
    let lit = response.hovered() || response.has_focus();
    lucide(
        ui.painter(),
        r.left_center() + vec2(17., 0.),
        SEARCH,
        15.,
        if lit { WHITE } else { GRAY },
    );
    if !text.is_empty() {
        let clear = Rect::from_center_size(r.right_center() - vec2(17., 0.), Vec2::splat(24.));
        let clear = ui.interact(clear, response.id.with("clear"), Sense::click());
        if paint_icon_action(ui, clear, CLOSE, "Clear search", 14.).clicked() {
            text.clear();
            response.mark_changed();
        }
    }
    response
}

/// A roomy dropdown for choosing from a longer list. `width` is the closed box's width at
/// least. Fill the list with `ui.selectable_value(…)` or [`choice`].
/// For 2 to 4 options, use [`segments`] instead.
pub(super) fn dropdown<R>(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    selected: impl Into<WidgetText>,
    width: f32,
    menu: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let selected = selected.into();
    combo(ui, id, |_| selected, width, menu)
}

/// A [`dropdown`] that shows an icon before the chosen name, for lists whose entries are
/// [`choice`]s with icons.
// Kept for the panels, which add these as they move to sections.
#[allow(dead_code)]
pub(super) fn icon_dropdown<R>(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    icon: char,
    selected: &str,
    width: f32,
    menu: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    combo(
        ui,
        id,
        |ui| {
            // The box's own font, set by `combo`, so the name matches a plain dropdown.
            let font = FontSelection::Default.resolve(ui.style());
            let format = |font_id| TextFormat {
                font_id,
                // Painted in the box's text color.
                color: Color32::PLACEHOLDER,
                valign: Align::Center,
                ..Default::default()
            };
            let mut job = text::LayoutJob::default();
            job.append(
                &icon.to_string(),
                0.,
                format(FontId::new(font.size, FontFamily::Name(LUCIDE.into()))),
            );
            job.append(selected, 8., format(font));
            job.into()
        },
        width,
        menu,
    )
}

fn combo<R>(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    selected: impl FnOnce(&Ui) -> WidgetText,
    width: f32,
    menu: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    ui.scope(|ui| {
        input_style(ui);
        ui.spacing_mut().interact_size.y = BOX;
        ui.style_mut().override_font_id = Some(input_font(ui));
        ComboBox::from_id_salt(id)
            .width(width)
            .selected_text(selected(ui))
            .icon(|ui, rect, visuals, open| {
                // Lit while hovered or open, like the box's edge.
                let lit = open || visuals.bg_stroke.color != CONTROL;
                let icon = if open { CHEVRON_UP } else { CHEVRON_DOWN };
                lucide(
                    ui.painter(),
                    rect.center(),
                    icon,
                    16.,
                    if lit { WHITE } else { GRAY },
                );
            })
            .show_ui(ui, |ui| {
                // The list itself keeps the usual menu look.
                ui.set_style(ui.ctx().style());
                menu(ui)
            })
    })
    .inner
}

/// One entry of a dropdown list or menu: an icon and a name, highlighted and checked while chosen.
/// Clicking it sets `value` to `option`. Add `.on_hover_text(…)` to explain what it does.
// Kept for the panels, which add these as they move to sections.
#[allow(dead_code)]
pub(super) fn choice<T: PartialEq>(
    ui: &mut Ui,
    value: &mut T,
    option: T,
    icon: char,
    label: &str,
) -> Response {
    let on = *value == option;
    // Last frame's state of this entry, so its name lights up with its icon.
    let hot = ui
        .ctx()
        .read_response(ui.next_auto_id())
        .is_some_and(|r| r.hovered() || r.has_focus());
    let glyph = ui.id().with(("choice", label));
    let button = Button::selectable(
        on,
        (
            Atom::custom(glyph, Vec2::splat(16.)),
            RichText::new(label).color(if on || hot { WHITE } else { MUTED }),
        ),
    )
    .min_size(vec2(ui.available_width(), 30.))
    .atom_ui(ui);
    let glyph = button.rect(glyph);
    let mut response = button.response;
    if let Some(rect) = glyph {
        let lit = on || response.hovered() || response.has_focus();
        lucide(
            ui.painter(),
            rect.center(),
            icon,
            15.,
            if lit { WHITE } else { MUTED },
        );
    }
    if on {
        // A check mark tells the chosen entry from the one under the pointer.
        lucide(
            ui.painter(),
            response.rect.right_center() - vec2(14., 0.),
            CHECK,
            14.,
            WHITE,
        );
    }
    if response.clicked() && !on {
        *value = option;
        response.mark_changed();
    }
    response
}

/// A thick, friendly slider with an editable value box beside it. Drag or click the track,
/// use the left and right arrow keys (Home and End jump to the ends), or type in the box.
/// Works with integers and floats. It fills the width it is given, so in a row of your own,
/// give it a sized `Ui` (for example with `ui.allocate_ui`) or put it last.
///
/// `ui.add(SliderField::new(&mut level.fog, 0.0..=2.).decimals(1).label("Fog"))`
///
/// The track and the box keep new values inside the range, but a value loaded from outside the
/// range is shown as it is and kept until the person changes it.
pub(super) struct SliderField<'a> {
    get_set: Box<dyn 'a + FnMut(Option<f64>) -> f64>,
    range: RangeInclusive<f64>,
    integer: bool,
    decimals: Option<usize>,
    speed: Option<f64>,
    step: Option<f64>,
    suffix: String,
    label: String,
    box_width: Option<f32>,
}

impl<'a> SliderField<'a> {
    pub(super) fn new<N: emath::Numeric>(value: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self {
            get_set: Box::new(move |new: Option<f64>| {
                if let Some(new) = new {
                    *value = N::from_f64(new);
                }
                value.to_f64()
            }),
            range: range.start().to_f64()..=range.end().to_f64(),
            integer: N::INTEGRAL,
            decimals: None,
            speed: None,
            step: None,
            suffix: String::new(),
            label: String::new(),
            box_width: None,
        }
    }

    /// Digits after the point, in the box and when dragging. Integers always use none.
    /// By default 2 for ranges under 10, 1 under 100 and none above.
    pub(super) fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// How much the value changes for each point the box is dragged sideways.
    pub(super) fn speed(mut self, speed: f64) -> Self {
        self.speed = Some(speed);
        self
    }

    /// Snap the track and the arrow keys to multiples of `step` from the start of the range.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// A unit after the number, such as `"%"`, `"°"` or `" pt"`.
    pub(super) fn suffix(mut self, suffix: impl ToString) -> Self {
        self.suffix = suffix.to_string();
        self
    }

    /// The name screen readers announce. Use the visible label beside it.
    pub(super) fn label(mut self, label: impl ToString) -> Self {
        self.label = label.to_string();
        self
    }

    /// The value box's width. By default it fits the widest value in the range.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn box_width(mut self, width: f32) -> Self {
        self.box_width = Some(width);
        self
    }
}

impl Widget for SliderField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (low, high) = (*self.range.start(), *self.range.end());
        let span = high - low;
        let decimals = if self.integer {
            0
        } else {
            self.decimals.unwrap_or(if span < 10. {
                2
            } else if span < 100. {
                1
            } else {
                0
            })
        };
        let integer = self.integer;
        let step = self.step;
        let tidy = move |value: f64| {
            let value = match step {
                Some(step) if step > 0. => low + ((value - low) / step).round() * step,
                _ => value,
            };
            let value = emath::round_to_decimals(value, decimals);
            if integer { value.round() } else { value }
        };
        let font = input_font(ui);
        let box_width = self.box_width.unwrap_or_else(|| {
            let widest = [low, high]
                .iter()
                .map(|v| {
                    // Every digit measured as a 0, so "16 pt" and "24 pt" get the same box.
                    let text = format!("{v:.decimals$}{}", self.suffix)
                        .chars()
                        .map(|c| if c.is_ascii_digit() { '0' } else { c })
                        .collect::<String>();
                    ui.fonts_mut(|f| f.layout_no_wrap(text, font.clone(), WHITE).size().x)
                })
                .fold(0., f32::max);
            // Whole steps of 8 px, so boxes in neighbouring rows line up. Small, so the track
            // keeps most of the row.
            ((widest + 22.).max(56.) / 8.).ceil() * 8.
        });
        let gap = 8.;
        let width = ui.available_width().max(box_width + gap + 64.);
        let (rect, whole) = ui.allocate_exact_size(vec2(width, BOX), Sense::hover());
        let track_rect = Rect::from_min_max(
            rect.min,
            pos2(rect.right() - box_width - gap, rect.bottom()),
        );
        let box_rect = Rect::from_min_max(pos2(rect.right() - box_width, rect.top()), rect.max);
        let enabled = ui.is_enabled();
        let mut track = ui.interact(track_rect, whole.id.with("track"), Sense::click_and_drag());
        let before = (self.get_set)(None);

        // Where the knob can go, kept clear of the rounded ends.
        let knob = 9.;
        let travel = track_rect.x_range().shrink(knob + 1.);
        let position = |value: f64| {
            let t = if span > 0. {
                ((value - low) / span).clamp(0., 1.)
            } else {
                0.
            };
            emath::lerp(travel, t as f32)
        };
        let mut value = before;
        if let Some(pointer) = track.interact_pointer_pos() {
            let t = emath::remap_clamp(pointer.x, travel, 0.0..=1.) as f64;
            value = tidy(low + t * span).clamp(low.min(high), high.max(low));
        }
        if track.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    track.id,
                    EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                )
            });
            // Only the sideways arrows: up and down still move to the next control, as in
            // every other egui slider.
            let (presses, home, end) = ui.input(|i| {
                (
                    i.num_presses(Key::ArrowRight) as f64 - i.num_presses(Key::ArrowLeft) as f64,
                    i.key_pressed(Key::Home),
                    i.key_pressed(Key::End),
                )
            });
            if presses != 0. {
                let unit = 10_f64.powi(-(decimals as i32));
                let nudge = step.unwrap_or_else(|| tidy(span / 100.).max(unit));
                value = tidy(value.clamp(low, high) + presses * nudge).clamp(low, high);
            }
            if home {
                value = low;
            } else if end {
                value = high;
            }
        }
        if value != before {
            (self.get_set)(Some(value));
            track.mark_changed();
        }

        // The box. Typing or dragging it clamps only the values the person enters.
        let shown = (self.get_set)(None);
        let mut boxed = shown;
        let speed = self.speed.unwrap_or(span / 300.);
        let mut box_ui = ui.new_child(
            UiBuilder::new()
                .id_salt(whole.id.with("box"))
                .max_rect(box_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let mut field = value_box(
            &mut box_ui,
            box_rect.size(),
            DragValue::new(&mut boxed)
                .range(self.range.clone())
                .clamp_existing_to_range(false)
                .speed(speed)
                .fixed_decimals(decimals)
                .suffix(&self.suffix),
        );
        if field.changed() && boxed != shown {
            (self.get_set)(Some(if integer { boxed.round() } else { boxed }));
            field.mark_changed();
        }
        let value = (self.get_set)(None);

        // Paint the track, its filled part and the knob.
        let hot = enabled && (track.hovered() || track.dragged());
        let grow = ui.ctx().animate_bool_responsive(track.id.with("grow"), hot);
        let rail = Rect::from_center_size(track_rect.center(), vec2(track_rect.width(), 8.));
        let x = position(value);
        let p = ui.painter();
        p.rect_filled(rail, 4, if enabled { CONTROL } else { BAR });
        p.rect_filled(
            Rect::from_min_max(rail.min, pos2(x.max(rail.left() + 8.), rail.bottom())),
            4,
            if enabled { ACCENT } else { ACTIVE },
        );
        let center = pos2(x, rail.center().y);
        let radius = knob + 2. * grow;
        if enabled {
            p.circle_filled(
                center + vec2(0., 1.),
                radius + 1.,
                Color32::from_black_alpha(90),
            );
        }
        p.circle_filled(center, radius, if enabled { WHITE } else { GRAY });
        if track.has_focus() {
            p.circle_stroke(center, radius + 3., Stroke::new(2_f32, ACCENT));
        }
        if enabled {
            if track.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            } else if track.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }
        let label = self.label;
        track.widget_info(|| WidgetInfo::slider(enabled, value, &label));
        track.union(field)
    }
}

/// Ready-made colors at the top of the picker in [`color_field`], each named in its tooltip.
const PRESETS: [(&str, Color32); 8] = [
    ("White", Color32::from_rgb(255, 255, 255)),
    ("Cream", Color32::from_rgb(255, 236, 190)),
    ("Peach", Color32::from_rgb(255, 186, 146)),
    ("Rose", Color32::from_rgb(240, 138, 160)),
    ("Lavender", Color32::from_rgb(186, 160, 238)),
    ("Sky", Color32::from_rgb(138, 194, 246)),
    ("Mint", Color32::from_rgb(146, 222, 176)),
    ("Ink", Color32::from_rgb(34, 34, 40)),
];

/// A color to pick, shown as a roomy box with a swatch and its hex code. Clicking it opens a
/// friendly picker: ready-made colors, a square for lightness and strength, and a rainbow for
/// the hue. `tip` says what the color does, for example "Tints the original colors. White keeps
/// them unchanged.". The response reports a change of the color.
pub(super) fn color_field(ui: &mut Ui, color: &mut [u8; 3], tip: &str) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(ui.available_width(), BOX), Sense::click());
    let popup = response.id.with("picker");
    let open = Popup::is_id_open(ui.ctx(), popup);
    let enabled = ui.is_enabled();
    let hot = enabled && (response.hovered() || response.has_focus());
    let current = Color32::from_rgb(color[0], color[1], color[2]);
    let hex = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
    let p = ui.painter();
    let edge = if open || response.has_focus() {
        ACCENT
    } else if hot {
        GRAY
    } else {
        CONTROL
    };
    p.rect(rect, 9, FIELD, Stroke::new(1_f32, edge), StrokeKind::Inside);
    let swatch = Rect::from_min_size(rect.min + vec2(6., 6.), Vec2::splat(BOX - 12.));
    p.rect(
        swatch,
        6,
        current,
        Stroke::new(1_f32, Color32::from_white_alpha(48)),
        StrokeKind::Inside,
    );
    let ink = if hot || open { WHITE } else { MUTED };
    p.text(
        pos2(swatch.right() + 9., rect.center().y),
        Align2::LEFT_CENTER,
        &hex,
        input_font(ui),
        ink,
    );
    lucide(
        p,
        rect.right_center() - vec2(16., 0.),
        if open { CHEVRON_UP } else { CHEVRON_DOWN },
        16.,
        if hot || open { WHITE } else { GRAY },
    );
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::ColorButton, enabled, &hex));
    let response_for_popup = response.clone();
    let picked = Popup::menu(&response_for_popup)
        .id(popup)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| color_picker(ui, popup, current))
        .and_then(|r| r.inner);
    if let Some(picked) = picked
        && picked != current
    {
        *color = [picked.r(), picked.g(), picked.b()];
        response.mark_changed();
    }
    if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}

/// The inside of [`color_field`]'s popup. Returns the color picked this frame.
fn color_picker(ui: &mut Ui, id: Id, current: Color32) -> Option<Color32> {
    const WIDTH: f32 = 224.;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing = vec2(6., 10.);
    // Kept while the popup is open, so the hue survives grays, black and white.
    let mut hsv = ui
        .data(|d| d.get_temp::<(Color32, HsvaGamma)>(id))
        .filter(|(seen, _)| *seen == current)
        .map_or_else(|| HsvaGamma::from(current), |(_, hsv)| hsv);
    let mut picked = None;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (name, preset) in PRESETS {
            let (r, response) = ui.allocate_exact_size(Vec2::splat(24.), Sense::click());
            let p = ui.painter();
            p.circle(
                r.center(),
                11.,
                preset,
                Stroke::new(1_f32, Color32::from_white_alpha(48)),
            );
            if preset == current {
                p.circle_stroke(r.center(), 13., Stroke::new(2_f32, WHITE));
            } else if response.hovered() || response.has_focus() {
                p.circle_stroke(r.center(), 13., Stroke::new(2_f32, GRAY));
            }
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
            if response.on_hover_text(name).clicked() {
                hsv = HsvaGamma::from(preset);
                picked = Some(preset);
            }
        }
    });

    // Strength from left to right, lightness from bottom to top.
    let (square, response) = ui.allocate_exact_size(vec2(WIDTH, 136.), Sense::click_and_drag());
    if let Some(pointer) = response.interact_pointer_pos() {
        hsv.s = emath::remap_clamp(pointer.x, square.x_range(), 0.0..=1.);
        hsv.v = emath::remap_clamp(pointer.y, square.y_range(), 1.0..=0.);
        picked = Some(hsv.into());
    }
    const N: u32 = 12;
    let mut mesh = Mesh::default();
    for row in 0..=N {
        for column in 0..=N {
            let (x, y) = (column as f32 / N as f32, row as f32 / N as f32);
            let color = HsvaGamma {
                s: x,
                v: 1. - y,
                a: 1.,
                ..hsv
            };
            mesh.colored_vertex(square.lerp_inside(vec2(x, y)), color.into());
            if row < N && column < N {
                let i = row * (N + 1) + column;
                mesh.add_triangle(i, i + 1, i + N + 1);
                mesh.add_triangle(i + 1, i + N + 2, i + N + 1);
            }
        }
    }
    let p = ui.painter();
    p.add(mesh);
    let at = square.lerp_inside(vec2(hsv.s, 1. - hsv.v));
    p.circle_stroke(at, 7., Stroke::new(3_f32, Color32::from_black_alpha(90)));
    p.circle_stroke(at, 7., Stroke::new(2_f32, WHITE));
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Lightness"));

    // The hue, as a rainbow rail with a knob like the slider's.
    let (rail, response) = ui.allocate_exact_size(vec2(WIDTH, 22.), Sense::click_and_drag());
    let travel = rail.x_range().shrink(9.);
    if let Some(pointer) = response.interact_pointer_pos() {
        hsv.h = emath::remap_clamp(pointer.x, travel, 0.0..=1.);
        picked = Some(hsv.into());
    }
    let band = Rect::from_x_y_ranges(travel, rail.center().y - 5.0..=rail.center().y + 5.);
    let mut mesh = Mesh::default();
    for i in 0..=N * 2 {
        let t = i as f32 / (N * 2) as f32;
        let color = HsvaGamma {
            h: t,
            s: 1.,
            v: 1.,
            a: 1.,
        };
        let x = emath::lerp(band.x_range(), t);
        mesh.colored_vertex(pos2(x, band.top()), color.into());
        mesh.colored_vertex(pos2(x, band.bottom()), color.into());
        if i > 0 {
            let j = i * 2;
            mesh.add_triangle(j - 2, j - 1, j);
            mesh.add_triangle(j - 1, j + 1, j);
        }
    }
    let p = ui.painter();
    // Round ends in the colors at either end of the rainbow, which are both red.
    let red = Color32::from(HsvaGamma {
        h: 0.,
        s: 1.,
        v: 1.,
        a: 1.,
    });
    p.circle_filled(band.left_center(), 5., red);
    p.circle_filled(band.right_center(), 5., red);
    p.add(mesh);
    let knob = pos2(emath::lerp(travel, hsv.h), rail.center().y);
    p.circle_filled(knob + vec2(0., 1.), 10., Color32::from_black_alpha(90));
    p.circle_filled(knob, 9., WHITE);
    p.circle_filled(
        knob,
        6.,
        Color32::from(HsvaGamma {
            s: 1.,
            v: 1.,
            a: 1.,
            ..hsv
        }),
    );
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(if response.dragged() {
            CursorIcon::Grabbing
        } else {
            CursorIcon::PointingHand
        });
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Slider, true, "Hue"));

    let shown = picked.unwrap_or(current);
    ui.data_mut(|d| d.insert_temp(id, (shown, hsv)));
    picked
}

/// Width of the − and + buttons beside a number.
pub(super) const STEP: f32 = 30.;

/// A − or + button drawn with lines, so it looks the same in every font.
pub(super) fn step_button(ui: &mut Ui, label: &str, plus: bool, enabled: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(STEP, BOX), Sense::click());
    let response = if enabled {
        response
    } else {
        ui.interact(r, response.id.with("off"), Sense::hover())
    };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    let hot = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    p.rect_filled(r, 9, if hot { HOVER } else { CONTROL });
    let ink = Stroke::new(1.8_f32, if enabled { WHITE } else { GRAY });
    let c = r.center();
    p.line_segment([c - vec2(5., 0.), c + vec2(5., 0.)], ink);
    if plus {
        p.line_segment([c - vec2(0., 5.), c + vec2(0., 5.)], ink);
    }
    enabled && response.on_hover_text(label).clicked()
}

/// A soft card that groups related controls under a header: an icon, a title, an optional help
/// icon, and small icon actions or an on/off switch on the right.
///
/// ```ignore
/// let card = Section::new(AXES, "Transform")
///     .help("Where the object stands, which way it faces and how big it is.")
///     .action(RESET, "Reset position, rotation and size")
///     .show(ui, |ui| {
///         number(ui, "Rotation °", &mut obj.yaw, -360.0..=360., 1.);
///     });
/// if card.clicked(RESET) {
///     obj.yaw = 0.;
/// }
/// ```
pub(super) struct Section<'a> {
    icon: char,
    title: &'a str,
    help: &'a str,
    caption: &'a str,
    actions: Vec<(char, &'a str)>,
    switch: Option<&'a mut bool>,
}

/// What [`Section::show`] returns: the body's value and the header action clicked, if any.
#[allow(dead_code)]
pub(super) struct SectionOutput<R> {
    pub inner: R,
    /// The icon of the header action clicked this frame.
    pub action: Option<char>,
    pub response: Response,
}

#[allow(dead_code)]
impl<R> SectionOutput<R> {
    /// Whether the header action with this icon was clicked this frame.
    pub(super) fn clicked(&self, icon: char) -> bool {
        self.action == Some(icon)
    }
}

impl<'a> Section<'a> {
    pub(super) fn new(icon: char, title: &'a str) -> Self {
        Self {
            icon,
            title,
            help: "",
            caption: "",
            actions: Vec::new(),
            switch: None,
        }
    }

    /// A help icon after the title that explains the whole section in a tooltip.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn help(mut self, text: &'a str) -> Self {
        self.help = text;
        self
    }

    /// A muted line under the header, for a section that needs a sentence of introduction.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn caption(mut self, text: &'a str) -> Self {
        self.caption = text;
        self
    }

    /// An icon-only action on the right of the header, such as `RESET`, with a tooltip that
    /// says what it does. Actions read left to right in the order they are added.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn action(mut self, icon: char, tip: &'a str) -> Self {
        self.actions.push((icon, tip));
        self
    }

    /// An on/off switch on the right of the header. While it is off, the body is grayed out.
    // Kept for the panels, which add these as they move to sections.
    #[allow(dead_code)]
    pub(super) fn switch(mut self, on: &'a mut bool) -> Self {
        self.switch = Some(on);
        self
    }

    pub(super) fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> SectionOutput<R> {
        let Self {
            icon,
            title,
            help,
            caption: note,
            actions,
            mut switch,
        } = self;
        let mut action = None;
        let frame = Frame::new()
            .fill(SURFACE)
            .corner_radius(14)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // 8 px between rows, or 5 with the compact spacing setting.
                let compact = ui.spacing().item_spacing.y < 6.;
                ui.spacing_mut().item_spacing.y = if compact { 5. } else { 8. };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
                    ui.painter().rect_filled(r, 9, CONTROL);
                    lucide(ui.painter(), r.center(), icon, 16., WHITE);
                    // Leave room for the help icon, the actions and the switch, so a long title
                    // is shortened with … instead of pushing them out of the card.
                    let tools = actions.len() as f32 * 30.
                        + if switch.is_some() { 44. } else { 0. }
                        + if help.is_empty() { 0. } else { 26. };
                    let room = (ui.available_width() - tools).max(40.);
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.add(
                            Label::new(
                                RichText::new(title)
                                    .color(WHITE)
                                    .size(TextStyle::Body.resolve(ui.style()).size + 1.)
                                    .strong(),
                            )
                            .truncate()
                            .selectable(false),
                        );
                    });
                    if !help.is_empty() {
                        help_icon(ui, help);
                    }
                    right(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        if let Some(on) = switch.as_deref_mut() {
                            toggle(ui, on, title);
                            ui.add_space(4.);
                        }
                        for &(icon, tip) in actions.iter().rev() {
                            if icon_action(ui, icon, tip).clicked() {
                                action = Some(icon);
                            }
                        }
                    });
                });
                if !note.is_empty() {
                    caption(ui, note);
                }
                let on = switch.is_none_or(|on| *on);
                ui.add_enabled_ui(on, body).inner
            });
        SectionOutput {
            inner: frame.inner,
            action,
            response: frame.response,
        }
    }
}

/// Width of the name column in [`field_row`], the same for every row of a panel.
fn label_width(ui: &Ui) -> f32 {
    (ui.available_width() * 0.36).clamp(80., 150.)
}

fn field_name(ui: &mut Ui, label: &str, help: &str) {
    ui.spacing_mut().item_spacing.x = 5.;
    // A long name wraps early enough to keep its help icon inside the name column.
    let room = ui.available_width() - if help.is_empty() { 0. } else { 23. };
    ui.scope(|ui| {
        ui.set_max_width(room.max(20.));
        ui.add(
            Label::new(RichText::new(label).color(MUTED))
                .wrap()
                .selectable(false),
        );
    });
    if !help.is_empty() {
        help_icon(ui, help);
    }
}

/// A labelled row: the name and an optional help icon on the left, the control filling the rest
/// of the row. Pass `""` for no help. Names line up from row to row.
///
/// `field_row(ui, "Hit radius", "How close the player can walk before bumping into it.", |ui| …)`
pub(super) fn field_row<R>(
    ui: &mut Ui,
    label: &str,
    help: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.horizontal(|ui| {
        let width = label_width(ui);
        ui.allocate_ui_with_layout(
            vec2(width, BOX),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_width(width);
                field_name(ui, label, help);
            },
        );
        ui.scope(|ui| {
            ui.set_min_height(BOX);
            add(ui)
        })
        .inner
    })
}

/// A field with its name (and an optional help icon) above a full-width control, for wide
/// controls such as a message box or a row of choices.
pub(super) fn field_stack<R>(
    ui: &mut Ui,
    label: &str,
    help: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.;
        ui.horizontal(|ui| field_name(ui, label, help));
        add(ui)
    })
}

/// A muted line of explanation, smaller than body text, that wraps to the width available.
/// Put it under the field it explains.
pub(super) fn caption(ui: &mut Ui, text: &str) -> Response {
    let size = TextStyle::Body.resolve(ui.style()).size - 1.;
    let label = Label::new(RichText::new(text).color(GRAY).size(size)).wrap();
    if ui.layout().horizontal_justify() {
        // A justified layout would stretch the words apart.
        ui.with_layout(Layout::top_down(Align::Min), |ui| ui.add(label))
            .inner
    } else {
        ui.add(label)
    }
}

/// A small question mark that explains a field in a tooltip. It takes clicks, so clicking it
/// inside a row that flips a switch only shows the explanation.
pub(super) fn help_icon(ui: &mut Ui, text: &str) -> Response {
    // Not focusable: Tab moves between controls, not explanations.
    let (r, response) = ui.allocate_exact_size(Vec2::splat(18.), Sense::CLICK);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    let lit = response.hovered();
    lucide(
        ui.painter(),
        r.center(),
        HELP,
        14.,
        if lit { WHITE } else { GRAY },
    );
    response.on_hover_text(text)
}

/// Paints an icon action over its response's rect. See [`icon_action`].
fn paint_icon_action(ui: &Ui, response: Response, icon: char, tip: &str, size: f32) -> Response {
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip));
    let lit = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    if enabled && response.is_pointer_button_down_on() {
        p.rect_filled(response.rect, 8, ACTIVE);
    } else if lit {
        p.rect_filled(response.rect, 8, HOVER);
    }
    let ink = if !enabled {
        GRAY.gamma_multiply(0.6)
    } else if lit {
        WHITE
    } else {
        MUTED
    };
    lucide(p, response.rect.center(), icon, size, ink);
    response.on_hover_text(tip).on_disabled_hover_text(tip)
}

/// A small icon-only button with no background until hovered, and a tooltip that says what it
/// does, such as `icon_action(ui, COPY, "Duplicate")`.
pub(super) fn icon_action(ui: &mut Ui, icon: char, tip: &str) -> Response {
    let (_, response) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
    paint_icon_action(ui, response, icon, tip, 16.)
}

/// The circular-arrow Reset action for a section header. `tip` says what goes back to its
/// default, for example "Reset position, rotation and size".
#[allow(dead_code)]
pub(super) fn reset_button(ui: &mut Ui, tip: &str) -> bool {
    icon_action(ui, RESET, tip).clicked()
}

/// A secondary action: an icon and a short name, with no background until hovered.
pub(super) fn quiet_button(ui: &mut Ui, icon: char, label: &str) -> Response {
    let id = ui.next_auto_id();
    let hot = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.enabled() && (r.hovered() || r.has_focus()));
    let ink = if hot { WHITE } else { MUTED };
    let glyph = id.with("icon");
    let button = Button::new((
        Atom::custom(glyph, Vec2::splat(16.)),
        RichText::new(label).color(ink),
    ))
    .frame_when_inactive(false)
    .min_size(vec2(0., 30.))
    .atom_ui(ui);
    if let Some(rect) = button.rect(glyph) {
        lucide(ui.painter(), rect.center(), icon, 15., ink);
    }
    button.response
}

/// The main action of a dialog or a section, white with dark text, a little grayer under the
/// pointer. Use one at most per place.
pub(super) fn primary_button(ui: &mut Ui, label: &str) -> Response {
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
    ui.add(
        Button::new(RichText::new(label).color(FIELD).strong())
            .fill(fill)
            .min_size(vec2(0., BOX)),
    )
}

/// A row of a list, drawn like the rows of Objects: an icon and a name, white while selected and
/// lit under the pointer, an optional muted `detail` on the right (pass `""` for none), then small
/// icon actions with a tooltip each. Returns the row's response, which is clicked to select it,
/// and the action clicked this frame, if any.
///
/// ```ignore
/// let (row, action) = list_row(ui, TEXT, &layer.text, selected, "", &[(TRASH, "Delete layer")]);
/// if row.clicked() { selected = i; }
/// if action == Some(TRASH) { … }
/// ```
// Kept for the panels, which add these as they move to sections.
#[allow(dead_code)]
pub(super) fn list_row(
    ui: &mut Ui,
    icon: char,
    name: &str,
    selected: bool,
    detail: &str,
    actions: &[(char, &str)],
) -> (Response, Option<char>) {
    let (rect, space) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let enabled = ui.is_enabled();
    // From the order of widgets, so it stays the same while the list scrolls.
    let id = space.id.with("row");
    let mut right = rect.right() - 4.;
    let mut picked = None;
    let mut spots = Vec::new();
    for (k, &(glyph, tip)) in actions.iter().enumerate().rev() {
        let spot = Rect::from_min_max(
            pos2(right - 28., rect.center().y - 14.),
            pos2(right, rect.center().y + 14.),
        );
        right = spot.left() - 2.;
        let response = ui.interact(spot, id.with(k), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip));
        if response.clicked() {
            picked = Some(glyph);
        }
        spots.push((spot, glyph, response.on_hover_text(tip)));
    }
    let hit = Rect::from_min_max(rect.min, pos2(right, rect.bottom()));
    let response = ui.interact(hit, id, Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, name));
    let hot = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 10, WHITE);
    } else if hot {
        p.rect_filled(rect, 10, HOVER);
    }
    if response.has_focus() {
        focus_ring(p, rect, 10.);
    }
    let (ink, soft) = if selected {
        (FIELD, HOVER)
    } else {
        (WHITE, MUTED)
    };
    let glyph_ink = if selected {
        FIELD
    } else if hot {
        WHITE
    } else {
        MUTED
    };
    lucide(p, rect.left_center() + vec2(20., 0.), icon, 16., glyph_ink);
    let font = TextStyle::Body.resolve(ui.style());
    let mut text_end = right - 6.;
    if !detail.is_empty() {
        let galley = p.layout_no_wrap(detail.into(), font.clone(), soft);
        let at = pos2(
            text_end - galley.size().x,
            rect.center().y - galley.size().y / 2.,
        );
        text_end = at.x - 10.;
        p.galley(at, galley, soft);
    }
    let clip =
        Rect::from_min_max(rect.min, pos2(text_end, rect.bottom())).intersect(ui.clip_rect());
    let mut galley = p.layout_no_wrap(name.into(), font, ink);
    let room = text_end - (rect.left() + 40.);
    if galley.size().x > room {
        // Too long: end the name with … instead of cutting it off.
        let mut job = text::LayoutJob::simple_singleline(
            name.into(),
            TextStyle::Body.resolve(ui.style()),
            ink,
        );
        job.wrap = text::TextWrapping::truncate_at_width(room.max(10.));
        galley = ui.fonts_mut(|f| f.layout_job(job));
    }
    let p = ui.painter().with_clip_rect(clip);
    p.galley(
        pos2(rect.left() + 40., rect.center().y - galley.size().y / 2.),
        galley,
        ink,
    );
    let p = ui.painter();
    for (spot, glyph, response) in spots {
        let lit = enabled && (response.hovered() || response.has_focus());
        if lit {
            p.rect_filled(
                spot,
                8,
                if selected {
                    Color32::from_gray(222)
                } else {
                    ACTIVE
                },
            );
        }
        let color = match (selected, lit) {
            (true, _) => FIELD,
            (false, true) => WHITE,
            (false, false) => MUTED,
        };
        lucide(
            p,
            spot.center(),
            glyph,
            15.,
            if enabled { color } else { GRAY },
        );
    }
    (response, picked)
}

/// Draws a bare on/off switch and flips `on` when clicked. `label` names it for screen readers.
pub(super) fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(38., 22.), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    paint_switch(ui, rect, *on, response.id, response.hovered());
    if response.has_focus() {
        focus_ring(ui.painter(), rect, rect.height() * 0.5);
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, *on, label));
    response
}

/// The accent ring around a control of your own while it has the keyboard, drawn just outside
/// `rect` with corners that follow its `radius`.
pub(super) fn focus_ring(p: &Painter, rect: Rect, radius: f32) {
    p.rect_stroke(
        rect.expand(2.),
        radius + 2.,
        Stroke::new(2_f32, ACCENT),
        StrokeKind::Outside,
    );
}

/// Paints a switch into `rect`: the accent color with the knob on the right when on.
pub(super) fn paint_switch(ui: &Ui, rect: Rect, on: bool, id: Id, hot: bool) {
    let enabled = ui.is_enabled();
    let t = ui.ctx().animate_bool_responsive(id.with("switch"), on);
    let track = if !enabled {
        BAR
    } else if on {
        ACCENT
    } else if hot {
        HOVER
    } else {
        ACTIVE
    };
    let p = ui.painter();
    p.rect_filled(rect, rect.height() * 0.5, track);
    let radius = rect.height() * 0.5 - 3.;
    let x = emath::lerp(rect.left() + 3. + radius..=rect.right() - 3. - radius, t);
    let knob = if !enabled {
        GRAY
    } else if on || hot {
        WHITE
    } else {
        MUTED
    };
    p.circle_filled(pos2(x, rect.center().y), radius, knob);
}

/// An on/off setting: its name (and an optional help icon) on the left and a switch on the
/// right. Clicking anywhere on the row flips it. Pass `""` for no help.
pub(super) fn switch(ui: &mut Ui, on: &mut bool, label: &str, help: &str) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(ui.available_width(), BOX), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    let hot = enabled && response.hovered();
    let pill = Rect::from_min_size(rect.right_center() - vec2(38., 11.), vec2(38., 22.));
    let mut text = ui.new_child(
        UiBuilder::new()
            .id_salt(response.id.with("name"))
            .max_rect(Rect::from_min_max(
                rect.min,
                pos2(pill.left() - 8., rect.bottom()),
            ))
            .layout(Layout::left_to_right(Align::Center)),
    );
    text.spacing_mut().item_spacing.x = 5.;
    let ink = if !enabled {
        GRAY
    } else if hot {
        WHITE
    } else {
        MUTED
    };
    // Not selectable, so a click on the name reaches the row.
    text.add(
        Label::new(RichText::new(label).color(ink))
            .truncate()
            .selectable(false),
    );
    if !help.is_empty() {
        help_icon(&mut text, help);
    }
    paint_switch(ui, pill, *on, response.id, hot);
    if response.has_focus() {
        focus_ring(ui.painter(), pill, pill.height() * 0.5);
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, *on, label));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = vec2(400., 120.);

    /// Draws one slider at the top left of an empty screen and returns its response.
    fn frame<N: emath::Numeric>(
        ctx: &Context,
        value: &mut N,
        range: RangeInclusive<N>,
        enabled: bool,
        events: Vec<Event>,
    ) -> (Response, FullOutput) {
        let mut response = None;
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    if !enabled {
                        ui.disable();
                    }
                    response = Some(ui.add(SliderField::new(value, range.clone()).label("Fog")));
                });
            },
        );
        (response.unwrap(), output)
    }

    /// Moves to `pos`, presses and releases, all in one frame as at a low frame rate.
    fn click(pos: Pos2) -> Vec<Event> {
        let mut events = vec![Event::PointerMoved(pos)];
        events.extend([true, false].map(|pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }));
        events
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

    fn context() -> Context {
        let ctx = Context::default();
        style(&ctx);
        ctx
    }

    #[test]
    fn dragging_and_clicking_the_track_stay_in_range() {
        let ctx = context();
        let mut fog = 0.5_f32;
        let (response, _) = frame(&ctx, &mut fog, 0.0..=2., true, vec![]);
        let track = response.rect;
        let y = track.center().y;
        // Clicking the start of the track picks the smallest value.
        frame(&ctx, &mut fog, 0.0..=2., true, click(pos2(5., y)));
        assert_eq!(fog, 0.);
        // Drag right, past the end of the track and onto the box.
        let mut x = 5.;
        frame(
            &ctx,
            &mut fog,
            0.0..=2.,
            true,
            vec![Event::PointerButton {
                pos: pos2(x, y),
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
        );
        let mut seen = Vec::new();
        while x < track.right() {
            x += 40.;
            frame(
                &ctx,
                &mut fog,
                0.0..=2.,
                true,
                vec![Event::PointerMoved(pos2(x, y))],
            );
            seen.push(fog);
        }
        frame(
            &ctx,
            &mut fog,
            0.0..=2.,
            true,
            click(pos2(x, y))[2..].to_vec(),
        );
        assert!(seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
        assert!(seen.iter().any(|&v| v > 0.3 && v < 1.7), "{seen:?}");
        assert_eq!(fog, 2.);
    }

    #[test]
    fn the_value_box_takes_typed_numbers_within_the_range() {
        for (typed, expected) in [("150", 150), ("900", 200)] {
            let ctx = context();
            let mut amount = 100_u32;
            let (response, _) = frame(&ctx, &mut amount, 0..=200, true, vec![]);
            let field = response.rect.right_center() - vec2(20., 0.);
            frame(&ctx, &mut amount, 0..=200, true, click(field));
            // Clicking turns the box into a text box with its number selected.
            frame(&ctx, &mut amount, 0..=200, true, vec![]);
            frame(
                &ctx,
                &mut amount,
                0..=200,
                true,
                vec![Event::Text(typed.into()), press(Key::Enter)],
            );
            frame(&ctx, &mut amount, 0..=200, true, vec![]);
            assert_eq!(amount, expected, "typed {typed}");
        }
    }

    #[test]
    fn loaded_values_outside_the_range_wait_for_an_edit() {
        let ctx = context();
        let mut storm = 3.25_f32;
        let (response, output) = frame(&ctx, &mut storm, 0.0..=2., true, vec![]);
        for _ in 0..3 {
            frame(&ctx, &mut storm, 0.0..=2., true, vec![]);
        }
        assert_eq!(storm, 3.25);
        // The box shows the loaded value as it is.
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "3.25"))
        );
        // Keyboard steps start from the end of the range.
        let mut events = vec![Event::PointerMoved(response.rect.left_center())];
        events.push(press(Key::Tab));
        frame(&ctx, &mut storm, 0.0..=2., true, events);
        frame(
            &ctx,
            &mut storm,
            0.0..=2.,
            true,
            vec![press(Key::ArrowLeft)],
        );
        assert_eq!(storm, 1.98);
        let mut levels = 9_u8;
        frame(&ctx, &mut levels, 12..=16, true, vec![]);
        assert_eq!(levels, 9);
    }

    #[test]
    fn whole_numbers_step_by_one_and_disabled_sliders_ignore_clicks() {
        let ctx = context();
        let mut size = 14_u8;
        let (response, _) = frame(&ctx, &mut size, 12..=16, false, vec![]);
        let end = pos2(response.rect.left() + 2., response.rect.center().y);
        frame(&ctx, &mut size, 12..=16, false, click(end));
        assert_eq!(size, 14);
        frame(&ctx, &mut size, 12..=16, true, vec![]);
        let (_, output) = frame(&ctx, &mut size, 12..=16, true, vec![press(Key::Tab)]);
        let focused = output.platform_output.events.iter().find_map(|e| match e {
            output::OutputEvent::FocusGained(info) => Some(info.clone()),
            _ => None,
        });
        let focused = focused.expect("the track takes keyboard focus");
        assert_eq!(focused.typ, WidgetType::Slider);
        assert_eq!(focused.label.as_deref(), Some("Fog"));
        // A frame later the track holds on to the sideways arrows.
        frame(&ctx, &mut size, 12..=16, true, vec![]);
        frame(&ctx, &mut size, 12..=16, true, vec![press(Key::ArrowRight)]);
        assert_eq!(size, 15);
        // Home and End jump to the ends of the range.
        frame(&ctx, &mut size, 12..=16, true, vec![press(Key::End)]);
        assert_eq!(size, 16);
        frame(&ctx, &mut size, 12..=16, true, vec![press(Key::Home)]);
        assert_eq!(size, 12);
        frame(&ctx, &mut size, 12..=16, true, vec![press(Key::ArrowRight)]);
        assert_eq!(size, 13);
        // Up and down move between controls, so they leave the value alone.
        for key in [Key::ArrowUp, Key::ArrowDown] {
            frame(&ctx, &mut size, 12..=16, true, vec![press(key)]);
            assert_eq!(size, 13, "{key:?}");
        }
        frame(&ctx, &mut size, 12..=16, true, click(end));
        assert_eq!(size, 12);
    }

    /// Runs one frame of `add` on an empty screen.
    fn show(ctx: &Context, events: Vec<Event>, mut add: impl FnMut(&mut Ui)) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400., 300.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| add(ui));
            },
        )
    }

    fn find(output: &FullOutput, text: &str) -> Pos2 {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == text => {
                    Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {text:?}"))
    }

    #[test]
    fn sections_report_header_actions_and_gray_out_while_switched_off() {
        let ctx = context();
        // Returns the output, the header action clicked and whether the body was enabled.
        let frame = |on: &mut bool, events| {
            let (mut action, mut enabled, mut amount) = (None, false, 50_u32);
            let output = show(&ctx, events, |ui| {
                let card = Section::new(WIND, "Wind")
                    .help("How hard the wind blows")
                    .action(RESET, "Reset wind")
                    .switch(on)
                    .show(ui, |ui| {
                        enabled = ui.is_enabled();
                        slider_row(ui, "Amount", &mut amount, 0..=100, 1., 0, "%");
                    });
                action = card.action;
            });
            (output, action, enabled)
        };
        let mut on = true;
        frame(&mut on, vec![]);
        let (output, _, enabled) = frame(&mut on, vec![]);
        assert!(enabled);
        let reset = find(&output, &RESET.to_string());
        assert_eq!(frame(&mut on, click(reset)).1, Some(RESET));
        assert_eq!(frame(&mut on, vec![]).1, None);
        // The switch sits right of the actions, at the end of the header.
        frame(&mut on, click(pos2(reset.x + 40., reset.y)));
        assert!(!on);
        assert!(!frame(&mut on, vec![]).2, "the body follows the switch");
    }

    #[test]
    fn switches_flip_from_their_name_and_search_clears() {
        let ctx = context();
        let mut on = false;
        show(&ctx, vec![], |ui| {
            switch(ui, &mut on, "Reduce motion", "Fewer animations");
        });
        let output = show(&ctx, vec![], |ui| {
            switch(ui, &mut on, "Reduce motion", "Fewer animations");
        });
        let name = find(&output, "Reduce motion");
        show(&ctx, click(name), |ui| {
            switch(ui, &mut on, "Reduce motion", "Fewer animations");
        });
        assert!(on);

        let mut text = String::from("oak");
        show(&ctx, vec![], |ui| {
            search_box(ui, &mut text, "Search objects…");
        });
        let output = show(&ctx, vec![], |ui| {
            search_box(ui, &mut text, "Search objects…");
        });
        // Roomy: at least 32 px tall.
        let field = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Rect(r) if r.fill == FIELD => Some(r.rect),
                _ => None,
            })
            .unwrap();
        assert!(field.height() >= BOX, "{field:?}");
        // Clicking it to type lights its edge in the accent color.
        show(&ctx, click(field.left_center() + vec2(60., 0.)), |ui| {
            search_box(ui, &mut text, "Search objects…");
        });
        let output = show(&ctx, vec![], |ui| {
            search_box(ui, &mut text, "Search objects…");
        });
        assert!(output.shapes.iter().any(|s| matches!(
            &s.shape,
            Shape::Rect(r) if r.fill == FIELD && r.stroke.color == ACCENT
        )));
        let clear = find(&output, &CLOSE.to_string());
        show(&ctx, click(clear), |ui| {
            search_box(ui, &mut text, "Search objects…");
        });
        assert!(text.is_empty());
    }

    #[test]
    fn every_box_to_type_into_in_properties_is_roomy() {
        let ctx = context();
        let mut ed = Editor::new(Level::empty(), None);
        ed.add(Kind::Sign);
        let sign = ed.level.objects.last_mut().unwrap();
        sign.settings.interaction = Interaction::Exit;
        sign.settings.message = "Follow the river".into();
        for selected in [true, false] {
            if !selected {
                ed.selected.set(None);
            }
            let mut output = None;
            for _ in 0..2 {
                output = Some(ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 1400.))),
                        ..Default::default()
                    },
                    |ctx| {
                        properties::inspector(ctx, &mut ed, &mut panels::Panels::default());
                    },
                ));
            }
            // Text boxes, number boxes and dropdowns all have the dark inside.
            let boxes = output
                .unwrap()
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    Shape::Rect(r) if r.fill == FIELD => Some(r.rect),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert!(boxes.len() >= if selected { 10 } else { 2 }, "{boxes:?}");
            for rect in boxes {
                assert!(rect.height() >= BOX - 0.5, "{rect:?} is too small");
            }
        }
    }

    /// Where the text was drawn.
    fn text_rect(output: &FullOutput, text: &str) -> Rect {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == text => {
                    Some(Rect::from_min_size(t.pos, t.galley.size()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {text:?}"))
    }

    #[test]
    fn number_rows_keep_loaded_values_and_line_up_their_name() {
        let ctx = context();
        let mut yaw = 400_f32;
        let mut changed = false;
        let mut output = None;
        for _ in 0..2 {
            output = Some(show(&ctx, vec![], |ui| {
                changed |= number(ui, "Rotation °", &mut yaw, -360.0..=360., 1.).changed();
            }));
        }
        let output = output.unwrap();
        assert_eq!(yaw, 400., "a loaded value waits for an edit");
        assert!(!changed);
        let name = text_rect(&output, "Rotation °");
        let shown = text_rect(&output, "400.00");
        assert!(
            (name.center().y - shown.center().y).abs() < 2.,
            "{name:?} {shown:?}"
        );
        // Typing a number reports the change and keeps it in range.
        show(&ctx, click(shown.center()), |ui| {
            number(ui, "Rotation °", &mut yaw, -360.0..=360., 1.);
        });
        show(&ctx, vec![], |ui| {
            number(ui, "Rotation °", &mut yaw, -360.0..=360., 1.);
        });
        show(
            &ctx,
            vec![Event::Text("500".into()), press(Key::Enter)],
            |ui| {
                changed |= number(ui, "Rotation °", &mut yaw, -360.0..=360., 1.).changed();
            },
        );
        assert!(changed);
        assert_eq!(yaw, 360.);
    }

    #[test]
    fn help_icons_explain_without_flipping_the_switch_and_stay_by_their_name() {
        let ctx = context();
        let mut on = false;
        let help = "Turns off pops, bounces, sparkles and swaying pictures";
        let mut output = None;
        for events in [vec![], vec![]] {
            output = Some(show(&ctx, events, |ui| {
                switch(ui, &mut on, "Reduce motion", help);
            }));
        }
        let icon = text_rect(&output.unwrap(), &HELP.to_string());
        show(&ctx, click(icon.center()), |ui| {
            switch(ui, &mut on, "Reduce motion", help);
        });
        assert!(!on, "the help icon only explains");

        // In a narrow row, a long name wraps and its help icon stays in the name column, so the
        // control lines up with the rows above and below.
        let mut amount = 1_f32;
        let (mut long, mut short) = (Rect::NOTHING, Rect::NOTHING);
        let mut output = None;
        for _ in 0..2 {
            output = Some(show(&ctx, vec![], |ui| {
                // As wide as a section in the Properties panel.
                ui.allocate_ui(vec2(236., 200.), |ui| {
                    long = field_row(ui, "Frame rate and pixel size", help, |ui| {
                        ui.add(SliderField::new(&mut amount, 0.0..=2.))
                    })
                    .inner
                    .rect;
                    short = field_row(ui, "Fog", "", |ui| {
                        ui.add(SliderField::new(&mut amount, 0.0..=2.))
                    })
                    .inner
                    .rect;
                });
            }));
        }
        let icon = text_rect(&output.unwrap(), &HELP.to_string());
        assert!(icon.right() < long.left(), "{icon:?} {long:?}");
        assert_eq!(long.x_range(), short.x_range());
        assert!(long.right() <= 8. + 236., "{long:?}");
    }

    #[test]
    fn colors_are_picked_from_ready_made_swatches_or_the_square() {
        let ctx = context();
        // No fade-in, so the swatches show their own colors.
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut tint = [255_u8, 255, 255];
        let frame = |tint: &mut [u8; 3], events| {
            let mut response = None;
            let output = show(&ctx, events, |ui| {
                response = Some(color_field(ui, tint, "Tints the original colors"));
            });
            (output, response.unwrap())
        };
        frame(&mut tint, vec![]);
        let (output, field) = frame(&mut tint, vec![]);
        assert_eq!(field.rect.height(), BOX);
        assert!(!field.changed());
        // The box names the color by its hex code.
        text_rect(&output, "#FFFFFF");
        frame(&mut tint, click(field.rect.center()));
        let (output, _) = frame(&mut tint, vec![]);
        let peach = PRESETS[2].1;
        let swatch = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Circle(c) if c.fill == peach => Some(c.center),
                _ => None,
            })
            .expect("the picker shows the ready-made colors");
        let (_, field) = frame(&mut tint, click(swatch));
        assert_eq!(tint, [peach.r(), peach.g(), peach.b()]);
        assert!(field.changed());
        // The picker stays open, and the bottom of the square is black.
        let (output, _) = frame(&mut tint, vec![]);
        let square = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Mesh(m) if m.vertices.len() > 100 => Some(m.calc_bounds()),
                _ => None,
            })
            .expect("the picker stays open after a pick");
        frame(&mut tint, click(square.center_bottom() - vec2(0., 1.)));
        assert!(tint.iter().all(|&c| c < 8), "{tint:?}");
        let (output, _) = frame(&mut tint, vec![]);
        let hex = format!("#{:02X}{:02X}{:02X}", tint[0], tint[1], tint[2]);
        text_rect(&output, &hex);
    }

    #[test]
    fn choices_pick_their_option_and_text_areas_start_at_the_top() {
        let ctx = context();
        let mut role = 0_u8;
        let mut changed = false;
        let mut frame = |events| {
            show(&ctx, events, |ui| {
                for (i, (icon, name)) in [(BAN, "Nothing"), (FLAG, "Checkpoint")]
                    .into_iter()
                    .enumerate()
                {
                    changed |= choice(ui, &mut role, i as u8, icon, name).changed();
                }
            })
        };
        frame(vec![]);
        let output = frame(vec![]);
        frame(click(text_rect(&output, "Checkpoint").center()));
        // The chosen entry has a check mark at its end.
        let output = frame(vec![]);
        let (check, name) = (
            text_rect(&output, &CHECK.to_string()),
            text_rect(&output, "Checkpoint"),
        );
        assert!(check.left() > name.right());
        assert!((check.center().y - name.center().y).abs() < 3.);
        assert_eq!(role, 1);
        assert!(changed);

        let mut text = String::from("Welcome to the camp");
        let mut area = None;
        let mut output = None;
        for _ in 0..2 {
            output = Some(show(&ctx, vec![], |ui| {
                area = Some(
                    text_area(
                        ui,
                        TextEdit::multiline(&mut text)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    )
                    .response
                    .rect,
                );
            }));
        }
        let area = area.unwrap();
        let words = text_rect(&output.unwrap(), "Welcome to the camp");
        assert!(area.height() > 2. * BOX, "{area:?}");
        assert!(words.top() - area.top() < 12., "{words:?} in {area:?}");
    }

    #[test]
    fn list_rows_select_from_the_name_and_report_their_actions() {
        let ctx = context();
        let names = ["Start game", "Collect all the sparks"];
        let frame = |selected: &mut usize, events| {
            let mut action = None;
            let output = show(&ctx, events, |ui| {
                for (i, name) in names.into_iter().enumerate() {
                    let (row, picked) = list_row(
                        ui,
                        TEXT,
                        name,
                        *selected == i,
                        "Text",
                        &[(TRASH, "Delete layer")],
                    );
                    if row.clicked() {
                        *selected = i;
                    }
                    action = action.or(picked.map(|icon| (i, icon)));
                }
            });
            (output, action)
        };
        let mut selected = 0;
        frame(&mut selected, vec![]);
        let (output, _) = frame(&mut selected, vec![]);
        // The chosen row is white with dark words, like a selected object.
        assert!(output.shapes.iter().any(|s| matches!(
            &s.shape,
            Shape::Rect(r) if r.fill == WHITE && r.rect.height() == ROW
        )));
        let second = text_rect(&output, names[1]);
        let (_, action) = frame(&mut selected, click(second.center()));
        assert_eq!((selected, action), (1, None));
        let trash = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == TRASH.to_string() => {
                    Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                }
                _ => None,
            })
            .next_back()
            .unwrap();
        let (_, action) = frame(&mut selected, click(trash));
        assert_eq!(action, Some((1, TRASH)));
        assert_eq!(selected, 1, "the action doesn't select the row");
    }

    #[test]
    fn the_primary_button_dims_under_the_pointer() {
        let ctx = context();
        let fills = |events| {
            let mut rect = Rect::NOTHING;
            let output = show(&ctx, events, |ui| {
                rect = primary_button(ui, "Apply").rect;
            });
            let fill = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Rect(r) if r.rect.intersects(rect) && r.rect.height() < 2. * BOX => {
                        Some(r.fill)
                    }
                    _ => None,
                })
                .unwrap();
            (rect, fill)
        };
        let (rect, idle) = fills(vec![]);
        assert_eq!(idle, WHITE);
        assert_eq!(rect.height(), BOX);
        fills(vec![Event::PointerMoved(rect.center())]);
        let (_, hot) = fills(vec![]);
        assert_ne!(hot, WHITE);
    }

    #[test]
    fn sliders_with_numbers_of_the_same_length_line_up() {
        let ctx = context();
        let (mut editor, mut script) = (14_u8, 15_u8);
        let mut output = None;
        for _ in 0..2 {
            output = Some(show(&ctx, vec![], |ui| {
                for (value, range) in [(&mut editor, 12..=16), (&mut script, 12..=24)] {
                    field_row(ui, "Editor text", "", |ui| {
                        ui.add(SliderField::new(value, range).suffix(" pt"))
                    });
                }
            }));
        }
        // The value boxes, the only dark rects.
        let boxes = output
            .unwrap()
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                Shape::Rect(r) if r.fill == FIELD => Some(r.rect),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(boxes.len(), 2, "{boxes:?}");
        assert_eq!(boxes[0].x_range(), boxes[1].x_range());
    }

    #[test]
    fn segments_keep_their_names_in_narrow_places() {
        let ctx = context();
        let choices = [
            ("Nothing", BAN),
            ("Checkpoint", FLAG),
            ("Exit level", LOG_OUT),
        ];
        for (width, stacked) in [(400., false), (236., true)] {
            let mut output = None;
            for _ in 0..2 {
                output = Some(show(&ctx, vec![], |ui| {
                    ui.allocate_ui(vec2(width, 100.), |ui| {
                        segments(ui, "on-e", &choices, Some(1));
                    });
                }));
            }
            let output = output.unwrap();
            let name = text_rect(&output, "Checkpoint");
            let icon = text_rect(&output, &FLAG.to_string());
            if stacked {
                assert!(icon.bottom() <= name.top() + 2., "{icon:?} above {name:?}");
            } else {
                assert!(icon.right() <= name.left(), "{icon:?} before {name:?}");
            }
        }
    }
}
