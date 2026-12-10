//! Held `j` and `k` in the channels pane (task B65). Each press opens the
//! next or previous channel, and Discord draws each channel it opens. When
//! that takes longer than the key repeats, sent keys pile up and channels go
//! on opening after the key is let go. So at most [`MAX_WAITING`] opens wait
//! to draw at once (the chat list still shows what it showed when they
//! went); a press past them sends nothing, and the opens keep Discord's
//! pace.

/// How many opens may wait to draw at once. Fewer slow a held key where
/// Discord keeps up, as the chat list draws a few frames after each open
/// (one let 11 channels open in 2 s where 23 did before, two 13); more
/// would let more channels open after the key is let go.
pub const MAX_WAITING: u8 = 3;

/// How long the opens may take to draw before the next press sends anyway:
/// at the end of the list, or between two empty channels, the chat list
/// never changes.
pub const OPEN_WAIT_MS: u64 = 600;

/// The opens waiting to draw: what the chat list showed (its newest message
/// drawn) when the first went, when the last went, and how many.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenGate {
   shown:   Option<u64>,
   last:    u64,
   waiting: u8,
}

impl OpenGate {
   pub const fn new() -> Self {
      Self {
         shown:   None,
         last:    0,
         waiting: 0,
      }
   }

   /// Whether an open may go now, with `shown` the newest message the chat
   /// list drew last and `now` in milliseconds; when it may, it counts as
   /// waiting. A change of `shown` is one open drawn (the chat list may
   /// draw two at once, which only holds the next press back once more),
   /// and the opens waiting are given up on [`OPEN_WAIT_MS`] after the last
   /// went.
   pub fn admit(&mut self, shown: Option<u64>, now: u64) -> bool {
      if now.saturating_sub(self.last) >= OPEN_WAIT_MS {
         self.waiting = 0;
      } else if shown != self.shown {
         self.waiting = self.waiting.saturating_sub(1);
      }
      self.shown = shown;
      if self.waiting >= MAX_WAITING {
         return false;
      }
      self.waiting += 1;
      self.last = now;
      true
   }
}

/// Whether `press` opens the next or previous channel (Phoenix's
/// `CHANNEL_NEXT` / `_PREV`, Alt+Down/Up), which [`OpenGate`] paces.
pub fn opens_channel(press: &crate::keymap::Press) -> bool {
   matches!(press.key, "Down" | "Up") && press.alt && !press.ctrl && !press.shift
}
