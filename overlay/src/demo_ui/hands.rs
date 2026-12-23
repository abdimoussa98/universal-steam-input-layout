//! Every way a person holds the drawn controller at once: mouse, fingers, keys and latches.
//!
//! Hands only say what is held. `settle` compares that with the engine and sends the difference, so a control
//! held by a key and a finger is let go when the last of them leaves.
use super::{DemoApp, names::Play, names::played_by};
use crate::demo::Input;
use eframe::egui::{self, Event, Key, PointerButton, Pos2, Rect, TouchPhase};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(super) enum Target {
    Button(String),
    Surface(String),
    Gyro,
}
#[derive(Clone)]
pub(super) struct Hit {
    pub target: Target,
    pub rect: Rect,
    pub angle: f32,
    pub clip: Rect,
    pub layer: egui::LayerId,
}
impl Hit {
    fn local(&self, pos: Pos2) -> egui::Vec2 {
        let delta = pos - self.rect.center();
        egui::vec2(
            delta.x * self.angle.cos() + delta.y * self.angle.sin(),
            -delta.x * self.angle.sin() + delta.y * self.angle.cos(),
        ) / (self.rect.size() * 0.5)
    }
    fn position(&self, pos: Pos2) -> [f64; 2] {
        let p = self.local(pos);
        [p.x, p.y].map(|v| f64::from(v.clamp(-1., 1.)))
    }
    fn contains(&self, pos: Pos2, ctx: &egui::Context) -> bool {
        self.local(pos).abs().max_elem() <= 1.
            && self.clip.contains(pos)
            && ctx
                .layer_id_at(pos)
                .is_none_or(|layer| layer == self.layer || layer.order == egui::Order::Tooltip)
    }
}
pub(super) struct Capture {
    hit: Hit,
    last: Pos2,
    at: u64,
    click: bool,
}
const MOUSE: u64 = 0;
const RIGHT_BUTTON: u64 = 1;
const FINGERS: u64 = 2;

#[derive(Default)]
pub(super) struct Hands {
    captures: BTreeMap<u64, Capture>,
    pub pinned: BTreeSet<String>,
    /// Sticks left leaning by a right-click.
    pub parked: BTreeMap<String, [f64; 2]>,
    keys: BTreeSet<Key>,
    pub touch_screen: bool,
    was_live: bool,
}
impl Hands {
    pub fn clear(&mut self) {
        *self = Self {
            touch_screen: self.touch_screen,
            ..Default::default()
        };
    }
    pub fn busy(&self) -> bool {
        !self.captures.is_empty()
    }
    fn wants(&self, control: &str) -> bool {
        let captured = |c: &Capture| matches!(&c.hit.target, Target::Button(b) if b == control);
        self.pinned.contains(control)
            || self.captures.values().any(captured)
            || self
                .keys
                .iter()
                .any(|k| matches!(played_by(*k), Some(Play::Button(b)) if b == control))
    }
    fn surface(&self, source: &str) -> Option<&Capture> {
        let mut captures = self.captures.values();
        captures.find(|c| matches!(&c.hit.target, Target::Surface(s) if s == source))
    }
    /// Where this stick is leaning: a finger decides, then the keys, then a latch.
    fn lean(&self, source: &str) -> Option<[f64; 2]> {
        if let Some(capture) = self.surface(source) {
            return Some(capture.hit.position(capture.last));
        }
        let mut sum = [0.; 2];
        for key in &self.keys {
            if let Some(Play::Tilt(stick, way)) = played_by(*key)
                && stick == source
            {
                sum = [sum[0] + way[0], sum[1] + way[1]];
            }
        }
        let length = sum[0].hypot(sum[1]);
        if length > 0. {
            return Some(sum.map(|v| v / length));
        }
        self.parked.get(source).copied()
    }
}
fn stick_of(control: &str) -> Option<&str> {
    let source = control.split_once('/').map_or(control, |(s, _)| s);
    source.ends_with("joystick").then_some(source)
}

impl DemoApp {
    pub(super) fn hands(&mut self, ctx: &egui::Context) {
        if self.session.replaying {
            self.hands.clear();
            return;
        }
        let live = !self.session.paused;
        if live && !self.hands.was_live {
            self.settle_all();
        }
        self.hands.was_live = live;
        let events = ctx.input(|i| i.events.clone());
        // A browser also reports the first finger as a mouse. Count it once.
        let fingers = events.iter().any(|e| matches!(e, Event::Touch { .. }))
            || self.hands.captures.keys().any(|id| *id >= FINGERS);
        self.hands.touch_screen |= fingers;
        for event in events {
            match event {
                Event::Touch { id, phase, pos, .. } => self.finger(FINGERS + id.0, phase, pos, ctx),
                Event::Key {
                    key,
                    pressed,
                    modifiers,
                    ..
                } => self.key(key, pressed, modifiers, ctx),
                _ if fingers => {}
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                } => self.mouse_button((pos, button), pressed, modifiers.shift, ctx),
                Event::PointerMoved(pos) => {
                    self.movement(MOUSE, pos);
                    self.movement(RIGHT_BUTTON, pos);
                }
                Event::PointerGone if !ctx.input(|i| i.pointer.any_down()) => {
                    self.finish(MOUSE);
                    self.finish(RIGHT_BUTTON);
                }
                _ => {}
            }
        }
    }
    fn mouse_button(
        &mut self,
        (pos, button): (Pos2, PointerButton),
        pressed: bool,
        shift: bool,
        ctx: &egui::Context,
    ) {
        let id = match button {
            PointerButton::Primary => MOUSE,
            PointerButton::Secondary => RIGHT_BUTTON,
            _ => return,
        };
        if !pressed {
            self.movement(id, pos);
            self.finish(id);
        } else if id == RIGHT_BUTTON && !self.over_pad(pos, ctx) {
            self.latch(pos, ctx);
        } else {
            self.begin(id, pos, shift || id == RIGHT_BUTTON, ctx);
        }
    }
    fn finger(&mut self, id: u64, phase: TouchPhase, pos: Pos2, ctx: &egui::Context) {
        match phase {
            TouchPhase::Start => self.begin(id, pos, false, ctx),
            TouchPhase::Move => self.movement(id, pos),
            TouchPhase::End | TouchPhase::Cancel => self.finish(id),
        }
    }
    fn key(&mut self, key: Key, pressed: bool, modifiers: egui::Modifiers, ctx: &egui::Context) {
        let Some(play) = played_by(key) else {
            return;
        };
        if pressed {
            // Tab moves a focus ring through the toolbar; its arrows and letters then belong to that widget.
            let elsewhere = ctx.memory(|m| m.focused().is_some());
            if elsewhere || modifiers.ctrl || modifiers.command || modifiers.alt {
                return;
            }
            if !self.hands.keys.insert(key) {
                return;
            }
        } else if !self.hands.keys.remove(&key) {
            return;
        }
        match play {
            Play::Button(control) => self.settle(control),
            Play::Tilt(source, _) => self.settle(source),
        }
    }
    fn hit_at(&self, pos: Pos2, ctx: &egui::Context) -> Option<Hit> {
        let mut hits = self.hits.iter().rev();
        hits.find(|h| h.contains(pos, ctx)).cloned()
    }
    fn over_pad(&self, pos: Pos2, ctx: &egui::Context) -> bool {
        self.hit_at(pos, ctx)
            .is_some_and(|h| matches!(&h.target, Target::Surface(s) if s.ends_with("trackpad")))
    }
    fn begin(&mut self, id: u64, pos: Pos2, click: bool, ctx: &egui::Context) {
        let Some(hit) = self.hit_at(pos, ctx) else {
            return;
        };
        let target = hit.target.clone();
        if let Target::Surface(source) = &target {
            if self.hands.surface(source).is_some() {
                return;
            }
            self.hands.parked.remove(source);
        }
        let capture = Capture {
            hit,
            last: pos,
            at: self.session.engine.now,
            click: click || self.pad_click,
        };
        self.hands.captures.insert(id, capture);
        self.changed(&target, None);
    }
    fn finish(&mut self, id: u64) {
        if let Some(capture) = self.hands.captures.remove(&id) {
            self.changed(&capture.hit.target.clone(), Some(&capture));
        }
    }
    fn movement(&mut self, id: u64, pos: Pos2) {
        let now = self.session.engine.now;
        let Some(capture) = self.hands.captures.get_mut(&id) else {
            return;
        };
        let delta = pos - std::mem::replace(&mut capture.last, pos);
        let elapsed = now.saturating_sub(std::mem::replace(&mut capture.at, now));
        let target = capture.hit.target.clone();
        match &target {
            Target::Surface(_) => self.changed(&target, None),
            Target::Gyro => {
                let scale = if self.fine_motion { 0.02 } else { 0.35 };
                self.session.input(Input::Motion {
                    degrees: [f64::from(-delta.y) * scale, f64::from(delta.x) * scale, 0.],
                    duration_ms: elapsed.max(1),
                });
            }
            Target::Button(_) => {}
        }
    }
    /// Right-click: hold a button, or leave a stick leaning, until the next right-click.
    fn latch(&mut self, pos: Pos2, ctx: &egui::Context) {
        let Some(hit) = self.hit_at(pos, ctx) else {
            return;
        };
        match &hit.target {
            Target::Button(control) => {
                if !self.hands.pinned.remove(control) {
                    self.hands.pinned.insert(control.clone());
                }
            }
            Target::Surface(source) => {
                if self.hands.parked.remove(source).is_none() {
                    let position = hit.position(pos);
                    self.hands.parked.insert(source.clone(), position);
                }
            }
            Target::Gyro => return,
        }
        self.changed(&hit.target, None);
    }
    fn changed(&mut self, target: &Target, lifted: Option<&Capture>) {
        match target {
            Target::Button(control) => self.settle(control),
            Target::Surface(source) if stick_of(source).is_some() => self.settle(source),
            Target::Surface(source) => self.settle_pad(source, lifted),
            Target::Gyro => {}
        }
    }
    /// Send the engine whatever differs between this control and the hands on it.
    fn settle(&mut self, control: &str) {
        if let Some(source) = stick_of(control) {
            self.settle_stick(source);
            return;
        }
        let down = self.hands.wants(control);
        if self.session.engine.held.contains(control) == down {
            return;
        }
        if let Some(side) = ["left_trigger/edge", "right_trigger/edge"]
            .iter()
            .position(|t| *t == control)
        {
            self.triggers[side] = f64::from(u8::from(down));
        }
        self.session.input(Input::control(control, down));
    }
    /// A thumb that clicks or tilts a stick is also touching it, and it lifts last.
    fn settle_stick(&mut self, source: &str) {
        let lean = self.hands.lean(source);
        let click = self.hands.wants(&format!("{source}/click"));
        let touching = click || lean.is_some() || self.hands.wants(&format!("{source}/touch"));
        let position = lean.unwrap_or_default();
        let engine = &self.session.engine;
        let clicked = engine.held.contains(&format!("{source}/click"));
        let state = engine.surfaces.get(source);
        let same = state
            .is_some_and(|s| s.position == position && s.touching == touching && clicked == click);
        if same || (state.is_none() && !touching && !clicked) {
            return;
        }
        let mut send = |position, touching| {
            self.session.input(Input::Surface {
                source: source.into(),
                position,
                touching,
                click,
            });
        };
        if !touching && clicked {
            send(position, true);
        }
        send(position, touching);
    }
    fn settle_pad(&mut self, source: &str, lifted: Option<&Capture>) {
        let held = self.hands.surface(source);
        let Some(capture) = held.or(lifted) else {
            return;
        };
        let input = |click| Input::Surface {
            source: source.into(),
            position: capture.hit.position(capture.last),
            touching: held.is_some() || click,
            click,
        };
        let steps = if held.is_some() {
            vec![input(capture.click)]
        } else {
            let mut up = input(false);
            if let Input::Surface { touching, .. } = &mut up {
                *touching = true;
            }
            // The button under the pad comes up before the finger leaves it.
            [capture.click.then_some(up), Some(input(false))]
                .into_iter()
                .flatten()
                .collect()
        };
        for step in steps {
            self.session.input(step);
        }
    }
    /// After a pause, catch the engine up with the hands: what was let go meanwhile is let go now.
    fn settle_all(&mut self) {
        let engine = &self.session.engine;
        let mut controls: BTreeSet<String> = engine
            .held
            .iter()
            .filter(|c| !engine.surfaces.keys().any(|s| c.starts_with(s.as_str())))
            .filter(|c| !c.contains("trackpad"))
            .cloned()
            .collect();
        controls.extend(self.hands.pinned.iter().cloned());
        controls.extend(["joystick".into(), "right_joystick".into()]);
        let pads: Vec<_> = engine
            .surfaces
            .iter()
            .filter(|(source, s)| s.touching && source.ends_with("trackpad"))
            .map(|(source, s)| (source.clone(), s.position))
            .collect();
        for control in controls {
            self.settle(&control);
        }
        for (source, position) in pads {
            if self.hands.surface(&source).is_none() {
                self.session.input(Input::Surface {
                    source,
                    position,
                    touching: false,
                    click: false,
                });
            }
        }
    }
}
