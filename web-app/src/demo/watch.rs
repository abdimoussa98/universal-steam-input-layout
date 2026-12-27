//! What the engine is waiting for, and what a gesture would do from here. Reads the engine, never changes it.
use super::{
    Binding, Engine, Operation, Phase,
    engine::FRAME,
    presentation::{Role, friendly, layer_label},
};
#[cfg(any(feature = "web", test))]
use super::{Input, presentation::LifecyclePhase};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Wait {
    /// The input has to stay held until this runs.
    Hold,
    /// The layer goes when this runs out: the time left to press again.
    Window,
    /// The layout works through its own steps, whatever the hand does.
    Setup,
}
/// One pending timer, with the control that started it.
#[derive(Clone, Serialize)]
pub(crate) struct Countdown {
    pub controls: Vec<String>,
    pub layer: String,
    pub kind: Wait,
    pub start: u64,
    pub due: u64,
    /// When the layer does something else before its window closes, done by now or not: a tap types its key.
    pub midway: Option<u64>,
    pub outcome: String,
}
impl Countdown {
    #[cfg(any(feature = "web", test))]
    pub fn progress(&self, now: f64) -> f64 {
        let total = self.due.saturating_sub(self.start).max(1) as f64;
        ((now - self.start as f64) / total).clamp(0., 1.)
    }
}

impl Operation {
    /// The key or the wheel step it sends, in words.
    fn types(&self) -> Option<String> {
        match self {
            Self::MouseWheel { value } => Some(friendly(value)),
            _ => self.output().map(|o| friendly(&o)),
        }
    }
}
impl Engine {
    /// The physical controls behind a binding. An Always On command belongs to the gesture that added its layer.
    pub(crate) fn origin(&self, binding: &Binding) -> Vec<String> {
        if !binding.control.ends_with("/always_on_action") {
            return vec![binding.control.clone()];
        }
        let trace = self.presentation.layers.get(&binding.layer);
        trace.map(|t| t.owners.clone()).unwrap_or_default()
    }
    pub(crate) fn countdowns(&self) -> Vec<Countdown> {
        let pending = |a: &&super::Act| {
            let waits = a
                .due
                .is_some_and(|due| due > a.began + FRAME && due > self.now);
            a.first && a.phase != Phase::Tap && waits
        };
        let mut found: Vec<_> = self
            .acts
            .values()
            .filter(pending)
            .map(|a| self.countdown(a))
            .collect();
        found.sort_by_key(|c| (c.due, c.start));
        found
    }
    fn countdown(&self, act: &super::Act) -> Countdown {
        let binding = &act.binding;
        let always_on = binding.control.ends_with("/always_on_action");
        let mut commands = binding.entry.commands.iter();
        let leaves = commands.any(
            |op| matches!(op, Operation::RemoveLayer { target, .. } if *target == binding.layer),
        );
        let kind = match (always_on, leaves) {
            (true, true) => Wait::Window,
            (true, false) => Wait::Setup,
            _ => Wait::Hold,
        };
        let window = act.due.filter(|_| kind == Wait::Window);
        Countdown {
            controls: self.origin(binding),
            layer: self.layout.layers[binding.layer].title.clone(),
            kind,
            midway: window.and_then(|due| self.midway(binding.layer, act.began, due)),
            start: act.began,
            due: act.due.unwrap_or(self.now),
            outcome: self.comes_to(&binding.entry.commands, leaves),
        }
    }
    /// The first thing a layer does by itself after it came at `start` and before it goes at `due`.
    fn midway(&self, layer: usize, start: u64, due: u64) -> Option<u64> {
        let sources = self.layout.layers[layer].sources.values();
        let inputs = sources.filter_map(|gid| {
            let inputs = &self.layout.groups[*gid].inputs;
            inputs.get("always_on_action")
        });
        let once = inputs.flatten().filter(|e| e.repeat().is_none());
        let at = once.map(|e| start + e.value("delay_start"));
        at.filter(|at| *at > start + FRAME && *at < due).min()
    }
    /// The commands of a bind in a few words: what it types, else the layer it brings, else what its end means.
    fn comes_to(&self, commands: &[Operation], leaves: bool) -> String {
        let typed: Vec<_> = commands.iter().filter_map(Operation::types).collect();
        if !typed.is_empty() {
            return typed.join(" + ");
        }
        let added = commands.iter().filter_map(|op| match op {
            Operation::AddLayer { target, .. } | Operation::HoldLayer { target, .. } => {
                Some(self.layout.layers[*target].title.as_str())
            }
            _ => None,
        });
        let mut named = added.rev().filter(|t| Role::of(t) != Role::Helper);
        match named.next() {
            Some(title) if Role::of(title) == Role::Feature => {
                format!("Turns on {}", layer_label(title))
            }
            Some(title) => format!("Opens {}", layer_label(title)),
            None if leaves => "Window closes".into(),
            None => "Counts as a hold".into(),
        }
    }
    /// The layer that answers a control now, for showing where a binding comes from.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn answering(&self, control: &str) -> Option<&str> {
        let (layer, _) = self.owner(control)?;
        Some(&self.layout.layers[layer].title)
    }
}

/// A gesture to try on a copy of the engine.
#[cfg(any(feature = "web", test))]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gesture {
    Tap,
    Hold,
    /// A thumb put down at the rim of a pad, which can mean something else than its middle.
    Edge,
    Release,
    Wait,
}
#[cfg(any(feature = "web", test))]
const EDGE: f64 = 0.85;
#[cfg(any(feature = "web", test))]
const TAP_MS: u64 = 40;
/// Longer than any chain of delays in the layouts, so a held gesture has reached its end.
#[cfg(any(feature = "web", test))]
const SETTLE_MS: u64 = 900;

#[cfg(any(feature = "web", test))]
impl Engine {
    /// Run a gesture on a copy of this engine and say what came of it. This is the layout answering, not a
    /// description written beside it, so it can't disagree with what a press then does.
    pub(crate) fn forecast(&self, control: &str, gesture: Gesture) -> String {
        let mut copy = self.fork();
        let press = |engine: &mut Engine, down| engine.input(&Input::control(control, down));
        let tap = |engine: &mut Engine| {
            press(engine, true);
            engine.advance_to(engine.now + TAP_MS);
            press(engine, false);
        };
        match gesture {
            Gesture::Tap => tap(&mut copy),
            Gesture::Hold => press(&mut copy, true),
            Gesture::Edge => copy.input(&Input::Surface {
                source: control.trim_end_matches("/touch").into(),
                position: [0., -EDGE],
                touching: true,
                click: false,
            }),
            Gesture::Release => press(&mut copy, false),
            Gesture::Wait => {}
        }
        let window = copy
            .lifecycle()
            .filter(|l| l.phase == LifecyclePhase::ReleaseWindow);
        let window = window.filter(|l| gesture == Gesture::Release && l.owners == [control]);
        let again = window.map(|_| match control.ends_with("/touch") {
            true => "Time to touch again",
            false => "Time to press again",
        });
        copy.advance_to(copy.now + SETTLE_MS);
        let mut parts = self.sends(&copy, control);
        let moved = self.arrives(&copy);
        let returns = moved.first().is_some_and(|p| p.starts_with("Back"));
        if parts.is_empty() || !returns {
            parts.extend(moved);
        }
        let (place, held) = (copy.place(), self.held.contains(control));
        let modifier = place != "Base" && place != copy.mode();
        if gesture == Gesture::Wait && held && modifier && place == self.place() {
            parts.insert(0, format!("Stays in {}", layer_label(place)));
        }
        if gesture == Gesture::Release && parts.is_empty() {
            parts.extend(self.stops(control));
        }
        parts.extend(again.map(String::from));
        parts.truncate(3);
        if !parts.is_empty() {
            return parts.join(" · ");
        }
        match gesture {
            Gesture::Wait | Gesture::Release => "Nothing more".into(),
            _ => "Nothing".into(),
        }
    }
    /// What this control repeats for as long as it is held.
    fn stops(&self, control: &str) -> Option<String> {
        let repeats = |b: &&Binding| b.entry.repeat().is_some();
        let ours = |b: &&Binding| self.origin(b).iter().any(|c| c == control);
        let types = |b: &&Binding| b.entry.commands.iter().any(|op| op.types().is_some());
        let mut acts = self.acts.values().map(|a| &a.binding).filter(repeats);
        let binding = acts.find(|b| ours(b) && types(b))?;
        Some(format!(
            "{} stops",
            self.comes_to(&binding.entry.commands, false)
        ))
    }
    /// What this gesture types. A key that another held button sends is that button's doing.
    fn sends(&self, after: &Engine, control: &str) -> Vec<String> {
        let mut counts: Vec<(String, usize)> = vec![];
        for event in &after.output.events {
            let other = |c: &String| c != control && self.held.contains(c);
            let ours = event.from.iter().any(|c| c == control) || !event.from.iter().any(other);
            if !ours || !matches!(event.kind.as_str(), "down" | "tap") {
                continue;
            }
            let name = friendly(&event.detail);
            match counts.iter_mut().find(|(n, _)| *n == name) {
                Some((_, count)) => *count += 1,
                None => counts.push((name, 1)),
            }
        }
        let counts = counts.into_iter().map(|(name, count)| match count {
            1 => name,
            2 => format!("{name} twice"),
            _ => format!("{name}, repeating"),
        });
        counts.collect()
    }
    /// Where the layout is afterwards, if that is somewhere else, and what came or went with it.
    fn arrives(&self, after: &Engine) -> Vec<String> {
        let (from, to) = (self.place(), after.place());
        if self.mode() == after.mode() && from != to && (to == "Base" || self.on(to)) {
            return vec![format!("Back to {}", layer_label(to))];
        }
        let mut parts = vec![];
        if self.mode() != after.mode() {
            parts.push(format!("{} mode", after.mode()));
        } else if from != to {
            parts.push(layer_label(to));
        }
        match (self.gyro_open(), after.gyro_open()) {
            (false, true) => parts.push("Tilt moves the pointer".into()),
            (true, false) => parts.push("The pointer stops".into()),
            _ => {
                let feature = |t: &&str| Role::of(t) == Role::Feature;
                let came = after.stack_titles().into_iter().filter(feature);
                let went = self.stack_titles().into_iter().filter(feature);
                parts.extend(came.filter(|t| !self.on(t)).map(layer_label));
                let ends = |t| format!("{} ends", layer_label(t));
                parts.extend(went.filter(|t| !after.on(t)).map(ends));
            }
        }
        parts
    }
    fn on(&self, title: &str) -> bool {
        self.stack_titles().contains(&title)
    }
    /// The topmost layer that has a name to someone playing.
    fn place(&self) -> &str {
        let titles = self.stack_titles().into_iter().rev();
        let mut places = titles.filter(|t| Role::of(t) == Role::Place);
        places.next().unwrap_or("Base")
    }
}
