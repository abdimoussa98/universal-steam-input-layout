//! The labels against `tools/demo_labels.py`, which asks the reviewed Python simulator the same questions.
use crate::demo::{Engine, Input, Layout};
use crate::playground::labels::{Does, Labels, thumb};
use serde::Deserialize;
use std::collections::BTreeMap;

type Said = BTreeMap<String, serde_json::Value>;
#[derive(Deserialize)]
struct Survey {
    controller: String,
    #[serde(default = "crate::demo::always")]
    gyro: String,
    variant: String,
    states: Vec<State>,
}
#[derive(Deserialize)]
struct State {
    state: String,
    gesture: Vec<(u64, String, bool)>,
    mode: String,
    sending: BTreeMap<String, String>,
    buttons: BTreeMap<String, Said>,
    sticks: BTreeMap<String, Said>,
    pads: BTreeMap<String, Said>,
}
fn truth() -> Vec<Survey> {
    serde_json::from_str(include_str!("../../../tests/fixtures/demo-labels.json")).unwrap()
}
fn reach(layout: &std::sync::Arc<Layout>, state: &State) -> Engine {
    let mut engine = Engine::new(layout.clone());
    for (wait, control, down) in &state.gesture {
        engine.advance_to(engine.now + wait);
        if !control.is_empty() {
            engine.input(&Input::control(control, *down));
        }
    }
    engine.advance_to(engine.now + 600);
    engine
}
const WAYS: [&str; 4] = ["up", "right", "down", "left"];
fn put(said: &mut Said, name: &str, does: Option<&Does>) {
    if let Some(does) = does {
        said.insert(name.into(), does.id.clone().into());
    }
}
/// The labels in the fixture's own words.
fn said(labels: &Labels) -> [BTreeMap<String, Said>; 3] {
    let buttons = labels.buttons.iter().map(|(control, label)| {
        let mut said = Said::new();
        put(&mut said, "tap", label.tap.as_ref());
        put(&mut said, "hold", label.hold.as_ref());
        if label.full {
            said.insert("full".into(), true.into());
        }
        (control.to_string(), said)
    });
    let sticks = labels.sticks.iter().map(|(source, label)| {
        let mut said = Said::new();
        for (way, does) in WAYS.iter().zip(&label.ways) {
            put(&mut said, way, does.as_ref());
        }
        put(&mut said, "whole", label.whole.as_ref());
        (source.to_string(), said)
    });
    let pads = labels.pads.iter().map(|(source, label)| {
        let mut said = Said::new();
        put(&mut said, "touch", label.touch.as_ref());
        put(&mut said, "press centre", label.centre.as_ref());
        for (index, way) in WAYS.iter().enumerate() {
            put(
                &mut said,
                &format!("swipe {way}"),
                label.swipe[index].as_ref(),
            );
            put(
                &mut said,
                &format!("press {way}"),
                label.ring[index].as_ref(),
            );
        }
        if let Some(circle) = &label.circle {
            let ways = circle
                .each_ref()
                .map(|w| w.as_ref().map_or("nothing", |w| &w.cap));
            assert_eq!(ways, ["Scroll ↓", "Scroll ↑"], "{source}, on and back");
            said.insert("circle".into(), "scroll".into());
        }
        (source.to_string(), said)
    });
    [buttons.collect(), sticks.collect(), pads.collect()]
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn labels_say_what_the_simulator_did() {
    let catalog = Layout::catalog().unwrap();
    let mut wrong = vec![];
    for survey in truth() {
        let layout = catalog
            .iter()
            .find(|l| {
                (&l.controller, &l.gyro, &l.variant)
                    == (&survey.controller, &survey.gyro, &survey.variant)
            })
            .unwrap();
        for state in &survey.states {
            let engine = reach(layout, state);
            assert_eq!(engine.mode(), state.mode, "{}", state.state);
            let [mut buttons, sticks, pads] = said(&Labels::of(&engine));
            for (control, output) in &state.sending {
                if buttons[control].get("tap") != Some(&output.as_str().into()) {
                    let place = format!("{} {}", layout.label(), state.state);
                    wrong.push(format!(
                        "{place}: held {control} sends {output}, says {:?}",
                        buttons[control]
                    ));
                }
            }
            buttons.retain(|control, _| !engine.held.contains(control));
            let place = format!("{} {} {}", survey.controller, survey.variant, state.state);
            for (want, got) in [
                (&state.buttons, buttons),
                (&state.sticks, sticks),
                (&state.pads, pads),
            ] {
                for (control, want) in want {
                    if got.get(control) != Some(want) {
                        wrong.push(format!(
                            "{place}: {control}\n  want {want:?}\n  got  {:?}",
                            got.get(control)
                        ));
                    }
                }
                assert_eq!(want.len(), got.len(), "{place}");
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} labels differ\n{}",
        wrong.len(),
        wrong[..wrong.len().min(30)].join("\n")
    );
}
/// The gyro a held modifier brings covers the layer, and every label stays where it was.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn labels_stay_through_the_gyro_cursor_a_held_modifier_brings() {
    for layout in Layout::catalog().unwrap() {
        for owner in crate::playground::gestures::modifiers(&layout) {
            let mut engine = Engine::new(layout.clone());
            engine.input(&Input::control(owner, true));
            let before = Labels::of(&engine);
            engine.advance_to(400);
            let titles = engine.stack_titles().join(" > ");
            assert!(titles.contains("Held Gyro Cursor"), "{titles}");
            let after = Labels::of(&engine);
            for (control, label) in &before.buttons {
                let same = |l: &crate::playground::labels::Button| (l.tap.clone(), l.hold.clone());
                let place = format!("{} {owner} {control}", layout.label());
                assert_eq!(same(label), same(&after.buttons[control]), "{place}");
            }
            for (source, label) in &before.pads {
                assert_eq!(label.ring, after.pads[source].ring, "{owner} {source}");
                assert_eq!(label.centre, after.pads[source].centre, "{owner} {source}");
            }
        }
    }
}
/// A tap leaves a window open in which the layout ignores some presses, and a scroll that repeats goes on by itself.
/// Neither may blank a label or put another gesture's output on it.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn labels_hold_still_while_something_else_is_going_on() {
    for layout in Layout::catalog().unwrap() {
        let base = Labels::of(&Engine::new(layout.clone()));
        let [left, _] = crate::playground::gestures::modifiers(&layout);
        let mut tapped = Engine::new(layout.clone());
        tapped.input(&Input::control(left, true));
        tapped.advance_to(60);
        tapped.input(&Input::control(left, false));
        let mut pressed = Engine::new(layout.clone());
        let pads = ["right_trackpad", "center_trackpad"];
        let Some(pad) = pads.into_iter().find(|pad| layout.has(pad)) else {
            continue;
        };
        pressed.input(&thumb(pad, [0., -0.9], false));
        pressed.advance_to(20);
        pressed.input(&thumb(pad, [0., -0.9], true));
        for (what, engine) in [("tapped", &mut tapped), ("pressed", &mut pressed)] {
            for _ in 0..12 {
                engine.advance_to(engine.now + 25);
                let now = Labels::of(engine);
                for (control, label) in &now.buttons {
                    let place = format!("{} {what} {} {control}", layout.label(), engine.now);
                    assert!(label.tap.is_some(), "{place} says nothing");
                    let both = [&label.tap, &label.hold].into_iter().flatten();
                    assert!(
                        both.clone().all(|d| !d.id.contains(" + ")),
                        "{place}: {both:?}"
                    );
                }
                for (source, pad) in now.pads.iter().filter(|_| what == "tapped") {
                    let place = format!("{} {} {source}", layout.label(), engine.now);
                    assert_eq!(pad.ring, base.pads[source].ring, "{place}");
                    assert_eq!(pad.centre, base.pads[source].centre, "{place}");
                }
            }
        }
    }
}
