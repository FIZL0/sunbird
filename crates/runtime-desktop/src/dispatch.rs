//! Synthetic wheel scrolling through GPUI's window input dispatch, for
//! `ui.scroll-at` ([`phoenix_sigs::locate::wheel::dispatch`]).
//!
//! `Window::dispatch_event(window, &PlatformInput, app)` hit-tests a
//! `ScrollWheel` input at its own position and runs the handlers under it with
//! their live `self`, as for a real wheel, wherever the pointer is. A scroll
//! here is queued and run at the top of the next dispatch call, on the UI
//! thread, before that call's own input: calling it from another thread, or
//! from inside a handler, was never shown safe (R20).
//!
//! `PlatformInput`'s tag is a niche that can differ per build, so it is read
//! from the dispatch's own head ([`wheel::scroll_tag`]), and the input built
//! around it: a scroll works from Discord's start, before any wheel. When the
//! wheel handlers ([`crate::wheel`]) get the `ScrollWheelEvent` of the input
//! this dispatch call carries, that input is kept as the template instead, a
//! real wheel's bytes; with no tag read, a scroll fails until then.

use std::{
   cell::Cell,
   collections::VecDeque,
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

use phoenix_hook::image::Image;
use phoenix_runtime::UiRefusal;
use phoenix_sigs::locate::wheel;

/// `(window, &PlatformInput, app)`, passed on as six registers as R20's probe
/// did, returning the `DispatchEventResult` in `rax` untouched.
type DispatchFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize) -> usize;

/// `PlatformInput::ScrollWheel`: the tag `u32`, then the `ScrollWheelEvent`.
const INPUT_SIZE: usize = 0x20;
/// Where the `ScrollWheelEvent` starts in the input.
const EVENT: usize = 4;
/// In the input: `ScrollDelta`'s tag, its `x` and `y`, then the position.
const DELTA_TAG: usize = EVENT;
const DELTA_X: usize = EVENT + 4;
const DELTA_Y: usize = EVENT + 8;
const POSITION_X: usize = EVENT + 12;
const POSITION_Y: usize = EVENT + 16;
/// The delta and the position: what a handler's event must share with the
/// input to be its.
const MATCHED: usize = 20;
/// The modifier bools, cleared so a template taken with Ctrl held never zooms.
const MODIFIERS: std::ops::Range<usize> = EVENT + 20..EVENT + 26;
/// `TouchPhase`, after the modifiers, and its `Moved`: a real Linux wheel's
/// input on build 459899112 held 1 there and 0 in the last byte.
const TOUCH_PHASE: usize = MODIFIERS.end;
const TOUCH_PHASE_MOVED: u8 = 1;
/// `ScrollDelta::Lines`.
const DELTA_LINES: u32 = 1;

/// A queued scroll that no input has run by now is dropped, so it never fires
/// on a pointer move long after the key that asked for it.
const STALE: Duration = Duration::from_secs(2);

/// The most lines one scroll takes either way.
const MOST_LINES: f32 = 10_000.0;

static ORIGINAL: OnceLock<DispatchFn> = OnceLock::new();
/// `PlatformInput::ScrollWheel`'s tag on this build, read from the dispatch.
static SCROLL_TAG: OnceLock<u32> = OnceLock::new();
/// A real wheel input, as dispatched.
static TEMPLATE: Mutex<Option<[u8; INPUT_SIZE]>> = Mutex::new(None);
static QUEUE: Mutex<VecDeque<Scroll>> = Mutex::new(VecDeque::new());

thread_local! {
   /// The input the dispatch call running on this thread carries, while it
   /// runs.
   static CURRENT: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Scroll {
   x:     f32,
   y:     f32,
   lines: f32,
   at:    Instant,
}

/// Hooks the dispatch from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("wheel::dispatch", || wheel::dispatch(ix)) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("window dispatch: {err}, scroll-at is off");
         return;
      },
   };
   // Read before the hook writes its jump over the head it reads.
   match crate::located::get("wheel::scroll_tag", || wheel::scroll_tag(ix, found)) {
      Ok(tag) => {
         let _ = SCROLL_TAG.set(tag);
         log::info!("window dispatch: scroll input tag {tag:#x}");
      },
      Err(err) => log::warn!("window dispatch: {err}, scroll-at waits for a wheel"),
   }
   // SAFETY: runs before Discord's threads, and the detour passes every
   // argument register and the return register through.
   match unsafe { image.hook_entry(found, detour as *const () as usize) } {
      Ok(trampoline) => {
         // SAFETY: the trampoline replays the displaced instructions and
         // continues in the dispatch.
         let original = unsafe { std::mem::transmute::<usize, DispatchFn>(trampoline) };
         let _ = ORIGINAL.set(original);
         log::info!("window dispatch: hooked @ {found:#x}");
      },
      Err(err) => log::warn!("window dispatch: {err}"),
   }
}

/// Called by the wheel handlers' detours with the `ScrollWheelEvent` they
/// got: when the input the running dispatch call carries holds the same
/// delta and position, that input is a wheel's, and becomes the template.
/// The dispatch moves the event into its own frame before the handlers run,
/// so the handlers' pointer is not into the input.
pub fn saw_wheel(event: *const u8) {
   let input = CURRENT.with(Cell::get);
   if input == 0 || event.is_null() {
      return;
   }
   // SAFETY: the dispatch call still runs, so its input is live, and every
   // `PlatformInput` is at least INPUT_SIZE bytes; the handler's event is a
   // live `ScrollWheelEvent`, longer than its delta and position.
   let (copy, handled) = unsafe {
      (
         std::ptr::read_unaligned(input as *const [u8; INPUT_SIZE]),
         std::ptr::read_unaligned(event.cast::<[u8; MATCHED]>()),
      )
   };
   if copy[EVENT..EVENT + MATCHED] != handled {
      return;
   }
   let mut template = TEMPLATE.lock().unwrap_or_else(PoisonError::into_inner);
   if template.is_none() {
      // A wheel's delta, place and modifiers: nothing private.
      log::info!(
         "window dispatch: wheel input tag {:#x}, bytes {}",
         read_u32(&copy, 0),
         hex(&copy)
      );
      if let Some(&tag) = SCROLL_TAG.get()
         && tag != read_u32(&copy, 0)
      {
         log::warn!("window dispatch: the tag read from the binary was {tag:#x}, the wheel's is kept");
      }
   }
   *template = Some(copy);
   drop(template);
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
   if ORIGINAL.get().is_none() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   if template().is_none() {
      // With the wheel handlers hooked, a wheel gives the template later.
      return Err(if crate::wheel::hooked() {
         UiRefusal::Failed
      } else {
         UiRefusal::NotFoundInThisBuild
      });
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

/// The input a scroll is built on: a real wheel's when one was seen, else one
/// built around the tag read from the binary.
fn template() -> Option<[u8; INPUT_SIZE]> {
   let learned = *TEMPLATE.lock().unwrap_or_else(PoisonError::into_inner);
   learned.or_else(|| SCROLL_TAG.get().map(|&tag| built(tag)))
}

/// A wheel input with `tag` and nothing else in it: [`input`] writes the
/// delta, the place and the modifiers, and the rest of a real wheel's
/// (its touch phase) is `Moved` there, as GPUI's Linux wheels send.
fn built(tag: u32) -> [u8; INPUT_SIZE] {
   let mut template = [0; INPUT_SIZE];
   template[..4].copy_from_slice(&tag.to_le_bytes());
   template[TOUCH_PHASE] = TOUCH_PHASE_MOVED;
   template
}

fn hex(bytes: &[u8]) -> String {
   use std::fmt::Write as _;
   bytes.iter().fold(String::new(), |mut out, byte| {
      let _ = write!(out, "{byte:02x}");
      out
   })
}

const fn read_u32(bytes: &[u8; INPUT_SIZE], at: usize) -> u32 {
   u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The template with `scroll` in it: GPUI's lines run up the screen, so a
/// scroll down is negative.
fn input(template: &[u8; INPUT_SIZE], scroll: &Scroll) -> [u8; INPUT_SIZE] {
   let mut input = *template;
   let mut put = |at: usize, bytes: [u8; 4]| input[at..at + 4].copy_from_slice(&bytes);
   put(DELTA_TAG, DELTA_LINES.to_le_bytes());
   put(DELTA_X, 0.0_f32.to_le_bytes());
   put(DELTA_Y, (-scroll.lines).to_le_bytes());
   put(POSITION_X, scroll.x.to_le_bytes());
   put(POSITION_Y, scroll.y.to_le_bytes());
   input[MODIFIERS].fill(0);
   input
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

extern "C" fn detour(window: usize, event: usize, app: usize, d: usize, e: usize, f: usize) -> usize {
   // The jump is written just before `ORIGINAL` is set, all before Discord
   // runs.
   let original = *ORIGINAL.wait();
   let scrolls = due(Instant::now());
   if !scrolls.is_empty()
      && let Some(template) = template()
   {
      for scroll in scrolls {
         let input = input(&template, &scroll);
         // SAFETY: the dispatch with this call's window and app, and a wheel
         // input with this build's tag, which outlives the call.
         unsafe { original(window, input.as_ptr() as usize, app, d, e, f) };
      }
   }
   let outer = CURRENT.with(|current| current.replace(event));
   // SAFETY: the original dispatch with GPUI's arguments.
   let result = unsafe { original(window, event, app, d, e, f) };
   CURRENT.with(|current| current.set(outer));
   result
}

#[cfg(test)]
mod tests {
   use super::*;

   const fn bits(value: f32) -> u32 {
      value.to_bits()
   }

   #[test]
   fn input_puts_the_scroll_in_the_template() {
      let mut template = [0xAA_u8; INPUT_SIZE];
      template[..4].copy_from_slice(&0xF_u32.to_le_bytes());
      let scroll = Scroll {
         x:     225.0,
         y:     450.0,
         lines: 9.0,
         at:    Instant::now(),
      };
      let built = input(&template, &scroll);
      assert_eq!(read_u32(&built, 0), 0xF);
      assert_eq!(read_u32(&built, DELTA_TAG), DELTA_LINES);
      assert_eq!(read_u32(&built, DELTA_X), bits(0.0));
      assert_eq!(read_u32(&built, DELTA_Y), bits(-9.0));
      assert_eq!(read_u32(&built, POSITION_X), bits(225.0));
      assert_eq!(read_u32(&built, POSITION_Y), bits(450.0));
      assert!(built[MODIFIERS].iter().all(|&byte| byte == 0));
      assert!(built[MODIFIERS.end..].iter().all(|&byte| byte == 0xAA));
   }

   #[test]
   fn a_built_input_holds_the_tag_and_the_scroll() {
      let scroll = Scroll {
         x:     10.0,
         y:     20.0,
         lines: -3.0,
         at:    Instant::now(),
      };
      let built = input(&built(0xF), &scroll);
      assert_eq!(read_u32(&built, 0), 0xF);
      assert_eq!(read_u32(&built, DELTA_TAG), DELTA_LINES);
      assert_eq!(read_u32(&built, DELTA_Y), bits(3.0));
      assert_eq!(read_u32(&built, POSITION_X), bits(10.0));
      assert_eq!(read_u32(&built, POSITION_Y), bits(20.0));
      assert!(built[MODIFIERS].iter().all(|&byte| byte == 0));
      assert_eq!(built[TOUCH_PHASE], TOUCH_PHASE_MOVED);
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
