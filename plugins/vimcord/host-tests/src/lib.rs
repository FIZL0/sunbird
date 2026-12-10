//! Runs vimcord's keymap unit tests on the host; see this crate's Cargo.toml.

#[path = "../../src/keymap.rs"]
pub mod keymap;

#[path = "../../src/hints.rs"]
pub mod hints;

#[path = "../../src/message.rs"]
pub mod message;

#[path = "../../src/open.rs"]
pub mod open;

#[path = "../../src/look.rs"]
pub mod look;

#[path = "../../src/cursor_steps.rs"]
pub mod cursor_steps;

#[cfg(test)]
#[path = "../../src/cursor_steps_tests.rs"]
mod cursor_steps_tests;

#[path = "../../src/channel_open.rs"]
pub mod channel_open;

#[cfg(test)]
#[path = "../../src/channel_open_tests.rs"]
mod channel_open_tests;
