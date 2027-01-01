//! Every scene there is for a layout, in the order the page lists them.
use super::{
    Kind::{Held, Stateful},
    Layout, Recipe,
    motion::{circle, tap, tap_then_hold},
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

/// What the scenes need to know of a controller: its modifiers, and whether its sticks feel a thumb.
struct Hand {
    left: &'static str,
    right: &'static str,
    feels: bool,
    /// What hold gyro waits for beside the thumb. Always gyro waits for no button.
    aim: Option<&'static str>,
}
impl Hand {
    fn for_layout(layout: &Layout) -> Self {
        let [left, right] = modifiers(layout);
        Self {
            left,
            right,
            feels: layout.controls().contains(THUMB),
            aim: layout.holds_gyro().then(|| aim_button(layout)),
        }
    }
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
            let act = if self.feels {
                "Rest a thumb on either stick and tilt"
            } else {
                "Tilt"
            };
            return script.using(act, result).aim(self.feels);
        };
        let thumb = match self.feels {
            true => "Rest a thumb on the right stick, hold",
            false => "Hold",
        };
        let act = format!("{thumb} {}", names::control(button));
        let script = script.using(act, "Gyro aiming is on.").aim(self.feels);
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
    let hand = Hand::for_layout(layout);
    let Hand {
        left, right, feels, ..
    } = hand;
    let dual = super::pads::dual(layout);
    let mut scenes = vec![
        modifier(&hand, "Mod 0", "Modifier 0", left),
        modifier(&hand, "Mod 1", "Modifier 1", right),
        both_modifiers(left, right, "Mod 0"),
        function(SELECT),
    ];
    if feels {
        scenes.push(held_gyro(RIGHT_STICK, "Right stick"));
    }
    scenes.extend([
        held_gyro_cursor(&hand, left, "Mod 0"),
        gyro(&hand),
        gyro_cursor(&hand),
        steering(),
        gamepad(START, R3),
        menu(SELECT, START),
        tap(left, "Down"),
        tap_then_hold(left, "Scroll Down"),
    ]);
    if dual {
        scenes.push(circle("Top", -1.));
        scenes.push(super::pads::swipe("left_trackpad", 0));
    } else if layout.has("center_trackpad") {
        scenes.push(super::pads::swipe("center_trackpad", 0));
    }
    let mut more = vec![
        both_modifiers(right, left, "Mod 1"),
        function(START),
        held_gyro_cursor(&hand, right, "Mod 1"),
        gamepad(SELECT, L3),
        tap(right, "Up"),
        tap_then_hold(right, "Scroll Up"),
    ];
    if layout.controls().contains("joystick/touch") {
        let left_hold = held_gyro(LEFT_STICK, "Left stick");
        if feels {
            more.push(left_hold);
        } else {
            scenes.push(left_hold);
        }
    }
    if dual {
        more.push(circle("Bottom", 1.));
    }
    for mut route in more {
        route.alternate = true;
        scenes.push(route);
    }
    let mut reverse = menu(START, SELECT);
    reverse.alternate = true;
    scenes.push(reverse);
    scenes.extend(super::motion::keys());
    super::pads::append(&mut scenes, layout, dual);
    scenes
}
fn modifier(hand: &Hand, name: &'static str, layer: &'static str, button: &str) -> Recipe {
    let label = if button == hand.left {
        hand.left()
    } else {
        hand.right()
    };
    let script = Script::default()
        .enter(format!("Hold {label}"), &format!("{name} is active."))
        .down(button)
        .wait(350)
        .using("Press A", &format!("The button uses its {name} binding."))
        .tap(A)
        .wait(180);
    script
        .leave(format!("Let go of {label}"), "Back to Base.")
        .up(button)
        .done(name, Held, Some(layer))
}
fn both_modifiers(first: &str, second: &str, layer: &str) -> Recipe {
    let label = names::control(first);
    let other = names::control(second);
    Script::default()
        .enter(format!("Hold {label}"), &format!("{layer} is active."))
        .down(first)
        .wait(120)
        .enter(format!("Add {other} and hold both"), "Mod 2 takes over.")
        .down(second)
        .wait(350)
        .using("Press A", "The layout sends M.")
        .tap(A)
        .wait(180)
        .leave(
            format!("Release {other}"),
            &format!("{layer} stays active."),
        )
        .up(second)
        .wait(180)
        .leave(format!("Release {label}"), "Back to Base.")
        .up(first)
        .done("Mod 2", Held, Some("Modifier 2"))
        .option(format!("{label} then {other}"))
}
fn function(menu: &str) -> Recipe {
    let label = names::control(menu);
    Script::default()
        .enter(format!("Hold {label}"), "Fn comes on after a moment.")
        .down(menu)
        .wait(350)
        .using("Press A", "The layout sends F3.")
        .tap(A)
        .wait(180)
        .leave(format!("Release {label}"), "Back to Base.")
        .up(menu)
        .done("Fn", Held, Some("Fn Layer"))
        .option(label)
}
/// The modifier only narrows a gyro that is on already. The same tilt is done before and under it, to see the difference.
fn held_gyro_cursor(hand: &Hand, button: &str, layer: &str) -> Recipe {
    let label = names::control(button);
    let script = Script::default();
    let script = match hand.feels {
        true => script
            .enter(
                "Double-tap the right stick surface",
                "Keep touching to use Held Gyro.",
            )
            .tap_touch(RIGHT_STICK),
        false => script
            .enter(format!("Tap {} together", hand.both()), "Gyro mode is on.")
            .tap_both([hand.left, hand.right]),
    };
    // The held gyro of a thumb waits for no button, and the mode's does in hold gyro.
    let waits = hand.aim.filter(|_| !hand.feels);
    let script = match waits {
        Some(button) => script
            .wait(320)
            .enter(
                format!("Hold {}", names::control(button)),
                "Gyro aiming starts.",
            )
            .down(button),
        None => script,
    };
    let script = script
        .wait(320)
        .enter("Tilt", "Smooth movement with the minimum threshold off.")
        .waver();
    let script = match waits {
        Some(button) => script.up(button),
        None => script,
    };
    let script = script
        .wait(60)
        .enter(
            format!("Hold {label}"),
            &format!("{layer} comes on, then Held Gyro Cursor."),
        )
        .down(button)
        .wait(400)
        .using("Same tilt again", "Held Gyro Cursor moves in steps.")
        .waver()
        .wait(120)
        .leave(
            "Push both sticks out",
            &format!("Held Gyro Cursor ends. {layer} stays."),
        )
        .both_sticks()
        .wait(250);
    let script = script
        .leave(format!("Let go of {label}"), &format!("{layer} ends."))
        .up(button)
        .wait(300);
    let script = match hand.feels {
        true => script,
        false => gyro_off(script, hand),
    };
    script
        .done("Held Gyro Cursor", Held, Some("Held Gyro Cursor"))
        .option(format!("{label} · {layer}"))
}
fn gyro_off(script: Script, hand: &Hand) -> Script {
    let script = script.leave(
        format!("Tap {} together", hand.both()),
        "Gyro ends too. Back to Base.",
    );
    script.tap_both([hand.left, hand.right]).wait(300)
}
fn held_gyro(stick: &str, label: &str) -> Recipe {
    let script = Script::default()
        .enter(
            format!("Double-tap the {} surface", label.to_lowercase()),
            "Stay on the second touch. No click needed.",
        )
        .tap_touch(stick)
        .wait(260)
        .using("Tilt", "Aim by moving the controller.")
        .swing()
        .wait(120);
    script
        .leave("Lift the thumb", "Gyro switches off.")
        .lift(stick, [0.; 2])
        .done("Held Gyro", Held, Some("Held Gyro"))
        .option(label)
}
fn gyro(hand: &Hand) -> Recipe {
    let tap = format!("Tap {} together", hand.both());
    let sides = [hand.left, hand.right];
    let script = Script::default()
        .enter(tap.clone(), "Gyro mode stays on after you let go.")
        .tap_both(sides)
        .wait(420);
    let script = hand
        .aims(script, "Smooth movement with the minimum threshold off.")
        .waver();
    let script = hand.eases(script).rest(hand.feels).wait(200);
    script
        .leave(format!("{tap} again"), "Back to Base.")
        .tap_both(sides)
        .wait(300)
        .done("Gyro", Stateful, Some("Gyro"))
}
fn gyro_cursor(hand: &Hand) -> Recipe {
    let script = menu_mode(SELECT, R3, "Gyro Cursor sits on top of Gyro.");
    let script = hand.aims(script, "Gyro Cursor moves in steps.").waver();
    let script = hand.eases(script).wait(120);
    let script = script
        .leave("Push both sticks out", "Gyro Cursor ends. Gyro stays on.")
        .both_sticks()
        .wait(420);
    let script = hand
        .aims(script, "Repeat the same turn. Gyro now moves smoothly.")
        .waver();
    let script = hand.eases(script).rest(hand.feels).wait(200);
    gyro_off(script, hand).done("Gyro Cursor", Stateful, Some("Gyro Cursor"))
}
fn menu_mode(menu: &str, stick: &str, result: &str) -> Script {
    let (key, click) = (names::control(menu), names::control(stick));
    Script::default()
        .enter(
            format!("Hold {key}, click {click}"),
            &format!("Release {click} while keeping {key} held."),
        )
        .menu_click(menu, stick)
        .enter(format!("Release {key}"), result)
        .up(menu)
        .wait(420)
}
fn steering() -> Recipe {
    let script = menu_mode(START, L3, "Steering stays on after you let go.")
        .using("Lean the left stick", "Steer with A and D.")
        .slide(LEFT_STICK, 60, |along| [(along * 2. * PI).sin() * 0.95, 0.])
        .lift(LEFT_STICK, [0.; 2])
        .wait(300);
    script
        .leave("Push left stick fully up or down", "Back to Base.")
        .slide(LEFT_STICK, 9, |along| [0., -along])
        .wait(220)
        .lift(LEFT_STICK, [0.; 2])
        .wait(300)
        .done("Steering", Stateful, Some("Steering"))
}
fn gamepad(menu: &str, stick: &str) -> Recipe {
    let (key, click) = (names::control(menu), names::control(stick));
    menu_mode(menu, stick, "Gamepad stays on after you let go.")
        .using("Press A", "The game receives the Xbox A button.")
        .tap(A)
        .wait(300)
        .leave(
            format!("Hold {key}, click {click} again"),
            &format!("Release {click} first, just like on the way in."),
        )
        .menu_click(menu, stick)
        .leave(format!("Release {key}"), "You’re back in Base.")
        .up(menu)
        .wait(300)
        .done("Gamepad", Stateful, Some("Gamepad"))
        .option(format!("{key} + {click}"))
}
fn menu(first: &str, second: &str) -> Recipe {
    let (left, right) = (names::control(first), names::control(second));
    let script = Script::default()
        .enter(format!("Hold {left}"), "Keep it down to activate Fn.")
        .down(first)
        .wait(320)
        .enter(
            format!("Add {right} and hold"),
            "Keep both held until Menu turns on.",
        )
        .down(second)
        .wait(300)
        .enter("Let go", "Menu stays on.")
        .up(second)
        .wait(30)
        .up(first)
        .wait(300);
    let script = script
        .using("D-pad down, then A", "The layout sends ↓ and Enter.")
        .tap(DOWN)
        .wait(100)
        .tap(A)
        .wait(250);
    script
        .leave("Push both sticks out", "Back to Base.")
        .both_sticks()
        .wait(300)
        .done("Menu", Stateful, Some("Menu"))
        .option(format!("{left} then {right}"))
}
