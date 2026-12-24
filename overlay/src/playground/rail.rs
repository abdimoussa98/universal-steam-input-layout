//! Where a gesture is, how long it has left, and what each way on from here would do.
use super::{Playground, names};
use crate::demo::{
    Engine, Gesture,
    presentation::{Lifecycle, LifecyclePhase},
};
use serde::Serialize;
use std::cell::RefCell;

#[derive(Clone, Serialize)]
pub(super) struct Way {
    how: &'static str,
    what: String,
}
/// The last ways on, and the moment of the engine they were tried out at.
pub(super) type Ways = RefCell<Option<((u64, u64, Option<u64>), Vec<Way>)>>;

impl Playground {
    pub(super) fn rail(&self) -> Option<serde_json::Value> {
        let engine = &self.session.engine;
        let lifecycle = engine.lifecycle()?;
        let mut owners: Vec<_> = lifecycle.owners.iter().collect();
        owners.sort_by_key(|c| pressed(engine, c));
        let names: Vec<_> = owners.iter().map(|c| names::control(c)).collect();
        let names = names.join(" + ");
        let owner = *owners.last()?;
        let gone = lifecycle.phase == LifecyclePhase::ReleaseWindow;
        let thumb = lifecycle
            .owners
            .first()
            .filter(|_| lifecycle.owners.len() == 1);
        let thumb = thumb.and_then(|control| names::thumb_on(control, !gone));
        let headline = match (lifecycle.phase, &thumb) {
            (LifecyclePhase::ReleaseWindow, Some(thumb)) => {
                format!("{thumb}. Touch again in time?")
            }
            (LifecyclePhase::SecondHold, Some(thumb)) => format!("{thumb} again"),
            (_, Some(thumb)) => thumb.clone(),
            (LifecyclePhase::InitialHold, _) => format!("Holding {names}"),
            (LifecyclePhase::ReleaseWindow, _) => format!("{names} let go. Press again in time?"),
            (LifecyclePhase::SecondHold, _) => format!("{names} pressed again"),
            _ => format!("{names} held"),
        };
        let now = engine.now;
        let marker = lifecycle
            .output_at
            .zip(lifecycle.deadline)
            .map(|(output, due)| {
                let total = due.saturating_sub(lifecycle.started).max(1) as f64;
                (output.saturating_sub(lifecycle.started) as f64 / total).clamp(0., 1.)
            });
        Some(serde_json::json!({
            "headline": headline, "phase": lifecycle.phase, "owners": lifecycle.owners, "owner": owner,
            "progress": lifecycle.progress(now), "remaining_ms": lifecycle.remaining(now),
            "marker": marker, "ways": self.ways_on(&lifecycle, owner),
        }))
    }
    /// Each continuation, run ahead on a copy of the engine.
    fn ways_on(&self, lifecycle: &Lifecycle, owner: &str) -> Vec<Way> {
        let engine = &self.session.engine;
        let moment = (engine.order, engine.output.sequence, engine.next_deadline());
        if let Some((at, ways)) = &*self.ways.borrow()
            && *at == moment
        {
            return ways.clone();
        }
        let ways = ways_from(lifecycle.phase, owner);
        let ways = ways.iter().map(|(how, gesture)| Way {
            how,
            what: engine.forecast(owner, *gesture),
        });
        let ways: Vec<_> = ways.collect();
        *self.ways.borrow_mut() = Some((moment, ways.clone()));
        ways
    }
}
/// What a hand can do from here.
fn ways_from(phase: LifecyclePhase, owner: &str) -> &'static [(&'static str, Gesture)] {
    let window = phase == LifecyclePhase::ReleaseWindow;
    let holding = matches!(
        phase,
        LifecyclePhase::InitialHold | LifecyclePhase::SecondHold
    );
    match owner.strip_suffix("/touch") {
        None if window => &[
            ("Tap again", Gesture::Tap),
            ("Press and hold", Gesture::Hold),
            ("Wait", Gesture::Wait),
        ],
        None if holding => &[
            ("Let go now", Gesture::Release),
            ("Keep holding", Gesture::Wait),
        ],
        None => &[("Let go", Gesture::Release)],
        Some(pad) if window && pad.ends_with("trackpad") => &[
            ("Touch the middle", Gesture::Hold),
            ("Touch the edge", Gesture::Edge),
            ("Wait", Gesture::Wait),
        ],
        Some(_) if window => &[("Touch and stay", Gesture::Hold), ("Wait", Gesture::Wait)],
        Some(_) if holding => &[("Lift now", Gesture::Release), ("Stay", Gesture::Wait)],
        Some(_) => &[("Lift", Gesture::Release)],
    }
}
/// When a control was last pressed, to name a combination in the order it was pressed. The last one leads it.
fn pressed(engine: &Engine, control: &str) -> u64 {
    let mut events = engine.output.events.iter().rev();
    let press = events.find(|e| e.kind == "press" && e.detail == control);
    press.map_or(0, |e| e.sequence)
}
