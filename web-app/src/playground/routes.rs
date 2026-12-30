//! Exits from the live stack, using the same probes as the Guide.
use super::{
    gestures::{HOLDS, MODES, shown},
    names,
    recipes::{
        exits,
        ways::{self, Way},
    },
};
use crate::demo::Engine;
use exits::Exit;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize, PartialEq)]
pub(super) struct Routes {
    goal: &'static str,
    name: String,
    ways: Vec<Route>,
}
#[derive(Serialize, PartialEq)]
struct Route {
    #[serde(flatten)]
    exit: Exit,
    goal: &'static str,
    name: String,
    sticks: bool,
}

fn top(engine: &Engine) -> &'static str {
    HOLDS
        .into_iter()
        .chain(MODES)
        .find(|goal| shown(engine, goal) == "top")
        .unwrap_or("base")
}
fn label(goal: &str) -> String {
    names::named(goal).map_or("Base".into(), |name| names::output(name).0)
}
pub(super) fn current(engine: &Engine) -> Option<Routes> {
    let goal = top(engine);
    let layer = names::named(goal)?;
    let mut groups: Vec<(&'static str, Vec<Way>)> = vec![];
    for way in ways::of(engine, layer) {
        let next = top(&way.after(engine));
        if let Some((_, group)) = groups.iter_mut().find(|(target, _)| *target == next) {
            group.push(way);
        } else {
            groups.push((next, vec![way]));
        }
    }
    let mut ways = vec![];
    for (target, group) in groups {
        for mut exit in exits::told(&group) {
            exit.how = exit.how.replacen("Let go of ", "Release ", 1);
            let sticks = group.contains(&Way::Sticks) && exit.controls == super::labels::STICKS;
            ways.push(Route {
                exit,
                goal: target,
                name: label(target),
                sticks,
            });
        }
    }
    // Keep releases and the stick gesture ahead of alternative button presses.
    ways.sort_by_key(|way| {
        let release = way.exit.controls.iter().any(|c| engine.held.contains(*c));
        (!release, !way.sticks)
    });
    (!ways.is_empty()).then(|| Routes {
        goal,
        name: label(goal),
        ways,
    })
}

pub(super) fn destination(engine: &Engine) -> Value {
    let goal = top(engine);
    json!({"goal":goal,"name":label(goal)})
}
