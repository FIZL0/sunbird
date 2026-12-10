//! Held `j` and `k` in the channels pane (task B73). Each press, key repeats
//! included, opens the next or previous channel at once with Discord's
//! Alt+Down or Alt+Up: one open per repeat, at the system's repeat rate.
//! Nothing waits, so no opens queue up and nothing more opens after the key
//! is let go.
//!
//! Task B65a had paced opens to one per 250 ms, as Discord gives up drawing a
//! channel when the next one opens within about 210 ms. The person chose
//! snappy over drawn: while the key is held Discord may not draw the chat
//! until it is let go.

/// Which way an open goes: the next channel (Alt+Down) or the previous one
/// (Alt+Up).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
   Next,
   Previous,
}

impl Open {
   /// The open `press` sends, if it opens a channel (Phoenix's
   /// `CHANNEL_NEXT` / `_PREV`, Alt+Down/Up).
   pub fn of(press: &crate::keymap::Press) -> Option<Self> {
      if !press.alt || press.ctrl || press.shift {
         return None;
      }
      match press.key {
         "Down" => Some(Self::Next),
         "Up" => Some(Self::Previous),
         _ => None,
      }
   }

   /// The key Discord takes for it: `Down` or `Up`, with Alt.
   pub const fn key(self) -> &'static str {
      match self {
         Self::Next => "Down",
         Self::Previous => "Up",
      }
   }
}
