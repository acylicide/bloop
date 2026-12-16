//! The right-click menu shared by the Objects list and the scene.
use super::*;
use std::collections::BTreeSet;

fn item(ui: &mut Ui, icon: char, label: &str, shortcut: &str, color: Color32) -> bool {
    let id = Id::new(label);
    let button = Button::new((
        Atom::custom(id, Vec2::splat(18.)),
        RichText::new(label).color(color),
    ))
    .right_text(RichText::new(shortcut).color(MUTED))
    .atom_ui(ui);
    if let Some(rect) = button.rect(id) {
        lucide(ui.painter(), rect.center(), icon, 16., color);
    }
    let clicked = button.response.clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Right-clicking inside the selection acts on all of it. Anywhere else selects that object first.
pub(crate) fn target(ed: &mut Editor, hit: Option<usize>) {
    if hit.is_none_or(|i| !ed.selected.ids.contains(&i)) {
        ed.selected.set(hit);
    }
    ed.brush = None;
}

pub(crate) fn menu(ui: &mut Ui, ed: &mut Editor) {
    ui.set_min_width(215.);
    let count = ed.selected.ids.len();
    if count == 0 {
        if item(ui, SELECT_ALL, "Select all", "Ctrl+A", WHITE) {
            ed.select_all();
        }
        if item(ui, RESET, "Reset view", "", WHITE) {
            ed.reset_view();
        }
        return;
    }
    let only = ed.selected.only();
    ui.colored_label(
        MUTED,
        only.map_or_else(
            || format!("{count} objects"),
            |i| ed.level.objects[i].name.clone(),
        ),
    );
    if only.is_some() && item(ui, PENCIL, "Rename", "F2", WHITE) {
        ed.rename = true;
    }
    if item(ui, COPY, "Duplicate", "Ctrl+D", WHITE) {
        ed.duplicate();
    }
    if item(ui, LOCATE, "Center in view", "F", WHITE) {
        ed.focus_selection();
    }
    let visible = ed.selected.ids.iter().any(|&i| ed.level.objects[i].visible);
    let (icon, label) = if visible {
        (EYE_OFF, "Hide")
    } else {
        (EYE, "Show")
    };
    if item(ui, icon, label, "", WHITE) {
        for &i in &ed.selected.ids {
            ed.level.objects[i].visible = !visible;
        }
    }
    let kind = ed.level.objects[*ed.selected.ids.first().unwrap()].kind;
    let similar: BTreeSet<_> = (0..ed.level.objects.len())
        .filter(|&i| ed.level.objects[i].kind == kind)
        .collect();
    // Skip this when it would leave the selection as it is or shrink it.
    if similar.len() > count
        && similar.is_superset(&ed.selected.ids)
        && item(
            ui,
            SIMILAR,
            "Select all like this",
            &similar.len().to_string(),
            WHITE,
        )
    {
        ed.selected.ids = similar;
    }
    if let Some(i) = only {
        let label = if ed.level.objects[i].script.is_empty() {
            "Add object script"
        } else {
            "Edit object script"
        };
        if item(ui, CODE, label, "", WHITE) {
            ed.edit_object_script();
        }
    }
    ui.separator();
    if item(ui, TRASH, "Delete", "Del", Color32::LIGHT_RED) {
        ed.delete();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Harness {
        ctx: Context,
        ed: Editor,
        settings: Settings,
    }

    impl Harness {
        fn new() -> Self {
            let ctx = Context::default();
            style(&ctx);
            let mut ed = Editor::new(Level::empty(), None);
            for kind in [Kind::Rock, Kind::Rock, Kind::Oak, Kind::Rock] {
                ed.add(kind);
            }
            ed.selected.set(None);
            let mut h = Self {
                ctx,
                ed,
                settings: Settings::default(),
            };
            h.frame(vec![]);
            h.frame(vec![]);
            h
        }

        fn frame(&mut self, events: Vec<Event>) -> FullOutput {
            let Self { ctx, ed, settings } = self;
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    shortcuts(ctx, ed, settings);
                    scene_panels(ctx, ed, &mut Tour::default(), settings);
                    CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                        viewport::draw(ui, ed, TextureId::User(0));
                    });
                    pointing_cursor(ctx);
                },
            )
        }

        fn click(&mut self, pos: Pos2, button: PointerButton) {
            for pressed in [true, false] {
                self.frame(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
            // Menus measure themselves before they settle.
            self.frame(vec![]);
            self.frame(vec![]);
        }

        /// Finds every label with this text, from the bottom layer up.
        fn find(&mut self, label: &str) -> Vec<Pos2> {
            self.frame(vec![])
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() / 2.)
                    }
                    _ => None,
                })
                .collect()
        }

        fn choose(&mut self, label: &str) {
            let pos = *self.find(label).last().unwrap();
            self.click(pos, PointerButton::Primary);
        }

        fn row(&mut self, i: usize) -> Pos2 {
            let name = self.ed.level.objects[i].name.clone();
            let nth = (0..i)
                .filter(|&j| self.ed.level.objects[j].name == name)
                .count();
            self.find(&name)
                .into_iter()
                .filter(|p| p.x < 220. && p.y < 640.)
                .nth(nth)
                .unwrap()
        }
    }

    #[test]
    fn list_menu_acts_on_the_clicked_object_or_the_selection() {
        let mut h = Harness::new();
        let row = h.row(1);
        h.click(row, PointerButton::Secondary);
        assert_eq!(h.ed.selected.only(), Some(1));
        h.choose("Hide");
        assert!(!h.ed.level.objects[1].visible && h.ed.level.objects[0].visible);
        assert!(h.find("Select all like this").is_empty());

        let row = h.row(0);
        h.click(row, PointerButton::Secondary);
        h.choose("Select all like this");
        assert_eq!(h.ed.selected.ids, BTreeSet::from([0, 1, 3]));

        // The last row is already selected, so the menu keeps the whole group.
        let row = h.row(3);
        h.click(row, PointerButton::Secondary);
        assert_eq!(h.ed.selected.ids.len(), 3);
        assert!(h.find("Rename").is_empty());
        h.choose("Delete");
        assert_eq!(h.ed.level.objects.len(), 1);
        assert_eq!(h.ed.level.objects[0].kind, Kind::Oak);
        h.ed.history(false);
        assert_eq!(h.ed.level.objects.len(), 4);
    }

    #[test]
    fn dots_open_the_list_menu() {
        let mut h = Harness::new();
        let row = h.row(2);
        let right = panel::PanelState::load(&h.ctx, Id::new("scene"))
            .unwrap()
            .rect
            .right();
        // The dots sit just left of the eye, at the row's right end.
        h.click(pos2(right - 53., row.y), PointerButton::Primary);
        assert_eq!(h.ed.selected.only(), Some(2));
        h.choose("Hide");
        assert!(!h.ed.level.objects[2].visible && h.ed.level.objects[1].visible);
    }

    #[test]
    fn rename_reveals_properties_and_replaces_the_name() {
        let mut h = Harness::new();
        h.settings.current.panels.properties = false;
        let row = h.row(2);
        h.click(row, PointerButton::Secondary);
        h.choose("Rename");
        assert!(h.settings.current.panels.properties && !h.ed.rename);
        h.frame(vec![Event::Text("Gate".into())]);
        assert_eq!(h.ed.level.objects[2].name, "Gate");
    }

    #[test]
    fn scene_menu_follows_the_pointer_and_panning_does_not_open_it() {
        let mut h = Harness::new();
        for obj in &mut h.ed.level.objects[1..] {
            obj.visible = false;
        }
        // New objects land on the focus, which projects to the middle of the scene.
        let scene = h.ctx.available_rect();
        h.click(scene.center(), PointerButton::Secondary);
        assert_eq!(h.ed.selected.only(), Some(0));
        h.choose("Delete");
        assert_eq!(h.ed.level.objects.len(), 3);

        let corner = scene.min + vec2(20., 20.);
        h.click(corner, PointerButton::Secondary);
        h.choose("Select all");
        assert_eq!(h.ed.selected.ids.len(), 3);

        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let end = corner + vec2(80., 40.);
        let focus = h.ed.focus;
        h.frame(vec![Event::PointerMoved(corner), button(corner, true)]);
        h.frame(vec![Event::PointerMoved(end)]);
        h.frame(vec![Event::PointerMoved(end), button(end, false)]);
        assert_ne!(h.ed.focus, focus);
        assert!(h.find("Duplicate").len() < 2 && h.find("Select all").is_empty());
        assert_eq!(h.ed.selected.ids.len(), 3);
    }

    #[test]
    fn clickable_controls_show_a_hand_cursor() {
        let mut h = Harness::new();
        let button = h.find("Reset view")[0];
        let label = h.find("Add objects")[0];
        for (pos, clickable) in [(button, true), (label, false)] {
            h.frame(vec![Event::PointerMoved(pos)]);
            let output = h.frame(vec![]);
            let hand = output.platform_output.cursor_icon == CursorIcon::PointingHand;
            assert_eq!(hand, clickable);
        }
    }
}
