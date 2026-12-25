//! Whose turn it is. With nothing to choose, the controller that was used last plays.
use super::{Device, InputFrame};
use std::collections::BTreeMap;

/// How long the one that plays has been left alone before another can take its place, in milliseconds. One controller can
/// be there twice, as itself and as the one Steam makes of it: both report the same press.
const REST_MS: f64 = 500.;
/// A pull or a lean that nobody does by laying a controller down, in thousandths.
const MEANT: u16 = 400;

impl InputFrame {
    /// Whether a hand is doing something with it.
    pub fn used(&self) -> bool {
        // The last two are the triggers, which can rest a little pulled.
        let some = |all: &[Option<bool>]| all.contains(&Some(true));
        let stick = |xy: &[i16; 2]| xy.iter().any(|v| v.unsigned_abs() > MEANT);
        self.buttons[..14].contains(&true)
            || self.triggers.iter().any(|pull| *pull > MEANT)
            || some(&self.touches)
            || some(&self.pad_clicks)
            || some(&self.back_buttons)
            || some(&[self.touchpad_click, self.mute])
            || self.pads.iter().flatten().any(|pad| pad.touching)
            || self.touchpad.as_ref().is_some_and(|pad| pad.touching)
            || self.stick_positions.iter().flatten().any(stick)
    }
}
#[derive(Default)]
pub struct Turns {
    /// Who was in use when they were last looked at.
    seen: BTreeMap<String, bool>,
    last: f64,
}
impl Turns {
    /// The controller that plays from now on, if it isn't the one that does. `own` are those the page reads itself: they
    /// report all they have, so they come before a browser's gamepads.
    pub fn next(
        &mut self,
        devices: &[Device],
        playing: Option<&str>,
        own: impl Fn(&str) -> bool,
        now: f64,
    ) -> Option<String> {
        let before = std::mem::take(&mut self.seen);
        for device in devices.iter().filter(|d| d.standard) {
            self.seen.insert(device.id.clone(), device.input.used());
        }
        if playing.is_some_and(|id| self.seen.get(id) == Some(&true)) {
            self.last = now;
        }
        let rests = playing.is_none_or(|_| now - self.last > REST_MS);
        let better = |id: &str| own(id) && !playing.is_some_and(&own);
        let fresh = |id: &str| self.seen[id] && before.get(id) != Some(&true);
        let mut takers = self
            .seen
            .keys()
            .filter(|id| playing != Some(id.as_str()) && fresh(id) && (rests || better(id)));
        let first = takers.next()?;
        let taker = takers.find(|id| own(id)).filter(|_| !own(first));
        let taker = taker.unwrap_or(first).clone();
        self.last = now;
        Some(taker)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Control, PadContact};

    fn pad(id: &str, held: bool) -> Device {
        let mut input = InputFrame::default();
        input.buttons[Control::A as usize] = held;
        Device {
            input,
            id: id.into(),
            name: id.into(),
            standard: true,
            held: [false; 2],
        }
    }
    fn next(turns: &mut Turns, now: f64, playing: Option<&str>, all: &[(&str, bool)]) -> String {
        let devices: Vec<_> = all.iter().map(|(id, held)| pad(id, *held)).collect();
        let own = |id: &str| id.starts_with("own");
        let next = turns.next(&devices, playing, own, now);
        next.unwrap_or_default()
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn the_last_one_used_plays() {
        let turns = &mut Turns::default();
        let both = |a, b| [("a", a), ("b", b)];
        assert_eq!(
            next(turns, 0., None, &both(false, false)),
            "",
            "lying there"
        );
        assert_eq!(next(turns, 16., None, &both(false, true)), "b");
        assert_eq!(next(turns, 32., Some("b"), &both(true, true)), "", "held");
        assert_eq!(
            next(turns, 900., Some("b"), &both(true, false)),
            "",
            "no new press"
        );
        assert_eq!(next(turns, 916., Some("b"), &both(false, false)), "");
        assert_eq!(next(turns, 932., Some("b"), &both(true, false)), "a");
        assert_eq!(
            next(turns, 948., Some("a"), &both(true, false)),
            "",
            "it plays"
        );
        assert_eq!(
            next(turns, 964., None, &both(true, false)),
            "",
            "until its next press"
        );
        let mut unknown = pad("c", true);
        unknown.standard = false;
        assert_eq!(
            turns.next(&[unknown], None, |_| false, 2000.),
            None,
            "not without its map"
        );
    }
    /// Steam's stand-in and the browser's own gamepad press what the one that the page reads presses.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn one_controller_that_is_there_twice_plays_once() {
        let turns = &mut Turns::default();
        let both = |all: [bool; 2]| [("a stand-in", all[0]), ("own", all[1])];
        assert_eq!(next(turns, 0., None, &both([true, true])), "own", "at once");
        for (now, held) in [
            (16., [false, true]),
            (32., [true, false]),
            (90., [false; 2]),
        ] {
            assert_eq!(next(turns, now, Some("own"), &both(held)), "", "{now}");
        }
        let turns = &mut Turns::default();
        assert_eq!(next(turns, 0., None, &both([true, false])), "a stand-in");
        let better = next(turns, 8., Some("a stand-in"), &both([true, true]));
        assert_eq!(better, "own", "a moment later");
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn a_hand_is_told_from_a_controller_that_lies_there() {
        let with = |change: &dyn Fn(&mut InputFrame)| {
            let mut frame = InputFrame::default();
            change(&mut frame);
            frame.used()
        };
        let touching = |touching| PadContact {
            touching,
            position: [900, 0],
        };
        assert!(!with(&|_| ()));
        assert!(!with(&|f| f.stick_positions[0] = Some([90, -120])), "drift");
        assert!(!with(&|f| (f.triggers[1], f.buttons[15]) = (12, true)));
        assert!(!with(&|f| f.pads[0] = Some(touching(false))));
        assert!(with(&|f| f.stick_positions[1] = Some([0, -700])));
        assert!(with(&|f| f.triggers[0] = 800));
        assert!(with(&|f| f.touches[1] = Some(true)));
        assert!(with(&|f| f.pads[1] = Some(touching(true))));
        assert!(with(&|f| f.pad_clicks[1] = Some(true)));
        assert!(with(&|f| f.back_buttons[3] = Some(true)));
        assert!(with(&|f| f.buttons[Control::R1 as usize] = true));
    }
}
