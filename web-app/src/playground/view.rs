//! What the page draws, as plain data. Everything in it is read from the running engine.
use super::{
    Playground,
    aim::aim,
    gestures::{self, TEMP},
    labels::{Does, HOLD, Labels, PADS, STICKS, has},
    names,
};
use crate::demo::{Countdown, Engine, Event, Layout, Wait};
use serde_json::{Value, json};

impl Playground {
    /// Guide exercises never interrupt the live controller.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn example(&self) -> Engine {
        Engine::new(self.catalog[self.selection].clone())
    }

    /// The layouts to choose from, and the scenes of the chosen one.
    pub fn catalog(&self) -> Value {
        let layouts: Vec<_> = self
            .catalog
            .iter()
            .map(|l| json!({"controller": l.controller, "gyro": l.gyro, "variant": l.variant, "version": l.version, "tag": l.tag, "feels": feels(l), "aim": aim(l), "aim_button": names::control(gestures::aim_button(l))}))
            .collect();
        json!({"layouts": layouts, "selection": self.selection, "scenes": self.scenes()})
    }
    /// Every label of one layer, for looking a binding up without going there.
    pub fn layer_labels(&self, goal: &str) -> Option<Labels> {
        self.labels_in(goal)
    }
    #[cfg(test)]
    pub fn labels(&self) -> &Labels {
        &self.labels
    }
    /// This moment. The page says which labels it has and which event it saw last, and gets only what is new.
    pub fn view(&self, labels: u64, event: u64) -> Value {
        let engine = &self.session.engine;
        let output = &engine.output;
        let down: Vec<_> = output.down.iter().map(|id| Does::new(id.clone())).collect();
        let events = output
            .events
            .iter()
            .filter(|e| e.sequence > event.max(self.skipped));
        let events: Vec<_> = events.filter(|e| worth_showing(e)).map(shown).collect();
        let changed = (labels != self.revision).then_some(&self.labels);
        json!({
            "epoch": self.epoch, "now": engine.now, "paused": self.session.paused, "scale": self.session.scale,
            "replaying": self.session.replaying, "scene": self.scene(), "recorded": self.session.recording.len(),
            "busy": !self.queue.is_empty(), "still": self.still(), "live": self.live, "error": engine.error,
            "selection": self.selection, "beyond": self.beyond(),
            "revision": self.revision, "labels": changed, "mode": engine.mode(), "chips": self.chips(), "routes": self.exits, "route_revision":self.route_revision,
            "stack": stack(engine), "timers": timers(engine, self.session.moment()), "rail": self.rail(),
            "held": engine.held, "latched": self.hands.latched().collect::<Vec<_>>(),
            "modifier": {"edge": engine.modifier_ring(), "inherited": engine.inherited_modifier(), "active": engine.modifier_active(), "preview": engine.modifier_preview()},
            "parked": self.hands.parked().collect::<Vec<_>>(), "surfaces": surfaces(engine, &self.real),
            "triggers": engine.trigger_values, "down": down, "pointer": output.pointer, "wheel": output.wheel,
            "axes": output.axes, "text": output.text, "sequence": output.sequence, "events": events,
            "acts": self.story.since(event),
            "gyro": self.gyro(),
        })
    }
    /// The whole engine as it stands, for checks from outside.
    pub fn snapshot(&self) -> Value {
        self.session.engine.snapshot()
    }
    /// Nothing will change by itself, so the page can stop asking.
    fn still(&self) -> bool {
        self.session.engine.resting()
            && self.queue.is_empty()
            && !self.session.replaying
            && !self.live
    }
    /// How the controller is turned; and whether that moves the pointer, and if not, whether a thumb on a stick would let
    /// it, at once, after a tap or with a bumper or trigger held. The gyro reads only while it is on: how far it
    /// `turned` since then, and how fast. Where the pointer goes in `step`s, how far the tilt is on its way to the next,
    /// and which way: that comes `at` 1.
    /// `layer` is the one that has the gyro, or would if it were on, and `by` the sticks whose thumbs have it on.
    fn gyro(&self) -> Value {
        let engine = &self.session.engine;
        let status = engine.gyro_status();
        let touches = self.labels.sticks.values().map(|s| s.gyro);
        let state = match touches.filter(|touches| *touches > 0).min() {
            _ if engine.gyro_open() => "on",
            Some(1) => "touch",
            Some(HOLD) => "hold",
            Some(_) => "tap",
            None => "off",
        };
        let [x, y] = engine.gyro.pending;
        let whole = status["threshold"]
            .as_f64()
            .filter(|t| state == "on" && *t > 0.);
        let step = whole.map(|t| json!({"at": [x / t, y / t], "taken": engine.gyro.ticks}));
        let pose = engine.gyro.pose;
        let turned = self.aimed.unwrap_or(pose);
        let turned: [f64; 3] = std::array::from_fn(|i| pose[i] - turned[i]);
        let rate = self.aimed.map(|_| engine.gyro.turning(engine.now));
        let temp = || names::named(TEMP).filter(|_| gestures::shown(engine, TEMP) == "top");
        let layer = engine.aims().or_else(temp);
        let layer = layer.map(|t| json!({"name": names::layer(t).0, "tone": names::family(t)}));
        let by = STICKS.map(|stick| self.labels.sticks[stick].holds);
        json!({"state": state, "pose": pose, "turned": turned, "rate": rate.unwrap_or_default(), "step": step,
            "layer": layer, "by": by, "threshold":status["threshold"]})
    }
    fn chips(&self) -> Vec<Value> {
        let engine = &self.session.engine;
        let chip = |chip: &super::Chip| {
            let name = names::named(chip.goal).map_or("Base".into(), |n| names::output(n).0);
            json!({"goal": chip.goal, "kind": gestures::kind(chip.goal), "name": name, "how": chip.how, "possible": chip.possible && self.can_navigate(),
                "bindings": gestures::kind(chip.goal) == "stateful" || gestures::BINDS.contains(&chip.goal),
                "centers": chip.centers, "at": gestures::shown(engine, chip.goal)})
        };
        self.chips.iter().map(chip).collect()
    }
}
/// The sticks and pads that a thumb can rest on without pressing them: all but the sticks of a DualSense Edge.
fn feels(layout: &Layout) -> Vec<&'static str> {
    let controls = layout.controls();
    let sticks = STICKS.into_iter();
    let sticks = sticks.filter(|stick| controls.contains(&format!("{stick}/touch")));
    let pads = PADS.into_iter().filter(|pad| has(layout, pad));
    sticks.chain(pads).collect()
}
pub(super) fn surfaces(engine: &Engine, real: &super::Real) -> Value {
    let surface = |(source, s): (&String, &crate::demo::Surface)| {
        let mut value = json!({"x": s.position[0], "y": s.position[1], "origin": s.origin, "touching": s.touching, "felt": s.touching && !s.numb, "click": s.click,
            "capture": engine.pad_hold(source).map(|layer| if super::chips::center_layer(&engine.layout, layer) { "middle" } else { "edge" }),
            "swiped": s.swiped, "rolling": s.glide.rolling,
            "circling": s.touching && engine.effective(source).0 == "scrollwheel"});
        if let Some(overlay) = real.pad_overlay(source, engine.now) {
            value["overlay"] = overlay.into();
        }
        (source.clone(), value)
    };
    engine
        .surfaces
        .iter()
        .map(surface)
        .collect::<serde_json::Map<_, _>>()
        .into()
}
/// The layers from the top down.
fn stack(engine: &Engine) -> Vec<Value> {
    let titles = engine.stack_titles();
    let titles = titles.into_iter().rev();
    titles
        .map(|title| {
            let (name, owner) = names::layer(title);
            json!({"title": title, "name": name, "owner": owner, "kind": names::family(title)})
        })
        .collect()
}
/// What the layout waits for. Timers that one layer starts together are one wait: it lasts as long as the last of them, and
/// the others are steps on its way.
fn timers(engine: &Engine, now: f64) -> Vec<Value> {
    let hand = |c: &Countdown| c.kind != Wait::Setup || !c.controls.is_empty();
    let mut waits: Vec<Vec<Countdown>> = vec![];
    for timer in engine.countdowns().into_iter().filter(hand) {
        let with = |w: &&mut Vec<Countdown>| w[0].start == timer.start && w[0].layer == timer.layer;
        match waits.iter_mut().find(with) {
            Some(wait) => wait.push(timer),
            None => waits.push(vec![timer]),
        }
    }
    let told = |wait: Vec<Countdown>| {
        let last = wait.last()?;
        let names: Vec<_> = last.controls.iter().map(|c| names::control(c)).collect();
        let steps: Vec<_> = wait
            .iter()
            .map(|c| json!({"due": c.due, "outcome": c.outcome}))
            .collect();
        let mark = last.midway.map(|at| last.progress(at as f64));
        Some(
            json!({"controls": last.controls, "owner": names.join(" + "), "layer": last.layer, "kind": last.kind,
            "family": names::family(&last.layer), "start": last.start, "due": last.due,
            "progress": last.progress(now), "mark": mark, "steps": steps}),
        )
    };
    waits.into_iter().filter_map(told).collect()
}
/// Whether this is more than another control says already.
fn worth_showing(event: &Event) -> bool {
    let (control, moved) = (
        &event.detail,
        matches!(event.kind.as_str(), "press" | "release"),
    );
    let says_nothing = names::echo(control) || names::half(control);
    !(moved && (says_nothing || control.ends_with("_trigger/click")))
}
fn shown(event: &Event) -> Value {
    let from: Vec<_> = event.from.iter().map(|c| names::control(c)).collect();
    // On the drawing a press on the touchpad is on the touchpad, whichever half Steam says.
    let causes: Vec<_> = event.from.iter().map(|c| names::drawn(c)).collect();
    let (text, kind) = match event.kind.as_str() {
        "press" | "release" => (
            names::moved(&event.detail, event.kind == "press"),
            "control",
        ),
        "haptic" => (names::control(&event.detail), "control"),
        "add" | "remove" | "beep" => (names::layer(&event.detail).0, names::family(&event.detail)),
        "down" | "up" | "tap" | "carry" => names::output(&event.detail),
        _ => (event.detail.clone(), "pointer"),
    };
    json!({"sequence": event.sequence, "at": event.at, "kind": event.kind, "id": event.detail, "text": text,
        "what": kind, "from": from, "causes": causes, "level": event.level})
}

impl Playground {
    /// The labels of one layer as it settles, from a layout nobody has touched yet.
    fn labels_in(&self, goal: &str) -> Option<Labels> {
        if goal != "base" && names::named(goal).is_none() {
            return None;
        }
        let mut engine = Engine::new(self.session.engine.layout.clone());
        // Lookup is independent of the live bar. Some controllers need Gyro first.
        if goal == super::gestures::TEMP
            && !engine.layout.controls().contains(super::gestures::THUMB)
        {
            engine = super::gestures::reach(&engine, &super::Hands::default(), "gyro", false)?
                .settled(600);
        }
        let plan = super::gestures::reach(&engine, &super::Hands::default(), goal, false);
        let settled = plan.map(|plan| plan.settled(600));
        match goal {
            "base" => Some(Labels::of(&engine)),
            _ => settled.map(|engine| Labels::of(&engine)),
        }
    }
}
