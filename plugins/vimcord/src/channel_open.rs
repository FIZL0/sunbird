//! Held `j` and `k` in the channels pane (task B65). Each press opens the
//! next or previous channel, and Discord draws each channel it opens. When
//! that takes longer than the key repeats, sent keys pile up and channels go
//! on opening after the key is let go. So a press that comes while the last
//! open has not drawn yet (the chat list still shows what it showed when
//! the open went) sends nothing, and the opens keep Discord's pace.

/// How long an open may take to draw before the next press sends anyway:
/// at the end of the list, or between two empty channels, the chat list
/// never changes.
pub const OPEN_WAIT_MS: u64 = 600;

/// The last open sent: what the chat list showed when it went (its newest
/// message drawn), and when.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenGate {
   sent: Option<(Option<u64>, u64)>,
}

impl OpenGate {
   pub const fn new() -> Self {
      Self { sent: None }
   }

   /// Whether an open may go now, with `shown` the newest message the chat
   /// list drew last and `now` in milliseconds; when it may, it counts as
   /// sent. One sent before has drawn once `shown` changed, or is given up
   /// on after [`OPEN_WAIT_MS`].
   pub fn admit(&mut self, shown: Option<u64>, now: u64) -> bool {
      if let Some((before, at)) = self.sent
         && before == shown
         && now.saturating_sub(at) < OPEN_WAIT_MS
      {
         return false;
      }
      self.sent = Some((shown, now));
      true
   }
}

/// Whether `press` opens the next or previous channel (Phoenix's
/// `CHANNEL_NEXT` / `_PREV`, Alt+Down/Up), which [`OpenGate`] paces.
pub fn opens_channel(press: &crate::keymap::Press) -> bool {
   matches!(press.key, "Down" | "Up") && press.alt && !press.ctrl && !press.shift
}
