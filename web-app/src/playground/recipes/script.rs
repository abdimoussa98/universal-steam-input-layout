//! Writing a scene: what the hand does and when, and the lines that go with it.
use super::{Beat, Input, Kind, Part, Recipe, RecordedInput};
use crate::playground::labels::{STICKS, lift, thumb};
use std::f64::consts::PI;

/// How often a hand that moves is read, in milliseconds.
const FRAME: u64 = 12;
/// As long as a finger is down in a tap.
const TAP: u64 = 70;
/// Long enough to find the way out that is about to be taken, even at a quarter of full speed.
const LOOK: u64 = 240;

/// It begins at once: played slowly, a wait before the first press is seconds in which nothing happens.
#[derive(Default)]
pub(super) struct Script {
    at: u64,
    beats: Vec<Beat>,
    steps: Vec<RecordedInput>,
}
impl Script {
    fn say(mut self, part: Part, act: impl Into<String>, result: &str) -> Self {
        self.beats.push(Beat {
            at: self.at,
            part,
            act: act.into(),
            result: result.into(),
        });
        self
    }
    pub fn enter(self, act: impl Into<String>, result: &str) -> Self {
        self.say(Part::Enter, act, result)
    }
    pub fn using(self, act: impl Into<String>, result: &str) -> Self {
        self.say(Part::Use, act, result)
    }
    /// The first line that leaves comes a moment before the hand does, to see which way out it is going to take.
    pub fn leave(self, act: impl Into<String>, result: &str) -> Self {
        let first = self.beats.iter().all(|beat| beat.part != Part::Leave);
        let look = if first { LOOK } else { 0 };
        self.say(Part::Leave, act, result).wait(look)
    }
    pub fn wait(mut self, ms: u64) -> Self {
        self.at += ms;
        self
    }
    fn input(mut self, input: Input) -> Self {
        self.steps.push(RecordedInput { at: self.at, input });
        self
    }
    pub fn down(self, control: &str) -> Self {
        self.input(Input::control(control, true))
    }
    pub fn up(self, control: &str) -> Self {
        self.input(Input::control(control, false))
    }
    pub fn tap(self, control: &str) -> Self {
        self.down(control).wait(TAP).up(control)
    }
    /// Both at once, for a moment: the quick tap of two buttons.
    pub fn tap_both(self, [first, second]: [&str; 2]) -> Self {
        let held = self.down(first).wait(40).down(second).wait(60);
        held.up(second).wait(30).up(first)
    }
    /// Hold a menu button and click a stick. The menu button is still held afterwards.
    pub fn menu_click(self, menu: &str, stick: &str) -> Self {
        self.down(menu).wait(230).tap(stick).wait(80)
    }
    /// A thumb on a stick or a pad.
    pub fn touch(self, source: &str, position: [f64; 2]) -> Self {
        self.input(thumb(source, position, false))
    }
    pub fn press(self, source: &str, position: [f64; 2]) -> Self {
        self.input(thumb(source, position, true))
    }
    /// Slide under constant pressure, keeping the first region in control.
    pub fn drag(self, pad: &str, from: [f64; 2], to: [f64; 2]) -> Self {
        (1..=18).fold(self, |script, frame| {
            let along = f64::from(frame) / 18.;
            let point = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * along);
            script.wait(FRAME).press(pad, point)
        })
    }
    pub fn lift(self, source: &str, position: [f64; 2]) -> Self {
        self.input(lift(source, position))
    }
    /// A thumb that comes down on the middle for a moment.
    pub fn tap_touch_once(self, source: &str) -> Self {
        let touched = self.touch(source, [0.; 2]).wait(60);
        touched.lift(source, [0.; 2]).wait(60)
    }
    /// A thumb that taps, comes back and stays.
    pub fn tap_touch(self, source: &str) -> Self {
        self.tap_touch_once(source).touch(source, [0.; 2])
    }
    /// A thumb that goes through `path` from 0 to 1 in this many frames. It is still there afterwards.
    pub fn slide(self, source: &str, frames: u32, path: impl Fn(f64) -> [f64; 2]) -> Self {
        (0..=frames).fold(self, |script, frame| {
            let along = f64::from(frame) / f64::from(frames);
            script.touch(source, path(along)).wait(FRAME)
        })
    }
    /// Push both sticks away from each other, and let them spring back.
    pub fn both_sticks(self) -> Self {
        let ([left, right], out) = (STICKS, 0.95);
        let pushed = (1..=6).fold(self, |script, frame| {
            let x = f64::from(frame) / 6. * out;
            script.touch(left, [-x, 0.]).touch(right, [x, 0.]).wait(12)
        });
        let back = pushed.wait(220).lift(left, [0.; 2]);
        back.lift(right, [0.; 2])
    }
    /// Turn the controller: `path` gives its pitch and yaw in degrees from 0 to 1. It is level again afterwards.
    pub fn tilt(self, ms: u32, path: impl Fn(f64) -> [f64; 2]) -> Self {
        /// As often as a controller reports. In slow motion a glide would else come in jumps, as if it were steps.
        const REPORT: u32 = 4;
        let at = |report: u32| path(f64::from(report * REPORT) / f64::from(ms));
        let turned = (1..=ms / REPORT).fold(self, |script, report| {
            let ([pitch, yaw], [was_pitch, was_yaw]) = (at(report), at(report - 1));
            let motion = Input::Motion {
                degrees: [pitch - was_pitch, yaw - was_yaw, 0.],
                duration_ms: REPORT.into(),
            };
            script.wait(REPORT.into()).input(motion)
        });
        turned.input(Input::Recenter)
    }
    /// Rest a thumb on the right stick, where the controller feels it: that is what lets the gyro move the pointer.
    pub fn aim(self, feels: bool) -> Self {
        match feels {
            true => self.touch(STICKS[1], [0.; 2]).wait(120),
            false => self,
        }
    }
    pub fn rest(self, feels: bool) -> Self {
        match feels {
            true => self.lift(STICKS[1], [0.; 2]),
            false => self,
        }
    }
    /// Swing the controller round in a circle a hand would aim with.
    pub fn swing(self) -> Self {
        self.tilt(480, |along| {
            let turn = along * 2. * PI;
            [4.8 * (1. - turn.cos()) * 0.5, 5.6 * turn.sin()]
        })
    }
    /// A wide circle of the pointer, 10 degrees across and 6 up. It sets out slowly, so that the first steps of a gyro
    /// that goes in steps can be told apart, and comes to rest as slowly.
    pub fn waver(self) -> Self {
        self.tilt(1600, |along| {
            let turn = along * along * (3. - 2. * along) * 2. * PI;
            [3. * (1. - turn.cos()), -5. * turn.sin()]
        })
    }
    pub fn done(self, name: &'static str, kind: Kind, layer: Option<&'static str>) -> Recipe {
        Recipe {
            name,
            kind,
            choice: None,
            alternate: false,
            layer,
            end: self.at + 300,
            beats: self.beats,
            steps: self.steps,
        }
    }
}
