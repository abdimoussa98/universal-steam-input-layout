//! Single-output gestures, including both directions of the scroll wheel.
use super::{Kind::Motion, Recipe, script::Script};
use crate::playground::names;
use std::f64::consts::PI;
const RIGHT_PAD: &str = "right_trackpad";

pub(super) fn tap(button: &str, direction: &str) -> Recipe {
    let label = names::control(button);
    Script::default()
        .enter(format!("Tap {label}"), "Let go quickly.")
        .tap(button)
        .using(
            "Wait a moment",
            &format!("Scroll {} one step.", direction.to_lowercase()),
        )
        .wait(300)
        .done("Tap a modifier", Motion, None)
        .option(format!("{label} · {direction}"))
}
pub(super) fn tap_then_hold(button: &str, layer: &'static str) -> Recipe {
    let label = names::control(button);
    Script::default()
        .enter(format!("Tap {label}"), "Let go quickly.")
        .tap(button)
        .wait(80)
        .enter(
            "Press it again and hold",
            "The second press starts repeated scrolling.",
        )
        .down(button)
        .wait(60)
        .using("Keep holding", &format!("Repeat {}.", layer.to_lowercase()))
        .wait(260)
        .leave(format!("Release {label}"), "Scrolling stops.")
        .up(button)
        .done("Tap, then hold", Motion, Some(layer))
        .option(format!("{label} · {}", layer.trim_start_matches("Scroll ")))
}
pub(super) fn circle(end: &str, axis: f64) -> Recipe {
    let round = |along: f64| {
        let angle = along * 2.2 * PI + axis * PI / 2.;
        [0.85 * angle.cos(), 0.85 * angle.sin()]
    };
    Script::default()
        .enter(
            "Tap the right pad and lift",
            "The first tap can land anywhere.",
        )
        .tap_touch_once(RIGHT_PAD)
        .enter(
            format!("Touch and hold the {}", end.to_lowercase()),
            "Touch again within 150 ms. The center won’t start scrolling.",
        )
        .touch(RIGHT_PAD, round(0.))
        .wait(140)
        .using("Trace a circle", "The pad acts as a scroll wheel.")
        .slide(RIGHT_PAD, 58, round)
        .leave("Lift the thumb", "The pad controls the mouse again.")
        .lift(RIGHT_PAD, round(1.))
        .done("Circle to scroll", Motion, Some("Circular Scroll"))
        .option(end)
}
pub(super) fn swipe(pad: &str, name: &str) -> Recipe {
    let stroke = |script: Script, way: [f64; 2]| {
        let slid = script.slide(pad, 8, |along| way.map(|v| v * along * 0.9));
        slid.lift(pad, [0.; 2]).wait(250)
    };
    let script = Script::default().enter(
        format!("Swipe the {name} right"),
        "Swipe right for Enter, then lift.",
    );
    let script = stroke(script, [1., 0.]).using("Swipe it up", "Swipe up for Tab.");
    stroke(script, [0., -1.]).done("Swipe for keys", Motion, None)
}
