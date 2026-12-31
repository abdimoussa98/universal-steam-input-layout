//! What the page says happened: one row for each act, read back against what was done.
use super::{
    on_each_layout,
    told::{TOLD, fired, unfelt},
};
use crate::demo::Layout;
use crate::playground::{
    Playground,
    gestures::{aim_button, modifiers},
    labels::{BUTTONS, PADS, STICKS, has},
    names,
    recipes::Recipe,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Everything told about one recipe, as `name | how | what came of it`, oldest first. It is read the way the page
/// reads it: only what changed since the last look.
fn told(layout: usize, index: usize) -> Vec<String> {
    let mut play = Playground::new();
    play.scale(1);
    play.choose(layout);
    play.play(index);
    let (mut acts, mut seen) = (BTreeMap::new(), 0);
    play.tick(0.);
    for frame in 1.. {
        play.tick(f64::from(frame) * 16.);
        let view = play.view(0, seen);
        seen = view["sequence"].as_u64().unwrap();
        for act in view["acts"].as_array().unwrap() {
            acts.insert(act["id"].as_u64().unwrap(), act.clone());
        }
        if !play.session.replaying {
            break;
        }
    }
    acts.values().map(line).collect()
}
fn line(act: &Value) -> String {
    let came = act["came"].as_array().unwrap().iter().map(|c| {
        let count = c["count"].as_u64().unwrap();
        let on = if c["on"] == true { " (on)" } else { "" };
        let text = c["text"].as_str().unwrap();
        match count {
            1 => format!("{text}{on}"),
            _ => format!("{text} ×{count}{on}"),
        }
    });
    let how = act["how"].as_str().unwrap();
    let how = if how.ends_with(" s") { "held" } else { how };
    let came: Vec<_> = came.collect();
    format!(
        "{} | {how} | {}",
        act["name"].as_str().unwrap(),
        came.join(", ")
    )
}
// Native only: all of these tests together have 20 seconds in a browser. The browser suite plays each gesture too.
#[test]
fn each_scene_is_told_in_a_few_rows_on_every_layout() {
    on_each_layout(|index, layout| {
        let [l, r] = modifiers(layout).map(names::control);
        let edge = !layout.controls().contains("joystick/touch");
        let pad = if edge { "Touchpad" } else { "Left pad" };
        for (scene, recipe) in Recipe::all(layout).into_iter().enumerate() {
            let own = edge && recipe.name == "Held Gyro Cursor";
            let name = format!("{}{}", recipe.name, if own { ", Edge" } else { "" });
            let name = if recipe.alternate && recipe.name != "Circle to scroll" {
                format!("{name}, other")
            } else {
                name
            };
            let name = super::recipes::binding_case(&recipe).unwrap_or(&name);
            let (_, rows) = TOLD.iter().find(|(n, _)| *n == name).unwrap();
            let named = |row: &&str| {
                let row = row.replace("{l}", &l).replace("{r}", &r);
                row.replace("{pad}", pad)
            };
            let mut want: Vec<_> = rows.iter().map(named).collect();
            if edge {
                unfelt(recipe.name, &mut want);
            }
            if layout.holds_gyro() {
                fired(&names::control(aim_button(layout)), &mut want);
            }
            let told = told(index, scene);
            assert_eq!(told, want, "{} · {name}", layout.label());
        }
    });
}
/// The rows of a hand that is still at it: what goes on is marked, and what another button types is not its doing.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_row_belongs_to_the_button_that_caused_it() {
    let mut play = Playground::new();
    play.scale(1);
    play.tick(0.);
    let a = "button_diamond/button_a";
    let bumper = "switch/left_bumper";
    play.hold(a, "one");
    play.tick(100.);
    play.hold(bumper, "two");
    play.tick(500.);
    let rows = |play: &Playground| -> Vec<String> {
        let view = play.view(0, 0);
        view["acts"].as_array().unwrap().iter().map(line).collect()
    };
    let now = rows(&play);
    assert_eq!(now.len(), 2, "{now:?}");
    assert!(
        now[0].starts_with("A + L1 | holding | Mod 0 (on)"),
        "newest first: {now:?}"
    );
    assert!(now[1].starts_with("A | holding | F"), "{now:?}");
    play.let_go("two");
    play.tick(700.);
    let after = rows(&play);
    assert!(after[0].starts_with("A + L1 | held | Mod 0"), "{after:?}");
    assert!(
        !after[0].contains('F') && !after[0].contains(", G"),
        "{after:?}"
    );
    play.reset();
    assert!(rows(&play).is_empty(), "a reset clears the list");
}
/// With a thumb on the left stick one layer times both menu buttons. What comes belongs to the one that is held.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn one_menu_button_is_not_taken_for_the_other() {
    // In the alternative layouts the bumpers click, so nothing changes under the menu button.
    for layout in ["ibex", "neptune", "dse"].map(Layout::first) {
        let mut play = Playground::new();
        play.scale(1);
        play.choose(layout);
        play.tick(0.);
        play.hold("switch/left_bumper", "one");
        play.tick(500.);
        play.hold("switch/button_menu", "two");
        play.tick(700.);
        play.thumb("joystick", "three", [0.9, 0.], false);
        play.tick(800.);
        play.let_go("one");
        play.tick(840.);
        let owners = play.view(0, 0)["lifecycles"].to_string();
        assert!(!owners.contains("button_escape"), "{layout}: {owners}");
        play.let_go("two");
        play.tick(1200.);
        let rows: Vec<_> = play.story.since(0).iter().map(line).collect();
        let select = rows.iter().find(|r| r.starts_with("L1 + Select |"));
        assert!(select.unwrap().contains("Escape"), "{layout}: {rows:?}");
    }
}
/// Presses, touches and presses of the pads in no order at all: every output is told once, by the act of a control that
/// caused it, and what is said to be on or down is.
// Native only, as above.
#[test]
fn random_play_is_told_in_full() {
    let mut seed = 7_u64;
    let mut roll = |most: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % most
    };
    for round in 0..18 {
        let mut play = Playground::new();
        play.scale(1);
        play.choose(round % 6);
        play.tick(0.);
        let layout = play.session.engine.layout.clone();
        let controls = layout.controls();
        let buttons: Vec<_> = BUTTONS.iter().filter(|c| controls.contains(**c)).collect();
        let thumbs: Vec<_> = STICKS
            .iter()
            .chain(&PADS)
            .filter(|s| has(&layout, s))
            .collect();
        let mut wall = 0.;
        for _ in 0..45 {
            let hand = ["one", "two", "three"][roll(3)];
            play.let_go(hand);
            if roll(3) > 0 {
                let position = [[0., 0.], [0., -0.9], [0.9, 0.], [-0.6, 0.6]][roll(4)];
                match roll(3) {
                    0 => play.thumb(thumbs[roll(thumbs.len())], hand, position, roll(2) == 0),
                    _ => play.hold(buttons[roll(buttons.len())], hand),
                }
            }
            wall += [10., 40., 90., 200., 500.][roll(5)];
            play.tick(wall);
            check(
                &play,
                &format!("{} round {round} at {wall}", layout.label()),
            );
        }
    }
}
fn check(play: &Playground, place: &str) {
    let engine = &play.session.engine;
    for timer in engine.countdowns() {
        let on = engine.stack_titles().contains(&timer.layer.as_str());
        assert!(on, "{place}: {} runs in no layer that is on", timer.layer);
    }
    assert!(engine.error.is_none(), "{place}: {:?}", engine.error);
    let events = engine.output.events.iter();
    let sent = events.filter(|e| matches!(e.kind.as_str(), "down" | "tap") && !e.from.is_empty());
    let acts = play.story.since(0);
    let came = acts.iter().flat_map(|act| act["came"].as_array().unwrap());
    let (layers, outputs): (Vec<_>, Vec<_>) = came.partition(|c| c["tone"] != "");
    let named = ["Let go to switch", "Moves the pointer"];
    let typed = outputs
        .iter()
        .filter(|c| !named.contains(&c["text"].as_str().unwrap()));
    let told: u64 = typed.map(|c| c["count"].as_u64().unwrap()).sum();
    assert_eq!(told, sent.count() as u64, "{place}: {acts:?}");
    for layer in layers.iter().filter(|l| l["on"] == true) {
        let title = |t: &&str| names::layer(t).0 == layer["text"].as_str().unwrap();
        assert!(
            engine.stack_titles().iter().any(title),
            "{place}: {layer} is not on"
        );
    }
    let down = outputs
        .iter()
        .filter(|c| c["on"] == true && !named.contains(&c["text"].as_str().unwrap()));
    let down: std::collections::BTreeSet<_> = down.map(|c| c["text"].as_str().unwrap()).collect();
    let held: Vec<_> = engine
        .output
        .down
        .iter()
        .map(|id| names::output(id))
        .collect();
    let held: std::collections::BTreeSet<_> = held
        .iter()
        .map(|(text, kind)| {
            if *kind == "pad" {
                format!("Xbox {text}")
            } else {
                text.clone()
            }
        })
        .collect();
    assert_eq!(
        down,
        held.iter().map(String::as_str).collect(),
        "{place}: down"
    );
}
/// The page starts slow enough to follow. A real hand can't be slowed down.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_drawn_controller_is_slow_and_a_real_one_is_not() {
    let mut play = Playground::new();
    let runs = |play: &mut Playground, wall: f64| {
        play.wake();
        play.tick(wall);
        let before = play.session.engine.now;
        play.tick(wall + 800.);
        play.session.engine.now - before
    };
    assert_eq!(runs(&mut play, 0.), 100, "an eighth of full speed");
    play.set_live(true);
    assert_eq!(
        runs(&mut play, 1000.),
        800,
        "a real controller plays at full speed"
    );
    play.set_live(false);
    assert_eq!(
        play.session.scale, 8,
        "and the drawn one is as slow as before"
    );
    for (asked, given) in [(1, 1), (64, 64), (0, 1), (255, 64)] {
        play.scale(asked);
        assert_eq!(play.session.scale, given);
    }
    play.choose(1);
    assert_eq!(play.session.scale, 64, "another layout keeps the speed");
}
