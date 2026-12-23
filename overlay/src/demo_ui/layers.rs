//! The left pane: the live layer stack, every running timer, and gestures to watch.
use super::{
    ACCENT, AMBER, BORDER, DemoApp, LAYER, MUTED, RAISED, SURFACE, TEXT, names, palette, target,
};
use crate::demo::{Countdown, Wait, presentation::layer_label};
use eframe::egui::{self, Align2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

const ROW: f32 = 28.;

impl DemoApp {
    pub(super) fn layers_pane(&mut self, ui: &mut egui::Ui) {
        self.stack_view(ui);
        ui.add_space(6.);
        self.timers_view(ui);
    }
    /// Top of the stack first, as Steam resolves it: the first layer that binds a control answers it.
    fn stack_view(&self, ui: &mut egui::Ui) {
        let engine = &self.session.engine;
        palette::caption(ui, "Active layers");
        let countdowns = engine.countdowns();
        let titles = engine.stack_titles();
        ui.spacing_mut().item_spacing.y = 4.;
        for (index, title) in titles.iter().enumerate().rev() {
            let timer = countdowns
                .iter()
                .filter(|c| c.layer == *title)
                .max_by_key(|c| (c.kind == Wait::Window, c.due));
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
            self.layer_row(ui, rect, (index, title), timer);
            response.on_hover_text(if index == 0 {
                "Base is always active. A layer above it answers only the controls it binds.".into()
            } else {
                format!("{title}\nLayer {index} of {} above Base", titles.len() - 1)
            });
        }
    }
    fn layer_row(
        &self,
        ui: &egui::Ui,
        rect: Rect,
        (index, title): (usize, &str),
        timer: Option<&Countdown>,
    ) {
        let engine = &self.session.engine;
        let fresh = self.effects.layer_age(title);
        let base = index == 0;
        let color = match title {
            "Gyro" | "Steering" | "Cursor Gyro" | "Menu Keys" | "Gamepad" => {
                palette::mode_color(title)
            }
            _ if base => ACCENT,
            _ => LAYER,
        };
        let p = ui.painter();
        let fill = palette::mix(SURFACE, color, 0.10 + 0.35 * fresh);
        let edge = palette::mix(BORDER, color, 0.25 + 0.6 * fresh);
        let rect = rect.translate(vec2(-14. * fresh * fresh, 0.));
        p.rect(
            rect,
            8.,
            fill,
            Stroke::new(1.0_f32, edge),
            StrokeKind::Inside,
        );
        p.circle_filled(rect.left_center() + vec2(13., 0.), 3.5, color);
        let (owner, name) = title.rsplit_once(": ").unwrap_or(("", title));
        let tag = p.layout_no_wrap(owner.into(), palette::text(11.), MUTED);
        let tag_at = pos2(
            rect.right() - 9. - tag.size().x,
            rect.center().y - tag.size().y / 2.,
        );
        let text = Rect::from_min_max(rect.min, pos2(tag_at.x - 4., rect.bottom()));
        p.with_clip_rect(text).text(
            rect.left_center() + vec2(24., 0.),
            Align2::LEFT_CENTER,
            layer_label(name),
            palette::strong(13.),
            TEXT,
        );
        p.galley(tag_at, tag, MUTED);
        if let Some(timer) = timer {
            let color = kind_color(timer.kind);
            let left = 1. - timer.progress(engine.now);
            let width = (rect.width() - 16.) * left;
            p.rect_filled(
                Rect::from_min_size(rect.left_bottom() + vec2(8., -3.5), vec2(width, 2.)),
                1.,
                color,
            );
        }
    }
    fn timers_view(&self, ui: &mut egui::Ui) {
        let engine = &self.session.engine;
        palette::caption(ui, "Timers");
        let countdowns = engine.countdowns();
        if countdowns.is_empty() {
            let idle = "None running. Holds, release windows and ramps show here.";
            ui.label(egui::RichText::new(idle).size(12.).color(MUTED));
        }
        for timer in countdowns.iter().take(6) {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::hover());
            self.timer_row(ui, rect, timer);
        }
    }
    fn timer_row(&self, ui: &egui::Ui, rect: Rect, timer: &Countdown) {
        let p = ui.painter().with_clip_rect(rect);
        let color = kind_color(timer.kind);
        let names: Vec<_> = timer
            .controls
            .iter()
            .map(|c| names::control_name(c))
            .collect();
        let what = match timer.kind {
            Wait::Hold => "hold",
            Wait::Window => "window",
            Wait::Setup => "",
        };
        let who = if names.is_empty() {
            layer_label(&timer.layer)
        } else {
            format!("{} {what}", names.join(" + "))
        };
        let left = timer.due.saturating_sub(self.session.engine.now);
        let left = left * u64::from(self.session.scale);
        let top = rect.top() + 8.;
        let (start, end) = (rect.left() + 2., rect.right() - 2.);
        p.text(
            pos2(start, top),
            Align2::LEFT_CENTER,
            who,
            palette::strong(12.),
            TEXT,
        );
        let ms = format!("{left} ms");
        p.text(
            pos2(end, top),
            Align2::RIGHT_CENTER,
            ms,
            palette::strong(12.),
            color,
        );
        p.text(
            pos2(start, top + 15.),
            Align2::LEFT_CENTER,
            &timer.outcome,
            palette::text(11.),
            MUTED,
        );
        let rail = Rect::from_min_max(
            pos2(start, rect.bottom() - 7.),
            pos2(end, rect.bottom() - 4.),
        );
        p.rect_filled(rail, 1.5, BORDER);
        let done = timer.progress(self.session.engine.now);
        let filled = Rect::from_min_size(rail.min, vec2(rail.width() * done, rail.height()));
        p.rect_filled(filled, 1.5, color);
    }
    /// Gestures the playground performs by itself, slowly enough to follow.
    pub(super) fn recipes_view(&mut self, ui: &mut egui::Ui) {
        palette::caption(ui, "Watch a gesture");
        ui.spacing_mut().item_spacing = vec2(6., 6.);
        ui.spacing_mut().button_padding = vec2(9., 5.);
        let mut chosen = None;
        let recipes = self.session.engine.layout.recipes();
        ui.horizontal_wrapped(|ui| {
            for (index, recipe) in recipes.iter().enumerate() {
                let current = self.recipe == Some(index);
                let label = egui::RichText::new(recipe.name).size(12.);
                let fill = if current {
                    palette::mix(RAISED, ACCENT, 0.3)
                } else {
                    RAISED
                };
                let button = ui.add(egui::Button::new(label).fill(fill));
                target(ui, &format!("recipe:{index}"), button.rect);
                if button.on_hover_text(&recipe.how).clicked() {
                    chosen = Some(index);
                }
            }
        });
        let how = self.recipe.and_then(|index| recipes.get(index));
        let how = how.map_or("Plays at the speed set above.", |r| r.how.as_str());
        ui.label(egui::RichText::new(how).size(12.).color(MUTED));
        if let Some(index) = chosen {
            self.perform(index);
        }
    }
    fn perform(&mut self, index: usize) {
        let Some(recipe) = self.session.engine.layout.recipes().into_iter().nth(index) else {
            return;
        };
        let scale = self.session.scale;
        self.reset();
        self.session.play(recipe.steps, recipe.end);
        self.session.scale = scale;
        self.recipe = Some(index);
    }
}
fn kind_color(kind: Wait) -> egui::Color32 {
    match kind {
        Wait::Hold => ACCENT,
        Wait::Window => AMBER,
        Wait::Setup => LAYER,
    }
}
