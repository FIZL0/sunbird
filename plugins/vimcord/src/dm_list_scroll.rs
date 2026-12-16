//! Where vimcord's ring keys left the channels pane's ring, to scroll the
//! list there before the focus comes back (task B79).
//!
//! Discord's focus jump lands on the DM list itself, and the Tab after it
//! enters the list on the row Discord rang last, but only while that row is
//! drawn. Once the row has scrolled out of view (the opens of a held j, a
//! wheel, the list sorting itself again) the Tab skips the list: no row is
//! rung, and G, g g, Ctrl-d and Return do nothing. Discord gives no way to
//! read where that row is, but vimcord moved it there: `G` leaves it on the
//! last row, `g` `g` on the first, and Downs and Ups from either end a few
//! rows on. So before the jump vimcord scrolls the list to that end with
//! the runtime's `scroll-at`, which draws the row again.

use crate::{
   dm_list_walk::Walk,
   keymap::Press,
};

/// The end of the list the ring was left at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingEnd {
   /// The first row (Friends in the DM list), after `g` `g`.
   Top,
   /// The last row, after `G`.
   Bottom,
}

/// Rows from its end the ring may be and still show once the list is
/// scrolled to that end: one Ctrl-d's ([`crate::keymap::LIST_HALF_ROWS`]),
/// half the DM list on a laptop's screen.
pub const NEAR_ROWS: usize = 8;

/// Wheel lines that scroll any DM list to an end: about 40 px a line, more
/// than a list of a few thousand rows, within `scroll-at`'s 10000.
pub const END_LINES: f32 = 5_000.0;

/// Where the window's DM list is, in px from its top left: right of the
/// servers column (72 px) in the channel column (at least 240 px wide),
/// below its header and search, above the account panel in any window
/// taller than about 400 px.
pub const LIST_X: f32 = 180.0;
/// See [`LIST_X`].
pub const LIST_Y: f32 = 300.0;

/// Whether Discord's shortcut `press` may open another server, whose
/// channel list has a ring of its own: `g` `t` and `g` `T` (Ctrl+Alt+Down
/// and Up), Space backtick (Ctrl+Alt+Right), back and forward (Alt+Left and
/// Right) and the unread and mention jumps (Alt+Shift). Alt+Down and Up
/// (`j`, `k`, `J`, `K`) open the next channel in the same list.
pub fn leaves_list(press: &Press) -> bool {
   (press.ctrl && press.alt) || (press.alt && press.shift) || (press.alt && matches!(press.key, "Left" | "Right"))
}

/// Where vimcord's ring keys left the ring: rows from one end of the list,
/// or not known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RingPlace {
   end:  Option<RingEnd>,
   rows: usize,
}

impl RingPlace {
   /// Not known: vimcord scrolls nothing.
   pub const fn unknown() -> Self {
      Self { end: None, rows: 0 }
   }

   /// Where a fresh Discord keeps the ring: on Friends, the DM list's first
   /// row, which its first Tab into the list rings (tasks B75, B79).
   pub const fn start() -> Self {
      Self { end: Some(RingEnd::Top), rows: 0 }
   }

   /// The end a walk of the ring went to.
   pub const fn walked(walk: Walk) -> Self {
      let end = match walk {
         Walk::Down => RingEnd::Bottom,
         Walk::Up => RingEnd::Top,
      };
      Self { end: Some(end), rows: 0 }
   }

   /// After ring keys `sends` reached the list: each plain Down moves the
   /// ring a row down and each Up a row up, so it is forgotten once it is
   /// more than [`NEAR_ROWS`] rows from its end.
   #[must_use]
   pub fn after(self, sends: &[Press]) -> Self {
      let Some(end) = self.end else {
         return self;
      };
      let mut rows = self.rows;
      for press in sends {
         if press.ctrl || press.shift || press.alt {
            continue;
         }
         let away = match (press.key, end) {
            ("Down", RingEnd::Top) | ("Up", RingEnd::Bottom) => true,
            ("Up", RingEnd::Top) | ("Down", RingEnd::Bottom) => false,
            // Discord's End and Home ring a row it has not drawn (see
            // dm_list_walk): where the ring is then is not known.
            ("End" | "Home", _) => return Self::unknown(),
            _ => continue,
         };
         rows = if away { rows + 1 } else { rows.saturating_sub(1) };
         if rows > NEAR_ROWS {
            return Self::unknown();
         }
      }
      Self { end: Some(end), rows }
   }

   /// The end the ring was left at, for the log.
   pub const fn end(self) -> Option<RingEnd> {
      self.end
   }

   /// The wheel lines that scroll the list to the ring's end, down when
   /// positive: none while it is not known.
   pub const fn lines(self) -> Option<f32> {
      match self.end {
         Some(RingEnd::Top) => Some(-END_LINES),
         Some(RingEnd::Bottom) => Some(END_LINES),
         None => None,
      }
   }
}
