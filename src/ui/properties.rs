//! The Properties panel: the selected object, terrain brushes, the level, its land and weather.
use super::*;
use crate::camp::{Crop, Fence, Roof, Span};
use std::{ops::RangeInclusive, path::PathBuf};

/// Narrowest Properties can be dragged, so every choice keeps its icon and name and names such
/// as "Bay width" keep their help icon on the same line.
pub(super) const PROPERTIES_MIN: f32 = 300.;

// The rings drawn around the selected object in the scene, in the colors of `viewport.rs`.

/// The space between two sections.
fn gap(ui: &mut Ui) {
    ui.add_space(8.);
}

/// A field with a little mark and a name (and a help icon) above a full-width control.
fn marked_stack<R>(
    ui: &mut Ui,
    mark: impl FnOnce(&Painter, Pos2),
    label: &str,
    help: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            let (r, _) = ui.allocate_exact_size(vec2(16., 18.), Sense::hover());
            mark(ui.painter(), r.center());
            ui.add(
                Label::new(RichText::new(label).color(MUTED))
                    .wrap()
                    .selectable(false),
            );
            if !help.is_empty() {
                help_icon(ui, help);
            }
        });
        add(ui)
    })
    .inner
}

/// [`marked_stack`] with a Lucide icon as the mark.
fn icon_stack<R>(
    ui: &mut Ui,
    icon: char,
    label: &str,
    help: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    marked_stack(ui, |p, c| lucide(p, c, icon, 15., GRAY), label, help, add)
}

/// A small ring with a dot in its middle, like the rings around the selected object.
/// A distance around the object that the scene shows as a colored ring: the name, a slider,
/// and an info icon saying what the distance does.
fn ring_field(
    ui: &mut Ui,
    label: &str,
    help: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    about: &str,
) -> Response {
    let help = format!("{about}\n\n{help}");
    field_stack(ui, label, &help, |ui| {
        ui.add(
            SliderField::new(value, range)
                .decimals(2)
                .speed(0.02)
                .label(label),
        )
    })
    .inner
}

/// A slider under its name, filling the width.
fn slider_stack(ui: &mut Ui, label: &str, help: &str, slider: SliderField<'_>) -> Response {
    field_stack(ui, label, help, |ui| ui.add(slider.label(label))).inner
}

/// A name and a box to type or drag a number into, with a unit after the number.
fn number_row(
    ui: &mut Ui,
    label: &str,
    help: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    speed: f64,
    suffix: &str,
) -> Response {
    let row = field_row(ui, label, help, |ui| {
        value_box(
            ui,
            vec2(ui.available_width(), BOX),
            DragValue::new(value)
                .speed(speed)
                .range(range)
                .clamp_existing_to_range(false)
                .min_decimals(0)
                .max_decimals(2)
                .suffix(suffix),
        )
    });
    row.response.union(row.inner)
}

/// − [number] + for a whole number, `width` wide. `fewer` and `more` name the buttons.
fn stepper<N: emath::Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: RangeInclusive<N>,
    width: f32,
    (fewer, more): (&str, &str),
    tip: &str,
) -> Response {
    let (min, max) = (range.start().to_f64(), range.end().to_f64());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let mut changed = false;
        if step_button(ui, fewer, false, value.to_f64() > min) {
            *value = N::from_f64(value.to_f64() - 1.);
            changed = true;
        }
        let mut field = value_box(
            ui,
            vec2((width - 2. * (STEP + 4.)).max(30.), BOX),
            DragValue::new(value).range(range).speed(0.25),
        )
        .on_hover_text(tip);
        if step_button(ui, more, true, value.to_f64() < max) {
            *value = N::from_f64(value.to_f64() + 1.);
            changed = true;
        }
        if changed {
            field.mark_changed();
        }
        field
    })
    .inner
}

/// A little line drawing for a choice, painted into the given square in the given ink.
type Picture<'a> = &'a dyn Fn(&Painter, Rect, Color32);

/// Like `segments`, with a little drawing above each name instead of an icon, for choices that
/// are easier to see than to name. Returns the choice clicked this frame.
fn pictures(
    ui: &mut Ui,
    id: &str,
    choices: &[(&str, Picture)],
    chosen: Option<usize>,
) -> Option<usize> {
    let gap = 3.;
    let n = choices.len() as f32;
    let font = FontId::proportional(TextStyle::Body.resolve(ui.style()).size - 1.);
    let names = choices
        .iter()
        .map(|&(label, _)| {
            ui.fonts_mut(|f| f.layout_no_wrap(label.into(), font.clone(), Color32::PLACEHOLDER))
        })
        .collect::<Vec<_>>();
    let text = names.first().map_or(font.size, |g| g.size().y);
    let art = 24.;
    let height = 3. + 7. + art + 4. + text + 7. + 3.;
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(track, 12, FIELD);
    let inner = track.shrink(3.);
    let width = (inner.width() - gap * (n - 1.)) / n;
    let mut picked = None;
    for (i, (&(label, draw), galley)) in choices.iter().zip(names).enumerate() {
        let r = Rect::from_min_size(
            inner.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, inner.height()),
        );
        let response = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let on = chosen == Some(i);
        let hot = response.hovered() || response.has_focus();
        let p = ui.painter();
        if on {
            p.rect_filled(r, 9, SELECTED);
        } else if hot {
            p.rect_filled(r, 9, CONTROL);
        }
        if response.has_focus() {
            focus_ring(p, r, 9.);
        }
        let ink = if on || hot { WHITE } else { MUTED };
        let square = Rect::from_center_size(
            pos2(r.center().x, r.top() + 7. + art / 2.),
            Vec2::splat(art),
        );
        draw(p, square, ink);
        let size = galley.size();
        p.galley(
            pos2(r.center().x - size.x / 2., square.bottom() + 4.),
            galley,
            ink,
        );
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, on, label));
        if response.clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A choice from a short list as cards, each with an icon, a name and a line saying what it does.
/// The response reports a change of `value`.
fn option_cards<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    options: &[(T, char, &str, &str)],
) -> Response {
    let body = TextStyle::Body.resolve(ui.style());
    let small = FontId::proportional(body.size - 1.);
    let width = ui.available_width();
    let (pad, column) = (9., 38.);
    let text_width = (width - 6. - column - 10.).max(40.);
    let rows = options
        .iter()
        .map(|&(_, _, name, about)| {
            let name =
                ui.painter()
                    .layout(name.into(), body.clone(), Color32::PLACEHOLDER, text_width);
            let about = ui.painter().layout(
                about.into(),
                small.clone(),
                Color32::PLACEHOLDER,
                text_width,
            );
            let height = (pad + name.size().y + 2. + about.size().y + pad).max(BOX);
            (name, about, height)
        })
        .collect::<Vec<_>>();
    let gap = 3.;
    let total = rows.iter().map(|r| r.2).sum::<f32>() + gap * (rows.len() as f32 - 1.) + 6.;
    let (track, mut response) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
    ui.painter().rect_filled(track, 12, FIELD);
    let mut top = track.top() + 3.;
    let enabled = ui.is_enabled();
    for (i, (&(option, icon, label, _), (name, about, height))) in
        options.iter().zip(rows).enumerate()
    {
        let r = Rect::from_min_size(pos2(track.left() + 3., top), vec2(width - 6., height));
        top += height + gap;
        let card = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let on = *value == option;
        let hot = enabled && (card.hovered() || card.has_focus());
        let p = ui.painter();
        if on {
            p.rect_filled(r, 9, SELECTED);
        } else if hot {
            p.rect_filled(r, 9, CONTROL);
        }
        if card.has_focus() {
            focus_ring(p, r, 9.);
        }
        let (ink, soft) = if on || hot {
            (WHITE, MUTED)
        } else {
            (MUTED, GRAY)
        };
        let line = pos2(r.left() + column, r.top() + pad);
        lucide(
            p,
            pos2(r.left() + column / 2. + 1., line.y + name.size().y / 2.),
            icon,
            16.,
            ink,
        );
        let below = line.y + name.size().y + 2.;
        p.galley(line, name, ink);
        p.galley(pos2(line.x, below), about, soft);
        card.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, on, label));
        if card.clicked() && !on {
            *value = option;
            response.mark_changed();
        }
    }
    response
}

/// A card that opens something else: an icon, a name, a line about it and an arrow.
fn link_card(ui: &mut Ui, icon: char, title: &str, about: &str) -> Response {
    let width = ui.available_width();
    let body = TextStyle::Body.resolve(ui.style());
    let small = FontId::proportional(body.size - 1.);
    let text_width = (width - 12. - 28. - 10. - 34.).max(40.);
    let name = ui
        .painter()
        .layout(title.into(), body, Color32::PLACEHOLDER, text_width);
    let about = ui
        .painter()
        .layout(about.into(), small, Color32::PLACEHOLDER, text_width);
    let height = (12. + name.size().y + 2. + about.size().y + 12.).max(52.);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let enabled = ui.is_enabled();
    let hot = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    p.rect_filled(rect, 14, if hot { CONTROL } else { SURFACE });
    if response.has_focus() {
        focus_ring(p, rect, 14.);
    }
    let tile = Rect::from_center_size(rect.left_center() + vec2(12. + 14., 0.), Vec2::splat(28.));
    p.rect_filled(tile, 9, if hot { HOVER } else { CONTROL });
    lucide(p, tile.center(), icon, 16., WHITE);
    let top = rect.center().y - (name.size().y + 2. + about.size().y) / 2.;
    let x = tile.right() + 10.;
    let below = top + name.size().y + 2.;
    p.galley(pos2(x, top), name, WHITE);
    p.galley(pos2(x, below), about, if hot { MUTED } else { GRAY });
    lucide(
        p,
        rect.right_center() - vec2(18., 0.),
        CHEVRON_RIGHT,
        16.,
        if hot { WHITE } else { GRAY },
    );
    if hot {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, title));
    response
}

/// Like `quiet_button`, with its icon and name in `color` until hovered.
fn tinted_button(ui: &mut Ui, icon: char, label: &str, color: Color32) -> Response {
    let id = ui.next_auto_id();
    let hot = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.enabled() && (r.hovered() || r.has_focus()));
    let ink = if hot { WHITE } else { color };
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

// Line drawings for the choices of roof, fence, crop, bridge and pixel size.

fn stroke(ink: Color32) -> Stroke {
    Stroke::new(1.6_f32, ink)
}

fn draw_roof(p: &Painter, r: Rect, ink: Color32, roof: Roof) {
    let (l, rr, b) = (r.left() + 3., r.right() - 3., r.bottom() - 2.);
    let top = r.top() + 2.;
    let points = match roof {
        Roof::Gable => vec![
            pos2(l, b),
            pos2(l, top + 10.),
            pos2(r.center().x, top),
            pos2(rr, top + 10.),
            pos2(rr, b),
        ],
        Roof::Shed => vec![
            pos2(l, b),
            pos2(l, top + 3.),
            pos2(rr, top + 10.),
            pos2(rr, b),
        ],
        Roof::Flat => vec![
            pos2(l, b),
            pos2(l, top + 7.),
            pos2(rr, top + 7.),
            pos2(rr, b),
        ],
    };
    p.add(Shape::closed_line(points, stroke(ink)));
    // The eaves stick out a little past the walls.
    let eaves = match roof {
        Roof::Gable => [
            [pos2(l - 2., top + 12.), pos2(r.center().x, top - 1.)],
            [pos2(r.center().x, top - 1.), pos2(rr + 2., top + 12.)],
        ],
        Roof::Shed => [
            [pos2(l - 2., top + 2.4), pos2(rr + 2., top + 10.6)],
            [pos2(rr + 2., top + 10.6), pos2(rr + 2., top + 10.6)],
        ],
        Roof::Flat => [
            [pos2(l - 2., top + 7.), pos2(rr + 2., top + 7.)],
            [pos2(rr + 2., top + 7.), pos2(rr + 2., top + 7.)],
        ],
    };
    for eave in eaves {
        p.line_segment(eave, Stroke::new(2.4_f32, ink));
    }
    // A door, so it reads as a little house.
    let door = Rect::from_min_max(
        pos2(r.center().x - 2.5, b - 7.),
        pos2(r.center().x + 2.5, b),
    );
    p.rect_stroke(door, 1, Stroke::new(1.2_f32, ink), StrokeKind::Inside);
}

fn draw_fence(p: &Painter, r: Rect, ink: Color32, fence: Fence) {
    let (l, rr, b, t) = (r.left() + 3., r.right() - 3., r.bottom() - 1., r.top() + 4.);
    match fence {
        Fence::Rails | Fence::Cross => {
            for x in [l, rr] {
                p.line_segment([pos2(x, t), pos2(x, b)], Stroke::new(2.4_f32, ink));
            }
            p.line_segment([pos2(l, t + 3.), pos2(rr, t + 3.)], stroke(ink));
            if fence == Fence::Rails {
                p.line_segment([pos2(l, t + 10.), pos2(rr, t + 10.)], stroke(ink));
            } else {
                p.line_segment([pos2(l, t + 3.), pos2(rr, b - 3.)], stroke(ink));
                p.line_segment([pos2(l, b - 3.), pos2(rr, t + 3.)], stroke(ink));
            }
        }
        Fence::Picket => {
            for i in 0..4 {
                let x = emath::lerp(l + 1.0..=rr - 1., i as f32 / 3.);
                p.add(Shape::line(
                    vec![
                        pos2(x - 1.8, b),
                        pos2(x - 1.8, t + 3.),
                        pos2(x, t),
                        pos2(x + 1.8, t + 3.),
                        pos2(x + 1.8, b),
                    ],
                    Stroke::new(1.2_f32, ink),
                ));
            }
            p.line_segment([pos2(l - 2., t + 11.), pos2(rr + 2., t + 11.)], stroke(ink));
        }
    }
}

fn draw_crop(p: &Painter, r: Rect, ink: Color32, crop: Crop) {
    let c = r.center();
    match crop {
        Crop::Wheat => {
            for dx in [-6., 0., 6.] {
                let x = c.x + dx;
                p.line_segment(
                    [pos2(x, r.bottom() - 1.), pos2(x, r.top() + 2.)],
                    stroke(ink),
                );
                for y in [r.top() + 4., r.top() + 8., r.top() + 12.] {
                    p.line_segment([pos2(x, y + 2.5), pos2(x - 2.5, y)], stroke(ink));
                    p.line_segment([pos2(x, y + 2.5), pos2(x + 2.5, y)], stroke(ink));
                }
            }
        }
        Crop::Cabbage => {
            let center = c + vec2(0., 2.);
            p.circle_stroke(center, 8.5, stroke(ink));
            p.circle_stroke(center + vec2(1., 1.), 4.5, stroke(ink));
            p.line_segment(
                [center + vec2(-8., -6.), center + vec2(-3., -2.)],
                stroke(ink),
            );
            p.line_segment(
                [center + vec2(8., -6.), center + vec2(3., -2.)],
                stroke(ink),
            );
        }
        Crop::Carrot => {
            let top = r.top() + 9.;
            p.add(Shape::closed_line(
                vec![
                    pos2(c.x - 5., top),
                    pos2(c.x + 5., top),
                    pos2(c.x, r.bottom() - 1.),
                ],
                stroke(ink),
            ));
            for (dx, y) in [(-5., r.top() + 2.), (0., r.top()), (5., r.top() + 2.)] {
                p.line_segment([pos2(c.x, top), pos2(c.x + dx, y)], stroke(ink));
            }
            p.line_segment([pos2(c.x - 3., top + 5.), pos2(c.x, top + 5.)], stroke(ink));
        }
    }
}

fn draw_span(p: &Painter, r: Rect, ink: Color32, span: Span) {
    let (l, rr, b) = (r.left() + 2., r.right() - 2., r.bottom() - 1.);
    let w = rr - l;
    let curve = |lift: f32, rise: f32| -> Vec<Pos2> {
        (0..=12)
            .map(|i| {
                let t = i as f32 / 12.;
                let u = 2. * t - 1.;
                pos2(l + w * t, b - 4. - lift - rise * (1. - u * u))
            })
            .collect()
    };
    // A ripple of water under every bridge.
    let water = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.;
            pos2(
                l - 1. + (w + 2.) * t,
                b + if i % 2 == 0 { 0. } else { -1.2 },
            )
        })
        .collect();
    p.add(Shape::line(water, Stroke::new(1.0_f32, ink)));
    match span {
        Span::Arched => {
            let (deck, rail) = (curve(0., 9.), curve(8., 9.));
            for i in [0, 3, 6, 9, 12] {
                p.line_segment([deck[i], rail[i]], Stroke::new(1.2_f32, ink));
            }
            p.add(Shape::line(deck, Stroke::new(2.4_f32, ink)));
            p.add(Shape::line(rail, stroke(ink)));
        }
        Span::Stone => {
            let (deck, top) = (curve(0., 7.), curve(5., 7.));
            p.add(Shape::line(deck, Stroke::new(2.4_f32, ink)));
            p.add(Shape::line(top, stroke(ink)));
            // The arch, springing from the water.
            let c = pos2(r.center().x, b - 1.);
            let arch = (0..=10)
                .map(|i| {
                    let a = std::f32::consts::PI * i as f32 / 10.;
                    c + vec2(-a.cos() * 6., -a.sin() * 6.)
                })
                .collect();
            p.add(Shape::line(arch, stroke(ink)));
            for x in [l, rr] {
                p.line_segment([pos2(x, b - 4.), pos2(x, b - 9.)], stroke(ink));
            }
        }
        Span::Plank => {
            let y = b - 6.;
            p.line_segment(
                [pos2(l - 1., y), pos2(rr + 1., y)],
                Stroke::new(2.4_f32, ink),
            );
            for x in [l + 1., r.center().x, rr - 1.] {
                p.line_segment(
                    [pos2(x, y + 4.), pos2(x, y - 11.)],
                    Stroke::new(1.4_f32, ink),
                );
            }
            for (a, b2) in [(l + 1., r.center().x), (r.center().x, rr - 1.)] {
                let rope = (0..=6)
                    .map(|i| {
                        let t = i as f32 / 6.;
                        pos2(a + (b2 - a) * t, y - 10. + 3. * 4. * t * (1. - t))
                    })
                    .collect();
                p.add(Shape::line(rope, Stroke::new(1.2_f32, ink)));
            }
        }
    }
}

/// A checkerboard whose squares grow with the pixel size.
fn draw_pixels(p: &Painter, r: Rect, ink: Color32, size: u32) {
    let cell = [2., 3., 4., 6., 8.][(size.clamp(1, 5) - 1) as usize];
    let n = (r.width() / cell) as i32;
    let origin = r.center() - Vec2::splat(n as f32 * cell / 2.);
    // One mesh rather than a rectangle per square: the chosen picture is drawn in the dark ink of
    // boxes, and little dark rectangles would read as boxes to type into.
    let mut squares = epaint::Mesh::default();
    for y in 0..n {
        for x in 0..n {
            if (x + y) % 2 == 0 {
                squares.add_colored_rect(
                    Rect::from_min_size(
                        origin + vec2(x as f32, y as f32) * cell,
                        Vec2::splat(cell),
                    ),
                    ink,
                );
            }
        }
    }
    p.add(squares);
}

/// Where the level is saved and its file name, to list the other levels beside it.
struct Folder {
    dir: PathBuf,
    file: String,
}

impl Folder {
    fn of(ed: &Editor) -> Option<Self> {
        let path = ed.path.as_ref()?;
        Some(Self {
            dir: path.parent()?.to_path_buf(),
            file: path.file_name()?.to_string_lossy().into_owned(),
        })
    }

    /// The other levels in the folder, in order of name.
    fn levels(&self) -> Vec<String> {
        let mut names = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| crate::progress::valid_name(name) && *name != self.file)
            .collect::<Vec<_>>();
        names.sort();
        names
    }
}

fn name_row(ui: &mut Ui, obj: &mut Object, rename: bool) {
    ui.horizontal(|ui| {
        ui.set_min_height(BOX);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(36.), Sense::hover());
        ui.painter().rect_filled(r, 10, SURFACE);
        icon(ui.painter(), r.center(), obj.kind, 2.);
        let mut name = text_box(
            ui,
            TextEdit::singleline(&mut obj.name)
                .char_limit(110)
                .desired_width(f32::INFINITY)
                .hint_text(obj.kind.label()),
        );
        name.response = name
            .response
            .on_hover_text("Its name in the Objects list. Click to rename it.");
        if rename {
            name.response.request_focus();
            name.response.scroll_to_me(None);
            let all = text::CCursorRange::select_all(&name.galley);
            name.state.cursor.set_char_range(Some(all));
            name.state.store(ui.ctx(), name.response.id);
        }
    });
}

/// What "Extra sections" adds to objects that grow along their length without being buildings.
fn extra_sections_help(kind: Kind) -> Option<&'static str> {
    match kind {
        kind if kind.is_rock() => Some("Adds more rocks in a row along its length, up to 12."),
        Kind::Bridge => Some("Makes the bridge longer, four planks at a time, up to 12 times."),
        Kind::Cube => Some("Makes the block one unit longer for each section, up to 12."),
        _ => None,
    }
}

/// How many sections are added along the length, as − [number] + under the name.
fn extra_sections(ui: &mut Ui, extensions: &mut u8, help: &str) {
    field_stack(ui, "Extra sections", help, |ui| {
        stepper(
            ui,
            extensions,
            0..=12,
            ui.available_width(),
            ("One section fewer", "One section more"),
            "Click to type a number from 0 to 12, or drag sideways",
        )
    });
}

/// Position, rotation and size. Returns the area of rotation, size and height for the tour.
fn transform(ui: &mut Ui, obj: &mut Object) -> Rect {
    let extra = extra_sections_help(obj.kind);
    let tip = if extra.is_some() {
        "Move it to the middle and reset rotation, size, height and extra sections"
    } else {
        "Move it to the middle and reset rotation, size and height"
    };
    let card = Section::new(MOVE, "Transform")
        .action(RESET, tip)
        .show(ui, |ui| {
            field_stack(ui, "Position", "", |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    let width = (ui.available_width() - 12.) / 3.;
                    for ((axis, tip), value) in [
                        ("X", "Left and right"),
                        ("Y", "Up and down, above the ground"),
                        ("Z", "Forward and back"),
                    ]
                    .into_iter()
                    .zip(&mut obj.position)
                    {
                        value_box(
                            ui,
                            vec2(width, BOX),
                            DragValue::new(value)
                                .speed(0.05)
                                .range(-1000.0..=1000.)
                                .prefix(format!("{axis}  "))
                                .fixed_decimals(2),
                        )
                        .on_hover_text(tip);
                    }
                });
            });
            let rotation = field_row(ui, "Rotation", "", |ui| {
                // Named, so it isn't mistaken for the Reset arrow of the section.
                right(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    if quiet_button(ui, ROTATE_CW, "90°")
                        .on_hover_text("Turn it a quarter turn")
                        .clicked()
                    {
                        obj.yaw = (obj.yaw + 90.).rem_euclid(360.);
                    }
                    value_box(
                        ui,
                        vec2(ui.available_width(), BOX),
                        DragValue::new(&mut obj.yaw)
                            .speed(1.)
                            .range(-360.0..=360.)
                            .clamp_existing_to_range(false)
                            .min_decimals(0)
                            .max_decimals(2)
                            .suffix("°"),
                    );
                });
            })
            .response;
            let size = number_row(ui, "Size", "", &mut obj.scale, 0.05..=10., 0.02, "×");
            let height = number_row(
                ui,
                "Height",
                "",
                &mut obj.settings.height,
                0.1..=5.,
                0.02,
                "×",
            );
            if let Some(help) = extra {
                extra_sections(ui, &mut obj.extensions, help);
            }
            rotation.rect.union(size.rect).union(height.rect)
        });
    if card.clicked(RESET) {
        obj.position = Object::new(obj.kind, bevy::math::Vec2::ZERO).position;
        obj.yaw = 0.;
        obj.scale = 1.;
        obj.settings.height = 1.;
        if extra.is_some() {
            obj.extensions = 0;
        }
    }
    card.inner.expand(4.).intersect(ui.clip_rect())
}

/// The icon and title of the section for objects built from bays, such as walls and fences.
fn build_title(kind: Kind) -> (char, &'static str) {
    match kind {
        Kind::Roof => (HOME, "Roof"),
        Kind::Fence => (GRID, "Fence"),
        Kind::Stairs => (ARROW_UP_FROM_LINE, "Stairs"),
        Kind::WindowBox => (FLOWER, "Window box"),
        Kind::Bench => (RULER, "Bench"),
        Kind::Table => (RULER, "Table"),
        Kind::MarketStall => (PACKAGE, "Market stall"),
        Kind::Crops => (SPROUT, "Crop bed"),
        Kind::Swing => (RULER, "Swing"),
        Kind::Pier => (WAVES, "Pier"),
        Kind::PondBridge => (WAVES, "Pond bridge"),
        _ => (HOME, "Wall"),
    }
}

/// How a wall, roof, fence or other piece built from bays is put together: its style, its sizes
/// and its options. Returns whether Split bays was clicked.
fn build(ui: &mut Ui, obj: &mut Object) -> bool {
    let (icon, title) = build_title(obj.kind);
    let mut split = false;
    let card = Section::new(icon, title)
        .help("How it is built. Drag a piece near another one and their ends snap together.")
        .action(RESET, "Reset the style, sizes and options")
        .show(ui, |ui| {
            build_style(ui, obj);
            build_sizes(ui, obj);
            if obj.role == Role::Scenery && obj.kind.modular() && obj.extensions > 0 {
                split = quiet_button(ui, SCISSORS, "Split bays")
                    .on_hover_text(
                        "Make each bay its own object to edit. The first keeps this object's name and script.",
                    )
                    .clicked();
            }
            build_options(ui, obj);
        });
    if card.clicked(RESET) {
        obj.build = Default::default();
        obj.extensions = 0;
    }
    split
}

/// The style of a roof, fence, crop bed or pond bridge, as little drawings.
fn build_style(ui: &mut Ui, obj: &mut Object) {
    let b = &mut obj.build;
    match obj.kind {
        Kind::Roof => {
            field_stack(ui, "Roof style", "", |ui| {
                let styles = [Roof::Gable, Roof::Shed, Roof::Flat];
                let draw =
                    |roof| move |p: &Painter, r: Rect, ink: Color32| draw_roof(p, r, ink, roof);
                let (gable, shed, flat) = (draw(Roof::Gable), draw(Roof::Shed), draw(Roof::Flat));
                if let Some(i) = pictures(
                    ui,
                    "roof",
                    &[("Gable", &gable), ("Shed", &shed), ("Flat", &flat)],
                    styles.iter().position(|&s| s == b.roof),
                ) {
                    b.roof = styles[i];
                }
            });
        }
        Kind::Fence => {
            field_stack(ui, "Fence style", "", |ui| {
                let styles = [Fence::Rails, Fence::Cross, Fence::Picket];
                let draw =
                    |fence| move |p: &Painter, r: Rect, ink: Color32| draw_fence(p, r, ink, fence);
                let (rails, cross, picket) =
                    (draw(Fence::Rails), draw(Fence::Cross), draw(Fence::Picket));
                if let Some(i) = pictures(
                    ui,
                    "fence",
                    &[("Rails", &rails), ("Cross", &cross), ("Picket", &picket)],
                    styles.iter().position(|&s| s == b.fence),
                ) {
                    b.fence = styles[i];
                }
            });
        }
        Kind::Crops => {
            field_stack(ui, "Crop", "", |ui| {
                let crops = [Crop::Wheat, Crop::Cabbage, Crop::Carrot];
                let draw =
                    |crop| move |p: &Painter, r: Rect, ink: Color32| draw_crop(p, r, ink, crop);
                let (wheat, cabbage, carrot) =
                    (draw(Crop::Wheat), draw(Crop::Cabbage), draw(Crop::Carrot));
                if let Some(i) = pictures(
                    ui,
                    "crop",
                    &[
                        ("Wheat", &wheat),
                        ("Cabbage", &cabbage),
                        ("Carrot", &carrot),
                    ],
                    crops.iter().position(|&c| c == b.crop),
                ) {
                    b.crop = crops[i];
                }
            });
        }
        Kind::PondBridge => {
            field_stack(ui, "Bridge style", "", |ui| {
                let spans = [Span::Arched, Span::Stone, Span::Plank];
                let draw =
                    |span| move |p: &Painter, r: Rect, ink: Color32| draw_span(p, r, ink, span);
                let (arched, stone, plank) =
                    (draw(Span::Arched), draw(Span::Stone), draw(Span::Plank));
                if let Some(i) = pictures(
                    ui,
                    "span",
                    &[("Arched", &arched), ("Stone", &stone), ("Plank", &plank)],
                    spans.iter().position(|&s| s == b.span),
                ) {
                    b.span = spans[i];
                }
            });
        }
        _ => (),
    }
}

/// Exact sizes, in grid squares, so pieces can be matched to each other.
fn build_sizes(ui: &mut Ui, obj: &mut Object) {
    number_row(
        ui,
        "Bay width",
        "The distance between two posts, in grid squares. Give a window box the same bay width as its wall.",
        &mut obj.build.width,
        1.5..=4.,
        0.05,
        "",
    );
    if obj.kind.modular() {
        extra_sections(
            ui,
            &mut obj.extensions,
            "Repeats the bay along its length, up to 12 more times.",
        );
    }
    let b = &mut obj.build;
    let roof = obj.kind == Kind::Roof;
    if roof || obj.kind == Kind::Crops {
        number_row(
            ui,
            "Depth",
            if roof {
                "How far the roof reaches back, in grid squares. Match it to the walls underneath."
            } else {
                "How far the bed reaches back, in grid squares."
            },
            &mut b.depth,
            1.0..=12.,
            0.05,
            "",
        );
    }
    if roof {
        slider_stack(
            ui,
            "Overhang",
            "How far the roof sticks out past the walls, in grid squares.",
            SliderField::new(&mut b.overhang, 0.0..=0.6)
                .decimals(2)
                .speed(0.01),
        );
        if b.roof != Roof::Flat {
            slider_stack(
                ui,
                "Rise",
                "How tall the roof is from the eaves to the top, in grid squares.",
                SliderField::new(&mut b.rise, 0.25..=4.)
                    .decimals(2)
                    .speed(0.05),
            );
        }
    }
    let length = 2. * obj.half_span() * obj.scale;
    note_line(
        ui,
        &format!("{length:.2} grid squares long from end to end, after size and extra sections."),
    );
}

/// The options of each kind of building piece.
fn build_options(ui: &mut Ui, obj: &mut Object) {
    let b = &mut obj.build;
    match obj.kind {
        Kind::Wall | Kind::WindowWall | Kind::Door => {
            if obj.extensions == 0 {
                let mut door = obj.kind == Kind::Door;
                if switch(ui, &mut door, "Doorway", "").changed() {
                    let next = if door { Kind::Door } else { Kind::Wall };
                    if obj.name == obj.kind.label() {
                        obj.name = next.label().into();
                    }
                    obj.kind = next;
                }
            }
            if obj.kind == Kind::Door {
                switch(
                    ui,
                    &mut b.open,
                    "Start open",
                    "In Play, the player opens and closes it with E from nearby.",
                );
                return;
            }
            let mut windows = obj.kind == Kind::WindowWall;
            if switch(ui, &mut windows, "Windows", "").changed() {
                let next = if windows {
                    Kind::WindowWall
                } else {
                    Kind::Wall
                };
                if obj.name == obj.kind.label() {
                    obj.name = next.label().into();
                }
                obj.kind = next;
            }
        }
        Kind::Roof => {
            if b.roof != Roof::Flat {
                switch(
                    ui,
                    &mut b.ends,
                    "Fill roof ends",
                    "Closes the gap under each end of the roof.",
                );
            }
            let ends = "Turn off the ends that touch another roof.";
            switch(ui, &mut b.left, "Left end", ends);
            switch(ui, &mut b.right, "Right end", ends);
        }
        Kind::StoneWall | Kind::BrickWall => {
            switch(
                ui,
                &mut b.low,
                "Garden wall",
                "Makes it a waist-high wall with capped piers.",
            );
            if !b.low {
                switch(
                    ui,
                    &mut b.windows,
                    "Windows",
                    "A shuttered window in every bay. Add a Window box under each sill.",
                );
            }
        }
        Kind::Stairs => {
            let walls = "Turn off the side walls where stairs meet a wall or another flight.";
            switch(ui, &mut b.left, "Left wall", walls);
            switch(ui, &mut b.right, "Right wall", walls);
        }
        Kind::Bench => {
            switch(ui, &mut b.left, "Left arm", "");
            switch(ui, &mut b.right, "Right arm", "");
        }
        Kind::Table => {
            switch(ui, &mut b.dressed, "Table setting", "");
            if b.dressed {
                switch(ui, &mut b.lit, "Candles lit", "");
            }
        }
        Kind::MarketStall => {
            switch(ui, &mut b.dressed, "Produce", "");
        }
        Kind::Crops if b.crop != Crop::Wheat => {
            let edges = "Turn off the board edging where two beds meet.";
            switch(ui, &mut b.left, "Left edge", edges);
            switch(ui, &mut b.right, "Right edge", edges);
        }
        Kind::Pier => {
            let rails = "Turn off a railing where boats tie up or another piece joins.";
            switch(ui, &mut b.left, "Back railing", rails);
            switch(ui, &mut b.right, "Front railing", rails);
        }
        _ => (),
    }
}

/// The switch that loads an object with its odds and ends: its name, its help and the tip of
/// the Appearance reset.
fn dressing(kind: Kind) -> Option<(&'static str, &'static str, &'static str)> {
    match kind {
        Kind::Cart => Some(("Cargo", "", "Reset the tint, shadow and cargo")),
        Kind::Boat => Some((
            "Oars",
            "Oars, a coil of rope and a bailer in the boat.",
            "Reset the tint, shadow and oars",
        )),
        Kind::PicnicCloth => Some((
            "Picnic",
            "A basket, a pie, sandwiches and lemonade on the cloth.",
            "Reset the tint, shadow and picnic",
        )),
        _ => None,
    }
}

fn appearance(ui: &mut Ui, obj: &mut Object) {
    let lamp = obj.kind.lights();
    let dressing = dressing(obj.kind);
    let tip = if obj.kind == Kind::Particles {
        "Reset the tint, effect and speed"
    } else if lamp {
        "Reset the tint, shadow and light"
    } else if let Some((_, _, tip)) = dressing {
        tip
    } else {
        "Reset the tint and shadow"
    };
    let card = Section::new(SWATCHES, "Appearance")
        .action(RESET, tip)
        .show(ui, |ui| {
            let settings = &mut obj.settings;
            field_row(ui, "Tint", "", |ui| color_field(ui, &mut settings.tint, ""));
            if let Kind::Tree(species) | Kind::DeadTree(species) = obj.kind {
                let mut dead = matches!(obj.kind, Kind::DeadTree(_));
                if switch(ui, &mut dead, "Dead tree", "").changed() {
                    let kind = if dead {
                        Kind::DeadTree(species)
                    } else {
                        Kind::Tree(species)
                    };
                    if obj.name == obj.kind.label() {
                        obj.name = kind.label().into();
                    }
                    obj.kind = kind;
                }
            }
            if obj.kind == Kind::Particles {
                field_stack(ui, "Effect", "", |ui| {
                    let effects = [Effect::Fireflies, Effect::Petals, Effect::Rain];
                    if let Some(i) = segments(
                        ui,
                        "effect",
                        &[("Fireflies", BUG), ("Petals", FLOWER), ("Rain", RAIN)],
                        effects.iter().position(|&e| e == obj.effect),
                    ) {
                        obj.effect = effects[i];
                    }
                });
                slider_stack(
                    ui,
                    "Effect speed",
                    "How fast the effect moves. 0% pauses it and 200% plays it twice as fast.",
                    SliderField::new(&mut settings.particle_speed, 0..=200)
                        .speed(1.)
                        .suffix("%"),
                );
            } else {
                switch(ui, &mut settings.cast_shadow, "Cast shadow", "");
            }
            if lamp {
                let help = if obj.kind == Kind::Campfire {
                    "Burns with flames that warm nearby surfaces. Campfires go out in water."
                } else {
                    "Glows and warms nearby surfaces."
                };
                switch(ui, &mut obj.build.lit, "Lit", help);
            }
            if let Some((label, help, _)) = dressing {
                switch(ui, &mut obj.build.dressed, label, help);
            }
        });
    if card.clicked(RESET) {
        let defaults = ObjectSettings::default();
        let settings = &mut obj.settings;
        settings.tint = defaults.tint;
        settings.cast_shadow = defaults.cast_shadow;
        settings.particle_speed = defaults.particle_speed;
        obj.effect = Effect::default();
        if lamp || dressing.is_some() {
            let build = crate::camp::Build::default();
            obj.build.lit = build.lit;
            obj.build.dressed = build.dressed;
        }
    }
}

/// What a game role means, in a sentence.
fn role_about(role: Role) -> &'static str {
    match role {
        Role::Scenery => "Part of the world. It can block the way, show a message and react to E.",
        Role::Player => "The character you move in Play. A level has one player.",
        Role::Pickup => "Something to collect. Collecting every pickup finishes the level.",
    }
}

fn gameplay(ui: &mut Ui, obj: &mut Object, folder: Option<&Folder>) {
    // Waterfalls, caves and overhangs block the way with their own walls.
    let passage = matches!(obj.kind, Kind::Waterfall | Kind::Cave | Kind::Overhang);
    let tip = match obj.role {
        Role::Player if obj.kind == Kind::Traveler => {
            "Reset walk and sprint speed, facing and bloom"
        }
        Role::Player => "Reset walk and sprint speed and facing",
        Role::Scenery => "Reset the hit radius",
        Role::Pickup => "Reset pickup radius, bob height and message",
    };
    let passage_about = match obj.kind {
        Kind::Waterfall if obj.role == Role::Scenery => {
            "Its pool blocks the way like water. Rotate it to aim the pool. Moving it brings back the land underneath."
        }
        Kind::Cave | Kind::Overhang if obj.role == Role::Scenery => {
            "Its rock walls block the way. Leave enough headroom to walk through."
        }
        _ => "",
    };
    let mut section = Section::new(GAMEPAD, "Gameplay")
        .help("What it does when you press Play.")
        .caption(passage_about);
    if !(obj.role == Role::Scenery && passage) {
        section = section.action(RESET, tip);
    }
    let card = section.show(ui, |ui| {
        field_stack(ui, "Game role", role_about(obj.role), |ui| {
            let roles = [Role::Scenery, Role::Player, Role::Pickup];
            if let Some(i) = segments(
                ui,
                "role",
                &[("Scenery", TREE), ("Player", PERSON), ("Pickup", GEM)],
                roles.iter().position(|&r| r == obj.role),
            ) {
                obj.role = roles[i];
            }
        });
        let settings = &mut obj.settings;
        match obj.role {
            Role::Player => {
                // Exact numbers, so speeds can be matched from level to level.
                number(ui, "Walk speed", &mut settings.walk_speed, 0.1..=20., 0.05)
                    .on_hover_text("Grid squares per second, walking with WASD or the arrow keys");
                number(ui, "Sprint speed", &mut settings.sprint_speed, 0.1..=20., 0.05)
                    .on_hover_text("Grid squares per second while holding Shift");
                switch(
                    ui,
                    &mut settings.face_movement,
                    "Face movement direction",
                    "Turns the player toward where they walk. Turn it off to keep the rotation you set, handy for flat sprites.",
                );
                if obj.kind == Kind::Traveler {
                    switch(
                        ui,
                        &mut settings.bloom_on_completion,
                        "Bloom after all pickups",
                        "Grows a flower on the Traveler's head when the last pickup is collected.",
                    );
                }
            }
            Role::Scenery => match obj.kind {
                Kind::Waterfall | Kind::Cave | Kind::Overhang => {}
                _ => {
                    ring_field(
                        ui,
                        "Hit radius",
                        "Measured in grid squares from the object. Size grows it too. The ring also leaves a little room for the player.",
                        &mut obj.radius,
                        0.0..=10.,
                        "How close the player can walk before bumping into it. 0 lets them walk through. The orange ring shows it.",
                    );
                }
            },
            Role::Pickup => {
                ring_field(
                    ui,
                    "Pickup radius",
                    "Measured in grid squares from the object. Size grows it too.",
                    &mut settings.pickup_radius,
                    0.1..=10.,
                    "How close the player must walk to collect it. The gold ring shows it.",
                );
                slider_stack(
                    ui,
                    "Bob height",
                    "How far it floats up and down. 0 holds it still.",
                    SliderField::new(&mut settings.bob_height, 0.0..=2.)
                        .decimals(2)
                        .speed(0.01),
                );
                field_stack(
                    ui,
                    "Message on pickup",
                    "Shown on screen for two seconds after the player collects it. Leave it empty to show nothing.",
                    |ui| {
                        text_box(
                            ui,
                            TextEdit::singleline(&mut settings.message)
                                .desired_width(f32::INFINITY)
                                .char_limit(160)
                                .hint_text("Try “Found a key!”"),
                        )
                    },
                );
            }
        }
    });
    if card.clicked(RESET) {
        let defaults = Object::new(obj.kind, obj.pos());
        let settings = &mut obj.settings;
        match obj.role {
            Role::Player => {
                settings.walk_speed = defaults.settings.walk_speed;
                settings.sprint_speed = defaults.settings.sprint_speed;
                settings.face_movement = defaults.settings.face_movement;
                settings.bloom_on_completion = defaults.settings.bloom_on_completion;
            }
            Role::Scenery => obj.radius = defaults.radius,
            Role::Pickup => {
                settings.pickup_radius = defaults.settings.pickup_radius;
                settings.bob_height = defaults.settings.bob_height;
                settings.message.clear();
            }
        }
    }
    if obj.role == Role::Scenery {
        gap(ui);
        nearby(ui, obj, folder);
    }
}

/// What happens when the player comes close to a scenery object.
fn nearby(ui: &mut Ui, obj: &mut Object, folder: Option<&Folder>) {
    let door = obj.kind == Kind::Door;
    let card = Section::new(CHAT, "Nearby")
        .help("What happens when the player comes close: a message on screen, and an action for the E key. Add a message or an action, then choose how close the player must come.")
        .action(RESET, "Reset the E action, message and hint radius")
        .show(ui, |ui| {
            let settings = &mut obj.settings;
            field_stack(
                ui,
                "When E is pressed",
                "The player presses E while inside the blue ring.",
                |ui| {
                    option_cards(
                        ui,
                        "on_e",
                        &mut settings.interaction,
                        &[
                            if door {
                                (
                                    Interaction::None,
                                    DOOR,
                                    "Open and close",
                                    "E opens and closes the door from close by.",
                                )
                            } else {
                                (
                                    Interaction::None,
                                    BAN,
                                    "Nothing",
                                    "E does nothing. A message still shows if you write one.",
                                )
                            },
                            (
                                Interaction::Checkpoint,
                                FLAG,
                                "Save checkpoint",
                                "Saves progress here. R (Retry) brings the player back to this spot.",
                            ),
                            (
                                Interaction::Exit,
                                LOG_OUT,
                                "Go to another level",
                                "Opens another level from this folder, such as the next area.",
                            ),
                        ],
                    )
                },
            );
            if settings.interaction == Interaction::Exit {
                destination(ui, &mut settings.destination, folder);
            }
            field_stack(
                ui,
                "Message when nearby",
                "Shown on screen while the player is inside the blue ring. Leave it empty to show “E  Save checkpoint” or “E  Enter next area” for those actions. Messages from scripts show first.",
                |ui| {
                    text_box(
                        ui,
                        TextEdit::singleline(&mut settings.message)
                            .desired_width(f32::INFINITY)
                            .char_limit(160)
                            .hint_text("Try “Follow the river”"),
                    )
                },
            );
            if !settings.message.trim().is_empty() || settings.interaction != Interaction::None {
                ring_field(
                    ui,
                    "Hint radius",
                    "Measured in grid squares from the object. Unlike the hit radius, Size doesn't change it.",
                    &mut settings.message_radius,
                    0.1..=10.,
                    "How close the player must be to see the message and use E. The blue ring shows it.",
                );
                if obj.hint_range() <= obj.blocking_range() {
                    warning(
                        ui,
                        "Make the hint radius bigger than the hit radius, or the player can't reach the blue ring.",
                    );
                }
            }
        });
    if card.clicked(RESET) {
        let defaults = ObjectSettings::default();
        let settings = &mut obj.settings;
        settings.message_radius = defaults.message_radius;
        settings.interaction = Interaction::None;
        settings.destination.clear();
        settings.message.clear();
    }
}

/// A line of yellow warning text with a warning sign.
fn warning(ui: &mut Ui, text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        let (r, _) = ui.allocate_exact_size(vec2(16., 18.), Sense::hover());
        lucide(
            ui.painter(),
            r.center(),
            WARNING,
            14.,
            Color32::LIGHT_YELLOW,
        );
        ui.add(Label::new(RichText::new(text).color(Color32::LIGHT_YELLOW)).wrap());
    });
}

/// The level that Go to another level opens: typed, or picked from the level's folder.
fn destination(ui: &mut Ui, name: &mut String, folder: Option<&Folder>) {
    field_stack(
        ui,
        "Level to open",
        "The file name of a level saved in the same folder as this one.",
        |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                let width = ui.available_width() - 28. - 4.;
                ui.allocate_ui(vec2(width, BOX), |ui| {
                    text_box(
                        ui,
                        TextEdit::singleline(name)
                            .char_limit(255)
                            .desired_width(f32::INFINITY)
                            .hint_text("cave.mini.json"),
                    )
                });
                let pick = ui
                    .add_enabled_ui(folder.is_some(), |ui| {
                        icon_action(
                            ui,
                            FOLDER_OPEN,
                            if folder.is_some() {
                                "Pick a level from this folder"
                            } else {
                                "Save this level first to pick from its folder"
                            },
                        )
                    })
                    .inner;
                if let Some(folder) = folder {
                    Popup::menu(&pick)
                        .close_behavior(PopupCloseBehavior::CloseOnClick)
                        .show(|ui| {
                            ui.set_min_width(180.);
                            let levels = folder.levels();
                            if levels.is_empty() {
                                ui.label(
                                    RichText::new("No other levels in this folder yet").color(GRAY),
                                );
                            }
                            for level in levels {
                                let mut picked = name.clone();
                                choice(ui, &mut picked, level.clone(), FILE_CODE, &level);
                                if picked != *name {
                                    *name = picked;
                                }
                            }
                        });
                }
            });
            if !crate::progress::valid_name(name) {
                warning(
                    ui,
                    "Use a file name that ends in .mini.json, without folders.",
                );
            }
        },
    );
}

fn script_card(ui: &mut Ui, obj: &Object) -> Response {
    let lines = obj.script.lines().filter(|l| !l.trim().is_empty()).count();
    if obj.script.trim().is_empty() {
        link_card(
            ui,
            CODE,
            "Add object script",
            "Lua code that makes this object move, talk or react.",
        )
    } else {
        link_card(
            ui,
            CODE,
            "Edit object script",
            &format!(
                "{lines} line{} of Lua code for this object.",
                if lines == 1 { "" } else { "s" }
            ),
        )
    }
}

fn object_actions(ui: &mut Ui, ed: &mut Editor) {
    let (copy, remove) = if ed.selected.ids.len() > 1 {
        (
            "Make a copy of each beside it   Ctrl+D",
            "Remove them all from the level   Del",
        )
    } else {
        (
            "Make a copy beside it   Ctrl+D",
            "Remove it from the level   Del",
        )
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        if quiet_button(ui, COPY_PLUS, "Duplicate")
            .on_hover_text(copy)
            .clicked()
        {
            ed.duplicate();
        }
        if tinted_button(ui, TRASH, "Delete", Color32::LIGHT_RED)
            .on_hover_text(remove)
            .clicked()
        {
            ed.delete();
        }
    });
}

/// The page of one selected object. Returns the area the tour points at.
fn object_page(ui: &mut Ui, ed: &mut Editor, i: usize) -> Rect {
    let limit = ed.level.field.limit();
    let folder = Folder::of(ed);
    let rename = std::mem::take(&mut ed.rename);
    let obj = &mut ed.level.objects[i];
    let was_player = obj.role == Role::Player;
    name_row(ui, obj, rename);
    ui.add_space(8.);
    let size = obj.scale;
    let highlight = transform(ui, obj);
    let resized = (size, obj.scale);
    let mut split = false;
    if obj.kind.building() {
        gap(ui);
        split = build(ui, obj);
    }
    gap(ui);
    appearance(ui, obj);
    gap(ui);
    gameplay(ui, obj, folder.as_ref());
    gap(ui);
    let script = script_card(ui, obj).clicked();
    obj.position[0] = obj.position[0].clamp(-limit.x, limit.x);
    obj.position[2] = obj.position[2].clamp(-limit.y, limit.y);
    let became_player = !was_player && obj.role == Role::Player;
    ed.resized(resized.0, resized.1);
    if split {
        ed.split_bays(i);
    } else if became_player {
        ed.make_player(i);
    }
    if script {
        ed.edit_object_script();
    }
    ui.add_space(4.);
    object_actions(ui, ed);
    highlight
}

/// The page of several selected objects.
fn selection_page(ui: &mut Ui, ed: &mut Editor) {
    let title = format!("{} objects", ed.selected.ids.len());
    Section::new(SELECT_ALL, &title)
        .caption("Drag them in the scene or use the arrow keys to move them together.")
        .show(ui, |ui| {
            let mut kinds: Vec<(Kind, usize)> = Vec::new();
            for &i in &ed.selected.ids {
                let kind = ed.level.objects[i].kind;
                match kinds.iter_mut().find(|(k, _)| *k == kind) {
                    Some((_, count)) => *count += 1,
                    None => kinds.push((kind, 1)),
                }
            }
            for &(kind, count) in kinds.iter().take(5) {
                ui.horizontal(|ui| {
                    ui.set_min_height(28.);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
                    icon(ui.painter(), r.center(), kind, 2.);
                    ui.add(Label::new(RichText::new(kind.label()).color(MUTED)).truncate());
                    right(ui, |ui| ui.colored_label(GRAY, format!("× {count}")));
                });
            }
            if kinds.len() > 5 {
                note_line(ui, &format!("and {} more kinds", kinds.len() - 5));
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                for (icon, label, visible) in
                    [(EYE, "Show all", true), (EYE_OFF, "Hide all", false)]
                {
                    if quiet_button(ui, icon, label).clicked() {
                        for &i in &ed.selected.ids {
                            ed.level.objects[i].visible = visible;
                        }
                    }
                }
            });
        });
    ui.add_space(4.);
    object_actions(ui, ed);
}

/// The page with nothing selected: the level's name and pixel size. Returns a page to open.
fn level_page(ui: &mut Ui, ed: &mut Editor) {
    Section::new(GLOBE, "Level")
        .show(ui, |ui| {
            field_stack(
                ui,
                "Level name",
                "Its title. Screens in Level UI can show it with {level}.",
                |ui| {
                    text_box(
                        ui,
                        TextEdit::singleline(&mut ed.level.name)
                            .char_limit(110)
                            .desired_width(f32::INFINITY)
                            .hint_text("Name your level"),
                    )
                },
            );
            field_stack(
                ui,
                "Pixel size",
                "How many screen pixels make one pixel of the scene. Bigger pixels look chunkier. This only changes your view while editing.",
                |ui| {
                    let sizes = [1, 2, 3, 4, 5];
                    let draws = sizes.map(|n| move |p: &Painter, r: Rect, ink: Color32| draw_pixels(p, r, ink, n));
                    let names = sizes.map(|n| format!("{n}×"));
                    let choices = names
                        .iter()
                        .zip(&draws)
                        .map(|(name, draw)| (name.as_str(), draw as Picture))
                        .collect::<Vec<_>>();
                    if let Some(i) = pictures(
                        ui,
                        "pixel",
                        &choices,
                        sizes.iter().position(|&n| n == ed.pixel_size),
                    ) {
                        ed.pixel_size = sizes[i];
                    }
                    let shown = ed.pixel_factor();
                    if shown != ed.pixel_size {
                        note_line(
                            ui,
                            &format!(
                                "The view is too big to draw at {}×, so it shows at {shown}×. A smaller window allows finer pixels.",
                                ed.pixel_size
                            ),
                        );
                    }
                },
            );
        });
}

pub(super) fn inspector(ctx: &Context, ed: &mut Editor, panels: &mut Panels) -> Rect {
    let mut highlight = Rect::NOTHING;
    if !panels.properties {
        return highlight;
    }
    SidePanel::right("details")
        .resizable(true)
        .default_width(roomy(ctx, PROPERTIES_MIN + 10.))
        .width_range(roomy(ctx, PROPERTIES_MIN)..=420.)
        .frame(bar(PANEL, 15, 12))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            ui.horizontal(|ui| {
                title(ui, "Properties");
                right(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    if !panels.pinned {
                        panels.properties = close_button(ui, "Properties", "Ctrl+3");
                    }
                    if (ed.brush.is_some() || !ed.selected.ids.is_empty())
                        && quiet_button(ui, GLOBE, "Level")
                            .on_hover_text("Show the level's settings")
                            .clicked()
                    {
                        ed.selected.set(None);
                        ed.brush = None;
                    }
                });
            });
            // Split the panel into pages, so each shows only a few controls.
            let main = if ed.brush.is_some() {
                ("Brushes", BRUSH)
            } else if ed.selected.ids.len() > 1 {
                ("Selection", SELECT_ALL)
            } else if ed.selected.only().is_some() {
                ("Object", OBJECT_BOX)
            } else {
                ("Level", GLOBE)
            };
            let context = Id::new((
                ed.brush.is_some(),
                ed.selected.only(),
                ed.selected.ids.len(),
            ));
            let page = pages(ui, main, context);
            ui.add_space(8.);
            ScrollArea::vertical()
                .id_salt(("props", ed.selected.only(), page))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    match page {
                        Page::Land => land_page(ui, ed),
                        Page::Weather => weather(ui, ed),
                        Page::Main => {
                            if ed.brush.is_some() {
                                highlight = brush_panel(ui, ed);
                            } else if ed.selected.ids.len() > 1 {
                                selection_page(ui, ed);
                            } else if let Some(i) = ed.selected.only() {
                                highlight = object_page(ui, ed, i);
                            } else {
                                level_page(ui, ed);
                            }
                        }
                    }
                    ui.add_space(8.);
                });
        });
    highlight
}

/// The Properties pages: the selection, brushes or level first, then land and weather.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
enum Page {
    #[default]
    Main,
    Land,
    Weather,
}

/// Draws the page tabs, each with an icon when every name still fits beside one. A new
/// selection or tool, given as `context`, goes back to the first page.
fn pages(ui: &mut Ui, (main, glyph): (&str, char), context: Id) -> Page {
    let id = Id::new("properties_page");
    let mut page = ui
        .data(|d| d.get_temp::<(Page, Id)>(id))
        .filter(|&(_, seen)| seen == context)
        .map_or(Page::Main, |(page, _)| page);
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::hover());
    ui.painter().rect_filled(track, 13, FIELD);
    let inner = track.shrink(3.);
    let gap = 3.;
    let width = (inner.width() - gap * 2.) / 3.;
    let font = FontId::proportional(TextStyle::Body.resolve(ui.style()).size + 1.);
    let tabs = [
        (main, glyph, Page::Main),
        ("Land", MOUNTAIN, Page::Land),
        ("Weather", WEATHER, Page::Weather),
    ];
    let names = tabs.map(|(label, _, _)| {
        ui.fonts_mut(|f| f.layout_no_wrap(label.into(), font.clone(), Color32::PLACEHOLDER))
    });
    let (glyph_size, space) = (15., 6.);
    let with_icons = names
        .iter()
        .all(|g| glyph_size + space + g.size().x + 14. <= width);
    for (i, ((label, glyph, choice), galley)) in tabs.into_iter().zip(names).enumerate() {
        let r = Rect::from_min_size(
            inner.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, inner.height()),
        );
        let response = ui.interact(r, id.with(i), Sense::click());
        let on = page == choice;
        let hot = response.hovered() || response.has_focus();
        let p = ui.painter();
        if on {
            p.rect_filled(r, 10, SELECTED);
        } else if hot {
            p.rect_filled(r, 10, CONTROL);
        }
        if response.has_focus() {
            focus_ring(p, r, 10.);
        }
        let ink = if on || hot { WHITE } else { MUTED };
        let size = galley.size();
        let total = if with_icons {
            glyph_size + space + size.x
        } else {
            size.x
        };
        let left = r.center().x - total / 2.;
        if with_icons {
            lucide(
                p,
                pos2(left + glyph_size / 2., r.center().y),
                glyph,
                glyph_size,
                ink,
            );
        }
        p.galley(
            pos2(left + total - size.x, r.center().y - size.y / 2.),
            galley,
            ink,
        );
        response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, on, label));
        if response.clicked() {
            page = choice;
        }
    }
    ui.data_mut(|d| d.insert_temp(id, (page, context)));
    page
}

/// A weather amount from 0 to 2, shown as 0% to 200% under an icon and a name.
fn amount(ui: &mut Ui, icon: char, label: &str, help: &str, value: &mut f32) {
    // Kept as loaded until the person actually moves it.
    let mut percent = *value * 100.;
    let slider = icon_stack(ui, icon, label, help, |ui| {
        ui.add(
            SliderField::new(&mut percent, 0.0..=200.)
                .decimals(0)
                .speed(1.)
                .suffix("%")
                .label(label),
        )
    });
    if slider.changed() {
        *value = percent / 100.;
    }
}

/// Time of day, weather and fireflies.
fn weather(ui: &mut Ui, ed: &mut Editor) {
    let lights = [Light::Day, Light::Sunset, Light::Night];
    let about = match ed.level.light {
        Light::Day => "Now: bright daylight with crisp shadows.",
        Light::Sunset => "Now: warm, golden light low in the sky.",
        Light::Night => "Now: a dark sky where lit lamps and campfires glow.",
    };
    Section::new(SUN_MOON, "Time of day")
        .help("The light over the whole level.")
        .caption(about)
        .show(ui, |ui| {
            if let Some(i) = segments(
                ui,
                "light",
                &[("Day", SUN), ("Sunset", SUNSET), ("Night", MOON)],
                lights.iter().position(|&l| ed.level.light == l),
            ) {
                ed.level.light = lights[i];
            }
        });
    gap(ui);
    let level = &mut ed.level;
    Section::new(CLOUD, "Sky")
        .help("Light and air. 100% is the usual amount and 0% turns it off.")
        .show(ui, |ui| {
            amount(
                ui,
                SUN_DIM,
                "Sun rays",
                "Soft beams of sunlight through the air.",
                &mut level.beams,
            );
            amount(ui, FOG, "Fog", "", &mut level.fog);
            amount(
                ui,
                HAZE,
                "Haze",
                "A light haze that softens the colors.",
                &mut level.haze,
            );
        });
    gap(ui);
    Section::new(RAIN, "Rain, snow and wind")
        .help("What falls from the sky and how windy it is. 0% turns it off.")
        .show(ui, |ui| {
            amount(ui, RAIN, "Rain", "", &mut level.rain);
            amount(
                ui,
                SNOWFLAKE,
                "Snowfall",
                "How much snow falls. Snowflakes also dust the tops of things.",
                &mut level.snowfall,
            );
            amount(ui, WIND, "Wind", "", &mut level.wind);
            amount(
                ui,
                LIGHTNING,
                "Storm",
                "Adds storm clouds, gusts and heavier rain.",
                &mut level.storm,
            );
            amount(
                ui,
                ZAP,
                "Lightning",
                "How bright the flashes are during a storm. 0% turns them off.",
                &mut level.lightning,
            );
        });
    gap(ui);
    Section::new(BUG, "Fireflies")
        .switch(&mut level.fireflies)
        .show(ui, |ui| {
            slider_row(ui, "Amount", &mut level.firefly_amount, 0..=200, 1., 0, "%")
                .on_hover_text("How many fireflies there are. 100% is the usual amount.");
        });
}

/// Plain words and a picture for each terrain.
fn terrain_info(terrain: Terrain) -> (&'static str, &'static [u8]) {
    match terrain {
        Terrain::Flat => (
            "Open, even grass. Paint and sculpt it any way you like.",
            include_bytes!("../../assets/pictures/flat.png"),
        ),
        Terrain::Creek => (
            "A stream with sandy paths. Add a bridge to cross it.",
            include_bytes!("../../assets/pictures/creek.png"),
        ),
        Terrain::Meadow => (
            "Wildflowers and tall grass, with woods all around.",
            include_bytes!("../../assets/pictures/meadow.png"),
        ),
        Terrain::Studio => (
            "A plain grid floor, handy for building and testing.",
            include_bytes!("../../assets/pictures/studio.png"),
        ),
    }
}

/// Terrain as four picture tiles instead of a list of names.
pub(super) fn terrain_choice(ui: &mut Ui, terrain: &mut Terrain) {
    let gap = 6.;
    let width = ((ui.available_width() - gap) * 0.5).floor();
    let height = 54.;
    let label = FontId::proportional(TextStyle::Body.resolve(ui.style()).size - 1.);
    for row in [
        [Terrain::Flat, Terrain::Creek],
        [Terrain::Meadow, Terrain::Studio],
    ] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for choice in row {
                let name = format!("{choice:?}");
                let (r, response) =
                    ui.allocate_exact_size(vec2(width, height + 24.), Sense::click());
                let on = *terrain == choice;
                let lift = (cute::bounce(ui.ctx(), response.id, response.hovered()) * 3.).round();
                let picture = Rect::from_min_size(r.min - vec2(0., lift), vec2(width, height));
                let (info, bytes) = terrain_info(choice);
                let texture = cute::picture(ui.ctx(), &name, bytes);
                // Show the middle of the picture at its own size, so every pixel stays square.
                let size = texture.size_vec2();
                let crop = vec2((width / size.x).min(1.), (height / size.y).min(1.));
                let uv = Rect::from_center_size(pos2(0.5, 0.5), crop);
                let p = ui.painter();
                p.add(
                    epaint::RectShape::filled(picture, 9, Color32::WHITE)
                        .with_texture(texture.id(), uv),
                );
                let ring = if on {
                    Stroke::new(2_f32, WHITE)
                } else if response.hovered() {
                    Stroke::new(1_f32, MUTED)
                } else {
                    Stroke::new(1_f32, CONTROL)
                };
                p.rect_stroke(picture, 9, ring, StrokeKind::Inside);
                if on {
                    lucide(
                        p,
                        pos2(r.right() - 10., r.bottom() - 10.),
                        CIRCLE_CHECK,
                        14.,
                        WHITE,
                    );
                }
                p.text(
                    pos2(r.left() + 2., r.bottom() - 10.),
                    Align2::LEFT_CENTER,
                    &name,
                    label.clone(),
                    if on { WHITE } else { MUTED },
                );
                response
                    .widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, &name));
                if response.on_hover_text(info).clicked() {
                    *terrain = choice;
                }
            }
        });
    }
}

pub(super) fn terrain_size(ui: &mut Ui, ed: &mut Editor) {
    let current = ed.level.field.size();
    ui.horizontal(|ui| {
        let gap = 10.;
        ui.spacing_mut().item_spacing.x = gap;
        let w = ((ui.available_width() - gap) * 0.5).floor();
        for (i, label) in ["Width", "Depth"].into_iter().enumerate() {
            ui.allocate_ui_with_layout(vec2(w, BOX + 24.), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing = vec2(4., 4.);
                ui.colored_label(MUTED, label);
                let (min, max) = (MIN_SIZE[i], MAX_SIZE[i]);
                let name = label.to_lowercase();
                stepper(
                    ui,
                    &mut ed.terrain_size[i],
                    min..=max,
                    w,
                    (&format!("Smaller {name}"), &format!("Larger {name}")),
                    &format!("Click to type a {name} from {min} to {max}, or drag sideways"),
                );
            });
        }
    });
    if current != ed.terrain_size {
        if (0..2).any(|i| ed.terrain_size[i] < current[i]) {
            warning(ui, "Shrinking crops the land outside the new edges.");
        }
        ui.horizontal(|ui| {
            if primary_button(ui, "Resize terrain").clicked() {
                ed.resize_terrain();
            }
            if quiet_button(ui, CLOSE, "Cancel").clicked() {
                ed.terrain_size = current;
            }
        });
    }
}

/// The ground and its size.
fn land_page(ui: &mut Ui, ed: &mut Editor) {
    Section::new(MOUNTAIN, "Ground").show(ui, |ui| terrain_choice(ui, &mut ed.level.terrain));
    gap(ui);
    let current = ed.level.field.size();
    let now = format!(
        "Now {} × {} grid squares, wide by deep.",
        current[0], current[1]
    );
    let card = Section::new(RULER, "Terrain size")
        .help("How much land the level has. Click a number to type a new size, or use − and +.")
        .note(&now)
        .action(MAXIMIZE, "Center the land and fit all of it in the view")
        .show(ui, |ui| terrain_size(ui, ed));
    if card.clicked(MAXIMIZE) {
        ed.focus = bevy::math::Vec2::ZERO;
        ed.zoom = ed.fit_zoom();
    }
}

fn brush_panel(ui: &mut Ui, ed: &mut Editor) -> Rect {
    Section::new(SHOVEL, "Sculpt")
        .help("Raise or lower the ground by dragging in the scene. Flatten brings it back to its starting height.")
        .show(ui, |ui| {
            let sculpt = [Brush::Raise, Brush::Lower, Brush::Flatten];
            if let Some(i) = segments(
                ui,
                "sculpt",
                &[("Raise", RAISE), ("Lower", LOWER), ("Flatten", FLATTEN)],
                sculpt.iter().position(|&b| ed.brush == Some(b)),
            ) {
                ed.brush = Some(sculpt[i]);
            }
        });
    gap(ui);
    let paint = Section::new(BRUSH, "Paint")
        .help("Paint the ground by dragging in the scene. Ground erases paint.")
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                for (i, (surface, color)) in [
                    (Surface::Ground, 0xb6ce60),
                    (Surface::Grass, 0x68a13e),
                    (Surface::Dirt, 0xac7047),
                    (Surface::Sand, 0xf5c481),
                    (Surface::Snow, 0xe4f6ff),
                    (Surface::Ice, 0x84dcdc),
                    (Surface::Water, 0x56cadd),
                ]
                .into_iter()
                .enumerate()
                {
                    let ui = &mut cols[i % 2];
                    let selected = ed.brush == Some(Brush::Paint(surface));
                    let (r, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), BOX), Sense::click());
                    let hot = response.hovered() || response.has_focus();
                    let p = ui.painter();
                    p.rect_filled(
                        r,
                        10,
                        if selected {
                            SELECTED
                        } else if hot {
                            HOVER
                        } else {
                            FIELD
                        },
                    );
                    if response.has_focus() {
                        focus_ring(p, r, 10.);
                    }
                    p.rect(
                        Rect::from_center_size(r.left_center() + vec2(16., 0.), Vec2::splat(14.)),
                        4,
                        Color32::from_rgb((color >> 16) as u8, (color >> 8) as u8, color as u8),
                        Stroke::new(1_f32, Color32::from_black_alpha(60)),
                        StrokeKind::Inside,
                    );
                    let name = format!("{surface:?}");
                    p.text(
                        r.left_center() + vec2(31., 0.),
                        Align2::LEFT_CENTER,
                        &name,
                        TextStyle::Body.resolve(ui.style()),
                        WHITE,
                    );
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::RadioButton, true, selected, &name)
                    });
                    if response.clicked() {
                        ed.brush = Some(Brush::Paint(surface));
                    }
                }
            });
        });
    let palette = paint.response.rect;
    gap(ui);
    let hint = match ed.brush {
        Some(Brush::Paint(Surface::Water)) => {
            "Water levels the ground and blocks the way. Place a bridge to cross it."
        }
        Some(Brush::Flatten) => "Brings the land back to its starting height.",
        Some(Brush::Paint(Surface::Snow)) => {
            "Lays raised snow. Walk across it in Play to leave footprints."
        }
        Some(Brush::Paint(Surface::Dirt)) => "Paints a brown dirt path that follows the slopes.",
        Some(Brush::Paint(Surface::Ice)) => {
            "Paints solid ice over water to make a crossing you can walk on."
        }
        Some(Brush::Paint(Surface::Ground)) => {
            "Erases surface paint and brings back the bare ground."
        }
        _ => "Drag in the scene to brush. Ctrl+Z undoes a stroke.",
    };
    Section::new(CIRCLE_DASHED, "Brush")
        .help("The size and strength of each stroke.")
        .caption(hint)
        .show(ui, |ui| {
            slider_stack(
                ui,
                "Brush size",
                "",
                SliderField::new(&mut ed.radius, 0.2..=4.)
                    .decimals(2)
                    .speed(0.025),
            );
            if matches!(ed.brush, Some(Brush::Raise | Brush::Lower)) {
                slider_stack(
                    ui,
                    "Height per stroke",
                    "",
                    SliderField::new(&mut ed.strength, 0.05..=1.)
                        .decimals(2)
                        .speed(0.01),
                );
            }
        });
    palette.expand(4.).intersect(ui.clip_rect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspector_shows_only_relevant_controls() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(Level::empty(), None);
        for (kind, role) in [
            (Kind::Traveler, Role::Player),
            (Kind::Sign, Role::Scenery),
            (Kind::Spark, Role::Pickup),
            (Kind::Particles, Role::Scenery),
        ] {
            ed.add(kind);
            let obj = ed.level.objects.last_mut().unwrap();
            obj.settings.message = "Try this".into();
            let frame = |ed: &mut Editor| {
                ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 2400.))),
                        ..Default::default()
                    },
                    |ctx| {
                        inspector(ctx, ed, &mut Panels::default());
                    },
                )
            };
            frame(&mut ed);
            let output = frame(&mut ed);
            let has = |label: &str| {
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            };
            assert!(has("Tint") && has("Height"));
            assert_eq!(has("Cast shadow"), kind != Kind::Particles);
            assert_eq!(has("Effect speed"), kind == Kind::Particles);
            assert_eq!(has("Walk speed"), role == Role::Player);
            assert_eq!(has("Hit radius"), role == Role::Scenery);
            assert_eq!(has("When E is pressed"), role == Role::Scenery);
            assert_eq!(has("Hint radius"), role == Role::Scenery);
            assert_eq!(has("Pickup radius"), role == Role::Pickup);
        }
    }

    #[test]
    fn choices_keep_their_names_at_the_narrowest_panels() {
        let groups = [
            [("Day", SUN), ("Sunset", SUNSET), ("Night", MOON)],
            [("Raise", RAISE), ("Lower", LOWER), ("Flatten", FLATTEN)],
            [
                ("Start", SCREEN_START),
                ("HUD", SCREEN_HUD),
                ("End", SCREEN_END),
            ],
        ];
        // Every editor font size the settings allow.
        for font in [12., 14., 16.] {
            let ctx = Context::default();
            style(&ctx);
            ctx.style_mut(|s| {
                for (text, id) in &mut s.text_styles {
                    if matches!(text, TextStyle::Body | TextStyle::Button) {
                        id.size = font;
                    }
                }
            });
            for (i, choices) in groups.iter().enumerate() {
                // Content width is the panel width less its side margins.
                let width = if i < 2 {
                    roomy(&ctx, PROPERTIES_MIN) - 30.
                } else {
                    roomy(&ctx, studio::SCREENS_WIDTH) - 28.
                };
                let mut output = None;
                for _ in 0..2 {
                    output = Some(ctx.run(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.))),
                            ..Default::default()
                        },
                        |ctx| {
                            CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                                segments(ui, "test", choices, Some(0));
                            });
                        },
                    ));
                }
                let output = output.unwrap();
                let segment = (width - 6. - 6.) / 3.;
                for (label, _) in choices {
                    let text = output
                        .shapes
                        .iter()
                        .find_map(|s| match &s.shape {
                            Shape::Text(t) if t.galley.text() == *label => Some(t.galley.size().x),
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("{label} lost its name at {font} pt"));
                    // Icon, gap and name, with room to spare on both sides.
                    assert!(
                        15. + 5. + text + 12. <= segment,
                        "{label} is tight at {font} pt"
                    );
                }
            }
        }
    }

    #[test]
    fn terrain_and_scenery_controls_work_in_the_inspector() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(
            Level {
                terrain: Terrain::Meadow,
                ..Level::empty()
            },
            None,
        );
        let frame = |ed: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1250., 950.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    shelf(ctx, ed, &mut Panels::default());
                    inspector(ctx, ed, &mut Panels::default());
                },
            )
        };
        let click = |ed: &mut Editor, label: &str| {
            frame(ed, vec![]);
            let output = frame(ed, vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        let rect = Rect::from_min_size(t.pos, t.galley.size());
                        assert!(s.clip_rect.contains_rect(rect), "{label} is clipped");
                        Some(rect.center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"));
            // Move from the shelf before pressing, so the scroll area sees a stationary click.
            frame(ed, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    ed,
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
        };
        ed.brush = Some(Brush::Raise);
        ed.terrain_size = MAX_SIZE;
        // Terrain size lives on the Land page, the brushes on the first page.
        click(&mut ed, "Land");
        click(&mut ed, "Resize terrain");
        assert_eq!(ed.level.field.size(), MAX_SIZE);
        // The − and + buttons beside Width step the size by one.
        let width = {
            frame(&mut ed, vec![]);
            let output = frame(&mut ed, vec![]);
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == "Width" => {
                        Some(Rect::from_min_size(t.pos, t.galley.size()))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let step = |ed: &mut Editor, pos: Pos2| {
            frame(ed, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    ed,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        };
        let minus = pos2(width.left() + STEP / 2., width.bottom() + 4. + BOX / 2.);
        step(&mut ed, minus);
        assert_eq!(ed.terrain_size, [MAX_SIZE[0] - 1, MAX_SIZE[1]]);
        ed.terrain_size = MAX_SIZE;
        assert_eq!(ed.brush, Some(Brush::Raise));
        assert_eq!(ed.level.terrain, Terrain::Meadow);
        click(&mut ed, "Creek");
        assert_eq!(ed.level.terrain, Terrain::Creek);
        click(&mut ed, "Weather");
        click(&mut ed, "Night");
        assert_eq!(ed.level.light, Light::Night);
        click(&mut ed, "Brushes");
        click(&mut ed, "Lower");
        assert_eq!(ed.brush, Some(Brush::Lower));
        for surface in [Surface::Dirt, Surface::Ice] {
            click(&mut ed, &format!("{surface:?}"));
            assert_eq!(ed.brush, Some(Brush::Paint(surface)));
        }
        click(&mut ed, "Land");
        // Fit is the icon action in the header of Terrain size.
        click(&mut ed, &MAXIMIZE.to_string());
        let span = ed.level.field.extent() * bevy::math::vec2(2., 1.2) * ed.density();
        assert!(span.cmplt(ed.resolution().as_vec2()).all());
        click(&mut ed, "Trees");
        click(&mut ed, "Maple");
        assert_eq!(ed.level.objects[0].kind, Kind::Tree(Species::Maple));
        click(&mut ed, "Dead tree");
        assert_eq!(ed.level.objects[0].kind, Kind::DeadTree(Species::Maple));
        click(&mut ed, "Rocks");
        click(&mut ed, "River rock");
        assert_eq!(ed.level.objects[1].kind, Kind::RiverRock);
        click(&mut ed, "Build");
        click(&mut ed, "Wooden wall");
        click(&mut ed, "Windows");
        assert_eq!(ed.level.objects[2].kind, Kind::WindowWall);
        click(&mut ed, "Doorway");
        click(&mut ed, "Start open");
        assert_eq!(ed.level.objects[2].kind, Kind::Door);
        assert!(ed.level.objects[2].build.open);
        click(&mut ed, "Wooden roof");
        assert_eq!(ed.level.objects[3].position[1], 2.5);
        click(&mut ed, "Campfire");
        click(&mut ed, "Lit");
        assert!(!ed.level.objects[4].build.lit);
        click(&mut ed, "Waterside");
        click(&mut ed, "Pond bridge");
        click(&mut ed, "Stone");
        assert_eq!(ed.level.objects[5].build.span, Span::Stone);
        click(&mut ed, "Pier");
        click(&mut ed, "Front railing");
        assert!(!ed.level.objects[6].build.right && ed.level.objects[6].build.left);
        click(&mut ed, "Boat");
        click(&mut ed, "Oars");
        assert!(!ed.level.objects[7].build.dressed);
    }

    /// Draws Properties alone on a screen of `size`, with these input events.
    fn draw(ctx: &Context, ed: &mut Editor, size: Vec2, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                inspector(ctx, ed, &mut Panels::default());
            },
        )
    }

    /// Where every text was drawn, with the area it was clipped to.
    fn texts(output: &FullOutput) -> Vec<(String, Rect, Rect)> {
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    Rect::from_min_size(t.pos, t.galley.size()),
                    s.clip_rect,
                )),
                _ => None,
            })
            .collect()
    }

    /// Where `text` was drawn, top to bottom.
    fn find_all(output: &FullOutput, text: &str) -> Vec<Rect> {
        let mut found = texts(output)
            .into_iter()
            .filter(|(t, _, _)| t == text)
            .map(|(_, rect, _)| rect)
            .collect::<Vec<_>>();
        found.sort_by(|a, b| a.top().total_cmp(&b.top()));
        found
    }

    /// Settles the layout over two frames and clicks the `nth` drawing of `text`, the way a
    /// person does: move there, press, release.
    fn click_nth(ctx: &Context, ed: &mut Editor, size: Vec2, text: &str, nth: usize) {
        draw(ctx, ed, size, vec![]);
        let output = draw(ctx, ed, size, vec![]);
        let pos = find_all(&output, text)
            .get(nth)
            .unwrap_or_else(|| panic!("missing {text} #{nth}"))
            .center();
        draw(ctx, ed, size, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            let press = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            draw(ctx, ed, size, vec![Event::PointerMoved(pos), press]);
        }
    }

    /// Tall enough to show a whole object page without scrolling.
    const TALL: Vec2 = vec2(1000., 2400.);

    #[test]
    fn reset_actions_put_back_only_their_own_section() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(Level::empty(), None);
        ed.add(Kind::Sign);
        let o = &mut ed.level.objects[0];
        o.position = [1.5, 0.5, -1.];
        o.yaw = 45.;
        o.scale = 2.;
        o.settings.height = 1.5;
        o.settings.tint = [10, 20, 30];
        o.settings.cast_shadow = false;
        o.radius = 2.5;
        o.settings.interaction = Interaction::Checkpoint;
        o.settings.message = "Hello".into();
        o.settings.message_radius = 4.;
        let defaults = Object::new(Kind::Sign, bevy::math::Vec2::ZERO);
        let reset = RESET.to_string();
        // One Reset per section, top to bottom: Transform, Appearance, Gameplay and Nearby.
        draw(&ctx, &mut ed, TALL, vec![]);
        assert_eq!(
            find_all(&draw(&ctx, &mut ed, TALL, vec![]), &reset).len(),
            4
        );

        // From the bottom up, so the sections still to check keep their place.
        click_nth(&ctx, &mut ed, TALL, &reset, 3);
        let o = &ed.level.objects[0];
        assert_eq!(o.settings.interaction, Interaction::None);
        assert!(o.settings.message.is_empty());
        assert_eq!(o.settings.message_radius, defaults.settings.message_radius);
        assert_eq!(o.radius, 2.5, "the hit radius belongs to Gameplay");

        click_nth(&ctx, &mut ed, TALL, &reset, 2);
        let o = &ed.level.objects[0];
        assert_eq!(o.radius, defaults.radius);
        assert_eq!(o.settings.tint, [10, 20, 30], "tint belongs to Appearance");

        click_nth(&ctx, &mut ed, TALL, &reset, 1);
        let o = &ed.level.objects[0];
        assert_eq!(o.settings.tint, [255; 3]);
        assert!(o.settings.cast_shadow);
        assert_eq!((o.yaw, o.scale), (45., 2.), "rotation belongs to Transform");

        click_nth(&ctx, &mut ed, TALL, &reset, 0);
        let o = &ed.level.objects[0];
        assert_eq!(o.position, defaults.position);
        assert_eq!((o.yaw, o.scale, o.settings.height), (0., 1., 1.));

        // A building's own section puts back its style, sizes and options.
        ed.add(Kind::Roof);
        let roof = &mut ed.level.objects[1];
        roof.build.roof = crate::camp::Roof::Shed;
        roof.build.depth = 7.;
        roof.build.left = false;
        roof.extensions = 3;
        roof.yaw = 90.;
        // Transform, Roof, Appearance and Gameplay.
        click_nth(&ctx, &mut ed, TALL, &reset, 1);
        let roof = &ed.level.objects[1];
        assert_eq!(roof.build, crate::camp::Build::default());
        assert_eq!(roof.extensions, 0);
        assert_eq!(roof.yaw, 90.);
    }

    #[test]
    fn role_and_e_choices_change_the_object() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(Level::empty(), None);
        ed.add(Kind::Traveler);
        ed.add(Kind::Sign);
        let has = |ed: &mut Editor, text: &str| {
            draw(&ctx, ed, TALL, vec![]);
            !find_all(&draw(&ctx, ed, TALL, vec![]), text).is_empty()
        };
        let click = |ed: &mut Editor, text: &str| click_nth(&ctx, ed, TALL, text, 0);

        // A level has one player, so the Traveler steps down.
        click(&mut ed, "Player");
        assert_eq!(ed.level.objects[1].role, Role::Player);
        assert_eq!(ed.level.objects[0].role, Role::Scenery);
        assert!(has(&mut ed, "Walk speed") && !has(&mut ed, "When E is pressed"));
        click(&mut ed, "Pickup");
        assert_eq!(ed.level.objects[1].role, Role::Pickup);
        assert!(has(&mut ed, "Pickup radius") && has(&mut ed, "Message on pickup"));
        click(&mut ed, "Scenery");
        assert_eq!(ed.level.objects[1].role, Role::Scenery);

        // Without a message or an action there is nothing to come near to.
        assert!(!has(&mut ed, "Hint radius"));
        click(&mut ed, "Save checkpoint");
        assert_eq!(
            ed.level.objects[1].settings.interaction,
            Interaction::Checkpoint
        );
        assert!(has(&mut ed, "Hint radius"));
        click(&mut ed, "Go to another level");
        assert_eq!(ed.level.objects[1].settings.interaction, Interaction::Exit);
        assert!(has(&mut ed, "Level to open"));
        click(&mut ed, "Nothing");
        assert_eq!(ed.level.objects[1].settings.interaction, Interaction::None);
        assert!(!has(&mut ed, "Level to open") && !has(&mut ed, "Hint radius"));

        // On a door, doing nothing else leaves E to open and close it.
        ed.add(Kind::Door);
        assert!(has(&mut ed, "Open and close") && !has(&mut ed, "Nothing"));
    }

    #[test]
    fn hit_radius_and_e_choices_are_explained() {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(Level::empty(), None);
        ed.add(Kind::Sign);
        ed.level.objects[0].settings.message = "Follow the river".into();
        draw(&ctx, &mut ed, TALL, vec![]);
        let output = draw(&ctx, &mut ed, TALL, vec![]);
        let all = texts(&output);
        let help = find_all(&output, &INFO.to_string());
        // A radius has an "i" on its name's line, and its explanation waits in that tooltip.
        let hidden = |name: &str, words: &str| {
            let name = find_all(&output, name)[0];
            assert!(
                help.iter().any(|h| name.y_range().contains(h.center().y)),
                "{name:?} has no info icon"
            );
            assert!(
                !all.iter().any(|(t, _, _)| t.contains(words)),
                "{words:?} is shown instead of waiting under the info icon"
            );
        };
        // Each E choice says what it does under its name.
        let explained = |name: &str, words: &str| {
            let name = find_all(&output, name)[0];
            assert!(
                help.iter().any(|h| name.y_range().contains(h.center().y)),
                "{name:?} has no help icon"
            );
            let (_, line, _) = all
                .iter()
                .find(|(t, _, _)| t.contains(words))
                .unwrap_or_else(|| panic!("nothing says {words:?}"));
            assert!(
                line.top() > name.bottom(),
                "{words:?} is not under its name"
            );
        };
        hidden(
            "Hit radius",
            "How close the player can walk before bumping into it",
        );
        hidden(
            "Hint radius",
            "How close the player must be to see the message and use E",
        );
        explained("When E is pressed", "E does nothing");
        explained("When E is pressed", "Saves progress here");
        explained("When E is pressed", "Opens another level");
    }

    #[test]
    fn every_page_fits_the_narrowest_panel_at_every_text_size() {
        let mut ed = Editor::new(Level::empty(), None);
        for kind in PALETTE {
            ed.add(kind);
        }
        let sign = ed
            .level
            .objects
            .iter()
            .position(|o| o.kind == Kind::Sign)
            .unwrap();
        ed.level.objects[sign].settings.interaction = Interaction::Exit;
        ed.level.objects[sign].settings.message = "Follow the river".into();
        // Every object, then a selection, the brushes and the level with its Land and Weather.
        let mut views = (0..ed.level.objects.len())
            .map(|i| (Some(vec![i]), None, Page::Main))
            .collect::<Vec<_>>();
        views.push((Some(vec![0, 1, 2]), None, Page::Main));
        views.push((None, Some(Brush::Raise), Page::Main));
        for page in [Page::Main, Page::Land, Page::Weather] {
            views.push((None, None, page));
        }
        for font in [12., 14., 16.] {
            let ctx = Context::default();
            style(&ctx);
            ctx.style_mut(|s| {
                for (text, id) in &mut s.text_styles {
                    if matches!(text, TextStyle::Body | TextStyle::Button) {
                        id.size = font;
                    }
                }
            });
            // Dragged as narrow as it goes.
            ctx.data_mut(|d| {
                d.insert_persisted(
                    Id::new("details"),
                    panel::PanelState {
                        rect: Rect::from_min_size(Pos2::ZERO, vec2(10., 10.)),
                    },
                )
            });
            for (ids, brush, page) in &views {
                ed.selected.set(None);
                ed.selected.ids.extend(ids.iter().flatten());
                ed.brush = *brush;
                let context = Id::new((
                    ed.brush.is_some(),
                    ed.selected.only(),
                    ed.selected.ids.len(),
                ));
                ctx.data_mut(|d| d.insert_temp(Id::new("properties_page"), (*page, context)));
                let what = format!(
                    "{:?} {brush:?} {page:?} at {font} pt",
                    ids.as_ref().map(|i| ed.level.objects[i[0]].kind)
                );
                draw(&ctx, &mut ed, vec2(1400., 3000.), vec![]);
                let output = draw(&ctx, &mut ed, vec2(1400., 3000.), vec![]);
                let panel = panel::PanelState::load(&ctx, Id::new("details"))
                    .unwrap()
                    .rect;
                assert!(
                    panel.width() <= roomy(&ctx, PROPERTIES_MIN) + 1.,
                    "{what}: {panel:?}"
                );
                let boxes = output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Rect(r) if r.fill == FIELD => Some(r.rect),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                for b in &boxes {
                    assert!(
                        b.height() >= BOX - 0.5,
                        "{what}: {b:?} is too small to type into"
                    );
                }
                for (text, rect, clip) in texts(&output) {
                    if text.trim().is_empty() {
                        continue;
                    }
                    assert!(!text.ends_with('…'), "{what}: {text:?} is cut short");
                    assert!(
                        rect.left() >= clip.left() - 0.5 && rect.right() <= clip.right() + 0.5,
                        "{what}: {text:?} runs out of the panel"
                    );
                    // A value stays inside the box that holds it.
                    if let Some(b) = boxes.iter().find(|b| b.contains(rect.center()))
                        && b.height() < 2. * BOX
                    {
                        assert!(
                            rect.left() >= b.left() - 0.5 && rect.right() <= b.right() + 0.5,
                            "{what}: {text:?} spills out of its box"
                        );
                    }
                }
            }
        }
    }
}
