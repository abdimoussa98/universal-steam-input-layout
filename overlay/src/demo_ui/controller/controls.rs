use super::*;
use crate::demo::presentation::friendly;
use crate::demo_ui::{hands::Target, names, palette};
use eframe::egui::{Align2, StrokeKind};

const CONTROLS: [(&str, &str, f32, f32, f32, f32); 16] = [
    ("A", "button_diamond/button_a", 735., 257., 48., 48.),
    ("B", "button_diamond/button_b", 779., 213., 48., 48.),
    ("X", "button_diamond/button_x", 691., 213., 48., 48.),
    ("Y", "button_diamond/button_y", 735., 169., 48., 48.),
    ("Select", "switch/button_menu", 364., 145., 136., 38.),
    ("Start", "switch/button_escape", 636., 145., 136., 38.),
    ("Up", "dpad/dpad_north", 264., 173., 44., 44.),
    ("Right", "dpad/dpad_east", 304., 213., 44., 44.),
    ("Down", "dpad/dpad_south", 264., 253., 44., 44.),
    ("Left", "dpad/dpad_west", 224., 213., 44., 44.),
    ("L3", "joystick/click", 385., 257., 92., 92.),
    ("R3", "right_joystick/click", 615., 257., 92., 92.),
    ("L1", "switch/left_bumper", 280., 81., 244., 40.),
    ("R1", "switch/right_bumper", 720., 81., 244., 40.),
    ("L2", "left_trigger/edge", 280., 32., 244., 40.),
    ("R2", "right_trigger/edge", 720., 32., 244., 40.),
];
impl Diagram<'_> {
    pub(super) fn controls(&mut self) {
        for (label, control, mut x, mut y, mut w, h) in CONTROLS {
            match self.app.session.engine.layout.controller.as_str() {
                "neptune" if label == "L3" || label == "R3" => {
                    x = if label == "L3" { 312. } else { 688. };
                    y = 232.;
                }
                "neptune" if label == "Select" || label == "Start" => {
                    x = if label == "Select" { 312. } else { 688. };
                    y = 146.;
                    w = 116.;
                }
                "neptune" if matches!(label, "Up" | "Right" | "Down" | "Left") => {
                    x -= 80.;
                    y += 35.;
                }
                "neptune" if matches!(label, "A" | "B" | "X" | "Y") => {
                    x += 80.;
                    y += 35.;
                }
                "dse" if label == "Select" => {
                    x = 325.;
                    y = 150.;
                    w = 64.;
                }
                "dse" if label == "Start" => {
                    x = 675.;
                    y = 150.;
                    w = 64.;
                }
                "dse" if label == "L3" || label == "R3" => {
                    y = 380.;
                }
                _ => {}
            }
            let rect = self.box_at(x, y, w, h);
            if label == "L3" || label == "R3" {
                self.stick(control, rect);
            } else {
                self.button(label, control, rect);
            }
        }
    }
    pub(super) fn button(&mut self, name: &str, control: &str, rect: Rect) {
        let binding = self.app.binding_label(self.ui, control);
        let down = self.app.session.engine.held.contains(control);
        let ctx = self.ui.ctx();
        let press = ctx.animate_bool_with_time(egui::Id::new(("press", control)), down, 0.09);
        let news = self.app.effects.label_change(control, &binding);
        let round = matches!(name, "A" | "B" | "X" | "Y");
        let corner = if round {
            rect.width() / 2.
        } else {
            (10. * self.scale).max(5.)
        };
        let face = self.cap(control, rect, corner, [press, news]);
        let size = (if rect.width() < 50. { 19. } else { 16. } * self.scale).max(10.);
        let ink = if self.raised(control) {
            palette::mix(TEXT, self.mode_ink(), 0.55)
        } else {
            TEXT
        };
        let bounds = rect.intersect(self.ui.clip_rect());
        let p = self.ui.painter().with_clip_rect(bounds);
        palette::fitted(&p, face, &binding, size, ink);
        self.pull(control, face);
        self.key_hint(control, face);
        let hit = (rect, 0.);
        self.app
            .hit(self.ui, control, Target::Button(control.into()), hit);
        self.app.explain(
            self.ui,
            control,
            rect,
            "Hold to press; right-click to latch.",
        );
    }
    /// True where a layer above Base answers the control, so its label isn't the resting one.
    fn raised(&self, control: &str) -> bool {
        let layer = self.app.session.engine.answering(control);
        layer.is_some_and(|layer| layer != "Base")
    }
    fn mode_ink(&self) -> Color32 {
        palette::mode_color(self.app.session.engine.mode())
    }
    /// The button's body. It lights as it goes down, and briefly when its binding changes.
    fn cap(&self, control: &str, rect: Rect, corner: f32, [press, news]: [f32; 2]) -> Rect {
        let p = self.ui.painter();
        let mode = self.mode_ink();
        if press > 0. {
            for (grow, alpha) in [(6., 0.08), (3., 0.14)] {
                let halo = ACCENT.gamma_multiply(alpha * press);
                p.rect_filled(rect.expand(grow), corner + grow, halo);
            }
        }
        let rest = palette::mix(palette::RAISED, mode, 0.05 + 0.4 * news);
        let fill = palette::mix(rest, ACCENT, 0.32 * press);
        let edge = if self.raised(control) {
            palette::mix(EDGE, mode, 0.6)
        } else {
            EDGE
        };
        // A pressed cap sinks onto its own shadow.
        let shadow = rect.translate(vec2(0., 2.5 * self.scale.max(0.5)));
        p.rect_filled(shadow, corner, WELL);
        let face = rect.translate(vec2(0., 1.8 * press * self.scale));
        let stroke = Stroke::new(1. + 0.8 * press, palette::mix(edge, ACCENT, press));
        p.rect(face, corner, fill, stroke, StrokeKind::Inside);
        face
    }
    /// How far a trigger is pulled, along its lower edge.
    fn pull(&self, control: &str, face: Rect) {
        let source = control.strip_suffix("/edge");
        let trigger = |s: &&str| s.ends_with("_trigger") && face.height() > 18.;
        let Some(source) = source.filter(trigger) else {
            return;
        };
        let values = &self.app.session.engine.trigger_values;
        let amount = values.get(source).copied().unwrap_or(0.) as f32;
        let start = face.left_bottom() + vec2(8., -4.);
        let full = vec2(face.width() - 16., 0.);
        let p = self.ui.painter();
        p.line_segment([start, start + full], Stroke::new(1.5_f32, EDGE));
        if amount > 0. {
            p.line_segment([start, start + full * amount], Stroke::new(2.5_f32, ACCENT));
        }
    }
    fn key_hint(&self, control: &str, rect: Rect) {
        let roomy = rect.width() >= 30. && self.scale >= 0.55;
        if !self.app.key_hints || !roomy {
            return;
        }
        if let Some(key) = names::key_for(control) {
            let round = control.starts_with("button_diamond");
            let at = if round {
                rect.center() + vec2(-0.36, -0.36) * rect.width()
            } else {
                rect.left_top() + vec2(3., 2.)
            };
            let cap = Rect::from_center_size(at, vec2(13., 12.));
            let p = self.ui.painter();
            let edge = Stroke::new(1.0_f32, BORDER);
            p.rect(cap, 3., WELL, edge, StrokeKind::Inside);
            p.text(
                cap.center(),
                Align2::CENTER_CENTER,
                key,
                palette::strong(8.5),
                MUTED,
            );
        }
    }
    pub(super) fn extras(&mut self) {
        for (name, control, x) in [
            ("L4", "button_back_left_upper", 218.),
            ("L5", "button_back_left", 218.),
            ("R4", "button_back_right_upper", 782.),
            ("R5", "button_back_right", 782.),
        ] {
            let upper = name.ends_with('4');
            let dse_fn = self.app.session.engine.layout.controller == "dse" && upper;
            let (x, y) = if dse_fn {
                (if name.starts_with('L') { 385. } else { 615. }, 482.)
            } else {
                (x, if upper { 530. } else { 580. })
            };
            let rect = self.box_at(x, y, 100., 34.);
            self.button(name, &format!("switch/{control}"), rect);
        }
        if self.app.session.engine.layout.controller == "dse" {
            self.button(
                "Mute",
                "switch/button_capture",
                self.box_at(500., 300., 100., 30.),
            );
        }
        self.middle();
    }
    /// The Steam or PS button, or the Deck's screen showing what the layout last sent to it.
    fn middle(&self) {
        let engine = &self.app.session.engine;
        let p = self.ui.painter();
        let (y, radius) = match engine.layout.controller.as_str() {
            "neptune" => {
                let screen = self.box_at(500., 355., 230., 60.);
                let mode = palette::strong((22. * self.scale).max(9.));
                p.text(
                    screen.center_top(),
                    Align2::CENTER_CENTER,
                    engine.mode(),
                    mode,
                    self.mode_ink(),
                );
                let mut events = engine.output.events.iter().rev();
                let last = events.find(|e| matches!(e.kind.as_str(), "down" | "tap"));
                let last = last.map_or_else(String::new, |e| friendly(&e.detail));
                palette::fitted(p, screen, &last, (30. * self.scale).max(10.), TEXT);
                return;
            }
            "dse" => (260., 15.),
            _ => (245., 24.),
        };
        let edge = Stroke::new(1.0_f32, EDGE);
        p.circle(self.at(500., y), radius * self.scale, WELL, edge);
    }
}
