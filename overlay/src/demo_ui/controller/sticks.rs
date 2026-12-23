//! Sticks that tilt anywhere on their disc, with the click and the touch sensor beneath.
use super::*;
use crate::demo_ui::{hands::Target, palette};
use eframe::egui::{StrokeKind, pos2};

const WAYS: [(&str, f32, f32); 4] = [
    ("dpad_north", 0., -1.),
    ("dpad_east", 1., 0.),
    ("dpad_south", 0., 1.),
    ("dpad_west", -1., 0.),
];
impl Diagram<'_> {
    pub(super) fn stick(&mut self, control: &str, rect: Rect) {
        let source = control.strip_suffix("/click").unwrap_or(control);
        self.stick_disc(source, rect);
        let hit = (rect, 0.);
        self.app
            .hit(self.ui, source, Target::Surface(source.into()), hit);
        self.app.explain(
            self.ui,
            source,
            rect,
            "Drag to tilt; right-click to leave it leaning.",
        );
        self.stick_pills(source, rect);
    }
    fn stick_disc(&mut self, source: &str, rect: Rect) {
        let engine = &self.app.session.engine;
        let held = |part: &str| engine.held.contains(&format!("{source}/{part}"));
        let position = engine.surfaces.get(source).map_or([0.; 2], |s| s.position);
        let ring = (engine.ring_radius(source) / 32767.) as f32;
        let (edge, click, touch) = (held("edge"), held("click"), held("touch"));
        let ways = WAYS.map(|(way, x, y)| (held(way), x, y));
        let (centre, radius) = (rect.center(), rect.width() / 2.);
        let p = self.ui.painter().clone();
        p.circle(centre, radius, WELL, Stroke::new(1.2_f32, EDGE));
        // The well's own ring, where the edge bind answers.
        let travel = radius * 0.52;
        let rim = if edge { AMBER } else { BORDER };
        p.circle_stroke(
            centre,
            travel * ring + radius * 0.42,
            Stroke::new(1.4_f32, rim),
        );
        for (down, x, y) in ways {
            if down {
                let at = centre + vec2(x, y) * radius * 0.84;
                p.circle_filled(at, radius * 0.17, ACCENT.gamma_multiply(0.45));
            }
        }
        if radius > 21. {
            for (way, x, y) in WAYS {
                let label = self.app.binding_label(self.ui, &format!("{source}/{way}"));
                if label != "—" {
                    let at = centre + vec2(x, y) * radius * 0.8;
                    let area = Rect::from_center_size(at, vec2(radius * 0.72, radius * 0.4));
                    palette::fitted(&p, area, &label, (radius * 0.27).clamp(8., 13.), MUTED);
                }
            }
        }
        let lean = vec2(position[0] as f32, position[1] as f32);
        let knob = centre + lean * travel;
        let size = radius * if click { 0.4 } else { 0.44 };
        let fill = if click {
            palette::mix(RAISED, ACCENT, 0.55)
        } else {
            RAISED
        };
        let outline = if touch || click { ACCENT } else { EDGE };
        p.circle_filled(knob + vec2(0., 2.), size, WELL);
        p.circle(knob, size, fill, Stroke::new(1.6_f32, outline));
        p.circle_stroke(knob, size * 0.62, Stroke::new(1.0_f32, BORDER));
    }
    /// The click with its binding, and the capacitive touch where the controller has one.
    fn stick_pills(&mut self, source: &str, rect: Rect) {
        let sensor = self.app.session.engine.layout.controller != "dse";
        let width = (112. * self.scale).max(52.);
        let height = (24. * self.scale).clamp(15., 20.);
        let row = Rect::from_center_size(
            pos2(
                rect.center().x,
                rect.bottom() + 4. * self.scale + height / 2.,
            ),
            vec2(width, height),
        );
        let split = if sensor { width * 0.64 } else { width };
        let click = Rect::from_min_size(row.min, vec2(split - 1.5, row.height()));
        self.button("click", &format!("{source}/click"), click);
        if !sensor {
            return;
        }
        let area = Rect::from_min_max(pos2(row.left() + split + 1.5, row.top()), row.max);
        let control = format!("{source}/touch");
        let down = self.app.session.engine.held.contains(&control);
        let edge = if down { ACCENT } else { EDGE };
        let fill = if down {
            palette::mix(WELL, ACCENT, 0.25)
        } else {
            WELL
        };
        let p = self.ui.painter();
        p.rect(
            area,
            7.,
            fill,
            Stroke::new(1.0_f32, edge),
            StrokeKind::Inside,
        );
        // Rings under a fingertip: the capacitive sensor.
        let ink = if down { ACCENT } else { MUTED };
        p.circle_filled(area.center(), 1.8, ink);
        for ring in [4., 6.6] {
            p.circle_stroke(area.center(), ring, Stroke::new(1.0_f32, ink));
        }
        self.app.hit(
            self.ui,
            &control,
            Target::Button(control.clone()),
            (area, 0.),
        );
        self.app.explain(
            self.ui,
            &control,
            area,
            "Rest a thumb on the stick; right-click to keep it there.",
        );
    }
}
