//! What the page may say of each scene it can play.
/// Each scene the page can show, and all that may be said of it. `{l}` and `{r}` are the modifiers' buttons.
pub(super) const TOLD: [(&str, &[&str]); 16] = [
    (
        "Mod 0",
        &["{l} | held | Mod 0, Temp Cursor Gyro", "{l} + A | tap | G"],
    ),
    (
        "Mod 1",
        &["{r} | held | Mod 1, Temp Cursor Gyro", "{r} + A | tap | H"],
    ),
    (
        "Mod 2",
        &[
            "{l} | held | Mod 0",
            "{l} + {r} | held | Mod 2",
            "{l} + {r} + A | tap | M",
        ],
    ),
    ("Fn", &["Select | held | Fn", "Select + A | tap | F3"]),
    (
        "Temp Cursor Gyro",
        &[
            "Right stick | held | Temp Gyro, Moves the pointer",
            "Tilt |  | Moves the pointer",
            "{l} | held | Mod 0, Temp Cursor Gyro",
            "{l} + Tilt |  | Moves the pointer",
            "{l} + Left stick | held | A",
        ],
    ),
    (
        "Temp Cursor Gyro, Edge",
        &[
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro",
            "Tilt |  | Moves the pointer",
            "{l} | held | Mod 0, Temp Cursor Gyro",
            "{l} + Tilt |  | Moves the pointer",
            "{l} + Right stick | held | Moves the pointer",
            "{l} + Left stick | held | A",
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro off",
        ],
    ),
    (
        "Temp Gyro",
        &[
            "Right stick | held | Temp Gyro",
            "Tilt |  | Moves the pointer",
        ],
    ),
    (
        "Gyro",
        &[
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro",
            "Tilt |  | Moves the pointer",
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro off",
        ],
    ),
    (
        "Cursor Gyro",
        &[
            "Select | held | Fn, Cursor Gyro",
            "Select + R3 | tap | Let go to switch",
            "Right stick | held | Moves the pointer",
            "Tilt |  | Moves the pointer",
            "Left stick | held | A, Cursor Gyro off",
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro off",
        ],
    ),
    (
        "Steering",
        &[
            "Start | held | Fn, Steering",
            "Start + L3 | tap | Let go to switch",
            "Left stick | held | D, A",
            "Start | held | Fn",
            "Start + L3 | tap | Steering off, Let go to switch",
        ],
    ),
    (
        "Gamepad",
        &[
            "Start | held | Fn, Gamepad",
            "Start + R3 | tap | Let go to switch",
            "A | tap | Xbox A",
            "Start | held | ",
            "Start + R3 | tap | Gamepad off, Let go to switch",
        ],
    ),
    (
        "Menu Keys",
        &[
            "Select | held | ",
            "Select + Start | held | Fn, Menu Keys",
            "D-pad down | tap | ↓",
            "A | tap | Enter",
            "Left stick | held | A, Menu Keys off",
            "Right stick | held | Moves the pointer",
        ],
    ),
    ("Tap a modifier", &["{l} | tap | Scroll down"]),
    (
        "Tap, then hold",
        &["{l} | tap | Scroll down", "{l} | held | Scroll down ×11"],
    ),
    (
        "Circle to scroll",
        &["Right pad | held | Circular Scroll, Scroll down ×27"],
    ),
    (
        "Swipe for keys",
        &["{pad} | held | Enter", "{pad} | held | Tab"],
    ),
];
/// In hold gyro a trigger is down while the gyro of a mode is on. The temporary gyro of a thumb waits for none.
pub(super) fn fired(fire: &str, rows: &mut Vec<String>) {
    let mode = |row: &String| row.ends_with("| tap | Gyro") || row.starts_with("Select + R3");
    let Some(on) = rows.iter().position(mode) else {
        return;
    };
    let tilt = on
        + rows[on..]
            .iter()
            .position(|row| row.starts_with("Tilt"))
            .unwrap();
    rows[tilt] = format!("{fire} + {}", rows[tilt]);
    rows.insert(tilt, format!("{fire} | held | Left click"));
}
/// The Edge can't feel a thumb that rests on a stick: only a lean begins an act there.
pub(super) fn unfelt(name: &str, rows: &mut Vec<String>) {
    match name {
        "Steering" => {
            let ways = ["D", "A"].map(|key| format!("Left stick | held | {key}"));
            rows.splice(2..3, ways);
        }
        "Cursor Gyro" => rows.swap(2, 3),
        "Menu Keys" => rows.swap(4, 5),
        _ => {}
    }
}
