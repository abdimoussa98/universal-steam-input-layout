use super::hands::Table;

#[test]
fn center_click_uses_the_selected_pad_and_releases_only_it() {
    for mut t in Table::every() {
        let pads = t.play.chips.iter().any(|c| c.goal == "middle");
        for (goal, source, other) in [
            ("middle-left", "left_trackpad", "mouse"),
            ("middle-right", "right_trackpad", "arrow"),
        ] {
            t.goto(goal);
            assert_eq!(t.active("middle"), pads, "{goal} {}", t.place());
            if !pads {
                continue;
            }
            let view = t.play.view(0, 0);
            assert_eq!(view["surfaces"][source]["capture"], "middle");
            assert_eq!(view["parked"], serde_json::json!([source]));
            t.goto("middle").goto(other);
            assert!(t.active(other));
            t.goto(goal);
            assert!(t.active("middle"));
            t.goto("middle");
            assert!(!t.active("middle"));
            assert!(t.active(other), "{other} {}", t.place());
            t.goto(other);
        }
    }
}

#[test]
fn surface_layers_last_only_while_held() {
    for table in Table::every() {
        let index = table.play.selection;
        let pads = matches!(
            table.play.session.engine.layout.controller.as_str(),
            "ibex" | "neptune"
        );
        for (goal, layer, source, radius, click) in [
            ("thumb", "Held Gyro", "right_joystick", 0., false),
            ("circle", "Circular Scroll", "right_trackpad", 0.9, false),
            ("arrow", "Arrow Keys", "left_trackpad", 0.9, true),
            ("mouse", "Mouse Buttons", "right_trackpad", 0.9, true),
            ("middle", "Middle Click", "right_trackpad", 0., true),
            ("middle", "Middle Click", "left_trackpad", 0., true),
        ] {
            let mut t = Table::on(index);
            assert_eq!(t.play.chips.iter().any(|chip| chip.goal == goal), pads);
            assert_eq!(
                t.play.chips.iter().any(|c| c.goal == goal && c.possible),
                pads,
                "{goal}: {}",
                t.place()
            );
            if pads {
                if !click {
                    t.play.thumb(source, "finger", [0.; 2], false);
                    t.wait(64).play.let_go("finger");
                    t.wait(64);
                }
                t.play.thumb(source, "finger", [0., -radius], click);
                t.wait(1200);
                assert!(t.play.session.engine.wears(layer), "{goal}: {}", t.place());
                t.play.let_go("finger");
                t.wait(600);
                assert_eq!(t.play.session.engine.stack, [0], "{goal}: {}", t.place());
            }
        }
    }
}

#[test]
fn pad_first_press_owns_the_contact() {
    for mut t in Table::every() {
        if !matches!(
            t.play.session.engine.layout.controller.as_str(),
            "ibex" | "neptune"
        ) {
            continue;
        }
        for (source, name) in [
            ("right_trackpad", "Mouse Buttons"),
            ("left_trackpad", "Arrow Keys"),
        ] {
            t.play.thumb(source, "finger", [0.9, 0.], true);
            t.wait(112);
            for x in [0.735, 0., -0.92] {
                t.play.thumb(source, "finger", [x, 0.], true);
                t.wait(112);
                assert!(t.play.session.engine.wears(name), "{x} {}", t.place());
                assert!(!t.play.session.engine.wears("Middle Click"));
                if x == 0. {
                    assert!(t.play.session.engine.output.down.is_empty());
                }
                t.play.thumb("joystick", "other", [0.95, 0.], true);
                t.wait(120);
                t.play.let_go("other");
                assert!(t.play.session.engine.wears(name), "{x} {}", t.place());
                assert_eq!(
                    t.play.view(0, 0)["routes"]["ways"]
                        .as_array()
                        .unwrap()
                        .len(),
                    1,
                    "{}",
                    t.place()
                );
            }
            t.play.thumb(source, "finger", [0., 0.], false);
            t.wait(80);
            assert!(
                t.play.session.engine.output.down.is_empty(),
                "{}",
                t.place()
            );
            t.play.thumb(source, "finger", [0., 0.], true);
            t.wait(80);
            assert!(t.play.session.engine.wears(name), "{}", t.place());
            t.play.let_go("finger");
            t.finish();
            assert_eq!(t.play.session.engine.stack, [0]);
        }
    }
}

#[test]
fn center_wins_a_first_press_in_the_overlap() {
    for mut t in Table::every() {
        if !matches!(
            t.play.session.engine.layout.controller.as_str(),
            "ibex" | "neptune"
        ) {
            continue;
        }
        for source in ["left_trackpad", "right_trackpad"] {
            t.play.thumb(source, "finger", [0.735, 0.], true);
            t.wait(100);
            let down = t.play.session.engine.output.down.clone();
            assert!(!down.is_empty());
            t.play.thumb(source, "finger", [0.95, 0.], true);
            t.wait(100);
            assert!(t.play.session.engine.wears("Middle Click"), "{}", t.place());
            assert_eq!(t.play.session.engine.output.down, down);
            t.play.let_go("finger");
            t.finish();
            assert_eq!(t.play.session.engine.stack, [0]);
        }
    }
}

#[test]
fn pad_exits_preserve_distinct_buttons() {
    for mut t in Table::every() {
        t.goto("gyro").goto("mod0");
        assert!(
            t.play.session.engine.wears("Held Gyro Cursor"),
            "{}",
            t.place()
        );
        let view = t.play.view(0, 0);
        let ways = view["routes"]["ways"].as_array().unwrap();
        let single = ways
            .iter()
            .filter(|w| w["how"].as_str().unwrap().starts_with("Press ") && w["goal"] == "mod0")
            .count();
        assert_eq!(single, 12, "{} {:?}", t.place(), ways);
    }
}
