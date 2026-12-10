//! Where the message cursor's row is drawn, for `ui.align-message`
//! ([`crate::list_scroll::align`]).
//!
//! The cursor's row is wrapped in a div of its own ([`crate::message_cursor`]),
//! and that div tracks a GPUI `ScrollHandle` of ours
//! ([`phoenix_sigs::locate::scroll`]). GPUI writes a tracking div's bounds,
//! in window pixels, into its handle each time it lays the div out, so the
//! handle holds where the row was last drawn. One handle serves every frame:
//! the div takes a counted reference each frame and drops it with the frame.
//! x86-64 only, like the handle's locator.

use std::sync::{
   Mutex,
   OnceLock,
   PoisonError,
};

use phoenix_sigs::locate::scroll::ScrollHandle;

use crate::gpui::RawDiv;

type ScrollNewFn = unsafe extern "C" fn() -> usize;

static LAYOUT: OnceLock<ScrollHandle> = OnceLock::new();

/// Our handle's `Rc` pointer, one reference ours for good, and the message
/// whose row tracked it last.
static TRACKED: Mutex<Option<(usize, u64)>> = Mutex::new(None);

/// Finds GPUI's scroll handle, from [`crate::prepare`].
pub fn install(ix: &crate::located::LazyIndex<'_>) {
   match crate::located::get("scroll::scroll_handle", || {
      phoenix_sigs::locate::scroll::scroll_handle(ix)
   }) {
      Ok(layout) => {
         let _ = LAYOUT.set(layout);
      },
      Err(err) => log::warn!("row place: {err}, align-message is off"),
   }
}

/// Whether rows' places can be told.
pub fn found() -> bool {
   LAYOUT.get().is_some()
}

/// GPUI's scroll handle layout, for a div of another module to track a handle
/// of its own ([`crate::which_key`] reads the window's height so).
pub fn layout() -> Option<&'static ScrollHandle> {
   LAYOUT.get()
}

/// Has `div`, the wrapper of message `message`'s row, track our handle, so
/// its next layout notes where the row is drawn. Runs on the UI thread as
/// the row renders.
pub fn track(div: &mut RawDiv, message: u64) {
   let Some(layout) = LAYOUT.get() else {
      return;
   };
   let Some(interactivity) = crate::modal::interactivity(div) else {
      return;
   };
   let mut tracked = TRACKED.lock().unwrap_or_else(PoisonError::into_inner);
   let handle = match *tracked {
      Some((handle, _)) => handle,
      // SAFETY: `sigs` checked `new` takes nothing and returns the `Rc`.
      None => unsafe { std::mem::transmute::<usize, ScrollNewFn>(layout.new)() },
   };
   if tracked.is_some_and(|(_, row)| row != message) {
      // Another row: its place is unknown until this one is laid out.
      // SAFETY: the handle's state is ours and not borrowed while rows
      // render, before layout; `bounds` is its `Bounds` as `sigs` decoded.
      unsafe {
         std::ptr::with_exposed_provenance_mut::<u8>(handle)
            .add(layout.bounds)
            .cast::<[f32; 4]>()
            .write_unaligned([0.0; 4]);
      }
   }
   *tracked = Some((handle, message));
   drop(tracked);
   // SAFETY: `interactivity` is our fresh wrapper's live `Interactivity`,
   // whose `tracked_scroll_handle` starts empty and takes one counted
   // reference, dropped with the div, as `edge_scroll` does.
   unsafe {
      let strong = std::ptr::with_exposed_provenance_mut::<usize>(handle);
      strong.write(strong.read() + 1);
      interactivity
         .add(layout.tracked)
         .cast::<usize>()
         .write_unaligned(handle);
   }
}

/// Where message `message`'s row was last drawn, `[x, y, width, height]` in
/// window pixels, when it is the row the handle tracks and it was laid out.
/// Read on the UI thread, between frames.
pub fn bounds(message: u64) -> Option<[f32; 4]> {
   let layout = LAYOUT.get()?;
   let (handle, row) = (*TRACKED.lock().unwrap_or_else(PoisonError::into_inner))?;
   if row != message {
      return None;
   }
   // SAFETY: our handle's `Rc` allocation lives for good; its `RefCell` is
   // read only while nothing borrows it, at the offsets `sigs` decoded.
   let bounds = unsafe {
      let handle = std::ptr::with_exposed_provenance::<u8>(handle);
      let free = handle.add(layout.borrow).cast::<isize>().read_unaligned() == 0;
      free.then(|| handle.add(layout.bounds).cast::<[f32; 4]>().read_unaligned())
   }?;
   (bounds[3] > 0.0 && bounds.iter().all(|v| v.is_finite())).then_some(bounds)
}
