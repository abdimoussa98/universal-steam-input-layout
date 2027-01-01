//! Going through a scene: pause, a line on, a line back and to any line, on every scene of every layout.
use super::on_each_layout;
use crate::playground::Playground;
use serde_json::Value;

impl Playground {
    fn line(&self) -> (u64, bool) {
        let scene = self.scene().unwrap();
        (scene["at"].as_u64().unwrap(), self.session.paused)
    }
    /// What a person sees of this moment. Two fresh starts are told apart by no more than their count.
    fn seen(&self) -> Value {
        let mut view = self.view(0, 0);
        for own in ["epoch", "revision", "paused", "sequence", "events"] {
            view.as_object_mut().unwrap().remove(own);
        }
        view
    }
}
/// Runs it in frames for this long, from the clock that `wall` keeps.
fn run(play: &mut Playground, wall: &mut f64, ms: u64) {
    for _ in 0..ms / 16 {
        *wall += 16.;
        play.tick(*wall);
    }
}
fn finish(play: &mut Playground, wall: &mut f64) {
    while play.session.replaying {
        run(play, wall, 160);
    }
}
fn begin(play: &mut Playground, index: usize, wall: &mut f64) {
    play.scale(1);
    play.play(index);
    play.tick(*wall);
}
/// Next plays one line and stops at its end, and the last one ends the scene. Back goes to the start of the line, and from
/// there to the one before, down to the first.
#[test]
fn a_scene_goes_line_by_line_and_back() {
    on_each_layout(|index, layout| {
        let mut play = Playground::new();
        play.choose(index);
        let mut wall = 0.;
        for index in 0..play.recipes.len() {
            let case = format!("{} {}", layout.label(), play.recipes[index].name);
            let lines = play.recipes[index].beats.len() as u64;
            let ends: Vec<_> = play.recipes[index].ends().collect();
            begin(&mut play, index, &mut wall);
            play.go_to(0);
            play.pause(true);
            for line in 0..lines {
                play.next();
                run(&mut play, &mut wall, 6000);
                let over = line + 1 == lines;
                let at = if over { lines } else { line };
                assert_eq!(play.line(), (at, !over), "{case}: the end of line {line}");
                if !over {
                    assert_eq!(play.session.engine.now, ends[line as usize], "{case}");
                }
            }
            for line in (0..lines).rev() {
                play.back();
                assert_eq!(play.line(), (line, true), "{case}: back to line {line}");
                let now = play.session.engine.now;
                assert_eq!(now, play.recipes[index].beats[line as usize].at, "{case}");
            }
            assert_eq!(play.scene().unwrap()["begun"], false, "{case}");
            play.back();
            assert_eq!(
                play.line(),
                (0, true),
                "{case}: there is nothing before that"
            );
        }
    });
}
/// Wherever it is gone to, everything is as if it had played until there, and from there it goes on as ever.
#[test]
fn a_line_that_is_gone_to_is_as_it_was_when_it_played() {
    on_each_layout(|index, layout| {
        let mut play = Playground::new();
        play.choose(index);
        for index in 0..play.recipes.len() {
            let case = format!("{} {}", layout.label(), play.recipes[index].name);
            let mut wall = 0.;
            begin(&mut play, index, &mut wall);
            finish(&mut play, &mut wall);
            let ended = play.seen();
            for line in (0..play.recipes[index].beats.len()).rev() {
                let mut played = Playground::new();
                played.choose(play.selection);
                played.scale(1);
                played.play(index);
                let at = play.recipes[index].beats[line].at;
                for ms in (0..at).step_by(16) {
                    played.before_input(ms);
                    played.look();
                }
                played.before_input(at);
                played.look();
                play.pause(true);
                play.go_to(line);
                assert_eq!(play.line(), (line as u64, true), "{case}: it stays stopped");
                assert_eq!(play.seen(), played.seen(), "{case}: line {line}");
                let events = &play.view(0, 0)["events"];
                assert_eq!(events, &Value::Array(vec![]), "{case}: nothing at once");
                play.pause(false);
                finish(&mut play, &mut wall);
                assert_eq!(play.line().0 as usize, play.recipes[index].beats.len());
                let text = |view: &Value| view["text"].clone();
                assert_eq!(text(&play.seen()), text(&ended), "{case} from {line}");
            }
        }
    });
}
/// A pause in the middle of a line that plays by itself leaves the rest to the next press, and a hand or a fresh start
/// ends all of it.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_pause_ends_the_stop_and_a_hand_ends_the_scene() {
    let mut play = Playground::new();
    let mut wall = 0.;
    begin(&mut play, 1, &mut wall);
    play.back();
    play.next();
    run(&mut play, &mut wall, 64);
    play.pause(true);
    let there = play.session.engine.now;
    run(&mut play, &mut wall, 640);
    assert_eq!(play.session.engine.now, there, "it stands still");
    play.pause(false);
    finish(&mut play, &mut wall);
    assert!(!play.session.replaying, "and then goes on to the end");
    play.back();
    play.next();
    play.hold("button_diamond/button_a", "mouse");
    run(&mut play, &mut wall, 640);
    assert_eq!((play.scene(), play.session.paused), (None, false), "a hand");
    for go in [Playground::back, Playground::next, |p: &mut Playground| {
        p.go_to(1)
    }] {
        go(&mut play);
        assert_eq!(
            (play.scene(), play.session.paused),
            (None, false),
            "nothing to go through"
        );
    }
    begin(&mut play, 1, &mut wall);
    play.go_to(99);
    assert_eq!(play.line(), (0, false), "no such line");
}
/// What the bar offers is for free hands again once they are, wherever in a gesture it was asked for.
#[test]
fn every_layer_is_offered_after_a_reset() {
    on_each_layout(|index, layout| {
        let mut play = Playground::new();
        play.choose(index);
        let offered = |play: &Playground| play.view(0, 0)["chips"].clone();
        let fresh = offered(&play);
        for index in 0..play.recipes.len() {
            let case = format!("{} {}", layout.label(), play.recipes[index].name);
            let mut wall = 0.;
            for line in (0..play.recipes[index].beats.len()).rev() {
                begin(&mut play, index, &mut wall);
                play.go_to(line);
                run(&mut play, &mut wall, 320);
                play.reset();
                assert_eq!(offered(&play), fresh, "{case}: line {line}");
            }
        }
    });
}

#[test]
fn demo_replays_pad_contacts_even_between_frames() {
    let mut play = Playground::new();
    let i = play
        .recipes
        .iter()
        .position(|r| r.name == "Mouse movement")
        .unwrap();
    begin(&mut play, i, &mut 0.);
    play.tick(195.);
    assert_eq!(
        play.view(0, 0)["surfaces"]["right_trackpad"]["overlay"],
        "click"
    );
    play.tick(470.);
    assert_eq!(
        play.view(0, 0)["surfaces"]["right_trackpad"]["overlay"],
        "touch"
    );
    play.go_to(1);
    assert_eq!(
        play.view(0, 0)["surfaces"]["right_trackpad"]["overlay"],
        "click"
    );
    play.go_to(0);
    assert!(play.view(0, 0)["surfaces"]["right_trackpad"].is_null());
}

#[test]
fn trackpads_and_stick_touch_are_independent() {
    use crate::{demo::Layout, playground::recipes::Recipe};
    let catalog = Layout::catalog().unwrap();
    let mut layout = (*catalog[Layout::first("ibex")]).clone();
    let mut no_pads = layout.clone();
    for layer in &mut no_pads.layers {
        layer.sources.remove("left_trackpad");
        layer.sources.remove("right_trackpad");
    }
    let recipes = Recipe::all(&std::sync::Arc::new(no_pads));
    assert!(recipes.iter().any(|r| r.name == "Held Gyro"));
    assert!(!recipes.iter().any(|r| r.name == "Swipe for keys"));

    for layer in &layout.layers {
        if let Some(id) = layer.sources.get("right_joystick") {
            layout.groups[*id].inputs.remove("touch");
        }
    }
    let recipes = Recipe::all(&std::sync::Arc::new(layout));
    assert!(recipes.iter().any(|r| r.name == "Circle to scroll"));
    let touches: Vec<_> = recipes
        .iter()
        .filter(|r| r.name == "Held Gyro")
        .map(|r| r.choice.as_deref())
        .collect();
    assert_eq!(touches, [Some("Left stick")]);
}
