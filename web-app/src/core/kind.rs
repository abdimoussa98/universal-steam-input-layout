//! What a connected controller is, by what a browser says of it, and so which of the drawn ones is closest to it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: String,
    /// The drawing it is, or the closest to it. Any other plays on the one that is up.
    pub screen: Option<&'static str>,
    /// Steam may be standing in for another controller with this one.
    pub stand_in: bool,
    /// It surely is Steam's, by its number.
    pub steams: bool,
    /// The page can read its own reports, which say more than a browser's gamepad does.
    pub readable: bool,
}
const VALVE: u16 = 0x28de;
pub(super) const SONY: u16 = 0x054c;
const MICROSOFT: u16 = 0x045e;
const NINTENDO: u16 = 0x057e;
/// By SDL 3.4.18's `usb_ids.h` and `controller_list.h`.
const KNOWN: [(u16, &[u16], &str, &str); 6] = [
    (VALVE, &[0x1205], "Steam Deck", "neptune"),
    (
        VALVE,
        &[0x1302, 0x1303, 0x1304, 0x1305],
        "Steam Controller",
        "ibex",
    ),
    (VALVE, &[0x1102, 0x1142], "Steam Controller", "ibex"),
    (SONY, &[0x0df2], "DualSense Edge", "dse"),
    (SONY, &[0x0ce6], "DualSense", "dse"),
    (SONY, &[0x05c4, 0x09cc, 0x0ba0], "DualShock 4", "dse"),
];
/// Those that `steam_hid` and `sony_hid` read.
const READ: [(u16, &[u16]); 2] = [
    (VALVE, &[0x1205, 0x1302, 0x1304, 0x1305]),
    (SONY, &[0x0df2, 0x0ce6]),
];
const LONGEST: usize = 24;

impl Kind {
    /// The screen that comes up as it is plugged in. One without its own gets the generic one, unless the visitor has
    /// `picked` a controller, or it is the pad that Steam makes up for any controller at all.
    pub fn brings(&self, picked: bool) -> Option<&'static str> {
        self.screen
            .or((!picked && !self.steams).then_some("generic"))
    }
    /// `id` is a gamepad's own: Chrome writes `Name (STANDARD GAMEPAD Vendor: 054c Product: 0df2)`, and Firefox
    /// `054c-0df2-Name`.
    pub fn of(id: &str) -> Self {
        let maker = usb(id);
        let among = |(vendor, products): &(u16, &[u16])| {
            maker.is_some_and(|(v, p)| v == *vendor && products.contains(&p))
        };
        let known = KNOWN.iter().find(|(vendor, products, ..)| {
            maker.is_some_and(|(v, p)| v == *vendor && products.contains(&p))
        });
        if let Some((.., name, screen)) = known {
            return Self {
                name: (*name).into(),
                screen: Some(screen),
                stand_in: false,
                steams: false,
                readable: READ.iter().any(among),
            };
        }
        let text = id.to_lowercase();
        let xbox = ["xbox", "x-box", "xinput"];
        let xbox = xbox.iter().any(|word| text.contains(word));
        let name = match maker.map(|(vendor, _)| vendor) {
            // What is left of Valve's is the pad that Steam makes up.
            Some(VALVE | MICROSOFT) => "Xbox controller".into(),
            _ if xbox => "Xbox controller".into(),
            Some(NINTENDO) => "Nintendo controller".into(),
            _ => plain(id),
        };
        Self {
            stand_in: name == "Xbox controller",
            screen: None,
            steams: maker.is_some_and(|(vendor, _)| vendor == VALVE),
            readable: false,
            name,
        }
    }
}
/// The numbers of its maker and its make.
pub(super) fn usb(id: &str) -> Option<(u16, u16)> {
    let number = |text: &str| u16::from_str_radix(text.get(..4)?, 16).ok();
    let after = |label: &str| number(id.split_once(label)?.1);
    if let (Some(vendor), Some(product)) = (after("Vendor: "), after("Product: ")) {
        return Some((vendor, product));
    }
    let mut parts = id.splitn(3, '-').map(str::trim);
    let mut part = || parts.next().filter(|p| p.len() == 4).and_then(number);
    Some((part()?, part()?))
}
/// A name without what the browser adds to it, and never longer than there is room for.
fn plain(id: &str) -> String {
    let name = if usb(id).is_some() && !id.contains("Vendor: ") {
        id.splitn(3, '-').nth(2).unwrap_or_default()
    } else {
        id.split(" (").next().unwrap_or_default()
    };
    let name = name.trim();
    // What it is anyway may go for its make to be read.
    let long = Some(name).filter(|name| name.chars().count() > LONGEST);
    let short = long.and_then(|name| name.strip_suffix(" Controller"));
    let short = short.map(|name| {
        name.trim_end_matches(" Wired")
            .trim_end_matches(" Wireless")
    });
    match short.unwrap_or(name) {
        "" => "Controller".into(),
        name if name.chars().count() > LONGEST => {
            let short: String = name.chars().take(LONGEST - 1).collect();
            format!("{}…", short.trim_end())
        }
        name => name.into(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn a_controller_brings_its_own_drawing_or_the_closest() {
        let chrome = |name: &str, usb: (&str, &str)| {
            let (vendor, product) = usb;
            format!("{name} (STANDARD GAMEPAD Vendor: {vendor} Product: {product})")
        };
        let table = [
            (chrome("Any", ("054c", "0df2")), "DualSense Edge", "dse"),
            (chrome("Any", ("054c", "0ce6")), "DualSense", "dse"),
            ("054c-09cc-Wireless Controller".into(), "DualShock 4", "dse"),
            ("054c-0df2-DualSense Edge".into(), "DualSense Edge", "dse"),
            ("28de-1205-".into(), "Steam Deck", "neptune"),
            ("28de-1304-".into(), "Steam Controller", "ibex"),
            ("28de-1302-".into(), "Steam Controller", "ibex"),
        ];
        for (id, name, screen) in table {
            let kind = Kind::of(&id);
            assert_eq!((kind.name.as_str(), kind.screen), (name, Some(screen)));
            assert!(!kind.stand_in, "{id}");
            assert_eq!([true, false].map(|p| kind.brings(p)), [Some(screen); 2]);
            assert_eq!(kind.readable, name != "DualShock 4", "{id}");
        }
    }
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[test]
    fn any_other_plays_where_it_is_and_may_be_one_that_steam_makes_up() {
        let table = [
            (
                "Xbox 360 Controller (XInput STANDARD GAMEPAD)",
                "Xbox controller",
            ),
            (
                "Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)",
                "Xbox controller",
            ),
            ("045e-028e-Microsoft X-Box 360 pad", "Xbox controller"),
            (
                "Microsoft X-Box 360 pad 0 (STANDARD GAMEPAD Vendor: 28de Product: 11ff)",
                "Xbox controller",
            ),
            ("xinput", "Xbox controller"),
            (
                "Pro Controller (STANDARD GAMEPAD Vendor: 057e Product: 2009)",
                "Nintendo controller",
            ),
            (
                "8BitDo Ultimate (STANDARD GAMEPAD Vendor: 2dc8 Product: 3106)",
                "8BitDo Ultimate",
            ),
            ("2dc8-3106-8BitDo-Ultimate", "8BitDo-Ultimate"),
            (
                "2dc8-310a-8BitDo Ultimate 2C Wireless Controller",
                "8BitDo Ultimate 2C",
            ),
            ("2dc8-0ce6-Numbered as Sony's", "Numbered as Sony's"),
            (
                "The controller with the very longest name (Vendor: 1)",
                "The controller with the…",
            ),
            ("", "Controller"),
            ("1-2-3", "1-2-3"),
        ];
        for (id, name) in table {
            let kind = Kind::of(id);
            assert_eq!((kind.name.as_str(), kind.screen), (name, None), "{id}");
            assert_eq!(kind.stand_in, name == "Xbox controller", "{id}");
            assert!(!kind.readable, "{id}");
            let generic = (!id.contains("28de")).then_some("generic");
            assert_eq!([true, false].map(|p| kind.brings(p)), [None, generic]);
        }
    }
}
