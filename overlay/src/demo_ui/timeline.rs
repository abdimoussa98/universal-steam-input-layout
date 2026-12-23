//! The lifecycle rail: where a gesture is, how long it has, and what each way on from here would do.
use super::{ACCENT, AMBER, BORDER, DemoApp, LAYER, MUTED, TEXT, palette, target};
use crate::demo::{
    Gesture,
    presentation::{Lifecycle, LifecyclePhase},
};
use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, pos2, vec2};

pub(super) const HEIGHT: f32 = 76.;

impl DemoApp {
    pub(super) fn timeline(&self, ctx: &egui::Context) {
        let frame = egui::Frame::new()
            .fill(palette::SURFACE)
            .inner_margin(egui::Margin::symmetric(10, 0));
        egui::TopBottomPanel::top("demo.timeline")
            .exact_height(HEIGHT)
            .frame(frame)
            .show(ctx, |ui| {
                let width = ui.available_width().min(1100.);
                let size = vec2(ui.available_width(), HEIGHT - 4.);
                let (row, _) = ui.allocate_exact_size(size, Sense::hover());
                let rect = Rect::from_center_size(row.center(), vec2(width, row.height()));
                target(ui, "timeline", rect);
                let state = self.session.engine.lifecycle();
                let state = state.map(|l| self.rail(ui, rect, &l));
                let state = state.unwrap_or_else(|| {
                    track(ui, rect);
                    serde_json::json!({"active":false,"text":"","progress":0.,"remaining_ms":null})
                });
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("demo.timeline.state"), state));
            });
    }
    fn rail(&self, ui: &egui::Ui, rect: Rect, lifecycle: &Lifecycle) -> serde_json::Value {
        let now = self.session.engine.now;
        let remaining = lifecycle.remaining(now, self.session.scale);
        let progress = lifecycle.progress(now);
        let window = lifecycle.phase == LifecyclePhase::ReleaseWindow;
        let color = if window { AMBER } else { ACCENT };
        let label = lifecycle.phase.label();
        let status = remaining.map_or_else(|| label.into(), |ms| format!("{label} · {ms} ms"));
        let p = ui.painter();
        let line = rect.top() + 15.;
        let painted = p.text(
            pos2(rect.right(), line),
            Align2::RIGHT_CENTER,
            &status,
            palette::strong(13.),
            color,
        );
        let end = (painted.left() - 16.).max(rect.left());
        p.with_clip_rect(Rect::from_min_max(rect.min, pos2(end, rect.bottom())))
            .text(
                pos2(rect.left(), line),
                Align2::LEFT_CENTER,
                &lifecycle.summary,
                palette::strong(16.),
                TEXT,
            );
        let rail = track(ui, rect);
        let filled = Rect::from_min_size(rail.min, vec2(rail.width() * progress, rail.height()));
        p.rect_filled(filled.expand(2.), 5., color.gamma_multiply(0.2));
        p.rect_filled(filled, 3., color);
        if remaining.is_some() {
            p.circle_filled(filled.right_center(), 5., TEXT);
        }
        if let Some((output, due)) = lifecycle.output_at.zip(lifecycle.deadline) {
            let total = due.saturating_sub(lifecycle.started).max(1) as f32;
            let at = output.saturating_sub(lifecycle.started) as f32 / total;
            let x = rail.left() + rail.width() * at.clamp(0., 1.);
            p.line_segment(
                [pos2(x, rail.top() - 3.), pos2(x, rail.bottom() + 3.)],
                Stroke::new(2.0_f32, TEXT),
            );
        }
        let next = self.ways_on(lifecycle);
        chips(ui, rect, &next, color);
        let next: Vec<_> = next.iter().map(|(how, what)| [*how, what]).collect();
        serde_json::json!({"active":true,"text":format!("{} · {status}",lifecycle.summary),
            "progress":progress,"remaining_ms":remaining,"phase":lifecycle.phase,
            "owners":lifecycle.owners,"next":next})
    }
    /// Each continuation, run ahead on a copy of the engine.
    fn ways_on(&self, lifecycle: &Lifecycle) -> Vec<(&'static str, String)> {
        let engine = &self.session.engine;
        // The control pressed last leads a combination.
        let pressed = |control: &str| {
            let mut events = engine.output.events.iter().rev();
            events
                .find(|e| e.kind == "press" && e.detail == control)
                .map_or(0, |e| e.sequence)
        };
        let Some(owner) = lifecycle.owners.iter().max_by_key(|c| pressed(c)) else {
            return vec![];
        };
        let ways: &[(&'static str, Gesture)] = match lifecycle.phase {
            LifecyclePhase::ReleaseWindow => &[
                ("Tap again", Gesture::Tap),
                ("Press and hold", Gesture::Hold),
                ("Wait", Gesture::Wait),
            ],
            LifecyclePhase::InitialHold | LifecyclePhase::SecondHold => &[
                ("Release now", Gesture::Release),
                ("Keep holding", Gesture::Wait),
            ],
            _ => &[("Release", Gesture::Release)],
        };
        ways.iter()
            .map(|(how, gesture)| (*how, self.foresee(owner, *gesture)))
            .collect()
    }
}
fn track(ui: &egui::Ui, rect: Rect) -> Rect {
    let rail = Rect::from_min_size(rect.min + vec2(0., 30.), vec2(rect.width(), 6.));
    ui.painter().rect_filled(rail, 3., BORDER);
    rail
}
fn chips(ui: &egui::Ui, rect: Rect, ways: &[(&str, String)], color: Color32) {
    let mut x = rect.left();
    let y = rect.top() + 56.;
    for (how, what) in ways {
        let p = ui.painter().with_clip_rect(rect);
        let quiet = matches!(what.as_str(), "Nothing" | "Layers close");
        let ink = if quiet { MUTED } else { TEXT };
        let first = p.layout_no_wrap((*how).into(), palette::text(12.), MUTED);
        let second = p.layout_no_wrap(what.clone(), palette::strong(12.), ink);
        let width = first.size().x + second.size().x + 25.;
        if x > rect.left() && x + width > rect.right() {
            return;
        }
        let chip = Rect::from_min_size(pos2(x, y - 11.), vec2(width, 22.));
        let edge = if quiet {
            BORDER
        } else {
            palette::mix(BORDER, color, 0.5)
        };
        p.rect(
            chip,
            11.,
            palette::RAISED,
            Stroke::new(1.0_f32, edge),
            egui::StrokeKind::Inside,
        );
        let split = x + first.size().x + 16.;
        p.galley(pos2(x + 9., y - first.size().y / 2.), first, MUTED);
        p.galley(pos2(split, y - second.size().y / 2.), second, LAYER);
        x += width + 8.;
    }
}
