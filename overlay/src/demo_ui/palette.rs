//! Colours, type and the few drawing helpers every part of the playground shares.
use eframe::egui::{self, Color32, FontData, FontFamily, FontId, Pos2, Rect, Stroke, pos2, vec2};
use std::sync::Arc;

pub(super) const BACKGROUND: Color32 = Color32::from_rgb(11, 13, 17);
pub(super) const SURFACE: Color32 = Color32::from_rgb(19, 22, 28);
pub(super) const RAISED: Color32 = Color32::from_rgb(28, 32, 40);
pub(super) const WELL: Color32 = Color32::from_rgb(13, 15, 20);
pub(super) const BORDER: Color32 = Color32::from_rgb(40, 46, 56);
pub(super) const EDGE: Color32 = Color32::from_rgb(66, 74, 88);
pub(super) const TEXT: Color32 = Color32::from_rgb(232, 235, 241);
pub(super) const MUTED: Color32 = Color32::from_rgb(150, 159, 175);
pub(super) const ACCENT: Color32 = Color32::from_rgb(125, 211, 184);
/// A release window: the time left to press again.
pub(super) const AMBER: Color32 = Color32::from_rgb(244, 191, 88);
pub(super) const LAYER: Color32 = Color32::from_rgb(164, 156, 246);
pub(super) const DANGER: Color32 = Color32::from_rgb(240, 128, 128);
const STRONG: &str = "strong";

/// Each stateful mode has its own colour, so a change of mode is seen before it is read.
pub(super) fn mode_color(mode: &str) -> Color32 {
    match mode {
        "Gyro" => Color32::from_rgb(120, 178, 250),
        "Cursor Gyro" => Color32::from_rgb(186, 156, 250),
        "Steering" => Color32::from_rgb(248, 160, 104),
        "Menu Keys" => Color32::from_rgb(242, 142, 184),
        "Gamepad" => Color32::from_rgb(196, 214, 112),
        _ => ACCENT,
    }
}
pub(super) fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    from.lerp_to_gamma(to, amount.clamp(0., 1.))
}
pub(super) fn text(size: f32) -> FontId {
    FontId::proportional(size)
}
pub(super) fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(STRONG.into()))
}
/// A small heading over a group of readings.
pub(super) fn caption(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).font(strong(12.)).color(MUTED));
}
pub(super) fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(14.)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(12.)
}
/// Text that shrinks to its box instead of spilling out of it.
pub(super) fn fitted(p: &egui::Painter, rect: Rect, label: &str, size: f32, color: Color32) {
    let width = |font| p.layout_no_wrap(label.into(), font, color).size().x;
    let size = size * ((rect.width() - 6.) / width(strong(size)).max(1.)).min(1.);
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        strong(size),
        color,
    );
}
/// The first `fraction` of a rounded box's outline, clockwise from the top, as a ring that fills with time.
pub(super) fn perimeter(rect: Rect, radius: f32, fraction: f32) -> Vec<Pos2> {
    let radius = radius.min(rect.width().min(rect.height()) / 2.);
    let inner = rect.shrink(radius);
    let mut points = vec![pos2(rect.center().x, rect.top())];
    for (corner, start) in [
        (inner.right_top(), -90_f32),
        (inner.right_bottom(), 0.),
        (inner.left_bottom(), 90.),
        (inner.left_top(), 180.),
    ] {
        for step in 0..=8 {
            let angle = (start + step as f32 * 11.25).to_radians();
            points.push(corner + vec2(angle.cos(), angle.sin()) * radius);
        }
    }
    points.push(pos2(rect.center().x, rect.top()));
    let total: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut left = total * fraction.clamp(0., 1.);
    let mut kept = vec![points[0]];
    for pair in points.windows(2) {
        let length = pair[0].distance(pair[1]);
        if length >= left {
            kept.push(pair[0] + (pair[1] - pair[0]) * (left / length.max(0.001)));
            break;
        }
        left -= length;
        kept.push(pair[1]);
    }
    kept
}
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let regular: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
    let bold: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
    for (name, bytes) in [("inter", regular), ("inter-strong", bold)] {
        let data = Arc::new(FontData::from_static(bytes));
        fonts.font_data.insert(name.into(), data);
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (family, name) in [
        (FontFamily::Proportional, "inter"),
        (FontFamily::Name(STRONG.into()), "inter-strong"),
    ] {
        let mut order = vec![name.to_owned()];
        order.extend(fallback.iter().cloned());
        fonts.families.insert(family, order);
    }
    ctx.set_fonts(fonts);
}
pub(super) fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = BACKGROUND;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_corner_radius = egui::CornerRadius::same(14);
    v.menu_corner_radius = egui::CornerRadius::same(10);
    v.extreme_bg_color = WELL;
    v.faint_bg_color = SURFACE;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(33, 66, 58);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.slider_trailing_fill = true;
    for (widget, fill, edge) in [
        (&mut v.widgets.noninteractive, SURFACE, BORDER),
        (&mut v.widgets.inactive, RAISED, BORDER),
        (&mut v.widgets.hovered, mix(RAISED, EDGE, 0.35), EDGE),
        (&mut v.widgets.active, mix(RAISED, ACCENT, 0.3), ACCENT),
        (&mut v.widgets.open, RAISED, EDGE),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0_f32, edge);
        widget.corner_radius = egui::CornerRadius::same(8);
        widget.expansion = 0.;
    }
    style.spacing.item_spacing = vec2(8., 8.);
    ctx.set_style(style);
}
