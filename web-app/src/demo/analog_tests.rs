use super::{Engine, Input, Layout, Session};
fn engine() -> Engine {
    Engine::new(Layout::catalog().unwrap()[0].clone())
}
fn pad(e: &mut Engine, position: [f64; 2], touching: bool, click: bool) {
    e.input(&Input::Surface {
        source: "right_trackpad".into(),
        position,
        touching,
        click,
    });
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn circular_motion_executes_both_directions_and_resets_on_lift() {
    let mut e = engine();
    pad(&mut e, [0., 0.], true, false);
    e.advance_to(60);
    pad(&mut e, [0., 0.], false, false);
    e.advance_to(110);
    pad(&mut e, [0., -0.9], true, false);
    assert!(
        e.stack_titles().contains(&"RTP: Circular Scroll"),
        "{}",
        e.snapshot()
    );
    for angle in [-60_f64, -30., 0., 30., 60.] {
        pad(
            &mut e,
            [
                angle.to_radians().cos() * 0.9,
                angle.to_radians().sin() * 0.9,
            ],
            true,
            false,
        );
    }
    let forward = e.output.wheel;
    assert!(forward > 0, "{}", e.snapshot());
    for angle in [30_f64, 0., -30., -60., -90.] {
        pad(
            &mut e,
            [
                angle.to_radians().cos() * 0.9,
                angle.to_radians().sin() * 0.9,
            ],
            true,
            false,
        );
    }
    assert!(e.output.wheel < forward);
    pad(&mut e, [0., -0.9], false, false);
    e.advance_to(500);
    assert_eq!(e.stack_titles(), ["Base"]);
    assert!(e.output.down.is_empty());
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn pad_click_arbitrates_center_overlap_and_outer_from_layout() {
    for (radius, expected) in [
        (0., "RTP: Middle Click"),
        (0.735, "RTP: Middle Click"),
        (0.9, "RTP: Mouse Buttons"),
    ] {
        let mut e = engine();
        pad(&mut e, [radius, 0.], true, true);
        e.advance_to(100);
        assert!(
            e.stack_titles().contains(&expected),
            "{radius}: {}",
            e.snapshot()
        );
        pad(&mut e, [radius, 0.], false, false);
        e.advance_to(500);
        assert!(e.output.down.is_empty(), "{}", e.snapshot());
    }
}
fn cursor(e: &mut Engine) {
    for (control, down) in [
        ("switch/button_menu", true),
        ("right_joystick/click", true),
        ("right_joystick/click", false),
        ("switch/button_menu", false),
        ("right_joystick/touch", true),
    ] {
        e.input(&Input::Button {
            control: control.into(),
            down,
        });
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn gyro_accumulates_emits_rearms_and_does_not_replay_gated_motion() {
    let mut e = engine();
    e.motion([0., 30., 0.], 16);
    assert_eq!(e.output.pointer, [0.; 2]);
    cursor(&mut e);
    assert_eq!(e.gyro_status()["active"], true);
    e.motion([0., -0.001, 0.], 16);
    assert_eq!(e.output.pointer, [0.; 2]);
    assert!(e.gyro.pending[0] > 0.);
    e.motion([0., -1., 0.], 16);
    assert!(e.output.pointer[0] > 0.);
    assert_eq!(e.gyro.ticks, 1);
    let before = e.output.pointer;
    e.input(&Input::Recenter);
    assert_eq!(before, e.output.pointer);
    assert_eq!(e.gyro.pending, [0.; 2]);
    e.motion([0.; 3], 16);
    assert_eq!(e.gyro.ticks, 1);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn replay_and_slowdown_keep_identical_logical_events() {
    let layout = Layout::catalog().unwrap()[0].clone();
    let mut a = Session::new(layout.clone());
    let mut b = Session::new(layout);
    b.scale = 10;
    a.tick(0.);
    b.tick(0.);
    for (time, control, down) in [
        (10., "switch/button_menu", true),
        (70., "right_joystick/click", true),
        (130., "right_joystick/click", false),
        (190., "switch/button_menu", false),
    ] {
        a.tick(time);
        b.tick(time * 10.);
        let input = Input::Button {
            control: control.into(),
            down,
        };
        a.input(input.clone());
        b.input(input);
    }
    assert_eq!(a.engine.snapshot(), b.engine.snapshot());
    let expected = a.engine.snapshot();
    a.replay();
    a.tick(0.);
    a.tick(190.);
    assert_eq!(a.engine.snapshot(), expected);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn edge_pad_click_holds_its_half_for_the_arrow_keys() {
    for layout in Layout::catalog().unwrap() {
        if layout.controller != "dse" {
            continue;
        }
        for (x, key) in [(-1., "LEFT_ARROW"), (1., "RIGHT_ARROW")] {
            let mut e = Engine::new(layout.clone());
            let edge = |e: &mut Engine, position: [f64; 2], touching, click| {
                e.input(&Input::Surface {
                    source: "center_trackpad".into(),
                    position,
                    touching,
                    click,
                })
            };
            edge(&mut e, [0.3 * x, 0.], true, false);
            e.advance_to(20);
            edge(&mut e, [0.3 * x, 0.], true, true);
            edge(&mut e, [0.9 * x, 0.], true, true);
            assert!(e.output.down.contains(key), "{x}: {}", e.snapshot());
            edge(&mut e, [0.3 * x, 0.], true, true);
            edge(&mut e, [0.3 * x, 0.], true, false);
            assert!(!e.held.iter().any(|c| c.ends_with("t_click")));
            edge(&mut e, [0.3 * x, 0.], false, false);
            e.advance_to(500);
            assert!(e.output.down.is_empty(), "{}", e.snapshot());
            assert_eq!(e.stack_titles(), ["Base"]);
        }
    }
}
/// SDL gives a turn to the left, a lean to the left and a lift of the front as positive.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_pointer_goes_the_way_the_controller_turns() {
    // Turning right; lifting the front; and with the front held straight up, a lean, which from above is a turn right.
    for (first, turn, expected) in [
        ([0.; 3], [0., -1., 0.], [1., 0.]),
        ([0.; 3], [1., 0., 0.], [0., -1.]),
        ([90., 0., 0.], [0., 0., 1.], [1., 0.]),
    ] {
        let mut e = engine();
        e.motion(first, 1000);
        cursor(&mut e);
        e.motion(turn, 16);
        let went = e
            .output
            .pointer
            .map(|v| if v.abs() < 1. { 0. } else { v.signum() });
        assert_eq!(
            went, expected,
            "{turn:?} after {first:?}: {:?}",
            e.output.pointer
        );
    }
}
/// Every layout has the mixer at 200 of 800, which Steam shows as -50%: all of the sideways turn and half of the other.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_same_turn_goes_twice_as_far_sideways_as_up() {
    let went = |turn| {
        let mut e = engine();
        cursor(&mut e);
        e.motion(turn, 100);
        e.output.pointer.map(f64::abs)
    };
    let ([across, _], [_, up]) = (went([0., -20., 0.]), went([20., 0., 0.]));
    assert!(up > 1. && (across / up - 2.).abs() < 1e-9, "{across} {up}");
}

#[test]
fn wasd_preview_needs_time_in_the_zone_but_never_types_a_key() {
    for layout in Layout::catalog().unwrap() {
        let mut e = Engine::new(layout);
        let lean = |e: &mut Engine, distance| e.surface("joystick", [0., distance], false, false);
        lean(&mut e, 0.);
        e.advance_to(100);
        assert!(!e.modifier_active());
        lean(&mut e, 0.25);
        e.advance_to(139);
        assert!(!e.modifier_active());
        lean(&mut e, 1.);
        e.advance_to(250);
        let typed = e.output.text.clone();
        assert!(!e.modifier_active());
        lean(&mut e, 0.25);
        e.advance_to(290);
        assert!(e.modifier_active());
        assert_eq!(e.output.text, typed);
        lean(&mut e, 0.);
        assert!(!e.modifier_active());
    }
}

#[test]
fn inherited_modifier_keeps_its_wait_across_pad_touch() {
    let mut tested = 0;
    for layout in Layout::catalog().unwrap() {
        if !matches!(layout.controller.as_str(), "ibex" | "neptune") {
            continue;
        }
        let mut e = Engine::new(layout);
        e.surface("joystick", [0., -0.6], false, false);
        tested += 1;
        e.advance_to(25);
        pad(&mut e, [0., 0.], true, false);
        e.advance_to(39);
        assert!(!e.modifier_active());
        for time in [40, 174, 175, 176, 300] {
            e.advance_to(time);
            assert!(e.modifier_active(), "{} at {time}", e.layout.label());
            assert!(e.output.down.contains("W"));
        }
        pad(&mut e, [0.8, 0.], true, false);
        pad(&mut e, [0., 0.], false, false);
        assert!(e.modifier_active());
        assert!(e.output.down.contains("W"));
    }
    assert_eq!(tested, 8);
}

fn assert_stick_preview_during_pad_window(e: &Engine) {
    assert!(e.wears("Double Tap"));
    assert!(e.modifier_ring().is_some());
    assert!(e.modifier_preview());
    assert!(e.modifier_edge().is_none());
    assert!(!e.modifier_active());
    assert!(!e.output.down.contains("W"));
}

#[test]
fn only_the_sticks_own_tap_cover_restarts_its_inherited_modifier() {
    let mut e = engine();
    e.surface("joystick", [0., -0.6], true, false);
    e.advance_to(149);
    assert!(e.modifier_active());
    e.advance_to(150);
    assert!(!e.modifier_active());
    e.advance_to(190);
    assert!(e.modifier_active());
    pad(&mut e, [0., 0.], true, false);
    assert!(e.modifier_active());
    e.advance_to(260);
    pad(&mut e, [0., 0.], false, false);
    assert_stick_preview_during_pad_window(&e);
    e.advance_to(410);
    assert!(e.output.down.contains("W"));
    e.advance_to(449);
    assert!(e.modifier_preview());
    assert!(!e.modifier_active());
    e.advance_to(450);
    assert!(e.modifier_active());
    e.surface("joystick", [0., 0.], false, false);
    assert!(!e.modifier_active());
    assert!(!e.output.down.contains("W"));
}

#[test]
fn moving_out_during_a_pad_window_clears_the_stick_preview() {
    let mut e = engine();
    e.surface("joystick", [0., -0.6], false, false);
    e.advance_to(50);
    pad(&mut e, [0., 0.], true, false);
    e.advance_to(110);
    pad(&mut e, [0., 0.], false, false);
    assert!(e.modifier_preview());
    e.surface("joystick", [0., -1.], false, false);
    assert!(!e.modifier_preview());
    e.surface("joystick", [0., -0.6], false, false);
    e.advance_to(149);
    assert!(!e.modifier_preview());
    e.advance_to(150);
    assert!(e.modifier_preview());
    assert!(!e.modifier_active());
    e.surface("joystick", [0., 0.], false, false);
    assert!(!e.modifier_preview());
}
