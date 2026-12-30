//! Every scene there is for a layout, in the order the page lists them.
use super::{
    Kind::{Held, Motion, Stateful},
    Layout, Recipe,
    script::Script,
};
use crate::playground::{
    gestures::{L3, R3, SELECT, START, THUMB, aim_button, modifiers},
    labels::STICKS,
    names,
};
use std::f64::consts::PI;

const A: &str = "button_diamond/button_a";
const DOWN: &str = "dpad/dpad_south";
const LEFT_STICK: &str = STICKS[0];
const RIGHT_STICK: &str = STICKS[1];
const RIGHT_PAD: &str = "right_trackpad";

/// What the scenes need to know of a controller: its modifiers, and whether its sticks feel a thumb.
struct Hand {
    left: &'static str,
    right: &'static str,
    feels: bool,
    /// What hold gyro waits for beside the thumb. Always gyro waits for no button.
    aim: Option<&'static str>,
}
impl Hand {
    fn left(&self) -> String {
        names::control(self.left)
    }
    fn right(&self) -> String {
        names::control(self.right)
    }
    fn both(&self) -> String {
        format!("{} and {}", self.left(), self.right())
    }
    /// Do what lets the gyro move the pointer in its mode. In hold gyro that takes a button, and so a line of its own.
    fn aims(&self, script: Script, result: &str) -> Script {
        let Some(button) = self.aim else {
            return script.using("Tilt", result).aim(self.feels);
        };
        let thumb = match self.feels {
            true => "Rest a thumb on the right stick, hold",
            false => "Hold",
        };
        let act = format!("{thumb} {}", names::control(button));
        let script = script.using(act, "now the gyro is on").aim(self.feels);
        script.down(button).wait(200).using("Tilt", result)
    }
    /// And take the button away again.
    fn eases(&self, script: Script) -> Script {
        match self.aim {
            Some(button) => script.up(button),
            None => script,
        }
    }
}
pub(super) fn of(layout: &Layout) -> Vec<Recipe> {
    let [left, right] = modifiers(layout);
    let feels = layout.controls().contains(THUMB);
    let aim = layout.holds_gyro().then(|| aim_button(layout));
    let hand = Hand {
        left,
        right,
        feels,
        aim,
    };
    let mut scenes = vec![
        modifier(&hand, "Mod 0", "Modifier 0", left),
        modifier(&hand, "Mod 1", "Modifier 1", right),
        both_modifiers(&hand),
        function(),
    ];
    if feels {
        scenes.push(held_gyro());
    }
    scenes.extend([
        held_gyro_cursor(&hand),
        gyro(&hand),
        gyro_cursor(&hand),
        steering(),
        gamepad(),
        menu(),
        tap(&hand),
        tap_then_hold(&hand),
    ]);
    if feels {
        scenes.push(circle());
        scenes.push(swipe("left_trackpad", "left pad"));
    } else if layout.has("center_trackpad") {
        scenes.push(swipe("center_trackpad", "touchpad"));
    }
    scenes
}
fn modifier(hand: &Hand, name: &'static str, layer: &'static str, button: &str) -> Recipe {
    let label = if button == hand.left {
        hand.left()
    } else {
        hand.right()
    };
    let script = Script::default()
        .enter(format!("Hold {label}"), "its layer is on at once")
        .down(button)
        .wait(350)
        .using("Press A", "it types what the layer has there")
        .tap(A)
        .wait(180);
    script
        .leave(format!("Let go of {label}"), "back to Base")
        .up(button)
        .done(name, Held, Some(layer))
}
fn both_modifiers(hand: &Hand) -> Recipe {
    let script = Script::default()
        .enter(format!("Hold {}", hand.left()), "Mod 0")
        .down(hand.left)
        .wait(120)
        .enter(format!("Hold {} as well", hand.right()), "Mod 2")
        .down(hand.right)
        .wait(350)
        .using("Press A", "a third key on the same button")
        .tap(A)
        .wait(180);
    let script = script
        .leave(format!("Let go of {}", hand.right()), "down to Mod 0")
        .up(hand.right)
        .wait(180);
    script
        .leave(format!("Let go of {}", hand.left()), "back to Base")
        .up(hand.left)
        .done("Mod 2", Held, Some("Modifier 2"))
}
fn function() -> Recipe {
    let script = Script::default()
        .enter("Hold Select", "Fn is on after a moment")
        .down(SELECT)
        .wait(350)
        .using("Press A", "a function key")
        .tap(A)
        .wait(180);
    script
        .leave("Let go of Select", "back to Base")
        .up(SELECT)
        .done("Fn", Held, Some("Fn Layer"))
}
/// The modifier only narrows a gyro that is on already. The same tilt is done before and under it, to see the difference.
fn held_gyro_cursor(hand: &Hand) -> Recipe {
    let label = hand.left();
    let script = Script::default();
    let script = match hand.feels {
        true => script
            .enter("Tap the right stick, touch it again", "the gyro is on")
            .tap_touch(RIGHT_STICK),
        false => script
            .enter(format!("Tap {} together", hand.both()), "Gyro is on")
            .tap_both([hand.left, hand.right]),
    };
    // The held gyro of a thumb waits for no button, and the mode's does in hold gyro.
    let waits = hand.aim.filter(|_| !hand.feels);
    let script = match waits {
        Some(button) => script
            .wait(320)
            .enter(format!("Hold {}", names::control(button)), "the gyro moves")
            .down(button),
        None => script,
    };
    let script = script
        .wait(320)
        .enter("Tilt", "the pointer glides along")
        .waver();
    let script = match waits {
        Some(button) => script.up(button),
        None => script,
    };
    let script = script
        .wait(60)
        .enter(
            format!("Hold {label}"),
            "Mod 0, and a moment later Held Gyro Cursor",
        )
        .down(hand.left)
        .wait(400)
        .using("Same tilt again", "now the pointer goes in steps")
        .waver()
        .wait(120)
        .leave("Push both sticks out", "Held Gyro Cursor ends, Mod 0 stays")
        .both_sticks()
        .wait(250);
    let script = script
        .leave(format!("Let go of {label}"), "Mod 0 ends")
        .up(hand.left)
        .wait(300);
    let script = match hand.feels {
        true => script,
        false => gyro_off(script, hand),
    };
    script.done("Held Gyro Cursor", Held, Some("Held Gyro Cursor"))
}
fn gyro_off(script: Script, hand: &Hand) -> Script {
    let script = script.leave(
        format!("Tap {} together", hand.both()),
        "Gyro ends too: back to Base",
    );
    script.tap_both([hand.left, hand.right]).wait(300)
}
fn held_gyro() -> Recipe {
    let script = Script::default()
        .enter("Tap the right stick, touch it again", "the gyro is on")
        .tap_touch(RIGHT_STICK)
        .wait(260)
        .using("Tilt", "the pointer follows at once")
        .swing()
        .wait(120);
    script
        .leave("Lift the thumb", "the gyro is off")
        .lift(RIGHT_STICK, [0.; 2])
        .done("Held Gyro", Held, Some("Held Gyro"))
}
fn gyro(hand: &Hand) -> Recipe {
    let tap = format!("Tap {} together", hand.both());
    let sides = [hand.left, hand.right];
    let script = Script::default()
        .enter(tap.clone(), "Gyro is on and stays on")
        .tap_both(sides)
        .wait(420);
    let script = hand.aims(script, "the pointer follows at once").swing();
    let script = hand.eases(script).rest(hand.feels).wait(200);
    script
        .leave(format!("{tap} again"), "back to Base")
        .tap_both(sides)
        .wait(300)
        .done("Gyro", Stateful, Some("Gyro"))
}
fn gyro_cursor(hand: &Hand) -> Recipe {
    let script = Script::default()
        .enter("Hold Select, click R3", "Gyro Cursor is coming")
        .menu_click(SELECT, R3)
        .enter("Let go", "it is on, over Gyro")
        .up(SELECT)
        .wait(420);
    let script = hand.aims(script, "the pointer goes in steps").waver();
    let script = hand.eases(script).wait(120);
    let script = script
        .leave("Push both sticks out", "Gyro Cursor ends, Gyro stays")
        .both_sticks()
        .wait(420);
    gyro_off(script, hand).done("Gyro Cursor", Stateful, Some("Gyro Cursor"))
}
/// The stateful layers that a menu button and a stick click bring: the same again ends them.
fn menu_mode(stick: &str) -> Script {
    let click = names::control(stick);
    Script::default()
        .enter(format!("Hold Start, click {click}"), "it is coming")
        .menu_click(START, stick)
        .enter("Let go", "it is on and stays on")
        .up(START)
        .wait(420)
}
fn leave_menu_mode(script: Script, stick: &str) -> Script {
    let click = names::control(stick);
    script
        .leave(format!("Hold Start, click {click} again"), "on the way out")
        .menu_click(START, stick)
        .leave("Let go", "back to Base")
        .up(START)
        .wait(300)
}
fn steering() -> Recipe {
    let script = menu_mode(L3)
        .using("Lean the left stick", "it steers with A and D")
        .slide(LEFT_STICK, 60, |along| [(along * 2. * PI).sin() * 0.95, 0.])
        .lift(LEFT_STICK, [0.; 2])
        .wait(300);
    script
        .leave("Push left stick fully up or down", "back to Base")
        .slide(LEFT_STICK, 9, |along| [0., -along])
        .wait(220)
        .lift(LEFT_STICK, [0.; 2])
        .wait(300)
        .done("Steering", Stateful, Some("Steering"))
}
fn gamepad() -> Recipe {
    let script = menu_mode(R3)
        .using("Press A", "the A of an Xbox controller")
        .tap(A)
        .wait(300);
    leave_menu_mode(script, R3).done("Gamepad", Stateful, Some("Gamepad"))
}
fn menu() -> Recipe {
    let script = Script::default()
        .enter("Hold Select and Start", "Menu comes after a moment")
        .down(SELECT)
        .wait(40)
        .down(START)
        .wait(300)
        .enter("Let go", "it stays on")
        .up(START)
        .wait(30)
        .up(SELECT)
        .wait(300);
    let script = script
        .using("D-pad down, then A", "arrow keys and Enter")
        .tap(DOWN)
        .wait(100)
        .tap(A)
        .wait(250);
    script
        .leave("Push both sticks out", "back to Base")
        .both_sticks()
        .wait(300)
        .done("Menu", Stateful, Some("Menu"))
}
fn tap(hand: &Hand) -> Recipe {
    Script::default()
        .enter(format!("Tap {}", hand.left()), "Mod 0 for a moment")
        .tap(hand.left)
        .using("Wait", "the tap counts: one step of scrolling")
        .wait(300)
        .done("Tap a modifier", Motion, None)
}
fn tap_then_hold(hand: &Hand) -> Recipe {
    let label = hand.left();
    Script::default()
        .enter(format!("Tap {label}"), "a moment to press again")
        .tap(hand.left)
        .wait(80)
        .enter("Press it again and hold", "the second press counts")
        .down(hand.left)
        .wait(60)
        .using("Keep holding", "it scrolls on and on")
        .wait(260)
        .leave(format!("Let go of {label}"), "the scrolling stops")
        .up(hand.left)
        .done("Tap, then hold", Motion, Some("Scroll Down"))
}
fn circle() -> Recipe {
    let round = |along: f64| {
        let angle = along * 2.2 * PI - PI / 2.;
        [0.85 * angle.cos(), 0.85 * angle.sin()]
    };
    Script::default()
        .enter("Tap the right pad", "a moment to touch again")
        .tap_touch_once(RIGHT_PAD)
        .enter("Touch its top", "the pad is a wheel now")
        .touch(RIGHT_PAD, round(0.))
        .wait(140)
        .using("Go round", "it scrolls")
        .slide(RIGHT_PAD, 58, round)
        .leave("Lift the thumb", "it is the mouse again")
        .lift(RIGHT_PAD, round(1.))
        .done("Circle to scroll", Motion, Some("Circular Scroll"))
}
fn swipe(pad: &str, name: &str) -> Recipe {
    let stroke = |script: Script, way: [f64; 2]| {
        let slid = script.slide(pad, 8, |along| way.map(|v| v * along * 0.9));
        slid.lift(pad, [0.; 2]).wait(250)
    };
    let script = Script::default().enter(format!("Swipe the {name} right"), "one key");
    let script = stroke(script, [1., 0.]).using("Swipe it up", "another key");
    stroke(script, [0., -1.]).done("Swipe for keys", Motion, None)
}
