//! A trace of the last few seconds: inputs, layers and outputs on one time axis, with what is due next.
use super::{ACCENT, AMBER, BORDER, DemoApp, LAYER, MUTED, TEXT, names, palette, target};
use crate::demo::presentation::{friendly, layer_label};
use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, pos2, vec2};

const PAST_MS: f32 = 2600.;
const AHEAD_MS: f32 = 500.;
const ROW: f32 = 14.;

struct Lane {
    name: String,
    group: u8,
    /// Start and end in engine time; no end while it lasts.
    spans: Vec<(Option<u64>, Option<u64>)>,
    last: u64,
}
impl DemoApp {
    pub(super) fn scope(&self, ui: &mut egui::Ui, height: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        target(ui, "scope", rect);
        let p = ui.painter().with_clip_rect(rect);
        let edge = Stroke::new(1.0_f32, BORDER);
        p.rect(rect, 12., palette::SURFACE, edge, egui::StrokeKind::Inside);
        let gutter = (rect.width() * 0.24).clamp(64., 116.);
        let plot = Rect::from_min_max(rect.min + vec2(gutter, 8.), rect.max - vec2(8., 6.));
        let now = self.session.engine.now;
        let x = |at: f32| {
            let share = (at + PAST_MS) / (PAST_MS + AHEAD_MS);
            plot.left() + plot.width() * share.clamp(0., 1.)
        };
        // Grid lines belong to moments, so they travel with the trace.
        let first = (now as f32 - PAST_MS).max(0.) as u64 / 500 * 500;
        for at in (first..=now).step_by(500) {
            let at = x(at as f32 - now as f32);
            p.line_segment([pos2(at, plot.top()), pos2(at, plot.bottom())], edge);
        }
        let line = Stroke::new(1.0_f32, MUTED);
        p.line_segment([pos2(x(0.), plot.top()), pos2(x(0.), plot.bottom())], line);
        let rows = (plot.height() / ROW) as usize;
        let lanes = self.lanes(rows);
        if lanes.is_empty() {
            let hint = "Inputs, layers and outputs trace here as they happen";
            let at = pos2(rect.center().x, rect.center().y);
            p.text(at, Align2::CENTER_CENTER, hint, palette::text(12.), MUTED);
        }
        for (row, lane) in lanes.iter().enumerate() {
            let y = plot.top() + (row as f32 + 0.5) * ROW;
            let label = Rect::from_min_max(rect.min, pos2(plot.left() - 6., rect.bottom()));
            p.with_clip_rect(label.intersect(rect)).text(
                pos2(rect.left() + 10., y),
                Align2::LEFT_CENTER,
                &lane.name,
                palette::text(11.),
                MUTED,
            );
            let color = [ACCENT, LAYER, TEXT][usize::from(lane.group)];
            for (start, end) in &lane.spans {
                let from = start.map_or(-PAST_MS, |s| s as f32 - now as f32);
                let to = end.map_or(0., |e| e as f32 - now as f32);
                let bar = Rect::from_min_max(
                    pos2(x(from), y - 4.),
                    pos2(x(to).max(x(from) + 2.5), y + 4.),
                );
                let live = if end.is_none() { 1. } else { 0.7 };
                p.rect_filled(bar, 2., color.gamma_multiply(live));
            }
        }
        self.scope_ahead(&p, plot, x(0.));
    }
    fn scope_ahead(&self, p: &egui::Painter, plot: Rect, now_x: f32) {
        let engine = &self.session.engine;
        for timer in engine.countdowns() {
            let ahead = timer.due.saturating_sub(engine.now) as f32 / AHEAD_MS;
            if ahead > 1. {
                continue;
            }
            let color: Color32 = if timer.kind == crate::demo::Wait::Window {
                AMBER
            } else {
                ACCENT
            };
            let at = now_x + (plot.right() - now_x) * ahead;
            let ends = [pos2(at, plot.top()), pos2(at, plot.bottom())];
            let stroke = Stroke::new(1.5_f32, color);
            p.extend(egui::Shape::dashed_line(&ends, stroke, 3., 3.));
        }
    }
    fn lanes(&self, rows: usize) -> Vec<Lane> {
        let engine = &self.session.engine;
        let oldest = engine.now.saturating_sub(PAST_MS as u64);
        let mut lanes: Vec<Lane> = vec![];
        // The pad's own touch already has a lane; its sensor switch follows it exactly.
        let sensor = |e: &&crate::demo::Event| !e.detail.ends_with("_trackpad_touch");
        for event in engine.output.events.iter().filter(sensor) {
            let (group, opens, closes) = match event.kind.as_str() {
                "press" => (0, true, false),
                "release" => (0, false, true),
                "add" => (1, true, false),
                "remove" => (1, false, true),
                "down" | "carry" => (2, true, false),
                "up" => (2, false, true),
                "tap" => (2, true, true),
                _ => continue,
            };
            let name = match group {
                0 => names::control_name(&event.detail),
                1 => layer_label(&event.detail),
                _ => friendly(&event.detail),
            };
            let found = lanes
                .iter()
                .position(|l| l.group == group && l.name == name);
            let index = found.unwrap_or_else(|| {
                let (spans, last) = (vec![], 0);
                lanes.push(Lane {
                    name,
                    group,
                    spans,
                    last,
                });
                lanes.len() - 1
            });
            let lane = &mut lanes[index];
            lane.last = event.at;
            let open = lane.spans.last().is_some_and(|s| s.1.is_none());
            if opens && !open {
                lane.spans.push((Some(event.at), None));
            } else if closes && !open {
                lane.spans.push((None, None));
            }
            if closes && let Some(span) = lane.spans.last_mut() {
                span.1 = Some(event.at);
            }
        }
        for lane in &mut lanes {
            lane.spans.retain(|s| s.1.is_none_or(|end| end >= oldest));
        }
        lanes.retain(|l| !l.spans.is_empty());
        // Keep the newest when there isn't room, then read inputs, layers, outputs from top to bottom.
        let live = |l: &Lane| l.spans.last().is_some_and(|s| s.1.is_none());
        lanes.sort_by_key(|l| std::cmp::Reverse((live(l), l.last)));
        lanes.truncate(rows);
        lanes.sort_by_key(|l| l.group);
        lanes
    }
}
