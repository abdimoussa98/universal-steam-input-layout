use super::{ACCENT, AMBER, BORDER, DemoApp, EDGE, MUTED, TEXT, WELL, hands::Target, palette};
use crate::demo::presentation::PadView;
use eframe::egui::{self, Pos2, Rect, Stroke, vec2};

#[derive(Clone, Copy)]
struct Geometry {
    rect: Rect,
    angle: f32,
}
impl Geometry {
    fn at(self, x: f32, y: f32) -> Pos2 {
        let d = vec2(x * self.rect.width(), y * self.rect.height()) * 0.5;
        self.rect.center()
            + vec2(
                d.x * self.angle.cos() - d.y * self.angle.sin(),
                d.x * self.angle.sin() + d.y * self.angle.cos(),
            )
    }
    fn outline(self) -> Vec<Pos2> {
        let mut points = vec![];
        for (cx, cy, start) in [
            (-0.76, -0.76, 180_f32),
            (0.76, -0.76, 270.),
            (0.76, 0.76, 0.),
            (-0.76, 0.76, 90.),
        ] {
            for i in 0..=8 {
                let a = (start + i as f32 * 90. / 8.).to_radians();
                points.push(self.at(cx + 0.24 * a.cos(), cy + 0.24 * a.sin()));
            }
        }
        points
    }
}
impl DemoApp {
    pub(super) fn pad_field(
        &mut self,
        ui: &egui::Ui,
        source: &str,
        rect: Rect,
        options: (f32, bool),
    ) {
        let (angle, diagram) = options;
        let geometry = Geometry { rect, angle };
        let state = self.session.engine.surfaces.get(source).cloned();
        let state = state.filter(|s| s.touching);
        let clicked = state.as_ref().is_some_and(|s| s.click);
        let click = self.pad_click || clicked;
        let view = self.session.engine.pad_view(source, click);
        let painter = ui.painter();
        let edge = match (clicked, state.is_some()) {
            (true, _) => AMBER,
            (_, true) => ACCENT,
            _ => EDGE,
        };
        painter.add(egui::Shape::convex_polygon(
            geometry.outline(),
            WELL,
            Stroke::new(1.2_f32, edge),
        ));
        let radius = rect.width().min(rect.height()) * 0.5;
        let color = if click { AMBER } else { BORDER };
        for fraction in [view.inner, view.outer] {
            let stroke = Stroke::new(1.2_f32, color.gamma_multiply(0.8));
            painter.circle_stroke(rect.center(), radius * fraction, stroke);
        }
        pad_labels(ui, geometry, &view);
        if !click && (view.circular || view.mode == "scrollwheel") {
            scroll_arcs(painter, geometry);
        }
        self.contact(painter, geometry, source, state.as_ref());
        let id = if diagram {
            source.into()
        } else {
            format!("explorer:{source}")
        };
        self.hit(ui, &id, Target::Surface(source.into()), (rect, angle));
        self.explain(
            ui,
            &id,
            rect,
            "Drag to touch. Right-drag, or Shift, clicks.",
        );
    }
    /// The thumb and the path it took.
    fn contact(
        &self,
        p: &egui::Painter,
        g: Geometry,
        source: &str,
        state: Option<&crate::demo::Surface>,
    ) {
        let trail: Vec<_> = self
            .effects
            .trail(source)
            .map(|([x, y], life)| (g.at(x as f32, y as f32), life))
            .collect();
        for pair in trail.windows(2) {
            let ((from, _), (to, life)) = (pair[0], pair[1]);
            // Two touches in a row aren't one stroke across the pad.
            if from.distance(to) < g.rect.width() * 0.45 {
                let stroke = Stroke::new(1. + 5. * life, ACCENT.gamma_multiply(0.5 * life));
                p.line_segment([from, to], stroke);
            }
        }
        if let Some(s) = state {
            let at = g.at(s.position[0] as f32, s.position[1] as f32);
            let color = if s.click { AMBER } else { ACCENT };
            let size = if s.click { 8. } else { 6. };
            p.circle_filled(at, size + 5., color.gamma_multiply(0.2));
            p.circle(at, size, color, Stroke::new(1.5_f32, TEXT));
        }
    }
}
/// The two ends of the pad that start a circular scroll.
fn scroll_arcs(p: &egui::Painter, g: Geometry) {
    for offset in [0., std::f32::consts::PI] {
        let points = (0..25)
            .map(|i| {
                let a = offset + 0.55 + i as f32 * 2. / 24.;
                g.at(a.cos() * 0.86, -a.sin() * 0.86)
            })
            .collect();
        p.add(egui::Shape::line(
            points,
            Stroke::new(3.0_f32, ACCENT.gamma_multiply(0.8)),
        ));
    }
}
fn pad_labels(ui: &egui::Ui, g: Geometry, view: &PadView) {
    let bounds = g.rect.expand(7.).intersect(ui.clip_rect());
    let p = ui.painter().with_clip_rect(bounds);
    let small = g.rect.width().min(g.rect.height());
    let size = (small * 0.088).clamp(9., 14.);
    let area =
        |at: Pos2, share: f32| Rect::from_center_size(at, vec2(g.rect.width() * share, size * 1.6));
    let centre = area(g.rect.center(), 0.6);
    palette::fitted(&p, centre, &view.center, size, TEXT);
    // Tiny integrated pads remain an overview; expanded detail retains every label.
    if small < 80. {
        return;
    }
    for (index, (x, y)) in [(0., -0.84), (0.74, 0.), (0., 0.84), (-0.74, 0.)]
        .into_iter()
        .enumerate()
    {
        let text = &view.directions[index];
        if text != "—" {
            let share = if x == 0. { 0.7 } else { 0.34 };
            palette::fitted(&p, area(g.at(x, y), share), text, size * 0.9, MUTED);
        }
    }
}
