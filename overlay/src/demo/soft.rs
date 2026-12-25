//! Soft Presses on a stick's or pad's position. Each has its own threshold, apart from the ring's (A65, A67).
use super::analog::DIRECTIONS;
use super::{Binding, Engine, Phase, Surface};

/// The parts of a source that can carry a Soft Press read by distance. A click's Soft Press is the click.
fn parts(source: &str) -> impl Iterator<Item = String> + '_ {
    ["edge"]
        .into_iter()
        .chain(DIRECTIONS)
        .map(move |name| format!("{source}/{name}"))
}

impl Engine {
    /// True where a Soft Press on this control is decided by position instead of held or not.
    pub(crate) fn positional(&self, control: &str) -> bool {
        control.split_once('/').is_some_and(|(source, name)| {
            (name == "edge" || DIRECTIONS.contains(&name)) && self.surfaces.contains_key(source)
        })
    }
    /// Whether this control's Soft Presses can run now: a touched pad, a stick, or a direction that is held.
    pub(crate) fn soft_live(&self, control: &str) -> bool {
        let (source, name) = control.split_once('/').unwrap_or((control, ""));
        let reads = |s: &Surface| !source.ends_with("trackpad") || s.touching;
        self.surfaces.get(source).is_some_and(reads)
            && (name == "edge" || DIRECTIONS.contains(&name) && self.held.contains(control))
    }
    fn past(&self, binding: &Binding) -> bool {
        let source = binding.control.split_once('/').map_or("", |(s, _)| s);
        let radius = self.surfaces.get(source).map_or(0., |s| s.radius());
        let threshold = binding.entry.value("activation_threshold") as f64;
        if binding.inverted {
            radius < threshold
        } else {
            radius >= threshold
        }
    }
    /// Entries active at this position, after an uninterruptible one has suppressed the others (A39).
    pub(crate) fn soft_active(&self, found: Vec<Binding>) -> Vec<Binding> {
        let mut active: Vec<_> = found
            .into_iter()
            .filter(|b| b.entry.kind == "Soft_Press" && self.past(b))
            .collect();
        if active.iter().any(|b| !b.entry.interruptible()) {
            active.retain(|b| !b.entry.interruptible());
        }
        active
    }
    /// The thumb moved: start the Soft Presses it went past, and end the ones it came back over.
    pub(crate) fn soft_moved(&mut self, source: &str) {
        self.rebind(self.stack.clone());
        for control in parts(source) {
            if !self.bound[Phase::Soft as usize].contains_key(&control) {
                continue;
            }
            let wanted = self.soft_active(self.binding(&control).1);
            let running: Vec<_> = self
                .acts
                .iter()
                .filter(|(_, a)| a.phase == Phase::Soft && a.binding.control == control)
                .map(|(id, a)| (*id, a.binding.index))
                .collect();
            for (id, index) in &running {
                if !wanted.iter().any(|b| b.index == *index) {
                    self.end_act(*id);
                }
            }
            for binding in wanted {
                if !running.iter().any(|(_, index)| *index == binding.index) {
                    self.arm(binding, Phase::Soft, "pressed", None);
                }
            }
        }
        self.drain();
    }
    /// End one activator of an input whose other activators go on.
    fn end_act(&mut self, id: u64) {
        let Some(act) = self.acts.remove(&id) else {
            return;
        };
        let before = self.stack.clone();
        self.release_holds(act.holds);
        self.sync_outputs();
        if self.stack != before {
            self.rebind(before);
        }
    }
}
