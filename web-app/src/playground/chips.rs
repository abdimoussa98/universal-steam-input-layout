//! Reachable entries in the layer bar. Both pad centers share a layer but have distinct inputs.
use super::{
    ALL, Chip, Playground,
    gestures::{self, HOLDS, MODES},
    names::named,
};
use crate::demo::{Layout, presentation::own_name};

const CENTERS: [&str; 2] = ["middle-left", "middle-right"];

pub(super) fn layer(goal: &str) -> &str {
    if CENTERS.contains(&goal) {
        "middle"
    } else {
        goal
    }
}

pub(super) fn center_layer(layout: &Layout, index: usize) -> bool {
    own_name(&layout.layers[index].title) == "Middle Click"
}

fn holds(layout: &Layout) -> impl Iterator<Item = &'static str> + use<'_> {
    HOLDS.into_iter().filter(|goal| {
        layout
            .layers
            .iter()
            .any(|layer| Some(own_name(&layer.title)) == named(goal))
    })
}

impl Playground {
    pub(super) fn offer(&self) -> Vec<Chip> {
        let engine = &self.session.engine;
        let goals = ["base"]
            .into_iter()
            .chain(holds(&engine.layout))
            .chain(MODES);
        let chip = |goal| {
            let lit = gestures::lit(engine, &self.hands, goal);
            let can = |target| gestures::reach(engine, &self.hands, target, lit).is_some();
            let centers = (goal == "middle" && !lit).then(|| CENTERS.map(can));
            Chip {
                goal,
                how: gestures::how(&engine.layout, engine.mode(), goal),
                possible: centers.map_or_else(|| can(goal), |sides| sides.contains(&true)),
                centers,
            }
        };
        goals.map(chip).collect()
    }
    /// Bring a layer up, or take it away if it is up, by the gesture a hand would do.
    pub fn goto(&mut self, goal: &str) {
        let side = CENTERS.iter().position(|name| *name == goal);
        let layer = layer(goal);
        let Some(chip) = self.chips.iter().find(|c| c.goal == layer) else {
            return;
        };
        if !self.can_navigate() || !chip.possible {
            return; // It is on its way.
        }
        let goal = match (side, chip.centers) {
            (Some(i), Some(choices)) if choices[i] => goal,
            (Some(_), _) => return,
            // Existing callers can still request the layer by name.
            (None, Some([true, false])) => CENTERS[0],
            _ => goal,
        };
        let lit = gestures::lit(&self.session.engine, &self.hands, layer);
        if self.start_plan(ALL) {
            let plan = gestures::reach(&self.session.engine, &self.hands, goal, lit);
            self.schedule(plan);
        }
    }
}
