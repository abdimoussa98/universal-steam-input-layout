//! Controllers that a browser shows without knowing them, so with their buttons in the order they happen to come in.
//!
//! One is known here: 8BitDo's Ultimate 2C on a cable, plugged in while B is held. By SDL's `SDL_gamepad_db.h` its buttons
//! come in the same order as over Bluetooth, and Chromium's `gamepad_standard_mappings_mac.mm` says which axes a Mac has then.
use super::{Control, InputChange, InputFrame, kind::usb};

const ULTIMATE_2C: (u16, u16) = (0x2dc8, 0x301d);
const BUTTONS: [(Control, usize); 10] = [
    (Control::A, 0),
    (Control::B, 1),
    (Control::X, 3),
    (Control::Y, 4),
    (Control::L1, 6),
    (Control::R1, 7),
    (Control::Select, 10),
    (Control::Start, 11),
    (Control::L3, 13),
    (Control::R3, 14),
];
/// L4 and R4 by their places in `back_buttons`.
const BACK: [(usize, usize); 2] = [(0, 2), (2, 5)];
const PULLS: [(usize, usize); 2] = [(8, 4), (9, 3)];
const STICKS: [[usize; 2]; 2] = [[0, 1], [2, 5]];
/// The D-pad is one axis: eight ways round from up at -1 to 1, and beyond that nothing is pressed.
const HAT: usize = 9;

/// What is pressed, or nothing for one whose order isn't known. An axis that hasn't moved yet reads 0.
pub fn frame(id: &str, buttons: &[bool], axes: &[f64]) -> Option<InputFrame> {
    if usb(id) != Some(ULTIMATE_2C) || buttons.len() < 15 || axes.len() <= HAT {
        return None;
    }
    let mut frame = InputFrame::default();
    for (control, at) in BUTTONS {
        InputChange::Button(control, buttons[at]).apply(&mut frame);
    }
    for (place, at) in BACK {
        frame.back_buttons[place] = Some(buttons[at]);
    }
    for (side, (button, axis)) in PULLS.into_iter().enumerate() {
        let pull = match axes[axis] {
            0. => f64::from(u8::from(buttons[button])),
            pull => (pull + 1.) / 2.,
        };
        let pull = Some(pull).filter(|pull| *pull > 0.05).unwrap_or(0.);
        InputChange::Trigger(side, (pull.min(1.) * 1000.).round() as u16).apply(&mut frame);
    }
    for (side, stick) in STICKS.into_iter().enumerate() {
        for (n, at) in stick.into_iter().enumerate() {
            let value = (axes[at].clamp(-1., 1.) * 1000.).round() as i16;
            InputChange::StickAxis(side, n, value).apply(&mut frame);
        }
    }
    let way = (axes[HAT] + 1.) * 3.5;
    let way = Some(way.round()).filter(|to| (way - to).abs() < 0.2 && (0. ..8.).contains(to));
    let among = |ways: [i8; 3]| way.is_some_and(|to| ways.contains(&(to as i8)));
    for (control, ways) in [
        (Control::Up, [7, 0, 1]),
        (Control::Right, [1, 2, 3]),
        (Control::Down, [3, 4, 5]),
        (Control::Left, [5, 6, 7]),
    ] {
        InputChange::Button(control, among(ways)).apply(&mut frame);
    }
    Some(frame)
}
#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "8BitDo Ultimate 2C (Vendor: 2dc8 Product: 301d)";
    /// Its axes when nobody touches it, once it has said something.
    const REST: [f64; 10] = [0., 0., 0., -1., -1., 0., 0., 0., 0., 1.2857];

    fn read(pressed: &[usize], moved: &[(usize, f64)]) -> InputFrame {
        let buttons: Vec<_> = (0..17).map(|n| pressed.contains(&n)).collect();
        let mut axes = REST;
        moved.iter().for_each(|(at, value)| axes[*at] = *value);
        frame(ID, &buttons, &axes).unwrap()
    }
    fn down(frame: &InputFrame) -> Vec<&'static str> {
        let held = Control::ALL.into_iter().filter(|c| frame.down(*c));
        held.map(Control::label).collect()
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn its_own_order_is_put_right() {
        assert_eq!(down(&read(&[], &[])), [""; 0], "at rest");
        for (at, name) in [
            (0, "A"),
            (1, "B"),
            (3, "X"),
            (4, "Y"),
            (6, "L1"),
            (7, "R1"),
            (10, "Select"),
            (11, "Start"),
            (13, "L3"),
            (14, "R3"),
        ] {
            assert_eq!(down(&read(&[at], &[])), [name], "{at}");
        }
        let back = |at: usize| read(&[at], &[]).back_buttons;
        assert_eq!(back(2), [Some(true), None, Some(false), None], "L4");
        assert_eq!(back(5), [Some(false), None, Some(true), None], "R4");
        assert_eq!(down(&read(&[12], &[])), [""; 0], "its Home button is free");
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn its_d_pad_is_one_axis() {
        let ways: [&[&str]; 8] = [
            &["Up"],
            &["Up", "Right"],
            &["Right"],
            &["Right", "Down"],
            &["Down"],
            &["Down", "Left"],
            &["Left"],
            &["Up", "Left"],
        ];
        for (n, want) in ways.into_iter().enumerate() {
            let hat = n as f64 / 3.5 - 1.;
            assert_eq!(down(&read(&[], &[(HAT, hat)])), want, "{hat}");
        }
        assert_eq!(down(&read(&[], &[(HAT, 0.)])), [""; 0], "not moved yet");
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn its_sticks_and_triggers_are_read_as_far_as_they_go() {
        let moved = read(&[8], &[(0, 1.), (1, -1.), (2, 0.5), (5, 0.25), (4, 0.5)]);
        let sticks = [Some([1000, -1000]), Some([500, 250])];
        assert_eq!(moved.stick_positions, sticks);
        assert_eq!(moved.triggers, [750, 0]);
        let fresh = read(&[9], &[(3, 0.), (4, 0.)]);
        assert_eq!(
            fresh.triggers,
            [0, 1000],
            "one that hasn't moved is as pressed"
        );
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn any_other_order_stays_unknown() {
        let (buttons, axes) = ([false; 17], REST);
        let other = "Some pad (Vendor: 2dc8 Product: 9999)";
        assert_eq!(frame(other, &buttons, &axes), None);
        assert_eq!(frame(ID, &buttons[..12], &axes), None, "fewer buttons");
        assert_eq!(frame(ID, &buttons, &axes[..8]), None, "a D-pad elsewhere");
    }
}
