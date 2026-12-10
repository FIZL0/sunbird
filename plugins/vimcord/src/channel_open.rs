//! Held `j` and `k` in the channels pane (task B65). Each press opens the
//! next or previous channel. At Omarchy's key repeat (40 a second) the opens
//! came faster than Discord opens and draws a channel: it worked through
//! them back to back and drew nothing until the key was let go, so the
//! list looked stuck while held and jumped after. So a press that comes
//! within [`OPEN_GAP_MS`] of the last open sends nothing, which leaves
//! Discord time to draw each channel it opens.
//!
//! The host gives no sign of when Discord has drawn a channel: the open
//! channel it reads comes from Discord's saved state, which changes well
//! after the channel shows, and the chat list's drawn rows keep rows from
//! frames before. Both held the key back to a few channels in 2 s.

/// The least time between two opens: a held key opens 12 channels a second
/// at 40 repeats a second, and taps faster than that are rare.
pub const OPEN_GAP_MS: u64 = 80;

/// When the last open went, in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenGate {
   last: Option<u64>,
}

impl OpenGate {
   pub const fn new() -> Self {
      Self { last: None }
   }

   /// Whether an open may go `now`, in milliseconds: not within
   /// [`OPEN_GAP_MS`] of the last. When it may, it counts as the last.
   pub fn admit(&mut self, now: u64) -> bool {
      if self.last.is_some_and(|last| now.saturating_sub(last) < OPEN_GAP_MS) {
         return false;
      }
      self.last = Some(now);
      true
   }
}

/// Whether `press` opens the next or previous channel (Phoenix's
/// `CHANNEL_NEXT` / `_PREV`, Alt+Down/Up), which [`OpenGate`] paces.
pub fn opens_channel(press: &crate::keymap::Press) -> bool {
   matches!(press.key, "Down" | "Up") && press.alt && !press.ctrl && !press.shift
}
