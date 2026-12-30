//! What j and k do to the message cursor, apart from the host: which row
//! they put it on, and how a move waits for the list to draw after a scroll
//! at its edge. `cursor.rs` carries it out; the host tests run it against a
//! list that draws late.
//!
//! A held j or k must move one message per key repeat, at the system's
//! repeat rate, and stop the moment the key is let go (task B72). So the
//! list scrolls a nudge ahead of the cursor: when the cursor comes within
//! [`MARGIN`] rows of the list's edge, before it reaches the edge row, so
//! the rows past it are drawn by the next repeat. One nudge waits for the
//! list to draw before the next is asked, so the list never runs away from
//! the cursor.
//!
//! A j on the edge row all the same (the list drew late, or a tall row)
//! scrolls a nudge and waits for it to draw before taking the row past it.
//! The wait ends as soon as the list draws the row past the cursor
//! ([`drew`]), not after a fixed time. A j or k that comes during the wait, before the
//! list drew, joins it: the wait takes at most one row either way, so
//! presses never queue up to move the cursor after the key is let go. One
//! that comes after the list drew lands the wait first and then moves on
//! its own ([`Along::Land`]).
//!
//! Just after a scroll the host can report only the one or two rows a frame
//! drew, without the cursor's (seen in vimcord-check, task B66). Taking the
//! row nearest to the cursor then skipped messages, so a cursor whose row is
//! missing waits and looks again first.

use crate::hold_speed::TOP_SPEED;

/// A move waiting for the list to draw: `rows` on from the row the cursor
/// was on when it began, down when above zero, up when below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
   /// The message the cursor was on when the wait began.
   pub from:   Option<u64>,
   /// Rows on from it, newer when above zero: -1, 0 or 1.
   pub rows:   i32,
   /// Waits in a row that found no row past the cursor: the list is at its
   /// end, or slow to draw.
   pub stalls: u8,
   /// Looks in a row that did not find the cursor's row: a frame that drew
   /// only some rows, or the cursor scrolled off screen. Counted apart from
   /// `stalls`, so waits at the edge do not use up the looks (task B69).
   pub looks:  u8,
   /// The rows on screen when the wait began ([`view`]): the list has
   /// drawn since once they differ.
   pub view:   u64,
   /// Whether the row it counts from was on screen when the wait began:
   /// then a row past it the other way is never taken ([`nearest_toward`]).
   pub seen:   bool,
   /// The rows on screen ([`view`]) when the list last scrolled back to the
   /// row it counts from ([`Landing::Back`]).
   pub back:   Option<u64>,
}

impl Rows {
   /// A new wait `rows` on from `from`, with `drawn` on screen.
   pub fn new(from: Option<u64>, rows: i32, drawn: &[u64]) -> Self {
      let seen = from.is_some_and(|id| drawn.contains(&id));
      Self { from, rows, stalls: 0, looks: 0, view: view(drawn), seen, back: None }
   }

   const fn looked(self, view: u64) -> Self {
      Self { looks: self.looks.saturating_add(1), view, ..self }
   }
}

/// Whether a wait can land early on the rows `drawn`: the list drew since
/// it began, and the row it goes to is drawn, or the row it counts from is
/// gone (it looks again then). Rows that changed without bringing a row past
/// the cursor (a row dropped at the far edge before the scroll drew) are not
/// enough: landing on them found nothing past the cursor and nudged again,
/// and two such early landings used up the looks, so a frame that drew only
/// some rows then put the cursor past a message (task B69). The wait ends
/// after its full time then.
///
/// Fewer rows than when the wait began are enough: a tall row came in. Just
/// after a scroll GPUI can draw a frame of only some rows (the ones the
/// scroll brought in and the cursor's, not next to each other), but the host
/// does not report such a frame as the rows on screen (task B72a; it did in
/// task B69, and a wait then waited its full time on fewer rows).
pub fn drew(drawn: &[u64], wait: Rows) -> bool {
   if drawn.is_empty() || view(drawn) == wait.view {
      return false;
   }
   let Some(here) = wait.from.and_then(|id| drawn.iter().position(|&row| row == id)) else {
      return true;
   };
   // One row past the cursor is enough for a wait of several: it goes as far
   // as the rows drawn reach ([`landing`], task B126b).
   let to = i64::try_from(here).unwrap_or(i64::MAX) + i64::from(wait.rows.signum());
   (0..i64::try_from(drawn.len()).unwrap_or(i64::MAX)).contains(&to)
}

/// A mark of the rows on screen, `drawn`: it changes when the list draws
/// other rows.
pub fn view(drawn: &[u64]) -> u64 {
   // FNV-1a over the ids.
   drawn.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &id| {
      id.to_le_bytes()
         .iter()
         .fold(hash, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
   })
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

/// How many looks a wait takes for a row the list scrolled past, scrolling
/// back to it. Taking the nearest row the way the key goes skipped the
/// messages between, up to 6 on a busy machine (task B189).
pub const BACK_LOOKS: u8 = 12;

/// After how many looks at the same rows the list scrolls back once more:
/// that scroll was lost. One a look added up while Discord drew nothing, and
/// took the list past the row the other way.
const BACK_AGAIN: u8 = 5;

/// How many rows from the list's edge the cursor's row may come before the
/// list scrolls a nudge ahead of it (task B72), and at most a third of the
/// rows on screen. The edge row itself may be cut off; the rows inside it
/// are the next repeats' rows.
pub const MARGIN: usize = 2;

/// Rows past the cursor that a sped-up key keeps for its next repeats.
const KEPT: usize = 3;

/// How many rows a press that moves `speed` goes with `past` rows on screen
/// past the cursor: as it nears the edge it goes slower, one row a repeat at
/// the last, so the repeats until the next nudge draws still move it. Going
/// straight to the edge left those repeats nothing to move (task B126b). A
/// repeat that came late counts for more than [`TOP_SPEED`] and may go to the
/// edge row: the ones after it are late too (task B189).
pub fn pace(past: usize, speed: usize) -> usize {
   let kept = if speed > TOP_SPEED { 0 } else { KEPT };
   speed.min(past.saturating_sub(kept)).max(1)
}

/// How near the edge, in rows, a press that moves `speed` has the list
/// scroll a nudge, with `rows` on screen: [`MARGIN`], and more for a
/// sped-up key, at most a third of the rows.
pub fn margin(rows: usize, speed: usize) -> usize {
   (MARGIN * speed.max(1)).min(rows / 3)
}

/// The rows `drawn`, with the cursor's row on `at` and the known ones from
/// there on put back when it is just off screen: `before` are the rows that
/// were on screen with it. Where the two share a row the way the key goes,
/// what comes after the cursor is known, so a held key goes on at once. It
/// waited up to three looks for the row to come back (task B126b).
pub fn stitch(drawn: Vec<u64>, before: &[u64], at: Option<u64>, down: bool) -> Vec<u64> {
   let Some(at) = at.filter(|at| !drawn.contains(at)) else {
      return drawn;
   };
   let ahead = |row: u64| if down { row > at } else { row < at };
   if !before.contains(&at) || !before.iter().any(|&row| ahead(row) && drawn.contains(&row)) {
      return drawn;
   }
   let mut rows: Vec<u64> = before
      .iter()
      .chain(&drawn)
      .copied()
      .filter(|&row| row == at || ahead(row))
      .collect();
   rows.sort_unstable();
   rows.dedup();
   // Past the far end of the screen only what is drawn counts.
   let (first, last) = (drawn.first().copied(), drawn.last().copied());
   rows.retain(|&row| if down { Some(row) <= last } else { Some(row) >= first });
   rows
}

/// The most of a page a scroll goes from a cursor on the edge row: less than
/// the page, so its row stays on screen (task B101a).
pub const EDGE_REACH: f64 = 0.8;

/// The most of a page the list may scroll down, or up, with the cursor on
/// `at` and its row still on screen after: three quarters of the share of
/// the rows `drawn` that are before it on the side it moves to, as those
/// rows may be the short ones. From the edge row it goes to, which reaches
/// the edge of the list, [`EDGE_REACH`]. Half a page where its row is
/// not known (task B126b).
pub fn reach(drawn: &[u64], at: Option<u64>, down: bool) -> f64 {
   let Some(here) = at.and_then(|at| drawn.iter().position(|&row| row == at)) else {
      return 0.5;
   };
   if here == if down { drawn.len() - 1 } else { 0 } {
      return EDGE_REACH;
   }
   let before = if down { here } else { drawn.len() - 1 - here };
   #[expect(clippy::cast_precision_loss, reason = "a few dozen rows")]
   let share = before as f64 / drawn.len() as f64;
   share * 0.75
}

/// The scrolls of a held key that are on their way to the screen.
///
/// On a busy machine three or four nudges went out before a frame was drawn,
/// each let through by the one row the first had brought in, and took the
/// cursor's row off screen (task B189a).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnTheWay {
   /// The pages not seen drawn yet, down when above zero.
   pages: f64,
   /// The edge row they went from.
   edge:  u64,
   /// When the last was asked.
   at:    u64,
}

impl OnTheWay {
   pub const fn new() -> Self {
      Self { pages: 0.0, edge: 0, at: 0 }
   }

   /// The pages still due down, or up, at `now` with `drawn` on screen: what
   /// was asked, until two rows or more came in since. One alone may be the
   /// row at the edge, drawn before the scroll. None once the last was asked
   /// `within` milliseconds ago or more.
   pub fn due(self, drawn: &[u64], down: bool, now: u64, within: u64) -> f64 {
      if (self.pages > 0.0) != down || now.saturating_sub(self.at) >= within {
         return 0.0;
      }
      let came = drawn
         .iter()
         .filter(|&&row| if down { row > self.edge } else { row < self.edge })
         .count();
      if came >= 2 { 0.0 } else { self.pages.abs() }
   }

   /// The scrolls on their way once `pages` more are asked at `now`.
   #[must_use]
   pub fn and(self, pages: f64, drawn: &[u64], now: u64, within: u64) -> Self {
      let down = pages > 0.0;
      let edge = if down { drawn.last() } else { drawn.first() };
      let due = self.due(drawn, down, now, within) + pages.abs();
      Self { pages: due.copysign(pages), edge: edge.copied().unwrap_or(0), at: now }
   }
}

/// Whether the list drew since `wait` began and still shows no row past the
/// cursor, which is on the edge row: the nudge was too small for a tall row,
/// and another is due (task B126b).
pub fn needs_more(drawn: &[u64], wait: Rows) -> bool {
   view(drawn) != wait.view && at_edge(drawn, wait)
}

/// Which way the list scrolls to show the cursor's row `at` again, when none
/// of the rows `drawn` is it: down for a newer message than all of them, up
/// for an older one. None when it is on screen, or between them.
pub fn way_back(drawn: &[u64], at: Option<u64>) -> Option<bool> {
   let (at, oldest, newest) = (at?, *drawn.first()?, *drawn.last()?);
   if at > newest {
      Some(true)
   } else {
      (at < oldest).then_some(false)
   }
}

/// The longest a nudge takes to draw, in milliseconds: about 75 under load.
const NUDGE_DUE_MS: u64 = 250;

/// Whether a nudge of `pages` asked `age` milliseconds ago can still be on
/// its way for a j (`down`) or k. Inside a row taller than the nudge the rows
/// on screen stay the same once it drew: a j half a second after a k there
/// took the k's nudge for its own, did not scroll, and went off screen (task
/// B126b).
pub fn still_due(pages: f64, age: u64, down: bool) -> bool {
   (pages > 0.0) == down && age <= NUDGE_DUE_MS
}

/// Whether the list scrolls a nudge after a wait that landed on `id`, by
/// the edge ([`lands_near_edge`]): not while the last nudge is too `recent`
/// to show, but always from the edge row itself, which may be cut off and
/// which only that nudge's own draw can have brought in (task B126b).
pub fn scrolls_after(drawn: &[u64], id: u64, down: bool, recent: bool) -> bool {
   let edge = if down { drawn.last() } else { drawn.first() };
   lands_near_edge(drawn, id, down) && (!recent || edge == Some(&id))
}

/// Whether the cursor `wait` counts from is on the edge row it goes to.
pub fn at_edge(drawn: &[u64], wait: Rows) -> bool {
   wait.rows != 0 && waits_on_edge(drawn, wait.from, Some(view(drawn)), wait.rows > 0)
}

/// What one j (`down`) or k does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
   /// No rows on screen: page instead.
   Page,
   /// The cursor goes on message `id`; `nudge` when its row is within
   /// [`MARGIN`] of the list's edge, so the list scrolls a nudge ahead.
   Put { id: u64, nudge: bool },
   /// Scroll a nudge, then wait for the list to draw and take [`Rows`].
   Wait(Rows),
   /// Wait without scrolling and take [`Rows`] once the list has drawn:
   /// the cursor's row is not among the rows drawn, or the nudge asked for
   /// has not drawn yet.
   Recheck(Rows),
   /// A wait is on and the list has not drawn since it began: it now takes
   /// [`Rows`], at most one row either way. Nothing scrolls.
   Count(Rows),
   /// A wait is on and the list drew since it began: the wait lands now
   /// ([`landing`]), and then the key goes again.
   Land(Rows),
}

/// One j (`down`) or k over the rows on screen, `drawn` oldest first, with
/// the cursor on `at`, `pending` the move still waiting, if any, and
/// `nudged` the [`view`] of the rows on screen when the last nudge was
/// asked: while they are still the same, that nudge has not drawn yet.
pub fn along(
   drawn: &[u64],
   at: Option<u64>,
   pending: Option<Rows>,
   nudged: Option<u64>,
   down: bool,
) -> Along {
   let step = if down { 1 } else { -1 };
   let now = view(drawn);
   if let Some(wait) = pending {
      if drew(drawn, wait) {
         return Along::Land(wait);
      }
      return Along::Count(Rows { rows: (wait.rows + step).clamp(-1, 1), ..wait });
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
      return Along::Recheck(Rows::new(Some(at), step, drawn));
   };
   let in_flight = nudged == Some(now);
   let last = drawn.len() - 1;
   let next = if down { here.checked_add(1) } else { here.checked_sub(1) };
   match next.and_then(|next| drawn.get(next).map(|&id| (next, id))) {
      Some((next, id)) => {
         // A third of the rows at most: with three to five tall rows on
         // screen, a nudge two rows from the edge would push the cursor's
         // row to the far edge.
         let margin = MARGIN.min(drawn.len() / 3);
         let near_edge = if down { last - next <= margin } else { next <= margin };
         Along::Put { id, nudge: near_edge && !in_flight }
      },
      // Already on the edge row: scroll, then take the row past it; only
      // wait when a nudge is already on its way.
      None if in_flight => Along::Recheck(Rows::new(Some(at), step, drawn)),
      None => Along::Wait(Rows::new(Some(at), step, drawn)),
   }
}

/// Whether a j (`down`) or k with the cursor on `at` waits on the list's
/// edge row for a nudge that has not drawn yet: `nudged` is the [`view`] of
/// the rows on screen when that nudge was asked, as for [`along`]. Under
/// load a nudge takes about 75 ms to draw, three repeats of a held key,
/// and the cursor of a sped-up key reaches the edge row long before it
/// draws (task B101a): the list can then scroll a second nudge ahead.
pub fn waits_on_edge(drawn: &[u64], at: Option<u64>, nudged: Option<u64>, down: bool) -> bool {
   let Some(here) = at.and_then(|at| drawn.iter().position(|&row| row == at)) else {
      return false;
   };
   let edge = if down { drawn.len() - 1 } else { 0 };
   here == edge && nudged == Some(view(drawn))
}

/// Whether a j (`down`) or k's wait that landed the cursor on `id` left it
/// within [`MARGIN`] of the edge it went to, among the rows `drawn`: the
/// list then scrolls a nudge after it, as after a move there
/// ([`Along::Put`]). A held key's wait of several rows can land on the edge
/// row itself, which may be cut off, and with nothing scrolled after it the
/// cursor stayed off screen after the hold (task B112).
pub fn lands_near_edge(drawn: &[u64], id: u64, down: bool) -> bool {
   let Some(here) = drawn.iter().position(|&row| row == id) else {
      return false;
   };
   let margin = MARGIN.min(drawn.len() / 3);
   if down { drawn.len() - 1 - here <= margin } else { here <= margin }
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
   /// The row it counts from is off screen: scroll to it, down or up, then
   /// wait `again`.
   Back { down: bool, again: Rows },
}

/// How a waiting move ends: `rows` on from the row it began on, as far as
/// the rows on screen reach. Rows past the first or last row drawn go on
/// after another nudge and wait, until [`STALLS`] waits in a row drew no row
/// past it. When the row it counts from is not drawn it looks again, and
/// after [`RECHECKS`] looks takes the row nearest to it that shows
/// ([`nearest_inside`]); where the list
/// scrolled past that row it scrolls back first, for [`BACK_LOOKS`] looks.
/// None with no rows on screen.
pub fn landing(drawn: &[u64], wait: Rows) -> Option<Landing> {
   let last = drawn.len().checked_sub(1)?;
   let now = view(drawn);
   let Some(here) = wait.from.and_then(|id| drawn.iter().position(|&row| row == id)) else {
      // One look may be at a frame that drew only some rows.
      if wait.seen
         && (1..BACK_LOOKS).contains(&wait.looks)
         && let Some(down) = way_back(drawn, wait.from)
      {
         let again = Rows { back: Some(now), ..wait.looked(now) };
         let due = wait.back != Some(now) || wait.looks % BACK_AGAIN == 0;
         return Some(if due { Landing::Back { down, again } } else { Landing::Recheck(again) });
      }
      if wait.from.is_some() && wait.looks + 1 < RECHECKS {
         return Some(Landing::Recheck(wait.looked(now)));
      }
      if !wait.seen {
         return Some(Landing::Put(nearest_inside(drawn, wait.from)));
      }
      return Some(Landing::Put(nearest_toward(drawn, wait.from, wait.rows >= 0)));
   };
   let past = if wait.rows > 0 { last - here } else { here };
   let rows = if wait.rows == 0 || past == 0 {
      wait.rows
   } else {
      let speed = usize::try_from(wait.rows.unsigned_abs()).unwrap_or(1);
      i32::try_from(pace(past, speed)).unwrap_or(1) * wait.rows.signum()
   };
   let to = i64::try_from(here).unwrap_or(i64::MAX) + i64::from(rows);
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
   Some(Landing::Further(id, Rows { from: Some(id), rows: left, stalls, looks: 0, view: now, seen: true, back: None }))
}

/// What a wait on the edge row does to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtEdge {
   /// Scrolls a nudge.
   Nudge,
   /// Puts the cursor's row half a page from the edge, whatever its height,
   /// so what is past it shows. Where Discord still loads the messages past
   /// it, nudges scrolled the list on into empty space: the row went off
   /// screen, and once they loaded the cursor skipped a dozen of them
   /// (task B111).
   Hold,
   /// Waits. While Discord loads, it draws nothing, so the host still tells
   /// where the row was before the last hold: a second one would count from
   /// there and go on past the screen.
   Rest,
}

/// How long after a row was held it is held again, in milliseconds, when the
/// cursor still waits on it: longer than Discord takes to load, and short
/// for one who scrolled it back to the edge.
pub const HELD_MS: u64 = 1500;

/// How long a held key's nudge that brought no new edge row holds back the
/// next, in milliseconds: longer than a slow frame takes to draw, and short
/// for a scroll that a busy machine lost.
pub const EDGE_MS: u64 = 300;

/// What a wait on the edge row does after `stalls` looks that found no row
/// past the cursor. One press scrolls a nudge first, and a held key
/// (`repeating`), whose nudges are half a page too, holds the row at once;
/// either only once, while the row is `held` ([`HELD_MS`]).
pub const fn at_edge_does(stalls: u8, repeating: bool, held: bool) -> AtEdge {
   if held {
      AtEdge::Rest
   } else if stalls == 0 && !repeating {
      AtEdge::Nudge
   } else {
      AtEdge::Hold
   }
}

/// Whether a k's `wait` that ended on the rows `drawn` with `landing` gave
/// up on the oldest row: [`STALLS`] nudges brought none past it, so it is
/// the oldest message Discord has loaded, or the list stood still that long
/// (task B111).
pub fn ends_at_oldest(drawn: &[u64], wait: Rows, landing: Landing) -> bool {
   wait.rows < 0
      && wait.stalls + 1 >= STALLS
      && drawn.first().is_some_and(|&oldest| wait.from == Some(oldest) && landing == Landing::Put(oldest))
}

/// The row nearest to message `id` by time, or the newest row without one.
pub fn nearest(drawn: &[u64], id: Option<u64>) -> u64 {
   let newest = drawn.last().copied().unwrap_or_default();
   id.and_then(|id| drawn.iter().copied().min_by_key(|row| row.abs_diff(id)))
      .unwrap_or(newest)
}

/// The row nearest to message `id`, which scrolled off screen, that shows:
/// for one below the screen the row before the last, where there are two. The
/// list goes on 15 px behind the message box, so its last row can have nothing
/// but its top edge in the list, and a k after a mouse wheel put the cursor
/// there with no bar on screen (task B194). For one above the screen the row
/// after the first, where there are three, as for [`top_row`]: the first can
/// be cut off to a sliver (task B201).
pub fn nearest_inside(drawn: &[u64], id: Option<u64>) -> u64 {
   match (id, drawn) {
      (Some(id), [.., inside, newest]) if id > *newest => *inside,
      (Some(id), [first, inside, _, ..]) if id < *first => *inside,
      _ => nearest(drawn, id),
   }
}

/// The row `L` takes: the last one drawn, or the one before it where the
/// channel goes on below the screen, as the last can then be hidden behind the
/// message box ([`nearest_inside`]). With two rows drawn it is the last all
/// the same: one is a tall message, and the row above may be the one cut off.
/// `newest` is the newest message seen in the channel (task B196).
pub fn bottom_row(drawn: &[u64], newest: Option<u64>) -> Option<u64> {
   match drawn {
      [_, .., inside, last] if newest.is_some_and(|newest| newest > *last) => Some(*inside),
      _ => drawn.last().copied(),
   }
}

/// The first row drawn, or the one after it where the channel goes on above
/// the screen, as the first can then be cut off to a sliver. With two rows
/// drawn it is the first all the same, as for [`bottom_row`]. `oldest` is the
/// oldest message seen in the channel (task B197).
pub fn top_row(drawn: &[u64], oldest: Option<u64>) -> Option<u64> {
   match drawn {
      [first, inside, .., _] if oldest.is_some_and(|oldest| oldest < *first) => Some(*inside),
      _ => drawn.first().copied(),
   }
}

/// The row the cursor takes in a look after G (`down`) or gg: the last or the
/// first drawn. None when that lies back from `at`, where the look before put
/// it: the list no longer goes to the end, but was scrolled away (task B200).
pub fn end_row(drawn: &[u64], at: Option<u64>, down: bool) -> Option<u64> {
   let end = *if down { drawn.last() } else { drawn.first() }?;
   at.is_none_or(|at| if down { end >= at } else { end <= at }).then_some(end)
}

/// How many looks in a row with no other rows end a G that is short of the
/// newest message seen in the channel, as a slow network loads the next ones
/// late, and one that is not. The message may also have been deleted.
const SHORT_LOOKS: u8 = 10;
const END_LOOKS: u8 = 2;

/// Whether G, now on row `end`, scrolls to the end again after `idle` looks in
/// a row found no other rows. `newest` is the newest message seen in the
/// channel (task B398).
pub fn newest_goes_on(end: u64, newest: Option<u64>, idle: u8) -> bool {
   let short = newest.is_some_and(|newest| end < newest);
   idle < if short { SHORT_LOOKS } else { END_LOOKS }
}

/// The row the cursor on message `at` takes once a scroll key's scroll drew:
/// its own while that shows, else the nearest that does. The last row counts
/// as hidden while the channel goes on below it ([`bottom_row`], task B196),
/// and the first while it goes on above ([`top_row`]).
pub fn after_scroll(drawn: &[u64], at: Option<u64>, oldest: Option<u64>, newest: Option<u64>) -> u64 {
   match at {
      Some(id) if drawn.last() == Some(&id) => bottom_row(drawn, newest).unwrap_or(id),
      Some(id) if drawn.first().is_some_and(|&first| id <= first) => top_row(drawn, oldest).unwrap_or(id),
      Some(id) if drawn.contains(&id) => id,
      Some(_) => nearest_inside(drawn, at),
      // No cursor yet: it starts at the bottom of the screen.
      None => bottom_row(drawn, newest).unwrap_or_default(),
   }
}

/// How long the first look of the wait after a scroll key, `H`, `M` or `L`,
/// and each after gg's and G's first, gives the list to draw other rows. A
/// fixed 60 ms ended before a slow draw, and the list then left the cursor
/// behind (task B196).
pub const SCROLLED_MS: u32 = 400;

/// The longest look of the wait after a scroll key ([`next_look`]).
const MOST_LOOK_MS: u32 = 1600;

/// How long the next look of the wait after a scroll key, `H`, `M` or `L`
/// takes, after one of `ms` that found other rows (`changed`) or not, `in_time`
/// while the scroll may still have to draw. None ends the wait.
///
/// On a busy machine a scroll took over a second to draw, and a wait that
/// ended at the first look with the same rows left the cursor behind. Each
/// look has every row drawn again, so with nothing new they come further and
/// further apart, up to [`MOST_LOOK_MS`] (task B505).
pub const fn next_look(changed: bool, ms: u32, in_time: bool) -> Option<u32> {
   if changed {
      Some(SCROLLED_MS)
   } else if in_time {
      Some(if ms < MOST_LOOK_MS { ms * 2 } else { MOST_LOOK_MS })
   } else {
      None
   }
}

/// A single j (`down`) or k that landed on message `at` from `from`. After a
/// mouse wheel on a busy machine the host can still
/// tell of the rows from before the wheel then, and of the ones on screen only
/// about two seconds later: the cursor stayed on a row off screen (task B567a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landed {
   pub from: Option<u64>,
   pub at:   u64,
   pub down: bool,
   /// Whether `from` was on screen: the list then scrolls as it does for a j
   /// or k anyway, which can leave the cursor's row at an edge, so a look only
   /// moves a cursor whose row is off screen.
   pub seen: bool,
   /// The rows on screen ([`view`]) at the last look.
   pub view: u64,
   /// Whether other rows came since it landed.
   pub drew: bool,
}

/// What a look after a j or k [`Landed`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
   /// Other rows came, maybe not all yet: looks once more.
   Look(Landed),
   /// The cursor's row shows, or nothing new came.
   Stay,
   /// The cursor's row is off screen or hidden at the edge the key comes
   /// from: the key goes again, on the rows that show now.
   Again(Rows),
   /// The cursor's row is on the edge the key goes to and may be cut off: the
   /// list scrolls a nudge, and the cursor never moves back.
   Nudge,
}

impl Landed {
   /// What to do with `drawn` on screen, `in_time` while more rows may come.
   /// `oldest` and `newest` are the oldest and newest messages seen in the
   /// channel, as for [`top_row`] and [`bottom_row`].
   pub fn look(self, drawn: &[u64], oldest: Option<u64>, newest: Option<u64>, in_time: bool) -> After {
      let now = view(drawn);
      if now != self.view && in_time {
         return After::Look(Self { view: now, drew: true, ..self });
      }
      if now == self.view && !self.drew {
         return After::Stay;
      }
      let at = Some(self.at);
      let (first, last) = (drawn.first() == at.as_ref(), drawn.last() == at.as_ref());
      let hidden = if self.down {
         first && top_row(drawn, oldest) != at
      } else {
         last && bottom_row(drawn, newest) != at
      };
      if (hidden && !self.seen) || !drawn.contains(&self.at) {
         let step = if self.down { 1 } else { -1 };
         // These rows are the ones on screen: no more looks for `from`.
         return After::Again(Rows { looks: RECHECKS - 1, ..Rows::new(self.from, step, drawn) });
      }
      if !self.seen && drawn.len() > 1 && if self.down { last } else { first } {
         return After::Nudge;
      }
      After::Stay
   }
}

/// For a wait whose row `id` was on screen when it began and is not drawn
/// now: the row nearest to it the way the key goes, newer for a j (`down`)
/// and older for a k; `id` itself, where the cursor stays, when no row is
/// drawn that way; and the newest row without one. Taking the nearest row
/// by time put a k on a newer message, the wrong way, in vimcord-check's
/// slow walk (task B102): after a scroll the host can report a frame of
/// only some rows. A cursor that `u` or `d` paged off screen still takes
/// the nearest row, whichever way.
pub fn nearest_toward(drawn: &[u64], id: Option<u64>, down: bool) -> u64 {
   let Some(id) = id else {
      return nearest(drawn, None);
   };
   let toward = if down {
      drawn.iter().copied().filter(|&row| row > id).min()
   } else {
      drawn.iter().copied().filter(|&row| row < id).max()
   };
   toward.unwrap_or(id)
}
