//! The chat rows on screen while the list scrolls by less than a page, for
//! [`crate::message_cursor`]: a held j or k in vimcord scrolls such a nudge
//! every few repeats and needs the rows past its cursor as soon as they are
//! on screen (task B126b).
//!
//! After a nudge GPUI builds rows in three ways, seen in a trace of a held
//! key. It first builds the rows the nudge brought in, then, up to a few
//! milliseconds later, the rows that were on screen already; from the next
//! frame on it builds every row on screen, oldest first, on each frame. And
//! now and then it builds rows far off screen once, to measure them, often
//! four at a time. Such rows taken for the rows on screen put the cursor on a
//! message far above the screen, and a new row taken without the old ones
//! left the cursor's row missing, so the repeats waited.
//!
//! So a row joins the rows on screen once it is built a second time shortly
//! after the first, in a frame that reaches a row on screen already. A row
//! older than the frame's first leaves at once, and one newer than its last
//! after one more frame without it, as a frame can stop halfway. Rows kept
//! longer than that made vimcord take a screen of three tall rows for one of
//! eleven and scroll its cursor off it.
//!
//! On a busy machine several nudges go by before a frame is drawn, and none of
//! the rows on screen before is in it. Two such frames alike, one after the
//! other, are the rows on screen (task B189a).
//!
//! The rows a nudge brings in are built from the edge outwards, so older ones
//! newest first, while rows built far off come oldest first. Two or more in
//! that order count at once: a frame later is 25 to 100 ms on a busy machine.
//! Newer ones come oldest first either way, so those count only when built
//! before the rows on screen of their own frame.
//! And where the list did not move since a frame, a frame of some of its rows
//! only draws those again (an animation), and the others stay on screen.

use std::time::{
   Duration,
   Instant,
};

/// The longest from one build of a row to the next for the row to be one the
/// list draws on every frame: a few frames under load.
const AGAIN: Duration = Duration::from_millis(100);

/// The longest between two parts of one frame, or of a frame and the next.
const PART: Duration = Duration::from_millis(25);

/// How long no row is built before the last frame is taken to be all there
/// is.
const GONE: Duration = Duration::from_millis(40);

/// How long a build of a row is remembered.
const REMEMBERED: Duration = Duration::from_secs(2);

/// One row's builds.
#[derive(Clone, Copy, Debug)]
struct Built {
   id:     u64,
   last:   Instant,
   /// Whether it was built twice within [`AGAIN`]: the list draws it.
   steady: bool,
}

/// The rows built lately.
#[derive(Debug, Default)]
pub struct NudgeRows {
   built:  Vec<Built>,
   /// The last part that held no row on screen.
   apart:  Option<(Vec<u64>, Instant)>,
   /// When a part last held a row on screen.
   linked: Option<Instant>,
   /// The frame that part belongs to.
   frame:  Vec<u64>,
   /// The rows of the last frame since the list moved.
   still:  Vec<u64>,
   /// The last part that held a row on screen and one not yet steady: taken
   /// when no other frame comes ([`Self::quiet`]).
   fresh:  Option<(Vec<u64>, Instant)>,
}

impl NudgeRows {
   pub const fn new() -> Self {
      Self { built: Vec::new(), apart: None, linked: None, frame: Vec::new(), still: Vec::new(), fresh: None }
   }

   /// Starts over with the rows on screen, `shown`, at `now`. The other rows
   /// built lately stay known ([`Self::span`]): under load some of those next
   /// to the ones on screen were built before a scroll that held the cursor's
   /// row, or before one that cut their frame. Forgotten, they were left out
   /// between the rows on screen and the ones the nudge brought in, and a held
   /// k went past them (task B190).
   pub fn start(&mut self, shown: &[u64], now: Instant) {
      self.built.retain(|row| {
         now.saturating_duration_since(row.last) <= REMEMBERED && !shown.contains(&row.id)
      });
      for row in &mut self.built {
         row.steady = false;
      }
      self
         .built
         .extend(shown.iter().map(|&id| Built { id, last: now, steady: true }));
      self.apart = None;
      self.linked = Some(now);
      self.frame = shown.to_vec();
      self.still.clear();
      self.fresh = None;
   }

   /// Notes that the list moved: the next frame may lack rows of the last.
   pub fn moved(&mut self) {
      self.still.clear();
   }

   /// Forgets every row but `rows`: the list may be another one.
   pub fn forget_others(&mut self, rows: &[u64]) {
      self.built.retain(|row| rows.contains(&row.id));
   }

   /// Notes the build of `rows` at `at`.
   pub fn build(&mut self, rows: &[u64], at: Instant) {
      self
         .built
         .retain(|row| at.saturating_duration_since(row.last) <= REMEMBERED);
      for &id in rows {
         if let Some(row) = self.built.iter_mut().find(|row| row.id == id) {
            row.steady = at.saturating_duration_since(row.last) <= AGAIN;
            row.last = at;
         } else {
            self.built.push(Built { id, last: at, steady: false });
         }
      }
   }

   fn steady(&self, id: u64) -> bool {
      self.built.iter().any(|row| row.id == id && row.steady)
   }

   /// The rows of `rows`, in the order they were built, that go on from the
   /// edge of the rows on screen, `shown`: two or more older ones, newest
   /// first, or newer ones, oldest first and before a row on screen.
   fn brought_in(shown: &[u64], rows: &[u64]) -> Vec<u64> {
      let (Some(oldest), Some(newest)) = (shown.iter().min(), shown.iter().max()) else {
         return Vec::new();
      };
      let older: Vec<u64> = rows.iter().copied().filter(|id| id < oldest).collect();
      let newer: Vec<u64> = rows.iter().copied().filter(|id| id > newest).collect();
      let mut brought = Vec::new();
      if older.len() >= 2 && older.is_sorted_by(|a, b| a > b) {
         brought.extend(older);
      }
      let first = rows.iter().position(|id| shown.contains(id));
      let leads = first.is_some_and(|first| {
         rows.iter().skip(first).all(|id| id <= newest)
      });
      if newer.len() >= 2 && newer.is_sorted() && leads {
         brought.extend(newer);
      }
      brought
   }

   /// Takes `rows`, built together at `at` after a nudge, into the rows on
   /// screen, `shown`.
   pub fn take(&mut self, shown: &mut Vec<u64>, rows: &[u64], at: Instant) {
      self.build(rows, at);
      if rows.len() < self.still.len() && rows.iter().all(|id| self.still.contains(id)) {
         return;
      }
      rows.clone_into(&mut self.still);
      let near = |then: Instant| at.saturating_duration_since(then) <= PART;
      // Rows built far off screen are built once: the same frame twice in a
      // row, with none of the rows on screen, is where the list is now.
      let again = rows.len() >= 2
         && self.apart.as_ref().is_some_and(|(apart, _)| apart == rows)
         && rows.iter().all(|&id| self.steady(id));
      // Whether `rows` are the rest of the frame before, oldest first.
      let goes_on = self.linked.is_some_and(near)
         && rows.iter().min() > self.frame.iter().max();
      let mut frame = rows.to_vec();
      if goes_on {
         frame.extend(&self.frame);
      }
      let brought = Self::brought_in(shown, rows);
      let mut joins: Vec<u64> = rows
         .iter()
         .copied()
         .filter(|&id| self.steady(id) || brought.contains(&id))
         .collect();
      if rows.iter().any(|id| shown.contains(id)) {
         // The frame's first part, older rows: this part links them.
         if let Some((apart, then)) = self.apart.take()
            && near(then)
         {
            let older: Vec<u64> = apart.into_iter().filter(|&id| self.steady(id)).collect();
            frame.extend(&older);
            joins.extend(older);
         }
         self.linked = Some(at);
         self.fresh = rows
            .iter()
            .any(|id| !shown.contains(id) && !joins.contains(id))
            .then(|| (rows.to_vec(), at));
      } else if again {
         *shown = rows.to_vec();
         self.forget_others(rows);
         self.linked = Some(at);
         self.frame = rows.to_vec();
         self.apart = None;
         self.fresh = None;
         return;
      } else if self.linked.is_some_and(near)
         || brought.iter().any(|id| shown.iter().all(|on| id < on))
      {
         // A frame builds its rows oldest first, so only newer rows come
         // after the part that reached the rows on screen. Older ones wait
         // for the rest of their own frame.
         self.apart = Some((rows.to_vec(), at));
         let newest = shown.iter().max().copied().unwrap_or(0);
         joins.retain(|&id| id > newest || brought.contains(&id));
         // New rows alone say nothing of the older ones.
         frame.extend(&self.frame);
         if joins.is_empty() {
            return;
         }
      } else if self
         .linked
         .is_none_or(|then| at.saturating_duration_since(then) > AGAIN)
         && joins.len() == rows.len()
      {
         // None of the rows on screen is drawn any more: another list.
         *shown = rows.to_vec();
         self.forget_others(rows);
         self.linked = Some(at);
         self.frame = rows.to_vec();
         return;
      } else {
         self.apart = Some((rows.to_vec(), at));
         return;
      }
      for id in joins {
         if !shown.contains(&id) {
            shown.push(id);
         }
      }
      // A lone row is a hover or an animation, and says nothing of the rest.
      if rows.len() < 2 {
         return;
      }
      let on = |id: &&u64| shown.contains(*id);
      let oldest = frame.iter().filter(on).min().copied();
      let newest = frame.iter().chain(&self.frame).filter(on).max().copied();
      if let (Some(oldest), Some(newest)) = (oldest, newest) {
         self.span(shown, oldest, newest);
      }
      self.frame = frame;
   }

   /// Makes `shown` every known row from `oldest` to `newest`: the list is
   /// one run of messages, so a row between two on screen is on it too.
   fn span(&self, shown: &mut Vec<u64>, oldest: u64, newest: u64) {
      for row in &self.built {
         if !shown.contains(&row.id) {
            shown.push(row.id);
         }
      }
      shown.retain(|id| (oldest..=newest).contains(id));
   }

   /// Takes the last frame whole when none came for [`GONE`] by `now`: after
   /// a nudge with nothing else to redraw, its new rows are built only once,
   /// and no other frame tells that the newer rows it lacks are gone. Those
   /// stayed on screen for good, the cursor's among them (task B189a). A frame
   /// of less than half the rows may be an animation.
   pub fn quiet(&mut self, shown: &mut Vec<u64>, now: Instant) {
      if self
         .built
         .iter()
         .any(|row| now.saturating_duration_since(row.last) <= GONE)
      {
         return;
      }
      let last = self.still.clone();
      let whole = last.len() * 2 > shown.len() && last.iter().any(|&id| self.steady(id));
      if let Some(rows) = self.fresh.take().map(|(rows, _)| rows).or_else(|| whole.then_some(last))
         && let (Some(&oldest), Some(&newest)) = (rows.iter().min(), rows.iter().max())
      {
         self.span(shown, oldest, newest);
      }
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   /// Feeds `parts` (milliseconds, rows) to rows `shown`, which were on
   /// screen at 0, and gives the rows on screen after each, sorted.
   fn run(shown: &[u64], parts: &[(u64, &[u64])]) -> Vec<Vec<u64>> {
      let start = Instant::now();
      let mut rows = NudgeRows::new();
      let mut shown = shown.to_vec();
      rows.start(&shown, start);
      parts
         .iter()
         .map(|&(ms, part)| {
            rows.take(&mut shown, part, start + Duration::from_millis(ms));
            let mut now = shown.clone();
            now.sort_unstable();
            now
         })
         .collect()
   }

   #[test]
   fn rows_built_once_to_be_measured_are_not_on_screen() {
      // From a trace of a held k: three tall rows on screen, and chunks of
      // four built far above them. The old rule put the cursor on row 8.
      let seen = run(&[26, 27, 28], &[
         (10, &[21, 22, 23, 24]),
         (16, &[26, 27, 28]),
         (26, &[17, 18, 19, 20]),
         (32, &[26, 27, 9, 10, 11, 12]),
         (42, &[25, 5, 6, 7, 8]),
         (48, &[24, 25, 26]),
         (64, &[24, 25, 26]),
         (80, &[24, 25, 26]),
      ]);
      for shown in &seen {
         assert!(shown.iter().all(|&id| id >= 24), "{seen:?}");
      }
      assert_eq!(seen.last(), Some(&vec![24, 25, 26]));
   }

   #[test]
   fn new_rows_join_the_old_ones_once_built_again() {
      // From a trace of a held j: the new rows come first, then the old.
      // The old rule took 34 to 37 alone, without the cursor's row 33.
      let seen = run(&[29, 30, 31, 32, 33], &[
         (12, &[34, 35, 36, 37]),
         (24, &[31, 32, 33]),
         (36, &[34, 35, 36, 37]),
         (52, &[31, 32, 33, 34, 35, 36, 37]),
      ]);
      assert!(seen.iter().all(|shown| shown.contains(&33)), "{seen:?}");
      assert!(seen[2].contains(&34), "on the second build: {seen:?}");
      assert_eq!(seen[3], vec![31, 32, 33, 34, 35, 36, 37]);
   }

   #[test]
   fn a_tall_row_that_leaves_two_rows_is_taken_at_once() {
      let seen = run(&[36, 37, 38, 39, 40, 41, 42], &[
         (12, &[43]),
         (28, &[42, 43]),
         (44, &[42, 43]),
      ]);
      assert!(seen[1].contains(&43), "{seen:?}");
      assert_eq!(seen[2], vec![42, 43]);
   }

   #[test]
   fn a_frame_in_two_parts_drops_no_row() {
      let seen = run(&[15, 16, 17, 18, 19, 20], &[(16, &[15, 16, 17]), (28, &[18, 19, 20])]);
      assert_eq!(seen[0], vec![15, 16, 17, 18, 19, 20]);
      assert_eq!(seen[1], vec![15, 16, 17, 18, 19, 20]);
   }

   #[test]
   fn rows_scrolled_off_leave_within_a_frame_or_two() {
      // From a trace of a held k: tall rows came in, and the rows that left
      // at the bottom counted as on screen for two frames more.
      let seen = run(&[91, 92, 93, 94, 95, 96], &[
         (10, &[90, 89]),
         (16, &[89, 90, 91]),
         (32, &[89, 90, 91]),
      ]);
      assert_eq!(seen[1], vec![89, 90, 91, 92, 93, 94, 95, 96]);
      assert_eq!(seen[2], vec![89, 90, 91]);
      // Down: the rows that left are older than the frame's first.
      let seen = run(&[10, 11, 12, 13, 14], &[(30, &[13, 14])]);
      assert_eq!(seen[0], vec![13, 14]);
   }

   #[test]
   fn new_rows_built_alone_leave_the_older_ones() {
      // From a trace of a held j: row 43 was still on screen, and 44 to 46
      // came in below it.
      let seen = run(&[40, 41, 42, 43], &[(12, &[44, 45, 46, 43]), (25, &[44, 45, 46])]);
      assert_eq!(seen[0], vec![43, 44, 45, 46]);
      assert_eq!(seen[1], vec![43, 44, 45, 46]);
   }

   #[test]
   fn older_rows_wait_for_the_rest_of_their_frame() {
      // Row 20 was measured before; its frame stops before row 21, never
      // seen yet, is built: 20 is not the row above 22.
      let seen = run(&[22, 23, 24], &[(10, &[20]), (20, &[20]), (32, &[21, 22, 23])]);
      assert_eq!(seen[1], vec![22, 23, 24]);
      assert_eq!(seen[2], vec![20, 21, 22, 23, 24]);
   }

   #[test]
   fn another_list_replaces_the_rows_once_the_old_are_gone() {
      let seen = run(&[10, 20, 30], &[(120, &[15, 25, 35]), (136, &[15, 25, 35])]);
      assert_eq!(seen[1], vec![15, 25, 35]);
   }

   #[test]
   fn rows_brought_in_from_the_edge_count_at_once() {
      // From a trace of a held k on a busy machine: 21 to 29 were built 90 ms
      // after the nudge, and drawn again 38 ms later.
      let seen = run(&[29, 30, 31, 32], &[
         (12, &[28, 27, 26, 25]),
         (40, &[24, 23, 22, 21, 25, 26, 27]),
      ]);
      assert_eq!(seen[0], vec![25, 26, 27, 28, 29, 30, 31, 32]);
      assert!(seen[1].starts_with(&[21, 22, 23, 24, 25]), "{seen:?}");
   }

   #[test]
   fn a_frame_of_some_rows_keeps_the_others_until_the_list_moves() {
      // From a trace of a held j: 11 and 12 drew alone after the whole frame,
      // and the cursor's row 8 was taken for one off screen.
      let start = Instant::now();
      let at = |ms| start + Duration::from_millis(ms);
      let mut rows = NudgeRows::new();
      let mut shown = vec![3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
      rows.start(&shown, start);
      let whole = shown.clone();
      rows.take(&mut shown, &whole, at(12));
      rows.take(&mut shown, &[11, 12], at(28));
      assert_eq!(shown, whole);
      // Nor after a look that found nothing drawing.
      rows.quiet(&mut shown, at(80));
      rows.take(&mut shown, &[11, 12], at(90));
      assert_eq!(shown, whole);
      rows.moved();
      rows.take(&mut shown, &[11, 12], at(44));
      assert_eq!(shown, vec![11, 12]);
   }

   #[test]
   fn the_same_far_frame_twice_is_the_rows_on_screen() {
      // From a trace of a held k on a busy machine: four nudges before the
      // list drew. The rows on screen stayed 24 to 26 for 560 ms.
      let far: &[u64] = &[13, 14, 15, 16, 17];
      let seen = run(&[24, 25, 26], &[(12, far), (26, far)]);
      assert_eq!(seen[0], vec![24, 25, 26]);
      assert_eq!(seen[1], far);
      // One row built twice is measured, not on screen.
      let seen = run(&[24, 25, 26], &[(12, &[13]), (26, &[13])]);
      assert_eq!(seen[1], vec![24, 25, 26]);
   }

   #[test]
   fn rows_the_last_frame_lacks_are_gone_once_nothing_draws() {
      // From a trace of a held k let go: the cursor was on 13, below the
      // screen, and the host reported it on screen for good.
      let start = Instant::now();
      let at = |ms| start + Duration::from_millis(ms);
      let mut rows = NudgeRows::new();
      let mut shown: Vec<u64> = (6..=15).collect();
      rows.start(&shown, start);
      rows.take(&mut shown, &[5, 4, 3, 2, 1], at(12));
      let last: Vec<u64> = (1..=11).collect();
      rows.take(&mut shown, &last, at(28));
      assert!(shown.contains(&13), "a frame can stop halfway");
      rows.quiet(&mut shown, at(80));
      shown.sort_unstable();
      assert_eq!(shown, last);
   }

   #[test]
   fn a_frame_with_nothing_after_it_is_taken_whole() {
      let start = Instant::now();
      let at = |ms| start + Duration::from_millis(ms);
      let mut rows = NudgeRows::new();
      let mut shown = vec![10, 20, 30];
      rows.start(&shown, start);
      rows.take(&mut shown, &[40, 20, 30], at(10));
      rows.quiet(&mut shown, at(20));
      assert!(!shown.contains(&40));
      rows.quiet(&mut shown, at(60));
      shown.sort_unstable();
      assert_eq!(shown, vec![20, 30, 40]);
   }
}
