//! Everything that holds the drawn controller at once: the mouse, fingers, the keyboard and latches.
//!
//! Hands only say what is held. Settling a control compares that with the layout and gives the difference as inputs,
//! so a control that two hands hold is let go when the last of them leaves.
use super::gestures::AUTO;
use crate::demo::{Engine, Input};
use std::collections::{BTreeMap, BTreeSet};

/// The hand that keeps holding until it is told to let go.
pub(super) const LATCH: &str = "latch";
/// A real controller whose sticks can't say that they are touched. It leans them as the page's pointer does.
pub(super) const PAD: &str = "pad";

#[derive(Clone, Debug)]
pub(super) enum Move {
    Hold(String, String),
    LetGo(String, String),
    Thumb(String, String, Thumb),
    Lift(String, String),
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Thumb {
    pub position: [f64; 2],
    /// Whether it leans the stick or clicks the pad, as the page's pointer does to click. The layout then feels no touch.
    /// A thumb that isn't pressing is felt, and a stick follows it.
    pub press: bool,
}
#[derive(Clone, Default)]
pub(super) struct Hands {
    held: BTreeMap<String, BTreeSet<String>>,
    /// Who is on each stick and pad, the last to come first.
    thumbs: BTreeMap<String, Vec<(String, Thumb)>>,
}
impl Hands {
    /// A recorded touch must survive an exit probe that clicks the same
    /// stick. Otherwise releasing R3 also lifts the thumb that owns Held Gyro.
    pub(super) fn resting(engine: &Engine) -> Self {
        let mut hands = Self::default();
        for (source, touch) in &engine.surfaces {
            if touch.touching {
                let thumb = Thumb {
                    position: touch.position,
                    press: touch.numb || touch.click,
                };
                hands
                    .thumbs
                    .insert(source.clone(), vec![(LATCH.into(), thumb)]);
            }
        }
        hands
    }
    pub fn latched(&self) -> impl Iterator<Item = &String> {
        let held = self.held.iter().filter(|(_, hands)| hands.contains(LATCH));
        held.map(|(control, _)| control)
    }
    pub fn parked(&self) -> impl Iterator<Item = &String> {
        let latch = |thumbs: &Vec<(String, Thumb)>| thumbs.iter().any(|(hand, _)| hand == LATCH);
        let thumbs = self.thumbs.iter().filter(move |(_, t)| latch(t));
        thumbs.map(|(source, _)| source)
    }
    fn holds(&self, control: &str) -> bool {
        self.held.contains_key(control)
    }
    fn top(&self, source: &str) -> Option<Thumb> {
        let thumbs = self.thumbs.get(source)?;
        // A pointer that only touches a stick doesn't put it upright under the thumb that leans it.
        let pad = thumbs.iter().find(|(hand, _)| hand == PAD);
        pad.or(thumbs.first()).map(|(_, thumb)| *thumb)
    }
    /// Whether a thumb rests on a stick or pad. A gesture the page does is done with one, also where it clicks the stick.
    fn feels(&self, source: &str) -> bool {
        let thumbs = self.thumbs.get(source).into_iter().flatten();
        let click = self.held.get(&format!("{source}/click"));
        thumbs.into_iter().any(|(_, thumb)| !thumb.press)
            || self.holds(&format!("{source}/touch"))
            || click.is_some_and(|hands| hands.contains(AUTO))
    }
    /// Take a move into account and say what the layout should be told.
    pub fn apply(&mut self, change: &Move, engine: &Engine) -> Vec<Input> {
        match change {
            Move::Hold(control, hand) => {
                let hands = self.held.entry(control.clone()).or_default();
                hands.insert(hand.clone());
                self.settle(control, engine)
            }
            Move::LetGo(control, hand) => {
                if let Some(hands) = self.held.get_mut(control) {
                    hands.remove(hand);
                }
                self.held.retain(|_, hands| !hands.is_empty());
                self.settle(control, engine)
            }
            Move::Thumb(source, hand, thumb) => {
                let thumbs = self.thumbs.entry(source.clone()).or_default();
                match thumbs.iter_mut().find(|(owner, _)| owner == hand) {
                    Some((_, old)) => *old = *thumb,
                    None => thumbs.insert(0, (hand.clone(), *thumb)),
                }
                self.settle(source, engine)
            }
            Move::Lift(source, hand) => {
                if let Some(thumbs) = self.thumbs.get_mut(source) {
                    thumbs.retain(|(owner, _)| owner != hand);
                }
                self.thumbs.retain(|_, thumbs| !thumbs.is_empty());
                self.settle(source, engine)
            }
        }
    }
    /// What a hand holds, as the moves that let go of it.
    pub fn leaving(&self, hand: &str) -> Vec<Move> {
        let held = self.held.iter().filter(|(_, hands)| hands.contains(hand));
        let on = |thumbs: &[(String, Thumb)]| thumbs.iter().any(|(owner, _)| owner == hand);
        let thumbs = self.thumbs.iter().filter(|(_, thumbs)| on(thumbs));
        let thumbs = thumbs.map(|(source, _)| Move::Lift(source.clone(), hand.into()));
        let held = held.map(|(control, _)| Move::LetGo(control.clone(), hand.into()));
        thumbs.chain(held).collect()
    }
    pub fn names(&self) -> BTreeSet<String> {
        let thumbs = self.thumbs.values().flatten().map(|(hand, _)| hand);
        self.held
            .values()
            .flatten()
            .chain(thumbs)
            .cloned()
            .collect()
    }
    /// Everything the layout has wrong about these hands, after a time in which it wasn't told. `theirs` says which of
    /// the controls are for these hands.
    pub fn settle_all(&self, engine: &Engine, theirs: impl Fn(&str) -> bool) -> Vec<Input> {
        let source = |control: &String| control.split_once('/').map(|(s, _)| s.to_owned());
        let on_pad = |control: &String| control.contains("trackpad");
        let mut all: BTreeSet<String> = engine
            .held
            .iter()
            .chain(self.held.keys())
            .cloned()
            .collect();
        all.retain(|control| !on_pad(control) && !control.ends_with("_trigger/click"));
        let mut all: BTreeSet<String> = all
            .into_iter()
            .map(|c| {
                if stick_of(&c).is_some() {
                    source(&c).unwrap_or(c)
                } else {
                    c
                }
            })
            .collect();
        all.extend(engine.surfaces.keys().chain(self.thumbs.keys()).cloned());
        all.iter()
            .filter(|control| theirs(control))
            .flat_map(|control| self.settle(control, engine))
            .collect()
    }
    fn settle(&self, control: &str, engine: &Engine) -> Vec<Input> {
        if let Some(source) = stick_of(control) {
            return self.settle_stick(source, engine);
        }
        if control.ends_with("trackpad") {
            return self.settle_pad(control, engine);
        }
        let down = self.holds(control);
        if engine.held.contains(control) == down {
            return vec![];
        }
        vec![Input::control(control, down)]
    }
    fn settle_stick(&self, source: &str, engine: &Engine) -> Vec<Input> {
        let lean = self.top(source);
        let click = self.holds(&format!("{source}/click"));
        let on = click || lean.is_some() || self.holds(&format!("{source}/touch"));
        let now = Contact {
            position: lean.unwrap_or_default().position,
            on,
            click,
        };
        self.settle_surface(source, now, engine)
    }
    fn settle_pad(&self, source: &str, engine: &Engine) -> Vec<Input> {
        let last = || engine.surfaces.get(source).map(|s| s.position);
        let top = self.top(source);
        let now = Contact {
            position: top.map(|t| t.position).or_else(last).unwrap_or_default(),
            on: top.is_some(),
            click: top.is_some_and(|t| t.press),
        };
        self.settle_surface(source, now, engine)
    }
    /// A thumb is there before it clicks, and it lifts last. The pointer's click has one too, which isn't felt.
    fn settle_surface(&self, source: &str, now: Contact, engine: &Engine) -> Vec<Input> {
        let Contact {
            position,
            on,
            click,
        } = now;
        let old = engine.surfaces.get(source).cloned().unwrap_or_default();
        let felt = self.feels(source);
        let mut steps = vec![];
        if on && old.numb == felt {
            let source = source.into();
            steps.push(Input::Feel { source, on: felt });
        }
        if (old.position, old.touching, old.click) == (position, on, click) {
            return steps;
        }
        let put = |touching, click| Input::Surface {
            source: source.into(),
            position,
            touching,
            click,
        };
        if (click && !old.touching) || (old.click && !on) {
            steps.push(put(true, false));
        }
        steps.push(put(on, click));
        steps
    }
}
/// What is on a stick or pad when all hands are taken together.
struct Contact {
    position: [f64; 2],
    on: bool,
    click: bool,
}
fn stick_of(control: &str) -> Option<&str> {
    let source = control.split_once('/').map_or(control, |(s, _)| s);
    source.ends_with("joystick").then_some(source)
}
