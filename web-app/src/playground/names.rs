//! What a person calls each control, layer and output.
use crate::demo::presentation::{friendly, layer_label};

/// A control's short name, as printed on the controllers and used in the layout's titles.
pub(super) fn control(control: &str) -> String {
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
        "left_trackpad_touch" => "Left pad",
        "right_trackpad_touch" => "Right pad",
        "left_click" | "right_click" => "Touchpad press",
        "click" if source == "joystick" => "L3",
        "click" if source == "right_joystick" => "R3",
        _ => "",
    };
    if !short.is_empty() {
        return short.into();
    }
    let owner = match source {
        "joystick" => "Left stick",
        "right_joystick" => "Right stick",
        "left_trackpad" => "Left pad",
        "right_trackpad" => "Right pad",
        "center_trackpad" => "Touchpad",
        "left_trigger" => "L2",
        "right_trigger" => "R2",
        "dpad" => "D-pad",
        "gyro" => "Gyro",
        other => other,
    };
    let part = match input {
        "dpad_north" => "up",
        "dpad_south" => "down",
        "dpad_west" => "left",
        "dpad_east" => "right",
        "touch" => "touch",
        "edge" if source.ends_with("_trigger") => "",
        "edge" => "edge",
        "scroll_clockwise" => "turn right",
        "scroll_counterclockwise" => "turn left",
        "click" if source.ends_with("_trigger") => "full pull",
        "click" => "press",
        other => other,
    };
    format!("{owner} {part}")
        .replace('_', " ")
        .trim()
        .to_owned()
}
/// Some controls only repeat what another says: a touch as a switch, the edge of a stick or a pad.
pub(super) fn echo(control: &str) -> bool {
    let (source, input) = control.split_once('/').unwrap_or((control, ""));
    match source {
        "switch" => input.ends_with("_touch"),
        _ => input == "edge" && !source.ends_with("_trigger"),
    }
}
/// Steam has the half of the Edge's touchpad that is under a press as an input of its own. To a hand it is the press.
pub(super) fn half(control: &str) -> bool {
    matches!(control, "switch/left_click" | "switch/right_click")
}
/// The control on the drawing that this one is.
pub(super) fn drawn(control: &str) -> &str {
    match half(control) {
        true => "center_trackpad/click",
        false => control,
    }
}
/// A control pressed or let go, as someone watching the hand would say it.
pub(super) fn moved(id: &str, down: bool) -> String {
    if let Some(on) = thumb_on(id, down) {
        return on;
    }
    let pad = id.strip_suffix("/click");
    let name = match pad.filter(|source| source.ends_with("trackpad")) {
        Some(source) if down => control(source),
        _ => control(id),
    };
    match down {
        true if id.contains("/dpad_") && !id.starts_with("dpad/") => name,
        true => format!("{name} pressed"),
        false => format!("{name} let go"),
    }
}
/// A touch has no press to name: it is a thumb on or off something.
pub(super) fn thumb_on(id: &str, down: bool) -> Option<String> {
    let source = id.strip_suffix("/touch")?;
    let place = control(source).to_lowercase();
    let on = if down { "on" } else { "off" };
    Some(format!("Thumb {on} the {place}"))
}
/// An outcome in full words and what kind of thing it is.
pub(super) fn output(id: &str) -> (String, &'static str) {
    if let Some((first, rest)) = id.split_once(" + ") {
        let (first, kind) = output(first);
        return (format!("{first} + {}", output(rest).0), kind);
    }
    if let Some(mode) = id.strip_prefix("mode ") {
        return (mode.into(), "mode");
    }
    if let Some(name) = id.strip_prefix("xinput_button ") {
        let text = match name {
            "SELECT" => "View".into(),
            "START" => "Menu".into(),
            _ => friendly(id).trim_start_matches("Pad ").to_owned(),
        };
        return (text, "pad");
    }
    let analog = match id {
        "pointer" => return ("Pointer".into(), "pointer"),
        "stick 0" => "Left stick",
        "stick 1" => "Right stick",
        "trigger 1" => "Left trigger",
        "trigger 2" => "Right trigger",
        _ => "",
    };
    if !analog.is_empty() {
        return (analog.into(), "axis");
    }
    let kind = match id {
        "Fn Layer" | "Menu" => "layer",
        _ if id.starts_with("Modifier ") => "layer",
        _ if id.starts_with("mouse_wheel") => "wheel",
        _ if id.starts_with("mouse_button") => "mouse",
        _ => "key",
    };
    (friendly(id), kind)
}
/// The same in as few letters as a keycap has room for.
pub(super) fn cap(id: &str, text: &str) -> String {
    match id {
        "ESCAPE" => "Esc",
        "BACKSPACE" => "Bksp",
        "DELETE" => "Del",
        "INSERT" => "Ins",
        "PAGE_UP" => "PgUp",
        "PAGE_DOWN" => "PgDn",
        "CAPSLOCK" => "Caps",
        "NUM_LOCK" => "Num",
        "RIGHT_SHIFT" => "R Shift",
        "RIGHT_CONTROL" => "R Ctrl",
        "RIGHT_ALT" => "R Alt",
        "mouse_button MIDDLE" => "Middle",
        "mouse_button FORWARD" => "Fwd",
        "mouse_wheel SCROLL_UP" => "Scroll \u{2191}",
        "mouse_wheel SCROLL_DOWN" => "Scroll \u{2193}",
        "pointer" => "Mouse",
        "stick 0" => "L stick",
        "stick 1" => "R stick",
        "trigger 1" => "LT",
        "trigger 2" => "RT",
        "mode Gyro Cursor" => "Cursor",
        _ => text,
    }
    .into()
}
/// The kind of layer a title is, which decides the colour it is drawn in. No two layers have the same, but for a layer that
/// is there twice, for the left and the right. A gesture's helper layers, such as the cover over a tap, are its button's, or
/// belong to the layer that a double tap on their stick or pad brings.
pub(super) fn family(title: &str) -> &'static str {
    let (owner, name) = title.rsplit_once(": ").unwrap_or(("", title));
    let owner = owner.rsplit(" | ").next().unwrap_or(owner);
    match name {
        "Base" => "base",
        "Modifier 0" => "mod0",
        "Modifier 1" => "mod1",
        "Modifier 2" => "mod2",
        "Fn Layer" => "fn",
        "Gyro" => "gyro",
        "Held Gyro" => "thumb",
        "Gyro Cursor" => "cursor",
        "Held Gyro Cursor" => "temp",
        "Circular Scroll" => "circle",
        "Arrow Keys" => "arrow",
        "Mouse Buttons" => "mouse",
        "Middle Click" => "middle",
        "Menu" => "menu",
        "Gamepad" => "gamepad",
        _ if title.starts_with("Steering") => "steering",
        _ if owner.starts_with("Menu") => "fn",
        _ if matches!(owner, "L1" | "L2") => "mod0",
        _ if matches!(owner, "R1" | "R2") => "mod1",
        _ if matches!(owner, "L1&R1" | "L2&R2") => "mod2",
        _ if matches!(owner, "LST" | "RST") => "thumb",
        _ if owner == "RTP" && matches!(name, "Entry Point" | "Double Tap" | "Tap Cover") => {
            "circle"
        }
        _ => "other",
    }
}
/// What holding a chip's buttons or doing its gesture brings, by the same names as the colours.
pub(super) fn named(goal: &str) -> Option<&'static str> {
    Some(match goal {
        "mod0" => "Modifier 0",
        "mod1" => "Modifier 1",
        "mod2" => "Modifier 2",
        "fn" => "Fn Layer",
        "temp" => "Held Gyro Cursor",
        "thumb" => "Held Gyro",
        "circle" => "Circular Scroll",
        "arrow" => "Arrow Keys",
        "mouse" => "Mouse Buttons",
        "middle" => "Middle Click",
        "gyro" => "Gyro",
        "steering" => "Steering",
        "cursor" => "Gyro Cursor",
        "gamepad" => "Gamepad",
        "menu" => "Menu",
        _ => return None,
    })
}
/// A layer's own name and the button it belongs to: `L1: Tap Cover` is Tap Cover, of L1.
pub(super) fn layer(title: &str) -> (String, String) {
    let (owner, _) = title.rsplit_once(": ").unwrap_or(("", title));
    let owner = owner.rsplit(" | ").next().unwrap_or(owner);
    let owner = owner
        .replace("Menu Left", "Select")
        .replace("Menu Right", "Start");
    let owner = owner
        .replace("Menu Buttons", "Select + Start")
        .replace(['&', '!'], " + ");
    let owner = owner
        .replace("LTP", "Left pad")
        .replace("RTP", "Right pad")
        .replace("CTP", "Touchpad")
        .replace("LST", "Left stick")
        .replace("RST", "Right stick");
    (layer_label(title), owner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::presentation::Role;

    #[test]
    fn names_are_the_ones_on_the_controller() {
        for (id, name) in [
            ("switch/left_bumper", "L1"),
            ("left_trigger/edge", "L2"),
            ("right_joystick/click", "R3"),
            ("left_trackpad/dpad_north", "Left pad up"),
            ("right_trackpad", "Right pad"),
        ] {
            assert_eq!(control(id), name);
        }
        assert_eq!(output("Modifier 0"), ("Mod 0".into(), "layer"));
        assert_eq!(cap("RETURN", "Enter"), "Enter");
        assert_eq!(cap("mouse_wheel SCROLL_UP", "Scroll up"), "Scroll \u{2191}");
        assert_eq!(output("xinput_button SHOULDER_LEFT"), ("LB".into(), "pad"));
        assert_eq!(
            layer("Stateful | Menu Left: Fn Layer"),
            ("Fn".into(), "Select".into())
        );
    }
    #[test]
    fn a_layer_takes_the_colour_of_its_kind_or_its_button() {
        for (title, kind) in [
            ("Base", "base"),
            ("Gyro | L1!R1: Modifier 2", "mod2"),
            ("Steering | LS Up: Modifier 1", "mod1"),
            ("Steering | L1: S Key", "steering"),
            ("L1: Double Tap Cover", "mod0"),
            ("R2: Held Gyro Cursor", "temp"),
            ("LST: Double Tap", "thumb"),
            ("Menu Left!Right: Enter", "fn"),
            ("RTP: Tap Cover", "circle"),
            ("LTP: Arrow Keys", "arrow"),
        ] {
            assert_eq!(family(title), kind, "{title}");
        }
    }
    /// Every layer a player can be told of, in all six layouts: no two have one colour, and none has the colour of the
    /// helpers that belong to nothing.
    #[test]
    fn no_two_layers_share_a_colour() {
        let mut worn = std::collections::BTreeMap::<&str, String>::new();
        for layout in crate::demo::Layout::catalog().unwrap() {
            let shown = layout.layers.iter().map(|l| l.title.as_str());
            for title in shown.filter(|t| matches!(Role::of(t), Role::Place | Role::Feature)) {
                let (colour, name) = (family(title), layer_label(title));
                assert_ne!(colour, "other", "{title}");
                let other = worn.entry(colour).or_insert_with(|| name.clone());
                assert_eq!(*other, name, "both are {colour}");
            }
        }
        assert_eq!(worn.len(), 13, "{worn:?}");
    }
}
