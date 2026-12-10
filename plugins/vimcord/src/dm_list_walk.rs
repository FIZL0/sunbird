//! `G` and `g` `g` in the channels pane (task B75): the ring walks to the
//! list's last or first row in paced steps of Downs or Ups.
//!
//! Discord's End and Home in the DM list ring a row it has not drawn (Home
//! from the list's bottom rang Friends, scrolled out of view): the list does
//! not scroll to it, the ring shows nowhere, and the keys after it, and the
//! focus jump that picks a pane, reach nothing. A Down or Up rings the next
//! row and scrolls it into view, but only as far as the rows Discord has
//! drawn: 60 Downs at once and 400 at once stopped on the same row. So the
//! Downs go [`STEP_ROWS`] at a time, [`STEP_MS`] apart, for Discord to draw
//! the rows below between steps; `g` `g`'s Ups go in batches with longer
//! waits, as paced Ups made Discord panic ([`UP_STEP_ROWS`]). vimcord cannot
//! tell the DM list from a server's channel list (the desktop's place names
//! no server), and the walk
//! reaches a server's last and first rows too, so it walks in both.

use crate::keymap::{
   Pane,
   Press,
};

/// Rows the ring moves per step: no more than Ctrl-d's, which stay within
/// the rows Discord draws below the ring.
pub const STEP_ROWS: usize = 8;

/// Milliseconds between steps: a few frames, for the list to draw.
pub const STEP_MS: u32 = 30;

/// Steps per walk: more rows than a DM list holds, under 2 s. The next key
/// stops the walk, so Return opens the row the ring is on then.
pub const STEPS: u32 = 60;

/// Ups `g` `g` sends at once each step: more than the rows Discord draws
/// above the ring, which is as far as Ups sent together move it (about 15
/// rows in the DM list; 480 at once moved it no further).
///
/// `G`'s paced Downs never made Discord panic, but Ups did (task B85):
/// "attempted to dereference an ArenaRef after its Arena was cleared"
/// (gpui-pre's arena.rs), most often at load 20-45, in Discord's own
/// handling of the keys. Ups 8 at a time every 30 ms, 2 every 30 ms, and
/// 1 every 10 or 20 ms all panicked within a few walks while the list
/// scrolled up. Ups that waited and went to Discord in one batch of up to
/// 320 never did. So `g` `g` sends its Ups together and waits
/// [`UP_STEP_MS`] for the list to scroll before the next batch.
pub const UP_STEP_ROWS: usize = 40;

/// Milliseconds between `g` `g`'s batches of Ups: 200 and 300 made no panic
/// in 18 walks at load 23-37, and the ring reached Friends from the bottom
/// of a DM list of about 150 rows in about 2.5 s.
pub const UP_STEP_MS: u32 = 200;

/// Batches per `g` `g` walk: at about 15 rows a batch, more rows than a DM
/// list holds, in 8 s.
pub const UP_STEPS: u32 = 40;

/// How a walk steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
   /// Keys sent at once each step.
   pub rows:  usize,
   /// Milliseconds waited after each step.
   pub ms:    u32,
   /// Steps, unless a key stops the walk first.
   pub steps: u32,
}

/// How many times `pane`'s list gets the focus jump and the keys that ring a
/// row when a ring key must put the focus back in it ([`crate::press`]'s
/// refocus, after `j` gave the message box the focus): twice in the channels
/// pane (task B82). Now and then, more often under load and mostly on the
/// first `G` after a server opened, Shift+Tab and Tab after the jump passed
/// the channel list and rang the pane divider beside it, so the walk's
/// Downs and the keys after it moved nothing. A second round, which leaves
/// the list for the servers list and comes back, never failed in the few
/// tries made of it, in the DM list or a server's (vimcord cannot tell them
/// apart, so both get it); after a first round that worked it rings the
/// same row again.
pub fn refocus_rounds(pane: Pane) -> u32 {
   if pane == Pane::Channels { 2 } else { 1 }
}

/// Which way the ring walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk {
   /// To the last row, for `G`.
   Down,
   /// To the first row (Friends in the DM list), for `g` `g`.
   Up,
}

impl Walk {
   /// The key each step sends, [`Walk::pace`]'s `rows` times.
   pub const fn key(self) -> &'static str {
      match self {
         Self::Down => "Down",
         Self::Up => "Up",
      }
   }

   /// How the walk steps: `G` in small fast steps, `g` `g` in batches with
   /// a wait between ([`UP_STEP_ROWS`]).
   pub const fn pace(self) -> Pace {
      match self {
         Self::Down => Pace { rows: STEP_ROWS, ms: STEP_MS, steps: STEPS },
         Self::Up => Pace { rows: UP_STEP_ROWS, ms: UP_STEP_MS, steps: UP_STEPS },
      }
   }
}

/// `sends`, as they go to `pane`'s list, without End or Home in the
/// channels pane, and the walk that takes their place.
pub fn take_ends(pane: Pane, sends: Vec<Press>) -> (Vec<Press>, Option<Walk>) {
   if pane != Pane::Channels {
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
