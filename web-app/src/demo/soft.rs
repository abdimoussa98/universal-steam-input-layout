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

impl Engine {
    /// Only the named, inverted style-2 slot on the effective left stick gets a preview.
    pub(crate) fn modifier_edge(&self) -> Option<f64> {
        self.modifier_edge_on(&self.stack)
    }

    /// Keep the faint position guide during the right pad's double-tap window.
    /// Its temporary block still releases movement and disarms the modifier.
    pub(crate) fn modifier_ring(&self) -> Option<f64> {
        let (top, below) = self.stack.split_last()?;
        if self.layout.layers[*top].title == "RTP: Double Tap" {
            self.modifier_edge_on(below)
        } else {
            self.modifier_edge()
        }
    }

    #[cfg(any(feature = "web", test))]
    pub(crate) fn inherited_modifier(&self) -> bool {
        self.owner_on(&self.stack, "joystick/edge", true)
            .is_some_and(|(owner, _)| owner == 0 && self.stack.len() > 1)
    }

    fn modifier_edge_on(&self, stack: &[usize]) -> Option<f64> {
        let (_, gid) = self.owner_on(stack, "joystick/edge", true)?;
        let group = &self.layout.groups[gid];
        let entry = group.inputs.get("edge")?.iter().find(|e| {
            e.kind == "Soft_Press" && e.flag("edge_binding_invert") && e.value("soft_press_sytle") == 2
                && matches!(e.commands.as_slice(), [super::Operation::Empty { name: Some(name) }] if name == "WASD Modifier")
        })?;
        Some(entry.value("activation_threshold") as f64 / 32767.)
    }

    /// WM2: rest is outside the inverted zone. Re-entering it starts a fresh wait.
    pub(crate) fn update_modifier(&mut self, before: &[usize]) {
        if !self.surfaces.contains_key("joystick") {
            return;
        }
        let edge = self.modifier_edge();
        let ring = edge.or_else(|| self.modifier_ring());
        // WM2 measured a fresh wait when the left stick's own tap cover lands.
        // Other controls can add layers without taking over this edge.
        let cover = before != self.stack
            && self.stack.iter().any(|id| {
                !before.contains(id) && self.layout.layers[*id].title == "LST: Tap Cover"
            });
        let previous = self.bound[Phase::Soft as usize].get("joystick/edge");
        let changed = cover || previous != Some(&self.owner("joystick/edge"));
        let stick = self.surfaces.get_mut("joystick").unwrap();
        let distance = stick.radius() / 32767.;
        let contains = |end| (0.12..end).contains(&distance);
        // The ring previews stick travel. The right pad's double-tap window
        // masks the binding, but the stick has not left the drawn zone.
        stick.preview_since = ring
            .is_some_and(contains)
            .then(|| stick.preview_since.unwrap_or(self.now));
        let inside = edge.is_some_and(contains);
        stick.modifier_since = inside.then(|| {
            if changed {
                self.now
            } else {
                stick.modifier_since.unwrap_or(self.now)
            }
        });
    }

    #[cfg(any(feature = "web", test))]
    pub(crate) fn modifier_preview(&self) -> bool {
        self.surfaces
            .get("joystick")
            .and_then(|s| s.preview_since)
            .is_some_and(|since| self.now.saturating_sub(since) >= 40)
    }

    #[cfg(any(feature = "web", test))]
    pub(crate) fn modifier_active(&self) -> bool {
        self.surfaces
            .get("joystick")
            .and_then(|s| s.modifier_since)
            .is_some_and(|since| self.now.saturating_sub(since) >= 40)
    }
}
