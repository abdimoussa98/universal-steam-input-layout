//! What the page draws, as plain data. Everything in it is read from the running engine.
use super::{
    Playground,
    aim::aim,
    gestures,
    labels::{Does, Labels, PADS, STICKS, has},
    names,
};
use crate::demo::{Countdown, Engine, Event, Layout, Wait};
use serde_json::{Value, json};

impl Playground {
    /// The layouts to choose from, and the scenes of the chosen one.
    pub fn catalog(&self) -> Value {
        let layouts: Vec<_> = self
            .catalog
            .iter()
            .map(|l| json!({"controller": l.controller, "variant": l.variant, "version": l.version, "tag": l.tag, "feels": feels(l), "aim": aim(l)}))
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
        let events = output.events.iter().filter(|e| e.sequence > event);
        let events: Vec<_> = events.filter(|e| worth_showing(e)).map(shown).collect();
        let changed = (labels != self.revision).then_some(&self.labels);
        json!({
            "epoch": self.epoch, "now": engine.now, "paused": self.session.paused, "scale": self.session.scale,
            "replaying": self.session.replaying, "scene": self.scene(), "recorded": self.session.recording.len(),
            "busy": !self.queue.is_empty(), "still": self.still(), "live": self.live, "error": engine.error,
            "selection": self.selection, "beyond": self.beyond(),
            "revision": self.revision, "labels": changed, "mode": engine.mode(), "chips": self.chips(),
            "stack": stack(engine), "timers": timers(engine, self.session.moment()), "rail": self.rail(),
            "held": engine.held, "latched": self.hands.latched().collect::<Vec<_>>(),
            "parked": self.hands.parked().collect::<Vec<_>>(), "surfaces": surfaces(engine),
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
    /// it, at once or after a tap. The gyro reads only while it is on: how far it `turned` since then, and how fast. Where
    /// the pointer goes in `step`s, how much of the next is `filled`.
    fn gyro(&self) -> Value {
        let engine = &self.session.engine;
        let status = engine.gyro_status();
        let touches = self.labels.sticks.values().map(|s| s.gyro);
        let state = match touches.filter(|touches| *touches > 0).min() {
            _ if engine.gyro_open() => "on",
            Some(1) => "touch",
            Some(_) => "tap",
            None => "off",
        };
        let [x, y] = engine.gyro.pending;
        let whole = status["threshold"]
            .as_f64()
            .filter(|t| state == "on" && *t > 0.);
        let step =
            whole.map(|t| json!({"filled": (x.hypot(y) / t).min(1.), "taken": engine.gyro.ticks}));
        let pose = engine.gyro.pose;
        let turned = self.aimed.unwrap_or(pose);
        let turned: [f64; 3] = std::array::from_fn(|i| pose[i] - turned[i]);
        let rate = self.aimed.map(|_| engine.gyro.turning(engine.now));
        json!({"state": state, "pose": pose, "turned": turned, "rate": rate.unwrap_or_default(), "step": step})
    }
    fn chips(&self) -> Vec<Value> {
        let engine = &self.session.engine;
        let chip = |chip: &super::Chip| {
            let name = names::named(chip.goal).map_or("Base".into(), |n| names::output(n).0);
            json!({"goal": chip.goal, "kind": gestures::kind(chip.goal), "name": name, "how": chip.how, "possible": chip.possible,
                "active": gestures::active(engine, chip.goal)})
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
fn surfaces(engine: &Engine) -> Value {
    let surface = |(source, s): (&String, &crate::demo::Surface)| {
        let value = json!({"x": s.position[0], "y": s.position[1], "touching": s.touching, "felt": s.touching && !s.numb, "click": s.click,
            "swiped": s.swiped, "rolling": s.glide.rolling,
            "circling": s.touching && engine.effective(source).0 == "scrollwheel"});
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
fn timers(engine: &Engine, now: f64) -> Vec<Value> {
    let timer = |c: Countdown| {
        let names: Vec<_> = c.controls.iter().map(|c| names::control(c)).collect();
        json!({"controls": c.controls, "owner": names.join(" + "), "layer": c.layer, "kind": c.kind,
            "family": names::family(&c.layer), "start": c.start, "due": c.due,
            "progress": c.progress(now), "outcome": c.outcome})
    };
    let hand = |c: &Countdown| c.kind != Wait::Setup || !c.controls.is_empty();
    engine
        .countdowns()
        .into_iter()
        .filter(hand)
        .map(timer)
        .collect()
}
/// Some controls only repeat what another says: a pad's touch as a switch, a stick's edge, a trigger's click.
fn worth_showing(event: &Event) -> bool {
    if !matches!(event.kind.as_str(), "press" | "release") {
        return true;
    }
    let (source, input) = event.detail.split_once('/').unwrap_or(("", ""));
    let echo = source == "switch" && input.contains("trackpad");
    let edge = input == "edge" && !source.ends_with("_trigger");
    !(echo || edge || (input == "click" && source.ends_with("_trigger")))
}
fn shown(event: &Event) -> Value {
    let from: Vec<_> = event.from.iter().map(|c| names::control(c)).collect();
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
        "what": kind, "from": from, "causes": event.from, "level": event.level})
}
