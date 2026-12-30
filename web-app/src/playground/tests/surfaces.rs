use super::hands::Table;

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
