use super::{Binding, Engine, Operation};

impl Engine {
    // Crossing a direction boundary releases the key. A pad whose own click
    // holds this layer cannot re-enter the click selector until the thumb lifts.
    fn pad_retains(&self, binding: &Binding, target: usize) -> bool {
        target == binding.layer && self.pad_owns(target)
    }
    pub(super) fn pad_owns(&self, target: usize) -> bool {
        ["left_trackpad", "right_trackpad"]
            .iter()
            .any(|source| self.pad_hold(source) == Some(target))
    }
    pub(crate) fn pad_hold(&self, source: &str) -> Option<usize> {
        if !source.ends_with("trackpad") || !self.surfaces.get(source)?.touching {
            return None;
        }
        let (layer, gid) = self.owner(&format!("{source}/click"))?;
        let clicks = self.layout.groups[gid].inputs.get("click")?;
        clicks
            .iter()
            .flat_map(|e| &e.commands)
            .any(|op| matches!(op, Operation::HoldLayer {target,..} if layer==*target))
            .then_some(layer)
    }

    /// The bump a bind gives. Its group's override decides over it: Off silences the bind, and 5, Use Activator
    /// Settings, leaves it to the bind (A57).
    fn haptic_level(&self, binding: &Binding) -> u64 {
        let own = binding.entry.value("haptic_intensity");
        let settings = &self.layout.groups[binding.group].settings;
        match settings.get("haptic_intensity_override").map(|v| v.parse()) {
            Some(Ok(level)) if own > 0 && level < 5 => level,
            _ => own,
        }
    }
    pub(crate) fn execute(
        &mut self,
        binding: &Binding,
        act: Option<u64>,
        tap: bool,
        commands: bool,
    ) {
        let before = self.stack.clone();
        let parent = self.presentation.layers.get(&binding.layer).cloned();
        let mut removed = vec![];
        let mut changed = false;
        for op in &binding.entry.commands {
            if let Operation::MouseWheel { value } = op {
                self.note("tap", format!("mouse_wheel {value}"));
            }
            if !commands {
                continue;
            }
            if tap && let Some(output) = op.output() {
                self.note("tap", output);
            }
            match op {
                Operation::AddLayer { target, beep } | Operation::HoldLayer { target, beep } => {
                    if !self.stack.contains(target) {
                        self.stack.push(*target);
                        self.trace_layer(binding, *target, parent.as_ref());
                        self.note("add", self.layout.layers[*target].title.clone());
                    }
                    if matches!(op, Operation::HoldLayer { .. })
                        && let Some(a) = act.and_then(|id| self.acts.get_mut(&id))
                    {
                        a.holds.insert(*target);
                    }
                    if *beep {
                        self.note("beep", self.layout.layers[*target].title.clone());
                    }
                    changed = true;
                }
                Operation::RemoveLayer { target, .. } if self.pad_retains(binding, *target) => {}
                Operation::RemoveLayer { target, beep } => {
                    removed.push(*target);
                    if *target != 0 && self.stack.contains(target) {
                        self.stack.retain(|v| v != target);
                        self.note("remove", self.layout.layers[*target].title.clone());
                    }
                    if *beep {
                        self.note("beep", self.layout.layers[*target].title.clone());
                    }
                    changed = true;
                }
                _ => {}
            }
        }
        self.bump(binding);
        if !removed.is_empty() {
            self.reset_delays(&removed, act);
        }
        if changed {
            self.presentation
                .layers
                .retain(|layer, _| self.stack.contains(layer));
            self.rebind(before);
        }
    }

    fn bump(&mut self, binding: &Binding) {
        // Also when a layer lands on a held input: its layer commands don't run there, but its bump is felt, as
        // the pad click layers' self-hold is on the Deck (A5, A56).
        let level = self.haptic_level(binding);
        if level > 0 {
            self.output.haptic(self.now, &binding.control, level);
        }
    }
}
