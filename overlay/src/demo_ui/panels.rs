use super::{DemoApp, MUTED};
use eframe::egui;

impl DemoApp {
    pub(super) fn details(&self, ui: &mut egui::Ui) {
        if !self.inspector {
            return;
        }
        let layout = &self.session.engine.layout;
        ui.separator();
        ui.heading("Layout details");
        ui.label(format!("{} · {}", layout.tag, layout.sha256));
        for line in [
            "Buttons, layers, delays and chords run exactly as the repository's press simulator runs them. Stick, pad and gyro motion is a browser model: Steam doesn't publish its transfer functions, and haptics can't be felt here.",
            "Cursor Gyro: hold Select, click and release RS, then release Select. On Ibex and Neptune, hold RS touch to move.",
            "Right pad scroll: touch and lift, touch the top or bottom inside the window, then circle.",
        ] {
            ui.label(egui::RichText::new(line).color(MUTED));
        }
        egui::CollapsingHeader::new("Construct coverage").show(ui, |ui| {
            for entry in &layout.coverage {
                let field = |name: &str| entry[name].as_str().unwrap_or("").to_owned();
                let (category, name, status) = (field("category"), field("name"), field("status"));
                ui.label(format!("{category} · {name} · {status}"))
                    .on_hover_text(field("reason"));
            }
        });
    }
}
