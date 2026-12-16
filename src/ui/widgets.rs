//! Controls shared by the editor panels: titles, tabs, choices, numbers and sliders.
use super::*;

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

pub(super) fn number(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
) -> Response {
    ui.horizontal(|ui| {
        ui.colored_label(MUTED, label);
        right(ui, |ui| {
            value_box(
                ui,
                vec2(110., BOX),
                DragValue::new(value)
                    .speed(speed)
                    .range(range)
                    .fixed_decimals(2),
            );
        });
    })
    .response
}

/// A row of equal choices filling the width, each with an icon before its name.
/// Returns the choice clicked this frame.
pub(super) fn segments(
    ui: &mut Ui,
    id: &str,
    choices: &[(&str, char)],
    chosen: Option<usize>,
) -> Option<usize> {
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.), Sense::hover());
    ui.painter().rect_filled(track, 12, FIELD);
    let inner = track.shrink(3.);
    let gap = 3.;
    let n = choices.len() as f32;
    let width = (inner.width() - gap * (n - 1.)) / n;
    let font = TextStyle::Body.resolve(ui.style());
    let mut picked = None;
    for (i, &(label, glyph)) in choices.iter().enumerate() {
        let r = Rect::from_min_size(
            inner.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, inner.height()),
        );
        let response = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let on = chosen == Some(i);
        let hot = response.hovered();
        let p = ui.painter();
        if on {
            p.rect_filled(r, 9, WHITE);
        } else if hot {
            p.rect_filled(r, 9, CONTROL);
        }
        let ink = if on {
            FIELD
        } else if hot {
            WHITE
        } else {
            MUTED
        };
        let galley = p.layout_no_wrap(label.into(), font.clone(), ink);
        let (glyph_size, space) = (15., 5.);
        let total = glyph_size + space + galley.size().x;
        if total + 4. <= width {
            let left = r.center().x - total / 2.;
            lucide(
                p,
                pos2(left + glyph_size / 2., r.center().y),
                glyph,
                glyph_size,
                ink,
            );
            p.galley(
                pos2(
                    left + glyph_size + space,
                    r.center().y - galley.size().y / 2.,
                ),
                galley,
                ink,
            );
        } else {
            // Too narrow for both, so keep the icon and name it in the tooltip.
            lucide(p, r.center(), glyph, glyph_size, ink);
        }
        response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, label));
        if response.on_hover_text(label).clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A labelled slider with a roomy number box beside it.
pub(super) fn slider_row<N: emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    speed: f64,
    decimals: usize,
    suffix: &str,
) -> Response {
    ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        ui.allocate_ui_with_layout(vec2(76., BOX), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(76.);
            ui.colored_label(MUTED, label);
        });
        ui.spacing_mut().slider_width = (ui.available_width() - 66. - gap * 2.).max(40.);
        ui.add(
            Slider::new(value, range.clone())
                .show_value(false)
                .clamping(SliderClamping::Edits),
        );
        value_box(
            ui,
            vec2(66., BOX),
            DragValue::new(value)
                .range(range)
                .clamp_existing_to_range(false)
                .speed(speed)
                .fixed_decimals(decimals)
                .suffix(suffix),
        );
    })
    .response
}

/// Height of the number and text boxes in Properties.
pub(super) const BOX: f32 = 32.;

/// A number or text box at the given size, with slightly larger text.
pub(super) fn value_box(ui: &mut Ui, size: Vec2, widget: impl Widget) -> Response {
    ui.scope(|ui| {
        let body = TextStyle::Body.resolve(ui.style()).size;
        ui.style_mut().override_font_id = Some(FontId::proportional(body + 1.));
        ui.add_sized(size, widget)
    })
    .inner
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
    let hot = enabled && response.hovered();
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
