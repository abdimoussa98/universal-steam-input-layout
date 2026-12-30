//! The gyro that a thumb on a stick has on: each stick by itself, both together, and the gyro in steps over that.
use super::hands::Table;
use crate::playground::labels::STICKS;
use serde_json::{Value, json};

const L1: &str = "switch/left_bumper";
const CENTRE: [f64; 2] = [0.; 2];

impl Table {
    /// Tap a stick and rest on it. Each thumb is a hand of its own.
    fn tap_and_rest(&mut self, stick: &str) -> &mut Self {
        self.play.thumb(stick, stick, CENTRE, false);
        self.wait(64).play.let_go(stick);
        self.wait(64).play.thumb(stick, stick, CENTRE, false);
        self.wait(320)
    }
    fn lift(&mut self, stick: &str) -> &mut Self {
        self.play.let_go(stick);
        self.wait(320)
    }
    fn gyro(&self) -> Value {
        self.play.view(0, 0)["gyro"].clone()
    }
    /// What each stick says of touching it: how many touches have the gyro on, or that lifting has it off.
    fn says(&self) -> [(u8, bool); 2] {
        STICKS.map(|stick| {
            let label = &self.play.labels().sticks[stick];
            (label.gyro, label.holds)
        })
    }
    fn aims(&mut self) -> bool {
        let before = self.play.session.engine.output.pointer;
        self.play.motion([0., 2., 0.], 16);
        self.play.session.engine.output.pointer != before
    }
    fn feels() -> impl Iterator<Item = Self> {
        Self::every().filter(|table| {
            let layout = &table.play.session.engine.layout;
            layout.controls().contains("joystick/touch")
        })
    }
}
/// Left and then right, and right and then left; and out again in either order. Each stick speaks for itself, and the
/// gyro is on for as long as one of the thumbs is there.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn both_thumbs_can_have_the_gyro_on() {
    let (twice, holds) = ((2, false), (0, true));
    let mut ways = 0;
    for mut table in Table::feels() {
        for (first, second) in [(0, 1), (1, 0)] {
            for (goes, stays) in [(first, second), (second, first)] {
                let place = format!("{} {first} {second}, {goes} goes", table.place());
                let said =
                    |on: &[usize]| [0, 1].map(|i| if on.contains(&i) { holds } else { twice });
                table.play.reset();
                table.wait(16);
                assert_eq!(table.says(), said(&[]), "{place}: nothing is on");
                table.tap_and_rest(STICKS[first]);
                assert_eq!(table.says(), said(&[first]), "{place}: the first");
                table.tap_and_rest(STICKS[second]);
                assert_eq!(table.says(), said(&[0, 1]), "{place}: both");
                assert_eq!(table.gyro()["by"], json!([true, true]), "{place}");
                assert!(table.aims(), "{place}: both");
                table.lift(STICKS[goes]);
                assert_eq!(table.says(), said(&[stays]), "{place}: one is left");
                assert!(table.aims(), "{place}: one is left");
                table.lift(STICKS[stays]);
                assert_eq!(table.says(), said(&[]), "{place}: none is left");
                assert!(!table.aims(), "{place}: none is left");
                ways += 1;
            }
        }
    }
    assert_eq!(ways, 4 * Table::feels().count());
}
/// The card names the layer that has the gyro, from the thumb to the bumper and back.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_layer_that_has_the_gyro_is_named() {
    let on = |table: &Table| {
        let gyro = table.gyro();
        let layer = gyro["layer"]["name"].as_str().unwrap_or("none").to_owned();
        (
            gyro["state"].as_str().unwrap().to_owned(),
            layer,
            gyro["step"].is_object(),
        )
    };
    let is = |state: &str, layer: &str, steps| (state.to_owned(), layer.to_owned(), steps);
    let mut table = Table::on(0);
    assert_eq!(on(&table), is("tap", "none", false));
    table.tap_and_rest(STICKS[1]);
    assert_eq!(on(&table), is("on", "Held Gyro", false));
    table.play.hold(L1, "one");
    table.wait(480);
    assert_eq!(on(&table), is("on", "Held Gyro Cursor", true));
    table.play.let_go("one");
    table.wait(480).lift(STICKS[1]);
    assert_eq!(on(&table), is("tap", "none", false));
    table
        .goto("gyro")
        .play
        .thumb(STICKS[0], "thumb", CENTRE, false);
    assert_eq!(on(table.wait(320)), is("on", "Gyro", false));
    table.goto("cursor");
    table.play.thumb(STICKS[0], "thumb", CENTRE, false);
    assert_eq!(on(table.wait(320)), is("on", "Gyro Cursor", true));
}
/// The mouse moves when the tilt has got to the ring's edge, and not before: then it begins at the middle again.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn a_step_is_taken_at_the_edge() {
    let mut table = Table::on(0);
    table.goto("temp");
    let far = |table: &Table| {
        let at = table.gyro()["step"]["at"].clone();
        at[0].as_f64().unwrap().hypot(at[1].as_f64().unwrap())
    };
    let pointer = |table: &Table| table.play.session.engine.output.pointer;
    let (mut last, mut steps) = (far(&table), 0);
    for turn in 0..400 {
        let before = pointer(&table);
        table.play.motion([0., 0.02, 0.], 8);
        table.wait(16);
        let (now, went) = (far(&table), pointer(&table)[0] - before[0]);
        assert!((0. ..1.).contains(&now), "{turn}: {now}");
        match went == 0. {
            true => assert!(now > last, "{turn}: {last} to {now}"),
            false => {
                assert!(
                    now < 0.01 && went <= -5. && last > 0.8,
                    "{turn}: {last}, {went}"
                );
                steps += 1;
            }
        }
        last = now;
    }
    let taken = table.gyro()["step"]["taken"].as_u64().unwrap();
    assert!(steps > 10 && taken == steps, "{steps} steps, {taken}");
}
/// The bar over the page has what the stack has: the layer on top is lit, and what it lies over has an outline.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn the_bar_says_what_is_on_top_and_what_is_under_it() {
    let at = |table: &Table| {
        let view = table.play.view(0, 0);
        let chips = view["chips"].as_array().unwrap().iter();
        let on = chips.filter(|chip| chip["at"] != "off");
        let on = on.map(|c| {
            format!(
                "{} {}",
                c["goal"].as_str().unwrap(),
                c["at"].as_str().unwrap()
            )
        });
        on.collect::<Vec<_>>().join(", ")
    };
    let mut table = Table::on(0);
    assert_eq!(at(&table), "base top");
    table.play.hold(L1, "one");
    assert_eq!(at(table.wait(96)), "base top, mod0 top");
    // A moment later its own gyro layer lies over it. That waits for a thumb on a stick, and the card says which layer it is.
    assert_eq!(at(table.wait(480)), "base top, mod0 under, temp top");
    let gyro = table.gyro();
    assert_eq!(
        (&gyro["state"], &gyro["layer"]["tone"]),
        (&json!("off"), &json!("temp"))
    );
    table.play.hold("switch/right_bumper", "two");
    assert_eq!(
        at(table.wait(480)),
        "base top, mod0 under, mod1 under, mod2 top"
    );
    table.play.let_go_all();
    table.wait(480).goto("cursor");
    assert_eq!(at(&table), "gyro under, cursor top");
}
