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

/// A press at most this many milliseconds after a held key's last repeat,
/// the same way, is a repeat that came late: under load Discord handles
/// repeats late and in bunches, 100 to 130 ms apart, and starting the held
/// key over at one message a press then lost it the speed it had (task
/// B101). It keeps the presses counted so far without adding to them, so
/// taps by hand, which never start a held key, never speed up. A press
/// later than this after letting go starts over. With Discord on two busy
/// cores a repeat came 206 ms late, and the held k went back to one message
/// a press for its next ten (task B101a).
pub const LATE_REPEAT_MS: u64 = 250;

/// Presses of a held key that move one message each, the first press
/// included: vimcord-check's quick bursts of 10 taps stay one message per
/// press. At 40 repeats a second after 250 ms, the 10th comes about 0.5 s
/// into the hold.
pub const SLOW_PRESSES: u32 = 10;

/// Presses of a held key that move at most two messages each; the ones after
/// move [`TOP_SPEED`].
pub const FAST_PRESSES: u32 = 20;

/// Milliseconds into a held key, from the first press of its run, after
/// which a press past [`SLOW_PRESSES`] moves [`TOP_SPEED`] even before
/// [`FAST_PRESSES`]: at 40 repeats a second the one after them comes 500 ms
/// after the first repeat (the run starts there, after the repeat delay),
/// so there nothing changes. Under load Discord handles only about 20
/// repeats a second, and counting presses alone took a held k 1.3 s to
/// reach its top speed (task B101a).
pub const FAST_MS: u64 = 500;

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
   /// Milliseconds from the held key's first press to its last.
   held:    u64,
}

impl Hold {
   /// No presses yet.
   pub const fn new() -> Self {
      Self { last: None, presses: 0, held: 0 }
   }

   /// Takes a press at `at` milliseconds, down (`j`) or up (`k`): how many
   /// messages it moves the cursor.
   pub fn press(&mut self, at: u64, down: bool) -> usize {
      let gap = match self.last {
         Some((last, was_down)) if was_down == down => Some(at.saturating_sub(last)),
         _ => None,
      };
      (self.presses, self.held) = match gap {
         Some(gap) if gap <= REPEAT_GAP_MS => {
            (self.presses.saturating_add(1), self.held.saturating_add(gap))
         },
         Some(gap) if gap <= LATE_REPEAT_MS && self.presses > 1 => {
            (self.presses, self.held.saturating_add(gap))
         },
         _ => (1, 0),
      };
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
      } else if self.presses <= FAST_PRESSES && self.held < FAST_MS {
         2
      } else {
         TOP_SPEED
      }
   }
}
