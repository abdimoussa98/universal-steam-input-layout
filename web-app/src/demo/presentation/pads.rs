use super::{Engine, Layout, Operation};
use crate::demo::data::{Group, number};

impl Layout {
    fn pad_groups<'a>(&'a self, source: &str, group: &'a Group, depth: usize) -> Vec<&'a Group> {
        let mut groups = vec![group];
        if depth == 0 {
            return groups;
        }
        for op in group.inputs.values().flatten().flat_map(|e| &e.commands) {
            if let Operation::AddLayer { target, .. } | Operation::HoldLayer { target, .. } = op
                && let Some(gid) = self.layers[*target].sources.get(source)
            {
                groups.extend(self.pad_groups(source, &self.groups[*gid], depth - 1));
            }
        }
        groups
    }
}
impl Engine {
    /// How far out a press on a pad still counts as its centre, and from where it counts as the ring, as shares of
    /// the pad's half: the Soft Press thresholds along the press's chain. Between the two, the centre wins.
    pub(crate) fn press_ranges(&self, source: &str) -> (f64, f64) {
        let owner = self.owner(&format!("{source}/click"));
        let group = owner.map(|(_, gid)| &self.layout.groups[gid]);
        let groups = group.map(|g| self.layout.pad_groups(source, g, 3));
        let groups = groups.unwrap_or_default();
        let (mut outer, mut inner): (Option<f64>, Option<f64>) = (None, None);
        let presses = groups.iter().filter_map(|g| g.inputs.get("edge")).flatten();
        for entry in presses.filter(|e| e.kind == "Soft_Press") {
            let value = number(&entry.settings, "activation_threshold", 0.);
            if entry.flag("edge_binding_invert") {
                inner = Some(inner.unwrap_or(value).max(value));
            } else {
                outer = Some(outer.unwrap_or(value).min(value));
            }
        }
        let share = |v: Option<f64>| v.unwrap_or(23000.) / 32767.;
        (share(inner), share(outer))
    }
}
