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
