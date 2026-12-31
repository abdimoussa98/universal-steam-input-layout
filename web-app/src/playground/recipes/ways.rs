//! What ends a layer, found by trying everything a hand could do about it on a copy of the engine. So what the page
//! outlines is what the layout does. `tools/demo_exits.py` asks the Python simulator the same.
use crate::{
    demo::{
        Engine, Input,
        presentation::{Role, own_name},
    },
    playground::{
        gestures::{L3, MODES, R3, SELECT, START, modifiers},
        labels::{BUTTONS, PADS, STICKS, lift, thumb},
        names,
    },
};
use std::collections::BTreeSet;

type Control = &'static str;
type Steps = Vec<(u64, Input)>;

/// One way out, as small as it can be: what does it alone, else what only does it together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    LetGo(Control),
    /// A thumb off a stick or a pad.
    Lift(Control),
    Press(Control),
    /// Both sticks pushed out.
    Sticks,
    /// A quick tap of both modifiers.
    Modifiers([Control; 2]),
    /// A stick clicked while a menu button is held.
    Click(Control, Control),
    /// A stick pushed out, and a button with it.
    Lean(Control, Control),
}

/// How far a thumb pushes a stick out.
const OUT: f64 = 0.95;
/// A press that ends a layer does so at once.
const AT_ONCE: u64 = 40;
/// Letting go can leave a window behind, which closes first.
const SETTLE: u64 = 500;

/// Every way out of this layer from here, or none if it isn't on.
pub(crate) fn of(engine: &Engine, layer: &str) -> Vec<Way> {
    if !engine.wears(layer) {
        return vec![];
    }
    let known = engine.layout.controls();
    let mut search = Search {
        engine,
        layer,
        buttons: BUTTONS.into_iter().filter(|c| known.contains(*c)).collect(),
    };
    let mut found = search.letting_go();
    let presses = search.presses();
    // What does it alone would do it in company too.
    search.buttons.retain(|c| !presses.contains(c));
    found.extend(presses.into_iter().map(Way::Press));
    found.extend(search.sticks());
    found.extend(search.modifiers());
    found.extend(search.clicks());
    found.extend(search.leans());
    found
}
struct Search<'a> {
    engine: &'a Engine,
    layer: &'a str,
    /// What is still to be tried, in company of something else at last.
    buttons: Vec<Control>,
}
impl Search<'_> {
    /// Whether this ends the layer and leads back, and not on to another mode.
    fn ends(&self, way: Way) -> bool {
        let after = way.after(self.engine);
        let before: BTreeSet<_> = self.engine.stack_titles().into_iter().collect();
        let mode = |title: &str| {
            MODES
                .iter()
                .any(|m| names::named(m) == Some(own_name(title)))
        };
        let further = |title: &&str| Role::of(title) == Role::Switch || mode(title);
        let titles = after.stack_titles();
        let mut came = titles.iter().filter(|title| !before.contains(**title));
        !after.wears(self.layer) && !came.any(further)
    }
    fn held(&self, control: &str) -> bool {
        self.engine.held.contains(control)
    }
    fn free(&self) -> impl Iterator<Item = Control> {
        self.buttons.iter().copied().filter(|c| !self.held(c))
    }
    fn letting_go(&self) -> Vec<Way> {
        let held = self.buttons.iter().copied().filter(|c| self.held(c));
        let buttons = held.filter(|c| self.ends(Way::LetGo(c)));
        let surfaces = &self.engine.surfaces;
        let touched = |s: &Control| surfaces.get(*s).is_some_and(|s| s.touching);
        let thumbs = STICKS.into_iter().chain(PADS).filter(touched);
        let thumbs = thumbs.filter(|s| self.ends(Way::Lift(s)));
        buttons
            .map(Way::LetGo)
            .chain(thumbs.map(Way::Lift))
            .collect()
    }
    fn presses(&self) -> Vec<Control> {
        let ends = |c: &Control| self.ends(Way::Press(c));
        self.free().filter(ends).collect()
    }
    fn sticks(&self) -> Option<Way> {
        let alone = STICKS.map(|stick| vec![(0, out(stick))]);
        let ends = |steps: &Steps| !self.engine.attempt(steps, AT_ONCE).wears(self.layer);
        (self.ends(Way::Sticks) && !alone.iter().any(ends)).then_some(Way::Sticks)
    }
    fn modifiers(&self) -> Option<Way> {
        let both = modifiers(&self.engine.layout);
        let free = self.free().filter(|c| both.contains(c)).count() == 2;
        (free && self.ends(Way::Modifiers(both))).then_some(Way::Modifiers(both))
    }
    fn clicks(&self) -> Vec<Way> {
        self.pairs(&[SELECT, START], &[L3, R3], |menu, stick| {
            let way = Way::Click(menu, stick);
            self.ends(way).then_some(way)
        })
    }
    fn leans(&self) -> Vec<Way> {
        let alone = STICKS.map(|stick| {
            let steps = [(0, out(stick)), (110, lift(stick, [0.; 2]))];
            !self.engine.attempt(&steps, SETTLE).wears(self.layer)
        });
        self.pairs(&STICKS, &BUTTONS, |stick, button| {
            if alone[usize::from(stick == STICKS[1])] {
                return None;
            }
            let way = Way::Lean(stick, button);
            self.ends(way).then_some(way)
        })
    }
    /// Each of these with each of those, where both are still to be tried.
    fn pairs(
        &self,
        firsts: &[Control],
        seconds: &[Control],
        way: impl Fn(Control, Control) -> Option<Way>,
    ) -> Vec<Way> {
        let free: Vec<_> = self.free().collect();
        let open = |c: &&Control| STICKS.contains(*c) || free.contains(*c);
        let firsts = firsts.iter().filter(open);
        let pairs = firsts.flat_map(|a| seconds.iter().filter(open).map(move |b| (*a, *b)));
        pairs.filter_map(|(a, b)| way(a, b)).collect()
    }
}
fn down(control: &str) -> Input {
    Input::control(control, true)
}
fn up(control: &str) -> Input {
    Input::control(control, false)
}
fn out(stick: &str) -> Input {
    thumb(stick, [OUT, 0.], false)
}

impl Way {
    /// The same inputs determine both availability and destination.
    pub(crate) fn after(self, engine: &Engine) -> Engine {
        let (steps, wait) = match self {
            Self::LetGo(c) => (vec![(0, up(c))], SETTLE),
            Self::Lift(s) => (vec![(0, lift(s, [0.; 2]))], SETTLE),
            Self::Press(c) => (vec![(0, down(c))], AT_ONCE),
            Self::Sticks => (STICKS.map(|stick| (0, out(stick))).into(), AT_ONCE),
            Self::Modifiers([l, r]) => (
                vec![(0, down(l)), (40, down(r)), (50, up(r)), (30, up(l))],
                SETTLE,
            ),
            Self::Click(menu, stick) => (
                vec![
                    (0, down(menu)),
                    (60, down(stick)),
                    (70, up(stick)),
                    (60, up(menu)),
                ],
                SETTLE,
            ),
            Self::Lean(stick, c) => (vec![(0, out(stick)), (40, down(c))], AT_ONCE),
        };
        engine.attempt(&steps, wait)
    }
}
