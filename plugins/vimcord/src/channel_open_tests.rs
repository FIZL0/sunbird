//! Held `j` and `k` in the channels pane (task B65a): opens go at most one
//! per [`OPEN_GAP_MS`], so Discord draws each channel while the key is
//! held; a press that comes sooner waits, and only the last one waits.

use crate::{
   channel_open::{
      OPEN_GAP_MS,
      Open,
      OpenGate,
   },
   keymap::Press,
};

/// When the opens of a key went: a press at each of `presses` (in
/// milliseconds), and the open waiting sent once its gap has passed, as the
/// plugin's wait does, checked every millisecond until `until`.
fn opens(presses: &[u64], until: u64) -> Vec<u64> {
   let mut gate = OpenGate::new();
   let mut sent = Vec::new();
   for now in 0..=until {
      if gate.due(now).is_some() {
         sent.push(now);
      }
      if presses.contains(&now) && gate.admit(Open::Next, now).is_ok() {
         sent.push(now);
      }
   }
   sent
}

/// A key held from 0 for `held` ms, repeating after 250 ms at `every` ms, as
/// Omarchy sets it (40 a second).
fn held(held: u64, every: u64) -> Vec<u64> {
   std::iter::once(0).chain((250..=held).step_by(every as usize)).collect()
}

#[test]
fn a_held_j_opens_a_channel_per_gap_while_held_not_all_after_release() {
   // Before B65a each of the 72 presses opened a channel, 25 ms apart, and
   // Discord drew none of them until the key was let go.
   let sent = opens(&held(2000, 25), 4000);
   for pair in sent.windows(2) {
      assert!(pair[1] - pair[0] >= OPEN_GAP_MS, "two opens too close: {pair:?}");
   }
   let while_held = sent.iter().filter(|at| **at <= 2000).count();
   assert!(while_held >= 8, "{while_held} opens while held: it should keep going");
   // At most the one waiting goes after the key is let go.
   let after = sent.iter().filter(|at| **at > 2000).count();
   assert!(after <= 1, "{after} opens after release: {sent:?}");
}

#[test]
fn two_quick_taps_open_two_channels() {
   // The second tap waits for the gap, then goes.
   assert_eq!(opens(&[0, 100], 1000), vec![0, OPEN_GAP_MS]);
}

#[test]
fn taps_slower_than_the_gap_each_open_at_once() {
   assert_eq!(opens(&[0, 300, 600], 1000), vec![0, 300, 600]);
}

#[test]
fn only_the_last_press_waits() {
   let mut gate = OpenGate::new();
   assert_eq!(gate.admit(Open::Next, 0), Ok(()));
   assert_eq!(gate.admit(Open::Next, 50), Err(OPEN_GAP_MS - 50));
   assert_eq!(gate.admit(Open::Previous, 100), Err(OPEN_GAP_MS - 100));
   assert_eq!(gate.due(OPEN_GAP_MS - 1), None);
   assert_eq!(gate.due(OPEN_GAP_MS), Some(Open::Previous));
   assert_eq!(gate.due(OPEN_GAP_MS * 3), None);
}

#[test]
fn another_key_drops_the_open_waiting() {
   let mut gate = OpenGate::new();
   assert_eq!(gate.admit(Open::Next, 0), Ok(()));
   assert!(gate.admit(Open::Next, 10).is_err());
   gate.forget();
   assert_eq!(gate.wait(), None);
   assert_eq!(gate.due(OPEN_GAP_MS), None);
}

#[test]
fn only_alt_down_and_alt_up_are_opens() {
   let press = |key, ctrl, shift, alt| Press {
      key,
      ctrl,
      shift,
      alt,
   };
   assert_eq!(Open::of(&press("Down", false, false, true)), Some(Open::Next));
   assert_eq!(Open::of(&press("Up", false, false, true)), Some(Open::Previous));
   // The ring keys and J's channel jump keys are not.
   assert_eq!(Open::of(&press("Down", false, false, false)), None);
   assert_eq!(Open::of(&press("Down", true, true, true)), None);
   assert_eq!(Open::of(&press("Enter", false, false, false)), None);
   assert_eq!(Open::Next.key(), "Down");
   assert_eq!(Open::Previous.key(), "Up");
}
