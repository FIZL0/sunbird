//! Synthetic wheel scrolling through GPUI's window input dispatch, for
//! `ui.scroll-at`.
//!
//! `Window::dispatch_event(window, PlatformInput, app)` hit-tests a
//! `ScrollWheel` input at its own position and runs the handlers under it with
//! their live `self`, as for a real wheel, wherever the pointer is. A scroll
//! here is queued and run at the top of the next dispatch call, on the UI
//! thread, before that call's own input: calling it from another thread, or
//! from inside a handler, was never shown safe (R20). The hook is
//! [`crate::gpui_shortcuts`]'s, and the input is built from the wheel event's
//! layout ([`MouseInput`]), read off the dispatcher itself.

use std::{
   collections::VecDeque,
   ffi::c_void,
   sync::{
      Mutex,
      OnceLock,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

use phoenix_runtime::UiRefusal;
use phoenix_sigs::locate::mouse_input::MouseInput;

use crate::gpui_shortcuts;

/// More than any `PlatformInput`, which the dispatcher takes and may move
/// whole.
const INPUT_SIZE: usize = 0x100;
/// `TouchPhase` from the modifiers, and its `Moved`: a real Linux wheel's
/// input on build 459899112 held 1 there.
const TOUCH_PHASE: usize = 6;
const TOUCH_PHASE_MOVED: u8 = 1;
/// `ScrollDelta::Lines`.
const DELTA_LINES: u32 = 1;

/// A queued scroll that no input has run by now is dropped, so it never fires
/// on a pointer move long after the key that asked for it.
const STALE: Duration = Duration::from_secs(2);

/// The most lines one scroll takes either way.
const MOST_LINES: f32 = 10_000.0;

static LAYOUT: OnceLock<MouseInput> = OnceLock::new();
static QUEUE: Mutex<VecDeque<Scroll>> = Mutex::new(VecDeque::new());

/// A `PlatformInput` as the dispatcher takes it.
#[repr(C, align(16))]
struct Input([u8; INPUT_SIZE]);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Scroll {
   x:     f32,
   y:     f32,
   lines: f32,
   at:    Instant,
}

/// Finds the wheel event's layout from [`crate::prepare`].
pub fn install(ix: &crate::located::LazyIndex<'_>) {
   match crate::located::MOUSE_INPUT.get(ix) {
      Ok(layout) => {
         let _ = LAYOUT.set(layout);
      },
      Err(err) => log::warn!("window dispatch: {err}, scroll-at is off"),
   }
}

/// Queues a wheel of `lines` at `(x, y)` in the window, down when positive,
/// for the next input to run first.
pub fn scroll_at(x: f32, y: f32, lines: f32) -> Result<(), UiRefusal> {
   if !(x.is_finite() && y.is_finite() && lines.is_finite())
      || x < 0.0
      || y < 0.0
      || lines.abs() > MOST_LINES
   {
      return Err(UiRefusal::Invalid);
   }
   if LAYOUT.get().is_none() || !gpui_shortcuts::ready() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   QUEUE
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push_back(Scroll {
         x,
         y,
         lines,
         at: Instant::now(),
      });
   Ok(())
}

/// A wheel input for `scroll`, with no modifier held, so it never zooms.
/// GPUI's lines run up the screen, so a scroll down is negative.
fn input(layout: &MouseInput, scroll: &Scroll) -> Input {
   let mut input = [0; INPUT_SIZE];
   let mut put = |at: usize, bytes: [u8; 4]| input[at..at + 4].copy_from_slice(&bytes);
   put(0, layout.wheel.tag.to_le_bytes());
   put(layout.delta, DELTA_LINES.to_le_bytes());
   put(layout.delta + 8, (-scroll.lines).to_le_bytes());
   put(layout.wheel.position, scroll.x.to_le_bytes());
   put(layout.wheel.position + 4, scroll.y.to_le_bytes());
   input[layout.wheel.modifiers + TOUCH_PHASE] = TOUCH_PHASE_MOVED;
   Input(input)
}

/// The scrolls to run now, oldest first, without the stale ones.
fn due(now: Instant) -> Vec<Scroll> {
   let mut queue = QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
   if queue.is_empty() {
      return Vec::new();
   }
   let due = queue
      .drain(..)
      .filter(|scroll| now.duration_since(scroll.at) <= STALE)
      .collect();
   drop(queue);
   due
}

/// Runs the queued scrolls through `dispatch`, GPUI's own, ahead of the input
/// it is about to take.
///
/// # Safety
///
/// `window` and `app` are the live ones of a call to `dispatch` on the UI
/// thread that has not run yet.
pub unsafe fn run_queued(dispatch: gpui_shortcuts::Dispatch, window: *mut c_void, app: *mut c_void) {
   let Some(layout) = LAYOUT.get() else {
      return;
   };
   for scroll in due(Instant::now()) {
      let mut input = input(layout, &scroll);
      // SAFETY: the caller's window and app, and a wheel input laid out as the
      // dispatcher reads one, which it takes; a wheel holds nothing to free.
      unsafe { dispatch(window, input.0.as_mut_ptr(), app) };
   }
}

#[cfg(test)]
mod tests {
   use phoenix_sigs::locate::mouse_input::MouseEvent;

   use super::*;

   const fn bits(value: f32) -> u32 {
      value.to_bits()
   }

   const EVENT: MouseEvent = MouseEvent {
      tag:       0xF,
      position:  0x10,
      modifiers: 0x18,
   };
   const LAYOUT: MouseInput = MouseInput {
      pointer:        0,
      up:             EVENT,
      moved:          EVENT,
      pressed_button: 0x17,
      wheel:          EVENT,
      delta:          4,
   };

   #[test]
   fn an_input_holds_the_tag_and_the_scroll() {
      let scroll = Scroll {
         x:     225.0,
         y:     450.0,
         lines: 9.0,
         at:    Instant::now(),
      };
      let Input(built) = input(&LAYOUT, &scroll);
      let word = |at: usize| u32::from_le_bytes(built[at..at + 4].try_into().unwrap());
      assert_eq!(word(0), 0xF);
      assert_eq!(word(4), DELTA_LINES);
      assert_eq!(word(8), bits(0.0));
      assert_eq!(word(12), bits(-9.0));
      assert_eq!(word(16), bits(225.0));
      assert_eq!(word(20), bits(450.0));
      assert!(built[24..30].iter().all(|&byte| byte == 0), "no modifier");
      assert_eq!(built[30], TOUCH_PHASE_MOVED);
      assert!(built[31..].iter().all(|&byte| byte == 0));
   }

   #[test]
   fn stale_scrolls_are_dropped() {
      let now = Instant::now();
      let Some(old) = now.checked_sub(STALE * 2) else {
         return;
      };
      let mut queue = QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
      queue.push_back(Scroll {
         x:     1.0,
         y:     1.0,
         lines: 1.0,
         at:    old,
      });
      queue.push_back(Scroll {
         x:     2.0,
         y:     2.0,
         lines: 3.0,
         at:    now,
      });
      drop(queue);
      let run = due(now);
      assert_eq!(run.len(), 1);
      assert_eq!(run[0].lines.to_bits(), bits(3.0));
      assert_eq!(due(now).len(), 0);
   }
}
