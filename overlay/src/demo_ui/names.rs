//! What a person calls each control, and which computer key plays it.
use eframe::egui::Key;

/// A control's short name, as printed on the controllers and used in the layout's titles.
pub(super) fn control_name(control: &str) -> String {
    let (source, input) = control.split_once('/').unwrap_or((control, ""));
    let short = match input {
        "left_bumper" => "L1",
        "right_bumper" => "R1",
        "button_menu" => "Select",
        "button_escape" => "Start",
        "button_capture" => "Mute",
        "button_back_left_upper" => "L4",
        "button_back_left" => "L5",
        "button_back_right_upper" => "R4",
        "button_back_right" => "R5",
        "button_a" => "A",
        "button_b" => "B",
        "button_x" => "X",
        "button_y" => "Y",
        "left_trackpad_touch" => "Left pad sensor",
        "right_trackpad_touch" => "Right pad sensor",
        "left_trackpad_click" => "Left half click",
        "right_trackpad_click" => "Right half click",
        _ => "",
    };
    if !short.is_empty() {
        return short.into();
    }
    let owner = match source {
        "joystick" => "LS",
        "right_joystick" => "RS",
        "left_trackpad" => "Left pad",
        "right_trackpad" => "Right pad",
        "center_trackpad" => "Touchpad",
        "left_trigger" => "L2",
        "right_trigger" => "R2",
        "dpad" => "D-pad",
        "gyro" => "Gyro",
        _ => "",
    };
    let part = match input {
        "dpad_north" => "up",
        "dpad_south" => "down",
        "dpad_west" => "left",
        "dpad_east" => "right",
        "edge" if source.ends_with("_trigger") => "",
        "scroll_clockwise" => "↓ turn",
        "scroll_counter_clockwise" => "↑ turn",
        "click" if source.ends_with("_trigger") => "full pull",
        other => other,
    };
    format!("{owner} {part}")
        .replace('_', " ")
        .trim()
        .to_owned()
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Play {
    Button(&'static str),
    /// Push a stick this way while the key is down.
    Tilt(&'static str, [f64; 2]),
}
const LEFT: &str = "joystick";
const RIGHT: &str = "right_joystick";
/// Two hands on a keyboard sit roughly where they would on the controller.
const KEYS: [(Key, &str, Play); 31] = [
    (Key::Num1, "1", Play::Button("left_trigger/edge")),
    (Key::Q, "Q", Play::Button("switch/left_bumper")),
    (Key::Num0, "0", Play::Button("right_trigger/edge")),
    (Key::P, "P", Play::Button("switch/right_bumper")),
    (Key::W, "W", Play::Tilt(LEFT, [0., -1.])),
    (Key::A, "A", Play::Tilt(LEFT, [-1., 0.])),
    (Key::S, "S", Play::Tilt(LEFT, [0., 1.])),
    (Key::D, "D", Play::Tilt(LEFT, [1., 0.])),
    (Key::Z, "Z", Play::Button("joystick/touch")),
    (Key::X, "X", Play::Button("joystick/click")),
    (Key::ArrowUp, "↑", Play::Tilt(RIGHT, [0., -1.])),
    (Key::ArrowLeft, "←", Play::Tilt(RIGHT, [-1., 0.])),
    (Key::ArrowDown, "↓", Play::Tilt(RIGHT, [0., 1.])),
    (Key::ArrowRight, "→", Play::Tilt(RIGHT, [1., 0.])),
    (Key::M, "M", Play::Button("right_joystick/touch")),
    (Key::Comma, ",", Play::Button("right_joystick/click")),
    (Key::T, "T", Play::Button("dpad/dpad_north")),
    (Key::F, "F", Play::Button("dpad/dpad_west")),
    (Key::G, "G", Play::Button("dpad/dpad_south")),
    (Key::H, "H", Play::Button("dpad/dpad_east")),
    (Key::I, "I", Play::Button("button_diamond/button_y")),
    (Key::J, "J", Play::Button("button_diamond/button_x")),
    (Key::K, "K", Play::Button("button_diamond/button_a")),
    (Key::L, "L", Play::Button("button_diamond/button_b")),
    (Key::V, "V", Play::Button("switch/button_menu")),
    (Key::N, "N", Play::Button("switch/button_escape")),
    (
        Key::Num3,
        "3",
        Play::Button("switch/button_back_left_upper"),
    ),
    (Key::Num4, "4", Play::Button("switch/button_back_left")),
    (
        Key::Num7,
        "7",
        Play::Button("switch/button_back_right_upper"),
    ),
    (Key::Num8, "8", Play::Button("switch/button_back_right")),
    (Key::Num5, "5", Play::Button("switch/button_capture")),
];
pub(super) fn played_by(key: Key) -> Option<Play> {
    KEYS.iter().find(|k| k.0 == key).map(|k| k.2)
}
pub(super) fn key_for(control: &str) -> Option<&'static str> {
    KEYS.iter()
        .find(|k| matches!(k.2, Play::Button(name) if name == control))
        .map(|k| k.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::Layout;

    #[test]
    fn every_key_plays_a_real_control_and_no_two_share_one() {
        let controls: std::collections::BTreeSet<_> = Layout::catalog()
            .unwrap()
            .iter()
            .flat_map(|l| l.controls())
            .collect();
        for (index, (key, _, play)) in KEYS.iter().enumerate() {
            if let Play::Button(control) = play {
                assert!(controls.contains(*control), "{control}");
                assert!(!control_name(control).is_empty());
            }
            assert!(!KEYS[..index].iter().any(|k| k.0 == *key || k.2 == *play));
        }
    }
    #[test]
    fn names_are_the_ones_on_the_controller() {
        for (control, name) in [
            ("switch/left_bumper", "L1"),
            ("left_trigger/edge", "L2"),
            ("right_joystick/click", "RS click"),
            ("left_trackpad/dpad_north", "Left pad up"),
            ("right_trackpad", "Right pad"),
        ] {
            assert_eq!(control_name(control), name);
        }
    }
}
