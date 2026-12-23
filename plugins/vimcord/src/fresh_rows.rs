//! Whether the rows on screen are the open channel's yet (task B182). Discord
//! names the new channel as open before the list draws it, so for a frame or
//! more the rows on screen are still the last channel's. A k then took a row
//! of the last channel, or held on to the cursor's message from there, and
//! ended on a message with no row on screen. A channel opened before can
//! first draw where it was left and then jump to its newest message, so the
//! new rows count once they hold still for [`STILL_MS`].

/// How long a channel that just opened must draw the same rows before they
/// count as its rows, in milliseconds.
pub const STILL_MS: u64 = 120;

/// How long after a channel opened rows that were all on screen before
/// still count as the last channel's, in milliseconds. A thread's first row
/// is the message it was started from, in its parent channel too: a thread
/// of that one row would never count as drawn.
pub const OLD_MS: u64 = 1000;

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
}

impl Seen {
   pub const fn new() -> Self {
      Self { channel: None, rows: Vec::new(), looked: false, first: None, opened: None }
   }

   /// The rows `drawn` at `now`, in milliseconds, with `channel` open, which
   /// the host names. A channel that opened is drawn once its rows are not
   /// all rows seen before it (the host keeps the last frame's rows until a
   /// frame of others), or [`OLD_MS`] went by, and stayed the same for
   /// [`STILL_MS`].
   pub fn look(&mut self, channel: Option<u64>, drawn: &[u64], now: u64) -> Fresh {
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
      let since = match self.opened {
         Some((opened, since)) if opened == channel => since,
         _ => {
            self.opened = Some((channel, now));
            now
         },
      };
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
}
