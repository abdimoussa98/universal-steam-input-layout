//! What the page may say of each scene it can play.
/// Each scene the page can show, and all that may be said of it. `{l}` and `{r}` are the modifiers' buttons.
pub(super) const TOLD: &[(&str, &[&str])] = &[
    (
        "Mod 2, other",
        &[
            "{r} | held | Mod 1",
            "{r} + {l} | held | Mod 2",
            "{r} + {l} + A | tap | M",
        ],
    ),
    ("Fn, other", &["Start | held | Fn", "Start + A | tap | F3"]),
    (
        "Held Gyro, other",
        &[
            "Left stick | held | Held Gyro",
            "Tilt |  | Moves the pointer",
        ],
    ),
    (
        "Gamepad, other",
        &[
            "Select | held | Fn, Gamepad",
            "Select + L3 | tap | Let go to switch",
            "A | tap | Xbox A",
            "Select | held | ",
            "Select + L3 | tap | Gamepad off, Let go to switch",
        ],
    ),
    ("Tap a modifier, other", &["{r} | tap | Scroll up"]),
    (
        "Tap, then hold, other",
        &["{r} | tap | Scroll up", "{r} | held | Scroll up ×11"],
    ),
    (
        "Held Gyro Cursor, other",
        &[
            "Right stick | held | Held Gyro, Moves the pointer",
            "Tilt |  | Moves the pointer",
            "{r} | held | Mod 1, Held Gyro Cursor",
            "{r} + Tilt |  | Moves the pointer",
            "{r} + Left stick | held | A",
        ],
    ),
    (
        "Held Gyro Cursor, Edge, other",
        &[
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro",
            "Tilt |  | Moves the pointer",
            "{r} | held | Mod 1, Held Gyro Cursor",
            "{r} + Tilt |  | Moves the pointer",
            "{r} + Right stick | held | Moves the pointer",
            "{r} + Left stick | held | A",
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro off",
        ],
    ),
    (
        "Mod 0",
        &["{l} | held | Mod 0, Held Gyro Cursor", "{l} + A | tap | G"],
    ),
    (
        "Mod 1",
        &["{r} | held | Mod 1, Held Gyro Cursor", "{r} + A | tap | H"],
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
        "Held Gyro Cursor",
        &[
            "Right stick | held | Held Gyro, Moves the pointer",
            "Tilt |  | Moves the pointer",
            "{l} | held | Mod 0, Held Gyro Cursor",
            "{l} + Tilt |  | Moves the pointer",
            "{l} + Left stick | held | A",
        ],
    ),
    (
        "Held Gyro Cursor, Edge",
        &[
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro",
            "Tilt |  | Moves the pointer",
            "{l} | held | Mod 0, Held Gyro Cursor",
            "{l} + Tilt |  | Moves the pointer",
            "{l} + Right stick | held | Moves the pointer",
            "{l} + Left stick | held | A",
            "{l} | tap | Mod 0, Scroll down",
            "{l} + {r} | tap | Gyro off",
        ],
    ),
    (
        "Held Gyro",
        &[
            "Right stick | held | Held Gyro",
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
        "Gyro Cursor",
        &[
            "Select | held | Fn, Gyro Cursor",
            "Select + R3 | tap | Let go to switch",
            "Right stick | held | Moves the pointer",
            "Tilt |  | Moves the pointer",
            "Left stick | held | A, Gyro Cursor off",
            "Tilt |  | Moves the pointer",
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
            "Left stick | held | Steering off, W",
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
        "Menu",
        &[
            "Select | held | Fn, Menu",
            "Select + Start | held | ",
            "D-pad down | tap | ↓",
            "A | tap | Enter",
            "Left stick | held | A, Menu off",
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
    ("Swipe for keys", &["{pad} | held | Tab"]),
    ("Right · Enter", &["{pad} | held | Enter"]),
    ("Down · Backspace", &["{pad} | held | Backspace"]),
    ("Left · Escape", &["{pad} | held | Escape"]),
    (
        "Menu, other",
        &[
            "Start | held | Fn, Menu",
            "Start + Select | held | ",
            "D-pad down | tap | ↓",
            "A | tap | Enter",
            "Left stick | held | A, Menu off",
            "Right stick | held | Moves the pointer",
        ],
    ),
    ("Escape", &["Select | tap | Escape"]),
    (
        "Escape, other",
        &["Select | tap | Escape", "Select | held | Escape"],
    ),
    ("Tab", &["Start | tap | Tab"]),
    ("Tab, other", &["Start | tap | Tab", "Start | held | Tab"]),
    (
        "Enter",
        &["Select | held | Fn, Enter", "Select + Start | tap | "],
    ),
    (
        "Enter, other",
        &[
            "Select | held | Fn, Enter",
            "Select + Start | tap | ",
            "Select + Start | held | Enter",
        ],
    ),
    (
        "Backspace",
        &["Start | held | Fn, Backspace", "Start + Select | tap | "],
    ),
    (
        "Backspace, other",
        &[
            "Start | held | Fn, Backspace",
            "Start + Select | tap | ",
            "Start + Select | held | Backspace",
        ],
    ),
    (
        "Left pad · Caps Lock",
        &["Left pad press | held | Caps Lock"],
    ),
    (
        "Right pad · Middle Click",
        &[
            "Right pad press | held | Middle click",
            "Right pad press + pad | touching | Moves the pointer",
        ],
    ),
    ("Up · ↑", &["Left pad press | held | ↑, ↓"]),
    ("Right · →", &["Left pad press | held | →, ←"]),
    ("Down · ↓", &["Left pad press | held | ↓, ↑"]),
    ("Left · ←", &["Left pad press | held | ←, →"]),
    (
        "Up · Scroll ↑",
        &["Right pad press | held | Scroll up ×4, Scroll down ×6"],
    ),
    (
        "Down · Scroll ↓",
        &["Right pad press | held | Scroll down ×4, Scroll up ×6"],
    ),
    (
        "Right · Forward",
        &["Right pad press | held | Forward, Back"],
    ),
    ("Left · Back", &["Right pad press | held | Back, Forward"]),
    ("Mouse movement", &["pad | touching | Moves the pointer"]),
];
/// In hold gyro a trigger is down while the gyro of a mode is on. The held gyro of a thumb waits for none.
pub(super) fn fired(fire: &str, rows: &mut Vec<String>) {
    let mode = |row: &String| row.ends_with("| tap | Gyro") || row.starts_with("Select + R3");
    let Some(on) = rows.iter().position(mode) else {
        return;
    };
    if rows[on].starts_with("Select + R3") {
        let second = rows.iter().rposition(|r| r.starts_with("Tilt")).unwrap();
        rows[second] = format!("{fire} + {}", rows[second]);
        rows.insert(second, format!("{fire} | held | Left click"));
    }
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
        "Gyro Cursor" => rows.swap(2, 3),
        "Menu" => rows.swap(4, 5),
        _ => {}
    }
}
