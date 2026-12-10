//! Tests of [`crate::channel_open`], run on the host by host-tests.

use crate::{
   channel_open::{
      OPEN_WAIT_MS,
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

/// The opens a held key sends: a press every `every` ms for `held` ms, where
/// Discord draws (lands) each open `lands` ms after it was sent (`None`:
/// never, as at the end of the list). Returns when each open went.
fn hold(every: u64, held: u64, lands: Option<u64>) -> Vec<u64> {
   let mut gate = OpenGate::new();
   // The newest message the chat list shows: one per channel drawn.
   let mut shown = 0_u64;
   let mut sent: Vec<u64> = Vec::new();
   let mut now = 0;
   while now <= held {
      // The opens sent so far that have drawn by now.
      if let Some(lands) = lands {
         shown = sent.iter().filter(|at| **at + lands <= now).count() as u64;
      }
      if gate.admit(Some(shown), now) {
         sent.push(now);
      }
      now += every;
   }
   sent
}

#[test]
fn a_held_j_sends_an_open_only_once_the_last_one_landed() {
   // 25 repeats a second for 2 s, each open taking Discord 150 ms to land:
   // one open per landing, not one per repeat (51).
   let sent = hold(40, 2000, Some(150));
   assert!(sent.len() <= 2000 / 150 + 1, "{} opens", sent.len());
   assert!(sent.len() >= 2000 / 200, "{} opens: it should keep going", sent.len());
   for pair in sent.windows(2) {
      assert!(pair[1] - pair[0] >= 150, "an open went before the last landed: {pair:?}");
   }
}

#[test]
fn a_held_j_at_the_end_of_the_list_sends_one_open_per_wait() {
   let sent = hold(40, 2000, None);
   assert!(sent.len() as u64 <= 2000 / OPEN_WAIT_MS + 1, "{} opens", sent.len());
}

#[test]
fn taps_slower_than_discord_each_open_a_channel() {
   // A press every 200 ms, each open landing in 100 ms: none is dropped.
   assert_eq!(hold(200, 1000, Some(100)).len(), 6);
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
