//! What one frame of the page may cost, counted in how often a layout is moved on or bound anew rather than in time. Native
//! only: it goes through every scene of every layout.
use super::on_each_layout;
use crate::{core::InputFrame, demo::effort, playground::Playground};

/// The most a frame may cost while sticks move, which can be every frame, and when a scene brings a layer. The second is
/// seven milliseconds in a browser on the author's Mac, and a frame has sixteen.
const MOVING: usize = 1600;
const ONCE: usize = 2600;
const FRAME: f64 = 1000. / 60.;

fn of(index: usize) -> Playground {
    let mut play = Playground::new();
    play.choose(index);
    play
}
/// What the dearest of these frames cost, and which one that was.
fn dearest(frames: impl Iterator<Item = u32>, mut frame: impl FnMut(u32)) -> (usize, u32) {
    let cost = frames.map(|n| {
        effort::take();
        frame(n);
        (effort::take(), n)
    });
    cost.max().unwrap()
}
#[test]
fn two_sticks_that_go_round_cost_no_more_than_a_frame_has() {
    on_each_layout(|index, layout| {
        let mut play = of(index);
        play.set_live(true);
        let turn = |n: u32, speed: f64| {
            let (y, x) = (f64::from(n) / 60. * std::f64::consts::TAU * speed).sin_cos();
            Some([x, y].map(|v| (v * 976.) as i16))
        };
        let (cost, frame) = dearest(1..300, |n| {
            play.tick(f64::from(n) * FRAME);
            play.hardware(InputFrame {
                touches: [Some(true); 2],
                stick_positions: [turn(n, 1.5), turn(n, 1.9)],
                ..Default::default()
            });
            play.view(0, 0);
        });
        assert!(cost <= MOVING, "{}: {cost} in {frame}", layout.label());
    });
}
#[test]
fn no_scene_costs_more_than_a_frame_has() {
    on_each_layout(|index, layout| {
        let mut play = of(index);
        play.scale(1);
        for scene in 0..play.recipes.len() {
            let name = play.recipes[scene].name;
            play.play(scene);
            let start = play.session.engine.now;
            play.wake();
            play.tick(0.);
            let frames = (play.recipes[scene].end - start) as f64 / FRAME;
            let (cost, frame) = dearest(1..frames as u32 + 30, |n| {
                play.tick(f64::from(n) * FRAME);
                play.view(0, 0);
            });
            assert!(!play.session.replaying, "{name} ends");
            assert!(cost <= ONCE, "{} {name}: {cost} in {frame}", layout.label());
        }
    });
}
