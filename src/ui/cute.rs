//! The small touches: real object pictures, the Traveler as a guide, bounces and sparkles.
use super::*;
use crate::render::{THUMBNAIL, THUMBNAIL_COLUMNS, THUMBNAIL_ROWS};

/// Egui memory key for the reduced motion preference.
pub(super) const CALM: &str = "reduce-motion";
const ART: &str = "object-art";
const STAR: Color32 = Color32::from_rgb(255, 214, 102);
const PINK: Color32 = Color32::from_rgb(255, 166, 201);

/// Whether the person asked for less motion.
pub(super) fn calm(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp(Id::new(CALM))).unwrap_or(false)
}

/// Shares the rendered object pictures with this frame's widgets. Tests run without them.
pub(super) fn set_art(ctx: &Context, texture: Option<TextureId>) {
    ctx.data_mut(|d| match texture {
        Some(texture) => d.insert_temp(Id::new(ART), texture),
        None => d.remove::<TextureId>(Id::new(ART)),
    });
}

fn art(ctx: &Context, kind: Kind) -> Option<(TextureId, Rect)> {
    let texture = ctx.data(|d| d.get_temp::<TextureId>(Id::new(ART)))?;
    let cell = crate::render::thumbnail(kind)?;
    let size = vec2(1. / THUMBNAIL_COLUMNS as f32, 1. / THUMBNAIL_ROWS as f32);
    let corner = vec2(
        (cell % THUMBNAIL_COLUMNS) as f32,
        (cell / THUMBNAIL_COLUMNS) as f32,
    ) * size;
    Some((texture, Rect::from_min_size(corner.to_pos2(), size)))
}

/// The size of an object picture on screen. Each logical pixel covers two screen pixels.
pub(super) const ART_SIZE: Vec2 = vec2(THUMBNAIL.x as f32 * 2., THUMBNAIL.y as f32 * 2.);

/// Draws the rendered picture of `kind` centered on `center`, or its pixel icon until the
/// pictures exist.
pub(super) fn object_art(p: &Painter, center: Pos2, kind: Kind, fallback_scale: f32) {
    if let Some((texture, uv)) = art(p.ctx(), kind) {
        // Whole pixels keep the nearest-neighbor art crisp.
        let rect = Rect::from_min_size((center - ART_SIZE * 0.5).round(), ART_SIZE);
        p.image(texture, rect, uv, Color32::WHITE);
    } else {
        icon(p, center, kind, fallback_scale);
    }
}

/// A springy 0 to 1 value that overshoots a little on the way up. Always 0 with reduced motion.
pub(super) fn bounce(ctx: &Context, id: Id, on: bool) -> f32 {
    if calm(ctx) {
        return 0.;
    }
    ctx.animate_bool_with_time_and_easing(id.with("bounce"), on, 0.32, emath::easing::back_out)
}

/// Size of the Traveler when it guides people.
pub(super) const MASCOT: Vec2 = vec2(56., 92.);

/// Paints the Traveler standing in `rect`, gently hopping unless motion is reduced.
pub(super) fn paint_mascot(p: &Painter, rect: Rect) {
    let ctx = p.ctx();
    let hop = if calm(ctx) {
        0.
    } else {
        let t = ctx.input(|i| i.time) as f32;
        (((t * 2.6).sin().max(0.)) * 3.).round()
    };
    let feet = rect.center_bottom() - vec2(0., 7.);
    p.add(Shape::ellipse_filled(
        feet,
        vec2(15. - hop, 3.5),
        Color32::from_black_alpha(90),
    ));
    let center = rect.center() - vec2(0., hop);
    if let Some((texture, uv)) = art(ctx, Kind::Traveler) {
        // The Traveler is narrow, so show only the middle half of its picture.
        let uv = Rect::from_center_size(uv.center(), uv.size() * vec2(0.5, 1.));
        let size = ART_SIZE * vec2(0.5, 1.);
        let at = Rect::from_min_size((center - size * 0.5).round(), size);
        p.image(texture, at, uv, Color32::WHITE);
    } else {
        icon(p, center + vec2(0., 8.), Kind::Traveler, 4.);
    }
}

/// Allocates room for the Traveler and paints it.
pub(super) fn mascot(ui: &mut Ui) -> Rect {
    let (rect, _) = ui.allocate_exact_size(MASCOT, Sense::hover());
    paint_mascot(ui.painter(), rect);
    rect
}

/// The Traveler with a speech bubble, for empty lists and other quiet moments.
/// `stacked` puts the bubble under the Traveler, for narrow panels.
pub(super) fn mascot_says(ui: &mut Ui, heading: &str, body: &str, stacked: bool) {
    let words = |ui: &mut Ui| {
        Frame::new()
            .fill(CONTROL)
            .corner_radius(12)
            .inner_margin(Margin::symmetric(11, 8))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.add(Label::new(RichText::new(heading).color(WHITE).strong()).wrap());
                    if !body.is_empty() {
                        ui.add(Label::new(RichText::new(body).color(MUTED)).wrap());
                    }
                });
            })
            .response
            .rect
    };
    if stacked {
        ui.vertical_centered(|ui| {
            let me = mascot(ui);
            let bubble = words(ui);
            // A little tail up toward the Traveler.
            let x = me.center().x;
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos2(x - 7., bubble.top() + 1.),
                    pos2(x + 7., bubble.top() + 1.),
                    pos2(x + 1., bubble.top() - 7.),
                ],
                CONTROL,
                Stroke::NONE,
            ));
        });
        return;
    }
    ui.horizontal(|ui| {
        let me = mascot(ui);
        ui.add_space(8.);
        let bubble = words(ui);
        // A little tail toward the Traveler.
        let y = me
            .center()
            .y
            .clamp(bubble.top() + 10., bubble.bottom() - 10.);
        ui.painter().add(Shape::convex_polygon(
            vec![
                pos2(bubble.left() + 1., y - 7.),
                pos2(bubble.left() + 1., y + 7.),
                pos2(bubble.left() - 7., y + 1.),
            ],
            CONTROL,
            Stroke::NONE,
        ));
    });
}

/// A four-point star made from two crossed diamonds.
pub(super) fn star(p: &Painter, center: Pos2, radius: f32, color: Color32) {
    let thin = radius * 0.32;
    for (long, short) in [
        (vec2(0., radius), vec2(thin, 0.)),
        (vec2(radius, 0.), vec2(0., thin)),
    ] {
        p.add(Shape::convex_polygon(
            vec![center - long, center + short, center + long, center - short],
            color,
            Stroke::NONE,
        ));
    }
}

/// Stars that burst out of `rect` and fade over a second. `age` is in seconds.
pub(super) fn sparkle(ctx: &Context, rect: Rect, age: f32) {
    const LIFE: f32 = 1.2;
    if calm(ctx) || !(0.0..LIFE).contains(&age) {
        return;
    }
    ctx.request_repaint();
    let t = age / LIFE;
    let out = 1. - (1. - t).powi(3);
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("sparkle")));
    for i in 0..10 {
        let angle = i as f32 / 10. * std::f32::consts::TAU + 0.3;
        let reach = 6. + 26. * out * (0.7 + 0.3 * ((i * 7 % 5) as f32 / 4.));
        let dir = vec2(angle.cos(), angle.sin());
        let edge = vec2(rect.width() * 0.5, rect.height() * 0.5) * dir;
        let center = rect.center() + edge + dir * reach - vec2(0., 10. * t * t);
        let twinkle = 0.8 + 0.2 * (age * 16. + i as f32).sin();
        let fade = 1. - t * t;
        let color = [STAR, WHITE, PINK][i % 3].gamma_multiply(fade);
        star(
            &p,
            center,
            (4. + 3. * (i % 2) as f32) * twinkle * (0.6 + 0.4 * fade),
            color,
        );
    }
}

/// Loads an embedded PNG once and keeps it for the rest of the run.
pub(super) fn picture(ctx: &Context, key: &str, bytes: &'static [u8]) -> TextureHandle {
    let id = Id::new(("picture", key));
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let pixels = image::load_from_memory(bytes)
        .expect("embedded picture")
        .into_rgba8();
    let size = [pixels.width() as usize, pixels.height() as usize];
    let image = ColorImage::from_rgba_unmultiplied(size, &pixels);
    let texture = ctx.load_texture(key, image, TextureOptions::NEAREST);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}
