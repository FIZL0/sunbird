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
//! the rows below between steps. vimcord cannot tell the DM list from a
//! server's channel list (the desktop's place names no server), and the walk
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
   /// The key each step sends, [`STEP_ROWS`] times.
   pub const fn key(self) -> &'static str {
      match self {
         Self::Down => "Down",
         Self::Up => "Up",
      }
   }
}

/// The number Discord keeps for the DM list's Friends row, its first
/// (journal/2026-12-10-R27-ring-over-channel-rows-control).
pub const FRIENDS_ROW: u32 = 105;

/// Whether the open channel, by the names the host gives it, is a DM's: a
/// channel with no server. With neither name, vimcord cannot tell.
pub const fn dm_open(channel_named: bool, guild_named: bool) -> bool {
   channel_named && !guild_named
}

/// The row the runtime's ring-row call puts the ring on for `walk` (task
/// F47b), where vimcord knows that row's number: Friends for `g` `g` in the
/// DM list. The last DM's number is Discord's own, unknown to vimcord, and a
/// server's rows have numbers of their own (a number that is no row's takes
/// the ring off the rows), so `G`, and both keys in a server, walk.
pub const fn named_row(walk: Walk, dm_open: bool) -> Option<u32> {
   match walk {
      Walk::Up if dm_open => Some(FRIENDS_ROW),
      _ => None,
   }
}

/// Puts the ring where `walk` goes with `ring_row` (the runtime's call) when
/// [`named_row`] names a row, and gives back the walk still to run: `walk`
/// when no row is named or the call errs (Discord's ring was not found),
/// `None` when the call put the ring on the row.
pub fn ring_or_walk<E>(
   walk: Walk,
   dm_open: bool,
   ring_row: impl FnOnce(u32) -> Result<(), E>,
) -> Option<Walk> {
   match named_row(walk, dm_open) {
      Some(row) if ring_row(row).is_ok() => None,
      _ => Some(walk),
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
