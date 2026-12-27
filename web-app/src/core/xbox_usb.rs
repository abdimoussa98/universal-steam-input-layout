//! What a controller says over USB in the way of an Xbox 360 one, which many others can speak.
//!
//! The layout follows Linux's `xpad360_process_packet` in drivers/input/joystick/xpad.c: 20 bytes, of which the first two
//! are its kind and its length. It says nothing of touch, back buttons or how it moves.
use super::{Control, InputChange, InputFrame};

/// The number that `usb-pad.js` gives these reports. No HID report here has it.
pub const REPORT: u8 = 0xff;
/// Travel that counts as a pull at all, of 255.
const PULLED: u8 = 12;
const BUTTONS: [(Control, u16); 14] = [
    (Control::Up, 0x1),
    (Control::Down, 0x2),
    (Control::Left, 0x4),
    (Control::Right, 0x8),
    (Control::Start, 0x10),
    (Control::Select, 0x20),
    (Control::L3, 0x40),
    (Control::R3, 0x80),
    (Control::L1, 0x100),
    (Control::R1, 0x200),
    (Control::A, 0x1000),
    (Control::B, 0x2000),
    (Control::X, 0x4000),
    (Control::Y, 0x8000),
];

pub fn decode(bytes: &[u8]) -> Option<InputFrame> {
    // Anything else is about its lights and the like.
    let bytes = bytes.strip_prefix(&[0, 20]).filter(|b| b.len() >= 12)?;
    let mut frame = InputFrame::default();
    let buttons = u16::from_le_bytes([bytes[0], bytes[1]]);
    for (control, mask) in BUTTONS {
        InputChange::Button(control, buttons & mask != 0).apply(&mut frame);
    }
    for side in 0..2 {
        let pull = Some(bytes[2 + side]).filter(|pull| *pull >= PULLED);
        let pull = u32::from(pull.unwrap_or(0)) * 1000 / 255;
        InputChange::Trigger(side, pull as u16).apply(&mut frame);
        for axis in 0..2 {
            let at = 4 + side * 4 + axis * 2;
            let value = i32::from(i16::from_le_bytes([bytes[at], bytes[at + 1]]));
            // Up is more there, and down is here.
            let value = value * 1000 / 32767 * [1, -1][axis];
            let value = value.clamp(-1000, 1000) as i16;
            InputChange::StickAxis(side, axis, value).apply(&mut frame);
        }
    }
    Some(frame)
}
#[cfg(test)]
mod tests {
    use super::*;

    fn report(change: &[(usize, u8)]) -> [u8; 20] {
        let mut bytes = [0; 20];
        bytes[1] = 20;
        change.iter().for_each(|(at, value)| bytes[*at] = *value);
        bytes
    }
    fn down(change: &[(usize, u8)]) -> Vec<&'static str> {
        let frame = decode(&report(change)).unwrap();
        let held = Control::ALL.into_iter().filter(|c| frame.down(*c));
        held.map(Control::label).collect()
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn each_button_is_the_one_it_is_on_an_xbox_360_pad() {
        assert_eq!(down(&[]), [""; 0], "at rest");
        let low = ["Up", "Down", "Left", "Right", "Start", "Select", "L3", "R3"];
        let high = ["L1", "R1", "", "", "A", "B", "X", "Y"];
        for (at, names) in [(2, low), (3, high)] {
            for (bit, name) in names.into_iter().enumerate() {
                let want = Some(name).filter(|name| !name.is_empty());
                let seen = down(&[(at, 1 << bit)]);
                assert_eq!(seen, want.into_iter().collect::<Vec<_>>(), "{at} {bit}");
            }
        }
        assert_eq!(down(&[(2, 0x09), (3, 0x10)]), ["A", "Up", "Right"]);
        assert_eq!(down(&[(4, 11), (5, 12)]), ["R2"], "a hair is no pull");
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn sticks_and_triggers_go_as_far_as_they_are_moved() {
        let [low, high] = i16::MAX.to_le_bytes();
        let [least, most] = i16::MIN.to_le_bytes();
        let frame = decode(&report(&[
            (4, 255),
            (5, 128),
            (6, low),
            (7, high),
            (8, low),
            (9, high),
            (10, least),
            (11, most),
            (12, least),
            (13, most),
        ]));
        let frame = frame.unwrap();
        assert_eq!(frame.triggers, [1000, 501]);
        let sticks = [Some([1000, -1000]), Some([-1000, 1000])];
        assert_eq!(frame.stick_positions, sticks, "up is less");
        assert_eq!((frame.touches, frame.back_buttons), Default::default());
        assert!(frame.motion.is_none() && frame.used());
        assert!(!decode(&report(&[])).unwrap().used());
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn what_is_no_input_is_none() {
        for bytes in [&[][..], &[0], &[1, 3, 6], &[0, 20, 0xff], &[8, 0x80]] {
            assert_eq!(decode(bytes), None, "{bytes:?}");
        }
        assert_eq!(decode(&report(&[(0, 1)])), None);
    }
}
