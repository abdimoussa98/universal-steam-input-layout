use super::input::{HidReportCallback, HidStatusCallback};
use super::{WebState, companion, input, now_ms, page_hidden};
use crate::core::{CompanionEndpoint, InputStatus};
use crate::playground::{PadLesson, Playground};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};

/// Look at the controllers, whatever the page is drawing.
fn poll(shared: &Rc<RefCell<WebState>>) {
    let mut s = shared.borrow_mut();
    if page_hidden() {
        if !s.paused {
            s.paused = true;
            s.generation += 1;
            s.data.state.unavailable(InputStatus::Paused);
            s.hid_input = None;
            s.hid_received = None;
            s.samples.clear();
            if let Some(bridge) = &mut s.bridge {
                bridge.disconnect();
            }
        }
        return;
    }
    if s.paused {
        s.paused = false;
        s.generation += 1;
    }
    if s.bridge.is_none() {
        s.poll();
        return;
    }
    drop(s);
    companion::poll(shared);
}

/// Everything the browser calls back into, kept for as long as the playground runs.
struct Callbacks {
    timer: i32,
    poll: Closure<dyn FnMut()>,
    _hid: Option<(HidReportCallback, HidStatusCallback)>,
}

#[wasm_bindgen]
pub struct WebHandle {
    play: RefCell<Playground>,
    example: RefCell<Option<crate::demo::Engine>>,
    lesson: RefCell<Option<PadLesson>>,
    state: Rc<RefCell<WebState>>,
    callbacks: RefCell<Option<Callbacks>>,
}

/// The page draws; it decides nothing. What a press means, and when, is all behind these calls.
#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<WebHandle, JsValue> {
        let window = web_sys::window().ok_or("No browser window")?;
        let hash = window.location().hash()?;
        let endpoint =
            CompanionEndpoint::parse_fragment(&hash).map_err(|e| JsValue::from_str(&e))?;
        let handle = Self {
            play: RefCell::new(Playground::new()),
            example: RefCell::new(None),
            lesson: RefCell::new(None),
            state: Rc::new(RefCell::new(WebState::new(endpoint))),
            callbacks: RefCell::new(None),
        };
        let remote = handle.state.borrow().data.remote;
        let hid = (!remote).then(|| input::attach_hid(&handle.state));
        handle.play.borrow_mut().set_live(remote);
        let shared = handle.state.clone();
        let callback = Closure::wrap(Box::new(move || poll(&shared)) as Box<dyn FnMut()>);
        let function = callback.as_ref().unchecked_ref();
        let document = window.document().ok_or("No document")?;
        document.add_event_listener_with_callback("visibilitychange", function)?;
        let timer = window.set_interval_with_callback_and_timeout_and_arguments_0(function, 16)?;
        *handle.callbacks.borrow_mut() = Some(Callbacks {
            timer,
            poll: callback,
            _hid: hid,
        });
        Ok(handle)
    }
    /// A separate session with no hardware reader or companion connection.
    pub fn demonstration(&self, layout: usize) -> Demonstration {
        let mut play = Playground::new();
        play.choose(layout);
        Demonstration { play }
    }
    /// Positions from the Guide, using its own clock starting at zero for each replay.
    pub fn lean_example(&self, elapsed: u32, distance: f64) -> String {
        let mut example = self.example.borrow_mut();
        if elapsed == 0 {
            *example = None;
        }
        let engine = example.get_or_insert_with(|| self.play.borrow().example());
        engine.advance_to(elapsed.into());
        engine.surface("joystick", [0., -distance.clamp(0., 1.)], false, false);
        serde_json::json!({
            "active": engine.modifier_active(),
            "edge": engine.modifier_edge(),
            "forward": engine.held.contains("joystick/dpad_north")
        })
        .to_string()
    }

    /// Start an isolated Guide session on a new exercise, including a switch of pad.
    pub fn reset_pad_example(&self) {
        self.lesson.take();
    }
    pub fn pad_example(&self, right: bool, now: u32, at: &[f64], press: bool) -> String {
        self.lesson
            .borrow_mut()
            .get_or_insert_with(|| PadLesson::new(&self.play.borrow()))
            .sample(right, now, at, press)
            .to_string()
    }
    pub fn pad_contact(&self, source: &str, now: u32, at: &[f64], press: bool) -> String {
        self.lesson
            .borrow_mut()
            .get_or_insert_with(|| PadLesson::new(&self.play.borrow()))
            .at_source(source, now, at, press)
            .to_string()
    }
    /// The layouts, the chosen one's recipes, and its modifier buttons.
    pub fn catalog(&self) -> String {
        self.play.borrow().catalog().to_string()
    }
    /// Move on to `now` and describe that moment. `labels` and `event` are the last the page has.
    pub fn frame(&self, now: f64, labels: f64, event: f64) -> String {
        self.sample(now);
        let mut view = self.play.borrow().view(labels as u64, event as u64);
        let state = self.state.borrow();
        let kind = state.source().map(|id| state.kind(id));
        view["input"] = serde_json::json!({
            "source": state.source(), "remote": state.data.remote,
            "connection": state.data.browser_connection, "trouble": state.trouble, "unread": state.unread(),
            "name": kind.as_ref().map(|k| &k.name), "stand_in": kind.as_ref().is_some_and(|k| k.stand_in),
            "more": kind.is_some_and(|k| k.readable) && state.source() != Some(input::HID_DEVICE_ID),
            "status": state.data.input_status_label(), "reporting": state.newest().is_some(),
            "error": state.data.error.as_ref().or(state.data.settings.error.as_ref()),
        });
        view.to_string()
    }
    /// Every label of one layer: `base`, `mod0`, `steering` and so on.
    pub fn layer_labels(&self, layer: &str) -> Option<String> {
        let labels = self.play.borrow().layer_labels(layer)?;
        serde_json::to_string(&labels).ok()
    }
    /// Look at another screen. A controller that has its own is put down with that, until its next press.
    pub fn choose(&self, layout: usize) {
        let mut play = self.play.borrow_mut();
        let before = play.controller().to_owned();
        play.choose(layout);
        let mut state = self.state.borrow_mut();
        state.picked |= before != play.controller();
        let own = state.source().and_then(|id| state.kind(id).screen);
        if own.is_some_and(|own| own != play.controller()) {
            state.select(None);
        }
    }
    pub fn hold(&self, control: &str, hand: &str) {
        self.now().hold(control, hand);
    }
    /// `at` is where the thumb is, x and y from -1 to 1.
    pub fn thumb(&self, source: &str, hand: &str, at: &[f64], press: bool) {
        if let [x, y] = *at {
            self.now().thumb(source, hand, [x, y], press);
        }
    }
    pub fn let_go(&self, hand: &str) {
        self.now().let_go(hand);
    }
    pub fn let_go_all(&self) {
        self.now().let_go_all();
    }
    pub fn latch(&self, control: &str) {
        self.now().latch(control);
    }
    pub fn untouch(&self, source: &str, hand: &str) {
        self.now().untouch(source, hand);
    }
    pub fn park(&self, source: &str, x: f64, y: f64, press: bool) {
        self.now().park(source, [x, y], press);
    }
    pub fn play_exit(&self, revision: u32, index: usize) {
        self.now().play_exit(revision.into(), index);
    }
    pub fn goto(&self, layer: &str) {
        if !self.play.borrow().can_navigate() {
            return;
        }
        // This moves controls that a real controller has, so that is put down until its next press.
        self.state.borrow_mut().put_down();
        let mut play = self.play.borrow_mut();
        play.played_by(None);
        play.goto(layer);
    }
    pub fn click(&self, control: &str) {
        self.now().click(control);
    }
    pub fn flick(&self, source: &str, way: usize) {
        self.now().flick(source, way);
    }
    pub fn motion(&self, pitch: f64, yaw: f64, roll: f64, duration_ms: f64) {
        self.now().motion([pitch, yaw, roll], duration_ms as u64);
    }
    pub fn recenter(&self) {
        self.now().recenter();
    }
    pub fn calibrate(&self) {
        self.play.borrow_mut().calibrate();
    }
    pub fn play(&self, recipe: usize) {
        self.now().play(recipe);
    }
    pub fn go_to(&self, line: usize) {
        self.now().go_to(line);
    }
    pub fn back(&self) {
        self.now().back();
    }
    pub fn next(&self) {
        self.now().next();
    }
    pub fn replay(&self) {
        self.now().replay();
    }
    pub fn reset(&self) {
        self.now().reset_playground();
    }
    pub fn pause(&self, paused: bool) {
        self.now().pause(paused);
    }
    pub fn step(&self) {
        self.now().step();
    }
    pub fn scale(&self, scale: u8) {
        self.now().scale(scale);
    }
    /// The page came back from being hidden or frozen.
    pub fn wake(&self) {
        self.play.borrow_mut().wake();
    }
    /// Ask for a controller, among those the browser knows as HID devices, or `over_usb` for one that isn't among them. Must
    /// be called from a click, or the browser refuses.
    pub fn connect(&self, over_usb: bool) {
        // The request can call straight back, so nothing may be borrowed while it runs.
        let hid = {
            let mut state = self.state.borrow_mut();
            state.asked = true;
            state.hid.clone()
        };
        if let Some(hid) = hid {
            let _ = hid.connect(over_usb);
        }
    }
    pub fn disconnect(&self) {
        let hid = self.state.borrow().hid.clone();
        if let Some(hid) = hid {
            let _ = hid.disconnect();
        }
    }
    /// Play with a connected controller, or with none: the one drawn on the page.
    pub fn select(&self, id: Option<String>) {
        self.state.borrow_mut().select(id);
    }
    /// The whole engine as it stands, for checks from outside. Changes nothing.
    pub fn diagnostic_snapshot(&self) -> String {
        self.play.borrow().snapshot().to_string()
    }
    pub fn destroy(&self) {
        let hid = self.state.borrow_mut().hid.take();
        if let Some(hid) = hid {
            let _ = hid.destroy();
        }
        let Some(callbacks) = self.callbacks.borrow_mut().take() else {
            return;
        };
        let mut state = self.state.borrow_mut();
        state.paused = true;
        state.generation += 1;
        if let Some(window) = web_sys::window() {
            window.clear_interval_with_handle(callbacks.timer);
            if let Some(document) = window.document() {
                let function = callbacks.poll.as_ref().unchecked_ref();
                let _ = document.remove_event_listener_with_callback("visibilitychange", function);
            }
        }
    }
}

impl WebHandle {
    /// The playground brought up to this moment, so an input counts from when it happened.
    fn now(&self) -> std::cell::RefMut<'_, Playground> {
        let mut play = self.play.borrow_mut();
        play.tick(now_ms());
        play
    }
    /// Give the layout every report since the last frame, each at its own time.
    fn sample(&self, now: f64) {
        let mut state = self.state.borrow_mut();
        let mut play = self.play.borrow_mut();
        let samples: Vec<_> = state.samples.drain(..).collect();
        if let Some(screen) = state.arrived.take() {
            play.show(screen);
        }
        play.played_by(state.source());
        if let Some(id) = state.source() {
            if let Some(newest) = state.newest() {
                for (_, at, frame) in samples.into_iter().filter(|(device, _, _)| device == id) {
                    play.tick(at);
                    play.hardware(frame);
                }
                play.hardware(newest);
            } else {
                play.lost();
            }
        }
        let gone = state.source().is_some_and(|id| {
            let mut devices = state.data.settings.devices.iter();
            !state.data.remote && !id.starts_with("webhid:") && !devices.any(|d| d.id == id)
        });
        if gone {
            state.select(None);
        }
        play.tick(now);
    }
}

impl Drop for WebHandle {
    fn drop(&mut self) {
        self.destroy();
    }
}

#[wasm_bindgen]
pub struct Demonstration {
    play: Playground,
}
#[wasm_bindgen]
impl Demonstration {
    pub fn branch(&self, line: usize, index: usize) -> Option<Demonstration> {
        self.play.branch(line, index).map(|play| Self { play })
    }

    pub fn frame(&mut self, now: f64, labels: f64, event: f64) -> String {
        // A paused step shows the controller just before its first input.
        if !self.play.view_paused() {
            self.play.tick(now);
        }
        self.play.view(labels as u64, event as u64).to_string()
    }
    pub fn play(&mut self, recipe: usize) {
        self.play.play(recipe);
    }
    pub fn play_hold(&mut self, recipe: usize) {
        self.play.play_hold(recipe);
    }
    pub fn pause(&mut self, paused: bool) {
        self.play.pause(paused);
    }
    pub fn scale(&mut self, scale: u8) {
        self.play.scale(scale);
    }
    pub fn back(&mut self) {
        self.play.back();
    }
    pub fn next(&mut self) {
        self.play.next();
    }
    /// Restore a lesson bookmark, without delivering its input to the live page.
    pub fn seek(&mut self, ms: u32) {
        self.play.seek_before(u64::from(ms).min(60_000));
    }
    pub fn go_to(&mut self, line: usize) {
        self.play.go_to(line);
    }
    pub fn wake(&mut self) {
        self.play.wake();
    }
}
