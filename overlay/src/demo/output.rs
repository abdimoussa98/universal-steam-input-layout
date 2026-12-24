use super::engine::FRAME;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Default, Serialize)]
pub(crate) struct Output {
    pub down: BTreeSet<String>,
    pub text: String,
    pub pointer: [f64; 2],
    pub wheel: i64,
    pub axes: BTreeMap<String, [f64; 2]>,
    pub events: VecDeque<Event>,
    pub sequence: u64,
    pub feedback: u64,
    /// When a covered binding last let go of an output, for A37 within one instant.
    #[serde(skip)]
    pub handed: BTreeMap<String, u64>,
    /// Log a press even of a key that another binding holds down already: this is a copy that asks what a control does.
    #[serde(skip)]
    pub probing: bool,
    /// The controls whose binding is running now.
    #[serde(skip)]
    pub cause: Vec<String>,
}
#[derive(Clone, Serialize)]
pub(crate) struct Event {
    pub sequence: u64,
    pub at: u64,
    pub kind: String,
    pub detail: String,
    /// Haptic strength, 1 (Low) to 3 (High); 0 for everything else.
    pub level: u64,
    /// The physical controls that caused it, where a binding did.
    pub from: Vec<String>,
}
impl Output {
    /// Everything that is down or has moved, without the log.
    #[cfg(any(feature = "web", test))]
    pub fn unlogged(&self) -> Self {
        Self {
            down: self.down.clone(),
            text: String::new(),
            pointer: self.pointer,
            wheel: self.wheel,
            axes: self.axes.clone(),
            events: VecDeque::new(),
            sequence: self.sequence,
            feedback: self.feedback,
            handed: self.handed.clone(),
            cause: self.cause.clone(),
            probing: false,
        }
    }
    /// Press an output. A key handed over and back within one instant carries on; it isn't typed again.
    pub fn press(&mut self, at: u64, output: &str) {
        if !self.down.insert(output.into()) && !self.probing {
            return;
        }
        let carried = self.handed.remove(output) == Some(at);
        self.note(at, if carried { "carry" } else { "down" }, output.into());
    }
    /// A layer that has gone on and off twice within three frames goes on doing so. Every further turn would push the
    /// rest out of the log.
    fn flickers(&self, at: u64, kind: &str, detail: &str) -> bool {
        let last: Vec<_> = self.events.iter().rev().take(4).collect();
        let turn = |e: &&Event| matches!(e.kind.as_str(), "add" | "remove") && e.detail == detail;
        matches!(kind, "add" | "remove")
            && last.len() == 4
            && last.iter().all(turn)
            && last[0].at - last[3].at <= 3 * FRAME
            && at - last[0].at < 500
    }
    pub fn note(&mut self, at: u64, kind: &str, detail: String) {
        if self.flickers(at, kind, &detail) {
            return;
        }
        if matches!(kind, "down" | "tap") {
            self.apply_key(&detail);
        }
        self.sequence += 1;
        if matches!(kind, "beep" | "gyro_tick" | "haptic") {
            self.feedback += 1;
        }
        self.events.push_back(Event {
            sequence: self.sequence,
            at,
            kind: kind.into(),
            detail,
            level: 0,
            from: self.cause.clone(),
        });
        if self.events.len() > 512 {
            self.events.pop_front();
        }
    }
    /// One event per stretch of motion. One per frame would push every key and layer out of the log.
    pub fn pointer_moved(&mut self, at: u64, source: &str) {
        let recent = self.events.iter().rev().take_while(|e| at - e.at < 500);
        let mut stretch = recent.take_while(|e| e.kind != "press" || !e.detail.starts_with(source));
        if !stretch.any(|e| e.kind == "pointer" && e.detail == source) {
            self.note(at, "pointer", source.into());
        }
    }
    pub fn haptic(&mut self, at: u64, control: &str, level: u64) {
        self.note(at, "haptic", control.into());
        if let Some(event) = self.events.back_mut() {
            event.level = level;
        }
    }
    fn apply_key(&mut self, key: &str) {
        match key {
            "mouse_wheel SCROLL_UP" => self.wheel -= 1,
            "mouse_wheel SCROLL_DOWN" => self.wheel += 1,
            "BACKSPACE" => {
                self.text.pop();
            }
            "RETURN" => self.text.push('\n'),
            "SPACE" => self.text.push(' '),
            "TAB" => self.text.push_str("    "),
            key if key.len() == 1 => {
                if self
                    .down
                    .iter()
                    .any(|k| k.ends_with("CONTROL") || k.ends_with("ALT") || k.ends_with("WINDOWS"))
                {
                    return;
                }
                if self.down.iter().any(|k| k.ends_with("SHIFT")) {
                    self.text.push_str(key);
                } else {
                    self.text.push_str(&key.to_lowercase());
                }
            }
            _ => {}
        }
        if self.text.len() > 2000 {
            self.text.drain(..1000);
        }
    }
}
