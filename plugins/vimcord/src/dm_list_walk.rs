//! `G` and `g` `g` in the DM list (task B75): the ring walks to the last or
//! first row in paced steps of Downs or Ups.
//!
//! Discord's End and Home in the DM list ring a row it has not drawn (Home
//! from the list's bottom rang Friends, scrolled out of view): the list does
//! not scroll to it, the ring shows nowhere, and the keys after it, and the
//! focus jump that picks a pane, reach nothing. A Down or Up rings the next
//! row and scrolls it into view, but only as far as the rows Discord has
//! drawn: 60 Downs at once and 400 at once stopped on the same row. So the
//! Downs go [`STEP_ROWS`] at a time, [`STEP_MS`] apart, for Discord to draw
//! the rows below between steps. A server's channel list scrolls to End and
//! Home itself and keeps them.

use crate::keymap::{
   Pane,
   Press,
};

/// Rows the ring moves per step: as many as Discord draws below the ring.
pub const STEP_ROWS: usize = 8;

/// Milliseconds between steps: a few frames, for the list to draw.
pub const STEP_MS: u32 = 30;

/// Steps per walk: more rows than a DM list holds, about 2 s. The next key
/// stops the walk, so Return opens the row the ring is on then.
pub const STEPS: u32 = 60;

/// Which way the ring walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk {
   /// To the last row, for `G`.
   Down,
   /// To the first row (Friends), for `g` `g`.
   Up,
}

impl Walk {
   /// The key each step sends, [`STEP_ROWS`] times.
   pub const fn key(self) -> &'static str {
      match self {
         Self::Down => "Down",
         Self::Up => "Up",
      }
   }
}

/// `sends`, as they go to `pane`'s list, without End or Home in the DM list
/// (`in_server` false), and the walk that takes their place.
pub fn take_ends(pane: Pane, in_server: bool, sends: Vec<Press>) -> (Vec<Press>, Option<Walk>) {
   if pane != Pane::Channels || in_server {
      return (sends, None);
   }
   let mut walk = None;
   let rest = sends
      .into_iter()
      .filter(|press| {
         let plain = !press.ctrl && !press.shift && !press.alt;
         match press.key {
            "End" if plain => walk = Some(Walk::Down),
            "Home" if plain => walk = Some(Walk::Up),
            _ => return true,
         }
         false
      })
      .collect();
   (rest, walk)
}
