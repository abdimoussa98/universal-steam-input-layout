use super::{
    effects::Effects,
    hands::{Hands, Hit},
    palette,
};
use crate::{
    demo::{Catalog, Layout, Session},
    ui::Backend,
};
use eframe::egui;
use std::{cell::RefCell, collections::BTreeMap};

/// Forecasts already made for one moment of the engine, by control and gesture.
type Foreseen = ((u64, Option<u64>), BTreeMap<(String, u8), String>);
/// From this width the layer stack and the outputs stand beside the controller.
const WIDE: f32 = 1180.;

pub struct DemoApp {
    pub(super) backend: Box<dyn Backend>,
    pub(super) catalog: Catalog,
    pub(super) selection: usize,
    pub(super) session: Session,
    pub(super) source: Option<String>,
    pub(super) physical: Option<crate::core::InputFrame>,
    pub(super) hits: Vec<Hit>,
    pub(super) hands: Hands,
    pub(super) effects: Effects,
    pub(super) foreseen: RefCell<Foreseen>,
    pub(super) recipe: Option<usize>,
    pub(super) key_hints: bool,
    pub(super) pad_click: bool,
    pub(super) fine_motion: bool,
    pub(super) gyro_options: bool,
    pub(super) sound: bool,
    pub(super) feedback_seen: u64,
    pub(super) roll: f32,
    pub(super) inspector: bool,
    pub(super) triggers: [f64; 2],
    was_focused: bool,
    epoch: u64,
    pub(super) gyro_bias: [i32; 3],
}
impl DemoApp {
    pub fn new(cc: &eframe::CreationContext<'_>, backend: Box<dyn Backend>) -> Self {
        let catalog = Layout::catalog().expect("validated executable catalog");
        let source = backend.data().remote.then(|| "companion".into());
        palette::apply(&cc.egui_ctx);
        Self {
            session: Session::new(catalog[0].clone()),
            catalog,
            backend,
            selection: 0,
            source,
            physical: None,
            hits: vec![],
            hands: Hands::default(),
            effects: Effects::default(),
            foreseen: RefCell::default(),
            recipe: None,
            key_hints: true,
            pad_click: false,
            fine_motion: false,
            gyro_options: false,
            sound: false,
            feedback_seen: 0,
            roll: 0.,
            inspector: false,
            triggers: [0.; 2],
            was_focused: true,
            epoch: 0,
            gyro_bias: [0; 3],
        }
    }
    pub(super) fn reset(&mut self) {
        self.cancel_sound();
        self.session.reset();
        self.hands.clear();
        self.recipe = None;
        self.triggers = [0.; 2];
        self.physical = None;
        self.roll = 0.;
        self.feedback_seen = 0;
    }
    pub(super) fn virtual_input_enabled(&self) -> bool {
        self.source.is_none() && !self.session.paused && !self.session.replaying
    }
    pub(super) fn select_layout(&mut self, index: usize) {
        self.selection = index;
        self.session = Session::new(self.catalog[index].clone());
        self.reset();
    }
    fn body(&mut self, ctx: &egui::Context) {
        let wide = ctx.screen_rect().width() >= WIDE;
        if wide {
            self.side_panes(ctx);
        }
        let frame = egui::Frame::new()
            .fill(palette::BACKGROUND)
            .inner_margin(egui::Margin::symmetric(10, 8));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            // Measure before scrolling: scrolling and output must not resize hit targets.
            let below = if wide { 192. } else { 260. };
            let height = ui.available_height() - below;
            let diagram_width = (height / 0.685).clamp(420., 1100.);
            let spare = height - diagram_width.min(ui.available_width() - 24.) * 0.685;
            let scope = 120. + spare.clamp(0., 200.);
            // On a touch screen the page scrolls from anywhere that isn't a control.
            egui::ScrollArea::vertical()
                .drag_to_scroll(self.hands.touch_screen && !self.hands.busy())
                .id_salt("viewer-content")
                .show(ui, |ui| self.sections(ui, (diagram_width, scope), wide));
        });
    }
    fn side_panes(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::new()
            .fill(palette::BACKGROUND)
            .inner_margin(egui::Margin::symmetric(12, 10));
        egui::SidePanel::left("demo.layers")
            .exact_width(228.)
            .resizable(false)
            .show_separator_line(false)
            .frame(frame)
            .show(ctx, |ui| {
                egui::TopBottomPanel::bottom("demo.recipes")
                    .show_separator_line(false)
                    .frame(egui::Frame::new())
                    .show_inside(ui, |ui| self.recipes_view(ui));
                egui::ScrollArea::vertical()
                    .id_salt("layers-pane")
                    .show(ui, |ui| self.layers_pane(ui));
            });
        egui::SidePanel::right("demo.outputs")
            .exact_width(296.)
            .resizable(false)
            .show_separator_line(false)
            .frame(frame)
            .show(ctx, |ui| self.output_pane(ui));
    }
    fn sections(&mut self, ui: &mut egui::Ui, (diagram_width, scope): (f32, f32), wide: bool) {
        self.controller(ui, diagram_width);
        if wide {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(372.);
                    self.gyro_panel(ui);
                });
                self.scope(ui, scope);
            });
        } else {
            self.gyro_panel(ui);
            self.output_preview(ui);
            self.scope(ui, 120.);
            egui::CollapsingHeader::new("Layers and timers")
                .default_open(true)
                .show(ui, |ui| self.layers_pane(ui));
            self.recipes_view(ui);
            egui::CollapsingHeader::new("Keyboard and mouse").show(ui, |ui| {
                self.keyboard(ui);
                self.gamepad_view(ui);
                self.mouse_view(ui);
            });
        }
        let pads = egui::CollapsingHeader::new("Trackpad detail").show(ui, |ui| self.explorer(ui));
        super::target(ui, "trackpad-detail", pads.header_response.rect);
        self.analog_details(ui);
        self.details(ui);
    }
    fn diagnostics(&self, ctx: &egui::Context) {
        let targets =
            ctx.data(|d| d.get_temp::<BTreeMap<String, [f32; 4]>>(egui::Id::new("demo.targets")));
        let snapshot = serde_json::json!({"demo":self.session.engine.snapshot(), "targets":targets,
            "scale":self.session.scale,"paused":self.session.paused,"replaying":self.session.replaying,
            "timeline":ctx.data(|d| d.get_temp::<serde_json::Value>(egui::Id::new("demo.timeline.state"))),
            "output_preview":ctx.data(|d| d.get_temp::<[String; 2]>(egui::Id::new("demo.output-preview"))),
            "binding_labels":ctx.data(|d| d.get_temp::<BTreeMap<String, String>>(egui::Id::new("demo.binding-labels"))),
            "gyro_meter":ctx.data(|d| d.get_temp::<serde_json::Value>(egui::Id::new("demo.gyro-meter"))),
            "source":self.source,"sound":self.sound,"fine_motion":self.fine_motion,"recipe":self.recipe,"key_hints":self.key_hints,"recorded":self.session.recording.len()});
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("keybind.demo"), snapshot));
    }
}
impl eframe::App for DemoApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let focused = ctx.input(|i| i.focused) && !self.backend.input_blocked();
        let epoch = self.backend.input_epoch();
        if (self.was_focused && !focused) || self.epoch != epoch {
            self.reset();
        }
        self.epoch = epoch;
        self.was_focused = focused;
        if focused {
            self.sample_hardware();
        } else {
            self.backend.input_samples();
        }
        let now = ctx.input(|i| i.time);
        self.session.tick(now * 1000.);
        self.collect_effects(now);
        self.hits.clear();
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("demo.targets"),
                BTreeMap::<String, [f32; 4]>::new(),
            );
            d.insert_temp(
                egui::Id::new("demo.binding-labels"),
                BTreeMap::<String, String>::new(),
            );
        });
        self.toolbar(ctx);
        self.timeline(ctx);
        self.body(ctx);
        if focused && self.source.is_none() {
            self.hands(ctx);
        }
        self.play_feedback();
        self.diagnostics(ctx);
        // Nothing moves by itself at rest, so an idle page can leave the processor alone.
        let still = self.source.is_none()
            && !self.effects.active()
            && !self.hands.busy()
            && self.session.engine.resting()
            && !self.session.replaying;
        let wait = if still { 120 } else { 16 };
        ctx.request_repaint_after(std::time::Duration::from_millis(wait));
    }
}
