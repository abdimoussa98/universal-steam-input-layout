//! The scenes the page plays by itself: that each does what it says, line by line, and ends as it began.
use super::{lines::LINES, on_each_layout};
use crate::{
    demo::{Engine, Input, Layout, presentation::Role},
    playground::{Playground, names, recipes::Recipe},
};
use std::sync::Arc;
fn scene(layout: &Arc<Layout>, name: &str) -> Recipe {
    Recipe::all(layout)
        .into_iter()
        .find(|r| r.name == name)
        .unwrap()
}
#[test]
fn cursor_exit_repeats_the_turn_with_smooth_gyro() {
    on_each_layout(|_, layout| {
        let recipe = scene(layout, "Gyro Cursor");
        let turns: Vec<_> = recipe
            .beats
            .iter()
            .filter(|b| b.act.contains("tilt") || b.act == "Tilt")
            .collect();
        assert_eq!(turns.len(), 2);
        for (beat, expected) in turns.iter().zip([5., 0.]) {
            let at = recipe.until(Engine::new(layout.clone()), beat.at + 250);
            assert_eq!(at.gyro_status()["threshold"], expected);
            assert!(at.gyro_open());
        }
    });
}
#[test]
fn button_shortcuts_play_the_named_press_and_output() {
    on_each_layout(|i, layout| {
        let mut play = Playground::new();
        play.choose(i);
        let groups = play.scenes();
        let group = groups.iter().find(|g| g["kind"] == "buttons").unwrap();
        let rows = group["scenes"].as_array().unwrap();
        assert_eq!(rows.len(), 6);
        for row in rows {
            let name = row["name"].as_str().unwrap();
            let buttons: Vec<_> = name.split(" → ").collect();
            let choices = row["choices"].as_array().unwrap();
            assert_eq!(choices.len(), 3);
            let output = choices[0]["result"].as_str().unwrap();
            for (i, option) in choices.iter().enumerate() {
                let recipe = &play.recipes[option["index"].as_u64().unwrap() as usize];
                for (button, beat) in buttons.iter().zip(&recipe.beats) {
                    assert!(beat.act.contains(button), "{name}: {}", beat.act);
                }
                if i == 2 {
                    assert_eq!(option["result"], recipe.name);
                    let hold = recipe.button_hold().unwrap();
                    assert_eq!(hold.beats.len(), buttons.len() + 1);
                    let engine = Engine::new(layout.clone());
                    let last = hold.beats.last().unwrap().at;
                    assert!(hold.until(engine.fork(), last).wears(recipe.layer.unwrap()));
                    let after = hold.until(engine, hold.end);
                    assert_eq!(
                        after.mode(),
                        if recipe.name == "Menu" {
                            "Menu"
                        } else {
                            "Base"
                        }
                    );
                    assert!(sent(&after, 0).is_empty(), "{name} sent an extra key");
                } else {
                    let lines = played(layout, recipe);
                    assert!(
                        lines.iter().any(|(_, sent)| sent == output),
                        "{name} {lines:?}"
                    );
                }
            }
        }
    });
}
#[test]
fn gamepad_offers_both_same_side_pairs_in_one_lesson() {
    on_each_layout(|i, _| {
        let mut play = Playground::new();
        play.choose(i);
        let scenes = play.scenes();
        let games: Vec<_> = scenes
            .iter()
            .flat_map(|g| g["scenes"].as_array().unwrap())
            .filter(|item| item["name"] == "Gamepad")
            .collect();
        assert_eq!(games.len(), 1);
        let choices = games[0]["choices"].as_array().unwrap();
        assert_eq!(choices.len(), 2);
        for (choice, label) in choices.iter().zip(["Select + L3", "Start + R3"]) {
            assert_eq!(choice["label"], label);
            let index = choice["index"].as_u64().unwrap() as usize;
            let recipe = &play.recipes[index];
            let before = recipe.until(play.session.engine.fork(), recipe.beats[2].at);
            assert_eq!(before.stack_titles(), ["Base", "Gamepad"]);
        }
    });
}
/// The layers a player knows, without Base: Mod 0 · Held Gyro Cursor.
fn places(engine: &Engine) -> String {
    let known = |title: &&str| Role::of(title) != Role::Helper && *title != "Base";
    let titles = engine.stack_titles().into_iter().filter(known);
    let names: Vec<_> = titles.map(|title| names::layer(title).0).collect();
    names.join(" · ")
}
/// What was sent since this event, each once: G, Scroll down.
fn sent(engine: &Engine, since: u64) -> String {
    let events = engine.output.events.iter().filter(|e| e.sequence > since);
    let sent = events.filter(|e| matches!(e.kind.as_str(), "down" | "tap"));
    let mut said: Vec<_> = sent.map(|e| names::output(&e.detail).0).collect();
    said.dedup();
    said.join(", ")
}
pub(super) fn binding_case(r: &Recipe) -> Option<&str> {
    match r.name {
        "Center Click" | "Arrow Keys" | "Mouse Buttons" => r.choice.as_deref(),
        "Swipe for keys" if r.alternate => r.choice.as_deref(),
        _ => None,
    }
}
/// What the layout did by the end of each line, in the words of `LINES`.
fn played(layout: &Arc<Layout>, recipe: &Recipe) -> Vec<(String, String)> {
    let ends = recipe.beats.iter().skip(1).map(|beat| beat.at);
    let ends = ends.chain([recipe.end]);
    let mut since = 0;
    let lines = recipe.beats.iter().zip(ends).map(|(beat, end)| {
        let engine = recipe.until(Engine::new(layout.clone()), end);
        let turned = engine.gyro.last_output.is_some_and(|at| at >= beat.at);
        let said = match turned {
            true => "*".into(),
            false => sent(&engine, since),
        };
        since = engine.output.sequence;
        (places(&engine), said)
    });
    lines.collect()
}
// Native only, like the rest that plays every scene of every layout: the browser's tests have 20 seconds together.
#[test]
fn each_line_of_a_scene_is_what_the_layout_does() {
    on_each_layout(|_, layout| {
        for recipe in Recipe::all(layout) {
            let edge =
                !layout.controls().contains("joystick/touch") && recipe.name == "Held Gyro Cursor";
            let name = format!("{}{}", recipe.name, if edge { ", Edge" } else { "" });
            let other = recipe.alternate
                && matches!(
                    recipe.name,
                    "Escape"
                        | "Tab"
                        | "Enter"
                        | "Backspace"
                        | "Mod 2"
                        | "Tap a modifier"
                        | "Tap, then hold"
                        | "Held Gyro Cursor"
                );
            let name = if other {
                format!("{name}, other")
            } else {
                name
            };
            let name = binding_case(&recipe).unwrap_or(&name);
            let (_, lines) = LINES.iter().find(|(n, _)| *n == name).unwrap();
            let lines = lines
                .iter()
                .map(|(place, sent)| (place.to_string(), sent.to_string()));
            let mut want: Vec<_> = lines.collect();
            // In hold gyro a mode has a trigger down for the tilt, and that clicks.
            let mode = |(place, sent): &(String, String)| {
                (place == "Gyro" || place == "Gyro · Gyro Cursor") && sent == "*"
            };
            if layout.holds_gyro() {
                for tilt in (0..want.len())
                    .rev()
                    .filter(|i| mode(&want[*i]))
                    .collect::<Vec<_>>()
                {
                    want.insert(tilt, (want[tilt].0.clone(), "Left click".into()));
                }
            }
            assert_eq!(played(layout, &recipe), want, "{} · {name}", layout.label());
        }
    });
}
/// It leaves the layout the way a fresh start does, so nothing of one scene is in the next.
#[test]
fn a_scene_ends_as_it_began() {
    on_each_layout(|_, layout| {
        for recipe in Recipe::all(layout) {
            let case = format!("{} · {}", layout.label(), recipe.name);
            let end = recipe.until(Engine::new(layout.clone()), recipe.end);
            assert_eq!(end.error, None, "{case}");
            assert_eq!(end.stack, [0], "{case}: {:?}", end.stack_titles());
            assert!(end.held.is_empty(), "{case}: {:?}", end.held);
            assert!(end.output.down.is_empty(), "{case}");
            assert!(!end.surfaces.values().any(|s| s.touching), "{case}");
            assert_eq!(end.next_deadline(), None, "{case}: it is still waiting");
            assert!(recipe.beats.is_sorted_by(|a, b| a.at < b.at), "{case}");
            assert!(recipe.beats[0].at == 0 && recipe.beats.iter().all(|b| b.at < recipe.end));
        }
    });
}
/// The page as it follows a scene: line after line, with the ways out while there is something to leave.
#[test]
fn the_page_follows_a_scene_line_by_line() {
    on_each_layout(|index, _| {
        let mut play = Playground::new();
        play.choose(index);
        for scene in 0..play.recipes.len() {
            follow(&mut play, scene);
        }
    });
}
fn follow(play: &mut Playground, index: usize) {
    play.scale(1);
    play.play(index);
    let (name, lines) = (play.recipes[index].name, play.recipes[index].beats.len());
    let mut seen: Vec<(u64, bool)> = vec![];
    play.wake();
    for frame in 0.. {
        play.tick(f64::from(frame) * 16.);
        let scene = play.scene().unwrap();
        let now = (scene["at"].as_u64().unwrap(), scene["open"] == true);
        assert_eq!(scene["playing"], play.session.replaying, "{name}");
        if seen.last() != Some(&now) {
            seen.push(now);
        }
        if !play.session.replaying {
            break;
        }
    }
    let mut at: Vec<_> = seen.iter().map(|(at, _)| *at as usize).collect();
    at.dedup();
    assert_eq!(
        at,
        (0..=lines).collect::<Vec<_>>(),
        "{name}: every line once"
    );
    let mut open: Vec<_> = seen.iter().map(|(_, open)| *open).collect();
    open.dedup();
    let want: &[bool] = match play.recipes[index].layer {
        Some(_) => &[false, true, false],
        None => &[false],
    };
    assert_eq!(open, want, "{name}: outlined once, and not after");
}
/// It stays to be read after it ended, and through a replay. A hand on the controller or a fresh start puts it away.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_scene_stays_until_a_hand_comes() {
    let mut play = Playground::new();
    play.scale(1);
    let run = |play: &mut Playground| {
        play.wake();
        play.tick(0.);
        play.tick(20_000.);
        assert!(!play.session.replaying);
    };
    play.play(4);
    run(&mut play);
    let after = play.scene().unwrap();
    assert_eq!(after["at"], after["beats"].as_array().unwrap().len());
    play.replay();
    let again = play.scene().unwrap();
    assert_eq!((&again["at"], &again["playing"]), (&0.into(), &true.into()));
    assert_eq!(again["exits"], after["exits"]);
    run(&mut play);
    play.hold("button_diamond/button_a", "mouse");
    assert_eq!(play.scene(), None, "a hand");
    play.play(4);
    assert!(play.scene().is_some());
    play.reset();
    assert_eq!(play.scene(), None, "a fresh start");
}
/// The same tilt twice: a gyro that is free moves the pointer in every report, and the cursor's holds it until a whole
/// step has built up. What has built up and where the pointer is are together the way the hand went, which the page draws.
#[test]
fn the_gyro_cursor_moves_the_pointer_in_steps() {
    on_each_layout(|_, layout| {
        let recipe = scene(layout, "Held Gyro Cursor");
        let case = layout.label();
        let line =
            |act: &str| {
                let at = recipe.beats.iter().position(|b| b.act == act).unwrap();
                let [from, to] = [at, at + 1].map(|line| recipe.beats[line].at);
                let mut engine = recipe.until(Engine::new(layout.clone()), from);
                let mut trail = vec![];
                for step in recipe.steps.iter().filter(|s| {
                    (from..to).contains(&s.at) && matches!(s.input, Input::Motion { .. })
                }) {
                    engine.advance_to(step.at);
                    engine.input(&step.input);
                    trail.push((engine.output.pointer, engine.gyro.pending));
                }
                trail
            };
        let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let steps = |trail: &[([f64; 2], [f64; 2])]| -> Vec<f64> {
            let steps = trail.windows(2).map(|pair| far(pair[0].0, pair[1].0));
            steps.filter(|step| *step > 0.).collect()
        };
        let (free, gated) = (line("Tilt"), line("Same tilt again"));
        assert_eq!(free.len(), gated.len(), "{case}: the same tilt");
        let (smooth, stepped) = (steps(&free), steps(&gated));
        assert!(
            smooth.len() + 6 > free.len(),
            "{case}: {} moves",
            smooth.len()
        );
        let some = 20..=free.len() / 3;
        assert!(
            some.contains(&stepped.len()),
            "{case}: {} steps",
            stepped.len()
        );
        assert!(
            stepped.iter().all(|step| *step >= 5.),
            "{case}: {stepped:?}"
        );
        assert!(
            free.iter().all(|(_, pending)| *pending == [0.; 2]),
            "{case}"
        );
        let hand =
            |(pointer, pending): &([f64; 2], [f64; 2])| [0, 1].map(|i| pointer[i] + pending[i]);
        let jump = gated
            .windows(2)
            .map(|pair| far(hand(&pair[0]), hand(&pair[1])));
        assert!(
            jump.fold(0., f64::max) < 5.,
            "{case}: the hand itself goes smoothly"
        );
    });
}
