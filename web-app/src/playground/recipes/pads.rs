//! Guide demonstrations use the same physical thumb inputs as the viewer.
use super::{
    Kind::{Held, Motion},
    Layout, Recipe,
    script::Script,
};
const LEFT: &str = "left_trackpad";
const RIGHT: &str = "right_trackpad";
const DIRS: [(&str, [f64; 2]); 4] = [
    ("Up", [0., -0.85]),
    ("Right", [0.85, 0.]),
    ("Down", [0., 0.85]),
    ("Left", [-0.85, 0.]),
];

pub(super) fn dual(layout: &Layout) -> bool {
    [LEFT, RIGHT]
        .iter()
        .all(|source| crate::playground::labels::has(layout, source))
}

pub(super) fn swipes(layout: &std::sync::Arc<Layout>, dual: bool) -> impl Iterator<Item = Recipe> {
    let pad = if dual { LEFT } else { "center_trackpad" };
    let keys = layout.has(pad).then(|| {
        let engine = crate::demo::Engine::new(layout.clone());
        crate::playground::labels::swipe_keys(&engine, pad)
    });
    keys.into_iter()
        .flatten()
        .enumerate()
        .map(move |(i, key)| swipe(pad, i, &key))
}

pub(super) fn append(scenes: &mut Vec<Recipe>) {
    for side in [LEFT, RIGHT] {
        scenes.push(center(side));
        for i in 0..4 {
            scenes.push(edge(side, i));
        }
    }
    scenes.push(
        Script::default()
            .enter("Touch the right pad", "Rest a thumb without pressing.")
            .touch(RIGHT, [-0.7, 0.])
            .wait(220)
            .using("Move across the pad", "The mouse follows the thumb.")
            .slide(RIGHT, 60, |u| {
                [1.4 * u - 0.7, 0.35 * (u * std::f64::consts::TAU).sin()]
            })
            .leave("Lift your thumb", "Touch again to move farther.")
            .lift(RIGHT, [0.; 2])
            .done("Mouse movement", Motion, None),
    );
}

fn swipe(pad: &str, i: usize, key: &str) -> Recipe {
    let (direction, way) = DIRS[i];
    let name = if pad == LEFT { "left pad" } else { "touchpad" };
    let mut r = Script::default()
        .enter(
            format!("Swipe the {name} {}", direction.to_lowercase()),
            &format!("Swipe without pressing for {key}."),
        )
        .slide(pad, 14, |u| way.map(|n| n * u))
        .wait(180)
        .leave("Lift your thumb", &format!("{key} is released."))
        .lift(pad, [0.; 2])
        .done("Swipe for keys", Motion, None)
        .option(format!("{direction} · {key}"));
    r.alternate = i != 0;
    r
}
fn center(pad: &str) -> Recipe {
    let (side, key) = if pad == LEFT {
        ("Left", "Caps Lock")
    } else {
        ("Right", "Middle Click")
    };
    let mut r = Script::default()
        .enter(
            format!("Press the {} pad center", side.to_lowercase()),
            &format!("The whole pad becomes {key}."),
        )
        .press(pad, [0.; 2])
        .wait(320)
        .using(
            "Slide toward the edge",
            &format!("Keep pressing. {key} stays down."),
        )
        .drag(pad, [0.; 2], [0.8, 0.])
        .wait(350)
        .leave(
            "Release and lift",
            "The next press can select a new region.",
        )
        .lift(pad, [0.; 2])
        .done("Center Click", Held, None)
        .option(format!("{side} pad · {key}"));
    r.alternate = pad == RIGHT;
    r
}
fn edge(pad: &str, i: usize) -> Recipe {
    let (name, side, labels) = if pad == LEFT {
        ("Arrow Keys", "left", ["↑", "→", "↓", "←"])
    } else {
        (
            "Mouse Buttons",
            "right",
            ["Scroll ↑", "Forward", "Scroll ↓", "Back"],
        )
    };
    let (direction, pos) = DIRS[i];
    let mut r = Script::default()
        .enter(
            format!("Press {} on the {side} pad", direction.to_lowercase()),
            &format!("Start outside the center for {}.", labels[i]),
        )
        .press(pad, pos)
        .wait(380)
        .using(
            "Slide to the opposite edge",
            &format!(
                "Keep pressing for {}. The center stays unavailable.",
                labels[(i + 2) % 4]
            ),
        )
        .drag(pad, pos, pos.map(|n| -n))
        .wait(350)
        .leave("Release and lift", "The center is available again.")
        .lift(pad, [0.; 2])
        .done(name, Held, None)
        .option(format!("{direction} · {}", labels[i]));
    r.alternate = i != 0;
    r
}
