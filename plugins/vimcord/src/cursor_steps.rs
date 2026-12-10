//! What j and k do to the message cursor, apart from the host: which row
//! they put it on, and how a move waits for the list to draw after a scroll
//! at its edge. `cursor.rs` carries it out; the host tests run it against a
//! list that draws late.
//!
//! A j on the bottom row scrolls the list a nudge and waits for it to draw
//! before taking the row past it. A j or k that comes during that wait only
//! counts on it: it neither moves the cursor nor scrolls again, so the row
//! the wait counts from stays on screen. Once the list has drawn, the wait
//! takes as many rows as it counted, as far as the rows drawn reach; rows
//! left over scroll another nudge and wait again (task B66).
//!
//! Just after a scroll the host can report only the one or two rows a frame
//! drew, without the cursor's (seen in vimcord-check, task B66). Taking the
//! row nearest to the cursor then skipped messages, so a cursor whose row is
//! missing waits and looks again first.

/// A move waiting for the list to draw: `rows` on from the row the cursor
/// was on when it began, down when above zero, up when below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
   /// The message the cursor was on when the wait began.
   pub from:   Option<u64>,
   /// Rows on from it, newer when above zero.
   pub rows:   i32,
   /// Waits in a row that found no row past the cursor, or not the
   /// cursor's row: the list is at its end, or slow to draw.
   pub stalls: u8,
}

impl Rows {
   /// A new wait `rows` on from `from`.
   pub const fn new(from: Option<u64>, rows: i32) -> Self {
      Self { from, rows, stalls: 0 }
   }

   const fn stalled(self) -> Self {
      Self { stalls: self.stalls.saturating_add(1), ..self }
   }
}

/// How many waits in a row may find no row past the cursor, or not the
/// cursor's row, before the move ends where it is: at the newest or oldest
/// message the list cannot scroll further. Six nudges make more than a
/// page, past any message's row: with three, a tall row (a picture) lost a
/// k in vimcord-check's walk (task F40).
pub const STALLS: u8 = 6;

/// How many looks a wait takes for the row it counts from before it takes
/// the row nearest to it: after `u` or `d` paged it off screen, the cursor
/// waits no longer than this.
pub const RECHECKS: u8 = 3;

/// What one j (`down`) or k does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
   /// No rows on screen: page instead.
   Page,
   /// The cursor goes on message `id`; `nudge` when its row is at the
   /// list's edge and may be cut off, so the list scrolls a nudge.
   Put { id: u64, nudge: bool },
   /// Scroll a nudge, then wait for the list to draw and take [`Rows`].
   Wait(Rows),
   /// The cursor's row is not among the rows drawn: wait without scrolling
   /// and take [`Rows`] once it is.
   Recheck(Rows),
   /// A wait is already on: it now takes [`Rows`]. Nothing scrolls.
   Count(Rows),
}

/// One j (`down`) or k over the rows on screen, `drawn` oldest first, with
/// the cursor on `at` and `pending` the move still waiting, if any.
pub fn along(drawn: &[u64], at: Option<u64>, pending: Option<Rows>, down: bool) -> Along {
   let step = if down { 1 } else { -1 };
   if let Some(wait) = pending {
      return Along::Count(Rows { rows: wait.rows + step, ..wait });
   }
   if drawn.is_empty() {
      return Along::Page;
   }
   let Some(at) = at else {
      // No cursor yet: it starts on the newest row.
      return Along::Put { id: nearest(drawn, None), nudge: false };
   };
   let Some(here) = drawn.iter().position(|&row| row == at) else {
      // Its row is not drawn: scrolled off (a wait puts it on the nearest
      // row then), or a frame that drew only some rows.
      return Along::Recheck(Rows::new(Some(at), step));
   };
   let next = if down { here.checked_add(1) } else { here.checked_sub(1) };
   match next.and_then(|next| drawn.get(next).map(|&id| (next, id))) {
      // The top and bottom rows may be cut off by the list's edge.
      Some((next, id)) => Along::Put { id, nudge: next == 0 || next == drawn.len() - 1 },
      // Already on the edge row: scroll, then take the row past it.
      None => Along::Wait(Rows::new(Some(at), step)),
   }
}

/// How a waiting move ends once the list has drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
   /// The cursor goes on message `id`, and the move is over.
   Put(u64),
   /// The cursor goes on message `id`, the list scrolls a nudge the way
   /// [`Rows`] goes, and the rest waits again.
   Further(u64, Rows),
   /// The row it counts from is not drawn: wait again without scrolling.
   Recheck(Rows),
}

/// How a waiting move ends: `rows` on from the row it began on, as far as
/// the rows on screen reach. Rows past the first or last row drawn go on
/// after another nudge and wait, until [`STALLS`] waits in a row drew no row
/// past it. When the row it counts from is not drawn it looks again, and
/// after [`RECHECKS`] looks takes the row nearest to it. None with no rows on
/// screen.
pub fn landing(drawn: &[u64], wait: Rows) -> Option<Landing> {
   let last = drawn.len().checked_sub(1)?;
   let Some(here) = wait.from.and_then(|id| drawn.iter().position(|&row| row == id)) else {
      if wait.from.is_some() && wait.stalls + 1 < RECHECKS {
         return Some(Landing::Recheck(wait.stalled()));
      }
      return Some(Landing::Put(nearest(drawn, wait.from)));
   };
   let to = i64::try_from(here).unwrap_or(i64::MAX) + i64::from(wait.rows);
   let at = to.clamp(0, i64::try_from(last).unwrap_or(i64::MAX));
   let id = drawn[usize::try_from(at).unwrap_or(0)];
   let left = i32::try_from(to - at).unwrap_or(0);
   if left == 0 {
      return Some(Landing::Put(id));
   }
   let stalls = if Some(id) == wait.from { wait.stalls + 1 } else { 0 };
   if stalls >= STALLS {
      return Some(Landing::Put(id));
   }
   Some(Landing::Further(id, Rows { from: Some(id), rows: left, stalls }))
}

/// The row nearest to message `id` by time, or the newest row without one.
pub fn nearest(drawn: &[u64], id: Option<u64>) -> u64 {
   let newest = drawn.last().copied().unwrap_or_default();
   id.and_then(|id| drawn.iter().copied().min_by_key(|row| row.abs_diff(id)))
      .unwrap_or(newest)
}
