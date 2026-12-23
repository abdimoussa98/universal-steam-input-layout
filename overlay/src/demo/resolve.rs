use super::{Binding, Engine, Phase, Settings};

impl Engine {
    /// The group a held mode shift of this layer puts in place of its own for a source.
    fn shift_of(&self, stack: &[usize], layer: usize, source: &str) -> Option<usize> {
        self.held
            .iter()
            .filter(|control| control.split_once('/').is_some_and(|(s, _)| s != source))
            .filter(|control| self.shifts.contains(&(layer, (*control).clone())))
            .find_map(|control| {
                let (owner, entries) = self.binding_on(stack, control, false);
                if owner?.0 != layer {
                    return None;
                }
                entries
                    .iter()
                    .filter(|b| b.entry.kind == "Full_Press")
                    .flat_map(|b| &b.entry.commands)
                    .find_map(|op| match op {
                        super::Operation::ModeShift { source: to, target } if to == source => {
                            Some(*target)
                        }
                        _ => None,
                    })
            })
    }
    /// The layer that answers a control, by the groups as the layout writes them. A mode shift that layer holds
    /// then swaps its group: it doesn't count as a change of mode for the layers above it (A2, A81).
    pub(crate) fn binding_on(
        &self,
        stack: &[usize],
        control: &str,
        shifted: bool,
    ) -> (Option<(usize, usize)>, Vec<Binding>) {
        let Some((source, name)) = control.split_once('/') else {
            return (None, vec![]);
        };
        let mut top: Option<(usize, usize)> = None;
        for &layer in stack.iter().rev() {
            let Some(&gid) = self.layout.layers[layer].sources.get(source) else {
                continue;
            };
            let group = &self.layout.groups[gid];
            if group.mode == "disabled" {
                return (Some((layer, gid)), vec![]);
            }
            let first = *top.get_or_insert((layer, gid));
            if self.layout.groups[first.1].mode != group.mode {
                return (Some(first), vec![]);
            }
            if group.inputs.contains_key(name) {
                let shift = shifted.then(|| self.shift_of(stack, layer, source));
                let gid = shift.flatten().unwrap_or(gid);
                return (Some((layer, gid)), self.entries_of(layer, gid, control));
            }
        }
        (None, vec![])
    }
    pub(crate) fn binding(&self, c: &str) -> (Option<(usize, usize)>, Vec<Binding>) {
        self.binding_on(&self.stack, c, true)
    }
    fn entries_of(&self, layer: usize, gid: usize, control: &str) -> Vec<Binding> {
        let group = &self.layout.groups[gid];
        let name = control.split_once('/').unwrap().1;
        let ring = name == "edge"
            && group
                .settings
                .get("edge_binding_invert")
                .is_some_and(|v| v == "1");
        group
            .inputs
            .get(name)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, e)| {
                let own = e.flag("edge_binding_invert");
                let inverted = if e.kind == "Soft_Press" {
                    own
                } else if e.kind == "chord" && own {
                    !ring
                } else {
                    ring || own
                };
                Binding {
                    control: control.into(),
                    layer,
                    group: gid,
                    index,
                    entry: e.clone(),
                    inverted,
                }
            })
            .collect()
    }
    pub(crate) fn collect_inverted(&mut self) {
        for (layer, data) in self.layout.layers.iter().enumerate() {
            for (source, gid) in &data.sources {
                for name in self.layout.groups[*gid].inputs.keys() {
                    let control = format!("{source}/{name}");
                    let entries = self.entries_of(layer, *gid, &control);
                    if entries.iter().any(|e| e.entry.kind == "Soft_Press") {
                        self.soft.insert(control.clone());
                    }
                    let shifts = |e: &Binding| {
                        let mut commands = e.entry.commands.iter();
                        commands.any(|op| matches!(op, super::Operation::ModeShift { .. }))
                    };
                    if entries.iter().any(shifts) {
                        self.shifts.insert((layer, control.clone()));
                    }
                    if entries.iter().any(|e| e.inverted) {
                        self.inverted.insert(control);
                    }
                }
            }
        }
    }
    /// The mode a source runs in now, with its settings from every group that shares that mode down the stack.
    pub(crate) fn effective(&self, source: &str) -> (String, Settings, Option<super::Condition>) {
        let mut run: Option<&str> = None;
        let mut settings = Settings::new();
        let mut condition = None;
        for &layer in self.stack.iter().rev() {
            let Some(&gid) = self.layout.layers[layer].sources.get(source) else {
                continue;
            };
            let group = &self.layout.groups[gid];
            if *run.get_or_insert(&group.mode) != group.mode {
                break;
            }
            if let Some(shift) = self.shift_of(&self.stack, layer, source) {
                let target = &self.layout.groups[shift];
                return (
                    target.mode.clone(),
                    target.settings.clone(),
                    target.condition.clone(),
                );
            }
            for (key, value) in &group.settings {
                settings.entry(key.clone()).or_insert(value.clone());
            }
            if condition.is_none() {
                condition = group.condition.clone();
            }
        }
        (run.unwrap_or_default().into(), settings, condition)
    }
    pub(crate) fn rebind(&mut self, before: Vec<usize>) {
        let cancelled: Vec<_> = self
            .acts
            .iter()
            .filter(|(_, a)| {
                a.phase == Phase::Tap
                    && self.binding(&a.binding.control).0.map(|b| b.0) != Some(a.binding.layer)
            })
            .map(|(id, _)| *id)
            .collect();
        for id in cancelled {
            self.acts.remove(&id);
        }
        let mut live: std::collections::BTreeSet<_> =
            self.held.iter().map(|c| (c.clone(), Phase::Down)).collect();
        live.extend(
            self.inverted
                .iter()
                .filter(|c| !self.held.contains(*c) || self.between.contains(*c))
                .map(|c| (c.clone(), Phase::Up)),
        );
        live.extend(self.soft_live().into_iter().map(|c| (c, Phase::Soft)));
        for &layer in &self.stack {
            for (source, gid) in &self.layout.layers[layer].sources {
                if self.layout.groups[*gid]
                    .inputs
                    .contains_key("always_on_action")
                {
                    live.insert((format!("{source}/always_on_action"), Phase::Down));
                }
            }
        }
        for (c, p) in self
            .bound
            .keys()
            .filter(|k| !live.contains(*k))
            .cloned()
            .collect::<Vec<_>>()
        {
            self.end(&c, p, false);
        }
        for (c, p) in live {
            let answer = self.binding(&c).0;
            if self.bound.get(&(c.clone(), p)) == Some(&answer) {
                continue;
            }
            self.end(&c, p, true);
            let how = if c.ends_with("/always_on_action") {
                "pressed"
            } else if answer.is_some_and(|a| before.contains(&a.0)) {
                "exposed"
            } else {
                "landed"
            };
            self.establish(&c, p, how);
        }
    }
    pub fn label(&self, control: &str) -> String {
        let (_, entries) = self.binding(control);
        let labels: std::collections::BTreeSet<_> = entries
            .iter()
            .flat_map(|b| &b.entry.commands)
            .filter_map(|c| {
                c.output().or_else(|| match c {
                    super::Operation::MouseWheel { value } => Some(value.clone()),
                    _ => None,
                })
            })
            .collect();
        if labels.is_empty() {
            let gestures: std::collections::BTreeSet<_> = entries
                .iter()
                .flat_map(|b| &b.entry.commands)
                .filter_map(|c| match c {
                    super::Operation::AddLayer { target, .. }
                    | super::Operation::HoldLayer { target, .. } => {
                        Some(self.layout.layers[*target].title.as_str())
                    }
                    _ => None,
                })
                .collect();
            if gestures.is_empty() {
                "—".into()
            } else {
                gestures.into_iter().collect::<Vec<_>>().join(" / ")
            }
        } else {
            labels.into_iter().collect::<Vec<_>>().join(" / ")
        }
    }
}
