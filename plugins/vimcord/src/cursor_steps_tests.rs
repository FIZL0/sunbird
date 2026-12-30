//! j and k against a message list that draws late (tasks B66, B72): a
//! scroll the cursor asks for shows in `drawn` only once the list draws, and
//! the wait for that draw ends when the list draws or later still. However
//! the presses fall between the draws, the cursor goes one message at a
//! time, in order, never off screen, and never further than the presses.
//! A key held at 40 repeats a second moves one message per repeat and stops
//! when it is let go.

use crate::hold_speed::{
   Hold,
   TOP_SPEED,
};
use crate::cursor_steps::{
   BACK_LOOKS,
   After,
   Along,
   AtEdge,
   Landed,
   Landing,
   OnTheWay,
   Rows,
   RECHECKS,
   SCROLLED_MS,
   STALLS,
   after_scroll,
   along,
   at_edge_does,
   bottom_row,
   drew,
   end_row,
   ends_at_oldest,
   landing,
   lands_near_edge,
   margin,
   nearest,
   nearest_inside,
   nearest_toward,
   needs_more,
   newest_goes_on,
   next_look,
   pace,
   reach,
   scrolls_after,
   still_due,
   stitch,
   top_row,
   view,
   way_back,
   waits_on_edge,
};

/// Messages in the channel, rows on screen, and rows a nudge scrolls.
const MESSAGES: usize = 200;
const SCREEN: usize = 8;
const NUDGE: isize = 2;

/// A channel of [`MESSAGES`] messages, [`SCREEN`] of them drawn, with the
/// cursor and its waiting move, as `cursor.rs` keeps them.
struct List {
   /// Index of the oldest row on screen as last drawn.
   top:     usize,
   /// Scroll asked for and not drawn yet, in rows.
   asked:   isize,
   at:      Option<u64>,
   pending: Option<Rows>,
   /// The rows on screen when the last nudge was asked.
   nudged:  Option<u64>,
   /// Whether each draw's first look finds only one row, as the host
   /// reported just after a scroll in vimcord-check.
   glitchy: bool,
   /// Whether the next look finds only one row.
   partial: bool,
   /// Every row the cursor was put on, in order.
   visits:  Vec<usize>,
   /// Whether the cursor's row was ever not on screen once the list drew.
   lost:    bool,
}

fn id(index: usize) -> u64 {
   1000 + 10 * index as u64
}

fn index(id: u64) -> usize {
   ((id - 1000) / 10) as usize
}

impl List {
   fn new(at: usize, top: usize) -> Self {
      Self {
         top,
         asked: 0,
         at: Some(id(at)),
         pending: None,
         nudged: None,
         glitchy: false,
         partial: false,
         visits: vec![at],
         lost: false,
      }
   }

   fn with(glitchy: bool, at: usize, top: usize) -> Self {
      Self { glitchy, ..Self::new(at, top) }
   }

   fn drawn(&self) -> Vec<u64> {
      (self.top..self.top + SCREEN).map(id).collect()
   }

   /// The rows as the host reports them: after a glitchy draw, once, only
   /// the row the scroll brought in at the top.
   fn look(&mut self) -> Vec<u64> {
      if std::mem::take(&mut self.partial) {
         return vec![id(self.top)];
      }
      self.drawn()
   }

   fn put(&mut self, at: u64) {
      if self.at != Some(at) {
         self.visits.push(index(at));
      }
      self.at = Some(at);
   }

   fn nudge(&mut self, drawn: &[u64], down: bool) {
      self.asked += if down { NUDGE } else { -NUDGE };
      self.nudged = Some(view(drawn));
   }

   fn press(&mut self, down: bool) {
      for _ in 0..4 {
         let drawn = self.look();
         if self.nudged.is_some_and(|seen| seen != view(&drawn)) {
            self.nudged = None;
         }
         match along(&drawn, self.at, self.pending, self.nudged, down) {
            Along::Page => panic!("rows are on screen; j must not page"),
            Along::Put { id, nudge } => {
               self.put(id);
               if nudge {
                  self.nudge(&drawn, down);
               }
            },
            Along::Wait(rows) => {
               self.pending = Some(rows);
               self.nudge(&drawn, down);
            },
            Along::Recheck(rows) | Along::Count(rows) => self.pending = Some(rows),
            Along::Land(wait) => {
               self.pending = None;
               self.land(&drawn, wait);
               continue;
            },
         }
         return;
      }
   }

   /// The list draws the scroll asked for, as far as the channel goes.
   fn draw(&mut self) {
      let top = (self.top as isize + self.asked).clamp(0, (MESSAGES - SCREEN) as isize) as usize;
      self.partial = self.glitchy && top != self.top;
      self.top = top;
      self.asked = 0;
      if self.at.is_some_and(|at| !self.drawn().contains(&at)) {
         self.lost = true;
      }
   }

   /// A wait ends on the rows `drawn`, as `cursor.rs`'s `land`.
   fn land(&mut self, drawn: &[u64], wait: Rows) {
      match landing(drawn, wait) {
         None => {},
         Some(Landing::Put(id)) => {
            self.put(id);
            let down = wait.rows >= 0;
            if wait.rows != 0 && lands_near_edge(drawn, id, down) && self.nudged != Some(view(drawn)) {
               self.nudge(drawn, down);
            }
         },
         Some(Landing::Further(id, left)) => {
            self.put(id);
            self.pending = Some(left);
            self.nudge(drawn, left.rows > 0);
         },
         Some(Landing::Recheck(again)) => self.pending = Some(again),
         Some(Landing::Back { down, again }) => {
            self.pending = Some(again);
            self.nudge(drawn, down);
         },
      }
   }

   /// The wait after a scroll ends: the cursor lands, and what is left
   /// scrolls and waits again.
   fn settle(&mut self) {
      let Some(wait) = self.pending.take() else {
         return;
      };
      let drawn = self.look();
      self.land(&drawn, wait);
   }

   /// The wait looks whether the list drew, as `cursor.rs`'s settle does
   /// every few ms, and ends if it did.
   fn poll(&mut self) {
      if self.pending.is_some_and(|wait| drew(&self.drawn(), wait)) {
         self.settle();
      }
   }

   /// Draws and settles until no wait is left.
   fn rest(&mut self) {
      for _ in 0..100 {
         self.draw();
         self.settle();
         if self.pending.is_none() {
            return;
         }
      }
      panic!("a wait that never ends");
   }

   fn row(&self) -> usize {
      index(self.at.expect("a cursor"))
   }

   /// The rows visited go one message at a time the way `down` says, from
   /// where the cursor began.
   fn assert_in_order(&self, down: bool, what: &str) {
      for pair in self.visits.windows(2) {
         let step = if down { pair[0] + 1 } else { pair[0] - 1 };
         assert_eq!(pair[1], step, "{what}: skipped from {} to {}, visits {:?}", pair[0], pair[1], self.visits);
      }
      assert!(!self.lost, "{what}: the cursor's row went off screen");
   }
}

/// When the list draws and the wait ends, between presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
   /// Each press draws and settles before the next.
   Slow,
   /// Every press comes before the list draws.
   Fast,
   /// The list draws after each press, but the wait ends only after the last.
   DrawnNotSettled,
   /// The wait ends after each press before the list has drawn.
   SettledNotDrawn,
   /// Draws and settles after every third press.
   Bursts,
}

const PACES: [Pace; 5] =
   [Pace::Slow, Pace::Fast, Pace::DrawnNotSettled, Pace::SettledNotDrawn, Pace::Bursts];

/// Every pace, with whole frames and with a one-row frame after each scroll.
fn cases() -> impl Iterator<Item = (Pace, bool)> {
   PACES.into_iter().flat_map(|pace| [(pace, false), (pace, true)])
}

/// Paces where the list draws between every two presses: there each press
/// moves the cursor one message. Where it does not, presses that come
/// while a move waits for the list join it and do not queue (task B72).
fn draws_between(pace: Pace) -> bool {
   matches!(pace, Pace::Slow | Pace::DrawnNotSettled)
}

fn presses(list: &mut List, n: usize, down: bool, pace: Pace) {
   for i in 1..=n {
      list.press(down);
      match pace {
         Pace::Slow => {
            list.draw();
            list.settle();
         },
         Pace::Fast => {},
         Pace::DrawnNotSettled => list.draw(),
         Pace::SettledNotDrawn => {
            list.settle();
            list.draw();
         },
         Pace::Bursts if i % 3 == 0 => {
            list.draw();
            list.settle();
         },
         Pace::Bursts => {},
      }
   }
   list.rest();
}

/// `n` presses from row `at` with `top` the first row on screen, each pace:
/// the cursor goes one message at a time, never past `n`, and exactly `n`
/// where the list draws between presses.
fn check_presses(at: usize, top: usize, down: bool) {
   let key = if down { "j" } else { "k" };
   for (pace, glitchy) in cases() {
      for n in 1..=20 {
         let mut list = List::with(glitchy, at, top);
         presses(&mut list, n, down, pace);
         let what = format!("{n} {key} at {pace:?} from row {at}, one-row frames {glitchy}");
         list.assert_in_order(down, &what);
         let moved = list.row().abs_diff(at);
         assert!(moved <= n, "{what}: moved {moved}");
         assert!(moved >= 1, "{what}: did not move");
         if draws_between(pace) {
            assert_eq!(moved, n, "{what}");
         }
      }
   }
}

#[test]
fn before_b66_a_one_row_frame_made_k_skip_a_message() {
   // The cursor on the top row; k scrolls up a nudge, and the first frame
   // after it draws only the row it brought in, two rows up.
   let mut list = List::with(true, 30, 30);
   list.asked = -NUDGE;
   list.draw();
   let drawn = list.look();
   // The rule before B66: the cursor's row not among the rows drawn, the
   // wait put it on the nearest row, past the one between.
   let here = list.at.and_then(|at| drawn.iter().position(|&row| row == at));
   assert_eq!(here, None);
   assert_eq!(index(nearest(&drawn, list.at)), 28, "the old rule skips row 29");
   // Today's: it looks again and takes the row after it.
   let mut list = List::with(true, 30, 30);
   presses(&mut list, 1, false, Pace::Slow);
   assert_eq!(list.row(), 29);
}

#[test]
fn j_moves_one_message_at_a_time_from_mid_screen() {
   check_presses(13, 10, true);
}

#[test]
fn j_moves_one_message_at_a_time_from_the_bottom_row() {
   check_presses(17, 10, true);
}

#[test]
fn k_moves_one_message_at_a_time_from_mid_screen() {
   check_presses(33, 30, false);
}

#[test]
fn k_moves_one_message_at_a_time_from_the_top_row() {
   check_presses(30, 30, false);
}

#[test]
fn j_then_k_during_one_wait_comes_back() {
   // j from the bottom row waits; the list has not drawn when k comes, so
   // the two cancel out and the cursor stays.
   let mut list = List::new(17, 10);
   list.press(true);
   list.press(false);
   list.rest();
   assert_eq!(list.row(), 17);
   // Once the list drew, j lands first and k then goes back up.
   let mut list = List::new(17, 10);
   list.press(true);
   list.draw();
   list.press(false);
   list.rest();
   assert_eq!(list.visits, vec![17, 18, 17]);
}

#[test]
fn presses_during_a_wait_do_not_queue() {
   // From the bottom row, 20 j before the list draws at all: the first
   // waits, the rest join it, and the cursor moves one message, not 20
   // after the key is let go.
   let mut list = List::new(17, 10);
   for _ in 0..20 {
      list.press(true);
   }
   list.rest();
   assert_eq!(list.visits, vec![17, 18]);
}

#[test]
fn j_through_the_channel_visits_every_message_in_order() {
   for (pace, glitchy) in cases() {
      let mut list = List::with(glitchy, 0, 0);
      let mut seen = vec![list.row()];
      for _ in 1..MESSAGES {
         presses(&mut list, 1, true, pace);
         seen.push(list.row());
      }
      assert_eq!(seen, (0..MESSAGES).collect::<Vec<_>>(), "{pace:?}, one-row frames {glitchy}");
      // At the newest message, j stays, and its wait ends.
      presses(&mut list, 3, true, pace);
      assert_eq!(list.row(), MESSAGES - 1, "{pace:?}, one-row frames {glitchy}");
   }
}

#[test]
fn k_through_the_channel_visits_every_message_in_order() {
   for (pace, glitchy) in cases() {
      let mut list = List::with(glitchy, MESSAGES - 1, MESSAGES - SCREEN);
      let mut seen = vec![list.row()];
      for _ in 1..MESSAGES {
         presses(&mut list, 1, false, pace);
         seen.push(list.row());
      }
      assert_eq!(seen, (0..MESSAGES).rev().collect::<Vec<_>>(), "{pace:?}, one-row frames {glitchy}");
   }
}

/// A key held for `presses` repeats, one every `every` ms, while the list
/// draws a frame every `frame` ms and a wait looks every 8 ms and gives up
/// after 60 ms, as `cursor.rs` does. Runs on for a second after the last
/// repeat and returns the ms of the last repeat and of each move.
fn hold(list: &mut List, down: bool, presses: usize, every: u64, frame: u64) -> (u64, Vec<u64>) {
   let mut moves = Vec::new();
   let mut sent = 0;
   let mut last_press = 0;
   let mut wait_since = None;
   for t in 0..(presses as u64 * every + 1000) {
      let before = list.visits.len();
      if t % frame == 0 {
         list.draw();
      }
      if t % every == 0 && sent < presses {
         list.press(down);
         sent += 1;
         last_press = t;
      }
      if list.pending.is_none() {
         wait_since = None;
      } else if wait_since.is_none() {
         wait_since = Some(t);
      }
      if t % 8 == 0 {
         if wait_since.is_some_and(|since| t - since >= 60) {
            list.settle();
            wait_since = None;
         } else {
            list.poll();
         }
      }
      moves.extend((before..list.visits.len()).map(|_| t));
   }
   (last_press, moves)
}

#[test]
fn a_held_key_at_40_a_second_moves_one_message_per_repeat() {
   // A press every 25 ms; the list draws every 16 ms (60 a second).
   for glitchy in [false, true] {
      for (down, at, top) in [(true, 60, 55), (true, 63, 56), (false, 140, 136), (false, 136, 136)] {
         let mut list = List::with(glitchy, at, top);
         let (last, moves) = hold(&mut list, down, 70, 25, 16);
         let what = format!("{} held from row {at}, one-row frames {glitchy}", if down { "j" } else { "k" });
         list.assert_in_order(down, &what);
         assert_eq!(moves.len(), 70, "{what}: one move per repeat, visits {:?}", list.visits);
         // Each repeat moves the cursor by the next frame, and nothing moves
         // after the last one's.
         assert!(moves.iter().all(|&t| t <= last + 16), "{what}: moved after the key was let go");
      }
   }
}

#[test]
fn a_held_key_on_a_slow_list_stops_when_let_go() {
   // The list draws only every 100 ms: the cursor cannot keep up, so the
   // repeats that come while it waits are dropped, and it stops at once.
   for down in [true, false] {
      let (at, top) = if down { (60, 55) } else { (140, 136) };
      let mut list = List::new(at, top);
      let (last, moves) = hold(&mut list, down, 70, 25, 100);
      let what = format!("{} held on a slow list", if down { "j" } else { "k" });
      list.assert_in_order(down, &what);
      assert!(moves.len() >= 15, "{what}: moved only {}", moves.len());
      assert!(moves.len() <= 70, "{what}: moved {}", moves.len());
      assert!(moves.iter().all(|&t| t <= last + 100), "{what}: caught up after the key was let go");
   }
}

#[test]
fn a_held_key_at_the_channels_end_stops_there() {
   let mut list = List::new(MESSAGES - 10, MESSAGES - SCREEN - 4);
   let (_, moves) = hold(&mut list, true, 70, 25, 16);
   list.assert_in_order(true, "j held to the newest message");
   assert_eq!(list.row(), MESSAGES - 1);
   assert_eq!(moves.len(), 9);
}

#[test]
fn a_wait_whose_row_stays_off_screen_lands_on_the_nearest() {
   let drawn: Vec<u64> = (20..28).map(id).collect();
   let mut wait = Rows::new(Some(id(5)), 1, &drawn);
   for _ in 1..RECHECKS {
      match landing(&drawn, wait) {
         Some(Landing::Recheck(again)) => wait = again,
         other => panic!("looks again first, not {other:?}"),
      }
   }
   // The first row may be cut off at the top (task B201).
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(id(21))));
   assert_eq!(landing(&[], wait), None);
}

#[test]
fn a_k_after_a_wheel_took_the_cursor_off_goes_on_a_row_that_shows() {
   // The last row drawn may be behind the message box (task B194).
   let drawn: Vec<u64> = (20..31).map(id).collect();
   let wait = Rows { looks: RECHECKS - 1, ..Rows::new(Some(id(40)), -1, &drawn) };
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(id(29))));
   // A message taller than the screen is the only row there is.
   assert_eq!(nearest_inside(&[id(20)], Some(id(40))), id(20));
   assert_eq!(nearest_inside(&[id(20), id(21)], Some(id(40))), id(20));
   // The first row may be cut off at the top (task B201).
   assert_eq!(nearest_inside(&drawn, Some(id(5))), id(21));
   // One of two rows is tall: the first keeps the cursor, as for `top_row`.
   assert_eq!(nearest_inside(&[id(20), id(21)], Some(id(5))), id(20));
   // A new channel's cursor starts on the newest message.
   assert_eq!(nearest_inside(&drawn, None), id(30));
}

#[test]
fn l_takes_the_last_row_only_at_the_newest_message() {
   let drawn: Vec<u64> = (20..31).map(id).collect();
   // More messages below: the last row may be behind the message box (task B196).
   assert_eq!(bottom_row(&drawn, Some(id(40))), Some(id(29)));
   assert_eq!(bottom_row(&drawn, Some(id(30))), Some(id(30)));
   assert_eq!(bottom_row(&drawn, None), Some(id(30)));
   // A message taller than the screen is the only row there is.
   assert_eq!(bottom_row(&[id(20)], Some(id(40))), Some(id(20)));
   assert_eq!(bottom_row(&[], Some(id(40))), None);
   // One of two rows is tall, and the row above may be the one cut off.
   assert_eq!(bottom_row(&[id(20), id(21)], Some(id(40))), Some(id(21)));
}

#[test]
fn h_takes_the_first_row_only_at_the_oldest_message() {
   let drawn: Vec<u64> = (20..31).map(id).collect();
   // More messages above: the first row may be cut off (task B199).
   assert_eq!(top_row(&drawn, Some(id(1))), Some(id(21)));
   assert_eq!(top_row(&drawn, Some(id(20))), Some(id(20)));
   assert_eq!(top_row(&[id(20)], Some(id(1))), Some(id(20)));
}

#[test]
fn gg_and_big_g_follow_the_list_only_toward_the_end() {
   let drawn: Vec<u64> = (4..9).map(id).collect();
   assert_eq!(end_row(&drawn, None, false), Some(id(4)));
   assert_eq!(end_row(&drawn, None, true), Some(id(8)));
   // The list still glides: further rows come (task B200).
   assert_eq!(end_row(&drawn, Some(id(7)), false), Some(id(4)));
   assert_eq!(end_row(&drawn, Some(id(5)), true), Some(id(8)));
   // Scrolled away from the end, as with a wheel.
   assert_eq!(end_row(&drawn, Some(id(1)), false), None);
   assert_eq!(end_row(&drawn, Some(id(30)), true), None);
   assert_eq!(end_row(&[], None, true), None);
}

#[test]
fn big_g_waits_longer_while_short_of_the_newest_message_seen() {
   // Other rows just came: more may follow (task B398).
   assert!(newest_goes_on(id(30), None, 0));
   // Nothing newer was ever seen: it looks once more, then it is there.
   assert!(newest_goes_on(id(30), Some(id(30)), 1));
   assert!(!newest_goes_on(id(30), Some(id(30)), 2));
   assert!(!newest_goes_on(id(30), None, 2));
   // Short of it, the next messages may still load; a deleted one never does.
   assert!(newest_goes_on(id(30), Some(id(40)), 9));
   assert!(!newest_goes_on(id(30), Some(id(40)), 10));
}

#[test]
fn a_scroll_key_leaves_the_cursor_on_a_row_that_shows() {
   let drawn: Vec<u64> = (20..31).map(id).collect();
   let (oldest, newest) = (Some(id(1)), Some(id(40)));
   // Paged off below, and still drawn as the last row (task B196).
   assert_eq!(after_scroll(&drawn, Some(id(38)), oldest, newest), id(29));
   assert_eq!(after_scroll(&drawn, Some(id(30)), oldest, newest), id(29));
   assert_eq!(after_scroll(&drawn, Some(id(25)), oldest, newest), id(25));
   // No cursor yet.
   assert_eq!(after_scroll(&drawn, None, oldest, newest), id(29));
   // Paged off above, and still drawn as the first row, which may be cut off
   // (task B197).
   assert_eq!(after_scroll(&drawn, Some(id(5)), oldest, newest), id(21));
   assert_eq!(after_scroll(&drawn, Some(id(20)), oldest, newest), id(21));
   // At the channel's end the newest message shows whole.
   assert_eq!(after_scroll(&drawn, Some(id(30)), oldest, Some(id(30))), id(30));
   // At its top the oldest message does.
   assert_eq!(after_scroll(&drawn, Some(id(20)), Some(id(20)), newest), id(20));
   // One of two rows is tall: the first keeps the cursor.
   assert_eq!(after_scroll(&[id(20), id(21)], Some(id(5)), oldest, newest), id(20));
   // A message taller than the screen is the only row there is.
   assert_eq!(after_scroll(&[id(20)], Some(id(5)), oldest, newest), id(20));
   // A tall last message keeps the cursor: the row above may be cut off.
   assert_eq!(after_scroll(&[id(20), id(21)], Some(id(21)), oldest, newest), id(21));
}

/// A Ctrl-u on a busy Discord, as traced for task B505: a second after the key
/// it draws only the rows the scroll brought in, which the host cannot take
/// for the rows on screen. It tells of the ones before the scroll until a look
/// shows the cursor again, which draws every row.
#[test]
fn a_scroll_that_draws_late_takes_the_cursor_along() {
   let rows = |range: std::ops::Range<usize>| range.map(id).collect::<Vec<u64>>();
   let (old, new) = (rows(20..29), rows(12..21));
   let (drew_at, until) = (1019, 5000);
   let (mut at, mut told, mut before) = (id(27), &old, view(&old));
   let (mut now, mut looks, mut next) = (0, 0, Some(SCROLLED_MS));
   while let Some(ms) = next {
      // A look ends early once other rows came.
      now += if view(told) == before { ms } else { 0 };
      at = after_scroll(told, Some(at), Some(id(1)), Some(id(28)));
      next = next_look(view(told) != before, ms, now < until);
      before = view(told);
      looks += 1;
      if now >= drew_at {
         told = &new;
      }
   }
   assert_eq!(at, id(19));
   assert!(looks <= 8, "{looks} looks, each a redraw");
}

/// A k after a wheel down on a busy Discord, as traced for task B567a: it
/// lands on rows from before the wheel, and two seconds later the host tells of
/// the ones on screen, at first without the last two.
#[test]
fn a_k_that_landed_on_rows_from_before_a_wheel_goes_again() {
   let rows = |range: std::ops::Range<usize>| range.map(id).collect::<Vec<u64>>();
   let (oldest, newest) = (Some(id(1)), Some(id(60)));
   let (stale, part, whole) = (rows(45..55), rows(36..44), rows(36..46));
   let landed = |from, at, down| Landed { from: Some(id(from)), at: id(at), down, seen: false, view: view(&stale), drew: false };
   let look = |landed: Landed, drawn: &[u64]| landed.look(drawn, oldest, newest, true);
   let on = |landed: Landed| {
      let After::Look(landed) = look(landed, &part) else { panic!("waits for all rows") };
      let After::Look(landed) = look(landed, &whole) else { panic!("waits for all rows") };
      look(landed, &whole)
   };
   let goes = |after| match after {
      After::Again(wait) => landing(&whole, wait),
      other => panic!("goes again, not {other:?}"),
   };
   // Off screen: the row after the first, as the first may be cut off.
   assert_eq!(landing(&stale, Rows { looks: 2, ..Rows::new(Some(id(31)), -1, &stale) }), Some(Landing::Put(id(46))));
   assert_eq!(goes(on(landed(31, 46, false))), Some(Landing::Put(id(37))));
   assert_eq!(goes(on(landed(31, 46, true))), Some(Landing::Put(id(37))));
   // The row it was pressed on shows after all: one message from there.
   assert_eq!(goes(on(landed(40, 46, false))), Some(Landing::Put(id(39))));
   assert_eq!(goes(on(landed(40, 46, true))), Some(Landing::Put(id(41))));
   // On the last row, which the message box may hide.
   assert_eq!(goes(on(landed(31, 45, false))), Some(Landing::Put(id(37))));
   // On a row that shows it stays, and with nothing new.
   assert_eq!(on(landed(31, 40, false)), After::Stay);
   assert_eq!(look(landed(31, 46, false), &stale), After::Stay);
}

#[test]
fn a_landed_j_or_k_never_moves_back_from_the_edge_it_goes_to() {
   let drawn: Vec<u64> = (36..46).map(id).collect();
   let look = |at, down, seen| {
      let landed = Landed { from: Some(id(31)), at: id(at), down, seen, view: view(&drawn), drew: true };
      landed.look(&drawn, Some(id(1)), Some(id(60)), true)
   };
   assert_eq!(look(36, false, false), After::Nudge);
   assert_eq!(look(45, true, false), After::Nudge);
   assert_eq!(look(36, false, true), After::Stay);
   assert_eq!(look(45, true, true), After::Stay);
   // Its own nudge took a j's row to the top: one press moves one message.
   assert_eq!(look(36, true, true), After::Stay);
   assert_eq!(look(45, false, true), After::Stay);
}

#[test]
fn a_scroll_keys_wait_ends_once_nothing_new_comes() {
   assert_eq!(next_look(false, SCROLLED_MS, true), Some(2 * SCROLLED_MS));
   assert_eq!(next_look(false, 1600, true), Some(1600));
   assert_eq!(next_look(false, 1600, false), None);
   // Rows that still come after its time keep it looking.
   assert_eq!(next_look(true, 1600, false), Some(SCROLLED_MS));
}

#[test]
fn a_wait_that_draws_nothing_new_gives_up_after_stalls() {
   let drawn: Vec<u64> = (0..8).map(id).collect();
   let mut wait = Rows::new(Some(id(7)), 1, &drawn);
   for _ in 1..STALLS {
      match landing(&drawn, wait) {
         Some(Landing::Further(at, left)) => {
            assert_eq!(at, id(7));
            assert_eq!(left.rows, 1);
            wait = left;
         },
         other => panic!("scrolls on first, not {other:?}"),
      }
   }
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(id(7))));
}

#[test]
fn a_cursor_whose_row_is_not_drawn_looks_again_before_moving() {
   let drawn: Vec<u64> = (20..28).map(id).collect();
   assert_eq!(along(&drawn, Some(id(5)), None, None, true), Along::Recheck(Rows::new(Some(id(5)), 1, &drawn)));
   assert_eq!(along(&drawn, None, None, None, true), Along::Put { id: id(27), nudge: false });
}

#[test]
fn the_list_scrolls_ahead_of_the_cursor_once_per_draw() {
   let drawn: Vec<u64> = (20..28).map(id).collect();
   // Two rows from the bottom edge: the list scrolls a nudge ahead.
   assert_eq!(along(&drawn, Some(id(24)), None, None, true), Along::Put { id: id(25), nudge: true });
   // Not again while that nudge has not drawn.
   let nudged = Some(view(&drawn));
   assert_eq!(along(&drawn, Some(id(25)), None, nudged, true), Along::Put { id: id(26), nudge: false });
   // On the edge row with a nudge on its way, it only waits.
   assert!(matches!(along(&drawn, Some(id(27)), None, nudged, true), Along::Recheck(_)));
   // Mid-screen, nothing scrolls.
   assert_eq!(along(&drawn, Some(id(23)), None, None, true), Along::Put { id: id(24), nudge: false });
   assert_eq!(along(&drawn, Some(id(23)), None, None, false), Along::Put { id: id(22), nudge: true });
   // With four tall rows on screen the margin is one row.
   let tall: Vec<u64> = (20..24).map(id).collect();
   assert_eq!(along(&tall, Some(id(23)), None, None, false), Along::Put { id: id(22), nudge: false });
   assert_eq!(along(&tall, Some(id(22)), None, None, false), Along::Put { id: id(21), nudge: true });
}

#[test]
fn a_frame_without_the_cursors_row_after_two_stalls_looks_again() {
   // Seen in vimcord-check (task B69): k on the top row waits for its
   // nudge; a row drops off the bottom before the scroll draws, the wait
   // finds nothing above the cursor twice, and then a frame draws only some
   // rows, not the cursor's. It must look again, not take the nearest row:
   // that skipped the message just above.
   let (older, above, at) = (100, 150, 200);
   let drawn = [at, 210, 220, 230, 240];
   let wait = Rows::new(Some(at), -1, &drawn);
   // A row dropped off the bottom is no draw to land on.
   let dropped = [at, 210, 220, 230];
   assert!(!drew(&dropped, wait));
   // The wait's full time ends twice with nothing above the cursor.
   let mut wait = wait;
   for _ in 0..2 {
      match landing(&dropped, wait) {
         Some(Landing::Further(id, left)) if id == at => wait = left,
         other => panic!("waits again, not {other:?}"),
      }
   }
   // A frame of only some rows, without the cursor's.
   let partial = [older, 220];
   assert!(drew(&partial, wait));
   match landing(&partial, wait) {
      Some(Landing::Recheck(again)) => wait = again,
      other => panic!("looks again, not {other:?}"),
   }
   // The whole list then: the row just above the cursor.
   let whole = [older, above, at, 210, 220];
   assert!(drew(&whole, wait));
   assert_eq!(landing(&whole, wait), Some(Landing::Put(above)));
}

#[test]
fn a_frame_of_fewer_rows_ends_a_wait_once_the_row_past_the_cursor_is_drawn() {
   // A tall row scrolled in, so fewer rows fit: the wait lands as soon as
   // the row above the cursor's is drawn, not after its full 60 ms (task
   // B72a). The host no longer reports a frame that drew only some rows
   // after a scroll (`message_cursor.rs`).
   let drawn = [300, 310, 320, 330];
   let wait = Rows::new(Some(300), -1, &drawn);
   let tall = [280, 300, 310];
   assert!(drew(&tall, wait), "fewer rows, the one above drawn: land now");
   assert_eq!(landing(&tall, wait), Some(Landing::Put(280)));
   // With the row above not drawn yet it still waits.
   let dropped = [300, 310, 320];
   assert!(!drew(&dropped, wait));
}

#[test]
fn a_wait_whose_row_is_gone_never_goes_the_wrong_way() {
   // Seen in vimcord-check's slow walk (task B102): a k whose row was not
   // drawn after its looks took the nearest row by time, a newer one.
   // The newer row is nearer by time than the older one.
   let drawn = [100, 290, 305, 320];
   let mut wait = Rows::new(Some(300), -1, &[300, 310]);
   for _ in 1..RECHECKS {
      match landing(&drawn, wait) {
         Some(Landing::Recheck(again)) => wait = again,
         other => panic!("looks again first, not {other:?}"),
      }
   }
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(290)), "k: the nearest older row");
   assert_eq!(nearest_toward(&drawn, Some(300), true), 305, "j: the nearest newer row");
   assert_eq!(nearest_toward(&drawn, Some(300), false), 290);
   // With no row drawn that way the cursor stays.
   assert_eq!(nearest_toward(&[310, 320], Some(300), false), 300);
   assert_eq!(nearest_toward(&[100, 200], Some(300), true), 300);
   assert_eq!(nearest_toward(&[100, 200], None, true), 200);
   // A cursor already off screen when the key came (u or d paged it off)
   // takes the nearest row, whichever way.
   let mut paged = Rows::new(Some(300), -1, &[310, 320]);
   for _ in 1..RECHECKS {
      match landing(&drawn, paged) {
         Some(Landing::Recheck(again)) => paged = again,
         other => panic!("looks again first, not {other:?}"),
      }
   }
   assert_eq!(landing(&drawn, paged), Some(Landing::Put(305)));
   // A held key's repeat counts its cursor as on screen (`cursor.rs`
   // marks its wait seen): only the first press of a hold, or a tap, does
   // not.
   let mut hold = Hold::new();
   hold.press(1_000, false, false);
   assert!(!hold.repeating(), "the first press");
   hold.press(1_250, false, true);
   assert!(hold.repeating(), "a key repeat");
   hold.press(1_700, false, true);
   assert!(hold.repeating(), "one that comes 450 ms late (task B189)");
   hold.press(1_725, false, false);
   assert!(!hold.repeating(), "a tap");
   let held = Rows { seen: true, ..paged };
   assert_eq!(landing(&drawn, held), Some(Landing::Put(290)));
}

#[test]
fn a_cursor_on_the_edge_row_waits_for_a_nudge_only_while_it_draws() {
   // Task B101a: a held k on the top row while the nudge it asked for has
   // not drawn may scroll a second nudge ahead; j the same on the bottom row.
   let drawn = [100, 110, 120, 130, 140];
   let asked = Some(view(&drawn));
   assert!(waits_on_edge(&drawn, Some(100), asked, false), "k on the top row");
   assert!(waits_on_edge(&drawn, Some(140), asked, true), "j on the bottom row");
   // Not on the edge row the key goes, or no nudge on its way.
   assert!(!waits_on_edge(&drawn, Some(110), asked, false), "k a row below the top");
   assert!(!waits_on_edge(&drawn, Some(100), asked, true), "j on the top row");
   assert!(!waits_on_edge(&drawn, Some(100), None, false), "no nudge asked");
   // Once the nudge drew, the rows differ: the cursor goes on instead.
   let after = [80, 90, 100, 110, 120];
   assert!(!waits_on_edge(&after, Some(80), asked, false), "the nudge drew");
   // Its row not drawn, or no cursor: a frame of only some rows.
   assert!(!waits_on_edge(&drawn, Some(90), asked, false), "row not drawn");
   assert!(!waits_on_edge(&drawn, None, asked, false), "no cursor");
   assert!(!waits_on_edge(&[], Some(100), asked, false), "no rows");
}

#[test]
fn a_wait_that_lands_by_the_edge_scrolls_after_it() {
   // Task B112 (Discord 2.0.1 under load): a held j's last wait, 3 rows
   // from the third of 6 rows at its top speed, landed on the bottom row,
   // which may be cut off, and nothing scrolled after it: no bar on screen
   // after the hold. It now lands short of it ([`pace`]), and the list
   // scrolls a nudge after a landing by the edge.
   let drawn = [100, 110, 120, 130, 140, 150];
   let wait = Rows { seen: true, ..Rows::new(Some(120), 3, &drawn) };
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(130)));
   assert!(lands_near_edge(&drawn, 150, true), "j on the bottom row");
   assert!(lands_near_edge(&drawn, 130, true), "j two rows from the bottom");
   assert!(lands_near_edge(&drawn, 100, false), "k on the top row");
   // As a plain move ([`Along::Put`]): not further in than the margin, and
   // only at the edge the key went to.
   assert!(!lands_near_edge(&drawn, 120, true), "j mid screen");
   assert!(!lands_near_edge(&drawn, 150, false), "k on the bottom row");
   assert!(!lands_near_edge(&drawn, 90, true), "a row not drawn");
   assert!(!lands_near_edge(&[], 150, true), "no rows");
}


#[test]
fn a_sped_up_key_slows_down_by_the_edge_so_every_repeat_moves() {
   // Task B126b: three messages a press went straight to the edge row, and
   // the repeats until the next nudge drew moved nothing.
   let mut past = 10;
   let mut moves = Vec::new();
   while past > 0 {
      let rows = pace(past, 3);
      moves.push(rows);
      past -= rows;
   }
   assert_eq!(moves, [3, 3, 1, 1, 1, 1]);
   // A tap and a slow key move one message wherever they are.
   assert!((1..20).all(|past| pace(past, 1) == 1));
   // The nudge comes earlier for a faster key, never past a third of the
   // rows, so the cursor's row stays on screen.
   assert_eq!((margin(12, 1), margin(12, 3), margin(30, 3), margin(4, 3)), (2, 4, 6, 1));
}

#[test]
fn a_late_repeat_may_go_to_the_edge_row() {
   assert_eq!(pace(8, TOP_SPEED * 4), 8);
   assert_eq!(pace(20, TOP_SPEED * 4), 12);
   assert_eq!(pace(5, TOP_SPEED), 2, "one in time keeps rows for the next");
}

#[test]
fn a_wait_of_several_rows_lands_once_one_is_drawn() {
   // From a trace of a held k (task B126b): three rows up from 29, with only
   // 28 and 27 drawn above it, waited its full 60 ms and lost two repeats.
   let wait = Rows::new(Some(29), -3, &[29, 30, 31, 32]);
   let drawn = [27, 28, 29, 30, 31];
   assert!(drew(&drawn, wait));
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(28)));
   assert!(!drew(&[29, 30, 31], wait), "no row above it yet");
}

#[test]
fn a_nudge_that_brought_no_row_past_the_cursor_needs_more() {
   // A tall row under the cursor's: the list drew, and shows none past it.
   let wait = Rows::new(Some(42), 3, &[36, 37, 38, 39, 40, 41, 42]);
   assert!(needs_more(&[39, 40, 41, 42], wait));
   assert!(!needs_more(&[36, 37, 38, 39, 40, 41, 42], wait), "not drawn yet");
   assert!(!needs_more(&[41, 42, 43], wait), "there is a row to take");
   assert!(!needs_more(&[38, 39], wait), "the cursor's row is missing: look again");
}

#[test]
fn a_nudge_never_scrolls_past_the_cursor() {
   // From a trace of a held k (task B126b): on a screen of tall rows, half a
   // page scrolled the cursor's row off the bottom.
   let drawn = [91, 92, 93, 94, 95, 96];
   let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
   assert!(close(reach(&drawn, Some(95), false), 0.125), "k near the bottom");
   assert!(close(reach(&drawn, Some(91), false), 0.8), "k on the top row");
   assert!(close(reach(&drawn, Some(96), true), 0.8), "j on the bottom row");
   assert!(close(reach(&drawn, Some(50), true), 0.5), "row not drawn");
}

#[test]
fn a_held_key_goes_on_from_a_row_just_off_screen() {
   // From traces of held keys (task B126b): a nudge over tall rows took the
   // cursor's row just off screen, and seven repeats moved nothing.
   let on = |drawn: &[u64], before: &[u64], at, down| stitch(drawn.to_vec(), before, Some(at), down);
   assert_eq!(on(&[54, 55], &[51, 52, 53, 54], 53, true), [53, 54, 55]);
   assert_eq!(on(&[21, 22], &[21, 22, 23, 24, 25], 23, false), [21, 22, 23]);
   // Two rows off: the one between is known too, so none is skipped.
   assert_eq!(on(&[54, 55], &[51, 52, 53, 54], 52, true), [52, 53, 54, 55]);
   // No row in common, or only behind the cursor: what comes next is not
   // known, and it looks again as before.
   assert_eq!(on(&[60, 61], &[51, 52, 53, 54], 53, true), [60, 61]);
   assert_eq!(on(&[51, 52], &[51, 52, 53, 54], 53, true), [51, 52]);
   // On screen nothing changes.
   assert_eq!(on(&[52, 53, 54], &[51, 52, 53], 53, true), [52, 53, 54]);
}

#[test]
fn a_landing_on_the_edge_row_scrolls_even_just_after_a_nudge() {
   // One j on the bottom row: its nudge brings one row, which may be cut
   // off, and nothing comes after it to scroll (tasks B112, B126b).
   let drawn = [100, 110, 120, 130, 140, 150];
   assert!(scrolls_after(&drawn, 150, true, true), "j on the bottom row");
   assert!(scrolls_after(&drawn, 100, false, true), "k on the top row");
   assert!(!scrolls_after(&drawn, 140, true, true), "inside it, the nudge may not show yet");
   assert!(scrolls_after(&drawn, 140, true, false));
   assert!(!scrolls_after(&drawn, 120, true, false), "mid screen");
}

#[test]
fn a_nudge_is_on_its_way_only_shortly_and_only_its_own_way() {
   // From a trace of slow presses (task B126b): k onto a very tall message,
   // then j 560 ms later, with the same rows on screen all along.
   assert!(!still_due(-0.75, 560, true), "the k's nudge is not the j's");
   assert!(!still_due(-0.75, 20, true), "nor right after it");
   assert!(!still_due(0.5, 560, true), "long drawn");
   assert!(still_due(0.5, 75, true) && still_due(-0.5, 75, false), "still drawing under load");
}

#[test]
fn the_list_scrolls_back_to_a_cursor_off_screen() {
   let drawn = [100, 110, 120];
   assert_eq!(way_back(&drawn, Some(130)), Some(true), "below, after a held k");
   assert_eq!(way_back(&drawn, Some(90)), Some(false), "above, after a held j");
   assert_eq!(way_back(&drawn, Some(110)), None);
   assert_eq!(way_back(&drawn, None), None);
   assert_eq!(way_back(&[], Some(90)), None);
}

#[test]
fn a_list_that_scrolled_past_the_cursor_scrolls_back() {
   // A k on 300 whose nudges took the list on to older messages: 290 and 280
   // may lie between, so taking 270 would skip them (task B189).
   let past = [250, 260, 270];
   let mut wait = Rows::new(Some(300), -1, &[300, 310]);
   match landing(&past, wait) {
      Some(Landing::Recheck(again)) => wait = again,
      other => panic!("one look may be at part of a frame, not {other:?}"),
   }
   let Some(Landing::Back { down: true, again }) = landing(&past, wait) else {
      panic!("scrolls back down");
   };
   // Its row shows again: the next one, none skipped.
   assert_eq!(landing(&[270, 280, 290, 300], again), Some(Landing::Put(290)));
   // The same rows: that scroll has not drawn, and another would add up.
   assert!(matches!(landing(&past, again), Some(Landing::Recheck(_))));
   // It drew, and the row is still further, or past the other side.
   assert!(matches!(landing(&[260, 270, 280], again), Some(Landing::Back { down: true, .. })));
   assert!(matches!(landing(&[310, 320], again), Some(Landing::Back { down: false, .. })));
   // It never comes back (the message was deleted): it goes on in the end,
   // after a scroll or two more in case one was lost.
   let mut scrolls = 0;
   wait = again;
   for _ in 2..BACK_LOOKS {
      wait = match landing(&past, wait) {
         Some(Landing::Back { again, .. }) => {
            scrolls += 1;
            again
         },
         Some(Landing::Recheck(again)) => again,
         other => panic!("waits, not {other:?}"),
      };
   }
   assert_eq!(scrolls, 2);
   assert_eq!(landing(&past, wait), Some(Landing::Put(270)));
}

#[test]
fn a_k_that_gives_up_on_the_oldest_row_waits_there() {
   let drawn = [10, 20, 30];
   let mut wait = Rows::new(Some(10), -1, &drawn);
   let mut waits = 0;
   // Every nudge finds the same rows: Discord has not loaded older ones.
   while let Some(Landing::Further(_, rest)) = landing(&drawn, wait) {
      assert!(!ends_at_oldest(&drawn, wait, Landing::Further(10, rest)));
      wait = rest;
      waits += 1;
   }
   assert_eq!(waits, STALLS - 1);
   assert!(ends_at_oldest(&drawn, wait, Landing::Put(10)));
   // Not a j at the newest row, nor a k that moved on.
   let newest = Rows { from: Some(30), rows: 1, stalls: STALLS - 1, ..wait };
   assert!(!ends_at_oldest(&drawn, newest, Landing::Put(30)));
   assert!(!ends_at_oldest(&[5, 10, 20], wait, Landing::Put(5)));
}

#[test]
fn a_wait_at_the_edge_holds_the_row_once() {
   // One press scrolls a nudge first, a held key holds the row at once.
   assert_eq!(at_edge_does(0, false, false), AtEdge::Nudge);
   assert_eq!(at_edge_does(0, true, false), AtEdge::Hold);
   assert_eq!(at_edge_does(1, false, false), AtEdge::Hold);
   // Then it waits, through this wait and the next press's.
   for stalls in 0..STALLS {
      assert_eq!(at_edge_does(stalls, false, true), AtEdge::Rest);
      assert_eq!(at_edge_does(stalls, true, true), AtEdge::Rest);
   }
}

#[test]
fn scrolls_not_drawn_yet_add_up() {
   // From a trace of a held k on a busy machine: half a page and 0.3 more
   // from row 39, then row 38 came in alone, and two more nudges followed.
   let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
   let rows: Vec<u64> = (39..=48).collect();
   let asked = OnTheWay::new().and(-0.5, &rows, 100, 150).and(-0.3, &rows, 127, 150);
   assert!(near(asked.due(&rows, false, 140, 150), 0.8));
   let one: Vec<u64> = (38..=47).collect();
   assert!(near(asked.due(&one, false, 147, 150), 0.8));
   // The other way nothing is due.
   assert!(near(asked.due(&one, true, 147, 150), 0.0));
}

#[test]
fn scrolls_that_drew_or_got_lost_are_due_no_more() {
   let rows: Vec<u64> = (39..=48).collect();
   let asked = OnTheWay::new().and(-0.5, &rows, 100, 150);
   let drew: Vec<u64> = (37..=46).collect();
   assert!(asked.due(&drew, false, 130, 150) < 1e-9);
   assert!(asked.due(&rows, false, 249, 150) > 0.0);
   assert!(asked.due(&rows, false, 250, 150) < 1e-9);
   // The next counts from the rows on screen then.
   let next = asked.and(-0.4, &drew, 130, 150);
   assert!((next.due(&drew, false, 140, 150) - 0.4).abs() < 1e-9);
}
