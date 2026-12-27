//! Platform-independent display state. This never changes Steam's state.
mod bridge;
mod companion_link;
mod gestures;
mod hotkey_api;
mod hotkeys;
mod input;
mod kind;
mod preferences;
mod profile;
pub mod raw_order;
mod sony_hid;
mod state;
mod trackpads;
mod turns;

pub mod steam_hid;
pub mod xbox_usb;

pub use bridge::{BridgeClient, BridgeSnapshot, HostSettings, ModeCommand, validate_request};
pub use companion_link::{CompanionEndpoint, HostedViewer};
pub use gestures::{
    ControlPage, DashboardProfile, GestureMark, Gestures, Lane, Phase, Recipe, SteeringProfile,
};
pub use hotkey_api::HotkeyApi;
pub use hotkeys::Hotkeys;
pub use input::{
    Control, Device, DeviceSelection, InputChange, InputEvent, InputFrame, InputFreshness,
    InputTracker, MotionSample, PadContact, physical_device_identity,
};
pub use kind::Kind;
pub use preferences::{Preferences, can_enter_hud, page_shortcut};
pub use profile::{Binding, Bindings, Context, Mode, Profile, ProfileSlot};
pub use sony_hid::SonyHid;
pub use state::{InputStatus, State, View};
pub use trackpads::{PadDoubleTap, PadRegions, PadZone, TrackpadBindings};
pub use turns::Turns;
