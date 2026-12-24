pub mod core;
pub mod demo;
#[cfg(any(feature = "ui", feature = "web"))]
pub mod frame;
pub mod platform;
#[cfg(any(feature = "web", test))]
mod playground;
#[cfg(feature = "ui")]
pub mod ui;
pub const BUNDLED_PROFILE: &str = include_str!("../profiles/ibex-1.0-default.json");
