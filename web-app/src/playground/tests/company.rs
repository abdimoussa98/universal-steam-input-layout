//! A real controller plays what it has, and the page's pointer the rest of the one that is drawn.
use crate::{
    core::{Control, InputFrame, MotionSample, PadContact},
    playground::Playground,
};

const L4: &str = "switch/button_back_left_upper";
const A: &str = "button_diamond/button_a";
const STICK: &str = "right_joystick";

/// What a browser passes on of any gamepad: buttons, triggers and where the sticks are.
fn plain(buttons: &[Control], left: [i16; 2]) -> InputFrame {
    let mut frame = InputFrame {
        stick_positions: [Some(left), Some([0; 2])],
        ..Default::default()
    };
    for button in buttons {
        frame.buttons[*button as usize] = true;
    }
    frame
}
/// One that has all there is on a Steam Controller.
fn whole() -> InputFrame {
    InputFrame {
        touches: [Some(false); 2],
        pads: std::array::from_fn(|_| Some(PadContact::default())),
        back_buttons: [Some(false); 4],
        motion: Some(MotionSample {
            rate: [0; 3],
            timestamp: 0,
            tick_us: 1000,
            modulus: 1 << 32,
        }),
        ..plain(&[], [0; 2])
    }
}
struct Table(Playground, f64);
impl Table {
    fn with(frame: InputFrame) -> Self {
        let mut table = Self(Playground::new(), 0.);
        table.0.set_live(true);
        table.report(frame);
        table
    }
    fn report(&mut self, frame: InputFrame) -> &mut Self {
        self.0.tick(self.1);
        self.0.hardware(frame);
        self.wait(48.)
    }
    fn wait(&mut self, ms: f64) -> &mut Self {
        self.1 += ms;
        self.0.tick(self.1);
        self
    }
    fn held(&self) -> Vec<&str> {
        let held = self.0.session.engine.held.iter();
        held.map(String::as_str).collect()
    }
    fn down(&self) -> Vec<&str> {
        let down = self.0.session.engine.output.down.iter();
        down.map(String::as_str).collect()
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_plain_stick_leans_and_clicks_and_is_never_felt() {
    let mut table = Table::with(plain(&[], [30, -20]));
    assert!(table.held().is_empty(), "drift is no lean");
    table.report(plain(&[], [0, -900]));
    assert_eq!(table.down(), ["W"]);
    let felt = |table: &Table| table.held().iter().any(|c| c.ends_with("/touch"));
    assert!(!felt(&table), "{:?}", table.held());
    table.report(plain(&[Control::L3], [0, -900]));
    assert_eq!(table.down(), ["Q", "W"], "clicked while it leans");
    assert!(!felt(&table), "{:?}", table.held());
    table.report(plain(&[], [900, 0]));
    assert_eq!(table.down(), ["D"]);
    table.report(plain(&[], [20, 0])).wait(600.);
    assert!(table.down().is_empty() && table.held().is_empty());
    assert_eq!(table.0.session.engine.stack, [0], "nothing is left on");
}
/// Slow in a browser, where `browser_players.py` tries the same by hand.
#[test]
fn the_pointer_plays_only_what_the_controller_lacks() {
    let mut table = Table::with(plain(&[], [0; 2]));
    table.0.hold(A, "mouse");
    table.0.thumb("joystick", "mouse", [0.9, 0.], true);
    table.0.hold("joystick/click", "mouse");
    table.0.goto("mod0");
    table.wait(600.);
    assert!(table.held().is_empty(), "the real one has those");
    table.0.latch(L4);
    table.0.thumb("left_trackpad", "mouse", [0., -0.8], true);
    table.report(plain(&[Control::A], [0, -900]));
    let held = table.held();
    for control in [L4, A, "left_trackpad/click"] {
        assert!(held.contains(&control), "{control}: {held:?}");
    }
    // What the real one lets go of leaves the pointer's alone, and the other way round.
    table.report(plain(&[], [0, -900]));
    assert!(table.held().contains(&L4) && !table.held().contains(&A));
    table.0.latch(L4);
    table.0.let_go("mouse");
    assert_eq!(table.wait(48.).down(), ["W"]);

    let mut table = Table::with(whole());
    table.0.hold(L4, "mouse");
    table.0.thumb("left_trackpad", "mouse", [0., -0.8], true);
    table.0.motion([0., 5., 0.], 16);
    table.0.recenter();
    assert!(table.held().is_empty(), "it has all there is");
    assert_eq!(table.0.session.engine.gyro.pose, [0.; 3]);
}
/// Touch, and drag the body: the gyro of a layout that a plain gamepad can't bring by itself.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_pointer_touches_a_stick_and_aims_while_the_controller_leans_the_other() {
    let mut table = Table::with(plain(&[], [0, -900]));
    table.0.thumb(STICK, "mouse", [0.; 2], false);
    table.wait(60.).0.untouch(STICK, "mouse");
    table.wait(60.).0.thumb(STICK, "mouse", [0.; 2], false);
    table.0.untouch(STICK, "mouse");
    assert_eq!(table.wait(60.).0.view(0, 0)["gyro"]["state"], "on");
    table.0.motion([0., 5., 0.], 16);
    assert_ne!(table.0.session.engine.output.pointer[0], 0.);
    assert!(table.down().contains(&"W"), "{:?}", table.down());
    // The stick that is touched leans under it all the same.
    table.0.thumb("joystick", "mouse", [0.; 2], false);
    let surface = &table.0.session.engine.surfaces["joystick"];
    assert_eq!((surface.position, surface.numb), ([0., -0.9], false));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_page_knows_what_is_out_of_reach_on_each_screen() {
    let mut table = Table::with(plain(&[], [0; 2]));
    let beyond = |table: &Table| table.0.view(0, 0)["beyond"].clone();
    let backs = [
        "switch/button_back_left",
        L4,
        "switch/button_back_right",
        "switch/button_back_right_upper",
    ];
    let (touch, pads) = (
        ["joystick/touch", "right_joystick/touch"],
        ["left_trackpad", "right_trackpad"],
    );
    let mut steam: Vec<_> = [&["gyro"][..], &touch, &pads, &backs].concat();
    steam.sort_unstable();
    assert_eq!(beyond(&table), serde_json::json!(steam));
    table.0.show("dse");
    table.report(plain(&[], [0; 2]));
    let mut edge = [
        &["center_trackpad", "gyro", "switch/button_capture"][..],
        &backs,
    ]
    .concat();
    edge.sort_unstable();
    assert_eq!(beyond(&table), serde_json::json!(edge));

    let table = Table::with(whole());
    assert_eq!(beyond(&table), serde_json::json!([]), "all of it");
    assert_eq!(beyond(&Table(Playground::new(), 0.)), serde_json::json!([]));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_controller_brings_its_screen_and_keeps_the_variant() {
    let mut play = Playground::new();
    let up = |play: &Playground| {
        let selection = play.view(0, 0)["selection"].as_u64().unwrap();
        let variant = &play.catalog()["layouts"][selection as usize]["variant"];
        (play.controller().to_owned(), variant.clone())
    };
    play.show("dse");
    assert_eq!(up(&play), ("dse".into(), "default".into()));
    play.show("ibex");
    play.choose(1);
    play.show("neptune");
    assert_eq!(up(&play), ("neptune".into(), "alternative".into()));
    play.hold(A, "mouse");
    let epoch = play.view(0, 0)["epoch"].clone();
    play.show("neptune");
    play.show("no such");
    assert_eq!(play.view(0, 0)["epoch"], epoch, "it is up already");
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_pause_and_a_scene_hold_the_controller_back() {
    let mut table = Table::with(plain(&[], [0; 2]));
    table.0.hold(L4, "mouse");
    table.0.pause(true);
    table.report(plain(&[Control::A], [0, -900]));
    table.0.let_go("mouse");
    assert_eq!(table.held(), [L4], "nothing moves while it is paused");
    table.0.pause(false);
    table.report(plain(&[Control::A], [0, -900]));
    assert!(!table.held().contains(&L4) && table.held().contains(&A));

    table.report(plain(&[], [0; 2])).0.play(0);
    table.report(plain(&[], [0; 2]));
    assert!(table.0.session.replaying, "a controller that lies there");
    table.report(plain(&[Control::B], [0; 2]));
    assert!(!table.0.session.replaying, "a press ends it");
    assert_eq!(table.held(), ["button_diamond/button_b"]);
}
/// Reset, or another screen, starts the layout afresh. The controller in the hand has what it had.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_fresh_start_takes_nothing_from_the_controller() {
    let mut table = Table::with(plain(&[], [0; 2]));
    let beyond = table.0.view(0, 0)["beyond"].clone();
    table.0.reset();
    table.0.hold(A, "mouse");
    assert!(table.held().is_empty(), "before it reports again");
    assert_eq!(table.0.view(0, 0)["beyond"], beyond);
    table.0.lost();
    table.0.hold(A, "mouse");
    assert_eq!(table.held(), [A], "it no longer reports");
    assert_eq!(table.0.view(0, 0)["beyond"], serde_json::json!([]));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn what_one_controller_held_is_let_go_for_the_next() {
    let mut table = Table(Playground::new(), 0.);
    table.0.played_by(Some("steam"));
    let mut resting = whole();
    resting.touches[0] = Some(true);
    table.report(resting.clone());
    assert_eq!(table.held(), ["joystick/touch"]);
    table.0.played_by(Some("steam"));
    assert_eq!(table.held(), ["joystick/touch"], "it is the same one");
    table.0.played_by(Some("xbox"));
    table.report(plain(&[Control::A], [0; 2]));
    assert_eq!(table.held(), [A]);
    table.0.played_by(None);
    assert!(table.held().is_empty());
    assert_eq!(table.0.view(0, 0)["live"], false);
}
/// What the page reads itself of an Edge, a report of which comes every millisecond or a little sooner.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn an_edge_plays_its_touchpad_its_mute_button_and_a_gyro_that_reports_often() {
    let sample = |yaw, micros| {
        Some(MotionSample {
            rate: [0, yaw, 0],
            timestamp: micros,
            tick_us: 1,
            modulus: 1 << 32,
        })
    };
    let finger = |position, touching| Some(PadContact { touching, position });
    let edge = || InputFrame {
        touchpad: finger([0; 2], false),
        touchpad_click: Some(false),
        mute: Some(false),
        back_buttons: [Some(false); 4],
        motion: sample(0, 0),
        ..plain(&[], [0; 2])
    };
    let mut table = Table::with(edge());
    table.0.show("dse");
    table.report(edge());
    assert_eq!(table.0.view(0, 0)["beyond"], serde_json::json!([]));
    let pad = |table: &Table| {
        let surface = &table.0.session.engine.surfaces["center_trackpad"];
        (surface.position, surface.touching, surface.click)
    };
    table.report(InputFrame {
        touchpad: finger([800, 0], true),
        mute: Some(true),
        ..edge()
    });
    assert_eq!(pad(&table), ([0.8, 0.], true, false));
    assert!(table.held().contains(&"switch/button_capture"));
    table.report(InputFrame {
        touchpad: finger([800, 0], true),
        touchpad_click: Some(true),
        ..edge()
    });
    assert_eq!(pad(&table), ([0.8, 0.], true, true));
    assert!(!table.held().contains(&"switch/button_capture"));
    table.report(edge());
    assert!(!pad(&table).1 && !pad(&table).2);

    // 90 degrees a second for 100 ms, in reports of 0.8 ms. None of them is lost, and the time isn't made longer.
    for n in 1..=125 {
        table.0.hardware(InputFrame {
            motion: sample(90_000, n * 800),
            ..edge()
        });
    }
    let yaw = table.0.session.engine.gyro.pose[1];
    assert!((yaw - 9.).abs() < 1e-9, "{yaw}");
    // After a gap what was left over is not added to what comes next.
    for micros in [100_800, 900_000, 900_800, 901_600] {
        table.0.hardware(InputFrame {
            motion: sample(0, micros),
            ..edge()
        });
    }
    assert!((table.0.session.engine.gyro.pose[1] - 9.).abs() < 1e-9);
}
