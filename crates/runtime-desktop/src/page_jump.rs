//! Page Up and Page Down jump in the message list and the other virtual
//! lists, for the `no-page-glide` tweak ([`phoenix_sigs::locate::page_scroll`]).
//!
//! The lists glide a page over about 450 ms unless Discord's Reduced Motion
//! is on. Turning Reduced Motion on would change every animation and the
//! account's synced settings, so while a plugin holds the tweak the page
//! scroll's detour clears only its `animate` argument, and the list sets the
//! new offset at once.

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

/// `(&list, &handle, animate, &mut Window, &mut App, direction) -> target`.
type PageScrollFn = unsafe extern "C" fn(*mut u8, *mut u8, u8, *mut u8, *mut u8, f64) -> f64;

static ORIGINAL: OnceLock<PageScrollFn> = OnceLock::new();
static ON: AtomicBool = AtomicBool::new(false);
/// Plugins holding the tweak.
static HOLDERS: Mutex<usize> = Mutex::new(0);

/// Hooks the page scroll from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("page_scroll::page_scroll", || {
      page_scroll::page_scroll(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("page jump: {err}, Page Up and Page Down keep their glide");
         return;
      },
   };
   // SAFETY: runs before Discord's threads, and the detour has the page
   // scroll's ABI.
   let trampoline = match unsafe { image.hook_entry(found.func, detour as *const () as usize) } {
      Ok(trampoline) => trampoline,
      Err(err) => {
         log::warn!("page jump: {err}");
         return;
      },
   };
   // SAFETY: the trampoline replays the displaced instructions and continues
   // in the page scroll.
   let original = unsafe { std::mem::transmute::<usize, PageScrollFn>(trampoline) };
   let _ = ORIGINAL.set(original);
   log::info!("page jump: hooked @ {:#x}", found.func);
}

/// Takes a hold, on from the next page. False when this build's page scroll
/// was not found.
pub fn acquire() -> bool {
   if ORIGINAL.get().is_none() {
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

/// The `animate` to pass on: none while the tweak is held.
const fn animate(asked: u8, held: bool) -> u8 {
   if held { 0 } else { asked }
}

extern "C" fn detour(
   list: *mut u8,
   handle: *mut u8,
   asked: u8,
   window: *mut u8,
   app: *mut u8,
   direction: f64,
) -> f64 {
   // The jump is written just before `ORIGINAL` is set, all before Discord runs.
   let original = ORIGINAL.wait();
   let animate = animate(asked, ON.load(Ordering::Acquire));
   // SAFETY: the original page scroll with Discord's arguments, `animate`
   // cleared to the value Reduced Motion passes.
   unsafe { original(list, handle, animate, window, app, direction) }
}

#[cfg(test)]
mod tests {
   use super::animate;

   #[test]
   fn a_hold_clears_animate_only() {
      assert_eq!(animate(1, true), 0);
      assert_eq!(animate(0, true), 0);
      assert_eq!(animate(1, false), 1);
      assert_eq!(animate(0, false), 0);
   }
}
