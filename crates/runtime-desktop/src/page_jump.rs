//! Page Up and Page Down jump in place of a glide, for the `no-page-glide`
//! tweak ([`phoenix_sigs::locate::page_scroll`]).
//!
//! Each caller of the virtual lists' page scroll asks Reduced Motion just
//! before and glides unless it is on. Turning on Discord's own setting would
//! change every animation and sync to the account, so the tweak points only
//! those calls at a detour that answers true while a plugin holds it. The
//! chat pane's caller uses the answer for its own scroll state too, so
//! changing it at the callers keeps them on the path Discord itself takes
//! with Reduced Motion on, where clearing the page scroll's `animate` alone
//! would not.

use std::sync::{
   Mutex,
   OnceLock,
   PoisonError,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use phoenix_hook::image::Image;
use phoenix_sigs::locate::page_scroll;

/// Reduced Motion's check, `(&App) -> bool`.
type ReducedMotionFn = unsafe extern "C" fn(*const u8) -> bool;

/// Reduced Motion's check, as the callers' original calls reach it.
static REDUCED_MOTION: OnceLock<ReducedMotionFn> = OnceLock::new();
static ON: AtomicBool = AtomicBool::new(false);
/// Plugins holding the tweak.
static HOLDERS: Mutex<usize> = Mutex::new(0);

/// Points each page scroll caller's Reduced Motion call at [`ask_detour`],
/// from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("page_scroll::page_scroll", || {
      page_scroll::page_scroll(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("no page glide: {err}, pages keep their glide");
         return;
      },
   };
   let mut hooked = 0;
   for &site in &found.asks {
      // SAFETY: runs before Discord's threads, the detour takes Reduced
      // Motion's one argument, and the locator found it as this call's
      // target.
      let original = unsafe {
         crate::hook_call::<ReducedMotionFn>(
            image,
            site,
            ask_detour as *const () as usize,
            "no page glide",
         )
      };
      if let Some(original) = original {
         // Every site calls the same check, so the first one kept serves all.
         let _ = REDUCED_MOTION.set(original);
         hooked += 1;
      }
   }
   log::info!("no page glide: hooked {hooked} of {} page scroll callers", found.asks.len());
}

/// Takes a hold, on from the next page. False when this build's callers were
/// not hooked.
pub fn acquire() -> bool {
   if REDUCED_MOTION.get().is_none() {
      return false;
   }
   let mut holders = HOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
   *holders += 1;
   ON.store(true, Ordering::Release);
   drop(holders);
   true
}

/// Drops a hold [`acquire`] took, back to Discord's glide after the last.
pub fn release() {
   let mut holders = HOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
   *holders = holders.saturating_sub(1);
   if *holders == 0 {
      ON.store(false, Ordering::Release);
   }
   drop(holders);
}

/// Answers true while held, so the caller pages at once; else asks Reduced
/// Motion as Discord would.
unsafe extern "C" fn ask_detour(app: *const u8) -> bool {
   if ON.load(Ordering::Acquire) {
      return true;
   }
   // SAFETY: the caller's own `&App`, passed on to the check it called.
   REDUCED_MOTION.get().is_some_and(|check| unsafe { check(app) })
}
