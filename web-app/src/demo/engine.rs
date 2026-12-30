#[cfg(any(feature = "web", test))]
use super::presentation::own_name;
use super::{Entry, Gyro, Layout, Output, Surface};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Phase {
    Down,
    Up,
    Tap,
    /// Soft Presses read by position, which run beside the input's held-or-not activators.
    Soft,
}
#[derive(Clone)]
pub(crate) struct Binding {
    pub control: String,
    pub layer: usize,
    pub group: usize,
    pub index: usize,
    pub entry: Arc<Entry>,
    pub inverted: bool,
}
impl Binding {
    pub fn inverted_chord(&self) -> bool {
        self.entry.kind == "chord" && self.entry.flag("edge_binding_invert")
    }
}
/// The controller reports this often, in milliseconds.
pub(crate) const FRAME: u64 = 8;
fn next_frame(now: u64) -> u64 {
    (now / FRAME + 1) * FRAME
}
#[derive(Clone)]
pub(crate) struct Act {
    pub binding: Binding,
    pub phase: Phase,
    pub due: Option<u64>,
    pub began: u64,
    pub first: bool,
    pub order: u64,
    pub down: BTreeSet<String>,
    pub holds: BTreeSet<usize>,
    pub allow_ops: bool,
}

/// Which inputs of a layout need more than a press and a release. They stay the same for as long as it runs, so its copies
/// share them.
#[derive(Default)]
pub(crate) struct Marks {
    pub inverted: BTreeSet<String>,
    pub soft: BTreeSet<String>,
    /// The inputs that hold a mode shift, by layer, so the common case needs no search.
    pub shifts: Vec<Vec<String>>,
    /// The group each layer has for a stick, a pad or a set of buttons, by its name.
    pub seats: BTreeMap<String, Vec<Option<usize>>>,
    /// What runs for as long as a layer is on, by layer.
    pub always: Vec<Vec<String>>,
    /// The sticks and pads that feel a thumb, and a stick's touch where the layout has it as a switch.
    pub felt: BTreeSet<String>,
}
/// The layer and the group that answer an input.
pub(crate) type Owner = Option<(usize, usize)>;
/// What answers each input that is on, by the phase it is on in.
pub(crate) type Bound = [BTreeMap<String, Owner>; 4];
pub struct Engine {
    pub(crate) presentation: super::presentation::Presentation,
    pub layout: Arc<Layout>,
    pub now: u64,
    pub error: Option<String>,
    pub(crate) stack: Vec<usize>,
    pub(crate) held: BTreeSet<String>,
    pub(crate) between: BTreeSet<String>,
    pub(crate) acts: BTreeMap<u64, Act>,
    pub(crate) bound: Bound,
    pub(crate) marks: Arc<Marks>,
    pub(crate) pressed_at: BTreeMap<String, u64>,
    pub(crate) order: u64,
    /// Outputs whose binding was covered this instant; the next owner may keep them down (A37).
    pub(crate) handover: BTreeSet<String>,
    pub(crate) output: Output,
    pub(crate) surfaces: BTreeMap<String, Surface>,
    pub(crate) gyro: Gyro,
    pub(crate) trigger_values: BTreeMap<String, f64>,
    pub(crate) integrated_at: u64,
    next_motion: u64,
}
impl Engine {
    pub fn new(layout: Arc<Layout>) -> Self {
        let mut engine = Self {
            presentation: Default::default(),
            marks: Arc::new(layout.marks()),
            layout,
            now: 0,
            error: None,
            stack: vec![0],
            held: BTreeSet::new(),
            between: BTreeSet::new(),
            acts: BTreeMap::new(),
            bound: Default::default(),
            pressed_at: BTreeMap::new(),
            order: 0,
            handover: BTreeSet::new(),
            output: Output::default(),
            surfaces: BTreeMap::new(),
            gyro: Gyro::default(),
            trigger_values: BTreeMap::new(),
            integrated_at: 0,
            next_motion: 8,
        };
        engine.rebind(vec![0]);
        engine.drain();
        engine
    }
    /// A copy to try something on. It starts with an empty log, so what it logs is what the attempt did.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn fork(&self) -> Self {
        Self {
            presentation: self.presentation.clone(),
            layout: self.layout.clone(),
            now: self.now,
            error: self.error.clone(),
            stack: self.stack.clone(),
            held: self.held.clone(),
            between: self.between.clone(),
            acts: self.acts.clone(),
            bound: self.bound.clone(),
            marks: self.marks.clone(),
            pressed_at: self.pressed_at.clone(),
            order: self.order,
            handover: self.handover.clone(),
            output: self.output.unlogged(),
            surfaces: self.surfaces.clone(),
            gyro: self.gyro.clone(),
            trigger_values: self.trigger_values.clone(),
            integrated_at: self.integrated_at,
            next_motion: self.next_motion,
        }
    }
    pub fn stack_titles(&self) -> Vec<&str> {
        self.stack
            .iter()
            .map(|i| self.layout.layers[*i].title.as_str())
            .collect()
    }
    /// Whether a layer of this name is on, whichever button it belongs to.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn wears(&self, name: &str) -> bool {
        let titles = self.stack_titles();
        titles.into_iter().any(|title| own_name(title) == name)
    }
    pub fn mode(&self) -> &str {
        self.stack_titles()
            .into_iter()
            .rev()
            .find(|t| {
                matches!(
                    *t,
                    "Gyro" | "Steering" | "Cursor Gyro" | "Menu Keys" | "Gamepad"
                )
            })
            .unwrap_or("Base")
    }
    pub fn advance_to(&mut self, end: u64) {
        if self.error.is_some() || end < self.now {
            return;
        }
        // Bound work across deadlines too; a malformed repeat cannot freeze WASM.
        for _ in 0..100_000 {
            #[cfg(test)]
            effort::spend();
            // Where the pointer goes brings nothing about, and a copy that is asked what a press does has no use for it.
            let moves = |(s, v): (&String, &Surface)| {
                v.glide.rolling || s.contains("joystick") && v.position != [0.; 2]
            };
            let motion = !self.output.probing && self.surfaces.iter().any(moves);
            let due = self
                .next_deadline()
                .into_iter()
                .chain(motion.then_some(self.next_motion))
                .min();
            let Some(due) = due.filter(|d| *d <= end) else {
                self.now = end;
                return;
            };
            let due = due.max(self.now);
            self.integrate_sticks(due);
            self.now = due;
            self.next_motion = next_frame(due);
            self.drain();
            if self.error.is_some() {
                return;
            }
        }
        self.error = Some("Layout exceeded the scheduled event limit".into());
    }
    /// Nothing pending and nothing rolling: time alone won't change anything.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn resting(&self) -> bool {
        let moving = |s: &Surface| s.touching || s.glide.rolling || s.position != [0.; 2];
        self.next_deadline().is_none() && !self.surfaces.values().any(moving)
    }
    /// The binds that run, each with whether it still waits.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn running(&self) -> Vec<(usize, Phase, bool)> {
        let bind = |a: &Act| (Arc::as_ptr(&a.binding.entry) as usize, a.phase, a.first);
        let mut binds: Vec<_> = self.acts.values().map(bind).collect();
        binds.sort_unstable();
        binds
    }
    pub fn next_deadline(&self) -> Option<u64> {
        self.acts.values().filter_map(|a| a.due).min()
    }
    /// Run everything that is due. A bind runs once in an instant. Where one layer brings another that takes itself
    /// off again, as the gyro ramps do under a stick held near its edge, the bind is due again at once, for ever. Steam
    /// works in frames, so there the next round waits for the next frame.
    pub(crate) fn drain(&mut self) {
        let mut ran = vec![];
        for _ in 0..10_000 {
            let next = self
                .acts
                .iter()
                .filter(|(_, a)| a.due.is_some_and(|d| d <= self.now))
                .min_by_key(|(_, a)| (a.due, a.order))
                .map(|(id, _)| *id);
            let Some(id) = next else {
                self.end_handover();
                return;
            };
            let act = self.acts.get_mut(&id).expect("it was just found");
            let bind = Arc::as_ptr(&act.binding.entry);
            if ran.contains(&bind) {
                act.due = Some(next_frame(self.now));
                continue;
            }
            ran.push(bind);
            self.fire(id);
        }
        self.error = Some(format!("Layout did not settle at {} ms", self.now));
        self.acts.clear();
        self.end_handover();
    }
    fn end_handover(&mut self) {
        for output in std::mem::take(&mut self.handover) {
            self.output.handed.insert(output, self.now);
        }
        self.sync_outputs();
    }
    pub(crate) fn note(&mut self, kind: &str, detail: String) {
        self.output.note(self.now, kind, detail);
    }
    pub(crate) fn sync_outputs(&mut self) {
        let held = self.acts.values().flat_map(|a| &a.down);
        let down: BTreeSet<_> = held.chain(&self.handover).cloned().collect();
        for output in self
            .output
            .down
            .difference(&down)
            .cloned()
            .collect::<Vec<_>>()
        {
            self.note("up", output);
        }
        self.output.down = down;
        self.refresh_gyro_gate();
    }
    pub fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "layout": self.layout.label(), "tag": self.layout.tag, "sha256": self.layout.sha256,
            "now": self.now, "mode": self.mode(), "stack": self.stack_titles(), "held": self.held,
            "output": self.output, "gyro": self.gyro_status(), "surfaces": self.surfaces,
            "timers": self.timers(), "countdowns": self.countdowns(), "error": self.error, "lifecycle": self.lifecycle(),
        })
    }
    pub(crate) fn timers(&self) -> Vec<serde_json::Value> {
        self.acts
            .values()
            .filter(|a| a.first && a.due.is_some_and(|d| d > self.now))
            .map(|a| {
                serde_json::json!({"control":a.binding.control,
                "layer":self.layout.layers[a.binding.layer].title,
                "group":self.layout.groups[a.binding.group].id, "start":a.began,
                "due":a.due, "commands":a.binding.entry.commands})
            })
            .collect()
    }
}

/// How often the layouts of this thread were moved on in time or bound anew, which is what they cost. A speed can be tested
/// by it on a machine that is busy with something else.
#[cfg(test)]
pub(crate) mod effort {
    use std::cell::Cell;
    thread_local!(static SPENT: Cell<usize> = const { Cell::new(0) });
    pub fn spend() {
        SPENT.set(SPENT.get() + 1);
    }
    /// What it was since the last time.
    pub fn take() -> usize {
        SPENT.replace(0)
    }
}
