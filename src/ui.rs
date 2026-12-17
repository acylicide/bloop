mod audio;
pub(crate) mod context;
mod cute;
mod debug;
mod panels;
mod properties;
mod scripts;
mod settings;
mod studio;
mod support;
mod telemetry;
mod tour;
mod welcome;
mod widgets;
use crate::{
    editor::{Editor, Shelf},
    files::Action,
    gizmo::Grip,
    icons::*,
    level::*,
    render::Canvas,
    viewport,
};
use crate::{
    script,
    terrain::{Brush, MAX_SIZE, MIN_SIZE, Surface},
};
use bevy::prelude::{Res, ResMut, Result};
use bevy_egui::{EguiContexts, egui::*};
use cute::CALM;
use panels::{Panels, close_button};
use settings::Settings;
pub(crate) use settings::config_dir;
pub use tour::Tour;
use welcome::Welcome;
use widgets::*;

// How to use each color is described at the top of `ui/widgets.rs`.
// A near-black base where depth comes from hairline edges, not from lighter gray fills.
const PANEL: Color32 = Color32::from_rgb(8, 8, 9);
/// The cards that group a section's controls: a step lighter than `PANEL`, with no edge.
const SURFACE: Color32 = Color32::from_rgb(17, 17, 19);
const BAR: Color32 = Color32::from_rgb(0, 0, 0);
const FIELD: Color32 = Color32::from_rgb(4, 4, 5);
/// The hairline around cards, buttons and boxes.
const LINE: Color32 = Color32::from_rgb(38, 38, 41);
const CONTROL: Color32 = Color32::from_rgb(25, 25, 27);
const HOVER: Color32 = Color32::from_rgb(36, 36, 39);
const ACTIVE: Color32 = Color32::from_rgb(48, 48, 52);
/// The chosen tab, tool, row or option: a soft lift with white words, never a white block.
const SELECTED: Color32 = Color32::from_rgb(40, 40, 44);
pub const WHITE: Color32 = Color32::from_rgb(244, 244, 245);
const MUTED: Color32 = Color32::from_rgb(178, 178, 184);
const GRAY: Color32 = Color32::from_rgb(132, 132, 139);
/// The one friendly color, a fresh leaf green, kept for live values: the filled part of a
/// slider, a switch that is on and the edge of the box being typed in.
const ACCENT: Color32 = Color32::from_rgb(134, 214, 118);

fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (family, name, bytes) in [
        (
            FontFamily::Proportional,
            "Geist",
            include_bytes!("../assets/fonts/Geist-Regular.ttf").as_slice(),
        ),
        (
            FontFamily::Monospace,
            "Geist Mono",
            include_bytes!("../assets/fonts/GeistMono-Regular.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts
            .families
            .get_mut(&family)
            .unwrap()
            .insert(0, name.into());
    }
    fonts.font_data.insert(
        LUCIDE.into(),
        FontData::from_static(include_bytes!("../assets/fonts/Lucide.ttf"))
            .tweak(FontTweak {
                // Rounding to whole pixels otherwise leaves the icons slightly high.
                y_offset_factor: 0.03,
                ..Default::default()
            })
            .into(),
    );
    fonts
        .families
        .insert(FontFamily::Name(LUCIDE.into()), vec![LUCIDE.into()]);
    ctx.set_fonts(fonts);
    settings::Preferences::default().apply(ctx);
    ctx.style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.extreme_bg_color = FIELD;
        v.faint_bg_color = BAR;
        // Windows and menus are cards too: no edge, just their shadow.
        v.window_stroke = Stroke::NONE;
        // No lighter title bar on the window in front: windows stay one calm near-black.
        v.window_highlight_topmost = false;
        v.window_corner_radius = CornerRadius::same(16);
        v.menu_corner_radius = CornerRadius::same(12);
        for widget in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            widget.corner_radius = CornerRadius::same(9);
            widget.bg_stroke = Stroke::new(1_f32, LINE);
            widget.fg_stroke.color = WHITE;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
        v.widgets.hovered.bg_stroke = Stroke::new(1_f32, Color32::from_rgb(58, 58, 62));
        v.widgets.inactive.weak_bg_fill = CONTROL;
        v.widgets.inactive.bg_fill = CONTROL;
        v.widgets.hovered.weak_bg_fill = HOVER;
        v.widgets.hovered.bg_fill = HOVER;
        v.widgets.active.bg_fill = ACTIVE;
        v.widgets.active.weak_bg_fill = ACTIVE;
        v.widgets.open.bg_fill = ACTIVE;
        v.widgets.open.weak_bg_fill = ACTIVE;
        v.selection.bg_fill = ACTIVE;
        v.selection.stroke = Stroke::new(1., WHITE);
        v.slider_trailing_fill = true;
        // Every box to type into is dark, with a thick accent caret that is easy to find.
        // Their size and edges come from `text_box`, `value_box` and the other input helpers.
        v.text_edit_bg_color = Some(FIELD);
        v.text_cursor.stroke = Stroke::new(2_f32, ACCENT);
    });
}
fn bar(color: Color32, x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(color)
        .inner_margin(Margin::symmetric(x, y))
}
/// Lays out `draw` from the right edge leftwards, centered vertically, and returns its value.
fn right<R>(ui: &mut Ui, draw: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::right_to_left(Align::Center), draw)
        .inner
}
/// A low-key action that still reads as clickable, with an underline and a hand cursor.
fn link(ui: &mut Ui, text: &str) -> Response {
    let id = ui.next_auto_id();
    let hot = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.hovered() || r.has_focus());
    let color = if hot { WHITE } else { GRAY };
    ui.add(Button::new(RichText::new(text).color(color).underline()).frame(false))
}

/// Egui ignores its own `interact_cursor` setting, so give every click target a hand cursor here.
/// Widgets that also drag, such as sliders and the scene, choose their own.
fn pointing_cursor(ctx: &Context) {
    if ctx.output(|o| o.cursor_icon) != CursorIcon::Default {
        return;
    }
    let hovered = ctx.interaction_snapshot(|i| i.hovered.clone());
    let clickable = hovered.into_iter().any(|id| {
        ctx.read_response(id).is_some_and(|r| {
            // Floating areas sense clicks only to come to the front.
            r.enabled()
                && r.sense.senses_click()
                && !r.sense.senses_drag()
                && id != r.layer_id.id.with("move")
        })
    });
    if clickable {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
}

fn header_button(ui: &mut Ui, label: &str, icon: char, active: bool, enabled: bool) -> bool {
    let response = ui.add_enabled(enabled, |ui: &mut Ui| {
        let id = Id::new(label);
        let mut button = Button::new(Atom::custom(id, Vec2::splat(20.)));
        if active {
            button = button.fill(ACTIVE).stroke(Stroke::new(1., MUTED));
        }
        let button = button.atom_ui(ui);
        if let Some(rect) = button.rect(id) {
            lucide(ui.painter(), rect.center(), icon, 18., WHITE);
        }
        button.response
    });
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, active, label));
    response
        .on_hover_text(label)
        .on_disabled_hover_text(label)
        .clicked()
}

/// A header toggle with an icon and its name. `named` is false only when the window is too narrow.
fn named_button(
    ui: &mut Ui,
    label: &str,
    icon: char,
    active: bool,
    named: bool,
    tip: &str,
) -> bool {
    if !named {
        return header_button(ui, label, icon, active, true);
    }
    let id = Id::new(label);
    let mut button = Button::new((Atom::custom(id, Vec2::splat(20.)), label));
    if active {
        button = button.fill(ACTIVE).stroke(Stroke::new(1_f32, MUTED));
    }
    let button = button.atom_ui(ui);
    if let Some(rect) = button.rect(id) {
        lucide(ui.painter(), rect.center(), icon, 18., WHITE);
    }
    let response = button.response;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, active, label));
    response.on_hover_text(tip).clicked()
}

/// Paints the Play or Stop button's glyph and label as one centered group.
/// Without a player the button is gray and can't be clicked.
fn play_button(ui: &mut Ui, rect: Rect, playing: bool, enabled: bool) -> Response {
    let (fill, ink) = if playing {
        (Color32::from_rgb(255, 154, 141), FIELD)
    } else if enabled {
        (WHITE, FIELD)
    } else {
        (Color32::from_gray(74), Color32::from_gray(150))
    };
    let response = ui
        .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            if !enabled {
                ui.disable();
            }
            ui.put(rect, Button::new("").fill(fill).corner_radius(14))
        })
        .inner;
    let label = if playing { "Stop" } else { "Play" };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    let p = ui.painter();
    let galley = p.layout_no_wrap(
        label.into(),
        FontId::proportional(TextStyle::Button.resolve(ui.style()).size + 1.),
        ink,
    );
    // Size the glyph to the capital letters so the two read as one label.
    let glyph = (galley.size().y * 0.62).round();
    let gap = 7.;
    let left = (rect.center().x - (glyph + gap + galley.size().x) * 0.5).round();
    let middle = rect.center().y;
    let shape = Rect::from_min_size(pos2(left, middle - glyph * 0.5), Vec2::splat(glyph));
    if playing {
        p.rect_filled(shape.shrink(0.5), 2, ink);
    } else {
        // Nudge the triangle right so it looks centered by eye.
        let tip = shape.right() + 1.;
        let points = vec![
            pos2(shape.left() + 1., shape.top()),
            pos2(tip, middle),
            pos2(shape.left() + 1., shape.bottom()),
        ];
        p.add(Shape::convex_polygon(
            points,
            ink,
            Stroke::new(1.5_f32, ink),
        ));
    }
    p.galley(
        pos2(left + glyph + gap, middle - galley.size().y * 0.5),
        galley,
        ink,
    );
    response
}

/// Says why Play is grayed out, in a pill at the top of the view.
fn no_player_hint(ui: &Ui) {
    let p = ui.painter();
    let galley = p.layout_no_wrap(
        crate::editor::NO_PLAYER.into(),
        FontId::proportional(14.),
        WHITE,
    );
    let size = galley.size() + vec2(56., 18.);
    let top = ui.max_rect().center_top() + vec2(0., 14.);
    let pill = Rect::from_center_size(top + vec2(0., size.y * 0.5), size);
    p.rect(
        pill,
        size.y * 0.5,
        Color32::from_black_alpha(190),
        Stroke::new(1_f32, Color32::from_white_alpha(28)),
        StrokeKind::Inside,
    );
    icon(
        p,
        pos2(pill.left() + 22., pill.center().y),
        Kind::Traveler,
        2.,
    );
    p.galley(
        pos2(pill.left() + 40., pill.center().y - galley.size().y * 0.5),
        galley,
        WHITE,
    );
}

/// Width of the File and View menus.
const MENU_WIDTH: f32 = 230.;

/// A menu entry with its shortcut lined up on the right. Closes the menu when clicked.
fn menu_item(ui: &mut Ui, label: &str, shortcut: &str) -> bool {
    let clicked = ui
        .add(Button::new(label).shortcut_text(RichText::new(shortcut).color(MUTED)))
        .clicked();
    if clicked {
        ui.close();
    }
    clicked
}

fn icon_button(ui: &mut Ui, label: &str, icon: char) -> Response {
    let id = Id::new(label);
    let button = Button::new((Atom::custom(id, Vec2::splat(20.)), label)).atom_ui(ui);
    if let Some(rect) = button.rect(id) {
        lucide(ui.painter(), rect.center(), icon, 18., WHITE);
    }
    button.response
}

fn header(ctx: &Context, ed: &mut Editor, tour: &mut Tour, settings: &mut Settings) {
    TopBottomPanel::top("main")
        .exact_height(56.)
        .frame(bar(BAR, 16, 0))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                logo(ui);
                ui.label(RichText::new("bloop").size(21.).strong().color(WHITE));
                ui.add_space(6.);
                ui.add_space(4.);
                let playing = ed.play.is_some();
                if !playing {
                    ui.menu_button("File", |ui| {
                        ui.set_width(MENU_WIDTH);
                        if menu_item(ui, "New level…", "Ctrl+N") {
                            settings.start_screen = true;
                        }
                        for (label, shortcut, action) in [
                            ("Open…", "Ctrl+O", Action::Open(None)),
                            ("Save", "Ctrl+S", Action::Save(false)),
                            ("Save as…", "", Action::Save(true)),
                            ("Recover draft…", "", Action::FindDraft),
                            ("Copy level code", "", Action::CopyCode),
                            ("Paste level code", "", Action::PasteCode),
                            ("Import asset…", "", Action::Import(None)),
                            ("Load demo", "", Action::Demo),
                        ] {
                            if menu_item(ui, label, shortcut) {
                                ed.action(action);
                            }
                        }
                        ui.separator();
                        if menu_item(ui, "Settings", "Ctrl+,") {
                            settings.open = true;
                        }
                        if menu_item(ui, "Exit", "") {
                            ed.action(Action::Exit);
                        }
                    });
                    let enabled = !settings.pinned && !ed.designer.open;
                    panels::menu(ui, settings, enabled);
                    if header_button(ui, "Undo   Ctrl+Z", UNDO, false, ed.can_undo()) {
                        ed.history(false);
                    }
                    if header_button(ui, "Redo   Ctrl+Y", REDO, false, ed.can_redo()) {
                        ed.history(true);
                    }
                    ui.add_space(4.);
                }
                ui.add_sized(
                    [
                        (ui.max_rect().center().x - ui.cursor().left() - 62.).clamp(20., 185.),
                        28.,
                    ],
                    Label::new(
                        RichText::new(format!(
                            "{}{}",
                            ed.level.name,
                            if ed.dirty() { " *" } else { "" }
                        ))
                        .color(MUTED),
                    )
                    .truncate(),
                );
                let center = ui.max_rect().center();
                let r = Rect::from_center_size(center, vec2(98., 32.));
                tour.play = r;
                if play_button(ui, r, playing, playing || ed.can_play())
                    .on_hover_text(if playing {
                        "Back to editing   F5"
                    } else {
                        "Try your level   F5"
                    })
                    .on_disabled_hover_text(crate::editor::NO_PLAYER)
                    .clicked()
                {
                    ed.toggle_play();
                }
                // Name every button when there's room, dropping the tour's name first.
                let room = ui.max_rect().right() - r.right() - 12.;
                let named = |labels: &[&str]| {
                    let text = labels
                        .iter()
                        .map(|l| {
                            ui.fonts_mut(|f| {
                                f.layout_no_wrap(
                                    (*l).into(),
                                    TextStyle::Button.resolve(ui.style()),
                                    WHITE,
                                )
                                .size()
                                .x
                            })
                        })
                        .sum::<f32>();
                    let spacing = ui.spacing();
                    text + labels.len() as f32
                        * (20.
                            + 2. * spacing.button_padding.x
                            + spacing.icon_spacing
                            + spacing.item_spacing.x)
                };
                let tools = ["Script", "Sound", "Level UI"];
                let save_width = 86.;
                let tour_named =
                    named(&[&tools[..], &["Quick tour"]].concat()) + save_width <= room;
                let tools_named = tour_named || named(&tools) + 44. + save_width <= room;
                right(ui, |ui| {
                    if playing {
                        if tab(ui, "Debug", ed.debug) {
                            ed.debug = !ed.debug;
                            if !ed.debug {
                                ed.paused = false;
                            }
                        }
                        if let Some(play) = ed.play.as_ref().filter(|p| p.total > 0) {
                            ui.colored_label(
                                WHITE,
                                format!("{} / {}  sparks", play.score, play.total),
                            );
                        }
                    } else {
                        let saved = ed
                            .saved_at
                            .map(|at| ed.elapsed - at)
                            .filter(|age| (0.0..1.6).contains(age) && !ed.dirty());
                        let save = ui
                            .add_sized(
                                [save_width, 32.],
                                Button::new(if saved.is_some() { "Saved" } else { "Save" })
                                    .corner_radius(11),
                            )
                            .on_hover_text("Save level   Ctrl+S");
                        tour.save = save.rect;
                        if let Some(age) = saved {
                            cute::sparkle(ui.ctx(), save.rect, age);
                        }
                        if save.clicked() {
                            ed.action(Action::Save(false));
                        }
                        let tour_button = if tour_named {
                            icon_button(ui, "Quick tour", COMPASS)
                                .on_hover_text("Learn the basics with the Traveler")
                                .clicked()
                        } else {
                            header_button(ui, "Quick tour", COMPASS, false, true)
                        };
                        if tour_button {
                            tour.start(ed);
                        }
                        if named_button(
                            ui,
                            "Script",
                            CODE,
                            ed.scripting,
                            tools_named,
                            "Add behavior with Lua scripts",
                        ) {
                            ed.scripting = !ed.scripting || ed.object_script;
                            ed.object_script = false;
                        }
                        if named_button(
                            ui,
                            "Sound",
                            SPEAKER,
                            ed.audio_open,
                            tools_named,
                            "Choose music and sound for your level",
                        ) {
                            ed.audio_open = !ed.audio_open;
                            if !ed.audio_open {
                                ed.preview.push(crate::sound::Request::Reset);
                            }
                        }
                        if named_button(
                            ui,
                            "Level UI",
                            LEVEL_UI,
                            ed.designer.open,
                            tools_named,
                            "Design the start, play and end screens",
                        ) {
                            ed.designer.open = !ed.designer.open;
                            if ed.designer.open {
                                ed.scripting = false;
                            }
                        }
                    }
                });
            });
        });
}

/// The status bar. `details` adds the frame rate and the scene's size in pixels.
fn status(ctx: &Context, ed: &Editor, details: bool) {
    TopBottomPanel::bottom("status")
        .exact_height(29.)
        .frame(bar(BAR, 14, 0))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let size = TextStyle::Body.resolve(ui.style()).size - 2.;
                let text = if ed.play.is_some() {
                    "WASD   Move     E   Use     F6   Save     R   Retry     Esc   Stop"
                } else if ed.designer.open {
                    "Drag a layer to move it    ·    Esc to return"
                } else if ed.brush.is_some() {
                    "Drag to paint    ·    Esc to select objects"
                } else if let (Some(grip), Some(i)) = (ed.gizmo_hover, ed.selected.only()) {
                    let obj = &ed.level.objects[i];
                    match grip {
                        Grip::Yaw => &format!(
                            "Rotation  {:.0}°    ·    Drag around the gold ring",
                            obj.yaw
                        ),
                        Grip::Height => &format!(
                            "Height  {:.2}×    ·    Drag up or down",
                            obj.settings.height
                        ),
                        Grip::ScaleLeft | Grip::ScaleRight => &format!(
                            "Scale  {:.2}×    ·    Drag toward or away from the center",
                            obj.scale
                        ),
                    }
                } else {
                    &ed.status
                };
                let color = if text.starts_with("Error") {
                    Color32::LIGHT_RED
                } else {
                    WHITE
                };
                let (r, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width() * 0.41, 20.), Sense::hover());
                ui.painter()
                    .circle_filled(r.left_center() + vec2(4., 0.), 3., color);
                ui.painter().with_clip_rect(r).text(
                    r.left_center() + vec2(16., 0.),
                    Align2::LEFT_CENTER,
                    text,
                    FontId::proportional(size),
                    color,
                );
                resp.on_hover_text(text);
                right(ui, |ui| {
                    if details {
                        ui.label(
                            RichText::new(format!("{:.0} FPS", ed.fps))
                                .monospace()
                                .size(size)
                                .color(WHITE),
                        );
                        ui.add_space(4.);
                        let res = ed.resolution();
                        ui.label(
                            RichText::new(format!("{} × {} px", res.x, res.y))
                                .color(MUTED)
                                .size(size),
                        );
                        ui.add_space(4.);
                    }
                    if ed.play.is_some() || ed.designer.open || ui.available_width() < 215. {
                        return;
                    }
                    let hint = if ed.brush.is_some() || ui.available_width() < 400. {
                        "Right-drag to pan    ·    Scroll to zoom"
                    } else {
                        "Right-click for options    ·    Right-drag to pan    ·    Scroll to zoom"
                    };
                    ui.label(RichText::new(hint).size(size).color(MUTED));
                });
            });
        });
}

/// Height of a tile on the Add objects shelf.
const TILE: f32 = 128.;

fn shelf(ctx: &Context, ed: &mut Editor, panels: &mut Panels) {
    if !panels.library {
        return;
    }
    TopBottomPanel::bottom("assets")
        .exact_height(TILE + 63.)
        .frame(bar(PANEL, 16, 9))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                title(ui, "Add objects");
                ui.add_space(4.);
                for (shelf, label) in [
                    (Shelf::BuiltIn, "Built-in"),
                    (Shelf::Trees, "Trees"),
                    (Shelf::Plants, "Plants"),
                    (Shelf::Rocks, "Rocks"),
                    (Shelf::Build, "Build"),
                    (Shelf::Village, "Village"),
                    (Shelf::Landmarks, "Landmarks"),
                    (Shelf::Waterside, "Waterside"),
                    (
                        Shelf::Imported,
                        &format!("Imported  {}", ed.level.assets.len()),
                    ),
                ] {
                    if tab(ui, label, ed.shelf == shelf) {
                        ed.shelf = shelf;
                    }
                }
                if !panels.pinned {
                    right(ui, |ui| {
                        panels.library = close_button(ui, "Add objects", "Ctrl+2");
                    });
                }
            });
            let width = ((ui.available_width() - 10. * 8.) / 11.).clamp(cute::ART_SIZE.x, 150.);
            ScrollArea::horizontal()
                .id_salt(("shelf", ed.shelf))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let shelf = ed.shelf;
                        let builtins = PALETTE.into_iter().filter(|kind| match shelf {
                            Shelf::BuiltIn => true,
                            Shelf::Trees => kind.is_tree(),
                            Shelf::Plants => kind.is_plant(),
                            Shelf::Rocks => kind.is_rock(),
                            Shelf::Build => kind.is_camp(),
                            Shelf::Village => kind.is_village(),
                            Shelf::Landmarks => kind.is_landmark(),
                            Shelf::Waterside => kind.is_waterside(),
                            Shelf::Imported => false,
                        });
                        let imports = (0..if shelf == Shelf::Imported {
                            ed.level.assets.len()
                        } else {
                            0
                        })
                            .map(Kind::Imported);
                        let label =
                            FontId::proportional(TextStyle::Body.resolve(ui.style()).size - 1.);
                        for kind in builtins.chain(imports) {
                            let name = if let Kind::Imported(i) = kind {
                                &ed.level.assets[i].name
                            } else {
                                kind.label()
                            };
                            let (r, response) =
                                ui.allocate_exact_size(vec2(width, TILE), Sense::click());
                            let hover = response.hovered();
                            let lift = cute::bounce(ui.ctx(), response.id, hover);
                            let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                            p.rect_filled(r, 14, if hover { HOVER } else { BAR });
                            // A soft spot of ground for the object to stand on.
                            let floor = r.center_top() + vec2(0., 8. + cute::ART_SIZE.y * 0.86);
                            p.add(Shape::ellipse_filled(
                                floor,
                                vec2(width * 0.3 - lift * 3., 5.),
                                if hover { CONTROL } else { PANEL },
                            ));
                            cute::object_art(
                                &p,
                                r.center_top()
                                    + vec2(0., 8. + cute::ART_SIZE.y * 0.5 - (lift * 6.).round()),
                                kind,
                                3.,
                            );
                            p.text(
                                r.center_bottom() - vec2(0., 15.),
                                Align2::CENTER_CENTER,
                                name.chars().take((width / 8.) as usize).collect::<String>(),
                                label.clone(),
                                WHITE,
                            );
                            if response
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(format!("Add {name}"))
                                .clicked()
                            {
                                ed.add(kind);
                            }
                        }
                        if shelf != Shelf::BuiltIn && shelf != Shelf::Imported {
                            return;
                        }
                        let (r, resp) = ui.allocate_exact_size(vec2(width, TILE), Sense::click());
                        let lift = (cute::bounce(ui.ctx(), resp.id, resp.hovered()) * 6.).round();
                        let p = ui.painter();
                        p.rect_filled(r, 14, if resp.hovered() { HOVER } else { CONTROL });
                        lucide(p, r.center() - vec2(0., 14. + lift), PLUS, 30., WHITE);
                        p.text(
                            r.center_bottom() - vec2(0., 15.),
                            Align2::CENTER_CENTER,
                            "Import",
                            label,
                            WHITE,
                        );
                        if resp.on_hover_text("Add your own OBJ, GLB or PNG").clicked() {
                            ed.action(Action::Import(None));
                        }
                        if shelf == Shelf::Imported && ed.level.assets.is_empty() {
                            ui.add_space(10.);
                            ui.vertical(|ui| {
                                ui.set_width(330.);
                                ui.add_space(14.);
                                cute::mascot_says(
                                    ui,
                                    "Nothing imported yet.",
                                    "Drop an OBJ, GLB or PNG file on the window, or click Import.",
                                    false,
                                );
                            });
                        }
                    });
                });
        });
}

/// Height of a row in the Objects list.
const ROW: f32 = 36.;
/// Narrowest the Objects list can be dragged, so names stay readable beside ⋯ and the eye.
const OBJECTS_MIN: f32 = 224.;

/// Grows a panel width designed for 14 pt text to fit a larger editor font.
fn roomy(ctx: &Context, width: f32) -> f32 {
    let body = ctx.style().text_styles[&TextStyle::Body].size;
    (width * body / 14.).max(width).round()
}

fn outliner(ctx: &Context, ed: &mut Editor, panels: &mut Panels) {
    if !panels.objects {
        return;
    }
    SidePanel::left("scene")
        .resizable(true)
        .default_width(roomy(ctx, OBJECTS_MIN))
        .width_range(roomy(ctx, OBJECTS_MIN)..=380.)
        .frame(bar(PANEL, 12, 12))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                title(ui, "Objects");
                right(ui, |ui| {
                    if !panels.pinned {
                        panels.objects = close_button(ui, "Objects", "Ctrl+1");
                    }
                    ui.colored_label(MUTED, ed.level.objects.len().to_string());
                });
            });
            search_box(ui, &mut ed.search, "Search objects…");
            let search = ed.search.to_lowercase();
            ui.add_space(2.);
            if ed.level.objects.is_empty() {
                ui.add_space(6.);
                cute::mascot_says(
                    ui,
                    "Nothing here yet. Plant something!",
                    "Pick anything from Add objects below.",
                    true,
                );
            }
            ui.spacing_mut().item_spacing.y = 2.;
            let filtered = (!search.is_empty()).then(|| {
                ed.level
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(i, o)| o.name.to_lowercase().contains(&search).then_some(i))
                    .collect::<Vec<_>>()
            });
            let count = filtered.as_ref().map_or(ed.level.objects.len(), Vec::len);
            if count == 0 && !ed.level.objects.is_empty() {
                ui.add_space(6.);
                cute::mascot_says(ui, "No matching objects", "Try another name.", true);
            }
            ScrollArea::vertical()
                .id_salt("outliner")
                .auto_shrink([false, false])
                .show_rows(ui, ROW, count, |ui, range| {
                    let mut rows = Vec::new();
                    for row in range {
                        let i = filtered.as_ref().map_or(row, |hits| hits[row]);
                        let (r, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                        let eye = Rect::from_center_size(
                            r.right_center() - vec2(14., 0.),
                            Vec2::splat(25.),
                        );
                        let dots = eye.translate(vec2(-27., 0.));
                        let hit = ui.interact(
                            Rect::from_min_max(r.min, pos2(dots.left(), r.bottom())),
                            ui.id().with(("select", i)),
                            Sense::click(),
                        );
                        if hit.clicked() {
                            let mods = ui.input(|i| i.modifiers);
                            ed.selected
                                .click(i, mods.command, mods.shift, filtered.as_deref());
                            ed.brush = None;
                        }
                        let toggle = ui
                            .interact(eye, ui.id().with(("eye", i)), Sense::click())
                            .on_hover_text("Toggle visibility");
                        let more = ui
                            .interact(dots, ui.id().with(("more", i)), Sense::click())
                            .on_hover_text("More options");
                        let name = &ed.level.objects[i].name;
                        more.widget_info(|| {
                            WidgetInfo::labeled(
                                WidgetType::Button,
                                true,
                                format!("More options for {name}"),
                            )
                        });
                        if hit.secondary_clicked()
                            || toggle.secondary_clicked()
                            || more.secondary_clicked()
                            || more.clicked()
                        {
                            context::target(ed, Some(i));
                        }
                        let obj = &mut ed.level.objects[i];
                        if hit.double_clicked() {
                            ed.focus = obj.pos();
                        }
                        if toggle.clicked() {
                            obj.visible = !obj.visible;
                        }
                        let p = ui.painter();
                        let selected = ed.selected.ids.contains(&i);
                        if selected || hit.hovered() {
                            p.rect_filled(r, 10, if selected { SELECTED } else { HOVER });
                        }
                        icon(p, r.left_center() + vec2(22., 0.), obj.kind, 2.);
                        let detail = MUTED;
                        let color = if obj.visible { WHITE } else { detail };
                        let clip = Rect::from_min_max(r.min, pos2(dots.left(), r.bottom()))
                            .intersect(ui.clip_rect());
                        p.with_clip_rect(clip).text(
                            r.left_center() + vec2(44., 0.),
                            Align2::LEFT_CENTER,
                            &obj.name,
                            TextStyle::Body.resolve(ui.style()),
                            color,
                        );
                        let c = eye.center();
                        p.add(Shape::ellipse_stroke(
                            c,
                            vec2(7., 4.5),
                            Stroke::new(1.2, detail),
                        ));
                        if obj.visible {
                            p.circle_filled(c, 2., detail);
                        } else {
                            p.line_segment(
                                [c - vec2(6., 6.), c + vec2(6., 6.)],
                                Stroke::new(1.4, detail),
                            );
                        }
                        // Three dots say the row has a menu, the same one as right-click.
                        let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&more));
                        if more.hovered() || open {
                            p.rect_filled(
                                dots.shrink(1.),
                                7,
                                if selected {
                                    Color32::from_gray(222)
                                } else {
                                    ACTIVE
                                },
                            );
                        }
                        let ink = if more.hovered() || open {
                            WHITE
                        } else {
                            detail
                        };
                        for x in [-4.5, 0., 4.5] {
                            p.circle_filled(dots.center() + vec2(x, 0.), 1.6, ink);
                        }
                        rows.push((hit.union(toggle).union(more.clone()), more));
                    }
                    // The menu can remove objects, so wait until every row is drawn.
                    for (row, more) in rows {
                        row.context_menu(|ui| context::menu(ui, ed));
                        Popup::menu(&more)
                            .align(RectAlign::BOTTOM_END)
                            .show(|ui| context::menu(ui, ed));
                    }
                });
        });
}

fn shortcuts(ctx: &Context, ed: &mut Editor, settings: &mut Settings) {
    if ed.confirm.is_some() || ed.problem.is_some() || ed.busy || ed.session.confirm_reset {
        return;
    }
    if ed.play.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Comma)) {
        settings.open = true;
        return;
    }
    let typing = ctx.wants_keyboard_input();
    ctx.input(|i| {
        if i.key_pressed(Key::F5) || (ed.play.is_some() && i.key_pressed(Key::Escape)) {
            ed.toggle_play();
            return;
        }
        if ed.play.is_some() {
            return;
        }
        if typing {
            if i.modifiers.command && i.key_pressed(Key::S) {
                ed.action(Action::Save(i.modifiers.shift));
            }
            return;
        }
        if ed.designer.open {
            if i.key_pressed(Key::Escape) {
                ed.designer.open = false;
            }
            if i.modifiers.command {
                if i.key_pressed(Key::Z) {
                    ed.history(i.modifiers.shift);
                }
                if i.key_pressed(Key::Y) {
                    ed.history(true);
                }
                if i.key_pressed(Key::S) {
                    ed.action(Action::Save(i.modifiers.shift));
                }
            }
            return;
        }
        if i.modifiers.command {
            if !settings.pinned {
                let panels = &mut settings.current.panels;
                for (key, open) in [
                    (Key::Num1, &mut panels.objects),
                    (Key::Num2, &mut panels.library),
                    (Key::Num3, &mut panels.properties),
                    (Key::Num4, &mut panels.toolbar),
                ] {
                    *open ^= i.key_pressed(key);
                }
                if i.key_pressed(Key::H) {
                    panels.toggle_all(&mut settings.hidden);
                }
            }
            if i.key_pressed(Key::A) {
                ed.select_all();
            }
            if i.key_pressed(Key::Z) {
                ed.history(i.modifiers.shift);
            }
            if i.key_pressed(Key::Y) {
                ed.history(true);
            }
            if i.key_pressed(Key::D) {
                ed.duplicate();
            }
            if i.key_pressed(Key::S) {
                ed.action(Action::Save(i.modifiers.shift));
            }
            if i.key_pressed(Key::O) {
                ed.action(Action::Open(None));
            }
            if i.key_pressed(Key::N) {
                settings.start_screen = true;
            }
            if i.key_pressed(Key::I) {
                ed.action(Action::Import(None));
            }
        } else {
            if i.key_pressed(Key::Delete) {
                ed.delete();
            }
            if i.key_pressed(Key::Escape) {
                ed.selected.set(None);
                ed.brush = None;
            }
            if i.key_pressed(Key::F) {
                ed.focus_selection();
            }
            if i.key_pressed(Key::F2) {
                ed.rename = ed.selected.only().is_some();
            }
            if i.key_pressed(Key::G) {
                ed.grid = !ed.grid;
            }
            if !ed.selected.ids.is_empty() {
                let key = |key| f32::from(i.key_pressed(key));
                let step = if ed.snap || i.modifiers.shift {
                    0.5
                } else {
                    0.1
                };
                let delta = bevy::math::vec2(
                    key(Key::ArrowRight) - key(Key::ArrowLeft),
                    key(Key::ArrowDown) - key(Key::ArrowUp),
                ) * step;
                if delta != bevy::math::Vec2::ZERO {
                    ed.move_selection(delta);
                }
            }
        }
    });
}

fn section_tab(ui: &mut Ui, label: &str, icon: char, active: bool) -> Response {
    let id = Id::new(label);
    let color = WHITE;
    let text = RichText::new(label)
        .size(TextStyle::Body.resolve(ui.style()).size + 2.)
        .strong()
        .color(color);
    let button = Button::new((Atom::custom(id, Vec2::splat(24.)), text))
        .selected(active)
        .fill(if active { SELECTED } else { CONTROL })
        .atom_ui(ui);
    if let Some(rect) = button.rect(id) {
        lucide(ui.painter(), rect.center(), icon, 18., color);
    }
    button.response
}

fn tool_option(ui: &mut Ui, label: &str, icon: char, enabled: &mut bool) -> Response {
    let glyph = Id::new(label);
    let switch = glyph.with("switch");
    let mut button = Button::new((
        Atom::custom(glyph, Vec2::splat(18.)),
        RichText::new(label).color(if *enabled { WHITE } else { MUTED }),
        Atom::custom(switch, vec2(24., 14.)),
    ))
    .atom_ui(ui);
    if button.response.clicked() {
        *enabled = !*enabled;
        button.response.mark_changed();
    }
    if let Some(rect) = button.rect(glyph) {
        let color = if *enabled { WHITE } else { MUTED };
        lucide(ui.painter(), rect.center(), icon, 16., color);
    }
    if let Some(rect) = button.rect(switch) {
        // The button lights up under the pointer, so the switch keeps its own colors.
        paint_switch(ui, rect, *enabled, button.response.id, false);
    }
    button.response
}

fn toolbar(ctx: &Context, ed: &mut Editor, tour: &mut Tour) {
    let width = ctx.available_rect().width() - 20.;
    let stacked = width < 680.;
    let narrow = width < 450.;
    TopBottomPanel::top("tools")
        .exact_height(if narrow {
            120.
        } else if stacked {
            84.
        } else {
            48.
        })
        .frame(bar(PANEL, 10, 4))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(6., 0.);
            ui.spacing_mut().button_padding = vec2(7., 5.);
            let options = |ui: &mut Ui, ed: &mut Editor| {
                tool_option(ui, "Grid", GRID, &mut ed.grid)
                    .on_hover_text("Show the ground grid (G)");
                tool_option(ui, "Snap", MAGNET, &mut ed.snap)
                    .on_hover_text("Move in half-unit steps and rotate in 15° steps in the scene");
            };
            ui.allocate_ui_with_layout(
                vec2(width, 40.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    if section_tab(ui, "Select", CURSOR, ed.brush.is_none())
                        .on_hover_text("Drag objects to move, the gold ring to rotate or the cubes to resize (Esc to leave Terrain)")
                        .clicked()
                    {
                        ed.brush = None;
                    }
                    let terrain = section_tab(ui, "Terrain", MOUNTAIN, ed.brush.is_some())
                        .on_hover_text("Paint or sculpt the current terrain");
                    tour.terrain = terrain.rect;
                    if terrain.clicked() && ed.brush.is_none() {
                        ed.selected.set(None);
                        ed.brush = Some(Brush::Paint(Surface::Grass));
                    }
                    if !narrow {
                        ui.add(Separator::default().vertical().spacing(18.));
                        options(ui, ed);
                    }
                    if !stacked {
                        camera_controls(ui, ed);
                    }
                },
            );
            if narrow {
                ui.horizontal(|ui| {
                    options(ui, ed);
                });
            }
            if stacked {
                ui.horizontal(|ui| camera_controls(ui, ed));
            }
        });
}

fn camera_controls(ui: &mut Ui, ed: &mut Editor) {
    right(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.;
        let label = if ui.available_width() < 240. {
            "Home"
        } else {
            "Reset view"
        };
        if quiet_button(ui, LOCATE, label)
            .on_hover_text("Reset camera position and zoom")
            .clicked()
        {
            ed.reset_view();
        }
        ui.add_space(4.);
        if icon_action(ui, ZOOM_IN, "Zoom in").clicked() {
            ed.zoom = (ed.zoom * 1.1).min(4.);
        }
        ui.label(RichText::new(format!("{:.0}%", ed.zoom * 100.)).color(MUTED));
        if icon_action(ui, ZOOM_OUT, "Zoom out").clicked() {
            ed.zoom = (ed.zoom / 1.1).max(ed.fit_zoom().min(0.55));
        }
    });
}

fn scene_panels(ctx: &Context, ed: &mut Editor, tour: &mut Tour, settings: &mut Settings) {
    let mut panels = settings.panels();
    // Renaming happens in Properties, so it brings the panel back.
    panels.properties |= ed.rename;
    shelf(ctx, ed, &mut panels);
    outliner(ctx, ed, &mut panels);
    tour.properties = properties::inspector(ctx, ed, &mut panels);
    if panels.toolbar {
        let painting = ed.brush.is_some();
        toolbar(ctx, ed, tour);
        // The brushes live in Properties, so entering Terrain brings it back.
        panels.properties |= !painting && ed.brush.is_some();
    }
    if !panels.pinned {
        settings.current.panels = panels;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut contexts: EguiContexts,
    mut tour: bevy::prelude::Local<Tour>,
    mut settings: bevy::prelude::Local<Settings>,
    mut welcome: bevy::prelude::Local<Welcome>,
    canvas: Res<Canvas>,
    mut thumbnails: ResMut<crate::render::Thumbnails>,
    mut editor: ResMut<Editor>,
    mut recovery: ResMut<crate::recovery::Recovery>,
    mut exit: bevy::prelude::MessageWriter<bevy::prelude::AppExit>,
) -> Result {
    let Some(texture) = contexts.image_id(&canvas.output) else {
        return Ok(());
    };
    let art = contexts.image_id(&thumbnails.output);
    let ctx = contexts.ctx_mut()?;
    let ed = &mut *editor;
    if !settings.initialized {
        settings.initialized = true;
        style(ctx);
        if !ed.standalone {
            settings.load(ctx);
        }
        // Egui binds new fonts on the next pass, and using the icon font before then panics.
        return Ok(());
    }
    if ed.standalone {
        if !ed.session.confirm_reset
            && ed.problem.is_none()
            && ctx.input(|i| i.key_pressed(Key::Escape))
        {
            exit.write(bevy::prelude::AppExit::Success);
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            viewport::draw(ui, ed, texture);
            game_ui(ui, ed);
            if let Some(play) = &ed.play
                && play.phase == crate::screens::Phase::Hud
                && !ed.level.screens.0[play.phase as usize].enabled
                && play.total > 0
            {
                let origin = ui.max_rect().left_top() + vec2(22., 22.);
                ui.painter().rect_filled(
                    Rect::from_min_size(origin, vec2(106., 40.)),
                    8,
                    Color32::from_black_alpha(155),
                );
                icon(ui.painter(), origin + vec2(20., 20.), Kind::Spark, 2.);
                ui.painter().text(
                    origin + vec2(68., 20.),
                    Align2::CENTER_CENTER,
                    format!("{} / {}", play.score, play.total),
                    FontId::proportional(19.),
                    WHITE,
                );
            }
        });
        debug::show(ctx, ed);
        return Ok(());
    }
    // Motion and sound preferences reach the scene, the shelf pictures and the mixer from here.
    let prefs = settings.current;
    if cute::calm(ctx) != prefs.reduce_motion {
        prefs.apply(ctx);
    }
    ed.calm = prefs.reduce_motion;
    ed.sound_effects = prefs.sound_effects;
    thumbnails.still = prefs.reduce_motion;
    cute::set_art(ctx, art);
    if std::mem::take(&mut settings.start_screen) && ed.play.is_none() {
        welcome.reopen();
    }
    welcome.watch(ed);
    let welcoming = welcome.open && ed.play.is_none();
    // The shelf, the Traveler guide and the problem cards all use these pictures.
    thumbnails.wanted = ed.play.is_none();
    let ask = tour.normal_launch
        && !tour.active()
        && settings.needs_consent()
        && ed.play.is_none()
        && !welcoming;
    let before = tour.watch(ed);
    settings.pinned = tour.active();
    settings.support.tick(ed.elapsed, ctx.input(|i| i.focused));
    if welcoming {
        welcome.show(ctx, ed);
    } else {
        if !recovery.prompting && !settings.open && !ask && !settings.support.open {
            shortcuts(ctx, ed, &mut settings);
        }
        header(ctx, ed, &mut tour, &mut settings);
        if settings.current.status_bar {
            status(ctx, ed, settings.current.details);
        }
        let designing = ed.play.is_none() && ed.designer.open;
        if designing {
            studio::panels(ctx, ed);
        } else if ed.play.is_none() {
            scene_panels(ctx, ed, &mut tour, &mut settings);
        }
        settings.keep_layout();
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            viewport::draw(ui, ed, texture);
            if designing {
                studio::overlay(ui, ed);
            } else if ed.play.is_some() {
                game_ui(ui, ed);
            } else if !ed.can_play() {
                no_player_hint(ui);
            }
        });
        if ed.play.is_none() && ed.audio_open {
            audio::sound(ctx, ed);
        }
        if ed.play.is_none() && ed.scripting {
            scripts::script_window(ctx, ed, settings.current.script_size as f32);
        }
    }
    debug::show(ctx, ed);
    if !ed.busy && ed.confirm.is_none() && ed.problem.is_none() {
        if recovery.prompting && ed.play.is_none() {
            draft_prompt(ctx, ed, &mut recovery);
            if matches!(ed.request, Some(Action::Recover(_))) {
                welcome.open = false;
            }
        } else if welcoming {
        } else if settings.open && ed.play.is_none() {
            settings.show(ctx);
        } else if tour.active() {
            tour.show(ctx, ed, before);
        } else if ask {
            settings.ask_consent(ctx);
        } else if ed.play.is_none() && ed.request.is_none() {
            settings.support.show(ctx);
        }
    }
    if tour.normal_launch {
        settings.track(ed.play.is_some());
    }
    if ed.busy {
        Modal::new(Id::new("pending")).show(ctx, |ui| {
            ui.label("Working…");
        });
    }
    if ed.confirm.is_some() {
        let response = Modal::new(Id::new("unsaved")).show(ctx, |ui| {
            ui.set_width(320.);
            ui.heading("Discard unsaved changes?");
            ui.label("Your current level has edits that haven't been saved.");
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    ed.confirm = None;
                }
                if ui
                    .button(RichText::new("Discard").color(Color32::LIGHT_RED))
                    .clicked()
                {
                    ed.request = ed.confirm.take();
                }
            });
        });
        if response.should_close() {
            ed.confirm = None;
        }
    }
    if ed.play.is_none() && !ctx.input(|i| i.pointer.any_down()) && !ctx.wants_keyboard_input() {
        ed.record();
    }
    pointing_cursor(ctx);
    Ok(())
}

pub(crate) fn draft_prompt(
    ctx: &Context,
    ed: &mut Editor,
    recovery: &mut crate::recovery::Recovery,
) {
    let Some(path) = recovery.offered().map(std::path::Path::to_owned) else {
        return;
    };
    let response = Modal::new(Id::new("recover_draft")).show(ctx, |ui| {
        ui.set_width(365.);
        ui.heading("Recover unsaved work?");
        ui.label("The latest recovery draft opens as an unsaved copy. Choose Later to keep it under File → Recover draft.");
        if let Ok(modified) = path.metadata().and_then(|m| m.modified())
            && let Ok(age) = modified.elapsed()
        {
            let minutes = age.as_secs() / 60;
            ui.colored_label(MUTED, if minutes == 0 { "Saved less than a minute ago".into() }
                else { format!("Saved {minutes} min ago") });
        }
        ui.horizontal(|ui| {
            // The same height as the main action.
            ui.spacing_mut().interact_size.y = BOX;
            if primary_button(ui, "Recover draft").clicked() {
                recovery.prompting = false;
                ed.action(Action::Recover(path));
            }
            if ui.button("Later").clicked() {
                recovery.prompting = false;
            }
            if ui.button(RichText::new("Discard draft").color(Color32::LIGHT_RED)).clicked()
                && let Err(e) = recovery.discard_offer()
            {
                ed.problem = Some(format!("Could not discard draft\n{e}"));
            }
        });
    });
    if response.should_close() {
        recovery.prompting = false;
    }
}

fn game_ui(ui: &mut Ui, ed: &mut Editor) {
    let Some(game) = &ed.play else {
        return;
    };
    if ed.level.screens.0[game.phase as usize].enabled {
        studio::overlay(ui, ed);
        return;
    }
    let msg = game.hud_message(&ed.level).to_owned();
    if msg.is_empty() {
        return;
    }
    let color = WHITE;
    let p = ui.painter();
    let text = p.layout(
        msg,
        FontId::proportional(17.),
        color,
        ui.max_rect().width() * 0.76,
    );
    let at = ui.max_rect().center_bottom() - vec2(text.size().x / 2., text.size().y + 28.);
    p.rect_filled(
        Rect::from_min_size(at, text.size()).expand2(vec2(16., 9.)),
        7,
        Color32::from_black_alpha(195),
    );
    p.galley(at, text, color);
}

#[test]
fn header_icons_control_history_and_panels() {
    let ctx = Context::default();
    style(&ctx);
    let mut ed = Editor::default();
    let mut tour = Tour::default();
    let mut settings = Settings::default();
    let mut frame = |ed: &mut Editor, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 660.))),
                events,
                ..Default::default()
            },
            |ctx| header(ctx, ed, &mut tour, &mut settings),
        )
    };
    frame(&mut ed, vec![]);
    let output = frame(&mut ed, vec![]);
    let mut icons = Vec::new();
    let mut names = Vec::new();
    let play = Rect::from_center_size(pos2(500., 28.), vec2(98., 32.));
    for shape in output.shapes {
        if let Shape::Text(t) = shape.shape {
            let rect = Rect::from_min_size(t.pos, t.galley.size());
            if [UNDO, REDO, LEVEL_UI, SPEAKER, CODE]
                .iter()
                .any(|icon| t.galley.text() == icon.to_string())
            {
                icons.push(rect.center());
            } else {
                // Undo and Redo stay icons. The tools are named even at the smallest window.
                assert!(!matches!(t.galley.text(), "Undo" | "Redo"));
                if matches!(t.galley.text(), "Level UI" | "Sound" | "Script") {
                    assert!(rect.left() > play.right() && rect.right() < 1000.);
                    names.push(t.galley.text().to_owned());
                }
            }
        }
    }
    assert_eq!(names.len(), 3, "{names:?}");
    icons.sort_by(|a, b| a.x.total_cmp(&b.x));
    let [undo, redo, designer, sound, script] = <[Pos2; 5]>::try_from(icons).unwrap();
    let mut click = |ed: &mut Editor, pos| {
        // Egui hit-tests against the preceding frame's enabled controls.
        frame(ed, vec![]);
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
    ed.level.name = "Edited".into();
    ed.record();
    click(&mut ed, undo);
    assert_eq!(ed.level.name, "Willow Creek");
    click(&mut ed, redo);
    assert_eq!(ed.level.name, "Edited");
    click(&mut ed, script);
    assert!(ed.scripting);
    click(&mut ed, sound);
    assert!(ed.audio_open);
    click(&mut ed, sound);
    assert!(!ed.audio_open);
    click(&mut ed, designer);
    assert!(ed.designer.open && !ed.scripting);

    // Without a visible player, Play is grayed out and clicks do nothing.
    ed.designer.open = false;
    let level = ed.level.clone();
    ed.level.objects.retain(|o| o.role != Role::Player);
    click(&mut ed, play.center());
    assert!(ed.play.is_none() && ed.problem.is_none());
    assert_ne!(ed.status, crate::editor::NO_PLAYER);
    ed.level = level;
    click(&mut ed, play.center());
    assert!(ed.play.is_some());
}

#[test]
fn toolbar_keeps_options_independent_of_sections() {
    for (width, terrain) in [
        (285., Terrain::Flat),
        (470., Terrain::Meadow),
        (700., Terrain::Studio),
        (940., Terrain::Creek),
    ] {
        let ctx = Context::default();
        style(&ctx);
        let mut ed = Editor::new(
            Level {
                terrain,
                ..Level::demo()
            },
            None,
        );
        let frame = |ed: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 400.))),
                    events,
                    ..Default::default()
                },
                |ctx| toolbar(ctx, ed, &mut Tour::default()),
            )
        };
        frame(&mut ed, vec![]);
        let click = |ed: &mut Editor, label: &str| {
            let output = frame(ed, vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        let rect = Rect::from_min_size(t.pos, t.galley.size());
                        assert!(
                            rect.right() <= width && s.clip_rect.contains_rect(rect),
                            "{label} at {width}: {rect:?}"
                        );
                        Some(rect.center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label} at {width}"));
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
        click(&mut ed, "Terrain");
        assert!(ed.brush.is_some());
        assert_eq!(ed.level.terrain, terrain);
        assert!(!ed.dirty());
        ed.brush = Some(Brush::Raise);
        click(&mut ed, "Terrain");
        click(&mut ed, "Grid");
        assert!(ed.grid && !ed.snap);
        click(&mut ed, "Snap");
        assert_eq!(ed.brush, Some(Brush::Raise));
        click(&mut ed, "Select");
        assert!(ed.brush.is_none() && ed.grid && ed.snap);
        click(&mut ed, &ZOOM_IN.to_string());
        assert!(ed.zoom > 1.);
    }
}
