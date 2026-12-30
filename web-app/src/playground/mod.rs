//! The playground: one layout running live, what its page shows of it, and what hands do to it. No drawing here.
mod aim;
mod gestures;
mod hands;
mod hardware;
mod labels;
mod names;
mod rail;
mod recipes;
mod routes;
mod story;
#[cfg(test)]
mod tests;
mod view;
mod walk;

use crate::demo::{Catalog, Engine, Input, Layout, Phase, Session};
use gestures::{MODES, Plan};
use hands::{Hands, LATCH, Move, PAD, Thumb};
use hardware::{GYRO, Real};
use labels::Labels;
use recipes::{Recipe, Watched};
use std::collections::{BTreeSet, VecDeque};

/// Several controls at once, so that a real controller always has one of them.
const ALL: &str = "switch/left_bumper";
/// The layouts' windows are over in a few hundred milliseconds, so the page starts slow enough to follow them.
const SLOW: u8 = 8;
const SLOWEST: u8 = 64;
/// From the end of one tap to the end of the next, where the two are a double tap.
const AGAIN_MS: u64 = 500;

/// What the labels depend on. While it stays the same, so do they.
#[derive(PartialEq)]
struct Moment {
    stack: Vec<usize>,
    held: BTreeSet<String>,
    /// Which binds run, not their turn: one that comes again every frame changes nothing.
    binds: Vec<(usize, Phase, bool)>,
    queued: bool,
    waiting: Option<u64>,
}
/// A layer the page can bring up for you, and how you would do it yourself.
struct Chip {
    goal: &'static str,
    how: String,
    possible: bool,
}
pub struct Playground {
    catalog: Catalog,
    selection: usize,
    session: Session,
    hands: Hands,
    /// Moves still to come, by the layout's clock.
    queue: VecDeque<(u64, Move)>,
    real: Real,
    bias: [i32; 3],
    /// How the controller was turned when the gyro came on. While it is off there is nothing to read.
    aimed: Option<[f64; 3]>,
    /// A real controller plays, so the drawn one only shows.
    live: bool,
    /// How many times slower than life the drawn controller plays.
    slow: u8,
    /// The stick that was tapped last, and when.
    tapped: Option<(String, u64)>,
    labels: Labels,
    moment: Option<Moment>,
    revision: u64,
    chips: Vec<Chip>,
    exits: Option<routes::Routes>,
    route_revision: u64,
    recipes: Vec<Recipe>,
    watched: Option<Watched>,
    /// Where the scene is to stop by itself.
    stop: Option<u64>,
    /// The last event before the line it was taken to: nobody wants to see or hear all of those at once.
    skipped: u64,
    /// Counts fresh starts, after which the log begins again.
    epoch: u64,
    ways: rail::Ways,
    story: story::Story,
}
impl Playground {
    pub fn new() -> Self {
        let catalog = Layout::catalog().expect("validated executable catalog");
        let layout = catalog[0].clone();
        let mut playground = Self {
            session: Session::new(layout.clone()),
            catalog,
            selection: 0,
            hands: Hands::default(),
            queue: VecDeque::new(),
            real: Real::default(),
            bias: [0; 3],
            aimed: None,
            live: false,
            slow: SLOW,
            tapped: None,
            labels: Labels::default(),
            moment: None,
            revision: 0,
            chips: vec![],
            exits: None,
            route_revision: 0,
            recipes: Recipe::all(&layout),
            watched: None,
            stop: None,
            skipped: 0,
            epoch: 0,
            ways: Default::default(),
            story: Default::default(),
        };
        playground.scale(SLOW);
        playground.look();
        playground
    }
    pub fn choose(&mut self, index: usize) {
        let Some(layout) = self.catalog.get(index).cloned() else {
            return;
        };
        self.selection = index;
        self.recipes = Recipe::all(&layout);
        let scale = self.session.scale;
        self.session = Session::new(layout);
        self.session.scale = scale;
        self.labels = Labels::default();
        self.chips.clear();
        self.reset();
    }
    pub fn reset(&mut self) {
        self.session.reset();
        self.clean();
    }
    fn clean(&mut self) {
        self.hands = Hands::default();
        self.queue.clear();
        self.real.last = None;
        self.tapped = None;
        self.watched = None;
        self.stop = None;
        self.skipped = 0;
        self.moment = None;
        self.story = Default::default();
        self.ways = Default::default();
        self.epoch += 1;
        self.look();
    }
    /// A real controller takes over from the drawn one, or gives it back. A real hand plays at full speed.
    pub fn set_live(&mut self, live: bool) {
        if self.live != live {
            self.live = live;
            self.real = Real::default();
            self.session.scale = if live { 1 } else { self.slow };
            self.reset();
        }
    }
    pub fn tick(&mut self, wall: f64) {
        let end = self.session.clock(wall);
        let end = self.until_stop(end);
        self.run_to(end);
        self.look();
    }
    fn run_to(&mut self, end: u64) {
        while self.queue.front().is_some_and(|(at, _)| *at <= end) {
            if let Some((at, change)) = self.queue.pop_front() {
                self.session.run_to(at);
                for input in self.hands.apply(&change, &self.session.engine) {
                    self.session.send(input);
                }
            }
        }
        self.session.run_to(end);
    }
    /// The page was asleep. Its fingers are gone, and the time it missed didn't pass.
    pub fn wake(&mut self) {
        self.session.wake();
    }
    pub fn scale(&mut self, scale: u8) {
        self.session.scale = scale.clamp(1, SLOWEST);
        if !self.live {
            self.slow = self.session.scale;
        }
    }
    /// A hand on the drawn controller ends whatever plays by itself. It may play this control unless a real one does.
    fn take_over(&mut self, control: &str) -> bool {
        if self.session.replaying {
            self.reset();
        }
        self.watched = None;
        self.free(control)
    }
    fn perform(&mut self, change: Move) {
        for input in self.hands.apply(&change, &self.session.engine) {
            self.session.input(input);
        }
        self.look();
    }
    pub fn hold(&mut self, control: &str, hand: &str) {
        if self.take_over(control) {
            self.perform(Move::Hold(control.into(), hand.into()));
        }
    }
    /// A thumb on a stick or a pad: where it is, and whether it presses, which leans a stick, or only touches.
    pub fn thumb(&mut self, source: &str, hand: &str, position: [f64; 2], press: bool) {
        let touch = !press && source.ends_with("joystick");
        let control = if touch {
            &format!("{source}/touch")
        } else {
            source
        };
        if self.take_over(control) {
            let thumb = Thumb { position, press };
            self.perform(Move::Thumb(source.into(), hand.into(), thumb));
        }
    }
    /// This hand lets go of everything it holds.
    pub fn let_go(&mut self, hand: &str) {
        for change in self.hands.leaving(hand) {
            self.perform(change);
        }
    }
    /// Every hand but the latches lets go, as when the page loses the pointer.
    pub fn let_go_all(&mut self) {
        for hand in self.hands.names() {
            if hand != LATCH && hand != PAD {
                self.let_go(&hand);
            }
        }
    }
    /// Keep a control held until the next time.
    pub fn latch(&mut self, control: &str) {
        let latched = self.hands.latched().any(|c| c == control);
        if latched {
            self.perform(Move::LetGo(control.into(), LATCH.into()));
        } else {
            self.hold(control, LATCH);
        }
    }
    /// A finger that only touched a stick leaves it. After a double tap that has the gyro on, its thumb stays, as with
    /// `park`: whoever has one mouse can then take hold of the controller and aim.
    pub fn untouch(&mut self, source: &str, hand: &str) {
        let now = self.session.engine.now;
        let again = |(last, at): (String, u64)| last == source && now - at <= AGAIN_MS;
        if self.tapped.take().is_some_and(again) && self.session.engine.gyro_open() {
            self.thumb(source, LATCH, [0.; 2], false);
        } else {
            self.tapped = Some((source.into(), now));
        }
        self.let_go(hand);
    }
    /// Leave a thumb where it is on a stick or a pad until the next time.
    pub fn park(&mut self, source: &str, position: [f64; 2], press: bool) {
        let parked = self.hands.parked().any(|s| s == source);
        if parked {
            self.perform(Move::Lift(source.into(), LATCH.into()));
        } else {
            self.thumb(source, LATCH, position, press);
        }
    }
    /// A hardware session can only be handed back to the page from neutral.
    pub(crate) fn can_navigate(&self) -> bool {
        let engine = &self.session.engine;
        self.queue.is_empty() && (!self.live || (engine.held.is_empty() && engine.stack.len() == 1))
    }
    /// Bring a layer up, or take it away if it is up, by the gesture a hand would do.
    pub fn goto(&mut self, goal: &str) {
        if !self.queue.is_empty() || !self.chips.iter().any(|c| c.goal == goal && c.possible) {
            return; // It is on its way.
        }
        let lit = gestures::lit(&self.session.engine, &self.hands, goal);
        if self.start_plan(ALL) {
            let plan = gestures::reach(&self.session.engine, &self.hands, goal, lit);
            self.schedule(plan);
        }
    }
    /// Press a button for a moment.
    pub fn click(&mut self, control: &str) {
        if self.start_plan(control) {
            let plan = gestures::click(&self.session.engine, &self.hands, control);
            self.schedule(Some(plan));
        }
    }
    /// Swipe a pad up, right, down or left.
    pub fn flick(&mut self, source: &str, way: usize) {
        if self.start_plan(source) && way < 4 {
            let way = [[0., -1.], [1., 0.], [0., 1.], [-1., 0.]][way];
            let plan = gestures::flick(&self.session.engine, &self.hands, source, way);
            self.schedule(Some(plan));
        }
    }
    fn start_plan(&mut self, control: &str) -> bool {
        let free = self.take_over(control);
        if self.session.paused {
            self.pause(false);
        }
        self.queue.clear();
        gestures::OWN.into_iter().for_each(|hand| self.let_go(hand));
        free
    }
    fn schedule(&mut self, plan: Option<Plan>) {
        let now = self.session.engine.now;
        let steps = plan.into_iter().flat_map(|plan| plan.steps);
        self.queue
            .extend(steps.map(|(ms, change)| (now + ms, change)));
    }
    /// Turn the controller, in degrees of pitch, yaw and roll.
    pub fn motion(&mut self, degrees: [f64; 3], duration_ms: u64) {
        if self.take_over(GYRO) {
            let duration_ms = duration_ms.max(1);
            self.session.input(Input::Motion {
                degrees,
                duration_ms,
            });
        }
    }
    pub fn recenter(&mut self) {
        if !self.free(GYRO) {
            return;
        }
        self.session.input(Input::Recenter);
        self.aimed = self.aimed.map(|_| [0.; 3]);
    }
    /// Bring the labels and the chips up to date with the layout, if anything they depend on moved.
    fn look(&mut self) {
        let engine = &self.session.engine;
        self.story.read(engine);
        let on = engine.gyro_open();
        self.aimed = on.then(|| self.aimed.unwrap_or(engine.gyro.pose));
        let moment = Moment {
            stack: engine.stack.clone(),
            held: engine.held.clone(),
            binds: engine.running(),
            queued: !self.queue.is_empty(),
            waiting: engine.next_deadline(),
        };
        if self.moment.as_ref() == Some(&moment) {
            return;
        }
        let before = self.labels.clone();
        self.labels.refresh(engine);
        if self.labels != before {
            self.revision += 1;
        }
        if self.watched.is_none() && !moment.queued {
            if !self.live || self.chips.is_empty() {
                self.chips = self.offer();
            }
            let exits = routes::current(engine);
            if self.exits != exits {
                self.route_revision += 1;
                self.exits = exits;
            }
        }
        self.moment = Some(moment);
    }
    fn offer(&self) -> Vec<Chip> {
        let engine = &self.session.engine;
        let goals = ["base"]
            .into_iter()
            .chain(gestures::holds(&engine.layout))
            .chain(MODES);
        let chip = |goal| Chip {
            goal,
            how: gestures::how(&engine.layout, engine.mode(), goal),
            possible: {
                let lit = gestures::lit(engine, &self.hands, goal);
                gestures::reach(engine, &self.hands, goal, lit).is_some()
            },
        };
        goals.map(chip).collect()
    }
    /// The labels of one layer as it settles, from a layout nobody has touched yet.
    fn labels_in(&self, goal: &str) -> Option<Labels> {
        if goal != "base" && names::named(goal).is_none() {
            return None;
        }
        let mut engine = Engine::new(self.session.engine.layout.clone());
        // Lookup is independent of the live bar. Some controllers need Gyro first.
        if goal == gestures::TEMP && !engine.layout.controls().contains(gestures::THUMB) {
            engine = gestures::reach(&engine, &Hands::default(), "gyro", false)?.settled(600);
        }
        let plan = gestures::reach(&engine, &Hands::default(), goal, false);
        let settled = plan.map(|plan| plan.settled(600));
        match goal {
            "base" => Some(Labels::of(&engine)),
            _ => settled.map(|engine| Labels::of(&engine)),
        }
    }
}
impl Default for Playground {
    fn default() -> Self {
        Self::new()
    }
}
