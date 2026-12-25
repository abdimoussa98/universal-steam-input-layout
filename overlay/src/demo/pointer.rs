//! Pointer, wheel and swipe output from thumb positions. Browser approximations of Steam's analog modes.
use super::analog::DIRECTIONS;
use super::data::number;
use super::{Engine, Settings, Surface};
use serde::Serialize;

/// How long a trackball glide takes to lose 63% of its speed, by Trackball Friction (0 off to 3 high).
const FRICTION_MS: [f64; 4] = [0., 900., 500., 260.];
/// Pointer speed, in output units per second, under which a glide has stopped.
const GLIDE_STOP: f64 = 4.;

/// A right pad's trackball: how fast the thumb was moving, and the glide after it lifts.
#[derive(Clone, Default, Serialize)]
pub(crate) struct Glide {
    pub velocity: [f64; 2],
    pub friction_ms: f64,
    pub rolling: bool,
    #[serde(skip)]
    pub moved: u64,
}
impl Glide {
    /// Follow the thumb's speed, weighted towards the last few hundredths of a second.
    fn track(&mut self, delta: [f64; 2], now: u64, friction_ms: f64) {
        let ms = now.saturating_sub(self.moved).max(1) as f64;
        let weight = 1. - (-ms / 40.).exp();
        for (velocity, step) in self.velocity.iter_mut().zip(delta) {
            *velocity += (step * 1000. / ms - *velocity) * weight;
        }
        self.moved = now;
        self.friction_ms = friction_ms;
    }
    fn lift(&mut self, pointer: bool, now: u64) {
        // A thumb that came to rest before it lifted leaves the ball still.
        let resting = (now.saturating_sub(self.moved)) as f64;
        let kept = (-(resting - 16.).max(0.) / 30.).exp();
        self.velocity = self.velocity.map(|v| v * kept);
        self.rolling = pointer && self.friction_ms > 0. && self.speed() > GLIDE_STOP * 10.;
    }
    fn speed(&self) -> f64 {
        self.velocity[0].hypot(self.velocity[1])
    }
    fn advance(&mut self, ms: f64, pointer: bool) -> [f64; 2] {
        if !pointer {
            *self = Self::default();
            return [0.; 2];
        }
        let left = (-ms / self.friction_ms).exp();
        let delta = self
            .velocity
            .map(|v| v * self.friction_ms / 1000. * (1. - left));
        self.velocity = self.velocity.map(|v| v * left);
        self.rolling = self.speed() > GLIDE_STOP;
        delta
    }
}
/// The gamepad stick a stick drives: the one its group names, else the one on its own side, as in Valve's own
/// templates, where 27 right sticks play the right stick without saying so.
pub(crate) fn stick_output<'a>(source: &str, settings: &'a Settings) -> &'a str {
    let own = if source == "right_joystick" { "1" } else { "0" };
    settings.get("output_joystick").map_or(own, String::as_str)
}
impl Engine {
    fn pulse(&mut self, control: &str) {
        self.button(control, true, false);
        self.button(control, false, false);
    }
    pub(super) fn circular(&mut self, source: &str, settings: &Settings, old: &Surface) {
        let surface = self.surfaces.get_mut(source).unwrap();
        let [x, y] = surface.position;
        if x.hypot(y) < 0.2 {
            surface.angle = None;
            surface.accumulated = 0.;
            return;
        }
        let angle = y.atan2(x).to_degrees();
        let previous = old
            .angle
            .unwrap_or_else(|| old.position[1].atan2(old.position[0]).to_degrees());
        let delta = (angle - previous + 180.).rem_euclid(360.) - 180.;
        surface.angle = Some(angle);
        if delta.signum() != surface.accumulated.signum() {
            surface.accumulated = 0.;
        }
        surface.accumulated += delta;
        // Export scale is not documented by Valve; demo convention: tenths of a degree.
        let threshold = (number(settings, "scroll_angle", 150.) / 10.).max(1.);
        let ticks = (surface.accumulated / threshold).trunc() as i32;
        surface.accumulated -= f64::from(ticks) * threshold;
        let control = format!(
            "{source}/{}",
            if ticks >= 0 {
                "scroll_clockwise"
            } else {
                "scroll_counterclockwise"
            }
        );
        let bump = number(settings, "haptic_intensity", 0.) as u64;
        for _ in 0..ticks.unsigned_abs().min(360) {
            self.pulse(&control);
            if bump > 0 {
                self.output.haptic(self.now, &control, bump);
            }
        }
    }
    pub(super) fn pad_pointer(&mut self, position: [f64; 2], old: &Surface, settings: &Settings) {
        let scale = number(settings, "sensitivity", 100.) * 2.;
        let delta = [
            (position[0] - old.position[0]) * scale,
            (position[1] - old.position[1]) * scale,
        ];
        self.move_pointer(delta, "pad");
        let friction = number(settings, "friction", 0.).clamp(0., 3.) as usize;
        let now = self.now;
        for surface in self.surfaces.values_mut().filter(|s| s.touching) {
            if surface.position == position {
                surface.glide.track(delta, now, FRICTION_MS[friction]);
            }
        }
    }
    /// Touching a trackball stops it; lifting off one that is moving lets it roll on.
    pub(crate) fn glide_contact(&mut self, source: &str, mode: &str, old: &Surface) {
        let now = self.now;
        let Some(surface) = self.surfaces.get_mut(source) else {
            return;
        };
        if surface.touching && !old.touching {
            surface.glide = Glide {
                moved: now,
                ..Default::default()
            };
        } else if !surface.touching && old.touching {
            surface.glide.lift(mode == "absolute_mouse", now);
        }
    }
    /// Roll every trackball that is still moving, by the exact decay, so frame rate doesn't matter.
    fn roll(&mut self, ms: f64) {
        for source in ["right_trackpad", "left_trackpad", "center_trackpad"] {
            let mode = self.surfaces.get(source).filter(|s| s.glide.rolling);
            if mode.is_none() {
                continue;
            }
            let pointer = self.effective(source).0 == "absolute_mouse";
            let glide = &mut self.surfaces.get_mut(source).unwrap().glide;
            let delta = glide.advance(ms, pointer);
            self.move_pointer(delta, "glide");
        }
    }
    pub(super) fn swipe(&mut self, source: &str, settings: &Settings) {
        let surface = &self.surfaces[source];
        if surface.swiped.is_some() {
            return;
        }
        let dx = surface.position[0] - surface.origin[0];
        let dy = surface.position[1] - surface.origin[1];
        let threshold = 0.3 * 50. / number(settings, "sensitivity", 50.).max(1.);
        if dx.hypot(dy) < threshold {
            return;
        }
        let index = if dx.abs() > dy.abs() {
            if dx > 0. { 1 } else { 3 }
        } else if dy > 0. {
            2
        } else {
            0
        };
        self.surfaces.get_mut(source).unwrap().swiped = Some(index);
        self.pulse(&format!("{source}/{}", DIRECTIONS[index]));
    }
    pub(crate) fn integrate_sticks(&mut self, end: u64) {
        if self.output.probing {
            return;
        }
        let dt = end.saturating_sub(self.integrated_at) as f64 / 1000.;
        self.integrated_at = end;
        let before = self.now;
        self.now = end;
        self.roll(dt * 1000.);
        self.output.axes.clear();
        for (source, value) in &self.trigger_values {
            let (mode, settings, _) = self.effective(source);
            if mode == "trigger"
                && let Some(output) = settings.get("output_trigger")
            {
                self.output
                    .axes
                    .insert(format!("trigger:{output}"), [*value, 0.]);
            }
        }
        for source in ["joystick", "right_joystick"] {
            let Some(surface) = self.surfaces.get(source) else {
                continue;
            };
            let position = surface.position;
            let (mode, settings, _) = self.effective(source);
            let deadzone = number(&settings, "deadzone_inner_radius", 3280.) / 32767.;
            let outer = number(&settings, "deadzone_outer_radius", 32767.) / 32767.;
            let radius = position[0].hypot(position[1]);
            let amount = ((radius - deadzone) / (outer - deadzone).max(0.001)).clamp(0., 1.);
            let xy = position.map(|v| v / radius.max(0.001) * amount);
            if mode == "joystick_mouse" {
                let sensitivity = number(&settings, "sensitivity", 150.);
                let vertical = number(&settings, "sensitivity_vert_scale", 100.) / 100.;
                self.move_pointer(
                    [
                        xy[0] * sensitivity * dt,
                        xy[1] * sensitivity * dt * vertical,
                    ],
                    source,
                );
            } else if mode == "joystick_move" {
                let output = stick_output(source, &settings);
                self.output.axes.insert(format!("stick:{output}"), xy);
            }
        }
        self.now = before;
    }
    pub(crate) fn move_pointer(&mut self, delta: [f64; 2], source: &str) {
        if delta.iter().all(|v| v.abs() < 1e-9) {
            return;
        }
        for (i, v) in delta.iter().enumerate() {
            self.output.pointer[i] += v;
        }
        self.output.pointer_moved(self.now, source);
    }
}
