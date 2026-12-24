//! What the page says happened: one row for each act, read back against what was done.
use crate::playground::{
    Playground,
    labels::{BUTTONS, PADS, STICKS, has},
    names,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Everything told about one recipe, as `name | how | what came of it`, oldest first. It is read the way the page
/// reads it: only what changed since the last look.
fn told(layout: usize, name: &str) -> Vec<String> {
    let mut play = Playground::new();
    play.scale(1);
    play.choose(layout);
    let index = play.recipes.iter().position(|r| r.name == name).unwrap();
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
/// Each gesture the page can show, and all that may be said of it. `{l}` and `{r}` are the modifiers' buttons.
const TOLD: [(&str, &[&str]); 11] = [
    ("Tap a modifier", &["{l} | tap | Scroll down"]),
    (
        "Modifier + button",
        &["{l} | held | Mod 0, Cursor gyro", "{l} + A | tap | G"],
    ),
    (
        "Both modifiers",
        &[
            "{l} | held | Mod 0",
            "{l} + {r} | held | Mod 2",
            "{l} + {r} + A | tap | M",
        ],
    ),
    (
        "Tap, then hold",
        &["{l} | tap | Scroll down", "{l} | held | Scroll down ×10"],
    ),
    (
        "Cursor Gyro",
        &[
            "Select | held | Fn, Cursor Gyro (on)",
            "Select + R3 | tap | Let go to switch",
            "Tilt |  | Moves the pointer",
        ],
    ),
    (
        "Steering",
        &[
            "Start | held | Fn, Steering (on)",
            "Start + L3 | tap | Let go to switch",
            "Left stick | held | D, A",
        ],
    ),
    (
        "Gamepad",
        &[
            "Start | held | Fn, Gamepad (on)",
            "Start + R3 | tap | Let go to switch",
            "A | tap | Xbox A",
        ],
    ),
    (
        "Menu Keys",
        &[
            "Select | held | ",
            "Select + Start | held | Fn, Menu Keys (on)",
            "D-pad down | tap | ↓",
            "A | tap | Enter",
        ],
    ),
    (
        "Thumb gyro",
        &[
            "Right stick | held | Temporary Gyro",
            "Tilt |  | Moves the pointer",
        ],
    ),
    (
        "Circle to scroll",
        &["Right pad | held | Circular Scroll, Scroll down ×26"],
    ),
    (
        "Swipe for keys",
        &["{pad} | held | Enter", "{pad} | held | Tab"],
    ),
];
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn each_gesture_is_told_in_a_few_rows_on_every_layout() {
    for layout in 0..Playground::new().catalog.len() {
        let mut play = Playground::new();
        play.choose(layout);
        let chosen = &play.session.engine.layout;
        // One variant has its modifiers on the bumpers, the other on the triggers. The recipe says which.
        let bumpers = play.recipes[0].how.contains("L1");
        let (l, r) = if bumpers { ("L1", "R1") } else { ("L2", "R2") };
        let edge = chosen.controller == "dse";
        let pad = if edge { "Touchpad" } else { "Left pad" };
        for recipe in &play.recipes {
            let (_, rows) = TOLD.iter().find(|(n, _)| *n == recipe.name).unwrap();
            let named = |row: &&str| {
                let row = row.replace("{l}", l).replace("{r}", r);
                row.replace("{pad}", pad)
            };
            let mut want: Vec<_> = rows.iter().map(named).collect();
            if edge && recipe.name == "Steering" {
                // It can't feel a thumb on a stick, so there each lean is an act.
                want.pop();
                want.extend(["D", "A"].map(|key| format!("Left stick | held | {key}")));
            }
            let told = told(layout, recipe.name);
            assert_eq!(told, want, "{} · {}", chosen.label(), recipe.name);
        }
    }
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
    for layout in [0, 2, 4] {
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
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn random_play_is_told_in_full() {
    let mut seed = 7_u64;
    let mut roll = |most: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % most
    };
    // A browser gives a test less time.
    let rounds = if cfg!(target_arch = "wasm32") { 6 } else { 18 };
    for round in 0..rounds {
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
