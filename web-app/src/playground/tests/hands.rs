//! The page's controls, used the way the page uses them, on every layout.
use crate::demo::{Input, Layout};
use crate::playground::{Playground, gestures, labels::Does};

const L1: &str = "switch/left_bumper";
const A: &str = "button_diamond/button_a";
const SELECT: &str = "switch/button_menu";

/// A player at one layout, and the time on their wall.
pub(super) struct Table {
    pub(super) play: Playground,
    wall: f64,
}
impl Table {
    pub(super) fn on(layout: usize) -> Self {
        let mut play = Playground::new();
        play.scale(1);
        play.choose(layout);
        play.tick(0.);
        Self { play, wall: 0. }
    }
    pub(super) fn every() -> impl Iterator<Item = Self> {
        (0..Playground::new().catalog.len()).map(Self::on)
    }
    pub(super) fn wait(&mut self, ms: u32) -> &mut Self {
        for _ in 0..ms.div_ceil(16) {
            self.wall += 16.;
            self.play.tick(self.wall);
        }
        self
    }
    /// Wait for a gesture the page does by itself, and for the timers it leaves.
    pub(super) fn finish(&mut self) -> &mut Self {
        while !self.play.queue.is_empty() {
            self.wait(16);
        }
        self.wait(900)
    }
    pub(super) fn goto(&mut self, goal: &str) -> &mut Self {
        self.play.goto(goal);
        self.finish()
    }
    fn active(&self, goal: &str) -> bool {
        gestures::active(&self.play.session.engine, goal)
    }
    pub(super) fn typed(&self, since: u64) -> Vec<String> {
        let events = self.play.session.engine.output.events.iter();
        let sent = events.filter(|e| e.sequence > since);
        let sent = sent.filter(|e| matches!(e.kind.as_str(), "down" | "tap"));
        let mut names: Vec<_> = sent.map(|e| e.detail.clone()).collect();
        names.dedup();
        names
    }
    pub(super) fn mark(&self) -> u64 {
        self.play.session.engine.output.sequence
    }
    pub(super) fn place(&self) -> String {
        let engine = &self.play.session.engine;
        format!("{} {:?}", engine.layout.label(), engine.stack_titles())
    }
}
/// A label that names an output, and not a layer or a mode.
fn sends(does: Option<&Does>) -> Option<String> {
    let does = does.filter(|d| matches!(d.kind, "key" | "mouse" | "wheel" | "pad"));
    does.map(|d| d.id.clone())
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn every_chip_brings_its_layer_up_and_takes_it_away() {
    for mut table in Table::every() {
        for goal in gestures::HOLDS.into_iter().chain(gestures::MODES) {
            table.goto(goal);
            assert!(table.active(goal), "{goal}: {}", table.place());
            table.goto(goal);
            let feels = table
                .play
                .session
                .engine
                .layout
                .controls()
                .contains(gestures::THUMB);
            // What the Edge's gyro in steps lies over is a mode. That stays, as when a hand lets go of the bumper.
            let left = if goal == gestures::TEMP && !feels {
                "Gyro"
            } else {
                "Base"
            };
            let titles = table.play.session.engine.stack_titles();
            assert_eq!(titles.last(), Some(&left), "{goal}: {}", table.place());
            table.goto("base");
            assert_eq!(
                table.play.session.engine.stack,
                [0],
                "{goal}: {}",
                table.place()
            );
        }
    }
}
// Too long for a browser, where one test may not hold the page for 20 s. The browser suite goes from layer to layer.
#[test]
fn chips_go_straight_from_one_layer_to_any_other() {
    let goals = || gestures::HOLDS.into_iter().chain(gestures::MODES);
    for mut table in [Table::on(0), Table::on(Layout::first("dse") + 1)] {
        for from in goals() {
            for to in goals().filter(|to| *to != from) {
                table.goto("base").goto(from);
                let offered = table.play.chips.iter().any(|c| c.goal == to && c.possible);
                let play = &table.play;
                if gestures::lit(&play.session.engine, &play.hands, to) {
                    continue; // The Edge's gyro in steps has the modifier on, and a click there lets go of it.
                }
                table.goto(to);
                assert_eq!(
                    table.active(to),
                    offered,
                    "{from} to {to}: {}",
                    table.place()
                );
                let mode = gestures::MODES.contains(&to);
                assert!(offered || !mode, "{from} to {to}: {}", table.place());
            }
        }
        table.goto("base");
        assert_eq!(table.play.session.engine.stack, [0]);
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_modifier_left_at_any_moment_brings_no_mode() {
    for from in ["mod0", "mod1", "mod2"] {
        for goal in ["base", "fn"] {
            for after in (0..600).step_by(48) {
                let mut table = Table::on(0);
                table.play.goto(from);
                while !table.active(from) {
                    table.wait(16);
                }
                table.wait(after).play.goto(goal);
                while !table.play.queue.is_empty() {
                    table.wait(16);
                    let mode = table.play.session.engine.mode();
                    assert_eq!(mode, "Base", "{from} to {goal} after {after}");
                }
                table.finish();
                assert!(table.active(goal), "{from} to {goal}: {}", table.place());
            }
        }
    }
}
/// Somebody in a hurry: buttons are clicked while the last one's gesture still goes on. A click on a lit one takes the
/// layer away, and a second click changes nothing about the first.
#[test]
fn a_chip_clicked_early_still_brings_its_layer() {
    let mut seed = 3_u64;
    let mut roll = |most: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % most
    };
    for turn in 0..60 {
        let mut table = Table::on(turn % 6);
        let (mut clicks, mut on, mut last) = (vec![], true, "base");
        for click in 0..9 {
            last = match click % 2 {
                0 => gestures::MODES[roll(gestures::MODES.len())],
                _ => "base",
            };
            if table.play.queue.is_empty() || table.play.bound != last {
                on = last == "base" || !table.active(last);
            }
            table.play.goto(last);
            let ms = [16, 60, 150, 400][roll(4)];
            table.wait(ms);
            clicks.push(format!("{last} for {ms}"));
        }
        table.finish();
        assert_eq!(table.active(last), on, "{clicks:?}: {}", table.place());
    }
}
/// Every layout in each of these layers, reached from Base.
fn in_every_layer(mut check: impl FnMut(&mut Table)) {
    for mut table in Table::every() {
        for goal in [
            "base", "mod0", "mod1", "mod2", "fn", "gyro", "gamepad", "menu",
        ] {
            table.goto("base");
            if goal != "base" {
                table.goto(goal);
            }
            check(&mut table);
        }
    }
}
// Native only, as above. The browser suite clicks every word on the page.
#[test]
fn pressing_a_button_does_what_its_label_says() {
    in_every_layer(|table| {
        let labels = table.play.labels().clone();
        for (control, label) in &labels.buttons {
            let held = table.play.session.engine.held.contains(*control);
            let Some(says) = sends(label.tap.as_ref()).filter(|_| !held) else {
                continue;
            };
            let mark = table.mark();
            table.play.hold(control, "mouse");
            table.wait(64);
            table.play.let_go("mouse");
            table.wait(900);
            let typed = table.typed(mark).join(" + ");
            assert_eq!(typed, says, "{control}: {}", table.place());
        }
    });
}
#[test]
fn pressing_and_swiping_a_pad_does_what_its_labels_say() {
    in_every_layer(|table| {
        let labels = table.play.labels().clone();
        for (source, label) in &labels.pads {
            let places = [
                ([0.; 2], &label.centre),
                ([0., -0.86], &label.ring[0]),
                ([0.86, 0.], &label.ring[1]),
            ];
            for (position, does) in places {
                let mark = table.mark();
                table.play.thumb(source, "mouse", position, true);
                // Letting go is a tap of the pad as well, which the layout may answer in its own way.
                let typed = table.wait(80).typed(mark).join(" + ");
                table.play.let_go("mouse");
                table.wait(900);
                let says = sends(does.as_ref()).unwrap_or_default();
                assert_eq!(typed, says, "{source}: {}", table.place());
            }
            // A thumb that lets go of a click where it pressed has swiped nothing.
            if label.swipe.iter().any(Option::is_some) {
                let mark = table.mark();
                table.play.thumb(source, "mouse", [0., 0.86], true);
                table.wait(64);
                table.play.let_go("mouse");
                let typed = table.wait(900).typed(mark);
                let swiped = label.swipe.iter().filter_map(|does| sends(does.as_ref()));
                let slipped = swiped.filter(|says| typed.contains(says)).count();
                assert_eq!(slipped, 0, "{source} {typed:?}: {}", table.place());
            }
            if let Some(says) = sends(label.ring[2].as_ref()) {
                let mark = table.mark();
                table.play.thumb(source, "mouse", [0., 0.86], true);
                table.wait(64);
                table.play.let_go("mouse");
                let typed = table.wait(900).typed(mark);
                assert!(typed.contains(&says), "{source}: {}", table.place());
            }
            for (way, does) in label.swipe.iter().enumerate() {
                let Some(says) = sends(does.as_ref()) else {
                    continue;
                };
                let mark = table.mark();
                table.play.flick(source, way);
                let typed = table.finish().typed(mark).join(" + ");
                assert_eq!(typed, says, "{source} {way}: {}", table.place());
            }
        }
    });
}
/// A real stick rests a hair off its middle, and one left leaning is off it by far. Its words go with the layer all the
/// same, and the way it leans says what it sends.
#[test]
fn a_stick_off_its_middle_says_what_the_layer_does() {
    let text = |ways: &[Option<Does>; 4]| ways.clone().map(|d| d.map(|d| d.id));
    for mut table in Table::every() {
        let goals = gestures::HOLDS.into_iter().chain(gestures::MODES);
        for goal in ["base"].into_iter().chain(goals) {
            table.play.reset();
            let want = table.play.layer_labels(goal).unwrap();
            for (source, position) in [
                ("joystick", [0.004, -0.006]),
                ("right_joystick", [0.003, 0.002]),
            ] {
                table.play.session.input(Input::Surface {
                    source: source.into(),
                    position,
                    touching: false,
                    click: false,
                });
            }
            if goal != "base" {
                table.goto(goal);
            }
            assert!(table.active(goal), "{goal}: {}", table.place());
            for (source, stick) in &want.sticks {
                let now = &table.play.labels().sticks[source];
                let place = format!("{source} in {goal}: {}", table.place());
                assert_eq!(text(&now.ways), text(&stick.ways), "{place}");
                assert_eq!(now.whole, stick.whole, "{place}");
            }
        }
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_leaning_stick_changes_its_words_with_the_layer() {
    let mut table = Table::on(0);
    let says = |table: &Table| {
        let ways = table.play.labels().sticks["joystick"].ways.clone();
        ways.map(|does| does.map(|d| d.text).unwrap_or_default())
    };
    table.play.latch(SELECT);
    table.wait(600).play.park("joystick", [0.9, 0.], true);
    assert_eq!(says(table.wait(200)), ["\\", "]", "/", "["]);
    table.play.latch(SELECT);
    table.wait(600);
    let down = &table.play.session.engine.output.down;
    assert!(down.contains("D"), "it leans on in Base: {down:?}");
    assert_eq!(says(&table), ["W", "D", "S", "A"]);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_short_press_types_once_and_lets_go() {
    let mut table = Table::on(0);
    let mark = table.mark();
    table.play.click("joystick/click");
    assert_eq!(table.finish().typed(mark), ["Q"]);
    assert!(table.play.session.engine.held.is_empty());
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_control_is_let_go_by_its_last_hand() {
    let mut table = Table::on(0);
    table.play.hold(A, "mouse");
    table.play.hold(A, "finger 2");
    table.play.let_go("mouse");
    assert!(table.play.session.engine.held.contains(A));
    table.play.latch(A);
    table.play.let_go_all();
    assert!(table.play.session.engine.held.contains(A), "a latch stays");
    table.play.latch(A);
    assert!(table.play.session.engine.held.is_empty());
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_pause_keeps_the_hands_and_catches_up_after() {
    let mut table = Table::on(0);
    table.play.hold(L1, "mouse");
    table.wait(400);
    table.play.pause(true);
    table.play.let_go("mouse");
    table.play.hold(A, "mouse");
    let now = table.play.session.engine.now;
    table.wait(500);
    assert_eq!(table.play.session.engine.now, now);
    assert!(table.play.session.engine.held.contains(L1));
    table.play.pause(false);
    let held: Vec<_> = table.play.session.engine.held.iter().cloned().collect();
    assert_eq!(held, [A]);
    // Asleep, time doesn't pass either.
    let now = table.wait(16).play.session.engine.now;
    table.play.wake();
    table.wall += 60_000.;
    table.play.tick(table.wall);
    assert_eq!(table.play.session.engine.now, now);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_hand_takes_over_from_a_recipe_and_stepping_finishes_a_gesture() {
    let mut table = Table::on(0);
    table.play.play(0);
    table.wait(300);
    assert!(table.play.session.replaying);
    table.play.hold(A, "mouse");
    assert!(!table.play.session.replaying);
    assert!(table.play.watched.is_none());
    assert_eq!(table.play.session.engine.output.text, "f");
    table.play.reset();
    table.play.goto("gyro");
    for _ in 0..40 {
        table.play.step();
    }
    assert!(table.active("gyro"), "{}", table.place());
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_view_sends_labels_once_and_events_since_the_last() {
    let mut table = Table::on(0);
    let first = table.play.view(0, 0);
    let revision = first["revision"].as_u64().unwrap();
    assert_eq!(first["labels"]["buttons"][A]["tap"]["text"], "F");
    assert!(first["still"].as_bool().unwrap());
    let second = table
        .play
        .view(revision, first["sequence"].as_u64().unwrap());
    assert!(second["labels"].is_null() && second["events"].as_array().unwrap().is_empty());
    table.play.hold(L1, "mouse");
    let held = table.wait(100).play.view(revision, 0);
    assert_eq!(held["labels"]["buttons"][A]["tap"]["text"], "G");
    assert_eq!(held["rail"]["headline"], "Holding L1");
    assert_eq!(held["rail"]["ways"][0]["how"], "Let go now");
    assert_eq!(held["stack"][0]["kind"], "mod0");
}
