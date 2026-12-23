//! The original illustrated viewer, fed by the executable layout.
mod controls;
mod shell;
mod sticks;
use super::{ACCENT, AMBER, BORDER, DemoApp, EDGE, MUTED, RAISED, TEXT, WELL, palette, target};
use eframe::egui::{self, Color32, Rect, Sense, Stroke, vec2};

const SHELL: Color32 = Color32::from_rgb(31, 35, 43);
struct Diagram<'a> {
    app: &'a mut DemoApp,
    ui: &'a egui::Ui,
    area: Rect,
    scale: f32,
}
impl DemoApp {
    pub(super) fn controller(&mut self, ui: &mut egui::Ui, max_width: f32) {
        palette::card().show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 18.;
            ui.spacing_mut().item_spacing.y = 4.;
            ui.horizontal(|ui| {
                self.mode_chip(ui);
                let how = if self.hands.touch_screen {
                    "Hold with as many fingers as you like"
                } else if ui.available_width() > 420. {
                    "Hold to press · right-click to latch · hover to see what a press would do"
                } else {
                    "Hold to press · right-click to latch"
                };
                let how = egui::RichText::new(how).size(12.).color(MUTED);
                ui.add(egui::Label::new(how).truncate());
            });
            let available = ui.available_width();
            let width = available.min(max_width);
            let scale = width / 1000.;
            let (row, _) = ui.allocate_exact_size(vec2(available, 685. * scale), Sense::hover());
            let area = Rect::from_center_size(row.center(), vec2(width, row.height()));
            target(ui, "controller", area);
            let mut diagram = Diagram {
                app: self,
                ui,
                area,
                scale,
            };
            diagram.shell();
            diagram.pads();
            diagram.controls();
            diagram.extras();
            self.draw_countdowns(ui);
            self.draw_effects(ui);
        });
    }
    fn mode_chip(&self, ui: &mut egui::Ui) {
        let mode = self.session.engine.mode();
        let color = palette::mode_color(mode);
        let galley = ui
            .painter()
            .layout_no_wrap(mode.into(), palette::strong(12.), color);
        let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(28., 6.), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 10., color.gamma_multiply(0.14));
        p.circle_filled(rect.left_center() + vec2(11., 0.), 3.5, color);
        p.galley(rect.min + vec2(20., 3.), galley, color);
    }
}
impl Diagram<'_> {
    fn at(&self, x: f32, y: f32) -> egui::Pos2 {
        self.area.min + vec2(x, y) * self.scale
    }
    fn box_at(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_center_size(self.at(x, y), vec2(w, h) * self.scale)
    }
    fn pads(&mut self) {
        let device = self.app.session.engine.layout.controller.as_str();
        let pads: &[(&str, f32, f32, f32, f32)] = match device {
            "dse" => &[("center_trackpad", 500., 175., 135., 0.)],
            "neptune" => &[
                ("left_trackpad", 270., 400., 80., 0.),
                ("right_trackpad", 730., 400., 80., 0.),
            ],
            _ => &[
                ("left_trackpad", 352., 419., 82., 0.12),
                ("right_trackpad", 648., 419., 82., -0.12),
            ],
        };
        if device == "ibex" {
            self.ui.painter().rect_filled(
                self.box_at(500., 420., 520., 228.),
                48. * self.scale,
                Color32::from_rgb(29, 33, 39),
            );
        }
        for &(source, x, y, half, angle) in pads {
            let rect = self.box_at(
                x,
                y,
                half * 2.,
                if source == "center_trackpad" {
                    110.
                } else {
                    half * 2.
                },
            );
            self.app.pad_field(self.ui, source, rect, (angle, true));
        }
    }
}
