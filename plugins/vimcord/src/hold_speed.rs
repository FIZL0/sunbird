//! How many messages a j or k moves the message cursor (task B94): one per
//! press, but a held key speeds up after its first few repeats, the way a
//! held key in Vim keeps up with the key repeat.
//!
//! One message per repeat felt slow: at the edge of the screen a repeat that
//! comes before the list has drawn the next rows is dropped, not queued
//! (task B72), so a held k moved 49 to 62 messages for about 71 repeats in
//! 2 s. Now the first [`SLOW_PRESSES`] of a held key still move one message
//! each; then two per repeat, and [`TOP_SPEED`] after [`FAST_PRESSES`]. The
//! list scrolls a bigger nudge to match ([`crate::cursor`]).
//!
//! The host says which presses are key repeats. Telling them by the time
//! between them took a held key for one let go on a busy machine, where
//! repeats come 100 to 400 ms apart, and it started over at one message a
//! press (task B189). Taps, however quick, move one message each.

/// A held key's repeats come at least this often, in milliseconds: 25 a
/// second, the slowest usual setting. On a busy machine half of them never
/// come, so one that comes later also counts for those due before it (task
/// B189).
pub const REPEAT_MS: u64 = 40;

/// The most repeats one that comes late counts for, itself included: after a
/// long stall the cursor goes on from where it was, not a page away.
pub const MOST_CAUGHT_UP: u32 = 4;

/// Presses of a held key that move one message each, the first press
/// included. At 40 repeats a second after 250 ms, the 10th comes about 0.5 s
/// into the hold.
pub const SLOW_PRESSES: u32 = 10;

/// Presses of a held key that move two messages each at most; the ones after
/// move [`TOP_SPEED`].
pub const FAST_PRESSES: u32 = 20;

/// Messages each repeat moves once a held key is up to speed: more rows
/// than that per repeat would outrun a list of a few tall rows.
pub const TOP_SPEED: usize = 3;

/// The j or k that is held, or was tapped last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold {
   /// Whether it goes down; None before any press.
   down:    Option<bool>,
   /// When its last repeat came, in milliseconds.
   last:    Option<u64>,
   /// Presses so far, the first and those a late one counted for included.
   presses: u32,
}

impl Hold {
   /// No presses yet.
   pub const fn new() -> Self {
      Self { down: None, last: None, presses: 0 }
   }

   /// Takes a press at `at` milliseconds, down (`j`) or up (`k`), a key
   /// repeat or not: how many messages it moves the cursor.
   pub fn press(&mut self, at: u64, down: bool, repeat: bool) -> usize {
      if !repeat || self.down != Some(down) {
         *self = Self { down: Some(down), last: None, presses: 1 };
         return 1;
      }
      // The first repeat comes after the system's delay: it is not late.
      let gap = self.last.map_or(0, |last| at.saturating_sub(last));
      let counts = u32::try_from(gap / REPEAT_MS).unwrap_or(u32::MAX).clamp(1, MOST_CAUGHT_UP);
      self.last = Some(at);
      self.presses = self.presses.saturating_add(counts);
      (0..counts).map(|back| Self::speed_at(self.presses - back)).sum()
   }

   /// Whether the last press was a repeat: a held key, which no `u` or `d`
   /// can come between (task B105).
   pub const fn repeating(self) -> bool {
      self.last.is_some()
   }

   /// How many messages press number `press` of a held key moves.
   const fn speed_at(press: u32) -> usize {
      if press <= SLOW_PRESSES {
         1
      } else if press <= FAST_PRESSES {
         2
      } else {
         TOP_SPEED
      }
   }
}
