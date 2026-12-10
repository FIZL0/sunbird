//! Paces the channel opens `j` and `k` send in the channels pane with
//! [`OpenGate`], so Discord draws each channel while the key is held (task
//! B65a): an open within [`crate::channel_open::OPEN_GAP_MS`] of the last
//! waits, and goes once the gap has passed.

use std::cell::Cell;

use crate::{
   channel_open::{
      Open,
      OpenGate,
   },
   keymap::{
      Mode,
      Press,
   },
   sunbird::plugin::{
      host::{
         defer,
         now,
         sleep,
      },
      log::{
         Level,
         write,
      },
      ui::{
         Shortcut,
         send_key,
      },
   },
};

/// The `deferred` tag of the wait for the gap to pass.
pub const OPEN_WAIT_TAG: u32 = 600;

thread_local! {
   static GATE: Cell<OpenGate> = const { Cell::new(OpenGate::new()) };
   /// The number of the latest wait, so only it sends the open waiting.
   static WAITS: Cell<u64> = const { Cell::new(0) };
   /// How long the latest wait lasts, in milliseconds.
   static WAIT_MS: Cell<u64> = const { Cell::new(0) };
}

/// Whether `press`, sent in the channels pane, may go now: anything but a
/// channel open does, and an open does when the gap since the last one has
/// passed. An open that may not waits for it (in place of the one waiting
/// before) and goes then.
pub fn may_go(press: &Press) -> bool {
   let Some(open) = Open::of(press) else {
      return true;
   };
   let mut gate = GATE.get();
   let admitted = gate.admit(open, now());
   GATE.set(gate);
   match admitted {
      Ok(()) => true,
      Err(left) => {
         wait(left);
         false
      },
   }
}

/// Whether `press` opens the next or previous channel.
pub fn opens(press: &Press) -> bool {
   Open::of(press).is_some()
}

/// Drops the open waiting: a key that opens no channel came.
pub fn forget() {
   let mut gate = GATE.get();
   gate.forget();
   GATE.set(gate);
}

/// Starts a wait of `ms`, which replaces the one under way.
fn wait(ms: u64) {
   let number = WAITS.get().wrapping_add(1);
   WAITS.set(number);
   WAIT_MS.set(ms);
   defer(OPEN_WAIT_TAG, number);
}

/// The deferred side of [`wait`], when `tag` is its tag; `number` is the
/// wait's. Sends the open waiting once the gap has passed, when NORMAL is
/// still on and no later wait replaced this one.
pub async fn waited(tag: u32, number: u64) {
   if tag != OPEN_WAIT_TAG {
      return;
   }
   let mut ms = WAIT_MS.get();
   loop {
      sleep(u32::try_from(ms).unwrap_or(u32::MAX)).await;
      if WAITS.get() != number {
         return;
      }
      let mut gate = GATE.get();
      let at = now();
      let due = gate.due(at);
      GATE.set(gate);
      if let Some(open) = due {
         if crate::press::mode() == Mode::Normal && crate::press::in_channels_pane() {
            send_open(open);
         }
         return;
      }
      if gate.wait().is_none() {
         return;
      }
      // The sleep ended a little early: wait out the rest.
      ms = 5;
   }
}

/// Sends `open`'s Alt+Down or Alt+Up, which Discord takes as its next or
/// previous channel.
fn send_open(open: Open) {
   let shortcut = Shortcut {
      key:   open.key().to_owned(),
      ctrl:  false,
      shift: false,
      alt:   true,
   };
   if let Err(err) = send_key(&shortcut) {
      write(Level::Warn, &format!("cannot send {}: {}", shortcut.key, err.name()));
   }
   crate::press::open_sent();
}
