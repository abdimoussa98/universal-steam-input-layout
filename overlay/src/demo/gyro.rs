use super::data::number;
use super::{Engine, Settings};
use serde::Serialize;

#[derive(Clone, Default, Serialize)]
pub(crate) struct Gyro {
    pub pose: [f64; 3],
    /// How fast each axis turns, in degrees a second, evened out over a few reports.
    #[serde(skip)]
    pub rate: [f64; 3],
    #[serde(skip)]
    turned: u64,
    pub raw: [f64; 2],
    pub pending: [f64; 2],
    pub emitted: [f64; 2],
    pub last_output: Option<u64>,
    pub ticks: u64,
    #[serde(skip)]
    pub response: String,
    /// What `response` was read from, so that it is only read again when that changed.
    #[serde(skip)]
    pub gate: Option<(bool, Vec<usize>)>,
}
/// Over how long a speed is evened out: a hand, and a mouse still more, moves in little jerks.
const EVEN_MS: f64 = 40.;
impl Gyro {
    pub fn recenter(&mut self) {
        self.pose = [0.; 3];
        self.rate = [0.; 3];
    }
    fn turn(&mut self, degrees: [f64; 3], duration: u64, now: u64) {
        let ms = duration.max(1) as f64;
        let share = 1. - (-ms / EVEN_MS).exp();
        for (i, d) in degrees.iter().enumerate() {
            self.pose[i] += d;
            self.rate[i] += (d * 1000. / ms - self.rate[i]) * share;
        }
        self.turned = now;
    }
    /// How fast it turns now. A controller that has stopped reporting has stopped.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn turning(&self, now: u64) -> [f64; 3] {
        /// Longer than two reports are ever apart.
        const SILENT_MS: u64 = 80;
        let old = now.saturating_sub(self.turned) > SILENT_MS;
        if old { [0.; 3] } else { self.rate }
    }
}
impl Engine {
    pub(crate) fn refresh_gyro_gate(&mut self) {
        let groups = self.groups_of("gyro");
        let mut conditions = groups.iter().map(|gid| &self.layout.groups[*gid].condition);
        let condition = conditions.find_map(Option::as_ref);
        let open = condition.is_none_or(|c| c.satisfied(&self.held));
        let gate = Some((open, groups));
        if self.gyro.gate == gate {
            return;
        }
        self.gyro.gate = gate;
        let (active, settings, _) = self.gyro_gate();
        let response = format!("{active}:{settings:?}");
        if self.gyro.response != response {
            self.gyro.pending = [0.; 2];
            self.gyro.response = response;
        }
    }
    fn gyro_gate(&self) -> (bool, Settings, String) {
        let (mode, settings, condition) = self.effective("gyro");
        let disabled = mode != "gyro_to_mouse";
        let selected = condition.as_ref().is_none_or(|c| c.satisfied(&self.held));
        let reason = if disabled {
            "Disabled by the effective source"
        } else if !selected {
            "Required touch or button selector is not held"
        } else {
            "Activation gate open"
        };
        (!disabled && selected, settings, reason.into())
    }
    /// Moving the controller moves the pointer now.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn gyro_open(&self) -> bool {
        self.gyro_gate().0
    }
    /// The layer that has the gyro on now. A modifier only passes on what its mode has.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn aims(&self) -> Option<&str> {
        let sources = |layer: &usize| &self.layout.layers[*layer].sources;
        let on = self.stack.iter().rev();
        let on = on.filter(|layer| sources(layer).contains_key("gyro"));
        let mut titles = on.map(|layer| self.layout.layers[*layer].title.as_str());
        let own = |title: &&str| !super::presentation::own_name(title).starts_with("Modifier ");
        titles.find(own).filter(|_| self.gyro_open())
    }
    pub(crate) fn gyro_status(&self) -> serde_json::Value {
        let (active, settings, reason) = self.gyro_gate();
        let moving = active
            && self
                .gyro
                .last_output
                .is_some_and(|t| self.now.saturating_sub(t) < 120);
        serde_json::json!({"active":active, "status":if !active {"Off"} else if moving {"Moving"} else {"Ready"},
            "reason":reason, "cursor":number(&settings,"mouse_move_threshold",0.) > 0.,
            "threshold":number(&settings,"mouse_move_threshold",0.), "settings":settings,
            "motion":self.gyro, "fidelity":"Simulated motion; threshold scale and feedback cadence are approximations"})
    }
    pub(crate) fn motion(&mut self, degrees: [f64; 3], duration: u64) {
        self.gyro.turn(degrees, duration, self.now);
        let (active, settings, _) = self.gyro_gate();
        let response = format!("{active}:{settings:?}");
        if response != self.gyro.response {
            self.gyro.pending = [0.; 2];
            self.gyro.response = response;
        }
        self.gyro.emitted = [0.; 2];
        let delta = projected(degrees, self.gyro.pose, &settings);
        self.gyro.raw = delta;
        if !active {
            self.gyro.pending = [0.; 2];
            return;
        }
        let speed =
            degrees.iter().map(|v| v * v).sum::<f64>().sqrt() * 1000. / duration.max(1) as f64;
        let precision = number(&settings, "gyro_precision_speed", 75.) / 100.;
        let gain = (speed / precision.max(0.001)).clamp(0., 1.);
        for (i, v) in delta.iter().enumerate() {
            self.gyro.pending[i] += v * gain;
        }
        let threshold = number(&settings, "mouse_move_threshold", 0.);
        if self.gyro.pending[0].hypot(self.gyro.pending[1]) < threshold {
            return;
        }
        let output = self.gyro.pending;
        if output.iter().all(|v| v.abs() < 1e-9) {
            return;
        }
        self.gyro.pending = [0.; 2];
        self.gyro.emitted = output;
        self.gyro.last_output = Some(self.now);
        self.move_pointer(output, "gyro");
        if threshold > 0. {
            self.gyro.ticks += 1;
            self.note("gyro_tick", "Simulated threshold crossing".into());
        }
    }
}
/// Which way the pointer goes. SDL's axes are right-handed: turning left, leaning left and lifting the front are all
/// positive, and the pointer goes left, left and up.
fn projected(degrees: [f64; 3], pose: [f64; 3], settings: &Settings) -> [f64; 2] {
    let [pitch, yaw, roll] = degrees;
    let left = match number(settings, "gyro_to_2d_conversion_style", 4.) as u8 {
        0 => yaw,
        1 => roll,
        2 => yaw + roll,
        // Player/world space projection uses the block's pitch as its gravity reference.
        _ => yaw * pose[0].to_radians().cos() - roll * pose[0].to_radians().sin(),
    };
    let sensitivity = number(settings, "gyro_natural_sensitivity", 250.) / 100.;
    let pixels = number(settings, "flickstick_rotation_sensitivity", 6545.) / 360.;
    let [across, up] = mixed(number(settings, "gyro_vertical_horizontal_ratio", 400.));
    [
        -left * sensitivity * pixels * across,
        -pitch * sensitivity * pixels * up,
    ]
}
/// Steam's Vertical/Horizontal Output Mixer, 0 to 800: how much is left of the turn sideways and of the turn up. In the
/// middle both are whole. Below it, less is left of the turn up, and above it, less of the turn sideways.
fn mixed(mixer: f64) -> [f64; 2] {
    const MIDDLE: f64 = 400.;
    [2. * MIDDLE - mixer, mixer].map(|side| (side / MIDDLE).clamp(0., 1.))
}
#[cfg(test)]
mod tests {
    use super::*;

    fn settings(values: &[(&str, &str)]) -> Settings {
        let pairs = values.iter();
        pairs.map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }
    #[test]
    fn the_mixer_takes_from_one_side_only() {
        for (mixer, left) in [
            (0., [1., 0.]),
            (200., [1., 0.5]),
            (400., [1., 1.]),
            (600., [0.5, 1.]),
            (800., [0., 1.]),
        ] {
            assert_eq!(mixed(mixer), left, "{mixer}");
        }
    }
    /// 4.66 times 2479 dots for a full turn, which is what the layouts have, and what Steam has where a layout says nothing.
    #[test]
    fn a_turn_is_its_degrees_times_the_sensitivity_times_the_dots() {
        let ours = settings(&[
            ("gyro_natural_sensitivity", "466"),
            ("flickstick_rotation_sensitivity", "2479"),
            ("gyro_vertical_horizontal_ratio", "200"),
        ]);
        for (settings, full) in [
            (ours, [4.66 * 2479., 2.33 * 2479.]),
            (Settings::default(), [2.5 * 6545.; 2]),
        ] {
            let sideways = projected([0., -360., 0.], [0.; 3], &settings)[0];
            let up = projected([-360., 0., 0.], [0.; 3], &settings)[1];
            for (went, full) in [sideways, up].into_iter().zip(full) {
                assert!((went - full).abs() < 1e-6, "{went} {full}");
            }
        }
    }
}
