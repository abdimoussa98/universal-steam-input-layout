use super::{Engine, Input, Layout};
use std::sync::Arc;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordedInput {
    pub at: u64,
    pub input: Input,
}
pub struct Session {
    pub engine: Engine,
    pub scale: u8,
    pub paused: bool,
    pub recording: Vec<RecordedInput>,
    pub replaying: bool,
    wall: Option<f64>,
    logical: f64,
    replay: Vec<RecordedInput>,
    replay_index: usize,
    replay_end: u64,
}
impl Session {
    pub fn new(layout: Arc<Layout>) -> Self {
        Self {
            engine: Engine::new(layout),
            scale: 1,
            paused: false,
            recording: vec![],
            replaying: false,
            wall: None,
            logical: 0.,
            replay: vec![],
            replay_index: 0,
            replay_end: 0,
        }
    }
    pub fn tick(&mut self, wall: f64) {
        let end = self.clock(wall);
        self.run_to(end);
    }
    /// Move the layout's clock on by the time that passed for the viewer, and say where it stands.
    pub fn clock(&mut self, wall: f64) -> u64 {
        let wall = wall.max(self.wall.unwrap_or(wall));
        let last = self.wall.replace(wall).unwrap_or(wall);
        if !self.paused {
            self.logical += (wall - last) / f64::from(self.scale.max(1));
        }
        self.logical as u64
    }
    /// Where the layout's clock is, between its own milliseconds too: played slowly, each of those lasts several frames.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn moment(&self) -> f64 {
        self.logical.max(self.engine.now as f64)
    }
    /// The page was asleep: the time it missed didn't pass for the layout.
    pub fn wake(&mut self) {
        self.wall = None;
    }
    pub fn run_to(&mut self, end: u64) {
        self.run_observed(end, |_, _| {});
    }
    /// Observe every report before dispatch, even if several fall between paints.
    pub(crate) fn run_observed(&mut self, end: u64, mut observe: impl FnMut(&Engine, &Input)) {
        if self.replaying {
            while let Some(event) = self.replay.get(self.replay_index).filter(|e| e.at <= end) {
                self.engine.advance_to(event.at);
                observe(&self.engine, &event.input);
                self.engine.input(&event.input);
                self.replay_index += 1;
            }
            if end >= self.replay_end {
                self.replaying = false;
            }
        }
        self.engine.advance_to(end);
    }
    /// Go on to this moment, before anything that is played then.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn run_up_to(&mut self, at: u64, observe: impl FnMut(&Engine, &Input)) {
        if let Some(before) = at.checked_sub(1) {
            self.run_observed(before, observe);
        }
        self.engine.advance_to(at);
        self.logical = at as f64;
    }
    /// Stop the clock at this moment, unless what plays is over by then.
    #[cfg(any(feature = "web", test))]
    pub(crate) fn stop_at(&mut self, at: u64) {
        self.paused = self.replaying && at < self.replay_end;
        self.logical = at as f64;
    }
    pub fn input(&mut self, input: Input) {
        if !self.paused && !self.replaying {
            self.send(input);
        }
    }
    /// Give the layout an input at its own time, even while the clock is stopped.
    pub(crate) fn send(&mut self, input: Input) {
        self.engine.input(&input);
        self.recording.push(RecordedInput {
            at: self.engine.now,
            input,
        });
    }
    pub fn reset(&mut self) {
        let scale = self.scale;
        *self = Self::new(self.engine.layout.clone());
        self.scale = scale;
    }
    pub fn replay(&mut self) {
        let recording = self.recording.clone();
        let end = self.engine.now;
        self.reset();
        self.replay = recording.clone();
        self.recording = recording;
        self.replaying = true;
        self.replay_end = end;
    }
    /// Play a prepared gesture from a fresh start, through the same input path as a hand.
    pub fn play(&mut self, steps: Vec<RecordedInput>, end: u64) {
        self.reset();
        self.recording.clone_from(&steps);
        self.replay = steps;
        self.replaying = true;
        self.replay_end = end;
    }
    /// Stop the clock and go to the next moment something happens.
    pub fn step(&mut self) {
        self.step_to(None);
    }
    /// The same, where `waiting` is a moment only the caller knows of. True if there was a moment to go to.
    pub(crate) fn step_to(&mut self, waiting: Option<u64>) -> bool {
        self.paused = true;
        let replay = self.replaying.then(|| self.replay.get(self.replay_index));
        let due = [
            self.engine.next_deadline(),
            replay.flatten().map(|e| e.at),
            self.replaying.then_some(self.replay_end),
            waiting,
        ];
        let Some(next) = due.into_iter().flatten().min() else {
            return false;
        };
        self.logical = next as f64;
        self.run_to(next);
        true
    }
    pub fn cancel_input(&mut self) {
        // Source changes/focus loss are a reset, not a burst of synthetic releases
        // that could accidentally complete a multi-tap gesture.
        self.reset();
    }
}
