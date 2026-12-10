//! Held `j` and `k` in the channels pane (task B73): every press, key
//! repeats included, opens a channel at once; nothing waits, so nothing opens
//! after the key is let go.

use crate::{
   channel_open::Open,
   keymap::{
      Key,
      Mode,
      Pane,
      Press,
      step_at,
   },
};

/// When the opens of `key` went, and which way: a press at each of `presses`
/// (in milliseconds) in the channels pane in NORMAL, each sending what the
/// keymap gives it at once, as the plugin's press loop does, checked every
/// millisecond until `until`.
fn opens(key: Key, presses: &[u64], until: u64) -> Vec<(u64, Open)> {
   let mut sent = Vec::new();
   for now in 0..=until {
      if !presses.contains(&now) {
         continue;
      }
      let step = step_at(Pane::Channels, Mode::Normal, None, false, false, None, key);
      sent.extend(step.sends.iter().filter_map(Open::of).map(|open| (now, open)));
   }
   sent
}

/// A key held from 0 for `held` ms, repeating after 250 ms at `every` ms, as
/// Omarchy sets it (40 a second).
fn held(held: u64, every: u64) -> Vec<u64> {
   std::iter::once(0).chain((250..=held).step_by(every as usize)).collect()
}

#[test]
fn a_press_every_25_ms_opens_a_channel_each_time_and_none_after_release() {
   // Before B73 an open within 250 ms of the last waited: of these 72
   // presses 10 opened a channel, 250 ms apart, and one went at 2250 ms,
   // after the key was let go.
   let presses = held(2000, 25);
   assert_eq!(presses.len(), 72);
   let sent = opens(Key::J, &presses, 4000);
   let at: Vec<u64> = sent.iter().map(|(at, _)| *at).collect();
   assert_eq!(at, presses, "one open per press, at the press");
   assert!(sent.iter().all(|(_, open)| *open == Open::Next));
}

#[test]
fn a_held_k_opens_the_previous_channel_each_time() {
   let presses = held(1000, 25);
   let sent = opens(Key::K, &presses, 3000);
   assert_eq!(sent.len(), presses.len());
   assert!(sent.iter().all(|(_, open)| *open == Open::Previous));
   assert!(sent.iter().all(|(at, _)| *at <= 1000), "an open after release: {sent:?}");
}

#[test]
fn two_quick_taps_open_two_channels_at_once() {
   let sent = opens(Key::J, &[0, 100], 1000);
   assert_eq!(sent, vec![(0, Open::Next), (100, Open::Next)]);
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
