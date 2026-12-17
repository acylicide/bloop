use super::*;
use bevy_egui::egui::containers::menu::{MenuButton, MenuConfig};
use serde::{Deserialize, Serialize};

/// Which scene editing panels are on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Panels {
    pub objects: bool,
    pub library: bool,
    pub properties: bool,
    pub toolbar: bool,
    /// The quick tour points at every panel, so they can't be hidden during it.
    #[serde(skip)]
    pub pinned: bool,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            objects: true,
            library: true,
            properties: true,
            toolbar: true,
            pinned: false,
        }
    }
}

impl Panels {
    const NONE: Self = Self {
        objects: false,
        library: false,
        properties: false,
        toolbar: false,
        pinned: false,
    };

    /// Hides every panel, or brings back the layout from before they were hidden.
    pub(super) fn toggle_all(&mut self, hidden: &mut Option<Self>) {
        *self = if *self == Self::NONE {
            hidden.take().unwrap_or_default()
        } else {
            *hidden = Some(*self);
            Self::NONE
        };
    }
}

/// Draws a close button and returns whether the panel should stay open.
pub(super) fn close_button(ui: &mut Ui, label: &str, shortcut: &str) -> bool {
    let (r, response) = ui.allocate_exact_size(Vec2::splat(22.), Sense::click());
    let label = format!("Hide {label}");
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), &label));
    let hot = response.hovered() || response.has_focus();
    if hot {
        ui.painter().rect_filled(r, 7, HOVER);
    }
    let stroke = Stroke::new(1.5, if hot { WHITE } else { MUTED });
    for x in [-4., 4.] {
        let arm = vec2(x, 4.);
        ui.painter()
            .line_segment([r.center() - arm, r.center() + arm], stroke);
    }
    !response
        .on_hover_text(format!("{label}   {shortcut}\nShow it again from View"))
        .clicked()
}

pub(super) fn menu(ui: &mut Ui, settings: &mut Settings, enabled: bool) {
    ui.add_enabled_ui(enabled, |ui| {
        let (response, _) = MenuButton::new("View")
            .config(MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside))
            .ui(ui, |ui| {
                // A fixed width keeps the right-aligned shortcuts from stretching the menu.
                ui.set_width(MENU_WIDTH);
                let prefs = &mut settings.current;
                let panels = &mut prefs.panels;
                for (open, label, shortcut) in [
                    (&mut panels.objects, "Objects", "Ctrl+1"),
                    (&mut panels.library, "Add objects", "Ctrl+2"),
                    (&mut panels.properties, "Properties", "Ctrl+3"),
                    (&mut panels.toolbar, "Toolbar", "Ctrl+4"),
                    (&mut prefs.status_bar, "Status bar", ""),
                ] {
                    ui.horizontal(|ui| {
                        ui.checkbox(open, label);
                        right(ui, |ui| {
                            ui.colored_label(MUTED, shortcut);
                        });
                    });
                }
                ui.add_enabled(
                    prefs.status_bar,
                    Checkbox::new(&mut prefs.details, "Frame rate and pixel size"),
                );
                ui.separator();
                ui.checkbox(&mut prefs.sound_effects, "Sound effects");
                ui.checkbox(&mut prefs.reduce_motion, "Reduce motion");
                ui.separator();
                let label = if *panels == Panels::NONE {
                    "Show panels"
                } else {
                    "Hide all panels"
                };
                if menu_item(ui, label, "Ctrl+H") {
                    panels.toggle_all(&mut settings.hidden);
                }
            });
        response.on_disabled_hover_text("Available when editing the scene, after the quick tour");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = vec2(1000., 660.);

    /// Runs one editor frame and returns the output with the space left for the scene.
    fn frame(
        ctx: &Context,
        ed: &mut Editor,
        settings: &mut Settings,
        mut events: Vec<Event>,
        modifiers: Modifiers,
    ) -> (FullOutput, Rect) {
        for event in &mut events {
            if let Event::Key { modifiers: m, .. } = event {
                *m = modifiers;
            }
        }
        let mut scene = Rect::NOTHING;
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| {
                let mut tour = Tour::default();
                shortcuts(ctx, ed, settings);
                header(ctx, ed, &mut tour, settings);
                scene_panels(ctx, ed, &mut tour, settings);
                scene = ctx.available_rect();
            },
        );
        (output, scene)
    }

    fn press(ctx: &Context, ed: &mut Editor, settings: &mut Settings, key: Key) -> Rect {
        let event = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(ctx, ed, settings, vec![event], Modifiers::COMMAND);
        frame(ctx, ed, settings, vec![], Modifiers::NONE).1
    }

    fn click(ctx: &Context, ed: &mut Editor, settings: &mut Settings, pos: Pos2) {
        for pressed in [true, false] {
            let events = vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ];
            frame(ctx, ed, settings, events, Modifiers::NONE);
        }
    }

    fn find(output: &FullOutput, label: &str) -> Option<Rect> {
        output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == label => {
                Some(Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
    }

    fn setup() -> (Context, Editor, Settings) {
        let ctx = Context::default();
        style(&ctx);
        let (mut ed, mut settings) = (Editor::default(), Settings::default());
        for _ in 0..2 {
            frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE);
        }
        (ctx, ed, settings)
    }

    #[test]
    fn shortcuts_hide_panels_and_give_the_space_to_the_scene() {
        let (ctx, mut ed, mut settings) = setup();
        let full = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).1;
        let edges = |r: Rect| [r.left(), -r.bottom(), -r.right(), r.top()];
        for (i, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4]
            .into_iter()
            .enumerate()
        {
            let hidden = press(&ctx, &mut ed, &mut settings, key);
            assert!(edges(hidden)[i] < edges(full)[i], "{key:?}");
            assert_eq!(press(&ctx, &mut ed, &mut settings, key), full, "{key:?}");
        }

        // Hiding everything remembers a custom layout.
        press(&ctx, &mut ed, &mut settings, Key::Num1);
        let custom = settings.current.panels;
        let empty = press(&ctx, &mut ed, &mut settings, Key::H);
        assert_eq!(settings.current.panels, Panels::NONE);
        assert_eq!(empty, Rect::from_min_max(pos2(0., 56.), SCREEN.to_pos2()));
        press(&ctx, &mut ed, &mut settings, Key::H);
        assert_eq!(settings.current.panels, custom);
        assert!(!custom.objects && custom.library);
    }

    #[test]
    fn close_buttons_and_view_menu_toggle_panels() {
        let (ctx, mut ed, mut settings) = setup();
        let scene = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).1;
        let output = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).0;
        let y = |label| find(&output, label).unwrap().center().y;
        let (objects, library, properties) = (y("Objects"), y("Add objects"), y("Properties"));
        click(
            &ctx,
            &mut ed,
            &mut settings,
            pos2(scene.left() - 23., objects),
        );
        assert!(!settings.current.panels.objects);
        click(&ctx, &mut ed, &mut settings, pos2(SCREEN.x - 27., library));
        assert!(!settings.current.panels.library);
        click(
            &ctx,
            &mut ed,
            &mut settings,
            pos2(SCREEN.x - 27., properties),
        );
        assert!(!settings.current.panels.properties);

        let output = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).0;
        let play = find(&output, "Play").unwrap();
        let view = find(&output, "View").unwrap();
        assert!(view.right() < play.left());
        click(&ctx, &mut ed, &mut settings, view.center());
        frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE);
        // Shortcuts line up at the menu's edge without stretching it.
        let output = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).0;
        let (hide, key) = (
            find(&output, "Hide all panels").unwrap(),
            find(&output, "Ctrl+H").unwrap(),
        );
        assert!(key.right() - hide.left() <= MENU_WIDTH, "{hide:?} {key:?}");
        // The menu stays open so several panels can be toggled in a row.
        for label in ["Objects", "Add objects", "Properties", "Status bar"] {
            let output = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).0;
            // Menus draw above the panels, so the last match is the menu entry.
            let pos = output
                .shapes
                .iter()
                .rev()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"));
            click(&ctx, &mut ed, &mut settings, pos);
        }
        assert_eq!(settings.current.panels, Panels::default());
        assert!(!settings.current.status_bar);
    }

    #[test]
    fn tour_pins_panels_and_terrain_reveals_its_brushes() {
        let (ctx, mut ed, mut settings) = setup();
        let full = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).1;
        settings.current.panels = Panels::NONE;
        settings.pinned = true;
        assert_eq!(press(&ctx, &mut ed, &mut settings, Key::Num1), full);
        assert_eq!(settings.current.panels, Panels::NONE);

        settings.pinned = false;
        settings.current.panels.toolbar = true;
        for _ in 0..2 {
            frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE);
        }
        let output = frame(&ctx, &mut ed, &mut settings, vec![], Modifiers::NONE).0;
        let terrain = find(&output, "Terrain").unwrap().center();
        click(&ctx, &mut ed, &mut settings, terrain);
        assert!(ed.brush.is_some() && settings.current.panels.properties);
        // It can still be hidden while painting.
        press(&ctx, &mut ed, &mut settings, Key::Num3);
        assert!(ed.brush.is_some() && !settings.current.panels.properties);
    }
}
