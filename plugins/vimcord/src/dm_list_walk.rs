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
//! the rows below between steps, then slower steps for a list Discord draws
//! slowly under load ([`TAIL_STEPS`]); `g` `g`'s Ups go in batches with longer
//! waits, as paced Ups made Discord panic ([`UP_STEP_ROWS`]), then batches
//! with longer waits still ([`UP_TAIL_STEPS`]). vimcord cannot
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

/// Fast steps per walk: more rows than a DM list holds, under 2 s, before
/// the slower [`TAIL_STEPS`]. The next key stops the walk, so Return opens
/// the row the ring is on then.
pub const STEPS: u32 = 60;

/// Steps `G` takes after its [`STEPS`], [`TAIL_MS`] apart, for a list that
/// Discord draws slowly (task B89). Discord drew so slowly at a load of about 45
/// on 16 cores that the 60 fast steps ran out with the ring on a DM that had
/// many rows below it. The Downs it took between frames went no further than
/// the rows already drawn, and the rest were lost. The tail gives Discord
/// frames to draw the rows below. When the ring is already on the last row,
/// its Downs move nothing.
pub const TAIL_STEPS: u32 = 40;

/// Milliseconds between `G`'s tail steps: room for a frame under load.
pub const TAIL_MS: u32 = 100;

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

/// Batches per `g` `g` walk before its slower [`UP_TAIL_STEPS`]: at about
/// 15 rows a batch, more rows than a DM list holds, in 5 s.
pub const UP_STEPS: u32 = 25;

/// Batches `g` `g` sends after its [`UP_STEPS`], [`UP_TAIL_MS`] apart, for a
/// list that Discord draws slowly (task B98), as `G` got [`TAIL_STEPS`]. At
/// system loads of 40 to 120 on 16 cores (vimcord-check read 22 to 78), 40
/// batches 200 ms apart ended with the ring still short of Friends: the list
/// scrolled 7504 to 8583 pixels further up after the walk. A batch sent
/// before Discord drew the rows above the ring moves it no further than the
/// rows already drawn, so what counts is the time between batches, not how
/// many Ups go: the 40 batches, 25 fast and 15 slow, still hold about 600
/// rows. When the ring is already on the first row, its Ups move nothing.
pub const UP_TAIL_STEPS: u32 = 15;

/// Milliseconds between `g` `g`'s tail batches: room for a frame or two under
/// load. The whole walk, left alone, takes 12.5 s: at a load of about 55 it
/// ended 8.6 to 9.4 s into vimcord-check's 15 s wait for its end.
pub const UP_TAIL_MS: u32 = 500;

/// Milliseconds the ring must stay on one row, after it moved in this walk,
/// for `g` `g`'s walk to end before its steps run out (task B107): the ring
/// is on Friends. Ten fast batches, or four of the tail's.
pub const UP_STILL_MS: u32 = 2_000;

/// Batches in a row that must leave the ring where it was for
/// [`UP_STILL_MS`] to count: a Discord too busy to run vimcord's waits on
/// time is too busy to move the ring, and is not done.
pub const UP_STILL_STEPS: u32 = 4;

/// Milliseconds into `g` `g`'s walk after which it sends no more batches,
/// whatever the ring does (task B107). Past its [`UP_STEPS`] and
/// [`UP_TAIL_STEPS`], it keeps sending tail batches while the ring still
/// moves, up to this: at a load of 85 to 95 the walk of 12.6 s ended with the
/// ring short of Friends. vimcord-check's step waits about 5 to 7 s under
/// load before its 15 s wait for the walk's end starts, so 15 s leaves it
/// more than 5 s.
pub const UP_MAX_MS: u32 = 15_000;

/// When the ring's row tells a walk to end ([`Pace::end_after`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Watch {
   /// Milliseconds the ring stays on one row, after it moved, for the walk
   /// to end.
   pub still_ms:    u32,
   /// Steps in a row that left the ring where it was, for `still_ms` to
   /// count.
   pub still_steps: u32,
   /// Milliseconds into the walk after which it ends.
   pub max_ms:      u32,
}

/// Why a walk ended, for its log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkEnd {
   /// It sent all its steps, and the ring had not moved lately (or could not
   /// be read).
   Steps,
   /// The ring stayed on one row after it moved: it is on the list's end.
   Still,
   /// Its time ran out while the ring still moved.
   Time,
}

impl WalkEnd {
   /// The words of the walk's log line.
   pub const fn words(self) -> &'static str {
      match self {
         Self::Steps => "its steps ran out",
         Self::Still => "the ring stayed on one row",
         Self::Time => "its time ran out",
      }
   }
}

/// Where the ring was after each step of a walk, as `ringed-row` read it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rings {
   /// The row the ring was on at the last read that worked.
   last:     Option<u64>,
   /// Times the ring was seen on another row than at the read before.
   pub moves: u32,
   /// Milliseconds into the walk of the last move, or of the walk's start.
   pub moved_at: u32,
   /// Steps since the last move (or the walk's start) that left the ring
   /// where it was.
   pub still: u32,
   /// Reads that failed.
   pub misses: u32,
}

impl Rings {
   /// Notes where the ring is after a step, `at` ms into the walk: `None`
   /// when `ringed-row` failed.
   pub fn note(&mut self, ring: Option<u64>, at: u32) {
      let Some(ring) = ring else {
         self.misses += 1;
         return;
      };
      match self.last {
         Some(last) if last != ring => {
            self.moves += 1;
            self.moved_at = at;
            self.still = 0;
         },
         Some(_) => self.still += 1,
         None => {},
      }
      self.last = Some(ring);
   }
}

/// How a walk steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
   /// Keys sent at once each step.
   pub rows:  usize,
   /// Milliseconds waited after each step.
   pub ms:    u32,
   /// Steps, unless a key stops the walk first.
   pub steps: u32,
   /// Steps after `steps`, `tail_ms` apart.
   pub tail_steps: u32,
   /// Milliseconds waited after each tail step.
   pub tail_ms: u32,
   /// When the ring's row ends the walk, for `g` `g` (task B107); `None`
   /// walks all the steps.
   pub watch: Option<Watch>,
}

impl Pace {
   /// All the steps of a walk left alone.
   pub const fn all_steps(self) -> u32 {
      self.steps + self.tail_steps
   }

   /// Milliseconds waited after step `step`, counted from 0.
   pub const fn wait_after(self, step: u32) -> u32 {
      if step < self.steps { self.ms } else { self.tail_ms }
   }

   /// Whether the walk ends after step `step` (counted from 0) and its wait,
   /// `at` ms into the walk, with the ring where `rings` saw it; `None` sends
   /// the next step.
   ///
   /// With a [`Watch`], a ring that moved in this walk and then stayed on
   /// one row for `still_ms` and `still_steps` ends it early: it is on the
   /// list's end. A ring that moved within `still_ms` when the steps run out
   /// keeps the walk going, at `tail_ms`, up to `max_ms`: under load Discord
   /// was still moving it. A ring that never moved (the walk began on the
   /// end row, or `ringed-row` fails on this build) walks the steps, as
   /// before the watch.
   pub const fn end_after(self, step: u32, at: u32, rings: &Rings) -> Option<WalkEnd> {
      let Some(watch) = self.watch else {
         return if step + 1 >= self.all_steps() { Some(WalkEnd::Steps) } else { None };
      };
      let moved = rings.moves > 0;
      let still = at.saturating_sub(rings.moved_at) >= watch.still_ms && rings.still >= watch.still_steps;
      if moved && still {
         return Some(WalkEnd::Still);
      }
      if at >= watch.max_ms {
         return Some(if moved { WalkEnd::Time } else { WalkEnd::Steps });
      }
      if step + 1 >= self.all_steps() && !moved {
         return Some(WalkEnd::Steps);
      }
      None
   }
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

   /// How the walk steps: `G` in small fast steps, then slower ones
   /// ([`TAIL_STEPS`]), `g` `g` in batches with a wait between
   /// ([`UP_STEP_ROWS`]), then batches with longer waits ([`UP_TAIL_STEPS`]),
   /// ending when the ring stays on one row or going on while it moves
   /// ([`UP_STILL_MS`], [`UP_MAX_MS`]).
   pub const fn pace(self) -> Pace {
      match self {
         Self::Down => Pace {
            rows:       STEP_ROWS,
            ms:         STEP_MS,
            steps:      STEPS,
            tail_steps: TAIL_STEPS,
            tail_ms:    TAIL_MS,
            watch:      None,
         },
         Self::Up => Pace {
            rows:       UP_STEP_ROWS,
            ms:         UP_STEP_MS,
            steps:      UP_STEPS,
            tail_steps: UP_TAIL_STEPS,
            tail_ms:    UP_TAIL_MS,
            watch:      Some(Watch {
               still_ms:    UP_STILL_MS,
               still_steps: UP_STILL_STEPS,
               max_ms:      UP_MAX_MS,
            }),
         },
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
