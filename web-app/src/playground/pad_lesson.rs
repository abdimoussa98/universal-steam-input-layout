//! Direct manipulation in the Guide uses a separate copy of the selected layout.
use super::{Playground, hardware::Real, labels::PADS, view};
use crate::{core::PadContact, demo::Engine};
use serde_json::{Value, json};

pub(crate) struct PadLesson {
    engine: Engine,
    real: Real,
}

impl PadLesson {
    pub(crate) fn new(play: &Playground) -> Self {
        Self {
            engine: play.example(),
            real: Real::default(),
        }
    }

    /// An empty position is a lift. Repeated reports advance the clock while a thumb rests.
    pub(crate) fn sample(&mut self, right: bool, now: u32, at: &[f64], click: bool) -> Value {
        self.at_source(PADS[usize::from(right)], now, at, click)
    }

    pub(crate) fn at_source(&mut self, source: &str, now: u32, at: &[f64], click: bool) -> Value {
        let Some(side) = PADS.iter().position(|&pad| pad == source) else {
            return Value::Null;
        };
        let e = &mut self.engine;
        e.advance_to(u64::from(now));
        let touching = at.len() == 2;
        let position = match at {
            [x, y] => [*x, *y],
            _ => [0., 0.],
        };
        let pad = PadContact {
            touching,
            position: position.map(|v| (v * 1000.).round() as i16),
        };
        if side < 2 {
            self.real.contact(e, side, &pad);
        }
        let wheel = e.output.wheel;
        e.surface(source, position, touching, click && touching);
        let gate = e
            .countdowns()
            .into_iter()
            .find(|c| c.layer == "RTP: Double Tap");
        let progress = gate.map(|c| c.progress(e.now as f64));
        let mut state = view::surfaces(e, &self.real);
        json!({"contact": state[source].take(), "progress": progress, "wheel": e.output.wheel - wheel})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_contacts_are_isolated() {
        let play = Playground::new();
        let mut guide = PadLesson::new(&play);
        for right in [false, true] {
            let state = guide.sample(right, 0, &[0.735, 0.], true);
            assert_eq!(state["contact"]["capture"], "middle");
            let state = guide.sample(right, 60, &[0.95, 0.], true);
            assert_eq!(state["contact"]["capture"], "middle");
            guide.sample(right, 80, &[], false);
            guide = PadLesson::new(&play);
        }
        guide.sample(true, 0, &[0., 0.], false);
        assert!(guide.sample(true, 50, &[], false)["progress"].is_number());
        let held = guide.sample(true, 100, &[0., -0.85], false);
        assert_eq!(held["contact"]["circling"], true);
        assert_eq!(play.session.engine.stack_titles(), ["Base"]);
        assert!(play.session.engine.surfaces.is_empty());
    }
}
