//! Gestures the playground can perform by itself. Each is a script of physical inputs, run by the engine like
//! any other input, so a recipe shows what the layout does and not what this file says it does.
use super::{Input, Layout, session::RecordedInput};
use std::f64::consts::PI;

pub(crate) struct Recipe {
    pub name: &'static str,
    pub how: String,
    pub steps: Vec<RecordedInput>,
    pub end: u64,
}
#[derive(Default)]
struct Script {
    at: u64,
    steps: Vec<RecordedInput>,
}
impl Script {
    fn wait(mut self, ms: u64) -> Self {
        self.at += ms;
        self
    }
    fn input(mut self, input: Input) -> Self {
        self.steps.push(RecordedInput { at: self.at, input });
        self
    }
    fn down(self, control: &str) -> Self {
        self.input(Input::control(control, true))
    }
    fn up(self, control: &str) -> Self {
        self.input(Input::control(control, false))
    }
    fn tap(self, control: &str) -> Self {
        self.down(control).wait(70).up(control)
    }
    fn surface(self, source: &str, position: [f64; 2], touching: bool) -> Self {
        self.input(Input::Surface {
            source: source.into(),
            position,
            touching,
            click: false,
        })
    }
    /// Tilt the controller round in a small circle.
    fn sway(mut self) -> Self {
        for step in 0..40 {
            let turn = f64::from(step) / 40. * 2. * PI;
            let degrees = [turn.sin() * 0.75, turn.cos() * 0.9, 0.];
            let motion = Input::Motion {
                degrees,
                duration_ms: 12,
            };
            self = self.input(motion).wait(12);
        }
        self
    }
    fn done(self, name: &'static str, how: String) -> Recipe {
        Recipe {
            name,
            how,
            end: self.at + 300,
            steps: self.steps,
        }
    }
}
const A: &str = "button_diamond/button_a";
const SELECT: &str = "switch/button_menu";
const START: &str = "switch/button_escape";
const L3: &str = "joystick/click";
const R3: &str = "right_joystick/click";
const DOWN: &str = "dpad/dpad_south";
const THUMB: &str = "right_joystick/touch";

/// It begins at once: played slowly, a wait before the first press is seconds in which nothing happens.
fn script() -> Script {
    Script::default()
}
/// Hold a menu button, click a stick, let go of the stick and then the menu button.
fn menu_click(menu: &str, click: &str) -> Script {
    script()
        .down(menu)
        .wait(230)
        .tap(click)
        .wait(80)
        .up(menu)
        .wait(200)
}
fn cursor_gyro(touch: bool) -> Recipe {
    let mut script = menu_click(SELECT, R3);
    if touch {
        script = script.down(THUMB).wait(120);
    }
    script = script.sway();
    if touch {
        script = script.up(THUMB);
    }
    let last = if touch { ", then touch RS" } else { "" };
    let how = format!("Hold Select, click R3, let go of both{last}");
    script.done("Cursor Gyro", how)
}
fn thumb_gyro() -> Recipe {
    let script = script().tap(THUMB).wait(60).down(THUMB).wait(100).sway();
    script.up(THUMB).done(
        "Thumb gyro",
        "Tap the right stick with your thumb, then rest it there and tilt".into(),
    )
}
fn circle_scroll() -> Recipe {
    let pad = "right_trackpad";
    let mut script = script()
        .surface(pad, [0.; 2], true)
        .wait(60)
        .surface(pad, [0.; 2], false)
        .wait(60);
    for step in 0..=44 {
        let angle = f64::from(step) * PI / 20. - PI / 2.;
        let position = [0.85 * angle.cos(), 0.85 * angle.sin()];
        script = script.surface(pad, position, true).wait(16);
    }
    let how = "Tap the right pad, touch its top, then circle".into();
    let last = [0.85, 0.];
    script
        .surface(pad, last, false)
        .done("Circle to scroll", how)
}
fn swipe(pad: &str, name: &str) -> Recipe {
    let mut script = script();
    for direction in [[1., 0.], [0., -1.]] {
        for step in 0..=8 {
            let reach = f64::from(step) / 8. * 0.9;
            let position = direction.map(|v: f64| v * reach);
            script = script.surface(pad, position, true).wait(12);
        }
        script = script.surface(pad, [0.; 2], false).wait(250);
    }
    let how = format!("Flick across the {name} and lift");
    script.done("Swipe for keys", how)
}
fn steering() -> Recipe {
    let mut script = menu_click(START, L3);
    for step in 0..=60 {
        let x = (f64::from(step) / 60. * 2. * PI).sin() * 0.95;
        script = script.surface("joystick", [x, 0.], true).wait(12);
    }
    script.surface("joystick", [0.; 2], false).done(
        "Steering",
        "Hold Start, click L3, let go of both, then steer".into(),
    )
}

fn gamepad() -> Recipe {
    menu_click(START, R3).tap(A).wait(100).done(
        "Gamepad",
        "Hold Start, click R3, let go of both, then press A".into(),
    )
}
fn menu_keys() -> Recipe {
    script()
        .down(SELECT)
        .wait(40)
        .down(START)
        .wait(260)
        .up(START)
        .wait(30)
        .up(SELECT)
        .wait(120)
        .tap(DOWN)
        .wait(100)
        .tap(A)
        .wait(100)
        .done(
            "Menu Keys",
            "Hold Select and Start together, then use the D-pad and A".into(),
        )
}

impl Layout {
    pub(crate) fn recipes(&self) -> Vec<Recipe> {
        let edge = self.controller == "dse";
        let (left, right, l, r) = if self.variant == "alternative" {
            ("left_trigger/edge", "right_trigger/edge", "L2", "R2")
        } else {
            ("switch/left_bumper", "switch/right_bumper", "L1", "R1")
        };
        let mut found = vec![
            script().tap(left).wait(150).done(
                "Tap a modifier",
                format!("Tap {l} and let its window close"),
            ),
            script()
                .down(left)
                .wait(350)
                .tap(A)
                .wait(120)
                .up(left)
                .done("Modifier + button", format!("Hold {l}, then press A")),
            script()
                .down(left)
                .wait(60)
                .down(right)
                .wait(350)
                .tap(A)
                .wait(120)
                .up(right)
                .wait(40)
                .up(left)
                .done("Both modifiers", format!("Hold {l} then {r}, and press A")),
            script()
                .tap(left)
                .wait(80)
                .down(left)
                .wait(500)
                .up(left)
                .done(
                    "Tap, then hold",
                    format!("Tap {l} and press it again before the window closes"),
                ),
            cursor_gyro(!edge),
            steering(),
            gamepad(),
            menu_keys(),
        ];
        if edge {
            found.push(swipe("center_trackpad", "touchpad"));
        } else {
            found.push(thumb_gyro());
            found.push(circle_scroll());
            found.push(swipe("left_trackpad", "left pad"));
        }
        found
    }
}
