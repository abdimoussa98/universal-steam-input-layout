//! Browser-first, interactive playground for the executable layout.
mod app;
mod controller;
mod controls;
mod effects;
mod gyro;
mod hands;
mod hardware;
mod keyboard;
mod layers;
mod names;
mod output;
mod pads;
mod palette;
mod panels;
mod scope;
mod timeline;
mod toolbar;

pub use app::DemoApp;
use eframe::egui;
use palette::{ACCENT, AMBER, BORDER, DANGER, EDGE, LAYER, MUTED, RAISED, SURFACE, TEXT, WELL};

impl DemoApp {
    fn binding_label(&self, ui: &egui::Ui, control: &str) -> String {
        let label = self.session.engine.display_label(control);
        ui.ctx().data_mut(|data| {
            data.get_temp_mut_or_default::<std::collections::BTreeMap<String, String>>(
                egui::Id::new("demo.binding-labels"),
            )
            .insert(control.into(), label.clone());
        });
        label
    }
}

fn target(ui: &egui::Ui, id: &str, rect: egui::Rect) {
    ui.ctx().data_mut(|data| {
        let targets = data.get_temp_mut_or_default::<std::collections::BTreeMap<String, [f32; 4]>>(
            egui::Id::new("demo.targets"),
        );
        targets.insert(
            id.into(),
            [
                rect.center().x,
                rect.center().y,
                rect.width(),
                rect.height(),
            ],
        );
    });
}
