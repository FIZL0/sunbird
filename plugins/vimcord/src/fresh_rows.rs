//! Whether the rows on screen are the open channel's yet (task B182). Discord
//! names the new channel as open before the list draws it, so for a frame or
//! more the rows on screen are still the last channel's. A k then took a row
//! of the last channel, or held on to the cursor's message from there, and
//! ended on a message with no row on screen. A channel opened before can
//! first draw where it was left and then jump to its newest message, so the
//! new rows count once they hold still for [`STILL_MS`].
//!
//! The rows last looked at are not always the last channel's: a DM opened
//! with the mouse, with no j or k in it, was never looked at. Its rows then
//! passed for the next channel's, and a channel never opened before draws
//! late enough for them to hold still (task B183). So a row whose message
//! says it is another channel's does not count, whatever was seen before.

/// How long a channel that just opened must draw the same rows before they
/// count as its rows, in milliseconds.
pub const STILL_MS: u64 = 120;

/// How long after a channel opened rows that were all on screen before
/// still count as the last channel's, in milliseconds. A thread's first row
/// is the message it was started from, in its parent channel too: a thread
/// of that one row would never count as drawn.
pub const OLD_MS: u64 = 1000;

/// How long after a look first found only another channel's messages they
/// count after all, in milliseconds: far past any load, so j and k still
/// work where Discord shows another channel than the one it names open.
pub const FOREIGN_MS: u64 = 10_000;

/// A longer time than this between two such looks, in milliseconds, starts
/// [`FOREIGN_MS`] over: the channel may have been left and opened again
/// meanwhile. A waiting key looks every few milliseconds.
const AWAY_MS: u64 = 1000;

/// What the rows on screen are, after [`Seen::look`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fresh {
   /// The channel the rows were last seen in: they are its rows.
   Same,
   /// Another channel opened and the list has not drawn it yet, or not
   /// still: the rows are the last channel's, none, or about to move.
   Stale,
   /// Another channel opened and the list drew it.
   New,
}

/// The channel the rows on screen were last seen in, and those rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
   channel: Option<u64>,
   rows:    Vec<u64>,
   /// Whether a look was taken yet: the first rows are the open channel's.
   looked:  bool,
   /// The new channel's rows seen first, and when, while they hold still.
   first:   Option<(Vec<u64>, u64)>,
   /// The channel that opened, and when it was first looked at.
   opened:  Option<(Option<u64>, u64)>,
   /// The open channel for which another channel's messages count, after
   /// [`FOREIGN_MS`].
   foreign: Option<u64>,
   /// When only another channel's messages were last found.
   strange: u64,
}

impl Seen {
   pub const fn new() -> Self {
      Self { channel: None, rows: Vec::new(), looked: false, first: None, opened: None, foreign: None, strange: 0 }
   }

   /// The rows `drawn` at `now`, in milliseconds, with `channel` open, which
   /// the host names. A channel that opened is drawn once its rows are not
   /// all rows seen before it (the host keeps the last frame's rows until a
   /// frame of others), or [`OLD_MS`] went by, and stayed the same for
   /// [`STILL_MS`]. `home` tells the channel of a row's message, where
   /// known: rows of another channel only are stale for [`FOREIGN_MS`].
   pub fn look(
      &mut self,
      channel: Option<u64>,
      drawn: &[u64],
      now: u64,
      home: impl Fn(u64) -> Option<u64>,
   ) -> Fresh {
      if self.foreign != channel {
         self.foreign = None;
      }
      if self.foreign.is_none() && elsewhere(channel, drawn, home) {
         if now.saturating_sub(self.strange) > AWAY_MS {
            self.opened = None;
         }
         self.strange = now;
         let since = self.opened_at(channel, now);
         if now.saturating_sub(since) < FOREIGN_MS {
            self.first = None;
            return Fresh::Stale;
         }
         self.foreign = channel;
      }
      if !self.looked || channel == self.channel {
         self.looked = true;
         self.channel = channel;
         self.first = None;
         self.opened = None;
         if !drawn.is_empty() {
            drawn.clone_into(&mut self.rows);
         }
         return Fresh::Same;
      }
      let since = self.opened_at(channel, now);
      let old = drawn.iter().all(|row| self.rows.contains(row));
      if drawn.is_empty() || (old && now.saturating_sub(since) < OLD_MS) {
         self.first = None;
         return Fresh::Stale;
      }
      match &self.first {
         Some((rows, since)) if rows == drawn => {
            if now.saturating_sub(*since) < STILL_MS {
               return Fresh::Stale;
            }
         },
         _ => {
            self.first = Some((drawn.to_vec(), now));
            return Fresh::Stale;
         },
      }
      self.channel = channel;
      self.first = None;
      self.opened = None;
      drawn.clone_into(&mut self.rows);
      Fresh::New
   }

   /// When `channel` was first looked at since it opened: `now` when this is
   /// that look.
   fn opened_at(&mut self, channel: Option<u64>, now: u64) -> u64 {
      match self.opened {
         Some((opened, since)) if opened == channel => since,
         _ => {
            self.opened = Some((channel, now));
            now
         },
      }
   }
}

/// Whether the rows `drawn` are another channel's than `channel`: a row's
/// message is from another one and none is from it. The message a thread was
/// started from has the thread's id and is its parent channel's: alone, it
/// tells nothing.
fn elsewhere(channel: Option<u64>, drawn: &[u64], home: impl Fn(u64) -> Option<u64>) -> bool {
   let Some(channel) = channel else {
      return false;
   };
   let mut other = false;
   for &row in drawn {
      match home(row) {
         Some(home) if home == channel => return false,
         Some(_) if row != channel => other = true,
         _ => {},
      }
   }
   other
}
