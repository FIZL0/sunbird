//! How many messages a j or k moves the message cursor (task B94): one per
//! press, but a held key speeds up after its first few repeats, the way a
//! held key in Vim keeps up with the key repeat.
//!
//! One message per repeat felt slow: at the edge of the screen a repeat that
//! comes before the list has drawn the next rows is dropped, not queued
//! (task B72), so a held k moved 49 to 62 messages for about 71 repeats in
//! 2 s. Now presses that come close together, the same way, are a held key:
//! the first [`SLOW_PRESSES`] still move one message each, so a tap, and a
//! quick burst of taps, still move exactly one message per press; then two
//! per press, and [`TOP_SPEED`] after [`FAST_PRESSES`]. The list scrolls a
//! bigger nudge to match ([`crate::cursor`]).

/// Presses at most this many milliseconds apart, the same way, are one held
/// key: key repeats come 20 to 50 ms apart (40 a second is 25 ms), and taps
/// by hand come 100 ms or more apart.
pub const REPEAT_GAP_MS: u64 = 80;

/// Presses of a held key that move one message each, the first press
/// included: vimcord-check's quick bursts of 10 taps stay one message per
/// press. At 40 repeats a second after 250 ms, the 10th comes about 0.5 s
/// into the hold.
pub const SLOW_PRESSES: u32 = 10;

/// Presses of a held key that move at most two messages each; the ones after
/// move [`TOP_SPEED`].
pub const FAST_PRESSES: u32 = 20;

/// Messages each press moves once a held key is up to speed: more rows
/// than that per repeat would outrun a list of a few tall rows.
pub const TOP_SPEED: usize = 3;

/// The presses of j or k so far: when the last came, which way, and how
/// many came in a row as one held key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold {
   /// When the last press came, in milliseconds, and whether it went down.
   last:    Option<(u64, bool)>,
   /// Presses in a row of the held key, the first included.
   presses: u32,
}

impl Hold {
   /// No presses yet.
   pub const fn new() -> Self {
      Self { last: None, presses: 0 }
   }

   /// Takes a press at `at` milliseconds, down (`j`) or up (`k`): how many
   /// messages it moves the cursor.
   pub fn press(&mut self, at: u64, down: bool) -> usize {
      let repeat = matches!(
         self.last,
         Some((last, was_down)) if was_down == down && at.saturating_sub(last) <= REPEAT_GAP_MS
      );
      self.presses = if repeat { self.presses.saturating_add(1) } else { 1 };
      self.last = Some((at, down));
      self.speed()
   }

   /// Whether the last press repeats the one before: a held key, which no
   /// `u` or `d` can come between (task B105).
   pub const fn repeating(self) -> bool {
      self.presses > 1
   }

   /// How many messages the last press moves.
   pub const fn speed(self) -> usize {
      if self.presses <= SLOW_PRESSES {
         1
      } else if self.presses <= FAST_PRESSES {
         2
      } else {
         TOP_SPEED
      }
   }
}
