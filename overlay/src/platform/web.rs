//! The playground in a browser: its calls from the page, and the controllers a browser can reach.
use crate::core::*;
use crate::frame::FrameData;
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
            self.tracker.select(id.clone());
            self.data.settings.selected = id;
            self.poll();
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
