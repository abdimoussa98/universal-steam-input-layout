//! Made-up reports of a DualSense and an Edge, laid out as SDL 3.4.18 reads them. They show how the numbers are read, not
//! that a given controller sends them.
use keybind_overlay::core::{Control, InputFrame, SonyHid};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;
#[cfg(target_arch = "wasm32")]
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

const EDGE: &str = "054c-0df2-";
const PLAIN: &str = "054c-0ce6-";
/// Of the report over the air below: 0xa1, 0x31 and the 73 bytes before it, by Python's zlib.
const CRC: u32 = 0xc86a_d0c0;

/// At rest: sticks in the middle, no way of the D-pad, and no finger on the touchpad.
fn rest() -> [u8; 63] {
    let mut bytes = [0; 63];
    bytes[..4].fill(128);
    bytes[7] = 8;
    (bytes[32], bytes[36]) = (0x80, 0x80);
    bytes
}
fn with(change: impl Fn(&mut [u8; 63])) -> InputFrame {
    let mut bytes = rest();
    change(&mut bytes);
    let mut reader = SonyHid::of(EDGE).unwrap();
    reader.read(1, &bytes).unwrap().unwrap()
}
fn put(bytes: &mut [u8], at: usize, value: i16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
/// How the maker found a gyro that reads 20 too much, and 32 for each degree a second on its first axis.
fn calibration() -> [u8; 41] {
    let mut bytes = [0; 41];
    bytes[0] = 5;
    let mut words = [20, 0, 0, 8640, -8640, 8640, -8640, 8640, -8640, 540, 540];
    (words[3], words[4]) = (17280, -17280);
    for (i, word) in words.into_iter().enumerate() {
        put(&mut bytes, 1 + 2 * i, word);
    }
    bytes
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn each_button_is_the_one_that_is_printed_on_it() {
    use Control::*;
    let table = [
        (7, 0x18, X),
        (7, 0x28, A),
        (7, 0x48, B),
        (7, 0x88, Y),
        (8, 0x01, L1),
        (8, 0x02, R1),
        (8, 0x10, Select),
        (8, 0x20, Start),
        (8, 0x40, L3),
        (8, 0x80, R3),
        (7, 0, Up),
        (7, 2, Right),
        (7, 4, Down),
        (7, 6, Left),
    ];
    for (at, bits, control) in table {
        let frame = with(|bytes| bytes[at] = bits);
        let down = Control::ALL.into_iter().filter(|c| frame.down(*c));
        assert_eq!(down.collect::<Vec<_>>(), [control]);
    }
    for (way, both) in [
        (1, [Up, Right]),
        (3, [Right, Down]),
        (5, [Down, Left]),
        (7, [Up, Left]),
    ] {
        let frame = with(|bytes| bytes[7] = way);
        assert!(both.into_iter().all(|c| frame.down(c)), "{both:?}");
        assert_eq!(frame.buttons.iter().filter(|b| **b).count(), 2);
    }
    for (n, mask) in [0x10, 0x40, 0x20, 0x80].into_iter().enumerate() {
        let mut backs = [Some(false); 4];
        backs[n] = Some(true);
        assert_eq!(with(|bytes| bytes[9] = mask).back_buttons, backs);
    }
    assert_eq!(with(|bytes| bytes[9] = 0x04).mute, Some(true));
    assert_eq!(with(|bytes| bytes[9] = 0x02).touchpad_click, Some(true));
    let still = with(|_| ());
    assert!(!still.used() && still.touches == [None; 2], "at rest");
    assert_eq!(
        (still.mute, still.touchpad_click),
        (Some(false), Some(false))
    );
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn sticks_triggers_and_fingers_are_where_they_are() {
    let frame = with(|bytes| {
        bytes[..6].copy_from_slice(&[0, 255, 128, 64, 255, 51]);
    });
    assert_eq!(
        frame.stick_positions,
        [Some([-1000, 1000]), Some([3, -498])]
    );
    assert_eq!(frame.triggers, [1000, 200]);
    let early = with(|bytes| bytes[8] = 0x04);
    assert_eq!(early.triggers, [1000, 0], "it only says that it is pulled");
    // x is 480 and y 535, on a touchpad of 1920 by 1070.
    let touch = [0x05, 0xe0, 0x71, 0x21];
    for at in [32, 36] {
        let frame = with(|bytes| bytes[at..at + 4].copy_from_slice(&touch));
        let finger = frame.touchpad.clone().unwrap();
        assert!(finger.touching && frame.used(), "either finger");
        assert_eq!(finger.position, [-500, 0]);
    }
    assert!(!with(|_| ()).touchpad.unwrap().touching);
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn the_gyro_reads_degrees_as_its_maker_measured_them() {
    let mut bytes = rest();
    for (at, value) in [(15, 340), (17, -160), (19, 16)] {
        put(&mut bytes, at, value);
    }
    bytes[27..31].copy_from_slice(&3_000_000_u32.to_le_bytes());
    let mut reader = SonyHid::of(EDGE).unwrap();
    let rate = |reader: &mut SonyHid| {
        let motion = reader.read(1, &bytes).unwrap().unwrap().motion.unwrap();
        assert_eq!((motion.timestamp, motion.tick_us), (1_000_000, 1));
        motion.rate
    };
    assert_eq!(rate(&mut reader), [21250, -10000, 1000], "sixteen a degree");
    let measured = calibration();
    assert_eq!(reader.read(5, &measured), Ok(None));
    assert_eq!(rate(&mut reader), [10000, -10000, 1000]);
    // The same without the report's number, one that is cut off, and one that can't be right.
    let mut reader = SonyHid::of(EDGE).unwrap();
    reader.read(5, &measured[1..]).unwrap();
    assert_eq!(rate(&mut reader)[0], 10000);
    let mut wrong = measured;
    put(&mut wrong, 1, 2000);
    for bad in [&measured[..20], &wrong, &[0; 41]] {
        let mut reader = SonyHid::of(EDGE).unwrap();
        reader.read(5, bad).unwrap();
        assert_eq!(rate(&mut reader)[0], 21250);
    }
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn over_bluetooth_it_says_little_until_it_is_asked_and_then_with_a_checksum() {
    let mut reader = SonyHid::of(EDGE).unwrap();
    let few = [128, 0, 128, 128, 0x28, 0x01, 0, 255, 0];
    let frame = reader.read(1, &few).unwrap().unwrap();
    assert!(frame.down(Control::A) && frame.down(Control::L1));
    assert_eq!(
        (frame.triggers, frame.stick_positions[0]),
        ([1000, 0], Some([3, -1000]))
    );
    assert!(frame.touchpad.is_none() && frame.motion.is_none() && frame.mute.is_none());
    assert_eq!(frame.back_buttons, [None; 4]);

    let mut air = [0; 77];
    air[0] = 0x10;
    air[1..64].copy_from_slice(&rest());
    air[10] = 0x40;
    air[73..].copy_from_slice(&CRC.to_le_bytes());
    let frame = reader.read(0x31, &air).unwrap().unwrap();
    assert_eq!(frame.back_buttons[1], Some(true), "a paddle");
    air[10] = 0x80;
    assert_eq!(reader.read(0x31, &air), Ok(None), "garbled");
    assert!(reader.read(0x31, &air[..40]).is_err() && reader.read(1, &few[..5]).is_err());
    assert_eq!(reader.read(0x22, &air), Ok(None), "something else");
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn a_plain_one_has_no_paddles_and_others_are_not_read() {
    let mut reader = SonyHid::of(PLAIN).unwrap();
    let frame = reader.read(1, &rest()).unwrap().unwrap();
    assert_eq!(frame.back_buttons, [None; 4]);
    assert!(frame.touchpad.is_some() && frame.mute.is_some() && frame.motion.is_some());
    for other in ["054c-09cc-", "28de-1302-", ""] {
        assert!(SonyHid::of(other).is_none(), "{other}");
    }
}
