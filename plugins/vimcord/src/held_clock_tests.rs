//! Host tests for [`crate::held_clock`] (task B189).

use crate::held_clock::{
   HeldClock,
   STEP_MS,
};

#[test]
fn it_goes_with_the_systems_clock_between_taps() {
   let mut clock = HeldClock::new();
   let from = clock.step(1_000, false);
   assert_eq!(clock.step(1_560, false) - from, 560);
}

#[test]
fn it_stands_still_while_a_held_keys_discord_does() {
   let mut clock = HeldClock::new();
   let from = clock.step(1_000, false);
   assert_eq!(clock.step(1_025, true) - from, 25, "a repeat in time");
   // 700 ms with no repeat and no look: Discord did not run.
   assert_eq!(clock.step(1_725, true) - from, 25 + STEP_MS);
   assert_eq!(clock.step(1_733, true) - from, 33 + STEP_MS);
}
