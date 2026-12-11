//! Held `j` and `k` in the channels pane (task B73): every press, key
//! repeats included, opens a channel at once; nothing waits, so nothing opens
//! after the key is let go. Task B86 sends an open only once the last one
//! changed the channel ([`Pacer`]).

use crate::{
   channel_open::{
      GIVE_UP_MS,
      Open,
      Pacer,
      Sent,
   },
   keymap::{
      Key,
      Mode,
      Pane,
      Press,
      step_at,
   },
};

/// When the opens of `key` went, and which way: a press at each of `presses`
/// (in milliseconds) in the channels pane in NORMAL, each giving the open the
/// keymap gives it at once, checked every millisecond until `until`. The
/// plugin's press loop then sends it only when the [`Pacer`] lets it.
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

/// A held key's presses through a [`Pacer`] against a Discord that takes an
/// open only while it is not opening one, and changes the channel `load` ms
/// after it took it (task R37: about 240 ms). What was sent, and how many
/// rows the channel moved.
fn paced(presses: &[u64], load: u64, until: u64) -> (Vec<(u64, Sent)>, u64) {
   let mut pacer = Pacer::new();
   let mut channel = 0_u64;
   let mut lands: Option<u64> = None;
   let mut sent = Vec::new();
   for now in 0..=until {
      if lands == Some(now) {
         channel += 1;
         lands = None;
      }
      if !presses.contains(&now) {
         continue;
      }
      if let Some(why) = pacer.press(now, Some(channel)) {
         sent.push((now, why));
         if lands.is_none() {
            lands = Some(now + load);
         }
      }
   }
   (sent, channel)
}

#[test]
fn a_held_j_sends_the_next_open_once_the_channel_changed() {
   // Before B86 all 72 presses of a 2 s hold went, and Discord moved the
   // channel about 3 rows. Paced, each open moves it a row.
   let presses = held(2000, 25);
   let (sent, moved) = paced(&presses, 240, 4000);
   assert!(sent.len() >= 7, "too few opens: {sent:?}");
   assert_eq!(moved, sent.len() as u64, "an open that moved nothing: {sent:?}");
   assert!(sent.iter().all(|(_, why)| *why == Sent::Moved), "{sent:?}");
   assert!(sent.iter().all(|(at, _)| presses.contains(at)), "an open at no press: {sent:?}");
   assert!(sent.iter().all(|(at, _)| *at <= 2000), "an open after release: {sent:?}");
}

#[test]
fn an_open_that_changes_nothing_gives_up_after_its_time() {
   // The channel never changes (the end of the list): a press every 25 ms
   // sends one open per GIVE_UP_MS.
   let mut pacer = Pacer::new();
   let sent: Vec<(u64, Sent)> = held(2000, 25)
      .into_iter()
      .filter_map(|at| pacer.press(at, Some(7)).map(|why| (at, why)))
      .collect();
   assert_eq!(sent.first(), Some(&(0, Sent::Moved)));
   assert!(sent[1..].iter().all(|(_, why)| *why == Sent::GaveUp), "{sent:?}");
   for pair in sent.windows(2) {
      assert!(pair[1].0 - pair[0].0 >= GIVE_UP_MS, "{sent:?}");
   }
   assert_eq!(pacer.since_last(2100), Some(2100 - sent.last().unwrap().0));
}

#[test]
fn a_tap_after_the_channel_changed_opens_at_once() {
   let mut pacer = Pacer::new();
   assert_eq!(pacer.press(0, Some(1)), Some(Sent::Moved));
   // A second tap before Discord changed the channel waits.
   assert_eq!(pacer.press(100, Some(1)), None);
   assert_eq!(pacer.press(300, Some(2)), Some(Sent::Moved));
   // A channel the person opened another way counts as a change too.
   assert_eq!(pacer.press(310, Some(9)), Some(Sent::Moved));
}
