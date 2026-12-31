//! Exits from the live stack, using the same probes as the Guide.
use super::{
    LATCH, Move, Plan, Playground, Thumb,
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
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Gesture(Way),
    Vertical(i8),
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
    fn instruction(self) -> Exit {
        match self {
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
    fn plan(self, play: &Playground) -> Plan {
        let mut p = Plan::new(&play.session.engine, &play.hands);
        let down = |c: &str| Move::Hold(c.into(), EXIT.into());
        let up = |c: &str| Move::LetGo(c.into(), EXIT.into());
        let lift = |s: &str| Move::Lift(s.into(), EXIT.into());
        match self {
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
    // Probe the entire move including the return to neutral. A real finger can
    // only be lifted by its owner, so describe that release without scheduling it.
    fn route(self, play: &Playground, layer: &str) -> Option<Route> {
        let mut after = self.plan(play).settled(500);
        let owned = match self {
            Self::Gesture(Way::LetGo(c)) => play.hands.latched().any(|l| l == c),
            Self::Gesture(Way::Lift(s)) => play.hands.parked().any(|l| l == s),
            _ => true,
        };
        let mut manual = !owned || play.live || play.session.replaying;
        if after.wears(layer) {
            if !self.release() {
                return None;
            }
            if let Self::Gesture(way) = self {
                after = way.after(&play.session.engine);
                manual = true;
            }
        }
        let goal = top(&after);
        if goal == top(&play.session.engine) || after.error.is_some() {
            return None;
        }
        let vertical = match self {
            Self::Vertical(-1) => Some("up"),
            Self::Vertical(_) => Some("down"),
            _ => None,
        };
        Some(Route {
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

pub(super) fn current(play: &Playground) -> Option<Routes> {
    let engine = &play.session.engine;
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
            if let Some(route) = Action::Vertical(sign).route(play, layer) {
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
        if let Some(route) = Action::Gesture(way).route(play, layer) {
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
        self.schedule(Some(action.plan(self)));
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
