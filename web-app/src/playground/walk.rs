//! Playing by itself: a scene, or again what a hand just did. It can be stopped and gone through moment by moment, and a
//! scene line by line, on and back.
use super::{Playground, recipes::Watched};
use crate::demo::Engine;

/// How often a page reads what happens. Going back runs a scene as if somebody watched it.
const LOOK_MS: u64 = 16;

impl Playground {
    #[cfg(feature = "web")]
    pub(crate) fn view_paused(&self) -> bool {
        self.session.paused
    }
    pub fn pause(&mut self, paused: bool) {
        self.stop = None;
        self.session.paused = paused;
        if !paused && !self.session.replaying {
            self.settle_hands();
        }
    }
    /// Stop, and go to the next moment something happens.
    pub fn step(&mut self) {
        self.stop = None;
        let waiting = self.queue.front().map(|(at, _)| *at);
        if self.session.step_to(waiting) {
            self.run_to(self.session.engine.now);
        }
        self.look();
    }
    pub fn replay(&mut self) {
        let watched = self.watched.take();
        self.session.replay();
        self.clean();
        self.watched = watched;
    }
    pub fn play(&mut self, index: usize) {
        if let Some(recipe) = self.recipes.get(index) {
            let fresh = Engine::new(self.session.engine.layout.clone());
            let watched = Watched::of(recipe, index, fresh);
            self.begin(watched);
        }
    }
    /// Show only the press and release. The linked lesson includes the example action and exit.
    #[cfg(feature = "web")]
    pub(crate) fn play_hold(&mut self, index: usize) {
        if let Some(recipe) = self.recipes.get(index).and_then(|r| r.button_hold()) {
            let fresh = Engine::new(self.session.engine.layout.clone());
            self.begin(Watched::of(&recipe, index, fresh));
        }
    }
    fn begin(&mut self, watched: Watched) {
        let recipe = &watched.recipe;
        self.session.play(recipe.steps.clone(), recipe.end);
        self.clean();
        self.watched = Some(watched);
    }
    pub(super) fn before_input(&mut self, at: u64) {
        self.session.run_up_to(at, |e, i| self.real.observe(e, i));
    }

    /// Go to a line of the scene, before anything of it is done. It goes on from there unless it is stopped.
    pub fn go_to(&mut self, line: usize) {
        let recipe = self.watched.as_ref().map(|w| &w.recipe);
        let Some(at) = recipe.and_then(|r| Some(r.beats.get(line)?.at)) else {
            return;
        };
        self.seek_before(at);
    }
    pub(crate) fn seek_before(&mut self, at: u64) {
        let paused = self.session.paused;
        if let Some(watched) = self.watched.take() {
            self.begin(watched);
        }
        while self.session.engine.now < at {
            let next = at.min(self.session.engine.now + LOOK_MS);
            self.before_input(next);
            self.look();
        }
        self.skipped = self.session.engine.output.sequence;
        self.session.paused = paused;
    }
    /// Stop at the start of the line it is at, or, from there, of the one before.
    pub fn back(&mut self) {
        let Some(watched) = &self.watched else {
            return;
        };
        let (recipe, now) = (&watched.recipe, self.session.engine.now);
        let line = recipe.beat(now, self.session.replaying);
        let within = recipe.beats.get(line).is_some_and(|b| b.at < now);
        self.go_to(if within { line } else { line.saturating_sub(1) });
        self.session.paused = true;
    }
    /// Play one line, or what is left of it, and stop at its end.
    pub fn next(&mut self) {
        let now = self.session.engine.now;
        let recipe = self.watched.as_ref().map(|w| &w.recipe);
        let mut ends = recipe.into_iter().flat_map(|r| r.ends());
        if let Some(end) = ends.find(|end| *end > now) {
            self.stop = Some(end);
            self.session.paused = false;
        }
    }
    /// The time to run to, which is no later than where it is to stop. The end of a scene ends that by itself.
    pub(super) fn until_stop(&mut self, end: u64) -> u64 {
        let Some(stop) = self.stop.filter(|stop| *stop <= end) else {
            return end;
        };
        self.stop = None;
        self.session.stop_at(stop);
        stop
    }
}
