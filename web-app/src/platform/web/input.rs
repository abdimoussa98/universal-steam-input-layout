use super::{WebState, now_ms, page_hidden};
use crate::core::{Control, Device, InputStatus, SonyHid, steam_hid, xbox_usb};
use crate::frame::BrowserConnection;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};

mod gamepad;

pub(super) const HID_DEVICE_ID: &str = "webhid:steam-controller-usb";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = SteamHid)]
    #[derive(Clone)]
    pub(super) type SteamHid;
    #[wasm_bindgen(constructor, js_namespace = window)]
    fn new(on_input: &js_sys::Function, on_state: &js_sys::Function) -> SteamHid;
    #[wasm_bindgen(method, getter)]
    fn available(this: &SteamHid) -> bool;
    #[wasm_bindgen(method, getter, js_name = supportMessage)]
    fn support_message(this: &SteamHid) -> String;
    #[wasm_bindgen(method)]
    pub(super) fn connect(this: &SteamHid, over_usb: bool) -> js_sys::Promise;
    #[wasm_bindgen(method)]
    fn resume(this: &SteamHid) -> js_sys::Promise;
    #[wasm_bindgen(method)]
    pub(super) fn disconnect(this: &SteamHid) -> js_sys::Promise;
    #[wasm_bindgen(method)]
    pub(super) fn destroy(this: &SteamHid) -> js_sys::Promise;
}

pub(super) type HidReportCallback = Closure<dyn FnMut(u8, js_sys::Uint8Array)>;
pub(super) type HidStatusCallback = Closure<dyn FnMut(String, String, String)>;

pub(super) fn attach_hid(shared: &Rc<RefCell<WebState>>) -> (HidReportCallback, HidStatusCallback) {
    let weak = Rc::downgrade(shared);
    let report = Closure::wrap(Box::new(move |id: u8, bytes: js_sys::Uint8Array| {
        if let Some(state) = weak.upgrade() {
            state.borrow_mut().hid_report(id, &bytes.to_vec());
        }
    }) as Box<dyn FnMut(u8, js_sys::Uint8Array)>);
    let weak = Rc::downgrade(shared);
    let status = Closure::wrap(
        Box::new(move |status: String, message: String, make: String| {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().hid_status(&status, message, make);
            }
        }) as Box<dyn FnMut(String, String, String)>,
    );
    let hid = SteamHid::new(
        report.as_ref().unchecked_ref(),
        status.as_ref().unchecked_ref(),
    );
    shared.borrow_mut().data.browser_connection = Some(BrowserConnection {
        available: hid.available(),
        busy: false,
        connected: false,
        message: hid.support_message(),
    });
    // One that this page was once allowed to read needs no asking again.
    let _ = hid.resume();
    shared.borrow_mut().hid = Some(hid);
    (report, status)
}

impl WebState {
    fn hid_connected(&self) -> bool {
        self.data
            .browser_connection
            .as_ref()
            .is_some_and(|c| c.connected)
    }

    fn hid_report(&mut self, id: u8, bytes: &[u8]) {
        if self.paused || page_hidden() || !self.hid_connected() {
            return;
        }
        let read = match &mut self.sony {
            _ if id == xbox_usb::REPORT => Ok(xbox_usb::decode(bytes)),
            Some(sony) => sony.read(id, bytes),
            None => steam_hid::decode_report(id, bytes),
        };
        match read {
            Ok(Some(frame)) => {
                let now = now_ms();
                let changed = self.hid_input.as_ref() != Some(&frame);
                if changed {
                    if self.samples.len() >= 1024 {
                        self.samples.clear();
                    }
                    self.samples
                        .push_back((HID_DEVICE_ID.into(), now, frame.clone()));
                }
                self.hid_received = Some(now);
                self.hid_error = None;
                // Process every changed report immediately, including a press
                // and release occurring between two render/poll frames.
                if self.tracker.selected.as_deref() == Some(HID_DEVICE_ID)
                    && (changed || self.data.state.status != InputStatus::Live)
                {
                    self.data.state.sample_input(
                        HID_DEVICE_ID,
                        frame.clone(),
                        &self.data.profile,
                        now as u64,
                    );
                }
                self.hid_input = Some(frame);
            }
            Ok(None) => {}
            Err(error) => {
                self.hid_input = None;
                self.hid_received = None;
                self.hid_error = Some(error.into());
                self.poll();
            }
        }
    }

    fn hid_status(&mut self, status: &str, message: String, make: String) {
        let Some(connection) = &mut self.data.browser_connection else {
            return;
        };
        connection.busy = matches!(status, "requesting" | "disconnecting");
        // Waiting for radio input still owns an open receiver connection and
        // must keep Disconnect available. Live requires a fresh input report.
        connection.connected = matches!(status, "connected" | "waiting");
        self.trouble = (status == "error").then(|| message.clone());
        connection.message = message;
        if status == "connected" {
            self.sony = SonyHid::of(&make);
        }
        self.hid_make = make;
        self.hid_input = None;
        self.hid_received = None;
        self.hid_error = None;
        // One that was plugged in or was there already waits until it is used, and leaves the page to the pointer. So does
        // one that was turned off.
        let chosen = if status == "connected" && self.asked {
            Some(Some(HID_DEVICE_ID.into()))
        } else if self.tracker.selected.as_deref() == Some(HID_DEVICE_ID) {
            Some(None)
        } else {
            None
        };
        if !matches!(status, "requesting" | "waiting") {
            self.asked = false;
        }
        if let Some(chosen) = chosen {
            self.data.state.unavailable(InputStatus::Unavailable);
            self.select(chosen);
        } else {
            self.poll();
        }
        if status == "connected" {
            self.arrived = self.kind(HID_DEVICE_ID).screen;
        }
    }

    fn hid_device(&self) -> Device {
        let input = self.hid_input.clone().unwrap_or_default();
        Device {
            held: [input.down(Control::L1), input.down(Control::R1)],
            input,
            id: HID_DEVICE_ID.into(),
            name: self.kind(HID_DEVICE_ID).name,
            standard: true,
        }
    }

    pub(super) fn poll(&mut self) {
        let mut result = gamepad::devices();
        let hid_connected = self.hid_connected();
        if hid_connected {
            let device = self.hid_device();
            match &mut result {
                Ok(devices) => devices.push(device),
                Err(_) => result = Ok(vec![device]),
            }
        }
        if self.tracker.selected.as_deref() == Some(HID_DEVICE_ID)
            && (!hid_connected
                || self
                    .hid_received
                    .is_none_or(|received| now_ms() - received > 1500.0))
        {
            self.hid_unavailable(hid_connected, result);
        } else {
            self.sample_devices(result);
        }
        self.take_turns();
    }

    fn hid_unavailable(&mut self, connected: bool, result: Result<Vec<Device>, String>) {
        let old = self.data.state.status.clone();
        self.data.state.unavailable(if connected {
            InputStatus::Unavailable
        } else {
            InputStatus::Disconnected
        });
        if let Ok(devices) = result {
            self.data.settings.devices = devices;
        }
        let error = connected.then(|| {
            self.hid_error.clone().unwrap_or_else(|| {
                if self.hid_received.is_some() {
                    "Controller input stopped. Check the controller or receiver connection."
                } else {
                    "Waiting for controller input…"
                }
                .into()
            })
        });
        if old != self.data.state.status || self.data.settings.error != error {
            self.data.settings.error = error;
        }
    }

    fn sample_devices(&mut self, result: Result<Vec<Device>, String>) {
        match result {
            Ok(devices) => {
                self.data.settings.error = None;
                self.tracker.sample_timed(
                    &mut self.data.state,
                    &devices,
                    &[],
                    now_ms() as u64,
                    &self.data.profile,
                );
                self.data.settings.devices = devices;
            }
            Err(e) => {
                if self.data.state.status != InputStatus::Unavailable
                    || self.data.settings.error.as_ref() != Some(&e)
                {
                    self.data.state.unavailable(InputStatus::Unavailable);
                    self.data.settings.error = Some(e);
                }
            }
        }
    }
}
