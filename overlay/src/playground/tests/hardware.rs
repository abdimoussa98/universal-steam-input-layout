//! A controller's reports, and what the page can ask beside pressing things. Synthetic reports: they show how the
//! numbers are read, not that a given controller sends them.
use crate::{
    core::{InputFrame, MotionSample, PadContact},
    playground::Playground,
};

const A: usize = 0;
const SELECT: usize = 4;
const R3: usize = 11;

fn ready() -> Playground {
    let mut play = Playground::new();
    play.set_live(true);
    play.tick(0.);
    play
}
fn pressing(buttons: &[usize]) -> InputFrame {
    let mut frame = InputFrame::default();
    for button in buttons {
        frame.buttons[*button] = true;
    }
    frame
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn reports_play_the_layout_and_the_drawn_controller_only_shows() {
    let mut play = ready();
    play.hold("button_diamond/button_b", "mouse");
    assert!(play.session.engine.held.is_empty(), "the real one plays");
    for (at, buttons) in [
        (10., &[A][..]),
        (60., &[]),
        (200., &[SELECT]),
        (260., &[SELECT, R3]),
        (330., &[SELECT]),
        (400., &[]),
    ] {
        play.tick(at);
        play.hardware(pressing(buttons));
    }
    play.tick(900.);
    assert_eq!(play.session.engine.output.text, "f");
    assert_eq!(play.view(0, 0)["mode"], "Cursor Gyro");
    play.lost();
    assert_eq!(
        play.view(0, 0)["mode"],
        "Base",
        "a lost controller starts over"
    );
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn reports_carry_sticks_pads_triggers_and_a_calibrated_gyro() {
    let mut play = ready();
    let mut frame = pressing(&[]);
    frame.stick_positions[0] = Some([0, -900]);
    frame.touches[0] = Some(true);
    frame.triggers[1] = 1000;
    frame.pads[0] = Some(PadContact {
        position: [0, 860],
        touching: true,
    });
    frame.pad_clicks[0] = Some(true);
    frame.back_buttons[0] = Some(true);
    play.hardware(frame);
    play.tick(30.);
    let down = &play.session.engine.output.down;
    for key in ["W", "DOWN_ARROW", "mouse_button RIGHT"] {
        assert!(down.contains(key), "{key}: {down:?}");
    }
    let engine = &play.session.engine;
    assert!(engine.held.contains("switch/button_back_left_upper"));

    let mut play = ready();
    let sample = |rate, timestamp| InputFrame {
        motion: Some(MotionSample {
            rate: [0, rate, 0],
            timestamp,
            tick_us: 1000,
            modulus: 1 << 32,
        }),
        ..Default::default()
    };
    play.hardware(sample(500, 0));
    play.calibrate();
    play.hardware(sample(500, 10));
    assert_eq!(play.session.engine.gyro.pose, [0.; 3], "its rest is none");
    play.hardware(sample(90_500, 20));
    assert!((play.session.engine.gyro.pose[1] - 0.9).abs() < 1e-9);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_page_can_look_layers_up_turn_the_controller_and_play_again() {
    let mut play = Playground::new();
    let catalog = play.catalog();
    assert_eq!(catalog["layouts"].as_array().unwrap().len(), 6);
    let fn_layer = play.layer_labels("fn").unwrap();
    let l1 = &fn_layer.buttons["switch/left_bumper"];
    assert_eq!(l1.tap.as_ref().unwrap().text, "F10");
    assert!(play.layer_labels("nothing").is_none());

    play.scale(2);
    play.tick(0.);
    play.goto("cursor");
    for frame in 1..200 {
        play.tick(f64::from(frame) * 16.);
    }
    assert_eq!(play.session.engine.now, 1592, "half speed");
    let gyro = |play: &Playground| play.view(0, 0)["gyro"]["state"].clone();
    assert_eq!(play.view(0, 0)["mode"], "Cursor Gyro");
    assert_eq!(
        gyro(&play),
        "touch",
        "it aims while a thumb rests on a stick"
    );
    play.latch("right_joystick/touch");
    assert_eq!(gyro(&play), "on");
    play.motion([0., 5., 0.], 16);
    assert!(play.session.engine.output.pointer[0] < 0.);
    play.recenter();
    assert_eq!(play.session.engine.gyro.pose, [0.; 3]);
    let before = play.snapshot();
    play.replay();
    play.tick(3184.);
    play.tick(3184. + 3200.);
    assert_eq!(play.snapshot()["stack"], before["stack"]);
    assert_eq!(
        play.snapshot()["output"]["pointer"],
        before["output"]["pointer"]
    );
}

/// The gyro card's button does what its text asks for: in Base a tap and then a resting thumb, in Gyro only the thumb.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_thumb_on_the_stick_brings_the_gyro_where_the_layout_has_one() {
    let mut table = [("ibex", "tap"), ("neptune", "tap"), ("dse", "off")].into_iter();
    let mut play = Playground::new();
    let mut now = 0.;
    let mut pass = |play: &mut Playground| {
        for _ in 0..60 {
            now += 16.;
            play.tick(now);
        }
    };
    let state = |play: &Playground| {
        play.view(0, 0)["gyro"]["state"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    for index in [0, 2, 4] {
        play.choose(index);
        pass(&mut play);
        let (controller, asks) = table.next().unwrap();
        assert_eq!(play.catalog[index].controller, controller);
        assert_eq!(state(&play), asks, "{controller}");
        if asks == "off" {
            continue;
        }
        play.aim();
        pass(&mut play);
        assert_eq!(state(&play), "on", "{controller}");
        play.aim();
        pass(&mut play);
        assert_eq!(state(&play), asks, "{controller}");
        play.goto("gyro");
        pass(&mut play);
        assert_eq!(state(&play), "touch", "{controller}");
        play.aim();
        pass(&mut play);
        assert_eq!(state(&play), "on", "{controller}");
    }
}
