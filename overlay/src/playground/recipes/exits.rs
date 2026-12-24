//! The ways out of a layer in a few words, with the controls the page outlines for each.
use super::ways::Way;
use crate::playground::{labels::STICKS, names};
use serde::Serialize;

type Controls = Vec<&'static str>;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct Exit {
    /// Every control that has a part in it. A stick that is pushed is named by its source.
    pub controls: Controls,
    pub how: String,
}
/// More buttons than this are shown by their outline and not by their names.
const NAMED: usize = 4;

pub(crate) fn told(ways: &[Way]) -> Vec<Exit> {
    let pick = |of: fn(&Way) -> Option<&'static str>| ways.iter().filter_map(of).collect();
    let one = |controls: Controls, how: &dyn Fn(&Controls) -> String| {
        let how = (!controls.is_empty()).then(|| how(&controls));
        how.map(|how| Exit { controls, how })
    };
    let let_go = pick(|way| match way {
        Way::LetGo(control) => Some(control),
        _ => None,
    });
    let lift = pick(|way| match way {
        Way::Lift(source) => Some(source),
        _ => None,
    });
    let press = pick(|way| match way {
        Way::Press(control) => Some(control),
        _ => None,
    });
    let alone = [
        one(let_go, &|c| format!("Let go of {}", any(c))),
        one(lift, &|_| "Lift the thumb".into()),
        one(press, &|c| format!("Press {}", any(c))),
    ];
    let mut exits: Vec<_> = alone.into_iter().flatten().collect();
    exits.extend(ways.iter().filter_map(both));
    exits.extend(clicks(ways));
    exits.extend(leans(ways));
    exits
}
/// The two that are named as one thing.
fn both(way: &Way) -> Option<Exit> {
    match way {
        Way::Sticks => Some(Exit {
            controls: STICKS.into(),
            how: "Push both sticks out".into(),
        }),
        Way::Modifiers([left, right]) => Some(Exit {
            controls: vec![left, right],
            how: format!(
                "Tap {} and {} together",
                names::control(left),
                names::control(right)
            ),
        }),
        _ => None,
    }
}
fn clicks(ways: &[Way]) -> Vec<Exit> {
    let pairs = ways.iter().filter_map(|way| match way {
        Way::Click(menu, stick) => Some((*menu, *stick)),
        _ => None,
    });
    let say =
        |menus: &Controls, sticks: &Controls| format!("Hold {}, click {}", any(menus), any(sticks));
    merge(pairs, say)
}
fn leans(ways: &[Way]) -> Vec<Exit> {
    let pairs = ways.iter().filter_map(|way| match way {
        Way::Lean(stick, button) => Some((*stick, *button)),
        _ => None,
    });
    let say = |sticks: &Controls, buttons: &Controls| {
        let stick = match sticks.as_slice() {
            [one] => format!("the {}", names::control(one).to_lowercase()),
            _ => "a stick".into(),
        };
        format!("Push {stick} + {}", any(buttons))
    };
    merge(pairs, say)
}
/// The firsts that go with the same seconds are one way out: Select or Start, with L3 or R3.
fn merge(
    pairs: impl Iterator<Item = (&'static str, &'static str)>,
    say: impl Fn(&Controls, &Controls) -> String,
) -> Vec<Exit> {
    let mut each: Vec<(&str, Controls)> = vec![];
    for (first, second) in pairs {
        match each.iter_mut().find(|(control, _)| *control == first) {
            Some((_, seconds)) => seconds.push(second),
            None => each.push((first, vec![second])),
        }
    }
    let mut groups: Vec<(Controls, Controls)> = vec![];
    for (first, seconds) in each {
        match groups.iter_mut().find(|(_, others)| *others == seconds) {
            Some((firsts, _)) => firsts.push(first),
            None => groups.push((vec![first], seconds)),
        }
    }
    let exits = groups.into_iter().map(|(firsts, seconds)| Exit {
        how: say(&firsts, &seconds),
        controls: [firsts, seconds].concat(),
    });
    exits.collect()
}
/// Some buttons in words, or where they are too many to name, by where they are on the page.
fn any(controls: &Controls) -> String {
    if controls.len() > NAMED {
        let thumbs = |c: &&str| c.starts_with("dpad/") || c.starts_with("button_diamond/");
        return match controls.iter().all(thumbs) {
            true => "D-pad or face button".into(),
            false => "any outlined button".into(),
        };
    }
    let names: Vec<_> = controls.iter().map(|c| names::control(c)).collect();
    names.join(" or ")
}
