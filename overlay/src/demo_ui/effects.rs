//! Short-lived marks over the controller: what a press just sent, bumps, beeps and thumb trails.
//!
//! They follow the engine's events and fade on the wall clock, so slow motion stretches the layout's timing and
//! not the animation of a label.
use super::{ACCENT, AMBER, DemoApp, TEXT, palette};
use crate::demo::presentation::friendly;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, vec2};
use std::collections::{BTreeMap, VecDeque};

const FLOAT_S: f64 = 1.1;
const RIPPLE_S: f64 = 0.45;
const TRAIL_S: f64 = 0.45;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Output,
    Haptic(u64),
    Beep,
}
struct Effect {
    control: String,
    text: String,
    kind: Kind,
    at: f64,
    count: u32,
}
type Trail = VecDeque<([f64; 2], f64)>;
#[derive(Default)]
pub(super) struct Effects {
    list: VecDeque<Effect>,
    labels: BTreeMap<String, (String, f64)>,
    layers: BTreeMap<String, f64>,
    trails: BTreeMap<String, Trail>,
    seen: u64,
    pub at: f64,
}
impl Effects {
    pub fn active(&self) -> bool {
        let fresh = |at: f64| self.at - at < FLOAT_S;
        !self.list.is_empty()
            || self.trails.values().any(|t| !t.is_empty())
            || self.labels.values().any(|(_, at)| fresh(*at))
            || self.layers.values().any(|at| fresh(*at))
    }
    fn push(&mut self, control: String, text: String, kind: Kind) {
        let now = self.at;
        // A repeating bind keeps one label alive instead of stacking a column of them.
        let same = |e: &&mut Effect| e.control == control && e.text == text && e.kind == kind;
        if let Some(effect) = self.list.iter_mut().rev().find(same)
            && now - effect.at < 0.4
        {
            effect.at = now;
            effect.count += 1;
            return;
        }
        self.list.push_back(Effect {
            control,
            text,
            kind,
            at: now,
            count: 1,
        });
        if self.list.len() > 40 {
            self.list.pop_front();
        }
    }
    /// 1 just after a label changed, falling to 0.
    pub fn label_change(&mut self, control: &str, label: &str) -> f32 {
        let now = self.at;
        let entry = self
            .labels
            .entry(control.into())
            .or_insert_with(|| (label.into(), f64::MIN));
        if entry.0 != label {
            *entry = (label.into(), now);
        }
        (1. - (now - entry.1) / 0.5).clamp(0., 1.) as f32
    }
    /// 1 as a layer lands, falling to 0.
    pub fn layer_age(&self, title: &str) -> f32 {
        let born = self.layers.get(title).copied().unwrap_or(f64::MIN);
        (1. - (self.at - born) / 0.6).clamp(0., 1.) as f32
    }
    pub fn trail(&self, source: &str) -> impl Iterator<Item = ([f64; 2], f32)> {
        let points = self.trails.get(source).into_iter().flatten();
        points.map(|(p, at)| (*p, (1. - (self.at - at) / TRAIL_S).clamp(0., 1.) as f32))
    }
}

/// Where a control is drawn: its own target, or the pad, stick or trigger it is part of.
pub(super) fn rect_of(ctx: &egui::Context, control: &str) -> Option<Rect> {
    let source = control.split_once('/').map_or(control, |(s, _)| s);
    ctx.data(|d| {
        let targets = d.get_temp::<BTreeMap<String, [f32; 4]>>(egui::Id::new("demo.targets"))?;
        let [x, y, w, h] = *[control, source, &format!("{source}/edge")]
            .iter()
            .find_map(|name| targets.get(*name))?;
        Some(Rect::from_center_size(egui::pos2(x, y), vec2(w, h)))
    })
}

impl DemoApp {
    /// Read this frame's new events before anything is drawn.
    pub(super) fn collect_effects(&mut self, now: f64) {
        self.effects.at = now;
        let output = &self.session.engine.output;
        if output.sequence < self.effects.seen {
            self.effects = Effects {
                at: now,
                ..Default::default()
            };
        }
        let seen = std::mem::replace(&mut self.effects.seen, output.sequence);
        for event in output.events.iter().filter(|e| e.sequence > seen) {
            let control = event.from.last().cloned();
            match event.kind.as_str() {
                "down" | "tap" => {
                    if let Some(control) = control {
                        self.effects
                            .push(control, friendly(&event.detail), Kind::Output);
                    }
                }
                "haptic" => {
                    self.effects.push(
                        event.detail.clone(),
                        String::new(),
                        Kind::Haptic(event.level),
                    );
                }
                "beep" => {
                    let control = control.unwrap_or_else(|| "controller".into());
                    self.effects.push(control, "beep".into(), Kind::Beep);
                }
                "add" => {
                    self.effects.layers.insert(event.detail.clone(), now);
                }
                _ => {}
            }
        }
        self.effects.list.retain(|e| now - e.at < FLOAT_S);
        for (source, surface) in &self.session.engine.surfaces {
            let trail = self.effects.trails.entry(source.clone()).or_default();
            if surface.touching && source.ends_with("trackpad") {
                trail.push_back((surface.position, now));
            }
            while trail.front().is_some_and(|(_, at)| now - at > TRAIL_S) {
                trail.pop_front();
            }
        }
    }
    pub(super) fn draw_effects(&self, ui: &egui::Ui) {
        let mut raised: BTreeMap<String, f32> = BTreeMap::new();
        for effect in self.effects.list.iter().rev() {
            let Some(rect) = rect_of(ui.ctx(), &effect.control) else {
                continue;
            };
            let age = self.effects.at - effect.at;
            if let Kind::Haptic(level) = effect.kind {
                self.ripple(ui, (&effect.control, rect), level, (age / RIPPLE_S) as f32);
                continue;
            }
            let row = raised.entry(effect.control.clone()).or_default();
            float(ui, effect, rect, (age / FLOAT_S) as f32, *row);
            *row += 1.;
        }
    }
    /// A ring around every control with a timer on it: green while a hold builds, amber while a window closes.
    pub(super) fn draw_countdowns(&self, ui: &egui::Ui) {
        let engine = &self.session.engine;
        let mut rings: BTreeMap<String, (bool, f32)> = BTreeMap::new();
        for countdown in engine.countdowns() {
            let window = countdown.kind == crate::demo::Wait::Window;
            if countdown.kind == crate::demo::Wait::Setup {
                continue;
            }
            for control in &countdown.controls {
                let ring = (window, countdown.progress(engine.now));
                let old = rings.entry(control.clone()).or_insert(ring);
                if window && !old.0 {
                    *old = ring;
                }
            }
        }
        for (control, (window, progress)) in rings {
            let Some(rect) = rect_of(ui.ctx(), &control) else {
                continue;
            };
            let rect = rect.expand(4.);
            let round = (rect.width() - rect.height()).abs() < 2. && control.contains("diamond");
            let radius = if round { rect.width() / 2. } else { 11. };
            let color = if window { AMBER } else { ACCENT };
            // A window empties as it closes; a hold fills as it builds.
            let shown = if window { 1. - progress } else { progress };
            let mut points = palette::perimeter(rect, radius, shown);
            self.tilt_with_pad(&control, rect, &mut points);
            let p = ui.painter();
            let halo = Stroke::new(6.0_f32, color.gamma_multiply(0.18));
            p.add(egui::Shape::line(points.clone(), halo));
            p.add(egui::Shape::line(points, Stroke::new(2.4_f32, color)));
        }
    }
    /// A bump under the thumb: a ring that spreads, wider and brighter for a stronger one.
    fn ripple(&self, ui: &egui::Ui, (control, rect): (&str, Rect), level: u64, age: f32) {
        if age >= 1. {
            return;
        }
        let strength = level.clamp(1, 3) as f32;
        let color = TEXT.gamma_multiply((1. - age) * (0.25 + 0.2 * strength));
        let grown = rect.expand(3. + age * 7. * strength);
        let mut points = palette::perimeter(grown, 16., 1.);
        self.tilt_with_pad(control, grown, &mut points);
        let stroke = Stroke::new(1. + 0.7 * strength, color);
        ui.painter().add(egui::Shape::line(points, stroke));
    }
    /// The pads sit at an angle on the shell, so a ring around one does too.
    fn tilt_with_pad(&self, control: &str, rect: Rect, points: &mut [Pos2]) {
        let source = control.split_once('/').map_or(control, |(s, _)| s);
        let mut hits = self.hits.iter();
        let hit =
            hits.find(|h| matches!(&h.target, super::hands::Target::Surface(s) if s == source));
        if let Some(angle) = hit.map(|h| h.angle).filter(|a| *a != 0.) {
            let turn = egui::emath::Rot2::from_angle(angle);
            for point in points {
                *point = rect.center() + turn * (*point - rect.center());
            }
        }
    }
}
fn float(ui: &egui::Ui, effect: &Effect, rect: Rect, age: f32, row: f32) {
    let color = if effect.kind == Kind::Beep {
        AMBER
    } else {
        ACCENT
    };
    let fade = (1. - age).powf(0.6);
    let text = if effect.count > 1 {
        format!("{} ×{}", effect.text, effect.count)
    } else {
        effect.text.clone()
    };
    let ink = Color32::from_rgb(8, 20, 16);
    let galley = ui
        .painter()
        .layout_no_wrap(text, palette::strong(12.), ink.gamma_multiply(fade));
    let rise = 14. + (1. - (1. - age).powi(3)) * 16. + row * 22.;
    let anchor = Pos2::new(rect.center().x, rect.top() - rise);
    let bubble = Align2::CENTER_CENTER.anchor_size(anchor, galley.size() + vec2(14., 6.));
    let bounds = ui.clip_rect().shrink(2.);
    let shift = vec2(
        (bounds.left() - bubble.left()).max(0.) - (bubble.right() - bounds.right()).max(0.),
        (bounds.top() - bubble.top()).max(0.),
    );
    let bubble = bubble.translate(shift);
    ui.painter()
        .rect_filled(bubble, 9., color.gamma_multiply(fade));
    ui.painter()
        .galley(bubble.min + vec2(7., 3.), galley, Color32::BLACK);
}
