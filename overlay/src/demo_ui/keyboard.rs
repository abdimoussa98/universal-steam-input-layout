//! A keyboard and mouse that press what the layout sends.
use super::{ACCENT, BORDER, DemoApp, EDGE, MUTED, RAISED, TEXT, WELL, palette, target};
use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

/// Each key as its cap, the layout's name for it, and its width in key units.
type Cap = (&'static str, &'static str, f32);
const ROWS: [&[Cap]; 7] = [
    &[
        ("Esc", "ESCAPE", 1.5),
        ("F1", "F1", 1.125),
        ("F2", "F2", 1.125),
        ("F3", "F3", 1.125),
        ("F4", "F4", 1.125),
        ("F5", "F5", 1.125),
        ("F6", "F6", 1.125),
        ("F7", "F7", 1.125),
        ("F8", "F8", 1.125),
        ("F9", "F9", 1.125),
        ("F10", "F10", 1.125),
        ("F11", "F11", 1.125),
        ("F12", "F12", 1.125),
    ],
    &[
        ("`", "BACK_TICK", 1.),
        ("1", "1", 1.),
        ("2", "2", 1.),
        ("3", "3", 1.),
        ("4", "4", 1.),
        ("5", "5", 1.),
        ("6", "6", 1.),
        ("7", "7", 1.),
        ("8", "8", 1.),
        ("9", "9", 1.),
        ("0", "0", 1.),
        ("−", "DASH", 1.),
        ("=", "EQUALS", 1.),
        ("Bksp", "BACKSPACE", 2.),
    ],
    &[
        ("Tab", "TAB", 1.5),
        ("Q", "Q", 1.),
        ("W", "W", 1.),
        ("E", "E", 1.),
        ("R", "R", 1.),
        ("T", "T", 1.),
        ("Y", "Y", 1.),
        ("U", "U", 1.),
        ("I", "I", 1.),
        ("O", "O", 1.),
        ("P", "P", 1.),
        ("[", "LEFT_BRACKET", 1.),
        ("]", "RIGHT_BRACKET", 1.),
        ("\\", "BACKSLASH", 1.5),
    ],
    &[
        ("Caps", "CAPSLOCK", 1.75),
        ("A", "A", 1.),
        ("S", "S", 1.),
        ("D", "D", 1.),
        ("F", "F", 1.),
        ("G", "G", 1.),
        ("H", "H", 1.),
        ("J", "J", 1.),
        ("K", "K", 1.),
        ("L", "L", 1.),
        (";", "SEMICOLON", 1.),
        ("'", "SINGLE_QUOTE", 1.),
        ("Enter", "RETURN", 2.25),
    ],
    &[
        ("Shift", "LEFT_SHIFT", 2.25),
        ("Z", "Z", 1.),
        ("X", "X", 1.),
        ("C", "C", 1.),
        ("V", "V", 1.),
        ("B", "B", 1.),
        ("N", "N", 1.),
        ("M", "M", 1.),
        (",", "COMMA", 1.),
        (".", "PERIOD", 1.),
        ("/", "FORWARD_SLASH", 1.),
        ("Shift", "RIGHT_SHIFT", 2.75),
    ],
    &[
        ("Ctrl", "LEFT_CONTROL", 1.5),
        ("Win", "LEFT_WINDOWS", 1.5),
        ("Alt", "LEFT_ALT", 1.5),
        ("Space", "SPACE", 7.5),
        ("Alt", "RIGHT_ALT", 1.5),
        ("Ctrl", "RIGHT_CONTROL", 1.5),
    ],
    &[
        ("Ins", "INSERT", 1.5),
        ("Del", "DELETE", 1.5),
        ("Home", "HOME", 1.5),
        ("End", "END", 1.5),
        ("PgUp", "PAGE_UP", 1.5),
        ("PgDn", "PAGE_DOWN", 1.5),
        ("Num", "NUM_LOCK", 1.5),
        ("←", "LEFT_ARROW", 1.125),
        ("↓", "DOWN_ARROW", 1.125),
        ("↑", "UP_ARROW", 1.125),
        ("→", "RIGHT_ARROW", 1.125),
    ],
];
const UNITS: f32 = 15.;

impl DemoApp {
    /// How lit an output is: 1 while held, then fading after a tap.
    fn glow(&self, output: &str) -> f32 {
        let state = &self.session.engine.output;
        if state.down.contains(output) {
            return 1.;
        }
        let mut events = state.events.iter().rev();
        let last = events.find(|e| e.detail == output && matches!(e.kind.as_str(), "tap" | "up"));
        let fade = 260 / u64::from(self.session.scale).min(4);
        last.map_or(0., |e| {
            let age = self.session.engine.now.saturating_sub(e.at);
            (1. - age as f32 / fade as f32).max(0.) * 0.85
        })
    }
    pub(super) fn keyboard(&self, ui: &mut egui::Ui) {
        let unit = (ui.available_width() / UNITS).min(26.);
        let height = unit * 1.02;
        let size = vec2(ui.available_width(), height * ROWS.len() as f32);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        target(ui, "keyboard", area);
        let left = area.center().x - unit * UNITS / 2.;
        for (row, keys) in ROWS.iter().enumerate() {
            let mut x = left;
            let y = area.top() + row as f32 * height;
            for (cap, name, units) in *keys {
                let key = Rect::from_min_size(pos2(x, y), vec2(unit * units, height)).shrink(1.);
                light(ui, key, cap, self.glow(name));
                x += unit * units;
            }
        }
    }
    /// The mouse beside a map of where the pointer went.
    pub(super) fn mouse_view(&self, ui: &mut egui::Ui) {
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.), Sense::hover());
        let body = Rect::from_min_size(area.min + vec2(12., 2.), vec2(62., 92.));
        let p = ui.painter();
        let edge = Stroke::new(1.0_f32, EDGE);
        p.rect(body, 28., RAISED, edge, StrokeKind::Inside);
        let split = body.top() + 38.;
        for (name, x) in [("LEFT", body.left()), ("RIGHT", body.center().x)] {
            let glow = self.glow(&format!("mouse_button {name}"));
            let half = Rect::from_min_max(pos2(x, body.top()), pos2(x + 31., split));
            if glow > 0. {
                let fill = palette::mix(RAISED, ACCENT, glow);
                p.with_clip_rect(half)
                    .rect_filled(body.shrink(1.), 28., fill);
            }
        }
        p.line_segment([pos2(body.left(), split), pos2(body.right(), split)], edge);
        p.line_segment([body.center_top(), pos2(body.center().x, split)], edge);
        let wheel = Rect::from_center_size(pos2(body.center().x, split - 18.), vec2(11., 22.));
        let turned = self
            .glow("mouse_wheel SCROLL_UP")
            .max(self.glow("mouse_wheel SCROLL_DOWN"));
        let lit = self.glow("mouse_button MIDDLE").max(turned);
        p.rect(
            wheel,
            5.,
            palette::mix(WELL, ACCENT, lit),
            edge,
            StrokeKind::Inside,
        );
        let turn = self.session.engine.output.wheel.rem_euclid(3) as f32 * 5.;
        for notch in 0..4 {
            let y = wheel.top() + 2. + turn + notch as f32 * 5. - 5.;
            if wheel.shrink(2.).y_range().contains(y) {
                p.line_segment(
                    [pos2(wheel.left() + 3., y), pos2(wheel.right() - 3., y)],
                    edge,
                );
            }
        }
        for (name, y) in [("FORWARD", split + 10.), ("BACK", split + 26.)] {
            let side = Rect::from_center_size(pos2(body.left(), y), vec2(7., 13.));
            let glow = self.glow(&format!("mouse_button {name}"));
            p.rect(
                side,
                3.,
                palette::mix(RAISED, ACCENT, glow),
                edge,
                StrokeKind::Inside,
            );
        }
        let map = Rect::from_min_max(pos2(body.right() + 14., area.top()), area.max);
        self.pointer_map(ui, map);
    }
    fn pointer_map(&self, ui: &egui::Ui, map: Rect) {
        let output = &self.session.engine.output;
        let p = ui.painter().with_clip_rect(map);
        p.rect_filled(map, 10., WELL);
        // The map scrolls under a fixed pointer, so a long glide never leaves it.
        let [x, y] = output.pointer.map(|v| v as f32);
        for step in 0..=(map.width() / 24.) as usize {
            let at = map.left() + (step as f32 * 24. - x).rem_euclid(map.width() + 24.);
            p.line_segment(
                [pos2(at, map.top()), pos2(at, map.bottom())],
                Stroke::new(1.0_f32, BORDER),
            );
        }
        for step in 0..=(map.height() / 24.) as usize {
            let at = map.top() + (step as f32 * 24. - y).rem_euclid(map.height() + 24.);
            p.line_segment(
                [pos2(map.left(), at), pos2(map.right(), at)],
                Stroke::new(1.0_f32, BORDER),
            );
        }
        let c = map.center();
        let arrow = [(0., 0.), (0., 15.), (3.8, 11.6), (10.5, 11.2)];
        let points = arrow.map(|(dx, dy)| c + vec2(dx, dy)).to_vec();
        p.add(egui::Shape::convex_polygon(
            points,
            TEXT,
            Stroke::new(1.0_f32, WELL),
        ));
        for (index, (name, value)) in output.axes.iter().take(3).enumerate() {
            let line = format!(
                "{} {:+.2} {:+.2}",
                name.replace('_', " "),
                value[0],
                value[1]
            );
            let at = map.left_top() + vec2(8., 6. + index as f32 * 13.);
            p.text(at, Align2::LEFT_TOP, line, palette::text(11.), MUTED);
        }
    }
    pub(super) fn gamepad_view(&self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4., 4.);
            for (name, output) in [
                ("A", "A"),
                ("B", "B"),
                ("X", "X"),
                ("Y", "Y"),
                ("LB", "SHOULDER_LEFT"),
                ("RB", "SHOULDER_RIGHT"),
                ("L3", "JOYSTICK_LEFT"),
                ("R3", "JOYSTICK_RIGHT"),
                ("View", "SELECT"),
                ("Menu", "START"),
                ("↑", "DPAD_UP"),
                ("↓", "DPAD_DOWN"),
                ("←", "DPAD_LEFT"),
                ("→", "DPAD_RIGHT"),
            ] {
                let width = if name.len() > 2 { 34. } else { 22. };
                let (rect, _) = ui.allocate_exact_size(vec2(width, 20.), Sense::hover());
                light(
                    ui,
                    rect,
                    name,
                    self.glow(&format!("xinput_button {output}")),
                );
            }
        });
    }
}
fn light(ui: &egui::Ui, key: Rect, cap: &str, glow: f32) {
    let p = ui.painter();
    if glow > 0. {
        p.rect_filled(key.expand(3.), 6., ACCENT.gamma_multiply(0.22 * glow));
    }
    let edge = Stroke::new(1.0_f32, palette::mix(BORDER, ACCENT, glow));
    p.rect(
        key,
        3.5,
        palette::mix(RAISED, ACCENT, glow),
        edge,
        StrokeKind::Inside,
    );
    let ink = palette::mix(MUTED, Color32::from_rgb(8, 20, 16), glow);
    palette::fitted(p, key.expand2(vec2(2., 0.)), cap, 10.5, ink);
}
