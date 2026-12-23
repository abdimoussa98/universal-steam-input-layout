use super::{DemoApp, palette, target};
use crate::ui::Command;
use eframe::egui;

/// Start a new row when what comes next won't fit. Combo boxes and sliders don't wrap by themselves.
fn room_for(ui: &mut egui::Ui, width: f32) {
    if ui.available_size_before_wrap().x < width {
        ui.end_row();
    }
}
impl DemoApp {
    pub(super) fn toolbar(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::new()
            .fill(palette::BACKGROUND)
            .inner_margin(egui::Margin::symmetric(12, 7));
        egui::TopBottomPanel::top("demo.header")
            .frame(frame)
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6., 6.);
                ui.spacing_mut().button_padding = egui::vec2(10., 5.);
                ui.spacing_mut().interact_size.y = 28.;
                ui.horizontal_wrapped(|ui| {
                    self.layout_controls(ui);
                    self.playback_controls(ui);
                    self.pad_controls(ui);
                    self.source_selector(ui);
                    self.switches(ui);
                });
            });
    }
    fn layout_controls(&mut self, ui: &mut egui::Ui) {
        if ui.ctx().screen_rect().width() >= 640. {
            let title = egui::RichText::new("Layout playground").font(palette::strong(17.));
            ui.label(title);
            ui.add_space(4.);
        }
        let mut index = self.selection;
        let response = egui::ComboBox::from_id_salt("demo.layout")
            .width(166.)
            .truncate()
            .height(300.)
            .selected_text(self.catalog[index].label())
            .show_ui(ui, |ui| {
                for (i, l) in self.catalog.iter().enumerate() {
                    let r = ui.selectable_value(&mut index, i, l.label());
                    target(ui, &format!("layout:{i}"), r.rect);
                }
            });
        target(ui, "layout", response.response.rect);
        if index != self.selection {
            self.select_layout(index);
        }
        let downloads = ui.button("Download");
        target(ui, "downloads", downloads.rect);
        if downloads.clicked() {
            self.backend.command(Command::DownloadLayouts);
        }
    }
    fn switches(&mut self, ui: &mut egui::Ui) {
        let sound = ui.checkbox(&mut self.sound, "Sound");
        target(ui, "sound", sound.rect);
        if sound.changed() {
            self.enable_sound();
        }
        let keys = ui.checkbox(&mut self.key_hints, "Keys");
        target(ui, "key-hints", keys.rect);
        keys.on_hover_text("Show which computer key plays each control.");
        let details = ui.checkbox(&mut self.inspector, "Details");
        target(ui, "details", details.rect);
    }
    fn playback_controls(&mut self, ui: &mut egui::Ui) {
        self.speed_slider(ui);
        let pause = ui.button(if self.session.paused {
            "Resume"
        } else {
            "Pause"
        });
        target(ui, "pause", pause.rect);
        if pause.clicked() {
            self.session.paused = !self.session.paused;
            self.cancel_sound();
        }
        let reset = ui.button("Reset");
        target(ui, "reset", reset.rect);
        if reset.clicked() {
            self.reset();
        }
        let more = ui.menu_button("More", |ui| self.extra_playback(ui));
        target(ui, "playback-options", more.response.rect);
    }
    fn speed_slider(&mut self, ui: &mut egui::Ui) {
        room_for(ui, 280.);
        ui.horizontal(|ui| {
            ui.label("Slow motion");
            ui.spacing_mut().slider_width = 84.;
            let r = ui
                .add(egui::Slider::new(&mut self.session.scale, 1..=10).show_value(false))
                .on_hover_text("Drag to stretch gesture timing from normal speed to 10× longer.");
            target(ui, "speed-slider", r.rect);
            let radius = r.rect.height() / 2.5;
            for value in 1..=10 {
                let x = r.rect.left()
                    + radius
                    + (r.rect.width() - 2. * radius) * (value - 1) as f32 / 9.;
                target(
                    ui,
                    &format!("speed:{value}"),
                    egui::Rect::from_center_size(
                        egui::pos2(x, r.rect.center().y),
                        egui::vec2(1., 1.),
                    ),
                );
            }
            ui.add_sized(
                [62., 20.],
                egui::Label::new(if self.session.scale == 1 {
                    "Normal".into()
                } else {
                    format!("{}× slower", self.session.scale)
                }),
            );
        });
    }
    fn extra_playback(&mut self, ui: &mut egui::Ui) {
        let step = ui.button("Next event");
        target(ui, "step", step.rect);
        if step.clicked() {
            self.session.step();
            ui.close_menu();
        }
        let replay = ui.add_enabled(
            !self.session.recording.is_empty(),
            egui::Button::new("Replay"),
        );
        target(ui, "replay", replay.rect);
        if replay.clicked() {
            self.cancel_sound();
            self.session.replay();
            self.feedback_seen = 0;
            self.hands.clear();
            ui.close_menu();
        }
    }
    fn source_selector(&mut self, ui: &mut egui::Ui) {
        let data = self.backend.data();
        let before = self.source.clone();
        let name = self
            .source
            .as_ref()
            .and_then(|id| data.settings.devices.iter().find(|d| &d.id == id))
            .map(|d| d.name.as_str())
            .unwrap_or(if self.source.as_deref() == Some("companion") {
                "Companion (sampled input)"
            } else {
                "Mouse"
            });
        room_for(ui, 130.);
        let selector = egui::ComboBox::from_id_salt("demo.input")
            .width(84.)
            .truncate()
            .selected_text(name)
            .show_ui(ui, |ui| {
                let response = ui.selectable_value(&mut self.source, None, "Mouse");
                target(ui, "source:mouse", response.rect);
                if data.remote {
                    ui.selectable_value(
                        &mut self.source,
                        Some("companion".into()),
                        "Companion (sampled input)",
                    );
                }
                for device in data.settings.devices.iter().filter(|d| d.standard) {
                    let response = ui.selectable_value(
                        &mut self.source,
                        Some(device.id.clone()),
                        &device.name,
                    );
                    target(ui, &format!("source:{}", device.id), response.rect);
                }
            });
        target(ui, "source", selector.response.rect);
        if self.source != before {
            self.reset();
            self.gyro_bias = [0; 3];
            self.backend.command(Command::Select(self.source.clone()));
        }
        self.connect_button(ui, data.browser_connection);
    }
    fn connect_button(
        &mut self,
        ui: &mut egui::Ui,
        connection: Option<crate::ui::BrowserConnection>,
    ) {
        if let Some(connection) = connection {
            let r = ui.add_enabled(
                connection.available && !connection.busy,
                egui::Button::new(if connection.connected {
                    "Disconnect"
                } else if ui.ctx().screen_rect().width() >= 1440. {
                    "Connect controller"
                } else {
                    "Connect"
                }),
            );
            target(ui, "connect", r.rect);
            if r.clicked() {
                self.backend.command(if connection.connected {
                    Command::DisconnectController
                } else {
                    Command::ConnectController
                });
            }
            r.on_hover_text(connection.message);
        }
    }
}
