//! The Properties panel: the selected object, terrain brushes, the level, its land and weather.
use super::*;

/// Narrowest Properties can be dragged, so every choice keeps its icon and name.
pub(super) const PROPERTIES_MIN: f32 = 280.;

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

pub(super) fn terrain_size(ui: &mut Ui, ed: &mut Editor) {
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
}
