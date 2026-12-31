/// Where each line leads and what it sends, for every scene. `*` moves the pointer without a stick.
type Line = (&'static str, &'static str);
pub(super) const LINES: &[(&str, &[Line])] = &[
    (
        "Mod 2, other",
        &[
            ("Mod 1", ""),
            ("Mod 1 · Mod 0 · Mod 2", ""),
            ("Mod 1 · Mod 0 · Mod 2", "M"),
            ("Mod 1", ""),
            ("", ""),
        ],
    ),
    ("Tap a modifier, other", &[("Mod 1", ""), ("", "Scroll up")]),
    ("Tap, then hold, other", &[("", "Scroll up"); 4]),
    (
        "Held Gyro Cursor, other",
        &[
            ("Held Gyro", ""),
            ("Held Gyro", "*"),
            ("Held Gyro · Mod 1 · Held Gyro Cursor", ""),
            ("Held Gyro · Mod 1 · Held Gyro Cursor", "*"),
            ("Mod 1", "A"),
            ("", ""),
        ],
    ),
    (
        "Held Gyro Cursor, Edge, other",
        &[
            ("Gyro", "Scroll down"),
            ("Gyro", "*"),
            ("Gyro · Mod 1 · Held Gyro Cursor", ""),
            ("Gyro · Mod 1 · Held Gyro Cursor", "*"),
            ("Gyro · Mod 1", "A"),
            ("Gyro", ""),
            ("", "Scroll down"),
        ],
    ),
    (
        "Mod 0",
        &[("Mod 0 · Held Gyro Cursor", ""), ("Mod 0", "G"), ("", "")],
    ),
    (
        "Mod 1",
        &[("Mod 1 · Held Gyro Cursor", ""), ("Mod 1", "H"), ("", "")],
    ),
    (
        "Mod 2",
        &[
            ("Mod 0", ""),
            ("Mod 0 · Mod 1 · Mod 2", ""),
            ("Mod 0 · Mod 1 · Mod 2", "M"),
            ("Mod 0", ""),
            ("", ""),
        ],
    ),
    ("Fn", &[("Fn", ""), ("Fn", "F3"), ("", "")]),
    (
        "Held Gyro Cursor",
        &[
            ("Held Gyro", ""),
            ("Held Gyro", "*"),
            ("Held Gyro · Mod 0 · Held Gyro Cursor", ""),
            ("Held Gyro · Mod 0 · Held Gyro Cursor", "*"),
            ("Mod 0", "A"),
            ("", ""),
        ],
    ),
    // The Edge can't feel a thumb, so there the gyro is on in the mode.
    (
        "Held Gyro Cursor, Edge",
        &[
            ("Gyro", "Scroll down"),
            ("Gyro", "*"),
            ("Gyro · Mod 0 · Held Gyro Cursor", ""),
            ("Gyro · Mod 0 · Held Gyro Cursor", "*"),
            ("Gyro · Mod 0", "A"),
            ("Gyro", ""),
            ("", "Scroll down"),
        ],
    ),
    (
        "Held Gyro",
        &[("Held Gyro", ""), ("Held Gyro", "*"), ("", "")],
    ),
    (
        "Gyro",
        &[("Gyro", "Scroll down"), ("Gyro", "*"), ("", "Scroll down")],
    ),
    (
        "Gyro Cursor",
        &[
            ("Transition Set 1", ""),
            ("Gyro · Gyro Cursor", ""),
            ("Gyro · Gyro Cursor", "*"),
            ("Gyro", "A"),
            ("Gyro", "*"),
            ("", "Scroll down"),
        ],
    ),
    (
        "Steering",
        &[
            ("Transition Set 1", ""),
            ("Steering", ""),
            ("Steering", "D, A"),
            ("", "W"),
        ],
    ),
    (
        "Gamepad",
        &[
            ("Transition Set 0", ""),
            ("Gamepad", ""),
            ("Gamepad", "A"),
            ("Transition Set 2", ""),
            ("", ""),
        ],
    ),
    (
        "Menu",
        &[
            ("Fn", ""),
            ("Menu", ""),
            ("Menu", ""),
            ("Menu", "↓, Enter"),
            ("", "A"),
        ],
    ),
    ("Tap a modifier", &[("Mod 0", ""), ("", "Scroll down")]),
    (
        "Tap, then hold",
        &[
            ("", "Scroll down"),
            ("", "Scroll down"),
            ("", "Scroll down"),
            ("", "Scroll down"),
        ],
    ),
    (
        "Circle to scroll",
        &[
            ("", ""),
            ("Circular Scroll", ""),
            ("Circular Scroll", "Scroll down"),
            ("", ""),
        ],
    ),
    ("Swipe for keys", &[("", "Tab"), ("", "")]),
    ("Escape", &[("", ""), ("", "Escape")]),
    (
        "Escape, other",
        &[("", "Escape"), ("", "Escape"), ("", ""), ("", "")],
    ),
    ("Tab", &[("", ""), ("", "Tab")]),
    (
        "Tab, other",
        &[("", "Tab"), ("", "Tab"), ("", ""), ("", "")],
    ),
    (
        "Enter",
        &[("Fn", ""), ("Fn", ""), ("Fn", "Enter"), ("", "")],
    ),
    (
        "Enter, other",
        &[
            ("Fn", ""),
            ("Fn", "Enter"),
            ("Fn", "Enter"),
            ("Fn", ""),
            ("Fn", ""),
            ("", ""),
        ],
    ),
    (
        "Backspace",
        &[("Fn", ""), ("Fn", ""), ("Fn", "Backspace"), ("", "")],
    ),
    (
        "Backspace, other",
        &[
            ("Fn", ""),
            ("Fn", "Backspace"),
            ("Fn", "Backspace"),
            ("Fn", ""),
            ("Fn", ""),
            ("", ""),
        ],
    ),
    ("Right · Enter", &[("", "Enter"), ("", "")]),
    ("Left · Escape", &[("", "Escape"), ("", "")]),
    ("Down · Backspace", &[("", "Backspace"), ("", "")]),
    (
        "Left pad · Caps Lock",
        &[("", "Caps Lock"), ("", ""), ("", "")],
    ),
    (
        "Right pad · Middle Click",
        &[("", "Middle click"), ("", ""), ("", "")],
    ),
    ("Up · ↑", &[("", "↑"), ("", "↓"), ("", "")]),
    ("Down · ↓", &[("", "↓"), ("", "↑"), ("", "")]),
    ("Left · ←", &[("", "←"), ("", "→"), ("", "")]),
    ("Right · →", &[("", "→"), ("", "←"), ("", "")]),
    (
        "Up · Scroll ↑",
        &[("", "Scroll up"), ("", "Scroll down"), ("", "Scroll down")],
    ),
    (
        "Down · Scroll ↓",
        &[("", "Scroll down"), ("", "Scroll up"), ("", "Scroll up")],
    ),
    (
        "Right · Forward",
        &[("", "Forward"), ("", "Back"), ("", "")],
    ),
    ("Left · Back", &[("", "Back"), ("", "Forward"), ("", "")]),
    ("Mouse movement", &[("", ""), ("", ""), ("", "")]),
];
