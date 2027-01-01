//! A real controller's reports as the same inputs the drawn one gives.
use super::{
    Playground,
    hands::{Move, PAD, Thumb},
    pad_intent::PadIntent,
};
use crate::{
    core::{Control, InputFrame, PadContact},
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
const STICKS: [&str; 2] = ["joystick", "right_joystick"];
const PADS: [&str; 2] = ["left_trackpad", "right_trackpad"];
const TOUCHPAD: &str = "center_trackpad";
const MUTE: &str = "switch/button_capture";
/// The name of turning the controller, beside those of its controls.
pub(super) const GYRO: &str = "gyro";
/// How far from its middle a stick may rest without a thumb on it. The layouts' own dead zones are at least twice this.
const DRIFT: f64 = 0.05;

/// The controller in the hand.
#[derive(Default)]
pub(super) struct Real {
    /// What it reported last, as far as the layout was told.
    pub last: Option<InputFrame>,
    pub(super) pad_intents: [PadIntent; 2],
    /// A report of it, for what it has. The layout can start afresh, and that stays the same.
    has: Option<InputFrame>,
    /// A hand was doing something with it when it last reported.
    used: bool,
    /// How far it has turned since the layout was last told, in degrees, and in how many microseconds.
    turned: ([f64; 3], u64),
    id: Option<String>,
}
/// Whether a controller that reports this has that control, as far as the reports say.
fn has(frame: &InputFrame, control: &str) -> bool {
    let (source, input) = control.split_once('/').unwrap_or((control, ""));
    if let Some(side) = STICKS.iter().position(|stick| *stick == source) {
        return input != "touch" || frame.touches[side].is_some();
    }
    if let Some(side) = PADS.iter().position(|pad| *pad == source) {
        return frame.pads[side].is_some();
    }
    if let Some(back) = BACK.iter().position(|name| *name == control) {
        return frame.back_buttons[back].is_some();
    }
    match source {
        GYRO => frame.motion.is_some(),
        TOUCHPAD => frame.touchpad.is_some(),
        _ if control == MUTE => frame.mute.is_some(),
        "left_trigger" | "right_trigger" => true,
        _ => BUTTONS.iter().any(|(_, name)| *name == control),
    }
}
impl Real {
    pub(super) fn observe(&mut self, engine: &crate::demo::Engine, input: &Input) {
        let Input::Surface {
            source,
            position,
            touching,
            ..
        } = input
        else {
            return;
        };
        let Some(side) = PADS.iter().position(|&pad| pad == source) else {
            return;
        };
        let pad = PadContact {
            touching: *touching,
            position: position.map(|v| (v * 1000.).round() as i16),
        };
        self.contact(engine, side, &pad);
    }

    pub(super) fn contact(&mut self, engine: &crate::demo::Engine, side: usize, pad: &PadContact) {
        // PadIntent uses this flag only on a fresh landing.
        let second =
            side == 1 && pad.touching && engine.stack_titles().contains(&"RTP: Double Tap");
        self.pad_intents[side].report(engine.now, pad, second);
    }

    pub(super) fn pad_overlay(&self, source: &str, now: u64) -> Option<&'static str> {
        let side = PADS.iter().position(|name| *name == source)?;
        self.pad_intents[side].overlay(now)
    }
}
impl Playground {
    /// Whether the page's pointer plays this control: any while no real controller reports, and what that doesn't have.
    pub(super) fn free(&self, control: &str) -> bool {
        !self.live || self.real.has.as_ref().is_none_or(|f| !has(f, control))
    }
    /// Whether a stick is moved by the page's hands, or by a controller that goes through them.
    fn by_hand(&self, control: &str) -> bool {
        let source = control.split('/').next().unwrap_or(control);
        self.free(control) || STICKS.contains(&source) && self.free(&format!("{source}/touch"))
    }
    /// What the layout has and the controller that plays doesn't.
    pub(super) fn beyond(&self) -> Vec<String> {
        if !self.live || self.real.has.is_none() {
            return vec![];
        }
        let controls = self.session.engine.layout.controls();
        // A pad is one thing to reach, whatever there is to do on it.
        let whole = |control: String| match control.split_once('/') {
            Some((source, _)) if source.ends_with("trackpad") => source.into(),
            _ => control,
        };
        let drawn = |control: &String| {
            let (source, input) = control.split_once('/').unwrap_or((control, ""));
            source != "switch" || input.starts_with("button_") || input.ends_with("bumper")
        };
        let controls = controls.into_iter().filter(drawn).map(whole);
        let controls = controls.chain([GYRO.into()]).filter(|c| self.free(c));
        let all: std::collections::BTreeSet<_> = controls.collect();
        all.into_iter().collect()
    }
    /// This controller plays from now on, or none. What another one held is let go.
    pub fn played_by(&mut self, id: Option<&str>) {
        if self.real.id.as_deref() != id {
            self.set_live(false);
            self.set_live(id.is_some());
            self.real.id = id.map(Into::into);
        }
    }
    /// The controller that is up.
    pub fn controller(&self) -> &str {
        &self.catalog[self.selection].controller
    }
    /// Put this controller up, in the variant that is up now, and with the gyro of now if it has that.
    pub fn show(&mut self, controller: &str) {
        let now = &self.catalog[self.selection];
        let layouts = self.catalog.iter().enumerate();
        let same = layouts.filter(|(_, l)| l.controller == controller && l.variant == now.variant);
        if now.controller != controller
            && let Some((index, _)) = same.min_by_key(|(_, l)| l.gyro != now.gyro)
        {
            self.choose(index);
        }
    }
    /// The hands that were there while the layout was paused, as they are now.
    pub(super) fn settle_hands(&mut self) {
        let engine = &self.session.engine;
        for input in self
            .hands
            .settle_all(engine, |control| self.by_hand(control))
        {
            self.session.input(input);
        }
    }
    pub fn hardware(&mut self, frame: InputFrame) {
        let used = frame.used();
        let before = std::mem::replace(&mut self.real.used, used);
        self.real.has = Some(frame.clone());
        // A new press ends what plays by itself, as one on the page does.
        if self.session.replaying && used && !before {
            self.reset();
        }
        if self.session.paused || self.session.replaying {
            return;
        }
        let old = self.real.last.clone().unwrap_or_default();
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
        self.touchpad(&old, &frame);
        self.turn(&old, &frame);
        self.real.last = Some(frame);
    }
    fn buttons(&mut self, old: &InputFrame, frame: &InputFrame) {
        let front = BUTTONS.map(|(control, name)| (name, old.down(control), frame.down(control)));
        let back = |side: usize| {
            let down = |f: &InputFrame| f.back_buttons[side].unwrap_or(false);
            (BACK[side], down(old), down(frame))
        };
        let mute = [(MUTE, old.mute == Some(true), frame.mute == Some(true))];
        let all = front.into_iter().chain((0..4).map(back)).chain(mute);
        for (name, was, down) in all {
            let stick = name.strip_suffix("/click");
            if was != down && !stick.is_some_and(|stick| self.leans(stick, frame)) {
                self.session.input(Input::control(name, down));
            }
        }
    }
    /// Whether this is a stick that can't say when it is touched.
    fn leans(&self, stick: &str, frame: &InputFrame) -> bool {
        !has(frame, &format!("{stick}/touch"))
    }
    /// A stick that can't say when it is touched is never felt as a touch, and the page's pointer can touch it meanwhile.
    fn lean(&mut self, old: &InputFrame, frame: &InputFrame, side: usize) {
        let source = STICKS[side];
        let at = |frame: &InputFrame| {
            let at = frame.stick_positions[side].unwrap_or_default();
            let at = at.map(|v| f64::from(v) / 1000.);
            (at[0].hypot(at[1]) > DRIFT).then_some(at)
        };
        let click = |frame: &InputFrame| frame.down([Control::L3, Control::R3][side]);
        let mut moves = vec![];
        match (at(old), at(frame)) {
            (was, Some(position)) if was != Some(position) => {
                let press = true;
                let thumb = Thumb { position, press };
                moves.push(Move::Thumb(source.into(), PAD.into(), thumb));
            }
            (Some(_), None) => moves.push(Move::Lift(source.into(), PAD.into())),
            _ => {}
        }
        let control = format!("{source}/click");
        match (click(old), click(frame)) {
            (false, true) => moves.push(Move::Hold(control, PAD.into())),
            (true, false) => moves.push(Move::LetGo(control, PAD.into())),
            _ => {}
        }
        for change in moves {
            for input in self.hands.apply(&change, &self.session.engine) {
                self.session.input(input);
            }
        }
    }
    fn stick(&mut self, old: &InputFrame, frame: &InputFrame, side: usize) {
        if self.leans(STICKS[side], frame) {
            return self.lean(old, frame, side);
        }
        if old.stick_positions[side] == frame.stick_positions[side]
            && old.touches[side] == frame.touches[side]
        {
            return;
        }
        let position = frame.stick_positions[side].unwrap_or_default();
        self.session.input(Input::Surface {
            source: STICKS[side].into(),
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
        let engine = &self.session.engine;
        self.real.contact(engine, side, pad);
        let surface = engine.surfaces.get(PADS[side]);
        let pressed = surface.is_some_and(|s| s.click);
        // A completed swipe or an active wheel owns this contact through lift.
        // Motion alone never suppresses a press, even with the click map hidden.
        let click = frame.pad_pressed(side, 500, pressed)
            && !surface.is_some_and(|s| s.swiped.is_some())
            && !(side == 1 && engine.effective(PADS[side]).0 == "scrollwheel");
        self.rest_on(PADS[side], pad, click);
    }
    fn touchpad(&mut self, old: &InputFrame, frame: &InputFrame) {
        let of = |frame: &InputFrame| (frame.touchpad.clone(), frame.touchpad_click);
        if let (Some(pad), click) = of(frame)
            && of(old) != of(frame)
        {
            self.rest_on(TOUCHPAD, &pad, click == Some(true));
        }
    }
    fn rest_on(&mut self, source: &str, pad: &PadContact, click: bool) {
        self.session.input(Input::Surface {
            source: source.into(),
            position: pad.position.map(|v| f64::from(v) / 1000.),
            touching: pad.touching,
            click,
        });
    }
    fn turn(&mut self, old: &InputFrame, frame: &InputFrame) {
        let (Some(sample), Some(previous)) = (&frame.motion, &old.motion) else {
            return;
        };
        let Some(us) = sample.elapsed_us(previous) else {
            self.real.turned = Default::default();
            return;
        };
        let (far, time) = &mut self.real.turned;
        for (i, far) in far.iter_mut().enumerate() {
            *far += f64::from(sample.rate[i] - self.bias[i]) * us as f64 / 1e9;
        }
        *time += us;
        // The layout counts in whole milliseconds. What is left of one waits for the next report, so that no speed is off.
        let duration_ms = *time / 1000;
        if duration_ms == 0 {
            return;
        }
        let share = (duration_ms * 1000) as f64 / *time as f64;
        let degrees = far.map(|far| far * share);
        *far = far.map(|far| far * (1. - share));
        *time %= 1000;
        self.session.input(Input::Motion {
            degrees,
            duration_ms,
        });
    }
    /// The controller stopped reporting: nothing it held is held any more.
    pub fn lost(&mut self) {
        if self.real.has.take().is_some() {
            self.reset();
        }
    }
    /// Take the motion a resting controller reports now as none.
    pub fn calibrate(&mut self) {
        let motion = self.real.has.as_ref().and_then(|f| f.motion.as_ref());
        self.bias = motion.map_or([0; 3], |sample| std::array::from_fn(|i| sample.rate[i]));
    }
}
