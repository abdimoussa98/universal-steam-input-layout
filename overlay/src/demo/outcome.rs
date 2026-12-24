//! What a gesture would come to from here, found by doing it on a copy of the engine.
//!
//! Every label on the page is made this way. It is the layout answering, not a description kept beside it, so it can't
//! disagree with what the press then does. `tools/demo_labels.py` asks the Python simulator the same questions.
use super::{Engine, Input};
use std::collections::BTreeSet;

const TAP_MS: u64 = 60;
/// Longer than any chain of delays in the layouts, so a hold has reached its end and a tap's windows have closed.
const SETTLE_MS: u64 = 900;
/// Letting go of everything, and the transitions that follow it.
const RELEASE_MS: u64 = 400;

type Step = (u64, Input);

/// One output that was sent, and the controls whose bindings sent it.
struct Sent {
    id: String,
    from: Vec<String>,
}
/// What happens from here if nobody does anything, so an attempt isn't credited with it.
pub(crate) struct Ahead {
    sent: Vec<Sent>,
    /// What is held down already; a layer that comes or goes can press it again.
    down: BTreeSet<String>,
    /// The buttons that are held already. A layer can make them send something else, which is their doing.
    held: BTreeSet<String>,
    stack: Vec<usize>,
    mode: String,
}

impl Ahead {
    /// What a gesture sent: the outputs its own controls caused, else any that weren't coming by themselves and that
    /// no other held button caused.
    fn beyond(&self, sent: &[Sent], steps: &[Step]) -> Vec<String> {
        let own = |s: &&Sent| {
            s.from
                .iter()
                .any(|c| steps.iter().any(|(_, i)| touches(i, c)))
        };
        let times = |all: &[Sent], id: &str| all.iter().filter(own).filter(|s| s.id == id).count();
        let caused = |s: &&Sent| times(sent, &s.id) > times(&self.sent, &s.id);
        let coming = |id: &String| self.down.contains(id) || self.sent.iter().any(|s| s.id == *id);
        let others = |s: &&Sent| s.from.iter().any(|c| self.held.contains(c));
        let fresh = |s: &&Sent| !coming(&s.id) && !others(s);
        let mut found: Vec<_> = sent.iter().filter(own).filter(caused).collect();
        if found.is_empty() {
            found = sent.iter().filter(fresh).collect();
        }
        let mut ids = vec![];
        for Sent { id, .. } in found {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids
    }
}
fn touches(input: &Input, control: &str) -> bool {
    match input {
        Input::Button { control: own, .. } => own == control,
        Input::Trigger { source, .. } | Input::Surface { source, .. } => {
            control.split('/').next() == Some(source)
        }
        _ => false,
    }
}
impl Engine {
    pub(crate) fn ahead(&self) -> Ahead {
        let mut ahead = Ahead {
            sent: vec![],
            down: self.output.down.clone(),
            held: self.held.clone(),
            stack: self.stack.clone(),
            mode: self.mode().into(),
        };
        if self.next_deadline().is_some() {
            let after = self.attempt(&[], SETTLE_MS + TAP_MS);
            ahead.sent = after.sent();
            ahead.stack.extend(&after.stack);
            ahead.mode = after.released().mode().into();
        }
        ahead
    }
    /// Press a control all the way, hold it for a moment if it is a tap, and say what came of it.
    pub(crate) fn outcome_of(&self, ahead: &Ahead, control: &str, tap: bool) -> Option<String> {
        let down = (0, Input::control(control, true));
        if tap {
            let up = (TAP_MS, Input::control(control, false));
            self.outcome(ahead, &[down, up], SETTLE_MS)
        } else {
            self.outcome(ahead, &[down], SETTLE_MS)
        }
    }
    /// What the inputs send, else the layer they open, else the mode the layout is in once all is let go.
    pub(crate) fn outcome(&self, ahead: &Ahead, steps: &[Step], settle: u64) -> Option<String> {
        let after = self.attempt(steps, settle);
        let typed = ahead.beyond(&after.sent(), steps);
        if !typed.is_empty() {
            return Some(typed.join(" + "));
        }
        self.opened(ahead, &after, steps).or_else(|| {
            let end = after.released();
            (end.mode() != ahead.mode).then(|| format!("mode {}", end.mode()))
        })
    }
    fn sent(&self) -> Vec<Sent> {
        let events = self.output.events.iter();
        let events = events.filter(|e| matches!(e.kind.as_str(), "down" | "tap"));
        let sent = events.map(|e| Sent {
            id: e.detail.clone(),
            from: e.from.clone(),
        });
        sent.collect()
    }
    /// The inputs on a copy, and the time after them. A key that is down already still shows as sent: another button
    /// can have the same one.
    pub(crate) fn attempt(&self, steps: &[Step], settle: u64) -> Self {
        let mut copy = self.fork();
        copy.output.probing = true;
        for (wait, input) in steps {
            copy.advance_to(copy.now + wait);
            copy.input(input);
        }
        copy.advance_to(copy.now + settle);
        copy
    }
    /// What a held button keeps down at this moment, and the layer that has it do so.
    pub(crate) fn sending(&self, control: &str) -> Option<(String, &str)> {
        let ours = |own: &str| match control.strip_suffix("_trigger/edge") {
            Some(side) => own
                .strip_prefix(side)
                .is_some_and(|c| c.starts_with("_trigger/")),
            None => own == control,
        };
        let acts = self.acts.values().filter(|a| ours(&a.binding.control));
        let acts: Vec<_> = acts.filter(|a| !a.down.is_empty()).collect();
        let layer = acts.last()?.binding.layer;
        let down: BTreeSet<&str> = acts
            .iter()
            .flat_map(|a| &a.down)
            .map(String::as_str)
            .collect();
        let down: Vec<_> = down.into_iter().collect();
        Some((down.join(" + "), &self.layout.layers[layer].title))
    }
    /// A layer that is there for as long as something is held.
    fn opened(&self, ahead: &Ahead, after: &Self, steps: &[Step]) -> Option<String> {
        let holding = steps.iter().any(|(_, input)| match input {
            Input::Button { control, .. } => after.held.contains(control),
            Input::Trigger { source, .. } => after.held.contains(&format!("{source}/edge")),
            Input::Surface { source, .. } => after.surfaces.get(source).is_some_and(|s| s.touching),
            _ => false,
        });
        let titles = after
            .stack
            .iter()
            .rev()
            .filter(|l| !ahead.stack.contains(l));
        let names = titles.map(|layer| {
            let title = &self.layout.layers[*layer].title;
            title.rsplit_once(": ").map_or(title.as_str(), |(_, n)| n)
        });
        let mut names =
            names.filter(|n| n.starts_with("Modifier ") || matches!(*n, "Fn Layer" | "Menu Keys"));
        holding.then(|| names.next().map(String::from)).flatten()
    }
    /// This engine once every button, trigger and thumb has let go.
    fn released(&self) -> Self {
        let lifted = |source: &String| Input::Surface {
            source: source.clone(),
            position: [0.; 2],
            touching: false,
            click: false,
        };
        let let_go = |control: &String| Input::control(control, false);
        let steps: Vec<_> = self.surfaces.keys().map(lifted).collect();
        let held = self.held.iter().map(let_go);
        let steps: Vec<_> = steps.into_iter().chain(held).map(|i| (0, i)).collect();
        self.attempt(&steps, RELEASE_MS)
    }
}
