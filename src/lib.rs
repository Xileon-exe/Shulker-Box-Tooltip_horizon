//! Shulker Box Tooltip for Horizon: the contents of a shulker box, a bundle or
//! another container in the item's tooltip.
//!
//! A WebAssembly Horizon mod: one crate whose root implements
//! `mod_api::Hooks`, marked with `#[mod_api::horizon_mod]`
//! (`docs/modding/src/start/writing-hooks.md`).
//!
//! The original's behaviour is kept in `crate::logic` and its settings in
//! `crate::config`; both are plain Rust with the original's constants, order
//! and conversions, and are tested without running the game (`cargo test`).

pub mod config;
pub mod logic;

mod glue;
mod settings_screen;

pub use glue::Mod;
