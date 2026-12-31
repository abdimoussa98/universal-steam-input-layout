//! Stick and pad positions against the thresholds the layouts state. The Python simulator knows a control only as
//! held or not, so these name the assumption or layer each distance comes from.
use super::{Engine, Input, Layout};

const LEFT: &str = "joystick";
const RIGHT: &str = "right_joystick";

struct Thumbs(Engine);
impl Thumbs {
    fn on(layout: usize) -> Self {
        Self(Engine::new(Layout::catalog().unwrap()[layout].clone()))
    }
    fn every() -> impl Iterator<Item = Self> {
        (0..Layout::catalog().unwrap().len()).map(Self::on)
    }
    fn wait(&mut self, ms: u64) -> &mut Self {
        self.0.advance_to(self.0.now + ms);
        self
    }
    fn button(&mut self, control: &str, down: bool) -> &mut Self {
        self.0.input(&Input::Button {
            control: control.into(),
            down,
        });
        self
    }
    fn put(&mut self, source: &str, position: [f64; 2]) -> &mut Self {
        self.surface(source, position, true, false)
    }
    fn surface(&mut self, source: &str, position: [f64; 2], touch: bool, click: bool) -> &mut Self {
        self.0.input(&Input::Surface {
            source: source.into(),
            position,
            touching: touch,
            click,
        });
        self
    }
    fn lift(&mut self, source: &str) -> &mut Self {
        self.surface(source, [0.; 2], false, false)
    }
    fn has(&self, title: &str) -> bool {
        self.0.stack_titles().contains(&title)
    }
    fn down(&self) -> Vec<&str> {
        self.0.output.down.iter().map(String::as_str).collect()
    }
    fn haptics(&self) -> Vec<(&str, u64)> {
        let events = self.0.output.events.iter();
        events
            .filter(|e| e.kind == "haptic")
            .map(|e| (e.detail.as_str(), e.level))
            .collect()
    }
    fn enter_steering(&mut self) -> &mut Self {
        self.button("switch/button_escape", true).wait(60);
        self.button("joystick/click", true).wait(60);
        self.button("joystick/click", false).wait(60);
        self.button("switch/button_escape", false).wait(300)
    }
    fn settled(&self) {
        assert!(self.0.error.is_none(), "{}", self.0.snapshot());
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn walking_starts_at_the_deadzone_and_diagonals_press_two_keys() {
    for mut t in Thumbs::every() {
        assert!(t.put(LEFT, [0., -0.4]).down().is_empty()); // 13107 of the 13276 deadzone
        assert_eq!(t.put(LEFT, [0., -0.41]).down(), ["W"]);
        assert_eq!(t.put(LEFT, [0.6, -0.6]).down(), ["D", "W"]);
        // 22.5° off an axis is where the second direction joins (A51).
        assert_eq!(t.put(LEFT, [0.3, -0.8]).down(), ["W"]);
        assert_eq!(t.put(LEFT, [0.4, -0.8]).down(), ["D", "W"]);
        assert!(t.lift(LEFT).down().is_empty());
        t.settled();
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn steering_is_four_way_and_leaves_only_near_full_deflection() {
    for mut t in Thumbs::every() {
        t.enter_steering();
        assert!(t.has("Steering"));
        // Radial Without Overlap, over Base's eight-way stick (A51).
        assert_eq!(t.put(LEFT, [0.7, -0.6]).wait(50).down(), ["D"]);
        t.put(LEFT, [0.; 2]).wait(50);
        // The exit is a Soft Press at 29031 on up and down (A53), far past the direction's own deadzone.
        t.put(LEFT, [0., -0.88]).wait(200);
        assert!(t.has("Steering"));
        t.put(LEFT, [0., -0.89]).wait(200);
        assert!(!t.has("Steering"));
        assert_eq!(t.down(), ["W"], "Base walks on once Steering is gone");
        t.settled();
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn turn_assist_ramps_up_at_the_rim_and_lets_go_inside_it() {
    for mut t in Thumbs::every() {
        t.put(RIGHT, [0.95, 0.]).wait(400);
        assert!(!t.has("Gyro Off Ramp Up"), "Base's ring is at 32767");
        t.put(RIGHT, [1., 0.]).wait(4);
        assert!(t.has("Gyro Off Ramp Up") && !t.has("Turning Ramp Up 0"));
        t.wait(1);
        assert!(t.has("Turning Ramp Up 0") && !t.has("Turning Ramp Up 1"));
        t.wait(249);
        assert!(!t.has("Turning Ramp Up 1"));
        t.wait(1);
        assert!(t.has("Turning Ramp Up 1"));
        t.put(RIGHT, [0.5, 0.]);
        for layer in ["Gyro Off Ramp Up", "Turning Ramp Up 0", "Turning Ramp Up 1"] {
            assert!(!t.has(layer), "{layer}: {}", t.0.snapshot());
        }
        t.settled();
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_ring_without_a_radius_is_near_the_rim() {
    // L1: Modifier 0 states no radius for the left stick's edge. Base's is 21700, and it isn't inherited (A50).
    let mut t = Thumbs::on(0);
    let edge = |t: &Thumbs| t.0.held.contains("joystick/edge");
    assert!(edge(t.put(LEFT, [0., -0.7])));
    t.lift(LEFT).wait(500).button("switch/left_bumper", true);
    assert!(!edge(t.wait(20).put(LEFT, [0., -0.76])));
    assert!(edge(t.wait(20).put(LEFT, [0., -0.77])));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn soft_presses_follow_the_thumb_while_the_ring_stays_held() {
    // Turning Ramp Up 0 holds two at 29031, one inverted. Rocking over it must end and start them.
    let mut t = Thumbs::on(0);
    t.put(RIGHT, [1., 0.]).wait(100);
    assert!(t.has("Turning Ramp Up 0"));
    t.put(RIGHT, [0.88, 0.]).wait(20);
    assert!(!t.has("Turning Ramp Up 0"), "{}", t.0.snapshot());
    t.settled();
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn haptics_have_a_strength_and_obey_the_group_override() {
    let mut t = Thumbs::on(0);
    t.enter_steering();
    assert_eq!(t.haptics(), [("switch/button_escape", 1)]);
    // One bump: the final click layer's, as it lands on the held click (A56). The entry point's group is Off (A57).
    let mut t = Thumbs::on(0);
    t.put("right_trackpad", [0.; 2]).wait(60);
    t.surface("right_trackpad", [0.; 2], true, true).wait(300);
    assert_eq!(t.down(), ["mouse_button MIDDLE"]);
    assert_eq!(t.haptics(), [("right_trackpad/click", 3)]);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn pad_touches_press_their_switch_and_the_edge_has_two_halves() {
    let mut t = Thumbs::on(0);
    t.put("left_trackpad", [0.5, 0.]);
    assert!(t.0.held.contains("switch/left_trackpad_touch"));
    t.lift("left_trackpad");
    assert!(!t.0.held.contains("switch/left_trackpad_touch"));
    let mut t = Thumbs::on(Layout::first("dse"));
    for (x, side) in [(-0.2, "left"), (0.2, "right")] {
        t.put("center_trackpad", [x, 0.]);
        let held: Vec<_> =
            t.0.held
                .iter()
                .filter(|c| c.starts_with("switch/"))
                .collect();
        assert_eq!(held, [&format!("switch/{side}_trackpad_touch")]);
    }
    // Its sticks have no touch sensor, so a push can't hold one.
    t.put(LEFT, [0., -1.]);
    assert!(!t.0.held.contains("joystick/touch"));
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_flicked_trackball_rolls_on_and_a_resting_thumb_leaves_it_still() {
    let flick = |rest: u64| {
        let mut t = Thumbs::on(0);
        // Past 150 ms the lift opens no Double Tap window, whose D-pad mode would stop the ball.
        t.put("right_trackpad", [0.; 2]).wait(200);
        for step in 0..=5 {
            t.put("right_trackpad", [f64::from(step) * 0.08, 0.])
                .wait(10);
        }
        t.wait(rest).lift("right_trackpad");
        let lifted = t.0.output.pointer[0];
        t.wait(2000);
        (lifted, t.0.output.pointer[0], t)
    };
    let (lifted, end, mut t) = flick(0);
    assert!(end > lifted + 20., "{lifted} {end}");
    t.wait(1000);
    assert_eq!(t.0.output.pointer[0], end, "It comes to rest");
    let (lifted, end, _) = flick(300);
    assert_eq!(lifted, end);
}
/// Just inside the rim, with a trigger held after a modifier, Base brings the first gyro ramp and the ramp takes itself
/// off, at once and for ever. The Python simulator gives up there. Here it takes a frame a turn, and ends with the hand.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_layer_that_takes_itself_off_flickers_and_stops_nothing() {
    for layout in ["ibex", "neptune", "dse"].map(Layout::first) {
        let mut t = Thumbs::on(layout);
        t.button("switch/right_bumper", true).wait(50);
        t.button("switch/right_bumper", false);
        t.put(RIGHT, [-0.6, 0.6]).wait(250);
        t.button("right_trigger/edge", true).wait(1000);
        t.settled();
        assert_eq!(t.down(), ["mouse_button RIGHT"]);
        let ramp = |e: &&crate::demo::Event| e.detail == "Turning Ramp Up 0";
        let turns = t.0.output.events.iter().filter(ramp).count();
        assert!((4..=20).contains(&turns), "logged {turns} times a second");
        assert!(t.0.countdowns().iter().all(|c| c.due > c.start + 8));
        t.button("right_trigger/edge", false).lift(RIGHT).wait(1000);
        t.settled();
        assert_eq!(t.0.stack_titles(), ["Base"]);
    }
}
/// The window after a tap asks for the top or bottom of the pad, so the tap before it is often there as well. Lifting it is
/// no move to the middle, which would close the window (the reviewed scenarios' `lift` lets go of the edge first).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_double_tap_near_the_edge_of_the_right_pad_scrolls_in_a_circle() {
    let pad = "right_trackpad";
    for mut t in Thumbs::every().filter(|t| t.0.layout.has(pad)) {
        for (first, second, scrolls) in [
            (0., -0.85, true),
            (-0.85, -0.85, true),
            (0.95, 0.95, true),
            (0.95, -0.7, true),
            (-0.85, 0., false),
        ] {
            t.put(pad, [0., first]).wait(60);
            t.surface(pad, [0., first], false, false).wait(60);
            assert!(t.has("RTP: Double Tap"), "a tap at {first}");
            t.put(pad, [0., second]).wait(20);
            assert_eq!(
                t.has("RTP: Circular Scroll"),
                scrolls,
                "{first} then {second}"
            );
            t.surface(pad, [0., second], false, false).wait(600);
            assert_eq!(t.0.stack.len(), 1);
        }
    }
}

#[test]
fn pad_click_then_tap_starts_a_fresh_contact() {
    let pad = "right_trackpad";
    for mut t in Thumbs::every().filter(|t| t.0.layout.has(pad)) {
        for separate in [true, false] {
            for x in [0.91, 0.0] {
                t.put(pad, [x, 0.]).wait(350);
                t.surface(pad, [x, 0.], true, true).wait(350);
                t.surface(pad, [0.735, 0.], true, true).wait(350);
                if separate {
                    t.put(pad, [0.735, 0.]).wait(40);
                    assert!(t.down().is_empty());
                    assert!(t.0.pad_hold(pad).is_some());
                }
                t.lift(pad).wait(350);
                assert_eq!(t.0.stack_titles(), ["Base"], "separate={separate} x={x}");
                assert!(t.down().is_empty());
                t.put(pad, [0., 0.]).wait(40).lift(pad).wait(40);
                assert!(t.has("RTP: Double Tap"));
                t.put(pad, [0., -0.85]).wait(40);
                assert!(t.has("RTP: Circular Scroll"));
                t.lift(pad).wait(500);
            }
        }
    }
}
