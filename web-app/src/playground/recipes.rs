//! Gestures the page performs by itself, each a short scene: get into a layer, use it, get out again.
//!
//! A scene is a script of physical inputs, run by the engine like any other input. So it shows what the layout does and
//! not what this file says it does, and the tests hold every line that is said against what then happened.
pub(super) mod exits;
mod list;
mod motion;
mod pads;
mod script;
pub(super) mod ways;

use super::{Playground, names};
use crate::demo::{Engine, Input, Layout, RecordedInput, presentation::own_name};
use exits::Exit;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use ways::Way;

/// What a scene is about, which is how the page sorts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Kind {
    /// A layer that is there for as long as something is held.
    Held,
    /// A layer that stays when everything is let go, until a gesture ends it.
    Stateful,
    /// An output by itself: no layer to be in afterwards.
    Motion,
}
impl Kind {
    pub const ALL: [Self; 3] = [Self::Held, Self::Stateful, Self::Motion];
    pub fn title(self) -> &'static str {
        match self {
            Self::Held => "Layers you hold",
            Self::Stateful => "Stateful layers",
            Self::Motion => "Trackpad gestures",
        }
    }
    pub fn note(self) -> &'static str {
        match self {
            Self::Held => "gone when you let go",
            Self::Stateful => "stay on until you leave",
            Self::Motion => "over when you lift",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Part {
    Enter,
    Use,
    Leave,
}
/// One line of a scene, from `at` until the next one: what the hand does, and what comes of it.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Beat {
    #[serde(skip)]
    pub at: u64,
    pub part: Part,
    pub act: String,
    pub result: String,
}
#[derive(Clone)]
pub(super) struct Recipe {
    pub name: &'static str,
    pub kind: Kind,
    /// A second input sequence shares the lesson name, but keeps its own engine index.
    pub choice: Option<String>,
    pub alternate: bool,
    /// The layer it is about, by its own name in the layout.
    pub layer: Option<&'static str>,
    pub beats: Vec<Beat>,
    pub steps: Vec<RecordedInput>,
    pub end: u64,
}
impl Recipe {
    pub fn all(layout: &std::sync::Arc<Layout>) -> Vec<Self> {
        list::of(layout)
    }
    fn option(mut self, label: impl Into<String>) -> Self {
        self.choice = Some(label.into());
        self
    }
    /// When the first line of this part begins.
    pub fn starts(&self, part: Part) -> Option<u64> {
        let beat = self.beats.iter().find(|beat| beat.part == part);
        beat.map(|beat| beat.at)
    }
    /// The layout as the scene has it at one moment, before what is done then.
    pub fn until(&self, engine: Engine, at: u64) -> Engine {
        let mut engine = engine;
        for step in self.steps.iter().filter(|step| step.at < at) {
            engine.advance_to(step.at);
            engine.input(&step.input);
        }
        engine.advance_to(at);
        engine
    }
    /// The ways out of the layer it is about, from where the scene begins to use it.
    pub fn ways_out(&self, engine: Engine) -> Vec<Way> {
        let Some((layer, at)) = self.layer.zip(self.starts(Part::Use)) else {
            return vec![];
        };
        ways::of(&self.until(engine, at), layer)
    }
    /// The line it is at, or how many there are once it is over.
    pub fn beat(&self, now: u64, playing: bool) -> usize {
        match playing {
            true => self.beats.iter().filter(|b| b.at <= now).count() - 1,
            false => self.beats.len(),
        }
    }
    /// Where each line ends: just before the next one begins, and the last with the scene.
    pub fn ends(&self) -> impl Iterator<Item = u64> + '_ {
        let next = self.beats.iter().skip(1).map(|b| b.at - 1);
        next.chain([self.end])
    }
    /// What the hand moves to leave: every control of the first line that does.
    fn leaves_by(&self) -> BTreeSet<&str> {
        let mut lines = self.beats.iter().skip_while(|b| b.part != Part::Leave);
        let from = lines.next().map_or(u64::MAX, |b| b.at);
        let to = lines.next().map_or(u64::MAX, |b| b.at);
        let steps = self.steps.iter().filter(|s| (from..to).contains(&s.at));
        steps.filter_map(|step| moved(&step.input)).collect()
    }
}
fn moved(input: &Input) -> Option<&str> {
    match input {
        Input::Button { control, .. } => Some(control),
        Input::Surface { source, .. } | Input::Trigger { source, .. } => Some(source),
        _ => None,
    }
}
/// The scene that is on the page, and the ways out of its layer.
pub(super) struct Watched {
    pub index: usize,
    pub recipe: Recipe,
    pub exits: Vec<Exit>,
    /// Which of them the scene takes.
    pub taken: Option<usize>,
    cues: Vec<Value>,
}
impl Watched {
    pub fn of(recipe: &Recipe, index: usize, engine: Engine) -> Self {
        let mut exits = exits::told(&recipe.ways_out(engine.fork()));
        let cues = recipe
            .beats
            .iter()
            .zip(recipe.ends())
            .map(|(beat, end)| {
                let steps = recipe
                    .steps
                    .iter()
                    .filter(|step| (beat.at..=end).contains(&step.at));
                let controls: BTreeSet<_> = steps.filter_map(|step| moved(&step.input)).collect();
                let sticks = super::labels::STICKS.iter().all(|s| controls.contains(s));
                let target = (beat.part == Part::Leave).then(|| {
                    let after = recipe.until(engine.fork(), end);
                    super::routes::destination(&after)
                });
                // The button/chord catalog has no analog travel. Include the
                // vertical exit demonstrated by this trace when it reaches Base.
                let steering = recipe.layer == Some("Steering")
                    && target.as_ref().is_some_and(|t| t["goal"] == "base")
                    && controls.contains("joystick");
                if steering {
                    exits.push(Exit {
                        controls: vec!["joystick"],
                        how: beat.act.clone(),
                    });
                }
                let routes = target.as_ref().and_then(|_| {
                    super::routes::preview(&recipe.until(engine.fork(), beat.at))
                });
                json!({"controls":controls, "sticks":sticks, "routes":routes, "vertical":steering.then_some("both"),
                   "target":target,"start":beat.at, "end":end})
            })
            .collect();
        let by = recipe.leaves_by();
        let taken = exits.iter().position(|exit| {
            let named = |control: &&str| exit.controls.iter().any(|c| stands_for(c, control));
            !by.is_empty() && by.iter().all(named)
        });
        Self {
            index,
            recipe: recipe.clone(),
            exits,
            taken,
            cues,
        }
    }
}
/// A trigger's pull is moved by its source, and pressed by its edge.
fn stands_for(exit: &str, control: &str) -> bool {
    exit == control || exit.strip_suffix("/edge") == Some(control)
}
impl Playground {
    /// The scenes to choose from, sorted by what they are about.
    pub(super) fn scenes(&self) -> Vec<Value> {
        let layers = &self.session.engine.layout.layers;
        let family = |name| {
            let ours = layers.iter().find(|l| own_name(&l.title) == name);
            ours.map(|l| names::family(&l.title))
        };
        let button = |(index, recipe): (usize, &Recipe)| {
            let layer = recipe.layer.filter(|_| recipe.kind != Kind::Motion);
            let tone = match recipe.name {
                "Center Click" => Some("middle"),
                "Mouse Buttons" => Some("mouse"),
                "Arrow Keys" => Some("arrow"),
                _ => layer.and_then(family),
            };
            let acts: Vec<_> = recipe.beats.iter().map(|b| b.act.as_str()).collect();
            let mut choices: Vec<_> = self
                .recipes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.name == recipe.name && r.choice.is_some())
                .map(|(i, r)| json!({"label":r.choice, "index":i}))
                .collect();
            // The two original right-side demonstrations keep their existing indices.
            if matches!(recipe.name, "Gamepad" | "Held Gyro") {
                choices.reverse();
            }
            let shortcut = match recipe.name {
                "Gyro Cursor" => "Select + R3".to_string(),
                "Steering" => "Start + L3".to_string(),
                "Mouse movement" => "Glide on the right pad".to_string(),
                "Gyro" => {
                    let [left, right] =
                        super::gestures::modifiers(&self.session.engine.layout).map(names::control);
                    format!("Tap {left} + {right}")
                }
                _ => acts[0].to_string(),
            };
            let id = match recipe.name {
                "Circle to scroll" => "scroll",
                "Swipe for keys" => "swipe",
                "Mouse movement" => "pointer",
                _ => tone.unwrap_or_default(),
            };
            json!({"id":id,"index": index, "name": recipe.name, "how": acts.join(" › "), "tone": tone, "choices":choices, "shortcut":shortcut})
        };
        let group = |kind: Kind| {
            let ours = self.recipes.iter().enumerate();
            let ours = ours.filter(|(_, recipe)| {
                recipe.kind == kind
                    && !recipe.alternate
                    && (kind != Kind::Motion
                        || matches!(
                            recipe.name,
                            "Circle to scroll" | "Swipe for keys" | "Mouse movement"
                        ))
            });
            let ours: Vec<_> = ours.map(button).collect();
            json!({"kind": kind, "title": kind.title(), "note": kind.note(), "scenes": ours})
        };
        let mut groups: Vec<_> = Kind::ALL.into_iter().map(group).collect();
        groups.push(motion::buttons(&self.recipes, &self.session.engine.layout));
        groups
    }
    /// The scene on the page: its lines, where it is, and the ways out for as long as there is something to leave.
    pub(super) fn scene(&self) -> Option<Value> {
        let watched = self.watched.as_ref()?;
        let recipe = &watched.recipe;
        let (engine, playing) = (&self.session.engine, self.session.replaying);
        let at = recipe.beat(engine.now, playing);
        let entered = recipe.beats.get(at).is_some_and(|b| b.part != Part::Enter);
        let open = entered && recipe.layer.is_some_and(|layer| engine.wears(layer));
        Some(
            json!({"index": watched.index, "name": recipe.name, "playing": playing, "at": at, "begun": engine.now > 0,
            "beats": recipe.beats, "cue": watched.cues.get(at), "exits": watched.exits, "taken": watched.taken, "open": open}),
        )
    }
}
