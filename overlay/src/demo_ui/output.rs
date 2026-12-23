//! The right pane: what the layout sends to the computer.
use super::{
    ACCENT, AMBER, BORDER, DANGER, DemoApp, LAYER, MUTED, SURFACE, TEXT, WELL, names, palette,
    target,
};
use crate::demo::presentation::{friendly, layer_label};
use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

impl DemoApp {
    pub(super) fn output_pane(&self, ui: &mut egui::Ui) {
        self.output_preview(ui);
        self.keyboard(ui);
        if self.session.engine.mode() == "Gamepad" {
            self.gamepad_view(ui);
        }
        self.mouse_view(ui);
        self.typed(ui);
        self.feed(ui);
    }
    /// The one-glance summary, which also stands alone on small screens.
    pub(super) fn output_preview(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.), Sense::hover());
        target(ui, "output-preview", rect);
        let edge = Stroke::new(1.0_f32, BORDER);
        ui.painter()
            .rect(rect, 12., SURFACE, edge, StrokeKind::Inside);
        let lines = self.output_lines();
        for (i, line) in lines.iter().enumerate() {
            let at = rect.min + vec2(12., 8. + i as f32 * 22.);
            let row = Rect::from_min_size(at, vec2((rect.width() - 24.).max(1.), 20.));
            preview_line(ui, row, i, line);
        }
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("demo.output-preview"), lines));
    }
    fn output_lines(&self) -> [String; 2] {
        let output = &self.session.engine.output;
        let tail: Vec<char> = output.text.chars().rev().take(32).collect();
        let typed: String = tail
            .into_iter()
            .rev()
            .map(|c| if c == '\n' { '↵' } else { c })
            .collect();
        let held: Vec<_> = output.down.iter().map(|s| friendly(s)).collect();
        let last = output
            .events
            .iter()
            .rev()
            .find(|e| matches!(e.kind.as_str(), "down" | "tap"))
            .map_or_else(|| "—".into(), |e| friendly(&e.detail));
        let keys = if !held.is_empty() {
            format!("Held: {}", held.join(" + "))
        } else if !typed.is_empty() {
            format!("Typed: {typed} · Last: {last}")
        } else {
            format!("Last input: {last}")
        };
        let [x, y] = output.pointer;
        [
            keys,
            format!("Pointer {x:+.0}, {y:+.0} · Scroll {:+}", output.wheel),
        ]
    }
    fn typed(&self, ui: &mut egui::Ui) {
        let text = &self.session.engine.output.text;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, 10., WELL);
        let (shown, color) = if text.is_empty() {
            ("Keys the layout types appear here", MUTED)
        } else {
            (text.as_str(), TEXT)
        };
        let font = egui::FontId::monospace(12.);
        let galley = p.layout(shown.into(), font, color, rect.width() - 20.);
        // Follow the end of the text, as an editor does.
        let over = (galley.size().y + 14. - rect.height()).max(0.);
        p.galley(rect.min + vec2(10., 8. - over), galley, color);
    }
    /// Every event with the control that caused it, newest first.
    pub(super) fn feed(&self, ui: &mut egui::Ui) {
        palette::caption(ui, "Events");
        let output = &self.session.engine.output;
        if let Some(error) = &self.session.engine.error {
            ui.colored_label(DANGER, error);
        }
        let shown = |e: &crate::demo::Event| {
            !matches!(e.kind.as_str(), "carry" | "pointer" | "gyro_tick")
                && !e.detail.ends_with("_trackpad_touch")
        };
        let rows: Vec<_> = output
            .events
            .iter()
            .rev()
            .filter(|e| shown(e))
            .take(120)
            .collect();
        egui::ScrollArea::vertical()
            .id_salt("event-feed")
            .auto_shrink([false, true])
            .show_rows(ui, 18., rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.;
                for event in &rows[range] {
                    event_row(ui, event);
                }
            });
    }
}
fn event_row(ui: &mut egui::Ui, event: &crate::demo::Event) {
    let (verb, detail, color): (&str, String, Color32) = match event.kind.as_str() {
        "press" => ("press", names::control_name(&event.detail), ACCENT),
        "release" => ("release", names::control_name(&event.detail), MUTED),
        "add" => ("layer +", layer_label(&event.detail), LAYER),
        "remove" => ("layer −", layer_label(&event.detail), MUTED),
        "down" => ("key down", friendly(&event.detail), TEXT),
        "up" => ("key up", friendly(&event.detail), MUTED),
        "tap" => ("send", friendly(&event.detail), TEXT),
        "beep" => ("beep", layer_label(&event.detail), AMBER),
        "haptic" => {
            let strength = ["", "low", "medium", "high"][event.level.min(3) as usize];
            let name = names::control_name(&event.detail);
            ("bump", format!("{name}, {strength}"), AMBER)
        }
        other => (other, event.detail.clone(), MUTED),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.), Sense::hover());
    let p = ui.painter().with_clip_rect(rect);
    let y = rect.center().y;
    let time = format!("{:.2}", event.at as f64 / 1000.);
    let small = palette::text(11.);
    p.text(
        pos2(rect.left() + 38., y),
        Align2::RIGHT_CENTER,
        time,
        small.clone(),
        MUTED,
    );
    p.text(
        pos2(rect.left() + 48., y),
        Align2::LEFT_CENTER,
        verb,
        small.clone(),
        MUTED,
    );
    let drawn = p.text(
        pos2(rect.left() + 104., y),
        Align2::LEFT_CENTER,
        detail,
        palette::strong(12.),
        color,
    );
    let caused = !matches!(event.kind.as_str(), "press" | "release" | "haptic");
    if caused && let Some(control) = event.from.last() {
        let galley = p.layout_no_wrap(names::control_name(control), small, MUTED);
        let at = pos2(
            rect.right() - 4. - galley.size().x,
            y - galley.size().y / 2.,
        );
        if at.x > drawn.right() + 8. {
            p.galley(at, galley, MUTED);
        }
    }
}
fn preview_line(ui: &egui::Ui, rect: Rect, index: usize, text: &str) {
    let (font, color) = if index == 0 {
        (palette::strong(13.), ACCENT)
    } else {
        (palette::text(12.), MUTED)
    };
    let mut job = egui::text::LayoutJob::simple(text.into(), font, color, rect.width());
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .with_clip_rect(rect)
        .galley(rect.min + vec2(0., 2.), galley, color);
    ui.interact(rect, ui.id().with(("output-line", index)), Sense::hover())
        .on_hover_text(text);
}
