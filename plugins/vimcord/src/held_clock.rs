//! A clock for the scrolls of a held j or k that stands still while Discord
//! does. A scroll is given some time to draw before the next; on a busy
//! machine Discord can get no processor time for 200 to 700 ms, and by the
//! system's clock that time was up though nothing could have drawn: the
//! scrolls added up and took the cursor's row off screen (task B189).

/// The most one step of a held key counts, in milliseconds: its repeats come
/// at least this often while Discord runs, and its waits look more often.
pub const STEP_MS: u64 = 40;

/// The clock: the system's time at its last step, and its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldClock {
   last: u64,
   ran:  u64,
}

impl HeldClock {
   pub const fn new() -> Self {
      Self { last: 0, ran: 0 }
   }

   /// The clock's time at `now` on the system's, with a key `held` since the
   /// step before or not: only then is a long step one Discord stood still in.
   pub fn step(&mut self, now: u64, held: bool) -> u64 {
      let passed = now.saturating_sub(self.last);
      self.ran += if held { passed.min(STEP_MS) } else { passed };
      self.last = now;
      self.ran
   }
}
