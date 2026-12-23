use super::{
    ACCENT, DemoApp, MUTED,
    hands::{Hit, Target},
    names, palette, target,
};
use crate::demo::Gesture;
use eframe::egui::{self, Rect, Sense, vec2};

impl DemoApp {
    pub(super) fn hit(&mut self, ui: &egui::Ui, id: &str, kind: Target, geometry: (Rect, f32)) {
        let (rect, angle) = geometry;
        target(ui, id, rect);
        self.hits.push(Hit {
            target: kind,
            rect,
            angle,
            clip: ui.clip_rect(),
            layer: ui.layer_id(),
        });
    }
    /// What each gesture on this control would do from this moment, found by running it on a copy of the engine.
    pub(super) fn foresee(&self, control: &str, gesture: Gesture) -> String {
        let engine = &self.session.engine;
        let moment = (engine.output.sequence, engine.next_deadline());
        let mut known = self.foreseen.borrow_mut();
        if known.0 != moment {
            *known = (moment, Default::default());
        }
        let key = (control.to_owned(), gesture as u8);
        let found = known.1.entry(key);
        found
            .or_insert_with(|| engine.forecast(control, gesture))
            .clone()
    }
    /// The card that opens over a control: its name, its layer and its gestures.
    pub(super) fn explain(&self, ui: &egui::Ui, control: &str, rect: Rect, help: &str) {
        // A finger that starts on a control plays it, and one that starts beside it scrolls the page.
        let sense = if self.hands.touch_screen {
            Sense::drag()
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, ui.id().with(("card", control)), sense);
        if self.hands.busy() || self.hands.touch_screen {
            return;
        }
        response.on_hover_ui(|ui| {
            ui.set_max_width(270.);
            ui.spacing_mut().item_spacing.y = 4.;
            let name = names::control_name(control.trim_start_matches("explorer:"));
            ui.label(egui::RichText::new(name).font(palette::strong(14.)));
            if control.contains('/') {
                self.gestures(ui, control);
            }
            let help = match names::key_for(control) {
                Some(key) => format!("{help} Key: {key}"),
                None => help.into(),
            };
            ui.label(egui::RichText::new(help).size(11.).color(MUTED));
        });
    }
    fn gestures(&self, ui: &mut egui::Ui, control: &str) {
        let engine = &self.session.engine;
        if let Some(layer) = engine.answering(control) {
            let layer = format!("Answered by {layer}");
            ui.label(egui::RichText::new(layer).size(12.).color(MUTED));
        }
        let ways: &[_] = if engine.held.contains(control) {
            &[
                ("Release", Gesture::Release),
                ("Keep holding", Gesture::Wait),
            ]
        } else {
            &[
                ("Tap", Gesture::Tap),
                ("Hold", Gesture::Hold),
                ("Double tap", Gesture::DoubleTap),
            ]
        };
        egui::Grid::new("gestures").num_columns(2).show(ui, |ui| {
            for (how, gesture) in ways {
                ui.label(egui::RichText::new(*how).size(12.).color(MUTED));
                let what = self.foresee(control, *gesture);
                ui.label(egui::RichText::new(what).font(palette::strong(12.)));
                ui.end_row();
            }
        });
    }
    pub(super) fn pad_controls(&mut self, ui: &mut egui::Ui) {
        for (value, label) in [(false, "Pad touch"), (true, "Pad click")] {
            let r = ui.selectable_label(self.pad_click == value, label);
            let help = "What dragging on a trackpad does. The right mouse button always clicks.";
            let r = r.on_hover_text(help);
            target(ui, if value { "pad-click" } else { "pad-touch" }, r.rect);
            if r.clicked() {
                self.pad_click = value;
            }
        }
    }
    pub(super) fn explorer(&mut self, ui: &mut egui::Ui) {
        let sources: &[&str] = if self.session.engine.layout.controller == "dse" {
            &["center_trackpad"]
        } else {
            &["left_trackpad", "right_trackpad"]
        };
        if ui.available_width() < 600. {
            for source in sources {
                self.explorer_card(ui, source);
            }
        } else {
            ui.columns(sources.len(), |columns| {
                for (ui, source) in columns.iter_mut().zip(sources) {
                    self.explorer_card(ui, source);
                }
            });
        }
    }
    fn explorer_card(&mut self, ui: &mut egui::Ui, source: &str) {
        palette::card().show(ui, |ui| {
            ui.strong(match source {
                "left_trackpad" => "Left trackpad",
                "right_trackpad" => "Right trackpad",
                _ => "Touchpad",
            });
            let size = (ui.available_width() - 8.).min(232.);
            let (area, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), size + 16.), Sense::hover());
            self.pad_field(
                ui,
                source,
                Rect::from_center_size(area.center(), vec2(size, size)),
                (0., false),
            );
            let mode = self.session.engine.effective(source).0;
            let caption = match mode.as_str() {
                "absolute_mouse" => {
                    "Pointer · touch, lift, then touch the top/bottom and circle to scroll."
                }
                "scrollwheel" => "Circular scroll · lift to finish",
                "2dscroll" => "Swipe toward a binding",
                _ => "Touch or click a region to try its binding",
            };
            // Wrap inside a fixed height so changing bindings cannot move pad targets.
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
            let text = ui.painter().layout(
                caption.into(),
                egui::FontId::proportional(12.),
                MUTED,
                r.width(),
            );
            target(
                ui,
                &format!("caption:{source}"),
                Rect::from_min_size(r.min, text.size()),
            );
            ui.painter().with_clip_rect(r).galley(r.min, text, MUTED);
        });
    }
    pub(super) fn analog_details(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Analog controls").show(ui, |ui| {
            ui.add_enabled_ui(self.virtual_input_enabled(), |ui| {
                for (side, source) in ["left_trigger", "right_trigger"].iter().enumerate() {
                    let response =
                        ui.add(
                            egui::Slider::new(&mut self.triggers[side], 0.0..=1.0)
                                .text(if side == 0 { "L2 travel" } else { "R2 travel" }),
                        );
                    target(ui, source, response.rect);
                    if response.changed() {
                        self.session.input(crate::demo::Input::Trigger {
                            source: (*source).into(),
                            value: self.triggers[side],
                        });
                    }
                }
            });
            ui.colored_label(
                ACCENT,
                "Drag the sticks on the gamepad to move them, or use W A S D and the arrow keys.",
            );
        });
    }
}
