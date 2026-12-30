//! The playground in a browser: its calls from the page, and the controllers a browser can reach.
use crate::core::*;
use crate::frame::FrameData;
use std::collections::BTreeSet;
use wasm_bindgen::{JsCast, JsValue};

mod companion;
mod handle;
mod input;

pub use handle::WebHandle;

/// Where physical input comes from, and how that is going.
struct WebState {
    data: FrameData,
    tracker: InputTracker,
    bridge: Option<BridgeClient>,
    bridge_base: String,
    busy: bool,
    last_poll: f64,
    paused: bool,
    generation: u64,
    freshness: InputFreshness,
    hid: Option<input::SteamHid>,
    hid_input: Option<InputFrame>,
    hid_received: Option<f64>,
    hid_error: Option<String>,
    /// What the controller that the page reads itself is, as `Kind` has it.
    hid_make: String,
    /// How to read that, where it is one of Sony's.
    sony: Option<SonyHid>,
    /// The connection was asked for, so it plays without a press.
    asked: bool,
    /// Why there is no connection, where one was asked for.
    trouble: Option<String>,
    turns: Turns,
    /// The screen of a controller that was just connected or used.
    arrived: Option<&'static str>,
    /// Those that were there when the page last looked.
    known: BTreeSet<String>,
    /// The visitor chose the controller that is up.
    picked: bool,
    samples: std::collections::VecDeque<(String, f64, InputFrame)>,
}

impl WebState {
    fn new(endpoint: Option<CompanionEndpoint>) -> Self {
        Self {
            data: FrameData::for_page(endpoint.is_some()),
            tracker: InputTracker::default(),
            bridge_base: endpoint
                .as_ref()
                .map(|e| e.base_url.clone())
                .unwrap_or_default(),
            bridge: endpoint.map(|e| BridgeClient::new(e.session)),
            busy: false,
            last_poll: 0.0,
            paused: false,
            generation: 0,
            freshness: InputFreshness::default(),
            hid: None,
            hid_input: None,
            hid_received: None,
            hid_error: None,
            hid_make: String::new(),
            sony: None,
            asked: false,
            trouble: None,
            turns: Turns::default(),
            arrived: None,
            known: BTreeSet::new(),
            picked: false,
            samples: std::collections::VecDeque::new(),
        }
    }
    /// The controller to play with, or None for the drawn one.
    fn source(&self) -> Option<&str> {
        if self.data.remote {
            return Some("companion");
        }
        self.data.settings.selected.as_deref()
    }
    fn select(&mut self, id: Option<String>) {
        if !self.data.remote {
            self.arrived = id.as_ref().and_then(|id| self.kind(id).screen);
            self.tracker.select(id.clone());
            self.data.settings.selected = id;
            self.poll();
        }
    }
    /// Leave the page to the pointer until a controller is used again.
    fn put_down(&mut self) {
        if !self.data.remote && self.source().is_some() {
            self.select(None);
        }
    }
    /// What this controller is.
    fn kind(&self, id: &str) -> Kind {
        if id.starts_with("webhid:") {
            return Kind::of(&self.hid_make);
        }
        // A gamepad's id has its place in the browser's list before it.
        Kind::of(id.split_once(':').map_or(id, |(_, id)| id))
    }
    /// One that is there while nothing plays, and that can't, because nobody knows which of its buttons is which.
    fn unread(&self) -> Option<&str> {
        let mut devices = self.data.settings.devices.iter();
        let unread = devices.find(|d| !d.standard).map(|d| d.name.as_str());
        unread.filter(|_| self.source().is_none())
    }
    /// The controller that was just used plays, on its own screen.
    fn take_turns(&mut self) {
        let playing = self.data.settings.selected.clone();
        let own = |id: &str| id.starts_with("webhid:");
        let devices = &self.data.settings.devices;
        let next = self.turns.next(devices, playing.as_deref(), own, now_ms());
        let there = devices.iter().map(|d| d.id.clone()).collect();
        let before = std::mem::replace(&mut self.known, there);
        if let Some(id) = next {
            let new = !before.contains(&id);
            let brings = self.kind(&id).brings(self.picked).filter(|_| new);
            self.select(Some(id));
            self.arrived = self.arrived.or(brings);
        } else if playing.is_none() {
            // It waits on its own screen for its first press.
            let new = self.known.difference(&before);
            let screen = new
                .filter_map(|id| self.kind(id).brings(self.picked))
                .next();
            self.arrived = screen.or(self.arrived);
        }
    }
    /// The chosen controller's newest report, if it is still reporting.
    fn newest(&self) -> Option<InputFrame> {
        let id = self.source()?;
        let live = self.data.state.status == InputStatus::Live;
        if self.data.remote || id.starts_with("webhid:") {
            return live.then(|| self.data.state.input.clone());
        }
        let mut devices = self.data.settings.devices.iter();
        devices.find(|d| d.id == id).map(|d| d.input.clone())
    }
}

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

fn page_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_none_or(|d| d.hidden())
}

fn js_error(e: JsValue) -> String {
    e.as_string()
        .or_else(|| {
            e.dyn_ref::<js_sys::Error>()
                .map(|e| String::from(e.message()))
        })
        .unwrap_or_else(|| format!("{e:?}"))
}
