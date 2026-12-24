//! What the layout feels of a hand: a thumb that rests on a stick or a pad, and never one that only clicks it.
use super::hands::Table;
use crate::playground::Playground;

impl Table {
    /// Click something twice with the pointer, fast, and then as a thumb does that is felt, one after the other.
    fn compare(
        &mut self,
        goal: &str,
        (source, at): (&str, [f64; 2]),
        press: impl Fn(&mut Playground),
    ) {
        let layers = &self.play.session.engine.layout.layers;
        if !layers[0].sources.contains_key(source) {
            return;
        }
        let touch = |detail: &str| detail.ends_with("touch");
        let sent = [false, true].map(|thumb| {
            self.goto("base").goto(goal);
            let since = self.mark();
            for _ in 0..2 {
                if thumb {
                    self.play.thumb(source, "thumb", at, false);
                }
                press(&mut self.play);
                self.wait(80).play.let_go("mouse");
                self.play.let_go("thumb");
                self.wait(if thumb { 900 } else { 80 });
            }
            self.wait(900);
            let events = &self.play.session.engine.output.events;
            let felt = events
                .iter()
                .any(|e| e.sequence > since && touch(&e.detail));
            assert!(thumb || !felt, "{goal}, {source}: {}", self.place());
            (self.typed(since), self.play.session.engine.stack.clone())
        });
        // A thumb that lifts can send more, as a scroll while a modifier is held, but what is pressed comes first.
        let [(quick, left), (slow, over)] = &sent;
        assert_eq!(
            (quick.first(), left),
            (slow.first(), over),
            "{goal}, {source}"
        );
        assert!(quick.len() <= 1, "{goal}, {source}: {quick:?}");
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_stick_that_is_held_stays_as_each_hand_has_it() {
    let mut table = Table::on(0);
    let held = |table: &Table| table.play.session.engine.held.clone();
    table.play.hold("joystick/click", "mouse");
    assert!(held(&table).contains("joystick/click") && !held(&table).contains("joystick/touch"));
    // A thumb comes to it, which is felt, and the click goes on.
    table.play.park("joystick", [0.; 2], false);
    assert!(held(&table).contains("joystick/click") && held(&table).contains("joystick/touch"));
    table.play.let_go("mouse");
    assert_eq!(
        held(&table).into_iter().collect::<Vec<_>>(),
        ["joystick/touch"]
    );
    table.play.park("joystick", [0.; 2], false);
    assert!(held(&table).is_empty());
    // One that is left leaning to click isn't felt, and types.
    table.play.park("joystick", [0., -0.9], true);
    assert!(!held(&table).contains("joystick/touch"));
    let down = &table.play.session.engine.output.down;
    assert_eq!(down.iter().next().map(String::as_str), Some("W"));
    table.play.park("joystick", [0.; 2], true);
    assert!(held(&table).is_empty());
}
/// A gesture that the page does goes as it would on a real controller: the thumb is on the stick before the click.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_gesture_clicks_a_stick_with_its_thumb_on_it() {
    let mut table = Table::on(0);
    table.play.goto("steering");
    table.finish();
    let events = &table.play.session.engine.output.events;
    let presses = events
        .iter()
        .filter(|e| e.kind == "press")
        .map(|e| e.detail.as_str());
    let stick: Vec<_> = presses.filter(|d| d.starts_with("joystick/")).collect();
    assert_eq!(stick, ["joystick/touch", "joystick/click"]);
}
/// To click is not to touch: however often a stick or a pad is clicked or leaned, the layout feels no thumb on it, so no
/// layer that a touch brings comes up and none waits for a second one. What is sent is what a thumb's press sends.
// Native only: too long for a browser, where the suite clicks each stick and pad of the page.
#[test]
fn the_pointer_clicks_without_a_touch() {
    for mut table in Table::every() {
        for goal in ["base", "mod0", "mod1", "fn"] {
            for source in ["joystick", "right_joystick"] {
                let click = format!("{source}/click");
                table.compare(goal, (source, [0.; 2]), |play| play.hold(&click, "mouse"));
                table.compare(goal, (source, [0.; 2]), |play| play.click(&click));
                table.compare(goal, (source, [0.; 2]), |play| {
                    play.thumb(source, "mouse", [0.9, 0.], true)
                });
            }
            for source in ["left_trackpad", "right_trackpad", "center_trackpad"] {
                for at in [[0.86, 0.], [0., -0.86], [0., 0.]] {
                    table.compare(goal, (source, at), |play| {
                        play.thumb(source, "mouse", at, true)
                    });
                }
            }
        }
    }
}
