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
//! with longer waits still ([`UP_TAIL_STEPS`]). Where the runtime can wheel
//! the list, `g` `g` walks no Ups: it wheels the list to its top and rings
//! the first row there, by its key where that is known ([`UP_WHEEL_STEPS`],
//! task B115), else by entering the list anew ([`first_row`], task B185).
//! vimcord cannot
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

/// Milliseconds between `g` `g`'s reads of the ring's row while it waits for
/// a batch to move the ring (task B107).
///
/// At a load of 85 to 95 on 16 cores Discord drew a frame every 300 to 580
/// ms, so batches 200 ms apart came two to a frame: the walk of 12.6 s ended
/// short of Friends in 2 of 3 runs (T78), and in 3 of 3 runs that reached
/// it here Discord panicked in the walk ("attempted to dereference an
/// ArenaRef after its Arena was cleared", the panic paced Ups made in task
/// B85). Where `ringed-row` reads the ring, `g` `g` sends a batch only after
/// the one before moved the ring, and Discord had as long again to draw the
/// rows above it.
pub const UP_POLL_MS: u32 = 50;

/// Milliseconds `g` `g` waits for a batch to move the ring before it counts
/// the batch as one that moved nothing: the ring is on Friends, or Discord
/// dropped the Ups. Under load a batch moved it within a frame of 300 to
/// 580 ms.
pub const UP_STILL_MS: u32 = 1_000;

/// Batches in a row that moved nothing, after the ring moved in this walk,
/// for `g` `g` to end: the ring is on Friends. Three, so that two batches
/// a busy Discord dropped in a row do not end it short.
pub const UP_STILL_BATCHES: u32 = 3;

/// Batches in a row that moved nothing, when the ring has not moved in this
/// walk, for `g` `g` to end: it began on Friends. More than
/// [`UP_STILL_BATCHES`], as a busy Discord may drop the first batches.
pub const UP_IDLE_BATCHES: u32 = 5;

/// Shortest wait after a batch moved the ring, before the next: the batches'
/// wait that never made Discord panic at load 23-37 (task B85).
pub const UP_SETTLE_MS: u32 = UP_STEP_MS;

/// Longest wait after a batch moved the ring: the wait is as long as the
/// ring took to move, up to this.
pub const UP_SETTLE_MAX_MS: u32 = 1_000;

/// Milliseconds into `g` `g`'s walk after which it sends no more batches,
/// whatever the ring does (task B107). vimcord-check's step takes about 5 to
/// 7 s under load before its 15 s wait for the walk's end starts, so 15 s
/// leaves it more than 5 s.
pub const UP_MAX_MS: u32 = 15_000;

/// `g` `g`'s pace on the ring's row.
pub const UP_WATCH: Watch = Watch {
   poll_ms:       UP_POLL_MS,
   still_ms:      UP_STILL_MS,
   still_batches: UP_STILL_BATCHES,
   idle_batches:  UP_IDLE_BATCHES,
   settle_ms:     UP_SETTLE_MS,
   settle_max_ms: UP_SETTLE_MAX_MS,
   max_ms:        UP_MAX_MS,
};

/// Wait after a batch of `G`'s moved the ring, before the next, whatever
/// the move took: [`STEP_MS`], as `G`'s fast steps (task B116). The frame
/// that moved the ring scrolled the rows below it into view, so the next
/// batch can go on. `G`'s Downs never made Discord panic (task B85), so it
/// needs none of `g` `g`'s longer waits: at load 85 to 95 a batch moved the
/// ring only a few rows, 30 to 40 batches walked the DM list, and with
/// `g` `g`'s wait (as long again as the move took) the walk used up its 15 s.
pub const DOWN_SETTLE_MS: u32 = STEP_MS;

/// `G`'s pace on the ring's row (task B116): `g` `g`'s, with its short
/// [`DOWN_SETTLE_MS`]. Each batch is one of `G`'s steps of [`STEP_ROWS`]
/// Downs.
///
/// At a load of 85 to 95 on 16 cores Discord drew a frame every 150 to 870
/// ms, so `G`'s fixed 100 steps (5.8 s) gave it too few frames: the walk
/// ended a whole screen short of the last DM (B107, and B116's run on
/// main). Paced on the ring, each batch goes once the last one moved it, so
/// the walk takes as many frames as the list needs, and ends once the ring
/// stays on the last DM.
pub const DOWN_WATCH: Watch = Watch {
   poll_ms:       UP_POLL_MS,
   still_ms:      UP_STILL_MS,
   still_batches: UP_STILL_BATCHES,
   idle_batches:  UP_IDLE_BATCHES,
   settle_ms:     DOWN_SETTLE_MS,
   settle_max_ms: DOWN_SETTLE_MS,
   max_ms:        UP_MAX_MS,
};

/// How `g` `g` and `G` pace their batches on the ring's row (tasks B107 and
/// B116), where `ringed-row` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Watch {
   /// Milliseconds between reads of the ring's row.
   pub poll_ms:      u32,
   /// Milliseconds a batch has to move the ring.
   pub still_ms:     u32,
   /// Batches in a row that moved nothing, after a move, to end.
   pub still_batches: u32,
   /// Batches in a row that moved nothing, with no move yet, to end.
   pub idle_batches: u32,
   /// Shortest wait after a batch moved the ring.
   pub settle_ms:    u32,
   /// Longest wait after a batch moved the ring.
   pub settle_max_ms: u32,
   /// Milliseconds into the walk after which it ends.
   pub max_ms:       u32,
}

/// Why a walk ended, for its log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkEnd {
   /// It sent all its steps (a walk that cannot read the ring).
   Steps,
   /// Batches in a row moved the ring no further: it is on the list's end.
   Still,
   /// Its time ran out.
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

/// What a walk paced on the ring does next ([`RingWalk::next`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
   /// Send the next batch now.
   Send,
   /// Wait this many milliseconds, then ask again.
   Wait(u32),
   /// The walk is over.
   End(WalkEnd),
}

/// A walk paced on the ring's row (task B107): after each batch it reads the
/// ring until the batch moved it, waits as long again (between
/// [`Watch::settle_ms`] and [`Watch::settle_max_ms`]) for Discord to draw
/// the rows above, and sends the next. Batches that move nothing in
/// [`Watch::still_ms`] end it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingWalk {
   watch:     Watch,
   /// The row the ring was on when the last batch went.
   before:    u64,
   /// Milliseconds into the walk the last batch went.
   sent_at:   u32,
   /// Whether the last batch moved the ring and its wait after was asked.
   settled:   bool,
   /// Batches in a row that moved nothing.
   unmoved:   u32,
   /// Batches that moved the ring.
   pub moves: u32,
   /// Batches sent.
   pub batches: u32,
   /// Reads of the ring that failed.
   pub misses: u32,
   /// The longest a batch took to move the ring, in ms.
   pub slowest: u32,
}

impl RingWalk {
   /// A walk from the row `ring` (as `ringed-row` read it before the first
   /// batch).
   pub const fn new(watch: Watch, ring: u64) -> Self {
      Self {
         watch,
         before: ring,
         sent_at: 0,
         settled: false,
         unmoved: 0,
         moves: 0,
         batches: 0,
         misses: 0,
         slowest: 0,
      }
   }

   /// Notes that a batch went `at` ms into the walk, from the row the last
   /// read saw.
   pub const fn sent(&mut self, at: u32) {
      self.sent_at = at;
      self.settled = false;
      self.batches += 1;
   }

   /// What to do `at` ms into the walk, with the ring on row `ring` (`None`
   /// when `ringed-row` failed), after [`RingWalk::sent`].
   pub fn next(&mut self, ring: Option<u64>, at: u32) -> Next {
      if at >= self.watch.max_ms {
         return Next::End(WalkEnd::Time);
      }
      if self.settled {
         // The ring may have moved on during the wait, as Discord handled
         // the rest of the batch: the next batch's move counts from here.
         if let Some(ring) = ring {
            self.before = ring;
         }
         return Next::Send;
      }
      let waited = at.saturating_sub(self.sent_at);
      match ring {
         Some(ring) if ring != self.before => {
            self.before = ring;
            self.moves += 1;
            self.unmoved = 0;
            self.slowest = self.slowest.max(waited);
            self.settled = true;
            let settle = if waited > self.watch.settle_ms { waited } else { self.watch.settle_ms };
            Next::Wait(if settle < self.watch.settle_max_ms { settle } else { self.watch.settle_max_ms })
         },
         _ => {
            if ring.is_none() {
               self.misses += 1;
            }
            if waited < self.watch.still_ms {
               return Next::Wait(self.watch.poll_ms);
            }
            // A batch whose last read failed is not known to have moved
            // nothing: the next goes, and only the time ends the walk.
            if ring.is_none() {
               return Next::Send;
            }
            self.unmoved += 1;
            let enough = if self.moves > 0 { self.watch.still_batches } else { self.watch.idle_batches };
            if self.unmoved >= enough { Next::End(WalkEnd::Still) } else { Next::Send }
         },
      }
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
   /// How the walk paces its batches on the ring's row (tasks B107 and
   /// B116), where `ringed-row` reads it; `None`, or a ring it cannot read,
   /// walks the steps above.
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
   /// ([`UP_STEP_ROWS`]), then batches with longer waits ([`UP_TAIL_STEPS`]);
   /// where the ring's row can be read, both pace their batches on it
   /// instead ([`DOWN_WATCH`], [`UP_WATCH`], [`RingWalk`]).
   pub const fn pace(self) -> Pace {
      match self {
         Self::Down => Pace {
            rows:       STEP_ROWS,
            ms:         STEP_MS,
            steps:      STEPS,
            tail_steps: TAIL_STEPS,
            tail_ms:    TAIL_MS,
            watch:      Some(DOWN_WATCH),
         },
         Self::Up => Pace {
            rows:       UP_STEP_ROWS,
            ms:         UP_STEP_MS,
            steps:      UP_STEPS,
            tail_steps: UP_TAIL_STEPS,
            tail_ms:    UP_TAIL_MS,
            watch:      Some(UP_WATCH),
         },
      }
   }
}

/// One step of `g` `g` by the wheel ([`UP_WHEEL_STEPS`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelStep {
   /// Send this key to Discord.
   Key(&'static str),
   /// Put the ring on the list's first row by its key (`ring-row`).
   RingFirst,
}

/// What `g` `g` does after asking the runtime's `scroll-at` to wheel the
/// list to its top (task B115), each step with the milliseconds into the
/// walk it goes at.
///
/// Ups made Discord panic ("attempted to dereference an ArenaRef after its
/// Arena was cleared") whenever their batch ended with the ring on a row
/// above the view: on this account the pinned DM at the DM list's top,
/// every walk from the bottom since 2026-12-15 (B115), and Discord alone,
/// with no Sunbird hook, on batched Ups (R79). The wheel scrolls the whole
/// list with no ring on the way.
///
/// The wheel runs on Discord's next input, the Home. After it, the row
/// Discord keeps the ring on (the last DM, after `G`) is out of view, and
/// Home, Down and Up all went to it: nothing showed a ring, and Ctrl-d after
/// moved nothing. So once Discord has drawn the list at its top
/// ([`UP_WHEEL_DRAWN_MS`]) the ring goes to the first row by its key, and a
/// Down and an Up draw it there: both ring rows in view. The second Up moves
/// nothing from the first row; from any other it leaves the row whose key
/// was learned, which tells that the key is no longer the first row's (task
/// B185).
pub const UP_WHEEL_STEPS: [(u32, WheelStep); 5] = [
   (0, WheelStep::Key("Home")),
   (UP_WHEEL_DRAWN_MS, WheelStep::RingFirst),
   (1_200, WheelStep::Key("Down")),
   (1_400, WheelStep::Key("Up")),
   (1_600, WheelStep::Key("Up")),
];

/// Milliseconds after the Home by which Discord has drawn the list at its
/// top: a frame took up to 930 ms at a load of 37 on 16 cores.
pub const UP_WHEEL_DRAWN_MS: u32 = 1_000;

/// Milliseconds after the Shift+Tab that takes Discord's focus off the row
/// the wheel scrolled out of view, before the focus jump back into the list
/// (task B185). Discord's jump fails from a row it does not draw.
pub const UP_LEAVE_MS: u32 = 200;

/// Milliseconds after its last step that `g` `g` by the wheel reads the
/// ring, to tell whether it is on the first row.
pub const UP_WHEEL_READ_MS: u32 = 400;

/// Whether `walk` goes by the wheel ([`UP_WHEEL_STEPS`]) where `scroll-at`
/// works and the list's first row is known, rather than by batches of its
/// key: only `g` `g`. `G`'s Downs never made Discord panic.
pub const fn by_wheel(walk: Walk) -> bool {
   matches!(walk, Walk::Up)
}

/// The first row's key, when the ring's keys read after enough Ups to reach
/// it (`top`), then after a Down (`below`), an Up (`back`) and one more Up
/// (`still`) prove that the ring is on a row of the list with none above it
/// (task B185): the Down left it, the Up came back and the next moved
/// nothing. A focus beside the list (its search button, the pane divider)
/// takes no Down, and a row the Ups stopped short on takes the last Up.
pub fn first_row(
   top: Option<u64>,
   below: Option<u64>,
   back: Option<u64>,
   still: Option<u64>,
) -> Option<u64> {
   top.filter(|_| below.is_some() && below != top && back == top && still == top)
}

/// The key of each channel list's first row, once [`first_row`] proved it,
/// for `g` `g` by the wheel (task B115). Discord hands keys out per start,
/// so this lives as long as the plugin, which starts with Discord, and hands
/// a row a new one at times (Friends got one when `j` opened Nitro, which
/// adds a row to the DM list, task B185): a key that no longer holds the ring
/// is forgotten. A list is told by its server's name, none for the DM list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FirstRows {
   rows: Vec<(Option<String>, u64)>,
}

impl FirstRows {
   /// Notes that `key` is the first row of `list`'s channel list.
   pub fn learn(&mut self, list: Option<String>, key: u64) {
      match self.rows.iter_mut().find(|(seen, _)| *seen == list) {
         Some(row) => row.1 = key,
         None => self.rows.push((list, key)),
      }
   }

   /// The key of `list`'s first row, when known.
   pub fn get(&self, list: Option<&str>) -> Option<u64> {
      self.rows.iter().find(|(seen, _)| seen.as_deref() == list).map(|(_, key)| *key)
   }

   /// Forgets `list`'s first row, whose key did not hold the ring.
   pub fn forget(&mut self, list: Option<&str>) {
      self.rows.retain(|(seen, _)| seen.as_deref() != list);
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
