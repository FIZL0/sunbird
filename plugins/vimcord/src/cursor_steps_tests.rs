//! j and k against a message list that draws late (task B66): a scroll the
//! cursor asks for shows in `drawn` only once the list draws, and the wait
//! for that draw ends later still. However the presses fall between the
//! draws, N presses move the cursor exactly N rows.

use crate::cursor_steps::{
   Along,
   Landing,
   Rows,
   RECHECKS,
   STALLS,
   along,
   landing,
   nearest,
};

/// Messages in the channel, rows on screen, and rows a nudge scrolls.
const MESSAGES: usize = 60;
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
   /// Whether each draw's first look finds only one row, as the host
   /// reported just after a scroll in vimcord-check.
   glitchy: bool,
   /// Whether the next look finds only one row.
   partial: bool,
}

fn id(index: usize) -> u64 {
   1000 + 10 * index as u64
}

fn index(id: u64) -> usize {
   ((id - 1000) / 10) as usize
}

impl List {
   fn new(at: usize, top: usize) -> Self {
      Self { top, asked: 0, at: Some(id(at)), pending: None, glitchy: false, partial: false }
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

   fn scroll(&mut self, down: bool) {
      self.asked += if down { NUDGE } else { -NUDGE };
   }

   fn press(&mut self, down: bool) {
      let drawn = self.look();
      match along(&drawn, self.at, self.pending, down) {
         Along::Page => panic!("rows are on screen; j must not page"),
         Along::Put { id, nudge } => {
            self.at = Some(id);
            if nudge {
               self.scroll(down);
            }
         },
         Along::Wait(rows) => {
            self.pending = Some(rows);
            self.scroll(down);
         },
         Along::Recheck(rows) | Along::Count(rows) => self.pending = Some(rows),
      }
   }

   /// The list draws the scroll asked for, as far as the channel goes.
   fn draw(&mut self) {
      let top = (self.top as isize + self.asked).clamp(0, (MESSAGES - SCREEN) as isize) as usize;
      self.partial = self.glitchy && top != self.top;
      self.top = top;
      self.asked = 0;
   }

   /// The wait after a scroll ends: the cursor lands, and what is left
   /// scrolls and waits again.
   fn settle(&mut self) {
      let Some(wait) = self.pending.take() else {
         return;
      };
      let drawn = self.look();
      match landing(&drawn, wait) {
         None => {},
         Some(Landing::Put(id)) => self.at = Some(id),
         Some(Landing::Further(id, left)) => {
            self.at = Some(id);
            self.pending = Some(left);
            self.scroll(left.rows > 0);
         },
         Some(Landing::Recheck(again)) => self.pending = Some(again),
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
}

/// When the list draws and the wait ends, between presses.
#[derive(Clone, Copy, Debug)]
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

#[test]
fn before_b66_a_one_row_frame_made_k_skip_a_message() {
   // The cursor on the top row; k scrolls up a nudge, and the first frame
   // after it draws only the row it brought in, two rows up.
   let mut list = List::with(true, 30, 30);
   list.scroll(false);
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
fn j_moves_exactly_n_rows_from_mid_screen() {
   for (pace, glitchy) in cases() {
      for n in 1..=20 {
         let mut list = List::with(glitchy,13, 10);
         presses(&mut list, n, true, pace);
         assert_eq!(list.row(), 13 + n, "{n} j at {pace:?} from mid-screen");
      }
   }
}

#[test]
fn j_moves_exactly_n_rows_from_the_bottom_row() {
   for (pace, glitchy) in cases() {
      for n in 1..=20 {
         let mut list = List::with(glitchy,17, 10);
         presses(&mut list, n, true, pace);
         assert_eq!(list.row(), 17 + n, "{n} j at {pace:?} from the bottom row");
      }
   }
}

#[test]
fn k_moves_exactly_n_rows_from_mid_screen() {
   for (pace, glitchy) in cases() {
      for n in 1..=20 {
         let mut list = List::with(glitchy,33, 30);
         presses(&mut list, n, false, pace);
         assert_eq!(list.row(), 33 - n, "{n} k at {pace:?} from mid-screen");
      }
   }
}

#[test]
fn k_moves_exactly_n_rows_from_the_top_row() {
   for (pace, glitchy) in cases() {
      for n in 1..=20 {
         let mut list = List::with(glitchy,30, 30);
         presses(&mut list, n, false, pace);
         assert_eq!(list.row(), 30 - n, "{n} k at {pace:?} from the top row");
      }
   }
}

#[test]
fn j_then_k_during_one_wait_comes_back() {
   let mut list = List::new(17, 10);
   list.press(true);
   list.draw();
   list.press(true);
   list.press(false);
   list.rest();
   assert_eq!(list.row(), 18);
}

#[test]
fn j_through_the_channel_visits_every_message_in_order() {
   for (pace, glitchy) in cases() {
      let mut list = List::with(glitchy,0, 0);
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
      let mut list = List::with(glitchy,MESSAGES - 1, MESSAGES - SCREEN);
      let mut seen = vec![list.row()];
      for _ in 1..MESSAGES {
         presses(&mut list, 1, false, pace);
         seen.push(list.row());
      }
      assert_eq!(seen, (0..MESSAGES).rev().collect::<Vec<_>>(), "{pace:?}, one-row frames {glitchy}");
   }
}

#[test]
fn a_wait_whose_row_stays_off_screen_lands_on_the_nearest() {
   let drawn: Vec<u64> = (20..28).map(id).collect();
   let mut wait = Rows::new(Some(id(5)), 1);
   for _ in 1..RECHECKS {
      match landing(&drawn, wait) {
         Some(Landing::Recheck(again)) => wait = again,
         other => panic!("looks again first, not {other:?}"),
      }
   }
   assert_eq!(landing(&drawn, wait), Some(Landing::Put(id(20))));
   assert_eq!(landing(&[], wait), None);
}

#[test]
fn a_wait_that_draws_nothing_new_gives_up_after_stalls() {
   let drawn: Vec<u64> = (0..8).map(id).collect();
   let mut wait = Rows::new(Some(id(7)), 2);
   for _ in 1..STALLS {
      match landing(&drawn, wait) {
         Some(Landing::Further(at, left)) => {
            assert_eq!(at, id(7));
            assert_eq!(left.rows, 2);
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
   assert_eq!(along(&drawn, Some(id(5)), None, true), Along::Recheck(Rows::new(Some(id(5)), 1)));
   assert_eq!(along(&drawn, None, None, true), Along::Put { id: id(27), nudge: false });
}
