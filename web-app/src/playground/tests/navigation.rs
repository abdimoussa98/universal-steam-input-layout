use super::goals;
use super::hands::Table;
use crate::playground::gestures;

#[test]
fn a_chord_that_only_closes_cursor_does_not_offer_steering() {
    for mut table in Table::every() {
        table.goto("gyro").goto("cursor");
        let chips = &table.play.chips;
        assert!(
            !chips
                .iter()
                .find(|c| c.goal == "steering")
                .unwrap()
                .possible
        );
        assert!(!chips.iter().find(|c| c.goal == "base").unwrap().possible);
        let before = table.place();
        table.goto("steering");
        assert_eq!(table.place(), before);
        table.goto("gyro");
        assert_eq!(table.play.session.engine.mode(), "Gyro");
    }
}

#[test]
fn exit_destinations_depend_on_the_underlying_stack() {
    for mut t in Table::every() {
        t.goto("gyro").goto("mod0");
        let v = t.play.view(0, 0);
        let ways = &v["routes"]["ways"];
        let has = |how: &str, goal: &str| {
            ways.as_array().is_some_and(|w| {
                w.iter()
                    .any(|e| e["how"].as_str().unwrap().starts_with(how) && e["goal"] == goal)
            })
        };
        assert!(has("Release", "gyro"), "{}: {ways}", t.place());
        assert!(has("Push both sticks out", "mod0"), "{}: {ways}", t.place());
    }
}
// Too long for a browser, where one test may not hold the page for 20 s. The browser suite goes from layer to layer.
#[test]
fn chips_only_go_to_directly_reachable_layers() {
    super::on_each_layout(|index, _| {
        let mut table = Table::on(index);
        for from in goals(&table) {
            for to in goals(&table).filter(|to| *to != from) {
                table.play.reset();
                if from == "temp"
                    && !table
                        .play
                        .session
                        .engine
                        .layout
                        .controls()
                        .contains(gestures::THUMB)
                {
                    table.goto("gyro");
                }
                table.goto(from);
                assert!(table.active(from), "{from}: {}", table.place());
                let offered = table.play.chips.iter().any(|c| c.goal == to && c.possible);
                let play = &table.play;
                if gestures::lit(&play.session.engine, &play.hands, to) {
                    continue; // The Edge's gyro in steps has the modifier on, and a click there lets go of it.
                }
                let before = table.place();
                table.goto(to);
                if !offered {
                    assert_eq!(before, table.place(), "{from} to {to}");
                }
                assert_eq!(
                    table.active(to),
                    offered,
                    "{from} to {to}: {}",
                    table.place()
                );
            }
        }
        table.play.reset();
        assert_eq!(table.play.session.engine.stack, [0]);
    });
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_modifier_left_at_any_moment_brings_no_mode() {
    for from in ["mod0", "mod1", "mod2"] {
        for goal in ["base", "fn"] {
            for after in (0..600).step_by(48) {
                let mut table = Table::on(0);
                table.play.goto(from);
                for _ in 0..100 {
                    if table.active(from) {
                        break;
                    }
                    table.wait(16);
                }
                assert!(
                    table.active(from),
                    "{from}: {} {:?}",
                    table.place(),
                    table.play.queue
                );
                table.wait(after);
                let offered = table.play.queue.is_empty()
                    && table
                        .play
                        .chips
                        .iter()
                        .any(|c| c.goal == goal && c.possible);
                table.play.goto(goal);
                while !table.play.queue.is_empty() {
                    table.wait(16);
                    let mode = table.play.session.engine.mode();
                    assert_eq!(mode, "Base", "{from} to {goal} after {after}");
                }
                table.finish();
                assert!(
                    table.active(if offered { goal } else { from }),
                    "{from} to {goal}: {}",
                    table.place()
                );
            }
        }
    }
}
/// A second selection cannot interrupt a chord halfway through and leave a button stuck.
#[test]
fn busy_chips_ignore_early_clicks() {
    for mut table in Table::every() {
        for goal in gestures::MODES {
            table.play.reset();
            table.play.goto(goal);
            table.wait(16);
            assert!(!table.play.queue.is_empty());
            table.play.goto("base");
            table.play.goto(goal);
            table.finish();
            assert!(table.active(goal), "{goal} {}", table.place());
            assert!(table.play.session.engine.held.is_empty());
        }
    }
}

#[test]
fn steering_offers_both_directions_and_plays_to_base() {
    for mut t in Table::every() {
        t.goto("steering");
        let v = t.play.view(0, 0);
        let ways = &v["routes"]["ways"];
        assert_eq!(ways[0]["vertical"], "both", "{ways}");
        assert_eq!(ways[0]["goal"], "base");
        assert!(
            ways.as_array()
                .unwrap()
                .iter()
                .any(|w| w["how"].as_str().unwrap().starts_with("Hold"))
        );
        t.play.play_exit(t.play.route_revision, 0);
        t.finish();
        assert_eq!(t.play.session.engine.stack, [0]);
        assert!(t.play.hands.names().is_empty());
    }
}

#[test]
fn exit_releases_only_a_latch_and_rejects_stale_buttons() {
    let mut t = Table::on(0);
    t.goto("gyro").goto("mod0");
    let revision = t.play.route_revision;
    t.play.play_exit(revision, 1);
    t.play.play_exit(revision, 0);
    t.finish();
    assert!(t.active("mod0"));
    t.play.play_exit(revision, 0);
    assert!(t.play.queue.is_empty());
    t.play.play_exit(t.play.route_revision, 0);
    t.finish();
    assert_eq!(t.play.session.engine.mode(), "Gyro");
    t.play.reset();
    let bumper = "switch/left_bumper";
    t.play.hold(bumper, "finger");
    t.finish();
    assert_eq!(t.play.view(0, 0)["routes"]["ways"][0]["manual"], true);
    t.play.play_exit(t.play.route_revision, 0);
    t.finish();
    assert!(t.play.session.engine.held.contains(bumper));
}

#[test]
fn a_disabled_gyro_cannot_change_history_or_pose() {
    let mut t = Table::on(0);
    let before = t.play.view(0, 0);
    assert_ne!(before["gyro"]["state"], "on");
    t.play.motion([10.; 3], 16);
    t.play.recenter();
    assert_eq!(before, t.play.view(0, 0));
}

#[test]
fn touching_during_an_exit_ends_only_its_own_press() {
    let mut t = Table::on(0);
    t.goto("steering");
    t.play.play_exit(t.play.route_revision, 1);
    t.wait(16);
    assert!(t.play.hands.names().contains("exit"));
    let button = "button_diamond/button_a";
    t.play.hold(button, "finger");
    assert!(t.play.queue.is_empty());
    assert!(!t.play.hands.names().contains("exit"));
    assert!(t.play.session.engine.held.contains(button));
    t.play.let_go("finger");
    assert!(t.play.session.engine.held.is_empty());
}

#[test]
fn every_playable_exit_lands_as_advertised_and_cleans_up() {
    super::on_each_layout(|index, _| {
        let mut t = Table::on(index);
        for goal in goals(&t) {
            let enter = |t: &mut Table| {
                t.play.reset();
                if goal == "temp"
                    && !t
                        .play
                        .session
                        .engine
                        .layout
                        .controls()
                        .contains(gestures::THUMB)
                {
                    t.goto("gyro");
                }
                t.goto(goal);
            };
            enter(&mut t);
            let view = t.play.view(0, 0);
            let Some(ways) = view["routes"]["ways"].as_array() else {
                continue;
            };
            for (i, way) in ways.iter().enumerate() {
                if way["manual"] == true {
                    continue;
                }
                if i != 0 {
                    enter(&mut t);
                }
                t.play.play_exit(t.play.route_revision, i);
                assert!(!t.play.queue.is_empty(), "{index} {goal} {way}");
                t.finish();
                let target = super::super::routes::destination(&t.play.session.engine);
                assert_eq!(target["goal"], way["goal"], "{index} {goal} {way}");
                assert!(!t.play.hands.names().contains("exit"));
            }
        }
    });
}

#[test]
fn trying_an_exit_preserves_the_lesson_and_uses_its_actual_stack() {
    use crate::playground::routes::{destination, preview};
    for mut table in Table::every() {
        let play = &mut table.play;
        let index = play.recipes.iter().position(|r| r.name == "Menu").unwrap();
        play.play(index);
        assert!(play.branch(usize::MAX, 0).is_none());
        let line = play.recipes[index].beats.len() - 1;
        play.go_to(line);
        let before = play.view(0, 0);
        let exits = serde_json::to_value(preview(&play.session.engine)).unwrap();
        let ways = exits["ways"].as_array().unwrap();
        for i in [0, ways.len() - 1] {
            let mut trial = play.branch(line, i).unwrap();
            trial.tick(0.);
            trial.tick(8_000.);
            assert_eq!(destination(&trial.session.engine)["goal"], ways[i]["goal"]);
        }
        assert_eq!(before, play.view(0, 0));
    }
}
