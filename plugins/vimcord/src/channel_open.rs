//! Held `j` and `k` in the channels pane (task B65). Each press opens the
//! next or previous channel, and Discord draws each channel it opens, which
//! takes longer than the key repeats: sent keys piled up and the channels
//! went on opening after the key was let go. So a press that comes while
//! the last open has not landed yet (the open channel is still the one it
//! left) sends nothing, and the opens keep Discord's pace.

/// How long an open may take to land before the next press sends again:
/// at the end of the list the open channel never changes.
pub const OPEN_WAIT_MS: u64 = 600;

/// The last open sent: the channel open when it went, and when.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenGate {
   sent: Option<(Option<u64>, u64)>,
}

impl OpenGate {
   pub const fn new() -> Self {
      Self { sent: None }
   }

   /// Whether an open may go now, with `open` the channel open now and
   /// `now` in milliseconds; when it may, it counts as sent. One sent
   /// before has landed once the open channel changed, or after
   /// [`OPEN_WAIT_MS`].
   pub fn admit(&mut self, open: Option<u64>, now: u64) -> bool {
      if let Some((from, at)) = self.sent
         && from == open
         && now.saturating_sub(at) < OPEN_WAIT_MS
      {
         return false;
      }
      self.sent = Some((open, now));
      true
   }
}

/// Whether `press` opens the next or previous channel (Phoenix's
/// `CHANNEL_NEXT` / `_PREV`, Alt+Down/Up), which [`OpenGate`] paces.
pub fn opens_channel(press: &crate::keymap::Press) -> bool {
   matches!(press.key, "Down" | "Up") && press.alt && !press.ctrl && !press.shift
}
