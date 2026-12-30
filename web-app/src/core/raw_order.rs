//! Controllers that a browser shows without knowing them, so with their buttons in the order they happen to come in.
//!
//! Two are known here. 8BitDo's Ultimate 2C on a cable, plugged in while B is held: by SDL's `SDL_gamepad_db.h` its buttons
//! come in the same order as over Bluetooth, and Chromium's `gamepad_standard_mappings_mac.mm` says which axes a Mac has then.
//! And any 8BitDo in its Xbox mode on Linux, such as the Ultimate 2 on its dongle: the kernel's `xpad.c` drives it, and
//! Chromium 159 passes that on as it is.
use super::{Control, InputChange, InputFrame, kind::usb};

struct Order {
    buttons: [(Control, usize); 10],
    /// L4 and R4 by their places in `back_buttons`.
    back: &'static [(usize, usize)],
    /// The axis of each trigger, and its button if it has one.
    pulls: [(usize, Option<usize>); 2],
    sticks: [[usize; 2]; 2],
    hat: Hat,
}
enum Hat {
    /// One axis: eight ways round from up at -1 to 1, and beyond that nothing is pressed.
    Round(usize),
    /// One axis across and one down.
    Cross(usize, usize),
}
const EIGHTBITDO: u16 = 0x2dc8;
const ULTIMATE_2C: u16 = 0x301d;
const CABLE: Order = Order {
    buttons: buttons([0, 1, 3, 4, 6, 7, 10, 11, 13, 14]),
    back: &[(0, 2), (2, 5)],
    pulls: [(4, Some(8)), (3, Some(9))],
    sticks: [[0, 1], [2, 5]],
    hat: Hat::Round(9),
};
const XPAD: Order = Order {
    buttons: buttons([0, 1, 2, 3, 4, 5, 6, 7, 9, 10]),
    back: &[],
    pulls: [(2, None), (5, None)],
    sticks: [[0, 1], [3, 4]],
    hat: Hat::Cross(6, 7),
};
const fn buttons(at: [usize; 10]) -> [(Control, usize); 10] {
    use Control::*;
    let [a, b, x, y, l1, r1, select, start, l3, r3] = at;
    [
        (A, a),
        (B, b),
        (X, x),
        (Y, y),
        (L1, l1),
        (R1, r1),
        (Select, select),
        (Start, start),
        (L3, l3),
        (R3, r3),
    ]
}
/// By what it is, and by how much it has: another mode or another system has another order.
fn order(id: &str, buttons: usize, axes: usize) -> Option<&'static Order> {
    match usb(id)? {
        (EIGHTBITDO, ULTIMATE_2C) if buttons >= 15 && axes >= 10 => Some(&CABLE),
        (EIGHTBITDO, _) if buttons == 11 && axes == 8 => Some(&XPAD),
        _ => None,
    }
}

/// What is pressed, or nothing for one whose order isn't known. An axis that hasn't moved yet reads 0.
pub fn frame(id: &str, buttons: &[bool], axes: &[f64]) -> Option<InputFrame> {
    let order = order(id, buttons.len(), axes.len())?;
    let mut frame = InputFrame::default();
    for (control, at) in order.buttons {
        InputChange::Button(control, buttons[at]).apply(&mut frame);
    }
    for (place, at) in order.back {
        frame.back_buttons[*place] = Some(buttons[*at]);
    }
    for (side, (axis, button)) in order.pulls.into_iter().enumerate() {
        let pull = match axes[axis] {
            0. => f64::from(u8::from(button.is_some_and(|at| buttons[at]))),
            pull => (pull + 1.) / 2.,
        };
        let pull = Some(pull).filter(|pull| *pull > 0.05).unwrap_or(0.);
        InputChange::Trigger(side, (pull.min(1.) * 1000.).round() as u16).apply(&mut frame);
    }
    for (side, stick) in order.sticks.into_iter().enumerate() {
        for (n, at) in stick.into_iter().enumerate() {
            let value = (axes[at].clamp(-1., 1.) * 1000.).round() as i16;
            InputChange::StickAxis(side, n, value).apply(&mut frame);
        }
    }
    let ways = [Control::Up, Control::Right, Control::Down, Control::Left];
    let pressed = match order.hat {
        Hat::Round(at) => round(axes[at]),
        Hat::Cross(x, y) => [axes[y] < -0.5, axes[x] > 0.5, axes[y] > 0.5, axes[x] < -0.5],
    };
    for (control, pressed) in ways.into_iter().zip(pressed) {
        InputChange::Button(control, pressed).apply(&mut frame);
    }
    Some(frame)
}
/// Up, right, down and left.
fn round(hat: f64) -> [bool; 4] {
    let way = (hat + 1.) * 3.5;
    let way = Some(way.round()).filter(|to| (way - to).abs() < 0.2 && (0. ..8.).contains(to));
    [[7, 0, 1], [1, 2, 3], [3, 4, 5], [5, 6, 7]]
        .map(|ways: [i8; 3]| way.is_some_and(|to| ways.contains(&(to as i8))))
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
            assert_eq!(down(&read(&[], &[(9, hat)])), want, "{hat}");
        }
        assert_eq!(down(&read(&[], &[(9, 0.)])), [""; 0], "not moved yet");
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
    /// On Linux, as Chromium 159 listed one that `xpad.c` had made: 11 buttons and 8 axes.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn one_in_its_xbox_mode_on_linux_is_put_right() {
        let id = "8BitDo Ultimate 2 Wireless Controller (Vendor: 2dc8 Product: 310b)";
        let read = |pressed: Option<usize>, moved: &[(usize, f64)]| {
            let buttons: Vec<_> = (0..11).map(|n| pressed == Some(n)).collect();
            let mut axes = [0., 0., -1., 0., 0., -1., 0., 0.];
            moved.iter().for_each(|(at, value)| axes[*at] = *value);
            frame(id, &buttons, &axes).unwrap()
        };
        assert_eq!(down(&read(None, &[])), [""; 0], "at rest");
        let names = ["A", "B", "X", "Y", "L1", "R1", "Select", "Start"];
        for (at, name) in names.into_iter().enumerate() {
            assert_eq!(down(&read(Some(at), &[])), [name], "{at}");
        }
        assert_eq!(
            down(&read(Some(8), &[])),
            [""; 0],
            "its Home button is free"
        );
        assert_eq!(down(&read(Some(9), &[])), ["L3"]);
        assert_eq!(down(&read(Some(10), &[])), ["R3"]);
        for (at, to, name) in [
            (6, -1., "Left"),
            (6, 1., "Right"),
            (7, -1., "Up"),
            (7, 1., "Down"),
        ] {
            assert_eq!(down(&read(None, &[(at, to)])), [name]);
        }
        let moved = read(
            None,
            &[(0, 1.), (1, -1.), (3, 0.5), (4, 0.25), (2, 1.), (5, 0.5)],
        );
        let sticks = [Some([1000, -1000]), Some([500, 250])];
        assert_eq!(moved.stick_positions, sticks);
        assert_eq!(moved.triggers, [1000, 750]);
        assert_eq!(read(None, &[]).back_buttons, [None; 4], "it doesn't say");
        let other = "Some pad (Vendor: 1209 Product: 310b)";
        assert_eq!(
            frame(other, &[false; 11], &[0.; 8]),
            None,
            "another maker's"
        );
    }
}
