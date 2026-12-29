//! Executable, release-derived browser layout demonstration.
#[cfg(all(test, target_arch = "wasm32"))]
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);
mod activators;
pub(crate) mod analog;
#[cfg(test)]
mod analog_tests;
mod commands;
#[cfg(test)]
mod coverage_tests;
pub(crate) mod data;
mod engine;
#[cfg(test)]
mod fuzz_tests;
mod gyro;
#[cfg(test)]
mod gyro_shift_tests;
#[cfg(test)]
mod inheritance_tests;
mod input;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(any(feature = "web", test))]
mod outcome;
mod output;
#[cfg(test)]
mod parity_tests;
pub(crate) mod pointer;
#[cfg(test)]
mod position_tests;
pub(crate) mod presentation;
mod resolve;
mod session;
mod soft;
#[cfg(test)]
mod tests;
mod watch;
#[cfg(test)]
mod watch_tests;

pub(crate) use analog::Surface;
#[cfg(test)]
pub(crate) use data::always;
pub use data::{Catalog, Layout};
pub(crate) use data::{Condition, Entry, Operation, Settings};
pub use engine::Engine;
#[cfg(test)]
pub(crate) use engine::effort;
pub(crate) use engine::{Act, Binding, Phase};
pub(crate) use gyro::Gyro;
pub use input::Input;
#[cfg(any(feature = "web", test))]
pub(crate) use outcome::Ahead;
#[cfg(any(feature = "web", test))]
pub(crate) use output::Event;
pub(crate) use output::Output;
#[cfg(any(feature = "web", test))]
pub(crate) use session::RecordedInput;
pub use session::Session;
#[cfg(any(feature = "web", test))]
pub(crate) use watch::Gesture;
#[cfg(any(feature = "web", test))]
pub(crate) use watch::{Countdown, Wait};
