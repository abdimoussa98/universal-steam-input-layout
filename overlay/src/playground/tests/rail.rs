//! The bar over the controller and the line round a held button: when they start, how fast they run, what they promise.
use crate::playground::{Playground, recipes::Recipe};

const L1: &str = "switch/left_bumper";
const R1: &str = "switch/right_bumper";

/// Played slowly, each millisecond of the layout lasts several frames, and the line moves in every one of them.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_timer_moves_in_every_frame_at_every_speed() {
    for scale in [1, 2, 4, 8, 16, 32, 64] {
        let mut play = Playground::new();
        play.scale(scale);
        play.tick(1000.);
        play.hold(L1, "mouse");
        let timer = play.session.engine.lifecycle().unwrap();
        let real = (timer.deadline.unwrap() - timer.started) as f64 * f64::from(scale);
        let mut last = play.rail().unwrap()["progress"].as_f64().unwrap();
        assert!(last < 0.01, "at 1/{scale} it starts at {last}");
        for frame in 1..(real / 16.) as u32 {
            let passed = f64::from(frame) * 16.;
            play.tick(1000. + passed);
            let now = play.rail().unwrap()["progress"].as_f64().unwrap();
            assert!(now > last, "at 1/{scale} it stands still in frame {frame}");
            assert!(
                (now - passed / real).abs() < 0.005,
                "at 1/{scale} it is at {now} after {passed} ms"
            );
            let timers = play.session.engine.countdowns();
            let line = timers[0].progress(play.session.moment());
            assert!((line - now).abs() < 0.005, "the line and the bar differ");
            last = now;
        }
        play.tick(1000. + real + 1.);
        let done = play.rail().unwrap();
        assert_eq!(done["phase"], "Held", "at 1/{scale} it ends on time");
    }
}
/// The clock begins again at a fresh start, so another button may be pressed at the very time the last one was.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_fresh_start_forgets_what_the_last_button_promised() {
    let mut play = Playground::new();
    let mut promise = |control: &str| {
        play.reset();
        play.hold(control, "mouse");
        play.rail().unwrap()["ways"].to_string()
    };
    let (left, right) = (promise(L1), promise(R1));
    assert!(left.contains("Mod 0"), "{left}");
    assert!(right.contains("Mod 1"), "{right}");
}
/// Played slowly, a wait before the first press would be seconds in which nothing happens.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn what_plays_by_itself_begins_at_once() {
    for layout in &Playground::new().catalog {
        for recipe in Recipe::all(layout) {
            assert_eq!(recipe.steps[0].at, 0, "{}", recipe.name);
        }
    }
}
