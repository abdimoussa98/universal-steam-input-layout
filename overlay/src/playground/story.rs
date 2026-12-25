//! What happened, told as a list of acts: one row for each press or touch, with everything it brought about.
//!
//! The engine logs every step, and one press can be a dozen of them. Here they are gathered under the hand's act that
//! caused them, a repeated output is counted, and the layers the layout only uses to keep time stay out.
use super::{gestures::MODES, names};
use crate::demo::{Engine, Event, presentation::Role};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::VecDeque;

const KEPT: usize = 60;
/// Shorter than any hold in the layouts, so a press that ends sooner was a tap.
const TAP_MS: u64 = 200;
/// Tilting has no press or release. A pause this long ends one stretch of it.
const PAUSE_MS: u64 = 600;
const TILT: &str = "gyro";

/// One thing an act brought about.
#[derive(Serialize)]
struct Came {
    text: String,
    /// The colour of a layer; an output has none.
    tone: &'static str,
    count: u32,
    /// Still down, or still on.
    on: bool,
    /// A mode that ended.
    #[serde(skip)]
    off: bool,
    #[serde(skip)]
    id: String,
    #[serde(skip)]
    at: u64,
}
/// One press, touch or tilt, from its beginning to its end.
struct Act {
    id: u64,
    name: String,
    /// A thumb on a stick or a pad, or a tilt: it has no press to call a tap.
    touch: bool,
    began: u64,
    ended: Option<u64>,
    came: Vec<Came>,
    key: String,
    alone: String,
    /// Something else was pressed while this was held.
    joined: bool,
    changed: u64,
}
impl Act {
    fn tap(&self) -> bool {
        !self.touch && self.ended.is_some_and(|end| end - self.began < TAP_MS)
    }
    /// A tap by itself. A layer that was only there for its length was no part of it.
    fn brief(&self) -> bool {
        self.tap() && !self.joined
    }
    fn how(&self) -> String {
        let length = |end: u64| format!("{:.2} s", (end - self.began) as f64 / 1000.);
        match self.ended {
            _ if self.key == TILT => String::new(),
            None if self.touch => "touching".into(),
            None => "holding".into(),
            Some(_) if self.tap() => "tap".into(),
            Some(end) => length(end),
        }
    }
    fn told(&self) -> Value {
        let nothing = self.ended.is_some() && self.came.is_empty() && !self.joined;
        json!({"id": self.id, "name": self.name, "how": self.how(), "going": self.ended.is_none(),
            "came": self.came, "nothing": nothing})
    }
}
#[derive(Default)]
pub(super) struct Story {
    acts: VecDeque<Act>,
    /// The controls that are down, each with the act it belongs to.
    down: Vec<(String, u64)>,
    seen: u64,
    count: u64,
}
/// The act a control belongs to: a stick's ways and its touch are one thumb, and pressing it in is another act.
fn key(control: &str) -> &str {
    let control = names::drawn(control);
    let (source, input) = control.split_once('/').unwrap_or((control, ""));
    let thumb = source.ends_with("joystick") || source.ends_with("trackpad");
    if source.ends_with("_trigger") || (thumb && input != "click") {
        return source;
    }
    control
}

impl Story {
    pub fn read(&mut self, engine: &Engine) {
        let events = &engine.output.events;
        let from = events.partition_point(|e| e.sequence <= self.seen);
        for event in events.range(from..) {
            self.seen = event.sequence;
            self.event(event);
        }
    }
    /// The acts that changed since an event, the newest first.
    pub fn since(&self, event: u64) -> Vec<Value> {
        let shows = |act: &&Act| !act.touch || !act.came.is_empty();
        let acts = self.acts.iter().rev().filter(|a| a.changed > event);
        acts.filter(shows).map(Act::told).collect()
    }
    fn event(&mut self, event: &Event) {
        let layer = || Role::of(&event.detail);
        match event.kind.as_str() {
            "press" if !names::echo(&event.detail) => self.press(event),
            "release" => self.release(event),
            "down" | "tap" => {
                let text = match names::output(&event.detail) {
                    (text, "pad") => format!("Xbox {text}"),
                    (text, _) => text,
                };
                self.output(event, text, event.kind == "down");
            }
            "up" => self.off(event),
            "carry" => self.carry(event),
            "add" => match layer() {
                Role::Place | Role::Feature => self.layer(event),
                Role::Switch => self.output(event, "Let go to switch".into(), true),
                Role::Helper => {}
            },
            "remove" if layer() != Role::Helper => {
                self.off(event);
                if MODES.iter().any(|m| names::named(m) == Some(&event.detail)) {
                    self.left(event);
                }
            }
            "pointer" => self.pointer(event),
            _ => {}
        }
    }
    fn press(&mut self, event: &Event) {
        let key = key(&event.detail);
        let open = |key: &str| {
            let mut acts = self.acts.iter().rev();
            let act = acts.find(|a| a.ended.is_none() && a.key == key);
            act.map(|a| a.id)
        };
        // A key of a pad is the press that is on it. With none there it is a swipe, which is the thumb's.
        let press = key.ends_with("trackpad").then(|| format!("{key}/click"));
        let id = press.and_then(|press| open(&press)).or_else(|| open(key));
        let id = id.unwrap_or_else(|| self.begin(key, event));
        self.down.push((event.detail.clone(), id));
    }
    fn begin(&mut self, key: &str, event: &Event) -> u64 {
        let mut with = vec![];
        for act in &mut self.acts {
            if act.ended.is_none() && !act.touch {
                act.joined = true;
                with.push(act.alone.clone());
            }
        }
        let touch = !key.contains('/') && !key.ends_with("_trigger");
        let alone = match key.strip_suffix("trackpad/click") {
            Some(_) => format!("{} press", names::control(key.trim_end_matches("/click"))),
            _ if key == TILT => "Tilt".into(),
            _ if key.ends_with("_trigger") => names::control(&format!("{key}/edge")),
            _ => names::control(key),
        };
        with.push(alone.clone());
        self.count += 1;
        self.acts.push_back(Act {
            id: self.count,
            name: with.join(" + "),
            touch,
            began: event.at,
            ended: None,
            came: vec![],
            key: key.into(),
            alone,
            joined: false,
            changed: event.sequence,
        });
        if self.acts.len() > KEPT {
            self.acts.pop_front();
        }
        self.count
    }
    fn release(&mut self, event: &Event) {
        let Some(at) = self.down.iter().position(|(c, _)| *c == event.detail) else {
            return;
        };
        let (_, id) = self.down.swap_remove(at);
        if self.down.iter().any(|(_, other)| *other == id) {
            return;
        }
        if let Some(act) = self.acts.iter_mut().find(|a| a.id == id) {
            act.ended = Some(event.at);
            act.changed = event.sequence;
            if act.brief() {
                act.came.retain(|c| c.on || c.off || c.tone.is_empty());
            }
        }
    }
    /// The act behind an event: the newest of those that caused it, one that still goes on before one that is over.
    fn cause(&mut self, event: &Event) -> Option<&mut Act> {
        let (from, at) = (&event.from, event.at);
        let down = |c: &String, id| self.down.iter().any(|(d, of)| d == c && *of == id);
        let ours = |a: &&mut Act| from.iter().any(|c| key(c) == a.key || down(c, a.id));
        let live = |a: &Act| a.ended.is_none_or(|end| end == at);
        self.acts
            .iter_mut()
            .filter(ours)
            .max_by_key(|a| (live(a), a.id))
    }
    fn output(&mut self, event: &Event, text: String, on: bool) {
        let Some(act) = self.cause(event) else {
            return;
        };
        act.changed = event.sequence;
        if let Some(came) = act.came.iter_mut().find(|c| c.id == event.detail) {
            came.count += 1;
            came.on = on;
            return;
        }
        act.came.push(Came {
            text,
            tone: "",
            count: 1,
            on,
            off: false,
            id: event.detail.clone(),
            at: event.at,
        });
    }
    /// A layer change handed a key from one binding to the next. It was let go for no time at all, and is still down.
    fn carry(&mut self, event: &Event) {
        let mut acts = self.acts.iter_mut().rev();
        let found = acts.find_map(|act| {
            let at = act.came.iter().position(|c| c.id == event.detail)?;
            Some((act, at))
        });
        if let Some((act, at)) = found {
            act.came[at].on = true;
            act.changed = event.sequence;
        }
    }
    /// A layer to stand on. Of several that come at once only the last counts: the others are its underlay.
    fn layer(&mut self, event: &Event) {
        let place = Role::of(&event.detail) == Role::Place;
        let Some(act) = self.cause(event) else {
            return;
        };
        act.changed = event.sequence;
        if place {
            act.came
                .retain(|c| c.tone.is_empty() || c.at != event.at || c.id == event.detail);
        }
        // A modifier in another mode is another layer, and to a player the same one.
        let text = names::layer(&event.detail).0;
        act.came
            .retain(|c| c.tone.is_empty() || (c.text != text && c.id != event.detail));
        act.came.push(Came {
            text,
            tone: names::family(&event.detail),
            count: 1,
            on: true,
            off: false,
            id: event.detail.clone(),
            at: event.at,
        });
    }
    /// An output let go, or a layer that went.
    fn off(&mut self, event: &Event) {
        for act in &mut self.acts {
            let Some(at) = act.came.iter().position(|c| c.on && c.id == event.detail) else {
                continue;
            };
            act.changed = event.sequence;
            act.came[at].on = false;
            // What came as the tap ended is what it switched on, however long ago that is.
            let switched = act.ended.is_some_and(|end| act.came[at].at >= end);
            if act.brief() && !switched && !act.came[at].tone.is_empty() {
                act.came.remove(at);
            }
        }
    }
    /// A mode that ended: it is told with the act that ended it, which seldom is the one that brought it.
    fn left(&mut self, event: &Event) {
        let Some(act) = self.cause(event) else {
            return;
        };
        if act.came.iter().any(|c| c.id == event.detail) {
            return;
        }
        act.changed = event.sequence;
        act.came.push(Came {
            text: format!("{} off", names::layer(&event.detail).0),
            tone: names::family(&event.detail),
            count: 1,
            on: false,
            off: true,
            id: event.detail.clone(),
            at: event.at,
        });
    }
    /// The pointer moves under a pad's thumb, or because the controller turns.
    fn pointer(&mut self, event: &Event) {
        let act = self.acts.iter().rev().find(|a| a.key == event.detail);
        let known = act.filter(|a| match a.key == TILT {
            true => a.ended.is_some_and(|end| event.at < end + PAUSE_MS),
            false => a.ended.is_none(),
        });
        let id = known.map(|a| a.id);
        let id = id.unwrap_or_else(|| self.begin(&event.detail, event));
        let Some(act) = self.acts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        if act.key == TILT {
            act.ended = Some(event.at);
        }
        act.changed = event.sequence;
        if act.came.iter().all(|c| c.id != "pointer") {
            act.came.push(Came {
                text: "Moves the pointer".into(),
                tone: "",
                count: 1,
                on: false,
                off: false,
                id: "pointer".into(),
                at: event.at,
            });
        }
    }
}
