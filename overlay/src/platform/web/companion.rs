use super::{WebState, js_error, page_hidden};
use crate::core::{BridgeSnapshot, InputStatus, Profile};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};

async fn fetch_snapshot(base: &str, token: &str, digest: &str) -> Result<BridgeSnapshot, String> {
    let init = request_init(token, digest)?;
    let window = web_sys::window().ok_or("No browser window")?;
    let endpoint = format!("{base}api/state");
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str_and_init(
        &endpoint,
        &init,
    ))
    .await
    .map_err(|e| format!("{} · keep the helper running, allow local network access in this site's browser permissions, and reopen its pairing link", js_error(e)))?
    .dyn_into()
    .map_err(js_error)?;
    if !response.ok() {
        return Err(format!(
            "Companion returned HTTP {} · reopen its link if it restarted",
            response.status()
        ));
    }
    let text = JsFuture::from(response.text().map_err(js_error)?)
        .await
        .map_err(js_error)?
        .as_string()
        .ok_or("Invalid companion response")?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn request_init(token: &str, digest: &str) -> Result<web_sys::RequestInit, String> {
    let init = web_sys::RequestInit::new();
    // The initial Local Network Access permission prompt may need user time.
    init.set_signal(Some(&web_sys::AbortSignal::timeout_with_u32(
        if digest.is_empty() { 30000 } else { 3000 },
    )));
    init.set_method("GET");
    let headers = web_sys::Headers::new().map_err(js_error)?;
    headers.set("X-Keybind-Session", token).map_err(js_error)?;
    headers.set("X-Keybind-Profile", digest).map_err(js_error)?;
    init.set_headers(&headers);
    Ok(init)
}

pub(super) fn poll(shared: &Rc<RefCell<WebState>>) {
    let mut s = shared.borrow_mut();
    // One request at a time; at most 30 Hz.
    s.check_companion_freshness();
    if s.busy || js_sys::Date::now() - s.last_poll < 33.0 {
        return;
    }
    s.busy = true;
    s.last_poll = js_sys::Date::now();
    let bridge = s.bridge.as_ref().expect("remote");
    let token = bridge.session.clone();
    let base = s.bridge_base.clone();
    let digest = bridge
        .profile
        .as_ref()
        .map(Profile::digest)
        .unwrap_or_default();
    let generation = s.generation;
    let shared = shared.clone();
    drop(s);
    spawn_local(async move {
        let result = fetch_snapshot(&base, &token, &digest).await;
        let mut s = shared.borrow_mut();
        s.busy = false;
        if generation != s.generation || s.paused || page_hidden() {
            return;
        }
        s.accept_snapshot(result);
    });
}

impl WebState {
    fn check_companion_freshness(&mut self) {
        if self.freshness.expired(js_sys::Date::now())
            && self.data.state.status == InputStatus::Live
        {
            self.data.state.unavailable(InputStatus::Unavailable);
            if let Some(bridge) = &mut self.bridge {
                bridge.disconnect();
            }
            self.data.error = Some("Companion input timed out".into());
        }
    }

    fn accept_snapshot(&mut self, result: Result<BridgeSnapshot, String>) {
        let bridge = self.bridge.as_mut().expect("remote");
        match result.and_then(|snapshot| bridge.accept(snapshot)) {
            Ok(changed) => {
                self.freshness.received(js_sys::Date::now());
                if changed {
                    self.data.settings = bridge.settings.clone();
                    self.data.state = bridge.state.clone();
                    self.data.error = None;
                }
            }
            Err(e) => {
                bridge.disconnect();
                self.data.state.unavailable(InputStatus::Unavailable);
                self.data.error = Some(format!("Companion disconnected: {e}"));
            }
        }
    }
}
