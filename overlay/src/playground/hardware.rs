//! A real controller's reports as the same inputs the drawn one gives.
use super::Playground;
use crate::{
    core::{Control, InputFrame},
    demo::Input,
};

const BUTTONS: [(Control, &str); 14] = [
    (Control::A, "button_diamond/button_a"),
    (Control::B, "button_diamond/button_b"),
    (Control::X, "button_diamond/button_x"),
    (Control::Y, "button_diamond/button_y"),
    (Control::Select, "switch/button_menu"),
    (Control::Start, "switch/button_escape"),
    (Control::Up, "dpad/dpad_north"),
    (Control::Right, "dpad/dpad_east"),
    (Control::Down, "dpad/dpad_south"),
    (Control::Left, "dpad/dpad_west"),
    (Control::L3, "joystick/click"),
    (Control::R3, "right_joystick/click"),
    (Control::L1, "switch/left_bumper"),
    (Control::R1, "switch/right_bumper"),
];
const BACK: [&str; 4] = [
    "switch/button_back_left_upper",
    "switch/button_back_left",
    "switch/button_back_right_upper",
    "switch/button_back_right",
];
impl Playground {
    pub fn hardware(&mut self, frame: InputFrame) {
        if self.session.paused || self.session.replaying {
            return;
        }
        let old = self.physical.clone().unwrap_or_default();
        self.buttons(&old, &frame);
        for side in 0..2 {
            self.stick(&old, &frame, side);
            self.pad(&old, &frame, side);
            if old.triggers[side] != frame.triggers[side] {
                self.session.input(Input::Trigger {
                    source: ["left_trigger", "right_trigger"][side].into(),
                    value: f64::from(frame.triggers[side]) / 1000.,
                });
            }
        }
        self.turn(&old, &frame);
        self.physical = Some(frame);
    }
    fn buttons(&mut self, old: &InputFrame, frame: &InputFrame) {
        let front = BUTTONS.map(|(control, name)| (name, old.down(control), frame.down(control)));
        let back = |side: usize| {
            let down = |f: &InputFrame| f.back_buttons[side].unwrap_or(false);
            (BACK[side], down(old), down(frame))
        };
        for (name, was, down) in front.into_iter().chain((0..4).map(back)) {
            if was != down {
                self.session.input(Input::control(name, down));
            }
        }
    }
    fn stick(&mut self, old: &InputFrame, frame: &InputFrame, side: usize) {
        if old.stick_positions[side] == frame.stick_positions[side]
            && old.touches[side] == frame.touches[side]
        {
            return;
        }
        let position = frame.stick_positions[side].unwrap_or_default();
        self.session.input(Input::Surface {
            source: ["joystick", "right_joystick"][side].into(),
            position: position.map(|v| f64::from(v) / 1000.),
            touching: frame.touches[side].unwrap_or(false),
            click: frame.down([Control::L3, Control::R3][side]),
        });
    }
    fn pad(&mut self, old: &InputFrame, frame: &InputFrame, side: usize) {
        let same = old.pads[side] == frame.pads[side]
            && old.pad_clicks[side] == frame.pad_clicks[side]
            && old.pad_pressures[side] == frame.pad_pressures[side];
        let Some(pad) = frame.pads[side].as_ref().filter(|_| !same) else {
            return;
        };
        let source = ["left_trackpad", "right_trackpad"][side];
        let surface = self.session.engine.surfaces.get(source);
        let pressed = surface.is_some_and(|s| s.click);
        self.session.input(Input::Surface {
            source: source.into(),
            position: pad.position.map(|v| f64::from(v) / 1000.),
            touching: pad.touching,
            click: frame.pad_pressed(side, 500, pressed),
        });
    }
    fn turn(&mut self, old: &InputFrame, frame: &InputFrame) {
        let (Some(sample), Some(previous)) = (&frame.motion, &old.motion) else {
            return;
        };
        let Some(ms) = sample.elapsed_ms(previous) else {
            return;
        };
        let degrees = std::array::from_fn(|i| {
            (f64::from(sample.rate[i]) - f64::from(self.bias[i])) * ms as f64 / 1_000_000.
        });
        self.session.input(Input::Motion {
            degrees,
            duration_ms: ms,
        });
    }
    /// The controller stopped reporting: nothing it held is held any more.
    pub fn lost(&mut self) {
        if self.physical.is_some() {
            self.reset();
        }
    }
    /// Take the motion a resting controller reports now as none.
    pub fn calibrate(&mut self) {
        let motion = self
            .physical
            .as_ref()
            .and_then(|frame| frame.motion.as_ref());
        self.bias = motion.map_or([0; 3], |sample| std::array::from_fn(|i| sample.rate[i]));
    }
}
