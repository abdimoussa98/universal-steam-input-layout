//! Single-output gestures, including both directions of the scroll wheel.
use super::{Kind::Motion, Recipe, script::Script};
use crate::playground::names;
use std::f64::consts::PI;
const RIGHT_PAD: &str = "right_trackpad";

impl Recipe {
    /// A button Hold shares its entry and physical releases with the longer layer lesson.
    /// Menu persists after both buttons come up. Only its full lesson demonstrates leaving it.
    #[cfg(any(test, feature = "web"))]
    pub(in crate::playground) fn button_hold(&self) -> Option<Self> {
        use super::Part;
        let mut short = self.clone();
        let before = self.starts(Part::Use)?;
        let release = self.starts(Part::Leave)?;
        let result = match self.name {
            "Menu" => {
                short.beats.truncate(3);
                short.steps.retain(|s| s.at < before);
                short.end = before + 300;
                "Release both buttons. Menu stays on.".into()
            }
            "Mod 0" | "Mod 1" | "Fn" => {
                short.beats.truncate(2);
                short.steps.retain(|s| s.at < before || s.at >= release);
                let control = short.beats[0].act.strip_prefix("Hold ")?;
                format!("Release {control} to return to Base.")
            }
            _ => return None,
        };
        let last = short.beats.last_mut()?;
        last.act = format!("{} is active", short.name);
        last.result = result;
        last.part = Part::Use;
        Some(short)
    }
}

/// A hold opens the existing layer lesson. Both navigation paths use the same
/// recipe index, including which hand entered Fn or Menu.
pub(super) fn buttons(recipes: &[Recipe], layout: &super::Layout) -> serde_json::Value {
    use serde_json::json;
    let [left, right] = crate::playground::gestures::modifiers(layout).map(names::control);
    let index = |name: &str, other: bool| {
        recipes
            .iter()
            .position(|r| r.name == name && r.alternate == other)
            .unwrap()
    };
    let definitions = [
        (left.as_str(), "Scroll down", "Mod 0", "mod0", false),
        (right.as_str(), "Scroll up", "Mod 1", "mod1", true),
        ("Select", "Escape", "Fn", "fn", false),
        ("Start", "Tab", "Fn", "fn", true),
        ("Select → Start", "Enter", "Menu", "menu", false),
        ("Start → Select", "Backspace", "Menu", "menu", true),
    ];
    let scenes: Vec<_> = definitions
        .into_iter()
        .map(|(button, key, layer, tone, other)| {
            let scroll = key.starts_with("Scroll");
            let (tap, again) = if scroll {
                (
                    index("Tap a modifier", other),
                    index("Tap, then hold", other),
                )
            } else {
                (index(key, false), index(key, true))
            };
            // Modifier holds have distinct names. Fn and Menu share a name across hands.
            let hold = index(layer, other && !scroll);
            let repeated = if scroll {
                if other {
                    "Repeat ↑".into()
                } else {
                    "Repeat ↓".into()
                }
            } else {
                format!("Hold {key}")
            };
            json!({"id":match key {
                    "Escape"=>"select","Tab"=>"start","Enter"=>"select-start","Backspace"=>"start-select",
                    _ if other=>"right-modifier", _=>"left-modifier",
                },"name":button,"tone":tone,"index":tap,"choices":[
                {"index":tap,"label":"Tap","result":key},
                {"index":again,"label":"Tap, then hold","result":repeated},
                {"index":hold,"label":"Hold","result":layer}
            ]})
        })
        .collect();
    json!({"kind":"buttons","title":"Button gestures","scenes":scenes})
}

pub(super) fn tap(button: &str, direction: &str) -> Recipe {
    let label = names::control(button);
    Script::default()
        .enter(
            format!("Tap {label}"),
            "Release quickly for a single scroll.",
        )
        .tap(button)
        .using(
            format!("Let go of {label}"),
            &format!("Scroll {} one step.", direction.to_lowercase()),
        )
        .wait(300)
        .done("Tap a modifier", Motion, None)
        .option(format!("{label} · {direction}"))
}
pub(super) fn tap_then_hold(button: &str, layer: &'static str) -> Recipe {
    let label = names::control(button);
    Script::default()
        .enter(format!("Tap {label}"), "Let go quickly.")
        .tap(button)
        .wait(80)
        .enter(
            format!("Press {label} again and hold"),
            "The second press starts repeated scrolling.",
        )
        .down(button)
        .wait(60)
        .using("Keep holding", &format!("Repeat {}.", layer.to_lowercase()))
        .wait(260)
        .leave(format!("Release {label}"), "Scrolling stops.")
        .up(button)
        .done("Tap, then hold", Motion, Some(layer))
        .option(format!("{label} · {}", layer.trim_start_matches("Scroll ")))
}
pub(super) fn circle(end: &str, axis: f64) -> Recipe {
    let round = |along: f64| {
        let angle = along * 2.2 * PI + axis * PI / 2.;
        [0.85 * angle.cos(), 0.85 * angle.sin()]
    };
    Script::default()
        .enter(
            "Tap the right pad and lift",
            "The first tap can land anywhere.",
        )
        .tap_touch_once(RIGHT_PAD)
        .enter(
            format!("Touch and hold the {}", end.to_lowercase()),
            "Touch again within 150 ms. The center won’t start scrolling.",
        )
        .touch(RIGHT_PAD, round(0.))
        .wait(140)
        .using("Trace a circle", "The pad acts as a scroll wheel.")
        .slide(RIGHT_PAD, 58, round)
        .leave("Lift the thumb", "The pad controls the mouse again.")
        .lift(RIGHT_PAD, round(1.))
        .done("Circle to scroll", Motion, Some("Circular Scroll"))
        .option(end)
}
/// Keep the first menu button down for the entire second-button gesture.
pub(super) fn keys() -> Vec<Recipe> {
    use crate::playground::gestures::{SELECT, START};
    let mut scenes = vec![];
    for (button, first, key) in [
        (SELECT, None, "Escape"),
        (START, None, "Tab"),
        (START, Some(SELECT), "Enter"),
        (SELECT, Some(START), "Backspace"),
    ] {
        for hold in [false, true] {
            let mut scene = key_press(button, first, key, hold);
            scene.alternate = hold;
            scenes.push(scene);
        }
    }
    scenes
}
fn key_press(button: &str, first: Option<&str>, key: &'static str, hold: bool) -> Recipe {
    let mut script = Script::default();
    if let Some(id) = first {
        script = script
            .enter(
                format!("Hold {}", names::control(id)),
                "Keep this button down.",
            )
            .down(id)
            .wait(320);
    }
    let label = names::control(button);
    let layer = if first.is_some() { "Menu" } else { "Fn" };
    script = script
        .enter(
            format!("Tap {label}"),
            &format!("Release quickly, before {layer} activates."),
        )
        .tap(button);
    if hold {
        script = script
            .wait(80)
            .enter(
                format!("Press {label} again and hold"),
                "Press again during the release window.",
            )
            .down(button)
            .wait(120)
            .using(
                format!("Keep holding {label}"),
                &format!("{key} stays down until release."),
            )
            .wait(320)
            .leave(format!("Release {label}"), &format!("{key} is released."))
            .up(button);
    } else {
        script = script
            .using(format!("Release {label}"), &format!("Send {key} once."))
            .wait(300);
    }
    if let Some(id) = first {
        script = script
            .leave(format!("Release {}", names::control(id)), "Back to Base.")
            .up(id);
    }
    script
        .done(key, Motion, None)
        .option(if hold { "Tap, then hold" } else { "Tap" })
}
