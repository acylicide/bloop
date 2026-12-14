use crate::{
    editor::Editor,
    level::{Kind, Level, Object, Role},
    terrain::Stroke as BrushStroke,
    ui::WHITE,
};
use bevy::math::{Vec2 as World, vec2 as world};
use bevy_egui::egui::*;

struct View {
    elapsed: f32,
    scale: Vec2,
    focus: World,
    center: Pos2,
}
impl View {
    fn new(ed: &Editor, r: Rect) -> Self {
        let grid = ed.resolution();
        let scale = r.size() / vec2(grid.x as f32, grid.y as f32) * ed.density();
        Self {
            elapsed: ed.elapsed,
            scale,
            focus: ed.snapped_focus(),
            center: r.center(),
        }
    }
    fn project(&self, pos: World, height: f32) -> Pos2 {
        let delta = pos - self.focus;
        self.center + self.scale * vec2(delta.x, delta.y * 0.6 - height * 0.8)
    }
    fn delta(&self, d: Vec2) -> World {
        world(d.x / self.scale.x, d.y / (self.scale.y * 0.6))
    }
    fn bounds(&self, i: usize, level: &Level) -> Rect {
        let obj = &level.objects[i];
        let mut size = obj.kind.bounds(level);
        if obj.kind.building() {
            size.x += obj.build.width * 0.5 - 1.;
            if obj.kind == Kind::Roof {
                size.y = obj.build.roof_height() + 0.26;
                size.z = obj.build.depth * 0.5 + obj.build.overhang + 0.08;
                size.x += obj.build.overhang;
            }
        }
        size *= obj.scale;
        size.y *= obj.settings.height;
        size.x += obj.extra_half() * obj.scale;
        let (s, c) = obj.yaw.to_radians().sin_cos();
        let x = c.abs() * size.x + s.abs() * size.z;
        let z = s.abs() * size.x + c.abs() * size.z;
        let center = self.project(
            obj.pos(),
            level.height(obj.pos())
                + obj.position[1]
                + obj.bob_offset(self.elapsed, i)
                + size.y * 0.5,
        );
        let mut rect = Rect::from_center_size(
            center,
            (vec2(2. * x, size.y * 0.8 + 1.2 * z) * self.scale).max(Vec2::splat(18.)),
        );
        if obj.kind.building() && obj.role == Role::Scenery {
            let dir = World::from_angle(-obj.yaw.to_radians());
            for i in 0..=obj.extensions + 1 {
                let dx = i as f32 * obj.build.width - obj.half_span();
                let depth = if obj.kind == Kind::Roof {
                    obj.build.depth * 0.5
                } else {
                    0.
                };
                for dz in [-depth, depth] {
                    let pt = obj.pos() + dir.rotate(world(dx, dz)) * obj.scale;
                    let y = level.height(pt) + obj.position[1];
                    rect.extend_with(self.project(pt, y));
                    rect.extend_with(self.project(pt, y + size.y));
                }
            }
        }
        rect
    }
    fn pick(&self, point: Pos2, level: &Level) -> Option<usize> {
        level
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.visible)
            .filter_map(|(i, o)| {
                let rect = self.bounds(i, level);
                if !rect.contains(point) {
                    return None;
                }
                let delta = (point - rect.center()) / rect.size();
                if o.kind == Kind::Oak && delta.y > 0.06 && delta.x.abs() > 0.16 {
                    return None;
                }
                Some((i, rect.area(), o.position[2]))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2)))
            .map(|hit| hit.0)
    }
}

pub fn draw(ui: &mut Ui, ed: &mut Editor, texture: TextureId) {
    let (r, response) = ui.allocate_exact_size(
        ui.available_size().max(Vec2::splat(2.)),
        if ed.play.is_some() || ed.designer.open {
            Sense::hover()
        } else {
            Sense::click_and_drag()
        },
    );
    let p = ui.painter().with_clip_rect(r);
    let physical = r.size() * ui.ctx().pixels_per_point();
    ed.viewport = bevy::math::uvec2(physical.x.round() as u32, physical.y.round() as u32)
        .max(bevy::math::UVec2::splat(2));
    p.image(
        texture,
        r,
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    if ed.play.is_some() || ed.designer.open {
        return;
    }
    let limit = ed.level.field.limit();
    let view = View::new(ed, r);
    if response.hovered() {
        let wheel = ui.input(|i| i.smooth_scroll_delta.y);
        if wheel != 0. {
            ed.zoom = (ed.zoom * (wheel * 0.003).exp()).clamp(ed.fit_zoom().min(0.55), 4.);
        }
    }
    if response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle) {
        ed.focus = (ed.focus - view.delta(response.drag_delta())).clamp(-limit, limit);
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    if ed.brush.is_some() {
        paint(ui, ed, &view, &response, &p);
    } else {
        select(ui, ed, &view, &response, &p);
    }
    if ed.grid {
        let stroke = Stroke::new(1., Color32::from_white_alpha(67));
        let line = |a: World, b: World| {
            let steps = (a.distance(b) * 4.).ceil() as usize;
            let points = (0..=steps)
                .map(|i| {
                    let pt = a.lerp(b, i as f32 / steps as f32);
                    view.project(pt, ed.level.height(pt))
                })
                .collect();
            p.add(Shape::line(points, stroke));
        };
        for x in -(limit.x as i32)..=limit.x as i32 {
            line(world(x as f32, -limit.y), world(x as f32, limit.y));
        }
        for z in -(limit.y as i32)..=limit.y as i32 {
            line(world(-limit.x, z as f32), world(limit.x, z as f32));
        }
    }
    if ed.brush.is_none()
        && let Some(i) = ed.selected.only()
    {
        let obj = &ed.level.objects[i];
        if obj.visible {
            draw_ranges(&p, &view, &ed.level, obj);
        }
    }
}

fn draw_ranges(p: &Painter, view: &View, level: &Level, obj: &Object) {
    // Two half circles joined along local X follow the actual extended footprint.
    let half = obj.contact_half() * obj.scale;
    let outline = |radius: f32, color, start: f32, end: f32| {
        if radius == 0. {
            return;
        }
        let rotation = World::from_angle(-obj.yaw.to_radians());
        let mut points = Vec::new();
        for side in [1., -1.] {
            for step in -16..=16 {
                let angle = std::f32::consts::PI * step as f32 / 32.;
                let x = if side > 0. { end } else { start };
                let local = world(x, 0.) + World::from_angle(angle) * (radius * side);
                let at = obj.pos() + rotation.rotate(local);
                points.push(view.project(at, level.height(at)));
            }
        }
        p.add(Shape::closed_line(
            points.clone(),
            Stroke::new(3.5, Color32::from_black_alpha(140)),
        ));
        p.add(Shape::closed_line(points, Stroke::new(1.7, color)));
    };
    match obj.role {
        Role::Scenery => {
            let orange = Color32::from_rgb(255, 139, 102);
            if obj.kind == Kind::Door && obj.build.open {
                let edge = obj.build.opening_half() * obj.scale;
                outline(obj.blocking_range(), orange, -half, -edge);
                outline(obj.blocking_range(), orange, edge, half);
            } else {
                outline(obj.blocking_range(), orange, -half, half);
            }
            outline(
                obj.hint_range(),
                Color32::from_rgb(109, 207, 255),
                -half,
                half,
            );
        }
        Role::Pickup => outline(
            obj.pickup_range(),
            Color32::from_rgb(255, 222, 103),
            -half,
            half,
        ),
        Role::Player => {}
    }
}

fn paint(ui: &Ui, ed: &mut Editor, view: &View, response: &Response, p: &Painter) {
    let limit = ed.level.field.limit();
    let boundary = Rect::from_two_pos(view.project(-limit, 0.), view.project(limit, 0.));
    p.rect_stroke(
        boundary,
        0,
        Stroke::new(1., Color32::from_white_alpha(135)),
        StrokeKind::Inside,
    );
    let id = response.id.with("stroke");
    let primary = PointerButton::Primary;
    let drawing = response.dragged_by(primary) || response.drag_stopped_by(primary);
    let Some(point) = response
        .interact_pointer_pos()
        .or_else(|| response.hover_pos())
    else {
        return;
    };
    if !response.hovered() && !drawing {
        return;
    }
    let project = |pt| view.focus + view.delta(pt - view.center);
    let terrain = ed.level.terrain;
    let mut at = ed.level.field.unproject(project(point), terrain);
    if response.clicked() || response.drag_started_by(primary) {
        let start = ui.input(|i| i.pointer.press_origin()).unwrap_or(point);
        let hit = ed.level.field.unproject(project(start), terrain);
        ui.data_mut(|d| d.insert_temp(id, BrushStroke::for_level(&ed.level, hit)));
    }
    if (drawing || response.clicked())
        && let Some(mut stroke) = ui.data(|d| d.get_temp::<BrushStroke>(id))
    {
        // Use the surface as it was at mouse-down, so raising a hill does
        // not cause the cursor to creep along the Z axis.
        at = stroke.original.unproject(project(point), terrain);
        stroke.apply(
            &mut ed.level.field,
            at,
            ed.brush.unwrap(),
            ed.radius,
            ed.strength,
        );
        if response.dragged_by(primary) {
            ui.data_mut(|d| d.insert_temp(id, stroke));
        } else {
            ui.data_mut(|d| d.remove::<BrushStroke>(id));
        }
    }
    ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    let ring = (0..64)
        .map(|i| {
            let v = at + World::from_angle(i as f32 * std::f32::consts::TAU / 64.) * ed.radius;
            view.project(v, ed.level.height(v))
        })
        .collect::<Vec<_>>();
    p.add(Shape::closed_line(
        ring.clone(),
        Stroke::new(4., Color32::from_black_alpha(140)),
    ));
    p.add(Shape::closed_line(ring, Stroke::new(2., WHITE)));
}

fn select(ui: &Ui, ed: &mut Editor, view: &View, response: &Response, p: &Painter) {
    let drag = response.id.with("movement");
    let primary = PointerButton::Primary;
    let mods = ui.input(|i| i.modifiers);
    if (response.clicked() || response.drag_started_by(primary))
        && let Some(point) = ui
            .input(|i| i.pointer.press_origin())
            .or(response.interact_pointer_pos())
    {
        let hit = view.pick(point, &ed.level);
        if let Some(i) = hit {
            if response.clicked() || !ed.selected.ids.contains(&i) {
                ed.selected.click(i, mods.command, mods.shift, None);
            }
        } else if !mods.command && !mods.shift {
            ed.selected.set(None);
        }
        if response.drag_started_by(primary) {
            let origin = hit.map(|i| (i, ed.level.objects[i].pos()));
            ui.data_mut(|d| d.insert_temp(drag, (point, origin)));
        }
    }
    if (response.dragged_by(primary) || response.drag_stopped_by(primary))
        && let Some(point) = response.interact_pointer_pos()
        && let Some((start, origin)) =
            ui.data(|d| d.get_temp::<(Pos2, Option<(usize, World)>)>(drag))
    {
        if let Some((i, pos)) = origin {
            if ed.selected.ids.contains(&i) {
                let plane =
                    pos + view.delta(point - start) - World::Y * ed.level.height(pos) * (0.8 / 0.6);
                let mut to = ed.level.field.unproject(plane, ed.level.terrain);
                if ed.snap {
                    to = ed.snap_target(i, to);
                }
                ed.move_selection(to - ed.level.objects[i].pos());
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
        } else {
            let rect = Rect::from_two_pos(start, point);
            p.rect_filled(rect, 1, WHITE.gamma_multiply(0.15));
            p.rect_stroke(rect, 1, Stroke::new(1., WHITE), StrokeKind::Inside);
            if response.drag_stopped_by(primary) {
                for (i, obj) in ed.level.objects.iter().enumerate() {
                    if obj.visible && rect.intersects(view.bounds(i, &ed.level)) {
                        if mods.command {
                            ed.selected.click(i, true, false, None);
                        } else {
                            ed.selected.ids.insert(i);
                        }
                    }
                }
            }
        }
    }
}
