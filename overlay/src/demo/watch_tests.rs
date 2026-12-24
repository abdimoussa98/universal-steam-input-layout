use super::{Engine, Gesture, Layout, Session, watch::Wait};

fn engine(index: usize) -> Engine {
    Engine::new(Layout::catalog().unwrap()[index].clone())
}
/// Every recipe on every layout, with the mode it ends in, its text and its wheel.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn recipes_reach_what_their_names_say() {
    for layout in Layout::catalog().unwrap() {
        for recipe in layout.recipes() {
            let mut session = Session::new(layout.clone());
            session.play(recipe.steps, recipe.end);
            session.tick(0.);
            session.tick(recipe.end as f64 + 1.);
            let engine = &session.engine;
            let case = format!("{} · {}", layout.label(), recipe.name);
            assert_eq!(engine.error, None, "{case}");
            assert!(!recipe.how.is_empty(), "{case}");
            assert!(!session.replaying, "{case}");
            assert!(engine.held.is_empty(), "{case}: {:?}", engine.held);
            let typed = |key: &str| {
                let mut events = engine.output.events.iter();
                events.any(|e| matches!(e.kind.as_str(), "down" | "tap") && e.detail == key)
            };
            let reached = match recipe.name {
                "Tap a modifier" => engine.output.wheel == 1 && engine.mode() == "Base",
                "Modifier + button" => engine.output.text == "g" && engine.mode() == "Base",
                "Both modifiers" => engine.output.text.len() == 1 && engine.mode() == "Base",
                "Tap, then hold" => engine.output.wheel != 0 && engine.stack == [0],
                "Cursor Gyro" => engine.mode() == "Cursor Gyro" && engine.output.pointer != [0.; 2],
                "Thumb gyro" => engine.mode() == "Base" && engine.output.pointer != [0.; 2],
                "Steering" => engine.mode() == "Steering" && typed("A") && typed("D"),
                "Gamepad" => engine.mode() == "Gamepad" && typed("xinput_button A"),
                "Menu Keys" => engine.mode() == "Menu Keys",
                "Circle to scroll" => engine.output.wheel > 2 && engine.stack == [0],
                "Swipe for keys" => typed("RETURN") && typed("TAB"),
                name => panic!("no check for {name}"),
            };
            assert!(
                reached,
                "{case}: {} {:?} {:?} {}",
                engine.mode(),
                engine.stack_titles(),
                engine.output.text,
                engine.output.wheel
            );
        }
    }
}
/// A forecast is the layout run ahead, so doing the gesture must give the same answer and change nothing now.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn forecasts_match_the_gesture_and_leave_the_engine_alone() {
    let mut e = engine(0);
    let before = e.snapshot().to_string();
    assert_eq!(e.forecast("button_diamond/button_a", Gesture::Tap), "F");
    assert_eq!(
        e.forecast("switch/left_bumper", Gesture::Tap),
        "Scroll down"
    );
    assert_eq!(e.snapshot().to_string(), before);
    e.input(&super::Input::control("switch/left_bumper", true));
    e.advance_to(120);
    assert_eq!(
        e.forecast("switch/left_bumper", Gesture::Release),
        "Scroll down"
    );
    let ahead = e.forecast("button_diamond/button_a", Gesture::Tap);
    assert_eq!(ahead.split(" · ").next(), Some("G"), "{ahead}");
    assert_eq!(e.answering("switch/left_bumper"), Some("L1: Modifier 0"));
}
/// What the rail offers while a modifier's window is open, against doing each one.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_release_window_offers_its_three_ways_on() {
    let bumper = "switch/left_bumper";
    let window = || {
        let mut e = engine(0);
        e.input(&super::Input::control(bumper, true));
        e.advance_to(100);
        e.input(&super::Input::control(bumper, false));
        e.advance_to(150);
        e
    };
    let start = window();
    let ways = [Gesture::Tap, Gesture::Hold, Gesture::Wait];
    let said = ways.map(|g| start.forecast(bumper, g));
    let mut waited = window();
    waited.advance_to(1500);
    assert_eq!(waited.output.wheel, 1, "a single tap scrolls once");
    let mut again = window();
    again.input(&super::Input::control(bumper, true));
    again.advance_to(190);
    again.input(&super::Input::control(bumper, false));
    again.advance_to(1500);
    println!("{said:?} {} {}", waited.output.wheel, again.output.wheel);
    assert_eq!(
        said[0].contains("Scroll"),
        again.output.wheel > 0,
        "{said:?}"
    );
    assert!(said.iter().all(|s| !s.is_empty()));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn countdowns_name_the_control_and_what_it_waits_for() {
    let mut e = engine(0);
    let bumper = "switch/left_bumper";
    e.input(&super::Input::control(bumper, true));
    let holds = e.countdowns();
    assert!(
        holds
            .iter()
            .any(|c| c.kind == Wait::Hold && c.controls == [bumper] && c.due == 300),
        "{}",
        serde_json::to_string(&holds).unwrap()
    );
    e.advance_to(150);
    e.input(&super::Input::control(bumper, false));
    let windows = e.countdowns();
    assert!(
        windows
            .iter()
            .any(|c| c.kind == Wait::Window && c.controls == [bumper] && c.due > e.now),
        "{}",
        serde_json::to_string(&windows).unwrap()
    );
    e.advance_to(2000);
    assert!(e.countdowns().is_empty());
    let scroll = e.output.events.iter().find(|x| x.kind == "tap").unwrap();
    assert_eq!(scroll.from, [bumper], "an output names its control");
}
