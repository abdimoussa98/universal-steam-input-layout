//! Gestures the page can do for you: bring up a layer, or flick a pad. Each is worked out by doing it on a copy of
//! the engine, so one that wouldn't get there from here isn't offered.
use super::{
    hands::{Hands, LATCH, Move, Thumb},
    labels::STICKS,
    names::named,
};
use crate::demo::{Engine, Layout, presentation::own_name};

/// What sets a button apart from what it is on Base, for as long as something is held. Of these only the topmost counts.
pub(super) const BINDS: [&str; 4] = ["mod0", "mod1", "mod2", "fn"];
/// The layer that a modifier lays over itself. It has the gyro in steps, where something else has the gyro on.
pub(super) const TEMP: &str = "temp";
const SURFACES: [&str; 5] = ["thumb", "circle", "arrow", "mouse", "middle"];
const HOLDS: [&str; 10] = [
    "mod0", "mod1", "mod2", "fn", "thumb", TEMP, "circle", "arrow", "mouse", "middle",
];

pub(super) fn holds(layout: &Layout) -> impl Iterator<Item = &'static str> + use<'_> {
    HOLDS.into_iter().filter(|goal| {
        layout
            .layers
            .iter()
            .any(|layer| Some(own_name(&layer.title)) == named(goal))
    })
}
pub(super) const MODES: [&str; 5] = ["gyro", "cursor", "steering", "gamepad", "menu"];
/// The hand that does a gesture for you.
pub(super) const AUTO: &str = "auto";
/// And the one that ends a tap of the page's pointer.
const TAP: &str = "tap";
pub(super) const OWN: [&str; 2] = [AUTO, TAP];
pub(super) const SELECT: &str = "switch/button_menu";
pub(super) const START: &str = "switch/button_escape";
pub(super) const L3: &str = "joystick/click";
pub(super) const R3: &str = "right_joystick/click";
pub(super) const THUMB: &str = "right_joystick/touch";

/// Moves with the time between them, tried out as they are written.
pub(super) struct Plan {
    engine: Engine,
    hands: Hands,
    began: u64,
    pub steps: Vec<(u64, Move)>,
}
/// Longer than any window a layer closes behind it.
const SETTLED_MS: u64 = 500;
impl Plan {
    pub fn new(engine: &Engine, hands: &Hands) -> Self {
        // A reachability probe needs layer deadlines, not frames of pointer motion.
        let mut probe = engine.fork();
        probe.output.probing = true;
        Self {
            engine: probe,
            hands: hands.clone(),
            began: engine.now,
            steps: vec![],
        }
    }
    fn wait(&mut self, ms: u64) -> &mut Self {
        self.engine.advance_to(self.engine.now + ms);
        self
    }
    fn act(&mut self, change: Move) -> &mut Self {
        for input in self.hands.apply(&change, &self.engine) {
            self.engine.input(&input);
        }
        self.steps.push((self.engine.now - self.began, change));
        self
    }
    fn hold(&mut self, control: &str, hand: &str) -> &mut Self {
        self.act(Move::Hold(control.into(), hand.into()))
    }
    fn let_go(&mut self, control: &str, hand: &str) -> &mut Self {
        self.act(Move::LetGo(control.into(), hand.into()))
    }
    /// Hold a menu button, click a stick, let go of the stick and then the menu button.
    fn menu_click(&mut self, menu: &str, stick: &str) {
        self.hold(menu, AUTO).wait(60).hold(stick, AUTO).wait(70);
        self.let_go(stick, AUTO)
            .wait(60)
            .let_go(menu, AUTO)
            .wait(400);
    }
    fn both(&mut self, [first, second]: [&str; 2], held: u64) {
        self.hold(first, AUTO)
            .wait(40)
            .hold(second, AUTO)
            .wait(held);
        self.let_go(second, AUTO)
            .wait(30)
            .let_go(first, AUTO)
            .wait(400);
    }
    /// Let go of every latch but the ones to keep. To let go of the bumpers soon after they went down is a tap, which
    /// would bring Gyro: then they are held until it no longer is one.
    fn clear(&mut self, keep: &[&str]) -> &mut Self {
        if self.hands.latched().next().is_none() && self.hands.parked().next().is_none() {
            return self;
        }
        let until = self.engine.now + SETTLED_MS;
        while self.engine.now < until && self.taps_a_mode(keep) {
            self.wait(20);
        }
        self.release(keep)
    }
    fn taps_a_mode(&self, keep: &[&str]) -> bool {
        let mut plan = Self::new(&self.engine, &self.hands);
        plan.release(keep);
        plan.engine.mode() != self.engine.mode()
    }
    fn release(&mut self, keep: &[&str]) -> &mut Self {
        let leaving = self.hands.leaving(LATCH);
        for change in leaving {
            let kept = matches!(&change, Move::LetGo(c, _) if keep.contains(&c.as_str()));
            if !kept {
                self.act(change).wait(30);
            }
        }
        self
    }
    fn leave_mode(&mut self, sides: [&str; 2]) {
        // Leaving Gyro Cursor leaves the Gyro it stands on, so there can be two to leave.
        for _ in 0..2 {
            match self.engine.mode() {
                "Base" => return,
                "Gyro" => self.both(sides, 50),
                _ => self.menu_click(SELECT, R3),
            }
        }
    }
    /// Where the moves lead, once their timers have run out.
    pub fn settled(mut self, ms: u64) -> Engine {
        self.wait(ms);
        self.engine
    }
    pub fn holding(&self, goal: &str) -> bool {
        active(&self.engine, goal)
    }
}
/// The topmost of these layers.
fn topmost<'a>(engine: &'a Engine, goals: &[&str]) -> Option<&'a str> {
    let titles = engine.stack_titles().into_iter().rev();
    let mut names = titles.map(own_name);
    names.find(|n| goals.iter().any(|goal| named(goal) == Some(n)))
}
/// Whether a chip's gesture has brought what it stands for: the binds of a modifier or Fn, a mode, or the gyro in steps.
/// Base is only there alone.
pub(super) fn active(engine: &Engine, goal: &str) -> bool {
    let top = topmost(engine, &BINDS);
    match goal {
        "base" => engine.mode() == "Base" && top.is_none(),
        _ if SURFACES.contains(&goal) => named(goal).is_some_and(|name| engine.wears(name)),
        TEMP => shown(engine, TEMP) == "top" && engine.gyro_open(),
        _ if BINDS.contains(&goal) => top == named(goal),
        _ => named(goal) == Some(engine.mode()),
    }
}
/// Where a chip's layer is, as the stack has it: on `top` of what is held or of the modes, on `under` another, or `off`.
pub(super) fn shown(engine: &Engine, goal: &str) -> &'static str {
    let top = match kind(goal) {
        "stateful" if goal == "base" => engine.mode() == "Base",
        "held" => topmost(engine, &HOLDS) == named(goal),
        _ => active(engine, goal),
    };
    match named(goal) {
        _ if top => "top",
        Some(name) if engine.wears(name) => "under",
        _ => "off",
    }
}
/// Whether a click on a chip takes its layer away. On a modifier under a gyro that a thumb has on, it takes that thumb away.
pub(super) fn lit(engine: &Engine, hands: &Hands, goal: &str) -> bool {
    let aims = active(engine, TEMP) && hands.parked().next().is_some();
    active(engine, goal) && !(aims && BINDS.contains(&goal))
}
/// Base is the stateful selection whenever no other mode is active.
pub(super) fn kind(goal: &str) -> &'static str {
    match goal {
        _ if HOLDS.contains(&goal) => "held",
        _ => "stateful",
    }
}
/// The two buttons that hold the modifiers in this layout, left then right.
pub(super) fn modifiers(layout: &Layout) -> [&'static str; 2] {
    if layout.variant == "alternative" {
        ["left_trigger/edge", "right_trigger/edge"]
    } else {
        ["switch/left_bumper", "switch/right_bumper"]
    }
}
/// The button on the left that isn't a modifier in this layout: the one to aim with.
pub(super) fn aim_button(layout: &Layout) -> &'static str {
    match layout.variant.as_str() {
        "alternative" => "switch/left_bumper",
        _ => "left_trigger/edge",
    }
}
/// The moves that bring a layer up from here, or take it away if it is lit. While another is still on its way out none
/// may do: then they wait for that first.
pub(super) fn reach(engine: &Engine, hands: &Hands, goal: &str, lit: bool) -> Option<Plan> {
    moves(engine, hands, goal, lit).or_else(|| {
        engine.next_deadline()?;
        let mut later = engine.fork();
        later.advance_to(engine.now + SETTLED_MS);
        let mut plan = moves(&later, hands, goal, lit)?;
        plan.steps.iter_mut().for_each(|(at, _)| *at += SETTLED_MS);
        Some(plan)
    })
}
fn moves(engine: &Engine, hands: &Hands, goal: &str, lit: bool) -> Option<Plan> {
    let sides = modifiers(&engine.layout);
    let toggled = goal != "base" && lit;
    match goal {
        _ if SURFACES.contains(&goal) && !toggled => return surface_plan(engine, hands, goal),
        TEMP if !toggled => return aim_plans(engine, hands, sides),
        _ if HOLDS.contains(&goal) && !toggled => return hold_plans(engine, hands, goal, sides),
        _ => {}
    }
    let mut plan = Plan::new(engine, hands);
    plan.clear(&[]);
    if toggled && HOLDS.contains(&goal) {
        return Some(plan);
    }
    if !plan.steps.is_empty() {
        plan.wait(400);
    }
    plan.leave_mode(sides);
    let goal = if toggled { "base" } else { goal };
    match goal {
        "gyro" => plan.both(sides, 50),
        "cursor" => plan.menu_click(SELECT, R3),
        "steering" => plan.menu_click(START, L3),
        "gamepad" => plan.menu_click(START, R3),
        "menu" => plan.both([SELECT, START], 320),
        _ => {}
    }
    plan.holding(goal).then_some(plan)
}
/// Keep the second touch or the pad click down until the latch is released.
fn surface_plan(engine: &Engine, hands: &Hands, goal: &str) -> Option<Plan> {
    let (source, radius, press) = match goal {
        "thumb" => (STICKS[1], 0., false),
        "circle" => ("right_trackpad", 0.9, false),
        "arrow" => ("left_trackpad", 0.9, true),
        "mouse" => ("right_trackpad", 0.9, true),
        "middle" => ("right_trackpad", 0., true),
        _ => return None,
    };
    let mut plan = Plan::new(engine, hands);
    plan.clear(&[]);
    if !plan.steps.is_empty() {
        plan.wait(400);
    }
    if !press {
        plan.act(Move::Thumb(source.into(), LATCH.into(), Thumb::default()))
            .wait(60)
            .act(Move::Lift(source.into(), LATCH.into()))
            .wait(60);
    }
    let thumb = Thumb {
        position: [0., -radius],
        press,
    };
    plan.act(Move::Thumb(source.into(), LATCH.into(), thumb))
        .wait(120);
    plan.holding(goal).then_some(plan)
}
fn hold_plans(engine: &Engine, hands: &Hands, goal: &str, sides: [&str; 2]) -> Option<Plan> {
    let [left, right] = sides;
    // In Steering the bumpers drive, and the stick chooses the modifier while one is held.
    let (buttons, lean): (&[&str], f64) = match goal {
        "mod0" => (&[left], 0.7),
        "mod1" => (&[right], -0.7),
        "mod2" => (&[left, right], 0.),
        _ => (&[SELECT], 0.),
    };
    let steering = engine.mode() == "Steering" && lean != 0.;
    let attempt = |keep: &[&str]| {
        let mut plan = Plan::new(engine, hands);
        plan.clear(keep);
        if keep.is_empty() && !plan.steps.is_empty() {
            plan.wait(400);
        }
        for button in buttons {
            if !plan.hands.latched().any(|c| c == button) {
                plan.hold(button, LATCH).wait(400);
            }
        }
        if steering {
            let thumb = Thumb {
                position: [0., lean],
                press: false,
            };
            plan.act(Move::Thumb("joystick".into(), LATCH.into(), thumb))
                .wait(400);
        }
        plan.holding(goal).then_some(plan)
    };
    attempt(buttons).or_else(|| {
        hands.latched().find(|c| buttons.contains(&c.as_str()))?;
        attempt(&[])
    })
}
/// A modifier over a gyro that is on. That takes nothing where the mode has it on, or a thumb on a stick, at once or after a
/// tap, or the mode Gyro where a stick feels no thumb.
fn aim_plans(engine: &Engine, hands: &Hands, sides: [&str; 2]) -> Option<Plan> {
    // All attempts share the same releases and exit gesture.
    let mut start = Plan::new(engine, hands);
    start.clear(&[]);
    if !start.steps.is_empty() {
        start.wait(400);
    }
    if engine.mode() != "Gyro" {
        start.leave_mode(sides);
    }
    let attempt = |touches: usize, gyro: bool| {
        let mut plan = Plan::new(&start.engine, &start.hands);
        plan.began = start.began;
        plan.steps.clone_from(&start.steps);
        if gyro {
            plan.leave_mode(sides);
            plan.both(sides, 50);
        }
        for touch in 1..=touches {
            if touch > 1 {
                plan.wait(60);
                plan.act(Move::Lift(STICKS[1].into(), LATCH.into()))
                    .wait(60);
            }
            let thumb = Thumb {
                position: [0.; 2],
                press: false,
            };
            plan.act(Move::Thumb(STICKS[1].into(), LATCH.into(), thumb));
        }
        plan.wait(300).hold(sides[0], LATCH).wait(400);
        plan.holding(TEMP).then_some(plan)
    };
    let mut ways = [(0, false), (1, false), (2, false), (0, true)].into_iter();
    ways.find_map(|(touches, gyro)| attempt(touches, gyro))
}
/// A quick stroke across a pad, from its middle to an edge.
pub(super) fn flick(engine: &Engine, hands: &Hands, source: &str, way: [f64; 2]) -> Plan {
    let mut plan = Plan::new(engine, hands);
    for step in 0..=6 {
        let position = way.map(|v| v * 0.8 * f64::from(step) / 6.);
        let thumb = Thumb {
            position,
            press: false,
        };
        plan.act(Move::Thumb(source.into(), AUTO.into(), thumb))
            .wait(12);
    }
    plan.act(Move::Lift(source.into(), AUTO.into()));
    plan
}
/// A short press of a button, for a finger that has already gone.
pub(super) fn click(engine: &Engine, hands: &Hands, control: &str) -> Plan {
    let mut plan = Plan::new(engine, hands);
    plan.hold(control, TAP).wait(60).let_go(control, TAP);
    plan
}
/// How a hand brings a layer up, in the names printed on the controller.
pub(super) fn how(layout: &Layout, mode: &str, goal: &str) -> String {
    let (l, r) = if layout.variant == "alternative" {
        ("L2", "R2")
    } else {
        ("L1", "R1")
    };
    let steering = mode == "Steering";
    let feels = layout.controls().contains(THUMB);
    match goal {
        TEMP => match (feels, mode) {
            (true, "Gyro") => format!("Touch a stick, hold {l}"),
            (true, _) => format!("Double tap a stick, hold {l}"),
            (false, "Gyro") => format!("Hold {l}"),
            (false, _) => format!("Tap {l} + {r}, hold {l}"),
        },
        "base" => "Let go of all".into(),
        "thumb" => "Tap a stick, then touch and hold it".into(),
        "circle" => "Tap the right pad, then touch and hold its top".into(),
        "arrow" => "Press and hold the left pad near its edge".into(),
        "mouse" => "Press and hold the right pad near its edge".into(),
        "middle" => "Press and hold the center of either pad".into(),
        "mod0" if steering => format!("Hold {l}, stick down"),
        "mod1" if steering => format!("Hold {r}, stick up"),
        "mod0" => format!("Hold {l}"),
        "mod1" => format!("Hold {r}"),
        "mod2" => format!("Hold {l} + {r}"),
        "fn" => "Hold Select or Start".into(),
        "gyro" => format!("Tap {l} + {r} together"),
        "cursor" => "Hold Select, click R3".into(),
        "steering" => "Hold Start, click L3".into(),
        "gamepad" => "Hold Start, click R3".into(),
        _ => "Hold Select + Start".into(),
    }
}
