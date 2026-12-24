//! Read-only presentation of the executed layout graph. Never schedules input.
#[cfg(test)]
mod inheritance_tests;
mod lifecycle;
#[cfg(any(feature = "web", test))]
mod pads;
#[cfg(test)]
mod tests;

use super::{Engine, Entry, Layout, Operation};
pub(crate) use lifecycle::Presentation;
#[cfg(any(feature = "web", test))]
pub(crate) use lifecycle::{Lifecycle, LifecyclePhase};
use std::sync::Arc;

pub(crate) fn friendly(value: &str) -> String {
    match value {
        "mouse_button LEFT" => "Left click",
        "mouse_button RIGHT" => "Right click",
        "mouse_button MIDDLE" => "Middle click",
        "mouse_button BACK" => "Back",
        "mouse_button FORWARD" => "Forward",
        "mouse_wheel SCROLL_UP" | "SCROLL_UP" => "Scroll up",
        "mouse_wheel SCROLL_DOWN" | "SCROLL_DOWN" => "Scroll down",
        "LEFT_SHIFT" => "Shift",
        "LEFT_CONTROL" => "Ctrl",
        "LEFT_ALT" => "Alt",
        "LEFT_WINDOWS" => "Win",
        "ESCAPE" => "Escape",
        "RETURN" => "Enter",
        "BACKSPACE" => "Backspace",
        "END" => "End",
        "HOME" => "Home",
        "PAGE_UP" => "Page up",
        "PAGE_DOWN" => "Page down",
        "NUM_LOCK" => "Num Lock",
        "RIGHT_SHIFT" => "Right Shift",
        "RIGHT_CONTROL" => "Right Ctrl",
        "RIGHT_ALT" => "Right Alt",
        "BACK_TICK" => "`",
        "BACKSLASH" => "\\",
        "FORWARD_SLASH" => "/",
        "LEFT_BRACKET" => "[",
        "RIGHT_BRACKET" => "]",
        "SEMICOLON" => ";",
        "SINGLE_QUOTE" => "'",
        "COMMA" => ",",
        "PERIOD" => ".",
        "xinput_button SHOULDER_LEFT" => "Pad LB",
        "xinput_button SHOULDER_RIGHT" => "Pad RB",
        "xinput_button JOYSTICK_LEFT" => "Pad L3",
        "xinput_button JOYSTICK_RIGHT" => "Pad R3",
        "xinput_button DPAD_UP" => "Pad ↑",
        "xinput_button DPAD_DOWN" => "Pad ↓",
        "xinput_button DPAD_LEFT" => "Pad ←",
        "xinput_button DPAD_RIGHT" => "Pad →",
        "xinput_button START" => "Pad Start",
        "xinput_button SELECT" => "Pad Select",
        "CAPSLOCK" => "Caps Lock",
        "TAB" => "Tab",
        "SPACE" => "Space",
        "EQUALS" => "=",
        "DASH" => "−",
        "DELETE" => "Delete",
        "INSERT" => "Insert",
        "Fn Layer" => "Fn",
        "Temp Cursor Gyro" => "Cursor gyro",
        "UP_ARROW" => "↑",
        "DOWN_ARROW" => "↓",
        "LEFT_ARROW" => "←",
        "RIGHT_ARROW" => "→",
        other => other,
    }
    .replace("xinput_button ", "Pad ")
    .replace("Modifier ", "Mod ")
}
pub(crate) fn layer_label(title: &str) -> String {
    friendly(title.rsplit_once(": ").map_or(title, |(_, name)| name))
}
impl Layout {
    fn entries(&self, layer: usize) -> impl Iterator<Item = (String, &Arc<Entry>)> {
        self.layers[layer].sources.iter().flat_map(|(source, gid)| {
            self.groups[*gid]
                .inputs
                .iter()
                .flat_map(move |(name, entries)| {
                    entries.iter().map(move |e| (format!("{source}/{name}"), e))
                })
        })
    }
}
