//! Exits from the live stack, using the same probes as the Guide.
use super::{
    Hands, LATCH, Move, Plan, Playground, Thumb,
    gestures::{HOLDS, MODES, shown},
    labels::STICKS,
    names,
    recipes::{
        exits,
        ways::{self, Way},
    },
};
use crate::demo::Engine;
use exits::Exit;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize, PartialEq)]
pub(super) struct Routes {
    goal: &'static str,
    name: String,
    ways: Vec<Route>,
}
#[derive(Serialize, PartialEq)]
struct Route {
    #[serde(flatten)]
    exit: Exit,
    goal: &'static str,
    name: String,
    sticks: bool,
    vertical: Option<&'static str>,
    manual: bool,
    kind: &'static str,
    output: Option<String>,
    during: Option<Value>,
    /// Equal destinations alone do not imply the same remaining modifiers.
    stack: Vec<usize>,
    #[serde(skip)]
    action: Action,
}

fn top(engine: &Engine) -> &'static str {
    HOLDS
        .into_iter()
        .chain(MODES)
        .find(|goal| shown(engine, goal) == "top")
        .unwrap_or("base")
}
fn label(goal: &str) -> String {
    names::named(goal).map_or("Base".into(), |name| names::output(name).0)
}

const EXIT: &str = "exit";
const HOLD_MS: u64 = 350;
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Gesture(Way),
    Vertical(i8),
    Hold(&'static str),
}

fn push(s: &str, y: f64, amount: f64) -> Move {
    let x = if y != 0. {
        0.
    } else if s == STICKS[0] {
        -0.95
    } else {
        0.95
    };
    Move::Thumb(
        s.into(),
        EXIT.into(),
        Thumb {
            position: [x * amount, y * amount],
            press: true,
        },
    )
}

fn deflect(plan: &mut Plan, vertical: f64) -> &mut Plan {
    let sticks = if vertical == 0. {
        &STICKS[..]
    } else {
        &STICKS[..1]
    };
    for i in 1..=6 {
        for stick in sticks {
            plan.act(push(stick, vertical, f64::from(i) / 6.));
        }
        plan.wait(12);
    }
    plan.wait(100);
    for stick in sticks {
        plan.act(Move::Lift((*stick).into(), EXIT.into()));
    }
    plan
}

impl Action {
    fn kind(self) -> &'static str {
        match self {
            Self::Hold(_) => "hold",
            Self::Vertical(_) => "vertical",
            Self::Gesture(way) => match way {
                Way::LetGo(_) => "release",
                Way::Lift(_) => "lift",
                Way::Press(_) => "press",
                Way::Sticks => "sticks",
                Way::Modifiers(_) => "modifiers",
                Way::Click(..) => "click",
                Way::Lean(..) => "lean",
            },
        }
    }
    fn instruction(self) -> Exit {
        match self {
            Self::Hold(control) => Exit {
                controls: vec![control],
                how: format!("Hold {}, then release", names::control(control)),
            },
            Self::Vertical(sign) => Exit {
                controls: vec![STICKS[0]],
                how: format!(
                    "Push left stick fully {}",
                    if sign < 0 { "up" } else { "down" }
                ),
            },
            Self::Gesture(way) => {
                let mut exit = exits::told(&[way]).remove(0);
                match way {
                    Way::LetGo(c) => exit.how = format!("Release {}", names::control(c)),
                    Way::Lift(c) => {
                        exit.how = format!("Lift thumb from {}", names::control(c).to_lowercase())
                    }
                    _ => {}
                }
                exit
            }
        }
    }
    fn release(self) -> bool {
        matches!(self, Self::Gesture(Way::LetGo(_) | Way::Lift(_)))
    }
    fn plan(self, engine: &Engine, hands: &Hands) -> Plan {
        let mut p = Plan::new(engine, hands);
        let down = |c: &str| Move::Hold(c.into(), EXIT.into());
        let up = |c: &str| Move::LetGo(c.into(), EXIT.into());
        let lift = |s: &str| Move::Lift(s.into(), EXIT.into());
        match self {
            Self::Hold(c) => p.act(down(c)).wait(HOLD_MS).act(up(c)),
            Self::Vertical(sign) => deflect(&mut p, sign.into()),
            Self::Gesture(way) => match way {
                Way::LetGo(c) => p.act(Move::LetGo(c.into(), LATCH.into())),
                Way::Lift(s) => p.act(Move::Lift(s.into(), LATCH.into())),
                Way::Press(c) => p.act(down(c)).wait(80).act(up(c)),
                Way::Sticks => deflect(&mut p, 0.),
                Way::Modifiers([l, r]) => p
                    .act(down(l))
                    .wait(40)
                    .act(down(r))
                    .wait(50)
                    .act(up(r))
                    .wait(30)
                    .act(up(l)),
                Way::Click(menu, c) => p
                    .act(down(menu))
                    .wait(60)
                    .act(down(c))
                    .wait(70)
                    .act(up(c))
                    .wait(60)
                    .act(up(menu)),
                Way::Lean(s, c) => p
                    .act(push(s, 0., 1.))
                    .wait(40)
                    .act(down(c))
                    .wait(70)
                    .act(up(c))
                    .act(lift(s)),
            },
        };
        p
    }
    fn output(self, after: &Engine) -> Option<String> {
        if let Self::Gesture(Way::Press(c)) = self {
            after
                .output
                .events
                .iter()
                .find(|e| {
                    matches!(e.kind.as_str(), "down" | "tap" | "carry")
                        && e.from.iter().any(|id| id == c)
                })
                .map(|e| names::output(&e.detail).0)
        } else {
            None
        }
    }
    // Probe the entire move including the return to neutral. A real finger can
    // only be lifted by its owner, so describe that release without scheduling it.
    fn route(self, state: &Origin, layer: &str) -> Option<Route> {
        let Origin {
            engine,
            hands,
            manual,
        } = *state;
        let mut after = self.plan(engine, hands).settled(500);
        let owned = match self {
            Self::Gesture(Way::LetGo(c)) => hands.latched().any(|l| l == c),
            Self::Gesture(Way::Lift(s)) => hands.parked().any(|l| l == s),
            _ => true,
        };
        let mut manual = !owned || manual;
        if after.wears(layer) {
            // The other modifier dismisses the cursor on press, but tapping it
            // toggles Gyro and can restore the cursor. Probe a complete hold.
            if let Self::Gesture(Way::Press(c)) = self
                && super::gestures::modifiers(&engine.layout).contains(&c)
            {
                return Self::Hold(c).route(state, layer);
            }
            if !self.release() {
                return None;
            }
            if let Self::Gesture(way) = self {
                after = way.after(engine);
                manual = true;
            }
        }
        let goal = top(&after);
        if goal == top(engine) || after.error.is_some() {
            return None;
        }
        let vertical = match self {
            Self::Vertical(-1) => Some("up"),
            Self::Vertical(_) => Some("down"),
            _ => None,
        };
        let during = if let Self::Hold(c) = self {
            let mut p = Plan::new(engine, hands);
            p.act(Move::Hold(c.into(), EXIT.into()));
            Some(destination(&p.settled(HOLD_MS)))
        } else {
            None
        };
        Some(Route {
            kind: self.kind(),
            output: self.output(&after),
            during,
            exit: self.instruction(),
            goal,
            name: label(goal),
            manual,
            stack: after.stack.clone(),
            vertical,
            sticks: matches!(self, Self::Gesture(Way::Sticks | Way::Lean(..))),
            action: self,
        })
    }
}

struct Origin<'a> {
    engine: &'a Engine,
    hands: &'a Hands,
    manual: bool,
}
pub(super) fn current(play: &Playground) -> Option<Routes> {
    discover(Origin {
        engine: &play.session.engine,
        hands: &play.hands,
        manual: play.live || play.session.replaying,
    })
}
/// Freeze options at the start of each exit, before the scripted input.
pub(super) fn preview(engine: &Engine) -> Option<Routes> {
    discover(Origin {
        engine,
        hands: &Hands::resting(engine),
        manual: true,
    })
}
fn discover(state: Origin) -> Option<Routes> {
    let engine = state.engine;
    let goal = top(engine);
    let layer = names::named(goal)?;
    // A pending timer is not a way out. Avoid attributing a timeout to
    // every button pressed during the window.
    if engine.next_deadline().is_some() && !engine.attempt(&[], 500).wears(layer) {
        return None;
    }
    let mut ways: Vec<Route> = vec![];
    if goal == "steering" {
        for sign in [-1, 1] {
            if let Some(route) = Action::Vertical(sign).route(&state, layer) {
                if let Some(first) = ways.first_mut().filter(|r| r.goal == route.goal) {
                    first.vertical = Some("both");
                    first.exit.how.push_str(" or down");
                } else {
                    ways.push(route);
                }
            }
        }
    }
    for way in ways::of(engine, layer) {
        if let Some(route) = Action::Gesture(way).route(&state, layer) {
            ways.push(route);
        }
    }
    ways.sort_by_key(|way| (!way.action.release(), way.vertical.is_none() && !way.sticks));
    (!ways.is_empty()).then(|| Routes {
        goal,
        name: label(goal),
        ways,
    })
}

impl Playground {
    /// Try one of a lesson's exits in isolation. Start at the same instant
    /// as the route probe, before the scripted action, even during playback.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn branch(&self, line: usize, index: usize) -> Option<Self> {
        let recipe = &self.watched.as_ref()?.recipe;
        let at = recipe.beats.get(line)?.at;
        let engine = recipe.until(Engine::new(self.session.engine.layout.clone()), at);
        let action = preview(&engine)?.ways.get(index)?.action;
        // Reuse the loaded layout data. An exit has no lesson of its own.
        let mut trial = Self::empty(self.catalog.clone(), self.selection, vec![]);
        trial.skipped = engine.output.sequence;
        trial.scale(self.session.scale);
        trial.session.engine = engine;
        trial.session.stop_at(at);
        trial.hands = Hands::resting(&trial.session.engine);
        trial.schedule(Some(action.plan(&trial.session.engine, &trial.hands)));
        trial.exiting = true;
        trial.look();
        Some(trial)
    }

    pub fn play_exit(&mut self, revision: u64, index: usize) {
        if self.live
            || self.session.replaying
            || !self.queue.is_empty()
            || self.route_revision != revision
        {
            return;
        }
        let fresh = current(self);
        if fresh != self.exits {
            self.moment = None;
            self.look();
            return;
        }
        let Some(route) = fresh
            .as_ref()
            .and_then(|r| r.ways.get(index))
            .filter(|r| !r.manual)
        else {
            return;
        };
        let action = route.action;
        if self.session.paused {
            self.pause(false);
            self.moment = None;
            self.look();
            if self.route_revision != revision {
                return;
            }
        }
        self.schedule(Some(action.plan(&self.session.engine, &self.hands)));
        self.exiting = true;
        self.look();
    }
    pub(super) fn cancel_exit(&mut self) {
        if self.exiting {
            self.exiting = false;
            self.queue.clear();
            self.let_go(EXIT);
        }
    }
}

pub(super) fn destination(engine: &Engine) -> Value {
    let goal = top(engine);
    json!({"goal":goal,"name":label(goal)})
}
