//! Tests of [`crate::channel_open`], run on the host by host-tests.

use crate::{
   channel_open::{
      MAX_WAITING,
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

/// What a held key did: when each open went, and when Discord drew each.
struct Held {
   sent:  Vec<u64>,
   drawn: Vec<u64>,
}

impl Held {
   /// The opens sent but not drawn yet at `now`.
   fn waiting_at(&self, now: u64) -> usize {
      let sent = self.sent.iter().filter(|at| **at <= now).count();
      let drawn = self.drawn.iter().filter(|at| **at <= now).count();
      sent - drawn
   }
}

/// A press every `every` ms for `held` ms. Discord draws the opens one
/// after another, each `draws` ms after the one before it or after it was
/// sent, whichever is later (`None`: the chat list never changes, as at the
/// end of the list).
fn hold(every: u64, held: u64, draws: Option<u64>) -> Held {
   let mut gate = OpenGate::new();
   let mut out = Held {
      sent:  Vec::new(),
      drawn: Vec::new(),
   };
   let mut now = 0;
   while now <= held {
      // The newest message the chat list shows: one per channel drawn.
      let shown = out.drawn.iter().filter(|at| **at <= now).count() as u64;
      if gate.admit(Some(shown), now) {
         out.sent.push(now);
         if let Some(draws) = draws {
            let after = out.drawn.last().copied().unwrap_or(0).max(now);
            out.drawn.push(after + draws);
         }
      }
      now += every;
   }
   out
}

#[test]
fn a_held_j_on_a_slow_discord_opens_at_most_max_waiting_channels_after_it_is_let_go() {
   // 25 repeats a second for 2 s, each channel taking Discord 150 ms to
   // draw: before B65 all 51 opens went, and drew until 7.6 s.
   let held = hold(40, 2000, Some(150));
   for now in (0..=2000).step_by(10) {
      assert!(held.waiting_at(now) <= usize::from(MAX_WAITING), "at {now} ms");
   }
   let last = held.drawn.last().copied().unwrap_or(0);
   assert!(last <= 2000 + u64::from(MAX_WAITING) * 150, "the last channel drew at {last} ms");
   assert!(held.sent.len() >= 2000 / 150, "{} opens: it should keep going", held.sent.len());
}

#[test]
fn a_held_j_on_a_quick_discord_opens_a_channel_per_repeat() {
   // Each channel draws within a frame or two (30 ms) of its open.
   assert_eq!(hold(40, 2000, Some(30)).sent.len(), 51);
}

#[test]
fn a_held_j_at_the_end_of_the_list_sends_max_waiting_opens_per_wait() {
   let sent = hold(40, 2000, None).sent.len() as u64;
   assert!(sent <= (2000 / OPEN_WAIT_MS + 1) * u64::from(MAX_WAITING), "{sent} opens");
}

#[test]
fn taps_slower_than_discord_each_open_a_channel() {
   // A press every 200 ms, each channel drawing in 100 ms: none is dropped.
   assert_eq!(hold(200, 1000, Some(100)).sent.len(), 6);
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
