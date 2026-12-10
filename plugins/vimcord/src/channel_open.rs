//! Held `j` and `k` in the channels pane (task B65a). Each press opens the
//! next or previous channel, but Discord gives up drawing a channel when the
//! next one opens within about 210 ms: at a key repeat of 40 a second (or
//! 12 opens a second) it drew the chat once in a 2 s hold, then again only
//! after the key was let go. Real Alt+Down taps 410 ms apart drew each
//! channel, 210 ms apart every other one, 110 ms apart none.
//!
//! So opens go at most one per [`OPEN_GAP_MS`], and Discord draws each
//! channel while the key is held, as the servers pane's ring moves. A press
//! that comes sooner waits ([`OpenGate::wait`]) and goes once the gap has
//! passed; only the last one waits, so a held key opens at most one more
//! channel after it is let go, and two quick taps still open two channels.

/// The least time between two opens. At 225 ms Discord still skipped a
/// channel now and then (half a second with no draw); at 250 ms it drew one
/// every 260 ms in each hold.
pub const OPEN_GAP_MS: u64 = 250;

/// When the last open went, and the open waiting for the gap to pass, if
/// any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenGate {
   last:    Option<u64>,
   waiting: Option<Open>,
}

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

impl OpenGate {
   pub const fn new() -> Self {
      Self {
         last:    None,
         waiting: None,
      }
   }

   /// Whether `open` may go `now`, in milliseconds: not within
   /// [`OPEN_GAP_MS`] of the last. When it may, it counts as the last and
   /// drops the one waiting; when not, it waits in place of the one before
   /// it, and the milliseconds left until it may go come back.
   pub fn admit(&mut self, open: Open, now: u64) -> Result<(), u64> {
      if let Some(left) = self.left(now) {
         self.waiting = Some(open);
         return Err(left);
      }
      self.last = Some(now);
      self.waiting = None;
      Ok(())
   }

   /// The open waiting, once the gap has passed at `now`; it counts as the
   /// last. `None` while the gap lasts or when none waits.
   pub fn due(&mut self, now: u64) -> Option<Open> {
      if self.left(now).is_some() {
         return None;
      }
      let open = self.waiting.take()?;
      self.last = Some(now);
      Some(open)
   }

   /// The open waiting, if any.
   pub const fn wait(&self) -> Option<Open> {
      self.waiting
   }

   /// Drops the open waiting: a key other than `j` or `k` came.
   pub fn forget(&mut self) {
      self.waiting = None;
   }

   /// The milliseconds left of the gap at `now`, `None` once it passed.
   fn left(&self, now: u64) -> Option<u64> {
      let since = now.saturating_sub(self.last?);
      (since < OPEN_GAP_MS).then(|| OPEN_GAP_MS - since)
   }
}
