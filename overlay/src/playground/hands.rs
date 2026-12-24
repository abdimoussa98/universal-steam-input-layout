//! Everything that holds the drawn controller at once: the mouse, fingers, the keyboard and latches.
//!
//! Hands only say what is held. Settling a control compares that with the layout and gives the difference as inputs,
//! so a control that two hands hold is let go when the last of them leaves.
use super::labels::{lift, thumb};
use crate::demo::{Engine, Input};
use std::collections::{BTreeMap, BTreeSet};

/// The hand that keeps holding until it is told to let go.
pub(super) const LATCH: &str = "latch";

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
    pub press: bool,
}
#[derive(Clone, Default)]
pub(super) struct Hands {
    held: BTreeMap<String, BTreeSet<String>>,
    /// Who is on each stick and pad, the last to come first.
    thumbs: BTreeMap<String, Vec<(String, Thumb)>>,
}
impl Hands {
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
        self.thumbs.get(source)?.first().map(|(_, thumb)| *thumb)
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
    /// Everything the layout has wrong about these hands, after a time in which it wasn't told.
    pub fn settle_all(&self, engine: &Engine) -> Vec<Input> {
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
    /// A thumb that clicks or tilts a stick is also touching it, and it lifts last.
    fn settle_stick(&self, source: &str, engine: &Engine) -> Vec<Input> {
        let lean = self.top(source);
        let click = self.holds(&format!("{source}/click"));
        let touching = click || lean.is_some() || self.holds(&format!("{source}/touch"));
        let position = lean.unwrap_or_default().position;
        let clicked = engine.held.contains(&format!("{source}/click"));
        let state = engine.surfaces.get(source);
        let same = |s: &crate::demo::Surface| s.position == position && s.touching == touching;
        let still = state.map_or(!touching, same);
        if still && clicked == click {
            return vec![];
        }
        let put = |touching, click| Input::Surface {
            source: source.into(),
            position,
            touching,
            click,
        };
        let touched = state.is_some_and(|s| s.touching);
        let mut steps = vec![];
        if (click && !touched) || (clicked && !touching) {
            steps.push(put(true, false));
        }
        steps.push(put(touching, click));
        steps
    }
    fn settle_pad(&self, source: &str, engine: &Engine) -> Vec<Input> {
        let old = engine.surfaces.get(source).filter(|s| s.touching);
        let Some(now) = self.top(source) else {
            // The button under the pad comes up before the thumb leaves it.
            let up = old
                .filter(|s| s.click)
                .map(|s| thumb(source, s.position, false));
            return up
                .into_iter()
                .chain(old.map(|s| lift(source, s.position)))
                .collect();
        };
        if old.is_some_and(|s| s.position == now.position && s.click == now.press) {
            return vec![];
        }
        let lands = old.is_none() && now.press;
        let land = lands.then(|| thumb(source, now.position, false));
        land.into_iter()
            .chain([thumb(source, now.position, now.press)])
            .collect()
    }
}
fn stick_of(control: &str) -> Option<&str> {
    let source = control.split_once('/').map_or(control, |(s, _)| s);
    source.ends_with("joystick").then_some(source)
}
