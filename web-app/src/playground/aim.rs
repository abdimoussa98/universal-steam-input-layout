//! What the page's sensitivity section opens with: the numbers that the layout itself has, in the units of its file.
use super::{gestures, names};
use crate::demo::Layout;
use serde_json::{Value, json};

/// The layers in which the stick turns faster, by the names that Steam shows.
const RAMPS: [&str; 2] = ["Turning Ramp Up 0", "Turning Ramp Up 1"];
const STICK: &str = "right_joystick";

fn number(layout: &Layout, title: &str, source: &str, name: &str) -> Option<u32> {
    let layer = layout.layers.iter().find(|layer| layer.title == title)?;
    let group = &layout.groups[*layer.sources.get(source)?];
    group.settings.get(name)?.parse().ok()
}
/// The right stick inherits the underlying layer's speed when a modifier only replaces its bindings.
fn modifier_speeds(layout: &Layout, button: &str, index: usize) -> [Option<u32>; 2] {
    let speed = |title: &str| number(layout, title, STICK, "sensitivity");
    let title = format!("{button}: Modifier {index}");
    let base = speed("Base");
    [
        speed(&title).or(base),
        speed(&format!("Gyro | {title}"))
            .or_else(|| speed("Gyro"))
            .or(base),
    ]
}

pub(super) fn aim(layout: &Layout) -> Value {
    let number = |title: &str, source: &str, name: &str| number(layout, title, source, name);
    let gyro = |name| number("Base", "gyro", name);
    let stick = ["Base", RAMPS[0], RAMPS[1]];
    // A layer that says nothing about it has the stick as fast up and down as sideways.
    let vertical = |title| number(title, STICK, "sensitivity_vert_scale").unwrap_or(100);
    // How far the stick goes before the second of them, and how long it is there first.
    let (edge, after) = layout
        .layers
        .iter()
        .find(|layer| layer.title == RAMPS[0])
        .and_then(|layer| layout.groups[*layer.sources.get(STICK)?].inputs.get("edge"))
        .and_then(|edge| edge.iter().find(|entry| entry.value("delay_start") > 0))
        .map(|entry| {
            (
                entry.value("activation_threshold"),
                entry.value("delay_start"),
            )
        })
        .unzip();
    let base = |name| number("Base", STICK, name).map(u64::from);
    let modifiers = gestures::modifiers(layout).map(names::control);
    json!({
        "mod_stick": modifier_speeds(layout, &modifiers[0], 0),
        "mod_buttons": modifiers, "mouse_buttons": gestures::mouse_buttons(layout).map(names::control),
        "rws": gyro("gyro_natural_sensitivity"), "dots": gyro("flickstick_rotation_sensitivity"),
        "mixer": gyro("gyro_vertical_horizontal_ratio"), "zone": gyro("gyro_precision_speed"),
        "style": gyro("gyro_to_2d_conversion_style"),
        "stick": stick.map(|title| number(title, STICK, "sensitivity")), "vertical": stick.map(vertical),
        "after": after,
        "reach": [base("deadzone_inner_radius"), base("deadzone_outer_radius"), edge],
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_says_what_it_was_built_for() {
        for layout in Layout::catalog().unwrap() {
            let aim = aim(&layout);
            let of = |name: &str| {
                aim[name]
                    .as_u64()
                    .unwrap_or_else(|| panic!("{name}: {aim}"))
            };
            // The turn for a turn of the hand is the two together: 4.66 times the 2479 dots of Aimlabs at 2.90.
            let turn = (of("rws") * of("dots")) as f64 / 466. / 2479.;
            assert!((turn - 1.).abs() < 0.001, "{}: {aim}", layout.label());
            assert_eq!([of("mixer"), of("zone")], [200, 300]);
            // The Deck is held in both hands, so it turns by Yaw + Roll. The others have Player Space.
            let style = if layout.controller == "neptune" { 2 } else { 4 };
            assert_eq!(of("style"), style, "{}", layout.label());
            assert_eq!(aim["stick"], json!([150, 200, 250]));
            assert_eq!(aim["mod_stick"], json!([75, 150]));
            let right = aim["mod_buttons"][1].as_str().unwrap();
            assert_eq!(
                aim["mod_stick"],
                json!(super::modifier_speeds(&layout, right, 1))
            );
            assert_eq!(aim["vertical"], json!([100, 75, 60]));
            assert_eq!(of("after"), 250);
            assert_eq!(aim["reach"], json!([3280, 32000, 29031]));
            // The page draws a straight line, which is Steam's first response curve.
            assert_eq!(number(&layout, "Base", STICK, "curve_exponent"), Some(0));
        }
    }
}
