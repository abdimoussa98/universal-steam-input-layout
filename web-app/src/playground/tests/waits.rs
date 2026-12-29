//! The line round a control and the bars under the layers: one wait, however many timers the layout runs for it. And what
//! the Edge's touchpad says of a press.
use super::hands::Table;
use crate::playground::labels::{BUTTONS, PADS, STICKS};
use serde_json::Value;
use std::collections::BTreeMap;

const PAD: &str = "center_trackpad";

/// The waits round each control now, as (start, how far, where the mark is).
fn rings(table: &Table) -> BTreeMap<String, Vec<(u64, f64, Option<f64>)>> {
    let view = table.play.view(0, 0);
    let mut found = BTreeMap::<String, Vec<_>>::new();
    for timer in view["timers"].as_array().unwrap() {
        let one = (
            timer["start"].as_u64().unwrap(),
            timer["progress"].as_f64().unwrap(),
            timer["mark"].as_f64(),
        );
        for control in timer["controls"].as_array().unwrap() {
            let control = control.as_str().unwrap().to_owned();
            found.entry(control).or_default().push(one);
        }
    }
    found
}
/// Press or touch, let go, and do it again: in each part the line runs once from full to empty, and its mark stays put.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_line_round_a_control_only_ever_empties() {
    let (mut parted, mut runs) = (0, 0);
    let touches: Vec<_> = STICKS.iter().chain(&PADS).collect();
    for mut table in Table::every() {
        for what in BUTTONS.iter().chain(touches.iter().copied()) {
            table.play.reset();
            table.wait(16);
            let mut last = BTreeMap::<String, (u64, f64, Option<f64>)>::new();
            for (down, ms) in [(true, 80), (false, 80), (true, 80), (false, 800)] {
                match (down, touches.contains(&what)) {
                    (true, true) => table.play.thumb(what, "one", [0.; 2], false),
                    (true, false) => table.play.hold(what, "one"),
                    (false, _) => table.play.let_go("one"),
                }
                for _ in 0..ms / 16 {
                    table.wait(16);
                    for (control, waits) in rings(&table) {
                        let place = format!("{} {what}: {control}", table.place());
                        assert_eq!(waits.len(), 1, "{place} has more than one line: {waits:?}");
                        let (start, now, mark) = waits[0];
                        let before = last.insert(control, waits[0]);
                        match before.filter(|b| b.0 == start) {
                            Some((_, was, at)) => {
                                assert!(now > was, "{place} fills again, from {was} to {now}");
                                assert_eq!(at, mark, "{place}: the mark moves");
                            }
                            None => runs += 1,
                        }
                        parted += usize::from(mark.is_some());
                    }
                }
            }
            assert!(rings(&table).is_empty(), "{} {what}", table.place());
        }
    }
    assert!(parted > 100 && runs > 60, "{parted} moments, {runs} lines");
}
/// A tap on Start: Tab comes at the mark, a third of the way, and a second press counts until the end.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_mark_is_where_the_key_is_typed() {
    for start in ["switch/button_escape", "switch/left_bumper"] {
        let mut table = Table::on(0);
        table.play.hold(start, "one");
        table.wait(48);
        table.play.let_go("one");
        table.play.tick(48.);
        let since = table.mark();
        let one = |table: &Table| table.play.view(0, 0)["timers"][0].clone();
        let (first, mut typed) = (one(&table), None);
        let steps = first["steps"].as_array().unwrap();
        let said: Vec<_> = steps.iter().map(|s| &s["outcome"]).collect();
        assert_eq!(said.len(), 2, "{first}");
        assert_eq!(said[1], "Window closes", "{first}");
        for at in 1..150 {
            table.play.tick(48. + f64::from(at));
            if typed.is_none() && table.play.session.engine.output.sequence > since {
                let events = table.play.session.engine.output.events.iter();
                let sent = events.filter(|e| e.sequence > since);
                typed = sent
                    .filter(|e| matches!(e.kind.as_str(), "down" | "tap"))
                    .map(|_| f64::from(at) / 150.)
                    .next();
            }
        }
        let mark = first["mark"].as_f64().unwrap();
        let typed = typed.unwrap();
        assert!((mark - typed).abs() < 0.01, "{start}: {mark} and {typed}");
    }
}
/// Steam reports the half under the thumb beside the press. It is one press, wherever the thumb is, and says what it typed.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_press_on_the_edges_touchpad_is_one_row() {
    let places = [[-0.7, 0.], [0., 0.], [0.7, 0.], [0., -0.7], [0., 0.7]];
    let (mut seen, mut edges) = (0, 0);
    for mut table in Table::every() {
        if !table.place().starts_with("dse") {
            continue;
        }
        edges += 1;
        let mut came = vec![];
        for place in places {
            table.play.reset();
            table.play.thumb(PAD, "one", place, true);
            table.wait(160);
            let view = table.play.view(0, 0);
            for event in view["events"].as_array().unwrap() {
                let named = event["causes"].to_string() + &event["text"].to_string();
                assert!(
                    !named.contains("_click") && !named.contains("half"),
                    "{event}"
                );
            }
            table.play.let_go("one");
            table.wait(320);
            let acts = table.play.view(0, 0)["acts"].as_array().unwrap().clone();
            let rows: Vec<&Value> = acts.iter().filter(|a| a["name"] != "Touchpad").collect();
            assert_eq!(rows.len(), 1, "{place:?}: {acts:?}");
            assert_eq!(rows[0]["name"], "Touchpad press", "{acts:?}");
            came.push(rows[0]["came"][0]["text"].as_str().map(String::from));
            seen += 1;
        }
        println!("{} {came:?}", table.place());
    }
    assert!(edges > 0);
    assert_eq!(seen, edges * places.len());
}
