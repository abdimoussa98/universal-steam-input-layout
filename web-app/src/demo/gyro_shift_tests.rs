//! Hold gyro: a mode shift that turns the gyro off while neither stick is touched (R190, A93, A97).
use super::{Engine, Input, Layout};
use serde_json::{Value, json};
use std::sync::Arc;

const FIRE: &str = "right_trigger/edge";

fn off_while_both_are_let_go(other: &str) -> Value {
    json!([{"kind": "chord", "settings": {"edge_binding_invert": "1", "interruptable": "0"},
        "condition": {"all": false, "groups": [[other]]},
        "commands": [{"op": "mode_shift", "source": "gyro", "target": 3}]}])
}
/// Base without a gyro, `Gyro` as hold gyro has it, and a layer above it with a gyro of its own that states no button,
/// so it waits for the one of `Gyro` (A82).
fn engine(stack: &[usize]) -> Engine {
    let group = |id: &str, mode: &str, condition: Value, inputs: Value| json!({"id": id, "mode": mode, "settings": {}, "condition": condition, "inputs": inputs});
    let touches = json!({"left_stick_touch": off_while_both_are_let_go("right_joystick/touch"),
        "right_stick_touch": off_while_both_are_let_go("joystick/touch")});
    let layout = json!({"schema": 1, "controller": "ibex", "gyro": "hold", "variant": "default", "version": "0", "tag": "", "sha256": "",
    "coverage": [], "groups": [
        group("0", "disabled", Value::Null, json!({})),
        group("1", "gyro_to_mouse", json!({"all": false, "groups": [[FIRE]]}), json!({})),
        group("2", "switches", Value::Null, touches),
        group("3", "disabled", Value::Null, json!({})),
        group("4", "gyro_to_mouse", Value::Null, json!({})),
    ], "layers": [
        {"title": "Base", "sources": {"gyro": 0}},
        {"title": "Gyro", "sources": {"gyro": 1, "switch": 2}},
        {"title": "Cursor Gyro", "sources": {"gyro": 4}},
        {"title": "Gamepad", "sources": {"gyro": 0}},
    ]});
    let mut engine = Engine::new(Arc::new(serde_json::from_value(layout).unwrap()));
    let before = engine.stack.clone();
    engine.stack = stack.to_vec();
    engine.rebind(before);
    engine.drain();
    engine
}
fn set(engine: &mut Engine, control: &str, down: bool) -> bool {
    engine.input(&Input::control(control, down));
    engine.advance_to(engine.now + 100);
    engine.gyro_open()
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn it_takes_a_thumb_on_either_stick_and_a_trigger() {
    for (first, second) in [
        ("joystick/touch", "right_joystick/touch"),
        ("right_joystick/touch", "joystick/touch"),
    ] {
        let e = &mut engine(&[0, 1]);
        assert!(!e.gyro_open(), "nothing");
        assert!(!set(e, FIRE, true), "the trigger alone");
        assert!(set(e, first, true), "{first} and the trigger");
        assert!(set(e, second, true), "both thumbs");
        assert!(set(e, first, false), "{second} is left");
        assert!(!set(e, second, false), "no thumb is left");
        assert!(set(e, second, true), "it is back");
        assert!(!set(e, FIRE, false), "the thumb alone");
        assert_eq!(e.error, None);
    }
}
/// The shift reaches over the layers above, and only ever takes the gyro away.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn layers_above_have_their_own_gyro_only_under_a_thumb() {
    let cursor = &mut engine(&[0, 1, 2]);
    assert!(!cursor.gyro_open(), "no thumb is down");
    assert!(!set(cursor, "joystick/touch", true), "the thumb alone");
    assert!(set(cursor, FIRE, true), "its own gyro");
    assert!(!set(cursor, "joystick/touch", false), "the trigger alone");
    let gamepad = &mut engine(&[0, 1, 3]);
    assert!(!set(gamepad, "joystick/touch", true));
    assert!(!set(gamepad, FIRE, true), "it has none");
}
/// A layout from before hold gyro says nothing of it, and is always gyro.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn an_entry_that_does_not_say_is_always_gyro() {
    let mut entry = serde_json::to_value(&*engine(&[0]).layout).unwrap();
    entry.as_object_mut().unwrap().remove("gyro");
    let layout: Layout = serde_json::from_value(entry).unwrap();
    assert!(!layout.holds_gyro());
    assert_eq!(layout.label(), "ibex 0 · always gyro · default");
}
