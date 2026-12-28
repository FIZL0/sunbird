//! Runs vimcord's keymap unit tests on the host; see this crate's Cargo.toml.

#[path = "../../src/keymap.rs"]
pub mod keymap;

#[path = "../../src/key_repeat.rs"]
pub mod key_repeat;

#[cfg(test)]
#[path = "../../src/key_repeat_tests.rs"]
mod key_repeat_tests;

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

#[path = "../../src/fresh_rows.rs"]
pub mod fresh_rows;

#[cfg(test)]
#[path = "../../src/fresh_rows_tests.rs"]
mod fresh_rows_tests;

#[path = "../../src/channel_open.rs"]
pub mod channel_open;

#[cfg(test)]
#[path = "../../src/channel_open_tests.rs"]
mod channel_open_tests;

#[path = "../../src/dm_list_walk.rs"]
pub mod dm_list_walk;

#[cfg(test)]
#[path = "../../src/dm_list_walk_tests.rs"]
mod dm_list_walk_tests;

#[path = "../../src/dm_list_scroll.rs"]
pub mod dm_list_scroll;

#[cfg(test)]
#[path = "../../src/dm_list_scroll_tests.rs"]
mod dm_list_scroll_tests;

#[path = "../../src/left_row.rs"]
pub mod left_row;

#[cfg(test)]
#[path = "../../src/left_row_tests.rs"]
mod left_row_tests;

#[path = "../../src/picker_watch.rs"]
pub mod picker_watch;

#[cfg(test)]
#[path = "../../src/picker_watch_tests.rs"]
mod picker_watch_tests;

#[path = "../../src/held_clock.rs"]
pub mod held_clock;

#[cfg(test)]
#[path = "../../src/held_clock_tests.rs"]
mod held_clock_tests;

#[path = "../../src/hold_speed.rs"]
pub mod hold_speed;

#[cfg(test)]
#[path = "../../src/hold_speed_tests.rs"]
mod hold_speed_tests;

#[cfg(test)]
#[path = "../../src/act_typing_tests.rs"]
mod act_typing_tests;
