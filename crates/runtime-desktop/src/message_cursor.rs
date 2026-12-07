//! The message cursor (`ui.show-message-cursor`) and the chat rows drawn in
//! the last frame (`ui.drawn-messages`), both fed by the `MessageRow::render`
//! detours in [`crate::accessories`].
//!
//! The list draws only the rows on screen, each once per frame, back to back.
//! So a frame is a run of row renders with no gap longer than [`FRAME_GAP`]
//! and no message twice, and the rows of the last whole run are the rows on
//! screen. A Discord id grows with time, so sorting them by id puts them top
//! to bottom.

use std::{
   sync::{
      Mutex,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use crate::gpui::{
   self,
   RawAnyElement,
};

/// Row renders closer together than this belong to one frame. A frame draws
/// its rows within a millisecond or two, and frames come 16 ms apart at most
/// 60 per second.
const FRAME_GAP: Duration = Duration::from_millis(5);

/// The share of the cursor's color in the wash behind its row.
const WASH: f32 = 0.14;

/// The row renders of the frame being drawn and of the last whole one.
#[derive(Debug, Default)]
struct Frames {
   drawing: Vec<u64>,
   last:    Vec<u64>,
   at:      Option<Instant>,
}

impl Frames {
   const fn new() -> Self {
      Self {
         drawing: Vec::new(),
         last:    Vec::new(),
         at:      None,
      }
   }

   /// Notes that the row of message `id` rendered at `now`.
   fn note(&mut self, id: u64, now: Instant) {
      let gap = self
         .at
         .is_some_and(|at| now.saturating_duration_since(at) > FRAME_GAP);
      if gap || self.drawing.contains(&id) {
         self.last = std::mem::take(&mut self.drawing);
      }
      self.drawing.push(id);
      self.at = Some(now);
   }

   /// The messages of the last whole frame at `now`, oldest first: the one
   /// being drawn once its rows have stopped coming, else the one before.
   fn drawn(&self, now: Instant) -> Vec<u64> {
      let done = self
         .at
         .is_none_or(|at| now.saturating_duration_since(at) > FRAME_GAP);
      let mut ids = if done { self.drawing.clone() } else { self.last.clone() };
      ids.sort_unstable();
      ids.dedup();
      ids
   }
}

static FRAMES: Mutex<Frames> = Mutex::new(Frames::new());

/// Whether a plugin has asked for the drawn rows or shown a cursor, so the
/// row detours note them and keep each row's message.
static WANTED: AtomicBool = AtomicBool::new(false);

/// The cursor shown: its mount id, its message and its color, `0xAARRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cursor {
   mount:   u64,
   message: u64,
   argb:    u32,
}

static CURSOR: Mutex<Option<Cursor>> = Mutex::new(None);

/// Whether the row detours should note rows and keep their messages.
pub fn wanted() -> bool {
   WANTED.load(Ordering::Relaxed)
}

/// Notes the row of message `id` as drawn now, from the row detours.
pub fn note(id: u64) {
   if id == 0 || !wanted() {
      return;
   }
   FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .note(id, Instant::now());
}

/// The messages whose rows the last frame drew, oldest first.
pub fn drawn() -> Vec<u64> {
   if !WANTED.swap(true, Ordering::Relaxed) {
      // Rows only start being noted now: draw them once so the next ask
      // finds them.
      crate::accessories::invalidate_discord_windows();
   }
   FRAMES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .drawn(Instant::now())
}

/// Shows the cursor on message `message` in `argb` as mount `mount`, in place
/// of any cursor shown before.
pub fn show(mount: u64, message: u64, argb: u32) {
   WANTED.store(true, Ordering::Relaxed);
   *CURSOR.lock().unwrap_or_else(PoisonError::into_inner) = Some(Cursor {
      mount,
      message,
      argb,
   });
   crate::accessories::invalidate_discord_windows();
}

/// Takes the cursor down if mount `mount` is the one shown.
pub fn remove(mount: u64) {
   let mut cursor = CURSOR.lock().unwrap_or_else(PoisonError::into_inner);
   if cursor.is_some_and(|cursor| cursor.mount == mount) {
      *cursor = None;
      drop(cursor);
      crate::accessories::invalidate_discord_windows();
   }
}

/// The cursor's color when it is on message `message`.
fn color_on(message: u64) -> Option<u32> {
   CURSOR
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .filter(|cursor| cursor.message == message)
      .map(|cursor| cursor.argb)
}

/// Wraps the row `sret` rendered for message `message` in the cursor's bar
/// and wash when the cursor is on it. Its text keeps its own colors.
pub fn mark(sret: *mut RawAnyElement, message: u64) {
   if message == 0 || sret.is_null() || !crate::accessories::rows_wrap() {
      return;
   }
   let Some(argb) = color_on(message) else {
      return;
   };
   let _ = std::panic::catch_unwind(|| wrap(sret, argb));
}

/// Wraps the element in `sret` in a div with a 3 px bar of `argb` along its
/// left edge and a faint wash of it behind.
fn wrap(sret: *mut RawAnyElement, argb: u32) -> bool {
   if !gpui::supports_push_any() {
      return false;
   }
   let Some(mut outer) = gpui::v_stack(0.0) else {
      return false;
   };
   let hsla = gpui::argb_to_hsla(argb);
   gpui::style_div(&mut outer, |s| {
      s.length(s.at.border_widths[3], gpui::gpui_px(3.0));
      s.hsla(s.at.border_color, hsla);
      let [h, sat, l, _] = hsla;
      s.solid_background([h, sat, l, WASH]);
   });
   // SAFETY: takes the row's element out of `sret`, which gets the wrapper
   // back below, or the row itself when the push fails.
   let mut row = unsafe { std::ptr::read(sret) };
   if !gpui::push_any(&mut outer, &mut row) {
      // SAFETY: puts the row back where it was read from.
      unsafe { std::ptr::write(sret, row) };
      return false;
   }
   gpui::write_any(outer, sret);
   true
}

#[cfg(test)]
mod tests {
   use super::*;

   fn at(start: Instant, ms: u64) -> Instant {
      start + Duration::from_micros(ms * 1000)
   }

   #[test]
   fn a_frame_is_the_rows_drawn_back_to_back() {
      let start = Instant::now();
      let mut frames = Frames::new();
      for (n, id) in [30, 10, 20].into_iter().enumerate() {
         frames.note(id, start + Duration::from_micros(n as u64 * 200));
      }
      assert_eq!(frames.drawn(at(start, 20)), vec![10, 20, 30]);
   }

   #[test]
   fn a_frame_still_drawing_answers_with_the_one_before() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frames.note(10, start);
      frames.note(20, start);
      frames.note(30, at(start, 16));
      let now = at(start, 16) + Duration::from_micros(500);
      assert_eq!(frames.drawn(now), vec![10, 20]);
      assert_eq!(frames.drawn(at(start, 30)), vec![30]);
   }

   #[test]
   fn a_row_drawn_twice_starts_the_next_frame() {
      let start = Instant::now();
      let mut frames = Frames::new();
      frames.note(10, start);
      frames.note(20, start);
      frames.note(10, start);
      frames.note(30, start);
      assert_eq!(frames.last, vec![10, 20]);
      assert_eq!(frames.drawn(at(start, 10)), vec![10, 30]);
   }

   #[test]
   fn nothing_drawn_is_no_rows() {
      assert!(Frames::new().drawn(Instant::now()).is_empty());
   }
}
