pub(crate) mod context;
mod cute;
mod debug;
mod panels;
mod settings;
mod studio;
mod support;
mod telemetry;
mod tour;
mod welcome;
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

const PANEL: Color32 = Color32::from_rgb(20, 20, 22);
const BAR: Color32 = Color32::from_rgb(14, 14, 16);
const FIELD: Color32 = Color32::from_rgb(9, 9, 11);
const CONTROL: Color32 = Color32::from_rgb(47, 47, 51);
const HOVER: Color32 = Color32::from_rgb(60, 60, 65);
const ACTIVE: Color32 = Color32::from_rgb(76, 76, 82);
pub const WHITE: Color32 = Color32::from_rgb(249, 249, 250);
const MUTED: Color32 = Color32::from_rgb(193, 193, 199);
const GRAY: Color32 = Color32::from_rgb(150, 150, 157);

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
        v.window_stroke = Stroke::new(1., CONTROL);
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
            widget.bg_stroke = Stroke::NONE;
            widget.fg_stroke.color = WHITE;
        }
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
    });
}
fn title(ui: &mut Ui, label: &str) {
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
fn bar(color: Color32, x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(color)
        .inner_margin(Margin::symmetric(x, y))
}
fn right(ui: &mut Ui, draw: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), draw);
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
fn tab(ui: &mut Ui, text: &str, on: bool) -> bool {
    let button = if on {
        Button::new(RichText::new(text).color(FIELD)).fill(WHITE)
    } else {
        Button::new(text)
    };
    ui.add(button).clicked()
}

/// Like `tab`, with an icon before the name.
fn icon_tab(ui: &mut Ui, text: &str, glyph: char, on: bool) -> bool {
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
/// Narrowest Properties can be dragged, so every choice keeps its icon and name.
const PROPERTIES_MIN: f32 = 280.;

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
            ui.add(
                TextEdit::singleline(&mut ed.search)
                    .hint_text("Search objects…")
                    .margin(Margin::symmetric(10, 7))
                    .desired_width(f32::INFINITY),
            );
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
                            p.rect_filled(r, 10, if selected { WHITE } else { HOVER });
                        }
                        icon(p, r.left_center() + vec2(22., 0.), obj.kind, 2.);
                        let detail = if selected { HOVER } else { MUTED };
                        let color = if !obj.visible {
                            detail
                        } else if selected {
                            FIELD
                        } else {
                            WHITE
                        };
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
                            if selected { FIELD } else { WHITE }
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
fn number(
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

fn object_choice<T: Copy + PartialEq + std::fmt::Debug>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    choices: &[T],
) {
    ui.horizontal(|ui| {
        ui.colored_label(MUTED, label);
        right(ui, |ui| {
            ComboBox::from_id_salt(label)
                .width(98.)
                .selected_text(format!("{value:?}"))
                .show_ui(ui, |ui| {
                    for &choice in choices {
                        ui.selectable_value(value, choice, format!("{choice:?}"));
                    }
                });
        });
    });
}

fn construction(ui: &mut Ui, obj: &mut Object) {
    use crate::camp::{Fence, Roof};
    if obj.kind.building() {
        number(ui, "Bay width", &mut obj.build.width, 1.5..=4., 0.05)
            .on_hover_text("Distance between posts. Snap joins nearby ends when dragging.");
        ui.horizontal(|ui| {
            ui.label(format!("Span {:.2}", 2. * obj.half_span() * obj.scale));
            right(ui, |ui| {
                if ui.button("Turn 90\u{b0}").clicked() {
                    obj.yaw = (obj.yaw + 90.).rem_euclid(360.);
                }
            });
        });
    }
    let b = &mut obj.build;
    match obj.kind {
        Kind::Wall | Kind::WindowWall | Kind::Door => {
            if obj.extensions == 0 {
                let mut door = obj.kind == Kind::Door;
                if ui.checkbox(&mut door, "Doorway").changed() {
                    let next = if door { Kind::Door } else { Kind::Wall };
                    if obj.name == obj.kind.label() {
                        obj.name = next.label().into();
                    }
                    obj.kind = next;
                }
            }
            if obj.kind == Kind::Door {
                ui.checkbox(&mut b.open, "Start open")
                    .on_hover_text("In Play, E opens and closes it from nearby.");
                return;
            }
            let mut windows = obj.kind == Kind::WindowWall;
            if ui.checkbox(&mut windows, "Windows").changed() {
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
            object_choice(
                ui,
                "Roof style",
                &mut b.roof,
                &[Roof::Gable, Roof::Shed, Roof::Flat],
            );
            number(ui, "Depth", &mut b.depth, 1.0..=12., 0.05);
            number(ui, "Overhang", &mut b.overhang, 0.0..=0.6, 0.01);
            ui.horizontal(|ui| {
                ui.checkbox(&mut b.left, "Left end");
                ui.checkbox(&mut b.right, "Right end");
            })
            .response
            .on_hover_text("Turn off the ends that touch another roof.");
            if b.roof != Roof::Flat {
                number(ui, "Rise", &mut b.rise, 0.25..=4., 0.05);
                ui.checkbox(&mut b.ends, "Fill roof ends");
            }
        }
        Kind::Fence => object_choice(
            ui,
            "Fence style",
            &mut b.fence,
            &[Fence::Rails, Fence::Cross, Fence::Picket],
        ),
        Kind::Campfire => {
            ui.checkbox(&mut b.lit, "Lit")
                .on_hover_text("Campfires go out in water.");
        }
        Kind::StoneWall | Kind::BrickWall => {
            ui.checkbox(&mut b.low, "Garden wall")
                .on_hover_text("A low wall with coping and capped piers.");
            if !b.low {
                ui.checkbox(&mut b.windows, "Windows").on_hover_text(
                    "A shuttered window in every bay. Add a window box under each sill.",
                );
            }
        }
        Kind::Stairs => {
            ui.horizontal(|ui| {
                ui.checkbox(&mut b.left, "Left wall");
                ui.checkbox(&mut b.right, "Right wall");
            })
            .response
            .on_hover_text("Turn off the side walls where stairs meet a wall or another flight.");
        }
        Kind::Bench => {
            ui.horizontal(|ui| {
                ui.checkbox(&mut b.left, "Left arm");
                ui.checkbox(&mut b.right, "Right arm");
            });
        }
        Kind::Table => {
            ui.checkbox(&mut b.dressed, "Table setting");
            if b.dressed {
                ui.checkbox(&mut b.lit, "Candles lit");
            }
        }
        Kind::MarketStall => {
            ui.checkbox(&mut b.dressed, "Produce");
        }
        Kind::Cart => {
            ui.checkbox(&mut b.dressed, "Cargo");
        }
        Kind::Crops => {
            object_choice(
                ui,
                "Crop",
                &mut b.crop,
                &[
                    crate::camp::Crop::Wheat,
                    crate::camp::Crop::Cabbage,
                    crate::camp::Crop::Carrot,
                ],
            );
            number(ui, "Depth", &mut b.depth, 1.0..=12., 0.05);
            if b.crop != crate::camp::Crop::Wheat {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut b.left, "Left edge");
                    ui.checkbox(&mut b.right, "Right edge");
                });
            }
        }
        kind if kind.lights() => {
            ui.checkbox(&mut b.lit, "Lit")
                .on_hover_text("Lit lamps glow and warm nearby surfaces.");
        }
        _ => (),
    }
}

fn appearance(ui: &mut Ui, obj: &mut Object) {
    let settings = &mut obj.settings;
    ui.add_space(5.);
    ui.horizontal(|ui| {
        title(ui, "Appearance");
        right(ui, |ui| {
            if ui.button("Reset").clicked() {
                let defaults = ObjectSettings::default();
                settings.tint = defaults.tint;
                settings.cast_shadow = defaults.cast_shadow;
                settings.particle_speed = defaults.particle_speed;
                obj.effect = Effect::default();
            }
        });
    });
    ui.horizontal(|ui| {
        ui.colored_label(MUTED, "Tint");
        right(ui, |ui| {
            ui.spacing_mut().interact_size.x = 98.;
            ui.color_edit_button_srgb(&mut settings.tint)
                .on_hover_text("Click to tint the original colors. White keeps them unchanged.");
        });
    });
    if let Kind::Tree(species) | Kind::DeadTree(species) = obj.kind {
        let mut dead = matches!(obj.kind, Kind::DeadTree(_));
        if ui
            .checkbox(&mut dead, "Dead tree")
            .on_hover_text("Keep the branches and remove all foliage.")
            .changed()
        {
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
        object_choice(
            ui,
            "Effect",
            &mut obj.effect,
            &[Effect::Fireflies, Effect::Petals, Effect::Rain],
        );
        ui.horizontal(|ui| {
            ui.colored_label(MUTED, "Effect speed");
            right(ui, |ui| {
                ui.add_sized(
                    [98., 26.],
                    DragValue::new(&mut settings.particle_speed)
                        .range(0..=200)
                        .suffix("%"),
                )
                .on_hover_text("0% pauses the effect. 200% doubles its speed.");
            });
        });
    } else {
        ui.checkbox(&mut settings.cast_shadow, "Cast shadow");
    }
}

fn gameplay(ui: &mut Ui, obj: &mut Object) {
    ui.add_space(5.);
    ui.horizontal(|ui| {
        title(ui, "Gameplay");
        right(ui, |ui| {
            if ui
                .button("Reset")
                .on_hover_text("Restore defaults for this role.")
                .clicked()
            {
                let defaults = Object::new(obj.kind, obj.pos());
                let settings = &mut obj.settings;
                match obj.role {
                    Role::Player => {
                        settings.walk_speed = defaults.settings.walk_speed;
                        settings.sprint_speed = defaults.settings.sprint_speed;
                        settings.face_movement = defaults.settings.face_movement;
                        settings.bloom_on_completion = defaults.settings.bloom_on_completion;
                    }
                    Role::Scenery => {
                        obj.radius = defaults.radius;
                        settings.message_radius = defaults.settings.message_radius;
                        settings.interaction = Interaction::None;
                        settings.destination.clear();
                        settings.message.clear();
                    }
                    Role::Pickup => {
                        settings.pickup_radius = defaults.settings.pickup_radius;
                        settings.bob_height = defaults.settings.bob_height;
                        settings.message.clear();
                    }
                }
            }
        });
    });
    object_choice(
        ui,
        "Game role",
        &mut obj.role,
        &[Role::Scenery, Role::Player, Role::Pickup],
    );
    let settings = &mut obj.settings;
    match obj.role {
        Role::Player => {
            number(ui, "Walk speed", &mut settings.walk_speed, 0.1..=20., 0.05)
                .on_hover_text("Distance traveled each second using WASD or the arrow keys.");
            number(
                ui,
                "Sprint speed",
                &mut settings.sprint_speed,
                0.1..=20.,
                0.05,
            )
            .on_hover_text("Distance traveled each second while holding Shift.");
            ui.checkbox(&mut settings.face_movement, "Face movement direction")
                .on_hover_text("Turn this off to keep the rotation you set. Useful for sprites.");
            if obj.kind == Kind::Traveler {
                ui.checkbox(&mut settings.bloom_on_completion, "Bloom after all pickups")
                    .on_hover_text("Grow a flower when the Traveler collects every pickup.");
            }
            return;
        }
        Role::Scenery => {
            match obj.kind {
                Kind::Waterfall => ui.colored_label(
                    MUTED,
                    "Rotate to aim the pool. Moving the falls restores the original terrain.",
                ),
                Kind::Cave | Kind::Overhang => ui.colored_label(
                    MUTED,
                    "The walls block movement. Leave enough headroom to walk through.",
                ),
                _ => number(ui, "Hit radius", &mut obj.radius, 0.0..=10., 0.02).on_hover_text(
                    "The orange outline includes room for the player. Set to zero to walk through.",
                ),
            };
            object_choice(
                ui,
                "On E",
                &mut settings.interaction,
                &[
                    Interaction::None,
                    Interaction::Checkpoint,
                    Interaction::Exit,
                ],
            );
            if settings.interaction == Interaction::Exit {
                ui.colored_label(MUTED, "Destination in this folder");
                ui.add(
                    TextEdit::singleline(&mut settings.destination)
                        .char_limit(255)
                        .desired_width(f32::INFINITY)
                        .hint_text("cave.mini.json"),
                );
                if !crate::progress::valid_name(&settings.destination) {
                    ui.colored_label(
                        Color32::LIGHT_YELLOW,
                        "Use a .mini.json filename without folders.",
                    );
                }
            }
            ui.colored_label(MUTED, "Message when nearby");
        }
        Role::Pickup => {
            number(
                ui,
                "Pickup radius",
                &mut settings.pickup_radius,
                0.1..=10.,
                0.02,
            )
            .on_hover_text(
                "Walk inside the gold outline to collect. Scale also changes this radius.",
            );
            number(ui, "Bob height", &mut settings.bob_height, 0.0..=2., 0.01).on_hover_text(
                "How far the pickup floats up and down. Set to zero to hold it still.",
            );
            ui.colored_label(MUTED, "Message on pickup");
        }
    }
    ui.add(
        TextEdit::singleline(&mut settings.message)
            .desired_width(f32::INFINITY)
            .char_limit(160)
            .hint_text(if obj.role == Role::Pickup {
                "Try “Found a key!”"
            } else {
                "Try “Follow the river”"
            }),
    )
    .on_hover_text("Optional. Leave blank for the default prompt on checkpoints and exits. Script messages take priority.");
    if obj.role == Role::Scenery
        && (!settings.message.trim().is_empty() || settings.interaction != Interaction::None)
    {
        number(
            ui,
            "Hint radius",
            &mut settings.message_radius,
            0.1..=10.,
            0.05,
        )
        .on_hover_text("Players see this message inside the blue outline.");
        if obj.hint_range() <= obj.blocking_range() {
            ui.colored_label(
                Color32::LIGHT_YELLOW,
                "Increase the hint radius so players can reach the blue outline.",
            );
        }
    }
}

fn object_actions(ui: &mut Ui, ed: &mut Editor) {
    ui.horizontal(|ui| {
        if ui.button("Duplicate").on_hover_text("Ctrl+D").clicked() {
            ed.duplicate();
        }
        if ui
            .button(RichText::new("Delete").color(Color32::LIGHT_RED))
            .clicked()
        {
            ed.delete();
        }
    });
}

fn inspector(ctx: &Context, ed: &mut Editor, panels: &mut Panels) -> Rect {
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
                    if !panels.pinned {
                        panels.properties = close_button(ui, "Properties", "Ctrl+3");
                    }
                    if (ed.brush.is_some() || !ed.selected.ids.is_empty())
                        && ui.button("Level")
                            .on_hover_text("Show level settings")
                            .clicked()
                    {
                        ed.selected.set(None);
                        ed.brush = None;
                    }
                });
            });
            // Split the panel into pages, so each shows only a few controls.
            let main = if ed.brush.is_some() {
                "Brushes"
            } else if ed.selected.ids.len() > 1 {
                "Selection"
            } else if ed.selected.only().is_some() {
                "Object"
            } else {
                "Level"
            };
            let page = pages(
                ui,
                main,
                (ed.brush.is_some(), ed.selected.only(), ed.selected.ids.len()),
            );
            ui.add_space(6.);
            ScrollArea::vertical()
                .id_salt(("props", ed.selected.only(), page))
                .auto_shrink([false, false])
                .show(ui, |ui| match page {
                Page::Land => {
                    terrain_choice(ui, &mut ed.level.terrain);
                    ui.add_space(8.);
                    terrain_size(ui, ed);
                }
                Page::Weather => weather(ui, ed),
                Page::Main => {
                    if ed.brush.is_some() {
                        highlight = brush_panel(ui, ed);
                    } else if ed.selected.ids.len() > 1 {
                        ui.heading(format!("{} objects", ed.selected.ids.len()));
                        ui.colored_label(MUTED, "Drag or use arrow keys to move.");
                        ui.horizontal(|ui| {
                            for (label, visible) in [("Show all", true), ("Hide all", false)] {
                                if ui.button(label).clicked() {
                                    for &i in &ed.selected.ids {
                                        ed.level.objects[i].visible = visible;
                                    }
                                }
                            }
                        });
                        object_actions(ui, ed);
                    } else if let Some(i) = ed.selected.only() {
                        let limit = ed.level.field.limit();
                        let obj = &mut ed.level.objects[i];
                        let was_player = obj.role == Role::Player;
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(35.), Sense::hover());
                            ui.painter().rect_filled(r, 10, BAR);
                            icon(ui.painter(), r.center(), obj.kind, 2.);
                            let mut name = TextEdit::singleline(&mut obj.name)
                                .char_limit(110)
                                .font(FontId::proportional(
                                    TextStyle::Body.resolve(ui.style()).size + 1.,
                                ))
                                .margin(Margin::symmetric(10, 8))
                                .desired_width(f32::INFINITY)
                                .show(ui);
                            if std::mem::take(&mut ed.rename) {
                                name.response.request_focus();
                                name.response.scroll_to_me(None);
                                let all = text::CCursorRange::select_all(&name.galley);
                                name.state.cursor.set_char_range(Some(all));
                                name.state.store(ui.ctx(), name.response.id);
                            }
                        });
                        ui.add_space(3.);
                        ui.add_space(4.);
                        ui.horizontal(|ui| {
                            title(ui, "Transform");
                            right(ui, |ui| {
                                if ui.button("Reset").clicked() {
                                    obj.position = Object::new(obj.kind,bevy::math::Vec2::ZERO).position;
                                    if obj.kind.grounded() { obj.build=Default::default(); obj.extensions=0; }
                                    obj.yaw = 0.;
                                    obj.scale = 1.;
                                    obj.settings.height = 1.;
                                }
                            });
                        });
                        ui.label(RichText::new("Position").color(MUTED));
                        let width = (ui.available_width() - 16.) / 3.;
                        ui.horizontal(|ui| {
                            for (axis, value) in ["X", "Y", "Z"].into_iter().zip(&mut obj.position)
                            {
                                value_box(
                                    ui,
                                    vec2(width, BOX),
                                    DragValue::new(value)
                                        .speed(0.05)
                                        .range(-1000.0..=1000.)
                                        .prefix(format!("{axis}  "))
                                        .fixed_decimals(2),
                                );
                            }
                        });
                        let rotation = number(ui, "Rotation °", &mut obj.yaw, -360.0..=360., 1.)
                            .on_hover_text("Drag the gold ring in the scene or type an angle in degrees.");
                        let scale = number(ui, "Scale", &mut obj.scale, 0.05..=10., 0.02)
                            .on_hover_text("Drag the red or blue cube to resize uniformly, or type a size multiplier.");
                        let height = number(ui, "Height ×", &mut obj.settings.height, 0.1..=5., 0.02)
                            .on_hover_text(
                                "Drag the green cube to stretch vertically without changing width or hit radius.",
                            );
                        highlight = rotation.rect.union(scale.rect).union(height.rect).expand(4.).intersect(ui.clip_rect());
                        if obj.kind.modular() || obj.kind.is_rock() || matches!(obj.kind, Kind::Bridge | Kind::Cube) {
                            ui.horizontal(|ui| {
                                ui.label("Extra sections");
                                ui.add(DragValue::new(&mut obj.extensions).range(0..=12));
                            });
                        }
                        let split = obj.role == Role::Scenery && obj.kind.modular() && obj.extensions>0
                            && ui.button("Split bays").on_hover_text("Make each bay editable. The first keeps the original script.").clicked();
                        construction(ui, obj);
                        appearance(ui, obj);
                        gameplay(ui, obj);
                        ui.add_space(5.);
                        let script = ui
                            .button(if obj.script.is_empty() {
                                "Add object script"
                            } else {
                                "Edit object script"
                            })
                            .clicked();
                        obj.position[0] =
                            obj.position[0].clamp(-limit.x, limit.x);
                        obj.position[2] =
                            obj.position[2].clamp(-limit.y, limit.y);
                        if split { ed.split_bays(i); }
                        else if !was_player && obj.role == Role::Player {
                            ed.make_player(i);
                        }
                        if script { ed.edit_object_script(); }
                        object_actions(ui, ed);
                    } else {
                        ui.colored_label(MUTED, "Level name");
                        ui.add(
                            TextEdit::singleline(&mut ed.level.name)
                                .char_limit(110)
                                .font(FontId::proportional(
                                    TextStyle::Body.resolve(ui.style()).size + 1.,
                                ))
                                .margin(Margin::symmetric(10, 8))
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(8.);
                        ui.horizontal(|ui| {
                            ui.colored_label(MUTED, "Pixel size");
                            right(ui, |ui| {
                                ComboBox::from_id_salt("pixel")
                                    .width(110.)
                                    .selected_text(format!("{}×", ed.pixel_size))
                                    .show_ui(ui, |ui| {
                                        for size in 1..=5 {
                                            ui.selectable_value(
                                                &mut ed.pixel_size,
                                                size,
                                                format!("{size}×"),
                                            );
                                        }
                                    });
                            });
                        });
                        ui.add_space(8.);
                        ui.colored_label(
                            MUTED,
                            "Land has the ground type and size. Weather has the sky, rain and fireflies.",
                        );
                    }
                }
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

/// Draws the page tabs. A new selection or tool goes back to the first page.
fn pages(ui: &mut Ui, main: &str, context: impl std::hash::Hash) -> Page {
    let id = Id::new("properties_page");
    let key = Id::new(context);
    let mut page = ui
        .data(|d| d.get_temp::<(Page, Id)>(id))
        .filter(|&(_, seen)| seen == key)
        .map_or(Page::Main, |(page, _)| page);
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::hover());
    ui.painter().rect_filled(track, 13, FIELD);
    let inner = track.shrink(3.);
    let gap = 3.;
    let width = (inner.width() - gap * 2.) / 3.;
    let font = FontId::proportional(TextStyle::Body.resolve(ui.style()).size + 1.);
    for (i, (label, choice)) in [
        (main, Page::Main),
        ("Land", Page::Land),
        ("Weather", Page::Weather),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            inner.min + vec2(i as f32 * (width + gap), 0.),
            vec2(width, inner.height()),
        );
        let response = ui.interact(r, id.with(i), Sense::click());
        let on = page == choice;
        let p = ui.painter();
        if on {
            p.rect_filled(r, 10, WHITE);
        } else if response.hovered() {
            p.rect_filled(r, 10, CONTROL);
        }
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            font.clone(),
            if on {
                FIELD
            } else if response.hovered() {
                WHITE
            } else {
                MUTED
            },
        );
        response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, on, label));
        if response.clicked() {
            page = choice;
        }
    }
    ui.data_mut(|d| d.insert_temp(id, (page, key)));
    page
}

/// A row of equal choices filling the width, each with an icon before its name.
/// Returns the choice clicked this frame.
fn segments(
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

/// Light, weather and fireflies.
fn weather(ui: &mut Ui, ed: &mut Editor) {
    ui.colored_label(MUTED, "Time of day");
    let lights = [Light::Day, Light::Sunset, Light::Night];
    if let Some(i) = segments(
        ui,
        "light",
        &[("Day", SUN), ("Sunset", SUNSET), ("Night", MOON)],
        lights.iter().position(|&l| ed.level.light == l),
    ) {
        ed.level.light = lights[i];
    }
    ui.add_space(8.);
    for (name, value, tip) in [
        ("Sun rays", &mut ed.level.beams, ""),
        ("Wind", &mut ed.level.wind, ""),
        ("Rain", &mut ed.level.rain, ""),
        ("Snowfall", &mut ed.level.snowfall, ""),
        (
            "Storm",
            &mut ed.level.storm,
            "Adds storm clouds, gusts and heavier rain.",
        ),
        (
            "Lightning",
            &mut ed.level.lightning,
            "Flash strength during storms. Set to zero to disable flashes.",
        ),
        ("Fog", &mut ed.level.fog, ""),
        ("Haze", &mut ed.level.haze, ""),
    ] {
        // Keep loaded precision until the user actually edits a value.
        let row = slider_row(ui, name, value, 0.0..=2., 0.01, 1, "");
        if !tip.is_empty() {
            row.on_hover_text(tip);
        }
    }
    ui.add_space(8.);
    ui.checkbox(&mut ed.level.fireflies, "Fireflies");
    ui.add_enabled_ui(ed.level.fireflies, |ui| {
        slider_row(
            ui,
            "Amount",
            &mut ed.level.firefly_amount,
            0..=200,
            1.,
            0,
            "%",
        );
    });
}

/// A labelled slider with a roomy number box beside it.
fn slider_row<N: emath::Numeric>(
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
const BOX: f32 = 32.;

/// A number or text box at the given size, with slightly larger text.
fn value_box(ui: &mut Ui, size: Vec2, widget: impl Widget) -> Response {
    ui.scope(|ui| {
        let body = TextStyle::Body.resolve(ui.style()).size;
        ui.style_mut().override_font_id = Some(FontId::proportional(body + 1.));
        ui.add_sized(size, widget)
    })
    .inner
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
    let color = if active { FIELD } else { WHITE };
    let text = RichText::new(label)
        .size(TextStyle::Body.resolve(ui.style()).size + 2.)
        .strong()
        .color(color);
    let button = Button::new((Atom::custom(id, Vec2::splat(24.)), text))
        .selected(active)
        .fill(if active { WHITE } else { CONTROL })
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
        let p = ui.painter();
        p.rect_filled(rect, 7., if *enabled { WHITE } else { ACTIVE });
        let knob = rect.center() + vec2(if *enabled { 5. } else { -5. }, 0.);
        p.circle_filled(knob, 5., if *enabled { FIELD } else { MUTED });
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
        if ui
            .button(if ui.available_width() < 220. {
                "Home"
            } else {
                "Reset view"
            })
            .on_hover_text("Reset camera position and zoom")
            .clicked()
        {
            ed.reset_view();
        }
        if ui.button("+").clicked() {
            ed.zoom = (ed.zoom * 1.1).min(4.);
        }
        ui.label(RichText::new(format!("{:.0}%", ed.zoom * 100.)).color(MUTED));
        if ui.button("−").clicked() {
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
    tour.properties = inspector(ctx, ed, &mut panels);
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
            studio::sound(ctx, ed);
        }
        if ed.play.is_none() && ed.scripting {
            script_window(ctx, ed, settings.current.script_size as f32);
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
            if ui.button("Recover draft").clicked() {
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

/// Plain words and a picture for each terrain.
fn terrain_info(terrain: Terrain) -> (&'static str, &'static [u8]) {
    match terrain {
        Terrain::Flat => (
            "Open, even grass. Paint and sculpt it any way you like.",
            include_bytes!("../assets/pictures/flat.png"),
        ),
        Terrain::Creek => (
            "A stream with sandy paths. Add a bridge to cross it.",
            include_bytes!("../assets/pictures/creek.png"),
        ),
        Terrain::Meadow => (
            "Wildflowers and tall grass, with woods all around.",
            include_bytes!("../assets/pictures/meadow.png"),
        ),
        Terrain::Studio => (
            "A plain grid floor, handy for building and testing.",
            include_bytes!("../assets/pictures/studio.png"),
        ),
    }
}

/// Terrain as four picture tiles instead of a list of names.
fn terrain_choice(ui: &mut Ui, terrain: &mut Terrain) {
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
    ui.add(Label::new(RichText::new(terrain_info(*terrain).0).color(MUTED)).wrap());
}

fn terrain_size(ui: &mut Ui, ed: &mut Editor) {
    let current = ed.level.field.size();
    ui.horizontal(|ui| {
        ui.colored_label(MUTED, "Terrain size");
        right(ui, |ui| {
            if ui
                .button("Fit")
                .on_hover_text("Center and fit the terrain in the viewport")
                .clicked()
            {
                ed.focus = bevy::math::Vec2::ZERO;
                ed.zoom = ed.fit_zoom();
            }
            ui.label(format!("{} × {}", current[0], current[1]));
        });
    });
    ui.add_space(2.);
    ui.horizontal(|ui| {
        let gap = 10.;
        ui.spacing_mut().item_spacing.x = gap;
        let w = ((ui.available_width() - gap) * 0.5).floor();
        for (i, label) in ["Width", "Depth"].into_iter().enumerate() {
            ui.allocate_ui_with_layout(vec2(w, BOX + 24.), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing = vec2(4., 4.);
                ui.colored_label(MUTED, label);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    let value = &mut ed.terrain_size[i];
                    let (min, max) = (MIN_SIZE[i], MAX_SIZE[i]);
                    if step_button(
                        ui,
                        &format!("Smaller {}", label.to_lowercase()),
                        false,
                        *value > min,
                    ) {
                        *value -= 1;
                    }
                    // Styled like a text box, so it reads as something to type into.
                    ui.scope(|ui| {
                        let widgets = &mut ui.visuals_mut().widgets;
                        for (state, edge) in [
                            (&mut widgets.inactive, CONTROL),
                            (&mut widgets.hovered, MUTED),
                            (&mut widgets.active, WHITE),
                        ] {
                            state.weak_bg_fill = FIELD;
                            state.bg_fill = FIELD;
                            state.bg_stroke = Stroke::new(1_f32, edge);
                            state.expansion = 0.;
                        }
                        value_box(
                            ui,
                            vec2((w - 2. * (STEP + 4.)).max(30.), BOX),
                            DragValue::new(value).range(min..=max).speed(0.25),
                        )
                    })
                    .inner
                    .on_hover_text(format!(
                        "Click to type a {} from {min} to {max}, or drag sideways",
                        label.to_lowercase()
                    ));
                    if step_button(
                        ui,
                        &format!("Larger {}", label.to_lowercase()),
                        true,
                        *value < max,
                    ) {
                        *value += 1;
                    }
                });
            });
        }
    });
    if current != ed.terrain_size {
        if (0..2).any(|i| ed.terrain_size[i] < current[i]) {
            ui.colored_label(
                Color32::LIGHT_YELLOW,
                "Shrinking crops terrain outside the new edges.",
            );
        }
        ui.horizontal(|ui| {
            if ui
                .add(Button::new(RichText::new("Resize terrain").color(FIELD).strong()).fill(WHITE))
                .clicked()
            {
                ed.resize_terrain();
            }
            if ui.button("Cancel").clicked() {
                ed.terrain_size = current;
            }
        });
    } else {
        ui.colored_label(MUTED, "Click a number to type a new size, or use − and +.");
    }
}

/// Width of the − and + buttons beside a number.
const STEP: f32 = 30.;

/// A − or + button drawn with lines, so it looks the same in every font.
fn step_button(ui: &mut Ui, label: &str, plus: bool, enabled: bool) -> bool {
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

fn brush_panel(ui: &mut Ui, ed: &mut Editor) -> Rect {
    title(ui, "Sculpt");
    let sculpt = [Brush::Raise, Brush::Lower, Brush::Flatten];
    if let Some(i) = segments(
        ui,
        "sculpt",
        &[("Raise", RAISE), ("Lower", LOWER), ("Flatten", FLATTEN)],
        sculpt.iter().position(|&b| ed.brush == Some(b)),
    ) {
        ed.brush = Some(sculpt[i]);
    }
    let top = ui.next_widget_position();
    title(ui, "Paint");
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
                ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
            let p = ui.painter();
            p.rect_filled(
                r,
                10,
                if selected {
                    WHITE
                } else if response.hovered() {
                    HOVER
                } else {
                    FIELD
                },
            );
            p.rect_filled(
                Rect::from_center_size(r.left_center() + vec2(16., 0.), Vec2::splat(13.)),
                3,
                Color32::from_rgb((color >> 16) as u8, (color >> 8) as u8, color as u8),
            );
            p.text(
                r.left_center() + vec2(30., 0.),
                Align2::LEFT_CENTER,
                format!("{surface:?}"),
                TextStyle::Body.resolve(ui.style()),
                if selected { FIELD } else { WHITE },
            );
            if response.clicked() {
                ed.brush = Some(Brush::Paint(surface));
            }
        }
    });
    let palette = Rect::from_min_max(top, ui.min_rect().right_bottom());
    ui.add_space(3.);
    number(ui, "Brush radius", &mut ed.radius, 0.2..=4., 0.025);
    if matches!(ed.brush, Some(Brush::Raise | Brush::Lower)) {
        number(ui, "Height per stroke", &mut ed.strength, 0.05..=1., 0.01);
    }
    ui.colored_label(
        MUTED,
        match ed.brush {
            Some(Brush::Paint(Surface::Water)) => {
                "Water levels the ground and blocks movement. Place a bridge to cross."
            }
            Some(Brush::Flatten) => "Return the land to its starting height.",
            Some(Brush::Paint(Surface::Snow)) => {
                "Lay raised snow. Walk across it in Play to leave footprints."
            }
            Some(Brush::Paint(Surface::Dirt)) => "Paint a brown dirt path that follows the slopes.",
            Some(Brush::Paint(Surface::Ice)) => {
                "Paint solid ice over water to make a walkable crossing."
            }
            Some(Brush::Paint(Surface::Ground)) => "Erase surface paint and restore bare ground.",
            _ => "Drag in the scene to brush. Ctrl+Z undoes a stroke.",
        },
    );
    palette.expand(4.).intersect(ui.clip_rect())
}

fn script_window(ctx: &Context, ed: &mut Editor, font_size: f32) {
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

#[cfg(test)]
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
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 1200.))),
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
        assert!(has("Tint") && has("Height ×"));
        assert_eq!(has("Cast shadow"), kind != Kind::Particles);
        assert_eq!(has("Effect speed"), kind == Kind::Particles);
        assert_eq!(has("Walk speed"), role == Role::Player);
        assert_eq!(has("Hit radius"), role == Role::Scenery);
        assert_eq!(has("On E"), role == Role::Scenery);
        assert_eq!(has("Hint radius"), role == Role::Scenery);
        assert_eq!(has("Pickup radius"), role == Role::Pickup);
    }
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
        click(&mut ed, "+");
        assert!(ed.zoom > 1.);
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
    click(&mut ed, "Fit");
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
}
