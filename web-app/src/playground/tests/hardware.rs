//! A controller's reports, and what the page can ask beside pressing things. Synthetic reports: they show how the
//! numbers are read, not that a given controller sends them.
use crate::{
    core::{InputFrame, MotionSample, PadContact},
    demo::Layout,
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
    play.hardware(pressing(&[]));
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
    assert_eq!(play.view(0, 0)["mode"], "Gyro Cursor");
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
fn a_little_is_part_of_a_step(play: &mut Playground) {
    let step = |play: &Playground| play.view(0, 0)["gyro"]["step"].clone();
    assert_eq!(step(play), serde_json::json!({"at": [0., 0.], "taken": 0}));
    play.motion([0., 0.1, 0.], 16);
    let at = step(play)["at"].clone();
    assert!(at[1] == 0., "it only turns sideways: {at}");
    let begun = at[0].as_f64().unwrap().abs();
    assert!((0.01..1.).contains(&begun), "{begun} of a step");
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_page_can_look_layers_up_turn_the_controller_and_play_again() {
    let mut play = Playground::new();
    let catalog = play.catalog();
    let layouts = catalog["layouts"].as_array().unwrap().len();
    assert_eq!(layouts, Layout::catalog().unwrap().len());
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
    assert_eq!(play.view(0, 0)["mode"], "Gyro Cursor");
    assert_eq!(
        gyro(&play),
        "touch",
        "it aims while a thumb rests on a stick"
    );
    play.latch("right_joystick/touch");
    assert_eq!(gyro(&play), "on");
    a_little_is_part_of_a_step(&mut play);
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

fn state(play: &Playground) -> String {
    let gyro = play.view(0, 0)["gyro"]["state"].clone();
    gyro.as_str().unwrap().to_owned()
}
/// The page says which sticks and pads feel a thumb, and resting one there does what the gyro's card asks for: in Base
/// after a tap, in Gyro at once. The Edge's sticks feel none.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_thumb_on_the_stick_brings_the_gyro_where_the_layout_has_one() {
    const STICK: &str = "right_joystick";
    let all = vec!["joystick", STICK, "left_trackpad", "right_trackpad"];
    let table = [
        ("ibex", "tap", all.clone()),
        ("neptune", "tap", all),
        ("dse", "off", vec!["center_trackpad"]),
    ];
    let mut play = Playground::new();
    let mut now = 0.;
    let mut pass = |play: &mut Playground, ms: u32| {
        for _ in 0..ms / 16 {
            now += 16.;
            play.tick(now);
        }
    };
    play.scale(1);
    for (controller, asks, feels) in table {
        let index = Layout::first(controller);
        play.choose(index);
        pass(&mut play, 32);
        let layout = &play.catalog()["layouts"][index];
        assert_eq!(layout["controller"], controller);
        assert_eq!(layout["feels"], serde_json::json!(feels), "{controller}");
        assert_eq!(state(&play), asks, "{controller}");
        if asks == "off" {
            continue;
        }
        play.thumb(STICK, "finger", [0.; 2], false);
        pass(&mut play, 64);
        assert_eq!(state(&play), "tap", "{controller}: a first touch is none");
        play.let_go("finger");
        pass(&mut play, 64);
        play.park(STICK, [0.; 2], false);
        pass(&mut play, 320);
        assert_eq!(state(&play), "on", "{controller}: the second is left there");
        play.park(STICK, [0.; 2], false);
        pass(&mut play, 960);
        assert_eq!(state(&play), asks, "{controller}");
        for (gap, stays) in [(800, false), (96, true)] {
            for _ in 0..2 {
                play.thumb(STICK, "finger", [0.; 2], false);
                pass(&mut play, 64);
                play.untouch(STICK, "finger");
                pass(&mut play, gap);
            }
            let parked = play.hands.parked().any(|source| source == STICK);
            assert_eq!(parked, stays, "{controller}: taps {gap} ms apart");
            assert_eq!(state(&play) == "on", stays, "{controller}");
        }
        play.reset();
        play.goto("gyro");
        pass(&mut play, 960);
        assert_eq!(state(&play), "touch", "{controller}");
        play.park(STICK, [0.; 2], false);
        pass(&mut play, 320);
        assert_eq!(state(&play), "on", "{controller}");
    }
}

/// The controller can always be turned, and is drawn so. How far and how fast is only read while the gyro is on, from
/// where it was then: evenly, whatever the reports are like, and not at all once they stop or the hand brings it back.
#[test]
fn the_gyro_reads_only_while_it_is_on() {
    let mut play = Playground::new();
    play.scale(1);
    let mut now = 0.;
    let mut turn = |play: &mut Playground, degrees: [f64; 3], times: usize| {
        for _ in 0..times {
            now += 10.;
            play.tick(now);
            play.motion(degrees, 10);
        }
        play.view(0, 0)["gyro"].clone()
    };
    let near = |value: &serde_json::Value, wanted: [f64; 3]| {
        let far = |i: usize| (value[i].as_f64().unwrap() - wanted[i]).abs();
        assert!((0..3).all(|i| far(i) < 0.5), "{value} for {wanted:?}");
    };
    let off = turn(&mut play, [0.3, -1., 0.], 40);
    assert_eq!(off["state"], "tap", "Base has it off");
    near(&off["pose"], [0.; 3]);
    near(&off["turned"], [0.; 3]);
    near(&off["rate"], [0.; 3]);
    assert_eq!(play.session.engine.output.pointer, [0.; 2]);
    play.goto("gyro");
    play.park("right_joystick", [0.; 2], false);
    let on = turn(&mut play, [0.; 3], 40);
    assert_eq!(on["state"], "on");
    near(&on["turned"], [0.; 3]);
    let seen = turn(&mut play, [0.3, -1., 0.], 40);
    near(&seen["rate"], [30., -100., 0.]);
    near(&seen["turned"], [12., -40., 0.]);
    near(&seen["pose"], [12., -40., 0.]);
    assert_ne!(play.session.engine.output.pointer, [0.; 2], "it aims");
    assert_eq!(seen["step"], serde_json::Value::Null, "Gyro has no steps");
    let first = turn(&mut play, [0., 2., 0.], 1);
    let rate = first["rate"][1].as_f64().unwrap();
    assert!(-100. < rate && rate < 0., "a jerk is evened out: {rate}");
    near(&turn(&mut play, [0.; 3], 40)["rate"], [0.; 3]);
    turn(&mut play, [0., 1., 0.], 40);
    play.recenter();
    near(&play.view(0, 0)["gyro"]["rate"], [0.; 3]);
    let moving = turn(&mut play, [0., 1., 0.], 40);
    near(&moving["rate"], [0., 100., 0.]);
    near(&moving["turned"], [0., 40., 0.]);
    play.tick(now + 200.);
    near(&play.view(0, 0)["gyro"]["rate"], [0.; 3]);
    play.reset();
    play.tick(now + 216.);
    near(&play.view(0, 0)["gyro"]["turned"], [0.; 3]);
}

fn report_pads(play: &mut Playground, at: u64, left: i16, right: i16) {
    play.tick(at as f64);
    play.hardware(InputFrame {
        pads: [left, right].map(|x| {
            Some(PadContact {
                position: [x, 0],
                touching: true,
            })
        }),
        ..Default::default()
    });
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn connected_pad_preview_follows_reports_between_draws() {
    let mut play = ready();
    report_pads(&mut play, 0, 0, 0);
    report_pads(&mut play, 30, 139, 140);
    report_pads(&mut play, 50, 0, 0);
    let read = |play: &Playground| play.view(0, 0)["surfaces"].clone();
    play.tick(229.);
    assert!(read(&play)["left_trackpad"]["overlay"].is_null());
    play.tick(230.);
    let pads = read(&play);
    assert_eq!(pads["left_trackpad"]["overlay"], "click");
    assert_eq!(pads["right_trackpad"]["overlay"], "touch");
    assert!(play.session.engine.output.down.is_empty());
    play.lost();
    report_pads(&mut play, 1000, 0, 0);
    assert!(read(&play)["right_trackpad"]["overlay"].is_null());
}

#[test]
fn connected_pad_slow_aim_and_locked_swipe() {
    let mut play = ready();
    report_pads(&mut play, 0, 0, 0);
    play.tick(190.);
    for n in 1..=8 {
        report_pads(&mut play, 190 + n * 30, n as i16 * 40, n as i16 * 40);
    }
    let pads = &play.view(0, 0)["surfaces"];
    assert_eq!(pads["left_trackpad"]["swiped"], 1);
    assert_eq!(pads["right_trackpad"]["overlay"], "click");
    report_pads(&mut play, 450, -700, 600);
    play.tick(1000.);
    let pads = &play.view(0, 0)["surfaces"];
    assert_eq!(pads["left_trackpad"]["swiped"], 1);
    assert_eq!(pads["right_trackpad"]["overlay"], "touch");
}

fn contact(play: &mut Playground, at: u64, side: usize, y: Option<i16>, press: bool) {
    play.tick(at as f64);
    let mut frame = InputFrame::default();
    frame.pads[side] = Some(PadContact {
        position: [0, y.unwrap_or_default()],
        touching: y.is_some(),
    });
    frame.pad_clicks[side] = Some(press);
    play.hardware(frame);
}

#[test]
fn connected_pad_gesture_owns_the_contact() {
    for (side, layer) in [(0, "Tab"), (1, "RTP: Circular Scroll")] {
        let mut play = ready();
        contact(&mut play, 0, side, Some(0), false);
        if side == 1 {
            contact(&mut play, 40, side, None, false);
        }
        contact(&mut play, 80, side, Some(-880), false);
        contact(&mut play, 180, side, Some(870), true);
        assert_eq!(play.session.engine.stack_titles().last(), Some(&layer));
        contact(&mut play, 200, side, None, false);
        play.tick(800.);
        assert_eq!(play.session.engine.stack_titles(), ["Base"]);
    }
}

#[test]
fn connected_pad_release_clears_left_capture() {
    for start in [0, 900] {
        let mut play = ready();
        contact(&mut play, 0, 0, Some(start), true);
        contact(&mut play, 300, 0, Some(735), true);
        assert!(play.session.engine.pad_hold("left_trackpad").is_some());
        contact(&mut play, 600, 0, None, false);
        play.tick(1000.);
        assert_eq!(play.session.engine.stack_titles(), ["Base"]);
    }
}

#[test]
fn connected_pad_scroll_miss_cannot_turn_into_click_preview() {
    let mut play = ready();
    contact(&mut play, 0, 1, Some(-800), false);
    contact(&mut play, 40, 1, None, false);
    contact(&mut play, 80, 1, Some(0), false);
    play.tick(500.);
    assert_eq!(
        play.view(0, 0)["surfaces"]["right_trackpad"]["overlay"],
        "touch"
    );
}
#[test]
fn resetting_the_playground_restores_the_default_clock_even_after_disconnect() {
    let mut play = Playground::new();
    play.scale(2);
    play.reset_playground();
    assert_eq!(play.session.scale, 8);
    play.scale(4);
    play.set_live(true);
    play.reset_playground();
    assert_eq!(play.session.scale, 1);
    play.set_live(false);
    assert_eq!(play.session.scale, 8);
}
