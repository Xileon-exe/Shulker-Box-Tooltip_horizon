//! Shulker Box Tooltip for Horizon: shulker box contents preview on item hover.
//!
//! A WebAssembly Horizon mod. `docs/modding/src/start/writing-hooks.md`: one
//! crate whose root implements `mod_api::Hooks`, marked with
//! `#[mod_api::horizon_mod]`.
//!
//! The port keeps the original's logic in `crate::logic` and its settings in
//! `crate::config`; both are plain Rust with the original's constants, order and
//! conversions, and are tested without the SDK
//! (`cargo test --no-default-features`).

pub mod config;
pub mod logic;

#[cfg(feature = "horizon")]
mod glue;

#[cfg(feature = "horizon")]
pub use glue::Mod;
