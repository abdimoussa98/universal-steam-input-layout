//! What stands on each control: what a tap and a hold of it do now, and what a stick or pad does in each direction.
use super::{gestures::aim_button, names};
use crate::demo::{
    Ahead, Engine, Input, Layout, analog::DIRECTIONS, data::number, pointer::stick_output,
};
use serde::Serialize;
use std::collections::BTreeMap;

/// Every control a hand can press by itself, in the order a page reads best.
pub(super) const BUTTONS: [&str; 21] = [
    "left_trigger/edge",
    "switch/left_bumper",
    "switch/button_menu",
    "switch/button_escape",
    "switch/right_bumper",
    "right_trigger/edge",
    "dpad/dpad_north",
    "dpad/dpad_east",
    "dpad/dpad_south",
    "dpad/dpad_west",
    "button_diamond/button_y",
    "button_diamond/button_b",
    "button_diamond/button_a",
    "button_diamond/button_x",
    "joystick/click",
    "right_joystick/click",
    "switch/button_back_left_upper",
    "switch/button_back_left",
    "switch/button_back_right_upper",
    "switch/button_back_right",
    "switch/button_capture",
];
pub(super) const STICKS: [&str; 2] = ["joystick", "right_joystick"];
pub(super) const PADS: [&str; 3] = ["left_trackpad", "right_trackpad", "center_trackpad"];
/// Where a thumb goes for a press out on the ring, and for a swipe.
const RING: f64 = 0.86;
/// Longer than any window or chain of delays in the layouts.
const SETTLE: u64 = 900;
const SWIPE: f64 = 0.7;
/// Far enough round a pad for a few steps of its wheel: an eighth of a turn.
const TURN: f64 = std::f64::consts::FRAC_PI_4;
const WAYS: [[f64; 2]; 4] = [[0., -1.], [1., 0.], [0., 1.], [-1., 0.]];

/// One thing a control does: the layout's own name for it, and how the page says it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Does {
    pub id: String,
    pub text: String,
    /// The text in as few letters as a keycap has room for.
    pub cap: String,
    pub kind: &'static str,
}
impl Does {
    pub fn new(id: String) -> Self {
        let (text, kind) = names::output(&id);
        let cap = names::cap(&id, &text);
        Self {
            id,
            text,
            cap,
            kind,
        }
    }
}
/// What a stick says instead of a number of touches where the gyro also waits for a bumper or trigger.
pub(super) const HOLD: u8 = 3;
type Maybe = Option<Does>;
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Button {
    pub tap: Maybe,
    /// Only where holding does something else than tapping.
    pub hold: Maybe,
    /// A trigger that answers only at the end of its pull.
    pub full: bool,
    /// The kind of layer that answers it, for its colour.
    pub layer: &'static str,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Stick {
    /// Up, right, down, left.
    pub ways: [Maybe; 4],
    /// What the whole stick steers, where it isn't four keys.
    pub whole: Maybe,
    /// How many touches it takes until resting on it lets the gyro move the pointer: 1, or 2 for a tap first. `HOLD` is
    /// one touch, with a bumper or trigger held.
    pub gyro: u8,
    /// Whether the gyro is on for as long as the thumb that is there stays.
    pub holds: bool,
    /// The kind of layer that has the gyro then, for its colour.
    pub aims: &'static str,
    /// Where a lean starts to count and where the edge is, as shares of the stick's travel.
    pub rings: [f64; 2],
    pub layer: &'static str,
}
/// A pad has two layers of its own: a touch and a press.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Pad {
    pub touch: Maybe,
    pub swipe: [Maybe; 4],
    /// What a second touch at the top or bottom does as it goes round, clockwise and back.
    pub circle: Option<[Maybe; 2]>,
    pub centre: Maybe,
    pub ring: [Maybe; 4],
    /// How far out the centre reaches and the ring begins, as shares of the pad's half.
    pub inner: f64,
    pub outer: f64,
    pub touch_layer: &'static str,
    pub press_layer: &'static str,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Labels {
    pub buttons: BTreeMap<&'static str, Button>,
    pub sticks: BTreeMap<&'static str, Stick>,
    pub pads: BTreeMap<&'static str, Pad>,
}

impl Labels {
    pub fn of(engine: &Engine) -> Self {
        let mut labels = Self::default();
        labels.refresh(engine);
        labels
    }
    /// Ask again for everything a hand could still do. What is held keeps the label it was pressed under, unless a
    /// layer that came up since has it send something else.
    ///
    /// For a moment after a tap a layout ignores some presses. A label is what a press does now, or if that is nothing,
    /// what it does once the timers that are running have run out.
    pub fn refresh(&mut self, engine: &Engine) {
        let ask = Ask::new(engine);
        let later = engine.next_deadline().map(|_| engine.attempt(&[], SETTLE));
        let later = later.as_ref().map(Ask::new);
        if self.buttons.is_empty() {
            let controls = engine.layout.controls();
            let found = BUTTONS.iter().filter(|c| controls.contains(**c));
            self.buttons = found.map(|c| (*c, Button::default())).collect();
        }
        let found: Vec<_> = self.buttons.keys().copied().collect();
        for control in &found {
            if engine.held.contains(*control) {
                if let Some((id, title)) = engine.sending(control) {
                    self.buttons.entry(control).or_default().sends(id, title);
                }
            } else {
                let mut button = ask.button(control);
                if let Some(later) = later.as_ref().filter(|_| button.tap.is_none()) {
                    button = later.button(control);
                }
                self.buttons.insert(control, button);
            }
        }
        for source in STICKS {
            let mut stick = ask.stick(source);
            if let Some(old) = self.sticks.get(source) {
                stick.keep(source, old, engine);
            }
            self.sticks.insert(source, stick);
        }
        for source in PADS.into_iter().filter(|s| has(&engine.layout, s)) {
            if !engine.surfaces.get(source).is_some_and(|s| s.touching) {
                let mut pad = ask.pad(source);
                let deaf = pad.centre.is_none() || pad.ring.iter().any(Option::is_none);
                if let Some(later) = later.as_ref().filter(|_| deaf) {
                    pad.fill(later.pad(source));
                }
                self.pads.insert(source, pad);
            }
        }
    }
}
impl Button {
    /// It is held, and this is what it keeps down.
    fn sends(&mut self, id: String, title: &str) {
        let says = |does: &Maybe| does.as_ref().is_some_and(|d| d.id == id);
        if !says(&self.tap) && !says(&self.hold) {
            *self = Self {
                tap: Some(Does::new(id)),
                layer: names::family(title),
                ..Default::default()
            };
        }
    }
}
impl Stick {
    /// A way that is leaned into keeps its label as well, and the others go with the layer. Which are leaned into is the
    /// layout's to say: a real stick never rests in its exact middle, so its position doesn't tell.
    fn keep(&mut self, source: &str, old: &Self, engine: &Engine) {
        let ways = self.ways.iter_mut().zip(&old.ways).zip(DIRECTIONS);
        for ((way, was), name) in ways {
            let control = format!("{source}/{name}");
            if engine.held.contains(&control) {
                let sends = engine.sending(&control).map(|(id, _)| Does::new(id));
                if let Some(does) = sends.or_else(|| was.clone()) {
                    *way = Some(does);
                }
            }
        }
    }
}
impl Pad {
    /// Take what is missing here from another moment.
    fn fill(&mut self, other: Self) {
        let pressed = self.centre.is_some() || self.ring.iter().any(Option::is_some);
        for (mine, theirs) in self.ring.iter_mut().zip(other.ring) {
            *mine = mine.take().or(theirs);
        }
        self.centre = self.centre.take().or(other.centre);
        self.touch = self.touch.take().or(other.touch);
        self.circle = self.circle.take().or(other.circle);
        if !pressed {
            self.press_layer = other.press_layer;
            [self.inner, self.outer] = [other.inner, other.outer];
        }
    }
}
pub(super) fn has(layout: &Layout, source: &str) -> bool {
    layout.layers.iter().any(|l| l.sources.contains_key(source))
}
/// A swipe lesson must name the output of this pad in this layout.
pub(super) fn swipe_keys(engine: &Engine, source: &str) -> [String; 4] {
    Ask::new(engine)
        .pad(source)
        .swipe
        .map(|key| key.map_or_else(|| "Unbound".into(), |k| k.text))
}

/// One moment of the layout, and what is about to happen in it anyway.
struct Ask<'a> {
    engine: &'a Engine,
    ahead: Ahead,
}
impl<'a> Ask<'a> {
    fn new(engine: &'a Engine) -> Self {
        let ahead = engine.ahead();
        Self { engine, ahead }
    }
    fn does(&self, steps: &[(u64, Input)]) -> Maybe {
        self.engine.outcome(&self.ahead, steps, 60).map(Does::new)
    }
    fn layer(&self, control: &str) -> &'static str {
        names::family(self.engine.answering(control).unwrap_or("Base"))
    }
    fn button(&self, control: &str) -> Button {
        let engine = self.engine;
        let tap = engine.outcome_of(&self.ahead, control, true);
        let hold = engine.outcome_of(&self.ahead, control, false);
        let mut label = Button {
            hold: hold.filter(|h| tap.as_ref() != Some(h)).map(Does::new),
            tap: tap.map(Does::new),
            full: false,
            layer: self.layer(control),
        };
        if let Some(source) = control.strip_suffix("/edge") {
            let (mode, settings, _) = engine.effective(source);
            let output = settings.get("output_trigger").filter(|o| *o != "0");
            if let Some(output) = output.filter(|_| mode == "trigger" && label.tap.is_none()) {
                label.tap = Some(Does::new(format!("trigger {output}")));
            } else if label.tap.is_some() {
                let source = source.into();
                label.full = self
                    .does(&[(0, Input::Trigger { source, value: 0.5 })])
                    .is_none();
            }
        }
        label
    }
    fn stick(&self, source: &str) -> Stick {
        let engine = self.engine;
        let (mode, settings, _) = engine.effective(source);
        let whole = match mode.as_str() {
            "joystick_mouse" => Some("pointer".into()),
            "joystick_move" => Some(format!("stick {}", stick_output(source, &settings))),
            _ => None,
        };
        let (touch, lift) = (thumb(source, [0.; 2], false), lift(source, [0.; 2]));
        // Both thumbs can have the gyro on, each for itself. So each stick is asked without the other.
        let on = |stick: &str| engine.surfaces.get(stick).is_some_and(|s| s.touching);
        let others = STICKS
            .into_iter()
            .filter(|other| *other != source && on(other));
        let without: Vec<_> = others.map(|o| (20, self::lift(o, [0.; 2]))).collect();
        let opens = |steps: &[(u64, Input)]| {
            let steps: Vec<_> = steps.iter().chain(&without).cloned().collect();
            let after = engine.attempt(&steps, 20);
            after.aims().map(names::family)
        };
        let now = match without.is_empty() {
            true => engine.aims().map(names::family),
            false => opens(&[]),
        };
        let holds = now.is_some() && on(source) && opens(&[(0, lift.clone())]).is_none();
        let twice = [(0, touch.clone()), (60, lift), (60, touch.clone())];
        let held = [
            (0, Input::control(aim_button(&engine.layout), true)),
            (0, touch),
        ];
        let hold = engine.layout.holds_gyro() && engine.wears("Gyro");
        let ways = [(1, &twice[..1]), (HOLD, &held[..]), (2, &twice[..])];
        let mut ways = ways.into_iter().filter(|(way, _)| *way != HOLD || hold);
        let opened = now
            .is_none()
            .then(|| ways.find_map(|(way, steps)| Some((way, opens(steps)?))));
        let opened = opened.flatten();
        Stick {
            ways: WAYS.map(|way| self.does(&[(0, thumb(source, way, false))])),
            whole: whole.map(Does::new),
            gyro: opened.map_or(0, |(way, _)| way),
            holds,
            aims: opened.map(|(_, layer)| layer).or(now).unwrap_or_default(),
            rings: rings(engine, source),
            layer: self.layer(&format!("{source}/dpad_north")),
        }
    }
    fn pad(&self, source: &str) -> Pad {
        let engine = self.engine;
        let land = |position| (0, thumb(source, position, false));
        let touched = engine.attempt(&[land([0.; 2])], 0).effective(source).0;
        let (inner, outer) = engine.press_ranges(source);
        let mut label = Pad {
            inner,
            outer,
            touch_layer: self.layer(&format!("{source}/dpad_north")),
            press_layer: self.layer(&format!("{source}/click")),
            ..Default::default()
        };
        if touched == "absolute_mouse" {
            label.touch = Some(Does::new("pointer".into()));
            // A quick tap, then a touch near the top.
            let again = [
                land([0.; 2]),
                (60, lift(source, [0.; 2])),
                (50, thumb(source, at(0, RING), false)),
            ];
            let round = engine.attempt(&again, 0).effective(source).0 == "scrollwheel";
            label.circle = round.then(|| [TURN, -TURN].map(|by| self.round(&again, source, by)));
        }
        for way in 0..4 {
            if touched == "2dscroll" {
                let swipe = thumb(source, at(way, SWIPE), false);
                label.swipe[way] = self.does(&[land([0.; 2]), (20, swipe)]);
            }
            label.ring[way] = self.press(source, at(way, RING));
        }
        label.centre = self.press(source, [0.; 2]);
        label
    }
    /// What going round a pad does, after the touches that begin it. The first step only says where the thumb is.
    fn round(&self, begun: &[(u64, Input)], source: &str, by: f64) -> Maybe {
        let to = |angle: f64| {
            let at = [RING * angle.sin(), -RING * angle.cos()];
            (20, thumb(source, at, false))
        };
        let steps = begun.iter().cloned().chain([to(by), to(2. * by)]);
        self.does(&steps.collect::<Vec<_>>())
    }
    fn press(&self, source: &str, position: [f64; 2]) -> Maybe {
        self.does(&[
            (0, thumb(source, position, false)),
            (20, thumb(source, position, true)),
        ])
    }
}
fn at(way: usize, reach: f64) -> [f64; 2] {
    WAYS[way].map(|v| v * reach)
}
pub(super) fn thumb(source: &str, position: [f64; 2], click: bool) -> Input {
    Input::Surface {
        source: source.into(),
        position,
        touching: true,
        click,
    }
}
pub(super) fn lift(source: &str, position: [f64; 2]) -> Input {
    Input::Surface {
        source: source.into(),
        position,
        touching: false,
        click: false,
    }
}
fn rings(engine: &Engine, source: &str) -> [f64; 2] {
    let (mode, settings, _) = engine.effective(source);
    let dead = match mode.as_str() {
        "dpad" => number(&settings, "deadzone", 13276.),
        _ => number(&settings, "deadzone_inner_radius", 3280.),
    };
    [dead / 32767., engine.ring_radius(source) / 32767.]
}
