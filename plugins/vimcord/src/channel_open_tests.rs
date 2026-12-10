//! Tests of [`crate::channel_open`], run on the host by host-tests.

use crate::{
   channel_open::{
      OPEN_GAP_MS,
      OpenGate,
      opens_channel,
   },
   keymap::{
      Key,
      Mode,
      Pane,
      step_in,
   },
};

/// When the opens of a held key went: a press every `every` ms for `held`
/// ms.
fn hold(every: u64, held: u64) -> Vec<u64> {
   let mut gate = OpenGate::new();
   (0..=held).step_by(every as usize).filter(|now| gate.admit(*now)).collect()
}

#[test]
fn a_held_j_at_omarchys_repeat_opens_a_channel_per_gap_not_per_repeat() {
   // 40 repeats a second for 2 s: before B65 all 81 opens went back to
   // back, and Discord drew none of them until the key was let go.
   let sent = hold(25, 2000);
   assert!(sent.len() as u64 <= 2000 / OPEN_GAP_MS + 1, "{} opens", sent.len());
   assert!(sent.len() >= 20, "{} opens: it should keep going", sent.len());
   for pair in sent.windows(2) {
      assert!(pair[1] - pair[0] >= OPEN_GAP_MS, "two opens too close: {pair:?}");
   }
}

#[test]
fn a_held_j_at_sways_repeat_keeps_going() {
   // 25 repeats a second: every other repeat or so opens a channel.
   assert!(hold(40, 2000).len() >= 2000 / (2 * 40) - 1);
}

#[test]
fn taps_each_open_a_channel() {
   // Five taps a second: none is dropped.
   assert_eq!(hold(200, 1000).len(), 6);
}

#[test]
fn j_and_k_in_the_channels_pane_send_opens_the_gate_paces() {
   for key in [Key::J, Key::K, Key::ShiftJ, Key::ShiftK] {
      let step = step_in(Pane::Channels, Mode::Normal, None, false, false, key);
      assert!(step.sends.iter().all(opens_channel), "{key:?}");
      assert!(!step.sends.is_empty(), "{key:?}");
   }
   // The ring keys of the servers pane are no opens.
   let step = step_in(Pane::Servers, Mode::Normal, None, false, false, Key::J);
   assert!(!step.sends.iter().any(opens_channel));
}
