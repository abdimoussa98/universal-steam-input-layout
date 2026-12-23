//! What the engine is waiting for, and what a gesture would do from here. Reads the engine, never changes it.
#[cfg(any(feature = "ui", test))]
use super::Input;
use super::{Binding, Engine, Operation, Phase, presentation::friendly, presentation::layer_label};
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
    pub outcome: String,
}
impl Countdown {
    #[cfg(feature = "ui")]
    pub fn progress(&self, now: u64) -> f32 {
        let total = self.due.saturating_sub(self.start).max(1);
        (now.saturating_sub(self.start) as f32 / total as f32).clamp(0., 1.)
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
            a.first && a.phase != Phase::Tap && a.due.is_some_and(|due| due > self.now)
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
        Countdown {
            controls: self.origin(binding),
            layer: self.layout.layers[binding.layer].title.clone(),
            kind: match (always_on, leaves) {
                (true, true) => Wait::Window,
                (true, false) => Wait::Setup,
                _ => Wait::Hold,
            },
            start: act.began,
            due: act.due.unwrap_or(self.now),
            outcome: self.outcome(&binding.entry.commands),
        }
    }
    /// The commands of a bind in a few words: what it types, else the layer it brings, else what it clears.
    fn outcome(&self, commands: &[Operation]) -> String {
        let typed: Vec<_> = commands
            .iter()
            .filter_map(|op| match op {
                Operation::MouseWheel { value } => Some(friendly(value)),
                _ => op.output().map(|o| friendly(&o)),
            })
            .collect();
        if !typed.is_empty() {
            return typed.join(" + ");
        }
        let title = |target: &usize| layer_label(&self.layout.layers[*target].title);
        let added = commands.iter().find_map(|op| match op {
            Operation::AddLayer { target, .. } | Operation::HoldLayer { target, .. } => {
                Some(title(target))
            }
            _ => None,
        });
        added.map_or_else(|| "Window closes".into(), |name| format!("Opens {name}"))
    }
    /// The layer that answers a control now, for showing where a binding comes from.
    #[cfg(any(feature = "ui", test))]
    pub(crate) fn answering(&self, control: &str) -> Option<&str> {
        let (layer, _) = self.binding(control).0?;
        Some(&self.layout.layers[layer].title)
    }
}

/// A gesture to try on a copy of the engine.
#[cfg(any(feature = "ui", test))]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gesture {
    Tap,
    Hold,
    DoubleTap,
    Release,
    Wait,
}
#[cfg(any(feature = "ui", test))]
const TAP_MS: u64 = 40;
/// Longer than any chain of delays in the layouts, so a held gesture has reached its end.
#[cfg(any(feature = "ui", test))]
const SETTLE_MS: u64 = 900;

#[cfg(any(feature = "ui", test))]
impl Engine {
    /// Run a gesture on a copy of this engine and say what came of it. This is the layout answering, not a
    /// description written beside it, so it can't disagree with what a press then does.
    pub(crate) fn forecast(&self, control: &str, gesture: Gesture) -> String {
        let mut copy = self.clone();
        copy.output.events.clear();
        let press = |engine: &mut Engine, down| engine.input(&Input::control(control, down));
        let tap = |engine: &mut Engine| {
            press(engine, true);
            engine.advance_to(engine.now + TAP_MS);
            press(engine, false);
        };
        match gesture {
            Gesture::Tap => tap(&mut copy),
            Gesture::DoubleTap => {
                tap(&mut copy);
                copy.advance_to(copy.now + TAP_MS);
                copy.output.events.clear();
                tap(&mut copy);
            }
            Gesture::Hold => press(&mut copy, true),
            Gesture::Release => press(&mut copy, false),
            Gesture::Wait => {}
        }
        copy.advance_to(copy.now + SETTLE_MS);
        self.describe(&copy)
    }
    fn describe(&self, after: &Engine) -> String {
        let mut counts: Vec<(String, usize)> = vec![];
        for event in &after.output.events {
            if matches!(event.kind.as_str(), "down" | "tap") {
                let name = friendly(&event.detail);
                match counts.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, count)) => *count += 1,
                    None => counts.push((name, 1)),
                }
            }
        }
        let mut parts: Vec<_> = counts
            .into_iter()
            .map(|(name, count)| match count {
                1 => name,
                2 => format!("{name} twice"),
                _ => format!("{name}, repeating"),
            })
            .collect();
        if self.mode() != after.mode() {
            parts.push(format!("{} mode", after.mode()));
        } else if let Some(top) = after
            .stack
            .iter()
            .rev()
            .find(|layer| !self.stack.contains(layer))
        {
            let title = layer_label(&self.layout.layers[*top].title);
            if parts.is_empty() || !title.contains("Cover") {
                parts.push(format!("{title} layer"));
            }
        }
        if parts.is_empty() {
            let gone = self.stack.iter().any(|l| !after.stack.contains(l));
            return if gone { "Layers close" } else { "Nothing" }.into();
        }
        parts.truncate(3);
        parts.join(" · ")
    }
}
