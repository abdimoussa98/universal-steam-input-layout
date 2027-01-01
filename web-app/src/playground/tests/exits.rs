//! The ways out of a layer that the page outlines: that they are the layout's, and that a scene takes one of them.
use super::on_each_layout;
use crate::{
    demo::Engine,
    playground::recipes::{
        Part, Recipe, Watched,
        ways::{self, Way},
    },
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Truth {
    controller: String,
    #[serde(default = "crate::demo::always")]
    gyro: String,
    variant: String,
    layers: BTreeMap<String, BTreeSet<String>>,
    alternate: BTreeMap<String, BTreeSet<String>>,
}
fn in_words(way: &Way) -> String {
    match way {
        Way::LetGo(control) => format!("let go {control}"),
        Way::Lift(source) => format!("lift {source}"),
        Way::Press(control) => format!("press {control}"),
        Way::Sticks => "sticks".into(),
        Way::Modifiers(_) => "modifiers".into(),
        Way::Click(menu, stick) => format!("click {menu} {stick}"),
        Way::Lean(stick, button) => format!("lean {stick} {button}"),
    }
}
/// The exits against `tools/demo_exits.py`, which finds them in the reviewed Python simulator by gestures of its own.
#[test]
fn the_ways_out_are_those_of_the_python_simulator() {
    let truth = include_str!("../../../tests/fixtures/demo-exits.json");
    let truth: Vec<Truth> = serde_json::from_str(truth).unwrap();
    on_each_layout(|index, layout| {
        let truth = &truth[index];
        assert_eq!(
            (&layout.controller, &layout.gyro, &layout.variant),
            (&truth.controller, &truth.gyro, &truth.variant)
        );
        let mut shown = BTreeSet::new();
        for recipe in Recipe::all(layout) {
            let Some(layer) = recipe.layer else { continue };
            let ways = recipe.ways_out(Engine::new(layout.clone()));
            let ways: BTreeSet<_> = ways.iter().map(in_words).collect();
            let reference = if recipe.alternate {
                truth.alternate.get(layer)
            } else {
                None
            };
            assert_eq!(
                &ways,
                reference.unwrap_or(&truth.layers[layer]),
                "{} · {}",
                layout.label(),
                recipe.name
            );
            shown.insert(layer);
        }
        let known: BTreeSet<_> = truth.layers.keys().map(String::as_str).collect();
        assert_eq!(
            shown,
            known,
            "{}: every layer has its scene",
            layout.label()
        );
    });
}
/// What is found where the scene begins to use its layer holds for as long as it does, and the scene takes one of them.
#[test]
fn the_ways_out_stay_the_same_until_one_is_taken() {
    on_each_layout(|_, layout| {
        for (index, recipe) in Recipe::all(layout).iter().enumerate() {
            let case = format!("{} · {}", layout.label(), recipe.name);
            let fresh = || Engine::new(layout.clone());
            let Some(layer) = recipe.layer else {
                assert!(recipe.ways_out(fresh()).is_empty(), "{case}");
                // A direct output can have a release cue without a layer exit.
                let watched = Watched::of(recipe, index, fresh());
                assert_eq!(watched.taken, None, "{case}");
                for release in recipe.beats.iter().filter(|b| b.part == Part::Leave) {
                    assert!(
                        release.act.starts_with("Release") || release.act.starts_with("Lift"),
                        "{case}"
                    );
                }
                continue;
            };
            let watched = Watched::of(recipe, index, fresh());
            assert!(watched.taken.is_some(), "{case}: {:?}", watched.exits);
            let leave = recipe.starts(Part::Leave).unwrap();
            let before = recipe.until(fresh(), leave);
            let (first, last) = (recipe.ways_out(fresh()), ways::of(&before, layer));
            // A thumb that came to rest since can lift, which is one way more.
            let lost: Vec<_> = first.iter().filter(|way| !last.contains(way)).collect();
            assert!(lost.is_empty(), "{case}: {lost:?}");
        }
    });
}

#[test]
fn cursor_exit_choices_match_the_hand_and_the_current_step() {
    use super::hands::Table;
    use crate::playground::gestures::modifiers;
    on_each_layout(|index, layout| {
        let mut table = Table::on(index);
        let sides = modifiers(layout);
        for (i, recipe) in Recipe::all(layout).iter().enumerate() {
            if recipe.name != "Held Gyro Cursor" {
                continue;
            }
            let side = usize::from(recipe.alternate);
            let at = recipe
                .beats
                .iter()
                .position(|b| b.part == Part::Leave)
                .unwrap();
            table.play.play(i);
            table.play.go_to(at);
            let view = table.play.view(0, 0);
            let routes = &view["scene"]["cue"]["routes"];
            assert_eq!(routes["goal"], "temp");
            let ways = routes["ways"].as_array().unwrap();
            let of = |kind: &str| ways.iter().find(|w| w["kind"] == kind).unwrap();
            assert_eq!(of("release")["controls"][0], sides[side]);
            let hold = of("hold");
            assert_eq!(hold["controls"][0], sides[1 - side]);
            assert_eq!(hold["during"]["goal"], "mod2");
            assert_eq!(hold["goal"], ["mod0", "mod1"][side]);
            let presses: Vec<_> = ways.iter().filter(|w| w["kind"] == "press").collect();
            assert_eq!(presses.len(), 12);
            for press in &presses {
                assert_eq!(press["stack"], presses[0]["stack"], "{press}");
                assert!(press["output"].is_string(), "{press}");
            }
            let a = presses
                .iter()
                .find(|w| w["controls"][0] == "button_diamond/button_a")
                .unwrap();
            assert_eq!(a["output"], ["G", "H"][side]);
            table.play.go_to(at + 1);
            assert_eq!(
                table.play.view(0, 0)["scene"]["cue"]["routes"]["goal"],
                hold["goal"]
            );
        }
    });
}
