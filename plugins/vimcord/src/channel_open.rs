//! Held `j` and `k` in the channels pane (tasks B73, B86). A press, key
//! repeats included, opens the next or previous channel with Discord's
//! Alt+Down or Alt+Up, but only once the channel the last open left has
//! changed: Discord drops the opens that come while it is still opening the
//! last one (task R37: 72 sent in a 2 s hold, about 3 applied), so a repeat
//! that comes before then sends nothing. The channel then moves as the key
//! repeats, as fast as Discord takes the opens. Nothing waits or queues, so
//! nothing opens after the key is let go (B73's rule).
//!
//! An open that never changes the channel (the end of the list, a row with no
//! channel of its own) would stop the key for good, so after [`GIVE_UP_MS`]
//! the next press sends all the same.
//!
//! Task B65a had paced opens to one per 250 ms, as Discord gives up drawing a
//! channel when the next one opens within about 210 ms. The person chose
//! snappy over drawn (B73): while the key is held Discord may not draw the
//! chat until it is let go.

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

/// How long an open may leave the channel as it was before the next press
/// sends one all the same, in milliseconds. Discord changed the channel about
/// 240 ms after an open in task R37, at low load.
pub const GIVE_UP_MS: u64 = 600;

/// Why a press sends its open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
   /// No open went before, or the channel changed since the last one.
   Moved,
   /// The last open left the channel as it was for [`GIVE_UP_MS`].
   GaveUp,
}

/// The last open sent: when, in milliseconds, and the channel open then.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pacer {
   last: Option<(u64, Option<u64>)>,
}

impl Pacer {
   pub const fn new() -> Self {
      Self { last: None }
   }

   /// Whether a press at `now`, with channel `here` open (the place the host
   /// reports, `None` where it has none), sends its open, and why; a press
   /// that sends becomes the last open.
   pub fn press(&mut self, now: u64, here: Option<u64>) -> Option<Sent> {
      let sent = match self.last {
         None => Sent::Moved,
         Some((_, before)) if before != here => Sent::Moved,
         Some((at, _)) if now.saturating_sub(at) >= GIVE_UP_MS => Sent::GaveUp,
         Some(_) => return None,
      };
      self.last = Some((now, here));
      Some(sent)
   }

   /// How long ago the last open went, if one did.
   pub fn since_last(&self, now: u64) -> Option<u64> {
      self.last.map(|(at, _)| now.saturating_sub(at))
   }
}
