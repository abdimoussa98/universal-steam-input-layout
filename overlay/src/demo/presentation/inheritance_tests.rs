//! What a press comes to where layers cover each other, on stacks put together by hand.
use super::*;

const A: &str = "button_diamond/button_a";

fn on(titles: &[&str]) -> Engine {
    let mut e = Engine::new(Layout::catalog().unwrap()[0].clone());
    let index = |title: &&str| e.layout.layers.iter().position(|l| l.title == **title);
    e.stack = titles.iter().map(|title| index(title).unwrap()).collect();
    e
}
fn tap(e: &Engine, control: &str) -> Option<String> {
    e.outcome_of(&e.ahead(), control, true)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn inherited_outputs_obey_chord_guards() {
    let mut e = on(&["Base", "L1: Modifier 0", "L1: Tap Cover"]);
    e.held.insert("switch/left_bumper".into());
    assert_eq!(tap(&e, A).as_deref(), Some("G"));
    let mut e = on(&["Base", "L1!R1: Modifier 2"]);
    e.held.insert("switch/right_bumper".into());
    let typed = tap(&e, A).filter(|what| !what.starts_with("mode "));
    assert_eq!(typed, None, "Empty chord must suppress recovery");
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn absent_inputs_inherit_but_disabled_and_other_modes_do_not() {
    let mut e = on(&["Base", "L1: Modifier 0", "L1: Temp Cursor Gyro"]);
    e.held.insert("switch/left_bumper".into());
    let top = *e.stack.last().unwrap();
    let gid = e.layout.layers[top].sources["button_diamond"];
    let mut group = |change: &dyn Fn(&mut crate::demo::data::Group)| {
        change(&mut Arc::make_mut(&mut e.layout).groups[gid]);
        tap(&e, A)
    };
    assert_eq!(group(&|g| g.inputs.clear()).as_deref(), Some("G"));
    for mode in ["disabled", "dpad"] {
        assert_eq!(group(&|g| g.mode = mode.into()), None, "{mode}");
    }
}
